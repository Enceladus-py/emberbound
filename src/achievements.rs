//! Achievements (#141), as the app tracks them: a frame system follows the
//! run (its stats, the hero, the hits and the dragons that fell) and the
//! profile, asks the table (`Tuning::achievements`) what is newly met, and
//! records each unlock in the profile, tells the platform
//! ([`PlatformAchievements`]) and analytics, and asks `ui` for a toast.
//! A run's end is seen on its end screen, whose list
//! ([`RunAchievements`]) it fills.
//!
//! Achievements are presentation and profile only: nothing here runs in
//! the gameplay step, draws from `GameRng` or registers anything with the
//! gameplay plugins, so runs, replays and `sim` hashes are unchanged. It
//! needs no window, renderer or audio either (the tests run it on the
//! headless gameplay). A reward is paid into the wallet when it can't touch
//! a run: at once from the menus, and when the run ends for what the run
//! unlocked (so a mid-run reward can't buy that run a revive). An item of
//! gear is given at once, even mid-run (it is worn from the next run on),
//! so it is saved with the profile straight away; a duplicate's gold waits
//! with the rest.

use std::collections::BTreeMap;

use bevy::prelude::*;
use emberbound_core::{
    AchievementUnlocked, ActorDied, ActorKind, AnalyticsSink, DamageApplied, GameState, HeroState,
    PlayerProfile, RunAchievements, RunGear, RunStats, Tuning,
};
use emberbound_domain::achievements::{AchievementId, RunFeats, Tracker};
use emberbound_domain::analytics::{GameEvent, RunOutcome};
use emberbound_domain::boons::Boon;
use emberbound_domain::ports::{Achievements, NoAchievements};

pub struct AchievementsPlugin;

impl Plugin for AchievementsPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<PlatformAchievements>() {
            app.insert_resource(PlatformAchievements::default());
        }
        app.init_resource::<Tracking>()
            .init_resource::<RunAchievements>()
            .init_resource::<RunGear>()
            .add_message::<AchievementUnlocked>()
            // After the drops, which start each run's list of gear empty.
            .add_systems(FixedPostUpdate, stamp)
            .add_systems(Update, track.after(crate::gear_drops::drop_gear).in_set(AchievementsTracked));
    }
}

/// Where achievements are checked and paid out each frame, for systems
/// that must see the gold after any reward.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct AchievementsTracked;

/// The platform's achievements (Google Play Games, Game Center: #143):
/// [`NoAchievements`] until a platform plugs one in.
#[derive(Resource)]
pub struct PlatformAchievements(pub Box<dyn Achievements + Send + Sync>);

impl Default for PlatformAchievements {
    fn default() -> Self {
        PlatformAchievements(Box::new(NoAchievements))
    }
}

/// The session's tracker, and the counters' progress last told the platform.
#[derive(Resource, Default)]
struct Tracking {
    tracker: Tracker,
    reported: BTreeMap<AchievementId, u64>,
    /// When this frame's last hit on the hero landed, and its first dragon
    /// fell, in seconds of the run.
    hit_at: Option<f32>,
    dragon_at: Option<f32>,
}

/// Notes when in the run a feat's moments come, step by step: a frame may
/// hold many steps, most of all while a run plays over (`crate::resume`).
fn stamp(
    stats: Res<RunStats>,
    mut hits: MessageReader<DamageApplied>,
    mut deaths: MessageReader<ActorDied>,
    mut tracking: ResMut<Tracking>,
) {
    if hits.read().any(|hit| hit.victim == ActorKind::Hero) {
        tracking.hit_at = Some(stats.elapsed);
    }
    if deaths.read().any(|death| matches!(death.kind, ActorKind::Dragon(_))) {
        tracking.dragon_at.get_or_insert(stats.elapsed);
    }
}

/// When the hero was last hit in the run under way.
#[cfg(test)]
pub(crate) fn last_hit_at(world: &World) -> Option<f32> {
    world.resource::<Tracking>().tracker.run().and_then(|run| run.last_hit_at)
}

