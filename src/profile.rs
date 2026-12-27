//! Storage adapter for the player profile: the browser's `localStorage` on
//! the web, small text files in the per-user data directory natively. Storage
//! is a nicety, so no failure (private mode, quota, IO, corrupt data) stops
//! the game: the worst case is a fresh profile. Failed writes are logged.
//!
//! The profile loads as the app is built, taking over the best run older builds
//! kept under their own key, and is written back shortly after it changes,
//! so a burst of changes (a run ending) is written once. A pending save is
//! written at once when the app exits or goes into the background (focus lost,
//! window hidden, app suspended), so closing the game right after a run keeps the run.

use std::time::Duration;

use bevy::prelude::*;
use bevy::window::{AppLifecycle, ExitSystems, WindowFocused, WindowOccluded};
use emberbound_core::{PlayerProfile, Tuning};
use emberbound_domain::profile::Profile;

/// Where the profile is kept.
const PROFILE_KEY: &str = "emberbound.profile";
/// Where builds before the profile kept the best run.
const LEGACY_BEST_RUN_KEY: &str = "emberbound.best_run";
/// How long the profile must stay unchanged before it is written.
const SAVE_DELAY: Duration = Duration::from_millis(500);

pub struct ProfilePlugin;

impl Plugin for ProfilePlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<ProfileStore>() {
            app.insert_resource(ProfileStore(Box::new(storage::Platform)));
        }
        // Loaded right away: the first screen is entered before `Startup`
        // and already shows the wallet, in the player's language.
        let mut profile = app.world().resource::<ProfileStore>().load();
        if app.world().get_resource::<crate::Edition>() == Some(&crate::Edition::Test) {
            let tuning = app.world().get_resource::<Tuning>().cloned().unwrap_or_default();
            profile.open_everything(&tuning);
        }
        app.insert_resource(PlayerProfile(profile))
            .init_resource::<PendingSave>()
            // Registered by the window plugin in a full app; a headless app has none.
            .add_message::<WindowFocused>()
            .add_message::<WindowOccluded>()
            .add_message::<AppLifecycle>()
            .add_systems(
                Update,
                (
                    keep_selection_playable,
                    // While a run cut short is played over, the profile is a
                    // stand-in for the one it began with (`resume`).
                    (schedule_save.run_if(resource_changed::<PlayerProfile>), save_when_settled)
                        .chain()
                        .run_if(not(emberbound_core::catching_up)),
                )
                    .chain(),
            )
            // After the window plugin turns a closed window into `AppExit`
            // (in `Last`): the runner stops right after this update.
            .add_systems(
                Last,
                save_before_leaving.after(ExitSystems).run_if(not(emberbound_core::catching_up)),
            );
    }
}

/// Resets a selected realm the player hasn't opened (a damaged or edited
/// save, or a tuning that asks for more objectives), and anything else in the
/// loadout they can't pick, so every screen shows a loadout that can be
/// played. Loading checks the rest; the realm needs the tuning.
fn keep_selection_playable(tuning: Option<Res<Tuning>>, mut profile: ResMut<PlayerProfile>) {
    let Some(tuning) = tuning else { return };
    if !(tuning.is_changed() || profile.is_changed()) {
        return;
    }
    let playable = profile.playable(profile.selected, tuning.realms.objectives_to_unlock);
    if playable != profile.selected {
        warn!("selected loadout {:?} is not unlocked: using {playable:?}", profile.selected);
        profile.selected = playable;
    }
}

/// A place to keep text by key.
pub trait KeyValueStore: Send + Sync + 'static {
    fn read(&self, key: &str) -> Option<String>;
    fn write(&self, key: &str, text: &str);
}

/// The storage the profile is read from and written to.
#[derive(Resource)]
pub struct ProfileStore(pub Box<dyn KeyValueStore>);

impl ProfileStore {
    fn load(&self) -> Profile {
        Profile::load(self.0.read(PROFILE_KEY).as_deref(), self.0.read(LEGACY_BEST_RUN_KEY).as_deref())
    }

    pub(crate) fn save(&self, profile: &Profile) {
        self.0.write(PROFILE_KEY, &profile.to_text());
    }
}

/// When the changed profile is due to be written, on the real-time clock
/// (pausing the game doesn't hold a save back).
#[derive(Resource, Default)]
struct PendingSave(Option<Duration>);

/// Every change pushes the save back, so it happens once things settle.
fn schedule_save(time: Res<Time<Real>>, mut pending: ResMut<PendingSave>) {
    pending.0 = Some(time.elapsed() + SAVE_DELAY);
}

