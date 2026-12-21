//! Tozgun's outfits (see [`crate::Outfit`]): each drawn by hand from all
//! eight sides over his own legs, arms and moves, so a skin turns, walks
//! and shoots exactly as he does and holds the same weapons.

use super::{Cloth, Dress, Wear};
use crate::canvas::{Rgba, rgb};
use crate::palette::{BARK, BARK_DARK, COAL, SKIN, WHITE};

// --- Snowveil Stalker ----------------------------------------------------
//
// A rounded white fur hood, its opening deep in cool shadow, a wolf-white
// ruff round the neck and a pale frost veil over the lower face, a long
// snow-white mantle fringed with fur, a grey quiver of white-fletched
// arrows and frost-blue leathers. Shaded in cool greys and blues so it
// keeps its shape on snow.

const SNOW: Rgba = rgb(0xf3f7fb);
const SNOW_SHADE: Rgba = rgb(0xc4d1e3);
const SNOW_DEEP: Rgba = rgb(0x8c9fc0);
const HOLLOW: Rgba = rgb(0x4f5d86);
const VEIL: Rgba = rgb(0xb6cfe6);
const VEIL_SHADE: Rgba = rgb(0x819fc4);
const FROST_LIGHT: Rgba = rgb(0x86b2dc);
const FROST_LEATHER: Rgba = rgb(0x5a86ba);
const FROST_DEEP: Rgba = rgb(0x3a5a8e);
const FROST_DARKEST: Rgba = rgb(0x283d68);
const ICE_EYES: Rgba = rgb(0x262b45);
const FUR_BOOT: Rgba = rgb(0xa9b8d0);

const SNOW_KEY: [(char, Rgba); 11] = [
    ('W', SNOW),
    ('X', SNOW_SHADE),
    ('Q', SNOW_DEEP),
    ('Z', HOLLOW),
    ('E', VEIL),
    ('e', VEIL_SHADE),
    ('C', FROST_LIGHT),
    ('c', FROST_LEATHER),
    ('d', FROST_DEEP),
    ('D', FROST_DARKEST),
    ('j', ICE_EYES),
];

const SNOW_SOUTH: Dress = Dress {
    body: [
        "................",
        "......WWWX......",
        ".....WWWWWX.....",
        "....WWWWWWXQ....",
        "...WWZZZZZZXQ...",
        "...WXfjffjfXQ...",
        "...XWEEEEEEWQ...",
        "..WXWXeEEeXWXQ..",
        "...QXcCiCcdXQ...",
        "....DddiddDD....",
        "....cCcccddd....",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "..XXXXXXXXXXXQ..",
            "..XXXXXXXXXXXQ..",
            ".XXXQQQQQQQQXQ..",
            ".XXQQQQQQQQQXQQ.",
            ".cCcCCcCCccddcd.",
            "..X.Q.QQ.QQ.Q...",
        ],
        front: false,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "..w.............",
        ".Iw2............",
        "..12............",
    ],
};

const SNOW_SOUTH_EAST: Dress = Dress {
    body: [
        "................",
        ".....WWWX.......",
        "....WWWWWX......",
        "...WWWWWWXX.....",
        "...WWWWZZZZZQ...",
        "...XWXQfjfjfQ...",
        "...XWXWEEEEEQ...",
        "..WXWXWeEEEXXQ..",
        "...QXcCCiCdXQ...",
        "....DdddddiD....",
        "....ccCCccdd....",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "..XXXXXXXXXX....",
            ".XXXXXXXXXXX....",
            ".XXXQQQQQQQQ....",
            ".XXXQQQQQQQQ....",
            ".cCcCCcCCcd.....",
            "..Q.X.Q.Q.......",
        ],
        front: false,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "..w.............",
        ".Iw.............",
        "..12............",
    ],
};

const SNOW_EAST: Dress = Dress {
    body: [
        "................",
        "......WWWX......",
        ".....WWWWWX.....",
        "....WWWWWWXQ....",
        "....WWWWWZZZ....",
        "....XWWXQfjf....",
        "....QXWXQEEE....",
        "....WXWWXWeEX...",
        ".....XcCCcdQ....",
        ".....DddddiD....",
        ".....cCccdd.....",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            ".....X..........",
            "....XX..........",
            "...XXX..........",
            "...XXXQ.........",
            "...cCcd.........",
            "...X.Q..........",
        ],
        front: false,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "................",
        "..wI............",
        "..Iw............",
        "...2............",
        "...23...........",
        "....2...........",
    ],
};

