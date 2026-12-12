//! Sword slash, pickups and short-lived effects.

use super::hash;
use crate::canvas::Canvas;
use crate::palette::{
    CORAL, CREAM, FROST, GOLD, GRASS, GREEN, GREEN_DEEP, ICE, LIME, ORANGE, RED, SAND_LIGHT, SKY, STEEL,
    STONE, STONE_LIGHT, VENOM, WHITE, art, outlined_art,
};

/// A crescent bulging to the right. `sweep` is how far the blade has
/// travelled (the arc grows from the top), `thickness` thins it as it fades.
fn crescent(sweep: f32, thickness: f32, alpha: u8, seed: u32) -> Canvas {
    let mut frame = Canvas::new(24, 24);
    let (cx, cy, outer) = (5.5_f32, 12.0_f32, 11.0_f32);
    for y in 0..24 {
        for x in 0..24 {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let dist = dx.hypot(dy);
            // Angle along the arc: 0 at the top tip, 1 at the bottom tip.
            let along = (dy.atan2(dx) / std::f32::consts::PI + 0.5).clamp(0.0, 1.0);
            // The blade is thickest mid-swing and tapers to both tips.
            let width = thickness * (1.0 - (2.0 * along - 1.0).powi(2)).max(0.0).sqrt();
            if dx < 0.0 || along > sweep || dist > outer || dist < outer - width {
                continue;
            }
            let depth = (outer - dist) / width.max(0.01);
            let color = if depth < 0.34 {
                WHITE
            } else if depth < 0.62 {
                CREAM
            } else if depth < 0.85 {
                GOLD
            } else {
                ORANGE
            };
            // Later frames break up into embers.
            if alpha < 255 && hash(x as u32, y as u32, seed) % 255 > alpha as u32 {
                continue;
            }
            frame.set(x, y, [color[0], color[1], color[2], alpha.max(120)]);
        }
    }
    frame
}

pub fn slash_arc() -> Vec<Canvas> {
    vec![
        crescent(0.55, 5.0, 255, 1),
        crescent(1.0, 5.5, 255, 2),
        crescent(1.0, 3.6, 200, 3),
        crescent(1.0, 2.2, 110, 4),
    ]
}

/// A spear's jab pointing right: a streak of light that shoots out to its
/// full length (24x8), then thins and breaks up into embers.
pub fn thrust_streak() -> Vec<Canvas> {
    let streak = |length: f32, thickness: f32, alpha: u8, seed: u32| {
        let mut frame = Canvas::new(24, 8);
        for y in 0..8 {
            for x in 0..24 {
                let along = (x as f32 + 0.5) / 24.0;
                if along > length {
                    continue;
                }
                // Thickest near the tip, tapering back toward the hero.
                let width = thickness * (0.35 + 0.65 * along / length);
                let off = (y as f32 + 0.5 - 4.0).abs();
                if off > width / 2.0 {
                    continue;
                }
                let depth = off / (width / 2.0).max(0.01);
                let color = if depth < 0.4 {
                    WHITE
                } else if depth < 0.75 {
                    CREAM
                } else {
                    GOLD
                };
                if alpha < 255 && hash(x as u32, y as u32, seed) % 255 > alpha as u32 {
                    continue;
                }
                frame.set(x, y, [color[0], color[1], color[2], alpha.max(120)]);
            }
        }
        frame
    };
    vec![
        streak(0.55, 4.0, 255, 11),
        streak(1.0, 5.0, 255, 12),
        streak(1.0, 3.0, 190, 13),
        streak(1.0, 2.0, 100, 14),
    ]
}

/// A greatsword's slam: a ring of dust and embers spreading over the ground
/// from the centre (32x32), fading as it grows.
pub fn ground_slam() -> Vec<Canvas> {
    spreading_ring([CREAM, ORANGE, STONE_LIGHT])
}

/// The Emberseer's Flame Nova: the same spreading ring, all fire (32x32).
pub fn flame_nova() -> Vec<Canvas> {
    spreading_ring([GOLD, ORANGE, RED])
}

