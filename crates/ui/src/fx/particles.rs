//! One-shot effects requested through [`FxRequest`], and the level-up ring.
//!
//! Live effects are capped (#70): a long run's crowds die in heaps, and
//! every spark and ember is a sprite to move and draw. Past the cap a burst
//! is cut short and a spark or puff is skipped. Low graphics quality lowers
//! the caps and thins each burst; the effects' own rng ([`FxRng`]) is the
//! only one they draw from, so neither changes a run.

use std::f32::consts::TAU;

use bevy::prelude::*;
use emberbound_core::{
    FxKind, FxRequest, FxRng, GameState, LeveledUp, Player, PlayerProfile, SpriteId, SpriteLibrary, layer,
};
use emberbound_domain::ports::RandomSource;
use emberbound_domain::profile::GraphicsQuality;

use crate::theme;

const SPARK_FPS: f32 = 24.0;
const PUFF_FPS: f32 = 14.0;
const EMBER_LIFETIME: f32 = 0.7;
/// Downward pull on burst embers, world units per second squared.
const EMBER_GRAVITY: f32 = 90.0;
const RING_SPEED: f32 = 74.0;

/// How many effects may be alive at once, and how many make one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Budget {
    /// Flying embers (bursts and level-up rings).
    pub embers: usize,
    /// Hit sparks and death puffs.
    pub flares: usize,
    /// Embers in one burst: drawn from this range.
    pub burst: (f32, f32),
    /// Embers in the level-up ring.
    pub ring: usize,
}

const HIGH: Budget = Budget { embers: 480, flares: 160, burst: (10.0, 15.0), ring: 18 };
const LOW: Budget = Budget { embers: 120, flares: 48, burst: (4.0, 6.0), ring: 8 };

pub(crate) fn budget(quality: GraphicsQuality) -> Budget {
    match quality {
        GraphicsQuality::Low => LOW,
        GraphicsQuality::High => HIGH,
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (play_requests, ring_on_level_up, move_embers).chain().run_if(in_state(GameState::InRun)),
    );
}

/// A hit spark or a death puff: one short animation, counted for the cap.
#[derive(Component)]
struct Flare;

/// A flying ember. Moves itself (no `Velocity`): it is decoration and must
/// keep drifting while gameplay is frozen for a boon choice.
#[derive(Component)]
struct Ember {
    velocity: Vec2,
    gravity: f32,
    age: f32,
    size: f32,
    tint: Color,
}

fn ember(
    library: &SpriteLibrary,
    position: Vec2,
    velocity: Vec2,
    gravity: f32,
    size: f32,
    tint: Color,
) -> impl Bundle {
    (
        DespawnOnExit(GameState::InRun),
        Ember { velocity, gravity, age: 0.0, size, tint },
        Sprite { color: tint, ..library.sprite(SpriteId::EmberOrb) },
        Transform::from_translation(position.extend(layer::FX)).with_scale(Vec3::splat(size)),
    )
}

#[allow(clippy::too_many_arguments)]
fn play_requests(
    mut commands: Commands,
    mut requests: MessageReader<FxRequest>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    mut rng: ResMut<FxRng>,
    embers: Query<(), With<Ember>>,
    flares: Query<(), With<Flare>>,
) {
    let budget = budget(profile.settings.graphics);
    let (mut live_embers, mut live_flares) = (embers.iter().count(), flares.iter().count());
    for request in requests.read() {
        let mut position = request.position;
        if request.spread > 0.0 {
            position += rng.direction() * rng.range(0.0, request.spread);
        }
        let at = Transform::from_translation(position.extend(layer::FX));
        match request.kind {
            FxKind::HitSpark | FxKind::DeathPuff => {
                if live_flares >= budget.flares {
                    continue;
                }
                live_flares += 1;
                let (sprite, fps) = match request.kind {
                    FxKind::HitSpark => (SpriteId::Spark, SPARK_FPS),
                    _ => (SpriteId::Puff, PUFF_FPS),
                };
                commands.spawn((DespawnOnExit(GameState::InRun), Flare, library.one_shot(sprite, fps), at));
            }
            FxKind::EmberBurst => {
                let wanted = rng.range(budget.burst.0, budget.burst.1) as usize;
                let count = wanted.min(budget.embers.saturating_sub(live_embers));
                live_embers += count;
                for _ in 0..count {
                    let velocity = rng.direction() * rng.range(35.0, 95.0) + Vec2::Y * 25.0;
                    let size = rng.range(0.55, 1.0);
                    commands.spawn(ember(&library, position, velocity, EMBER_GRAVITY, size, Color::WHITE));
                }
            }
        }
    }
}

/// A level-up throws an even ring of golden embers out from the hero.
fn ring_on_level_up(
    mut commands: Commands,
    mut levels: MessageReader<LeveledUp>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    hero: Single<&Transform, With<Player>>,
) {
    let centre = hero.translation.truncate();
    let ring = budget(profile.settings.graphics).ring;
    for _ in levels.read() {
        for i in 0..ring {
            let direction = Vec2::from_angle(TAU * i as f32 / ring as f32);
            commands.spawn(ember(
                &library,
                centre + direction * 6.0,
                direction * RING_SPEED,
                0.0,
                0.9,
                theme::XP,
            ));
        }
    }
}

fn move_embers(
    time: Res<Time>,
    mut commands: Commands,
    mut embers: Query<(Entity, &mut Ember, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (entity, mut ember, mut transform, mut sprite) in &mut embers {
        ember.age += dt;
        let t = ember.age / EMBER_LIFETIME;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        ember.velocity.y -= ember.gravity * dt;
        // Air drag: the burst is fast at first and then lingers.
        ember.velocity *= (-2.2 * dt).exp();
        transform.translation += (ember.velocity * dt).extend(0.0);
        transform.scale = Vec3::splat(ember.size * (1.0 - 0.7 * t));
        sprite.color = ember.tint.with_alpha(1.0 - t * t);
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    fn app(quality: GraphicsQuality) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin));
        app.world_mut().resource_mut::<PlayerProfile>().settings.graphics = quality;
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        app
    }

    /// Asks for `bursts` ember bursts and as many sparks in one frame, and
    /// counts the embers and flares alive after it.
    fn flood(app: &mut App, bursts: usize) -> (usize, usize) {
        for i in 0..bursts {
            let position = Vec2::splat(i as f32);
            app.world_mut().write_message(FxRequest::at(FxKind::EmberBurst, position));
            app.world_mut().write_message(FxRequest::at(FxKind::HitSpark, position));
        }
        app.update();
        let world = app.world_mut();
        (world.query::<&Ember>().iter(world).count(), world.query::<&Flare>().iter(world).count())
    }

    #[test]
    fn a_heap_of_deaths_never_spawns_past_the_cap() {
        for quality in GraphicsQuality::ALL {
            let mut app = app(quality);
            let cap = budget(quality);
            assert_eq!(flood(&mut app, 400), (cap.embers, cap.flares), "{quality:?}");
            // Already full: the next frame's bursts add nothing.
            let (embers, flares) = flood(&mut app, 50);
            assert!(embers <= cap.embers && flares <= cap.flares, "{quality:?}");
        }
    }

    #[test]
    fn low_quality_thins_every_burst() {
        let (low, _) = flood(&mut app(GraphicsQuality::Low), 1);
        let (high, _) = flood(&mut app(GraphicsQuality::High), 1);
        assert!((4..=5).contains(&low) && (10..=14).contains(&high), "low {low}, high {high}");
    }
}
