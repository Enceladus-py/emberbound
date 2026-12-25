//! The lesser monsters of the valley.

use crate::canvas::Canvas;
use crate::palette::{BLUE, COAL, GOLD, ICE, MAROON, NAVY, ORANGE, RED, SKY, WHITE, outlined_art};

/// The woods' slime: a glossy sky-blue blob with a scowl and a fanged
/// little maw, rising tall on its first frame and squashing flat on its
/// second as it hops.
pub fn slime() -> Vec<Canvas> {
    const TALL: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        ".......U........",
        "......UUu.......",
        ".....UwiUUu.....",
        "....UwiUUUUu....",
        "...UUiUUUUUUu...",
        "...UkUUUUUkUu...",
        "...UUkkUUkkUuu..",
        "...UUUUUUUUUuu..",
        "..UUUUnnnnUUuun.",
        "..uUUUnwwnUuunn.",
        "...uunnnnnnnnn..",
        "................",
    ];
    const SQUASHED: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".......UU.......",
        "....UUUUUUUu....",
        "..UUwiUUUUUUUu..",
        "..UwiUUUUUUUUuu.",
        ".UUkUUUUUUUkUuu.",
        ".UUUkkUUUUkkUuun",
        ".UUUUUnnnnUUUuun",
        ".uUUUUnwwnUUuunn",
        "..uunnnnnnnnnnn.",
        "................",
    ];
    vec![outlined_art(&TALL), outlined_art(&SQUASHED)]
}

/// The dusk bat: a brown, big-eared bat with gold eyes and bared fangs,
/// its maroon wings ribbed with dark finger bones. Its wings beat: raised
/// in a V, then swept down and out.
pub fn bat() -> Vec<Canvas> {
    bat_rows().iter().map(|rows| outlined_art(rows)).collect()
}

/// The dusk bat's two frames, before they are coloured and outlined.
fn bat_rows() -> [[&'static str; 16]; 2] {
    [
        [
            "................",
            ".b............b.",
            ".bb..........bb.",
            ".bmb.B....B.bmb.",
            ".bmmbBB..BBbmmb.",
            ".bpmmBBBBBBmmpb.",
            "..bpmByBByBmpb..",
            "..bpmBBkkBBmpb..",
            "..b.pBBwwBBp.b..",
            "......bBBb......",
            "......bBBb......",
            "......b..b......",
            "................",
            "................",
            "................",
            "................",
        ],
        [
            "................",
            "................",
            "................",
            ".....B....B.....",
            ".....BB..BB.....",
            ".....BBBBBB.....",
            "...bbByBByBbb...",
            "..bmmBBkkBBmmb..",
            ".bmmmBBwwBBmmmb.",
            ".bpmpbBBBBbpmpb.",
            ".bp.p.bBBb.p.pb.",
            ".b....b..b....b.",
            ".b............b.",
            "................",
            "................",
            "................",
        ],
    ]
}

/// The woods' goblin, facing right (drawn in greens, worn in violet): a
/// big head with long ears sticking out to the sides, gold eyes and a
/// toothy grin, a hide tunic and a spear held upright. Two walking frames:
/// a stride, then its feet pass as the spear bobs.
pub fn goblin() -> Vec<Canvas> {
    const STRIDE: [&str; 16] = [
        "..............4.",
        ".............434",
        "..............3.",
        "L....GGGG.....b.",
        "LL..GLLLLG....b.",
        ".LLGLLLLLLGLL.b.",
        "..GLLyLLLyLL..b.",
        "..GLLLLLLLLG..b.",
        "...GLwkwkLG..fb.",
        "....GGGGGG..f.b.",
        "...bBBtBBBbff.b.",
        "..fbBtBBtBb...b.",
        "..f.bBtBBb....b.",
        "....GG..GG....b.",
        "...GG....GG.....",
        "..bb......bb....",
    ];
    const PASSING: [&str; 16] = [
        "................",
        "..............4.",
        ".............434",
        "L....GGGG.....3.",
        "LL..GLLLLG....b.",
        ".LLGLLLLLLGLL.b.",
        "..GLLyLLLyLL..b.",
        "..GLLLLLLLLG..b.",
        "...GLwkwkLG..fb.",
        "....GGGGGG..f.b.",
        "...bBBtBBBbff.b.",
        "..fbBtBBtBb...b.",
        "..f.bBtBBb....b.",
        ".....GGGG.....b.",
        ".....GGGG.......",
        "....bb..bb......",
    ];
    vec![outlined_art(&STRIDE), outlined_art(&PASSING)]
}

/// The woods' wyrmling, facing right (drawn in greens, worn in teal): a
/// young dragon low on its legs, a gold horn, a pale jaw and a little wing
/// on its back that beats as it trots.
pub fn wyrmling() -> Vec<Canvas> {
    const WING_DOWN: [&str; 16] = [
        "................",
        "................",
        "................",
        "......g.........",
        ".....gLg....y...",
        "....gLLLg..yGG..",
        "...gLLlLLgGGGGG.",
        ".L..ggggGGGwoGGg",
        ".LG.y.y.GGGGGGGG",
        ".GGyGGGGGGGGwYwY",
        "..GGGGGGGGGGYY..",
        "..gGGGGGGGGYYY..",
        "...gGGggGGGY....",
        "...gG....gG.....",
        "...yy....yy.....",
        "................",
    ];
    const WING_UP: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "....ggg.....y...",
        "...gLLLgg..yGG..",
        "..gLLlLLLgGGGGG.",
        ".L.gggggGGGwoGGg",
        ".LG.y.y.GGGGGGGG",
        ".gGyGGGGGGGGwYwY",
        "..GGGGGGGGGGYY..",
        "..gGGGGGGGGYYY..",
        "...gGGggGGGY....",
        "..gG......gG....",
        "..yy......yy....",
        "................",
    ];
    vec![outlined_art(&WING_DOWN), outlined_art(&WING_UP)]
}

