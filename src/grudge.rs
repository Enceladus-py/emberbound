//! The grudge (#559), as the app keeps it through a run: whether the elite
//! that remembers the hero was beaten, and which lesser monster struck the
//! hero down. The session starts the run with the profile's grudge and
//! writes the outcome back when the run ends; `monsters` brings the elite in.
//! What makes, keeps or settles one is the domain's
//! (`emberbound_domain::grudge`).

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, Dragon, GrudgeFoe, Health, HeroState, Monster, RunStats, ShadeFoe, Terrain, Tuning,
};
use emberbound_domain::analytics::likely_cause;
use emberbound_domain::bestiary::Foe;
use emberbound_domain::grudge::killer;
use emberbound_domain::world::{Tile, WorldMap};

/// Notes the grudge elite's fall, and who most likely felled the hero: the
/// nearest foe standing, as the play stats have it (`likely_cause`). A fall
/// on a molten bank is the lava's.
pub(crate) fn track_grudge(
    mut deaths: MessageReader<ActorDied>,
    elites: Query<(), With<GrudgeFoe>>,
    // One's own shade (#627) is nobody to hold a grudge against.
    monsters: Query<(&Transform, &Monster, &Health), Without<ShadeFoe>>,
    dragons: Query<(&Transform, &Dragon, &Health)>,
    hero: Res<HeroState>,
    tuning: Res<Tuning>,
    terrain: Res<Terrain>,
    mut stats: ResMut<RunStats>,
) {
    for death in deaths.read() {
        // Still about: the dead are buried in `GameSet::Cleanup`.
        if elites.contains(death.entity) {
            stats.grudge.settled = true;
            stats.grudge.gold = tuning.director.grudge.gold;
        }
        if death.kind != ActorKind::Hero {
            continue;
        }
        let (x, y) = WorldMap::tile_coords(death.position.x, death.position.y);
        let burnt = tuning.realms.spec(hero.realm).lava.is_some() && terrain.tiles().tile(x, y) == Tile::Sand;
        let away = |at: &Transform| at.translation.truncate().distance(death.position);
        let foes = monsters
            .iter()
            .filter(|(.., health)| !health.is_dead())
            .map(|(at, monster, _)| (Foe::Monster(monster.kind), away(at)))
            .chain(
                dragons
                    .iter()
                    .filter(|(.., health)| !health.is_dead())
                    .map(|(at, dragon, _)| (Foe::Boss(dragon.kind), away(at))),
            );
        stats.grudge.killer = if burnt { None } else { killer(likely_cause(foes, false)) };
    }
}

#[cfg(test)]
mod tests {
    use emberbound_core::{CommandQueue, DailyRun, Elite, GameState, PlayerProfile, RunPhase};
    use emberbound_domain::bestiary::{BossKind, MonsterKind};
    use emberbound_domain::command::Command;
    use emberbound_domain::grudge::{Grudge, GrudgeName};

    use super::*;

    const HELD: Grudge = Grudge { kind: MonsterKind::Yeti, name: GrudgeName::Kindar };

    /// A run under way (from `day`'s daily, if given) that began with `held`.
    fn run(held: Option<Grudge>, day: Option<u32>) -> App {
        let mut app = crate::headless_gameplay();
        app.world_mut().resource_mut::<PlayerProfile>().grudge = held;
        app.world_mut().resource_mut::<DailyRun>().day = day;
        push(&mut app, Command::StartRun { seed: Some(3) });
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(state(&app), GameState::InRun);
        app
    }

    fn push(app: &mut App, command: Command) {
        app.world_mut().resource_mut::<CommandQueue>().push_back(command);
    }

    fn state(app: &App) -> GameState {
        *app.world().resource::<State<GameState>>().get()
    }

    fn hero(app: &mut App) -> Vec3 {
        let mut heroes = app.world_mut().query_filtered::<&Transform, With<emberbound_core::Player>>();
        heroes.single(app.world()).unwrap().translation
    }

    /// Strikes the hero down with `foe` beside them, and nothing else about.
    fn fall_to(app: &mut App, foe: Option<Foe>) {
        let about: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, Or<(With<Monster>, With<Dragon>)>>()
            .iter(app.world())
            .collect();
        for entity in about {
            app.world_mut().despawn(entity);
        }
        let near = (Transform::from_translation(hero(app) + Vec3::X * 20.0), Health::full(10.0));
        match foe {
            Some(Foe::Monster(kind)) => _ = app.world_mut().spawn((near, Monster { kind, xp_reward: 1 })),
            Some(Foe::Boss(kind)) => _ = app.world_mut().spawn((near, Dragon { kind, xp_reward: 1 })),
            None => {}
        }
        push(app, Command::Hurt { amount: 100_000.0 });
        app.update();
    }

    /// Plays on until the run is over, and gives the grudge then held.
    fn over(app: &mut App) -> Option<Grudge> {
        for _ in 0..300 {
            app.update();
            if state(app) == GameState::GameOver {
                return app.world().resource::<PlayerProfile>().grudge;
            }
        }
        panic!("the run never ended");
    }

