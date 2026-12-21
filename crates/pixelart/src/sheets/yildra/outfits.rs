//! Yildra's outfits (see [`crate::Outfit`]): each drawn by hand from all
//! eight sides over her own legs, grips and moves, so a skin turns, walks
//! and strikes exactly as she does and holds the same blades.

use super::{Dress, Streamer, Wear};
use crate::canvas::{Rgba, rgb};
use crate::palette::{BARK, BARK_DARK, SKIN, STONE, STONE_DARK};

// --- Crimson Fox ---------------------------------------------------------
//
// A red-orange fox hood with two tall black-tipped ears and the fox's
// muzzle jutting over her brow, a white scarf wound high whose two
// streaming tails end in fox-tail tips (a red-orange brush with a white
// end), a russet jerkin and a black sash, over dark breeches and black
// "fox-sock" boots.

const EAR_TIP: Rgba = rgb(0x2e1c24);
const FOX_LIGHT: Rgba = rgb(0xf48a42);
const FOX: Rgba = rgb(0xdc5a2a);
const FOX_DARK: Rgba = rgb(0x9c3424);
const SCARF_SHADE: Rgba = rgb(0xd4c8c2);
const RUSSET_LIGHT: Rgba = rgb(0xb4523a);
const RUSSET: Rgba = rgb(0x8c3a2c);
const RUSSET_DARK: Rgba = rgb(0x5e2624);
const SASH: Rgba = rgb(0x2c2430);
const SASH_LIGHT: Rgba = rgb(0x4c3e4c);
const FOX_BREECHES: Rgba = rgb(0x5a4448);
const FOX_BREECHES_DARK: Rgba = rgb(0x3e3036);
const FOX_BOOT: Rgba = rgb(0x3a2a30);
const FOX_BOOT_DARK: Rgba = rgb(0x2a1e26);

const FOX_KEY: [(char, Rgba); 10] = [
    ('e', EAR_TIP),
    ('A', FOX_LIGHT),
    ('a', FOX),
    ('q', FOX_DARK),
    ('x', SCARF_SHADE),
    ('C', RUSSET_LIGHT),
    ('c', RUSSET),
    ('d', RUSSET_DARK),
    ('K', SASH),
    ('j', SASH_LIGHT),
];

/// The scarf's tails from the front, flicking out at her sides, each
/// ending in a fox's brush.
const FOX_TAILS_SOUTH: Streamer = Streamer {
    states: [
        (8, &["............wx..", ".............a..", ".............w.."]),
        (7, &[".............x..", "............wx..", ".............aA.", "..............w."]),
        (
            5,
            &[
                "..A.............",
                "..aw............",
                "...xw.......wx..",
                "............xA..",
                "..............aw",
            ],
        ),
        (
            5,
            &[
                "................",
                ".w..............",
                ".aAw.........wA.",
                "...x.........xaw",
                "................",
            ],
        ),
    ],
    front: false,
};

const FOX_TAILS_SOUTH_EAST: Streamer = Streamer {
    states: [
        (7, &["...wx...........", "...wx...........", "...a............", "...w............"]),
        (7, &["..wxx...........", "..wx............", "..aA............", "..w............."]),
        (6, &["..w.............", ".Aaxw...........", ".wwx............", "..x............."]),
        (6, &["................", "wAawx...........", ".wwx............", ".x.............."]),
    ],
    front: false,
};

const FOX_TAILS_EAST: Streamer = Streamer {
    states: [
        (
            7,
            &[
                "...wx...........",
                "...wx...........",
                "..wx............",
                "..aA............",
                "..w.............",
            ],
        ),
        (
            7,
            &[
                "..wxx...........",
                "..wx............",
                ".wx.............",
                ".aA.............",
                ".w..............",
            ],
        ),
        (7, &["..wwx...........", ".x...wx.........", "aA..aA..........", "w...w..........."]),
        (
            6,
            &[
                "w...............",
                "aAwx............",
                "....wx..........",
                "...aA...........",
                "...w............",
            ],
        ),
    ],
    front: false,
};

