//! The dragon friends at three ages: Cinder, the ember dragon, embers
//! glowing in the seams of her hide and a wisp of smoke from her nose; Rime, her
//! frost sister, a shape of her own: a long ice serpent with frill fins for
//! wings and a crest of icicles; and Volta, the storm
//! dragon in violet with a glowing crest between her horns; and Mossback,
//! the forest dragon, a shape of his own: wingless and four-legged under a
//! domed shell of mossy bark, with antler-like horns;
//! and Umbra, the shadow dragon, a shape of her own: thin, long-necked and
//! wading, with ragged wings of shadow, pale horns and ember eyes; and
//! Aurelion, the sun dragon of Kumsar, a shape of her own: a long neck, a
//! crown of sun rays behind her head, white feathered wings and a long
//! tail ending in a flame.

use crate::canvas::{Canvas, Rgba};
use crate::palette::{
    CORAL, CREAM, GOLD, MAROON, NAVY, ORANGE, PLUM, RED, SKY, STEEL, VENOM, VIOLET, outlined_art,
};

fn cinder<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    frames.iter().map(|rows| outlined_art(rows)).collect()
}

/// Cinder's shape with `feature` drawn on the art, in the colours of
/// `palette` (pairs of Cinder's colour and its replacement; no colour
/// painted may be one still to be repainted).
fn sibling<const N: usize>(
    frames: &[[&str; N]],
    feature: fn(&mut [Vec<char>]),
    palette: &[(Rgba, Rgba)],
) -> Vec<Canvas> {
    frames
        .iter()
        .map(|rows| {
            let mut rows: Vec<Vec<char>> = rows.iter().map(|row| row.chars().collect()).collect();
            feature(&mut rows);
            let rows: Vec<String> = rows.into_iter().map(String::from_iter).collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            palette.iter().fold(outlined_art(&rows), |canvas, &(from, to)| canvas.recolored(from, to))
        })
        .collect()
}

/// The horns: the gold of the topmost row that has any.
fn horn_row(rows: &[Vec<char>]) -> Option<usize> {
    rows.iter().position(|row| row.contains(&'y'))
}

/// Volta: the gap between the horns filled into one crest.
fn crest(rows: &mut [Vec<char>]) {
    let Some(top) = horn_row(rows) else { return };
    let row = &mut rows[top];
    let (Some(first), Some(last)) = (row.iter().position(|&c| c == 'y'), row.iter().rposition(|&c| c == 'y'))
    else {
        return;
    };
    for cell in &mut row[first..=last] {
        *cell = 'y';
    }
}

/// Aurelion, the sun dragon of Kumsar, is drawn in her own shape rather
/// than as Cinder recoloured: a crown of sun rays behind her head, a long
/// neck, white feathered wings (raised, then swept down) and a long tail
/// with a flame at its tip.
fn aurelion<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    cinder(frames)
}

const VOLTA: [(Rgba, Rgba); 6] =
    [(MAROON, NAVY), (ORANGE, SKY), (RED, PLUM), (CORAL, VIOLET), (CREAM, STEEL), (GOLD, VENOM)];

fn volta<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    sibling(frames, crest, &VOLTA)
}

const HATCHLING: [[&str; 12]; 2] = [
    [
        "............",
        "............",
        "..y.y.......",
        "...yRyRR....",
        ".O..RRRRR...",
        ".OO.RwoRRRR.",
        ".mOrRRRRRoR.",
        "..mrRRyRRR..",
        ".r.rRRYYY...",
        ".rrrRRYYY...",
        "..rrR.rR....",
        "............",
    ],
    [
        "............",
        "............",
        "..y.y.......",
        "...yRyRR....",
        "....RRRRR...",
        "....RwoRRRR.",
        "..mrRRRRRoR.",
        ".OOmRRyRRR..",
        ".OOrRRYYY...",
        ".rrrRRYYY...",
        "..rrR.rR....",
        "............",
    ],
];

pub fn hatchling() -> Vec<Canvas> {
    cinder(&HATCHLING)
}

pub fn rime_hatchling() -> Vec<Canvas> {
    cinder(&RIME_HATCHLING)
}

pub fn volta_hatchling() -> Vec<Canvas> {
    volta(&HATCHLING)
}

pub fn mossback_hatchling() -> Vec<Canvas> {
    cinder(&MOSSBACK_HATCHLING)
}

