//! The one shared palette. Every sprite is painted with these 32 colours,
//! which is what makes the art read as one world.

use crate::canvas::{Canvas, Rgba, rgb};

/// Character outlines: a deep plum instead of pure black.
pub const OUTLINE: Rgba = rgb(0x2b1b33);
pub const COAL: Rgba = rgb(0x1d1a24);
pub const STONE_DARK: Rgba = rgb(0x45414f);
pub const STONE: Rgba = rgb(0x73738a);
pub const STONE_LIGHT: Rgba = rgb(0xa3a8b8);
pub const STEEL: Rgba = rgb(0xd3d9e2);
pub const WHITE: Rgba = rgb(0xfbf7ec);
pub const MAROON: Rgba = rgb(0x7c2238);
pub const RED: Rgba = rgb(0xc23a3e);
pub const CORAL: Rgba = rgb(0xee6a4c);
pub const ORANGE: Rgba = rgb(0xf5932e);
pub const GOLD: Rgba = rgb(0xfacd4e);
pub const CREAM: Rgba = rgb(0xfdf1b0);
pub const BARK_DARK: Rgba = rgb(0x54362e);
pub const BARK: Rgba = rgb(0x8a5a3a);
pub const TAN: Rgba = rgb(0xbc8c58);
pub const SAND: Rgba = rgb(0xdcc084);
pub const SAND_LIGHT: Rgba = rgb(0xefdba6);
pub const SKIN: Rgba = rgb(0xf2bd96);
pub const GREEN_DEEP: Rgba = rgb(0x1e5440);
pub const GREEN: Rgba = rgb(0x38824a);
pub const GRASS_SHADE: Rgba = rgb(0x4f9c4a);
pub const GRASS: Rgba = rgb(0x5aa84e);
pub const LIME: Rgba = rgb(0x98d660);
pub const VENOM: Rgba = rgb(0xcff257);
pub const NAVY: Rgba = rgb(0x263468);
pub const BLUE: Rgba = rgb(0x3b6cba);
pub const SKY: Rgba = rgb(0x5fafe4);
pub const ICE: Rgba = rgb(0xaee3f2);
pub const FROST: Rgba = rgb(0xe6f9fc);
pub const PLUM: Rgba = rgb(0x5c2c6e);
pub const VIOLET: Rgba = rgb(0x9c4eb4);

/// The ASCII-art key shared by all hand-drawn sprites.
const KEY: [(char, Rgba); 32] = [
    ('o', OUTLINE),
    ('k', COAL),
    ('1', STONE_DARK),
    ('2', STONE),
    ('3', STONE_LIGHT),
    ('4', STEEL),
    ('w', WHITE),
    ('m', MAROON),
    ('r', RED),
    ('R', CORAL),
    ('O', ORANGE),
    ('y', GOLD),
    ('Y', CREAM),
    ('b', BARK_DARK),
    ('B', BARK),
    ('t', TAN),
    ('s', SAND),
    ('S', SAND_LIGHT),
    ('f', SKIN),
    ('g', GREEN_DEEP),
    ('G', GREEN),
    ('h', GRASS_SHADE),
    ('l', GRASS),
    ('L', LIME),
    ('v', VENOM),
    ('n', NAVY),
    ('u', BLUE),
    ('U', SKY),
    ('i', ICE),
    ('I', FROST),
    ('p', PLUM),
    ('P', VIOLET),
];

/// Rasterises ASCII art drawn with the shared [`KEY`]; `.` is transparent.
pub fn art(rows: &[&str]) -> Canvas {
    assert!(
        rows.iter().all(|row| row.chars().count() == rows[0].chars().count()),
        "ragged sprite art: {rows:?}"
    );
    Canvas::from_art(rows, &KEY)
}