// --- Buzkar's monsters (#191) ---

/// A slime of packed ice, sky blue under a frosted crown, with shards of
/// ice jutting from its top and back and a sleepy scowl; it hops, tall
/// then squashed.
pub fn frost_slime() -> Vec<Canvas> {
    const TALL: [&str; 16] = [
        "................",
        "................",
        ".......w........",
        "......wI....w...",
        "......Ii...wI...",
        "..w...Iu..Iiu...",
        "..Iw.iiiiiiiU...",
        "...IiIiiiiiiUU..",
        "...iiwiiiiiiiUU.",
        "..UiiniiiiniiUU.",
        "..UiinniinniUUu.",
        "..UiiiiiiiiiUUu.",
        "..UUiiiiiiiUUuu.",
        "...uUUUUUUUUuun.",
        "....uunnnnnnnn..",
        "................",
    ];
    const SQUASHED: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        ".......w....w...",
        "......wI...wI...",
        ".w....Ii..Iiu...",
        ".Iw.iiiuiiiiiU..",
        "..IiIiiiiiiiiUU.",
        ".UiiwiiiiiiiiiUU",
        ".UiinniiiinniiUu",
        ".UiiiniiiiniiUUu",
        ".UUiiiiiiiiiUUuu",
        "..uUUUUUUUUUUuun",
        "...uunnnnnnnnnn.",
        "................",
    ];
    vec![outlined_art(&TALL), outlined_art(&SQUASHED)]
}

