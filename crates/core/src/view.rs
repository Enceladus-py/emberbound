//! How the world is turned on the screen: straight from above, or
//! isometric (#339).
//!
//! Gameplay lives on a flat plane and never knows how it is shown. The
//! screen shows that plane through a [`ViewAngle`]: turned by
//! [`ViewAngle::turn`] and squashed up the screen by
//! [`ViewAngle::squash`]. Straight from above (`turn` 0, `squash` 1) a
//! step up the plane is a step up the screen. Isometric (`turn` 45
//! degrees, `squash` one half) the tile grid shows as diamonds twice as
//! wide as they are tall, the classic look of an isometric game.
//!
//! Everything that draws the world or reads the screen goes through it:
//! the 2D camera carries the turn and squash in its transform, the 3D view
//! lays its ground the same way, and the input turns a push up the stick
//! into a step up the screen ([`ViewAngle::to_ground`]).
//!
//! The angle is chosen once, when the app starts (`?view=flat` or
//! `EMBERBOUND_VIEW=flat` for the old straight-down view), and read from
//! anywhere with [`ViewAngle::get`].

use std::sync::OnceLock;

use emberbound_domain::math;

use bevy::prelude::*;

/// How the world's plane is turned and squashed on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewAngle {
    /// How far the plane is turned, in radians: its `x` axis shows this far
    /// below the screen's right.
    pub turn: f32,
    /// How much of a step into the screen shows up it (1: all of it).
    pub squash: f32,
}

static CHOSEN: OnceLock<ViewAngle> = OnceLock::new();

impl ViewAngle {
    /// Straight from above: the plane is the screen.
    pub const FLAT: Self = Self { turn: 0.0, squash: 1.0 };
    /// Isometric: turned 45 degrees and squashed to half, so a tile is a
    /// diamond twice as wide as it is tall.
    pub const ISOMETRIC: Self = Self { turn: std::f32::consts::FRAC_PI_4, squash: 0.5 };

    /// The angle the game shows its world at.
    pub fn get() -> Self {
        *CHOSEN.get_or_init(|| Self::ISOMETRIC)
    }

    /// Chooses the angle, once, before anything is drawn. A later choice is
    /// ignored and says so.
    pub fn choose(angle: Self) -> bool {
        CHOSEN.set(angle).is_ok()
    }

