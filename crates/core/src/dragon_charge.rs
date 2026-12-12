//! How far the dragon friend's next breath has charged, for the HUD's
//! dragon badge (#66).

use bevy::prelude::*;

/// Where the dragon friend's next breath stands. Presentation only:
/// `combat`'s view plugin fills it in `Update` from the companion's own
/// cooldown and the `ui` draws it; nothing in the gameplay step reads or
/// writes it, so it never changes a run.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct DragonCharge {
    /// `0..=1`: how much of the cooldown has run, 1 once the breath is
    /// ready (it waits there until something comes into sight).
    pub charged: f32,
    /// Breaths the dragon has taken this run: one more each time it fires.
    pub breaths: u32,
    /// Whether the Wyrmcaller's Rally is hastening the charge.
    pub rallied: bool,
}
