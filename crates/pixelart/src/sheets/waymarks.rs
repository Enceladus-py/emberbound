//! Waymarks of the run's side objectives, lying on the ground where the
//! hero must go: the ember hearth (a shrine's heart, and home for a carried
//! ember), the ember itself (a glowing coal, waiting to be carried), the
//! beacons (a balbal stone with a brazier, cold or burning), the shrine's
//! ring stones (cold, or glowing as it is kindled), the tug (horse-tail
//! standard) at the heart of a Cull's ring and the tamga stone a Sprint
//! races to. Like the relic, they are outlined so they read against any
//! ground.

use crate::canvas::Canvas;
use crate::palette::outlined_art;

/// The rows of the hearth's stone ring and coals, under its flame.
const HEARTH_BASE: [&str; 9] = [
    ".....rOyYyOr....",
    ".....rOOyOOr....",
    "....2rmOOOmr2...",
    "...232rmrmr232..",
    "..23321kkk12332.",
    "..1222111112221.",
    "...1111111111...",
    "................",
    "................",
];

/// 16x16 ember hearth (ocak): a ring of stones round glowing coals, its
/// flame flickering. Three frames.
pub fn hearth() -> Vec<Canvas> {
    let flames: [[&str; 7]; 3] = [
        [
            "................",
            "................",
            "........y.......",
            ".......yY.......",
            ".......YYy......",
            "......yYwYy.....",
            "......OYYYO.....",
        ],
        [
            "................",
            "................",
            ".......y........",
            ".......Yy.......",
            "......yYY.......",
            "......yYwYy.....",
            "......OYYYO.....",
        ],
        [
            "................",
            "................",
            "................",
            "........y.......",
            ".......yYy......",
            "......yYwYy.....",
            "......OYYYO.....",
        ],
    ];
    flames
        .iter()
        .map(|flame| {
            let rows: Vec<&str> = flame.iter().chain(HEARTH_BASE.iter()).copied().collect();
            outlined_art(&rows)
        })
        .collect()
}

/// 10x10 ember to carry home (kor): a glowing coal on a bed of ash, a wisp
/// of flame curling from it. Three frames: it pulses and the wisp sways.
/// Small and round beside the relic's tall crystal, so a run with both
/// tells them apart.
pub fn ember_coal() -> Vec<Canvas> {
    let frames: [[&str; 10]; 3] = [
        [
            "..........",
            "..........",
            ".....y....",
            "....yY....",
            "...rOYr...",
            "..rOYwOr..",
            "..mrOYOm..",
            "..kmrrmk..",
            "...kkkk...",
            "..........",
        ],
        [
            "..........",
            "..........",
            "....y.....",
            "....Yy....",
            "...rOOr...",
            "..rOYYOr..",
            "..mrOOrm..",
            "..kmrrmk..",
            "...kkkk...",
            "..........",
        ],
        [
            "..........",
            "..........",
            "..........",
            ".....y....",
            "...rYOr...",
            "..rOwYOr..",
            "..mOYOOm..",
            "..kmrrmk..",
            "...kkkk...",
            "..........",
        ],
    ];
    frames.iter().map(|rows| outlined_art(rows)).collect()
}

/// The beacon's balbal stone, under its brazier.
const BEACON_STONE: [&str; 5] =
    [".....32.....", ".....23.....", "....1322....", "...112211...", "............"];

/// 12x12 beacon still to be lit: a balbal stone holding a brazier of cold,
/// dark coals. One frame.
pub fn beacon_cold() -> Vec<Canvas> {
    let top = [
        "............",
        "............",
        "............",
        "............",
        "...1kkkk1...",
        "...21kk12...",
        "....2112....",
    ];
    let rows: Vec<&str> = top.iter().chain(BEACON_STONE.iter()).copied().collect();
    vec![outlined_art(&rows)]
}

/// 12x12 lit beacon: the same stone, its brazier burning. Three frames of
/// flicker.
pub fn beacon_lit() -> Vec<Canvas> {
    let flames: [[&str; 4]; 3] = [
        ["............", ".....y......", "....yY......", "....OYyO...."],
        ["............", "......y.....", ".....Yy.....", "....OyYO...."],
        ["............", "............", ".....y......", "....OYYO...."],
    ];
    flames
        .iter()
        .map(|flame| {
            let brazier = ["...1rOOr1...", "...21rr12...", "....2112...."];
            let rows: Vec<&str> =
                flame.iter().chain(brazier.iter()).chain(BEACON_STONE.iter()).copied().collect();
            outlined_art(&rows)
        })
        .collect()
}

/// 6x6 standing stone of a shrine's ring: cold, then glowing with an ember
/// once the shrine is kindled that far. Two frames: cold, glowing.
pub fn shrine_stone() -> Vec<Canvas> {
    let cold = ["......", "..32..", ".3221.", ".3221.", ".1111.", "......"];
    let lit = ["......", "..32..", ".3yO1.", ".3Or1.", ".1111.", "......"];
    vec![outlined_art(&cold), outlined_art(&lit)]
}

/// The tug's pole, finial and ring above its tails (rows 0-5).
const TUG_TOP: [&str; 6] =
    ["......y.....", ".....yYy....", ".....yYy....", ".....rrr....", "....kmBmk...", "...kmkBkmk.."];

/// The tug's pole below its tails, on a cairn of stones (rows 9-15).
const TUG_FOOT: [&str; 7] = [
    "......B.....",
    "......B.....",
    "......b.....",
    "......b.....",
    ".....1b1....",
    "....12221...",
    "............",
];

/// 12x16 tug (tuğ), a Cull objective's mark: a gilded spearhead over a red
/// ring, black horse-hair tails falling round the pole, set in a cairn. The
/// ring to fight in lies round it. Three frames: the tails sway.
pub fn war_banner() -> Vec<Canvas> {
    let tails: [[&str; 3]; 3] = [
        ["...km.B.mk..", "..km..B..mk.", "..k...B...k."],
        ["....kmB.mk..", "...km.B..mk.", "...k..B...k."],
        ["...km.Bmk...", "..km..B.mk..", "..k...B..k.."],
    ];
    tails
        .iter()
        .map(|tail| {
            let rows: Vec<&str> = TUG_TOP.iter().chain(tail.iter()).chain(TUG_FOOT.iter()).copied().collect();
            outlined_art(&rows)
        })
        .collect()
}

/// 12x16 tamga stone, a Sprint objective's goal: a tall, rough standing
/// stone, lit on one side, carved with a sun seal (a ring) that glows. Three
/// frames: the seal pulses from gold to ember to cream.
pub fn tamga_stone() -> Vec<Canvas> {
    let stone = [
        "............",
        "......33....",
        ".....3322...",
        "....33222...",
        "....322221..",
        "...322y221..",
        "...32y2y21..",
        "...3y222y1..",
        "...32y2y21..",
        "...322y221..",
        "...3222211..",
        "..33222211..",
        "..32222111..",
        "..12221111..",
        ".1111111111.",
        "............",
    ];
    ['y', 'O', 'Y']
        .iter()
        .map(|&glow| {
            let rows: Vec<String> = stone.iter().map(|row| row.replace('y', &glow.to_string())).collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            outlined_art(&rows)
        })
        .collect()
}
