//! Taskurt's outfits (see [`crate::Outfit`]): each drawn by hand from all
//! eight sides over his own legs, grips and moves, so a skin turns, walks
//! and strikes exactly as he does and holds the same weapons and shield.

use super::{Cloth, Dress, Wear};
use crate::canvas::{Rgba, rgb};
use crate::palette::{FROST, ICE, PLUM, STEEL, STONE_LIGHT, VIOLET};

// --- Cave Bear -----------------------------------------------------------
//
// A brown bear's head worn over his helm: round ears, amber glass eyes, the
// snout over his brow and his bronze face plate in its jaws between the
// fangs. Bronze armour instead of steel, a bear-hide kilt, a heavy dark-
// brown fur cloak with a ragged hem, and a shield painted war-red with
// three pale claw marks torn through its rim.

const BEAR_LIGHT: Rgba = rgb(0x9c6238);
const BEAR: Rgba = rgb(0x70412a);
const BEAR_DARK: Rgba = rgb(0x43261b);
const MUZZLE: Rgba = rgb(0xd2a676);
const BRONZE_LIGHT: Rgba = rgb(0xf2bd5a);
const BRONZE: Rgba = rgb(0xc47a2a);
const BRONZE_DARK: Rgba = rgb(0x7a4418);
const FUR_LIGHT: Rgba = rgb(0x6a4030);
const FUR: Rgba = rgb(0x4a2c20);
const FUR_DEEP: Rgba = rgb(0x2e1b14);
const WAR_RED: Rgba = rgb(0x9c3426);

const BEAR_KEY: [(char, Rgba); 11] = [
    ('H', BEAR_LIGHT),
    ('N', BEAR),
    ('D', BEAR_DARK),
    ('M', MUZZLE),
    ('A', BRONZE_LIGHT),
    ('a', BRONZE),
    ('q', BRONZE_DARK),
    ('F', FUR_LIGHT),
    ('x', FUR),
    ('X', FUR_DEEP),
    ('e', WAR_RED),
];

const fn cloak(rows: &'static [&'static str], top: i32, front: bool) -> Cloth {
    Cloth { rows, top, front, give: 1.0 }
}

const BEAR_SOUTH: Dress = Dress {
    body: [
        "...HN.....ND....",
        "...HHHHHNNND....",
        "...HHXMMMXND....",
        "...NHwMXMwND....",
        "...NDAqqqaDD....",
        "...DNwaAawND....",
        "..AAaDNNNDaAq...",
        "..aqAAAaaaqaa...",
        "....aAAaaaq.a...",
        "....XXXAXXX.A...",
        "....FxFxFxX.....",
    ],
    cloths: &[cloak(
        &[
            "..xxxxxxxxxxX...",
            ".FxxxxxxxxxxxX..",
            ".FxxxxxxxxxxxX..",
            ".FxxxxxxxxxxxX..",
            ".FxxxxxxxxxxxX..",
            ".FxXxxxXxxxXxX..",
            ".x.X.x.X.x.X.X..",
        ],
        7,
        false,
    )],
};

const BEAR_SOUTH_EAST: Dress = Dress {
    body: [
        "....HN...ND.....",
        "...HHHHHHNND....",
        "...HHNHXHMMM....",
        "...NHNNHwMMMX...",
        "...NNNNDAqqa....",
        "...DNNNNwaAw....",
        "..AAaxDNNNDaq...",
        "..aqAAAaaaq.....",
        ".....aAAaaqqa...",
        ".....XXXXAXXA...",
        ".....FxFxFxX....",
    ],
    cloths: &[cloak(
        &[
            "..xxxxxxxxxX....",
            ".FxxxxxxxxxxX...",
            ".FxxxxxxxxxxX...",
            ".FxxxxxxxxxxX...",
            ".FxxxxxxxxxxX...",
            ".FxXxxxXxxxX....",
            ".x.X.x.X.x.X....",
        ],
        7,
        false,
    )],
};

