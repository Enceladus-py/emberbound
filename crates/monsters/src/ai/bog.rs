//! The puddles a bog toad's spit leaves: a venomous skirmisher's spit
//! splashes where the hero stood when it was spat, once it has flown that
//! far, and leaves a puddle of venom there for a few seconds. The hero
//! standing in a puddle is poisoned by its venom ([`Poisoned`]: `combat`
//! drains the health, never below 1, and lets it wear off once they step
//! out).

use bevy::prelude::*;
use emberbound_core::{Body, GameState, Monster, Player, Poisoned, SpriteId, SpriteLibrary, Tuning, layer};
use emberbound_domain::bestiary::Venom;

const PUDDLE_FPS: f32 = 2.0;
/// A puddle lies on the ground, under everything standing in it.
const PUDDLE_Z: f32 = layer::SHADOW + 0.3;
// How wide a spit's puddle is, and how long it lasts, are data:
// `ai.ground.puddle_radius` and `puddle_seconds` in
// `assets/data/bestiary.ron`.
/// Alpha steps of the fade-out over the last third of a puddle's life.
const FADE_STEPS: f32 = 6.0;

/// A venomous skirmisher, and its spit still in flight: where each will
/// splash, and in how many seconds.
#[derive(Component, Debug, Clone, PartialEq)]
pub(super) struct Spitter {
    venom: Venom,
    in_flight: Vec<(Vec2, f32)>,
}

impl Spitter {
    pub fn new(venom: Venom) -> Self {
        Self { venom, in_flight: Vec::new() }
    }

    /// A spit aimed at `target`, landing in `seconds`.
    pub fn spat(&mut self, target: Vec2, seconds: f32) {
        self.in_flight.push((target, seconds));
    }
}

/// One puddle of venom on the ground.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Puddle {
    venom: Venom,
    /// How wide it is, and how long it lasts in all.
    radius: f32,
    seconds: f32,
    /// Seconds left of its life.
    left: f32,
}

/// Spills a puddle of `venom`, `radius` wide and lasting `seconds`, at
/// `at`: a toad's spit where it lands, or a pool a boss leaves behind (the
/// Scorpion queen's).
pub(crate) fn spill(
    commands: &mut Commands,
    sprites: &SpriteLibrary,
    at: Vec2,
    venom: Venom,
    radius: f32,
    seconds: f32,
) {
    let scale = 2.0 * radius / sprites.size(SpriteId::PoisonPuddle).x;
    commands.spawn((
        sprites.animated(SpriteId::PoisonPuddle, PUDDLE_FPS),
        Transform::from_translation(at.extend(PUDDLE_Z)).with_scale(Vec3::new(scale, scale, 1.0)),
        Puddle { venom, radius, seconds, left: seconds },
        DespawnOnExit(GameState::InRun),
    ));
}