/// What a frame's unlocks are told to.
struct Outlets<'a, 'w> {
    port: &'a mut PlatformAchievements,
    analytics: &'a mut AnalyticsSink,
    toasts: &'a mut MessageWriter<'w, AchievementUnlocked>,
}

impl Outlets<'_, '_> {
    fn unlocked(&mut self, ids: &[AchievementId], at_run_end: bool) {
        for &id in ids {
            info!("Achievement unlocked: {}", id.slug());
            self.port.0.unlock(id);
            self.analytics.record(GameEvent::AchievementUnlocked { id });
            self.toasts.write(AchievementUnlocked { id, at_run_end });
        }
    }
}

/// The gold the items of `found` already owned are worth.
fn duplicate_gold(found: &[emberbound_domain::gear::Found]) -> u64 {
    found.iter().filter_map(|found| found.duplicate_gold).fold(0, u64::saturating_add)
}

/// The run's feats as the run's state shows them now.
fn fill(feats: &mut RunFeats, stats: &RunStats, hero: &HeroState) {
    feats.seconds = stats.elapsed;
    feats.level = hero.progress.level();
    feats.kills = stats.kills;
    feats.dragons_slain = stats.dragons_slain;
    let held = || Boon::ALL.into_iter().filter(|&boon| hero.stats.stacks(boon) > 0);
    feats.boons_held = held().count() as u32;
    feats.cursed_boons = held().filter(|boon| boon.is_cursed()).count() as u32;
    feats.objectives_done = stats.objectives_done();
    feats.objectives_total = stats.objectives.0.len() as u32;
}

