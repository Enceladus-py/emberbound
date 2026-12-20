//! The lesser monsters of the valley.

use crate::canvas::Canvas;
use crate::palette::{BLUE, COAL, GOLD, ICE, MAROON, NAVY, ORANGE, RED, SKY, WHITE, outlined_art};

pub fn slime() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "......UUUU......",
            ".....UiiUUU.....",
            "....UiwUUUUu....",
            "....UiUUUUUu....",
            "...UUUoUUoUuu...",
            "...UUUoUUoUuu...",
            "...UUUUUUUUuu...",
            "...UUuUUUUuuu...",
            "...uUUuuuuuun...",
            "....uuuuuunn....",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            ".....UUUUUU.....",
            "...UUiiUUUUUu...",
            "..UUiwUUUUUUuu..",
            "..UUUoUUUoUUuu..",
            "..UUUoUUUoUUuu..",
            "..UuUUUUUUUuuu..",
            "..uuUuuuuuuuun..",
            "...uuuuuuunnn...",
            "................",
            "................",
        ]),
    ]
}

pub fn bat() -> Vec<Canvas> {
    bat_rows().iter().map(|rows| outlined_art(rows)).collect()
}

/// The dusk bat's two frames, before they are coloured and outlined.
fn bat_rows() -> [[&'static str; 16]; 2] {
    [
        [
            "................",
            "................",
            ".P............P.",
            ".PP..........PP.",
            ".pPP..P..P..PPp.",
            ".pPPP.PPPP.PPPp.",
            "..pPPPPPPPPPPp..",
            "..pPPPyPPyPPPp..",
            "...pPPPPPPPPp...",
            "...p.pPwwPp.p...",
            "......pPPp......",
            ".......pp.......",
            "................",
            "................",
            "................",
            "................",
        ],
        [
            "................",
            "................",
            "................",
            "................",
            "......P..P......",
            "......PPPP......",
            "...ppPPPPPPpp...",
            "..pPPPyPPyPPPp..",
            ".pPPPPPPPPPPPPp.",
            ".pPPp.PwwP.pPPp.",
            ".pPp..pPPp..pPp.",
            ".pp....pp....pp.",
            ".p............p.",
            "................",
            "................",
            "................",
        ],
    ]
}

pub fn goblin() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "..........2.....",
            ".........b......",
            "....LLLL.b......",
            ".L.LLLLLLb......",
            ".LLLLoLoLLL.....",
            "..GLLLLLLL.b....",
            "...GLLwwL..b....",
            "....BttttLLb....",
            "...LBtttt.......",
            "...L.Bttt.......",
            ".....BBBB.......",
            ".....G..G.......",
            "....GG..GG......",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "....LLLL........",
            ".L.LLLLLL.......",
            ".LLLLoLoLLL.....",
            "..GLLLLLLL......",
            "...GLLwwL.......",
            "....BttttLL.....",
            "...LBtttt.Lbbb2.",
            "...L.Bttt.......",
            ".....BBBB.......",
            "....G....G......",
            "...GG....GG.....",
            "................",
            "................",
        ]),
    ]
}

pub fn wyrmling() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            ".........y.y....",
            ".L........LLGG..",
            ".LG......LGwoGG.",
            ".Gg.y.y.yLGGGGG.",
            ".GGLLLLLLLGGwYw.",
            "..GGGGGGGGGYY...",
            "..gGGGGGGGYYY...",
            "...gGGggGGGY....",
            "...gG...gG......",
            "...yy...yy......",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            ".........y.y....",
            "..........LLGG..",
            ".L.......LGwoGG.",
            ".LG.y.y.yLGGGGG.",
            ".gGLLLLLLLGGwYw.",
            "..GGGGGGGGGYY...",
            "..gGGGGGGGYYY...",
            "...gGGggGGGY....",
            "..gG.....gG.....",
            "..yy.....yy.....",
            "................",
            "................",
        ]),
    ]
}

// --- Buzkar's monsters (#191) ---

/// A pale slime of packed snow with ice crystals on its crown.
pub fn frost_slime() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "................",
            "................",
            ".......I........",
            "......IiI..I....",
            ".....iIIIiiIi...",
            "....iIwIIIIIiU..",
            "....iIIIIIIIiU..",
            "...iIIInIInIiUU.",
            "...iIIInIInIiUU.",
            "...iIIIIIIIIiUU.",
            "...iiUiIIIIiUUU.",
            "...UiiUUUUUUUUu.",
            "....UUUUUUUUuu..",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "................",
            ".......I...I....",
            ".....iiIiiiIi...",
            "...iiIwIIIIIIiU.",
            "..iiIIIIIIIIIIUU",
            "..iIInIIIInIIIUU",
            "..iIInIIIInIIUUU",
            "..iUiIIIIIIIiUUU",
            "..UUiUUUUUUUUUUu",
            "...UUUUUUUUUuuu.",
            "................",
            "................",
        ]),
    ]
}

