//! Kumsar's bosses (#193): the beams Sinbek, the Tomb guardian, sweeps;
//! Sahrak, the Sand serpent, and the sand it spits. The Tomb guardian is
//! drawn in `sentinels` and the Scorpion queen in `brutes`.

use crate::canvas::Canvas;
use crate::palette::{BARK, CREAM, GOLD, ORANGE, OUTLINE, SAND, SAND_LIGHT, TAN, WHITE, outlined_art};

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

/// Sahrak, the Sand serpent (32x32): a great cobra reared out of a mound
/// of sand, facing the hero, its body banded gold and black, a dark hood
/// spread wide behind its head over a pale barred throat, and red eyes.
/// In its second frame its hood flares wider and it hisses, jaws open on
/// its fangs and forked tongue.
pub fn sand_serpent() -> Vec<Canvas> {
    const SWAYING: [&str; 32] = [
        "................................",
        "..............bbbb..............",
        ".............byyyyb.............",
        "............byryyryb............",
        "............bykyykyb............",
        "...........bbyyyyyybb...........",
        "..........bBBbykkybBBb..........",
        ".........bBtBBbbbbBBtBb.........",
        ".........bBBBBYYYYBBBBb.........",
        "........bBtBBBkkkkBBBtBb........",
        "........bBBBBBYYYYBBBBBb........",
        ".........bBtBBYYYYBBtBb.........",
        ".........bBBBBkkkkBBBBb.........",
        "..........bBBBYYYYBBBb..........",
        "...........bbbYYYYbbb...........",
        "..............byybkbb...........",
        "...............bbyyybb..........",
        "................bbyyyb..........",
        ".............bbbbbykkk..........",
        "..........bbbbyyyyyybb..........",
        "........bbbyyyyyykkkb...........",
        ".......bbyykkkyybbbb............",
        ".......byyyybbbbb...............",
        ".......bkkkbb...................",
        ".......byyyb....................",
        "......BbbyybsssssssstttttB......",
        "...BttssbyybssssssssssssttttB...",
        "..BBttttbbbbssssssssttttttttBB..",
        "...BbBBttbttttttttttttbttBBbB...",
        "......BBBBBBBBBBBBBBBBBBBB......",
        "................................",
        "................................",
    ];
    const HISSING: [&str; 32] = [
        "................................",
        "..............bbbb..............",
        ".............byyyyb.............",
        "............byryyryb............",
        "............bykyykyb............",
        "...........bbwkkkkwbb...........",
        "..........bBbkrrrrkbBb..........",
        "........bbbBtbwkkwbBBtBbbb......",
        "........bbbBBBBrrYYBBBBbbb......",
        "........bBtBBBrkkrBBBtBb........",
        "........bBBBBBYYYYBBBBBb........",
        "........bbbBtBBYYYYBBtBbbb......",
        "........bbbBBBBkkkkBBBBbbb......",
        "..........bBBBYYYYBBBb..........",
        "...........bbbYYYYbbb...........",
        "..............byybkbb...........",
        "...............bbyyybb..........",
        "................bbyyyb..........",
        ".............bbbbbykkk..........",
        "..........bbbbyyyyyybb..........",
        "........bbbyyyyyykkkb...........",
        ".......bbyykkkyybbbb............",
        ".......byyyybbbbb...............",
        ".......bkkkbb...................",
        ".......byyyb....................",
        "......BbbyybsssssssstttttB......",
        "...BttssbyybssssssssssssttttB...",
        "..BBttttbbbbssssssssttttttttBB..",
        "...BbBBttbttttttttttttbttBBbB...",
        "......BBBBBBBBBBBBBBBBBBBB......",
        "................................",
        "................................",
    ];
    vec![outlined_art(&SWAYING), outlined_art(&HISSING)]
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
