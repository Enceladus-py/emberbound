//! The touch pad: a ring for stick bases and buttons, a knob, and a 16x16
//! icon per [`PadGlyph`] for what the attack and special buttons do. The
//! ring and knob are drawn in white and greys so the UI can tint them.

use crate::PadGlyph;
use crate::canvas::Canvas;
use crate::palette::*;

/// `color` at a given opacity.
fn alpha(color: crate::Rgba, a: u8) -> crate::Rgba {
    [color[0], color[1], color[2], a]
}

/// Paints every pixel of a square canvas by its distance from the centre.
fn round(size: u32, paint: impl Fn(f32, i32, i32) -> Option<crate::Rgba>) -> Canvas {
    let mut canvas = Canvas::new(size, size);
    let centre = size as f32 / 2.0;
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let d = (x as f32 + 0.5 - centre).hypot(y as f32 + 0.5 - centre);
            if let Some(color) = paint(d, x, y) {
                canvas.set(x, y, color);
            }
        }
    }
    canvas
}

/// A 32x32 ring with a chunky outlined rim and a faint inside.
pub fn ring() -> Vec<Canvas> {
    vec![round(32, |d, x, y| match d {
        d if d > 16.0 => None,
        d if d > 15.0 => Some(OUTLINE),
        // Lit from the top-left.
        d if d > 13.0 => Some(if x + y < 30 { WHITE } else { STONE_LIGHT }),
        d if d > 12.0 => Some(alpha(OUTLINE, 160)),
        _ => Some(alpha(WHITE, 60)),
    })]
}

/// The shade over a round cooldown icon, one frame per step of
/// [`crate::COOLDOWN_SWEEP_FRAMES`]: frame `i` darkens the last
/// `(i + 1) / COOLDOWN_SWEEP_FRAMES` of the disc, clockwise from the top,
/// so the lit part grows clockwise as the move recharges, with a bright
/// hand along the shade's leading edge.
pub fn sweep() -> Vec<Canvas> {
    use std::f32::consts::TAU;
    let steps = crate::COOLDOWN_SWEEP_FRAMES;
    (0..steps)
        .map(|i| {
            let left = (i + 1) as f32 / steps as f32;
            let edge = 1.0 - left;
            let mut canvas = round(32, |d, x, y| {
                if d > 15.0 {
                    return None;
                }
                // Clockwise from twelve o'clock, as a share of a turn.
                let turn = (x as f32 + 0.5 - 16.0).atan2(16.0 - (y as f32 + 0.5)) / TAU;
                let turn = turn.rem_euclid(1.0);
                (turn >= edge).then_some(alpha(COAL, 175))
            });
            // The hand: from the hub to the rim, where the shade begins.
            let angle = edge * TAU;
            let tip = (16.0 + 14.0 * angle.sin(), 16.0 - 14.0 * angle.cos());
            canvas.line((16.0, 16.0), tip, 1.0, alpha(WHITE, 210));
            canvas
        })
        .collect()
}

/// The ring around the HUD's dragon badge, one frame per step of
/// [`crate::CHARGE_RING_FRAMES`]: frame `i` lights the first
/// `(i + 1) / CHARGE_RING_FRAMES` of a thin ring, clockwise from the top,
/// in white with a darker outline so the UI can tint it, and a brighter
/// head at its leading edge.
pub fn charge_ring() -> Vec<Canvas> {
    use std::f32::consts::TAU;
    let steps = crate::CHARGE_RING_FRAMES;
    (0..steps)
        .map(|i| {
            let lit = (i + 1) as f32 / steps as f32;
            round(48, |d, x, y| {
                if !(20.5..=24.0).contains(&d) {
                    return None;
                }
                // Clockwise from twelve o'clock, as a share of a turn.
                let turn = (x as f32 + 0.5 - 24.0).atan2(24.0 - (y as f32 + 0.5)) / TAU;
                let turn = turn.rem_euclid(1.0);
                if turn >= lit {
                    return None;
                }
                Some(match d {
                    d if !(21.5..=23.0).contains(&d) => alpha(OUTLINE, 200),
                    // The head: the last sliver lit, brighter.
                    _ if lit - turn < 0.03 => WHITE,
                    _ => STONE_LIGHT,
                })
            })
        })
        .collect()
}