pub fn umbra_hatchling() -> Vec<Canvas> {
    cinder(&UMBRA_HATCHLING)
}

pub fn aurelion_hatchling() -> Vec<Canvas> {
    aurelion(&AURELION_HATCHLING)
}

const FLEDGLING: [[&str; 16]; 2] = [
    [
        "................",
        ".OO.............",
        ".OmO...y.y......",
        ".OOmO...yRyRR...",
        "..OOmO..RRRRRR..",
        "..OOOmO.RRwoRRR.",
        "...OOOmRRRRRRoR.",
        "....mmrRRRRRRR..",
        "....rRRRRRYYY...",
        ".y.rRRyRRYYY....",
        ".rr.rRRyRYYY....",
        "..rrrRRRRRY.....",
        "...rrR..rR......",
        "....yy..yy......",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".......y.y......",
        "........yRyRR..3",
        "........RRRRRR..",
        "........RRwoRRR.",
        ".......RRRRRRoR.",
        "..mmmmrRRRRRRR..",
        ".OOOOmRRRRYYY...",
        ".OOOmORyRYYY....",
        ".rOmOrRyRYYY....",
        "..rrrRRRRRY.....",
        "...rrR..rR......",
        "....yy..yy......",
        "................",
        "................",
    ],
];

pub fn fledgling() -> Vec<Canvas> {
    cinder(&FLEDGLING)
}

pub fn rime_fledgling() -> Vec<Canvas> {
    cinder(&RIME_FLEDGLING)
}

pub fn volta_fledgling() -> Vec<Canvas> {
    volta(&FLEDGLING)
}

pub fn mossback_fledgling() -> Vec<Canvas> {
    cinder(&MOSSBACK_FLEDGLING)
}

pub fn umbra_fledgling() -> Vec<Canvas> {
    cinder(&UMBRA_FLEDGLING)
}

pub fn aurelion_fledgling() -> Vec<Canvas> {
    aurelion(&AURELION_FLEDGLING)
}

const DRAKE: [[&str; 20]; 2] = [
    [
        "....................",
        ".OO.......y..y......",
        ".OmOO......y..y.....",
        ".OOmOOO....RyRRyR...",
        "..OOmOOO...RRRRRRR..",
        "..OOOmOOO.yRRyoRRRR.",
        "...OOOmOO.RRRRRRRoR.",
        "....OOOmOyRRRRwRwR..",
        ".....mmmrRRRRYYYY...",
        ".....yrRRRRRRYY.....",
        "....rRRRRyRRRYY.....",
        "...rRRRRRRyRYYY.....",
        ".y.rRRRRRyRRYYY.....",
        ".rr.rRRRRRRRRYY.....",
        "..rrrRRRrrRRRY......",
        "...rrrRR..rRR.......",
        ".....rRR..rRR.......",
        ".....yyy..yyy.......",
        "....................",
        "....................",
    ],
    [
        "....................",
        "..........y..y......",
        "...........y..y...3.",
        "...........RyRRyR..3",
        "...........RRRRRRR..",
        "..........yRRyoRRRR.",
        "..........RRRRRRRoR.",
        ".........yRRRRwRwR..",
        "......mmmRRRRYYYY...",
        "...mmmOOrRRRRYY.....",
        ".mmOOOOmRyRRRYY.....",
        ".OOOOOmORRyRYYY.....",
        ".OOOOmOORyRRYYY.....",
        ".rOOmOOrRRRRRYY.....",
        "..rrrRRRrrRRRY......",
        "...rrrRR..rRR.......",
        ".....rRR..rRR.......",
        ".....yyy..yyy.......",
        "....................",
        "....................",
    ],
];

pub fn drake() -> Vec<Canvas> {
    cinder(&DRAKE)
}

pub fn rime_drake() -> Vec<Canvas> {
    cinder(&RIME_DRAKE)
}

pub fn volta_drake() -> Vec<Canvas> {
    volta(&DRAKE)
}

pub fn mossback_drake() -> Vec<Canvas> {
    cinder(&MOSSBACK_DRAKE)
}

pub fn umbra_drake() -> Vec<Canvas> {
    cinder(&UMBRA_DRAKE)
}

pub fn aurelion_drake() -> Vec<Canvas> {
    aurelion(&AURELION_DRAKE)
}