fn track(
    state: Res<State<GameState>>,
    tuning: Res<Tuning>,
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    mut hits: MessageReader<DamageApplied>,
    mut deaths: MessageReader<ActorDied>,
    mut profile: ResMut<PlayerProfile>,
    mut tracking: ResMut<Tracking>,
    mut this_run: ResMut<RunAchievements>,
    mut run_gear: ResMut<RunGear>,
    mut port: ResMut<PlatformAchievements>,
    mut analytics: ResMut<AnalyticsSink>,
    mut toasts: MessageWriter<AchievementUnlocked>,
    resuming: Option<Res<crate::resume::Resuming>>,
) {
    let (table, gear) = (&tuning.achievements, &tuning.gear);
    let Tracking { tracker, reported, hit_at, dragon_at } = &mut *tracking;
    let mut outlets = Outlets { port: &mut port, analytics: &mut analytics, toasts: &mut toasts };
    let in_run = *state.get() == GameState::InRun;
    if in_run && tracker.run().is_none() {
        // A run cut short plays over on a stand-in: the player's own counts it.
        let own = resuming.as_ref().map_or(&profile.0, |resuming| resuming.profile());
        tracker.start_run(hero.hero, hero.realm, own);
    }
    // Read every message, so none is left over for a later run.
    let hero_hit = hits.read().any(|hit| hit.victim == ActorKind::Hero);
    let dragon_fell = deaths.read().any(|death| matches!(death.kind, ActorKind::Dragon(_)));
    if let Some(feats) = tracker.run_mut() {
        fill(feats, &stats, &hero);
    }
    let (hit_at, dragon_at) = (hit_at.take(), dragon_at.take());
    if hero_hit {
        tracker.hero_hit(hit_at.unwrap_or(stats.elapsed));
    }
    if dragon_fell {
        tracker.dragon_slain(dragon_at.unwrap_or(stats.elapsed));
    }

    if resuming.is_some() {
        // Its feats are followed, but nothing unlocks for the stand-in.
        return;
    }

    let outcome = match state.get() {
        GameState::Victory => Some(RunOutcome::Victory),
        GameState::GameOver => Some(RunOutcome::Fallen),
        _ => None,
    };
    if tracker.run().is_some() && !in_run {
        // The run is over: on its end screen, or left for the menus.
        // The run's drops are already in the profile (`drop_gear` runs
        // first), so what they complete unlocks with the run's end.
        let mut ended = match outcome {
            Some(outcome) => tracker.end_run(outcome, table, gear, &mut profile),
            None => {
                tracker.abandon_run();
                Vec::new()
            }
        };
        let mut listed = tracker.this_run().to_vec();
        while !ended.is_empty() {
            outlets.unlocked(&ended, true);
            // What unlocked during the run was held back until now.
            table.pay(&ended, &mut profile);
            let found = table.give_gear(&ended, &mut profile, gear);
            profile.achievement_gold = profile.achievement_gold.saturating_add(duplicate_gold(&found));
            crate::gear_drops::report(&found, outlets.analytics);
            run_gear.0.extend(found);
            // An item a reward gave may complete a collection: it counts
            // with the run's end too. Nothing unlocks twice, so this ends.
            ended = tracker.observe(table, gear, &mut profile);
            listed.extend(&ended);
        }
        profile.release_achievement_gold();
        this_run.0 = listed;
    } else if !tracker.newly_met(table, gear, &profile).is_empty() {
        // Only touched when something unlocks, so the profile isn't saved
        // every frame. Gear found or worn from the menus (equipping, an
        // item given) is seen here too.
        let unlocked = tracker.observe(table, gear, &mut profile);
        outlets.unlocked(&unlocked, false);
        // Items are kept (and saved) at once: they only count from the next
        // run on.
        let found = table.give_gear(&unlocked, &mut profile, gear);
        crate::gear_drops::report(&found, outlets.analytics);
        if tracker.run().is_some() {
            this_run.0 = tracker.this_run().to_vec();
            // Held, and saved, until the run ends: never spent on this
            // run's revive, and not lost if the game closes mid-run.
            let held = table.gold(&unlocked).saturating_add(duplicate_gold(&found));
            profile.achievement_gold = profile.achievement_gold.saturating_add(held);
            run_gear.0.extend(found);
        } else {
            table.pay(&unlocked, &mut profile);
            profile.gold = profile.gold.saturating_add(duplicate_gold(&found));
        }
    } else if tracker.run().is_none() && !in_run && profile.achievement_gold > 0 {
        // Held from a run that never reached its end (the game closed).
        profile.release_achievement_gold();
    }
    if tracker.run().is_some() && this_run.0 != tracker.this_run() {
        // A new run: nothing unlocked in it yet.
        this_run.0 = tracker.this_run().to_vec();
    }

    if profile.is_changed() || tuning.is_changed() {
        for achievement in table.all() {
            if let Some((now, _)) = achievement.condition.progress(&profile)
                && reported.get(&achievement.id).copied().unwrap_or(0) != now
            {
                reported.insert(achievement.id, now);
                outlets.port.0.set_progress(achievement.id, now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use emberbound_core::CommandQueue;
    use emberbound_domain::command::Command;

    use super::*;

    /// A port that writes down every call.
    #[derive(Clone, Default)]
    struct Recorder(Arc<Mutex<Vec<Call>>>);

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Call {
        Unlock(AchievementId),
        Progress(AchievementId, u64),
    }

    impl Achievements for Recorder {
        fn unlock(&mut self, id: AchievementId) {
            self.0.lock().unwrap().push(Call::Unlock(id));
        }

        fn set_progress(&mut self, id: AchievementId, progress: u64) {
            self.0.lock().unwrap().push(Call::Progress(id, progress));
        }
    }

    impl Recorder {
        fn calls(&self) -> Vec<Call> {
            self.0.lock().unwrap().clone()
        }
    }

    /// The headless gameplay (no window, renderer or audio) with
    /// achievements tracked and the platform calls recorded.
    fn app(recorder: &Recorder) -> App {
        let mut app = crate::headless_gameplay();
        app.insert_resource(PlatformAchievements(Box::new(recorder.clone()))).add_plugins(AchievementsPlugin);
        app.update();
        app
    }

    fn toasts(app: &mut App) -> Vec<AchievementUnlocked> {
        app.world_mut().resource_mut::<Messages<AchievementUnlocked>>().drain().collect()
    }

    fn start_run(app: &mut App) {
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(3) });
        for _ in 0..10 {
            app.update();
            if *app.world().resource::<State<GameState>>().get() == GameState::InRun {
                app.update();
                return;
            }
        }
        panic!("the run never started");
    }

    #[test]
    fn a_menu_unlock_is_saved_passed_to_the_port_toasted_and_paid() {
        let recorder = Recorder::default();
        let mut app = app(&recorder);
        assert!(toasts(&mut app).is_empty(), "a fresh profile has unlocked nothing");
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            profile.stats.kills = 1500;
            profile.stats.runs = 2;
        }
        app.update();
        let profile = app.world().resource::<PlayerProfile>();
        assert_eq!(profile.achievements[&AchievementId::MonsterBane].at_run, 2);
        assert!(profile.has_achievement(AchievementId::FirstSteps));
        assert_eq!(profile.gold, 100, "Monster Bane pays 100 gold at once");
        let calls = recorder.calls();
        assert!(calls.contains(&Call::Unlock(AchievementId::MonsterBane)), "{calls:?}");
        assert!(calls.contains(&Call::Progress(AchievementId::MonsterBane, 1000)), "{calls:?}");
        assert!(calls.contains(&Call::Progress(AchievementId::LegionBreaker, 1500)), "{calls:?}");
        assert_eq!(
            toasts(&mut app),
            [
                AchievementUnlocked { id: AchievementId::FirstSteps, at_run_end: false },
                AchievementUnlocked { id: AchievementId::MonsterBane, at_run_end: false },
            ]
        );

        app.update();
        app.update();
        assert!(toasts(&mut app).is_empty(), "nothing unlocks twice");
        let unlocks = recorder.calls().iter().filter(|call| matches!(call, Call::Unlock(_))).count();
        assert_eq!(unlocks, 2);
    }

    #[test]
    fn an_in_run_feat_toasts_and_pays_when_the_run_ends() {
        let recorder = Recorder::default();
        let mut app = app(&recorder);
        start_run(&mut app);
        app.world_mut().resource_mut::<HeroState>().progress.add_xp(1_000_000);
        app.update();
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.has_achievement(AchievementId::RisingFlame));
        assert_eq!(profile.achievements[&AchievementId::Blazing].at_run, 1, "the first run");
        assert_eq!(profile.gold, 0, "a run's rewards wait for its end");
        assert_eq!(profile.achievement_gold, 150, "held, and saved, until then");
        assert!(
            toasts(&mut app).contains(&AchievementUnlocked { id: AchievementId::Blazing, at_run_end: false })
        );
        assert_eq!(
            app.world().resource::<RunAchievements>().0,
            [AchievementId::RisingFlame, AchievementId::Blazing]
        );
        assert!(recorder.calls().contains(&Call::Unlock(AchievementId::Blazing)));

        // The hero falls; with no gold for a revive, the run ends.
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Hurt { amount: 100_000.0 });
        for _ in 0..200 {
            app.update();
            if *app.world().resource::<State<GameState>>().get() == GameState::GameOver {
                break;
            }
        }
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::GameOver);
        app.update();
        let profile = app.world().resource::<PlayerProfile>();
        assert_eq!(profile.stats.runs, 1);
        assert!(profile.has_achievement(AchievementId::FirstSteps));
        let ended: Vec<_> = toasts(&mut app).into_iter().filter(|toast| toast.at_run_end).collect();
        assert_eq!(ended, [AchievementUnlocked { id: AchievementId::FirstSteps, at_run_end: true }]);
        assert_eq!(
            app.world().resource::<RunAchievements>().0,
            [AchievementId::RisingFlame, AchievementId::Blazing, AchievementId::FirstSteps],
            "listed on the end screen"
        );
        let profile = app.world().resource::<PlayerProfile>();
        let run_gold = profile.stats.gold_earned;
        assert_eq!(profile.gold, run_gold + 150, "Blazing's reward, paid with the run's gold");
        assert_eq!(profile.achievement_gold, 0);
    }

    #[test]
    fn gold_held_by_a_run_the_game_closed_on_is_paid_on_the_next_launch() {
        let recorder = Recorder::default();
        let mut app = app(&recorder);
        start_run(&mut app);
        app.world_mut().resource_mut::<HeroState>().progress.add_xp(1_000_000);
        app.update();
        // The game closes mid-run: what the store saved is read back.
        let saved = app.world().resource::<PlayerProfile>().to_text();

        let mut app = self::app(&recorder);
        *app.world_mut().resource_mut::<PlayerProfile>() =
            PlayerProfile(emberbound_domain::profile::Profile::from_text(&saved));
        app.update();
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.has_achievement(AchievementId::Blazing));
        assert_eq!((profile.gold, profile.achievement_gold), (150, 0), "Blazing pays once, on launch");
        app.update();
        assert_eq!(app.world().resource::<PlayerProfile>().gold, 150);
    }

    #[test]
    fn an_item_earned_mid_run_is_kept_at_once_and_survives_the_game_closing() {
        use emberbound_domain::gear::GearId;

        let recorder = Recorder::default();
        let mut app = app(&recorder);
        start_run(&mut app);
        let boons = app.world().resource::<Tuning>().boons.clone();
        {
            let mut hero = app.world_mut().resource_mut::<HeroState>();
            for boon in Boon::ALL.into_iter().filter(|boon| !boon.is_cursed()).take(5) {
                hero.stats.apply(boon, &boons);
            }
        }
        app.update();
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.has_achievement(AchievementId::KutCollector));
        assert!(profile.owns_gear(GearId::EmberRing), "given mid-run");
        let listed: Vec<_> = app.world().resource::<RunGear>().0.iter().map(|found| found.item).collect();
        assert_eq!(listed, [GearId::EmberRing], "for the end screen");
        // The game closes mid-run: what the store saved is read back.
        let saved = app.world().resource::<PlayerProfile>().to_text();
        let mut app = self::app(&recorder);
        *app.world_mut().resource_mut::<PlayerProfile>() =
            PlayerProfile(emberbound_domain::profile::Profile::from_text(&saved));
        app.update();
        assert!(app.world().resource::<PlayerProfile>().owns_gear(GearId::EmberRing));
    }

    fn unlocks_of(recorder: &Recorder, id: AchievementId) -> usize {
        recorder.calls().iter().filter(|&&call| call == Call::Unlock(id)).count()
    }

    fn run_commands(app: &mut App, commands: &[Command]) {
        app.world_mut().resource_mut::<CommandQueue>().extend(commands.iter().cloned());
        // Outside a run, one command a frame.
        for _ in 0..commands.len() + 3 {
            app.update();
        }
    }

    #[test]
    fn gear_found_or_worn_in_the_menus_unlocks_its_achievements_once() {
        use emberbound_domain::gear::{GearId, Slot};

        let recorder = Recorder::default();
        let mut app = app(&recorder);
        run_commands(&mut app, &[Command::GrantGear { item: GearId::CopperRing }]);
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.has_achievement(AchievementId::FirstSpoils), "the first find");
        assert_eq!(profile.gold, 50, "paid at once in the menus");

        run_commands(&mut app, &[Command::GrantGear { item: GearId::AlazarSignet }]);
        assert!(app.world().resource::<PlayerProfile>().has_achievement(AchievementId::Heirloom));

        let worn = [
            (Slot::Ring, GearId::AlazarSignet),
            (Slot::Amulet, GearId::BoneCharm),
            (Slot::Boots, GearId::LeatherBoots),
            (Slot::Bracers, GearId::IronBracers),
        ];
        let mut commands = Vec::new();
        for (slot, item) in worn {
            commands.push(Command::GrantGear { item });
            commands.push(Command::Equip { slot, item: Some(item) });
        }
        run_commands(&mut app, &commands[..commands.len() - 1]);
        assert!(!app.world().resource::<PlayerProfile>().has_achievement(AchievementId::FullyGirded));
        run_commands(&mut app, &commands[commands.len() - 1..]);
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.has_achievement(AchievementId::FullyGirded), "a full set worn");
        assert!(!profile.has_achievement(AchievementId::KurganHoard), "one ring of three");
        assert_eq!(profile.gold, 50 + 300 + 150);

        app.update();
        app.update();
        for id in [AchievementId::FirstSpoils, AchievementId::Heirloom, AchievementId::FullyGirded] {
            assert_eq!(unlocks_of(&recorder, id), 1, "{id:?} unlocks once");
        }
    }

    #[test]
    fn an_item_found_at_a_run_end_unlocks_with_the_run_end_once() {
        let recorder = Recorder::default();
        let mut app = app(&recorder);
        app.add_plugins(crate::gear_drops::GearDropsPlugin);
        app.world_mut().resource_mut::<Tuning>().gear.drops.chance = 1.0;
        start_run(&mut app);
        {
            let mut stats = app.world_mut().resource_mut::<RunStats>();
            stats.elapsed = 400.0;
            stats.dragons_slain = 1;
        }
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Hurt { amount: 100_000.0 });
        for _ in 0..300 {
            app.update();
            if *app.world().resource::<State<GameState>>().get() == GameState::GameOver {
                break;
            }
        }
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::GameOver);
        app.update();
        let ended = toasts(&mut app);
        let found = app.world().resource::<RunGear>().0.clone();
        assert!(!found.is_empty(), "the run found an item");
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.has_achievement(AchievementId::FirstSpoils));
        assert_eq!(profile.achievements[&AchievementId::FirstSpoils].at_run, 1);
        assert!(
            ended.contains(&AchievementUnlocked { id: AchievementId::FirstSpoils, at_run_end: true }),
            "weighed with the run's end"
        );
        assert!(app.world().resource::<RunAchievements>().0.contains(&AchievementId::FirstSpoils));
        app.update();
        app.update();
        assert_eq!(unlocks_of(&recorder, AchievementId::FirstSpoils), 1);
        assert_eq!(app.world().resource::<PlayerProfile>().achievement_gold, 0, "all paid");
    }

    #[test]
    fn an_item_a_run_end_reward_gives_counts_with_that_end() {
        use emberbound_domain::profile::RealmId;

        let recorder = Recorder::default();
        let mut app = app(&recorder);
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            for realm in [RealmId::Emberwood, RealmId::Frostfang, RealmId::Sunscar, RealmId::Marsh] {
                profile.realm_progress.entry(realm).or_default().best_time = Some(800.0);
            }
            // Already unlocked, so its gold doesn't buy the run a revive.
            profile.unlock_achievement(AchievementId::RealmWalker, 0);
        }
        start_run(&mut app);
        app.world_mut().resource_mut::<CommandQueue>().push_back(Command::Hurt { amount: 100_000.0 });
        let mut cleared = false;
        for _ in 0..300 {
            app.update();
            let in_run = *app.world().resource::<State<GameState>>().get() == GameState::InRun;
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            if !cleared && profile.stats.runs == 1 {
                // As if this run's record cleared Kulzar: seen with its end.
                assert!(in_run, "the record comes a frame before the end screen");
                profile.realm_progress.entry(RealmId::Caldera).or_default().best_time = Some(900.0);
                cleared = true;
            }
            if !in_run {
                break;
            }
        }
        app.update();
        let listed = app.world().resource::<RunAchievements>().0.clone();
        for id in [
            AchievementId::FirstSteps,
            AchievementId::FiveRealms,
            AchievementId::FirstSpoils,
            AchievementId::Heirloom,
        ] {
            assert!(listed.contains(&id), "{id:?} in {listed:?}");
            assert_eq!(unlocks_of(&recorder, id), 1, "{id:?}");
        }
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.owns_gear(emberbound_domain::gear::GearId::AlazarSignet), "Five Realms' reward");
        assert_eq!(profile.achievement_gold, 0);
        assert_eq!(
            profile.gold,
            profile.stats.gold_earned + 50 + 300,
            "First Spoils and Heirloom, paid with the run"
        );
    }
}