/// The ring round a wishing ribbon (32x32), broad and white so it reads in any
/// tint on any ground: frame `i` is lit as far round as [`charge_ring`]'s.
pub fn wish_ring() -> Vec<Canvas> {
    use std::f32::consts::TAU;
    let steps = crate::CHARGE_RING_FRAMES;
    (0..steps)
        .map(|i| {
            round(32, |d, x, y| {
                let turn = (x as f32 + 0.5 - 16.0).atan2(16.0 - (y as f32 + 0.5)) / TAU;
                let lit = turn.rem_euclid(1.0) < (i + 1) as f32 / steps as f32;
                (lit && (12.5..=16.0).contains(&d)).then_some(WHITE)
            })
        })
        .collect()
}

/// A 16x16 knob: a bevelled, outlined disc.
pub fn knob() -> Vec<Canvas> {
    vec![round(16, |d, x, y| match d {
        d if d > 8.0 => None,
        d if d > 7.0 => Some(OUTLINE),
        _ if x + y < 10 && d < 5.0 && d > 2.5 => Some(WHITE),
        _ if x + y > 18 => Some(STONE),
        _ => Some(STONE_LIGHT),
    })]
}

/// One icon per [`PadGlyph`], in its order.
pub fn icons() -> Vec<Canvas> {
    PadGlyph::ALL.iter().map(|glyph| icon(*glyph).outlined(OUTLINE)).collect()
}