const SNOW_NORTH_EAST: Dress = Dress {
    body: [
        "................",
        "......WWWX......",
        ".....WWWWWX.....",
        "....WWWWWWXQ....",
        "....WWWWWXXQ....",
        "....XWWWXXQEf...",
        "..WXWWXWXWXWXQ..",
        "...cddddddddd...",
        "....cdddddddd...",
        "...DDDDDDDDDD...",
        "....cccccccd....",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "...ZQQQQQQQQZ...",
            "...XXQXXQXXQQ...",
            "...XXQXXQXQQQ...",
            "..cCCcCCccdddd..",
            "...X.XQ.QX.Q....",
        ],
        front: true,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "................",
        "................",
        "...........I....",
        "..........wI3...",
        "..........d12...",
        ".........2d1....",
        "........1d1.....",
        ".......2d1......",
        "......12........",
    ],
};

const SNOW_NORTH: Dress = Dress {
    body: [
        "................",
        "......WWWX......",
        ".....WWWWWX.....",
        "....WWWWWWXQ....",
        "....WWWWWXXQ....",
        "....XWWWXXXQ....",
        "..WXWWXWXWXWXQ..",
        "...cdddddddd....",
        "...cdddddddd....",
        "...DDDDDDDDD....",
        "....cccccccd....",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "...ZQQQQQQQQZ...",
            "...XXQXXQXXQQ...",
            "...XXQXXQXQQQ...",
            "..cCCcCCccdddd..",
            "...X.XQ.QX.Q....",
        ],
        front: true,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "................",
        "................",
        "...........I....",
        "..........wI3...",
        "..........d12...",
        ".........2d1....",
        "........1d1.....",
        ".......2d1......",
        "......12........",
    ],
};

const SNOW_NORTH_WEST: Dress = Dress {
    body: [
        "................",
        "......WWWX......",
        ".....WWWWWX.....",
        "....WWWWWWXQ....",
        "....WWWWWWXQ....",
        "...fEWWWWXXQ....",
        "..WXWWXWXWXWXQ..",
        "....cddddddd....",
        "....cddddddd....",
        "....DDDDDDDDD...",
        ".....cccccccd...",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "....ZQQQQQQQQZ..",
            "....XXQXXQXXQQ..",
            "....XXQXXQXQQQ..",
            "...cCCcCCccdddd.",
            "....X.XQ.QX.Q...",
        ],
        front: true,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "................",
        "................",
        "............I...",
        "...........wI3..",
        "...........d12..",
        "..........2d1...",
        ".........1d1....",
        "........2d1.....",
        ".......12.......",
    ],
};

const SNOW_WEST: Dress = Dress {
    body: [
        "................",
        "......WWWX......",
        ".....WWWWWX.....",
        "....WWWWWWXQ....",
        "....ZZZWWWXQ....",
        "....fjfXWWXQ....",
        "....EEEQXWXQ....",
        "...XEeWXWWXQ....",
        "....XCcccdQ.....",
        "....DiddddD.....",
        "....cCcccd......",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "..........X.....",
            "..........XX....",
            "..........XXX...",
            ".........QXXX...",
            ".........dcCc...",
            "..........Q.X...",
        ],
        front: false,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "................",
        "............Iw..",
        "............wI..",
        "...........32...",
        "...........2....",
        "..........2.....",
    ],
};

const SNOW_SOUTH_WEST: Dress = Dress {
    body: [
        "................",
        ".......WWWX.....",
        "......WWWWWX....",
        ".....WWWWWWXQ...",
        "...QZZZZZWWXQ...",
        "...QfjfjfQXXQ...",
        "...QEEEEEWXWQ...",
        "..WXeEEeXWXWXQ..",
        "...QXCCiCcdXQ...",
        "....DidddddD....",
        "....cCCcccdd....",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "....XXXXXXXXXX..",
            "....XXXXXXXXXXX.",
            "....QQQQQQQQXXX.",
            "....QQQQQQQXXXQ.",
            ".....cCCcCCcCcd.",
            "......Q.Q..X.Q..",
        ],
        front: false,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "................",
        "............Iw..",
        "............wI..",
        "...........212..",
        "...........22...",
    ],
};