type Hero<'w, 's> =
    Single<'w, 's, (Entity, &'static Transform, &'static Body, Option<&'static mut Poisoned>), With<Player>>;

/// Splashes spit that has landed into puddles, poisons the hero standing
/// in any puddle (by the strongest; puddles that overlap don't add up),
/// and ages the puddles, fading each over its last third and drying it up
/// once its time is over.
pub(super) fn fester(
    time: Res<Time>,
    sprites: Res<SpriteLibrary>,
    tuning: Res<Tuning>,
    mut hero: Hero,
    mut toads: Query<&mut Spitter, (With<Monster>, Without<Player>)>,
    mut puddles: Query<
        (Entity, &Transform, &mut Puddle, Option<&mut Sprite>),
        (Without<Monster>, Without<Player>),
    >,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let ground = &tuning.bestiary.ai.ground;
    for mut spitter in &mut toads {
        if spitter.in_flight.is_empty() {
            continue;
        }
        let venom = spitter.venom;
        spitter.in_flight.retain_mut(|(at, left)| {
            *left -= dt;
            if *left > 0.0 {
                return true;
            }
            spill(&mut commands, &sprites, *at, venom, ground.puddle_radius, ground.puddle_seconds);
            false
        });
    }

    let (hero_entity, hero_at, body, poisoned) = &mut *hero;
    let feet = hero_at.translation.truncate();
    let venom = puddles
        .iter()
        .filter(|(_, at, puddle, _)| at.translation.truncate().distance(feet) <= puddle.radius + body.radius)
        .map(|(_, _, puddle, _)| puddle.venom)
        .reduce(|a, b| Venom {
            per_second: a.per_second.max(b.per_second),
            seconds: a.seconds.max(b.seconds),
        });
    if let Some(Venom { per_second, seconds }) = venom {
        let fresh = Poisoned { per_second, remaining: seconds };
        super::poison_hero(&mut commands, *hero_entity, poisoned.as_mut(), fresh);
    }

    for (entity, _, mut puddle, sprite) in &mut puddles {
        puddle.left -= dt;
        if puddle.left <= 0.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        let share = puddle.left / puddle.seconds;
        let alpha = ((share * 3.0).min(1.0) * FADE_STEPS).ceil() / FADE_STEPS;
        if let Some(mut sprite) = sprite
            && sprite.color.alpha() != alpha
        {
            sprite.color.set_alpha(alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::bestiary::{Bestiary, MonsterKind};

    use super::*;

    const DT: f32 = 0.1;
    /// The shipped puddle.
    const PUDDLE_RADIUS: f32 = 10.0;
    const PUDDLE_SECONDS: f32 = 4.0;

    #[test]
    fn the_tests_play_the_shipped_puddle() {
        let ground = Bestiary::shipped().ai.ground;
        assert_eq!((ground.puddle_radius, ground.puddle_seconds), (PUDDLE_RADIUS, PUDDLE_SECONDS));
    }

    fn venom() -> Venom {
        Bestiary::shipped().monster(MonsterKind::BogToad, 1.0).venom.expect("bog toads are venomous")
    }

    fn app() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .add_systems(Update, fester);
        let hero = app
            .world_mut()
            .spawn((Player, Body { radius: 5.0, walks: true }, Transform::from_xyz(500.0, 0.0, 0.0)))
            .id();
        let toad = app
            .world_mut()
            .spawn((
                Monster { kind: MonsterKind::BogToad, xp_reward: 1 },
                Spitter::new(venom()),
                Transform::default(),
            ))
            .id();
        // The first update only starts the clock.
        app.update();
        (app, hero, toad)
    }

    fn puddles(app: &mut App) -> Vec<Vec2> {
        let world = app.world_mut();
        world.query::<(&Puddle, &Transform)>().iter(world).map(|(_, t)| t.translation.truncate()).collect()
    }

    #[test]
    fn spit_splashes_into_a_puddle_where_it_lands_that_dries_up() {
        let (mut app, _, toad) = app();
        app.world_mut().get_mut::<Spitter>(toad).unwrap().spat(Vec2::new(60.0, 0.0), 0.5);
        for _ in 0..4 {
            app.update();
        }
        assert!(puddles(&mut app).is_empty(), "still in flight");
        app.update();
        app.update();
        assert_eq!(puddles(&mut app), [Vec2::new(60.0, 0.0)], "it splashed where it was aimed");
        for _ in 0..(PUDDLE_SECONDS / DT).round() as usize + 1 {
            app.update();
        }
        assert!(puddles(&mut app).is_empty(), "the puddle dries up after its seconds");
    }

    #[test]
    fn the_hero_in_a_puddle_is_poisoned() {
        let (mut app, hero, _) = app();
        let venom = venom();
        app.world_mut().spawn((
            Transform::default(),
            Puddle { venom, radius: PUDDLE_RADIUS, seconds: PUDDLE_SECONDS, left: 3.0 },
        ));
        app.update();
        assert_eq!(app.world().get::<Poisoned>(hero), None, "far from the puddle");
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation =
            Vec3::new(PUDDLE_RADIUS + 4.0, 0.0, 0.0);
        app.update();
        assert_eq!(
            app.world().get::<Poisoned>(hero),
            Some(&Poisoned { per_second: venom.per_second, remaining: venom.seconds })
        );
    }
}
