//! Contract for playing with fingers: which kind of device the player is
//! using, and where the on-screen controls are and what they are doing.
//!
//! The app's input adapter writes these; the UI draws from them. Both use
//! [`PadLayout`] so a button is exactly where it is drawn. All positions are
//! in logical window pixels with the origin at the top-left, like
//! `Touch::position`.

use bevy::prelude::*;
use emberbound_domain::profile::{Settings, StickSize};

/// The kind of device the player is using right now. The UI adapts its
/// prompts and shows the on-screen controls only in [`InputMode::Touch`].
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum InputMode {
    #[default]
    Keyboard,
    Touch,
}

/// The virtual thumb-stick while a finger is on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stick {
    /// Where the stick is centred (where the finger first landed).
    pub origin: Vec2,
    /// Where the knob is drawn: the finger, kept within the stick radius.
    pub knob: Vec2,
}

/// Share of the stick radius a sword finger must slide before it aims; the
/// input adapter aims past it and the UI draws it as a ring.
pub const AIM_DEAD_ZONE: f32 = 0.35;

/// What the on-screen controls are doing this frame.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct TouchPad {
    /// The movement stick, while a thumb is on it.
    pub stick: Option<Stick>,
    /// The sword stick, while a sword finger is down: anchored where the
    /// finger landed like the movement stick, and aims once slid past
    /// [`AIM_DEAD_ZONE`]. Same radius as the movement stick.
    pub aim: Option<Stick>,
    pub attack_held: bool,
    pub dash_held: bool,
}

/// Where the HUD's pause button is drawn this frame, in logical window
/// pixels: the UI writes it, and the input adapter takes a finger that lands
/// on it as a pause rather than a sword or a stick. `None` while no button
/// shows.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct PauseButton(pub Option<Rect>);

impl PauseButton {
    /// How far round the button a finger still hits it, in logical pixels:
    /// a thumb is wider than the icon.
    pub const SLOP: f32 = 10.0;

    /// Whether a finger landing at `position` presses the button.
    pub fn hits(&self, position: Vec2) -> bool {
        self.0.is_some_and(|rect| rect.inflate(Self::SLOP).contains(position))
    }
}

/// Where the HUD's potion buttons are drawn this frame, one a belt slot, in
/// logical window pixels (#421): a finger on one drinks that slot's potion
/// rather than swinging the sword. `None` for a slot not shown.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct PotionButtons(pub [Option<Rect>; emberbound_domain::potions::BELT_SLOTS]);

impl PotionButtons {
    /// The slot whose button a finger landing at `position` presses.
    pub fn hit(&self, position: Vec2) -> Option<usize> {
        self.0
            .iter()
            .position(|rect| rect.is_some_and(|rect| rect.inflate(PauseButton::SLOP).contains(position)))
    }
}

/// Where the HUD's objectives tracker is drawn this frame, in logical
/// window pixels: a finger that lands on it folds or opens the list
/// ([`ToggleObjectives`]) rather than swinging the sword (#406). `None`
/// while no tracker shows.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct ObjectivesButton(pub Option<Rect>);

impl ObjectivesButton {
    /// Whether a finger landing at `position` presses the tracker: on it,
    /// or a little beside it, as the pause button.
    pub fn hits(&self, position: Vec2) -> bool {
        self.0.is_some_and(|rect| rect.inflate(PauseButton::SLOP).contains(position))
    }
}

/// Where the pause screen's card (Resume, Leave run) is drawn, in logical
/// window pixels, while it shows: a tap on it is the card's buttons' to
/// answer, and Enter presses the focused button, so neither resumes by
/// itself as a tap elsewhere or Enter on a bare pause would. `None` while
/// no card shows (the tutorial's opening card pauses without one).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct PauseCard(pub Option<Rect>);

impl PauseCard {
    /// Whether the card shows.
    pub fn shown(&self) -> bool {
        self.0.is_some()
    }

    /// Whether a tap at `position` lands on the card.
    pub fn covers(&self, position: Vec2) -> bool {
        self.0.is_some_and(|rect| rect.contains(position))
    }
}

/// The player asked to fold or open the objectives tracker: a tap or a
/// click on it. Presentation only.
#[derive(Message, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ToggleObjectives;

