//! The 16x16 gear icons: one per [`GearGlyph`], the places an item is worn,
//! and one per [`GearIcon`], the items themselves. They are drawn in white
//! and greys, lit from the top-left, so the UI can tint each with its item's
//! rarity; the plum outline stays dark.

use crate::canvas::Rgba;
use crate::canvas::{CLEAR, Canvas};
use crate::palette::*;
use crate::{GearGlyph, GearIcon};

/// One icon per [`GearGlyph`], in its order.
pub fn icons() -> Vec<Canvas> {
    GearGlyph::ALL.iter().map(|glyph| icon(*glyph).outlined(OUTLINE)).collect()
}

/// One icon per [`GearIcon`], in its order.
pub fn items() -> Vec<Canvas> {
    GearIcon::ALL.iter().map(|icon| item(*icon).outlined(OUTLINE)).collect()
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

/// A band seen at a slant, centred at `(cx, cy)`, `thick` pixels wide.
fn band(c: &mut Canvas, cx: f32, cy: f32, r: f32, thick: f32) {
    c.disc(cx, cy, r, STONE_LIGHT);
    c.disc(cx - 0.5, cy - 0.5, r - 0.8, WHITE);
    c.disc(cx, cy, r - thick, CLEAR);
}

/// A chain from both top corners down to `(8, bottom)`.
fn chain(c: &mut Canvas, bottom: f32) {
    for (x, y) in [(3.0, 1.0), (4.5, 2.5), (6.0, 4.0), (13.0, 1.0), (11.5, 2.5), (10.0, 4.0)] {
        c.set(x as i32, y as i32, STONE_LIGHT);
    }
    c.line((7.0, 5.0), (8.0, bottom), 1.0, STONE_LIGHT);
    c.line((9.0, 5.0), (8.0, bottom), 1.0, STONE_LIGHT);
}

/// A boot whose shaft starts at `top`, its foot pointing right.
fn boot(c: &mut Canvas, top: i32) {
    c.fill_rect(5, top, 5, 11 - top, STEEL);
    c.fill_rect(5, 9, 9, 4, STEEL);
    c.fill_rect(5, top, 2, 11 - top, WHITE);
    c.fill_rect(4, top, 7, 2, WHITE);
    c.fill_rect(5, 13, 10, 2, STONE);
    c.fill_rect(12, 10, 2, 3, STONE_LIGHT);
}

/// A bracer between `x0` and `x1` at the elbow, a pixel narrower at the wrist.
fn bracer(c: &mut Canvas, x0: f32, x1: f32) {
    c.polygon(&[(x0, 2.0), (x1, 2.0), (x1 - 1.0, 14.0), (x0 + 1.0, 14.0)], STEEL);
    c.polygon(&[(x0, 2.0), (x0 + 2.5, 2.0), (x0 + 2.5, 14.0), (x0 + 1.0, 14.0)], WHITE);
}

fn dot(c: &mut Canvas, x: i32, y: i32, color: Rgba) {
    c.set(x, y, color);
}

fn item(icon: GearIcon) -> Canvas {
    let mut c = Canvas::new(16, 16);
    match icon {
        GearIcon::PlainBand => {
            // A thin band and nothing on it.
            band(&mut c, 8.0, 8.5, 5.5, 1.8);
            dot(&mut c, 5, 5, WHITE);
        }
        GearIcon::FlameBand => {
            // A band with a flame of a stone rising from it.
            band(&mut c, 8.0, 10.0, 4.8, 1.8);
            c.polygon(&[(8.0, 0.5), (11.0, 4.5), (10.0, 6.5), (6.0, 6.5), (5.0, 4.5)], STEEL);
            c.polygon(&[(8.0, 0.5), (8.5, 4.0), (7.0, 6.0), (6.0, 4.5)], WHITE);
            dot(&mut c, 9, 5, STONE);
        }
        GearIcon::WingedSignet => {
            // A heavy band under a square face with a wing mark on it.
            band(&mut c, 8.0, 10.5, 4.6, 2.6);
            c.fill_rect(4, 1, 8, 6, STEEL);
            c.fill_rect(4, 1, 8, 1, WHITE);
            c.fill_rect(4, 1, 1, 6, WHITE);
            c.line((5.5, 3.0), (8.0, 5.0), 1.0, STONE);
            c.line((10.5, 3.0), (8.0, 5.0), 1.0, STONE);
        }
        GearIcon::FangCharm => {
            // A cord and a curved fang hanging from it.
            chain(&mut c, 6.0);
            c.disc(8.0, 6.5, 1.3, STONE);
            c.polygon(&[(6.0, 7.0), (11.0, 7.0), (10.0, 11.0), (7.0, 15.0), (7.5, 11.0)], STEEL);
            c.polygon(&[(6.0, 7.0), (8.0, 7.0), (8.0, 11.0), (7.0, 15.0), (7.0, 11.0)], WHITE);
            dot(&mut c, 9, 9, STONE_LIGHT);
        }
        GearIcon::HearthMedallion => {
            // A chain and a round medallion with a flame cut into it.
            chain(&mut c, 7.0);
            c.disc(8.0, 11.0, 4.5, STEEL);
            c.disc(7.3, 10.3, 3.2, WHITE);
            c.disc(8.0, 11.0, 2.8, STONE_LIGHT);
            c.polygon(&[(8.5, 7.5), (10.5, 11.5), (8.0, 14.0), (5.5, 11.5), (7.0, 10.0)], STONE_DARK);
            c.polygon(&[(8.0, 10.5), (9.0, 12.5), (8.0, 13.0), (7.0, 12.5)], STEEL);
        }
        GearIcon::WingedHeart => {
            // A chain, a heart of a gem, a small wing on each side.
            chain(&mut c, 7.0);
            c.polygon(&[(0.5, 6.0), (4.0, 8.5), (4.0, 10.5), (1.5, 9.0)], STONE_LIGHT);
            c.polygon(&[(15.5, 6.0), (12.0, 8.5), (12.0, 10.5), (14.5, 9.0)], STONE_LIGHT);
            c.disc(6.0, 9.0, 2.6, STEEL);
            c.disc(10.0, 9.0, 2.6, STEEL);
            c.polygon(&[(3.5, 9.5), (12.5, 9.5), (8.0, 15.0)], STEEL);
            c.disc(5.6, 8.4, 1.1, WHITE);
            c.line((9.0, 12.0), (11.0, 10.0), 1.0, STONE_LIGHT);
        }
        GearIcon::LacedBoot => {
            // A plain boot, its laces crossed up the shaft.
            boot(&mut c, 2);
            for y in [4, 6, 8] {
                dot(&mut c, 8, y, STONE);
                dot(&mut c, 9, y + 1, STONE);
            }
        }
        GearIcon::StreakBoot => {
            // A short boot running, streaks of speed behind its heel.
            boot(&mut c, 4);
            c.fill_rect(0, 6, 4, 1, STONE_LIGHT);
            c.fill_rect(1, 9, 3, 1, STONE_LIGHT);
            c.fill_rect(0, 12, 4, 1, STONE_LIGHT);
            dot(&mut c, 8, 6, STONE);
        }
        GearIcon::WingedBoot => {
            // A boot with a wing rising from its shaft.
            boot(&mut c, 3);
            c.polygon(&[(10.0, 4.0), (15.5, 1.0), (15.0, 3.5), (13.0, 5.0), (15.0, 5.5), (11.0, 7.5)], WHITE);
            c.line((11.0, 5.0), (14.0, 2.5), 1.0, STONE_LIGHT);
            c.line((11.0, 6.5), (13.5, 5.5), 1.0, STONE_LIGHT);
        }
        GearIcon::RivetedBracer => {
            // A plain cuff with a rivet at each corner.
            bracer(&mut c, 4.0, 12.0);
            for (x, y) in [(6, 4), (10, 4), (7, 12), (10, 12)] {
                dot(&mut c, x, y, STONE);
            }
            c.fill_rect(5, 8, 7, 1, STONE_LIGHT);
        }
        GearIcon::ThornBracer => {
            // A cuff with thorns along its outer edge.
            bracer(&mut c, 3.0, 10.0);
            for y in [2.5, 6.5, 10.5] {
                c.polygon(&[(9.0, y), (15.5, y + 0.5), (9.0, y + 3.0)], STONE_LIGHT);
                c.line((10.0, y + 0.5), (14.0, y + 0.5), 1.0, WHITE);
            }
            c.fill_rect(4, 6, 6, 1, STONE);
            c.fill_rect(5, 10, 5, 1, STONE);
        }
        GearIcon::BoltBracer => {
            // A cuff with a jagged bolt struck across it.
            bracer(&mut c, 4.0, 12.0);
            c.line((10.0, 3.0), (7.0, 8.0), 1.0, STONE_DARK);
            c.line((7.0, 8.0), (10.0, 8.0), 1.0, STONE_DARK);
            c.line((10.0, 8.0), (6.0, 13.0), 1.0, STONE_DARK);
            c.fill_rect(4, 2, 8, 1, STONE);
        }
    }
    c
}