const FOX_TAILS_NORTH_EAST: Streamer = Streamer {
    states: [
        (8, &[".....wx.........", ".....xw.........", "....aA..........", "....w..........."]),
        (
            7,
            &[
                ".....wx.........",
                "....wx..........",
                "...wx...........",
                "..aA............",
                "..w.............",
            ],
        ),
        (7, &["..wwxx..........", ".x....w.........", "aA...aA.........", "w....w.........."]),
        (
            6,
            &[
                "w...............",
                "aAwwx...........",
                "....xw..........",
                "....aA..........",
                "....w...........",
            ],
        ),
    ],
    front: true,
};

const FOX_TAILS_NORTH: Streamer = Streamer {
    states: [
        (8, &[".......wx.......", ".......wx.......", "......Aaq.......", ".......w........"]),
        (8, &[".......wx.......", "......wx........", ".....Aaq........", "......w........."]),
        (7, &[".....wx..xw.....", "..wwx......xww..", ".aA..........Aa.", ".w............w."]),
        (6, &[".w............w.", ".aAw........wAa.", "....xww..wwx...."]),
    ],
    front: true,
};

const FOX_TAILS_NORTH_WEST: Streamer = Streamer {
    states: [
        (8, &[".........wx.....", ".........xw.....", "..........aA....", "...........w...."]),
        (
            7,
            &[
                ".........wx.....",
                "..........wx....",
                "...........wx...",
                "............aA..",
                ".............w..",
            ],
        ),
        (7, &["..........wwxx..", ".........w....x.", ".........aA...aA", "..........w....w"]),
        (
            6,
            &[
                "...............w",
                "...........wwxaA",
                "..........wx....",
                "..........aA....",
                "...........w....",
            ],
        ),
    ],
    front: true,
};

const FOX_TAILS_WEST: Streamer = Streamer {
    states: [
        (
            7,
            &[
                "...........wx...",
                "...........wx...",
                "............wx..",
                "............aA..",
                ".............w..",
            ],
        ),
        (
            7,
            &[
                "...........wxx..",
                "............wx..",
                ".............wx.",
                ".............aA.",
                "..............w.",
            ],
        ),
        (7, &["...........wwx..", ".........wx...x.", "..........aA..aA", "...........w...w"]),
        (
            6,
            &[
                "...............w",
                "............wxaA",
                "..........wx....",
                "...........aA...",
                "............w...",
            ],
        ),
    ],
    front: false,
};

const FOX_TAILS_SOUTH_WEST: Streamer = Streamer {
    states: [
        (7, &["...........wx...", "...........wx...", "............a...", "............w..."]),
        (7, &["...........wxx..", "............wx..", "............aA..", ".............w.."]),
        (6, &[".............w..", "...........wxaA.", "............wwx.", ".............x.."]),
        (6, &["................", "...........wxaAw", "............wwx.", "..............x."]),
    ],
    front: false,
};

const FOX_SOUTH: Dress = Dress {
    body: [
        "....e......e....",
        "....eA....ae....",
        "....AYaaaaYq....",
        "....AawffwAq....",
        "....afeffefq....",
        "....qwffffwq....",
        "...xwwwwwwwwx...",
        "...ddCCCCcccd...",
        "....dCCcCccd....",
        "....KKKjKKKK....",
        "....dCCCcccd....",
    ],
    streamers: &[FOX_TAILS_SOUTH],
};

const FOX_SOUTH_EAST: Dress = Dress {
    body: [
        ".....e....e.....",
        ".....ea..Ae.....",
        "....AaYaaYaq....",
        "....AaaawffAae..",
        "....qaawfefef...",
        "....qqqwfffw....",
        "...xwwwwwwwwx...",
        "...ddCCCCcccdd..",
        "....dCCCCcccd...",
        "....KKKKjKKKK...",
        "....dCCCCcccd...",
    ],
    streamers: &[FOX_TAILS_SOUTH_EAST],
};

const FOX_EAST: Dress = Dress {
    body: [
        ".....e.e........",
        ".....eAea.......",
        "....AaaaaaAAe...",
        "....qaaaawff....",
        "....qqaawfef....",
        "....qqqqwff.....",
        "....xwwwwwx.....",
        ".....dCCCcc.....",
        ".....dCCCcc.....",
        ".....KKKjKK.....",
        ".....dCCCcc.....",
    ],
    streamers: &[FOX_TAILS_EAST],
};

