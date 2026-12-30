//! Going on with a run the game was closed in: a phone takes a game in the
//! background away whenever it needs the room, a browser its tab.
//!
//! A run is its seed, what it was set up with and every step's input
//! ([`RunRecording`]), so that is what is kept: whenever the fight stops
//! (a pause, a kut to pick, a fall's offer), every few seconds of it, and when
//! the game may be about to go. The next start plays it all over, as fast as
//! the device can, behind a cover ([`CatchingUp`]), and leaves the player on
//! the pause screen, or on the choice they were at.
//!
//! What the run gave the profile on the way (a scroll, an achievement, a
//! revive paid) was saved as it happened. So the run plays over on a stand-in
//! profile, made as the run found it, and the player's own takes its place
//! again at the end.
//!
//! Only the build that played a run can play it over ([`BUILD`]). After an
//! update, or if it never gets there, the run is let go and the gold it had
//! earned is paid.

use std::time::Duration;

use bevy::app::RunFixedMainLoop;
use bevy::ecs::schedule::SingleThreadedExecutor;
use bevy::prelude::*;
use bevy::window::{AppLifecycle, ExitSystems, WindowFocused, WindowOccluded};
use emberbound_core::{
    CatchingUp, CommandQueue, GameState, HeroState, MenuInput, PlayerProfile, RunPhase, RunScrolls, RunStats,
    ScreenShake, Tuning,
};
use emberbound_domain::command::Command;
use emberbound_domain::interrupted::Interrupted;
use emberbound_domain::profile::Profile;
use emberbound_domain::replay::tick_count;

use crate::commands::RunRecording;
use crate::profile::ProfileStore;

/// Where the run is kept.
const RUN_KEY: &str = "emberbound.run";

/// The build, which every one made on GitHub knows by its commit. One made
/// at home goes on with whatever another one left.
const BUILD: &str = match option_env!("GITHUB_SHA") {
    Some(commit) => commit,
    None => "home",
};

/// How long a frame may take while a run plays over: long enough to get on,
/// short enough for the bar to move and the system not to think the game
/// stuck.
const FRAME: Duration = Duration::from_millis(80);
const FEWEST_STEPS: u32 = 30;
const MOST_STEPS: u32 = 3000;
/// Frames without a step played after which it is given up.
const STALLED: u32 = 240;
/// Frames the cover stays once the run is there, for what the last steps
/// asked for to pass unheard and the view to settle.
const SETTLE: u32 = 12;
/// Steps of fighting after which the run is kept again (15 seconds of them): a
/// page loaded anew, a crash or a dead battery gives no warning.
const KEEP_EVERY: u64 = 15 * 60;
/// A longer run is a longer text to write, so it is kept again only once this
/// share of it is new (from four minutes on that is the longer wait).
const KEEP_SHARE: u64 = 16;

pub struct ResumePlugin;

impl Plugin for ResumePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunScrolls>()
            .add_message::<WindowFocused>()
            .add_message::<WindowOccluded>()
            .add_message::<AppLifecycle>()
            .add_systems(
                RunFixedMainLoop,
                catch_up
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                    .run_if(resource_exists::<Resuming>),
            )
            // Wherever the fight stops, and as a revive is paid.
            .add_systems(OnEnter(RunPhase::Paused), keep_run)
            .add_systems(OnEnter(RunPhase::ChoosingBoon), keep_run)
            .add_systems(OnEnter(RunPhase::Fallen), keep_run)
            .add_systems(OnExit(RunPhase::Fallen), keep_run)
            .add_systems(Last, keep_run.after(ExitSystems).run_if(may_be_going))
            .add_systems(Last, keep_run.after(ExitSystems).run_if(kept_long_ago))
            .add_systems(OnExit(GameState::InRun), forget_run);
        take_up(app.world_mut());
    }
}

/// A run on its way back.
#[derive(Resource)]
pub(crate) struct Resuming {
    run: Interrupted,
    /// The player's own profile, which a stand-in is in the place of.
    profile: Profile,
    /// Steps played a frame, as the device manages.
    chunk: u32,
    /// The steps and commands left at the last look, and the frames since
    /// they changed.
    left: (u64, usize),
    still: u32,
    /// Frames since it got there.
    settled: Option<u32>,
    /// It never will: the menus are on their way.
    lost: bool,
}