fn save_when_settled(
    time: Res<Time<Real>>,
    store: Res<ProfileStore>,
    profile: Res<PlayerProfile>,
    mut pending: ResMut<PendingSave>,
) {
    if pending.0.is_some_and(|due| time.elapsed() >= due) {
        pending.0 = None;
        store.save(&profile);
    }
}

/// The app may not get another frame: write a pending save now, including a
/// change made this frame after [`schedule_save`] ran.
fn save_before_leaving(
    mut exit: MessageReader<AppExit>,
    mut focus: MessageReader<WindowFocused>,
    mut occlusion: MessageReader<WindowOccluded>,
    mut lifecycle: MessageReader<AppLifecycle>,
    store: Res<ProfileStore>,
    profile: Res<PlayerProfile>,
    mut pending: ResMut<PendingSave>,
) {
    // Read them all, so old messages never trigger a later save.
    let exiting = exit.read().count() > 0;
    let lost_focus = focus.read().filter(|event| !event.focused).count() > 0;
    let hidden = occlusion.read().filter(|event| event.occluded).count() > 0;
    let suspending = lifecycle.read().filter(|event| matches!(event, AppLifecycle::WillSuspend)).count() > 0;
    if (pending.0.is_some() || profile.is_changed()) && (exiting || lost_focus || hidden || suspending) {
        pending.0 = None;
        store.save(&profile);
    }
}

#[cfg(target_arch = "wasm32")]
mod storage {
    pub struct Platform;