const FOX_NORTH_EAST: Dress = Dress {
    body: [
        ".....e....e.....",
        ".....ea..ae.....",
        "....AaaaaaaAq...",
        "....Aaaaaaaaq...",
        "....aaaaaaqwf...",
        ".....qqqqqqw....",
        "...ddxwwwwwxd...",
        "...ddCCCCCccdd..",
        "....dCCCCcccd...",
        "....KKKKKKKKK...",
        "....dCCCCcccd...",
    ],
    streamers: &[FOX_TAILS_NORTH_EAST],
};

const FOX_NORTH: Dress = Dress {
    body: [
        "....e......e....",
        "....ea....ae....",
        "....Aaaaaaaq....",
        "....Aaaaaaaq....",
        "....aaaaaaqq....",
        ".....qqqqqq.....",
        "...ddxwwwwxdd...",
        "...ddCCCCcccd...",
        "....dCCCCccd....",
        "....KKKKKKKK....",
        "....dCCCcccd....",
    ],
    streamers: &[FOX_TAILS_NORTH],
};

const FOX_NORTH_WEST: Dress = Dress {
    body: [
        ".....e....e.....",
        ".....ea..ae.....",
        "...AAaaaaaaq....",
        "...Aaaaaaaaq....",
        "...fwaaaaaqq....",
        "....wqqqqqq.....",
        "..ddxwwwwwxd....",
        "..ddCCCCCcccd...",
        "...dCCCCcccd....",
        "...KKKKKKKKK....",
        "...dCCCCcccd....",
    ],
    streamers: &[FOX_TAILS_NORTH_WEST],
};

const FOX_WEST: Dress = Dress {
    body: [
        "........e.e.....",
        ".......aeAe.....",
        "...eAAAaaaaaq...",
        "....ffwaaaaq....",
        "....fefwaaqq....",
        ".....ffwqqqq....",
        ".....xwwwwwx....",
        ".....dCCCcc.....",
        ".....dCCCcc.....",
        ".....KKjKKK.....",
        ".....dCCCcc.....",
    ],
    streamers: &[FOX_TAILS_WEST],
};

const FOX_SOUTH_WEST: Dress = Dress {
    body: [
        ".....e....e.....",
        ".....eA..ae.....",
        "....AaYaaYaq....",
        "..eAAffwaaaq....",
        "...fefefwaaq....",
        "....wfffwqqq....",
        "...xwwwwwwwwx...",
        "..ddCCCCCcccd...",
        "...dCCCCcccd....",
        "...KKKKjKKKK....",
        "...dCCCCcccd....",
    ],
    streamers: &[FOX_TAILS_SOUTH_WEST],
};

pub(super) const CRIMSON_FOX: Wear = Wear {
    key: &FOX_KEY,
    dresses: Some([
        FOX_SOUTH,
        FOX_SOUTH_EAST,
        FOX_EAST,
        FOX_NORTH_EAST,
        FOX_NORTH,
        FOX_NORTH_WEST,
        FOX_WEST,
        FOX_SOUTH_WEST,
    ]),
    sleeve: RUSSET,
    hand: SKIN,
    legs: &[
        (STONE, FOX_BREECHES),
        (STONE_DARK, FOX_BREECHES_DARK),
        (BARK, FOX_BOOT),
        (BARK_DARK, FOX_BOOT_DARK),
    ],
};

// --- Moonblade -------------------------------------------------------------
//
// No hood: silver-white hair gathered in a high ponytail that streams out
// behind her, a dark violet mask scarf over the lower face whose two tails
// stream from her nape, a black jerkin edged in silver with a silver
// crescent clasp at the breast, over slate breeches and black boots.