impl Resuming {
    pub(crate) fn profile(&self) -> &Profile {
        &self.profile
    }
}

/// Starts the kept run over, if there is one this build can go on with.
fn take_up(world: &mut World) {
    let Some(store) = world.get_resource::<ProfileStore>() else { return };
    let Some(text) = store.0.read(RUN_KEY).filter(|text| !text.is_empty()) else { return };
    let Some(mut run) = Interrupted::from_text(&text) else {
        warn!("the run kept can't be read");
        store.0.write(RUN_KEY, "");
        return;
    };
    if !run.fits(BUILD) {
        info!("the run kept is another build's, or never got there: paying its {} gold", run.owed());
        store.0.write(RUN_KEY, "");
        world.resource_mut::<PlayerProfile>().earn(run.owed());
        return;
    }
    // Counted before it starts, in case it is what closes the game.
    run.tries += 1;
    store.0.write(RUN_KEY, &run.to_text());

    let tuning = world.resource::<Tuning>().clone();
    let profile = world.resource::<PlayerProfile>().0.clone();
    crate::sim::prepare(&mut world.resource_mut::<PlayerProfile>(), &run.replay, &tuning);
    let mut queue = world.resource_mut::<CommandQueue>();
    queue.push_back(Command::StartRun { seed: Some(run.replay.seed) });
    queue.extend(run.replay.commands.iter().copied());
    // Stops it right after its last step.
    queue.push_back(Command::Pause);
    // A step's systems are tiny: waking other threads for each costs far
    // more than it saves (see `headless_gameplay`).
    let mut schedules = world.resource_mut::<Schedules>();
    let labels = (FixedFirst, FixedPreUpdate, FixedUpdate, FixedPostUpdate, FixedLast);
    schedules.entry(labels.0).set_executor(SingleThreadedExecutor::new());
    schedules.entry(labels.1).set_executor(SingleThreadedExecutor::new());
    schedules.entry(labels.2).set_executor(SingleThreadedExecutor::new());
    schedules.entry(labels.3).set_executor(SingleThreadedExecutor::new());
    schedules.entry(labels.4).set_executor(SingleThreadedExecutor::new());
    world.insert_resource(CatchingUp::default());
    world.insert_resource(Resuming {
        run,
        profile,
        chunk: FEWEST_STEPS,
        left: (u64::MAX, 0),
        still: 0,
        settled: None,
        lost: false,
    });
}

