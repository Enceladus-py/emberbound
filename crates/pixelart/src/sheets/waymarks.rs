//! Waymarks of the run's side objectives, lying on the ground where the
//! hero must go: the ember hearth (a shrine's heart, and home for a carried
//! ember), the ember itself (a glowing coal, waiting to be carried), the
//! beacons (a balbal stone with a brazier, cold or burning), the shrine's
//! ring stones (cold, or glowing as it is kindled), the tug (horse-tail
//! standard) at the heart of a Cull's ring, the tamga stone a Sprint
//! races to, the shards of a bronze mirror, a caged eagle, a sealed hoard
//! and the marsh light. Like the relic, they are outlined so they read against any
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

/// 10x10 piece of a broken bronze mirror: a jagged corner of its polished
/// face with the raised rim; a glint runs over it. Three frames.
pub fn mirror_shard() -> Vec<Canvas> {
    let shard = |glint: [&str; 3]| {
        outlined_art(&[
            "..........",
            "......s...",
            glint[0],
            glint[1],
            glint[2],
            "..tyyyyB..",
            "..BtyyB...",
            "...BtB....",
            "....B.....",
            "..........",
        ])
    };
    vec![
        shard(["....sSyt..", "...sSyyt..", "...syyytB."]),
        shard(["....swYt..", "...sYyyt..", "...syyytB."]),
        shard(["....sSyt..", "...sSwYt..", "...sYyytB."]),
    ]
}

/// 12x16 iron cage with a golden eagle in it. Two frames: at rest, and
/// beating its wings against the bars.
pub fn eagle_cage() -> Vec<Canvas> {
    let rest = [
        "............",
        ".....44.....",
        "....4..4....",
        "...333332...",
        "..33333322..",
        "..3kkkkkk2..",
        "..3kkSSkk2..",
        "..3kSoSyk2..",
        "..3kkSSkk2..",
        "..3kBttBk2..",
        "..3BBtBBB2..",
        "..3BbBBbB2..",
        "..3kbBBbk2..",
        "..33333222..",
        "..11111111..",
        "............",
    ];
    let beat = [
        "............",
        ".....44.....",
        "....4..4....",
        "...333332...",
        "..33333322..",
        "..3BkkkkB2..",
        "..3BBSSBB2..",
        "..3BSoSyB2..",
        "..3tBSSBt2..",
        "..3kBttBk2..",
        "..3kBtBBk2..",
        "..3kkBBkk2..",
        "..3kkyykk2..",
        "..33333222..",
        "..11111111..",
        "............",
    ];
    vec![outlined_art(&rest), outlined_art(&beat)]
}

/// 12x12 chest wound in chains, a red wax seal on its lock that glows and
/// fades. Three frames.
pub fn sealed_hoard() -> Vec<Canvas> {
    ['r', 'R', 'O']
        .iter()
        .map(|glow| {
            let rows: Vec<String> = [
                "............",
                "..bBBBBBBb..",
                ".bBtBBBBtBb.",
                ".b4BBBBBB4b.",
                ".bB4BBBB4Bb.",
                ".4433rr3344.",
                ".bB3rXXr3Bb.",
                ".bB4rXXr4Bb.",
                ".b4BBrrBB4b.",
                ".bbbbbbbbbb.",
                "..1......1..",
                "............",
            ]
            .iter()
            .map(|row| row.replace('X', &glow.to_string()))
            .collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            outlined_art(&rows)
        })
        .collect()
}