fn icon(glyph: PadGlyph) -> Canvas {
    let mut c = Canvas::new(16, 16);
    match glyph {
        PadGlyph::Sword => {
            c.line((5.0, 11.0), (13.0, 3.0), 2.0, STEEL);
            c.line((6.5, 10.5), (13.0, 3.5), 1.0, WHITE);
            c.line((3.0, 9.0), (7.0, 13.0), 1.6, GOLD);
            c.line((2.5, 13.5), (4.5, 11.5), 1.6, BARK);
        }
        PadGlyph::Greatsword => {
            c.line((4.5, 11.5), (13.0, 3.0), 3.4, STEEL);
            c.line((6.0, 10.0), (13.0, 3.0), 1.0, WHITE);
            c.line((2.0, 8.5), (7.5, 14.0), 2.0, GOLD);
            c.line((1.5, 14.5), (3.5, 12.5), 1.8, BARK);
        }
        PadGlyph::Spear => {
            c.line((2.0, 14.0), (10.5, 5.5), 1.6, BARK);
            c.polygon(&[(9.0, 5.0), (15.0, 1.0), (11.0, 7.0)], STEEL);
            c.line((10.0, 4.0), (14.0, 2.0), 1.0, WHITE);
            c.disc(9.5, 6.5, 1.1, GOLD);
        }
        PadGlyph::Bow => {
            for (from, to) in
                [((5.0, 1.5), (9.5, 5.0)), ((9.5, 5.0), (10.5, 8.0)), ((10.5, 8.0), (9.5, 11.0))]
            {
                c.line(from, to, 1.8, BARK);
            }
            c.line((9.5, 11.0), (5.0, 14.5), 1.8, BARK);
            c.line((5.0, 2.0), (5.0, 14.0), 1.0, WHITE);
            c.line((1.5, 8.0), (13.0, 8.0), 1.0, STEEL);
            c.polygon(&[(12.0, 6.0), (15.5, 8.0), (12.0, 10.0)], STEEL);
            c.line((1.0, 7.0), (2.5, 9.0), 1.0, WHITE);
        }
        PadGlyph::Crossbow => {
            c.line((1.5, 10.5), (12.0, 10.5), 2.6, BARK);
            c.line((10.0, 3.0), (6.0, 9.0), 1.0, WHITE);
            c.line((10.0, 15.0), (6.0, 9.0), 1.0, WHITE);
            c.line((10.0, 3.0), (12.0, 9.0), 1.8, STEEL);
            c.line((12.0, 9.0), (10.0, 15.0), 1.8, STEEL);
            c.line((5.0, 8.0), (14.0, 8.0), 1.0, STONE_LIGHT);
            c.disc(14.0, 8.0, 1.2, ORANGE);
        }
        PadGlyph::Glaive => {
            for blade in [
                [(6.5, 6.0), (9.0, 0.5), (10.0, 6.0)],
                [(10.0, 6.5), (15.5, 9.0), (10.0, 10.0)],
                [(9.5, 10.0), (7.0, 15.5), (6.0, 10.0)],
                [(6.0, 9.5), (0.5, 7.0), (6.0, 6.0)],
            ] {
                c.polygon(&blade, STEEL);
            }
            c.disc(8.0, 8.0, 3.2, STONE_LIGHT);
            c.disc(8.0, 8.0, 1.3, BARK);
        }
        PadGlyph::EmberStaff => {
            c.line((3.0, 14.5), (10.5, 5.5), 1.8, BARK);
            c.disc(11.5, 4.5, 2.6, ORANGE);
            c.disc(11.5, 4.5, 1.6, GOLD);
            c.disc(11.0, 4.0, 0.7, CREAM);
            c.disc(14.5, 1.5, 0.7, RED);
        }
        PadGlyph::FlameTome => {
            c.polygon(
                &[(2.0, 9.0), (8.0, 11.0), (14.0, 9.0), (14.0, 14.0), (8.0, 15.5), (2.0, 14.0)],
                MAROON,
            );
            c.polygon(&[(3.0, 9.5), (8.0, 11.5), (8.0, 14.5), (3.0, 13.0)], SAND_LIGHT);
            c.polygon(&[(8.0, 11.5), (13.0, 9.5), (13.0, 13.0), (8.0, 14.5)], SAND_LIGHT);
            c.polygon(&[(5.5, 8.0), (8.0, 1.0), (10.5, 8.0)], ORANGE);
            c.polygon(&[(6.8, 8.0), (8.0, 4.0), (9.2, 8.0)], GOLD);
        }
        PadGlyph::MeteorRod => {
            c.line((1.5, 1.5), (8.0, 8.0), 2.6, RED);
            c.line((3.0, 1.5), (8.5, 7.0), 1.2, ORANGE);
            c.disc(10.0, 10.0, 4.2, STONE_DARK);
            c.disc(9.5, 9.5, 2.8, STONE);
            c.line((8.0, 11.5), (11.5, 8.0), 1.0, ORANGE);
            c.disc(10.5, 10.5, 0.8, GOLD);
        }
        PadGlyph::TwinDaggers => {
            // Two short blades crossed, hilts down, guards in gold.
            for (grip, tip) in [((3.0, 14.0), (12.5, 3.0)), ((13.0, 14.0), (3.5, 3.0))] {
                let guard = (grip.0 + (tip.0 - grip.0) * 0.3, grip.1 + (tip.1 - grip.1) * 0.3);
                c.line(grip, guard, 1.8, BARK);
                c.line(guard, tip, 1.6, STEEL);
                c.disc(guard.0, guard.1, 1.2, GOLD);
            }
            c.line((11.0, 4.5), (12.5, 3.0), 0.8, WHITE);
            c.line((5.0, 4.5), (3.5, 3.0), 0.8, WHITE);
        }
        PadGlyph::Katana => {
            // A long, slightly curved blade, hilt down-left, with a streak.
            c.line((2.5, 14.0), (5.0, 11.5), 1.8, COAL);
            c.disc(5.5, 11.0, 1.3, GOLD);
            c.line((6.0, 10.5), (10.5, 5.0), 1.6, STEEL);
            c.line((10.5, 5.0), (14.0, 1.5), 1.4, STEEL);
            c.line((11.0, 3.5), (13.5, 1.5), 0.7, WHITE);
            c.line((3.0, 6.5), (7.5, 2.0), 0.8, FROST);
        }
        PadGlyph::ThrowingKnives => {
            // Three small knives fanned out from the grip.
            for (tip, color) in [((6.0, 2.0), STEEL), ((11.0, 3.0), WHITE), ((14.0, 7.5), STEEL)] {
                c.line((5.0, 13.0), tip, 1.4, color);
            }
            c.disc(5.0, 13.0, 1.8, BARK);
            c.disc(5.0, 13.0, 0.8, GOLD);
        }
        PadGlyph::ShieldMace => {
            // A mace held up behind a round stone shield with a gold boss.
            c.line((10.0, 13.0), (12.5, 4.5), 1.4, BARK);
            c.disc(12.8, 3.6, 2.4, STEEL);
            c.disc(12.8, 3.6, 1.0, STONE_LIGHT);
            c.disc(6.5, 9.0, 5.2, STONE_DARK);
            c.disc(6.5, 9.0, 4.0, STONE);
            c.disc(6.5, 9.0, 1.5, GOLD);
        }
        PadGlyph::Warhammer => {
            // A long haft rising to a heavy steel head.
            c.line((4.0, 13.0), (11.0, 5.0), 1.4, BARK);
            // The head lies across the haft's end.
            c.polygon(&[(9.3, 0.4), (15.3, 5.6), (12.7, 8.6), (6.7, 3.4)], STONE_DARK);
            c.polygon(&[(9.5, 1.6), (14.0, 5.6), (12.5, 7.4), (8.0, 3.4)], STEEL);
            c.disc(11.0, 4.5, 1.0, GOLD);
        }
        PadGlyph::Halberd => {
            // A long haft with an axe blade and a spike at its head.
            c.line((3.0, 14.0), (12.0, 3.0), 1.4, BARK);
            c.line((12.0, 3.0), (14.0, 0.5), 1.2, STEEL);
            c.polygon(&[(9.0, 4.0), (12.5, 7.5), (15.0, 4.0), (12.0, 2.0)], STONE_DARK);
            c.polygon(&[(10.0, 4.2), (12.5, 6.4), (14.0, 4.2), (12.0, 3.0)], STEEL);
        }
        PadGlyph::BoneStaff => {
            // A pale bone staff, a small dragon skull with a dark eye on top.
            c.line((3.0, 14.5), (10.5, 5.5), 1.6, SAND_LIGHT);
            c.disc(6.0, 11.0, 0.9, GOLD);
            c.polygon(&[(9.0, 5.0), (12.0, 1.5), (15.0, 3.0), (13.0, 7.0)], WHITE);
            c.line((12.0, 1.5), (10.5, 0.3), 0.8, SAND_LIGHT);
            c.disc(12.6, 3.8, 0.7, COAL);
        }
        PadGlyph::DragonWhistle => {
            // A curved bone whistle, notes rising from its mouth.
            c.line((2.5, 13.5), (7.0, 10.5), 2.2, SAND_LIGHT);
            c.line((7.0, 10.5), (10.0, 6.5), 1.8, WHITE);
            c.disc(4.5, 12.2, 0.7, COAL);
            c.disc(6.6, 10.8, 0.7, COAL);
            c.disc(12.0, 4.5, 1.2, GOLD);
            c.line((13.0, 4.5), (13.0, 1.0), 0.7, GOLD);
            c.disc(14.5, 8.0, 0.9, CREAM);
        }
        PadGlyph::ChainFlail => {
            // A short haft, a chain of links and a spiked iron ball.
            c.line((2.0, 14.0), (5.5, 10.5), 2.2, BARK);
            for (x, y) in [(7.0, 9.0), (8.6, 7.6), (10.0, 6.2)] {
                c.disc(x, y, 0.8, STONE_LIGHT);
            }
            for (from, to) in [((12.0, 0.6), (12.0, 7.4)), ((8.6, 4.0), (15.4, 4.0))] {
                c.line(from, to, 0.9, STEEL);
            }
            c.disc(12.0, 4.0, 2.6, STONE);
            c.disc(11.3, 3.3, 0.9, STEEL);
        }
        PadGlyph::Dash => {
            for (x, color) in [(3.0, FROST), (8.0, WHITE)] {
                c.line((x, 3.0), (x + 5.0, 8.0), 2.2, color);
                c.line((x + 5.0, 8.0), (x, 13.0), 2.2, color);
            }
        }
        PadGlyph::Shadowstep => {
            for (x, color) in [(2.0, PLUM), (7.0, VIOLET)] {
                c.line((x, 3.0), (x + 5.0, 8.0), 2.2, color);
                c.line((x + 5.0, 8.0), (x, 13.0), 2.2, color);
            }
            c.disc(13.5, 3.0, 1.4, GOLD);
        }
        PadGlyph::FlameNova => {
            for i in 0..10 {
                let angle = i as f32 / 10.0 * std::f32::consts::TAU;
                let (x, y) = (8.0 + 5.5 * angle.cos(), 8.0 + 5.5 * angle.sin());
                c.disc(x, y, 1.6, if i % 2 == 0 { ORANGE } else { RED });
            }
            c.disc(8.0, 8.0, 1.8, GOLD);
            c.disc(8.0, 8.0, 0.8, CREAM);
        }
        PadGlyph::VolleyRoll => {
            for tip in [(14.0, 9.0), (13.0, 3.0), (7.5, 2.0)] {
                c.line((2.5, 13.5), tip, 1.0, STEEL);
                c.disc(tip.0, tip.1, 1.1, WHITE);
            }
            c.line((1.5, 12.0), (3.5, 15.0), 1.4, GREEN);
        }
        PadGlyph::Bulwark => {
            c.polygon(&[(2.5, 2.0), (13.5, 2.0), (13.5, 8.0), (8.0, 15.0), (2.5, 8.0)], STEEL);
            c.polygon(&[(4.5, 4.0), (11.5, 4.0), (11.5, 8.0), (8.0, 12.5), (4.5, 8.0)], BLUE);
            c.disc(8.0, 7.0, 1.3, GOLD);
        }
        PadGlyph::Rally => {
            for (y, color) in [(4.0, ORANGE), (9.0, GOLD)] {
                c.line((2.5, y + 5.0), (8.0, y), 2.2, color);
                c.line((8.0, y), (13.5, y + 5.0), 2.2, color);
            }
        }
    }
    c
}