/// The dusk bat in Buzkar's colours: blue fur and navy bones, sky-blue
/// wings and frost-white eyes, dark enough to stand out on the snow.
pub fn ice_bat() -> Vec<Canvas> {
    let recolour = |c: char| match c {
        'B' => 'u',
        'b' | 'k' => 'n',
        'm' => 'U',
        'p' => 'u',
        'y' => 'I',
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

/// A grey snow wolf trotting right, head low: pricked ears, an ice-blue
/// eye, a pale ruff and belly, a bushy tail held up behind. Its legs
/// reach out, then pass under it.
pub fn snow_wolf() -> Vec<Canvas> {
    snow_wolf_rows().iter().map(|rows| outlined_art(rows)).collect()
}

/// The snow wolf's two frames, before they are coloured and outlined.
pub(super) fn snow_wolf_rows() -> [[&'static str; 16]; 2] {
    const REACHING: [&str; 16] = [
        "................",
        "................",
        "................",
        "...........1.1..",
        "..........12121.",
        "..........123331",
        ".1.......12wU33k",
        ".21.....1233wwwk",
        ".2311222333www..",
        "..23333333332w..",
        "...2333333332w..",
        "...12wwwww222...",
        "...12.1...12.1..",
        "...1..1....1..1.",
        "..kk.kk...kk.kk.",
        "................",
    ];
    const PASSING: [&str; 16] = [
        "................",
        "................",
        "................",
        "...........1.1..",
        "..........12121.",
        ".1........123331",
        ".21......12wU33k",
        ".231....1233wwwk",
        "..2311223333ww..",
        "...2333333332w..",
        "...2333333332w..",
        "...12wwwww222...",
        "....2.1...12.2..",
        "...1...1..1...1.",
        "..kk...kk.kk..kk",
        "................",
    ];
    [REACHING, PASSING]
}

/// Buzkar's yeti (20x20): a grey-furred brute with short cream horns, a
/// pale icy face with a roaring mouth and tusks, long arms ending in
/// frosted fists. It strides, swinging one arm up as it goes.
pub fn yeti() -> Vec<Canvas> {
    const STANDING: [&str; 20] = [
        "....................",
        "......Y......Y......",
        "......SY....YS......",
        ".......3wwww3.......",
        "......3wwwwww3......",
        ".....3wiiiiiiw3.....",
        ".....3ikiiiiki3.....",
        ".....3iiiiiiii3.....",
        "....33iwkkkkwi33....",
        "...3ww3iiiiii3ww3...",
        "..3www33wwww33www3..",
        "..3w333333333333w3..",
        ".3w33.33444433.33w3.",
        ".3w3..34444443..3w3.",
        ".i3i..34444443..i3i.",
        ".iii..33444433..iii.",
        "......3333333.......",
        "......33...33.......",
        ".....233...332......",
        ".....111...111......",
    ];
    const STRIDING: [&str; 20] = [
        "....................",
        "......Y......Y......",
        "......SY....YS......",
        ".......3wwww3.......",
        "......3wwwwww3......",
        ".....3wiiiiiiw3.....",
        ".....3ikiiiiki3.....",
        ".....3iiiiiiii3.....",
        "....33iwkkkkwi33....",
        "...3ww3iiiiii3ww3...",
        "..3www33wwww33www3..",
        ".3w3333333333333w3..",
        ".3w3..33444433.33w3.",
        ".i3i..34444443..3w3.",
        ".iii..34444443..i3i.",
        "......33444433..iii.",
        "......3333333.......",
        ".....233...33.......",
        "....111....332......",
        "...........111......",
    ];
    vec![outlined_art(&STANDING), outlined_art(&STRIDING)]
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

/// Kumsar's scarab: a small beetle facing right, its domed navy shell
/// catching a sky-blue sheen above a gold rim, a dark head with a red eye
/// and a curved gold horn. Its six legs scuttle, the pairs alternating.
pub fn scarab() -> Vec<Canvas> {
    const BODY: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "......nnnn......",
        "....nnuUUun.....",
        "...nuUiUuuun.y..",
        "...nuUuuuunkkyy.",
        "..nnuuuuunnkrk..",
        "...nyyyyyynkk...",
        "...k..k..k..k...",
        "..k...k...k..k..",
        "................",
    ];
    let scuttle = with_rows(&BODY, 13, &["....k.k..k.k....", "....k..kk..k...."]);
    vec![outlined_art(&BODY), outlined_art(&scuttle)]
}

/// Kumsar's mummy archer: a stiff figure bound in pale wrappings with
/// dark gaps between them, a navy and gold headdress over glowing eye
/// sockets, a gold collar, and a bow at its side, which it draws to its
/// cheek with an arrow nocked in its second frame.
pub fn mummy_archer() -> Vec<Canvas> {
    const REST: [&str; 16] = [
        "................",
        "......nnn.......",
        ".....nyyyn......",
        ".....wbvbvw..B..",
        ".....SwSwS...wB.",
        "......BwB....w.B",
        "....yyyyyyy..w.B",
        "...wSwBwSwS..w.B",
        "...S.BwSwBSSSS.B",
        "...w.wSwBw...w.B",
        "......SwBS...wB.",
        "......wB.wS..B..",
        ".....SB..BS.....",
        ".....bb..bb.....",
        "................",
        "................",
    ];
    const DRAWN: [&str; 16] = [
        "................",
        "......nnn.......",
        ".....nyyyn......",
        ".....wbvbvw..B..",
        ".....SwSwS....BB",
        "......BwB...w..B",
        "....yyyyyyy..w.B",
        "...wSwBwSwSSS..B",
        "...S.BwSwB.Ywwww",
        "...w.wSwBw.S...B",
        "......SwBS...w.B",
        "......wB.wS.w.BB",
        "......SB.BS...B.",
        "......bb.bb.....",
        "................",
        "................",
    ];
    vec![outlined_art(&REST), outlined_art(&DRAWN)]
}

/// Kumsar's dune scorpion: an orange scorpion scuttling right, its thick
/// tail arched over its back to a venom-green sting and a coral pincer
/// held forward, which opens as the tail draws back in its second frame.
pub fn dune_scorpion() -> Vec<Canvas> {
    const POISED: [&str; 16] = [
        "................",
        "................",
        ".....OOOO.......",
        "....OrrrOO......",
        "....Or..OvO.....",
        "....Or...vv.....",
        "....Or..........",
        ".....OO.........",
        "......OOOOO..RO.",
        ".....ORrRrRORRk.",
        "....ORrRrRrRO...",
        ".....OOOOOOORRO.",
        ".....m.m.m.m.R..",
        "....m.m.m.m.....",
        "................",
        "................",
    ];
    const STRIKING: [&str; 16] = [
        "................",
        "................",
        "................",
        ".....OOOO.......",
        "....OrrrOO......",
        "....Or..OOv.....",
        "....Or...vv.....",
        ".....OO.........",
        "......OOOOO.RO..",
        ".....ORrRrRORRRk",
        "....ORrRrRrRO...",
        ".....OOOOOOORRRO",
        "......m.m.m.m...",
        ".....m.m.m.m....",
        "................",
        "................",
    ];
    vec![outlined_art(&POISED), outlined_art(&STRIKING)]
}

/// Kumsar's sand wurm above ground (20x20): a red worm armoured in rings
/// edged with cream, reared up out of a splash of sand, its round maw open
/// to the sky, ringed with teeth round a red throat. It sways: the upper
/// body leans one pixel to the right.
pub fn sand_wurm() -> Vec<Canvas> {
    const REARED: [&str; 20] = [
        "....................",
        ".......w.w.w........",
        "......mwkkkwm.......",
        ".....mwkrrrkwm......",
        ".....mkrRRrkkm......",
        ".....mwkrrrkwm......",
        "......mwkkkwm.......",
        "......YmmmmmY.......",
        "......mrrRrrm.......",
        "......mrRrrrm.......",
        ".......YmmmY........",
        ".......mrRrm........",
        ".......mRrrm........",
        "......YmmmmmY.......",
        "......mrrRrrm.......",
        ".....mrRrrrrrm......",
        "...ssSmrrrrrmmSss...",
        "..sSSSSsssssssSSSs..",
        ".sSSsssSSSSSSsssSSs.",
        "....................",
    ];
    const SWAYED: [&str; 20] = [
        "....................",
        "........w.w.w.......",
        ".......mwkkkwm......",
        "......mwkrrrkwm.....",
        "......mkrRRrkkm.....",
        "......mwkrrrkwm.....",
        ".......mwkkkwm......",
        ".......YmmmmmY......",
        ".......mrrRrrm......",
        ".......mrRrrrm......",
        "........YmmmY.......",
        "........mrRrm.......",
        ".......mRrrm........",
        "......YmmmmmY.......",
        "......mrrRrrm.......",
        ".....mrRrrrrrm......",
        "...ssSmrrrrrmmSss...",
        "..sSSSSsssssssSSSs..",
        ".sSSsssSSSSSSsssSSs.",
        "....................",
    ];
    vec![outlined_art(&REARED), outlined_art(&SWAYED)]
}

/// The mound a burrowed sand wurm pushes along under the ground (20x20,
/// at the bottom): a hump of churned sand, dark in its cracks, split by
/// the wurm's red back, its maroon rings and cream nubs showing. The
/// rings roll forward and the sand shifts as it goes.
pub fn sand_mound() -> Vec<Canvas> {
    let empty = "....................";
    let mound = |hump: [&'static str; 6]| {
        let rows: Vec<&str> = std::iter::repeat_n(empty, 13).chain(hump).chain([empty]).collect();
        outlined_art(&rows)
    };
    vec![
        mound([
            ".........Y..Y.......",
            ".......rRmrRmr......",
            "......trrmrrmrt.....",
            ".....tsSrmrrmSst....",
            "....tsSsstttsSsst...",
            "..ttstsBsttsBtsstt..",
        ]),
        mound([
            "........Y..Y........",
            ".......mrRmrRm......",
            "......tmrrmrrmt.....",
            ".....tsSmrrmrSst....",
            "....tsSsstttsSsst...",
            ".tsttstBsttsBtsts...",
        ]),
    ]
}

/// Sazkara's bog toad (drawn in greens, worn in magenta): a squat, warty
/// toad facing right, gold eyes bulging on top of its head, a wide dark
/// mouth and a venom-yellow throat, its haunches drawn up behind. In its
/// second frame its throat swells and it spits.
pub fn bog_toad() -> Vec<Canvas> {
    const SITTING: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        ".........gg.gg..",
        "........gLyggLyg",
        ".......gGGkGGGkg",
        ".....ggGhGGGGGGG",
        "....gGGLGGhGGGGg",
        "...gGhGGGGGGkkkk",
        "...gGGGLGhGvvvv.",
        "..gGhGGGGGGgvvg.",
        "..ggGg.ggg.GgG..",
        ".gLLg.....gL.Lg.",
        "................",
    ];
    const SPITTING: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        ".........gg.gg..",
        "........gLyggLyg",
        ".......gGGkGGGkg",
        ".....ggGhGGGGGGG",
        "....gGGLGGhGGGkv",
        "...gGhGGGGGGkkvv",
        "...gGGGLGhGvvvvv",
        "..gGhGGGGGvvvvv.",
        "..ggGg.ggggvvvg.",
        ".gLLg.....gL.Lg.",
        "................",
    ];
    vec![outlined_art(&SITTING), outlined_art(&SPITTING)]
}

/// Sazkara's leech, facing right: a ringed maroon worm with a row of
/// orange spots down its side, a coral belly and a dark sucker of a mouth
/// with a pale tooth. It inches along: stretched out flat, then looped up
/// in an arch.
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
        leech(&["...mmmmmmmmmmk..", "..mmOmmmOmmmOwk.", ".mrRrrrRrrrRrkk."]),
        leech(&[
            ".....mmmmmm.....",
            "....mmOmmmOmm...",
            "...mmRrrrrRrmk..",
            "..mOr......rOwk.",
            ".mrR........rkk.",
        ]),
    ]
}