    #[test]
    fn the_monster_that_strikes_the_hero_down_is_remembered() {
        let mut app = run(None, None);
        fall_to(&mut app, Some(Foe::Monster(MonsterKind::Bat)));
        assert_eq!(over(&mut app).map(|grudge| grudge.kind), Some(MonsterKind::Bat));
        // The next run starts with it.
        push(&mut app, Command::StartRun { seed: Some(4) });
        for _ in 0..5 {
            app.update();
        }
        let foe = app.world().resource::<RunStats>().grudge.foe;
        assert_eq!(foe.map(|grudge| grudge.kind), Some(MonsterKind::Bat));
    }

    #[test]
    fn a_boss_or_nobody_leaves_the_grudge_as_it_was() {
        for held in [None, Some(HELD)] {
            for foe in [None, Some(Foe::Boss(BossKind::ALL[0]))] {
                let mut app = run(held, None);
                fall_to(&mut app, foe);
                assert_eq!(over(&mut app), held, "{foe:?}");
            }
        }
    }

    #[test]
    fn a_daily_neither_brings_a_grudge_nor_makes_one() {
        let mut app = run(Some(HELD), Some(100));
        assert_eq!(app.world().resource::<RunStats>().grudge.foe, None);
        fall_to(&mut app, Some(Foe::Monster(MonsterKind::Bat)));
        assert_eq!(over(&mut app), Some(HELD));
    }

    #[test]
    fn a_hero_who_paid_to_rise_and_then_left_holds_no_new_grudge() {
        let mut app = run(None, None);
        app.world_mut().resource_mut::<PlayerProfile>().gold = 100;
        fall_to(&mut app, Some(Foe::Monster(MonsterKind::Bat)));
        assert_eq!(app.world().resource::<RunStats>().grudge.killer, Some(MonsterKind::Bat));
        // The offer comes once the fall's aftermath is over; before that the
        // fight drops the answer.
        let fallen = |app: &App| *app.world().resource::<State<RunPhase>>().get() == RunPhase::Fallen;
        for _ in 0..200 {
            if fallen(&app) {
                break;
            }
            app.update();
        }
        assert!(fallen(&app), "a revive is offered");
        push(&mut app, Command::Revive);
        for _ in 0..5 {
            app.update();
        }
        assert!(!fallen(&app));
        assert_eq!(app.world().resource::<PlayerProfile>().gold, 0, "the revive was paid");
        assert_eq!(app.world().resource::<RunStats>().grudge.killer, None);
        push(&mut app, Command::Pause);
        push(&mut app, Command::LeaveRun);
        assert_eq!(over(&mut app), None);
    }

    /// The elite waits for its time and for the boss to fall, comes once,
    /// and beaten is settled: gone from the profile, its gold paid.
    #[test]
    fn it_comes_once_when_no_boss_is_out_and_pays_when_beaten() {
        let mut app = run(Some(HELD), None);
        let elites = |app: &mut App| {
            let mut foes = app.world_mut().query::<(Entity, &GrudgeFoe, &Elite, &Monster, &Health)>();
            foes.iter(app.world())
                .map(|(entity, foe, elite, monster, health)| {
                    assert_eq!((foe.0, monster.kind, elite.quirk), (HELD, HELD.kind, None));
                    (entity, health.max())
                })
                .collect::<Vec<_>>()
        };
        app.update();
        assert!(elites(&mut app).is_empty(), "too early");
        let far = Transform::from_xyz(1e5, 0.0, 0.0);
        let boss = Dragon { kind: BossKind::ALL[0], xp_reward: 1 };
        let boss = app.world_mut().spawn((boss, far, Health::full(10.0))).id();
        app.world_mut().resource_mut::<Tuning>().director.grudge.arrives_after = 0.0;
        for _ in 0..5 {
            app.update();
        }
        assert!(elites(&mut app).is_empty(), "a boss is out");
        app.world_mut().despawn(boss);
        for _ in 0..5 {
            app.update();
        }
        let come = elites(&mut app);
        assert_eq!(come.len(), 1);
        let kind = Tuning::default().bestiary.monster(HELD.kind, 1.0);
        assert!(come[0].1 >= kind.max_health * 7.0);

        push(&mut app, Command::SmiteMonsters);
        for _ in 0..5 {
            app.update();
        }
        assert!(elites(&mut app).is_empty(), "it comes once");
        let gold = Tuning::default().director.grudge.gold;
        let grudge = app.world().resource::<RunStats>().grudge;
        assert_eq!((grudge.settled, grudge.gold), (true, gold));
        fall_to(&mut app, None);
        assert_eq!(over(&mut app), None);
        let stats = app.world().resource::<RunStats>().clone();
        assert_eq!(app.world().resource::<PlayerProfile>().gold, stats.payout(false, 0).total());
        assert_eq!(stats.payout(false, 0).grudge, gold);
    }
}
