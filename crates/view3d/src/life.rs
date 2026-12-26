//! A little life in every body on the field: heroes, monsters, bosses and
//! dragons hop as they walk, squash as they land, lean into where they are
//! going and breathe when they stand still.
//!
//! The art carries the walk itself (heroes step foot by foot), so the hop
//! is a gentle bob on top, never a second bounce, and it follows the body's
//! motion on the screen, however the ground is turned. Presentation only: it moves the
//! 3D twin, never the sprite, and is driven by how far the sprite moved, so
//! gameplay never sees it.

use bevy::math::{Affine3A, Mat3, Vec3A};
use bevy::prelude::*;

/// World units walked for one hop (two hops a stride).
const HOP_EVERY: f32 = 9.0;
/// How high a hop lifts a walker, in world units.
const HOP_HEIGHT: f32 = 0.5;
/// How much a landing squashes, and how far a walker leans at a run.
const LAND_SQUASH: f32 = 0.03;
const LEAN: f32 = 0.14;
/// The speed (world units a second) counted as a full walk.
const FULL_WALK: f32 = 45.0;
/// How quickly the walk fades in and out.
const EASE_PER_SECOND: f32 = 10.0;
/// Breathing while standing: how much, and how fast (radians a second).
const BREATH: f32 = 0.03;
const BREATH_RATE: f32 = 2.4;

/// How one body moves, kept between frames.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Gait {
    last: Option<Vec2>,
    /// How much it is walking, 0 to 1, eased.
    walk: f32,
    /// Its velocity along the screen, eased.
    velocity: Vec2,
    /// Where it is in its hops (radians), and in its breath.
    hop: f32,
    breath: f32,
}

impl Gait {
    /// A gait whose breath starts at its own point, so a crowd doesn't
    /// breathe as one.
    pub(crate) fn new(seed: u32) -> Self {
        Self { breath: (seed % 628) as f32 / 100.0, ..default() }
    }

    /// Moves the gait on by `dt` seconds for a body now at `at` (in the 2D
    /// world), breathing `breath` times as deep as usual, and returns the
    /// motion to lay over its model.
    pub(crate) fn step(&mut self, at: Vec2, dt: f32, breath: f32) -> Motion {
        let moved = self.last.map_or(Vec2::ZERO, |last| at - last);
        self.last = Some(at);
        if dt <= 0.0 {
            return self.motion(breath);
        }
        // A jump of more than a few strides is a teleport or a respawn.
        let moved = if moved.length() > HOP_EVERY * 6.0 { Vec2::ZERO } else { moved };
        let ease = 1.0 - (-EASE_PER_SECOND * dt).exp();
        self.velocity += (moved / dt - self.velocity) * ease;
        let target = (self.velocity.length() / FULL_WALK).clamp(0.0, 1.0);
        self.walk += (target - self.walk) * ease;
        self.hop = (self.hop + moved.length() / HOP_EVERY * std::f32::consts::PI) % std::f32::consts::TAU;
        self.breath = (self.breath + dt * BREATH_RATE) % std::f32::consts::TAU;
        self.motion(breath)
    }

    fn motion(&self, depth: f32) -> Motion {
        let bounce = self.hop.sin().abs();
        let breath = self.breath.sin() * BREATH * depth * (1.0 - self.walk);
        let squash = LAND_SQUASH * (1.0 - bounce) * self.walk;
        let lean = -(self.velocity.x / FULL_WALK).clamp(-1.0, 1.0) * LEAN * self.walk;
        Motion {
            lift: bounce * HOP_HEIGHT * self.walk,
            stretch: Vec2::new(1.0 + squash * 0.5 - breath * 0.4, 1.0 - squash + breath),
            lean,
        }
    }
}

/// The motion laid over a body's model: lifted, stretched (wide, tall) and
/// leaning (radians, the top towards where it goes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Motion {
    pub lift: f32,
    pub stretch: Vec2,
    pub lean: f32,
}

