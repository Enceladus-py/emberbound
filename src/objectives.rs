//! Application layer: a run's side objectives. Draws them when the run
//! starts and moves them on as monsters die and the hero finds the relic.
//! The rules (what is drawn, what counts) are the domain's
//! (`emberbound_domain::objective`).
//!
//! The draw uses its own random source, seeded from the run's seed, so the
//! drawing them never shifts the run's [`GameRng`]. Finishing every one
//! does: the chest's boon offer draws from it like a level-up's. They live in [`RunStats::objectives`]
//! rather than a resource of their own: in this Bevy a new resource is a
//! new entity, which would renumber every entity spawned after it and so
//! change how runs play out.

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, Elite, GameRng, GameState, HeroState, Player, RunSeed, RunSetup, RunStats, Terrain,
    Tuning,
};
use emberbound_domain::bestiary::MonsterKind;
use emberbound_domain::objective::{Objective, ObjectiveEvent, ObjectivePlanner, RunObjectives};
use emberbound_domain::profile::RealmId;
use emberbound_domain::world::{TileSource, WorldMap};

/// Mixed into the run's seed for the objectives' own random source.
const OBJECTIVE_SALT: u64 = 0x0B1E_C71F_E5A1_7000;
/// Chunks loaded on each side of the start (on a copy of the ground) before
/// a relic is placed, so ground up to 64 tiles away can hold it.
const PLANNING_RADIUS: i32 = 2;
/// How close (in world units) the hero must come to the relic's tile centre
/// to take it.
pub const RELIC_REACH: f32 = 12.0;

pub struct ObjectivesPlugin;

impl Plugin for ObjectivesPlugin {
    fn build(&self, app: &mut App) {
        // After the reset, which clears the run's stats. Progress is
        // tracked in the session's chain (`track_objectives`), right after
        // it counts the step's kills.
        app.add_systems(
            OnEnter(GameState::InRun),
            roll_objectives.after(RunSetup::Reset).before(RunSetup::Spawn),
        );
    }
}

/// The monsters an objective may name: every kind the director sends in
/// `realm` before its first boss falls, in the order the data lists them.
fn roster(tuning: &Tuning, realm: RealmId) -> Vec<MonsterKind> {
    let mut kinds: Vec<MonsterKind> = Vec::new();
    for stage in tuning.realms.spec(realm).stages.iter().filter(|stage| stage.dragons_slain == 0) {
        for (kind, _) in &stage.monsters {
            if !kinds.contains(kind) {
                kinds.push(*kind);
            }
        }
    }
    kinds
}

fn roll_objectives(
    seed: Res<RunSeed>,
    terrain: Res<Terrain>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    mut stats: ResMut<RunStats>,
) {
    let mut rng = GameRng::new(seed.current ^ OBJECTIVE_SALT);
    let rules = &tuning.objectives;
    let monsters = roster(&tuning, hero.realm);
    stats.objectives = match &*terrain {
        Terrain::Valley(map) => ObjectivePlanner::roll(rules, &monsters, map, &mut rng),
        Terrain::Endless(world) => {
            // Plan on a copy loaded farther out, so the run's own ground
            // (and so the run) is left exactly as it was.
            let mut ground = world.clone();
            let (sx, sy) = WorldMap::tile_coords(ground.spawn_point().0, ground.spawn_point().1);
            ground.load_around(sx, sy, PLANNING_RADIUS);
            ObjectivePlanner::roll(rules, &monsters, &ground, &mut rng)
        }
    };
}

/// Where the relic lies, in world units, if the run has one.
pub fn relic_position(objectives: &RunObjectives) -> Option<Vec2> {
    objectives.0.iter().find_map(|state| match state.objective {
        Objective::Relic { at } => {
            let (x, y) = WorldMap::tile_center(at.0, at.1);
            Some(Vec2::new(x, y))
        }
        _ => None,
    })
}

