//! The light of each realm: one low, warm sun with long shadows and a
//! weak, cool sky.
//!
//! The light is the look, and Emberbound's is late and golden: the sun
//! sits low, so every tree, rock and hero throws a long shadow, and the
//! sky is weak and cool, so the shade is deep and blue and the lit faces
//! glow warm against it. That split of warm light and cool shade is what
//! gives the world depth and its own mood. There is one sun, one shadow
//! cascade with a small map filtered just enough to soften its steps, and
//! an even sky light, and nothing else to pay for on a phone.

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
    /// Where the sunlight goes: from low on the upper left, behind the
    /// camera, so faces turned to the player are lit and shadows fall long,
    /// to the right and away.
    pub travel: Vec3,
    /// Sky light, and its colour: what lights the shade.
    pub sky: f32,
    pub sky_color: Color,
    /// What shows where nothing is drawn yet.
    pub void: Color,
    /// The finish pass's grade (see [`crate::finish`]): saturation,
    /// contrast, vignette strength, how much the darks and mids are
    /// lifted, a tint added to the darks and one added to the lights.
    pub saturation: f32,
    pub contrast: f32,
    pub vignette: f32,
    pub lift: f32,
    pub shade: Vec4,
    pub glow: Vec4,
}

impl Mood {
    /// Yarpak Woods: late afternoon in an old forest. Gold where the sun
    /// gets through, deep blue-green in the shade.
    pub(crate) const WOODS: Self = Self {
        sun: 2_800.0,
        sun_color: Color::srgb(1.0, 0.84, 0.62),
        travel: Vec3::new(0.7, -0.85, -0.5),
        sky: 1_300.0,
        sky_color: Color::srgb(0.55, 0.7, 0.95),
        void: Color::srgb(0.16, 0.29, 0.18),
        saturation: 1.1,
        contrast: 1.12,
        vignette: 0.28,
        lift: 0.0,
        shade: Vec4::new(-0.01, 0.015, 0.035, 1.0),
        glow: Vec4::new(0.03, 0.015, -0.015, 1.0),
    };

    /// Buzkar: a pale winter sun low over the snow, the shade a deep cold
    /// blue.
    pub(crate) const SNOW: Self = Self {
        sun: 2_500.0,
        sun_color: Color::srgb(1.0, 0.9, 0.78),
        travel: Vec3::new(0.7, -0.85, -0.5),
        sky: 1_300.0,
        sky_color: Color::srgb(0.58, 0.7, 1.0),
        void: Color::srgb(0.58, 0.64, 0.75),
        saturation: 1.04,
        contrast: 1.1,
        vignette: 0.26,
        lift: 0.0,
        shade: Vec4::new(-0.01, 0.01, 0.04, 1.0),
        glow: Vec4::new(0.025, 0.012, -0.01, 1.0),
    };

    /// Kumsar: the desert at dusk, the sand burning orange in the last sun
    /// and violet in the shade.
    pub(crate) const DUNES: Self = Self {
        sun: 2_800.0,
        sun_color: Color::srgb(1.0, 0.78, 0.55),
        travel: Vec3::new(0.7, -0.85, -0.5),
        sky: 1_200.0,
        sky_color: Color::srgb(0.72, 0.6, 0.9),
        void: Color::srgb(0.6, 0.45, 0.3),
        saturation: 1.08,
        contrast: 1.12,
        vignette: 0.28,
        lift: 0.0,
        shade: Vec4::new(0.02, -0.005, 0.035, 1.0),
        glow: Vec4::new(0.035, 0.012, -0.02, 1.0),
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

    /// The sun lights the ground and the faces turned to the camera, and
    /// is warm against a cooler sky, which is what makes the shade read.
    #[test]
    fn the_sun_lights_what_the_player_sees() {
        for mood in [Mood::WOODS, Mood::SNOW, Mood::DUNES] {
            let towards_sun = -mood.travel.normalize();
            assert!(towards_sun.dot(Vec3::Y) > 0.5, "the ground is lit");
            assert!(towards_sun.dot(Vec3::Z) > 0.3, "fronts are lit");
            assert!(towards_sun.dot(Vec3::NEG_X) > 0.2, "from the left");
            let (sun, sky) = (mood.sun_color.to_srgba(), mood.sky_color.to_srgba());
            assert!(sun.red > sun.blue && sky.blue > sky.red, "warm light, cool shade");
            assert!(mood.sun > mood.sky, "the sun leads");
        }
    }
}
