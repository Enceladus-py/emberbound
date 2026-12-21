//! Odhan's outfits (see [`crate::Outfit`]): each drawn by hand from all
//! eight sides over his own hem, feet, grips and moves, so a skin turns,
//! walks and casts exactly as he does and holds the same staff, tome and
//! rod.

use super::{Cloth, Dress, Wear};
use crate::canvas::{Rgba, rgb};
use crate::palette::{BARK, BARK_DARK, NAVY, PLUM, SKIN, STONE, STONE_DARK, VIOLET};

// --- Storm Kam -----------------------------------------------------------
//
// A Turkic shaman (kam): a headdress of pale antlers and storm-blue
// feathers on a hide band, a fringe of dark strands veiling the eyes with
// blue ribbons hanging at his temples, a deer-hide robe strung with bone
// beads where his sash was, and ribbons of red, sky and white hung round
// his robe, each ending in a little gold bell. The ribbons swing and the
// temple ribbons trail as he walks.

const HIDE: Rgba = rgb(0xa85a32);
const HIDE_DARK: Rgba = rgb(0x6a3526);
const ANTLER: Rgba = rgb(0xf0e4c8);
const FRINGE: Rgba = rgb(0x40283a);
const BOOT: Rgba = rgb(0x5a3030);
const BOOT_DARK: Rgba = rgb(0x3e2630);

const KAM_KEY: [(char, Rgba); 4] = [('H', HIDE), ('D', HIDE_DARK), ('A', ANTLER), ('Q', FRINGE)];

/// Ribbons round the robe, each ending in a bell, seen from the front or
/// the back.
const RIBBONS: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "..rU........Ur..",
        "..rU........Ur..",
        "..yr........ry..",
        "...y........y...",
    ],
    front: true,
    head: false,
    give: 1.0,
};

/// Ribbons on the robe's near side, facing right.
const RIBBONS_EAST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....rU..........",
        "....rU..........",
        "....yr..........",
        ".....y..........",
    ],
    front: true,
    head: false,
    give: 1.0,
};

/// Ribbons on the robe's near side, facing left.
const RIBBONS_WEST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "..........Ur....",
        "..........Ur....",
        "..........ry....",
        "..........y.....",
    ],
    front: true,
    head: false,
    give: 1.0,
};

/// The temple ribbons hanging either side of the veiled face.
const TEMPLES: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "...u........u...",
        "...U........U...",
        "...u........u...",
        "...n........n...",
    ],
    front: true,
    head: true,
    give: 1.0,
};

/// The temple ribbons streaming back from the headdress, facing right.
const STREAM_EAST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "....U...........",
        "....u...........",
        "...Uu...........",
        "...u............",
        "...n............",
    ],
    front: false,
    head: true,
    give: 1.0,
};

/// The temple ribbons streaming back from the headdress, facing left.
const STREAM_WEST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "...........U....",
        "...........u....",
        "...........uU...",
        "............u...",
        "............n...",
    ],
    front: false,
    head: true,
    give: 1.0,
};

/// The headdress's ribbons down his back, seen from behind.
const fn stream_back(rows: &'static [&'static str]) -> Cloth {
    Cloth { rows, front: true, head: true, give: 1.0 }
}

const KAM_SOUTH: Dress = Dress {
    head: [
        ".A.A.I.nI.I.A.A.",
        "..A3.UunUuU.3A..",
        "...3AuUuuUuA3...",
        "....DHyHHyHD....",
        "....DQQQQQQD....",
        "....QfQffQfQ....",
        ".....wwwwww4....",
    ],
    body: ["...HHwwwww4DD...", "..HHHHww43DDDD..", "..HDADDADDADDf..", "...HHHHHHHDDD..."],
    tip: 0,
    cloths: &[TEMPLES, RIBBONS],
};

const KAM_SOUTH_EAST: Dress = Dress {
    head: [
        ".A.A..I.nII.A.A.",
        "..A3..UunUuU3A..",
        "...3AuUuuUuA3...",
        "....DDHyHHyH....",
        "....DDQQQQQQ....",
        "....DDQfQffQ....",
        "......wwwwww4...",
    ],
    body: ["...HHHwwwww4D...", "..HHHHHww43DDD..", "..HDDADDADDADf..", "...HHHHHHHDDD..."],
    tip: 0,
    cloths: &[TEMPLES, RIBBONS],
};

const KAM_EAST: Dress = Dress {
    head: [
        "...A.A.I.IA.A...",
        "....A3UunU3A....",
        ".....3uUUu3.....",
        ".....DHHyHHD....",
        ".....DDDQQQQ....",
        ".....DDwQfQf....",
        ".....4wwwwww....",
    ],
    body: ["....HHHwwww4....", "....HHHHHHw4....", "....HDADDADD....", "....HHHHHDDD...."],
    tip: 0,
    cloths: &[STREAM_EAST, RIBBONS_EAST],
};

