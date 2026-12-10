//! The dragon friends at three ages: Cinder, the ember dragon; Rime, her
//! frost sister in pale blue with icicle horns; and Volta, the storm
//! dragon in violet with a glowing crest between her horns; and Mossback,
//! the forest dragon in moss green, his wings grown into a shell of bark;
//! and Umbra, the shadow dragon, black with pale horns and ember eyes; and
//! Aurelion, the radiant dragon in gold, with moon-silver wings and her
//! horns grown into a crown.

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

/// Aurelion: the horns grown taller and joined into one crown.
fn crown(rows: &mut [Vec<char>]) {
    icicle_horns(rows);
    crest(rows);
}

/// Painted from the horns in, so no colour is repainted twice.
const AURELION: [(Rgba, Rgba); 5] =
    [(GOLD, WHITE), (ORANGE, STEEL), (MAROON, BARK), (RED, ORANGE), (CORAL, GOLD)];

fn aurelion<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    sibling(frames, crown, &AURELION)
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
    aurelion(&HATCHLING)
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
    aurelion(&FLEDGLING)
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
    aurelion(&DRAKE)
}
