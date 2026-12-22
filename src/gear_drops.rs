//! Gear drops (#139), as the app finds them: when a run ends, a frame
//! system weighs what it did ([`RunResult`]: time, elder dragons,
//! objectives, a clear) with the gear table's drop rules
//! (`Tuning::gear`, [`emberbound_domain::gear::GearTable::roll_drops`]),
//! keeps the items in the profile with what the hero gathered in the field
//! (#422; a copy past the stack becomes gold, and the pity count is saved
//! with it), tells analytics, and lists them for the end
//! screen ([`RunGear`]).
//!
//! Like achievements, this is presentation and profile only: it runs in
//! `Update` after the run is over, never in the gameplay step, and draws
//! from a random source of its own, seeded from the run's seed, never from
//! [`GameRng`]'s stream. So runs, replays and `sim` hashes are unchanged,
//! and the same seed and run always find the same items. Nothing is added
//! to the headless gameplay.

use bevy::prelude::*;
use emberbound_core::{
    AnalyticsSink, GameRng, GameState, PlayerProfile, RunFinds, RunGear, RunSeed, RunStats, Tuning,
};
use emberbound_domain::analytics::GameEvent;
use emberbound_domain::gear::{Found, RunResult};

/// Mixed into the run's seed for the drops' own random source.
const DROP_SALT: u64 = 0x6EA2_D509_7139_0000;

pub struct GearDropsPlugin;

impl Plugin for GearDropsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunGear>().add_systems(Update, drop_gear);
    }
}

/// What the run that just ended did, as the drop rules weigh it.
pub(crate) fn run_result(stats: &RunStats, cleared: bool) -> RunResult {
    RunResult {
        seconds: stats.elapsed,
        dragons_slain: stats.dragons_slain,
        objectives_done: stats.objectives.completed(),
        objectives_total: stats.objectives.0.len() as u32,
        cleared,
    }
}

/// The random source a run's drops draw from.
pub(crate) fn drop_rng(seed: u64) -> GameRng {
    GameRng::new(seed ^ DROP_SALT)
}

/// Tells analytics about each item found.
pub(crate) fn report(found: &[Found], analytics: &mut AnalyticsSink) {
    for found in found {
        analytics.0.record(&GameEvent::GearFound {
            item: found.item,
            rarity: found.rarity,
            duplicate: found.duplicate_gold.is_some(),
        });
    }
}

/// Starts each run's list empty, and rolls the drops once, on the frame a
/// run is seen to have ended (on its end screen). A run left for the menus
/// finds nothing.
pub(crate) fn drop_gear(
    state: Res<State<GameState>>,
    tuning: Res<Tuning>,
    stats: Res<RunStats>,
    seed: Res<RunSeed>,
    mut profile: ResMut<PlayerProfile>,
    mut this_run: ResMut<RunGear>,
    mut analytics: ResMut<AnalyticsSink>,
    mut watching: Local<bool>,
    finds: Res<RunFinds>,
) {
    let cleared = match state.get() {
        GameState::InRun => {
            if !*watching {
                *watching = true;
                this_run.0.clear();
            }
            return;
        }
        GameState::Victory => true,
        GameState::GameOver => false,
        _ => {
            *watching = false;
            return;
        }
    };
    if !std::mem::take(&mut *watching) {
        return;
    }
    let table = &tuning.gear;
    // What the hero gathered in the field (#422) is banked first; an Epic
    // or better among it ends the dry spell the pity counts.
    let mut found: Vec<Found> = finds.0.iter().map(|&item| profile.find_gear(item, table)).collect();
    let sold: u64 = found.iter().filter_map(|found| found.duplicate_gold).sum();
    profile.gold = profile.gold.saturating_add(sold);
    let lucky = found.iter().any(|found| found.rarity >= emberbound_domain::gear::Rarity::Epic);
    let pity = if lucky { 0 } else { profile.gear_pity };
    let drops = table.roll_drops(&run_result(&stats, cleared), pity, &mut drop_rng(seed.current));
    found.extend(profile.receive_drops(&drops, table));
    if lucky {
        // The dry spell ended in the field, as if the roll had found it.
        profile.gear_pity = 0;
    }
    for found in &found {
        info!("Gear found: {} ({:?})", found.item.slug(), found.rarity);
    }
    report(&found, &mut analytics);
    this_run.0.extend(found);
}

