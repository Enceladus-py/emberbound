//! The light of each realm: one warm sun with soft shadows and a cool sky.
//!
//! The light is the look: the art keeps its own colours where the sun
//! falls, a little cooler in shade, and the shadows are what make the
//! voxel models read as solid. So there is one sun, one shadow cascade
//! with a small map filtered just enough to soften its steps, and an even
//! sky light, and nothing else to pay for on a phone.

use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::prelude::*;
use emberbound_core::ground::GroundLook;
use emberbound_core::{GameState, HeroState};
use emberbound_domain::profile::RealmId;

use crate::CAMERA_FAR;

/// Shadow map size: small enough for phones, sharp enough at a texel per
/// world unit.
const SHADOW_MAP: usize = 1024;

/// The light of a realm.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mood {
    /// Sunlight, in lux, and its colour.
    pub sun: f32,
    pub sun_color: Color,
    /// Where the sunlight goes: from high up, behind the camera and the
    /// upper left, so faces turned to the player are lit and shadows fall
    /// short, to the right and away. The sky is strong beside the sun, so
    /// the shade stays light and easy on the eye.
    pub travel: Vec3,
    /// Sky light, and its colour: what lights the shade.
    pub sky: f32,
    pub sky_color: Color,
    /// What shows where nothing is drawn yet.
    pub void: Color,
    /// The finish pass's grade (see [`crate::finish`]): saturation,
    /// contrast, vignette strength, how much the darks and mids are
    /// lifted, and a tint added to the darks.
    pub saturation: f32,
    pub contrast: f32,
    pub vignette: f32,
    pub lift: f32,
    pub shade: Vec4,
}

impl Mood {
    /// Yarpak Woods: a bright spring midday, warm in the light, the shade
    /// only a little cooler, so the greens stay fresh.
    pub(crate) const WOODS: Self = Self {
        sun: 1_700.0,
        sun_color: Color::srgb(1.0, 0.96, 0.88),
        travel: Vec3::new(0.45, -1.2, -0.6),
        sky: 2_300.0,
        sky_color: Color::srgb(0.92, 0.96, 1.0),
        void: Color::srgb(0.36, 0.62, 0.34),
        saturation: 1.12,
        contrast: 1.0,
        vignette: 0.08,
        lift: 0.18,
        shade: Vec4::new(0.0, 0.01, 0.025, 1.0),
    };

    /// Buzkar: a clear winter noon, white in the light and softly blue in
    /// the shade.
    pub(crate) const SNOW: Self = Self {
        sun: 1_500.0,
        sun_color: Color::srgb(1.0, 0.98, 0.95),
        travel: Vec3::new(0.45, -1.25, -0.6),
        sky: 2_200.0,
        sky_color: Color::srgb(0.88, 0.93, 1.0),
        void: Color::srgb(0.88, 0.92, 0.97),
        saturation: 1.06,
        contrast: 1.0,
        vignette: 0.06,
        lift: 0.12,
        shade: Vec4::new(0.0, 0.01, 0.03, 1.0),
    };

    /// Kumsar: a hot, high sun, bleaching the sand, with a warm violet in
    /// the shade.
    pub(crate) const DUNES: Self = Self {
        sun: 1_700.0,
        sun_color: Color::srgb(1.0, 0.95, 0.85),
        travel: Vec3::new(0.4, -1.35, -0.55),
        sky: 2_200.0,
        sky_color: Color::srgb(0.98, 0.92, 0.94),
        void: Color::srgb(0.9, 0.8, 0.58),
        saturation: 1.08,
        contrast: 1.0,
        vignette: 0.08,
        lift: 0.14,
        shade: Vec4::new(0.02, 0.0, 0.025, 1.0),
    };

    /// The light of `realm`.
    pub(crate) fn of(realm: RealmId) -> Self {
        match GroundLook::of(realm) {
            look if look == GroundLook::SNOW => Self::SNOW,
            look if look == GroundLook::DUNES => Self::DUNES,
            _ => Self::WOODS,
        }
    }
}

/// Lights the run's realm.
pub(crate) fn set_up(mut commands: Commands, hero: Res<HeroState>) {
    let mood = Mood::of(hero.realm);
    commands.spawn((
        DirectionalLight {
            illuminance: mood.sun,
            color: mood.sun_color,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::default().looking_to(mood.travel, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 1.0,
            maximum_distance: CAMERA_FAR,
            first_cascade_far_bound: CAMERA_FAR,
            ..default()
        }
        .build(),
        DespawnOnExit(GameState::InRun),
    ));
    commands.insert_resource(GlobalAmbientLight { color: mood.sky_color, brightness: mood.sky, ..default() });
    commands.insert_resource(DirectionalLightShadowMap { size: SHADOW_MAP });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sun lights the ground and the faces turned to the camera.
    #[test]
    fn the_sun_lights_what_the_player_sees() {
        for mood in [Mood::WOODS, Mood::SNOW, Mood::DUNES] {
            let towards_sun = -mood.travel.normalize();
            assert!(towards_sun.dot(Vec3::Y) > 0.5, "the ground is lit");
            assert!(towards_sun.dot(Vec3::Z) > 0.3, "fronts are lit");
            assert!(towards_sun.dot(Vec3::NEG_X) > 0.2, "from the left");
        }
    }
}