/// Sazkara's drowned knight (20x20): a hunched husk of rusted plate,
/// barnacled and hung with weed, two cold lights in its visor, dragging
/// along a rusted anchor it holds upright beside it as a weapon. It
/// trudges, one heavy foot lifting.
pub fn drowned_knight() -> Vec<Canvas> {
    const STANDING: [&str; 20] = [
        "....................",
        "......2GG2..........",
        ".....Gg4432....3....",
        ".....gkUkU2...3.3...",
        ".....g3BB32....3....",
        ".....g2tt2...BBBBB..",
        "...G344B3322...3....",
        "..g4B4332tB2..13....",
        "..gB.2332Bt33313....",
        "..2t.23S32B2...3....",
        "..S..2btb2t2...3....",
        ".....233332....3....",
        ".....23..32....3....",
        ".....2B..2B....3....",
        "....23B..23B3..3..3.",
        "....2b...2b..3.3.3..",
        "...22b..22b...333...",
        "....................",
        "....................",
        "....................",
    ];
    let trudging = with_rows(
        &STANDING,
        13,
        &["....2B...2B....3....", "...23B...23B3..3..3.", "...2b....2bb.3.3.3..", "..22b.........333..."],
    );
    vec![outlined_art(&STANDING), outlined_art(&trudging)]
}