/// A warhammer's slam: the same spreading ring, in dust and stone (32x32).
pub fn hammer_quake() -> Vec<Canvas> {
    spreading_ring([SAND_LIGHT, STONE_LIGHT, STONE])
}

/// A halberd's spin (32x32): a band of steel near the edge that sweeps once
/// around the centre, counter-clockwise from the right, bright at its
/// leading edge and fading behind, then thins away.
pub fn halberd_spin() -> Vec<Canvas> {
    let band = |sweep: f32, alpha: u8, seed: u32| {
        let mut frame = Canvas::new(32, 32);
        for y in 0..32 {
            for x in 0..32 {
                let (dx, dy) = (x as f32 + 0.5 - 16.0, y as f32 + 0.5 - 16.0);
                let depth = 15.5 - dx.hypot(dy);
                if !(0.0..=4.0).contains(&depth) {
                    continue;
                }
                // Counter-clockwise on screen: rows run downward.
                let angle = (-dy).atan2(dx).rem_euclid(std::f32::consts::TAU).to_degrees();
                if angle > sweep {
                    continue;
                }
                let behind = (sweep - angle) / 360.0;
                let color = if behind < 0.1 {
                    WHITE
                } else if behind < 0.35 {
                    STEEL
                } else {
                    STONE_LIGHT
                };
                let fade = alpha as f32 * (1.0 - behind * 0.6);
                if hash(x as u32, y as u32, seed) % 255 > fade as u32 {
                    continue;
                }
                frame.set(x, y, [color[0], color[1], color[2], (fade as u8).max(120)]);
            }
        }
        frame
    };
    vec![band(120.0, 255, 31), band(240.0, 255, 32), band(360.0, 230, 33), band(360.0, 130, 34)]
}

/// A ring spreading from the centre (32x32), fading as it grows, painted
/// from its outer edge inward with `colors`.
fn spreading_ring(colors: [crate::Rgba; 3]) -> Vec<Canvas> {
    let [outer, middle, inner] = colors;
    let ring = |radius: f32, thickness: f32, alpha: u8, seed: u32| {
        let mut frame = Canvas::new(32, 32);
        for y in 0..32 {
            for x in 0..32 {
                let (dx, dy) = (x as f32 + 0.5 - 16.0, y as f32 + 0.5 - 16.0);
                let depth = radius - dx.hypot(dy);
                if !(0.0..=thickness).contains(&depth) {
                    continue;
                }
                let share = depth / thickness;
                let color = if share < 0.3 {
                    outer
                } else if share < 0.6 {
                    middle
                } else {
                    inner
                };
                if alpha < 255 && hash(x as u32, y as u32, seed) % 255 > alpha as u32 {
                    continue;
                }
                frame.set(x, y, [color[0], color[1], color[2], alpha.max(120)]);
            }
        }
        frame
    };
    vec![
        ring(6.0, 4.0, 255, 21),
        ring(10.0, 4.0, 255, 22),
        ring(13.0, 3.0, 190, 23),
        ring(15.5, 2.0, 110, 24),
    ]
}

/// A flame tome's breath pointing right (24x24): a cone of fire from the
/// left edge, hot gold near the book and red at its tip, that licks out to
/// its full length and gutters.
pub fn flame_cone() -> Vec<Canvas> {
    let cone = |length: f32, alpha: u8, seed: u32| {
        let mut frame = Canvas::new(24, 24);
        let half = 30f32.to_radians();
        for y in 0..24 {
            for x in 0..24 {
                let (dx, dy) = (x as f32 + 0.5, y as f32 + 0.5 - 12.0);
                let along = dx.hypot(dy) / 24.0;
                if along > length || dy.atan2(dx).abs() > half {
                    continue;
                }
                // Ragged flames: drop a few pixels, more towards the tip.
                let flicker = hash(x as u32, y as u32, seed) % 255;
                if flicker as f32 > 255.0 * (1.15 - along) || (alpha < 255 && flicker > alpha as u32) {
                    continue;
                }
                let color = if along < 0.3 {
                    CREAM
                } else if along < 0.55 {
                    GOLD
                } else if along < 0.8 {
                    ORANGE
                } else {
                    RED
                };
                frame.set(x, y, [color[0], color[1], color[2], alpha.max(140)]);
            }
        }
        frame
    };
    vec![cone(0.6, 255, 31), cone(1.0, 255, 32), cone(1.0, 200, 33), cone(0.9, 120, 34)]
}

