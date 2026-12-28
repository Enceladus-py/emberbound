//! The art of the web page's loading screen (#438).
//!
//! The page shows a scene before the game has arrived, so it cannot ask the
//! game for its sprites: the few it needs, and the pixel font, are written
//! into `index.html` as text. [`loading_art`] is that text, and a test keeps
//! the page's copy the same as the sprites here. After changing one of them:
//!
//! `cargo run -p emberbound_pixelart --example loading -- index.html`

use std::fmt::Write;

use crate::font::page_glyphs;
use crate::{SpriteId, sheet};

/// The lines in `index.html` the art stands between.
pub const LOADING_ART_FROM: &str = "      // <loading-art>\n";
pub const LOADING_ART_TO: &str = "      // </loading-art>\n";

/// Colours are numbered by these, in order; `.` is see-through.
const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// A dragon friend's wingbeat seen from its right side (east): it flies right.
const EAST: [usize; 6] = [16, 17, 18, 19, 20, 21];
/// The same half turned to the camera (south-east): it looks at the fire.
const SOUTH_EAST: [usize; 6] = [8, 9, 10, 11, 12, 13];

/// The scene's sprites: the page's name for each, the sheet, and its frames.
const SCENE: [(&str, SpriteId, &[usize]); 5] = [
    ("fire", SpriteId::CampFire, &[0, 1, 2, 3]),
    ("yurt", SpriteId::CampYurt, &[0]),
    ("hero", SpriteId::HeroIdle, &[2, 3]),
    ("hatchling", SpriteId::CompanionHatchling, &SOUTH_EAST),
    ("drake", SpriteId::CompanionDrake, &EAST),
];

/// The lines that belong between [`LOADING_ART_FROM`] and [`LOADING_ART_TO`]:
/// `ART`, each sprite's width, colours and frames (a character a pixel, row
/// by row), and `FONT`, each glyph's width, rise above the capitals and rows
/// as bits.
pub fn loading_art() -> String {
    let mut out = String::from("      const ART = {\n");
    for (name, id, frames) in SCENE {
        let sheet = sheet(id);
        let mut colors: Vec<[u8; 4]> = Vec::new();
        let mut drawn = Vec::new();
        for &frame in frames {
            let pixels = sheet.frames[frame].chunks(4).map(|px| {
                if px[3] == 0 {
                    return '.';
                }
                let color = [px[0], px[1], px[2], px[3]];
                let index = colors.iter().position(|known| *known == color).unwrap_or_else(|| {
                    colors.push(color);
                    colors.len() - 1
                });
                char::from(DIGITS[index])
            });
            drawn.push(format!("\"{}\"", pixels.collect::<String>()));
        }
        let colors: Vec<String> =
            colors.iter().map(|[r, g, b, a]| format!("\"#{r:02x}{g:02x}{b:02x}{a:02x}\"")).collect();
        let (width, colors, frames) = (sheet.frame_width, colors.join(","), drawn.join(","));
        writeln!(out, "        {name}: {{ width: {width}, colors: [{colors}], frames: [{frames}] }},")
            .unwrap();
    }
    out.push_str("      };\n      const FONT = {\n");
    for (c, width, rise, rows) in page_glyphs() {
        writeln!(out, "        \"{c}\": [{width},{rise},{rows:?}],").unwrap();
    }
    out.push_str("      };\n");
    out
}

/// `page` with its art made afresh; `None` if it has no place for it.
pub fn with_loading_art(page: &str) -> Option<String> {
    let (before, rest) = page.split_once(LOADING_ART_FROM)?;
    let (_, after) = rest.split_once(LOADING_ART_TO)?;
    Some(format!("{before}{LOADING_ART_FROM}{}{LOADING_ART_TO}{after}", loading_art()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_shows_the_games_own_sprites() {
        let page = include_str!("../../../index.html");
        let fresh = with_loading_art(page).expect("index.html has a place for the art");
        assert!(page == fresh, "run: cargo run -p emberbound_pixelart --example loading -- index.html");
    }
}
