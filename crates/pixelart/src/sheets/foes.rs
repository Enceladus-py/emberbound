//! The newer lesser monsters, two to a realm (#598).

use super::monsters::snow_wolf_rows;
use crate::canvas::Canvas;
use crate::palette::outlined_art;

/// Yarpak's boar, facing right: a barrel of dark bristles low on short legs,
/// a gold eye, a pink snout and one pale tusk. It trots.
pub fn boar() -> Vec<Canvas> {
    const FIRST: [&str; 16] = [
        "................",
        "................",
        "................",
        "......k.k.k.....",
        "....kbbkbbkb....",
        "...kbBBBBBbbbk..",
        "..bBBBBBBBBbbbb.",
        ".bBBtBBBBBBbybb.",
        ".bBBBBBBBBBbbbR.",
        ".b.BBBBBBBBbwRR.",
        "...bBBBBBBBbw...",
        "...bBb..bBBb....",
        "...bb....bb.....",
        "...kk....kk.....",
        "................",
        "................",
    ];
    const SECOND: [&str; 16] = [
        "................",
        "................",
        "................",
        "......k.k.k.....",
        "....kbbkbbkb....",
        "...kbBBBBBbbbk..",
        "..bBBBBBBBBbbbb.",
        ".bBBtBBBBBBbybb.",
        ".bBBBBBBBBBbbbR.",
        ".b.BBBBBBBBbwRR.",
        "...bBBBBBBBbw...",
        "...bbBb.bBBb....",
        "....bb...bb.....",
        "....kk...kk.....",
        "................",
        "................",
    ];
    vec![outlined_art(&FIRST), outlined_art(&SECOND)]
}

/// Yarpak's goblin drummer: a goblin in a red crest behind a drum as wide as
/// himself, beating it with one hand and then the other.
pub fn drummer() -> Vec<Canvas> {
    const FIRST: [&str; 16] = [
        "................",
        "....r.r.r.......",
        "....rrrrrr......",
        ".L..GGGGGG..L...",
        ".LLGLLLLLLGLL...",
        "..LGLyLLyLGL....",
        "...GLLLLLLG.....",
        "...GLwkkwLG.f...",
        "....GGGGGG..fw..",
        "...f.rrrrrrr....",
        "..f.rYYYYYYYr...",
        "..f.rrYYYYYrr...",
        "....tRtRtRtRt...",
        "....ttttttttt...",
        "....GG....GG....",
        "................",
    ];
    const SECOND: [&str; 16] = [
        "................",
        "....r.r.r.......",
        "....rrrrrr......",
        ".L..GGGGGG..L...",
        ".LLGLLLLLLGLL...",
        "..LGLyLLyLGL....",
        "...GLLLLLLG.....",
        "...GLwkkwLG.....",
        ".w..GGGGGG......",
        ".f...rrrrrrrf...",
        ".f..rYYYYYYYrf..",
        "..f.rrYYYYYrr...",
        "....tRtRtRtRt...",
        "....ttttttttt...",
        "....GG....GG....",
        "................",
    ];
    vec![outlined_art(&FIRST), outlined_art(&SECOND)]
}

/// Buzkar's thrower of icicles: a grey, horned imp with ice-blue eyes and a
/// pale belly, an icicle held over its shoulder, then swung down.
pub fn ice_thrower() -> Vec<Canvas> {
    const FIRST: [&str; 16] = [
        "................",
        "....2......2....",
        "....22.11.22....",
        ".....222222...I.",
        "....23333332..I.",
        "....2kU33Uk2.iI.",
        "....23333332.iI.",
        "....23wkkw32.3i.",
        ".....233332.33..",
        "...2233443322...",
        "..33234444323...",
        "..3.2344443.....",
        "..u.2333332.....",
        "....22..22......",
        "....33..33......",
        "................",
    ];
    const SECOND: [&str; 16] = [
        "................",
        "....2......2....",
        "....22.11.22....",
        ".....222222.....",
        "....23333332....",
        "....2kU33Uk2....",
        "....23333332....",
        "....23wkkw32....",
        ".....233332.....",
        "...223344332....",
        "..3323444432iI..",
        "..3.234444.3iII.",
        "..u.2333332..i..",
        "....22..22......",
        "....33..33......",
        "................",
    ];
    vec![outlined_art(&FIRST), outlined_art(&SECOND)]
}

/// Buzkar's frost sprite: a small body of ice with a white face and two dark
/// eyes, hanging between wings of frost that beat up and down.
pub fn frost_sprite() -> Vec<Canvas> {
    const FIRST: [&str; 16] = [
        "................",
        ".......w........",
        "......iIi.......",
        ".i...iIwIi...i..",
        ".iI..IwwwI..Ii..",
        ".iII.InwnI.IIi..",
        "..iIIIwwwIIIi...",
        "...iIIiIiIIi....",
        "....i.UiU.i.....",
        "......UiU.......",
        "......uUu.......",
        ".....uUiUu......",
        "......uUu.......",
        ".......u........",
        "................",
        "................",
    ];
    const SECOND: [&str; 16] = [
        "................",
        ".......w........",
        "......iIi.......",
        ".....iIwIi......",
        ".....IwwwI......",
        ".....InwnI......",
        "...IIIwwwIII....",
        "..iIIiiIiiIIi...",
        ".iIi..UiU..iIi..",
        ".i....UiU....i..",
        "......uUu.......",
        ".....uUiUu......",
        "......uUu.......",
        ".......u........",
        "................",
        "................",
    ];
    vec![outlined_art(&FIRST), outlined_art(&SECOND)]
}