#[cfg(test)]
mod tests {
    use emberbound_core::CommandQueue;
    use emberbound_domain::command::Command;
    use emberbound_domain::gear::{GearId, GearTable, Rarity};
    use emberbound_domain::profile::Profile;

    use super::*;

    /// Every event recorded.
    #[derive(Clone, Default)]
    struct Recorder(std::sync::Arc<std::sync::Mutex<Vec<GameEvent>>>);

    impl emberbound_domain::analytics::Analytics for Recorder {
        fn record(&mut self, event: &GameEvent) {
            self.0.lock().unwrap().push(event.clone());
        }
    }

    /// The headless gameplay (no window, renderer or audio) with gear drops.
    fn app(recorder: &Recorder) -> App {
        let mut app = crate::headless_gameplay();
        app.insert_resource(AnalyticsSink(Box::new(recorder.clone()))).add_plugins(GearDropsPlugin);
        app.update();
        app
    }

    fn state(app: &App) -> GameState {
        *app.world().resource::<State<GameState>>().get()
    }

    fn start_run(app: &mut App, seed: u64) {
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(seed) });
        for _ in 0..10 {
            app.update();
            if state(app) == GameState::InRun {
                app.update();
                return;
            }
        }
        panic!("the run never started");
    }

    /// Plays a run from `seed` to `seconds` (set straight on the run's
    /// clock) with `dragons` elder dragons counted slain, then has the hero
    /// fall, and gives what the end screen lists.
    fn fall_after(app: &mut App, seed: u64, seconds: f32, dragons: u32) -> Vec<Found> {
        start_run(app, seed);
        {
            let mut stats = app.world_mut().resource_mut::<RunStats>();
            stats.elapsed = seconds;
            stats.dragons_slain = dragons;
        }
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Hurt { amount: 100_000.0 });
        for _ in 0..300 {
            app.update();
            if state(app) == GameState::GameOver {
                app.update();
                return app.world().resource::<RunGear>().0.clone();
            }
        }
        panic!("the hero never fell");
    }

    /// Drop rules that always find an item, so a test doesn't hang on luck.
    fn generous(app: &mut App) {
        app.world_mut().resource_mut::<Tuning>().gear.drops.chance = 1.0;
    }

    #[test]
    fn a_long_run_finds_an_item_keeps_it_and_lists_it() {
        let recorder = Recorder::default();
        let mut app = app(&recorder);
        generous(&mut app);
        let found = fall_after(&mut app, 4, 400.0, 1);
        assert!(!found.is_empty());
        let profile = app.world().resource::<PlayerProfile>();
        for found in &found {
            assert!(profile.owns_gear(found.item));
        }
        let events = recorder.0.lock().unwrap().clone();
        let reported: Vec<_> = events.iter().filter(|event| event.name() == "gear_found").collect();
        assert_eq!(reported.len(), found.len());
        // Saved with the profile, like any other change.
        let saved = Profile::from_text(&profile.to_text());
        assert_eq!(saved.owned_gear, profile.owned_gear);
        assert_eq!(saved.gear_pity, profile.gear_pity);

        // A new run starts its list empty.
        start_run(&mut app, 5);
        assert!(app.world().resource::<RunGear>().0.is_empty());
    }

    #[test]
    fn a_death_in_the_first_minute_finds_nothing() {
        let recorder = Recorder::default();
        let mut app = app(&recorder);
        generous(&mut app);
        assert!(fall_after(&mut app, 4, 30.0, 0).is_empty());
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.owned_gear.is_empty());
        assert_eq!(profile.gear_pity, 0, "a quick death isn't counted towards the pity either");
    }

    /// The same seed and run find the same items, whatever was played
    /// before, and as the domain's pure roll says.
    #[test]
    fn the_same_seed_and_run_find_the_same_items() {
        let mut found = Vec::new();
        for _ in 0..2 {
            let mut app = app(&Recorder::default());
            generous(&mut app);
            found.push(fall_after(&mut app, 11, 650.0, 2));
        }
        assert_eq!(found[0], found[1]);

        let mut table = GearTable::shipped();
        table.drops.chance = 1.0;
        let mut app = app(&Recorder::default());
        generous(&mut app);
        let listed = fall_after(&mut app, 11, 650.0, 2);
        let stats = app.world().resource::<RunStats>();
        let expected = table.roll_drops(&run_result(stats, false), 0, &mut drop_rng(11));
        assert_eq!(listed.iter().map(|found| found.item).collect::<Vec<_>>(), expected.items);
    }

    #[test]
    fn a_copy_past_a_full_stack_is_listed_and_paid_as_gold() {
        use emberbound_domain::gear::STACK_CAP;
        let mut app = app(&Recorder::default());
        generous(&mut app);
        // A full stack of every item, so whatever is found is sold.
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        for &item in GearId::ALL {
            profile.owned_gear.set(item, STACK_CAP);
        }
        let found = fall_after(&mut app, 4, 400.0, 1);
        assert!(!found.is_empty());
        let gold: u64 = found.iter().map(|found| found.duplicate_gold.unwrap()).sum();
        let profile = app.world().resource::<PlayerProfile>();
        assert_eq!(profile.gold, profile.stats.gold_earned + gold, "the run's pay, and the sold copies'");
        assert!(GearId::ALL.iter().all(|&item| profile.owned_gear.count(item) == STACK_CAP));
    }

    #[test]
    fn a_second_copy_found_is_kept() {
        let mut app = app(&Recorder::default());
        generous(&mut app);
        app.world_mut().resource_mut::<PlayerProfile>().owned_gear.extend(GearId::ALL.iter().copied());
        let found = fall_after(&mut app, 4, 400.0, 1);
        assert!(found.iter().all(|found| found.duplicate_gold.is_none()));
        let profile = app.world().resource::<PlayerProfile>();
        let item = found[0].item;
        assert!(profile.owned_gear.count(item) >= 2, "{item:?}");
    }

    #[test]
    fn gear_gathered_in_the_field_is_banked_when_the_run_ends() {
        let mut app = app(&Recorder::default());
        start_run(&mut app, 9);
        app.world_mut().resource_mut::<emberbound_core::RunFinds>().0.push(GearId::PhoenixAmulet);
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Hurt { amount: 100_000.0 });
        for _ in 0..300 {
            app.update();
            if state(&app) == GameState::GameOver {
                app.update();
                break;
            }
        }
        assert!(app.world().resource::<PlayerProfile>().owns_gear(GearId::PhoenixAmulet));
        assert_eq!(app.world().resource::<RunGear>().0[0].item, GearId::PhoenixAmulet, "listed first");
    }

    #[test]
    fn the_pity_count_carries_from_run_to_run() {
        let mut app = app(&Recorder::default());
        {
            let mut tuning = app.world_mut().resource_mut::<Tuning>();
            tuning.gear.drops.chance = 1.0;
            // Only commons, unless the pity steps in.
            tuning.gear.drops.weights.epic = 0.0;
            tuning.gear.drops.weights.legendary = 0.0;
            tuning.gear.drops.weights_per_minute = Default::default();
            tuning.gear.drops.weights_per_dragon = Default::default();
            tuning.gear.drops.pity_runs = 2;
        }
        let rarities = |found: Vec<Found>| found.into_iter().map(|found| found.rarity).collect::<Vec<_>>();
        assert!(rarities(fall_after(&mut app, 1, 120.0, 0)).iter().all(|&r| r < Rarity::Epic));
        assert_eq!(app.world().resource::<PlayerProfile>().gear_pity, 1);
        assert!(rarities(fall_after(&mut app, 2, 120.0, 0)).iter().all(|&r| r < Rarity::Epic));
        assert_eq!(app.world().resource::<PlayerProfile>().gear_pity, 2);
        assert!(rarities(fall_after(&mut app, 3, 120.0, 0))[0] >= Rarity::Epic, "the pity's item");
        assert_eq!(app.world().resource::<PlayerProfile>().gear_pity, 0);
    }

    #[test]
    fn a_run_left_for_the_menus_finds_nothing() {
        let mut app = app(&Recorder::default());
        generous(&mut app);
        start_run(&mut app, 4);
        app.world_mut().resource_mut::<RunStats>().elapsed = 400.0;
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::MainMenu);
        app.update();
        app.update();
        assert_eq!(state(&app), GameState::MainMenu);
        assert!(app.world().resource::<PlayerProfile>().owned_gear.is_empty());
    }
}