const HAIR_LIGHT: Rgba = rgb(0xf2f3fa);
const HAIR: Rgba = rgb(0xc6cadf);
const HAIR_SHADE: Rgba = rgb(0x8c90ae);
const MASK_LIGHT: Rgba = rgb(0x9a56bc);
const MASK: Rgba = rgb(0x70348e);
const MASK_DARK: Rgba = rgb(0x4c2266);
const JERKIN_LIGHT: Rgba = rgb(0x5a5274);
const JERKIN: Rgba = rgb(0x3c3652);
const MOON_EYES: Rgba = rgb(0x2c1c3c);
const MOON_BREECHES: Rgba = rgb(0x6e6890);
const MOON_BREECHES_DARK: Rgba = rgb(0x4c4766);
const MOON_BOOT: Rgba = rgb(0x3a344e);
const MOON_BOOT_DARK: Rgba = rgb(0x2a2540);

const MOON_KEY: [(char, Rgba); 9] = [
    ('W', HAIR_LIGHT),
    ('X', HAIR),
    ('Z', HAIR_SHADE),
    ('V', MASK_LIGHT),
    ('v', MASK),
    ('z', MASK_DARK),
    ('J', JERKIN_LIGHT),
    ('K', JERKIN),
    ('e', MOON_EYES),
];

/// The ponytail from the front, falling behind her head past her shoulder.
const PONYTAIL_SOUTH: Streamer = Streamer {
    states: [
        (
            1,
            &[
                ".........XW.....",
                "..........XZ....",
                "...........XZ...",
                "...........XZ...",
                "............XZ..",
                "............XZ..",
                "............Z...",
            ],
        ),
        (
            1,
            &[
                ".........XWX....",
                "..........XXZ...",
                "...........XXZ..",
                "............XZ..",
                ".............XZ.",
                ".............Z..",
                "................",
            ],
        ),
        (
            1,
            &[
                ".........XWXX...",
                "...........XXZ..",
                ".............XZ.",
                "..............XZ",
                "...............Z",
                "................",
            ],
        ),
        (
            1,
            &[
                ".........XWXXZ..",
                "............XXZ.",
                "..............XZ",
                "...............Z",
                "................",
            ],
        ),
    ],
    front: false,
};

/// The ponytail three-quarters toward the camera and to the right.
const PONYTAIL_SOUTH_EAST: Streamer = Streamer {
    states: [
        (
            1,
            &[
                ".....XX.........",
                "....XZ..........",
                "...XZ...........",
                "..XZ............",
                "..XZ............",
                "..XZ............",
                "...Z............",
            ],
        ),
        (
            1,
            &[
                ".....XX.........",
                "...XXZ..........",
                "..XZ............",
                ".XZ.............",
                ".XZ.............",
                ".Z..............",
                "................",
            ],
        ),
        (
            1,
            &[
                "....XXX.........",
                "..XXZZ..........",
                ".XZ.............",
                ".Z..............",
                "................",
            ],
        ),
        (1, &["...XXXX.........", ".XXZZ...........", ".Z..............", "................"]),
    ],
    front: false,
};

/// The ponytail side on, facing right, streaming out behind her.
const PONYTAIL_EAST: Streamer = Streamer {
    states: [
        (
            1,
            &[
                "...XX...........",
                "..XZ............",
                "..XZ............",
                "..XZ............",
                "..XZ............",
                "...Z............",
                "...Z............",
            ],
        ),
        (
            1,
            &[
                "..XXX...........",
                ".XZ.............",
                ".XZ.............",
                ".XZ.............",
                "..Z.............",
                "................",
            ],
        ),
        (1, &["..XXXX..........", ".XZZ............", ".Z..............", "................"]),
        (1, &[".XXXXX..........", ".ZZ.............", "................"]),
    ],
    front: false,
};

/// The ponytail three-quarters away and to the right, down her back.
const PONYTAIL_NORTH_EAST: Streamer = Streamer {
    states: [
        (
            1,
            &[
                "......W.........",
                ".....WX.........",
                ".....WX.........",
                ".....WX.........",
                "....WX..........",
                "....WX..........",
                "....X...........",
            ],
        ),
        (
            1,
            &[
                "......W.........",
                ".....WX.........",
                "....WX..........",
                "....WX..........",
                "...WX...........",
                "...X............",
                "................",
            ],
        ),
        (
            1,
            &[
                "......W.........",
                "....WWX.........",
                "...WX...........",
                "..WX............",
                ".WX.............",
                ".X..............",
                "................",
            ],
        ),
        (
            1,
            &[
                "......W.........",
                ".....WX.........",
                "...WWX..........",
                ".WWX............",
                ".X..............",
                "................",
            ],
        ),
    ],
    front: true,
};

