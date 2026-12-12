//! Kulzar's bosses (#195): Kordag, the Obsidian colossus, and the cracks of
//! lava its slams split; Cinkagan, the Imp lord, and the portals he steps
//! between; Yeltun, the Ash wraith queen, and the gales of ash she sweeps;
//! and the floor of lava Kulhan's true form calls up, with the rings of
//! cool stone that stay safe in it. Kulhan himself is drawn with the other
//! dragons (`dragons::ashen_true`).

use crate::canvas::Canvas;
use crate::palette::{
    COAL, CORAL, CREAM, GOLD, MAROON, ORANGE, OUTLINE, PLUM, RED, STONE, STONE_DARK, STONE_LIGHT, VIOLET,
    WHITE,
};

/// A colour at a given opacity.
fn alpha(color: [u8; 4], a: u8) -> [u8; 4] {
    [color[0], color[1], color[2], a]
}

/// Kordag, the Obsidian colossus (32x32), facing right: a hulking giant of
/// black volcanic glass on short thick legs, its chest and arms split by
/// glowing veins of lava, a crest of obsidian shards on its back and two
/// ember eyes. In its second frame it raises both fists to slam and its
/// veins flare.
pub fn obsidian_colossus() -> Vec<Canvas> {
    (0..2).map(obsidian_colossus_frame).collect()
}

