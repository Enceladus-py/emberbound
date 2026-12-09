//! The dragon friends at three ages: Cinder, the ember dragon, and Rime,
//! her frost sister in pale blue with icicle horns.

use crate::canvas::Canvas;
use crate::palette::{
    BLUE, CORAL, CREAM, FROST, GOLD, ICE, MAROON, NAVY, ORANGE, RED, SKY, WHITE, outlined_art,
};

fn cinder<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    frames.iter().map(|rows| outlined_art(rows)).collect()
}

/// Cinder's shape in frost colours, her horns grown a pixel taller into
/// icicles.
fn rime<const N: usize>(frames: &[[&str; N]]) -> Vec<Canvas> {
    frames
        .iter()
        .map(|rows| {
            let mut rows: Vec<Vec<char>> = rows.iter().map(|row| row.chars().collect()).collect();
            // The horns are the gold of the topmost row that has any.
            if let Some(top) = rows.iter().position(|row| row.contains(&'y')).filter(|&top| top > 0) {
                for x in 0..rows[top].len() {
                    if rows[top][x] == 'y' && rows[top - 1][x] == '.' {
                        rows[top - 1][x] = 'y';
                    }
                }
            }
            let rows: Vec<String> = rows.into_iter().map(String::from_iter).collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            // No colour painted here is one still to be repainted.
            outlined_art(&rows)
                .recolored(MAROON, NAVY)
                .recolored(ORANGE, BLUE)
                .recolored(RED, SKY)
                .recolored(CORAL, ICE)
                .recolored(CREAM, FROST)
                .recolored(GOLD, WHITE)
        })
        .collect()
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
