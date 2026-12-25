//! The wandering goblin merchant (#558) and the signs of their wares.

use crate::canvas::Canvas;
use crate::palette::outlined_art;

/// Head and pack, facing right: a straw hat, a long ear, and a pack as big as
/// they are with a blue bedroll on top. Drawn in greens, worn in jade.
const HEAD: [&str; 8] = [
    "................",
    ".......yyy......",
    "..uU..yyyyy.....",
    ".uUUuOOOOOOOO...",
    ".BttBGLLLLLG....",
    ".tBtLLkLLkLLLL..",
    ".ttBBGLLLLLG....",
    ".BttBGLwkwLG....",
];
/// The same, the face turned away to each side, the grin gone.
const TURNED_BACK: [&str; 3] = [".tBtLkLLkLLLL...", ".ttBBGLLLLLG....", ".BttBGkkkLLG...."];
const TURNED_AHEAD: [&str; 3] = [".tBtLLLkLLkLLL..", ".ttBBGLLLLLG....", ".BttBGLLkkkG...."];
/// The red waistcoat, its gold buckle, and the arm at the side.
const BODY: [&str; 5] =
    [".ttBtbGGGGG.....", ".BtBtbrrrrrb....", ".tttBbrrYrrLL...", ".BttbrrrrrrL....", "..BBbbbybbb....."];
/// The same, a hand held up, beckoning.
const BECKONING: [&str; 5] =
    [".ttBtbGGGGG.LL..", ".BtBtbrrrrrLL...", ".tttBbrrYrrL....", ".BttbrrrrrrL....", "..BBbbbybbb....."];
const STANDING: [&str; 3] = ["....bbb.bbb.....", "....GG...GG.....", "....bbb..bbb...."];
const STRIDE: [&str; 3] = ["....bbb.bbb.....", "...GG.....GG....", "...bbb....bbb..."];
const PASSING: [&str; 3] = [".....bbbbb......", ".....GGGG.......", ".....bbbbb......"];

fn figure(head: &[&str], body: &[&str], legs: &[&str]) -> Canvas {
    let rows: Vec<&str> = head.iter().chain(body).chain(legs).copied().collect();
    outlined_art(&rows)
}

/// `HEAD` with another face, from the eyes down.
fn turned(face: [&'static str; 3]) -> Vec<&'static str> {
    HEAD[..5].iter().copied().chain(face).collect()
}

pub fn walk() -> Vec<Canvas> {
    vec![figure(&HEAD, &BODY, &STRIDE), figure(&HEAD, &BODY, &PASSING)]
}

pub fn idle() -> Vec<Canvas> {
    vec![figure(&HEAD, &BODY, &STANDING), figure(&HEAD, &BECKONING, &STANDING)]
}

pub fn refuse() -> Vec<Canvas> {
    [TURNED_BACK, TURNED_AHEAD].into_iter().map(|face| figure(&turned(face), &BODY, &STANDING)).collect()
}

/// What they carry: a red draught, a die, a bound chest.
pub fn wares() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "............",
            "....tBB.....",
            ".....iU.....",
            ".....iU.....",
            "....iiiU....",
            "...iRRRrU...",
            "..iRwRRrrU..",
            "..iRRRRrrU..",
            "..iRRRRrrU..",
            "...iRRrrU...",
            "....iUUU....",
            "............",
        ]),
        outlined_art(&[
            "............",
            "............",
            "..wwwwwwww..",
            "..wkwwwwkw..",
            "..wwwwwwww..",
            "..wwwwwwww..",
            "..wwwkkwww..",
            "..wwwkkwww..",
            "..wwwwwwww..",
            "..wkwwwwkw..",
            "..44444444..",
            "............",
        ]),
        outlined_art(&[
            "............",
            "............",
            "..tttttttt..",
            ".ttBBBBBBtt.",
            ".yyyyyyyyyy.",
            ".tBBByyBBBt.",
            ".tBBBykBBBt.",
            ".tBBByyBBBt.",
            ".bBBBBBBBBb.",
            ".yyyyyyyyyy.",
            "............",
            "............",
        ]),
    ]
}
