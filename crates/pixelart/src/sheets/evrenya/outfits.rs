//! Evrenya's outfits (see [`crate::Outfit`]): each drawn by hand from all
//! eight sides over her own hem, feet, grips and moves, so a skin turns,
//! walks and strikes exactly as she does and holds the same weapons.

use super::{Cloth, Dress, Wear};
use crate::canvas::{CLEAR, Rgba, rgb};
use crate::palette::{
    BARK_DARK, COAL, MAROON, NAVY, ORANGE, SAND, SAND_LIGHT, SKIN, STONE, STONE_DARK, STONE_LIGHT, TAN,
};

// The Ember Priestess's colours.
const ROBE_LIGHT: Rgba = rgb(0x5c5468);
const ROBE: Rgba = rgb(0x3d3748);
const ROBE_DEEP: Rgba = rgb(0x2e2937);
const HORN: Rgba = rgb(0x3a3242);
const HORN_SHINE: Rgba = rgb(0x9a8cae);
const EMBER: Rgba = rgb(0xc8521e);
/// The tips of the flames in her crown: half of them show in each frame.
const FLAME_A: Rgba = rgb(0xffe48a);
const FLAME_B: Rgba = rgb(0xffd96c);
const EYE: Rgba = rgb(0x3a2030);

const EMBER_KEY: [(char, Rgba); 9] = [
    ('X', ROBE_LIGHT),
    ('K', ROBE),
    ('Z', ROBE_DEEP),
    ('H', HORN),
    ('J', HORN_SHINE),
    ('E', EMBER),
    ('A', FLAME_A),
    ('V', FLAME_B),
    ('e', EYE),
];

// The Moon Wyrm's colours.
const HOOD_LIGHT: Rgba = rgb(0xf0f4fa);
const HOOD: Rgba = rgb(0xc6cfe2);
const HOOD_SHADE: Rgba = rgb(0x8c96b6);
const PEARL: Rgba = rgb(0xfbf6ff);
const PEARL_SHADE: Rgba = rgb(0xd6c8ea);
const MANTLE: Rgba = rgb(0x26316c);
const MANTLE_DEEP: Rgba = rgb(0x18204e);
const SCALE: Rgba = rgb(0xb4c6ee);
const SCALE_MID: Rgba = rgb(0x4a5ba0);
const MOON_ROBE: Rgba = rgb(0xe3e9f3);
const MOON_ROBE_SHADE: Rgba = rgb(0xb0bbd2);

const MOON_KEY: [(char, Rgba); 12] = [
    ('W', HOOD_LIGHT),
    ('V', HOOD),
    ('D', HOOD_SHADE),
    ('Q', PEARL),
    ('q', PEARL_SHADE),
    ('N', MANTLE),
    ('M', MANTLE_DEEP),
    ('x', SCALE),
    ('c', SCALE_MID),
    ('Z', MOON_ROBE),
    ('z', MOON_ROBE_SHADE),
    ('e', EYE),
];

// --- Ember Priestess -------------------------------------------------
//
// A crimson hood crowned with a ring of small ember flames that dance from
// frame to frame, black horns curling up at its sides, a black robe with
// a capelet edged in ember and crimson, a glowing ember clasp at her throat,
// and the hood's long tail, ember-tipped, swinging down her back. The
// robe's hem is embroidered in ember orange.

/// Facing the camera: the ring of flames over the crimson hood, the black
/// horns curling up at its sides, the ember clasp at her throat.
const EMBER_SOUTH: Dress = Dress {
    body: [
        ".....A.VA.V.....",
        "..J..OEOOEO..J..",
        "..H.mrRRRRrm.H..",
        "...HrRRrrrrmH...",
        "....rBffffBm....",
        "....rfeffefm....",
        "....mrffffrm....",
        "...ZXKKOYKKKZ...",
        "...EXKKKKKZZE...",
        "....mmmOmmmm....",
        "....XKKKKZZZ....",
    ],
    cloths: &[Cloth {
        rows: &["...ZZZZZZZZZZ...", "..ZKKKKKKKKKKZ..", "..ZKKKKKKKKKKZ..", "..EmEmEmEmEmEm.."],
        top: 8,
        front: false,
        head: false,
        give: 1.0,
    }],
};

