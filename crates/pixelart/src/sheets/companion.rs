//! The dragon friends at three ages: Cinder, the ember dragon; Rime, her
//! frost sister in pale blue with icicle horns; and Volta, the storm
//! dragon in violet with a glowing crest between her horns; and Mossback,
//! the forest dragon in moss green, his wings grown into a shell of bark;
//! and Umbra, the shadow dragon, black with pale horns and ember eyes; and
//! Aurelion, the sun dragon of Kumsar, a shape of her own: a long neck, a
//! crown of sun rays behind her head, white feathered wings and a long
//! tail ending in a flame.

use crate::canvas::{Canvas, Rgba};
use crate::palette::{
    BARK, BLUE, COAL, CORAL, CREAM, FROST, GOLD, GRASS, GREEN, GREEN_DEEP, ICE, LIME, MAROON, NAVY, ORANGE,
    PLUM, RED, SKY, STEEL, STONE, STONE_DARK, STONE_LIGHT, TAN, VENOM, VIOLET, WHITE, outlined_art,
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

/// Rime: the horns grown a pixel taller into icicles.
fn icicle_horns(rows: &mut [Vec<char>]) {
    let Some(top) = horn_row(rows).filter(|&top| top > 0) else { return };
    for x in 0..rows[top].len() {
        if rows[top][x] == 'y' && rows[top - 1][x] == '.' {
            rows[top - 1][x] = 'y';
        }
    }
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

/// Mossback: the wing's veins grown over into one solid shell.
fn shell(rows: &mut [Vec<char>]) {
    for row in rows.iter_mut() {
        for x in 0..row.len() {
            // A vein beside the wing (not where wing meets body) is shell.
            let wing = |c: Option<&char>| c == Some(&'O');
            if row[x] == 'm' && (wing(row.get(x + 1)) || x.checked_sub(1).is_some_and(|l| wing(row.get(l)))) {
                row[x] = 'O';
            }
        }
    }
}

/// Umbra: pale horns and claws, and eyes that glow like embers.
fn ember_eyes(rows: &mut [Vec<char>]) {
    for cell in rows.iter_mut().flat_map(|row| row.iter_mut()) {
        *cell = match *cell {
            'y' => '3',
            'w' => 'y',
            other => other,
        };
    }
}

/// Aurelion, the sun dragon of Kumsar, is drawn in her own shape rather
/// than as Cinder recoloured: a crown of sun rays behind her head, a long
/// neck, white feathered wings (raised, then swept down) and a long tail
/// with a flame at its tip.
fn aurelion<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    cinder(frames)
}

const RIME: [(Rgba, Rgba); 6] =
    [(MAROON, NAVY), (ORANGE, BLUE), (RED, SKY), (CORAL, ICE), (CREAM, FROST), (GOLD, WHITE)];

const VOLTA: [(Rgba, Rgba); 6] =
    [(MAROON, NAVY), (ORANGE, SKY), (RED, PLUM), (CORAL, VIOLET), (CREAM, STEEL), (GOLD, VENOM)];

const MOSSBACK: [(Rgba, Rgba); 6] =
    [(MAROON, GREEN_DEEP), (ORANGE, BARK), (RED, GREEN), (CORAL, GRASS), (CREAM, LIME), (GOLD, TAN)];

const UMBRA: [(Rgba, Rgba); 6] =
    [(MAROON, PLUM), (RED, COAL), (CORAL, STONE_DARK), (ORANGE, STONE), (CREAM, STONE_LIGHT), (GOLD, ORANGE)];

fn umbra<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    sibling(frames, ember_eyes, &UMBRA)
}

fn mossback<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    sibling(frames, shell, &MOSSBACK)
}

fn rime<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    sibling(frames, icicle_horns, &RIME)
}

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
        "..mrRRRRRR..",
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
        ".OOmRRRRRR..",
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
    rime(&HATCHLING)
}

pub fn volta_hatchling() -> Vec<Canvas> {
    volta(&HATCHLING)
}

pub fn mossback_hatchling() -> Vec<Canvas> {
    mossback(&HATCHLING)
}

pub fn umbra_hatchling() -> Vec<Canvas> {
    umbra(&HATCHLING)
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
        ".y.rRRRRRYYY....",
        ".rr.rRRRRYYY....",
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
        "........yRyRR...",
        "........RRRRRR..",
        "........RRwoRRR.",
        ".......RRRRRRoR.",
        "..mmmmrRRRRRRR..",
        ".OOOOmRRRRYYY...",
        ".OOOmORRRYYY....",
        ".rOmOrRRRYYY....",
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
    rime(&FLEDGLING)
}

pub fn volta_fledgling() -> Vec<Canvas> {
    volta(&FLEDGLING)
}

pub fn mossback_fledgling() -> Vec<Canvas> {
    mossback(&FLEDGLING)
}

pub fn umbra_fledgling() -> Vec<Canvas> {
    umbra(&FLEDGLING)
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
        "....rRRRRRRRRYY.....",
        "...rRRRRRRRRYYY.....",
        ".y.rRRRRRRRRYYY.....",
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
        "...........y..y.....",
        "...........RyRRyR...",
        "...........RRRRRRR..",
        "..........yRRyoRRRR.",
        "..........RRRRRRRoR.",
        ".........yRRRRwRwR..",
        "......mmmRRRRYYYY...",
        "...mmmOOrRRRRYY.....",
        ".mmOOOOmRRRRRYY.....",
        ".OOOOOmORRRRYYY.....",
        ".OOOOmOORRRRYYY.....",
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
    rime(&DRAKE)
}

pub fn volta_drake() -> Vec<Canvas> {
    volta(&DRAKE)
}

pub fn mossback_drake() -> Vec<Canvas> {
    mossback(&DRAKE)
}

pub fn umbra_drake() -> Vec<Canvas> {
    umbra(&DRAKE)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Aurelion is drawn in a shape of her own, not Cinder's in gold: at
    /// every age and in every frame, a fifth or more of the pixels either of
    /// them covers is covered by only one.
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
