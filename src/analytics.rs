//! Analytics (#71), as the app collects them: play stats for
//! tuning difficulty and the economy, only for a player who has turned
//! "Share play stats" on in Settings (off by default).
//!
//! Every [`GameEvent`] the game records goes through the opt-in gate, a
//! [`Collector`] shared with the [`AnalyticsSink`]: while sharing is off
//! nothing is kept, and turning it off drops whatever was waiting. Next to
//! the events the gameplay and the menus record, frame systems here add
//! what they can only see from the outside: the likely cause of each fall
//! (`death`), what the wallet bought (`purchase`, Forge points included) and
//! the death screen's revive (`revive_used`), by comparing the profile from
//! one frame to the next.
//!
//! Events are batched on the device with their totals ([`Batch`]) and
//! handed to an [`AnalyticsUpload`] when a fight is paused, an end screen
//! is left, the window loses focus or the app closes, or a batch is full.
//! No batch carries an install, device or player ID, but for a key drawn anew
//! each day, which the device keeps so that the player can have the stats
//! deleted (`SharedStats`, asked for by `ranking`). Where a batch goes is
//! configuration, not code: `?analytics=` on the web, `EMBERBOUND_ANALYTICS`
//! natively, `log` (the app's log, nothing leaves the device), `off`, or
//! natively `file:<path>` (one JSON line a batch). By default the web build
//! and the phone apps send each batch to the stats receiver at [`STATS_URL`] (the
//! `EMBERBOUND_STATS_URL` the build was made with; see
//! `tools/stats-worker/`), and keeps it in the log while that is empty. The
//! address is the build's own: a page's query can't point the batches
//! anywhere else.
//!
//! Like achievements, this is presentation only: nothing here runs in the
//! gameplay step, draws from `GameRng` or registers anything with the
//! gameplay plugins, so runs, replays and `sim` (which plugs in its own
//! sink) are unchanged.

use std::sync::{Arc, Mutex, MutexGuard};

use bevy::prelude::*;
use bevy::window::{AppLifecycle, WindowFocused, WindowOccluded};
use emberbound_core::{
    ActorKind, AnalyticsSink, CanSendStats, CatchingUp, DamageApplied, Dragon, GameState, HeroState, Monster,
    Player, PlayerProfile, Poisoned, RunPhase, RunStats, Today,
};
use emberbound_domain::analytics::{
    Analytics, Batch, BatchUploader, Collector, Foe, GameEvent, Holdings, NoUpload, likely_cause,
};
use emberbound_domain::ranking::key_of;

pub struct AnalyticsPlugin;

impl Plugin for AnalyticsPlugin {
    fn build(&self, app: &mut App) {
        let gate = SharedCollector::default();
        if !app.world().contains_resource::<AnalyticsUpload>() {
            app.insert_resource(AnalyticsUpload(uploader_from_config()));
            if sends_somewhere(crate::query::setting("analytics", "EMBERBOUND_ANALYTICS").as_deref()) {
                app.insert_resource(CanSendStats);
            }
        }
        // Every event the game records now passes the gate.
        app.insert_resource(AnalyticsSink(Box::new(gate.clone())))
            .insert_resource(gate)
            .add_message::<WindowFocused>()
            .add_message::<WindowOccluded>()
            .add_message::<AppLifecycle>()
            // After achievements pay out, so a reward landing in the same frame
            // as a purchase never hides the purchase or reads as one.
            .add_systems(
                Update,
                (follow_consent, note_falls, note_spending, send_full_batch)
                    .chain()
                    .after(crate::achievements::AchievementsTracked),
            )
            .add_systems(OnEnter(RunPhase::Paused), send_batch)
            .add_systems(OnExit(GameState::GameOver), send_batch)
            .add_systems(OnExit(GameState::Victory), send_batch)
            .add_systems(Last, send_before_leaving);
    }
}

/// The opt-in gate and the batch being filled, shared with the
/// [`AnalyticsSink`] that every part of the game records into.
#[derive(Resource, Clone, Default)]
pub struct SharedCollector(Arc<Mutex<Collector>>);

