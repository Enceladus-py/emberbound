//! Application layer: a run's side objectives (side quests). Draws them
//! when the run starts and moves them on, in the gameplay step, by what the
//! step brought: deaths, blows on the hero, critical hits, embers gathered,
//! and the hero's place, level and the run's clock. The rules (what is
//! drawn, what counts) are the domain's (`emberbound_domain::objective`).
//!
//! The draw uses its own random source, seeded from the run's seed, so the
//! drawing them never shifts the run's [`GameRng`]. Finishing one does: its
//! burst of embers can bring a level-up, and finishing every one opens the
//! chest; their boon offers draw from it like any level-up's. They live in
//! [`RunStats::objectives`] rather than a resource of their own: in this
//! Bevy a new resource is a new entity, which would renumber every entity
//! spawned after it and so change how runs play out.

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, Announce, DamageApplied, Elite, GameRng, GameState, GearPickedUp, GrudgeFoe,
    HeroState, Language, LeveledUp, Player, RunFinds, RunSeed, RunSetup, RunStats, Terrain, Tuning,
    XpCollected,
};
use emberbound_domain::hunt::HUNT_SALT;
use emberbound_domain::lexicon::{Key, text};
use emberbound_domain::objective::{ObjectiveEvent, ObjectivePlanner, PLANNING_CHUNKS, line};
use emberbound_domain::world::{TileSource, WorldMap};

/// Mixed into the run's seed for the objectives' own random source.
const OBJECTIVE_SALT: u64 = 0x0B1E_C71F_E5A1_7000;
/// The same for the item the chest holds (#609).
const CHEST_SALT: u64 = 0x0B1E_C71F_E5A1_0609;

pub struct ObjectivesPlugin;

impl Plugin for ObjectivesPlugin {
    fn build(&self, app: &mut App) {
        // After the reset, which clears the run's stats. Progress is
        // tracked in the session's chain (`track_objectives`), right after
        // it counts the step's kills.
        app.add_systems(
            OnEnter(GameState::InRun),
            lay_out_places.after(RunSetup::Reset).before(RunSetup::Spawn),
        );
    }
}

/// Draws the run's objectives, then puts the realm's lairs (#567) on the map
/// clear of them (#589), each from dice of their own. An endless realm is
/// planned on one copy loaded farther out, so the run's own ground (and so
/// the run) is left exactly as it was.
fn lay_out_places(
    seed: Res<RunSeed>,
    terrain: Res<Terrain>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    mut stats: ResMut<RunStats>,
) {
    with_wide_ground(&terrain, None, |ground| {
        let mut rng = GameRng::new(seed.current ^ OBJECTIVE_SALT);
        let rules = &tuning.objectives.in_realm(hero.realm);
        // An objective may name any kind the director sends before the
        // realm's first boss falls.
        let monsters = tuning.realms.spec(hero.realm).monsters(true);
        stats.objectives = ObjectivePlanner::roll(rules, &monsters, ground, &mut rng);

        if tuning.hunt.realms.contains_key(&hero.realm) {
            let taken: Vec<_> = stats.objectives.places().iter().map(|place| place.tile()).collect();
            let mut rng = GameRng::new(seed.current ^ HUNT_SALT);
            stats.hunt = tuning.hunt.plan(hero.realm, ground, &taken, &mut rng);
        }
    });
}

/// Hands `plan` the run's ground, an endless one as a copy loaded farther
/// out round the tile `at` (left out: where the run starts), so that the
/// run's own ground is left exactly as it was.
fn with_wide_ground<T>(
    terrain: &Terrain,
    at: Option<(i32, i32)>,
    plan: impl FnOnce(&dyn TileSource) -> T,
) -> T {
    match terrain {
        Terrain::Valley(map) => plan(map),
        Terrain::Endless(world) => {
            let mut wide = world.clone();
            let start = wide.spawn_point();
            let (x, y) = at.unwrap_or_else(|| WorldMap::tile_coords(start.0, start.1));
            wide.load_around(x, y, PLANNING_CHUNKS);
            plan(&wide)
        }
    }
}