/// Plays the next steps over, and sees when the run is there.
fn catch_up(world: &mut World) {
    // Nobody can see what they would press.
    *world.resource_mut::<MenuInput>() = MenuInput::default();
    let state = *world.resource::<State<GameState>>().get();
    let phase = world.get_resource::<State<RunPhase>>().map(|phase| *phase.get());
    let steps = world.resource::<RunRecording>().steps();
    let queue = world.resource::<CommandQueue>();
    let waiting = queue.len();
    let playing = queue.iter().any(|command| tick_count(command) > 0);
    let last_frame = world.resource::<Time<Real>>().delta();

    let mut resuming = world.resource_mut::<Resuming>();
    if resuming.lost {
        if state == GameState::MainMenu {
            let_go(world);
        } else {
            // Asked again, as the run may have asked for its own end since.
            world.resource_mut::<NextState<GameState>>().set(GameState::MainMenu);
        }
        return;
    }
    if let Some(frames) = &mut resuming.settled {
        *frames += 1;
        if *frames >= SETTLE {
            world.remove_resource::<Resuming>();
            world.remove_resource::<CatchingUp>();
            keep_run(world);
        }
        return;
    }
    // Before the run is entered, the last one's steps are still counted.
    let (steps, total) =
        (if state == GameState::InRun { steps } else { 0 }, resuming.run.replay.steps.max(1));
    let left = (total.saturating_sub(steps), waiting);
    resuming.still = if left == resuming.left { resuming.still + 1 } else { 0 };
    resuming.left = left;
    let there = state == GameState::InRun
        && !playing
        && match phase {
            Some(RunPhase::Paused) => true,
            // Only the pause is left, which waits for the fight.
            Some(RunPhase::ChoosingBoon | RunPhase::Fallen) => waiting <= 1,
            _ => false,
        };
    if there && steps == total {
        resuming.settled = Some(0);
        arrive(world);
        return;
    }
    // It ended, stopped short of where it was, or got stuck.
    if there || matches!(state, GameState::GameOver | GameState::Victory) || resuming.still >= STALLED {
        // Behind the cover and on the stand-in till the menus are there, so
        // an end it came to on the way gives the player nothing.
        resuming.lost = true;
        world.resource_mut::<CommandQueue>().clear();
        world.resource_mut::<NextState<GameState>>().set(GameState::MainMenu);
        return;
    }
    // More steps while frames are short, fewer when they get long.
    if last_frame < FRAME * 3 / 4 {
        resuming.chunk = (resuming.chunk * 3 / 2).min(MOST_STEPS);
    } else if last_frame > FRAME * 5 / 4 {
        resuming.chunk = (resuming.chunk * 2 / 3).max(FEWEST_STEPS);
    }
    let chunk = resuming.chunk;
    if state == GameState::InRun {
        let mut time = world.resource_mut::<Time<Fixed>>();
        let step = time.timestep();
        time.accumulate_overstep(step * chunk);
    }
    world.resource_mut::<CatchingUp>().done = steps as f32 / total as f32;
}

/// The run is where it was: the player's own profile takes its place again.
fn arrive(world: &mut World) {
    world.resource_mut::<CommandQueue>().clear();
    // Whatever the last frame's steps left over would play on.
    let mut time = world.resource_mut::<Time<Fixed>>();
    let left = time.overstep();
    time.discard_overstep(left);
    let hash = format!("{:016x}", crate::sim::state_hash(world));
    let resuming = world.resource::<Resuming>();
    let (recorded, steps) = (resuming.run.replay.hash.clone(), resuming.run.replay.steps);
    if recorded.as_ref() == Some(&hash) {
        info!("Back in the run after {steps} steps");
    } else {
        // Still a run, and a fair one, only not quite the same.
        warn!("Back in the run after {steps} steps, but it came out as {hash}, not {recorded:?}");
    }
    let (profile, scrolls) = (
        resuming.profile.clone(),
        RunScrolls { found: resuming.run.scrolls.clone(), spare_gold: resuming.run.spare_gold },
    );
    let settings = world.resource::<PlayerProfile>().settings;
    // What the game itself set meanwhile (the graphics it finds the device can do) stays.
    world.resource_mut::<PlayerProfile>().0 = Profile { settings, ..profile };
    world.insert_resource(scrolls);
    if let Some(mut shake) = world.get_resource_mut::<ScreenShake>() {
        *shake = ScreenShake::default();
    }
    world.resource_mut::<CatchingUp>().done = 1.0;
}

/// The run can't be brought back: its gold is paid and the game opens as ever.
fn let_go(world: &mut World) {
    let Some(resuming) = world.remove_resource::<Resuming>() else { return };
    warn!("the run kept did not get there: paying its {} gold", resuming.run.owed());
    let mut profile = resuming.profile;
    profile.earn(resuming.run.owed());
    world.resource_mut::<PlayerProfile>().0 = profile;
    world.remove_resource::<CatchingUp>();
    forget_run(world);
    // Entered while the run was still on its way, the menus opened nothing.
    world.resource_mut::<NextState<GameState>>().set(GameState::MainMenu);
}

/// Whether the game may not get another frame.
fn may_be_going(
    mut exit: MessageReader<AppExit>,
    mut focus: MessageReader<WindowFocused>,
    mut occlusion: MessageReader<WindowOccluded>,
    mut lifecycle: MessageReader<AppLifecycle>,
) -> bool {
    // Read them all, so none is left over for a later frame.
    let exiting = exit.read().count() > 0;
    let lost_focus = focus.read().filter(|event| !event.focused).count() > 0;
    let hidden = occlusion.read().filter(|event| event.occluded).count() > 0;
    let suspending = lifecycle.read().filter(|event| matches!(event, AppLifecycle::WillSuspend)).count() > 0;
    exiting || lost_focus || hidden || suspending
}