/// The ponytail from behind, down her back and swinging as she runs.
const PONYTAIL_NORTH: Streamer = Streamer {
    states: [
        (
            1,
            &[
                "........W.......",
                "........WX......",
                "........WX......",
                "........WX......",
                "........WX......",
                "........WX......",
                "........X.......",
            ],
        ),
        (
            1,
            &[
                "........W.......",
                "........WX......",
                "........WX......",
                "........WX......",
                ".........WX.....",
                ".........WX.....",
                ".........X......",
            ],
        ),
        (
            1,
            &[
                "........W.......",
                ".......WX.......",
                "......WX........",
                ".....WX.........",
                "....WX..........",
                "...WX...........",
                "...X............",
            ],
        ),
        (
            1,
            &[
                "........W.......",
                "........WX......",
                ".........WX.....",
                "..........WX....",
                "...........WX...",
                "............WX..",
                "............X...",
            ],
        ),
    ],
    front: true,
};

/// The ponytail three-quarters away and to the left.
const PONYTAIL_NORTH_WEST: Streamer = Streamer {
    states: [
        (
            1,
            &[
                ".........W......",
                ".........XW.....",
                ".........XW.....",
                ".........XW.....",
                "..........XW....",
                "..........XW....",
                "...........X....",
            ],
        ),
        (
            1,
            &[
                ".........W......",
                ".........XW.....",
                "..........XW....",
                "..........XW....",
                "...........XW...",
                "............X...",
                "................",
            ],
        ),
        (
            1,
            &[
                ".........W......",
                ".........XWW....",
                "...........XW...",
                "............XW..",
                ".............XW.",
                "..............X.",
                "................",
            ],
        ),
        (
            1,
            &[
                ".........W......",
                ".........XW.....",
                "..........XWW...",
                "............XWW.",
                "..............X.",
                "................",
            ],
        ),
    ],
    front: true,
};

/// The ponytail side on, facing left.
const PONYTAIL_WEST: Streamer = Streamer {
    states: [
        (
            1,
            &[
                "...........XX...",
                "............ZX..",
                "............ZX..",
                "............ZX..",
                "............ZX..",
                "............Z...",
                "............Z...",
            ],
        ),
        (
            1,
            &[
                "...........XXX..",
                ".............ZX.",
                ".............ZX.",
                ".............ZX.",
                ".............Z..",
                "................",
            ],
        ),
        (1, &["..........XXXX..", "............ZZX.", "..............Z.", "................"]),
        (1, &["..........XXXXX.", ".............ZZ.", "................"]),
    ],
    front: false,
};

/// The ponytail three-quarters toward the camera and to the left.
const PONYTAIL_SOUTH_WEST: Streamer = Streamer {
    states: [
        (
            1,
            &[
                ".........XX.....",
                "..........ZX....",
                "...........ZX...",
                "............ZX..",
                "............ZX..",
                "............ZX..",
                "............Z...",
            ],
        ),
        (
            1,
            &[
                ".........XX.....",
                "..........ZXX...",
                "............ZX..",
                ".............ZX.",
                ".............ZX.",
                "..............Z.",
                "................",
            ],
        ),
        (
            1,
            &[
                ".........XXX....",
                "..........ZZXX..",
                ".............ZX.",
                "..............Z.",
                "................",
            ],
        ),
        (1, &[".........XXXX...", "...........ZZXX.", "..............Z.", "................"]),
    ],
    front: false,
};

/// The mask's tails from the front, flicking out at her left.
const MASK_TAILS_SOUTH: Streamer = Streamer {
    states: [
        (7, &["..v.............", "..z............."]),
        (7, &["..v.............", ".vz.............", ".z.............."]),
        (6, &["................", ".vV.............", ".zv.............", "..z............."]),
        (6, &[".z..............", ".vVv............", "..z.............", "................"]),
    ],
    front: false,
};