/// A shield bash pointing right (24x24): bands of shockwave, steel and
/// dust, spreading out through a cone from the left edge and breaking up.
pub fn shield_bash() -> Vec<Canvas> {
    let bash = |front: f32, alpha: u8, seed: u32| {
        let mut frame = Canvas::new(24, 24);
        let half = 40f32.to_radians();
        for y in 0..24 {
            for x in 0..24 {
                let (dx, dy) = (x as f32 + 0.5, y as f32 + 0.5 - 12.0);
                let along = dx.hypot(dy) / 24.0;
                if along > front || dy.atan2(dx).abs() > half {
                    continue;
                }
                // Two bands: the wave front and a fainter one behind it.
                let behind = front - along;
                let color = if behind < 0.08 {
                    WHITE
                } else if behind < 0.16 {
                    STEEL
                } else if (0.3..0.38).contains(&behind) {
                    STONE_LIGHT
                } else {
                    continue;
                };
                if alpha < 255 && hash(x as u32, y as u32, seed) % 255 > alpha as u32 {
                    continue;
                }
                frame.set(x, y, [color[0], color[1], color[2], alpha.max(120)]);
            }
        }
        frame
    };
    vec![bash(0.45, 255, 41), bash(0.75, 255, 42), bash(0.95, 190, 43), bash(1.0, 110, 44)]
}

/// The Bastion's Bulwark (24x24): a ward of pale steel around the hero,
/// its rim shimmering between two frames.
pub fn bulwark_ward() -> Vec<Canvas> {
    let ward = |seed: u32| {
        let mut frame = Canvas::new(24, 24);
        for y in 0..24 {
            for x in 0..24 {
                let (dx, dy) = (x as f32 + 0.5 - 12.0, y as f32 + 0.5 - 12.0);
                let depth = 11.5 - dx.hypot(dy);
                if depth < 0.0 {
                    continue;
                }
                let (color, alpha) = if depth < 1.2 {
                    (if hash(x as u32, y as u32, seed).is_multiple_of(3) { WHITE } else { FROST }, 230)
                } else if depth < 2.4 {
                    (ICE, 150)
                } else if hash(x as u32, y as u32, seed).is_multiple_of(7) {
                    (SKY, 70)
                } else {
                    continue;
                };
                frame.set(x, y, [color[0], color[1], color[2], alpha]);
            }
        }
        frame
    };
    vec![ward(51), ward(52)]
}

/// Where a meteor will land (16x16): a dashed red ring on the ground that
/// pulses between two sizes.
pub fn meteor_mark() -> Vec<Canvas> {
    let mark = |radius: f32, color: crate::Rgba| {
        let mut frame = Canvas::new(16, 16);
        for y in 0..16 {
            for x in 0..16 {
                let (dx, dy) = (x as f32 + 0.5 - 8.0, y as f32 + 0.5 - 8.0);
                let dashed = ((dy.atan2(dx) + std::f32::consts::PI) * 8.0 / std::f32::consts::TAU) as u32 % 2;
                if (dx.hypot(dy) - radius).abs() <= 0.8 && dashed == 0 {
                    frame.set(x, y, [color[0], color[1], color[2], 220]);
                }
            }
        }
        frame.set(7, 7, [ORANGE[0], ORANGE[1], ORANGE[2], 255]);
        frame.set(8, 8, [ORANGE[0], ORANGE[1], ORANGE[2], 255]);
        frame
    };
    vec![mark(7.0, RED), mark(5.5, ORANGE)]
}