/// Whether the fight has gone on for a while since this last said so.
fn kept_long_ago(recording: Res<RunRecording>, mut kept: Local<u64>) -> bool {
    let steps = recording.steps();
    if steps < *kept {
        // Another run.
        *kept = 0;
    }
    let due = steps >= *kept + KEEP_EVERY.max(steps / KEEP_SHARE);
    if due {
        *kept = steps;
    }
    due
}

/// Keeps the run under way as it is now.
fn keep_run(world: &mut World) {
    let in_run = *world.resource::<State<GameState>>().get() == GameState::InRun;
    if in_run && !matches!(world.resource::<NextState<GameState>>(), NextState::Unchanged) {
        // It has ended in this very frame, and is paid: kept, it would be paid again.
        forget_run(world);
        return;
    }
    // A recording out of room stops short of now: the run stays kept as it
    // was when it was last whole.
    let recording = world.resource::<RunRecording>();
    if !in_run
        || recording.steps() == 0
        || recording.is_full()
        || world.contains_resource::<CatchingUp>()
        || !world.contains_resource::<ProfileStore>()
    {
        return;
    }
    let hash = crate::sim::state_hash(world);
    let (stats, profile) = (world.resource::<RunStats>(), world.resource::<PlayerProfile>());
    let bonus =
        crate::session::run_bonus_percent(profile, world.resource::<HeroState>(), world.resource::<Tuning>());
    let scrolls = world.resource::<RunScrolls>();
    let run = Interrupted {
        build: BUILD.to_owned(),
        tries: 0,
        payout: stats.payout(stats.cleared, bonus).total(),
        scrolls: scrolls.found.clone(),
        spare_gold: scrolls.spare_gold,
        replay: world.resource::<RunRecording>().replay_to_save(hash),
    };
    write(world, &run.to_text());
}

/// The run is over. Its end is in the profile, which is saved first: closed
/// between the two, the game would play the end again rather than lose it.
fn forget_run(world: &mut World) {
    if world.contains_resource::<CatchingUp>() {
        return;
    }
    if let Some(store) = world.get_resource::<ProfileStore>() {
        store.save(world.resource::<PlayerProfile>());
    }
    write(world, "");
}