/// The mask's tails three-quarters toward the camera and to the right.
const MASK_TAILS_SOUTH_EAST: Streamer = Streamer {
    states: [
        (6, &["...vz...........", "...v............", "...z............"]),
        (6, &["..vVz...........", "..vz............", "..z............."]),
        (6, &["..vVz...........", ".vz.............", ".z.............."]),
        (6, &[".z..............", ".vVz............", "..vz............"]),
    ],
    front: false,
};

/// The mask's tails side on, facing right.
const MASK_TAILS_EAST: Streamer = Streamer {
    states: [
        (6, &["...vz...........", "...v............", "...z............"]),
        (6, &["..vVz...........", "..vz............", ".z.............."]),
        (6, &["..vVVz..........", "vvz.............", "................"]),
        (6, &["vz..............", ".vVVz...........", "...vz..........."]),
    ],
    front: false,
};

/// The mask's tails three-quarters away and to the right.
const MASK_TAILS_NORTH_EAST: Streamer = Streamer {
    states: [
        (7, &[".....vz.........", "....v.z.........", "....z..........."]),
        (7, &["....vvz.........", "...vz.z.........", "...z............"]),
        (7, &["..vvVz..........", ".vz..z..........", "z..............."]),
        (6, &[".z..............", ".vVvz...........", "...vz.z.........", "................"]),
    ],
    front: true,
};

/// The mask's tails from behind, knotted at her nape.
const MASK_TAILS_NORTH: Streamer = Streamer {
    states: [
        (7, &[".......vz.......", ".......v.z......", "................"]),
        (7, &[".......vz.......", "......v..z......", "................"]),
        (6, &["..............z.", "..zv......vVvz..", "...z............"]),
        (6, &[".z..............", "..zvVv......vz..", "............z..."]),
    ],
    front: true,
};

/// The mask's tails three-quarters away and to the left.
const MASK_TAILS_NORTH_WEST: Streamer = Streamer {
    states: [
        (7, &[".........zv.....", ".........z.v....", "...........z...."]),
        (7, &[".........zvv....", ".........z.zv...", "............z..."]),
        (7, &["..........zVvv..", "..........z..zv.", "...............z"]),
        (6, &["..............z.", "...........zvVv.", ".........z.zv...", "................"]),
    ],
    front: true,
};

/// The mask's tails side on, facing left.
const MASK_TAILS_WEST: Streamer = Streamer {
    states: [
        (6, &["...........zv...", "............v...", "............z..."]),
        (6, &["...........zVv..", "............zv..", "..............z."]),
        (6, &["..........zVVv..", ".............zvv", "................"]),
        (6, &["..............zv", "...........zVVv.", "...........zv..."]),
    ],
    front: false,
};

/// The mask's tails three-quarters toward the camera and to the left.
const MASK_TAILS_SOUTH_WEST: Streamer = Streamer {
    states: [
        (6, &["...........zv...", "............v...", "............z..."]),
        (6, &["...........zVv..", "............zv..", ".............z.."]),
        (6, &["...........zVv..", ".............zv.", "..............z."]),
        (6, &["..............z.", "............zVv.", "............zv.."]),
    ],
    front: false,
};

const MOON_SOUTH: Dress = Dress {
    body: [
        ".......vW.......",
        ".....WWXWX......",
        "....WWXWWXXZ....",
        "....WXfWffXZ....",
        "....XfeffefZ....",
        "....ZvVVVvvZ....",
        "...ZvvVVVvvvZ...",
        "...3JJJw4KKK3...",
        "....KJJ4KKKK....",
        "....zvvvvvzz....",
        "....43333ZZZ....",
    ],
    streamers: &[PONYTAIL_SOUTH, MASK_TAILS_SOUTH],
};

const MOON_SOUTH_EAST: Dress = Dress {
    body: [
        "......vW........",
        "....WWXWX.......",
        "....WWXWWXXZ....",
        "....WXWXfWffZ...",
        "....XXZfefefZ...",
        "....ZZzvVVVvv...",
        "...ZZvvVVVvvvz..",
        "...3JJJJw4KKK3..",
        "....KJJJ4KKKK...",
        "....zvvvvvvzz...",
        "....433333ZZZ...",
    ],
    streamers: &[PONYTAIL_SOUTH_EAST, MASK_TAILS_SOUTH_EAST],
};

