//! Yildra, the Duelist, drawn from all eight sides of the isometric view
//! (see [`crate::FACINGS`]): a snug charcoal hood whose pointed tip is swept
//! back like a spark's tail, a sky-blue scarf pulled up over her chin whose
//! two long tails stream out behind her, a dark leather jerkin and a blue
//! sash knotted with gold, with two daggers, a katana or a fan of throwing
//! knives.
//!
//! Each facing is drawn by hand in layers, as Tamrin is (see
//! [`super::tamrin`]): the body (hood, face, scarf, jerkin and sash), the
//! scarf's tails in four states (hanging, stirring and two flutters as they
//! stream), the legs in each step, and both arms, each placed by a grip
//! (where the hand is and where its blade points). Her blows leave a
//! crackling ice-white arc: she fights with lightning.

use crate::Outfit;
use crate::canvas::{CLEAR, Canvas, Rgba};
use crate::palette::{COAL, FROST, GOLD, ICE, OUTLINE, SKIN, STEEL, STONE, STONE_LIGHT, WHITE, art};

/// What Yildra fights with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arms {
    Daggers,
    Katana,
    Knives,
}

/// One hand at one moment: the hand's pixel, the direction its blade
/// points (one of eight, a step of -1, 0 or 1 on each axis), and whether
/// it is drawn in front of the body.
#[derive(Clone, Copy)]
struct Hand {
    at: (i32, i32),
    dir: (i32, i32),
    front: bool,
}

const fn h(x: i32, y: i32, dx: i32, dy: i32, front: bool) -> Hand {
    Hand { at: (x, y), dir: (dx, dy), front }
}

/// What a hand holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    /// A short dagger, held point out.
    Dagger,
    /// The katana bare.
    Katana,
    /// The hand on the katana's hilt, the blade still in its black
    /// scabbard (which runs on along `dir`).
    Sheathed,
    /// The empty scabbard, held at the hip.
    Scabbard,
    /// Three throwing knives fanned out.
    Fan,
    /// The knives just let go: a streak flying on along `dir`.
    Flung,
    /// An empty hand.
    Open,
}

/// The scarf's tails in one state, from frame row `.0` down.
type Tails = (i32, &'static [&'static str]);