/// 10x12 marsh light: a cold, pale flame with a tail that curls. Three
/// frames.
pub fn marsh_light() -> Vec<Canvas> {
    let frames: [[&str; 12]; 3] = [
        [
            "..........",
            ".....L....",
            "....LL....",
            "....vL....",
            "...LvvL...",
            "..LvYYvL..",
            "..LvwwYL..",
            "..LvwwvL..",
            "..hLvvLh..",
            "...hLLh...",
            "....hh....",
            "..........",
        ],
        [
            "..........",
            "...L......",
            "...LL.....",
            "....vL....",
            "...LvvL...",
            "..LvYvvL..",
            "..LYwwvL..",
            "..LvwwvL..",
            "..hLvvLh..",
            "...hLLh...",
            "....hh....",
            "..........",
        ],
        [
            "..........",
            "......L...",
            ".....LL...",
            "....Lv....",
            "...LvvL...",
            "..LvvYvL..",
            "..LvwwYL..",
            "..LYwwvL..",
            "..hLvvLh..",
            "...hLLh...",
            "....hh....",
            "..........",
        ],
    ];
    frames.iter().map(|rows| outlined_art(rows)).collect()
}

/// 20x14 den of a lair (#567): a mound with a dark mouth. Two frames: dark,
/// then with eyes aglow in it.
pub fn lair() -> Vec<Canvas> {
    ['k', 'y']
        .iter()
        .map(|eye| {
            let rows: Vec<String> = [
                "....................",
                ".......bbbbbb.......",
                ".....bbBBBBBBbb.....",
                "....bBBttBBBBBBb....",
                "...bBBtBBBBBBBBBb...",
                "..bBBBBkkkkkkBBBBb..",
                "..bBBBkkkkkkkkBBBb..",
                ".bBBBkkkkkkkkkkBBBb.",
                ".bBBBkkXkkkkXkkBBBb.",
                ".bBBkkkXkkkkXkkkBBb.",
                ".bBBkkkkkkkkkkkkBBb.",
                ".bbBkkkkkkkkkkkkBbb.",
                "..bbwwkkkkkkkkwwbb..",
                "....................",
            ]
            .iter()
            .map(|row| row.replace('X', &eye.to_string()))
            .collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            outlined_art(&rows)
        })
        .collect()
}

/// 10x10 morsel a lair's guards leave (#567), pale so that it takes its
/// foe's colour. Three frames: a glow runs over it.
pub fn morsel() -> Vec<Canvas> {
    ['B', 't', 's']
        .iter()
        .map(|glow| {
            let rows: Vec<String> = [
                "..........",
                "...YYYY...",
                "..YwwYYY..",
                ".YwwYYYsX.",
                ".YwYYYsXX.",
                ".YYYYssXX.",
                "..sssXXX..",
                "...XXsww..",
                ".......ww.",
                "..........",
            ]
            .iter()
            .map(|row| row.replace('X', &glow.to_string()))
            .collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            outlined_art(&rows)
        })
        .collect()
}

/// 14x22 balbal (#627): a standing stone carved as a man, moustached, who
/// holds a cup before him, moss at his foot.
pub fn balbal() -> Vec<Canvas> {
    vec![outlined_art(&[
        "..............",
        ".....3332.....",
        "....333322....",
        "...33333221...",
        "...31133112...",
        "...33k33k21...",
        "...33322221...",
        "...31112111...",
        "...3k332k21...",
        "....333221....",
        "...33222211...",
        "..3333222211..",
        "..3323222121..",
        "..331yyyy121..",
        "..3331yy1121..",
        "..33222yy211..",
        "..3322222211..",
        "..3311111111..",
        "..3322222211..",
        "..G322222G11..",
        ".lGG22G11GGGl.",
        "..............",
    ])]
}