const AURELION_HATCHLING: [[&str; 12]; 2] = [
    [
        "............",
        "......y.y...",
        ".4.4...OyO..",
        ".4w4w.yOyyy.",
        "..4wwY.Oykyy",
        "...4wYyOyyyO",
        "....4YyyYYO.",
        ".Y...OyyYY..",
        "yyO.OOyyYY..",
        "..OOOOOOOO..",
        ".....Oy.Oy..",
        "............",
    ],
    [
        "............",
        "......y.y...",
        ".......OyO..",
        "......yOyyy.",
        ".......Oykyy",
        "......yOyyyO",
        "..444YyyYYO.",
        ".4wwwYOyYY..",
        "yyO4w4OyYY..",
        "..OOOOOOOO..",
        ".....Oy.Oy..",
        "............",
    ],
];

const AURELION_FLEDGLING: [[&str; 16]; 2] = [
    [
        "..........y.....",
        "..4.4...y.O.y...",
        ".4w4w4...OOOy...",
        ".4ww4ww.yOyyyy..",
        "..4www4w..Oyykyy",
        "..4wwwYw..OyyyyO",
        "...4wwwYY.yYyOO.",
        "....4wwYYyyYy...",
        ".....4wYyyyYY...",
        "......4yyyyYY...",
        ".Y....OOyyyYY...",
        "yyO..OOOOyyY....",
        "..OOOOOOOOOO....",
        ".......Oy.Oy....",
        ".......OO.OO....",
        "................",
    ],
    [
        "..........y.....",
        "........y.O.y...",
        ".........OOOy...",
        "........yOyyyy..",
        "..........Oyykyy",
        "..........OyyyyO",
        "..........yYyOO.",
        ".........yyYy...",
        "....4444yyYY....",
        "..44wwwwYyyYY...",
        ".4wwwwYYOyyYY...",
        "yyO4w4wOOOyY....",
        "..OOOOOOOOOO....",
        ".......Oy.Oy....",
        ".......OO.OO....",
        "................",
    ],
];

const AURELION_DRAKE: [[&str; 20]; 2] = [
    [
        "..............y.....",
        "..4.4....y....O..y..",
        ".4w4w.4...yO..O.O...",
        ".4ww4w4w...OOyyyO...",
        "..4ww4ww.yOOyyyyyy..",
        "..4www4ww...Oyywkyy.",
        "...4wwwYw..yOyyyyyyO",
        "...4wwwwYY..OyyOOO..",
        "....4wwwYY..yYyy....",
        ".....4wwYYy.yYy.....",
        "......4wYyyyyYY.....",
        ".......4yyyyyYY.....",
        "........OyyyyYY.....",
        ".Y.....OOyyyyYY.....",
        "yyO...OOOOyyYY......",
        "..O..OOOOOOOOO......",
        "...OOO...Oy..Oy.....",
        ".........OO..OO.....",
        "....................",
        "....................",
    ],
    [
        "..............y.....",
        ".........y....O..y..",
        "..........yO..O.O...",
        "...........OOyyyO...",
        ".........yOOyyyyyy..",
        "............Oyywkyy.",
        "...........yOyyyyyyO",
        "............OyyOOO..",
        "............yYyy....",
        "...........yyYy.....",
        ".....4444yyyyYY.....",
        "...44wwwwYyyYY......",
        "..4wwwwwYYyyYY......",
        ".4wwwYYYYOyyYY......",
        "yyO4wY4wOOyyYY......",
        "..O.4w.4OOOOOO......",
        "...OOO...Oy..Oy.....",
        ".........OO..OO.....",
        "....................",
        "....................",
    ],
];

/// Mossback, a shape of his own (#269): no wings, a heavy four-legged
/// forest dragon under a domed shell of bark grown over with moss, with
/// antler-like horns. Drawn in the ground's greens, which his jade accent
/// repaints (see `accent` in `sheets`), and plodding: the second frame is
/// a step.
const MOSSBACK_HATCHLING: [[&str; 12]; 2] = [
    [
        "............",
        "............",
        "........b.b.",
        "...LL...btb.",
        "..BlLB.GGGG.",
        ".BBtBBBGoGGt",
        ".BtBBtBGGGt.",
        "GbBBBBbGGs..",
        ".GGGGGGGs...",
        "..gsssssG...",
        "..gG.gG.gG..",
        "..tt.tt.tt..",
    ],
    [
        "............",
        "............",
        "........b.b.",
        "...LL...btb.",
        "..BlLB.GGGG.",
        ".BBtBBBGoGGt",
        ".BtBBtBGGGt.",
        "GbBBBBbGGs..",
        ".GGGGGGGs...",
        "..gsssssG...",
        ".gG..gG..gG.",
        ".tt..tt..tt.",
    ],
];

