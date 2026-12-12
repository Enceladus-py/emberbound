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

/// Bozbek, the Yeti chieftain (32x32): a hulking yeti crowned with ice
/// shards, red-eyed and tusked, a string of bone beads across its chest and
/// fists of ice. Two walking frames, one stride each way.
pub fn yeti_chieftain() -> Vec<Canvas> {
    // The left half of the body; the right is its mirror image.
    const HALF: [&str; 23] = [
        "..........u...U.",
        "..........Ui.iUi",
        "...........iIiiI",
        "..........33wwww",
        ".........3wwIIII",
        ".........wIIkkII",
        ".........wIkrkII",
        ".........wIIIIIk",
        ".........3wIIkwk",
        "......333wwwIwkk",
        ".....3wwwwIIIIwk",
        "....3wIIIIIIYIIY",
        "...3wIIII3wIIyYI",
        "...wII33.3wIIIII",
        "...wII3..3wIIIii",
        "...wII3..3wIIiii",
        "...wII3..3wIIiii",
        "...wIi3..3wIIIii",
        "..3iii3..3wIIIII",
        "..iiwii..3wwIIII",
        "..iiwii..33wwwww",
        "...iii....3wwII3",
        ".........3wIII3.",
    ];
    const STRIDE: [&str; 5] = [
        ".........3wIII3..3IIIw3.........",
        "........3wIII3....3IIw3.........",
        ".......33www3.....3ww33.........",
        ".......iiiiii.....iiiii.........",
        "................................",
    ];
    let body: Vec<String> =
        HALF.iter().map(|half| format!("{half}{}", half.chars().rev().collect::<String>())).collect();
    [false, true]
        .into_iter()
        .map(|mirrored| {
            let blank = ".".repeat(32);
            let legs =
                STRIDE.iter().map(|row| if mirrored { row.chars().rev().collect() } else { row.to_string() });
            let rows: Vec<String> = std::iter::repeat_n(blank.clone(), 3)
                .chain(body.iter().cloned())
                .chain(legs)
                .chain(std::iter::once(blank))
                .collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            outlined_art(&rows)
        })
        .collect()
}

/// Kamayaz, Buzkar's Frost shaman (32x32): an old shaman in a long blue
/// robe striped with frost, a white beard, a snow wolf's pelt for a hood
/// (ears up, its eyes over the shaman's), a frame drum on the left arm and
/// a staff crowned with an ice crystal. In the second frame the crystal and
/// the shaman's eyes blaze and the drumhead shines, as the wolves are
/// called.
pub fn frost_shaman() -> Vec<Canvas> {
    const CALLING: [&str; 32] = [
        "................................",
        "................................",
        ".......................i........",
        "......................iIi.......",
        "..........2.....2.....iwi.......",
        "..........32...23....iIIii......",
        "..........23k3k32.....iii.......",
        ".........2wwwwwww2.....i........",
        "........23333333332....B........",
        "........23fffffff32....b........",
        "........23fUfffUf32....B........",
        "........23fffffff32....b........",
        ".........2ffkkkff2.....B........",
        ".......2w33wwwww3w32...b........",
        "......2w33w3www3w33w2..B........",
        "......233w33ww3w33w32..b........",
        "........nnuuuInuuun.uufB........",
        "..BBBB.unuuuuIuuuun...fb........",
        ".Bttttu.nuuunIuuunn....B........",
        ".BtrttBnuuunuIuunuun...b........",
        ".BttrtBnuunuuIunuuun...B........",
        ".BttttBnunuuuInuuuun...b........",
        "..BBBBnunuuuuIuuuunun..B........",
        "......nnuuuunIuuunuun..b........",
        "......nuuuunuIuunuuun..B........",
        ".....nuuuunuuIunuuuunn.b........",
        ".....nuuunuuuInuuuunun.B........",
        ".....nuunuuuuIuuuunuun.b........",
        "....IIIIIIIIIIIIIIIIIIIB........",
        ".....3.3.3.3.3.3.3.3.3.b........",
        "................................",
        "................................",
    ];
    const GLOWING: [&str; 32] = [
        ".......................U........",
        "................................",
        ".......................i........",
        ".....................IiIiI......",
        "..........2.....2...U.iwi.U.....",
        "..........32...23..U.iIIii.U....",
        "..........23k3k32....IiiiI......",
        ".........2wwwwwww2.....i........",
        "........23333333332....U........",
        "........23fffffff32....b........",
        "........23fwfffwf32....B........",
        "........23fffffff32....b........",
        ".........2ffkkkff2.....B........",
        ".......2w33wwwww3w32...b........",
        "......2w33w3www3w33w2..B........",
        "......233w33ww3w33w32..b........",
        "........nnuuuInuuun.uufB........",
        "..BBBB.unuuuuIuuuun...fb........",
        ".Bssssu.nuuunIuuunn....B........",
        ".BsrssBnuuunuIuunuun...b........",
        ".BssrsBnuunuuIunuuun...B........",
        ".BssssBnunuuuInuuuun...b........",
        "..BBBBnunuuuuIuuuunun..B........",
        "......nnuuuunIuuunuun..b........",
        "......nuuuunuIuunuuun..B........",
        ".....nuuuunuuIunuuuunn.b........",
        ".....nuuunuuuInuuuunun.B........",
        ".....nuunuuuuIuuuunuun.b........",
        "....iiiiiiiiiiiiiiiiiiiB........",
        "......3..3..3..3..3..3.b........",
        "................................",
        "................................",
    ];
    vec![outlined_art(&CALLING), outlined_art(&GLOWING)]
}