/// 30x34 wishing tree (#615): a white birch hung with cloth ribbons, which
/// sway over four frames.
pub fn wishing_tree() -> Vec<Canvas> {
    let frames: [&[&str]; 4] = [
        &[
            "..............................",
            ".............lylllL...........",
            "........lllLllllLlllLlll......",
            ".......llylLGLG4GGLGllll......",
            ".....lllllGGGGG4GGGG4GGLG.....",
            ".....GyGL4LGLGG4GGG4GGGGG.....",
            "......GGGG4GGGG4..G4GGGLll....",
            "......GGGG44G..4..4GGllllll...",
            ".....llG...4...4..4PyllllGl...",
            "...lllll..y.4..4.4.PyGGG4GGL..",
            ".llllGlly.y.4..4.4.P.G44GGGG..",
            ".GGGG4LGG.y..4.44..P.44GGGGG..",
            ".GGGGG44G.y.w4ww4..P4GRGGU....",
            "...GrGG44.y.w.ww4.w4.lRllU....",
            "...lrGGu44y.w.ww44w..lRllU....",
            ".Lllrllu..44w.114.w..lRllU....",
            ".lLlrlyu...44.ww4.wLGGR4LG....",
            ".GGG44Gu....44ww4.wG44RGGGG...",
            ".GGGGG4u44....ww4.w4GOGGrGG...",
            ".GGGGuGGy4444.1144...OGGr.....",
            "...GGu..y....4ww4....O..r.....",
            ".....u..y.....ww4....O..r.....",
            ".....u..y....ww11....O..r.....",
            "........y....ww4........r.....",
            ".............ww4..............",
            ".............114..............",
            ".............ww4..............",
            ".............ww4..............",
            ".............w11..............",
            ".............ww4..............",
            ".............ww4..............",
            "...........4.ww4w4............",
            "..........w.w4w4.4w...........",
            "..............................",
        ],
        &[
            "..............................",
            ".............lylllL...........",
            "........lllLllllLlllLlll......",
            ".......llylLGLG4GGLGllll......",
            ".....lllllGGGGG4GGGG4GGLG.....",
            ".....GyGL4LGLGG4GGG4GGGGG.....",
            "......GGGG4GGGG4..G4GGGLll....",
            "......GGGG44G..4..4GGllllll...",
            ".....llG...4...4..4PyllllGl...",
            "...lllll..y.4..4.4.PyGGG4GGL..",
            ".llllGlly.y.4..4.4..PG44GGGG..",
            ".GGGG4LGG..y.4.44...P44GGGGG..",
            ".GGGGG44G..yw4ww4..44PRGGU....",
            "...GrGG44...w.ww4.w4.lRllU....",
            "...lrGGu44..ywww44w..lLRl.U...",
            ".Lllyrlu..44.w114..w.llRlGU...",
            ".lLllrylu..44.ww4..wGG44RG....",
            ".GGG44GLu...44ww4..Gw44GRGG...",
            ".GGGGG444u....ww4.44wOGGrGG...",
            ".GGGGuGGy4444.1144...OGGr.....",
            "...GGu..y....4ww4.....O..r....",
            "......u..y....ww4.....O..r....",
            "......u..y...ww11......O..r...",
            "..........y..ww4..........r...",
            ".............ww4..............",
            ".............114..............",
            ".............ww4..............",
            ".............ww4..............",
            ".............w11..............",
            ".............ww4..............",
            ".............ww4..............",
            "...........4.ww4w4............",
            "..........w.w4w4.4w...........",
            "..............................",
        ],
        &[
            "..............................",
            ".............lylllL...........",
            "........lllLllllLlllLlll......",
            ".......llylLGLG4GGLGllll......",
            ".....lllllGGGGG4GGGG4GGLG.....",
            ".....GyGL4LGLGG4GGG4GGGGG.....",
            "......GGGG4GGGG4..G4GGGLll....",
            "......GGGG44G..4..4GGllllll...",
            ".....llG...4...4..4PyllllGl...",
            "...lllll..y.4..4.4.PyGGG4GGL..",
            ".llllGlly.y.4..4.4.P.G44GGGG..",
            ".GGGG4LGG.y..4.44..P.44GGGGG..",
            ".GGGGG44G.y.w4ww4..P4GRGGU....",
            "...GrGG44.y.w.ww4.w4.lRllU....",
            "...lrGGu44y.w.ww44w..lRllU....",
            ".Lllrllu..44w.114.w..lRllU....",
            ".lLlrlyu...44.ww4.wLGGR4LG....",
            ".GGG44Gu....44ww4.wG44RGGGG...",
            ".GGGGG4u44....ww4.w4GOGGrGG...",
            ".GGGGuGGy4444.1144...OGGr.....",
            "...GGu..y....4ww4....O..r.....",
            ".....u..y.....ww4....O..r.....",
            ".....u..y....ww11....O..r.....",
            "........y....ww4........r.....",
            ".............ww4..............",
            ".............114..............",
            ".............ww4..............",
            ".............ww4..............",
            ".............w11..............",
            ".............ww4..............",
            ".............ww4..............",
            "...........4.ww4w4............",
            "..........w.w4w4.4w...........",
            "..............................",
        ],
        &[
            "..............................",
            ".............lylllL...........",
            "........lllLllllLlllLlll......",
            ".......llylLGLG4GGLGllll......",
            ".....lllllGGGGG4GGGG4GGLG.....",
            ".....GyGL4LGLGG4GGG4GGGGG.....",
            "......GGGG4GGGG4..G4GGGLll....",
            "......GGGG44G..4..4GGllllll...",
            ".....llG...4...4..4PyllllGl...",
            "...lllll..y.4..4.4.PyGGG4GGL..",
            ".llllGlly.y.4..4.4P..G44GGGG..",
            ".GGGG4LGGy...4.44.P..44GGGGG..",
            ".GGGGG44Gy..w4ww4P.44GRGGU....",
            "...GrGG4y...w.ww4.w4.lRllU....",
            "...lrGGuy4.w..ww44w..RLlU.....",
            ".Llryllu..4w..114w...RllUG....",
            ".lLrllul...44.ww4w.LRG44LG....",
            ".GGG44uL....44www..GR44GGGG...",
            ".GGGGu4444....www.44GOGGrGG...",
            ".GGGGuGGy4444.1144...OGGr.....",
            "...GGu..y....4ww4...O..r......",
            "....u..y......ww4...O..r......",
            "....u..y.....ww11..O..r.......",
            "......y......ww4......r.......",
            ".............ww4..............",
            ".............114..............",
            ".............ww4..............",
            ".............ww4..............",
            ".............w11..............",
            ".............ww4..............",
            ".............ww4..............",
            "...........4.ww4w4............",
            "..........w.w4w4.4w...........",
            "..............................",
        ],
    ];
    frames.iter().map(|rows| outlined_art(rows)).collect()
}

