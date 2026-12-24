//! The map: the [`minimap`] in the HUD's corner, the [`large`] map a tap on
//! it opens over the frozen run, and what the two share with the HUD's edge
//! pointers and the objectives' lines: the pixel [`icons`], what there is to
//! [`sights`] in the run, and the [`ground`] it all lies on.
//!
//! `M` opens and closes the large map, `L` hides the minimap.
//!
//! Presentation only: it reads the run and changes nothing in it.

pub(crate) mod ground;
pub(crate) mod icons;
pub(crate) mod large;
mod marks;
pub(crate) mod minimap;
pub(crate) mod sights;

use bevy::prelude::*;

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins((ground::plugin, icons::plugin, minimap::plugin, large::plugin));
}

/// A whole number of screen pixels for about `design` design pixels, given
/// back in design pixels, when each design pixel covers `density` of the
/// screen's: art magnified by it keeps square, even pixels, and ground laid
/// out by it glides without shimmering.
pub(crate) fn crisp(design: f32, density: f32) -> f32 {
    let density = density.max(0.01);
    (design * density).round().max(1.0) / density
}

/// `design`, moved to the nearest whole screen pixel (see [`crisp`]).
pub(crate) fn snapped(design: Vec2, density: f32) -> Vec2 {
    let density = density.max(0.01);
    (design * density).round() / density
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crisp_sizes_are_whole_screen_pixels() {
        for density in [0.5, 1.0, 1.5, 1.77, 2.25, 3.0] {
            let pixels = crisp(2.5, density) * density;
            assert!((pixels - pixels.round()).abs() < 1e-3 && pixels >= 1.0, "{density}: {pixels}");
            let at = snapped(Vec2::new(17.3, -4.9), density) * density;
            assert!((at - at.round()).length() < 1e-3);
        }
        assert_eq!(crisp(2.0, 1.5), 2.0, "three pixels of the screen");
        assert!(crisp(0.1, 1.0) >= 1.0, "never nothing");
    }
}
