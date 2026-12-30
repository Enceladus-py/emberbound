//! How weapons strike: the patterns every weapon of a kind shares, and
//! each weapon's own blow.

use crate::math;
use serde::{Deserialize, Serialize};

use super::{MAX_ORBIT_STEP, STEP_SECONDS};
use crate::combat::AttackProfile;
use crate::combo::Combo;

/// How each weapon pattern strikes, shared by every weapon of that pattern,
/// and the Crescent Wave's crescent, shared by every weapon.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patterns {
    /// An arc's sweep (the Longsword, the Greatsword, the Halberd).
    #[serde(default)]
    pub arc: ArcPattern,
    /// The slam around the hero every few swings (the Greatsword).
    #[serde(default)]
    pub slam: Slam,
    /// A projectile weapon's shots.
    #[serde(default)]
    pub shot: ShotPattern,
    /// A ground blow's fall (the Meteor Rod, the Warhammer).
    #[serde(default)]
    pub ground: GroundPattern,
    /// A dash-cut's landing (the Katana).
    #[serde(default)]
    pub dash_cut: DashCut,
    /// The crescent the Crescent Wave boon sends out every few blows.
    #[serde(default)]
    pub crescent_wave: CrescentWave,
    /// The combo: every few blows in a row, a finisher (see
    /// [`crate::combo`]).
    #[serde(default)]
    pub combo: Combo,
}

/// An arc's sweep: anything within `point_blank` world units (plus its own
/// radius) is struck whatever the angle. The slash is drawn `span` reaches
/// wide and `offset` reaches out (looks only).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArcPattern {
    #[serde(default = "ArcPattern::default_point_blank")]
    pub point_blank: f32,
    #[serde(default = "ArcPattern::default_span")]
    pub span: f32,
    #[serde(default = "ArcPattern::default_offset")]
    pub offset: f32,
}

impl ArcPattern {
    fn default_point_blank() -> f32 {
        10.0
    }
    fn default_span() -> f32 {
        1.6
    }
    fn default_offset() -> f32 {
        0.6
    }
}

impl Default for ArcPattern {
    fn default() -> Self {
        Self {
            point_blank: Self::default_point_blank(),
            span: Self::default_span(),
            offset: Self::default_offset(),
        }
    }
}

/// A slam: its radius is `reach` times the weapon's reach, and it deals
/// `damage` times the swing's damage with `knockback` times its knockback.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slam {
    #[serde(default = "Slam::default_reach")]
    pub reach: f32,
    #[serde(default = "Slam::default_damage")]
    pub damage: f32,
    #[serde(default = "Slam::default_knockback")]
    pub knockback: f32,
}

impl Slam {
    fn default_reach() -> f32 {
        1.3
    }
    fn default_damage() -> f32 {
        1.25
    }
    fn default_knockback() -> f32 {
        1.5
    }
}

impl Default for Slam {
    fn default() -> Self {
        Self {
            reach: Self::default_reach(),
            damage: Self::default_damage(),
            knockback: Self::default_knockback(),
        }
    }
}

/// A projectile weapon's shot leaves the hero `offset` world units along its
/// heading; a seeking one (the Ember Staff's orb) turns toward the nearest
/// enemy within `homing_seek` world units, by at most `homing_turn` radians
/// a second.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotPattern {
    #[serde(default = "ShotPattern::default_offset")]
    pub offset: f32,
    #[serde(default = "ShotPattern::default_homing_seek")]
    pub homing_seek: f32,
    #[serde(default = "ShotPattern::default_homing_turn")]
    pub homing_turn: f32,
}

impl ShotPattern {
    fn default_offset() -> f32 {
        6.0
    }
    fn default_homing_seek() -> f32 {
        80.0
    }
    fn default_homing_turn() -> f32 {
        4.0
    }
}

impl Default for ShotPattern {
    fn default() -> Self {
        Self {
            offset: Self::default_offset(),
            homing_seek: Self::default_homing_seek(),
            homing_turn: Self::default_homing_turn(),
        }
    }
}

/// Seconds between a ground blow's call and its impact: a meteor's fall
/// (the Meteor Rod), a hammer's swing (the Warhammer).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundPattern {
    #[serde(default = "GroundPattern::default_meteor_seconds")]
    pub meteor_seconds: f32,
    #[serde(default = "GroundPattern::default_hammer_seconds")]
    pub hammer_seconds: f32,
}

impl GroundPattern {
    fn default_meteor_seconds() -> f32 {
        0.6
    }
    fn default_hammer_seconds() -> f32 {
        0.3
    }
}

impl Default for GroundPattern {
    fn default() -> Self {
        Self {
            meteor_seconds: Self::default_meteor_seconds(),
            hammer_seconds: Self::default_hammer_seconds(),
        }
    }
}

/// A dash-cut lands the hero `landing_margin` world units clear of every
/// body, so that they do not finish the cut standing in the horde.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DashCut {
    #[serde(default = "DashCut::default_landing_margin")]
    pub landing_margin: f32,
}

impl DashCut {
    fn default_landing_margin() -> f32 {
        5.0
    }
}