/// Where a brute boss is about to charge (32x8, pointing right from the
/// left edge): two dashed red edges and coral chevrons between them, which
/// march forward from one frame to the next. Stretched along the charge.
pub fn charge_lane() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut lane = Canvas::new(32, 8);
            for x in 0..32_i32 {
                if (x / 2 + frame) % 2 == 0 {
                    for y in [0, 7] {
                        lane.set(x, y, [RED[0], RED[1], RED[2], 200]);
                    }
                }
                // A chevron every 8 pixels: `>` spanning rows 1-6.
                for y in 1..7_i32 {
                    let bend = if y < 4 { y - 1 } else { 6 - y };
                    if (x - bend - frame * 4).rem_euclid(8) < 2 {
                        lane.set(x, y, [CORAL[0], CORAL[1], CORAL[2], 150]);
                    }
                }
            }
            lane
        })
        .collect()
}

/// A round patch of healing moss on the ground, dotted with tiny flowers
/// that twinkle between the two frames: where Mossback's spores land.
pub fn moss_patch() -> Vec<Canvas> {
    (0..2)
        .map(|frame| {
            let mut patch = Canvas::new(16, 16);
            for y in 0..16_i32 {
                for x in 0..16_i32 {
                    let d = (x as f32 + 0.5 - 8.0).hypot(y as f32 + 0.5 - 8.0) / 7.5;
                    let speck = hash(x as u32, y as u32, 23) % 9;
                    let color = match d {
                        d if d > 1.0 => continue,
                        d if d > 0.82 => [GREEN_DEEP[0], GREEN_DEEP[1], GREEN_DEEP[2], 150],
                        // The flowers swap colours from one frame to the next.
                        _ if speck == 0 && d < 0.7 => {
                            if frame == 0 {
                                VENOM
                            } else {
                                WHITE
                            }
                        }
                        _ if speck == 1 && d < 0.7 => {
                            if frame == 0 {
                                WHITE
                            } else {
                                VENOM
                            }
                        }
                        d if d > 0.6 => [GREEN[0], GREEN[1], GREEN[2], 210],
                        _ if speck.is_multiple_of(3) => LIME,
                        _ => [GRASS[0], GRASS[1], GRASS[2], 220],
                    };
                    patch.set(x, y, color);
                }
            }
            patch
        })
        .collect()
}

/// A patch of ice a frost slime leaves behind: a pale, half-clear disc with
/// a few glints that trade places from one frame to the next.
pub fn ice_patch() -> Vec<Canvas> {
    (0..2)
        .map(|frame| {
            let mut patch = Canvas::new(16, 16);
            for y in 0..16_i32 {
                for x in 0..16_i32 {
                    let d = (x as f32 + 0.5 - 8.0).hypot(y as f32 + 0.5 - 8.0) / 7.5;
                    let speck = hash(x as u32, y as u32, 31) % 11;
                    let color = match d {
                        d if d > 1.0 => continue,
                        d if d > 0.82 => [SKY[0], SKY[1], SKY[2], 140],
                        _ if speck == frame && d < 0.75 => WHITE,
                        d if d > 0.55 => [ICE[0], ICE[1], ICE[2], 170],
                        _ if speck.is_multiple_of(4) => [FROST[0], FROST[1], FROST[2], 200],
                        _ => [ICE[0], ICE[1], ICE[2], 130],
                    };
                    patch.set(x, y, color);
                }
            }
            patch
        })
        .collect()
}

/// One pillar of the Frost shaman's ice walls (12x20, standing on its
/// bottom edge): three shards of ice on a frozen footing, the tallest in
/// the middle, with a glint that runs down it between the two frames.
pub fn ice_pillar() -> Vec<Canvas> {
    const GLINT_HIGH: [&str; 20] = [
        "............",
        "............",
        ".....I......",
        ".....I......",
        "....Uwu.....",
        "....Uwu.....",
        "...UiIiu....",
        "..IUiIiu....",
        "..IUiIiu....",
        ".UIUiIiu....",
        ".UIUiIiu.I..",
        ".UIUiIiu.I..",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".uuuuuuuuuu.",
    ];
    const GLINT_LOW: [&str; 20] = [
        "............",
        "............",
        ".....I......",
        ".....I......",
        "....UIu.....",
        "....UIu.....",
        "...UiIiu....",
        "..IUiIiu....",
        "..IUiIiu....",
        ".UIUiIiu....",
        ".UIUiwiu.I..",
        ".UIUiwiu.I..",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".UIUiIiuUIu.",
        ".uuuuuuuuuu.",
    ];
    vec![outlined_art(&GLINT_HIGH), outlined_art(&GLINT_LOW)]
}