pub(super) const SNOWVEIL: Wear = Wear {
    key: &SNOW_KEY,
    dresses: Some([
        SNOW_SOUTH,
        SNOW_SOUTH_EAST,
        SNOW_EAST,
        SNOW_NORTH_EAST,
        SNOW_NORTH,
        SNOW_NORTH_WEST,
        SNOW_WEST,
        SNOW_SOUTH_WEST,
    ]),
    sleeves: [FROST_LEATHER, FROST_LEATHER],
    hands: [SNOW_SHADE, SNOW_SHADE],
    fletch: WHITE,
    legs: &[(BARK, FROST_LEATHER), (BARK_DARK, FROST_DEEP), (COAL, FUR_BOOT)],
};

// --- Dune Falconer -------------------------------------------------------
//
// A wide ivory turban wound with rust, its loose end flying behind, one
// barred falcon feather tucked upright in its folds, a rust veil over the
// lower face, a rust and ochre striped mantle over an indigo coat girt
// with a rust sash, a leather falconer's gauntlet on the bow arm, and
// baggy indigo trousers wrapped at the ankle in leather.

const IVORY: Rgba = rgb(0xf6eedc);
const IVORY_SHADE: Rgba = rgb(0xd5c6ae);
const IVORY_DEEP: Rgba = rgb(0x9a8672);
const RUST_LIGHT: Rgba = rgb(0xe07848);
const RUST: Rgba = rgb(0xb4492a);
const RUST_DEEP: Rgba = rgb(0x7a2c1c);
const OCHRE: Rgba = rgb(0xdc9a22);
const OCHRE_DEEP: Rgba = rgb(0x9a6214);
const INDIGO_LIGHT: Rgba = rgb(0x6670b8);
const INDIGO: Rgba = rgb(0x46509a);
const INDIGO_DEEP: Rgba = rgb(0x2c3166);
const FEATHER: Rgba = rgb(0x5a3a2a);
const FALCON_EYES: Rgba = rgb(0x2b2030);
const GAUNTLET: Rgba = rgb(0x9a5e34);
const GAUNTLET_DEEP: Rgba = rgb(0x5e3420);
const WRAP: Rgba = rgb(0x4a2c20);

const DUNE_KEY: [(char, Rgba); 15] = [
    ('A', IVORY),
    ('a', IVORY_SHADE),
    ('q', IVORY_DEEP),
    ('K', RUST_LIGHT),
    ('J', RUST),
    ('j', RUST_DEEP),
    ('H', OCHRE),
    ('x', OCHRE_DEEP),
    ('C', INDIGO_LIGHT),
    ('N', INDIGO),
    ('M', INDIGO_DEEP),
    ('T', FEATHER),
    ('Z', FALCON_EYES),
    ('D', GAUNTLET),
    ('E', GAUNTLET_DEEP),
];

/// The striped mantle from behind him, seen past his sides from the front.
const STRIPES_FRONT: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "..JJHJJHJJHJJj..",
        "..JJHJJHJJHJJj..",
        "..jJHJJHJJHJjj..",
        "..jjxjjxjjxjjj..",
        "...j.x..j.x.j...",
    ],
    front: false,
    head: false,
    give: 1.0,
};

/// The turban's loose end, flying out behind the head on the right of the
/// screen.
const TAIL_RIGHT: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "............aA..",
        ".............Aq.",
        ".............JA.",
        "..............a.",
    ],
    front: false,
    head: true,
    give: 1.0,
};

/// The turban's loose end, flying out behind the head on the left of the
/// screen.
const TAIL_LEFT: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "..Aa............",
        ".aA.............",
        ".AJ.............",
        ".a..............",
    ],
    front: false,
    head: true,
    give: 1.0,
};

