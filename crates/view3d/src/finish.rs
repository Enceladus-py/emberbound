//! The finish pass: the 3D scene's image laid in the 2D world with a
//! colour grade and a vignette ([`Finish`]).
//!
//! The grade gives the game its mood: a little more contrast, the darks
//! leaning cool and the lights leaning warm, so the warm sun and the cool
//! shade pull apart, and a vignette that sinks the edges into a deep
//! violet and draws the eye to the hero in the middle.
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
    stage: Handle<Image>,
    /// A tint added to the lights, and how much.
    #[uniform(4)]
    glow: Vec4,
}

impl Finish {
    pub(crate) fn new(stage: Handle<Image>, mood: Mood) -> Self {
        Self {
            grade: Vec4::new(mood.saturation, mood.contrast, mood.vignette, mood.lift),
            shade: mood.shade,
            stage,
            glow: mood.glow,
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
        for mood in [Mood::WOODS, Mood::SNOW, Mood::DUNES] {
            let finish = Finish::new(Handle::default(), mood);
            assert!((0.95..1.15).contains(&finish.grade.x), "saturation");
            assert!((1.0..1.2).contains(&finish.grade.y), "contrast");
            assert!((0.15..0.35).contains(&finish.grade.z), "a clear vignette");
            assert!((0.0..0.3).contains(&finish.grade.w), "no more than a gentle lift");
            assert!(finish.shade.z > finish.shade.x, "cool darks");
            assert!(finish.glow.x > finish.glow.z, "warm lights");
        }
    }
}