impl Motion {
    /// Without the stretch and the lean, for art that has to keep its pixels
    /// whole: tilted or squashed, its rows and columns no longer fall on the
    /// picture's own, and it smears as it moves.
    pub(crate) fn upright(self) -> Self {
        Self { stretch: Vec2::ONE, lean: 0.0, ..self }
    }

    /// `place` (the model's transform) with this motion laid over it: the
    /// model squashed and leaning about its feet, then lifted.
    pub(crate) fn over(self, place: Affine3A) -> Affine3A {
        let local = Affine3A::from_mat3(
            Mat3::from_rotation_z(self.lean)
                * Mat3::from_diagonal(Vec3::new(self.stretch.x, self.stretch.y, self.stretch.x)),
        );
        let mut moved = place * local;
        moved.translation += Vec3A::Y * self.lift;
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run a gait at a steady velocity for `seconds`, and the motions seen.
    fn walk(velocity: Vec2, seconds: f32) -> Vec<Motion> {
        let mut gait = Gait::new(0);
        let dt = 1.0 / 60.0;
        let mut at = Vec2::ZERO;
        (0..(seconds / dt) as usize)
            .map(|_| {
                at += velocity * dt;
                gait.step(at, dt, 1.0)
            })
            .collect()
    }

    #[test]
    fn a_walker_hops_squashes_and_leans_where_it_goes() {
        let seen = walk(Vec2::new(60.0, 0.0), 2.0);
        let late = &seen[60..];
        let top = late.iter().map(|m| m.lift).fold(0.0, f32::max);
        assert!(top > HOP_HEIGHT * 0.8 && top <= HOP_HEIGHT + 1e-4, "{top}");
        assert!(late.iter().any(|m| m.lift < 0.1), "and lands");
        assert!(late.iter().any(|m| m.stretch.y < 1.0 - LAND_SQUASH * 0.7), "squashing as it lands");
        assert!(late.iter().all(|m| m.lean < -0.1), "the top leans right, where it goes");
        let left = walk(Vec2::new(-60.0, 0.0), 2.0);
        assert!(left[90].lean > 0.1);
    }

    #[test]
    fn a_body_standing_still_only_breathes() {
        let seen = walk(Vec2::ZERO, 3.0);
        assert!(seen.iter().all(|m| m.lift == 0.0 && m.lean == 0.0));
        let tallest = seen.iter().map(|m| m.stretch.y).fold(0.0, f32::max);
        assert!(tallest > 1.02 && tallest <= 1.0 + BREATH + 1e-4, "{tallest}");
    }

    #[test]
    fn a_teleport_is_not_a_step() {
        let mut gait = Gait::new(0);
        gait.step(Vec2::ZERO, 1.0 / 60.0, 1.0);
        let motion = gait.step(Vec2::new(500.0, 0.0), 1.0 / 60.0, 1.0);
        assert_eq!(motion.lean, 0.0);
    }

    #[test]
    fn an_upright_walker_keeps_its_pixels_square() {
        for motion in walk(Vec2::new(60.0, 25.0), 1.0) {
            let place = motion.upright().over(Affine3A::IDENTITY);
            assert_eq!(place.matrix3, Affine3A::IDENTITY.matrix3);
        }
    }

    #[test]
    fn the_motion_keeps_the_feet_where_they_were() {
        let place = Affine3A::from_translation(Vec3::new(10.0, 0.0, -4.0));
        let still = Motion { lift: 0.0, stretch: Vec2::new(1.1, 0.9), lean: 0.2 };
        assert!(
            (still.over(place).transform_point3(Vec3::ZERO) - Vec3::new(10.0, 0.0, -4.0)).length() < 1e-5
        );
        let up = Motion { lift: 2.0, stretch: Vec2::ONE, lean: 0.0 };
        assert!((up.over(place).transform_point3(Vec3::ZERO).y - 2.0).abs() < 1e-5);
    }
}
