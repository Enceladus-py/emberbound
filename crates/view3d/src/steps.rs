//! Step puffs in 3D: each stride kicks up little cubes of the ground under
//! the hero's feet, in the realm's own colours ([`GroundLook::step_puff`]):
//! grass bits that hop and fall, dust that rises and spreads, spray that
//! arcs. A hero who falls throws up a ring of the same. The flat game kicks
//! up its own steps (`world`).

use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use emberbound_core::ground::{GroundLook, StepKind};
use emberbound_core::{FxRng, GameState, HeroLanded, HeroState, Player, Terrain, Velocity};
use emberbound_domain::ports::RandomSource;
use emberbound_domain::world::WorldMap;

use crate::FEET_Y;
use crate::{ground_direction, to_3d};

/// World units walked between two puffs.
const STRIDE: f32 = 11.0;
/// Slower than this, the hero is not walking and kicks up nothing.
const MIN_SPEED: f32 = 8.0;
/// How strongly bits and spray fall back, in world units per second squared.
const GRAVITY: f32 = 160.0;
/// Specks thrown up around a hero who falls, and how fast they fly out.
const LANDING_SPECKS: usize = 16;
const LANDING_SPEED: f32 = 30.0;

/// A speck of a puff: a tiny cube that moves itself and fades by shrinking.
#[derive(Component, Debug)]
pub(crate) struct Speck {
    kind: StepKind,
    velocity: Vec3,
    age: f32,
    life: f32,
    size: f32,
}

/// World units walked since the last puff, and the speck shapes.
#[derive(Resource, Debug)]
pub(crate) struct Steps {
    walked: f32,
    cube: Handle<Mesh>,
    /// One unlit material for each colour a puff has used.
    colors: HashMap<[u8; 4], Handle<StandardMaterial>>,
}

impl FromWorld for Steps {
    fn from_world(world: &mut World) -> Self {
        let cube = world.resource_mut::<Assets<Mesh>>().add(Cuboid::from_length(1.0));
        Self { walked: 0.0, cube, colors: HashMap::new() }
    }
}

/// Kicks up a puff at the hero's feet every [`STRIDE`] walked, and a ring
/// of it all around them where they fall.
pub(crate) fn kick_up(
    time: Res<Time>,
    terrain: Res<Terrain>,
    hero: Res<HeroState>,
    screen: Res<State<GameState>>,
    mut steps: ResMut<Steps>,
    mut rng: ResMut<FxRng>,
    mut landings: MessageReader<HeroLanded>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player: Query<(&Transform, &Velocity), With<Player>>,
    mut commands: Commands,
) {
    let Ok((transform, velocity)) = player.single() else { return };
    let landed = landings.read().last().map(|landing| landing.0);
    if landed.is_none() {
        let speed = velocity.0.length();
        if speed < MIN_SPEED {
            steps.walked = 0.0;
            return;
        }
        steps.walked += speed * time.delta_secs();
        if steps.walked < STRIDE {
            return;
        }
        steps.walked -= STRIDE;
    }
    // The feet show below the middle on the screen, however it is turned.
    let feet = landed.unwrap_or(transform.translation.truncate()) + crate::screen_to_ground(Vec2::Y * FEET_Y);
    let (tx, ty) = WorldMap::tile_coords(feet.x, feet.y);
    let (kind, colors) = GroundLook::on(*screen.get(), hero.realm).step_puff(terrain.tiles().tile(tx, ty));
    let back = -ground_direction(velocity.0.normalize_or_zero()).normalize_or_zero();
    for i in 0..if landed.is_some() { LANDING_SPECKS } else { 3 } {
        let color = colors[i % 2];
        let key = color.to_srgba().to_u8_array();
        let material = steps
            .colors
            .entry(key)
            .or_insert_with(|| {
                materials.add(StandardMaterial { base_color: color, unlit: true, ..default() })
            })
            .clone();
        let spread = Vec2::new(rng.range(-3.0, 3.0), rng.range(-1.5, 1.5));
        let sideways = Vec3::new(rng.range(-6.0, 6.0), 0.0, rng.range(-5.0, 5.0));
        let (mut velocity, life, size) = match kind {
            StepKind::Bits => (back * 10.0 + sideways + Vec3::Y * rng.range(30.0, 44.0), 0.45, 1.6),
            StepKind::Dust => (back * 6.0 + sideways * 0.6 + Vec3::Y * rng.range(6.0, 10.0), 0.6, 1.4),
            StepKind::Splash => (sideways * 1.4 + Vec3::Y * rng.range(34.0, 48.0), 0.35, 1.2),
        };
        if landed.is_some() {
            let around = std::f32::consts::TAU * i as f32 / LANDING_SPECKS as f32;
            let out = LANDING_SPEED * rng.range(0.7, 1.3);
            velocity = Vec3::new(around.cos() * out, velocity.y, around.sin() * out);
        }
        commands.spawn((
            Speck { kind, velocity, age: 0.0, life: life * rng.range(0.85, 1.15), size },
            Mesh3d(steps.cube.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(to_3d(feet + spread, 0.5)).with_scale(Vec3::splat(size)),
            NotShadowCaster,
            DespawnOnExit(*screen.get()),
        ));
    }
}

/// Moves the specks, lets bits and spray fall back to the ground, grows
/// dust as it rises, and shrinks them all away.
pub(crate) fn drift(
    time: Res<Time>,
    mut specks: Query<(Entity, &mut Speck, &mut Transform)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (entity, mut speck, mut transform) in &mut specks {
        speck.age += dt;
        let left = 1.0 - speck.age / speck.life;
        if left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        if speck.kind != StepKind::Dust {
            speck.velocity.y -= GRAVITY * dt;
        }
        transform.translation += speck.velocity * dt;
        transform.translation.y = transform.translation.y.max(0.5);
        let grown = if speck.kind == StepKind::Dust { 1.0 + (1.0 - left) } else { 1.0 };
        transform.scale = Vec3::splat(speck.size * grown * left.sqrt());
    }
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<Steps>().add_message::<HeroLanded>();
}