const BEAR_EAST: Dress = Dress {
    body: [
        ".....HN.........",
        "...HHHHNN.......",
        "...HHHHNXHMM....",
        "...NHHNNHwMMX...",
        "...NNNNNDAq.....",
        "...DNNNNDwa.....",
        "...HNAAaaq......",
        "...NAAAaaq......",
        "....qAAaaq......",
        "....XXXXAX......",
        "....FxFxFx......",
    ],
    cloths: &[cloak(
        &[
            "...xx...........",
            "..FxxX..........",
            ".FxxxX..........",
            ".FxxxX..........",
            ".FxxxX..........",
            ".FxxxX..........",
            ".FxXx...........",
            ".x.X............",
        ],
        6,
        false,
    )],
};

const BEAR_NORTH_EAST: Dress = Dress {
    body: [
        "....HN...ND.....",
        "...HHHHHHNND....",
        "...HHHHHNNNMM...",
        "...NHHHNNNNMD...",
        "...NNHNNNNDq....",
        "....NNNNNNDw....",
        "...AaDNNNNDAq...",
        "...aqaaaaaaq....",
        "...qaaaaaaqq....",
        "...XXXXXXXX.....",
        "....FxxFxx......",
    ],
    cloths: &[cloak(
        &[
            "....XXXXXXX.....",
            "...FFxxxxxxX....",
            "...FxxxxxxxXX...",
            "...FxxXxxxxXX...",
            "...FxxXxxxXxX...",
            "...FxXxxxXxxX...",
            "...xXxxXxxXx....",
            "...x.X.x.X.x....",
        ],
        6,
        true,
    )],
};

const BEAR_NORTH: Dress = Dress {
    body: [
        "...HN.....ND....",
        "...HHHHHNNND....",
        "...HHHHNNNND....",
        "...HHHNNNNND....",
        "...NHNNNNNDD....",
        "....NNNNNDD.....",
        "..AaDNNNNNDAq...",
        "..aqaaaaaaq.....",
        "..qaqaaaaaq.....",
        "..aXXXXXXXX.....",
        "....FxxxFx......",
    ],
    cloths: &[cloak(
        &[
            "....XXXXXXX.....",
            "...FFxxxxxxX....",
            "...FxxxxxxxXX...",
            "..FFxxXxxxxXX...",
            "..FxxxXxxxxxX...",
            "..FxxXxxxXxxX...",
            "..FxXxxxXxxxX...",
            "..x.X.x.X.x.X...",
        ],
        6,
        true,
    )],
};

const BEAR_NORTH_WEST: Dress = Dress {
    body: [
        ".....HN...ND....",
        "....HHHHHHNND...",
        "..MMHHHHHNNND...",
        "..XMNHHHNNNND...",
        "...qNNHNNNNDD...",
        "...wNNNNNNDD....",
        "..AaDNNNNNDAq...",
        "..aqaaaaaaaq....",
        "..qaqaaaaaaq....",
        "..a.XXXXXXXX....",
        ".....FxxxFx.....",
    ],
    cloths: &[cloak(
        &[
            ".....XXXXXXX....",
            "....FFxxxxxxX...",
            "....FxxxxxxxXX..",
            "....FxxXxxxxXX..",
            "....FxxXxxxXxX..",
            "....FxXxxxXxxX..",
            "....xXxxXxxXx...",
            "....x.X.x.X.x...",
        ],
        6,
        true,
    )],
};

const BEAR_WEST: Dress = Dress {
    body: [
        ".........NH.....",
        ".......HHHNND...",
        "....MMHXHHHNND..",
        "...XMMwHHHNNND..",
        ".....qANNNNNND..",
        ".....awNNNNNDD..",
        "......qaaAANH...",
        "......qaaAAaN...",
        "......qaaAaq....",
        "......XAXXXX....",
        "......xFxFxF....",
    ],
    cloths: &[cloak(
        &[
            "...........xx...",
            "..........XxxF..",
            "..........XxxxF.",
            "..........XxxxF.",
            "..........XxxxF.",
            "..........XxxxF.",
            "...........xXxF.",
            "............X.x.",
        ],
        6,
        false,
    )],
};