/// Three-quarters toward the camera and to the right: her face turned right,
/// the hood's tail falling back on the left.
const EMBER_SOUTH_EAST: Dress = Dress {
    body: [
        "......A.VA.V....",
        "..J...OEOOEO.J..",
        "..H.mrRRRRRrmH..",
        "...HrRRrrrrrrH..",
        "....rRrBffffm...",
        "....mrrfefefm...",
        ".....mmrffffm...",
        "...ZXKKKKOYKZ...",
        "...EXKKKKKZZE...",
        "....mmmmmOmm....",
        "....XKKKKKZZ....",
    ],
    cloths: &[
        Cloth {
            rows: &["...ZZZZZZZZZ....", "..ZKKKKKKKKK....", "..ZKKKKKKKKK....", "..EmEmEmEmEm...."],
            top: 8,
            front: false,
            head: false,
            give: 1.0,
        },
        Cloth {
            rows: &["...r............", "..rm............", "..m.............", "..O............."],
            top: 5,
            front: false,
            head: true,
            give: 1.0,
        },
    ],
};

/// Side on, facing right: the flames over the hood's crown, a horn sweeping
/// back and curling up, the hood's tail hanging behind.
const EMBER_EAST: Dress = Dress {
    body: [
        "......A.VA......",
        "..J...OEOO......",
        "..H..mrRRRr.....",
        "...HmrRrrBff....",
        "....mrRrrfef....",
        "....mmrrrfff....",
        ".....mmrrff.....",
        "....ZXKKKOYK....",
        "....EZKXKKKZ....",
        ".....mmmmOmm....",
        ".....XKKKKZZ....",
    ],
    cloths: &[
        Cloth {
            rows: &["....ZZ..........", "...ZKK..........", "...KKKK.........", "...EmE.........."],
            top: 8,
            front: false,
            head: false,
            give: 1.0,
        },
        Cloth {
            rows: &[
                "...r............",
                "...m............",
                "..rm............",
                "..r.............",
                "..O.............",
            ],
            top: 5,
            front: false,
            head: true,
            give: 1.0,
        },
    ],
};

/// Three-quarters away and to the right: the back of the hood with a glimpse
/// of her cheek, the capelet and the hood's long tail down her back.
const EMBER_NORTH_EAST: Dress = Dress {
    body: [
        ".....V.AV.A.....",
        "...J.OEOOEO.J...",
        "...HmrRRRRrmH...",
        "...mrRRrrrmf....",
        "...mrRrrrrmf....",
        "...mmrrrrmmf....",
        "....mmmrmmm.....",
        "...KKKKKZZZZ....",
        "...XKKKKZZZZ....",
        "...mmmmmmmmm....",
        "...XKKKKZZZZ....",
    ],
    cloths: &[
        Cloth {
            rows: &["..ZXXKKKKKZ.....", "..XKKKKKKKZ.....", "..EmEmEmEmE....."],
            top: 8,
            front: true,
            head: false,
            give: 1.0,
        },
        Cloth {
            rows: &[
                "......Rm........",
                "......rm........",
                "......Rm........",
                "......rm........",
                "......rm........",
                ".......m........",
                ".......O........",
            ],
            top: 6,
            front: true,
            head: true,
            give: 1.0,
        },
    ],
};

/// Away from the camera: the flames and both horns over the hood, the capelet
/// and the hood's tail with its ember tip down her back.
const EMBER_NORTH: Dress = Dress {
    body: [
        ".....V.AV.A.....",
        "..J..OEOOEO..J..",
        "..H.mrRRRRrm.H..",
        "...HrRRrrrrmH...",
        "....rRrrrrmm....",
        "....mrrrrrmm....",
        ".....mmrrmm.....",
        "...XKKKKZZZZ....",
        "...XKKKKZZZZ....",
        "...mmmmmmmmm....",
        "...XKKKKZZZZ....",
    ],
    cloths: &[
        Cloth {
            rows: &["...ZXXKKKKKKZ...", "...XKKKKKKKKZ...", "...EmEmEmEmEm..."],
            top: 8,
            front: true,
            head: false,
            give: 1.0,
        },
        Cloth {
            rows: &[
                ".......Rm.......",
                ".......rm.......",
                ".......Rm.......",
                ".......rm.......",
                ".......rm.......",
                "........m.......",
                "........O.......",
            ],
            top: 6,
            front: true,
            head: true,
            give: 1.0,
        },
    ],
};