const DUNE_SOUTH: Dress = Dress {
    body: [
        "..........T.....",
        "......AAAATa....",
        ".....AAAAAAaq...",
        "....JJJJJJJJj...",
        "....AaaAAAaaq...",
        "....qfZffZfq....",
        "....jJKJJJJj....",
        "...HHJJyJJHHx...",
        "...HMNNJNNMHx...",
        "....MJJyJJJM....",
        "....NNNNNMMM....",
    ],
    cloths: &[TAIL_RIGHT, STRIPES_FRONT],
    quiver: &[
        "................",
        "................",
        "..A.............",
        "..TA............",
        "...EB...........",
        "....E...........",
    ],
};

const DUNE_SOUTH_EAST: Dress = Dress {
    body: [
        ".........T......",
        ".....AAAATa.....",
        "....AAAAAAaq....",
        "....aJJJJJJJj...",
        "....aAaAAAaaq...",
        "....aAqfZfZfq...",
        "....qaqjKJJjq...",
        "...HHJJHHyJJx...",
        "...HMNNNJNNMx...",
        "....MJJJJJyM....",
        "....NNNNNNMM....",
    ],
    cloths: &[
        TAIL_LEFT,
        Cloth {
            rows: &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "..JJHJJHJJHJ....",
                ".jJJHJJHJJHJ....",
                ".jJJHJJHJJHj....",
                ".jjjxjjxjjxj....",
                "..j.x..j.x......",
            ],
            front: false,
            head: false,
            give: 1.0,
        },
    ],
    quiver: &[
        "................",
        "................",
        "..A.............",
        "..TA............",
        "..EAB...........",
        "...EE...........",
    ],
};

const DUNE_EAST: Dress = Dress {
    body: [
        "........T.......",
        ".....AAAT.......",
        "....AAAAAAa.....",
        "....aaJJJJJJ....",
        "....AaaAAAaaq...",
        ".....qaAqfZf....",
        ".....qaqjKJj....",
        ".....HHJJHHx....",
        ".....MNNNJNM....",
        ".....MJJJJyJ....",
        ".....NNNNNM.....",
    ],
    cloths: &[
        Cloth {
            rows: &[
                "................",
                "................",
                "................",
                "................",
                "...aA...........",
                "..aA............",
                "..AJ............",
                "..a.............",
                "..q.............",
            ],
            front: false,
            head: true,
            give: 1.0,
        },
        Cloth {
            rows: &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                ".....HJ.........",
                "....JHJ.........",
                "...JJHj.........",
                "...jjxj.........",
                "...j.x..........",
            ],
            front: false,
            head: false,
            give: 1.0,
        },
    ],
    quiver: &[
        "................",
        "................",
        "................",
        "..AT............",
        "..TA............",
        "...E............",
        "...EH...........",
        "....E...........",
    ],
};

const DUNE_NORTH_EAST: Dress = Dress {
    body: [
        ".........T......",
        "......AAAAa.....",
        ".....AAAAAAq....",
        "....JJJJJJJJj...",
        "....aAAaaAaaq...",
        "....qaAaaaqqf...",
        ".....jjjjjjj....",
        "....MNNNNNNN....",
        "....NNNNNNNN....",
        "...JJJyJJJJJ....",
        "....NNNNNNN.....",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "...JJHJJHJJj....",
            "...JJHJJHJJjj...",
            "...jJHJJHJJjj...",
            "...j.xj.jx.j....",
        ],
        front: true,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "................",
        "................",
        "...........A....",
        "..........ATa...",
        "..........EBB...",
        ".........BHB....",
        "........BEB.....",
        ".......BEB......",
        "......EB........",
    ],
};

const DUNE_NORTH: Dress = Dress {
    body: [
        ".......T........",
        "......AAAAa.....",
        ".....AAAAAAq....",
        "....JJJJJJJJj...",
        "....aAAaaAaaq...",
        "....qaaaaaqqq...",
        ".....jjjjjjj....",
        "....MNNNNNNN....",
        "....NNNNNNNN....",
        "...JJJJJJJJJ....",
        "....NNNNNNNN....",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "...JJHJJHJJHJ...",
            "...JJHJJHJJHj...",
            "...jJHJJHJJHj...",
            "...j.xj.jx.jj...",
        ],
        front: true,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "................",
        "................",
        "...........A....",
        "..........aTA...",
        "..........EBB...",
        ".........BHB....",
        "........BEB.....",
        ".......BEB......",
        "......EB........",
    ],
};