/// Like [`art`], with `extra` colours keyed by characters the shared key
/// leaves free (an outfit's own dyes); an `extra` entry wins over the key.
pub fn art_keyed(rows: &[&str], extra: &[(char, Rgba)]) -> Canvas {
    if extra.is_empty() {
        return art(rows);
    }
    assert!(
        rows.iter().all(|row| row.chars().count() == rows[0].chars().count()),
        "ragged sprite art: {rows:?}"
    );
    let key: Vec<(char, Rgba)> = extra.iter().chain(KEY.iter()).copied().collect();
    Canvas::from_art(rows, &key)
}

/// Like [`art`], with the plum character outline added around the shape.
pub fn outlined_art(rows: &[&str]) -> Canvas {
    art(rows).outlined(OUTLINE)
}

// --- The world's colours ---------------------------------------------
//
// The ground, its plants and its obstacles are drawn for the 3D view in
// deep, rich colours: moss greens, warm ochre earth and dark teal water, so
// the world reads as old and wild, and the warm sun and the embers in the
// air glow against it. Neighbouring shades sit close together so the eye
// rests, and there are no dark outlines: the sun and sky shade it in 3D.

/// Meadow grass: its open field, a gentle shade, a sunlit tip and the
/// deeper green at the root of a tuft.
pub const MEADOW: Rgba = rgb(0x4a7044);
pub const MEADOW_SHADE: Rgba = rgb(0x436840);
pub const MEADOW_LIGHT: Rgba = rgb(0x5c8250);
pub const MEADOW_DEEP: Rgba = rgb(0x365839);
/// Leaves of the woods' oaks, from shade to sunlit top.
pub const LEAF_DEEP: Rgba = rgb(0x1f4f3c);
pub const LEAF: Rgba = rgb(0x2f6d47);
pub const LEAF_LIGHT: Rgba = rgb(0x4b9055);
pub const LEAF_TIP: Rgba = rgb(0x7cb763);
/// Needles of the pines: cooler than the oaks.
pub const NEEDLE_DEEP: Rgba = rgb(0x17403d);
pub const NEEDLE: Rgba = rgb(0x245d4c);
pub const NEEDLE_LIGHT: Rgba = rgb(0x3f8058);
/// Bark, warm and light.
pub const TRUNK: Rgba = rgb(0x7a5236);
pub const TRUNK_DARK: Rgba = rgb(0x553826);
pub const TRUNK_LIGHT: Rgba = rgb(0x9a6c45);
/// A dirt path and the pale sand of a shore.
pub const PATH: Rgba = rgb(0xa97a4a);
pub const PATH_DARK: Rgba = rgb(0x8f643c);
pub const PATH_LIGHT: Rgba = rgb(0xc09160);
pub const SHORE: Rgba = rgb(0xc8aa74);
pub const SHORE_DARK: Rgba = rgb(0xb39461);
pub const SHORE_LIGHT: Rgba = rgb(0xdcc38f);
/// Clear water: its body, a deeper band, its crests and foam.
pub const LAGOON: Rgba = rgb(0x236a86);
pub const LAGOON_DEEP: Rgba = rgb(0x1a5470);
pub const LAGOON_CREST: Rgba = rgb(0x4f9cb4);
pub const LAGOON_FOAM: Rgba = rgb(0xb6e0ea);
/// Rocks: warm light greys, lit from above.
pub const PEBBLE_DARK: Rgba = rgb(0x545566);
pub const PEBBLE: Rgba = rgb(0x6f7182);
pub const PEBBLE_LIGHT: Rgba = rgb(0x8f92a2);
pub const PEBBLE_TOP: Rgba = rgb(0xb2b5c2);
/// Snow, its soft blue shade, and the blue of deep drifts.
pub const DRIFT: Rgba = rgb(0xe6edf5);
pub const DRIFT_SHADE: Rgba = rgb(0xc9d6e6);
pub const DRIFT_DEEP: Rgba = rgb(0xa3b6d2);
/// Dunes: the sand, a ripple's lit crest and its trough.
pub const DUNE: Rgba = rgb(0xcfa766);
pub const DUNE_CREST: Rgba = rgb(0xe2c286);
pub const DUNE_TROUGH: Rgba = rgb(0xb78e54);