/// Three-quarters away and to the left: the back of the hood with a glimpse
/// of her cheek on the left, the capelet and the hood's tail.
const EMBER_NORTH_WEST: Dress = Dress {
    body: [
        ".....A.VA.V.....",
        "...J.OEOOEO.J...",
        "...HmrRRRRrmH...",
        "....fmrrrRRrm...",
        "....fmrrrrRrm...",
        "....fmmrrrrmm...",
        ".....mmmrmmm....",
        "....XKKKKZZZZ...",
        "....XKKKKZZZZ...",
        "....mmmmmmmmm...",
        "....XKKKKZZZZ...",
    ],
    cloths: &[
        Cloth {
            rows: &[".....ZKKKKKXXZ..", ".....ZKKKKKKKX..", ".....EmEmEmEmE.."],
            top: 8,
            front: true,
            head: false,
            give: 1.0,
        },
        Cloth {
            rows: &[
                "........mR......",
                "........mr......",
                "........mR......",
                "........mr......",
                "........mr......",
                "........m.......",
                "........O.......",
            ],
            top: 6,
            front: true,
            head: true,
            give: 1.0,
        },
    ],
};

/// Side on, facing left: her face at the hood's opening on the left, the
/// hood's tail hanging behind on the right.
const EMBER_WEST: Dress = Dress {
    body: [
        "......AV.A......",
        "......OOEO...J..",
        ".....rRRRrm..H..",
        "....ffBrrRrmH...",
        "....fefrrRrm....",
        "....fffrrrmm....",
        ".....ffrrmm.....",
        "....KYOKKKXZ....",
        "....ZKKKXKZE....",
        "....mmOmmmm.....",
        "....XKKKKZ......",
    ],
    cloths: &[
        Cloth {
            rows: &["..........ZZ....", "..........KKZ...", ".........KKKK...", "..........EmE..."],
            top: 8,
            front: false,
            head: false,
            give: 1.0,
        },
        Cloth {
            rows: &[
                "............r...",
                "............m...",
                "............mr..",
                ".............r..",
                ".............O..",
            ],
            top: 5,
            front: false,
            head: true,
            give: 1.0,
        },
    ],
};

/// Three-quarters toward the camera and to the left: her face turned left,
/// the hood's tail falling back on the right.
const EMBER_SOUTH_WEST: Dress = Dress {
    body: [
        "....V.AV.A......",
        "..J.OEOOEO...J..",
        "..HmrRRRRRrm.H..",
        "..HrrrrrrRRrH...",
        "...mffffBrRr....",
        "...mfefefrrm....",
        "...mffffrmm.....",
        "...ZKYOKKKKXZ...",
        "...mXKKKKKZZm...",
        "....mmOmmmmm....",
        "....XKKKKKZZ....",
    ],
    cloths: &[
        Cloth {
            rows: &["....ZZZZZZZZZ...", "....KKKKKKKKKZ..", "....KKKKKKKKKZ..", "....mEmEmEmEmE.."],
            top: 8,
            front: false,
            head: false,
            give: 1.0,
        },
        Cloth {
            rows: &["............r...", "............mr..", ".............m..", ".............O.."],
            top: 5,
            front: false,
            head: true,
            give: 1.0,
        },
    ],
};

// --- Moon Wyrm -------------------------------------------------------
//
// A pale silver hood with long branching pearl horns, a night-blue mantle
// sewn with pale scales that falls to her heels and trails as she moves,
// a pearl clasp, and a pale silver-white robe belted and trimmed in
// silver: cool moonlight, never sand.

/// Facing the camera: the branching pearl horns rising from the silver hood,
/// the night-blue mantle clasped with a pearl and falling behind her.
const MOON_SOUTH: Dress = Dress {
    body: [
        "..Q..Q....Q..Q..",
        "..QQQ......QQQ..",
        "...QQWWVVVDQQ...",
        "...qWVVVVVVDq...",
        "....VNffffND....",
        "....VfeffefD....",
        "....DVffffVD....",
        "...MNxNIiNxNM...",
        "...MNZZZZzzNM...",
        "....2333i332....",
        "....ZZZZZzzz....",
    ],
    cloths: &[Cloth {
        rows: &[
            "...MNNNNNNNNM...",
            "..MNxNNNxNNNxM..",
            "..MNNcNNNcNNNM..",
            "..MNNNxNNNxNNM..",
            ".MNcNNNcNNNcNNM.",
            ".MNNxNNNxNNNxNM.",
        ],
        top: 8,
        front: false,
        head: false,
        give: 1.0,
    }],
};

