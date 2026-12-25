//! Two small rewards for how a foe is struck: a foe thrown hard into
//! something is hurt and dazed (#556), and striking the foe the dragon friend
//! just struck sets off a burst (the dragon duet, #557). The numbers are
//! `crash` and `duet` in `assets/data/progression.ron`; `combat` plays them.

use serde::{Deserialize, Serialize};

use crate::tuning::{TuningError, check_numbers};

/// A monster thrown into a tree, a rock, a ruin or another foe.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Crash {
    /// How fast it must still be thrown, in world units a second.
    pub speed: f32,
    /// How near what is in its way it must come, in world units.
    pub reach: f32,
    /// The harm to it, and to the foe it hits: a share of the hero's blow.
    pub damage: f32,
    /// Seconds a monster hurt by a crash stands dazed: it does not walk, its
    /// touch does no harm, and no further crash hurts it.
    pub daze: f32,
}

impl Default for Crash {
    fn default() -> Self {
        Self { speed: 110.0, reach: 2.5, damage: 0.4, daze: 0.7 }
    }
}

/// The dragon duet: the dragon's breath marks a foe, and the hero's blow on it
/// sets off a burst.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Duet {
    /// Seconds the mark waits for the hero's blow.
    pub seconds: f32,
    /// Seconds after a burst before the breath marks another.
    pub rest: f32,
    /// The burst's harm: a share of the hero's blow and the dragon's together.
    pub damage: f32,
    /// How far it reaches, and how hard it throws, in world units.
    pub radius: f32,
    pub knockback: f32,
}

impl Default for Duet {
    fn default() -> Self {
        Self { seconds: 2.0, rest: 5.0, damage: 0.7, radius: 30.0, knockback: 150.0 }
    }
}

impl Crash {
    pub(crate) fn validate(&self) -> Result<(), TuningError> {
        check_numbers(
            "crash",
            &[
                ("speed", self.speed, true),
                ("reach", self.reach, true),
                ("damage", self.damage, false),
                ("daze", self.daze, true),
            ],
        )
    }
}

impl Duet {
    pub(crate) fn validate(&self) -> Result<(), TuningError> {
        check_numbers(
            "duet",
            &[
                ("seconds", self.seconds, false),
                ("rest", self.rest, false),
                ("damage", self.damage, false),
                ("radius", self.radius, true),
                ("knockback", self.knockback, false),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_numbers_are_refused() {
        assert!(Crash::default().validate().is_ok() && Duet::default().validate().is_ok());
        assert!(Crash { speed: 0.0, ..Crash::default() }.validate().is_err());
        assert!(Crash { daze: -1.0, ..Crash::default() }.validate().is_err());
        assert!(Duet { damage: f32::NAN, ..Duet::default() }.validate().is_err());
    }
}