/// A puddle of a bog toad's venom on the ground: murky green with a
/// venom-yellow sheen, and a bubble that rises in one frame and pops in
/// the other.
pub fn poison_puddle() -> Vec<Canvas> {
    (0..2)
        .map(|frame| {
            let mut puddle = Canvas::new(16, 16);
            for y in 0..16_i32 {
                for x in 0..16_i32 {
                    // A little wider than tall, lying on the ground.
                    let d = ((x as f32 + 0.5 - 8.0) / 7.5).hypot((y as f32 + 0.5 - 8.0) / 6.0);
                    let speck = hash(x as u32, y as u32, 47) % 9;
                    let color = match d {
                        d if d > 1.0 => continue,
                        d if d > 0.84 => [GREEN_DEEP[0], GREEN_DEEP[1], GREEN_DEEP[2], 170],
                        d if d > 0.6 => [GREEN[0], GREEN[1], GREEN[2], 190],
                        _ if speck == 0 => [VENOM[0], VENOM[1], VENOM[2], 220],
                        _ => [LIME[0], LIME[1], LIME[2], 170],
                    };
                    puddle.set(x, y, color);
                }
            }
            let (bx, by) = if frame == 0 { (6, 7) } else { (9, 5) };
            puddle.set(bx, by, VENOM);
            if frame == 0 {
                puddle.set(bx + 1, by, VENOM);
                puddle.set(bx, by - 1, WHITE);
            }
            puddle
        })
        .collect()
}

/// The fog a Bog witch veils the valley in (128x128): thick grey-green
/// mist everywhere but a clear round hole in the middle, radius
/// [`FOG_CLEAR`] pixels, whose edge thins out over a few pixels. Drawn
/// centred on the hero and scaled so the hole is as wide as the view the
/// fog leaves.
pub fn fog_veil() -> Vec<Canvas> {
    let mut fog = Canvas::new(128, 128);
    let (clear, thick) = (crate::FOG_CLEAR, crate::FOG_CLEAR * 1.6);
    for y in 0..128_i32 {
        for x in 0..128_i32 {
            let d = (x as f32 + 0.5 - 64.0).hypot(y as f32 + 0.5 - 64.0);
            if d <= clear {
                continue;
            }
            let depth = ((d - clear) / (thick - clear)).clamp(0.0, 1.0);
            let wisp = hash(x as u32 / 3, y as u32 / 2, 91) % 5;
            let base = if wisp == 0 {
                STONE_LIGHT
            } else if wisp < 3 {
                STONE
            } else {
                GREEN_DEEP
            };
            let alpha = 40.0 + 175.0 * depth - if wisp == 0 { 20.0 } else { 0.0 };
            fog.set(x, y, [base[0], base[1], base[2], alpha.max(0.0) as u8]);
        }
    }
    vec![fog]
}

pub fn ember_orb() -> Vec<Canvas> {
    vec![
        art(&[
            "........", "..rOOr..", ".rOyyOr.", ".OyYwyO.", ".OyYYyO.", ".rOyyOr.", "..rOOr..", "........",
        ]),
        art(&[
            "...rr...", "..OOOO..", ".OyyyyO.", "rOyYwyOr", "rOyYYyOr", ".OyyyyO.", "..OOOO..", "...rr...",
        ]),
        art(&[
            "...OO...", "..OyyO..", ".OyYYyO.", "OyYwwYyO", "OyYwYYyO", ".OyYYyO.", "..OyyO..", "...OO...",
        ]),
        art(&[
            "...rr...", "..OOOO..", ".OyyyyO.", "rOyYwyOr", "rOyYYyOr", ".OyyyyO.", "..OOOO..", "...rr...",
        ]),
    ]
}