/// Three-quarters toward the camera and to the right: her face turned right,
/// the mantle trailing out behind on the left.
const MOON_SOUTH_EAST: Dress = Dress {
    body: [
        "..Q..Q.....Q..Q.",
        "..QQQ.......QQQ.",
        "...QQWWVVVD.QQ..",
        "...qWVVVVVVVDq..",
        "....VVVNffffD...",
        "....DVVfefefD...",
        ".....DDVffffD...",
        "...MNxNNNIiNM...",
        "...MNZZZZZzzM...",
        "....23333i32....",
        "....ZZZZZzzz....",
    ],
    cloths: &[Cloth {
        rows: &[
            "...MNNNNNNNNM...",
            "..MNxNNNxNNNM...",
            "..MNNcNNNcNNM...",
            "..MNNNxNNNxNM...",
            ".MNcNNNcNNNcM...",
            ".MNNxNNNxNNNM...",
        ],
        top: 8,
        front: false,
        head: false,
        give: 1.0,
    }],
};

/// Side on, facing right: the pearl horn sweeping back over the hood in two
/// tines, the long mantle hanging and trailing behind.
const MOON_EAST: Dress = Dress {
    body: [
        "...Q.Q..........",
        "...QQQWVVD......",
        "....QWVVVVD.....",
        "....DVVVVNff....",
        "....DVVVVfef....",
        "....DDVVVfff....",
        ".....DDVVff.....",
        "....MNxNNIiN....",
        "....MNNZZZzz....",
        ".....2333i32....",
        ".....ZZZZZzz....",
    ],
    cloths: &[Cloth {
        rows: &[
            "....MN..........",
            "...MxN..........",
            "...NNcN.........",
            "..MNNNN.........",
            "..McNNNN........",
            "..MNxNN.........",
        ],
        top: 8,
        front: false,
        head: false,
        give: 1.0,
    }],
};

/// Three-quarters away and to the right: the back of the hood between the
/// horns, a glimpse of her cheek, the scaled mantle down her back.
const MOON_NORTH_EAST: Dress = Dress {
    body: [
        "..Q..Q....Q..Q..",
        "..QQQ......QQQ..",
        "...QQWVVVVDQQ...",
        "...qWVVVVVVfq...",
        "...DVVVVVVDf....",
        "...DDVVVVDDf....",
        "....DDDVDDD.....",
        "...ZZZZZzzzz....",
        "...ZZZZZzzzz....",
        "...233333332....",
        "...ZZZZZzzzz....",
    ],
    cloths: &[Cloth {
        rows: &[
            "..MNNNNNNNM.....",
            "..NNxNNNxNM.....",
            "..NNNcNNNcM.....",
            "..NNNNxNNNM.....",
            "..NcNNNcNNNM....",
            ".MNNxNNNxNNM....",
        ],
        top: 8,
        front: true,
        head: false,
        give: 1.0,
    }],
};

/// Away from the camera: the horns' four tines over the silver hood, the
/// night-blue mantle sewn with pale scales over her back.
const MOON_NORTH: Dress = Dress {
    body: [
        "..Q..Q....Q..Q..",
        "..QQQ......QQQ..",
        "...QQWWVVVDQQ...",
        "...qWVVVVVVDq...",
        "....VVVVVVVD....",
        "....DVVVVVDD....",
        ".....DDVVDD.....",
        "...ZZZZZzzzz....",
        "...ZZZZZzzzz....",
        "...233333332....",
        "...ZZZZZzzzz....",
    ],
    cloths: &[Cloth {
        rows: &[
            "...MNNNNNNNNM...",
            "...NxNNNxNNNN...",
            "...NNcNNNcNNN...",
            "...NNNxNNNxNN...",
            "..McNNNcNNNcNM..",
            "..MNxNNNxNNNxM..",
        ],
        top: 8,
        front: true,
        head: false,
        give: 1.0,
    }],
};

