//! A monster that `splits` (Kulzar's Kizgun slime) breaks into smaller ones
//! of its kind where it fell.
//!
//! The splits are its spec's [`MonsterSpec::split_child`]: smaller and
//! weaker, worth nothing. They are spawned marked [`Raised`] by the one
//! that split, so their deaths drop nothing, count as no kill, lure no
//! boss and count towards no hunt: the slime that split was the kill.
//! They never split again, and neither does a slime a summoner raised or
//! the run's elite (a Splitting elite breaks up its own way, see
//! `elite`). Where they land is drawn from [`GameRng`], so only a realm
//! with such slimes spends draws on it.
//!
//! [`MonsterSpec::split_child`]: emberbound_domain::bestiary::MonsterSpec::split_child
//! [`GameRng`]: emberbound_core::GameRng

use bevy::prelude::*;
use emberbound_core::{ActorDied, ActorKind, Elite, Raised};

use crate::director::RunDirector;
use crate::spawning::{Spawner, actor_transform};

// How far from where a monster fell its splits land is data:
// `spawning.split_spread` in `assets/data/director.ron`.

/// Splits every monster of a splitting kind that died this step (not a
/// raised one, a split itself, nor the run's elite).
pub(crate) fn split_the_fallen(
    mut deaths: MessageReader<ActorDied>,
    elites: Query<(), With<Elite>>,
    director: Res<RunDirector>,
    mut spawner: Spawner,
) {
    for death in deaths.read() {
        let ActorKind::Monster(kind) = death.kind else { continue };
        if death.raised || elites.contains(death.entity) {
            continue;
        }
        let spec = spawner.tuning.bestiary.monster(kind, director.difficulty());
        let (Some(split), Some(child)) = (spec.splits, spec.split_child()) else { continue };
        let scale = split.size;
        let spread = spawner.tuning.director.spawning.split_spread;
        for _ in 0..split.into {
            // A split that finds no open ground is skipped.
            let Some(spot) = spawner.spot_around(death.position, spread, child.radius, !child.flies) else {
                continue;
            };
            let monster = spawner.spawn_monster(&child, spot);
            spawner.commands.entity(monster).insert((
                Raised { by: death.entity },
                actor_transform(spot).with_scale(Vec3::new(scale, scale, 1.0)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_core::{Health, Monster, Terrain, Tuning};
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::objective::EliteTrait;

    use super::*;
    use crate::dragon::test_support::app;

    /// Open ground in the test valley, roomy enough for splits to land.
    fn open_ground(app: &App) -> Vec2 {
        let tiles = app.world().resource::<Terrain>().tiles();
        (2..60)
            .flat_map(|y| (2..60).map(move |x| Vec2::new(x as f32, y as f32) * 16.0 + 8.0))
            .find(|spot| {
                [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                    .iter()
                    .all(|step| tiles.is_walkable_at(spot.x + step.x * 12.0, spot.y + step.y * 12.0, 7.0))
            })
            .expect("the valley has open ground")
    }

    fn died(app: &mut App, kind: MonsterKind, raised: bool) -> Entity {
        let entity = app.world_mut().spawn(Transform::default()).id();
        let position = open_ground(app);
        app.world_mut().write_message(ActorDied { entity, kind: ActorKind::Monster(kind), position, raised });
        entity
    }

    /// Every monster about: its kind, health, reward and who it was
    /// raised by, if anyone.
    fn monsters(app: &mut App) -> Vec<(MonsterKind, f32, u32, Option<Entity>)> {
        let world = app.world_mut();
        world
            .query::<(&Monster, &Health, Option<&Raised>)>()
            .iter(world)
            .map(|(monster, health, raised)| {
                (monster.kind, health.0.max(), monster.xp_reward, raised.map(|raised| raised.by))
            })
            .collect()
    }

    #[test]
    fn a_magma_slime_splits_in_two_smaller_slimes_worth_nothing() {
        let mut app = app(split_the_fallen);
        let slime = died(&mut app, MonsterKind::MagmaSlime, false);
        app.update();
        let spec = app.world().resource::<Tuning>().bestiary.monster(MonsterKind::MagmaSlime, 1.0);
        let child = spec.split_child().unwrap();
        let splits = monsters(&mut app);
        assert_eq!(splits.len(), 2, "{splits:?}");
        for (kind, health, reward, raised) in splits {
            assert_eq!((kind, health, reward), (MonsterKind::MagmaSlime, child.max_health, 0));
            assert!(health < spec.max_health);
            assert_eq!(raised, Some(slime), "marked: its death is no kill and drops nothing");
        }
    }

    #[test]
    fn splits_raised_slimes_and_other_kinds_do_not_split() {
        let mut app = app(split_the_fallen);
        died(&mut app, MonsterKind::MagmaSlime, true);
        died(&mut app, MonsterKind::Slime, false);
        died(&mut app, MonsterKind::Imp, false);
        app.update();
        let left = monsters(&mut app);
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn the_runs_elite_breaks_up_its_own_way() {
        let mut app = app(split_the_fallen);
        let elite = died(&mut app, MonsterKind::MagmaSlime, false);
        app.world_mut().entity_mut(elite).insert(Elite { quirk: Some(EliteTrait::Swift), size: 1.5 });
        app.update();
        let left = monsters(&mut app);
        assert!(left.is_empty(), "{left:?}");
    }
}
