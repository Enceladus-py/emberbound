//! Kumsar's bosses (#193): Akratun, the Scorpion queen; Sinbek, the Tomb
//! guardian, and the beams it sweeps; Sahrak, the Sand serpent, and the
//! sand it spits.

use crate::canvas::Canvas;
use crate::palette::{BARK, CREAM, GOLD, ORANGE, OUTLINE, SAND, SAND_LIGHT, TAN, WHITE, outlined_art};

/// Akratun, the Scorpion queen (32x32), facing right: a great crimson
/// scorpion on four pairs of splayed, jointed legs, her back plated in
/// bands, a gold crown on her head, two heavy pincers held forward and her
/// segmented tail arched high over her back to a swollen sting dripping
/// venom. In her second frame the tail draws back to strike, the claws
/// open and her legs take a step.
pub fn scorpion_queen() -> Vec<Canvas> {
    const POISED: [&str; 32] = [
        "................................",
        "................................",
        "................................",
        "...............mmm..............",
        "........mrrrrrmRRRm.............",
        "......mrrrrkrrmRvRm.............",
        ".....mrrrrrmmmmmRRm.............",
        ".....rrkrm......mww.............",
        "....mrrrm.........w.............",
        "....rrrm........................",
        "....rrr...........v.....mmmmmm..",
        "....rkm................mrRRRRRmm",
        "....rrm................mrRmmmmmR",
        "....rrm.............y.ymrrrrrRm.",
        "....rrm.............yyyymmmmmm..",
        "....rkr...mmmmmmmm..yRyRmmm.....",
        "....rrrmrkrrkrrkrrkrmmmmmm......",
        "....mrmrrkRrkRrkRrkRmrrYmm......",
        ".....mrrrkrrkrrkrrkrrrrmmm......",
        ".....mmrrkrrkrrkrrkrmrrmmm......",
        ".....mmmrkrrkrrkrrkrmmmmmm......",
        "......mmmkmmkmmkmmkmmmmmm.......",
        ".......mmkmmkmmkmmkmm..mmmmmmm..",
        ".......mmmmmmmmmmmm..mmmrRRRRRmm",
        "......mm..mm.......m...mrRmmmmmR",
        "......m..mm........m...mrrrrrRm.",
        "......m..m.........m....mmmmmm..",
        "......m..k.........m.....k......",
        "......k.............k...........",
        "................................",
        "................................",
        "................................",
    ];
    const STRIKING: [&str; 32] = [
        "................................",
        "................................",
        "...............mmm..............",
        "........mrrrrrmRRRm.............",
        "......mrrrrkrrmRvRm.............",
        ".....mrrrrrmmmmmRRm.............",
        ".....rrkrm......mww.............",
        "....mrrrm.........w.............",
        "....mrrm........................",
        "....rrrm..........v.....mmmmm..R",
        "....rrr................mrRRRRmR.",
        "....rkm................mrRm.....",
        "....rrm................mrrrmmR..",
        "....rrm.............y.y.mmmmmRR.",
        "....rrm.............yyyyymm.....",
        "....rkr...mmmmmmmm..yRyRmmm.....",
        "....rrrmrkrrkrrkrrkrmmmmmm......",
        "....mrmrrkRrkRrkRrkRmrrYmm......",
        ".....mrrrkrrkrrkrrkrrrrmmm......",
        ".....mmrrkrrkrrkrrkrmrrmmm......",
        ".....mmmrkrrkrrkrrkrmmmmmm......",
        "......mmmkmmkmmkmmkmmmmmm.......",
        ".......mmkmmkmmkmmkmm..mmm......",
        ".......mmmmmmmmmmmm..mm.mmmmm..R",
        "......mm..mm.......m...mrRRRRmR.",
        ".....mm...m........mm..mrRm.....",
        ".....m....m.........m..mrrrmmR..",
        ".....k....m..........k.mmmmmmRR.",
        "..........k.............k.......",
        "................................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&POISED), outlined_art(&STRIKING)]
}

/// Sinbek, the Tomb guardian (32x32), facing right: a sphinx of dark
/// slate lying on a stone plinth, its forepaws stretched out, bands of gold
/// across its back and glowing cracks in its flank, its stern face framed
/// by a headdress striped gold and navy with a cobra at its brow and a
/// braided beard. Its eyes glow; in its second frame they blaze white, the
/// glow spills down its cheeks and its cracks flare.
pub fn tomb_guardian() -> Vec<Canvas> {
    const WATCHING: [&str; 32] = [
        "................................",
        "................................",
        "........................r.......",
        ".......................rOr......",
        ".....................yyyyyy.....",
        "....................yyyyyyyy....",
        "...................ynnnnnnnny...",
        "...................yyyyyyyyyy...",
        "..................ynn222222nny..",
        "..................yy2333332yy...",
        "..................ynnOkkOk3nny..",
        ".................yyy2333332yyy..",
        ".................ynn2332332nnny.",
        ".................yyy2322232yyyy.",
        ".................ynny22222ynnny.",
        "....1111.........yyyy.2y2.yyyy..",
        "...122221........ynny..y..ynny..",
        "...222222y222y222yyyy.....yyyy..",
        "..1222222y222y222nn1111111nnnn..",
        "..1222222y222y222y21222221......",
        "..1222222y222y2O2y21222221......",
        "..1122221yO22y222y21122211......",
        ".2.111111yOO2y222y1111111111....",
        ".12111111y1O1y111y1222222222....",
        ".11.11111y11Oy111y12222222223...",
        "..................1yy1111yy11...",
        "..2222222222222222222222222222..",
        ".111111111111111111111111111111.",
        ".k1k1k1k1k1k1k1k1k1k1k1k1k1k1k..",
        "................................",
        "................................",
        "................................",
    ];
    const BLAZING: [&str; 32] = [
        "................................",
        "................................",
        "........................r.......",
        ".......................rOr......",
        ".....................yyyyyy.....",
        "....................yyyyyyyy....",
        "...................ynnnnnnnny...",
        "...................yyyyyyyyyy...",
        "..................ynn222222nny..",
        "..................yy2333332yy...",
        "..................ynnwkkwk3nny..",
        ".................yyy2Y33Y32yyy..",
        ".................ynn2y32y32nnny.",
        ".................yyy2322232yyyy.",
        ".................ynny22222ynnny.",
        "....1111.........yyyy.2y2.yyyy..",
        "...122221........ynny..y..ynny..",
        "...222222y222y222yyyy.....yyyy..",
        "..1222222y222y222nn1111111nnnn..",
        "..1222222y222y222y21222221......",
        "..1222222y222y2y2y21222221......",
        "..1122221yy22y222y21122211......",
        ".2.111111yyy2y222y1111111111....",
        ".12111111y1y1y111y1222222222....",
        ".11.11111y11yy111y12222222223...",
        "..................1yy1111yy11...",
        "..2222222222222222222222222222..",
        ".111111111111111111111111111111.",
        ".k1k1k1k1k1k1k1k1k1k1k1k1k1k1k..",
        "................................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&WATCHING), outlined_art(&BLAZING)]
}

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