    fn local_storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    impl super::KeyValueStore for Platform {
        fn read(&self, key: &str) -> Option<String> {
            local_storage()?.get_item(key).ok().flatten()
        }

        fn write(&self, key: &str, text: &str) {
            let saved = local_storage().is_some_and(|storage| storage.set_item(key, text).is_ok());
            if !saved {
                bevy::log::warn!("Could not save {key} to localStorage");
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::io::{self, Write};
    use std::path::{Path, PathBuf};

    /// Files in the per-user data directory, falling back to the ones older
    /// builds kept in the working directory.
    pub struct Platform;

    impl super::KeyValueStore for Platform {
        fn read(&self, key: &str) -> Option<String> {
            Files::platform().read(key)
        }

        fn write(&self, key: &str, text: &str) {
            Files::platform().write(key, text)
        }
    }

    /// Text files in `dir`, read from `legacy` while `dir` has none.
    pub(super) struct Files {
        pub dir: PathBuf,
        pub legacy: PathBuf,
    }

    impl Files {
        fn platform() -> Self {
            Self { dir: data_dir().unwrap_or_default(), legacy: PathBuf::new() }
        }

        pub fn read(&self, key: &str) -> Option<String> {
            match std::fs::read_to_string(self.dir.join(file_name(key))) {
                // Only a missing file falls back: an unreadable new one must
                // not bring back older progress.
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    std::fs::read_to_string(self.legacy.join(file_name(key))).ok()
                }
                result => result.ok(),
            }
        }

        pub fn write(&self, key: &str, text: &str) {
            if let Err(error) = write_atomically(&self.dir.join(file_name(key)), text) {
                bevy::log::warn!("Could not save {key} in {}: {error}", self.dir.display());
            }
        }
    }

    /// Written beside the target and renamed over it, so a crash mid-write
    /// leaves the old file whole.
    fn write_atomically(path: &Path, text: &str) -> io::Result<()> {
        if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension("txt.tmp");
        let mut file = std::fs::File::create(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&temp, path)
    }

    /// The app's own private storage, removed with the app.
    #[cfg(target_os = "android")]
    fn data_dir() -> Option<PathBuf> {
        bevy::android::ANDROID_APP.get()?.internal_data_path()
    }

    /// `emberbound/` in the platform's per-user data directory, if there is one.
    #[cfg(not(target_os = "android"))]
    fn data_dir() -> Option<PathBuf> {
        // Relative paths are ignored, as the XDG spec asks.
        let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
        let base = if cfg!(target_os = "windows") {
            var("APPDATA")
        } else if cfg!(any(target_os = "macos", target_os = "ios")) {
            var("HOME").map(|home| home.join("Library/Application Support"))
        } else {
            var("XDG_DATA_HOME").or_else(|| var("HOME").map(|home| home.join(".local/share")))
        };
        base.map(|base| base.join("emberbound"))
    }

    /// `emberbound.best_run` lives in `emberbound-best-run.txt`, as it
    /// always has.
    fn file_name(key: &str) -> String {
        format!("{}.txt", key.replace(['.', '_'], "-"))
    }

    #[cfg(test)]
    mod tests {
        use super::super::{LEGACY_BEST_RUN_KEY, PROFILE_KEY};
        use super::*;

        #[test]
        fn keys_map_to_the_old_file_names() {
            assert_eq!(file_name(LEGACY_BEST_RUN_KEY), "emberbound-best-run.txt");
            assert_eq!(file_name(PROFILE_KEY), "emberbound-profile.txt");
        }

        /// A fresh, empty directory for one test.
        fn scratch(name: &str) -> PathBuf {
            let dir = std::env::temp_dir().join(format!("emberbound-test-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        }

        #[test]
        fn writes_replace_the_file_in_a_new_data_directory() {
            let root = scratch("write");
            let files = Files { dir: root.join("data/emberbound"), legacy: root.clone() };
            files.write(PROFILE_KEY, "gold 1");
            files.write(PROFILE_KEY, "gold 2");

            let path = files.dir.join("emberbound-profile.txt");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "gold 2");
            assert!(!path.with_extension("txt.tmp").exists(), "no temp file is left behind");
            assert_eq!(files.read(PROFILE_KEY).as_deref(), Some("gold 2"));
            std::fs::remove_dir_all(root).unwrap();
        }

        #[test]
        fn legacy_files_are_read_until_the_data_directory_has_its_own() {
            let root = scratch("legacy");
            let files = Files { dir: root.join("data"), legacy: root.clone() };
            std::fs::write(root.join("emberbound-best-run.txt"), "old").unwrap();
            assert_eq!(files.read(LEGACY_BEST_RUN_KEY).as_deref(), Some("old"));
            assert_eq!(files.read(PROFILE_KEY), None);

            std::fs::write(root.join("emberbound-profile.txt"), "legacy").unwrap();
            files.write(PROFILE_KEY, "new");
            assert_eq!(files.read(PROFILE_KEY).as_deref(), Some("new"));

            // A new file that can't be read doesn't bring the old one back.
            std::fs::write(files.dir.join("emberbound-profile.txt"), [0xff, 0xfe]).unwrap();
            assert_eq!(files.read(PROFILE_KEY), None);
            std::fs::remove_dir_all(root).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::PlayerProfile;
    use emberbound_domain::records::BestRun;

    use super::*;

    /// An in-memory store that counts writes.
    #[derive(Clone, Default)]
    struct Memory(Arc<Mutex<(HashMap<String, String>, usize)>>);

    impl Memory {
        fn get(&self, key: &str) -> Option<String> {
            self.0.lock().unwrap().0.get(key).cloned()
        }

        fn writes(&self) -> usize {
            self.0.lock().unwrap().1
        }
    }

    impl KeyValueStore for Memory {
        fn read(&self, key: &str) -> Option<String> {
            self.get(key)
        }

        fn write(&self, key: &str, text: &str) {
            let mut inner = self.0.lock().unwrap();
            inner.0.insert(key.to_owned(), text.to_owned());
            inner.1 += 1;
        }
    }

    /// An app whose clock advances 100 ms per update, on `memory`.
    fn app(memory: &Memory) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .init_resource::<PlayerProfile>()
            .insert_resource(ProfileStore(Box::new(memory.clone())))
            .add_plugins(ProfilePlugin);
        app
    }

    fn run_for(app: &mut App, updates: usize) {
        for _ in 0..updates {
            app.update();
        }
    }

    #[test]
    fn the_old_best_run_is_taken_over_and_saved_as_a_profile() {
        let memory = Memory::default();
        let old =
            BestRun { dragons_slain: 1, level: 7, kills: 50, elapsed: 90.0, chain: BestRun::USUAL_CHAIN };
        memory.write(LEGACY_BEST_RUN_KEY, &old.to_text());
        let mut app = app(&memory);
        app.update();
        assert_eq!(app.world().resource::<PlayerProfile>().best_run, Some(old));

        run_for(&mut app, 10);
        let saved = memory.get(PROFILE_KEY).expect("the migrated profile is saved");
        assert_eq!(Profile::from_text(&saved).best_run, Some(old));
    }

    #[test]
    fn only_the_test_edition_opens_everything() {
        use emberbound_domain::profile::{HeroId, TEST_GOLD};
        for (edition, gold) in [(crate::Edition::Full, 0), (crate::Edition::Test, TEST_GOLD)] {
            let mut app = App::new();
            app.insert_resource(edition)
                .add_plugins(MinimalPlugins)
                .insert_resource(ProfileStore(Box::new(Memory::default())))
                .add_plugins(ProfilePlugin);
            let profile = app.world().resource::<PlayerProfile>();
            assert_eq!(profile.gold, gold);
            assert_eq!(profile.owns_hero(HeroId::ALL[1]), edition == crate::Edition::Test);
        }
    }

    #[test]
    fn a_saved_profile_is_loaded() {
        let memory = Memory::default();
        let profile = Profile { gold: 99, ..Profile::default() };
        memory.write(PROFILE_KEY, &profile.to_text());
        let mut app = app(&memory);
        app.update();
        assert_eq!(app.world().resource::<PlayerProfile>().0, profile);
    }

    /// Changes the profile and lets one frame see `leaving`, well inside
    /// the save delay; returns how many writes there were before.
    fn change_then(app: &mut App, memory: &Memory, leaving: impl FnOnce(&mut World)) -> usize {
        run_for(app, 10);
        let writes = memory.writes();
        app.world_mut().resource_mut::<PlayerProfile>().gold = 42;
        leaving(app.world_mut());
        app.update();
        writes
    }

    #[test]
    fn a_pending_save_is_written_when_the_app_exits() {
        let memory = Memory::default();
        let mut app = app(&memory);
        let writes = change_then(&mut app, &memory, |world| {
            world.write_message(AppExit::Success);
        });
        assert_eq!(memory.writes(), writes + 1, "saved in the same update");
        assert_eq!(Profile::from_text(&memory.get(PROFILE_KEY).unwrap()).gold, 42);

        run_for(&mut app, 10);
        assert_eq!(memory.writes(), writes + 1, "and not written again once the delay is over");
    }

    #[test]
    fn a_pending_save_is_written_when_the_game_goes_into_the_background() {
        let window = Entity::PLACEHOLDER;
        let lost_focus = WindowFocused { window, focused: false };
        let hidden = WindowOccluded { window, occluded: true };
        for leave in [
            Box::new(move |world: &mut World| {
                world.write_message(lost_focus);
            }) as Box<dyn FnOnce(&mut World)>,
            Box::new(move |world: &mut World| {
                world.write_message(hidden);
            }),
        ] {
            let memory = Memory::default();
            let mut app = app(&memory);
            let writes = change_then(&mut app, &memory, leave);
            assert_eq!(memory.writes(), writes + 1, "saved in the same update");
        }

        let memory = Memory::default();
        let mut app = app(&memory);
        let writes = change_then(&mut app, &memory, |world| {
            world.write_message(WindowFocused { window, focused: true });
        });
        assert_eq!(memory.writes(), writes, "coming back waits for the delay");
    }

    #[test]
    fn a_window_closing_late_in_the_frame_still_saves() {
        let memory = Memory::default();
        let mut app = app(&memory);
        // As the window plugin does when the last window closes.
        app.add_systems(
            Last,
            (|mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            })
            .in_set(ExitSystems)
            .run_if(resource_exists::<Closing>),
        );
        let writes = change_then(&mut app, &memory, |world| world.insert_resource(Closing));
        assert_eq!(memory.writes(), writes + 1, "saved in the update the app exits on");
    }

    #[derive(Resource)]
    struct Closing;

    #[test]
    fn a_change_in_the_frame_the_app_leaves_is_saved() {
        let memory = Memory::default();
        let mut app = app(&memory);
        // Changes the profile after `schedule_save` has run.
        app.add_systems(
            PostUpdate,
            |mut profile: ResMut<PlayerProfile>, mut exit: MessageWriter<AppExit>| {
                if profile.gold == 0 {
                    profile.gold = 7;
                    exit.write(AppExit::Success);
                }
            },
        );
        app.update();
        assert_eq!(Profile::from_text(&memory.get(PROFILE_KEY).expect("saved")).gold, 7);
    }

    #[test]
    fn a_pending_save_is_written_when_a_mobile_app_suspends() {
        let memory = Memory::default();
        let mut app = app(&memory);
        let writes = change_then(&mut app, &memory, |world| {
            world.write_message(AppLifecycle::WillSuspend);
        });
        assert_eq!(memory.writes(), writes + 1);
    }

    #[test]
    fn leaving_with_nothing_pending_writes_nothing() {
        let memory = Memory::default();
        let mut app = app(&memory);
        run_for(&mut app, 10);
        let writes = memory.writes();
        app.world_mut().write_message(AppExit::Success);
        app.update();
        assert_eq!(memory.writes(), writes);
    }

    #[test]
    fn a_burst_of_changes_is_saved_once_it_settles() {
        let memory = Memory::default();
        let mut app = app(&memory);
        run_for(&mut app, 10);
        let writes = memory.writes();

        for gold in 1..=4 {
            app.world_mut().resource_mut::<PlayerProfile>().gold = gold;
            app.update();
        }
        assert_eq!(memory.writes(), writes, "nothing is written while changes keep coming");
        run_for(&mut app, 10);
        assert_eq!(memory.writes(), writes + 1);
        assert_eq!(Profile::from_text(&memory.get(PROFILE_KEY).unwrap()).gold, 4);

        run_for(&mut app, 10);
        assert_eq!(memory.writes(), writes + 1, "an unchanged profile is not written again");
    }
}
