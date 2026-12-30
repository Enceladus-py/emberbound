//! Sword slash, pickups and short-lived effects.

use super::hash;
use crate::canvas::Canvas;
use crate::palette::{
    CORAL, CREAM, FROST, GOLD, GRASS, GREEN, GREEN_DEEP, ICE, LIME, ORANGE, RED, SAND_LIGHT, SKY, STEEL,
    STONE, STONE_LIGHT, VENOM, WHITE, art, outlined_art,
};

/// A crescent bulging to the right, painted from its outer edge inward in
/// `colors`. `sweep` is how far the blade has travelled (the arc grows from
/// the top), `thickness` thins it as it fades; the newest stretch of the
/// blade, its leading edge, burns white.
fn crescent_in(sweep: f32, thickness: f32, alpha: u8, seed: u32, colors: [crate::Rgba; 4]) -> Canvas {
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
            let leading = sweep < 1.0 && sweep - along < 0.12;
            let color = if depth < 0.34 || leading {
                colors[0]
            } else if depth < 0.62 {
                colors[1]
            } else if depth < 0.85 {
                colors[2]
            } else {
                colors[3]
            };
            // Later frames break up into embers. What is left stays over
            // half opaque, so the 3D view (which drops fainter pixels) keeps
            // every ember to the last frame.
            if alpha < 255 && hash(x as u32, y as u32, seed) % 255 > alpha as u32 {
                continue;
            }
            frame.set(x, y, [color[0], color[1], color[2], alpha.max(160)]);
        }
    }
    frame
}

/// A blade's crescent in the sword's own fire.
fn crescent(sweep: f32, thickness: f32, alpha: u8, seed: u32) -> Canvas {
    crescent_in(sweep, thickness, alpha, seed, [WHITE, CREAM, GOLD, ORANGE])
}

/// A blade's sweep in six frames: it swings out from the top in three,
/// then thins and breaks into embers in three.
pub fn slash_arc() -> Vec<Canvas> {
    vec![
        crescent(0.35, 4.0, 255, 1),
        crescent(0.7, 5.0, 255, 2),
        crescent(1.0, 5.5, 255, 3),
        crescent(1.0, 4.4, 230, 4),
        crescent(1.0, 3.2, 170, 5),
        crescent(1.0, 2.0, 100, 6),
    ]
}

/// A combo finisher's crescent: wider, white-hot through most of its depth,
/// sweeping in six frames like a blade's and leaving sparks behind.
pub fn combo_arc() -> Vec<Canvas> {
    let hot = [WHITE, WHITE, CREAM, GOLD];
    let mut frames = vec![
        crescent_in(0.4, 6.0, 255, 41, hot),
        crescent_in(0.8, 7.5, 255, 42, hot),
        crescent_in(1.0, 8.0, 255, 43, hot),
        crescent_in(1.0, 6.5, 235, 44, hot),
        crescent_in(1.0, 4.5, 180, 45, hot),
        crescent_in(1.0, 2.5, 110, 46, hot),
    ];
    // Sparks thrown off past the blade's edge as it fades.
    for (i, frame) in frames.iter_mut().enumerate().skip(3) {
        for k in 0..7u32 {
            let along = (hash(k, i as u32, 47) % 100) as f32 / 100.0;
            let angle = (along - 0.5) * std::f32::consts::PI;
            let out = 11.5 + (i - 2) as f32 * 1.5 + (hash(k, i as u32, 48) % 3) as f32 * 0.5;
            let (x, y) = (5.5 + angle.cos() * out, 12.0 + angle.sin() * out);
            frame.set(x as i32, y as i32, if k % 2 == 0 { WHITE } else { GOLD });
        }
    }
    frames
}