impl SharedCollector {
    pub fn lock(&self) -> MutexGuard<'_, Collector> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn sharing(&self) -> bool {
        self.lock().consent() == Some(true)
    }
}

impl Analytics for SharedCollector {
    fn record(&mut self, event: &GameEvent) {
        self.lock().record(event);
    }
}

/// Where finished batches go (see the module docs for the choices).
#[derive(Resource)]
pub struct AnalyticsUpload(pub Box<dyn BatchUploader + Send + Sync>);

/// Writes each batch to the app's log. Nothing leaves the device.
struct LogUpload;

impl BatchUploader for LogUpload {
    fn upload(&mut self, json: &str) {
        info!("analytics batch: {json}");
    }
}

/// Appends each batch to a local file, one JSON line each (native only).
#[cfg(not(target_arch = "wasm32"))]
struct FileUpload(std::path::PathBuf);

#[cfg(not(target_arch = "wasm32"))]
impl BatchUploader for FileUpload {
    fn upload(&mut self, json: &str) {
        use std::io::Write as _;
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.0)
            .and_then(|mut file| writeln!(file, "{json}"));
        if let Err(error) = written {
            warn!("analytics: could not write {}: {error}", self.0.display());
        }
    }
}

/// Where the web build and the phone apps send the batches of players who share their play
/// stats: the `EMBERBOUND_STATS_URL` the build was made with (the
/// workflows pass the repository's `STATS_URL` variable). Empty, nothing is
/// sent.
pub const STATS_URL: &str = match option_env!("EMBERBOUND_STATS_URL") {
    Some(url) => url,
    None => "",
};

/// The stats receiver's address, if the build has one that is plain https.
pub(crate) fn stats_url(built_with: &str) -> Option<&str> {
    let url = built_with.trim();
    (url.starts_with("https://") && !url.contains(char::is_whitespace)).then_some(url)
}

/// Sends each batch to the stats receiver with the browser's beacon, which
/// still goes out as the tab closes. The body is plain text, so no cookie
/// or extra header goes with it.
#[cfg(target_arch = "wasm32")]
struct BeaconUpload(String);

#[cfg(target_arch = "wasm32")]
impl BatchUploader for BeaconUpload {
    fn upload(&mut self, json: &str) {
        let sent =
            web_sys::window().map(|window| window.navigator().send_beacon_with_opt_str(&self.0, Some(json)));
        if !matches!(sent, Some(Ok(true))) {
            warn!("analytics: the browser did not take the batch");
        }
    }
}

/// Sends each batch to the stats receiver through the phone's own system,
/// off the game's threads. One that does not get through is let go. Nothing
/// goes with it that tells the phone or its owner.
#[cfg(any(target_os = "android", target_os = "ios"))]
struct PhoneUpload(String);

#[cfg(target_os = "android")]
impl BatchUploader for PhoneUpload {
    fn upload(&mut self, json: &str) {
        emberbound_core::activity::send("sendStats", &format!("{}\n{json}", self.0));
    }
}

#[cfg(target_os = "ios")]
impl BatchUploader for PhoneUpload {
    fn upload(&mut self, json: &str) {
        use objc2_foundation::{NSData, NSMutableURLRequest, NSString, NSURL, NSURLSession};

        let Some(address) = NSURL::URLWithString(&NSString::from_str(&self.0)) else { return };
        let request = NSMutableURLRequest::requestWithURL(&address);
        request.setHTTPMethod(&NSString::from_str("POST"));
        for (header, value) in [("Content-Type", "text/plain;charset=UTF-8"), ("User-Agent", "Alaz")] {
            request
                .setValue_forHTTPHeaderField(Some(&NSString::from_str(value)), &NSString::from_str(header));
        }
        request.setHTTPBody(Some(&NSData::with_bytes(json.as_bytes())));
        NSURLSession::sharedSession().dataTaskWithRequest(&request).resume();
    }
}

