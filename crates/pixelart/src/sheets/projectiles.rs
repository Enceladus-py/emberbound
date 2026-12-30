//! Projectiles: 8x8, pointing right, two flicker frames each, and the glow
//! drawn round every shot in flight.

use crate::canvas::Canvas;
use crate::palette::{
    BLUE, COAL, CORAL, CREAM, FROST, GOLD, ICE, MAROON, ORANGE, PLUM, RED, SKY, VIOLET, WHITE, art,
    outlined_art,
};

/// A comet: bright head on the right, embers trailing behind.
const BOLT: [[&str; 8]; 2] = [
    ["........", "...r.OO.", ".r.rOyyO", "r.rOyYwY", ".rrOyYwY", "...rOyyO", ".r...OO.", "........"],
    ["........", ".r...OO.", "...rOyyO", ".rrOyYwY", "r.rOyYwY", ".r.rOyyO", "...r.OO.", "........"],
];

pub fn firebolt() -> Vec<Canvas> {
    BOLT.iter().map(|rows| art(rows)).collect()
}

/// The firebolt shape burning in the Ashen Tyrant's dark colours.
pub fn ash_flame() -> Vec<Canvas> {
    BOLT.iter()
        .map(|rows| {
            // Recolour from the outside in so no step repaints an earlier one.
            art(rows)
                .recolored(RED, PLUM)
                .recolored(ORANGE, MAROON)
                .recolored(GOLD, RED)
                .recolored(CREAM, CORAL)
                .recolored(WHITE, GOLD)
        })
        .collect()
}

/// The firebolt shape in ice: Rime's breath.
pub fn ice_shard() -> Vec<Canvas> {
    BOLT.iter()
        .map(|rows| {
            // None of the new colours is one still to be repainted.
            art(rows).recolored(RED, BLUE).recolored(ORANGE, SKY).recolored(GOLD, ICE).recolored(CREAM, FROST)
        })
        .collect()
}

/// The firebolt shape in shadow with an ember heart: Umbra's cursing
/// breath.
pub fn curse_bolt() -> Vec<Canvas> {
    BOLT.iter()
        .map(|rows| {
            // Each colour is painted only after it has been repainted itself.
            art(rows)
                .recolored(RED, COAL)
                .recolored(ORANGE, PLUM)
                .recolored(GOLD, VIOLET)
                .recolored(CREAM, ORANGE)
                .recolored(WHITE, GOLD)
        })
        .collect()
}

/// A beam of light with a white-hot core and motes along its edges,
/// pointing right: Aurelion's breath, stretched to its reach.
pub fn sun_beam() -> Vec<Canvas> {
    vec![
        art(&[
            "................................",
            "..Y.....Y......Y.....Y......Y...",
            "yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy",
            "YwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwY",
            "YwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwY",
            "yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy",
            ".....Y......Y.....Y......Y......",
            "................................",
        ]),
        art(&[
            "................................",
            ".....Y......Y.....Y......Y......",
            "yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy",
            "YwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwY",
            "YwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwY",
            "yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy",
            "..Y.....Y......Y.....Y......Y...",
            "................................",
        ]),
    ]
}

/// A round seed-pod of spores, shedding motes as it tumbles: Mossback's
/// breath.
pub fn spore() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "........", "..v..L..", "..LLLL..", ".LvwLLv.", ".LLLvL..", "..LLLL..", ".L...v..", "........",
        ]),
        outlined_art(&[
            "........", ".L...v..", "..LLLL..", "vLLvwL..", ".LvLLLL.", "..LLLL..", "..v..L..", "........",
        ]),
    ]
}

/// A jagged spark of lightning, flickering: Volta's breath.
pub fn lightning() -> Vec<Canvas> {
    vec![
        art(&[
            "........", "......P.", "....PvP.", ".P.PvwP.", "PvPvwP.P", ".PwvP...", "..PP....", "........",
        ]),
        art(&[
            "........", ".....P..", "...PvP.P", "..PvwPv.", "PPvwvP..", ".vwP.P..", "P.P.....", "........",
        ]),
    ]
}

pub fn venom_spit() -> Vec<Canvas> {
    vec![
        art(&[
            "........", "........", "g..GLL..", "..GLvvL.", ".gGLvwvL", "..GLvvLG", "g...GLG.", "........",
        ]),
        art(&[
            "........", ".g......", "...GLL..", ".gGLvvL.", "..GLvwvL", "g.GLvvLG", "....GLG.", "........",
        ]),
    ]
}