/// A combo finisher's flash (24x24): a white star, its four long rays and
/// four short ones shooting out from a hot heart, then breaking into
/// sparks.
pub fn combo_burst() -> Vec<Canvas> {
    let star = |length: f32, width: f32, heart: f32, alpha: u8, seed: u32| {
        let mut frame = Canvas::new(24, 24);
        for y in 0..24 {
            for x in 0..24 {
                let (dx, dy) = (x as f32 + 0.5 - 12.0, y as f32 + 0.5 - 12.0);
                let dist = dx.hypot(dy);
                let angle = dy.atan2(dx).rem_euclid(std::f32::consts::FRAC_PI_4 * 2.0);
                // Off the nearest straight ray (long) and the nearest
                // diagonal one (short): the nearer of the two shapes it.
                let off = angle.min(std::f32::consts::FRAC_PI_2 - angle);
                let diagonal_off = (angle - std::f32::consts::FRAC_PI_4).abs();
                let (ray_off, reach) =
                    if off <= diagonal_off { (off, length) } else { (diagonal_off, length * 0.6) };
                let across = dist * ray_off.sin();
                let in_ray = dist < reach && across < width * (1.0 - dist / reach.max(0.01)) + 0.5;
                let in_heart = dist < heart;
                if !in_ray && !in_heart {
                    continue;
                }
                let share = dist / reach.max(0.01);
                let color = if in_heart || share < 0.35 {
                    WHITE
                } else if share < 0.7 {
                    CREAM
                } else {
                    GOLD
                };
                if alpha < 255 && hash(x as u32, y as u32, seed) % 255 > alpha as u32 {
                    continue;
                }
                frame.set(x, y, [color[0], color[1], color[2], alpha.max(160)]);
            }
        }
        frame
    };
    vec![
        star(5.0, 2.0, 3.0, 255, 51),
        star(9.0, 2.0, 3.5, 255, 52),
        star(11.5, 1.5, 2.5, 220, 53),
        star(11.5, 1.0, 1.5, 150, 54),
        star(11.5, 0.8, 0.0, 90, 55),
    ]
}

/// A spear's jab pointing right: a streak of light that shoots out to its
/// full length (24x8) in three frames, then thins and breaks up into
/// embers in three.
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
                frame.set(x, y, [color[0], color[1], color[2], alpha.max(160)]);
            }
        }
        frame
    };
    vec![
        streak(0.35, 3.5, 255, 11),
        streak(0.7, 4.5, 255, 12),
        streak(1.0, 5.0, 255, 13),
        streak(1.0, 4.0, 220, 14),
        streak(1.0, 3.0, 160, 15),
        streak(1.0, 2.0, 100, 16),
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
    strike_mark([RED, ORANGE], ORANGE)
}

/// Where the hero's own meteor or star lands: the same ring in cold light.
pub fn own_mark() -> Vec<Canvas> {
    strike_mark([SKY, ICE], FROST)
}

/// A dashed ring in two pulses, `rings`, round a dot of `heart`.
fn strike_mark(rings: [crate::Rgba; 2], heart: crate::Rgba) -> Vec<Canvas> {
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
        frame.set(7, 7, [heart[0], heart[1], heart[2], 255]);
        frame.set(8, 8, [heart[0], heart[1], heart[2], 255]);
        frame
    };
    vec![mark(7.0, rings[0]), mark(5.5, rings[1])]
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
            // Slow swells of grey, no hard-edged wisp: the veil is drawn
            // several times its size, where each would show as a tile.
            let swell = swell(x as f32 / 14.0, y as f32 / 9.0);
            let shade = |channel: usize| {
                let (dark, light) = (f32::from(STONE[channel]), f32::from(STONE_LIGHT[channel]));
                (dark + (light - dark) * swell * 0.6) as u8
            };
            let alpha = (30.0 + 175.0 * depth) * (0.85 + 0.15 * swell);
            fog.set(x, y, [shade(0), shade(1), shade(2), alpha as u8]);
        }
    }
    vec![fog]
}

/// Smooth noise from 0 to 1, one hill or hollow a unit.
fn swell(x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (across, down) = (ease(x - left), ease(y - top));
    let corner = |dx: u32, dy: u32| (hash(left as u32 + dx, top as u32 + dy, 91) % 101) as f32 / 100.0;
    let row = |dy: u32| corner(0, dy) + (corner(1, dy) - corner(0, dy)) * across;
    row(0) + (row(1) - row(0)) * down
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

/// 12x12 hoofprint (#633), open at the heel, for a herd that runs right.
pub fn hoofprint() -> Vec<Canvas> {
    vec![art(&[
        "............",
        "..OOOOOO....",
        ".OyyyyyyOO..",
        ".OOOOOyyyyO.",
        "......OOyyO.",
        ".......OyyO.",
        ".......OyyO.",
        "......OOyyO.",
        ".OOOOOyyyyO.",
        ".OyyyyyyOO..",
        "..OOOOOO....",
        "............",
    ])]
}