const MOSSBACK_FLEDGLING: [[&str; 16]; 2] = [
    [
        "................",
        "..........b..b..",
        "..........bbbb..",
        "...........bt...",
        "....LL....GGGG..",
        "..LLlLL..GGGGGG.",
        "..BlBBlB.GGoGGGt",
        ".BBtBBtBBGGGGGt.",
        ".BtBBBBtBGGGG...",
        ".bBBBtBBbGGGs...",
        "GGbbbbbbGGGs....",
        ".GgGGGGGGGGs....",
        "..ggssssssG.....",
        "..gG.gG..gG.gG..",
        "..tt.tt..tt.tt..",
        "................",
    ],
    [
        "................",
        "..........b..b..",
        "..........bbbb..",
        "...........bt...",
        "....LL....GGGG..",
        "..LLlLL..GGGGGG.",
        "..BlBBlB.GGoGGGt",
        ".BBtBBtBBGGGGGt.",
        ".BtBBBBtBGGGG...",
        ".bBBBtBBbGGGs...",
        "GGbbbbbbGGGs....",
        ".GgGGGGGGGGs....",
        "..ggssssssG.....",
        ".gG...gG.gG...gG",
        ".tt...tt.tt...tt",
        "................",
    ],
];

const MOSSBACK_DRAKE: [[&str; 20]; 2] = [
    [
        "....................",
        "............b...b...",
        "............bb.bb...",
        ".............btb....",
        "......LL....GGGGG...",
        "....LLlLLl.GGGGGGG..",
        "...BLlBBlBBGGGoGGGG.",
        "..BBBBtBBBBBGGGGGtt.",
        ".BBtBBBBBtBBbGGGtt..",
        ".BBBBBtBBBBBbGGG....",
        ".bBBBBBBBBBbGGGG....",
        "..bbbbbbbbbbGGGGs...",
        "GGgGGGGGGGGGGGGs....",
        ".GggGGGGGGGGGGss....",
        "..ggGsssssssGGs.....",
        "...gGG.gGG..GG.GG...",
        "...gGG.gGG..GG.GG...",
        "...tt..tt...tt.tt...",
        "....................",
        "....................",
    ],
    [
        "....................",
        "............b...b...",
        "............bb.bb...",
        ".............btb....",
        "......LL....GGGGG...",
        "....LLlLLl.GGGGGGG..",
        "...BLlBBlBBGGGoGGGG.",
        "..BBBBtBBBBBGGGGGtt.",
        ".BBtBBBBBtBBbGGGtt..",
        ".BBBBBtBBBBBbGGG....",
        ".bBBBBBBBBBbGGGG....",
        "..bbbbbbbbbbGGGGs...",
        "GGgGGGGGGGGGGGGs....",
        ".GggGGGGGGGGGGss....",
        "..ggGsssssssGGs.....",
        "...gGG.gGG..GG.GG...",
        "..gGG...gGG.GG...GG.",
        "..tt.....tt.tt...tt.",
        "....................",
        "....................",
    ],
];

/// Rime, a shape of her own (#267): a long, low ice serpent with frill
/// fins in place of wings and a crest of icicles, swimming through the air
/// (the second frame bobs).
const RIME_HATCHLING: [[&str; 12]; 2] = [
    [
        "............",
        ".........w..",
        ".......wIw..",
        "......UUUU..",
        ".....UUUoUU.",
        "....uUUUUUII",
        "..i.uUUIw...",
        ".iIuUUI.....",
        ".uUUUUI..i..",
        "uUIIUUUuuUi.",
        ".u..uUUUUI..",
        ".....uuuu...",
    ],
    [
        ".........w..",
        ".......wIw..",
        "......UUUU..",
        ".....UUUoUU.",
        "....uUUUUUII",
        "..i.uUUIw...",
        ".iIuUUI.....",
        ".uUUUUI..i..",
        "uUIIUUUuuUi.",
        ".u..uUUUUI..",
        ".....uuuu...",
        "............",
    ],
];

