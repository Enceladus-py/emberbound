//! The HUD's portraits, cooldown shade and charge ring: which frame of
//! their sheets shows what.

#[cfg(doc)]
use crate::SpriteId;

/// Whose bust a portrait shows. The art crate knows nothing about heroes;
/// the UI maps each hero to its bust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortraitBust {
    /// The knight: a steel helm, a red plume and a red cloak.
    Warrior,
    /// A pointed green hood and a quiver strap.
    Ranger,
    /// A violet hood trimmed with gold.
    Emberseer,
    /// A charcoal hood and a sky-blue scarf.
    Duelist,
    /// A great helm with its visor up, and a gold tabard.
    Bastion,
    /// A horned green hood and a sand robe.
    Wyrmcaller,
}

impl PortraitBust {
    pub const ALL: [PortraitBust; 6] = [
        PortraitBust::Warrior,
        PortraitBust::Ranger,
        PortraitBust::Emberseer,
        PortraitBust::Duelist,
        PortraitBust::Bastion,
        PortraitBust::Wyrmcaller,
    ];
}

/// The expressions a portrait wears, from fresh to nearly beaten, and the
/// wide-eyed flinch of a blow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortraitFace {
    /// A smile and easy brows.
    Confident,
    /// A level mouth and lowered brows.
    Focused,
    /// Gritted teeth, narrowed eyes and a scratch.
    Gritting,
    /// Gritted teeth, blood, a bruise and sweat, in a cracked frame.
    Bloodied,
    /// Wide eyes and an open mouth, for the moment a blow lands. It never
    /// blinks.
    Ouch,
}

impl PortraitFace {
    pub const ALL: [PortraitFace; 5] = [
        PortraitFace::Confident,
        PortraitFace::Focused,
        PortraitFace::Gritting,
        PortraitFace::Bloodied,
        PortraitFace::Ouch,
    ];
}

/// The frame of [`SpriteId::HeroPortraits`] that shows `bust` wearing
/// `face`, with the eyes shut if `blink`.
pub fn portrait_frame(bust: PortraitBust, face: PortraitFace, blink: bool) -> usize {
    (bust as usize * PortraitFace::ALL.len() + face as usize) * 2 + usize::from(blink)
}

/// Frames in [`SpriteId::CooldownSweep`].
pub const COOLDOWN_SWEEP_FRAMES: usize = 16;

/// The frame of [`SpriteId::CooldownSweep`] that shades a round cooldown
/// with `left` (`0..=1`) of it still to run, or `None` once it is ready. It
/// rounds up, so a move never looks ready before it is.
pub fn cooldown_sweep_frame(left: f32) -> Option<usize> {
    if left.is_nan() || left <= 0.0 {
        return None;
    }
    let steps = (left.min(1.0) * COOLDOWN_SWEEP_FRAMES as f32).ceil() as usize;
    Some(steps.clamp(1, COOLDOWN_SWEEP_FRAMES) - 1)
}

/// Frames in [`SpriteId::ChargeRing`].
pub const CHARGE_RING_FRAMES: usize = 24;

/// The frame of [`SpriteId::ChargeRing`] that shows `charged` (`0..=1`) of
/// the ring lit, or `None` while nothing is. It rounds down, so the ring
/// closes only once the breath is ready.
pub fn charge_ring_frame(charged: f32) -> Option<usize> {
    if charged.is_nan() {
        return None;
    }
    let steps = (charged.clamp(0.0, 1.0) * CHARGE_RING_FRAMES as f32).floor() as usize;
    steps.checked_sub(1)
}

/// What the Hearth camp's Talk button shows (see [`SpriteId::TalkButton`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TalkFace {
    /// Nobody in reach: words carved in dark wood.
    Quiet,
    /// Somebody in reach: the words bright, a gold rim, the fire's glow.
    Near,
    /// They are talking: the way in to what they offer.
    Open,
}

impl TalkFace {
    pub const ALL: [TalkFace; 3] = [TalkFace::Quiet, TalkFace::Near, TalkFace::Open];
}

/// The frame of [`SpriteId::TalkButton`] that shows `face`, sunk if `pressed`.
pub fn talk_frame(face: TalkFace, pressed: bool) -> usize {
    face as usize * 2 + usize::from(pressed)
}