/// Moves the objectives on by the step's deaths and the hero's position.
/// A slain elite is still about (it is buried in `GameSet::Cleanup`), so its
/// mark tells it from the common monsters of its kind. Finishing the last
/// one opens the chest: one free boon pick, offered like a level-up's.
pub(crate) fn track_objectives(
    mut deaths: MessageReader<ActorDied>,
    elites: Query<(), With<Elite>>,
    hero: Query<&Transform, With<Player>>,
    mut stats: ResMut<RunStats>,
    mut pending: ResMut<crate::session::PendingBoons>,
) {
    let mut events: Vec<ObjectiveEvent> = deaths
        .read()
        .filter_map(|death| match death.kind {
            // One a summoner raised counts towards no hunt.
            ActorKind::Monster(kind) if !death.raised => {
                Some(ObjectiveEvent::Slain { kind, elite: elites.contains(death.entity) })
            }
            _ => None,
        })
        .collect();
    if let (Some(relic), Ok(hero)) = (relic_position(&stats.objectives), hero.single())
        && hero.translation.truncate().distance(relic) <= RELIC_REACH
    {
        events.push(ObjectiveEvent::RelicTaken);
    }
    // Objectives never come undone, so this turns true at most once a run.
    let chest_was_open = stats.objectives.all_done();
    for event in events {
        for index in stats.objectives.record(event) {
            info!("Objective done: {:?}", stats.objectives.0[index].objective);
        }
    }
    if !chest_was_open && stats.objectives.all_done() {
        info!("Every objective done: the chest grants a boon pick");
        pending.0 += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberbound_core::{Armor, DamageRequest, Health, Monster};
    use emberbound_domain::combat::AttackProfile;
    use emberbound_domain::command::Command;
    use emberbound_domain::objective::{EliteTrait, ObjectiveKind, ObjectiveState};

    fn goals(app: &App) -> RunObjectives {
        app.world().resource::<RunStats>().objectives.clone()
    }

    #[test]
    fn a_run_draws_a_relic_an_elite_and_a_hunt_from_its_seed() {
        let first = goals(&crate::headless_app(11));
        assert_eq!(first, goals(&crate::headless_app(11)), "the same seed draws the same");
        let mut kinds: Vec<_> = first.0.iter().map(|state| state.objective.kind()).collect();
        kinds.sort();
        assert_eq!(kinds, [ObjectiveKind::Relic, ObjectiveKind::Elite, ObjectiveKind::Hunter]);
        let named: Vec<MonsterKind> = first
            .0
            .iter()
            .filter_map(|state| match state.objective {
                Objective::Hunter { kind, .. } | Objective::Elite { kind, .. } => Some(kind),
                Objective::Relic { .. } => None,
            })
            .collect();
        assert_eq!(named.len(), 2);
        assert!(named.iter().all(|kind| roster(&Tuning::default(), RealmId::Emberwood).contains(kind)));
        let draws: std::collections::BTreeSet<String> =
            (1..20).map(|seed| format!("{:?}", goals(&crate::headless_app(seed)))).collect();
        assert!(draws.len() > 1, "every seed draws the same");
    }

    #[test]
    fn the_relic_lies_on_walkable_ground_out_of_the_start() {
        for seed in 1..10 {
            let app = crate::headless_app(seed);
            let relic = relic_position(&goals(&app)).expect("the ground around the start has room");
            let Terrain::Endless(world) = app.world().resource::<Terrain>() else { panic!("an endless run") };
            let mut ground = world.clone();
            let start = Vec2::from(ground.spawn_point());
            let distance = relic.distance(start) / emberbound_domain::world::TILE_SIZE;
            assert!((24.0..=41.0).contains(&distance), "seed {seed}: {distance} tiles");
            let (x, y) = WorldMap::tile_coords(relic.x, relic.y);
            assert!(ground.tile_at(x, y).is_walkable(), "seed {seed}: the relic lies on {x}, {y}");
        }
    }

    #[test]
    fn kills_of_the_hunted_kind_move_the_hunt_on_and_complete_it() {
        let mut app = crate::headless_app(3);
        app.world_mut().resource_mut::<RunStats>().objectives.0 =
            vec![ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Bat, count: 2 })];
        let die = |app: &mut App, kind| {
            app.world_mut().write_message(ActorDied {
                entity: Entity::PLACEHOLDER,
                kind: ActorKind::Monster(kind),
                position: Vec2::ZERO,
                raised: false,
            });
        };
        die(&mut app, MonsterKind::Slime);
        die(&mut app, MonsterKind::Bat);
        app.update();
        assert_eq!(goals(&app).0[0].progress, 1);
        assert!(!goals(&app).all_done());
        die(&mut app, MonsterKind::Bat);
        die(&mut app, MonsterKind::Bat);
        app.update();
        assert_eq!(goals(&app).0[0].progress, 2, "a finished hunt takes no more");
        assert!(goals(&app).all_done());
    }

    #[test]
    fn raised_monsters_never_move_a_hunt_on() {
        let mut app = crate::headless_app(3);
        app.world_mut().resource_mut::<RunStats>().objectives.0 =
            vec![ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Leech, count: 2 })];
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
        app.world_mut().resource_mut::<RunStats>().objectives.0 = vec![
            ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Bat, count: 1 }),
            ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Slime, count: 1 }),
        ];
        let die = |app: &mut App, kind| {
            app.world_mut().write_message(ActorDied {
                entity: Entity::PLACEHOLDER,
                kind: ActorKind::Monster(kind),
                position: Vec2::ZERO,
                raised: false,
            });
        };
        app.update();
        let before = pending_boons(&app);
        die(&mut app, MonsterKind::Bat);
        app.update();
        assert_eq!(pending_boons(&app), before, "one of two done opens nothing");
        die(&mut app, MonsterKind::Slime);
        app.update();
        assert!(goals(&app).all_done());
        assert_eq!(pending_boons(&app), before + 1, "the chest is one boon pick");
        // Back to fighting, so the step reads these deaths while the pick waits.
        app.world_mut()
            .resource_mut::<NextState<emberbound_core::RunPhase>>()
            .set(emberbound_core::RunPhase::Fighting);
        die(&mut app, MonsterKind::Slime);
        die(&mut app, MonsterKind::Bat);
        app.update();
        assert_eq!(goals(&app).0[0].progress, 1, "the step ran");
        assert_eq!(pending_boons(&app), before + 1, "and opens once");
    }

    #[test]
    fn a_run_without_objectives_has_no_chest() {
        let mut app = crate::headless_app(3);
        app.world_mut().resource_mut::<RunStats>().objectives.0.clear();
        app.update();
        let before = pending_boons(&app);
        app.world_mut().write_message(ActorDied {
            entity: Entity::PLACEHOLDER,
            kind: ActorKind::Monster(MonsterKind::Bat),
            position: Vec2::ZERO,
            raised: false,
        });
        app.update();
        assert_eq!(pending_boons(&app), before);
    }

    #[test]
    fn walking_onto_the_relic_takes_it_once() {
        let mut app = crate::headless_app(5);
        let relic = relic_position(&goals(&app)).unwrap();
        app.update();
        assert_eq!(goals(&app).completed(), 0, "the relic lies away from the start");
        app.world_mut()
            .resource_mut::<emberbound_core::CommandQueue>()
            .push_back(Command::Teleport { pos: (relic.x, relic.y) });
        app.update();
        app.update();
        let taken = goals(&app);
        assert_eq!(taken.completed(), 1);
        let relic = taken.0.iter().find(|state| state.objective.kind() == ObjectiveKind::Relic);
        assert_eq!(relic.map(|state| state.progress), Some(1), "{taken:?}");
        app.update();
        assert_eq!(goals(&app), taken, "taken once");
    }

    /// A run whose only objective is an elite of `kind` with `quirk`.
    fn hunting_an_elite(seed: u64, kind: MonsterKind, quirk: EliteTrait) -> App {
        let mut app = crate::headless_app(seed);
        app.world_mut().resource_mut::<RunStats>().objectives.0 =
            vec![ObjectiveState::new(Objective::Elite { kind, quirk })];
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