    /// The angle named `name` (`flat` or `iso`), if it is one.
    pub fn named(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "flat" | "top" | "topdown" => Some(Self::FLAT),
            "iso" | "isometric" => Some(Self::ISOMETRIC),
            _ => None,
        }
    }

    /// Whether the plane is shown as it is.
    pub fn is_flat(self) -> bool {
        self.turn == 0.0 && self.squash == 1.0
    }

    /// Where a step `ground` across the plane shows on the screen.
    pub fn to_screen(self, ground: Vec2) -> Vec2 {
        let turned = Vec2::from_angle(-self.turn).rotate(ground);
        Vec2::new(turned.x, turned.y * self.squash)
    }

    /// The step across the plane that shows as `screen` on the screen.
    pub fn to_ground(self, screen: Vec2) -> Vec2 {
        Vec2::from_angle(self.turn).rotate(Vec2::new(screen.x, screen.y / self.squash))
    }

    /// A direction on the screen (a stick pushed that way) as a direction
    /// on the plane of the same length, so that moving along it shows on
    /// the screen as moving that way.
    pub fn steer(self, screen: Vec2) -> Vec2 {
        let length = screen.length();
        if length == 0.0 || self.is_flat() {
            return screen;
        }
        self.to_ground(screen).normalize_or_zero() * length
    }

    /// A step across the plane, lengthened so that it shows on the screen
    /// as long as it is: moving at a speed looks that fast whichever way
    /// it goes.
    ///
    /// A squashed view shows a step up the screen shorter than a step
    /// across it (isometric: half as long), so without this a hero walking
    /// down the screen looks half as fast as one walking right. Everything
    /// that moves under its own power goes through this (`world`'s
    /// movement, the loot's magnet), so the hero, monsters, dashes, shots
    /// and knockback all keep the same pace on the screen. Straight from
    /// above it changes nothing.
    pub fn pace(self, step: Vec2) -> Vec2 {
        if self.is_flat() {
            return step;
        }
        let shown = self.to_screen(step).length();
        if shown == 0.0 { step } else { step * (step.length() / shown) }
    }

    /// How much farther across the plane a paced mover heading `direction`
    /// goes than its speed says ([`ViewAngle::pace`]): 1 across the
    /// screen, up to `1 / squash` up or down it. Whatever is timed as a
    /// distance over a speed (a charge, a lunge, a shot's reach) divides
    /// by it too, so it still ends where it was meant to.
    pub fn stretch(self, direction: Vec2) -> f32 {
        match direction.try_normalize() {
            Some(way) => self.pace(way).length(),
            None => 1.0,
        }
    }

    /// The 2D camera's turn and squash, as its transform's rotation and
    /// scale: the camera sees the plane through their inverse.
    pub fn camera(self) -> (Quat, Vec3) {
        (Quat::from_rotation_z(self.turn), Vec3::new(1.0, 1.0 / self.squash, 1.0))
    }

    /// Half the size of the stretch of plane a screen `half_view` (in
    /// screen units, half wide and half tall) shows, along the plane's own
    /// axes: what has to be drawn to cover the screen.
    pub fn reach(self, half_view: Vec2) -> Vec2 {
        let (sin, cos) = math::sin_cos(self.turn);
        let up = half_view.y / self.squash;
        Vec2::new(cos.abs() * half_view.x + sin.abs() * up, sin.abs() * half_view.x + cos.abs() * up)
    }

    /// How far from its middle a screen `half_view` reaches across the
    /// plane, at its corners.
    pub fn corner_reach(self, half_view: Vec2) -> f32 {
        Vec2::new(half_view.x, half_view.y / self.squash).length()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn flat_shows_the_plane_as_it_is() {
        let flat = ViewAngle::FLAT;
        for p in [Vec2::new(3.0, -7.0), Vec2::new(-120.0, 64.0)] {
            assert!(close(flat.to_screen(p), p));
            assert!(close(flat.to_ground(p), p));
            assert!(close(flat.steer(p), p));
        }
        assert!(close(flat.reach(Vec2::new(200.0, 100.0)), Vec2::new(200.0, 100.0)));
    }

    /// Isometric: the plane's axes show as the diamond's edges, down and up
    /// to the right at a slope of one half.
    #[test]
    fn isometric_tiles_are_diamonds_twice_as_wide_as_tall() {
        let iso = ViewAngle::ISOMETRIC;
        let x = iso.to_screen(Vec2::X);
        let y = iso.to_screen(Vec2::Y);
        assert!(x.x > 0.0 && x.y < 0.0 && (x.y / x.x + 0.5).abs() < 1e-5, "{x}");
        assert!(y.x > 0.0 && y.y > 0.0 && (y.y / y.x - 0.5).abs() < 1e-5, "{y}");
        // A tile's diamond: as wide as its two sides' x, twice its height.
        let (width, height) = (x.x + y.x, y.y - x.y);
        assert!((width - 2.0 * height).abs() < 1e-5);
    }

    #[test]
    fn to_ground_undoes_to_screen() {
        let iso = ViewAngle::ISOMETRIC;
        for p in [Vec2::new(3.0, -7.0), Vec2::new(-120.0, 64.0), Vec2::ZERO] {
            assert!(close(iso.to_ground(iso.to_screen(p)), p));
            assert!(close(iso.to_screen(iso.to_ground(p)), p));
        }
    }

    /// A push up the stick walks up the screen, at the stick's length.
    #[test]
    fn steering_follows_the_screen() {
        let iso = ViewAngle::ISOMETRIC;
        for stick in [Vec2::Y, Vec2::X, Vec2::new(0.6, -0.8), Vec2::new(-0.3, 0.1)] {
            let step = iso.steer(stick);
            assert!((step.length() - stick.length()).abs() < 1e-5);
            let shown = iso.to_screen(step);
            assert!(shown.normalize().dot(stick.normalize()) > 0.9999, "{stick} shows as {shown}");
        }
        assert_eq!(iso.steer(Vec2::ZERO), Vec2::ZERO);
    }

    /// Walking right and walking down look equally fast: a stick pushed
    /// any of the eight ways moves the hero as far across the screen.
    #[test]
    fn paced_steps_look_equally_fast_every_way() {
        let iso = ViewAngle::ISOMETRIC;
        let speed = 80.0;
        let ways = [
            Vec2::X,
            Vec2::NEG_X,
            Vec2::Y,
            Vec2::NEG_Y,
            Vec2::ONE.normalize(),
            Vec2::NEG_ONE.normalize(),
            Vec2::new(1.0, -1.0).normalize(),
            Vec2::new(-1.0, 1.0).normalize(),
        ];
        for stick in ways {
            let step = iso.pace(iso.steer(stick) * speed);
            let shown = iso.to_screen(step);
            assert!((shown.length() - speed).abs() < 1e-3, "{stick} shows {} long", shown.length());
            assert!(shown.normalize().dot(stick) > 0.9999, "{stick} shows as {shown}");
        }
        // Unpaced, down the screen looked half as fast as right (#396).
        let right = iso.to_screen(iso.steer(Vec2::X) * speed).length();
        let down = iso.to_screen(iso.steer(Vec2::NEG_Y) * speed).length();
        assert!((right - 2.0 * down).abs() < 1e-3);
        assert_eq!(iso.pace(Vec2::ZERO), Vec2::ZERO);
        // Timed over its stretch, a paced move covers just its distance.
        for stick in ways {
            let way = iso.steer(stick);
            let seconds = 40.0 / (speed * iso.stretch(way));
            assert!((iso.pace(way * speed * seconds).length() - 40.0).abs() < 1e-3);
        }
        assert_eq!(iso.stretch(Vec2::ZERO), 1.0);
        assert_eq!(ViewAngle::FLAT.pace(Vec2::new(3.0, -4.0)), Vec2::new(3.0, -4.0));
    }

    /// The camera's transform sees the plane as `to_screen` does.
    #[test]
    fn the_camera_agrees() {
        let iso = ViewAngle::ISOMETRIC;
        let (rotation, scale) = iso.camera();
        let camera = Transform { rotation, scale, ..default() }.to_matrix();
        let view = camera.inverse();
        for p in [Vec2::new(3.0, -7.0), Vec2::new(-120.0, 64.0)] {
            let seen = view.transform_point3(p.extend(0.0)).truncate();
            assert!(close(seen, iso.to_screen(p)), "{seen} vs {}", iso.to_screen(p));
        }
    }

    /// The reach covers every corner of the screen.
    #[test]
    fn the_reach_covers_the_screen() {
        let iso = ViewAngle::ISOMETRIC;
        let half = Vec2::new(190.0, 90.0);
        let reach = iso.reach(half);
        for corner in [half, -half, Vec2::new(half.x, -half.y), Vec2::new(-half.x, half.y)] {
            let ground = iso.to_ground(corner);
            assert!(ground.x.abs() <= reach.x + 1e-3 && ground.y.abs() <= reach.y + 1e-3);
            assert!(ground.length() <= iso.corner_reach(half) + 1e-3);
        }
        assert_eq!(ViewAngle::named("flat"), Some(ViewAngle::FLAT));
        assert_eq!(ViewAngle::named("ISO"), Some(ViewAngle::ISOMETRIC));
        assert_eq!(ViewAngle::named("sideways"), None);
    }
}