pub fn heart() -> Vec<Canvas> {
    let heart = art(&[
        "........", ".mm.mm..", "mRRmRRm.", "mRwRRRm.", "mRRRRrm.", ".mRRrm..", "..mrm...", "...m....",
    ]);
    vec![heart.shifted(0, -1), heart]
}

pub fn spark() -> Vec<Canvas> {
    vec![
        art(&[
            "........", "........", "...YY...", "..YwwY..", "..YwwY..", "...YY...", "........", "........",
        ]),
        art(&[
            "...yy...", ".y.YY.y.", "..YwwY..", "yYwwwwYy", "yYwwwwYy", "..YwwY..", ".y.YY.y.", "...yy...",
        ]),
        art(&[
            "y..OO..y", "...yy...", "..y..y..", "Oy....yO", "Oy....yO", "..y..y..", "...yy...", "y..OO..y",
        ]),
        art(&[
            "O......O", "........", "...O....", "........", "....O...", "........", "........", "O......O",
        ]),
    ]
}

/// A smoke cloud made of a few lobes that drift apart and thin out.
pub fn puff() -> Vec<Canvas> {
    const LOBES: [(f32, f32, f32); 5] =
        [(0.0, 0.0, 1.0), (-1.0, -0.4, 0.75), (0.9, -0.6, 0.8), (0.5, 0.8, 0.7), (-0.7, 0.8, 0.65)];
    [(1.2, 2.6, 255), (2.4, 3.0, 255), (3.6, 2.6, 190), (4.6, 1.7, 110)]
        .into_iter()
        .map(|(spread, radius, alpha): (f32, f32, u8)| {
            let mut cloud = Canvas::new(16, 16);
            for (dx, dy, size) in LOBES {
                cloud.disc(8.0 + dx * spread, 8.0 + dy * spread, radius * size, STEEL);
            }
            cloud.bevel(STEEL, WHITE, STONE_LIGHT, 1, 1).with_alpha(alpha)
        })
        .collect()
}

/// A soft translucent ground shadow.
pub fn shadow() -> Vec<Canvas> {
    let mut shadow = Canvas::new(12, 4);
    shadow.ellipse(6.0, 2.0, 6.0, 2.0, [20, 12, 28, 90]);
    vec![shadow]
}

/// A white music note, outlined so it reads on any ground: a single note,
/// then a beamed pair. White, so the game can tint it.
pub fn whistle_note() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "........", "....w...", "....ww..", "....w.w.", "....w...", "..www...", "..ww....", "........",
        ]),
        outlined_art(&[
            "........", "..wwwww.", "..w...w.", "..w...w.", ".ww..ww.", ".ww..ww.", "........", "........",
        ]),
    ]
}

/// A soft white disc that thins out to its rim, drawn behind a dragon and
/// tinted.
pub fn glow() -> Vec<Canvas> {
    let mut glow = Canvas::new(16, 16);
    for (radius, alpha) in [(8.0, 45), (6.0, 80), (4.0, 120)] {
        glow.ellipse(8.0, 8.0, radius, radius, [255, 255, 255, alpha]);
    }
    vec![glow]
}

/// A cream arrowhead pointing right, outlined so it reads on any ground.
pub fn aim_pointer() -> Vec<Canvas> {
    vec![art(&["oo.....", "oYoo...", "oYYYoo.", "oYYYYYo", "oYYYoo.", "oYoo...", "oo....."])]
}

/// Gold corner brackets, open in the middle so the enemy stays visible.
pub fn aim_mark() -> Vec<Canvas> {
    vec![art(&[
        "yyy...yyy",
        "y.......y",
        "y.......y",
        ".........",
        ".........",
        ".........",
        "y.......y",
        "y.......y",
        "yyy...yyy",
    ])]
}