const BEAR_SOUTH_WEST: Dress = Dress {
    body: [
        ".....DN...NH....",
        "....HHHHHHNND...",
        "...MMMXHHNHND...",
        "..XMMMwHNHNND...",
        "....aqqADNNNN...",
        "....waAwNNNND...",
        "..qaDNNNDxaAA...",
        "..aAAAaaaqqaa...",
        "...aAAaaaqq.a...",
        "...XXAXXXXX.A...",
        "...FxFxFxX......",
    ],
    cloths: &[cloak(
        &[
            "....xxxxxxxxxX..",
            "...FxxxxxxxxxxX.",
            "...FxxxxxxxxxxX.",
            "...FxxxxxxxxxxX.",
            "...FxxxxxxxxxxX.",
            "....xXxxxXxxxXx.",
            "....x.X.x.X.x.X.",
        ],
        7,
        false,
    )],
};

pub(super) const CAVE_BEAR: Wear = Wear {
    key: &BEAR_KEY,
    dresses: Some([
        BEAR_SOUTH,
        BEAR_SOUTH_EAST,
        BEAR_EAST,
        BEAR_NORTH_EAST,
        BEAR_NORTH,
        BEAR_NORTH_WEST,
        BEAR_WEST,
        BEAR_SOUTH_WEST,
    ]),
    // War-red, rimmed in bronze, three claw marks torn through it; its
    // back is wood on bronze-studded straps.
    shields: [
        &[".AAAq.", "AYeYeY", "AYeYeY", "AYeYeY", "AeYeYq", ".aqqq."],
        &[".AA.", "AYeY", "AYeY", "AYeY", "AeYq", ".aq."],
        &[".AA.", "AYeY", "AYeY", "AYeY", "AeYq", ".aq."],
        &["A.", "aq", "ae", "ae", "aq", "q."],
        &[".A", "qa", "ea", "ea", "qa", ".q"],
        &[".AAaq.", "ABBBbq", "AXaaXq", "aBBBbq", "aBbbbq", ".aqqq."],
        &[".AA.", "ABBq", "AXaq", "aBBq", "abbq", ".aq."],
        &[".AA.", "ABBq", "AXaq", "aBBq", "abbq", ".aq."],
    ],
    sleeve: BRONZE,
    hand: BRONZE_LIGHT,
    legs: &[(STEEL, BRONZE_LIGHT), (STONE_LIGHT, BRONZE), (VIOLET, BRONZE_DARK), (PLUM, FUR)],
};

// --- Frost Warden --------------------------------------------------------
//
// A faceted ice-blue crystal helm with a dark visor slit, a crystal crest
// and two icicle horns rising from its sides; pale steel armour rimed white
// on the pauldrons over an ice-blue tabard; a long white cloak whose hem
// hangs in icicle points; and a shield of pale blue ice.

const ICE_MID: Rgba = rgb(0x6cb4dc);
const ICE_DEEP: Rgba = rgb(0x3c7ab4);
const ICE_DARK: Rgba = rgb(0x2a4f8a);
const PALE_STEEL: Rgba = rgb(0xbcc8da);
const PALE_SHADE: Rgba = rgb(0x8592b2);
const PALE_DARK: Rgba = rgb(0x535f86);
const SNOW_SHADE: Rgba = rgb(0xc4d2e6);
const SNOW_DEEP: Rgba = rgb(0x8ea2c4);

const FROST_KEY: [(char, Rgba); 8] = [
    ('c', ICE_MID),
    ('d', ICE_DEEP),
    ('e', ICE_DARK),
    ('E', PALE_STEEL),
    ('V', PALE_SHADE),
    ('Z', PALE_DARK),
    ('J', SNOW_SHADE),
    ('j', SNOW_DEEP),
];