/// 12x16 ribbon tied to a pole (#615), pale so that it takes its colour.
/// Three frames of it blowing.
pub fn wish_ribbon() -> Vec<Canvas> {
    let frames: [&[&str]; 3] = [
        &[
            "....yy......",
            "....bt......",
            "....btYYYY..",
            "....btYYYYY.",
            "....btYwYYY.",
            "....btYYwYY.",
            "....btYYYY..",
            "....btYY....",
            "....btY.....",
            "....bt......",
            "....bt......",
            "....bt......",
            "....bt......",
            "....bt......",
            "...bbtt.....",
            "..12332.....",
        ],
        &[
            "....yy......",
            "....bt......",
            "....btYYY...",
            "....btYYYYY.",
            "....btYwYYYY",
            "....btYYwYYY",
            "....btYYYY..",
            "....btYYY...",
            "....btY.....",
            "....bt......",
            "....bt......",
            "....bt......",
            "....bt......",
            "....bt......",
            "...bbtt.....",
            "..12332.....",
        ],
        &[
            "....yy......",
            "....bt......",
            "....btYYY...",
            "....btYYYY..",
            "....btYwYYY.",
            "....btYYwYY.",
            "....btYYYYY.",
            "....btYYY...",
            "....btY.....",
            "....bt......",
            "....bt......",
            "....bt......",
            "....bt......",
            "....bt......",
            "...bbtt.....",
            "..12332.....",
        ],
    ];
    frames.iter().map(|rows| outlined_art(rows)).collect()
}