fn obsidian_colossus_frame(frame: i32) -> Canvas {
    let mut canvas = Canvas::new(32, 32);
    let raise = frame as f32 * 4.0;
    let vein = if frame == 0 { ORANGE } else { GOLD };
    // Legs, short and thick, on the ground.
    canvas.fill_rect(10, 23, 5, 7, COAL);
    canvas.fill_rect(18, 23, 5, 7, COAL);
    canvas.fill_rect(9, 29, 7, 2, STONE_DARK);
    canvas.fill_rect(17, 29, 7, 2, STONE_DARK);
    // The crest of shards on its back.
    for (x, h) in [(8.0, 6.0), (11.0, 8.0), (14.0, 7.0)] {
        canvas.polygon(&[(x - 2.0, 12.0), (x, 12.0 - h), (x + 2.0, 12.0)], STONE_DARK);
        canvas.set(x as i32, (12.0 - h + 2.0) as i32, STONE_LIGHT);
    }
    // The body: a great slab of glass, lit along its top edge.
    canvas.ellipse(16.0, 18.0, 10.0, 8.0, COAL);
    canvas.ellipse(15.0, 16.0, 8.0, 5.5, STONE_DARK);
    canvas.line((9.0, 12.0), (20.0, 11.0), 1.0, STONE);
    // Veins of lava across the chest.
    canvas.line((12.0, 15.0), (16.0, 19.0), 1.0, vein);
    canvas.line((16.0, 19.0), (14.0, 23.0), 1.0, vein);
    canvas.line((18.0, 14.0), (21.0, 18.0), 1.0, RED);
    // The head, sunk between the shoulders, and its ember eyes.
    canvas.ellipse(22.0, 11.0, 4.0, 3.5, COAL);
    canvas.set(23, 10, vein);
    canvas.set(25, 10, vein);
    // The arms: hanging fists, or both raised over the head to slam.
    for (shoulder, fist) in
        [((11.0, 15.0), (8.0, 25.0 - raise * 3.0)), ((21.0, 15.0), (26.0, 24.0 - raise * 3.0))]
    {
        canvas.line(shoulder, fist, 4.0, COAL);
        canvas.line(shoulder, fist, 2.0, STONE_DARK);
        canvas.disc(fist.0, fist.1, 2.8, COAL);
        canvas.set(fist.0 as i32, fist.1 as i32, vein);
    }
    canvas.outlined(OUTLINE)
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

/// Cinkagan, the Imp lord (32x32), facing right: a great imp, red-skinned
/// and pot-bellied, on bat wings, with a crown of black horns, a forked
/// tail and a ball of fire held up in one claw. In his second frame his
/// wings beat down and the fire flares.
pub fn imp_lord() -> Vec<Canvas> {
    (0..2).map(imp_lord_frame).collect()
}

fn imp_lord_frame(frame: i32) -> Canvas {
    let mut canvas = Canvas::new(32, 32);
    let beat = frame as f32;
    // Wings, spread behind the body: up, then beaten down.
    for side in [-1.0_f32, 1.0] {
        let root = (16.0 + side * 3.0, 14.0);
        let tip = (16.0 + side * 14.0, 5.0 + beat * 8.0);
        let low = (16.0 + side * 10.0, 18.0 + beat * 3.0);
        canvas.polygon(&[root, tip, low], MAROON);
        canvas.line(root, tip, 1.0, COAL);
    }
    // The tail, forked at its tip.
    canvas.line((12.0, 24.0), (6.0, 28.0), 1.5, RED);
    canvas.line((6.0, 28.0), (4.0, 26.0), 1.0, COAL);
    canvas.line((6.0, 28.0), (4.0, 30.0), 1.0, COAL);
    // Legs and the pot belly.
    canvas.line((14.0, 24.0), (13.0, 30.0), 2.0, MAROON);
    canvas.line((19.0, 24.0), (20.0, 30.0), 2.0, MAROON);
    canvas.ellipse(16.0, 20.0, 6.0, 6.0, RED);
    canvas.ellipse(17.0, 21.0, 3.5, 3.5, CORAL);
    // The head, its horns and gold eyes, a grin.
    canvas.ellipse(17.0, 11.0, 4.5, 4.0, RED);
    for (base, tip) in [((14.0, 8.0), (11.0, 3.0)), ((17.0, 7.0), (17.0, 2.0)), ((20.0, 8.0), (23.0, 3.0))] {
        canvas.line(base, tip, 1.5, COAL);
    }
    canvas.set(16, 10, GOLD);
    canvas.set(19, 10, GOLD);
    canvas.line((16.0, 13.0), (20.0, 13.0), 1.0, MAROON);
    // The claw held up with its ball of fire.
    canvas.line((21.0, 18.0), (25.0, 14.0), 1.5, RED);
    let flame = 2.5 + beat;
    canvas.disc(26.0, 11.0, flame, ORANGE);
    canvas.disc(26.0, 11.5, flame - 1.2, GOLD);
    canvas.set(26, 11, CREAM);
    canvas.outlined(OUTLINE)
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

/// Yeltun, the Ash wraith queen (32x32), facing right: a tall hooded shade
/// of grey ash, her robe trailing away into wisps at the hem, a crown of
/// embers on her hood, two pale eyes, and long arms spread to call the
/// wind. In her second frame her robe streams the other way and her eyes
/// burn.
pub fn wraith_queen() -> Vec<Canvas> {
    (0..2).map(wraith_queen_frame).collect()
}

fn wraith_queen_frame(frame: i32) -> Canvas {
    let mut canvas = Canvas::new(32, 32);
    let sway = if frame == 0 { -1.0 } else { 1.0 };
    // The robe, wide at the hem and trailing into wisps.
    canvas.polygon(&[(16.0, 8.0), (25.0 + sway, 26.0), (7.0 + sway, 26.0)], STONE_DARK);
    canvas.polygon(&[(16.0, 10.0), (21.0 + sway, 24.0), (11.0 + sway, 24.0)], STONE);
    for x in [8.0, 12.0, 16.0, 20.0, 24.0] {
        canvas.line((x + sway, 26.0), (x + sway * 3.0, 30.0), 1.0, STONE_DARK);
    }
    // The arms, spread wide, sleeves fraying into ash.
    canvas.line((13.0, 13.0), (4.0, 10.0 + sway), 2.0, STONE_DARK);
    canvas.line((19.0, 13.0), (28.0, 10.0 - sway), 2.0, STONE_DARK);
    canvas.set(3, (9.0 + sway) as i32, STONE_LIGHT);
    canvas.set(29, (9.0 - sway) as i32, STONE_LIGHT);
    // The hood and the dark under it.
    canvas.ellipse(16.0, 8.0, 4.5, 5.0, STONE_DARK);
    canvas.ellipse(17.0, 9.0, 2.8, 3.2, COAL);
    let eye = if frame == 0 { STONE_LIGHT } else { WHITE };
    canvas.set(16, 9, eye);
    canvas.set(18, 9, eye);
    // The crown of embers on the hood.
    for (x, y) in [(13, 3), (16, 2), (19, 3)] {
        canvas.set(x, y, if frame == 0 { ORANGE } else { GOLD });
        canvas.set(x, y + 1, RED);
    }
    canvas.outlined(OUTLINE)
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