/// The dusk bat in Buzkar's colours: ice-pale wings, navy eyes.
pub fn ice_bat() -> Vec<Canvas> {
    let recolour = |c: char| match c {
        'P' => 'i',
        'p' => 'U',
        'y' => 'n',
        other => other,
    };
    bat_rows()
        .iter()
        .map(|rows| {
            let rows: Vec<String> = rows.iter().map(|row| row.chars().map(recolour).collect()).collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            outlined_art(&rows)
        })
        .collect()
}

/// A grey snow wolf trotting right, ice-blue eyed.
pub fn snow_wolf() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "...........2.2..",
            "...........323..",
            ".2........3www3.",
            ".32.......3wUwk.",
            "..3233333wwwwww.",
            "...3wwwwwwwwI3..",
            "...3wwwwwwwww...",
            "...23w3333w3w...",
            "...2.3.....3.2..",
            "..22.k.....k.kk.",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "...........2.2..",
            "...........323..",
            "..........3www3.",
            ".2........3wUwk.",
            ".3233333333wwww.",
            "...3wwwwwwwwI3..",
            "...3wwwwwwwww...",
            "...23w3333w3w...",
            "....3.2...2.3...",
            "...kk.kk.kk.kk..",
            "................",
            "................",
        ]),
    ]
}

/// The yeti brute: a hulk of white fur with an ice-blue face, bigger than
/// the other lesser monsters (20x20).
pub fn yeti() -> Vec<Canvas> {
    const TOP: [&str; 15] = [
        "....................",
        "....................",
        ".......3wwwww3......",
        "......3wIIIIIw3.....",
        "......wIiiiiiIw.....",
        "......wiikiikiw.....",
        "......wiiiiiiiw.....",
        ".....3wiikkkiiw3....",
        "....3wwwiYiYiwww3...",
        "...3wIIIwwwwwIIIw3..",
        "..3wIIIIIIIIIIIIIw..",
        "..wII3wIIIIIIIw3IIw.",
        "..wI3.wIIIIIIIw.3Iw.",
        "..iii.wIIIIIIIw.iii.",
        "......wIIIIIIIw.....",
    ];
    let legs: [[&str; 5]; 2] = [
        [
            "......3wII3IIw3.....",
            "......3wI3.3Iw3.....",
            ".....33ww3.3ww33....",
            ".....iiii...iiii....",
            "....................",
        ],
        [
            "......3wII3IIw3.....",
            ".....3wI3...3Iw3....",
            "....33ww3...3ww33...",
            "....iiii.....iiii...",
            "....................",
        ],
    ];
    legs.iter()
        .map(|legs| {
            let rows: Vec<&str> = TOP.iter().chain(legs.iter()).copied().collect();
            outlined_art(&rows)
        })
        .collect()
}

