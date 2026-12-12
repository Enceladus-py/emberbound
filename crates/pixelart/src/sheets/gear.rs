//! The 16x16 gear icons, one per [`GearGlyph`]: the places an item is worn.
//! They are drawn in white and greys, lit from the top-left, so the UI can
//! tint each with its item's rarity; the plum outline stays dark.

use crate::GearGlyph;
use crate::canvas::{CLEAR, Canvas};
use crate::palette::*;

/// One icon per [`GearGlyph`], in its order.
pub fn icons() -> Vec<Canvas> {
    GearGlyph::ALL.iter().map(|glyph| icon(*glyph).outlined(OUTLINE)).collect()
}

fn icon(glyph: GearGlyph) -> Canvas {
    let mut c = Canvas::new(16, 16);
    match glyph {
        GearGlyph::Ring => {
            // The band, its hole punched out, and a stone on top.
            c.disc(8.0, 9.5, 5.0, STONE_LIGHT);
            c.disc(7.5, 9.0, 4.2, WHITE);
            c.disc(8.0, 9.5, 3.0, CLEAR);
            c.disc(8.0, 3.5, 2.6, STEEL);
            c.disc(7.4, 2.9, 1.1, WHITE);
        }
        GearGlyph::Amulet => {
            // A chain hanging from the top, and a teardrop pendant.
            c.line((3.0, 1.5), (8.0, 7.0), 1.0, STONE_LIGHT);
            c.line((13.0, 1.5), (8.0, 7.0), 1.0, STONE_LIGHT);
            c.polygon(&[(8.0, 6.0), (12.5, 10.5), (8.0, 15.0), (3.5, 10.5)], STEEL);
            c.polygon(&[(8.0, 7.5), (10.5, 10.0), (8.0, 10.0), (5.5, 10.0)], WHITE);
            c.disc(8.0, 10.5, 1.4, STONE);
        }
        GearGlyph::Boots => {
            // The shaft, the foot pointing right, a cuff and a sole.
            c.fill_rect(4, 2, 6, 9, STEEL);
            c.fill_rect(4, 9, 10, 4, STEEL);
            c.fill_rect(4, 2, 2, 9, WHITE);
            c.fill_rect(3, 2, 8, 2, WHITE);
            c.fill_rect(4, 13, 11, 2, STONE);
            c.fill_rect(12, 10, 2, 3, STONE_LIGHT);
        }
        GearGlyph::Bracers => {
            // A cuff, wider at the elbow, with two bands across it.
            c.polygon(&[(4.0, 2.0), (12.0, 2.0), (11.0, 14.0), (5.0, 14.0)], STEEL);
            c.polygon(&[(4.0, 2.0), (6.5, 2.0), (6.5, 14.0), (5.0, 14.0)], WHITE);
            c.fill_rect(4, 4, 8, 2, STONE);
            c.fill_rect(5, 10, 7, 2, STONE);
            c.disc(9.0, 8.0, 1.2, STONE_LIGHT);
        }
    }
    c
}