/// Where the on-screen controls sit for a given window size. The stick
/// appears wherever a thumb lands on the left part of the screen and stays
/// there until it lifts, so [`PadLayout::stick_home`] is only where its hint
/// is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PadLayout {
    pub stick_radius: f32,
    pub stick_home: Vec2,
    pub attack_center: Vec2,
    pub attack_radius: f32,
    pub dash_center: Vec2,
    pub dash_radius: f32,
    /// Touches starting between these x drive the stick; the rest of the
    /// screen is the sword, except the dash button.
    pub stick_zone: (f32, f32),
    /// The HUD's potion buttons (#421), one a belt slot, in a row along the
    /// bottom edge between the stick's zone and the dash button, below
    /// every HUD panel: at least 48 pixels across.
    pub potion_centers: [Vec2; emberbound_domain::potions::BELT_SLOTS],
    pub potion_radius: f32,
}

impl PadLayout {
    /// The right-handed layout with a medium stick.
    pub fn for_window(size: Vec2) -> Self {
        Self::for_window_with(size, &Settings::default())
    }

    /// The layout for the player's stick size and handedness: left-handed
    /// players get the stick on the right and the sword and dash on the left.
    pub fn for_window_with(size: Vec2, settings: &Settings) -> Self {
        let short = size.x.min(size.y);
        let attack_radius = (short * 0.12).clamp(34.0, 64.0);
        let stick_scale = match settings.stick_size {
            StickSize::Small => 0.8,
            StickSize::Medium => 1.0,
            StickSize::Large => 1.25,
        };
        let stick_radius = (short * 0.13).clamp(40.0, 72.0) * stick_scale;
        let margin = attack_radius * 0.6;
        let attack_center = size - Vec2::splat(margin + attack_radius);
        let potion_radius = (attack_radius * 0.55).max(24.0);
        let potion_gap = potion_radius * 0.3;
        // Along the bottom edge, from just past the stick's zone towards the
        // dash button: under the thumb that swings, below every HUD panel.
        let stick_edge = size.x * 0.45;
        let potion_centers = std::array::from_fn(|slot| {
            let along = PauseButton::SLOP
                + potion_radius
                + potion_gap
                + slot as f32 * (2.0 * potion_radius + potion_gap);
            Vec2::new(stick_edge + along, size.y - margin - potion_radius)
        });
        let layout = Self {
            stick_radius,
            stick_home: Vec2::new(margin + stick_radius * 1.4, size.y - margin - stick_radius * 1.4),
            attack_center,
            attack_radius,
            dash_center: attack_center + Vec2::new(-1.8, -1.2) * attack_radius,
            dash_radius: attack_radius * 0.72,
            stick_zone: (0.0, stick_edge),
            potion_centers,
            potion_radius,
        };
        if settings.left_handed { layout.mirrored(size.x) } else { layout }
    }

    /// The same layout reflected left to right.
    fn mirrored(self, width: f32) -> Self {
        let flip = |point: Vec2| Vec2::new(width - point.x, point.y);
        Self {
            stick_home: flip(self.stick_home),
            attack_center: flip(self.attack_center),
            dash_center: flip(self.dash_center),
            potion_centers: self.potion_centers.map(flip),
            stick_zone: (width - self.stick_zone.1, width - self.stick_zone.0),
            ..self
        }
    }

    /// Whether a touch landing at `position` drives the stick.
    pub fn in_stick_zone(&self, position: Vec2) -> bool {
        (self.stick_zone.0..=self.stick_zone.1).contains(&position.x)
    }

    /// Whether a touch landing at `position` presses the dash button. The
    /// target is a little larger than the drawn button, for thumbs.
    pub fn hits_dash(&self, position: Vec2) -> bool {
        position.distance(self.dash_center) <= self.dash_radius * 1.3
    }
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<InputMode>()
        .init_resource::<TouchPad>()
        .init_resource::<PauseButton>()
        .init_resource::<PotionButtons>()
        .init_resource::<ObjectivesButton>()
        .init_resource::<PauseCard>()
        .add_message::<ToggleObjectives>();
}

#[cfg(test)]
mod pause_tests {
    use super::*;

    #[test]
    fn the_pause_button_takes_a_finger_on_it_or_just_beside_it() {
        let button = PauseButton(Some(Rect::new(700.0, 10.0, 730.0, 40.0)));
        assert!(button.hits(Vec2::new(715.0, 25.0)));
        assert!(button.hits(Vec2::new(695.0, 45.0)), "a thumb's width beside it");
        assert!(!button.hits(Vec2::new(650.0, 25.0)));
        assert!(!PauseButton(None).hits(Vec2::new(715.0, 25.0)), "no button, no pause");
    }