const WARDEN_SOUTH: Dress = Dress {
    body: [
        "..I....I....I...",
        "..i..wIic...c...",
        "..cdiIiiicddd...",
        "....ieeIeed.....",
        "....ciiIicd.....",
        "....VEEEEVZ.....",
        "..wwEVccdVEwV...",
        "..EVEccIcdEVE...",
        "....EccIcdV.E...",
        "....ZZZiZZZ.w...",
        "....VEcIdEV.....",
    ],
    cloths: &[cloak(
        &[
            "...wwwwwwwwJ....",
            "..JwwwwwwwwwJ...",
            "..JwwwwwwwwJj...",
            "..JwwwwwwwwJj...",
            "..cdcccdcccdd...",
            "..c.d.c.d.c.d...",
        ],
        7,
        false,
    )],
};

const WARDEN_SOUTH_EAST: Dress = Dress {
    body: [
        "..I.....I...I...",
        "..i...wIic..c...",
        "..cdiIIiicddd...",
        "....iIceeIe.....",
        "....ciiicIid....",
        "....VEEVEVZ.....",
        "..wwEVccdVEwV...",
        "..EVEccIcdE.....",
        ".....EccIcdVE...",
        ".....ZZZZiZZw...",
        ".....VEcIdEV....",
    ],
    cloths: &[cloak(
        &[
            "...wwwwwwwJ.....",
            "..JwwwwwwwwJ....",
            "..JwwwwwwwwJ....",
            "..JwwwwwwwwJ....",
            "..cdcccdcccd....",
            "..c.d.c.d.c.....",
        ],
        7,
        false,
    )],
};

const WARDEN_EAST: Dress = Dress {
    body: [
        "...I...I........",
        "...i.wIIic......",
        "...cdiIiiic.....",
        "....ciiceeI.....",
        "....cciicId.....",
        "....VEEVVZ......",
        "...wwEVccd......",
        "...EVEVcIc......",
        "....VEVcIc......",
        "....ZZZZiZ......",
        "....VEVcIc......",
    ],
    cloths: &[cloak(
        &[
            "...JJ...........",
            "..wJJj..........",
            ".wwJJj..........",
            ".wwwJj..........",
            ".wwwJj..........",
            ".wwwJj..........",
            ".cdcd...........",
            ".c.d............",
        ],
        6,
        false,
    )],
};

const WARDEN_NORTH_EAST: Dress = Dress {
    body: [
        "..I....I....I...",
        "..i..IIic...c...",
        "..cdIiiiiiccd...",
        "....iiiicIe.....",
        "....ciiiicd.....",
        "....VEEEVZ......",
        "...wEVEEEVwwV...",
        "...EVEEEEEV.....",
        "...VEEEEEVV.....",
        "...ZZZZZZZZ.....",
        "....VEEEVV......",
    ],
    cloths: &[cloak(
        &[
            "....JwwwwwJ.....",
            "...JwwwwwwJJ....",
            "...wwjwwwjwJ....",
            "...wwjwwwjwJ....",
            "...wjwwwjwwJ....",
            "...wjwwwjwwJ....",
            "...cdcccdccd....",
            "...c.d.c.d.d....",
        ],
        6,
        true,
    )],
};

const WARDEN_NORTH: Dress = Dress {
    body: [
        "..I....I....I...",
        "..i..IIic...c...",
        "..cdiIiiicddd...",
        "....iiIiicd.....",
        "....ciiIicd.....",
        "....VEEEEVZ.....",
        "..wwEVEEEVEwV...",
        "..EVEEEEEEV.....",
        "..VEVEEEEEV.....",
        "..EZZZZZZZZ.....",
        "....VEEEEV......",
    ],
    cloths: &[cloak(
        &[
            "....JwwwwwJ.....",
            "...JwwwwwwwJ....",
            "...wwjwwwjwJJ...",
            "..wwwjwwwjwwJ...",
            "..wwjwwwjwwwJ...",
            "..wwjwwwjwwwJ...",
            "..ccdcccdcccd...",
            "..c.d.c.d.c.d...",
        ],
        6,
        true,
    )],
};

