//! Step puffs: as the hero walks, each stride kicks up a little of the
//! ground under their feet, in the realm's own colours (grass bits in the
//! woods, dust on paths, spray in water, snow in Buzkar; see
//! [`GroundLook::step_puff`]). Presentation only. While a run is drawn in
//! 3D ([`View3d`]), the 3D view kicks up its own.

use bevy::prelude::*;
use emberbound_core::ground::{GroundLook, StepKind};
use emberbound_core::{FxRng, GameState, HeroState, Player, Terrain, Velocity, View3d, layer};
use emberbound_domain::ports::RandomSource;
use emberbound_domain::world::WorldMap;

/// World units walked between two puffs.
const STRIDE: f32 = 11.0;
/// How far below the hero's centre their feet are.
const FEET_Y: f32 = -7.0;
/// Slower than this, the hero is not walking and kicks up nothing.
const MIN_SPEED: f32 = 8.0;
/// Puffs lie on the ground, under every actor and their shadows.
const PUFF_Z: f32 = layer::SHADOW - 0.5;

/// One speck of a puff. Moves itself: it is decoration and keeps drifting
/// while gameplay is frozen.
#[derive(Component, Debug)]
struct Speck {
    kind: StepKind,
    velocity: Vec2,
    /// Height above the ground it was kicked up from.
    lift: f32,
    lift_speed: f32,
    age: f32,
    life: f32,
    color: Color,
    /// Where on the ground it was kicked up from.
    ground: Vec2,
}

/// World units walked since the last puff.
#[derive(Resource, Debug, Default)]
struct Stride(f32);

/// Kicks up a puff at the hero's feet every [`STRIDE`] walked.
fn kick_up(
    time: Res<Time>,
    view3d: Res<View3d>,
    terrain: Res<Terrain>,
    hero: Res<HeroState>,
    mut stride: ResMut<Stride>,
    mut rng: ResMut<FxRng>,
    player: Query<(&Transform, &Velocity), With<Player>>,
    mut commands: Commands,
) {
    let Ok((transform, velocity)) = player.single() else { return };
    let speed = velocity.0.length();
    if view3d.0 || speed < MIN_SPEED {
        stride.0 = 0.0;
        return;
    }
    stride.0 += speed * time.delta_secs();
    if stride.0 < STRIDE {
        return;
    }
    stride.0 -= STRIDE;
    let feet = transform.translation.truncate() + Vec2::Y * FEET_Y;
    let (tx, ty) = WorldMap::tile_coords(feet.x, feet.y);
    let (kind, colors) = GroundLook::of(hero.realm).step_puff(terrain.tiles().tile(tx, ty));
    let back = -velocity.0.normalize_or_zero();
    for i in 0..3 {
        let spread = Vec2::new(rng.range(-3.0, 3.0), rng.range(-1.5, 1.5));
        commands.spawn(speck(kind, colors[i % 2], feet + spread, back, &mut rng));
    }
}

/// A speck kicked up at `ground`, thrown a little `back` from the step.
fn speck(kind: StepKind, color: Color, ground: Vec2, back: Vec2, rng: &mut FxRng) -> impl Bundle {
    let sideways = Vec2::new(rng.range(-6.0, 6.0), rng.range(-3.0, 3.0));
    let (velocity, lift_speed, life) = match kind {
        StepKind::Bits => (back * 10.0 + sideways, rng.range(26.0, 40.0), rng.range(0.35, 0.5)),
        StepKind::Dust => (back * 6.0 + sideways * 0.6, rng.range(5.0, 9.0), rng.range(0.45, 0.65)),
        StepKind::Splash => (sideways * 1.4, rng.range(30.0, 44.0), rng.range(0.3, 0.4)),
    };
    (
        Speck { kind, velocity, lift: 0.0, lift_speed, age: 0.0, life, color, ground },
        Sprite::from_color(color, Vec2::ONE),
        Transform::from_translation(ground.extend(PUFF_Z)),
        DespawnOnExit(GameState::InRun),
    )
}

/// Bits hop and fall back, dust drifts up and spreads, spray arcs; all fade.
fn drift(
    time: Res<Time>,
    mut specks: Query<(Entity, &mut Speck, &mut Transform, &mut Sprite)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (entity, mut speck, mut transform, mut sprite) in &mut specks {
        speck.age += dt;
        let left = 1.0 - speck.age / speck.life;
        if left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let gravity = match speck.kind {
            StepKind::Bits | StepKind::Splash => 140.0,
            StepKind::Dust => 0.0,
        };
        speck.lift_speed -= gravity * dt;
        speck.lift = (speck.lift + speck.lift_speed * dt).max(0.0);
        let velocity = speck.velocity;
        speck.ground += velocity * dt;
        transform.translation = (speck.ground + Vec2::Y * speck.lift).extend(PUFF_Z);
        let size = match speck.kind {
            StepKind::Dust => 1.0 + (1.0 - left) * 2.0,
            StepKind::Bits | StepKind::Splash => 1.0,
        };
        transform.scale = Vec3::new(size, size, 1.0);
        sprite.color = speck.color.with_alpha(left.min(1.0));
    }
}

/// Presentation: the hero kicks up the ground as they walk.
pub(crate) fn register_view(app: &mut App) {
    app.init_resource::<View3d>().init_resource::<Stride>().add_systems(
        Update,
        (kick_up.run_if(emberbound_core::fighting), drift).chain().run_if(in_state(GameState::InRun)),
    );
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    fn app(view3d: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin)).add_plugins(CorePlugin);
        app.insert_resource(View3d(view3d)).add_systems(Update, kick_up).init_resource::<Stride>();
        app.world_mut().spawn((Player, Transform::default(), Velocity(Vec2::new(60.0, 0.0))));
        app
    }

    fn specks(app: &mut App) -> usize {
        app.world_mut().query::<&Speck>().iter(app.world()).count()
    }

    #[test]
    fn walking_kicks_up_a_puff_every_stride() {
        let mut app = app(false);
        app.world_mut().resource_mut::<Stride>().0 = STRIDE;
        app.update();
        assert_eq!(specks(&mut app), 3);
    }

    #[test]
    fn the_3d_view_kicks_up_its_own() {
        let mut app = app(true);
        app.world_mut().resource_mut::<Stride>().0 = STRIDE;
        app.update();
        assert_eq!(specks(&mut app), 0);
    }

    #[test]
    fn standing_still_kicks_up_nothing() {
        let mut app = app(false);
        app.world_mut().resource_mut::<Stride>().0 = STRIDE;
        let mut player = app.world_mut().query_filtered::<&mut Velocity, With<Player>>();
        player.single_mut(app.world_mut()).unwrap().0 = Vec2::ZERO;
        app.update();
        assert_eq!(specks(&mut app), 0);
    }
}
