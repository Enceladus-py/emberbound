//! Storage adapter for the player profile: the browser's `localStorage` on
//! the web, small text files in the working directory natively. Storage is
//! a nicety, so every failure (private mode, quota, IO, corrupt data) is
//! silently ignored: the worst case is a fresh profile.
//!
//! The profile loads as the app is built, taking over the best run older builds
//! kept under their own key, and is written back shortly after it changes,
//! so a burst of changes (a run ending) is written once.

use std::time::Duration;

use bevy::prelude::*;
use emberbound_core::PlayerProfile;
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
        let profile = app.world().resource::<ProfileStore>().load();
        app.insert_resource(PlayerProfile(profile)).init_resource::<PendingSave>().add_systems(
            Update,
            (schedule_save.run_if(resource_changed::<PlayerProfile>), save_when_settled).chain(),
        );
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

    fn save(&self, profile: &Profile) {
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
            if let Some(storage) = local_storage() {
                let _ = storage.set_item(key, text);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    pub struct Platform;

    /// `emberbound.best_run` lives in `emberbound-best-run.txt`, as it
    /// always has.
    fn path(key: &str) -> String {
        format!("{}.txt", key.replace(['.', '_'], "-"))
    }

    impl super::KeyValueStore for Platform {
        fn read(&self, key: &str) -> Option<String> {
            std::fs::read_to_string(path(key)).ok()
        }

        fn write(&self, key: &str, text: &str) {
            let _ = std::fs::write(path(key), text);
        }
    }

    #[cfg(test)]
    #[test]
    fn keys_map_to_the_old_file_names() {
        assert_eq!(path(super::LEGACY_BEST_RUN_KEY), "emberbound-best-run.txt");
        assert_eq!(path(super::PROFILE_KEY), "emberbound-profile.txt");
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
        let old = BestRun { dragons_slain: 1, level: 7, kills: 50, elapsed: 90.0 };
        memory.write(LEGACY_BEST_RUN_KEY, &old.to_text());
        let mut app = app(&memory);
        app.update();
        assert_eq!(app.world().resource::<PlayerProfile>().best_run, Some(old));

        run_for(&mut app, 10);
        let saved = memory.get(PROFILE_KEY).expect("the migrated profile is saved");
        assert_eq!(Profile::from_text(&saved).best_run, Some(old));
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