const RIME_FLEDGLING: [[&str; 16]; 2] = [
    [
        "................",
        ".............w..",
        "...........wIw..",
        ".........ii.Iw..",
        "........iIUUUU..",
        ".........UUUoUU.",
        "........uUUUUUII",
        "...ii...uUUIwIw.",
        "..iIi..uUUI.....",
        "..UUUuuUUI......",
        ".uUUUUUUI.......",
        "uUIIIIUUI...ii..",
        "uU....uUUI.iIi..",
        ".u.....uUUuuUUi.",
        "........uUUUUI..",
        ".........uuuu...",
    ],
    [
        ".............w..",
        "...........wIw..",
        ".........ii.Iw..",
        "........iIUUUU..",
        ".........UUUoUU.",
        "........uUUUUUII",
        "...ii...uUUIwIw.",
        "..iIi..uUUI.....",
        "..UUUuuUUI......",
        ".uUUUUUUI.......",
        "uUIIIIUUI...ii..",
        "uU....uUUI.iIi..",
        ".u.....uUUuuUUi.",
        "........uUUUUI..",
        ".........uuuu...",
        "................",
    ],
];

const RIME_DRAKE: [[&str; 20]; 2] = [
    [
        "....................",
        "................w...",
        "..............wIw...",
        "...........ii..Iw...",
        "..........iIiUUUU...",
        "...........UUUUoUU..",
        "..........uUUUUUUII.",
        "....ii....uUUIIwIw..",
        "...iIi...uUUUI......",
        "..iIIi..uUUUI.......",
        "..UUUUuuUUUI........",
        ".uUUUUUUUUI.........",
        "uUUIIIIUUI.....ii...",
        "uUI....uUUI...iIi...",
        ".uI.....uUUuuuUUi...",
        ".........uUUUUUIi...",
        "..........uuuuI.....",
        "....................",
        "....................",
        "....................",
    ],
    [
        "....................",
        "....................",
        "................w...",
        "..............wIw...",
        "...........ii..Iw...",
        "..........iIiUUUU...",
        "...........UUUUoUU..",
        "..........uUUUUUUII.",
        "....ii....uUUIIwIw..",
        "...iIi...uUUUI......",
        "..iUUUuuuUUUI.......",
        ".uUUUUUUUUUI........",
        "uUUIIIIUUUI.....i...",
        "uUI.....uUUI...iI...",
        ".u.......uUUuuuUUi..",
        "..........uUUUUUIi..",
        "...........uuuuI....",
        "....................",
        "....................",
        "....................",
    ],
];

/// Umbra, a shape of her own (#270): thin, long-necked and wading on
/// long legs, with ragged wings of shadow and ember eyes; the second frame
/// lifts the wings and takes a step.
const UMBRA_HATCHLING: [[&str; 12]; 2] = [
    [
        "............",
        "........3.3.",
        ".......3kO..",
        ".......kkk11",
        ".......k1...",
        ".pp...kk1...",
        "pPpp.kkk1...",
        ".pPpkkkk1...",
        "..p.kkkk1...",
        ".....k11k...",
        ".....k..k...",
        ".....1..1...",
    ],
    [
        "............",
        "........3.3.",
        ".......3kO..",
        ".......kkk11",
        ".pp....k1...",
        "pPpp..kk1...",
        ".pPp.kkk1...",
        "..p.kkkk1...",
        "....kkkk1...",
        ".....k11k...",
        ".....k..k...",
        ".....1..1...",
    ],
];

const UMBRA_FLEDGLING: [[&str; 16]; 2] = [
    [
        "................",
        "...........3.3..",
        "..........3kkO..",
        "..........kkkk11",
        "..........k1....",
        "..pp......k1....",
        ".pPpp....kk1....",
        "pPpPpp..kkk1....",
        ".ppPpPpkkkk1....",
        "..p.pPkkkkk1....",
        ".....kkkkkk1....",
        "......k111k.....",
        "......k...k.....",
        "......k...k.....",
        "......1...1.....",
        "................",
    ],
    [
        "................",
        "...........3.3..",
        "..........3kkO..",
        "..........kkkk11",
        "..pp......k1....",
        ".pPpp.....k1....",
        "pPpPpp...kk1....",
        ".ppPpPp.kkk1....",
        "..p.pP.kkkk1....",
        "......kkkkk1....",
        ".....kkkkkk1....",
        "......k111k.....",
        "......k...k.....",
        "......k...k.....",
        "......1...1.....",
        "................",
    ],
];