/// Kumsar's vulture, facing right: brown wings raised high, then spread to
/// glide, a cream ruff and a bald coral head with a hooked gold beak.
pub fn vulture() -> Vec<Canvas> {
    const FIRST: [&str; 16] = [
        "................",
        ".b...........b..",
        ".bb.........bb..",
        ".bBb.......bBb..",
        "..bBb.....bBBb..",
        "..bBBb...bBBb...",
        "...bBBbbbBBbRR..",
        "....bBBBBBYRRy..",
        ".....bBBBBYYRky.",
        "....bbBBBBbRR.y.",
        "...bbbbBBbb.....",
        "..bb..b.b.......",
        "......y.y.......",
        "................",
        "................",
        "................",
    ];
    const SECOND: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "...........RR...",
        ".bbbb...bbYRRy..",
        "..bBBbbbBBBYRky.",
        "...bBBBBBBbRR.y.",
        ".....bbBBbb.....",
        "......b.b.......",
        "......y.y.......",
        "................",
        "................",
        "................",
    ];
    vec![outlined_art(&FIRST), outlined_art(&SECOND)]
}

/// Kumsar's bursting beetle: a navy beetle under a great swollen sac that
/// glows like the noon sun; it scuttles, and the sac throbs.
pub fn burst_beetle() -> Vec<Canvas> {
    const FIRST: [&str; 16] = [
        "................",
        "................",
        "................",
        ".....yOOOy......",
        "....OYYYYOO.....",
        "...OYwYYYOOO....",
        "...OYYYYOOOR....",
        "...ROOOOOORR....",
        "....RRRRRRRk....",
        "...nnnnnnnnkk...",
        "..nnunnunnnkyk..",
        "..nnnnnnnnnkkkn.",
        "...k..k..k..k...",
        "..k..k....k..k..",
        "................",
        "................",
    ];
    const SECOND: [&str; 16] = [
        "................",
        "................",
        "................",
        ".....OOOOO......",
        "....OYYYYOO.....",
        "...OYYYYOOOO....",
        "...OYYYOOOOR....",
        "...ROOOOOORR....",
        "....RRRRRRRk....",
        "...nnnnnnnnkk...",
        "..nnunnunnnkyk..",
        "..nnnnnnnnnkkkn.",
        "....k.k..k.k....",
        "....k..kk..k....",
        "................",
        "................",
    ];
    vec![outlined_art(&FIRST), outlined_art(&SECOND)]
}

/// Sazkara's mosquito: a thin dark body with a red belly full of blood, long
/// legs, a long beak and pale wings that whir.
pub fn mosquito() -> Vec<Canvas> {
    const FIRST: [&str; 16] = [
        "................",
        "................",
        "................",
        ".....ii..ii.....",
        "....iIi.iIi.....",
        ".....iIiIi......",
        "......iIi.......",
        "...mrrkkkk......",
        "..mRr1kkkykk....",
        "..mr.k.k.k..k...",
        "....k.k...k..k..",
        "...k...k...k....",
        "................",
        "................",
        "................",
        "................",
    ];
    const SECOND: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "...iiI..Iii.....",
        "....iIIIIi......",
        "...mrrkkkk......",
        "..mRr1kkkykk....",
        "..mr.k.k.k..k...",
        "....k.k...k..k..",
        "...k...k...k....",
        "................",
        "................",
        "................",
        "................",
    ];
    vec![outlined_art(&FIRST), outlined_art(&SECOND)]
}

/// Sazkara's crocodile, facing right: long, low and ridged, a gold eye on top
/// of its head and a jaw that opens on white teeth, then shuts.
pub fn crocodile() -> Vec<Canvas> {
    const FIRST: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "...........GG...",
        "...g.g.g.gGyG...",
        "..gGgGgGgGGGGGG.",
        ".gGGGGGGGGGGGGG.",
        ".gGhGGhGGGwkwkw.",
        ".g.YYYYYYYmmmm..",
        "...YYYYYYGGGGGG.",
        "..gGg...gGg.....",
        "..gg....gg......",
        "................",
        "................",
    ];
    const SECOND: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "...........GG...",
        "...g.g.g.gGyG...",
        "..gGgGgGgGGGGGG.",
        ".gGGGGGGGGGGGGG.",
        ".gGhGGhGGGGGGGG.",
        ".g.YYYYYYYwGwGw.",
        "...YYYYYYGGGG...",
        "...gGg.gGg......",
        "...gg...gg......",
        "................",
        "................",
    ];
    vec![outlined_art(&FIRST), outlined_art(&SECOND)]
}