const WARDEN_NORTH_WEST: Dress = Dress {
    body: [
        "...I....I....I..",
        "...c...IIic..i..",
        "...dccIiiiiIcd..",
        "....eIciiiii....",
        "....dcIiiiic....",
        "....VEEEEVZ.....",
        "..wwEVEEEEVwV...",
        "..EVEEEEEEEV....",
        "..VEVEEEEEEV....",
        "..E.ZZZZZZZZ....",
        ".....VEEEEV.....",
    ],
    cloths: &[cloak(
        &[
            ".....JwwwwwJ....",
            "....JwwwwwwwJ...",
            "....wwjwwwjwJJ..",
            "....wwjwwwjwwJ..",
            "....wjwwwjwwwJ..",
            "....wjwwwjwwwJ..",
            "....cdcccdcccd..",
            "....c.d.c.d.c...",
        ],
        6,
        true,
    )],
};

const WARDEN_WEST: Dress = Dress {
    body: [
        "........I...I...",
        ".......ciIIwi...",
        ".....ciiiIidc...",
        ".....Ieeciic....",
        ".....dIciicc....",
        "......ZVVEEV....",
        "......dccVEww...",
        "......cIcVEVE...",
        "......cIcEVE....",
        "......ZiZZZZ....",
        "......cIcEVE....",
    ],
    cloths: &[cloak(
        &[
            "...........JJ...",
            "..........jJJw..",
            "..........jJJww.",
            "..........jJwww.",
            "..........jJwww.",
            "..........jJwww.",
            "...........dcdc.",
            "............d.c.",
        ],
        6,
        false,
    )],
};

const WARDEN_SOUTH_WEST: Dress = Dress {
    body: [
        "...I...I.....I..",
        "...c..ciIIw..i..",
        "...ddciiiIiccd..",
        "....eIeeciii....",
        "....dIciiicc....",
        ".....ZVEEEV.....",
        "..VwwVdccVEww...",
        "..VEEdcIccEVE...",
        "...EdcIccEV.E...",
        "...ZZiZZZZZ.w...",
        "...VEdIcEV......",
    ],
    cloths: &[cloak(
        &[
            "....wwwwwwwwJ...",
            "...wwwwwwwwwJJ..",
            "...wwwwwwwwwJJ..",
            "...wwwwwwwwwJj..",
            "...cdcccdcccdd..",
            "...c.d.c.d.c.d..",
        ],
        7,
        false,
    )],
};

pub(super) const FROST_WARDEN: Wear = Wear {
    key: &FROST_KEY,
    dresses: Some([
        WARDEN_SOUTH,
        WARDEN_SOUTH_EAST,
        WARDEN_EAST,
        WARDEN_NORTH_EAST,
        WARDEN_NORTH,
        WARDEN_NORTH_WEST,
        WARDEN_WEST,
        WARDEN_SOUTH_WEST,
    ]),
    // A disc of pale blue ice, faceted and glinting, its back strapped in
    // dark steel.
    shields: [
        &[".Iiic.", "IwIicd", "iIiicd", "iiIced", "ciiced", ".cdde."],
        &[".Ii.", "Iwid", "iIcd", "iicd", "cced", ".de."],
        &[".Ii.", "Iwid", "iIcd", "iicd", "cced", ".de."],
        &["I.", "ic", "ic", "ic", "cd", "d."],
        &[".I", "ci", "ci", "ci", "dc", ".d"],
        &[".ciic.", "cZZZZd", "ciIicd", "cZZZZd", "cciidd", ".cdde."],
        &[".cc.", "cZZd", "cIid", "cZZd", "cidd", ".de."],
        &[".cc.", "cZZd", "cIid", "cZZd", "cidd", ".de."],
    ],
    sleeve: PALE_STEEL,
    hand: ICE,
    legs: &[(STEEL, FROST), (STONE_LIGHT, PALE_STEEL), (VIOLET, PALE_SHADE), (PLUM, PALE_DARK)],
};

/// Every outfit's art, for the tests.
#[cfg(test)]
pub(super) const ALL: [&Wear; 2] = [&CAVE_BEAR, &FROST_WARDEN];
