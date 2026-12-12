//! The hero: a blocky low-poly warrior whose legs and arms swing as they walk.

use crate::lowpoly::LowPoly;
use crate::scene::{
    BARK, BARK_DARK, COAL, GOLD, MAROON, NAVY, Palette, RED, SKIN, STEEL, Woods, spawn_outlined,
};
use bevy::prelude::*;

/// Walking speed in world units (tiles) per second.
const SPEED: f32 = 3.6;
/// Half the hero's footprint, for bumping into things.
const RADIUS: f32 = 0.22;

#[derive(Component, Default)]
pub struct Hero {
    /// Where the walk cycle is.
    stride: f32,
    /// How much of the walk cycle shows (eases in and out).
    gait: f32,
    /// Which way the hero faces, in radians about the vertical axis.
    facing: f32,
}

/// A limb swings about its pivot: legs and arms in opposite pairs.
#[derive(Component)]
pub struct Limb {
    /// +1 or -1: which half of the cycle the limb leads.
    side: f32,
    /// How far it swings, in radians.
    reach: f32,
}

/// The hero's body, which bobs as they walk.
#[derive(Component)]
pub struct Torso;

/// Where the hero wants to go this frame, in world space on the ground (x, z).
#[derive(Resource, Default)]
pub struct MoveIntent(pub Vec2);

pub fn spawn_hero(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, palette: Res<Palette>) {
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

    let hero =
        commands.spawn((Hero::default(), Transform::from_xyz(0.0, 0.0, 1.5), Visibility::default())).id();
    let torso = spawn_outlined(&mut commands, &mut meshes, &palette, &body, Transform::default());
    commands.entity(torso).insert(Torso);
    commands.entity(hero).add_child(torso);
    for (mesh, at, side, reach) in [
        (&leg, Vec3::new(-0.1, 0.42, 0.0), 1.0, 0.7),
        (&leg, Vec3::new(0.1, 0.42, 0.0), -1.0, 0.7),
        (&arm, Vec3::new(-0.27, 0.8, 0.0), -1.0, 0.6),
        (&sword_arm, Vec3::new(0.27, 0.8, 0.0), 1.0, 0.25),
    ] {
        let limb =
            spawn_outlined(&mut commands, &mut meshes, &palette, mesh, Transform::from_translation(at));
        commands.entity(limb).insert(Limb { side, reach });
        commands.entity(torso).add_child(limb);
    }
}

pub fn walk(
    time: Res<Time>,
    intent: Res<MoveIntent>,
    woods: Res<Woods>,
    mut hero: Query<(&mut Hero, &mut Transform)>,
) {
    let Ok((mut hero, mut transform)) = hero.single_mut() else { return };
    let dt = time.delta_secs();
    let wish = intent.0.clamp_length_max(1.0);
    let moving = wish.length() > 0.05;
    if moving {
        let at = Vec2::new(transform.translation.x, transform.translation.z);
        let step = wish * SPEED * dt;
        // Slide along whatever blocks one axis.
        let mut next = at;
        if woods.walkable(Vec2::new(next.x + step.x, next.y), RADIUS) {
            next.x += step.x;
        }
        if woods.walkable(Vec2::new(next.x, next.y + step.y), RADIUS) {
            next.y += step.y;
        }
        transform.translation.x = next.x;
        transform.translation.z = next.y;
        transform.translation.y = woods.height(next);
        let target = wish.x.atan2(wish.y);
        let mut turn = (target - hero.facing).rem_euclid(std::f32::consts::TAU);
        if turn > std::f32::consts::PI {
            turn -= std::f32::consts::TAU;
        }
        hero.facing += turn * (1.0 - (-14.0 * dt).exp());
        hero.stride += dt * 11.0 * wish.length();
    }
    let gait_target = if moving { 1.0 } else { 0.0 };
    hero.gait += (gait_target - hero.gait) * (1.0 - (-10.0 * dt).exp());
    transform.rotation = Quat::from_rotation_y(hero.facing);
}

pub fn animate(
    time: Res<Time>,
    hero: Query<&Hero>,
    mut torso: Query<&mut Transform, (With<Torso>, Without<Limb>)>,
    mut limbs: Query<(&Limb, &mut Transform), Without<Torso>>,
) {
    let Ok(hero) = hero.single() else { return };
    let swing = hero.stride.sin() * hero.gait;
    let breath = (time.elapsed_secs() * 2.2).sin() * (1.0 - hero.gait);
    if let Ok(mut torso) = torso.single_mut() {
        torso.translation.y = (hero.stride * 2.0).cos().abs() * 0.04 * hero.gait + breath * 0.012;
    }
    for (limb, mut transform) in &mut limbs {
        transform.rotation = Quat::from_rotation_x(swing * limb.side * limb.reach);
    }
}
