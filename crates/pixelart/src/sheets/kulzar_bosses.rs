//! Kulzar's bosses (#195): the cracks of lava the Obsidian colossus's slams
//! split (the colossus is drawn in `brutes`); the portals the Imp lord steps
//! between (he is drawn in `summoners`); the gales of ash Yeltun, the wraith
//! queen, sweeps (she is drawn in `sentinels`); and the floor of lava
//! Kulhan's true form calls up, with the rings of cool stone that stay safe
//! in it. Kulhan himself is drawn with the other dragons
//! (`dragons::ashen_true`).

use crate::canvas::Canvas;
use crate::palette::{COAL, CREAM, GOLD, MAROON, ORANGE, PLUM, RED, STONE, STONE_LIGHT, VIOLET};

/// A colour at a given opacity.
fn alpha(color: [u8; 4], a: u8) -> [u8; 4] {
    [color[0], color[1], color[2], a]
}

/// A crack of lava split in the ground (32x8), running along +x from where
/// the colossus' fist fell: a jagged seam of white-hot lava in a band of
/// orange glow and black crust. It seethes: the glow along it shifts
/// between the two frames.
pub fn lava_crack() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut crack = Canvas::new(32, 8);
            for x in 0..32_i32 {
                // The seam wanders up and down as it runs.
                let mid = 3 + [0, 1, 1, 0, -1, -1, 0, 1][(x / 4) as usize % 8];
                let seethe = (x / 3 + frame) % 2 == 0;
                crack.set(x, mid - 2, alpha(COAL, 150));
                crack.set(x, mid - 1, alpha(RED, if seethe { 220 } else { 170 }));
                crack.set(x, mid, alpha(if seethe { CREAM } else { GOLD }, 250));
                crack.set(x, mid + 1, alpha(ORANGE, 230));
                crack.set(x, mid + 2, alpha(MAROON, 150));
            }
            crack
        })
        .collect()
}

/// A portal of the Imp lord (16x16) lying on the ground: a ring of violet
/// fire round a hole of dark, its flames turning between the two frames.
pub fn imp_portal() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut portal = Canvas::new(16, 16);
            for y in 0..16_i32 {
                for x in 0..16_i32 {
                    let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
                    let distance = (dx * dx + dy * dy).sqrt();
                    let turn =
                        ((dy.atan2(dx) * 3.0 / std::f32::consts::PI).floor() as i32 + frame).rem_euclid(2);
                    let color = if distance < 4.5 {
                        Some(alpha(PLUM, 200))
                    } else if distance < 6.0 {
                        Some(if turn == 0 { alpha(VIOLET, 240) } else { alpha(ORANGE, 230) })
                    } else if distance < 7.5 && turn == 0 {
                        Some(alpha(VIOLET, 140))
                    } else {
                        None
                    };
                    if let Some(color) = color {
                        portal.set(x, y, color);
                    }
                }
            }
            portal
        })
        .collect()
}

/// One of the wraith queen's gales (32x8), lying along +x from her: a band
/// of grey ash with burning embers in its heart, its edges ragged and
/// shifting between the two frames.
pub fn ash_gale() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut gale = Canvas::new(32, 8);
            for x in 0..32_i32 {
                let ragged = (x / 2 + frame) % 3 == 0;
                for y in 1..7_i32 {
                    let color = match y {
                        3 | 4 if (x + frame * 2) % 5 == 0 => alpha(GOLD, 240),
                        3 | 4 => alpha(ORANGE, 220),
                        2 | 5 => alpha(STONE_LIGHT, 200),
                        _ => alpha(STONE, if ragged { 180 } else { 120 }),
                    };
                    gale.set(x, y, color);
                }
                if ragged {
                    for y in [0, 7] {
                        gale.set(x, y, alpha(STONE, 110));
                    }
                }
            }
            gale
        })
        .collect()
}

/// The floor of lava Kulhan's true form calls up (32x32): molten rock in
/// slow swirls of orange and red, crusting black in places. Laid on the
/// ground and stretched wide; it churns between the two frames.
pub fn lava_flood() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut flood = Canvas::new(32, 32);
            for y in 0..32_i32 {
                for x in 0..32_i32 {
                    let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
                    if dx * dx + dy * dy > 16.0 * 16.0 {
                        continue;
                    }
                    let swirl = ((x * 3 + y * 5 + frame * 7) / 6 + (x * y + frame) / 23) % 5;
                    let color = match swirl {
                        0 => alpha(GOLD, 230),
                        1 | 2 => alpha(ORANGE, 220),
                        3 => alpha(RED, 220),
                        _ => alpha(MAROON, 200),
                    };
                    flood.set(x, y, color);
                }
            }
            flood
        })
        .collect()
}

/// A ring of cool stone in the lava floor (16x16): a pale, steady ring that
/// stays safe while the ground round it burns.
pub fn safe_ring() -> Vec<Canvas> {
    let mut ring = Canvas::new(16, 16);
    for y in 0..16_i32 {
        for x in 0..16_i32 {
            let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
            let distance = (dx * dx + dy * dy).sqrt();
            if (6.0..7.6).contains(&distance) {
                ring.set(x, y, alpha(CREAM, 240));
            } else if (5.0..6.0).contains(&distance) {
                ring.set(x, y, alpha(STONE_LIGHT, 160));
            }
        }
    }
    vec![ring]
}