/// Bogbas, Sazkara's Drowned captain (32x32): a pale, weed-bearded
/// captain in a sodden navy coat and a tricorne, eyes glowing cold, a
/// cutlass hanging from one hand and a great round shield of planks before
/// him. Two walking frames; the shield bobs as he strides.
pub fn drowned_captain() -> Vec<Canvas> {
    const STEP: [&str; 32] = [
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
        "..........bbbbbbbb..............",
        ".........bBBBBBBBBb.............",
        ".......bbBBBByyBBBBbb...........",
        "......bbbbbbbbbbbbbbbb..........",
        ".........g3333333g..............",
        ".........g3Uk33Uk3..............",
        ".........g3333333g....1111......",
        ".........gG3kkk3Gg..11111111....",
        ".........GgGgGgGgG.11BbbBBb11...",
        "......12nnnnnnnnn211BgbbBBbb11..",
        ".....122nunnynnun11bBGgbBBbbB11.",
        "....112nnunnnnnun1bbBBbbBBbbBB1.",
        "...nn1nnnunnynnun1bbBB3333bbBB1.",
        "...nngnnnunnnnnun1bbBB3yy3bbBB1.",
        "...33gnnnunnynnun1bbBB3333bbBB1.",
        "..bYb.bbbbbbyybbb1bbBBbbBBbbBB1.",
        "..4...nnnnunnnnun11bBBbbBBbbB11.",
        "..4...gnnnunnnnunn11BBbbBBGg11..",
        ".4....nnnnnu..unnnn11BbbBBbG1...",
        ".43...gnnnnu..unnng.11111111....",
        "43.....nnnn....nnnn...1111......",
        "........222...222...............",
        "........111...111...............",
        "........bbb...bbb...............",
        ".......bbbb...bbbb..............",
        "................................",
        "................................",
    ];
    const STRIDE: [&str; 32] = [
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
        "..........bbbbbbbb..............",
        ".........bBBBBBBBBb.............",
        ".......bbBBBByyBBBBbb...........",
        "......bbbbbbbbbbbbbbbb..........",
        ".........g3333333g..............",
        ".........g3Uk33Uk3..............",
        ".........g3333333g..............",
        ".........gG3kkk3Gg....1111......",
        ".........GgGgGgGgG..11111111....",
        "......12nnnnnnnnn2111gbbBBb11...",
        ".....122nunnynnun211BGgbBBbb11..",
        "....112nnunnnnnun11bBBbbBBbbB11.",
        "...nn1nnnunnynnun1bbBBbbBBbbBB1.",
        "...nngnnnunnnnnun1bbBB3333bbBB1.",
        "...33gnnnunnynnun1bbBB3yy3bbBB1.",
        "..bYb.bbbbbbyybbb1bbBB3333bbBB1.",
        "..4...nnnnunnnnun1bbBBbbBBbbBB1.",
        "..4...gnnnunnnnun11bBBbbBBGgB11.",
        ".4....nnnnnu..unnn11BBbbBBbG11..",
        ".43...gnnnnu..unnng11BbbBBb11...",
        "43.....nnnn....nnnn.11111111....",
        ".......222.....222....1111......",
        "......111.......111.............",
        "......bbb.......bbb.............",
        ".....bbbb.......bbbb............",
        "................................",
        "................................",
    ];
    vec![outlined_art(&STEP), outlined_art(&STRIDE)]
}