const MOON_EAST: Dress = Dress {
    body: [
        "....vW..........",
        "....WWWXX.......",
        "....XWWWXXW.....",
        "....ZXWXXWff....",
        "....ZXXZfef.....",
        "....ZZzvVVVv....",
        "....ZzvVVvv.....",
        ".....3Jw4K3.....",
        ".....JJ4KKK.....",
        ".....zvvvvz.....",
        ".....43333Z.....",
    ],
    streamers: &[PONYTAIL_EAST, MASK_TAILS_EAST],
};

const MOON_NORTH_EAST: Dress = Dress {
    body: [
        "......vW........",
        "....XXXWX.......",
        "....WXZXXXZZ....",
        "....XZXXZXXZZ...",
        "....ZXZXZXZfZ...",
        ".....ZZZZZzv....",
        "...3JzvvVvzJJ3..",
        "...3JJJJJKKKK3..",
        "....KJJJJKKKK...",
        "....zvvvvvvzz...",
        "....433333ZZZ...",
    ],
    streamers: &[PONYTAIL_NORTH_EAST, MASK_TAILS_NORTH_EAST],
};

const MOON_NORTH: Dress = Dress {
    body: [
        ".......vW.......",
        ".....XXXWX......",
        "....WXZXXXZZ....",
        "....XZXXZXZZ....",
        "....ZXZXZXZZ....",
        ".....ZZZZZZ.....",
        "...3JzvVVvzJ3...",
        "...3JJJJKKKK3...",
        "....KJJJKKKK....",
        "....zvvvvvzz....",
        "....4333ZZZZ....",
    ],
    streamers: &[PONYTAIL_NORTH, MASK_TAILS_NORTH],
};

const MOON_NORTH_WEST: Dress = Dress {
    body: [
        "........vW......",
        ".....XXXWX......",
        "....WXZXXXZZ....",
        "...XXZXXZXZZ....",
        "...fZXZXZXZZ....",
        "....vZZZZZZ.....",
        "..3JzvVvvzJJ3...",
        "..3JJJJJKKKK3...",
        "...KJJJJKKKK....",
        "...zvvvvvvzz....",
        "...43333ZZZZ....",
    ],
    streamers: &[PONYTAIL_NORTH_WEST, MASK_TAILS_NORTH_WEST],
};

const MOON_WEST: Dress = Dress {
    body: [
        "..........Wv....",
        ".......WWWXX....",
        ".....WXWWXXZ....",
        "....ffWXXWXZ....",
        ".....fefZXXZ....",
        "....vVVVvzZZ....",
        ".....vVVvzZ.....",
        ".....3w4KK3.....",
        ".....J4JKKK.....",
        ".....zvvvvz.....",
        ".....43333Z.....",
    ],
    streamers: &[PONYTAIL_WEST, MASK_TAILS_WEST],
};

const MOON_SOUTH_WEST: Dress = Dress {
    body: [
        "........Wv......",
        ".......WXWXX....",
        "....WWXWWXXZ....",
        "...WffWfXWXZ....",
        "...XfefefXXZ....",
        "...vVVVvvzZZ....",
        "..zvVVVvvvzZZ...",
        "..3JJJw4KKKK3...",
        "...KJJ4KKKKK....",
        "...zvvvvvvzz....",
        "...4333333ZZ....",
    ],
    streamers: &[PONYTAIL_SOUTH_WEST, MASK_TAILS_SOUTH_WEST],
};

pub(super) const MOONBLADE: Wear = Wear {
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
    sleeve: JERKIN_LIGHT,
    hand: SKIN,
    legs: &[
        (STONE, MOON_BREECHES),
        (STONE_DARK, MOON_BREECHES_DARK),
        (BARK, MOON_BOOT),
        (BARK_DARK, MOON_BOOT_DARK),
    ],
};

/// Every outfit's art, for the tests.
#[cfg(test)]
pub(super) const ALL: [&Wear; 2] = [&CRIMSON_FOX, &MOONBLADE];
