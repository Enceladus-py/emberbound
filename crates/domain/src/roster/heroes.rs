//! A hero's body, the numbers behind the signature moves, and how every
//! hero moves.

use serde::{Deserialize, Serialize};

/// A hero's body, as read from `assets/data/heroes.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroSpec {
    pub max_health: f32,
    /// World units per second.
    pub move_speed: f32,
    pub armor: f32,
    /// Seconds between uses of the signature move. For a move that holds
    /// for a while (the Bulwark, the Rally) it starts once the move ends.
    pub signature_cooldown: f32,
    /// What the Wyrmcaller's Rally does (hers alone; none for the others).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rally: Option<Rally>,
    /// What the Bastion's Bulwark does (theirs alone; left out, the shipped
    /// numbers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bulwark: Option<Bulwark>,
    /// What the Emberseer's Flame Nova does (theirs alone; left out, the
    /// shipped numbers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flame_nova: Option<FlameNova>,
    /// What the Ranger's Volley Roll looses (theirs alone; left out, the
    /// shipped numbers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volley_roll: Option<VolleyRoll>,
}

/// The Wyrmcaller's Rally: for `seconds` her dragon attacks `haste` times as
/// often. Her signature cooldown starts once it ends, so cooldown boons can
/// never keep it up for good.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rally {
    pub seconds: f32,
    pub haste: f32,
}

/// The Bastion's Bulwark: for `seconds` nothing hurts them and missiles
/// that reach them fly back. Its cooldown starts once it lowers. A missile
/// is turned back `ward_margin` world units beyond where it would strike
/// the hero, so it never reaches them first.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bulwark {
    #[serde(default = "Bulwark::default_seconds")]
    pub seconds: f32,
    #[serde(default = "Bulwark::default_ward_margin")]
    pub ward_margin: f32,
}

impl Bulwark {
    fn default_seconds() -> f32 {
        1.5
    }
    fn default_ward_margin() -> f32 {
        6.0
    }
}

impl Default for Bulwark {
    fn default() -> Self {
        Self { seconds: Self::default_seconds(), ward_margin: Self::default_ward_margin() }
    }
}

/// The Emberseer's Flame Nova: a ring of fire `radius` world units round
/// the hero that deals `damage` times a blow of their weapon and throws
/// back with `knockback`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlameNova {
    #[serde(default = "FlameNova::default_radius")]
    pub radius: f32,
    #[serde(default = "FlameNova::default_damage")]
    pub damage: f32,
    #[serde(default = "FlameNova::default_knockback")]
    pub knockback: f32,
}

impl FlameNova {
    fn default_radius() -> f32 {
        40.0
    }
    fn default_damage() -> f32 {
        0.6
    }
    fn default_knockback() -> f32 {
        280.0
    }
}

impl Default for FlameNova {
    fn default() -> Self {
        Self {
            radius: Self::default_radius(),
            damage: Self::default_damage(),
            knockback: Self::default_knockback(),
        }
    }
}

/// The Ranger's Volley Roll: `arrows` shots of their bow, spread evenly up
/// to `half_fan` degrees either side of the aim, each dealing `damage` times
/// a shot's damage.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VolleyRoll {
    #[serde(default = "VolleyRoll::default_arrows")]
    pub arrows: u32,
    #[serde(default = "VolleyRoll::default_half_fan")]
    pub half_fan: f32,
    #[serde(default = "VolleyRoll::default_damage")]
    pub damage: f32,
}

impl VolleyRoll {
    fn default_arrows() -> u32 {
        5
    }
    fn default_half_fan() -> f32 {
        30.0
    }
    fn default_damage() -> f32 {
        0.75
    }
}

impl Default for VolleyRoll {
    fn default() -> Self {
        Self {
            arrows: Self::default_arrows(),
            half_fan: Self::default_half_fan(),
            damage: Self::default_damage(),
        }
    }
}

/// How the hero moves when a move carries them, shared by every hero, how
/// fast any knockback dies away, and the hero's body.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Movement {
    /// A dash's speed (and a lunge's), as a multiple of the hero's move speed.
    #[serde(default = "Movement::default_dash_speed_factor")]
    pub dash_speed_factor: f32,
    /// Seconds a dash (a Shadowstep, a Volley Roll) lasts.
    #[serde(default = "Movement::default_dash_seconds")]
    pub dash_seconds: f32,
    /// Seconds the hero cannot be hurt after starting a dash.
    #[serde(default = "Movement::default_dash_mercy_seconds")]
    pub dash_mercy_seconds: f32,
    /// A lunge (the Katana's dash-cut) lasts as long as it takes to cover
    /// its distance at dash speed, at most this long.
    #[serde(default = "Movement::default_lunge_max_seconds")]
    pub lunge_max_seconds: f32,
    /// The hero is unhurt for a lunge's motion, at most this long, so boons
    /// that lengthen or repeat the lunge cannot stretch the cover.
    #[serde(default = "Movement::default_lunge_cover_seconds")]
    pub lunge_cover_seconds: f32,
    /// Seconds in which any knockback (the hero's or a monster's) loses
    /// half of its speed.
    #[serde(default = "Movement::default_knockback_half_life")]
    pub knockback_half_life: f32,
    /// The radius of the hero's body: what bumps into the ground and the
    /// horde, and what blows must reach to hurt them.
    #[serde(default = "Movement::default_body_radius")]
    pub body_radius: f32,
    /// How far (world units) the hero is eased sideways towards an opening
    /// it pushes past, so a one-tile gap (a sand tile between water) can be
    /// entered without lining up to the pixel; 0 for none.
    #[serde(default = "Movement::default_corner_assist")]
    pub corner_assist: f32,
}

impl Movement {
    fn default_dash_speed_factor() -> f32 {
        3.4
    }
    fn default_dash_seconds() -> f32 {
        0.18
    }
    fn default_dash_mercy_seconds() -> f32 {
        0.3
    }
    fn default_lunge_max_seconds() -> f32 {
        0.25
    }
    /// The most steps of `step` seconds a lunge lasts (`lunge_max_seconds`).
    pub fn lunge_max_steps(&self, step: f32) -> f32 {
        (self.lunge_max_seconds / step).floor().max(1.0)
    }

    fn default_lunge_cover_seconds() -> f32 {
        0.125
    }
    fn default_knockback_half_life() -> f32 {
        0.08
    }
    fn default_body_radius() -> f32 {
        5.0
    }
    fn default_corner_assist() -> f32 {
        8.0
    }
}

impl Default for Movement {
    fn default() -> Self {
        Self {
            dash_speed_factor: Self::default_dash_speed_factor(),
            dash_seconds: Self::default_dash_seconds(),
            dash_mercy_seconds: Self::default_dash_mercy_seconds(),
            lunge_max_seconds: Self::default_lunge_max_seconds(),
            lunge_cover_seconds: Self::default_lunge_cover_seconds(),
            knockback_half_life: Self::default_knockback_half_life(),
            body_radius: Self::default_body_radius(),
            corner_assist: Self::default_corner_assist(),
        }
    }
}