impl Default for DashCut {
    fn default() -> Self {
        Self { landing_margin: Self::default_landing_margin() }
    }
}

/// The Crescent Wave's crescent: it deals `damage` times the blow's damage,
/// flies at `speed` world units a second for `lifetime` seconds, `radius`
/// wide, through `pierce` extra enemies.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrescentWave {
    #[serde(default = "CrescentWave::default_damage")]
    pub damage: f32,
    #[serde(default = "CrescentWave::default_speed")]
    pub speed: f32,
    #[serde(default = "CrescentWave::default_radius")]
    pub radius: f32,
    #[serde(default = "CrescentWave::default_lifetime")]
    pub lifetime: f32,
    #[serde(default = "CrescentWave::default_pierce")]
    pub pierce: u32,
}

impl CrescentWave {
    fn default_damage() -> f32 {
        0.7
    }
    fn default_speed() -> f32 {
        175.0
    }
    fn default_radius() -> f32 {
        7.0
    }
    fn default_lifetime() -> f32 {
        0.75
    }
    fn default_pierce() -> u32 {
        4
    }
}

impl Default for CrescentWave {
    fn default() -> Self {
        Self {
            damage: Self::default_damage(),
            speed: Self::default_speed(),
            radius: Self::default_radius(),
            lifetime: Self::default_lifetime(),
            pierce: Self::default_pierce(),
        }
    }
}

/// A weapon's blow, as read from `assets/data/heroes.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponSpec {
    pub attack: AttackProfile,
    /// Seconds between blows.
    pub cooldown: f32,
    /// How far a blow reaches, in world units (the radius of an arc or a
    /// cone, the length of a thrust, how far a shot flies, how far away a
    /// ground blow lands).
    pub reach: f32,
    /// How wide a blow is: half the sweep of an arc or a cone in degrees,
    /// half the width of a thrust or of a shot, or the radius of a ground
    /// blow's impact, in world units.
    pub spread: f32,
    /// Every n-th blow also slams the ground around the hero (0: never).
    #[serde(default)]
    pub slam_every: u32,
    /// A shot's speed in world units per second (projectile weapons), or how
    /// fast the ball flies round its circle (orbit weapons).
    #[serde(default)]
    pub speed: f32,
    /// How many extra targets a shot passes through (projectile weapons only).
    #[serde(default)]
    pub pierce: u32,
    /// A shot that strikes also hits everything within this radius of the
    /// impact, in world units (0: no burst; projectile weapons only).
    #[serde(default)]
    pub burst: f32,
    /// Shots loosed at once, fanned around the aim (projectile weapons
    /// only; 0 or 1: a single shot).
    #[serde(default)]
    pub shots: u32,
    /// Degrees between neighbouring shots of a fan.
    #[serde(default)]
    pub fan: f32,
    /// How many times as often the hero's dragon attacks while this weapon
    /// is held (companion weapons only, at least 1; 0 elsewhere).
    #[serde(default)]
    pub dragon_haste: f32,
}

impl WeaponSpec {
    /// The damage the weapon's own blows deal a second to one foe that every
    /// shot of a fan strikes, crits left out: how quick weapons with small
    /// blows compare with slow ones with big blows.
    pub fn damage_per_second(&self) -> f32 {
        self.attack.damage * self.shots.max(1) as f32 / self.cooldown.max(f32::EPSILON)
    }

    /// How many times as often the dragon attacks with this weapon held: 1
    /// unless it is a companion weapon (the Dragon Whistle).
    pub fn dragon_haste_factor(&self) -> f32 {
        self.dragon_haste.max(1.0)
    }

    /// How fast an orbit weapon's ball flies round its circle, in world
    /// units a second, with the hero's attack cooldown at `attack_cooldown`:
    /// cooldown boons speed it up as much as they shorten the cooldown, so
    /// it meets each enemy more often (it strikes each at most once per
    /// cooldown). Never so fast that it skips past what it meets in one
    /// gameplay step.
    pub fn orbit_speed(&self, attack_cooldown: f32) -> f32 {
        let haste = self.cooldown / attack_cooldown;
        if !(haste.is_finite() && haste > 0.0) {
            return self.speed;
        }
        (self.speed * haste).min(MAX_ORBIT_STEP * self.spread / STEP_SECONDS)
    }

    /// How much a blow's area grows with the hero's reach at `attack_reach`:
    /// Long Reach widens a ground blow's impact and a bolt's burst as much
    /// as it lengthens the reach (1 at the weapon's own reach).
    pub fn area_scale(&self, attack_reach: f32) -> f32 {
        attack_reach / self.reach
    }

    /// The unit headings of one blow's shots around `aim`, `fan` degrees
    /// apart and centred on it: just `aim` for a single shot.
    pub fn headings(&self, aim: (f32, f32)) -> Vec<(f32, f32)> {
        let shots = self.shots.max(1);
        (0..shots)
            .map(|i| {
                let turn = (i as f32 - (shots - 1) as f32 * 0.5) * self.fan.to_radians();
                let (sin, cos) = math::sin_cos(turn);
                (aim.0 * cos - aim.1 * sin, aim.0 * sin + aim.1 * cos)
            })
            .collect()
    }
}