const KAM_NORTH_EAST: Dress = Dress {
    head: [
        ".A.A.I.nI.I.A.A.",
        "..A3.UunUuU.3A..",
        "...3AuUuuuA3....",
        "....DHHyHHHD....",
        "....DHHHHHQQ....",
        "....wwwwwwQf....",
        ".....3w43w......",
    ],
    body: ["...HHHHHHDDDD...", "..HHHHHHHDDDDD..", "..HDADDADDADD...", "...HHHHHHHDDD..."],
    tip: 0,
    cloths: &[
        stream_back(&[
            "................",
            "................",
            "................",
            "................",
            "......uU........",
            "......uU........",
            "......nu........",
            "......nu........",
            "......nu........",
        ]),
        RIBBONS,
    ],
};

const KAM_NORTH: Dress = Dress {
    head: [
        ".A.A.I.nI.I.A.A.",
        "..A3.UunUuU.3A..",
        "...3AuUuuUuA3...",
        "....DHHyHHHD....",
        "....DHHHHHHD....",
        "....wwwwwwww....",
        ".....3ww43......",
    ],
    body: ["...HHHHHHDDDD...", "..HHHHDHHDDDDD..", "..fDADDADDADD...", "...HHHHHHHDDD..."],
    tip: 0,
    cloths: &[
        stream_back(&[
            "................",
            "................",
            "................",
            "................",
            ".......uU.......",
            ".......uU.......",
            ".......nu.......",
            ".......nu.......",
            ".......nu.......",
        ]),
        RIBBONS,
    ],
};

const KAM_NORTH_WEST: Dress = Dress {
    head: [
        ".A.A.I.In.I.A.A.",
        "..A3.UuUnuU.3A..",
        "....3AuuuUuA3...",
        "....DHHHyHHD....",
        "....QQHHHHHD....",
        "....fQwwwwww....",
        "......www43.....",
    ],
    body: ["...HHHHHHDDDD...", "..HHHHHHHDDDDD..", "..fDADDADDADD...", "...HHHHHHHDDD..."],
    tip: 0,
    cloths: &[
        stream_back(&[
            "................",
            "................",
            "................",
            "................",
            "........uU......",
            "........uU......",
            "........nu......",
            "........nu......",
            "........nu......",
        ]),
        RIBBONS,
    ],
};

const KAM_WEST: Dress = Dress {
    head: [
        "...A.AI.I.A.A...",
        "....A3UnuU3A....",
        ".....3uUUu3.....",
        "....DHHyHHD.....",
        "....QQQQDDD.....",
        "....fQfQwDD.....",
        "....wwwwww4.....",
    ],
    body: ["....wwww4HHD....", "....w4HHHHDD....", "....DADDADDD....", "....HHHfHDDD...."],
    tip: 0,
    cloths: &[STREAM_WEST, RIBBONS_WEST],
};

const KAM_SOUTH_WEST: Dress = Dress {
    head: [
        ".A.A.IIn.I..A.A.",
        "..A3UuUnuU..3A..",
        "...3AuUuuUuA3...",
        "....HyHHyHDD....",
        "....QQQQQQDD....",
        "....QffQfQDD....",
        "...wwwwwww4.....",
    ],
    body: ["...Hwwwww4HDD...", "..HHHHww43DDDD..", "..HDADDADDADDf..", "...HHHHHHHDDD..."],
    tip: 0,
    cloths: &[TEMPLES, RIBBONS],
};

pub(super) const STORM_KAM: Wear = Wear {
    key: &KAM_KEY,
    dresses: Some([
        KAM_SOUTH,
        KAM_SOUTH_EAST,
        KAM_EAST,
        KAM_NORTH_EAST,
        KAM_NORTH,
        KAM_NORTH_WEST,
        KAM_WEST,
        KAM_SOUTH_WEST,
    ]),
    sleeve: HIDE,
    hand: SKIN,
    legs: &[(VIOLET, HIDE), (PLUM, HIDE_DARK), (BARK, BOOT), (BARK_DARK, BOOT_DARK)],
};

// --- Starweaver ----------------------------------------------------------
//
// A tall, stiff midnight-blue cone of a hat (no brim) crowned with a silver
// crescent and girt with a silver band, long silver hair and a long silver
// beard down past a silver sash, a night-blue robe with a few stars on it,
// and a deep night mantle sewn with stars and hemmed in silver, which
// trails and flares as he walks.

const NIGHT: Rgba = rgb(0x3d4fb0);
const MIDNIGHT: Rgba = rgb(0x2a3478);

const STAR_KEY: [(char, Rgba); 2] = [('N', NIGHT), ('V', MIDNIGHT)];