    #[test]
    fn the_objectives_tracker_takes_a_finger_on_it_only_while_it_shows() {
        let tracker = ObjectivesButton(Some(Rect::new(600.0, 80.0, 780.0, 110.0)));
        assert!(tracker.hits(Vec2::new(700.0, 95.0)));
        assert!(tracker.hits(Vec2::new(595.0, 115.0)), "a thumb's width beside it");
        assert!(!tracker.hits(Vec2::new(700.0, 200.0)));
        assert!(!ObjectivesButton(None).hits(Vec2::new(700.0, 95.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_fit_a_landscape_phone_without_overlapping() {
        let mut every = Vec::new();
        for stick_size in StickSize::ALL {
            for left_handed in [false, true] {
                every.push(Settings { stick_size, left_handed, ..Settings::default() });
            }
        }
        for size in [Vec2::new(844.0, 390.0), Vec2::new(667.0, 375.0), Vec2::new(1920.0, 1080.0)] {
            for settings in &every {
                let pad = PadLayout::for_window_with(size, settings);
                let inside = |c: Vec2, r: f32| {
                    c.x - r >= 0.0 && c.y - r >= 0.0 && c.x + r <= size.x && c.y + r <= size.y
                };
                assert!(inside(pad.attack_center, pad.attack_radius), "{size} {settings:?}");
                assert!(inside(pad.dash_center, pad.dash_radius), "{size} {settings:?}");
                assert!(inside(pad.stick_home, pad.stick_radius), "{size} {settings:?}");
                assert!(pad.attack_center.distance(pad.dash_center) > pad.attack_radius + pad.dash_radius);
                assert!(pad.in_stick_zone(pad.stick_home + Vec2::X * pad.stick_radius));
                assert!(pad.in_stick_zone(pad.stick_home - Vec2::X * pad.stick_radius));
                assert!(!pad.in_stick_zone(pad.dash_center - Vec2::X * pad.dash_radius * 1.3));
                assert!(!pad.in_stick_zone(pad.dash_center + Vec2::X * pad.dash_radius * 1.3));
                assert!(!pad.in_stick_zone(pad.attack_center));
                // The potion buttons: thumb-sized, on screen, clear of the
                // stick, the dash and attack buttons and each other, even
                // counting the slop a finger is allowed.
                assert!(pad.potion_radius * 2.0 >= 48.0);
                let reach = pad.potion_radius + PauseButton::SLOP;
                for (slot, &center) in pad.potion_centers.iter().enumerate() {
                    assert!(inside(center, pad.potion_radius), "{size} {settings:?} slot {slot}");
                    assert!(
                        center.y - pad.potion_radius > 72.0,
                        "below the pause button: {size} {settings:?}"
                    );
                    for x in [center.x - reach, center.x + reach] {
                        assert!(
                            !pad.in_stick_zone(Vec2::new(x, center.y)),
                            "{size} {settings:?} slot {slot}"
                        );
                    }
                    assert!(
                        center.distance(pad.dash_center) > reach + pad.dash_radius * 1.3,
                        "{size} {settings:?}"
                    );
                    assert!(
                        center.distance(pad.attack_center) > reach + pad.attack_radius - PauseButton::SLOP
                    );
                    for &other in &pad.potion_centers[slot + 1..] {
                        assert!(center.distance(other) >= 2.0 * pad.potion_radius);
                    }
                }
            }
        }
    }

    #[test]
    fn left_handed_players_get_the_stick_on_the_right() {
        let size = Vec2::new(844.0, 390.0);
        let left = PadLayout::for_window_with(size, &Settings { left_handed: true, ..Settings::default() });
        assert!(left.stick_home.x > size.x / 2.0 && left.attack_center.x < size.x / 2.0);
        assert!(left.in_stick_zone(Vec2::new(size.x - 10.0, 200.0)));
        assert!(!left.in_stick_zone(Vec2::new(10.0, 200.0)));
    }

    #[test]
    fn the_stick_size_setting_scales_the_stick() {
        let size = Vec2::new(844.0, 390.0);
        let radius = |stick_size| {
            PadLayout::for_window_with(size, &Settings { stick_size, ..Settings::default() }).stick_radius
        };
        assert!(radius(StickSize::Small) < radius(StickSize::Medium));
        assert!(radius(StickSize::Medium) < radius(StickSize::Large));
    }
}