/// Kulzar's ember hound: a wolf of charred red with a blazing eye and a
/// belly of fire, at the run.
pub fn ember_hound() -> Vec<Canvas> {
    let burnt = |c: char| match c {
        '1' => 'k',
        '2' => 'm',
        '3' => 'r',
        'w' => 'O',
        'U' => 'y',
        other => other,
    };
    snow_wolf_rows()
        .iter()
        .map(|rows| {
            let rows: Vec<String> = rows.iter().map(|row| row.chars().map(burnt).collect()).collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            outlined_art(&rows)
        })
        .collect()
}

/// Kulzar's cinder bomb: a round coal on two red feet, cracks and a grin
/// glowing in it and a flame dancing on its crown.
pub fn cinder_bomb() -> Vec<Canvas> {
    const FIRST: [&str; 16] = [
        "................",
        ".......y........",
        "......yOy.......",
        "......OyO.......",
        ".......b........",
        ".....11111......",
        "...1122111k1....",
        "...12111O11k....",
        "..1211k1OO11k...",
        "..11yy111yyOk...",
        "..1k1yy1yy11k...",
        "..1O1111111kk...",
        "...1OOyOyO1k....",
        "....11O1O1k.....",
        ".....mm.mm......",
        "................",
    ];
    const SECOND: [&str; 16] = [
        "................",
        "......y.........",
        "......yO........",
        "......OyO.......",
        ".......b........",
        ".....11111......",
        "...1122111k1....",
        "...12111O11k....",
        "..1211k1OO11k...",
        "..11yy111yyOk...",
        "..1k1yy1yy11k...",
        "..1O1111111kk...",
        "...1OOyOyO1k....",
        "....11O1O1k.....",
        "....mm...mm.....",
        "................",
    ];
    vec![outlined_art(&FIRST), outlined_art(&SECOND)]
}

/// 24x17 horse of the wild herd (#633), at a gallop to the right: four frames,
/// stretched out, landing, gathered and pushing off.
pub fn horse() -> Vec<Canvas> {
    let frames: [&[&str]; 4] = [
        &[
            "........................",
            "..................kk....",
            "................kkBBk...",
            "...............kkBBtBB..",
            "..............kkBBBBBBB.",
            ".kk..........kkBBB..bb..",
            ".kkk.bBBBBBBBkBBBB......",
            "..kkbBBBBBBBBBBBB.......",
            "...kBBttBBBBBBBBB.......",
            "....BBBBBBBBBBBBb.......",
            "....bBBBBBBBBBbb........",
            "....bbBb...bbBb.........",
            "...bb.bb....bb.bb.......",
            "..bb..bb....bb..bb......",
            ".bb....b....b....bb.....",
            ".k......k..k......k.....",
            "........................",
        ],
        &[
            "........................",
            "..................kk....",
            "................kkBBk...",
            "...............kkBBtBB..",
            "..............kkBBBBBBB.",
            ".kk..........kkBBB..bb..",
            ".kkk.bBBBBBBBkBBBB......",
            "..kkbBBBBBBBBBBBB.......",
            "...kBBttBBBBBBBBB.......",
            "....BBBBBBBBBBBBb.......",
            "....bBBBBBBBBBbb........",
            "....bbBb...bbBb.........",
            "....bbb.b...bb.bb.......",
            "...b..bb.....bb.bb......",
            "..b...b.......b..b......",
            "..k..k........k..k......",
            "........................",
        ],
        &[
            "........................",
            "..................kk....",
            "................kkBBk...",
            "...............kkBBtBB..",
            "..............kkBBBBBBB.",
            ".kk..........kkBBB..bb..",
            ".kkk.bBBBBBBBkBBBB......",
            "..kkbBBBBBBBBBBBB.......",
            "...kBBttBBBBBBBBB.......",
            "....BBBBBBBBBBBBb.......",
            "....bBBBBBBBBBbb........",
            "....bbBb...bbBb.........",
            "....bb.bb..bb.bb........",
            ".....bb.bbbb.bb.........",
            "......bb.bb.bb..........",
            ".......k.kk.k...........",
            "........................",
        ],
        &[
            "........................",
            "..................kk....",
            "................kkBBk...",
            "...............kkBBtBB..",
            "..............kkBBBBBBB.",
            ".kk..........kkBBB..bb..",
            ".kkk.bBBBBBBBkBBBB......",
            "..kkbBBBBBBBBBBBB.......",
            "...kBBttBBBBBBBBB.......",
            "....BBBBBBBBBBBBb.......",
            "....bBBBBBBBBBbb........",
            "....bbBb...bbBb.........",
            "....bb..bb..bbbb........",
            "....b....bb..bb.b.......",
            "...bb.....b..b...b......",
            "...k......k.k....k......",
            "........................",
        ],
    ];
    frames.iter().map(|rows| outlined_art(rows)).collect()
}