/// Bozbek, the Yeti chieftain (32x32): a hulking, hunched yeti in grey
/// storm fur, its long arms hanging to the ground on fists of ice, a crown
/// of ice shards over a dark face with red eyes and tusks, red war paint on
/// its shoulders and a string of bone beads across its chest. It knuckle
/// walks: the second frame is the first turned about, so each fist and
/// foot takes its turn forward.
pub fn yeti_chieftain() -> Vec<Canvas> {
    const STOMP: [&str; 32] = [
        "...............II...............",
        "..........i....ii....i..........",
        "..........iI..IiiI..Ii..........",
        ".........UiI.UiIIiU.IiU.........",
        ".........uUuuUuuuuUuuUu.........",
        "........3wwwwwwwwwwwwww3........",
        "....3w..3wwwwwwwwwwwwww3..w3....",
        "...3www.3w311111111113w3.www3...",
        "..3wwww3231k11111111k1323wwww3..",
        ".3wwr3w3231rR111111Rr1323w3rww3.",
        "3w3r33w32311111kk11111323w33r3w3",
        "3w33r3w3231Y1kkkkkk1Y1323w3r33w3",
        "3w3333w3231YYkrkkrkYY1323w3333w3",
        ".w3333w32311Yw1111wY11323w3333w.",
        "3w332w33Y33111111111133Y33w233w3",
        ".w332w333Y333333333333Y333w233w.",
        "3w332.2333Y3334444333Y3332.233w3",
        ".w332.23333Y34444443Y33332.233w.",
        "3w332.233333Y444444Y333332.233w3",
        ".w332.2333333Y4444Y3333332.233w.",
        "3w332.22333334yyyy43333322.233w3",
        ".w332..bBBBBbBBBBBBbBBBBb..232w.",
        "3w332..bBbBBbBBbbBBbBBbBb..uUUu.",
        ".w3w2...bB2333.bb.3332Bb..uUiiUu",
        ".uUUu....22333....33322...uiIIiu",
        "uUiiUu...2233.....33322....uuuu.",
        "uiIIiu..22233.....3322..........",
        ".uuuu...2223......22222.........",
        "........22223.....1111..........",
        "........111111..................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&STOMP), outlined_mirror(&STOMP)]
}

/// `rows` turned about left to right, then outlined: the other foot
/// forward, for a creature drawn facing the viewer.
fn outlined_mirror(rows: &[&str]) -> Canvas {
    let turned: Vec<String> = rows.iter().map(|row| row.chars().rev().collect()).collect();
    let turned: Vec<&str> = turned.iter().map(String::as_str).collect();
    outlined_art(&turned)
}

/// Kamayaz, Buzkar's Frost shaman (32x32): a tall figure in a bell of
/// stitched hide, a grey wolf pelt over its shoulders and a belt of bone
/// beads, its face hidden behind the long skull of an elk whose antlers
/// spread wide; a frame drum on one arm and a staff crowned with an ice
/// crystal and hung with bone charms. In the second frame, as the wolves
/// are called, the crystal blazes, the eyes in the skull burn and the
/// drumhead shines, and the fringe of its hem sways.
pub fn frost_shaman() -> Vec<Canvas> {
    const CALLING: [&str; 32] = [
        "..33..3................3i.33....",
        "...33.33..3........3..33I33.....",
        "....33333.33......33.33333......",
        "......333333www3..333333Ii......",
        "........333wwwww3..333.uiu......",
        ".........3wwwwwww3......u.......",
        ".........wkkwwwkkw......b.......",
        ".........wkUwwwUkw.....YBY......",
        ".........3wwwwwww3.....3B3......",
        "..........3wwwww3.......b.......",
        "...........3w1w3........B.......",
        "........2332www3.2332...B.......",
        ".......233332kY.233332..b.......",
        "......2333333212333333..B.......",
        "......233222333332223333B.......",
        ".......2b2BB22322Bt2b2323.......",
        "..1111..bBBBBBbbBBBBb...B.......",
        ".1tttt32bBBBBtbbBBtBb...B.......",
        ".1trtt1bBBBBBBbbBBBBBb..b.......",
        ".1ttrt1btBBBBtbbBBtBBb..B.......",
        ".1tttt1BBBBBBBbbBBBBBBb.B.......",
        "..1111bBYbYbYbYbYbYbYbb.b.......",
        ".....bBBBBBBBBbbBBBBBBBbB.......",
        ".....bBBtBBBBtbbBBtBBBBbB.......",
        "....bBBBBBBBBBbbBBBBBBBBb.......",
        "....bBBBtBBBBtbbBBtBBBBtB.......",
        "....bBBBBBBBBBbbBBBBBBBBB.......",
        "...bBBBBtBBBBtbbBBtBBBBtbb......",
        "...bBB.BB.BB.Bb.BB.BB.BBBb......",
        "......b..b..b..b..b..b..B.......",
        "................................",
        "................................",
    ];
    const GLOWING: [&str; 32] = [
        "..33..3..............U.3I.33....",
        "...33.33..3........3..33I33.....",
        "....33333.33......33.33333iU....",
        "......333333www3..333333IiU.....",
        "........333wwwww3..333.uiu......",
        ".........3wwwwwww3...U..u..U....",
        ".........wkkwwwkkw......b.......",
        ".........wUIwwwIUw.....YBY......",
        ".........3wwwwwww3.....3B3......",
        "..........3wwwww3.......b.......",
        "...........3w1w3........B.......",
        "........2332www3.2332...B.......",
        ".......233332kY.233332..b.......",
        "......2333333212333333..B.......",
        "......233222333332223333B.......",
        ".......2b2BB22322Bt2b2323.......",
        "..1111..bBBBBBbbBBBBb...B.......",
        ".1SSSS32bBBBBtbbBBtBb...B.......",
        ".1SrSS1bBBBBBBbbBBBBBb..b.......",
        ".1SSrS1btBBBBtbbBBtBBb..B.......",
        ".1SSSS1BBBBBBBbbBBBBBBb.B.......",
        "..1111bBYbYbYbYbYbYbYbb.b.......",
        ".....bBBBBBBBBbbBBBBBBBbB.......",
        ".....bBBtBBBBtbbBBtBBBBbB.......",
        "....bBBBBBBBBBbbBBBBBBBBb.......",
        "....bBBBtBBBBtbbBBtBBBBtB.......",
        "....bBBBBBBBBBbbBBBBBBBBB.......",
        "...bBBBBtBBBBtbbBBtBBBBtbb......",
        "...bB.BB.BB.BB.bB.BB.BB.Bb......",
        ".....b..b..b..b..b..b..bB.......",
        "................................",
        "................................",
    ];
    vec![outlined_art(&CALLING), outlined_art(&GLOWING)]
}

/// Bogbas, Sazkara's Drowned captain (32x32): a gaunt drowned sailor in a
/// rotting red coat with gold buttons, barnacles and weed, a pale skull of
/// a face with sunken venom-green eyes and a beard of weed under a gold
/// trimmed tricorne; a rusty hook for one hand and a great iron anchor
/// carried in the other. Two walking frames; the anchor bobs as he strides.
pub fn drowned_captain() -> Vec<Canvas> {
    const STEP: [&str; 32] = [
        "................................",
        "................................",
        "...........bbbb.................",
        ".........bb1111bb...............",
        ".....bb.b11111111b.bb...........",
        "......b111111111111b....11......",
        ".......yyyyyyyyyyyy....1..1.....",
        "..........3iii3i.......1..1.....",
        "........G3iiiiii3.......23......",
        ".........3kkiikk3..g.12233221...",
        ".........3kviivk3..G..112311....",
        ".........2ii22ii2.......23......",
        ".........2kYkYkY2.......23......",
        "........mmgGgGggrmm.....2B......",
        ".......mmrrgGgmgrrmmmmm.23......",
        "...mm.mmrrmmmmmmmrrmm33.23......",
        "...mm.mmrmmmmymmmmrmm...B3......",
        "...mr.mmrm3mmmmmmmrmm...23......",
        "...mm.mmrmw3mymmmmrmm...23......",
        "...3..mmrmmbbybbmmgmm...23...1..",
        "...23.mmgmmmmmmmm3Gmm2..23..21..",
        "...2..mmGmmmmmmmmwgmm2..23..22..",
        ".......mgmm.mmm.mmrm.22.23.22...",
        ".......mGm..m.m..m.m.2223B322...",
        "..........mm...mm.....122221....",
        "..........mm...mm......1111.....",
        ".........bbb...bb...............",
        ".........bbbb..bbb..............",
        "................................",
        "................................",
        "................................",
        "................................",
    ];
    const STRIDE: [&str; 32] = [
        "................................",
        "................................",
        "...........bbbb.................",
        ".........bb1111bb...............",
        ".....bb.b11111111b.bb...........",
        "......b111111111111b............",
        ".......yyyyyyyyyyyy.....11......",
        "..........3iii3i.......1..1.....",
        "........G3iiiiii3......1..1.....",
        ".........3kkiikk3..g....23......",
        ".........3kviivk3..G.12233221...",
        ".........2ii22ii2.....112311....",
        ".........2kYkYkY2.......23......",
        "........mmgGgGggrmm.....23......",
        ".......mmrrgGgmgrrmm....2B......",
        "...mm.mmrrmmmmmmmrrmmmm.23......",
        "...mm.mmrmmmmymmmmrmm33.23......",
        "...mr.mmrm3mmmmmmmrmm...B3......",
        "...mm.mmrmw3mymmmmrmm...23......",
        "...3..mmrmmbbybbmmgmm...23......",
        "...23.mmgmmmmmmmm3Gmm...23...1..",
        "...2..mmGmmmmmmmmwgmm2..23..21..",
        ".......mgmm.mmm.mmrm22..23..22..",
        ".......mGm..m.m..m.m.22.23.22...",
        "..........mm..mm.....2223B322...",
        "..........mm.mm.......122221....",
        "..........bbbbb........1111.....",
        "..........bbbbb.................",
        "................................",
        "................................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&STEP), outlined_art(&STRIDE)]
}

/// Puskara, Sazkara's Bog witch (32x32): a hunched crone in a ragged plum
/// cloak patched and mottled with moss, a hump on her back, a sallow face
/// with a hooked nose and one red eye under a great crooked hat dripping
/// weed, and a crooked staff from whose hook a lantern hangs. In her second
/// frame the lantern flares and her hem sways.
pub fn bog_witch() -> Vec<Canvas> {
    const CHANTING: [&str; 32] = [
        ".....................bbb........",
        "....................bBb.........",
        "...................bBb..........",
        "..................bBBb...bbb....",
        ".................bBBBb..b..b....",
        "................bBBBBb.....b....",
        "...............bByyyBb...b.k....",
        "..............bBBBBBBBb..Bkvk...",
        ".........GgbbbbbbbbbbbbbgGvYv...",
        "..........GgG..gGGSSGgG..bkvk...",
        "................gSSSSS...B.k....",
        "...............gSrSSSSS..B......",
        ".........PPP...gSSSSSSSSSb......",
        ".......PPPppPP..gSkkSS..SB......",
        "......PPpppppppP.gSSS....B......",
        ".....PPpGgGGgpppPp.......b......",
        ".....PppgGGgGgppppPpPPp..B......",
        "....PppppppBBBppppp.pPff.B......",
        "....PpppppBBtBBppppp.....b......",
        "....PppppGBtBBBppppp.....B......",
        "....PpppppGBBBpppppp.....B......",
        "....PppGppppppppGpppp....b......",
        "....Ppppppppppppppppp....B......",
        "....PpppppGpppppppppp....B......",
        "....PppppppppGppppppp....b......",
        "....PppGpppppppppppGp....B......",
        "....pPpbpPppbpPpbpPpp....B......",
        "....p.p.p.pp.p.pp.p.p....b......",
        ".........................B......",
        ".........................B......",
        "................................",
        "................................",
    ];
    const FLARING: [&str; 32] = [
        ".....................bbb........",
        "....................bBb.........",
        "...................bBb..........",
        "..................bBBb...bbb....",
        ".................bBBBb..b..b....",
        "................bBBBBb.....b....",
        "...............bByyyBb...bvkv...",
        "..............bBBBBBBBb..BkYk...",
        ".........GgbbbbbbbbbbbbbgGYwY...",
        "..........GgG..gGGSSGgG..bkYk...",
        "................gSSSSS...Bvkv...",
        "...............gSrSSSSS..B......",
        ".........PPP...gSSSSSSSSSb......",
        ".......PPPppPP..gSkkSS..SB......",
        "......PPpppppppP.gSSS....B......",
        ".....PPpGgGGgpppPp.......b......",
        ".....PppgGGgGgppppPpPPp..B......",
        "....PppppppBBBppppp.pPff.B......",
        "....PpppppBBtBBppppp.....b......",
        "....PppppGBtBBBppppp.....B......",
        "....PpppppGBBBpppppp.....B......",
        "....PppGppppppppGpppp....b......",
        "....Ppppppppppppppppp....B......",
        "....PpppppGpppppppppp....B......",
        "....PppppppppGppppppp....b......",
        "....PppGpppppppppppGp....B......",
        "....pPpbpPppbpPpbpPpp....B......",
        ".....p.p.pp.p.pp.p.p.....b......",
        ".........................B......",
        ".........................B......",
        "................................",
        "................................",
    ];
    vec![outlined_art(&CHANTING), outlined_art(&FLARING)]
}

/// Emsana, Sazkara's Leech mother (32x32): a bloated ringed leech coiled
/// in a mound, red on her underside, her neck reared high to a great round
/// mouth facing the hero, rings of teeth round a red throat, and two of
/// her brood clinging to her coils. She swells and her mouth gapes wider
/// in her second frame, as a third of her brood climbs on.
pub fn leech_mother() -> Vec<Canvas> {
    const RESTING: [&str; 32] = [
        "................mmmmmm..........",
        "..............mmpPPPPpmm........",
        ".............mpPwkwkwkPpm.......",
        ".............mPwkkkkkkwPm.......",
        "............mpkkkrrrrkkkpm......",
        "............mPwkrRRRRrkwPm......",
        "............mPkkrRmmRrkkPm......",
        "............mPwkrRRRRrkwPm......",
        "............mpkkkrrrrkkkpm......",
        ".............mPwkkkkkkwPm.......",
        ".............mpPwkwkwkPpm.......",
        "..............mmpPPPPpmm........",
        "..............mkmmmmmm..........",
        "..............mpPPPPpm..........",
        "..............mpPPPPpm..........",
        "..............mkkkkkkm..........",
        "..............mpPPPPpm..........",
        "....pp........mpPPPPpm..........",
        "...pPPp...mmmmmRRRRRRmm.........",
        "...mppm.mmpPPPmRrRRrRpm.........",
        "......mmpPPkPPPkPPPkPpmm........",
        "....mmpPPPkPPPkPPPkPPPPpmpp.....",
        "...mpPPPPkPPPkPPPPkPPPkPpPp.....",
        "..mpPPkPPkPPPkPPPPkPPPkPmpmm....",
        "..mpPPkPPkPPPkPPPPkPPPkPPpm.....",
        "..mpPPkPPPkPPPkPPkPPPkPPPpm.....",
        "...mRRkRRRRkRRRRkRRRRkRRRm......",
        "....mrRrrRrrRrrRrrRrrRrRm.......",
        "......mmmmmmmmmmmmmmmmmm........",
        "................................",
        "................................",
        "................................",
    ];
    const SWELLING: [&str; 32] = [
        "...............mmmmmmmm.........",
        ".............mmpwkwkwkpmm.......",
        ".............mpwkkkkkkwpm.......",
        "............mpwkkrrrrkkwpm......",
        "............mpkkrRRRRrkkpm......",
        "............mwkrRRmmRRrkwm......",
        "............mkkrRmkkmRrkkm......",
        "............mwkrRRmmRRrkwm......",
        "............mpkkrRRRRrkkpm......",
        "............mpwkkrrrrkkwpm......",
        ".............mpwkkkkkkwpm.......",
        ".............mmpwkwkwkpmm.......",
        "..............mmmmmmmmm.........",
        "..............mpPPPPpm..........",
        "..............mpPPPPpm..........",
        "..............mkkkkkkm..........",
        "...pp.........mpPPPPpm..........",
        "..pPPp........mpPPPPpm..........",
        "...pPPp...mmmmmRRRRRRmm.........",
        "...mppm.mmpPPPmRrRRrRpm.........",
        "......mmpPPkPPPkPPPkPpmm........",
        "....mmpPPPkPPPkPPPkPPPPpmpp.....",
        "...mpPPPPkPPPkPPPPkPPPkPpPp.....",
        "..mpPPkPPkPPPkPPPPkPPPkPmpmm....",
        "..mpPPkPPkPPPkPPPPkPPPkPPpm.....",
        "..mpPPkPPPkPPPkPPkPPPkPPPpm.....",
        "...mRRkRRRRkRRRRkRRRRkRRRm......",
        "....mrRrrRrrRrrRrrRrrRrRm.......",
        "......mmmmmmmmmmmmmmmmmm........",
        "................................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&RESTING), outlined_art(&SWELLING)]
}

/// Lays rows of art over one another: the rows of `over` that are given
/// replace those of `base` from row `from` on.
fn with_rows<'a>(base: &[&'a str], from: usize, over: &[&'a str]) -> Vec<&'a str> {
    let mut rows = base.to_vec();
    rows[from..from + over.len()].copy_from_slice(over);
    rows
}

/// Kumsar's scarab: a tiny beetle with a sky-blue sheen on its navy shell
/// and a gold head, scuttling right.
pub fn scarab() -> Vec<Canvas> {
    const BODY: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....nnnnn......",
        "....nUuuunny....",
        "...nUuuuunnny...",
        "...nuuuunnnnyk..",
        "....nnnnnnnn....",
        "....k.k..k.k....",
        "...k..k..k..k...",
        "................",
        "................",
    ];
    let scuttle = with_rows(&BODY, 12, &["...k.k..k.k.....", "....k..k..k.k..."]);
    vec![outlined_art(&BODY), outlined_art(&scuttle)]
}

/// Kumsar's mummy archer: a figure in cream wrappings with glowing gold
/// eyes and a bow, which it draws in its second frame.
pub fn mummy_archer() -> Vec<Canvas> {
    const REST: [&str; 16] = [
        "................",
        "......YYY.......",
        ".....YwwwY......",
        ".....wyYyw......",
        ".....YwwwY......",
        "......sYs....B..",
        "....YwYYwYYYYwB.",
        "...Yw.YwsY...wB.",
        "...s..wYYw...wB.",
        "......YsYY...B..",
        "......wYwY......",
        "......Ys.Yw.....",
        ".....Yw..sY.....",
        ".....ss..ss.....",
        "................",
        "................",
    ];
    let drawn = with_rows(
        &REST,
        5,
        &[
            "......sYs...BB..",
            "....YwYYwY.w..B.",
            "...Yw.YwsYYYYwB.",
            "...s..wYYw.w..B.",
            "......YsYY..BB..",
            "......wYwY......",
            "......Ys.Yw.....",
            "......Yw.sY.....",
            "......ss.ss.....",
        ],
    );
    vec![outlined_art(&REST), outlined_art(&drawn)]
}

/// Kumsar's dune scorpion: an orange scorpion scuttling right, its tail
/// arched over its back with a venom-green sting.
pub fn dune_scorpion() -> Vec<Canvas> {
    const POISED: [&str; 16] = [
        "................",
        "................",
        "......OOO.......",
        ".....O...Ov.....",
        ".....O....vv....",
        ".....O..........",
        ".....OO.........",
        "......OO........",
        ".......OOOOO.rr.",
        "......ORRRRROr..",
        ".....ORrRrRrROk.",
        "......OOOOOOOrr.",
        "......m.m.m.m...",
        ".....m.m.m.m....",
        "................",
        "................",
    ];
    let striking = with_rows(
        &POISED,
        2,
        &["......OOO.......", ".....O...O......", ".....O....Ov....", ".....O.....v...."],
    );
    let striking = with_rows(&striking, 12, &[".....m.m.m.m....", "......m.m.m.m..."]);
    vec![outlined_art(&POISED), outlined_art(&striking)]
}

/// Kumsar's sand wurm above ground (20x20): a ringed brown worm reared up
/// out of a splash of sand, its round maw open and toothed. It sways.
pub fn sand_wurm() -> Vec<Canvas> {
    const REARED: [&str; 20] = [
        "....................",
        "....................",
        "......w.w.w.w.......",
        ".....bmmmmmmmb......",
        ".....BwmmmmmwB......",
        ".....tBmmmmmBb......",
        "......tBBBBBb.......",
        "......tBBBBBb.......",
        "......bbbbbbb.......",
        ".......tBBBBb.......",
        ".......tBBBBb.......",
        ".......bbbbbb.......",
        "......tBBBBBb.......",
        "......tBBBBBb.......",
        "......bbbbbbb.......",
        ".....tBBBBBBBb......",
        "...ssStBBBBBBbSss...",
        "..sSSSSsssssssSSSs..",
        ".sSSsssSSSSSSsssSSs.",
        "....................",
    ];
    // Swaying: the upper body leans one pixel to the right.
    let swayed: Vec<String> = REARED
        .iter()
        .enumerate()
        .map(|(y, row)| if y < 12 { format!(".{}", &row[..row.len() - 1]) } else { row.to_string() })
        .collect();
    let swayed: Vec<&str> = swayed.iter().map(String::as_str).collect();
    vec![outlined_art(&REARED), outlined_art(&swayed)]
}

/// The mound a burrowed sand wurm pushes along under the ground (20x20,
/// at the bottom): a hump of sand whose grains shift as it goes.
pub fn sand_mound() -> Vec<Canvas> {
    let empty = "....................";
    let mound = |hump: [&'static str; 6]| {
        let rows: Vec<&str> = std::iter::repeat_n(empty, 13).chain(hump).chain([empty]).collect();
        outlined_art(&rows)
    };
    vec![
        mound([
            ".........ss.........",
            ".......sSSSSs.......",
            "......sSSStSSs......",
            ".....sSStSSSSts.....",
            "....ssSSSSSSSSss....",
            "...stsssssssssstss..",
        ]),
        mound([
            "........s.s.........",
            ".......sSSSSs.......",
            "......sStSSSSs......",
            ".....sSSSStSSSs.....",
            "....ssSSSSSSSSss....",
            "..ststssssssssstss..",
        ]),
    ]
}

/// Sazkara's bog toad: a squat, warty olive toad with a venom-yellow
/// throat, facing right. In its second frame its throat swells and it
/// spits.
pub fn bog_toad() -> Vec<Canvas> {
    const SITTING: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "........GGGG....",
        ".......GLGGkG...",
        "......GGhGGGGG..",
        ".....GhGLGGGGGG.",
        "....gGGGhGGGvvv.",
        "....gGhGGGLGvvv.",
        "...ggGGGGGGGvv..",
        "...gLg.ggg.gGg..",
        "..gGG.......GG..",
        "................",
    ];
    let spitting = with_rows(
        &SITTING,
        9,
        &["....gGhGLGGGGGkv", "....gGGGhGGGvvvv", "....gGhGGGLvvvv.", "...ggGGGGGGGvvv."],
    );
    vec![outlined_art(&SITTING), outlined_art(&spitting)]
}

/// Sazkara's leech: a dark plum worm with a red belly and a round,
/// toothed mouth, inching right: stretched out, then bunched up.
pub fn leech() -> Vec<Canvas> {
    let empty = "................";
    let leech = |body: &[&'static str]| {
        let rows: Vec<&str> = std::iter::repeat_n(empty, 14 - body.len())
            .chain(body.iter().copied())
            .chain([empty, empty])
            .collect();
        outlined_art(&rows)
    };
    vec![
        leech(&["....ppmmmpp.....", "..pPpmmmmmmpkr..", "..ppmmmmmmmmrR..", "...rrrrrrrrrr..."]),
        leech(&[
            "......pPpp......",
            ".....pPmmmp.....",
            "....pmmmmmmpkr..",
            "....pmmmmmmmrR..",
            ".....rrrrrrrr...",
        ]),
    ]
}

/// Sazkara's drowned knight (20x20): rusted plate hung with weed, a
/// visor glowing with cold light, and a great shield held before it on
/// its right. It trudges.
pub fn drowned_knight() -> Vec<Canvas> {
    const STANDING: [&str; 20] = [
        "....................",
        "......2222..........",
        ".....233332.........",
        ".....2kUk12.........",
        ".....211112.g.......",
        "......2112.gG.......",
        "....g12222114444....",
        "...gG1223321433B4...",
        "...g.122321143BB4...",
        ".....12232114B3B4...",
        ".....1222211433B4...",
        ".....g122114BBB34...",
        "......1221.4333B4...",
        "......11g1..4444....",
        "......2..2..........",
        ".....21..21.........",
        ".....11..11.........",
        "....111..111........",
        "....................",
        "....................",
    ];
    let trudging = with_rows(
        &STANDING,
        14,
        &["......2...2.........", "......21..21........", ".....11....11.......", "....111....111......"],
    );
    vec![outlined_art(&STANDING), outlined_art(&trudging)]
}

/// Sazkara's wisp: a cold flame with a white heart and two dark eyes,
/// trailing a wisp of blue; its tail flickers.
pub fn wisp() -> Vec<Canvas> {
    let flame = |tail: [&'static str; 3]| {
        let mut rows = vec![
            "................",
            "................",
            "................",
            "......iU........",
            ".....iIIU.......",
            "....UIwwIU......",
            "...UiwwwwiU.....",
            "...iIwkwkIi.....",
            "...UIwwwwIU.....",
            "....UiIIiU......",
        ];
        rows.extend(tail);
        rows.extend(["................", "................", "................"]);
        outlined_art(&rows)
    };
    vec![
        flame([".....UiiU.......", "......Uu........", ".......u........"]),
        flame([".....UiiU.......", ".....uU.........", "....u..........."]),
    ]
}

/// A wisp fading out or in: the same flame, barely there.
pub fn wisp_faded() -> Vec<Canvas> {
    wisp().iter().map(|frame| frame.with_alpha(70)).collect()
}

// --- Kulzar's monsters (#195) ---

/// Kulzar's magma slime: the woods' slime turned molten, a red body
/// glowing orange and gold at its heart, black plates of cooled crust
/// riding on it.
pub fn magma_slime() -> Vec<Canvas> {
    slime()
        .iter()
        .map(|frame| {
            let mut molten = frame
                .recolored(SKY, RED)
                .recolored(BLUE, MAROON)
                .recolored(NAVY, COAL)
                .recolored(ICE, ORANGE)
                .recolored(WHITE, GOLD);
            for y in 0..molten.height() as i32 {
                for x in 0..molten.width() as i32 {
                    if molten.get(x, y) == RED && (x * 3 + y * 5) % 7 == 0 {
                        molten.set(x, y, COAL);
                    }
                }
            }
            molten
        })
        .collect()
}

/// Kulzar's imp: a little red fire spirit with black horns, gold eyes,
/// bat wings and a barbed tail, beating its wings.
pub fn imp() -> Vec<Canvas> {
    const WINGS_UP: [&str; 16] = [
        "................",
        "....k......k....",
        "....mk....km....",
        ".....rrrrrr.....",
        "mm..rRyrryRr..mm",
        "mmm.rrrrrrrr.mmm",
        ".mmmrRkkkkRrmmm.",
        "..mmrrrrrrrrmm..",
        "....rrRRRRrr....",
        ".....rrrrrr.....",
        ".....rr..rr..m..",
        "....rr....rr.m..",
        "............mm..",
        "................",
        "................",
        "................",
    ];
    let wings_down = with_rows(
        &WINGS_UP,
        4,
        &[
            "....rRyrryRr....",
            "....rrrrrrrr....",
            "..mmrRkkkkRrmm..",
            ".mmmrrrrrrrrmmm.",
            "mmm.rrRRRRrr.mmm",
            "mm...rrrrrr...mm",
        ],
    );
    vec![outlined_art(&WINGS_UP), outlined_art(&wings_down)]
}

/// An imp blinking away or back: the same imp, barely there.
pub fn imp_faded() -> Vec<Canvas> {
    imp().iter().map(|frame| frame.with_alpha(70)).collect()
}

/// Kulzar's obsidian golem (20x20): a hulk of black volcanic glass with a
/// violet sheen on its planes, a molten core and burning eyes. It stomps.
pub fn obsidian_golem() -> Vec<Canvas> {
    const STANDING: [&str; 20] = [
        "....................",
        "....................",
        "......111111........",
        ".....1pkkkkpk.......",
        ".....1kOkkOkk.......",
        "....11kkkkkkkk......",
        "..111pkkOOkkpkkk....",
        ".11pkkkkOykkkpkkk...",
        ".1pkk.1kOOkk.kkpk...",
        ".1kk..1kkkkk..kkk...",
        ".1Ok..1pkkpk..kOk...",
        "..k...1kkkkk...k....",
        "......1kk.kkk.......",
        ".....1kk...1kk......",
        ".....1Pk...1Pk......",
        "....11kk...11kk.....",
        "....................",
        "....................",
        "....................",
        "....................",
    ];
    let stomping = with_rows(
        &STANDING,
        12,
        &["......1kk..kkk......", "......1kk...1kk.....", ".....1Pk.....1Pk....", "....11kk.....11kk..."],
    );
    vec![outlined_art(&STANDING), outlined_art(&stomping)]
}

/// Kulzar's ash wraith: a grey shroud of ash with burning eyes, its
/// ragged tail trailing off into the wind; the tail flutters.
pub fn ash_wraith() -> Vec<Canvas> {
    const DRIFTING: [&str; 16] = [
        "................",
        "................",
        "......2222......",
        ".....233332.....",
        "....23333332....",
        "....2O3333O2....",
        "....23333332....",
        "...2233113322...",
        "..2.23333332.2..",
        ".2..23333332..2.",
        "....22333322....",
        ".....223322.....",
        "......2332......",
        ".......22.......",
        "........2.......",
        "................",
    ];
    let fluttering = with_rows(
        &DRIFTING,
        11,
        &[".....223322.....", ".....2332.......", "....22..........", "...2............"],
    );
    vec![outlined_art(&DRIFTING), outlined_art(&fluttering)]
}
