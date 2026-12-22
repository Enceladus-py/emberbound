//! The finish pass: the 3D scene's image laid in the 2D world with a
//! colour grade and a vignette ([`Finish`]).
//!
//! The grade gives the game its mood: a little more contrast, the darks
//! leaning cool and the lights leaning warm, so the warm sun and the cool
//! shade pull apart, and a vignette that sinks the edges into a deep
//! violet and draws the eye to the hero in the middle. Every muted colour
//! leans towards the realm's own palette, keeping its brightness, so the
//! realm reads as one place; vivid colours (the hero, embers, pickups,
//! danger) are left alone, so they stand out. A soft warm pool of light
//! sits round the hero.
//!
//! One texture read a texel at the art's own resolution, so it costs next
//! to nothing. No palette snapping, dithering, bloom or blur: the look is
//! clean and calm, and the art's colours stay its own.

use bevy::asset::uuid_handle;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::{Shader, ShaderRef};
use bevy::sprite_render::{Material2d, Material2dPlugin};

use crate::light::Mood;

/// The finish shader, kept in the binary.
const SHADER: Handle<Shader> = uuid_handle!("6b1b1c86-4b5e-4f0c-9d0a-3c6f2a7e9d41");
const SOURCE: &str = include_str!("finish.wgsl");

/// The 3D scene's image, graded.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(crate) struct Finish {
    /// Saturation, contrast, vignette strength and lift.
    #[uniform(0)]
    grade: Vec4,
    /// A tint added to the darks, and how much.
    #[uniform(1)]
    shade: Vec4,
    #[texture(2)]
    #[sampler(3)]
    pub(crate) stage: Handle<Image>,
    /// A tint added to the lights, and how much.
    #[uniform(4)]
    glow: Vec4,
    /// The realm's palette, shade to light, in linear colour; the first
    /// carries in its alpha how strongly muted colours lean to it.
    #[uniform(5)]
    ramp_shade: Vec4,
    #[uniform(6)]
    ramp_base: Vec4,
    #[uniform(7)]
    ramp_mid: Vec4,
    #[uniform(8)]
    ramp_light: Vec4,
    /// The warm pool round the hero: its tint, and how bright.
    #[uniform(9)]
    pool: Vec4,
}

/// How strongly muted colours lean to the realm's palette.
const RAMP_STRENGTH: f32 = 0.45;
/// The pool of light round the hero: warm, and a little brighter.
const POOL: Vec4 = Vec4::new(1.0, 0.86, 0.66, 0.14);

/// A colour as linear RGB, with `alpha` in the fourth place.
fn linear(color: Color, alpha: f32) -> Vec4 {
    let [r, g, b, _] = color.to_linear().to_f32_array();
    Vec4::new(r, g, b, alpha)
}

impl Finish {
    pub(crate) fn new(stage: Handle<Image>, mood: Mood) -> Self {
        Self {
            grade: Vec4::new(mood.saturation, mood.contrast, mood.vignette, mood.lift),
            shade: mood.shade,
            stage,
            glow: mood.glow,
            ramp_shade: linear(mood.ramp[0], RAMP_STRENGTH),
            ramp_base: linear(mood.ramp[1], 1.0),
            ramp_mid: linear(mood.ramp[2], 1.0),
            ramp_light: linear(mood.ramp[3], 1.0),
            pool: POOL,
        }
    }
}

impl Material2d for Finish {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

pub(crate) fn register(app: &mut App) {
    app.add_plugins(Material2dPlugin::<Finish>::default());
    // Headless apps keep no shaders.
    if let Some(mut shaders) = app.world_mut().get_resource_mut::<Assets<Shader>>() {
        let _ = shaders.insert(SHADER.id(), Shader::from_wgsl(SOURCE, "view3d/finish.wgsl"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader parses and validates, so a mistake shows in the tests
    /// rather than as a blank screen.
    #[test]
    fn the_finish_shader_is_valid() {
        let module = naga::front::wgsl::parse_str(SOURCE).expect("finish.wgsl parses");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::default(),
        )
        .validate(&module)
        .expect("finish.wgsl validates");
    }

    /// The grade shapes the light without washing it out or crushing it.
    #[test]
    fn the_grade_is_moody_not_heavy() {
        for mood in [Mood::WOODS, Mood::SNOW, Mood::DUNES, Mood::MARSH, Mood::CALDERA] {
            let finish = Finish::new(Handle::default(), mood);
            assert!((0.95..1.15).contains(&finish.grade.x), "saturation");
            assert!((1.0..1.2).contains(&finish.grade.y), "contrast");
            // A light vignette: dark edges tire the eyes over a run.
            assert!((0.05..0.2).contains(&finish.grade.z), "a light vignette");
            assert!((0.0..0.3).contains(&finish.grade.w), "no more than a gentle lift");
            assert!(finish.shade.z > finish.shade.x, "cool darks");
            assert!(finish.glow.x > finish.glow.z, "warm lights");
            let ramp = [finish.ramp_shade, finish.ramp_base, finish.ramp_mid, finish.ramp_light];
            let luma = |c: Vec4| c.truncate().dot(Vec3::new(0.2126, 0.7152, 0.0722));
            assert!(ramp.windows(2).all(|pair| luma(pair[0]) < luma(pair[1])), "the ramp climbs");
            assert!((0.2..0.6).contains(&finish.ramp_shade.w), "a lean, not a repaint");
        }
    }
}
