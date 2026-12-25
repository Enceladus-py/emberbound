//! Monsters that go off (their spec's `bursts`, #598): Kumsar's beetle and
//! Kulzar's cinder bomb. Once near the hero one stops, a mark shows how far
//! it will reach, and when its fuse is out it bursts: the hero and every other
//! monster within reach are hurt, and it is gone (a kill like any other, so
//! luring one into the horde pays). Felled before that, it never bursts.

use bevy::prelude::*;
use emberbound_core::{
    Armor, Body, DamageRequest, FxKind, FxRequest, GameState, Health, Monster, Player, ScreenShake, SpriteId,
    SpriteLibrary, Velocity, layer,
};
use emberbound_domain::bestiary::Burst;
use emberbound_domain::combat::AttackProfile;

const MARK_FPS: f32 = 6.0;
const IMPACT_FPS: f32 = 14.0;
/// Marks lie on the ground, under everything standing in them.
const MARK_Z: f32 = layer::SHADOW + 0.5;
const IMPACT_SHAKE: f32 = 0.12;

/// A monster that bursts, and the seconds left once its fuse is lit.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Fuse {
    burst: Burst,
    left: Option<f32>,
}

impl Fuse {
    pub fn new(burst: Burst) -> Self {
        Self { burst, left: None }
    }
}

/// Where a burst will be, on the ground.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct BurstMark {
    owner: Entity,
}

type Hero<'w, 's> = Single<'w, 's, (Entity, &'static Transform, &'static Body), With<Player>>;

#[allow(clippy::too_many_arguments)]
pub(super) fn burst(
    time: Res<Time>,
    sprites: Res<SpriteLibrary>,
    hero: Hero,
    mut bursters: Query<(Entity, &Transform, &Health, &Armor, &mut Fuse, &mut Velocity), With<Monster>>,
    monsters: Query<(Entity, &Transform, &Body), With<Monster>>,
    marks: Query<(Entity, &BurstMark)>,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
    mut shake: ResMut<ScreenShake>,
    mut commands: Commands,
) {
    for (mark, of) in &marks {
        if !bursters.contains(of.owner) {
            commands.entity(mark).try_despawn();
        }
    }
    let (hero, hero_at, hero_body) = *hero;
    let feet = hero_at.translation.truncate();
    for (entity, transform, health, armor, mut fuse, mut velocity) in &mut bursters {
        if health.is_dead() {
            continue;
        }
        let (at, burst) = (transform.translation.truncate(), fuse.burst);
        let Some(left) = fuse.left else {
            if at.distance(feet) <= burst.within {
                fuse.left = Some(burst.fuse);
                velocity.0 = Vec2::ZERO;
                let scale = 2.0 * burst.radius / sprites.size(SpriteId::MeteorMark).x;
                commands.spawn((
                    BurstMark { owner: entity },
                    sprites.animated(SpriteId::MeteorMark, MARK_FPS),
                    Transform::from_translation(at.extend(MARK_Z)).with_scale(Vec3::new(scale, scale, 1.0)),
                    DespawnOnExit(GameState::InRun),
                ));
            }
            continue;
        };
        velocity.0 = Vec2::ZERO;
        let left = left - time.delta_secs();
        fuse.left = Some(left);
        if left > 0.0 {
            continue;
        }
        let blow = AttackProfile::flat(burst.damage, burst.knockback);
        if at.distance(feet) <= burst.radius + hero_body.radius {
            damage.write(DamageRequest { target: hero, attack: blow, origin: at });
        }
        for (other, there, body) in &monsters {
            if other != entity && there.translation.truncate().distance(at) <= burst.radius + body.radius {
                damage.write(DamageRequest { target: other, attack: blow, origin: at });
            }
        }
        let end = AttackProfile::flat(health.0.current() + armor.0, 0.0);
        damage.write(DamageRequest { target: entity, attack: end, origin: at });
        let scale = 2.0 * burst.radius / sprites.size(SpriteId::FlameNova).x;
        commands.spawn((
            sprites.one_shot(SpriteId::FlameNova, IMPACT_FPS),
            Transform::from_translation(at.extend(layer::FX)).with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
        fx.write(FxRequest::at(FxKind::EmberBurst, at));
        shake.add(IMPACT_SHAKE);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;

    const BURST: Burst = Burst { within: 20.0, fuse: 0.5, radius: 40.0, damage: 10.0, knockback: 0.0 };

    fn foe(app: &mut App, x: f32) -> Entity {
        app.world_mut()
            .spawn((
                Monster { kind: MonsterKind::CinderBomb, xp_reward: 1 },
                Transform::from_xyz(x, 0.0, 0.0),
                Body { radius: 5.0, walks: true },
                Health::full(30.0),
                Armor(0.0),
                Velocity(Vec2::X),
            ))
            .id()
    }

    /// A burster `x` from the hero (who stands at 0), one foe beside it and
    /// one far off.
    fn setup(x: f32) -> (App, [Entity; 4]) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(emberbound_core::CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_systems(Update, burst);
        let hero =
            app.world_mut().spawn((Player, Transform::default(), Body { radius: 5.0, walks: true })).id();
        let (bomb, beside, far) = (foe(&mut app, x), foe(&mut app, x + 30.0), foe(&mut app, x + 300.0));
        app.world_mut().entity_mut(bomb).insert(Fuse::new(BURST));
        app.update();
        (app, [hero, bomb, beside, far])
    }

    /// Whom the burst struck over the next `steps`.
    fn struck(app: &mut App, steps: usize) -> Vec<Entity> {
        let mut all = Vec::new();
        for _ in 0..steps {
            app.update();
            let mut hits = app.world_mut().resource_mut::<Messages<DamageRequest>>();
            all.extend(hits.drain().map(|hit| hit.target));
        }
        all
    }

    fn marks(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query::<&BurstMark>().iter(world).count()
    }

    #[test]
    fn it_stops_shows_its_reach_and_bursts_on_the_hero_and_the_horde_alike() {
        let (mut app, [hero, bomb, beside, _]) = setup(15.0);
        assert_eq!(marks(&mut app), 1);
        assert!(struck(&mut app, 3).is_empty(), "the fuse still burns");
        assert_eq!(app.world().get::<Velocity>(bomb).unwrap().0, Vec2::ZERO);
        let mut hit = struck(&mut app, 3);
        hit.truncate(3);
        assert_eq!(hit, [hero, beside, bomb]);
    }

    #[test]
    fn stepping_back_in_time_or_felling_it_saves_the_hero() {
        let (mut app, [hero, ..]) = setup(15.0);
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation.x = -60.0;
        let hit = struck(&mut app, 6);
        assert!(!hit.is_empty() && !hit.contains(&hero));

        let (mut app, [_, bomb, ..]) = setup(15.0);
        app.world_mut().entity_mut(bomb).despawn();
        assert!(struck(&mut app, 8).is_empty());
        assert_eq!(marks(&mut app), 0, "and its mark goes with it");

        let (mut app, _) = setup(90.0);
        assert!(struck(&mut app, 8).is_empty(), "far from the hero nothing lights it");
    }
}