/// One of the eight facings, drawn by hand.
struct Side {
    /// Hood, face, scarf, jerkin and sash: frame rows 1 to 11.
    body: [&'static str; 11],
    /// The scarf's tails: hanging, stirring, then two flutters as they
    /// stream behind her.
    tails: [Tails; 4],
    /// The tails hang over the body (seen from behind) rather than behind it.
    tails_front: bool,
    /// The legs, frame rows 12 to 14: standing, then the walk (contact,
    /// pass, contact with the other foot, pass), then the lunge of a blow.
    legs: [[&'static str; 3]; 6],
    /// The right shoulder, then the left: where each arm starts.
    shoulders: [(i32, i32); 2],
    /// Per weapon (daggers, katana, knives), per moment (held, wind-up,
    /// blow, follow-through): the right hand, then the left.
    hands: [[[Hand; 2]; 4]; 3],
}

// Charcoal breeches (lit on the left) over soft brown boots.
const FRONT_STAND: [&str; 3] = [".....21..21.....", ".....Bb..Bb.....", ".....bb..bb....."];
const FRONT_STEP_A: [&str; 3] = [".....21..21.....", ".....Bb..bb.....", "....Bbb........."];
const FRONT_STEP_B: [&str; 3] = [".....21..21.....", ".....Bb..Bb.....", "..........bbb..."];
const FRONT_LUNGE: [&str; 3] = ["....21....21....", "...Bb......Bb...", "...bb......bb..."];

const BACK_STAND: [&str; 3] = [".....21..21.....", ".....Bb..Bb.....", ".....bb..bb....."];
const BACK_STEP_A: [&str; 3] = [".....21..21.....", ".....bb..Bb.....", ".........bb....."];
const BACK_STEP_B: [&str; 3] = [".....21..21.....", ".....Bb..bb.....", ".....bb........."];
const BACK_LUNGE: [&str; 3] = ["....21....21....", "...Bb......Bb...", "...bb......bb..."];

/// Facing the camera: the hood's tip over her brow, her eyes over the
/// scarf, the tails flicking out at her sides, a dagger in each hand.
const SOUTH: Side = Side {
    body: [
        ".......32.......",
        ".....33221......",
        "....3322211.....",
        "....32ffff21....",
        "....2foffof1....",
        "....1UUUUuu1....",
        "...11UUUUuuu1...",
        "...bbBBBBbbbb...",
        "....bBBtBbbb....",
        "....UUUyuuuu....",
        "....bBBBbbbb....",
    ],
    tails: [
        (8, &["............uu..", ".............u.."]),
        (7, &[".............u..", "............uu..", ".............u.."]),
        (6, &["..U.............", "..Uu........uU..", "............uu..", "..............u."]),
        (6, &["................", ".uU..........Uu.", "..u.........uu..", "................"]),
    ],
    tails_front: false,
    legs: [FRONT_STAND, FRONT_STEP_A, FRONT_STAND, FRONT_STEP_B, FRONT_STAND, FRONT_LUNGE],
    shoulders: [(3, 8), (12, 8)],
    hands: [
        [
            [h(4, 10, -1, 1, true), h(11, 10, 1, 1, true)],
            [h(3, 7, 0, -1, true), h(12, 7, 0, -1, true)],
            [h(10, 11, 1, 1, true), h(5, 11, -1, 1, true)],
            [h(3, 11, -1, 0, true), h(12, 11, 1, 0, true)],
        ],
        [
            [h(2, 10, 0, -1, true), h(11, 10, 1, 1, true)],
            [h(9, 10, 1, 0, true), h(11, 11, 1, 1, true)],
            [h(5, 11, -1, 1, true), h(11, 10, 1, 1, true)],
            [h(2, 9, 0, -1, true), h(11, 10, 1, 1, true)],
        ],
        [
            [h(3, 10, -1, -1, true), h(12, 10, 1, 1, true)],
            [h(2, 7, 0, -1, true), h(12, 10, 1, 1, true)],
            [h(5, 10, -1, 1, true), h(12, 10, 1, 1, true)],
            [h(5, 11, -1, 1, true), h(12, 10, 1, 1, true)],
        ],
    ],
};

/// Three-quarters toward the camera and to the right: the face turned
/// right, the hood's tip swept back to the left, the tails streaming left,
/// the right (near) shoulder broad and forward.
const SOUTH_EAST: Side = Side {
    body: [
        ".....332........",
        "....3322211.....",
        "....33222211....",
        "....3221ffff1...",
        "....221fofof1...",
        "....11UUUUuuu...",
        "...111UUUuuuu1..",
        "...bbBBBBbbbbb..",
        "....bBBBtBbbb...",
        "....UUUUyuuuu...",
        "....bBBBBbbbb...",
    ],
    tails: [
        (7, &["...uu...........", "...Uu...........", "...u............"]),
        (7, &["..Uuu...........", "..Uu............", "..u............."]),
        (6, &["..U.............", ".UUuu...........", ".Uu.............", "..u............."]),
        (6, &["................", "..UUuu..........", ".Uu.............", ".u.............."]),
    ],
    tails_front: false,
    legs: [
        [".....21..21.....", ".....Bb..Bb.....", ".....bbB.bbB...."],
        [".....21..21.....", ".....Bb..bb.....", "......bbB......."],
        [".....21..21.....", ".....Bb..Bb.....", ".....bbB.bbB...."],
        [".....21..21.....", ".....Bb...Bb....", "..........bbB..."],
        [".....21..21.....", ".....Bb..Bb.....", ".....bbB.bbB...."],
        ["....21....21....", "...Bb......Bb...", "...bb......bbB.."],
    ],
    shoulders: [(3, 8), (13, 8)],
    hands: [
        [
            [h(4, 10, -1, 1, true), h(12, 10, 1, 1, false)],
            [h(4, 7, 0, -1, true), h(12, 7, 0, -1, false)],
            [h(11, 11, 1, 1, true), h(10, 11, -1, 1, false)],
            [h(10, 12, 1, 0, true), h(13, 11, 1, 1, false)],
        ],
        [
            [h(3, 10, 0, -1, true), h(12, 10, 1, 1, false)],
            [h(9, 10, 1, 0, true), h(12, 11, 1, 1, false)],
            [h(6, 11, -1, 1, true), h(12, 10, 1, 1, false)],
            [h(3, 9, 0, -1, true), h(12, 10, 1, 1, false)],
        ],
        [
            [h(4, 10, -1, -1, true), h(12, 10, 1, 1, false)],
            [h(3, 6, 0, -1, true), h(12, 10, 1, 1, false)],
            [h(10, 11, 1, 1, true), h(12, 9, 1, 0, false)],
            [h(11, 12, 1, 0, true), h(12, 9, 1, 0, false)],
        ],
    ],
};

/// Side on, facing right: the hood's tip swept back, the scarf jutting
/// forward over her chin, the tails streaming far out behind her.
const EAST: Side = Side {
    body: [
        "...3321.........",
        "....332221......",
        "....3322211.....",
        "....32221fff....",
        "....2221fof.....",
        "....2211UUUU....",
        "....11UUUUu.....",
        ".....bBBBbb.....",
        ".....bBBtbb.....",
        ".....UUUyuu.....",
        ".....bBBBbb.....",
    ],
    tails: [
        (7, &["...uu...........", "...Uu...........", "..Uu............", "..u............."]),
        (7, &["..Uuu...........", "..Uu............", ".Uu.............", ".u.............."]),
        (6, &["................", "..UUUuu.........", ".UUu............", ".u.............."]),
        (6, &[".U..............", ".UUUuu..........", "..Uu............", "................"]),
    ],
    tails_front: false,
    legs: [
        [".....1122.......", ".....bbBB.......", ".....bbbBB......"],
        [".....1122.......", "....11..2B......", "...bb....bBB...."],
        ["......122.......", "......1BB.......", "......1bbB......"],
        [".....2211.......", "....2B..11......", "...bBB....bb...."],
        ["......122.......", "......1BB.......", "......1bbB......"],
        [".....1122.......", "....11...2B.....", "..bb......bBB..."],
    ],
    shoulders: [(7, 8), (8, 8)],
    hands: [
        [
            [h(10, 10, 1, 1, true), h(6, 10, -1, 1, false)],
            [h(10, 7, 0, -1, true), h(7, 7, 0, -1, false)],
            [h(11, 11, 1, 1, true), h(12, 10, 1, 0, false)],
            [h(11, 11, 1, 0, true), h(6, 11, -1, 1, false)],
        ],
        [
            [h(8, 11, 1, -1, true), h(6, 10, -1, 1, false)],
            [h(9, 9, -1, 1, true), h(8, 11, -1, 1, false)],
            [h(8, 9, 1, 0, true), h(6, 10, -1, 1, false)],
            [h(8, 9, 1, -1, true), h(6, 10, -1, 1, false)],
        ],
        [
            [h(10, 10, 1, -1, true), h(6, 10, -1, 1, false)],
            [h(6, 7, -1, -1, true), h(9, 10, 1, 0, false)],
            [h(11, 9, 1, 0, true), h(9, 10, 1, 0, false)],
            [h(12, 10, 1, 0, true), h(6, 10, -1, 1, false)],
        ],
    ],
};

/// Three-quarters away and to the right: the hood's back with a glimpse
/// of the cheek, the scarf's knot at her nape and its tails trailing down
/// her back to the left.
const NORTH_EAST: Side = Side {
    body: [
        ".....332........",
        "....3322211.....",
        "....33222211....",
        "....322222211...",
        "....2222211f1...",
        ".....111111f....",
        "...bbUUUUuubbb..",
        "...bbBBBBBbbbb..",
        "....bBBBBbbbb...",
        "....UUUUUuuuu...",
        "....bBBBBbbbb...",
    ],
    tails: [
        (8, &[".....uu.........", ".....u.u........"]),
        (7, &["....Uuu.........", "...Uu..u........"]),
        (7, &["..UUuu..........", ".Uu..u..........", ".u.............."]),
        (6, &[".U..............", ".UUuu...........", "..Uu.u..........", "................"]),
    ],
    tails_front: true,
    legs: [
        BACK_STAND,
        [".....21..21.....", ".....bb..Bb.....", "..........bB...."],
        BACK_STAND,
        [".....21..21.....", ".....Bb..bb.....", ".....bb........."],
        BACK_STAND,
        ["....21....21....", "...bb......Bb...", "...bb.......bB.."],
    ],
    shoulders: [(13, 8), (3, 8)],
    hands: [
        [
            [h(12, 10, 1, 1, true), h(4, 10, -1, 1, false)],
            [h(13, 6, 0, -1, true), h(5, 6, 0, -1, false)],
            [h(6, 10, -1, 1, false), h(11, 10, 1, 1, false)],
            [h(13, 11, 1, 0, true), h(4, 11, -1, 0, false)],
        ],
        [
            [h(12, 10, 0, -1, true), h(4, 10, -1, 1, false)],
            [h(10, 10, -1, 0, true), h(4, 10, -1, 1, false)],
            [h(8, 10, 1, -1, true), h(4, 10, -1, 1, false)],
            [h(12, 8, 0, -1, true), h(4, 10, -1, 1, false)],
        ],
        [
            [h(12, 10, 1, -1, true), h(4, 10, -1, 1, false)],
            [h(13, 7, 0, -1, true), h(4, 10, -1, 1, false)],
            [h(11, 7, 1, -1, true), h(4, 10, -1, 1, false)],
            [h(12, 7, 1, -1, true), h(4, 10, -1, 1, false)],
        ],
    ],
};

/// Away from the camera: the hood's back with its tip, the scarf knotted
/// at her nape and its tails down her back, flaring apart as she runs.
const NORTH: Side = Side {
    body: [
        ".......32.......",
        ".....33221......",
        "....3322211.....",
        "....32222211....",
        "....22222111....",
        ".....111111.....",
        "...bbUUUUuubb...",
        "...bbBBBBbbbb...",
        "....bBBBBbbb....",
        "....UUUUuuuu....",
        "....bBBBbbbb....",
    ],
    tails: [
        (8, &[".......uu.......", ".......u........"]),
        (8, &[".......Uu.......", "......U.u......."]),
        (6, &[".UU..........uu.", "..UUu......uuu..", "................"]),
        (6, &["..............u.", ".UUu........uuu.", "..U..........u.."]),
    ],
    tails_front: true,
    legs: [BACK_STAND, BACK_STEP_A, BACK_STAND, BACK_STEP_B, BACK_STAND, BACK_LUNGE],
    shoulders: [(12, 8), (3, 8)],
    hands: [
        [
            [h(11, 10, 1, 1, true), h(4, 10, -1, 1, true)],
            [h(12, 6, 0, -1, true), h(3, 6, 0, -1, true)],
            [h(5, 10, -1, 1, false), h(10, 10, 1, 1, false)],
            [h(12, 11, 1, 0, true), h(3, 11, -1, 0, true)],
        ],
        [
            [h(13, 10, 0, -1, true), h(3, 10, -1, 1, true)],
            [h(10, 10, 1, 0, true), h(3, 10, -1, 1, true)],
            [h(11, 8, -1, -1, false), h(3, 10, -1, 1, true)],
            [h(12, 7, 1, -1, true), h(3, 10, -1, 1, true)],
        ],
        [
            [h(12, 10, 1, -1, true), h(3, 10, -1, 1, true)],
            [h(13, 7, 0, -1, true), h(3, 10, -1, 1, true)],
            [h(11, 6, 0, -1, true), h(3, 10, -1, 1, true)],
            [h(11, 6, 0, -1, true), h(3, 10, -1, 1, true)],
        ],
    ],
};

/// Three-quarters away and to the left: the cheek glimpsed on the left,
/// the tails down her back trailing right, the right hand on the far side,
/// half hidden.
const NORTH_WEST: Side = Side {
    body: [
        "........332.....",
        ".....3322211....",
        "....33222211....",
        "...332222211....",
        "...f22222211....",
        "....f111111.....",
        "..bbbUUUUuubb...",
        "..bbBBBBBbbbb...",
        "...bBBBBbbbb....",
        "...UUUUUuuuu....",
        "...bBBBBbbbb....",
    ],
    tails: [
        (8, &[".........uu.....", "........u.u....."]),
        (7, &["........Uuu.....", ".......U..uu...."]),
        (7, &["..........UUuu..", "..........U..uU.", "..............u."]),
        (6, &["..............u.", "...........UUuu.", "..........U.uu..", "................"]),
    ],
    tails_front: true,
    legs: [
        BACK_STAND,
        [".....21..21.....", ".....bb..Bb.....", ".........bb....."],
        BACK_STAND,
        [".....21..21.....", ".....Bb..bb.....", "....bB.........."],
        BACK_STAND,
        ["....21....21....", "...Bb......bb...", "..bB.......bb..."],
    ],
    shoulders: [(12, 8), (2, 8)],
    hands: [
        [
            [h(11, 10, 1, 1, false), h(3, 10, -1, 1, true)],
            [h(10, 6, 0, -1, false), h(2, 6, 0, -1, true)],
            [h(4, 10, -1, 1, false), h(9, 10, 1, 1, false)],
            [h(11, 11, 1, 0, false), h(2, 11, -1, 0, true)],
        ],
        [
            [h(12, 10, 0, -1, false), h(3, 10, -1, 1, true)],
            [h(9, 10, 1, 0, false), h(4, 10, -1, 1, true)],
            [h(7, 8, -1, -1, false), h(3, 10, -1, 1, true)],
            [h(8, 7, -1, -1, false), h(3, 10, -1, 1, true)],
        ],
        [
            [h(11, 10, 1, -1, false), h(3, 10, -1, 1, true)],
            [h(12, 7, 0, -1, false), h(3, 10, -1, 1, true)],
            [h(6, 7, -1, -1, false), h(3, 10, -1, 1, true)],
            [h(7, 7, -1, -1, false), h(3, 10, -1, 1, true)],
        ],
    ],
};

/// Side on, facing left: the face to the left, the hood's tip and the
/// tails streaming out behind her on the right, her left hand near, the
/// right hand on the far side, half hidden.
const WEST: Side = Side {
    body: [
        "........3321....",
        "......332221....",
        ".....3322211....",
        "....fff22211....",
        ".....fof2211....",
        "....UUUU2211....",
        ".....UUUUu11....",
        ".....bBBBbb.....",
        ".....bBtBbb.....",
        ".....UUyuuu.....",
        ".....bBBBbb.....",
    ],
    tails: [
        (7, &["...........uu...", "...........Uu...", "............uu..", "............u..."]),
        (7, &["...........Uuu..", "............Uu..", ".............uu.", ".............u.."]),
        (6, &["................", ".........UUuuu..", "...........Uuuu.", ".............u.."]),
        (6, &["..............u.", "..........UUuuu.", "...........Uu...", "................"]),
    ],
    tails_front: false,
    legs: [
        [".......2211.....", ".......BBbb.....", "......BBbbb....."],
        [".......2211.....", "......B2..11....", "....BBb....bb..."],
        [".......221......", ".......BB1......", "......Bbb1......"],
        [".......1122.....", "......11..B2....", "....bb....BBb..."],
        [".......221......", ".......BB1......", "......Bbb1......"],
        [".......2211.....", ".....B2...11....", "...BBb......bb.."],
    ],
    shoulders: [(8, 8), (7, 8)],
    hands: [
        [
            [h(9, 10, 1, 1, false), h(5, 10, -1, 1, true)],
            [h(8, 7, 0, -1, false), h(5, 7, 0, -1, true)],
            [h(3, 10, -1, 0, false), h(4, 11, -1, 1, true)],
            [h(9, 11, 1, 1, false), h(4, 11, -1, 0, true)],
        ],
        [
            [h(8, 12, -1, -1, false), h(9, 10, 1, 1, true)],
            [h(8, 10, 1, 1, false), h(9, 9, 1, 1, true)],
            [h(8, 9, -1, 0, false), h(9, 10, 1, 1, true)],
            [h(8, 11, -1, -1, false), h(9, 10, 1, 1, true)],
        ],
        [
            [h(9, 10, 1, -1, false), h(6, 11, -1, 1, true)],
            [h(10, 7, 1, -1, false), h(6, 11, -1, 1, true)],
            [h(5, 9, -1, 0, false), h(6, 11, -1, 1, true)],
            [h(4, 10, -1, 0, false), h(6, 11, -1, 1, true)],
        ],
    ],
};

/// Three-quarters toward the camera and to the left: the face turned
/// left, the hood's tip and the tails swept back to the right, her left
/// hand near, the right hand on the far side, behind her.
const SOUTH_WEST: Side = Side {
    body: [
        "........332.....",
        ".....3322211....",
        "....33222211....",
        "...3ffff2211....",
        "...2fofof211....",
        "...UUUUuuu11....",
        "..1UUUUuuu111...",
        "..bbBBBBBbbbb...",
        "...bBBBtBbbb....",
        "...UUUUyuuuu....",
        "...bBBBBbbbb....",
    ],
    tails: [
        (7, &["...........uu...", "...........Uu...", "............u..."]),
        (7, &["...........Uuu..", "............Uu..", ".............u.."]),
        (6, &[".............U..", "...........UUuu.", ".............Uu.", ".............u.."]),
        (6, &["................", "..........UUuu..", ".............Uu.", "..............u."]),
    ],
    tails_front: false,
    legs: [
        [".....21..21.....", ".....Bb..Bb.....", "....Bbb.Bbb....."],
        [".....21..21.....", ".....bb..Bb.....", "........Bbb....."],
        [".....21..21.....", ".....Bb..Bb.....", "....Bbb.Bbb....."],
        [".....21..21.....", "....Bb...bb.....", "...Bbb.........."],
        [".....21..21.....", ".....Bb..Bb.....", "....Bbb.Bbb....."],
        ["....21....21....", "...Bb......bb...", "..Bbb......bb..."],
    ],
    shoulders: [(2, 8), (12, 8)],
    hands: [
        [
            [h(3, 10, -1, 1, false), h(11, 10, 1, 1, true)],
            [h(3, 7, 0, -1, false), h(11, 7, 0, -1, true)],
            [h(5, 11, 1, 1, false), h(4, 11, -1, 1, true)],
            [h(2, 11, -1, 0, false), h(5, 12, -1, 0, true)],
        ],
        [
            [h(2, 10, 0, -1, false), h(12, 10, 1, 1, true)],
            [h(9, 10, 1, 0, true), h(12, 11, 1, 1, true)],
            [h(6, 9, -1, 1, true), h(12, 10, 1, 1, true)],
            [h(2, 9, 0, -1, false), h(12, 10, 1, 1, true)],
        ],
        [
            [h(3, 10, -1, -1, false), h(12, 10, 1, 1, true)],
            [h(4, 6, 0, -1, false), h(12, 10, 1, 1, true)],
            [h(6, 10, -1, 1, true), h(12, 10, 1, 1, true)],
            [h(5, 12, -1, 0, true), h(12, 10, 1, 1, true)],
        ],
    ],
};

/// The eight facings in [`crate::FACINGS`] order.
const SIDES: [&Side; 8] = [&SOUTH, &SOUTH_EAST, &EAST, &NORTH_EAST, &NORTH, &NORTH_WEST, &WEST, &SOUTH_WEST];

/// How far a frame sinks: everything above the hips, and the head again
/// on its own (a footfall jolts it down into the shoulders).
#[derive(Clone, Copy)]
struct Bob {
    body: i32,
    head: i32,
}

const UP: Bob = Bob { body: 0, head: 0 };
const DOWN: Bob = Bob { body: 1, head: 0 };
const JOLT: Bob = Bob { body: 0, head: 1 };

/// The tails' states: hanging, stirring, and the two flutters.
const HANG: usize = 0;
const STIR: usize = 1;
const FLUTTER_A: usize = 2;
const FLUTTER_B: usize = 3;

fn index(arms: Arms) -> usize {
    match arms {
        Arms::Daggers => 0,
        Arms::Katana => 1,
        Arms::Knives => 2,
    }
}

/// What the right hand (`0`) or the left (`1`) holds at moment `moment`
/// (held, wind-up, blow, follow-through).
fn item(arms: Arms, moment: usize, hand: usize) -> Item {
    match (arms, hand) {
        (Arms::Daggers, _) => Item::Dagger,
        (Arms::Katana, 0) => {
            if moment == 1 {
                Item::Sheathed
            } else {
                Item::Katana
            }
        }
        (Arms::Katana, _) => {
            if moment == 1 {
                Item::Open
            } else {
                Item::Scabbard
            }
        }
        (Arms::Knives, 0) => match moment {
            0 | 1 => Item::Fan,
            2 => Item::Flung,
            _ => Item::Open,
        },
        (Arms::Knives, _) => Item::Open,
    }
}

/// How far an item reaches past the hand, to its tip.
fn reach(item: Item) -> i32 {
    match item {
        Item::Dagger => 3,
        Item::Katana => 6,
        Item::Sheathed => 5,
        Item::Scabbard => 4,
        Item::Fan => 2,
        Item::Flung => 4,
        Item::Open => 0,
    }
}

/// `hand` drawn back along its blade until the tip is inside the frame
/// (with room for the outline), so no blade is cut off at the edge.
fn fitted(item: Item, hand: Hand) -> Hand {
    let mut hand = hand;
    for _ in 0..5 {
        let tip = (hand.at.0 + hand.dir.0 * reach(item), hand.at.1 + hand.dir.1 * reach(item));
        if (1..=14).contains(&tip.0) && (1..=14).contains(&tip.1) {
            break;
        }
        hand.at = (hand.at.0 - hand.dir.0, hand.at.1 - hand.dir.1);
    }
    hand
}

/// `dir` turned an eighth of a turn, clockwise on the screen if `turns` is
/// 1 and back if -1.
fn turned(dir: (i32, i32), turns: i32) -> (i32, i32) {
    const RING: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
    let i = RING.iter().position(|&d| d == dir).unwrap_or(0) as i32;
    RING[(i + turns).rem_euclid(8) as usize]
}

/// Draws `item` held in `hand`, with the arm from `shoulder` to the hand.
fn draw_hand(canvas: &mut Canvas, item: Item, shoulder: (i32, i32), hand: Hand) {
    let (hx, hy) = hand.at;
    let (dx, dy) = hand.dir;
    let at = |k: i32| (hx + dx * k, hy + dy * k);
    // A blade's second row of pixels sits beside its edge: below a level or
    // slanting blade, and on the outer side of an upright one, so the edge
    // stays lit once the rim shades the sprite's lower and right edges.
    let beside = if dx == 0 { if hx < 8 { (-1, 0) } else { (1, 0) } } else { (0, 1) };
    let mut put = |(x, y): (i32, i32), color: Rgba| canvas.set(x, y, color);
    match item {
        Item::Dagger => {
            put(at(1), GOLD);
            let (x, y) = at(2);
            put((x + beside.0, y + beside.1), STONE_LIGHT);
            put(at(2), WHITE);
            put(at(3), STEEL);
        }
        Item::Katana => {
            put(at(-1), COAL);
            put(at(1), GOLD);
            for k in 2..6 {
                let (x, y) = at(k);
                put((x + beside.0, y + beside.1), STONE_LIGHT);
            }
            for k in 2..6 {
                put(at(k), WHITE);
            }
            put(at(6), STEEL);
        }
        Item::Sheathed => {
            put(at(-1), COAL);
            put(at(1), GOLD);
            for k in 2..=5 {
                put(at(k), COAL);
            }
        }
        Item::Scabbard => {
            for k in 1..=4 {
                put(at(k), COAL);
            }
        }
        Item::Fan => {
            for turns in [-1, 1] {
                let (sx, sy) = turned(hand.dir, turns);
                put((hx + sx, hy + sy), STONE_LIGHT);
                put((hx + sx * 2, hy + sy * 2), WHITE);
            }
            put(at(1), STONE_LIGHT);
            put(at(2), WHITE);
        }
        Item::Flung => {
            for k in 2..=3 {
                let (x, y) = at(k);
                put((x + beside.0, y + beside.1), ICE);
            }
            put(at(2), ICE);
            put(at(3), FROST);
            put(at(4), WHITE);
        }
        Item::Open => {}
    }
    // The arm: a charcoal sleeve from the shoulder to the hand.
    let (sx, sy) = shoulder;
    let steps = (hx - sx).abs().max((hy - sy).abs());
    for i in 1..steps {
        let x = sx + ((hx - sx) as f32 * i as f32 / steps as f32).round() as i32;
        let y = sy + ((hy - sy) as f32 * i as f32 / steps as f32).round() as i32;
        canvas.set(x, y, STONE);
    }
    canvas.set(hx, hy, SKIN);
}

/// The colour of a spark `t` of the way along its path (0 where the blade
/// set off, 1 where it is now): ice turning to a white flash.
fn spark(t: f32) -> Rgba {
    let [red, green, blue, _] = if t > 0.45 { FROST } else { ICE };
    [red, green, blue, (150.0 + 105.0 * t) as u8]
}

/// The arc of lightning a blade leaves as it swings round the hand from
/// `from` to `to`: out where the tip passed, jagged as it crackles,
/// brighter toward where the blade is now.
fn arc(canvas: &mut Canvas, item: Item, from: Hand, to: Hand) {
    let angle = |(x, y): (i32, i32)| (y as f32).atan2(x as f32);
    let (start, end) = (angle(from.dir), angle(to.dir));
    let mut turn = end - start;
    if turn > std::f32::consts::PI {
        turn -= std::f32::consts::TAU;
    } else if turn < -std::f32::consts::PI {
        turn += std::f32::consts::TAU;
    }
    let r = reach(item) as f32;
    let (cx, cy) = (to.at.0 as f32, to.at.1 as f32);
    let steps = 24;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        // Leave the blade itself, at the end of the swing, clear.
        if t > 0.85 {
            break;
        }
        let a = start + turn * t;
        // The arc zigzags a pixel in and out as it goes: a spark, not a smear.
        let jag = if (i / 3) % 2 == 0 { 0.0 } else { 1.0 };
        let x = (cx + (r - jag) * a.cos()).round() as i32;
        let y = (cy + (r - jag) * a.sin()).round() as i32;
        canvas.set(x, y, spark(t));
    }
}

/// The streak of lightning a dagger's tip draws as it cuts from where it
/// was (`from`) to where it is (`to`): a jagged line, so two daggers
/// crossing leave an X.
fn streak(canvas: &mut Canvas, item: Item, from: Hand, to: Hand) {
    let tip = |hand: Hand| (hand.at.0 + hand.dir.0 * reach(item), hand.at.1 + hand.dir.1 * reach(item));
    let ((x0, y0), (x1, y1)) = (tip(from), tip(to));
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    // A pixel's step aside from the line, for the zigzag.
    let aside = if (x1 - x0).abs() >= (y1 - y0).abs() { (0, 1) } else { (1, 0) };
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let jag = if (i / 2) % 2 == 0 { 0 } else { 1 };
        let x = x0 + ((x1 - x0) as f32 * t).round() as i32 + aside.0 * jag;
        let y = y0 + ((y1 - y0) as f32 * t).round() as i32 + aside.1 * jag;
        canvas.set(x, y, spark(t));
    }
}

/// One frame: the legs, and over them everything above the hips lowered
/// by `bob`, the tails in state `tails`, and each hand as `moment` holds
/// it (with the arc of the blow if `swung_from` is the moment before).
fn frame(
    side: &Side,
    arms: Arms,
    legs: &[&str; 3],
    bob: Bob,
    tails: usize,
    moment: usize,
    swung_from: Option<usize>,
) -> Canvas {
    let dip = bob.body;
    let held = side.hands[index(arms)];
    let mut behind = Canvas::new(16, 16);
    let mut before = Canvas::new(16, 16);
    let mut placed = [held[moment][0]; 2];
    for which in 0..2 {
        let item = item(arms, moment, which);
        let hand = fitted(item, held[moment][which]);
        placed[which] = hand;
        let layer = if hand.front { &mut before } else { &mut behind };
        draw_hand(layer, item, side.shoulders[which], hand);
    }
    let (top, rows) = side.tails[tails];
    let mut scarf = Canvas::new(16, 16);
    scarf.blit(&art(rows), 0, top);
    // The head (frame rows 1 to 7) bobs on its own over the shoulders.
    let mut body = Canvas::new(16, 16);
    body.blit(&art(&side.body[7..]), 0, 8);
    body.blit(&art(&side.body[..7]), 0, 1 + bob.head);

    let mut out = Canvas::new(16, 16);
    out.blit(&behind, 0, dip);
    if !side.tails_front {
        out.blit(&scarf, 0, dip + bob.head);
    }
    out.blit(&art(legs), 0, 12);
    out.blit(&body, 0, dip);
    if side.tails_front {
        out.blit(&scarf, 0, dip + bob.head);
    }
    out.blit(&before, 0, dip);
    for x in 0..16 {
        out.set(x, 15, CLEAR);
    }
    let mut out = out.outlined(OUTLINE);
    if let Some(from) = swung_from {
        for which in 0..2 {
            let item = item(arms, moment, which);
            let mut sparks = Canvas::new(16, 16);
            let start = fitted(item, held[from][which]);
            match item {
                Item::Dagger => streak(&mut sparks, item, start, placed[which]),
                Item::Katana => arc(&mut sparks, item, start, placed[which]),
                _ => continue,
            }
            for y in 1..15 {
                for x in 1..15 {
                    let color = sparks.get(x, y);
                    let under = out.get(x, y + dip);
                    // Nothing below the feet: the bottom row stays clear.
                    if color[3] == 0 || y + dip > 14 {
                        continue;
                    }
                    if under[3] == 0 || under == OUTLINE {
                        out.set(x, y + dip, color);
                    } else if placed[which].front {
                        // Over her, the spark glows through rather than
                        // punching a hole in the sprite.
                        let mix = |a: u8, b: u8| {
                            let k = color[3] as f32 / 255.0 * 0.8;
                            (a as f32 + (b as f32 - a as f32) * k).round() as u8
                        };
                        out.set(
                            x,
                            y + dip,
                            [mix(under[0], color[0]), mix(under[1], color[1]), mix(under[2], color[2]), 255],
                        );
                    }
                }
            }
        }
    }
    out
}

/// Idle, four frames a facing: standing, then breathing out a pixel lower
/// with the scarf's tails stirring, each breath held two frames.
pub fn idle(arms: Arms, outfit: Option<Outfit>) -> Vec<Canvas> {
    let _ = outfit;
    SIDES
        .iter()
        .flat_map(|side| {
            let rest = frame(side, arms, &side.legs[0], UP, HANG, 0, None);
            let breath = frame(side, arms, &side.legs[0], DOWN, STIR, 0, None);
            [rest.clone(), rest, breath.clone(), breath]
        })
        .collect()
}

/// Walk, four frames a facing: contact, pass, contact with the other
/// foot, pass, the head jolting down a pixel at each footfall and the
/// scarf's tails fluttering out behind her.
pub fn walk(arms: Arms, outfit: Option<Outfit>) -> Vec<Canvas> {
    let _ = outfit;
    SIDES
        .iter()
        .flat_map(|side| {
            (0..4).map(move |i| {
                let (bob, tails) = if i % 2 == 0 { (JOLT, FLUTTER_A) } else { (UP, FLUTTER_B) };
                frame(side, arms, &side.legs[1 + i], bob, tails, 0, None)
            })
        })
        .collect()
}

/// Strike, three frames a facing, played once through: the wind-up, the
/// blow (a cross slash of both daggers, a draw-cut of the katana or a
/// flick of the knives) with its crackling arc, and the follow-through
/// over a lunge, the tails flung out behind.
pub fn strike(arms: Arms, outfit: Option<Outfit>) -> Vec<Canvas> {
    let _ = outfit;
    SIDES
        .iter()
        .flat_map(|side| {
            [
                frame(side, arms, &side.legs[0], UP, STIR, 1, None),
                frame(side, arms, &side.legs[5], DOWN, FLUTTER_B, 2, Some(1)),
                frame(side, arms, &side.legs[5], DOWN, FLUTTER_A, 3, None),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_facing_is_drawn_sixteen_wide() {
        for side in SIDES {
            let tails = side.tails.iter().flat_map(|(_, rows)| rows.iter());
            for row in side.body.iter().chain(tails).chain(side.legs.iter().flatten()) {
                assert_eq!(row.chars().count(), 16, "{row:?}");
            }
        }
    }
}