const UMBRA_DRAKE: [[&str; 20]; 2] = [
    [
        "....................",
        "..............3.3...",
        ".............3kk3...",
        "............kkkkO...",
        "...........kkkkkk11.",
        "...........k1..1....",
        "..pp.......k1.......",
        ".pPpp......k1.......",
        "pPpPpp....kk1.......",
        ".ppPpPp..kkk1.......",
        "..p.pPpkkkkk11......",
        "...p.ppkkkkkk1......",
        ".....kkkkkkkk1......",
        "......k11111k.......",
        ".......k...k........",
        ".......k...k........",
        ".......k...k........",
        "......11..11........",
        "....................",
        "....................",
    ],
    [
        "....................",
        "..............3.3...",
        ".............3kk3...",
        "............kkkkO...",
        "..pp.......kkkkkk11.",
        ".pPpp......k1..1....",
        "pPpPpp.....k1.......",
        ".ppPpPp....k1.......",
        "..p.pPp...kk1.......",
        "...p.pp..kkk1.......",
        ".......kkkkk11......",
        ".......kkkkkk1......",
        ".....kkkkkkkk1......",
        "......k11111k.......",
        ".......k....k.......",
        "......k.....k.......",
        "......k......k......",
        ".....11......11.....",
        "....................",
        "....................",
    ],
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Aurelion is drawn in a shape of her own, not Cinder's in gold: at
    /// every age and in every frame, a fifth or more of the pixels either of
    /// them covers is covered by only one.
    /// Mossback is drawn in a shape of his own too (#269), as
    /// [`aurelion_has_a_shape_of_her_own`] measures it.
    #[test]
    fn rime_has_a_shape_of_her_own() {
        for (hers, cinders) in
            [(rime_hatchling(), hatchling()), (rime_fledgling(), fledgling()), (rime_drake(), drake())]
        {
            assert_differ(&hers, &cinders);
        }
    }

    #[test]
    fn umbra_has_a_shape_of_her_own() {
        for (hers, cinders) in
            [(umbra_hatchling(), hatchling()), (umbra_fledgling(), fledgling()), (umbra_drake(), drake())]
        {
            assert_differ(&hers, &cinders);
        }
    }

    #[test]
    fn mossback_has_a_shape_of_his_own() {
        for (his, cinders) in [
            (mossback_hatchling(), hatchling()),
            (mossback_fledgling(), fledgling()),
            (mossback_drake(), drake()),
        ] {
            assert_differ(&his, &cinders);
        }
    }

    /// At every age and in every frame, a fifth or more of the pixels
    /// either sprite covers is covered by only one.
    fn assert_differ(ours: &[Canvas], cinders: &[Canvas]) {
        let shape = |canvas: &Canvas| {
            let (w, h) = (canvas.width() as i32, canvas.height() as i32);
            (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .map(|(x, y)| canvas.get(x, y)[3] > 0)
                .collect::<Vec<_>>()
        };
        assert_eq!(ours.len(), cinders.len(), "the same wingbeat");
        for (ours, cinder) in ours.iter().zip(cinders) {
            assert_eq!((ours.width(), ours.height()), (cinder.width(), cinder.height()));
            let (ours, cinders) = (shape(ours), shape(cinder));
            let either = ours.iter().zip(&cinders).filter(|(a, b)| **a || **b).count();
            let one = ours.iter().zip(&cinders).filter(|(a, b)| a != b).count();
            assert!(one * 5 >= either, "only {one} of {either} pixels differ");
        }
    }

    #[test]
    fn aurelion_has_a_shape_of_her_own() {
        let shape = |canvas: &Canvas| {
            let (w, h) = (canvas.width() as i32, canvas.height() as i32);
            (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .map(|(x, y)| canvas.get(x, y)[3] > 0)
                .collect::<Vec<_>>()
        };
        for (hers, cinders) in [
            (aurelion_hatchling(), hatchling()),
            (aurelion_fledgling(), fledgling()),
            (aurelion_drake(), drake()),
        ] {
            assert_eq!(hers.len(), cinders.len(), "the same wingbeat");
            for (her, cinder) in hers.iter().zip(&cinders) {
                assert_eq!((her.width(), her.height()), (cinder.width(), cinder.height()));
                let (hers, cinders) = (shape(her), shape(cinder));
                let either = hers.iter().zip(&cinders).filter(|(a, b)| **a || **b).count();
                let one = hers.iter().zip(&cinders).filter(|(a, b)| a != b).count();
                assert!(one * 5 >= either, "only {one} of {either} pixels differ");
            }
        }
    }
}