/// Three-quarters away and to the left: the back of the hood, a glimpse of
/// her cheek on the left, the scaled mantle down her back.
const MOON_NORTH_WEST: Dress = Dress {
    body: [
        "..Q..Q....Q..Q..",
        "..QQQ......QQQ..",
        "...QQDVVVVWQQ...",
        "...qfVVVVVVWq...",
        "....fDVVVVVVD...",
        "....fDDVVVVDD...",
        ".....DDDVDDD....",
        "....ZZZZZzzzz...",
        "....ZZZZZzzzz...",
        "....233333332...",
        "....ZZZZZzzzz...",
    ],
    cloths: &[Cloth {
        rows: &[
            ".....MNNNNNNNM..",
            ".....MNNxNNNxN..",
            ".....MNNNcNNNN..",
            ".....MxNNNxNNN..",
            "....MNNcNNNcNN..",
            "....MNNNxNNNxNM.",
        ],
        top: 8,
        front: true,
        head: false,
        give: 1.0,
    }],
};

/// Side on, facing left: the pearl horn sweeping back over the right, the
/// mantle trailing behind.
const MOON_WEST: Dress = Dress {
    body: [
        "..........Q.Q...",
        "......DVVWQQQ...",
        ".....DVVVVWQ....",
        "....ffNVVVVD....",
        "....fefVVVVD....",
        "....fffVVVDD....",
        ".....ffVVDD.....",
        "....NiINNxNM....",
        "....zzZZZNNM....",
        "....23i3332.....",
        "....ZZZZZzz.....",
    ],
    cloths: &[Cloth {
        rows: &[
            "..........NM....",
            "..........NNM...",
            ".........NNNN...",
            ".........NxNNM..",
            "........NNNcNM..",
            ".........NNNxM..",
        ],
        top: 8,
        front: false,
        head: false,
        give: 1.0,
    }],
};

/// Three-quarters toward the camera and to the left: her face turned left,
/// the mantle trailing out behind on the right.
const MOON_SOUTH_WEST: Dress = Dress {
    body: [
        ".Q..Q.....Q..Q..",
        ".QQQ.......QQQ..",
        "..QQ.DVVVWWQQ...",
        "..qDVVVVVVVWq...",
        "...DffffNVVV....",
        "...DfefefVVD....",
        "...DffffVDD.....",
        "...MNiINNNxNM...",
        "...MZZZZZzzNM...",
        "....23i33332....",
        "....ZZZZZzzz....",
    ],
    cloths: &[Cloth {
        rows: &[
            "...MNNNNNNNNM...",
            "...MxNNNxNNNxM..",
            "...MNcNNNcNNNM..",
            "...MNNxNNNxNNM..",
            "...MNNNcNNNcNNM.",
            "...MxNNNxNNNxNM.",
        ],
        top: 8,
        front: false,
        head: false,
        give: 1.0,
    }],
};

pub(super) const EMBER_PRIESTESS: Wear = Wear {
    key: &EMBER_KEY,
    dresses: Some([
        EMBER_SOUTH,
        EMBER_SOUTH_EAST,
        EMBER_EAST,
        EMBER_NORTH_EAST,
        EMBER_NORTH,
        EMBER_NORTH_WEST,
        EMBER_WEST,
        EMBER_SOUTH_WEST,
    ]),
    sleeve: ROBE,
    hand: SKIN,
    hem: [
        &[(SAND_LIGHT, ROBE), (SAND, ROBE_DEEP), (TAN, EMBER)],
        &[(SAND_LIGHT, ORANGE), (SAND, EMBER), (TAN, MAROON)],
        &[(BARK_DARK, ROBE_DEEP), (COAL, COAL)],
    ],
    flicker: [&[(FLAME_B, CLEAR)], &[(FLAME_A, CLEAR)]],
};

pub(super) const MOON_WYRM: Wear = Wear {
    key: &MOON_KEY,
    dresses: Some([
        MOON_SOUTH,
        MOON_SOUTH_EAST,
        MOON_EAST,
        MOON_NORTH_EAST,
        MOON_NORTH,
        MOON_NORTH_WEST,
        MOON_WEST,
        MOON_SOUTH_WEST,
    ]),
    sleeve: MOON_ROBE_SHADE,
    hand: SKIN,
    hem: [
        &[(SAND_LIGHT, MOON_ROBE), (SAND, MOON_ROBE_SHADE), (TAN, MOON_ROBE_SHADE)],
        &[(SAND_LIGHT, STONE_LIGHT), (SAND, STONE), (TAN, STONE)],
        &[(BARK_DARK, STONE_DARK), (COAL, NAVY)],
    ],
    flicker: [&[], &[]],
};

/// Every outfit's art, for the tests.
#[cfg(test)]
pub(super) const ALL: [&Wear; 2] = [&EMBER_PRIESTESS, &MOON_WYRM];
