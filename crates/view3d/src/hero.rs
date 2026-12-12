//! The hero as a blocky low-poly figure: stands where the 2D hero is, turns
//! the way they face, swings their legs and arms as they walk, and swings
//! the sword when they strike. Every hero shares this one figure for now.

use bevy::prelude::*;
use emberbound_core::{Facing, GameCue, GameState, Player, Velocity};

use crate::lowpoly::LowPoly;
use crate::props::{BARK, BARK_DARK, COAL, GOLD, MAROON, NAVY, Outlined, Props, RED, SKIN, STEEL};
use crate::{ground_direction, to_3d};

/// World units to the figure's unit: about as tall on screen as the 16x16
/// hero sprite.
const FIGURE_SCALE: f32 = 18.0;
/// The hero's feet, below the centre of the 2D sprite.
pub(crate) const FEET_Y: f32 = -7.0;
/// Radians of the walk cycle per world unit walked.
const STRIDE_PER_UNIT: f32 = 0.2;
/// The walk shows fully from this speed, in world units per second.
const FULL_GAIT_SPEED: f32 = 40.0;
/// Seconds a sword swing takes.
const SWING_SECONDS: f32 = 0.22;

/// The figure, standing in for the hidden 2D hero.
#[derive(Component, Debug, Default)]
pub(crate) struct Figure {
    /// Where the walk cycle is.
    stride: f32,
    /// How much of the walk cycle shows (eases in and out).
    gait: f32,
    /// Which way the figure faces, in radians about the vertical.
    facing: f32,
    /// Seconds left of a sword swing.
    swing: f32,
}

/// A limb swings about its pivot: legs and arms in opposite pairs.
#[derive(Component, Debug)]
pub(crate) struct Limb {
    /// +1 or -1: which half of the cycle the limb leads.
    side: f32,
    /// How far it swings, in radians.
    reach: f32,
    /// The arm that holds the sword.
    sword: bool,
}

/// The figure's body, which bobs as it walks.
#[derive(Component, Debug)]
pub(crate) struct Torso;

/// The figure's pieces, built once.
#[derive(Resource, Debug)]
pub(crate) struct FigureShapes {
    body: Outlined,
    leg: Outlined,
    arm: Outlined,
    sword_arm: Outlined,
}

impl FromWorld for FigureShapes {
    fn from_world(world: &mut World) -> Self {
        let mut body = LowPoly::default();
        body.cuboid(Vec3::new(0.0, 0.64, 0.0), Vec3::new(0.2, 0.2, 0.13), RED);
        body.cuboid(Vec3::new(0.0, 0.45, 0.0), Vec3::new(0.21, 0.04, 0.14), BARK_DARK);
        body.cuboid(Vec3::new(0.0, 0.45, 0.145), Vec3::new(0.04, 0.035, 0.01), GOLD);
        body.cuboid(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.17, 0.16, 0.16), SKIN);
        body.cuboid(Vec3::new(0.0, 1.13, -0.01), Vec3::new(0.18, 0.06, 0.17), BARK);
        body.cuboid(Vec3::new(0.0, 1.02, -0.14), Vec3::new(0.18, 0.12, 0.04), BARK);
        for x in [-0.075, 0.075] {
            body.cuboid(Vec3::new(x, 1.0, 0.162), Vec3::new(0.025, 0.035, 0.005), COAL);
        }
        // A short cape.
        body.cuboid(Vec3::new(0.0, 0.6, -0.15), Vec3::new(0.19, 0.22, 0.02), MAROON);

        let mut leg = LowPoly::default();
        leg.cuboid(Vec3::new(0.0, -0.19, 0.0), Vec3::new(0.075, 0.19, 0.09), NAVY);
        leg.cuboid(Vec3::new(0.0, -0.37, 0.02), Vec3::new(0.08, 0.05, 0.11), BARK_DARK);

        let mut arm = LowPoly::default();
        arm.cuboid(Vec3::new(0.0, -0.16, 0.0), Vec3::new(0.06, 0.16, 0.07), RED);
        arm.cuboid(Vec3::new(0.0, -0.36, 0.0), Vec3::new(0.055, 0.05, 0.06), SKIN);
        let mut sword_arm = arm.clone();
        sword_arm.cuboid(Vec3::new(0.0, -0.36, 0.08), Vec3::new(0.03, 0.03, 0.1), BARK_DARK);
        sword_arm.cuboid(Vec3::new(0.0, -0.36, 0.17), Vec3::new(0.1, 0.025, 0.025), GOLD);
        sword_arm.cuboid(Vec3::new(0.0, -0.36, 0.5), Vec3::new(0.035, 0.018, 0.3), STEEL);

        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        Self {
            body: Outlined::new(&mut meshes, &body, FIGURE_SCALE),
            leg: Outlined::new(&mut meshes, &leg, FIGURE_SCALE),
            arm: Outlined::new(&mut meshes, &arm, FIGURE_SCALE),
            sword_arm: Outlined::new(&mut meshes, &sword_arm, FIGURE_SCALE),
        }
    }
}