/// Sazkara's wisp: a cold blue flame with a white-hot heart and two dark
/// eyes, its tip licking up and its tail trailing below; tip and tail
/// sway from one side to the other as it flickers.
pub fn wisp() -> Vec<Canvas> {
    const LEANING_RIGHT: [&str; 16] = [
        "................",
        ".........U......",
        "........Ui......",
        ".......UiU......",
        ".....UUiIU......",
        "....UiIwIiU.....",
        "...UiIwwwIiU....",
        "...UIwwwwwIU....",
        "...iwkwwkwIi....",
        "...UIwwwwwIU....",
        "....UIwwwIU.....",
        ".....UiIiU......",
        "......UiU.......",
        ".......uU.......",
        "........u.......",
        "................",
    ];
    const LEANING_LEFT: [&str; 16] = [
        "................",
        "......U.........",
        "......iU........",
        "......UiU.......",
        "......UIiUU.....",
        "....UiIwIiU.....",
        "...UiIwwwIiU....",
        "...UIwwwwwIU....",
        "...iwkwwkwIi....",
        "...UIwwwwwIU....",
        "....UIwwwIU.....",
        ".....UiIiU......",
        "......UiU.......",
        "......Uu........",
        ".....u..........",
        "................",
    ];
    vec![outlined_art(&LEANING_RIGHT), outlined_art(&LEANING_LEFT)]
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

/// Kulzar's imp: a little red devil facing the hero, bone horns curling
/// up from a big head, gold eyes and a fanged grin, a coral belly, claws,
/// and a barbed tail flicked out to one side. Its plum bat wings, edged
/// in red, beat: raised high, then swept down.
pub fn imp() -> Vec<Canvas> {
    const WINGS_UP: [&str; 16] = [
        "................",
        "....Y......Y....",
        ".....Y....Y.....",
        ".r...YrrrrY...r.",
        ".rp.rrRrrRrr.pr.",
        ".rpp.ryrryr.ppr.",
        "..rpprwkkwrppr..",
        "...rpp.mrrm.ppr.",
        "...rprrRRrrpr...",
        "...p.rrRRrr.p...",
        "....k.mRRm.k....",
        "......mrrmm.....",
        "......r..r.m....",
        ".....kr..rkm.rR.",
        "............mR..",
        "................",
    ];
    const WINGS_DOWN: [&str; 16] = [
        "................",
        "....Y......Y....",
        ".....Y....Y.....",
        ".....YrrrrY.....",
        "....rrRrrRrr....",
        ".....ryrryr.....",
        ".....rwkkwr.....",
        "......mrrm......",
        "..rrrrrRRrrrrr..",
        ".rpp.rrRRrr.ppr.",
        ".rppk.mRRm.kppr.",
        ".rp...mrrmm..pr.",
        ".r....r..r.m..r.",
        ".....kr..rkm.rR.",
        "............mR..",
        "................",
    ];
    vec![outlined_art(&WINGS_UP), outlined_art(&WINGS_DOWN)]
}

/// An imp blinking away or back: the same imp, barely there.
pub fn imp_faded() -> Vec<Canvas> {
    imp().iter().map(|frame| frame.with_alpha(70)).collect()
}

/// Kulzar's obsidian golem (20x20): a hunched hulk of black volcanic
/// glass, its top planes catching the light, a violet sheen on its knees
/// and fists, a single burning eye and a molten crack down its chest. It
/// stomps, and its eye flares as its foot comes down.
pub fn obsidian_golem() -> Vec<Canvas> {
    const STANDING: [&str; 20] = [
        "....................",
        "....................",
        ".......233332.......",
        "......23333332......",
        "......1k1OO1k1......",
        "...22.11kyyk11.22...",
        "..2332211kk1122332..",
        "..2322111111112232..",
        ".21112k11O11k11112..",
        ".2111.k11yO1k.1112..",
        ".1P11.1k1O11k.11P1..",
        ".1111.11kkk11.1111..",
        "..kk..1111111..kk...",
        "......111..111......",
        ".....1111..1111.....",
        ".....1P1....1P1.....",
        "....11k1....11k1....",
        "....kkkk....kkkk....",
        "....................",
        "....................",
    ];
    const STOMPING: [&str; 20] = [
        "....................",
        "....................",
        ".......233332.......",
        "......23333332......",
        "......1k1yy1k1......",
        "...22.11kyyk11.22...",
        "..2332211kk1122332..",
        "..2322111111112232..",
        ".21112k11O11k11112..",
        ".2111.k11yO1k.1112..",
        ".1P11.1k1O11k.11P1..",
        ".1111.11kkk11.1111..",
        "..kk..1111111..kk...",
        "......111..111......",
        "......111..1111.....",
        "......1P1...11P1....",
        ".....11k1....11k1...",
        ".....kkkk.....kkkk..",
        "....................",
        "....................",
    ];
    vec![outlined_art(&STANDING), outlined_art(&STOMPING)]
}

/// Kulzar's ash wraith: a hooded shroud of grey ash facing the hero, a
/// black void under its hood with two ember eyes, bony claws held out
/// from its sleeves, and a hem that smoulders into ragged tatters tipped
/// with embers; the tatters stream one way, then the other.
pub fn ash_wraith() -> Vec<Canvas> {
    const DRIFTING: [&str; 16] = [
        "................",
        ".......22.......",
        "......2332......",
        ".....233332.....",
        "....23kkkk32....",
        "....3kOkkOk2....",
        "....2kkkkkk2....",
        "...223kkkk322...",
        "..2.23333332.2..",
        ".22.23333332.22.",
        ".44.22333322.44.",
        ".4..12333221..4.",
        "....2O2112O2....",
        "....2..2..2.....",
        "...O..O..O......",
        "................",
    ];
    let fluttering = with_rows(&DRIFTING, 13, &[".....2..2..2....", "......O..O..O..."]);
    vec![outlined_art(&DRIFTING), outlined_art(&fluttering)]
}