/// Moves the objectives on by the step's deaths, blows, embers and the
/// hero's place. A slain elite is still about (it is buried in
/// `GameSet::Cleanup`), so its mark tells it from the common monsters of its
/// kind (the grudge elite counts as one of them). Each objective done gives a burst of embers at once (the rules'
/// `reward`), straight into the hero's experience, so it counts towards no
/// Embers objective; finishing as many as the list holds opens the chest,
/// once a run: one free boon pick, offered like a level-up's, and a good item
/// (#609), from dice of its own. Those done after that pay more gold
/// ([`RunStats::objectives_late`]).
pub(crate) fn track_objectives(
    time: Res<Time>,
    mut deaths: MessageReader<ActorDied>,
    mut hits: MessageReader<DamageApplied>,
    mut embers: MessageReader<XpCollected>,
    elites: Query<(), (With<Elite>, Without<GrudgeFoe>)>,
    player: Query<&Transform, With<Player>>,
    tuning: Res<Tuning>,
    mut hero: ResMut<HeroState>,
    mut stats: ResMut<RunStats>,
    mut pending: ResMut<crate::session::PendingBoons>,
    mut leveled: MessageWriter<LeveledUp>,
    (seed, mut finds, mut geared): (Res<RunSeed>, ResMut<RunFinds>, MessageWriter<GearPickedUp>),
) {
    let mut events: Vec<ObjectiveEvent> = deaths
        .read()
        .filter_map(|death| match death.kind {
            // One a summoner raised counts towards no hunt.
            ActorKind::Monster(kind) if !death.raised => {
                Some(ObjectiveEvent::Slain { kind, elite: elites.contains(death.entity) })
            }
            ActorKind::Dragon(_) => Some(ObjectiveEvent::DragonSlain),
            _ => None,
        })
        .collect();
    events.extend(hits.read().filter_map(|hit| match hit.victim {
        ActorKind::Hero => Some(ObjectiveEvent::Hurt),
        _ if hit.critical => Some(ObjectiveEvent::Crit),
        _ => None,
    }));
    let gathered: u32 = embers.read().map(|xp| xp.amount).fold(0, u32::saturating_add);
    if gathered > 0 {
        events.push(ObjectiveEvent::Embers(gathered));
    }
    events.push(ObjectiveEvent::Step {
        seconds: time.delta_secs(),
        hero: player.single().ok().map(|transform| (transform.translation.x, transform.translation.y)),
        elapsed: stats.elapsed,
        level: hero.progress.level(),
    });
    // Objectives never come undone, so this turns true at most once a run.
    let chest_was_open = stats.chest_open();
    let mut done = 0;
    for event in events {
        for index in stats.objectives.record(event) {
            info!("Objective done: {:?}", stats.objectives.0[index].objective);
            done += 1;
        }
    }
    for _ in 0..done {
        let reward = tuning.objectives.reward_embers(&hero.progress);
        crate::session::gain_xp(reward, &tuning, &mut hero, &mut pending, &mut leveled);
    }
    if !chest_was_open && stats.chest_open() {
        info!("Every objective done: the chest grants a boon pick and an item");
        pending.0 += 1;
        let mut dice = GameRng::new(seed.current ^ CHEST_SALT ^ u64::from(stats.elapsed.to_bits()));
        if let Some(item) = tuning.gear.prize(stats.elapsed, &mut dice) {
            finds.0.push(item);
            let position = player.single().map_or(Vec2::ZERO, |at| at.translation.truncate());
            geared.write(GearPickedUp { item, position });
        }
    }
}