/// A gout of black marsh water flying right: a dark drop with a cold
/// glint and a muddy trail (Sazkara's bosses).
pub fn mire_drop() -> Vec<Canvas> {
    vec![
        art(&[
            "........", "........", "b...nnu.", "..bnnuUu", ".bnnnUwU", "..bnnuUu", "b...nnu.", "........",
        ]),
        art(&[
            "........", ".b......", "...nnnu.", ".bnnnuUu", "..bnnUwU", ".bnnnuUu", "...nnnu.", ".b......",
        ]),
    ]
}

pub fn frost_shard() -> Vec<Canvas> {
    vec![
        art(&[
            "........", "..U.....", ".uUii...", "..UiIIi.", "uUiIwwwI", "..UiIIi.", ".uUii...", "..U.....",
        ]),
        art(&[
            "........", ".u......", "..Uii...", ".uUiIIi.", "..UiwwwI", ".uUiIIi.", "..Uii...", ".u......",
        ]),
    ]
}

pub fn sling_stone() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "........", "........", "...33...", "..3432..", "..3322..", "...21...", "........", "........",
        ]),
        outlined_art(&[
            "........", "........", "...32...", "..3332..", "..2432..", "...21...", "........", "........",
        ]),
    ]
}

/// A wooden shaft with a steel head and white fletching.
pub fn arrow() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "........", "........", "w.....3.", "wBBBBB44", "w.....3.", "........", "........", "........",
        ]),
        outlined_art(&[
            "........", "........", ".w....3.", "SwBBBB44", ".w....3.", "........", "........", "........",
        ]),
    ]
}

/// A short, heavy crossbow bolt with a glowing ember tip (it bursts).
pub fn bolt() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "........", "........", "........", "3bBBB1Oy", "3bBBB1yY", "........", "........", "........",
        ]),
        outlined_art(&[
            "........", "........", "........", "3bBBB1yY", "3bBBB1Oy", "........", "........", "........",
        ]),
    ]
}

/// A four-bladed steel glaive, spinning.
pub fn glaive() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "........", "...4....", "...34...", ".2.BB44.", ".44BB.2.", "...43...", "....4...", "........",
        ]),
        outlined_art(&[
            "........", ".....4..", ".2..43..", "..4BB...", "...BB4..", "..34..2.", "..4.....", "........",
        ]),
    ]
}

/// A small steel throwing knife with a dark grip, glinting as it spins.
pub fn knife() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "........", "........", "........", ".bby444w", "........", "........", "........", "........",
        ]),
        outlined_art(&[
            "........", "........", "........", ".bby44ww", "........", "........", "........", "........",
        ]),
    ]
}

/// The Chain Flail's spiked iron ball, its spikes turning as it whirls.
pub fn flail_ball() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "........", "...4....", "..1221..", ".412234.", "..2332..", "..1221..", "...4....", "........",
        ]),
        outlined_art(&[
            "........", ".4...4..", "..1221..", "..2234..", "..2332..", "..1221..", ".4...4..", "........",
        ]),
    ]
}

/// One iron link of the flail's chain.
pub fn chain_link() -> Vec<Canvas> {
    vec![outlined_art(&[
        "........", "........", "...44...", "..4..3..", "..3..2..", "...22...", "........", "........",
    ])]
}

/// A round orb of fire with a hot white heart, flickering.
pub fn fire_orb() -> Vec<Canvas> {
    vec![
        art(&[
            "........", "..rOOr..", ".rOyyOr.", "rOyYwyO.", ".OyYYyOr", ".rOyyOr.", "..rOOr..", "........",
        ]),
        art(&[
            "........", "..rOOr..", ".rOyyOr.", ".OyYYyOr", "rOyYwyO.", ".rOyyOr.", "..rOOr..", "........",
        ]),
    ]
}

/// The glow round a shot in flight, pointing right (24x12): a soft oval
/// bright at its head (near the right edge, where the shot is) with a short
/// trail tapering away behind it. Drawn in greys, opaque, so that tinted
/// and added onto the scene its brightness alone fades it out to the edge.
pub fn shot_glow() -> Vec<Canvas> {
    let mut glow = Canvas::new(24, 12);
    let (head_x, mid_y) = (17.0_f32, 6.0_f32);
    for y in 0..12 {
        for x in 0..24 {
            let along = x as f32 + 0.5 - head_x;
            // Short ahead of the head, long behind it, and narrowing toward
            // the trail's end.
            let (reach, half_height) =
                if along >= 0.0 { (6.0, 5.5) } else { (17.0, 5.5 * (1.0 + along / 22.0).max(0.3)) };
            let across = (y as f32 + 0.5 - mid_y) / half_height;
            let r = (along / reach).hypot(across);
            let shade = match r {
                r if r < 0.25 => 255,
                r if r < 0.5 => 180,
                r if r < 0.75 => 100,
                r if r < 1.0 => 45,
                _ => continue,
            };
            glow.set(x, y, [shade, shade, shade, 255]);
        }
    }
    vec![glow]
}