fn write(world: &World, text: &str) {
    if let Some(store) = world.get_resource::<ProfileStore>() {
        store.0.write(RUN_KEY, text);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use emberbound_core::ActorKind;
    use emberbound_domain::command::Intent;
    use emberbound_domain::math;
    use emberbound_domain::potions::PotionId;
    use emberbound_domain::profile::{Loadout, RealmId};

    use super::*;
    use crate::profile::KeyValueStore;
    use crate::sim::state_hash;

    /// What a device keeps while the game is closed.
    #[derive(Clone, Default)]
    struct Device(Arc<Mutex<HashMap<String, String>>>);

    impl KeyValueStore for Device {
        fn read(&self, key: &str) -> Option<String> {
            self.0.lock().unwrap().get(key).cloned()
        }

        fn write(&self, key: &str, text: &str) {
            self.0.lock().unwrap().insert(key.to_owned(), text.to_owned());
        }
    }

    impl Device {
        fn run(&self) -> Option<Interrupted> {
            self.read(RUN_KEY).and_then(|text| Interrupted::from_text(&text))
        }

        fn profile(&self) -> Profile {
            Profile::from_text(&self.read("emberbound.profile").unwrap_or_default())
        }
    }

    /// The game opened on `device`, without its window.
    fn open(device: &Device) -> App {
        let mut app = crate::headless_gameplay();
        app.insert_resource(ProfileStore(Box::new(device.clone()))).add_plugins((
            crate::profile::ProfilePlugin,
            crate::scrolls::ScrollsPlugin,
            crate::gear_drops::GearDropsPlugin,
            crate::achievements::AchievementsPlugin,
            ResumePlugin,
        ));
        app
    }

    fn at(app: &App) -> (GameState, Option<RunPhase>) {
        let phase = app.world().get_resource::<State<RunPhase>>().map(|phase| *phase.get());
        (*app.world().resource::<State<GameState>>().get(), phase)
    }

    fn start(app: &mut App, seed: u64) {
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(seed) });
        while at(app).0 != GameState::InRun {
            app.update();
        }
    }

    /// Plays on for `frames`, circling about, picking every kut.
    fn play(app: &mut App, frames: std::ops::Range<usize>) {
        for frame in frames {
            let turn = frame as f32 * 0.03;
            let phase = at(app).1;
            let mut queue = app.world_mut().resource_mut::<CommandQueue>();
            queue.set_live(Intent {
                movement: (math::cos(turn), math::sin(turn)),
                attack: true,
                dash: frame % 90 == 0,
                aim: (frame % 3 == 0).then_some((math::sin(turn), math::cos(turn))),
            });
            if frame % 300 == 10 {
                queue.extend([Command::SpawnHorde { count: 12 }, Command::Heal]);
            }
            if phase == Some(RunPhase::ChoosingBoon) && queue.is_empty() {
                queue.push_back(Command::ChooseBoon { index: frame % 3 });
            }
            app.update();
        }
    }

    /// Plays until `phase`.
    fn play_until(app: &mut App, phase: RunPhase) {
        for frame in 0..20_000 {
            if at(app).1 == Some(phase) {
                return;
            }
            play(app, frame..frame + 1);
        }
        panic!("never {phase:?}");
    }

    /// Plays on until the fight is on, if a kut is offered.
    fn play_until_fighting(app: &mut App) {
        while at(app).1 != Some(RunPhase::Fighting) {
            play(app, 4000..4001);
        }
    }

    /// The system takes the game away: it hears it is hidden, and no more.
    fn close(mut app: App) {
        app.world_mut().write_message(AppLifecycle::WillSuspend);
        // No step: the run is kept as it was.
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        app.update();
    }

    /// Lets the game bring the run back. Whether it did.
    fn wait(app: &mut App) -> bool {
        for _ in 0..5_000 {
            app.update();
            if !app.world().contains_resource::<CatchingUp>() {
                return at(app).0 == GameState::InRun;
            }
        }
        panic!("still catching up");
    }

    #[test]
    fn a_run_goes_on_exactly_where_the_game_was_closed() {
        let device = Device::default();
        let mut app = open(&device);
        start(&mut app, 21);
        play(&mut app, 0..4000);
        play_until_fighting(&mut app);
        let there = state_hash(app.world_mut());
        close(app);
        let kept = device.run().expect("the run is kept");
        assert!(kept.replay.steps > 3000 && kept.payout > 0, "{} steps", kept.replay.steps);

        let mut back = open(&device);
        assert!(wait(&mut back));
        assert_eq!(at(&back).1, Some(RunPhase::Paused), "it waits for the player");
        assert_eq!(format!("{:016x}", state_hash(back.world_mut())), format!("{there:016x}"));

        // And it plays on as it would have: the same as one never closed.
        let mut whole = open(&Device::default());
        start(&mut whole, 21);
        play(&mut whole, 0..4000);
        play_until_fighting(&mut whole);
        back.world_mut().resource_mut::<CommandQueue>().push_back(Command::Resume);
        while at(&back).1 != Some(RunPhase::Fighting) {
            back.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::ZERO));
            back.update();
        }
        let step = back.world().resource::<Time<Fixed>>().timestep();
        back.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step));
        for app in [&mut back, &mut whole] {
            let until = app.world().resource::<RunRecording>().steps() + 1500;
            let mut frame = 5000;
            while app.world().resource::<RunRecording>().steps() < until {
                // By the step, as the two need not share their frames.
                let step = app.world().resource::<RunRecording>().steps() as usize;
                play(app, step..step + 1);
                frame += 1;
                assert!(frame < 20_000, "stuck");
            }
        }
        assert_eq!(state_hash(back.world_mut()), state_hash(whole.world_mut()));

        // Closed again, it is one whole recording still.
        close(back);
        assert_eq!(device.run().unwrap().replay.steps, kept.replay.steps + 1500);
        let mut again = open(&device);
        assert!(wait(&mut again));
        assert_eq!(state_hash(again.world_mut()), state_hash(whole.world_mut()));
    }

    /// A page loaded anew says nothing first: the run is kept as it goes.
    #[test]
    fn a_run_closed_without_a_word_loses_only_its_last_moments() {
        let device = Device::default();
        let mut app = open(&device);
        start(&mut app, 5);
        let (mut steps, mut kept, mut kept_in_the_fight) = (0, 0, 0);
        for frame in 0..4000 {
            let phase = at(&app).1;
            let mut queue = app.world_mut().resource_mut::<CommandQueue>();
            if queue.is_empty() {
                match phase {
                    Some(RunPhase::ChoosingBoon) => queue.push_back(Command::ChooseBoon { index: 0 }),
                    Some(RunPhase::Fighting) if frame % 10 == 0 => queue.push_back(Command::Heal),
                    _ => {}
                }
            }
            app.update();
            steps = app.world().resource::<RunRecording>().steps();
            let now = device.run().map_or(0, |run| run.replay.steps);
            if now > kept && at(&app).1 == Some(RunPhase::Fighting) {
                kept_in_the_fight += 1;
            }
            kept = now;
            assert!(steps - kept <= KEEP_EVERY, "at {steps} steps only {kept} are kept");
            if steps > 2 * KEEP_EVERY + 60 {
                break;
            }
        }
        assert!(steps > 2 * KEEP_EVERY, "it played on: {steps}");
        assert!(kept_in_the_fight > 0, "kept with nothing to stop the fight");
        drop(app);
        assert!(wait(&mut open(&device)), "it goes on from there");
    }

    #[test]
    fn a_kut_to_pick_is_still_to_pick() {
        let device = Device::default();
        let mut app = open(&device);
        start(&mut app, 5);
        play_until(&mut app, RunPhase::ChoosingBoon);
        let offer = app.world().resource::<emberbound_core::BoonOffer>().0.clone();
        // Nothing tells the game: it was kept as the offer came.
        drop(app);
        let mut back = open(&device);
        assert!(wait(&mut back));
        assert_eq!(at(&back).1, Some(RunPhase::ChoosingBoon));
        assert_eq!(back.world().resource::<emberbound_core::BoonOffer>().0, offer);
        assert!(back.world().resource::<CommandQueue>().is_empty(), "no pause comes after the pick");
    }

    #[test]
    fn the_player_keeps_what_the_run_gave_and_pays_nothing_twice() {
        let device = Device::default();
        let mut app = open(&device);
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            profile.gold = 10_000;
            profile.satchel.add(PotionId::ALL[0], 9);
            profile.satchel.add(PotionId::ALL[0], 9);
            profile.satchel.set_belt(0, Some(PotionId::ALL[0]));
        }
        start(&mut app, 8);
        play(&mut app, 0..300);
        app.world_mut().write_message(emberbound_core::ScrollPickedUp { position: Vec2::ZERO });
        play(&mut app, 300..320);
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::SetHealth { value: 1.0 });
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Hurt { amount: 500.0 });
        for _ in 0..600 {
            app.update();
            if at(&app).1 == Some(RunPhase::Fallen) {
                break;
            }
        }
        assert_eq!(at(&app).1, Some(RunPhase::Fallen), "the fall is offered the revive");
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Revive);
        play(&mut app, 320..420);
        let own = app.world().resource::<PlayerProfile>().0.clone();
        assert!(own.gold < 10_000, "the revive was paid");
        let scrolls = app.world().resource::<RunScrolls>().clone();
        assert_eq!(scrolls.found.len(), 1);
        close(app);

        let mut back = open(&device);
        assert!(wait(&mut back));
        assert_eq!(back.world().resource::<PlayerProfile>().0, own);
        assert_eq!(*back.world().resource::<RunScrolls>(), scrolls);
        assert_eq!(device.profile(), own, "nor is the stand-in ever saved");

        // Left, it ends and pays as any run, once.
        back.world_mut().resource_mut::<CommandQueue>().push_back(Command::LeaveRun);
        for _ in 0..60 {
            back.update();
        }
        assert_eq!(at(&back).0, GameState::GameOver);
        assert_eq!(device.run(), None, "nothing is left to go on with");
        assert_eq!(device.profile().stats.runs, own.stats.runs + 1);
        drop(back);
        let mut after = open(&device);
        after.update();
        assert!(!after.world().contains_resource::<CatchingUp>());
    }

    #[test]
    fn a_run_that_cant_be_brought_back_pays_its_gold() {
        let device = Device::default();
        let mut app = open(&device);
        start(&mut app, 3);
        play(&mut app, 0..900);
        close(app);
        let kept = Interrupted { spare_gold: 60, ..device.run().unwrap() };
        assert!(kept.payout > 0);
        let gold = device.profile().gold;

        // Another build's.
        let other = Device(Arc::new(Mutex::new(device.0.lock().unwrap().clone())));
        other.write(RUN_KEY, &Interrupted { build: "another".into(), ..kept.clone() }.to_text());
        let mut app = open(&other);
        app.update();
        assert_eq!(at(&app).0, GameState::MainMenu);
        assert_eq!(app.world().resource::<PlayerProfile>().gold, gold + kept.payout + 60);
        assert_eq!(other.run(), None);

        // One that stops short, and one that ends on the way.
        let short = vec![Command::Hold { intent: Intent::default(), ticks: 100 }];
        for commands in [short, vec![Command::Pause, Command::LeaveRun]] {
            let lost_on = Device(Arc::new(Mutex::new(device.0.lock().unwrap().clone())));
            let mut lost = kept.clone();
            lost.replay.commands = commands;
            lost_on.write(RUN_KEY, &lost.to_text());
            let mut app = open(&lost_on);
            // The menus open only once no run is on its way.
            #[derive(Resource, Default)]
            struct Opened(u32);
            app.init_resource::<Opened>().add_systems(
                OnEnter(GameState::MainMenu),
                (|mut opened: ResMut<Opened>| opened.0 += 1).run_if(not(resource_exists::<CatchingUp>)),
            );
            wait(&mut app);
            for _ in 0..3 {
                app.update();
            }
            assert_eq!(at(&app).0, GameState::MainMenu);
            assert_eq!(app.world().resource::<PlayerProfile>().gold, gold + kept.payout + 60);
            assert_eq!(app.world().resource::<Opened>().0, 1, "the player is not left in the dark");
            assert_eq!(lost_on.run(), None);
            assert_eq!(lost_on.profile().gold, gold + kept.payout + 60, "saved before it is forgotten");
        }
    }

    /// Ending as it plays over, a run gives the player no gear, no feats and
    /// no scrolls, only what it had earned.
    #[test]
    fn a_run_that_ends_as_it_plays_over_gives_its_gold_alone() {
        let device = Device::default();
        let mut app = open(&device);
        start(&mut app, 21);
        play(&mut app, 0..600);
        close(app);
        let own = device.profile();
        let mut kept = device.run().unwrap();
        kept.replay.commands.extend([
            Command::SetHealth { value: 1.0 },
            Command::Hurt { amount: 500.0 },
            Command::GiveUp,
            Command::Hold { intent: Intent::default(), ticks: 1200 },
        ]);
        kept.replay.steps += 1200;
        device.write(RUN_KEY, &kept.to_text());
        let mut back = open(&device);
        // Any run's end finds an item here.
        let drops = &mut back.world_mut().resource_mut::<Tuning>().gear.drops;
        (drops.min_seconds, drops.chance) = (0.0, 1.0);
        let mut ended = false;
        while back.world().contains_resource::<CatchingUp>() {
            back.update();
            ended |= at(&back).0 == GameState::GameOver;
        }
        assert!(ended, "it came to its end on the way");
        for _ in 0..5 {
            back.update();
        }
        let mut paid = own;
        paid.earn(kept.owed());
        assert_eq!(back.world().resource::<PlayerProfile>().0, paid);
    }

    /// Hidden in the very frame its end is paid, a run is not kept as well.
    #[test]
    fn a_run_just_ended_is_not_kept() {
        let device = Device::default();
        let mut app = open(&device);
        start(&mut app, 3);
        play(&mut app, 0..300);
        app.world_mut().write_message(AppLifecycle::WillSuspend);
        app.update();
        assert!(device.run().is_some());
        app.world_mut().write_message(AppLifecycle::WillSuspend);
        app.add_systems(PostUpdate, |mut next: ResMut<NextState<GameState>>| next.set(GameState::GameOver));
        app.update();
        assert_eq!(at(&app).0, GameState::InRun, "the end is only asked for");
        assert_eq!(device.run(), None);
    }

    /// Many steps to a frame, a hit still counts from when it came.
    #[test]
    fn feats_keep_their_time_however_long_the_frames() {
        let hit_at = |steps: u32| {
            let mut app = open(&Device::default());
            start(&mut app, 3);
            let step = app.world().resource::<Time<Fixed>>().timestep();
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step * steps));
            let mut queue = app.world_mut().resource_mut::<CommandQueue>();
            queue.push_back(Command::Hold { intent: Intent::default(), ticks: 30 });
            queue.push_back(Command::Hurt { amount: 1.0 });
            queue.push_back(Command::Hold { intent: Intent::default(), ticks: 90 });
            for _ in 0..(130 / steps).max(3) {
                app.update();
            }
            crate::achievements::last_hit_at(app.world())
        };
        let one = hit_at(1).expect("the hero was hit");
        assert_eq!(hit_at(12), Some(one));
        assert!(one < 1.0, "{one}");
    }

    #[test]
    fn a_run_that_closes_the_game_is_not_tried_for_ever() {
        let device = Device::default();
        let mut app = open(&device);
        start(&mut app, 3);
        play(&mut app, 0..200);
        close(app);
        for _ in 0..emberbound_domain::interrupted::MOST_TRIES {
            assert!(open(&device).world().contains_resource::<CatchingUp>());
        }
        assert!(!open(&device).world().contains_resource::<CatchingUp>());
    }

    #[test]
    fn a_feat_begun_before_the_close_counts_after_it() {
        let device = Device::default();
        let mut app = open(&device);
        start(&mut app, 21);
        play(&mut app, 0..600);
        close(app);
        let mut back = open(&device);
        assert!(wait(&mut back));
        let stats = back.world().resource::<RunStats>();
        assert!(stats.kills > 0 && stats.elapsed > 5.0, "{:?}", ActorKind::Hero);
    }

    /// Nothing but its number: an entity more in the world.
    #[derive(Resource)]
    struct Another<const N: usize>;

    /// A run must come out the same whatever else is in the world, or a
    /// recording is worth nothing: the app the run is played over in need not
    /// hold its entities in the same order.
    #[test]
    fn a_run_does_not_hang_on_the_order_of_its_entities() {
        std::thread::scope(|scope| {
            for (index, realm) in RealmId::ALL.iter().enumerate() {
                scope.spawn(move || {
                    let run = |more: bool| {
                        let mut app = crate::headless_gameplay();
                        if more {
                            app.insert_resource(Another::<1>).insert_resource(Another::<2>);
                        }
                        let loadout = Loadout { realm: *realm, ..Loadout::default() };
                        let unlock = app.world().resource::<Tuning>().realms.objectives_to_unlock;
                        app.world_mut().resource_mut::<PlayerProfile>().own_and_select(loadout, unlock);
                        start(&mut app, 5 + index as u64);
                        app
                    };
                    let (mut one, mut other) = (run(false), run(true));
                    for frame in 0..1500 {
                        play(&mut one, frame..frame + 1);
                        play(&mut other, frame..frame + 1);
                        let same = state_hash(one.world_mut()) == state_hash(other.world_mut());
                        assert!(same, "{realm:?}: not the same from frame {frame}");
                    }
                });
            }
        });
    }
}