/// When a boss falls, the objectives done or missed make way for new ones
/// (#603), drawn round the hero with dice of their own and from the kinds
/// that come now. Each fall also lets the player trade some still open
/// (`ObjectiveRules::swaps`, #708), which happens here too.
pub(crate) fn renew_objectives(
    mut deaths: MessageReader<ActorDied>,
    seed: Res<RunSeed>,
    terrain: Res<Terrain>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    language: Res<Language>,
    player: Query<&Transform, With<Player>>,
    mut stats: ResMut<RunStats>,
    mut announce: MessageWriter<Announce>,
) {
    let asked = stats.objective_swap.filter(|_| stats.objective_swaps > 0);
    if stats.objective_swap.is_some() {
        stats.objective_swap = None;
    }
    let fell = deaths.read().filter(|death| matches!(death.kind, ActorKind::Dragon(_))).count() > 0;
    let over = stats.objectives.0.iter().any(|state| state.is_done() || state.is_failed());
    if fell {
        stats.objective_swaps += tuning.objectives.swaps;
    }
    let lang = language.0;
    let renews = fell && over;
    // Where all stay, say that one can be traded.
    if fell && !over && stats.objective_swaps > 0 && !stats.objectives.0.is_empty() {
        announce.write(Announce {
            title: text(lang, Key::SwapObjective).into(),
            subtitle: text(lang, Key::SwapObjectiveHint).into(),
        });
    }
    let Some(at) = player.single().ok().filter(|_| renews || asked.is_some()) else { return };
    let at = WorldMap::tile_coords(at.translation.x, at.translation.y);
    let monsters = tuning.realms.spec(hero.realm).monsters_at(stats.dragons_slain, stats.elapsed);
    let rules = &tuning.objectives.in_realm(hero.realm);
    // The clock is mixed in, so no two draws are the same.
    let mut rng = GameRng::new(seed.current ^ OBJECTIVE_SALT ^ u64::from(stats.elapsed.to_bits()));
    if let Some(index) = asked {
        let list = &mut stats.objectives;
        let swapped = with_wide_ground(&terrain, Some(at), |ground| {
            ObjectivePlanner::swap(list, index, rules, &monsters, ground, at, &mut rng)
        });
        if swapped {
            stats.objective_swaps -= 1;
            announce.write(Announce {
                title: text(lang, Key::ObjectiveSwapped).into(),
                subtitle: line(lang, &stats.objectives.0[index]),
            });
        }
    }
    if !renews {
        return;
    }
    let list = &mut stats.objectives;
    let done = with_wide_ground(&terrain, Some(at), |ground| {
        ObjectivePlanner::renew(list, rules, &monsters, ground, at, &mut rng)
    });
    let Some(done) = done else { return };
    stats.objectives_past += done;
    announce.write(Announce {
        title: text(lang, Key::NewObjectives).into(),
        subtitle: text(lang, Key::NewObjectivesHint).into(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberbound_core::{Armor, CommandQueue, DamageRequest, Health, Monster};
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::combat::AttackProfile;
    use emberbound_domain::command::Command;
    use emberbound_domain::objective::{EliteTrait, Objective, ObjectiveKind, ObjectiveState, RunObjectives};
    use emberbound_domain::profile::RealmId;

    fn goals(app: &App) -> RunObjectives {
        app.world().resource::<RunStats>().objectives.clone()
    }

    /// Sets the run's objectives, with no burst of embers for finishing one
    /// (so only the tests about it see level-ups from it).
    fn set(app: &mut App, objectives: Vec<Objective>) {
        app.world_mut().resource_mut::<Tuning>().0.objectives.reward = 0.0;
        app.world_mut().resource_mut::<RunStats>().objectives =
            RunObjectives(objectives.into_iter().map(ObjectiveState::new).collect());
    }

    fn die(app: &mut App, kind: ActorKind) {
        app.world_mut().write_message(ActorDied {
            entity: Entity::PLACEHOLDER,
            kind,
            position: Vec2::ZERO,
            raised: false,
        });
    }

    fn push(app: &mut App, commands: impl IntoIterator<Item = Command>) {
        app.world_mut().resource_mut::<CommandQueue>().extend(commands);
    }

    #[test]
    fn a_run_draws_three_objectives_of_different_kinds_from_its_seed() {
        let first = goals(&crate::headless_app(11));
        assert_eq!(first, goals(&crate::headless_app(11)), "the same seed draws the same");
        let mut kinds: Vec<_> = first.0.iter().map(|state| state.objective.kind()).collect();
        kinds.sort();
        kinds.dedup();
        assert_eq!(kinds.len(), 3, "{first:?}");
        let roster = Tuning::default().realms.spec(RealmId::Emberwood).monsters(true);
        let draws: Vec<RunObjectives> = (1..30).map(|seed| goals(&crate::headless_app(seed))).collect();
        for draw in &draws {
            for state in &draw.0 {
                if let Objective::Hunter { kind, .. }
                | Objective::Elite { kind, .. }
                | Objective::Purge { kind, .. }
                | Objective::Cache { kind, .. } = state.objective
                {
                    assert!(roster.contains(&kind), "{kind:?} is not of the realm");
                }
            }
        }
        let kinds: std::collections::BTreeSet<ObjectiveKind> =
            draws.iter().flat_map(|draw| draw.0.iter().map(|state| state.objective.kind())).collect();
        assert!(kinds.len() >= 8, "runs read differently: {kinds:?}");
    }

    #[test]
    fn what_is_placed_lies_on_walkable_ground_away_from_the_start() {
        let mut placed = 0;
        for seed in 1..40 {
            let app = crate::headless_app(seed);
            let Terrain::Endless(world) = app.world().resource::<Terrain>() else { panic!("an endless run") };
            let mut ground = world.clone();
            let start = Vec2::from(ground.spawn_point());
            for place in goals(&app).places() {
                let (x, y) = place.tile();
                let at = Vec2::from(WorldMap::tile_center(x, y));
                let distance = at.distance(start) / emberbound_domain::world::TILE_SIZE;
                // The nearest lie 32 tiles out (beacons, a broken mirror), the
                // farthest 90 (a Sprint's stone), give or take a tile.
                assert!((30.0..=92.0).contains(&distance), "seed {seed}: {place:?} {distance} tiles out");
                assert!(ground.tile_at(x, y).is_walkable(), "seed {seed}: {place:?}");
                placed += 1;
            }
        }
        assert!(placed > 5, "{placed}");
    }

    /// A boss's fall lets the player trade one open objective, once (#708).
    #[test]
    fn a_fallen_boss_lets_one_open_objective_be_traded() {
        let mut app = crate::headless_app(3);
        let open = vec![Objective::Keen { count: 500 }, Objective::Embers { amount: 90_000 }];
        set(&mut app, open);
        let before = goals(&app);
        push(&mut app, [Command::SwapObjective { index: 0 }]);
        app.update();
        app.update();
        assert_eq!(goals(&app).0[0].objective, before.0[0].objective, "no boss has fallen yet");

        die(&mut app, ActorKind::Dragon(emberbound_domain::bestiary::BossKind::MossWyrm));
        app.update();
        push(&mut app, [Command::SwapObjective { index: 0 }]);
        app.update();
        app.update();
        let after = goals(&app);
        assert_ne!(after.0[0].objective.kind(), ObjectiveKind::Keen);
        assert_eq!(after.0[1].objective, before.0[1].objective);

        push(&mut app, [Command::SwapObjective { index: 1 }]);
        app.update();
        app.update();
        assert_eq!(goals(&app).0[1].objective, before.0[1].objective, "one a boss");
    }

    #[test]
    fn kills_of_the_hunted_kind_move_the_hunt_on_and_complete_it() {
        let mut app = crate::headless_app(3);
        set(&mut app, vec![Objective::Hunter { kind: MonsterKind::Bat, count: 2 }]);
        die(&mut app, ActorKind::Monster(MonsterKind::Slime));
        die(&mut app, ActorKind::Monster(MonsterKind::Bat));
        app.update();
        assert_eq!(goals(&app).0[0].progress, 1);
        assert!(!goals(&app).all_done());
        die(&mut app, ActorKind::Monster(MonsterKind::Bat));
        die(&mut app, ActorKind::Monster(MonsterKind::Bat));
        app.update();
        assert_eq!(goals(&app).0[0].progress, 2, "a finished hunt takes no more");
        assert!(goals(&app).all_done());
    }

    #[test]
    fn raised_monsters_never_move_a_hunt_on() {
        let mut app = crate::headless_app(3);
        set(&mut app, vec![Objective::Hunter { kind: MonsterKind::Leech, count: 2 }]);
        for raised in [true, true, true, false] {
            app.world_mut().write_message(ActorDied {
                entity: Entity::PLACEHOLDER,
                kind: ActorKind::Monster(MonsterKind::Leech),
                position: Vec2::ZERO,
                raised,
            });
        }
        app.update();
        assert_eq!(goals(&app).0[0].progress, 1, "only the leech of the waves counts");
    }

    fn pending_boons(app: &App) -> u32 {
        app.world().resource::<crate::session::PendingBoons>().0
    }

    #[test]
    fn finishing_the_last_objective_opens_the_chest_once() {
        let mut app = crate::headless_app(3);
        set(
            &mut app,
            vec![
                Objective::Hunter { kind: MonsterKind::Bat, count: 1 },
                Objective::Hunter { kind: MonsterKind::Slime, count: 1 },
            ],
        );
        app.update();
        let before = pending_boons(&app);
        die(&mut app, ActorKind::Monster(MonsterKind::Bat));
        app.update();
        assert_eq!(pending_boons(&app), before, "one of two done opens nothing");
        let finds = |app: &App| app.world().resource::<RunFinds>().0.clone();
        assert!(finds(&app).is_empty());
        die(&mut app, ActorKind::Monster(MonsterKind::Slime));
        app.update();
        assert!(goals(&app).all_done());
        assert_eq!(pending_boons(&app), before + 1, "the chest is one boon pick");
        let found = finds(&app);
        let gear = &app.world().resource::<Tuning>().gear;
        assert!(found.len() == 1 && gear.rarity(found[0]) >= gear.field_drops.prize, "and a good item");
        // Back to fighting, so the step reads these deaths while the pick waits.
        app.world_mut()
            .resource_mut::<NextState<emberbound_core::RunPhase>>()
            .set(emberbound_core::RunPhase::Fighting);
        die(&mut app, ActorKind::Monster(MonsterKind::Slime));
        die(&mut app, ActorKind::Monster(MonsterKind::Bat));
        app.update();
        assert_eq!(goals(&app).0[0].progress, 1, "the step ran");
        assert_eq!(pending_boons(&app), before + 1, "and opens once");
        assert_eq!(finds(&app), found);
    }

    /// A boss's fall brings new objectives for those done (#603); what was
    /// done still counts, and the chest does not open again.
    #[test]
    fn a_boss_that_falls_brings_new_objectives_for_those_done() {
        let mut app = crate::headless_app(3);
        let open = Objective::Hunter { kind: MonsterKind::Slime, count: 500 };
        set(&mut app, vec![Objective::Hunter { kind: MonsterKind::Bat, count: 1 }, open]);
        app.update();
        let boss = ActorKind::Dragon(emberbound_domain::bestiary::BossKind::MossWyrm);
        die(&mut app, boss);
        app.update();
        assert_eq!(goals(&app).0[1].objective, open);
        assert!(matches!(goals(&app).0[0].objective, Objective::Hunter { .. }), "nothing was done yet");

        die(&mut app, ActorKind::Monster(MonsterKind::Bat));
        die(&mut app, boss);
        app.update();
        let list = goals(&app);
        assert_eq!(list.0[1].objective, open, "what is open stays");
        assert_ne!(list.0[0].objective.kind(), ObjectiveKind::Hunter, "a new one of another kind");
        assert_eq!(list.completed(), 0);
        let stats = app.world().resource::<RunStats>();
        assert_eq!(stats.objectives_done(), 1, "what was done still counts");
        assert!(!stats.chest_open(), "one of two");
    }

    #[test]
    fn a_run_without_objectives_has_no_chest() {
        let mut app = crate::headless_app(3);
        set(&mut app, Vec::new());
        app.update();
        let before = pending_boons(&app);
        die(&mut app, ActorKind::Monster(MonsterKind::Bat));
        app.update();
        assert_eq!(pending_boons(&app), before);
    }

    #[test]
    fn an_objective_done_gives_a_burst_of_embers() {
        let mut app = crate::headless_app(3);
        set(&mut app, vec![Objective::Hunter { kind: MonsterKind::Bat, count: 1 }]);
        app.world_mut().resource_mut::<Tuning>().0.objectives.reward = 3.0;
        app.update();
        let level = app.world().resource::<HeroState>().progress.level();
        die(&mut app, ActorKind::Monster(MonsterKind::Bat));
        app.update();
        let hero = app.world().resource::<HeroState>().progress;
        assert!(hero.level() >= level + 2, "three levels' worth of embers: {level} -> {}", hero.level());
    }

    #[test]
    fn walking_onto_the_relic_takes_it_once() {
        // Seed 1's ground is walkable there (see `scenarios/objective_relic.ron`).
        let mut app = crate::headless_app(1);
        let relic = Vec2::new(-408.0, -248.0);
        set(&mut app, vec![Objective::Relic { at: WorldMap::tile_coords(relic.x, relic.y) }]);
        app.update();
        assert_eq!(goals(&app).completed(), 0, "the relic lies away from the start");
        push(&mut app, [Command::Teleport { pos: (relic.x, relic.y) }]);
        app.update();
        app.update();
        let taken = goals(&app);
        assert_eq!(taken.completed(), 1, "{taken:?}");
        app.update();
        assert_eq!(goals(&app), taken, "taken once");
    }

    fn hero_tile(app: &mut App) -> (i32, i32) {
        let world = app.world_mut();
        let at = world.query_filtered::<&Transform, With<Player>>().single(world).unwrap().translation;
        WorldMap::tile_coords(at.x, at.y)
    }

    #[test]
    fn standing_in_the_shrine_kindles_it_and_beacons_light_underfoot() {
        let mut app = crate::headless_app(5);
        let here = hero_tile(&mut app);
        set(
            &mut app,
            vec![
                Objective::Shrine { at: here, seconds: 1, radius: 40.0 },
                Objective::Beacons { at: [here, here, (0, 0), (0, 0)], count: 2 },
            ],
        );
        app.update();
        assert_eq!(goals(&app).0[1].progress, 2, "both beacons underfoot are lit");
        for _ in 0..48 {
            push(&mut app, [Command::Heal, Command::SmiteMonsters]);
            app.update();
        }
        assert_eq!(goals(&app).completed(), 1, "not yet a second in the ring: {:?}", goals(&app));
        for _ in 0..20 {
            push(&mut app, [Command::Heal, Command::SmiteMonsters]);
            app.update();
        }
        assert!(goals(&app).all_done(), "kindled: {:?}", goals(&app));
    }

    #[test]
    fn a_blow_breaks_the_unhurt_streak_and_crits_and_embers_count() {
        let mut app = crate::headless_app(4);
        set(
            &mut app,
            vec![
                Objective::Untouched { seconds: 600 },
                Objective::Keen { count: 2 },
                Objective::Embers { amount: 50 },
            ],
        );
        for _ in 0..70 {
            push(&mut app, [Command::Heal, Command::SmiteMonsters]);
            app.update();
        }
        assert!(goals(&app).0[0].progress >= 1, "{:?}", goals(&app));
        push(&mut app, [Command::Hurt { amount: 1.0 }, Command::Heal]);
        app.update();
        app.update();
        assert_eq!(goals(&app).0[0].progress, 0, "the blow broke the streak");
        for _ in 0..2 {
            app.world_mut().write_message(DamageApplied {
                target: Entity::PLACEHOLDER,
                victim: ActorKind::Monster(MonsterKind::Slime),
                amount: 10.0,
                critical: true,
                position: Vec2::ZERO,
                fatal: false,
            });
        }
        push(&mut app, [Command::GrantEmbers { amount: 60 }]);
        app.update();
        app.update();
        assert_eq!(goals(&app).0[1].progress, 2, "two crits");
        assert_eq!(goals(&app).0[2].progress, 50, "the embers, capped");
    }

    /// Coming near a sealed hoard rouses its guards once, round it.
    #[test]
    fn a_hoards_guards_rise_round_it_once() {
        let mut app = crate::headless_app(1);
        // Seed 1's ground is open there (see `scenarios/objective_cache.ron`).
        let at = WorldMap::tile_coords(-408.0, -248.0);
        set(&mut app, vec![Objective::Cache { at, radius: 72.0, kind: MonsterKind::Bat, count: 9 }]);
        let hoard = Vec2::new(-408.0, -248.0);
        let bats = |app: &mut App| {
            let world = app.world_mut();
            let mut found = world.query::<(&Monster, &Transform)>();
            let near = |at: &Transform| at.translation.truncate().distance(hoard) < 90.0;
            found.iter(world).filter(|(m, at)| m.kind == MonsterKind::Bat && near(at)).count()
        };
        app.update();
        assert_eq!(bats(&mut app), 0, "they sleep while the hero is far");
        push(&mut app, [Command::Teleport { pos: (hoard.x, hoard.y) }]);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(bats(&mut app), 9);
        push(&mut app, [Command::Teleport { pos: (8.0, 8.0) }]);
        app.update();
        app.update();
        push(&mut app, [Command::Teleport { pos: (hoard.x, hoard.y) }]);
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let all = world.query::<&Monster>().iter(world).filter(|m| m.kind == MonsterKind::Bat).count();
        assert!(all < 18, "roused once, not again: {all}");
    }

    #[test]
    fn an_elder_dragon_slain_in_time_answers_the_reckoning() {
        let mut app = crate::headless_app(4);
        set(&mut app, vec![Objective::Reckoning { minutes: 5 }]);
        die(&mut app, ActorKind::Dragon(emberbound_domain::bestiary::BossKind::MossWyrm));
        app.update();
        // It made way for a new one at once (#603), and counts.
        assert_eq!(app.world().resource::<RunStats>().objectives_done(), 1);
    }

    /// A run whose only objective is an elite of `kind` with `quirk`.
    fn hunting_an_elite(seed: u64, kind: MonsterKind, quirk: EliteTrait) -> App {
        let mut app = crate::headless_app(seed);
        set(&mut app, vec![Objective::Elite { kind, quirk }]);
        app
    }

    fn elites(app: &mut App) -> Vec<(Entity, MonsterKind, f32, f32, Vec2, Vec3)> {
        let world = app.world_mut();
        world
            .query_filtered::<(Entity, &Monster, &Health, &Armor, &Transform), With<Elite>>()
            .iter(world)
            .map(|(entity, monster, health, armor, transform)| {
                (
                    entity,
                    monster.kind,
                    health.max(),
                    armor.0,
                    transform.translation.truncate(),
                    transform.scale,
                )
            })
            .collect()
    }

    /// An elite whose objective was traded away does not hold back the next
    /// one (#708).
    #[test]
    fn an_elite_traded_away_holds_no_other_back() {
        let mut app = hunting_an_elite(4, MonsterKind::Goblin, EliteTrait::Shielded);
        app.world_mut().resource_mut::<Tuning>().0.objectives.elite.arrives_after = 0.0;
        app.update();
        app.update();
        assert_eq!(elites(&mut app).len(), 1);
        set(&mut app, vec![Objective::Elite { kind: MonsterKind::Slime, quirk: EliteTrait::Swift }]);
        for _ in 0..4 {
            app.update();
        }
        let kinds: Vec<MonsterKind> = elites(&mut app).iter().map(|elite| elite.1).collect();
        assert_eq!(kinds.len(), 2, "each comes once: {kinds:?}");
        assert!(kinds.contains(&MonsterKind::Slime), "{kinds:?}");
    }

    fn slay(app: &mut App, target: Entity) {
        app.world_mut().write_message(DamageRequest {
            target,
            attack: AttackProfile::flat(100_000.0, 0.0),
            origin: Vec2::ZERO,
        });
    }

    #[test]
    fn the_elite_comes_when_the_run_has_fought_long_enough_and_slaying_it_completes_the_objective() {
        let mut app = hunting_an_elite(4, MonsterKind::Goblin, EliteTrait::Shielded);
        for _ in 0..10 {
            app.update();
        }
        assert!(elites(&mut app).is_empty(), "too early for the elite");
        let rules = {
            let mut tuning = app.world_mut().resource_mut::<Tuning>();
            tuning.0.objectives.elite.arrives_after = 0.0;
            tuning.0.objectives.elite.clone()
        };
        app.update();
        app.update();
        let found = elites(&mut app);
        assert_eq!(found.len(), 1, "one elite at a time");
        let (elite, kind, health, armor, _, scale) = found[0];
        let base = Tuning::default().bestiary.monster(MonsterKind::Goblin, 1.0);
        assert_eq!(kind, MonsterKind::Goblin);
        assert!(health >= base.max_health * rules.health, "{health}");
        assert_eq!(armor, base.armor + rules.shield_armor);
        assert_eq!(scale, Vec3::new(rules.size, rules.size, 1.0));

        slay(&mut app, elite);
        app.update();
        assert_eq!(goals(&app).completed(), 1, "{:?}", goals(&app));
        for _ in 0..10 {
            app.update();
        }
        assert!(elites(&mut app).is_empty(), "a slain elite does not come back");
    }

    #[test]
    fn a_splitting_elite_breaks_into_common_monsters_of_its_kind() {
        let mut app = hunting_an_elite(6, MonsterKind::Slime, EliteTrait::Splitting);
        app.world_mut().resource_mut::<Tuning>().0.objectives.elite.arrives_after = 0.0;
        app.update();
        app.update();
        let (elite, _, _, _, at, _) = elites(&mut app)[0];
        let slimes_near = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<(&Monster, &Transform), Without<Elite>>()
                .iter(world)
                .filter(|(monster, transform)| {
                    monster.kind == MonsterKind::Slime && transform.translation.truncate().distance(at) < 40.0
                })
                .count()
        };
        let before = slimes_near(&mut app);
        slay(&mut app, elite);
        app.update();
        let splits = Tuning::default().objectives.elite.splits_into as usize;
        assert_eq!(slimes_near(&mut app), before + splits);
        assert!(elites(&mut app).is_empty());
        assert_eq!(goals(&app).completed(), 1);
    }
}