const DUNE_NORTH_WEST: Dress = Dress {
    body: [
        "........T.......",
        "......AAAAa.....",
        ".....AAAAAAq....",
        "....JJJJJJJJj...",
        "....aAAaaAaaq...",
        "...faaaaaaqqq...",
        ".....jjjjjjj....",
        "....MNNNNNNN....",
        "....NNNNNNNN....",
        "....JJJJJJyJJ...",
        ".....NNNNNNN....",
    ],
    cloths: &[Cloth {
        rows: &[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "....JJHJJHJJj...",
            "....JJHJJHJJjj..",
            "....jJHJJHJJjj..",
            "....j.xj.jx.j...",
        ],
        front: true,
        head: false,
        give: 1.0,
    }],
    quiver: &[
        "................",
        "................",
        "................",
        "................",
        "............A...",
        "...........ATa..",
        "...........EBB..",
        "..........BHB...",
        ".........BEB....",
        "........BEB.....",
        ".......EB.......",
    ],
};

const DUNE_WEST: Dress = Dress {
    body: [
        "........T.......",
        ".......TAAA.....",
        ".....AAAAAAa....",
        "....JJJJJJaa....",
        "...aAaaAAAaq....",
        "....fZfqAaq.....",
        "....jJKjqaq.....",
        "....xHHJJHH.....",
        "....MNJNNNM.....",
        "....JyJJJJM.....",
        ".....MNNNNN.....",
    ],
    cloths: &[
        Cloth {
            rows: &[
                "................",
                "................",
                "................",
                "................",
                "...........Aa...",
                "............Aa..",
                "............JA..",
                ".............a..",
                ".............q..",
            ],
            front: false,
            head: true,
            give: 1.0,
        },
        Cloth {
            rows: &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                ".........JH.....",
                ".........JHJ....",
                ".........jHJJ...",
                ".........jxjj...",
                "..........x.j...",
            ],
            front: false,
            head: false,
            give: 1.0,
        },
    ],
    quiver: &[
        "................",
        "................",
        "................",
        "............TA..",
        "............AT..",
        "...........HE...",
        "...........E....",
        "..........E.....",
    ],
};

const DUNE_SOUTH_WEST: Dress = Dress {
    body: [
        ".....T..........",
        ".....ATAAAa.....",
        "....AAAAAAAa....",
        "...JJJJJJJJa....",
        "...aAaaAAAaaq...",
        "...qfZfZfqAaq...",
        "...qjJJKjqaq....",
        "...xJJyHHJJHH...",
        "...xMNNJNNNMH...",
        "....MyJJJJJM....",
        "....MMNNNNNN....",
    ],
    cloths: &[
        TAIL_RIGHT,
        Cloth {
            rows: &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "....JHJJHJJHJJ..",
                "....JHJJHJJHJJj.",
                "....jHJJHJJHJJj.",
                "....jxjjxjjxjjj.",
                "......x.j..x.j..",
            ],
            front: false,
            head: false,
            give: 1.0,
        },
    ],
    quiver: &[
        "................",
        "................",
        "................",
        "............AT..",
        "............TA..",
        "...........BEB..",
        "...........EE...",
    ],
};

pub(super) const DUNE_FALCONER: Wear = Wear {
    key: &DUNE_KEY,
    dresses: Some([
        DUNE_SOUTH,
        DUNE_SOUTH_EAST,
        DUNE_EAST,
        DUNE_NORTH_EAST,
        DUNE_NORTH,
        DUNE_NORTH_WEST,
        DUNE_WEST,
        DUNE_SOUTH_WEST,
    ]),
    sleeves: [INDIGO, GAUNTLET],
    hands: [SKIN, GAUNTLET_DEEP],
    fletch: IVORY,
    legs: &[(BARK, INDIGO_LIGHT), (BARK_DARK, INDIGO), (COAL, WRAP)],
};

/// Every outfit's art, for the tests.
#[cfg(test)]
pub(super) const ALL: [&Wear; 2] = [&SNOWVEIL, &DUNE_FALCONER];