/// The mantle from the front: showing at his shoulders and sides.
const MANTLE: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "..VVVVVVVVVVVV..",
        ".VVVVVVVVVVVVVV.",
        ".VVVVVVVVVVVVVV.",
        ".VVVVVVVVVVVVVV.",
        "..VVVVVVVVVVVV..",
    ],
    front: false,
    head: false,
    give: 1.0,
};

/// The mantle over his back, seen from behind.
const MANTLE_BACK: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....VVVVVVVV....",
        "...VVVVVIVVVV...",
        "...VIVVVVVVVV...",
        "...VVVVVVVYVV...",
        "...4VVVVVVVV4...",
    ],
    front: true,
    head: false,
    give: 1.0,
};

/// The mantle trailing behind him, facing right.
const MANTLE_EAST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....VV..........",
        "...VVV..........",
        "..VIVV..........",
        "..VVVV..........",
        "..4VV...........",
    ],
    front: false,
    head: false,
    give: 1.0,
};

/// The mantle trailing behind him, facing left.
const MANTLE_WEST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "..........VV....",
        "..........VVV...",
        "..........VVIV..",
        "..........VVVV..",
        "...........VV4..",
    ],
    front: false,
    head: false,
    give: 1.0,
};

/// The hat from any side: a crescent over a stiff cone on a silver band.
const HAT: [&str; 5] =
    [".....w....w.....", "......4ww4......", ".......Nn.......", "......NNnn......", ".....N4ww4n....."];

const fn star_head(face: &'static str, beard: &'static str) -> [&'static str; 7] {
    [HAT[0], HAT[1], HAT[2], HAT[3], HAT[4], face, beard]
}

const STAR_SOUTH: Dress = Dress {
    head: star_head("....3fnffnf3....", "....3w4ww4w3...."),
    body: ["...NN4wwww4nn...", "..NNNN4ww4nnnn..", "..NN333ww333nf..", "...NNNIN4NNnYn.."],
    tip: 0,
    cloths: &[MANTLE],
};

const STAR_SOUTH_EAST: Dress = Dress {
    head: star_head("....33fffnfn....", "....33w4ww4w...."),
    body: ["...NNN4wwww4n...", "..NNNNN4ww4nnn..", "..NN3333w333nf..", "...NNINN4NNnYn.."],
    tip: 0,
    cloths: &[MANTLE],
};

const STAR_EAST: Dress = Dress {
    head: star_head(".....33fnff.....", ".....334www4...."),
    body: ["....NNN4www4....", "....NNNNNNNw....", "....N3333334....", "....NNINNnYn...."],
    tip: 0,
    cloths: &[MANTLE_EAST],
};

const STAR_NORTH_EAST: Dress = Dress {
    head: star_head("....3333333f....", ".....33433......"),
    body: ["...NNNNNNnnnn...", "..NNNNNNNnnnnn..", "..NN33333333n...", "...NNNNNNNnnn..."],
    tip: 0,
    cloths: &[MANTLE_BACK],
};

const STAR_NORTH: Dress = Dress {
    head: star_head("....33333333....", ".....334433....."),
    body: ["...NNNNNNnnnn...", "..NNNNnNNnnnnn..", "..fN33333333n...", "...NNNNNNNnnn..."],
    tip: 0,
    cloths: &[MANTLE_BACK],
};

const STAR_NORTH_WEST: Dress = Dress {
    head: star_head("....f3333333....", "......33433....."),
    body: ["...NNNNNNnnnn...", "..NNNNNNNnnnnn..", "..fN33333333n...", "...NNNNNNNnnn..."],
    tip: 0,
    cloths: &[MANTLE_BACK],
};

const STAR_WEST: Dress = Dress {
    head: star_head(".....ffnf33.....", "....4www433....."),
    body: ["....4www4NNn....", "....wNNNNNnn....", "....4333333n....", "....NINfNnnn...."],
    tip: 0,
    cloths: &[MANTLE_WEST],
};

const STAR_SOUTH_WEST: Dress = Dress {
    head: star_head("....fnffnf33....", "...w4ww4w433...."),
    body: ["...N4wwww4Nnn...", "..NNNN4ww4nnnn..", "..NN333w3333nf..", "...NYNN4NNnIn..."],
    tip: 0,
    cloths: &[MANTLE],
};

pub(super) const STARWEAVER: Wear = Wear {
    key: &STAR_KEY,
    dresses: Some([
        STAR_SOUTH,
        STAR_SOUTH_EAST,
        STAR_EAST,
        STAR_NORTH_EAST,
        STAR_NORTH,
        STAR_NORTH_WEST,
        STAR_WEST,
        STAR_SOUTH_WEST,
    ]),
    sleeve: NIGHT,
    hand: SKIN,
    legs: &[(VIOLET, NIGHT), (PLUM, NAVY), (BARK, STONE), (BARK_DARK, STONE_DARK)],
};

/// Every outfit's art, for the tests.
#[cfg(test)]
pub(super) const ALL: [&Wear; 2] = [&STORM_KAM, &STARWEAVER];