/// Spawns the figure once there is a hero to stand in for.
fn spawn_figure(commands: &mut Commands, props: &Props, shapes: &FigureShapes) {
    commands
        .spawn((
            Figure::default(),
            Transform::from_scale(Vec3::splat(FIGURE_SCALE)),
            Visibility::default(),
            DespawnOnExit(GameState::InRun),
        ))
        .with_children(|figure| {
            figure.spawn((props.outlined(&shapes.body, Transform::default()), Torso)).with_children(
                |torso| {
                    for (shape, at, side, reach, sword) in [
                        (&shapes.leg, Vec3::new(-0.1, 0.42, 0.0), 1.0, 0.7, false),
                        (&shapes.leg, Vec3::new(0.1, 0.42, 0.0), -1.0, 0.7, false),
                        (&shapes.arm, Vec3::new(-0.27, 0.8, 0.0), -1.0, 0.6, false),
                        (&shapes.sword_arm, Vec3::new(0.27, 0.8, 0.0), 1.0, 0.25, true),
                    ] {
                        torso.spawn((
                            props.outlined(shape, Transform::from_translation(at)),
                            Limb { side, reach, sword },
                        ));
                    }
                },
            );
        });
}

/// Stands the figure where the hero is, turned the way they face, and
/// hides the 2D hero, whose animation the figure replaces.
pub(crate) fn follow(
    time: Res<Time>,
    mut commands: Commands,
    props: Res<Props>,
    shapes: Res<FigureShapes>,
    mut cues: MessageReader<GameCue>,
    mut hero: Query<(&Transform, &Velocity, &Facing, &mut Visibility), (With<Player>, Without<Figure>)>,
    mut figure: Query<(&mut Figure, &mut Transform), Without<Player>>,
) {
    let swung = cues.read().any(|cue| *cue == GameCue::SwordSwing);
    let Ok((hero, velocity, facing, mut visibility)) = hero.single_mut() else { return };
    visibility.set_if_neq(Visibility::Hidden);
    let Ok((mut figure, mut transform)) = figure.single_mut() else {
        spawn_figure(&mut commands, &props, &shapes);
        return;
    };
    let dt = time.delta_secs();
    transform.translation = to_3d(hero.translation.truncate() + Vec2::Y * FEET_Y, 0.0);
    if facing.0.length_squared() > 1e-6 {
        let toward = ground_direction(facing.0);
        let target = toward.x.atan2(toward.z);
        let mut turn = (target - figure.facing).rem_euclid(std::f32::consts::TAU);
        if turn > std::f32::consts::PI {
            turn -= std::f32::consts::TAU;
        }
        figure.facing += turn * (1.0 - (-16.0 * dt).exp());
    }
    transform.rotation = Quat::from_rotation_y(figure.facing);
    let speed = velocity.0.length();
    figure.stride += speed * dt * STRIDE_PER_UNIT;
    let gait = (speed / FULL_GAIT_SPEED).min(1.0);
    figure.gait += (gait - figure.gait) * (1.0 - (-10.0 * dt).exp());
    figure.swing = if swung { SWING_SECONDS } else { (figure.swing - dt).max(0.0) };
}

/// Swings the limbs with the walk, bobs the body, and the sword arm with a
/// strike.
pub(crate) fn animate(
    time: Res<Time>,
    figure: Query<&Figure>,
    mut torso: Query<&mut Transform, (With<Torso>, Without<Limb>)>,
    mut limbs: Query<(&Limb, &mut Transform), Without<Torso>>,
) {
    let Ok(figure) = figure.single() else { return };
    let swing = figure.stride.sin() * figure.gait;
    let breath = (time.elapsed_secs() * 2.2).sin() * (1.0 - figure.gait);
    if let Ok(mut torso) = torso.single_mut() {
        torso.translation.y = (figure.stride * 2.0).cos().abs() * 0.04 * figure.gait + breath * 0.012;
    }
    // A strike raises the arm forward and brings it down in one arc.
    let strike = (figure.swing / SWING_SECONDS * std::f32::consts::PI).sin();
    for (limb, mut transform) in &mut limbs {
        let walk = swing * limb.side * limb.reach;
        let angle = if limb.sword && figure.swing > 0.0 { -1.9 * strike } else { walk };
        transform.rotation = Quat::from_rotation_x(angle);
    }
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<FigureShapes>();
}
