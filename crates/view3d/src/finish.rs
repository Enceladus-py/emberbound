//! The finish pass: the 3D scene's image laid in the 2D world with a light
//! colour grade and a soft vignette ([`Finish`]).
//!
//! The grade brightens: it lifts the darks and the mids and leaves the
//! whites where they are, so the scene reads light and friendly without
//! anything washing out.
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
}

impl Finish {
    pub(crate) fn new(stage: Handle<Image>, mood: Mood) -> Self {
        Self {
            grade: Vec4::new(mood.saturation, mood.contrast, mood.vignette, mood.lift),
            shade: mood.shade,
            stage,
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

    #[test]
    fn the_grade_is_gentle() {
        for mood in [Mood::WOODS, Mood::SNOW, Mood::DUNES] {
            let finish = Finish::new(Handle::default(), mood);
            assert!((0.95..1.15).contains(&finish.grade.x), "saturation");
            assert!((0.95..1.12).contains(&finish.grade.y), "contrast");
            assert!((0.0..0.15).contains(&finish.grade.z), "a light vignette");
            assert!((0.05..0.3).contains(&finish.grade.w), "a gentle lift");
        }
    }
}