/// Whether this build's batches go to the stats receiver when it has one: the
/// web's and the phones'.
const SENDS: bool = cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios"));

/// The default destination: the stats receiver on the web and on phones when
/// the build has one, else the log.
fn default_uploader() -> Box<dyn BatchUploader + Send + Sync> {
    #[cfg(target_arch = "wasm32")]
    if let Some(url) = stats_url(STATS_URL) {
        return Box::new(BeaconUpload(url.to_owned()));
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    if let Some(url) = stats_url(STATS_URL) {
        return Box::new(PhoneUpload(url.to_owned()));
    }
    Box::new(LogUpload)
}

fn uploader_from_config() -> Box<dyn BatchUploader + Send + Sync> {
    let setting = crate::query::setting("analytics", "EMBERBOUND_ANALYTICS");
    match setting.as_deref().map(str::trim) {
        None | Some("") => default_uploader(),
        Some("log") => Box::new(LogUpload),
        Some("off") => Box::new(NoUpload),
        #[cfg(not(target_arch = "wasm32"))]
        Some(file) if file.starts_with("file:") => Box::new(FileUpload(file["file:".len()..].into())),
        Some(other) => {
            warn!("analytics: unknown destination {other:?}, using the log");
            Box::new(LogUpload)
        }
    }
}

/// Whether batches leave the app's log with this `?analytics=` setting, so
/// the player is worth asking ([`CanSendStats`]).
fn sends_somewhere(setting: Option<&str>) -> bool {
    match setting.map(str::trim) {
        None | Some("") => SENDS && stats_url(STATS_URL).is_some(),
        Some(other) => cfg!(not(target_arch = "wasm32")) && other.starts_with("file:"),
    }
}

/// The gate follows the player's choice in Settings.
///
/// While a run cut short is played over nothing is kept: it was all told as
/// it happened. Who shares has the day's key drawn here, well before the first
/// batch goes, so that it is saved by then.
fn follow_consent(
    mut profile: ResMut<PlayerProfile>,
    today: Res<Today>,
    gate: Res<SharedCollector>,
    resuming: Option<Res<CatchingUp>>,
    mut resumed: Local<bool>,
) {
    let mut collector = gate.lock();
    let given = profile.settings.analytics && resuming.is_none();
    if given && profile.shared_stats.wants_key(today.day) {
        profile.shared_stats.begin(today.day, key_of(crate::ranking::roll(), crate::ranking::roll()));
    }
    let back = std::mem::replace(&mut *resumed, resuming.is_some()) && resuming.is_none();
    if collector.consent() != Some(given) {
        if given {
            info!("analytics: sharing play stats");
        }
        collector.set_consent(given);
    }
    if back {
        // Dropped with the rest, but this one is new.
        collector.record(&GameEvent::SessionStart);
    }
}

/// Records each fall of the hero with its likely cause: the foe nearest
/// the blow (a boss from further off), else the poison.
fn note_falls(
    mut hits: MessageReader<DamageApplied>,
    gate: Res<SharedCollector>,
    hero: Res<HeroState>,
    stats: Res<RunStats>,
    poisoned: Query<(), (With<Player>, With<Poisoned>)>,
    monsters: Query<(&Transform, &Monster)>,
    dragons: Query<(&Transform, &Dragon)>,
    mut analytics: ResMut<AnalyticsSink>,
) {
    // Read every hit, so none is left over once sharing is turned on.
    let falls: Vec<Vec2> = hits
        .read()
        .filter(|hit| hit.victim == ActorKind::Hero && hit.fatal)
        .map(|hit| hit.position)
        .collect();
    if falls.is_empty() || !gate.sharing() {
        return;
    }
    for at in falls {
        let foes = monsters
            .iter()
            .map(|(place, monster)| (Foe::Monster(monster.kind), place.translation.truncate().distance(at)))
            .chain(
                dragons.iter().map(|(place, dragon)| {
                    (Foe::Boss(dragon.kind), place.translation.truncate().distance(at))
                }),
            );
        analytics.record(GameEvent::Death {
            cause: likely_cause(foes, !poisoned.is_empty()),
            realm: hero.realm,
            seconds: stats.elapsed,
            level: hero.progress.level(),
        });
    }
}

/// Records what the wallet paid for since the last look at the profile; in
/// a run, gold that left for nothing bought is the death screen's revive.
fn note_spending(
    profile: Res<PlayerProfile>,
    state: Res<State<GameState>>,
    mut seen: Local<Option<Holdings>>,
    mut analytics: ResMut<AnalyticsSink>,
    resuming: Option<Res<CatchingUp>>,
) {
    if resuming.is_some() {
        *seen = None;
        return;
    }
    if !profile.is_changed() && seen.is_some() {
        return;
    }
    let now = Holdings::of(&profile);
    if let Some(before) = seen.as_ref() {
        let spending = before.spending(&now);
        for item in spending.purchases {
            analytics.record(GameEvent::Purchased { item });
        }
        if spending.unexplained > 0 && *state.get() == GameState::InRun {
            analytics.record(GameEvent::ReviveUsed { price: spending.unexplained });
        }
    }
    *seen = Some(now);
}

impl AnalyticsUpload {
    /// Sends `batch` with the day's key. Without one it is let go: the player
    /// has just asked for their stats to be deleted, and nobody could delete
    /// this.
    fn send(&mut self, batch: Batch, profile: &PlayerProfile) {
        if let Some(key) = profile.shared_stats.key() {
            self.0.upload(&batch.to_json(crate::GAME_VERSION, key));
        }
    }
}

/// A full batch goes at once.
fn send_full_batch(
    gate: Res<SharedCollector>,
    profile: Res<PlayerProfile>,
    mut upload: ResMut<AnalyticsUpload>,
) {
    let batch = {
        let mut collector = gate.lock();
        if !collector.is_full() {
            return;
        }
        collector.take_batch()
    };
    if let Some(batch) = batch {
        upload.send(batch, &profile);
    }
}

/// Sends whatever is waiting (a pause, an end screen left).
fn send_batch(gate: Res<SharedCollector>, profile: Res<PlayerProfile>, mut upload: ResMut<AnalyticsUpload>) {
    let batch = gate.lock().take_batch();
    if let Some(batch) = batch {
        upload.send(batch, &profile);
    }
}

/// The app may not get another frame: send what is waiting when it closes,
/// loses focus, is hidden or suspended.
fn send_before_leaving(
    mut exit: MessageReader<AppExit>,
    mut focus: MessageReader<WindowFocused>,
    mut occlusion: MessageReader<WindowOccluded>,
    mut lifecycle: MessageReader<AppLifecycle>,
    gate: Res<SharedCollector>,
    profile: Res<PlayerProfile>,
    upload: ResMut<AnalyticsUpload>,
) {
    // Read them all, so old messages never send a later batch.
    let exiting = exit.read().count() > 0;
    let lost_focus = focus.read().filter(|event| !event.focused).count() > 0;
    let hidden = occlusion.read().filter(|event| event.occluded).count() > 0;
    let suspending = lifecycle.read().filter(|event| matches!(event, AppLifecycle::WillSuspend)).count() > 0;
    if exiting || lost_focus || hidden || suspending {
        send_batch(gate, profile, upload);
    }
}

#[cfg(test)]
mod tests {
    use emberbound_core::CommandQueue;
    use emberbound_domain::command::Command;
    use emberbound_domain::forge::ForgeTable;
    use emberbound_domain::profile::HeroId;

    use super::*;

    /// Keeps every batch uploaded, as JSON.
    #[derive(Clone, Default)]
    struct Kept(Arc<Mutex<Vec<String>>>);

    impl BatchUploader for Kept {
        fn upload(&mut self, json: &str) {
            self.0.lock().unwrap().push(json.to_owned());
        }
    }

    /// The headless gameplay with analytics collected, sharing as asked,
    /// and every batch kept.
    fn app(sharing: bool, kept: &Kept) -> App {
        let mut app = crate::headless_gameplay();
        app.insert_resource(AnalyticsUpload(Box::new(kept.clone()))).add_plugins(AnalyticsPlugin);
        app.world_mut().resource_mut::<PlayerProfile>().settings.analytics = sharing;
        app.update();
        app
    }

    fn state(app: &App) -> GameState {
        *app.world().resource::<State<GameState>>().get()
    }

    fn push(app: &mut App, command: Command) {
        app.world_mut().resource_mut::<CommandQueue>().push_back(command);
    }

    fn update_until(app: &mut App, done: impl Fn(&App) -> bool, what: &str) {
        for _ in 0..600 {
            app.update();
            if done(app) {
                return;
            }
        }
        panic!("{what} never happened");
    }

    fn start_a_run(app: &mut App) {
        push(app, Command::StartRun { seed: Some(5) });
        update_until(app, |app| state(app) == GameState::InRun, "the run's start");
        for _ in 0..30 {
            app.update();
        }
    }

    /// A short run with an empty wallet (so no revive is offered): started,
    /// the hero struck down, the end screen left for the menu.
    fn play_a_run(app: &mut App) {
        start_a_run(app);
        push(app, Command::Hurt { amount: 10_000.0 });
        update_until(app, |app| state(app) == GameState::GameOver, "the run's end");
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::MainMenu);
        app.update();
        app.update();
    }

    fn uploaded(kept: &Kept) -> Vec<String> {
        kept.0.lock().unwrap().clone()
    }

    #[test]
    fn a_run_with_sharing_off_records_nothing() {
        let kept = Kept::default();
        let mut app = app(false, &kept);
        play_a_run(&mut app);
        assert!(app.world().resource::<SharedCollector>().lock().pending().is_empty());
        app.world_mut().write_message(AppExit::Success);
        app.update();
        assert!(uploaded(&kept).is_empty(), "{:?}", uploaded(&kept));
    }

    #[test]
    fn a_run_with_sharing_on_sends_its_start_death_and_end_in_one_batch() {
        let kept = Kept::default();
        let mut app = app(true, &kept);
        play_a_run(&mut app);
        let batches = uploaded(&kept);
        assert_eq!(batches.len(), 1, "{batches:?}");
        let batch = &batches[0];
        assert!(batch.starts_with(r#"{"schema":1,"game_version":""#), "{batch}");
        for event in [r#""event":"session_start""#, r#""event":"run_start""#, r#""event":"death""#] {
            assert!(batch.contains(event), "{event} missing: {batch}");
        }
        assert!(batch.contains(r#""event":"run_end","outcome":"fallen","realm":"emberwood""#), "{batch}");
        assert!(batch.contains(r#""runs_started":1,"runs_ended":1"#), "{batch}");
        assert!(batch.contains(r#""deaths":{"emberwood/"#), "{batch}");
        assert!(app.world().resource::<SharedCollector>().lock().pending().is_empty(), "all sent");
    }

    #[test]
    fn turning_sharing_off_drops_what_waited_and_stops_collecting() {
        let kept = Kept::default();
        let mut app = app(true, &kept);
        assert!(!app.world().resource::<SharedCollector>().lock().pending().is_empty(), "the session start");
        app.world_mut().resource_mut::<PlayerProfile>().settings.analytics = false;
        app.update();
        play_a_run(&mut app);
        app.world_mut().write_message(AppExit::Success);
        app.update();
        assert!(uploaded(&kept).is_empty(), "{:?}", uploaded(&kept));
    }

    #[test]
    fn every_batch_goes_with_the_days_key_which_the_profile_keeps() {
        let kept = Kept::default();
        let mut app = app(true, &kept);
        let key = |app: &App| app.world().resource::<PlayerProfile>().shared_stats.key().unwrap().to_owned();
        let first = key(&app);
        play_a_run(&mut app);
        app.world_mut().resource_mut::<Today>().day += 1;
        app.update();
        let second = key(&app);
        play_a_run(&mut app);
        assert_ne!(first, second);
        let batches = uploaded(&kept);
        assert_eq!(batches.len(), 2, "{batches:?}");
        for (batch, key) in batches.iter().zip([&first, &second]) {
            assert!(batch.contains(&format!(r#""key":"{key}""#)), "{key}: {batch}");
        }
        assert_eq!(
            app.world().resource::<PlayerProfile>().shared_stats.to_erase(0),
            None,
            "nothing is deleted unasked"
        );
    }

    #[test]
    fn nothing_leaves_once_the_player_wants_it_deleted() {
        let kept = Kept::default();
        let mut app = app(true, &kept);
        // In the very frame the game is left, with an event waiting.
        app.world_mut().resource_mut::<PlayerProfile>().take_back_data();
        app.world_mut().write_message(AppExit::Success);
        app.update();
        play_a_run(&mut app);
        assert!(uploaded(&kept).is_empty(), "{:?}", uploaded(&kept));
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.shared_stats.to_erase(0).is_some() && profile.shared_stats.key().is_none());
    }

    #[test]
    fn a_bought_revive_is_recorded_with_its_price() {
        let kept = Kept::default();
        let mut app = app(true, &kept);
        app.world_mut().resource_mut::<PlayerProfile>().gold = 1_000;
        start_a_run(&mut app);
        push(&mut app, Command::Hurt { amount: 10_000.0 });
        // The answer waits for the offer, behind the fall's aftermath.
        push(&mut app, Command::Wait { ticks: 100 });
        push(&mut app, Command::Revive);
        update_until(&mut app, |app| app.world().resource::<PlayerProfile>().gold < 1_000, "the revive");
        app.update();
        let pending: Vec<String> = app
            .world()
            .resource::<SharedCollector>()
            .lock()
            .pending()
            .iter()
            .map(GameEvent::to_json)
            .collect();
        let revive = format!(
            r#"{{"event":"revive_used","price":{}}}"#,
            1_000 - app.world().resource::<PlayerProfile>().gold
        );
        assert!(pending.contains(&revive), "{pending:?}");
        assert_eq!(
            pending.iter().filter(|event| event.contains(r#""event":"death""#)).count(),
            1,
            "{pending:?}"
        );
        assert!(!pending.iter().any(|event| event.contains("purchase")), "{pending:?}");
    }

    #[test]
    fn purchases_and_forge_ranks_are_recorded_and_sent_on_exit() {
        let kept = Kept::default();
        let mut app = app(true, &kept);
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            profile.gold = 10_000;
        }
        app.update();
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            assert!(profile.unlock_hero(HeroId::Duelist));
            assert_eq!(profile.buy_forge_point(&ForgeTable::shipped()), Ok(60));
        }
        app.update();
        app.world_mut().write_message(AppExit::Success);
        app.update();
        let batches = uploaded(&kept);
        assert_eq!(batches.len(), 1, "{batches:?}");
        let batch = &batches[0];
        assert!(
            batch.contains(r#"{"event":"purchase","kind":"hero","item":"duelist","price":1500}"#),
            "{batch}"
        );
        assert!(batch.contains(r#"{"event":"purchase","kind":"forge","item":"point","price":60}"#));
        assert!(batch.contains(r#""gold_spent":1560"#), "{batch}");
        assert!(!batch.contains("revive_used"), "nothing was spent in a run");
    }

    #[test]
    fn only_a_plain_https_address_receives_stats() {
        assert_eq!(stats_url(""), None, "no address, nothing sent");
        assert_eq!(stats_url("  "), None);
        assert_eq!(stats_url("http://stats.example.dev/v1/batch"), None, "never in the clear");
        assert_eq!(stats_url("https://stats.example dev/"), None);
        assert_eq!(
            stats_url(" https://alaz-stats.example.workers.dev/v1/batch\n"),
            Some("https://alaz-stats.example.workers.dev/v1/batch")
        );
    }
}
