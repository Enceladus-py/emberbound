//! Kumsar's bosses (#193): the beams Sinbek, the Tomb guardian, sweeps, and
//! the sand Sahrak, the Sand serpent, spits. The two of them are drawn in
//! `sentinels` and `serpents`, and the Scorpion queen in `brutes`.

use crate::canvas::Canvas;
use crate::palette::{BARK, CREAM, GOLD, ORANGE, OUTLINE, SAND, SAND_LIGHT, TAN, WHITE};

/// One of the Tomb guardian's beams (32x8), lying along +x from its eyes:
/// a white-hot core in a band of gold and orange light. It shimmers: the
/// band's edge flickers between the two frames.
pub fn tomb_beam() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut beam = Canvas::new(32, 8);
            for x in 0..32_i32 {
                let flicker = (x / 3 + frame) % 2 == 0;
                for y in 1..7_i32 {
                    let color = match y {
                        3 | 4 => [WHITE[0], WHITE[1], WHITE[2], 240],
                        2 | 5 => [CREAM[0], CREAM[1], CREAM[2], 220],
                        _ => [GOLD[0], GOLD[1], GOLD[2], if flicker { 190 } else { 130 }],
                    };
                    beam.set(x, y, color);
                }
                if flicker {
                    for y in [0, 7] {
                        beam.set(x, y, [ORANGE[0], ORANGE[1], ORANGE[2], 120]);
                    }
                }
            }
            beam
        })
        .collect()
}

/// A clot of sand Sahrak spits (8x8): a lump of pale and dark grains.
pub fn sand_spit() -> Vec<Canvas> {
    let mut clot = Canvas::new(8, 8);
    clot.disc(4.0, 4.0, 2.6, TAN);
    clot.disc(3.5, 3.5, 1.6, SAND);
    clot.set(3, 3, SAND_LIGHT);
    clot.set(5, 5, BARK);
    clot.set(1, 4, SAND);
    clot.set(6, 2, SAND_LIGHT);
    vec![clot.outlined(OUTLINE)]
}