/// Puskara, Sazkara's Bog witch (32x32): a hunched hag in a violet cloak
/// mottled with moss, a crooked hat of woven reeds, weed for hair and
/// venom-bright eyes, leaning on a crooked staff whose orb glows. In her
/// second frame the orb flares and her hem sways.
pub fn bog_witch() -> Vec<Canvas> {
    const CHANTING: [&str; 32] = [
        "................................",
        "................................",
        "................................",
        "................................",
        "................gg...LL.........",
        "...............gG...LvvL........",
        "..............gGg..LvwwvL.......",
        ".............gGhg..LvwvvL.......",
        "............gGhGg...LvvL........",
        "...........gGhGhGg...LL.........",
        "........ggggGGGGGgggb...........",
        "........ggphhhhhhp.bB...........",
        "........gGphvkhvkh..b...........",
        ".......gGgphhhhhhhh.B...........",
        ".......gGgpphkkkhp..B...........",
        ".......ggpppPPppp...b...........",
        "........ppPpPPpPpp..B...........",
        "........pPPpPPpPPp..B...........",
        ".......ppPPpPPpPPphhb...........",
        ".......pPPpgPPpgPp..B...........",
        ".......pPPpPPpPPpp..B...........",
        "......ppPPpPPgPPpp..b...........",
        "......pPPgpPPpPPgp..B...........",
        "......pPPpPPpPPpPp..B...........",
        ".....ppPPpPPpgPPpp..b...........",
        ".....pPgPpPPpPPpPp..B...........",
        ".....pPPpPPgpPPpPp..B...........",
        ".....g.pg.pg.gp.gp..b...........",
        "....................B...........",
        "....................B...........",
        "................................",
        "................................",
    ];
    let mut flaring = CHANTING.to_vec();
    flaring = with_rows(&flaring, 4, &["................gg.L.LL.L......."]);
    flaring = with_rows(&flaring, 7, &[".............gGhg..LvwwvL......."]);
    flaring = with_rows(&flaring, 9, &["...........gGhGhGg.L.LL.L......."]);
    flaring = with_rows(&flaring, 27, &[".....gp.gp.gp.g.pg..b..........."]);
    vec![outlined_art(&CHANTING), outlined_art(&flaring)]
}

/// Emsana, Sazkara's Leech mother (32x32): a bloated plum leech reared
/// up, ringed and speckled, with a red belly, her neck curving over to a
/// round toothed mouth on the right, and three of her brood clinging to
/// her flanks. She swells and her mouth gapes in her second frame.
pub fn leech_mother() -> Vec<Canvas> {
    const RESTING: [&str; 32] = [
        "................................",
        "................................",
        "................................",
        "................................",
        ".....................rrrr.......",
        "....................rwkkwr......",
        "...................rwkkkkwr.....",
        "...................rkkRRkkr.....",
        "....................rwkkwr......",
        ".....................rrrr.......",
        "....................pPmmp.......",
        "..................ppmmmmp.......",
        "............pppppmmmPmmp........",
        "..........ppppmmmmmmmmp.........",
        "........pppmmPmmmmmmppp.........",
        ".......ppmmmpppPpppmmmpp........",
        "......mmmmmmmmmmmmmmmmmmm.......",
        "......pmPpppppPPPppPppmmp.......",
        ".....ppmmpPpPPPPPPPppPmmpp......",
        "....PpRmpppPPPPPPPPPpppPmp......",
        ".....pmmpppPPPPPPPPPpppmmp......",
        "....mmmmmmmmmmmmmmmmmmmmmmm.....",
        ".....pmPppppppppppPppppmmp......",
        ".....pmmpPppppppppppPppmmp......",
        ".....ppmmppPppppppppppPmpRpp....",
        "......rRrrRrpPpppppRrrRrr.......",
        "......RrrRrrRrmmmrRrrRrrR.......",
        ".......rRrrRrrRrrRrrRrrR........",
        "........rrRrrRrrRrrRrrR.........",
        ".........pPRRrrRrrRrr...........",
        "............rrRrrRr.............",
        "................................",
    ];
    const SWELLING: [&str; 32] = [
        "................................",
        "................................",
        "................................",
        "................................",
        ".....................rrrr.......",
        "....................rkwwkr......",
        "...................rkkkkkkr.....",
        "...................rkkRRkkr.....",
        "....................rkwwkr......",
        ".....................rrrr.......",
        "....................pPmmp.......",
        "..................ppmmmmp.......",
        "...............ppmmmPmmp........",
        "..........ppppmmmmmmmmp.........",
        "........pppmmPmmmmmmppp.........",
        ".......ppmmmmppPppmmmmpp........",
        "......mmmmmmmmmmmmmmmmmmm.......",
        ".....ppmPppppppPpppPppmmpp......",
        ".....pmmppPpPPPPPPPppPpmmp......",
        "....PpRmpppPPPPPPPPPpppPmpp.....",
        "....ppmpppPPPPPPPPPPPpppmpp.....",
        "....mmmmmmmmmmmmmmmmmmmmmmm.....",
        "....ppmPppppppppppPpppppmpp.....",
        "....ppmmpPppppppppppPppmmpp.....",
        ".....pmmpppPppppppppppPmmRpp....",
        ".....rrRrrRrpPpppppRrrRrrR......",
        "......RrrRrrRrrRrrRrrRrrR.......",
        ".......rRrrRrrRrrRrrRrrR........",
        "........rrRrrRrrRrrRrrR.........",
        ".........pPRRrrRrrRrr...........",
        "...............r................",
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
