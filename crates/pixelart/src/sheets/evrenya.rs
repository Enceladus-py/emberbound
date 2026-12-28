//! Evrenya, the Wyrmcaller, drawn from all eight sides of the isometric
//! view (see [`crate::FACINGS`]): a jade hood with two pale horns sweeping
//! back from it, a jade mantle over her shoulders, a long sand robe with a
//! gold-clasped belt, and in her right hand a bone staff crowned with a
//! dragon's skull, a dragon whistle or a chain flail.
//!
//! Each facing is drawn by hand in layers, as Tamrin's are (see
//! [`super::tamrin`]): the body (hood, face, mantle and robe), the back of
//! the mantle, the robe's hem with her feet in each step, her free left
//! arm, and her right arm with what it holds, placed by a grip (where the
//! hand is and where the weapon points). The hem and the mantle sway as
//! she walks, and what she holds goes behind her when her right hand is on
//! the far side (west, north-west and south-west).
//!
//! The hood and the mantle are drawn in the art's greens and turned jade,
//! so a dye recolours them and nothing else.
//!
//! Her outfits (see [`crate::Outfit`]) are drawn the same way, from all
//! eight sides, over her own hem, feet, grips and moves: each a body, its
//! own cloth (which sways, trails and flares as the mantle does) and
//! recolours for her sleeves and the robe's hem.

use super::hero::{JADE, JADE_DEEP};
use crate::Outfit;
use crate::canvas::{CLEAR, Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, CREAM, GOLD, GREEN, GREEN_DEEP, ORANGE, OUTLINE, SAND, SAND_LIGHT, SKIN, STEEL, STONE,
    STONE_DARK, STONE_LIGHT, TAN, WHITE, art, art_keyed,
};

mod outfits;

/// What Evrenya holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    Staff,
    Whistle,
    Flail,
}

/// Which way the dragon skull on her staff looks when it is upright: the
/// way she looks.
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Front,
    Right,
    Back,
    Left,
}

/// The weapon in the hand at one moment: the hand's pixel, the direction
/// the weapon points (one of eight, a step of -1, 0 or 1 on each axis),
/// and whether it is drawn in front of the body.
#[derive(Clone, Copy)]
struct Grip {
    hand: (i32, i32),
    dir: (i32, i32),
    front: bool,
    /// How far the staff runs past the hand to the skull.
    len: i32,
    /// Whether the flail's chain hangs slack from the haft, not swung.
    slack: bool,
}

const fn grip(x: i32, y: i32, dx: i32, dy: i32, front: bool) -> Grip {
    Grip { hand: (x, y), dir: (dx, dy), front, len: 6, slack: false }
}

impl Grip {
    /// The same grip with the staff running only `len` past the hand: held
    /// short, or pointed at the camera.
    const fn short(self, len: i32) -> Grip {
        Grip { len, ..self }
    }

    /// The same grip with the flail's chain hanging from the haft.
    const fn slack(self) -> Grip {
        Grip { slack: true, ..self }
    }
}

/// Her free left arm: the shoulder, the hand hanging at rest and the hand
/// flung out as she calls, and whether the arm is on the near side.
#[derive(Clone, Copy)]
struct Free {
    shoulder: (i32, i32),
    rest: (i32, i32),
    out: (i32, i32),
    front: bool,
}

/// One of the eight facings, drawn by hand.
struct Side {
    /// Hood, horns, face, mantle and robe: frame rows 1 to 11.
    body: [&'static str; 11],
    /// The back of the mantle alone: frame rows 8 to 11.
    mantle: [&'static str; 4],
    /// The mantle hangs over the body (seen from behind) rather than
    /// behind it.
    mantle_front: bool,
    /// Which way the mantle and the hem trail on the screen as she walks:
    /// -1 left, 1 right, 0 straight back into or out of the screen.
    trail: i32,
    /// The robe's hem and her feet, frame rows 12 to 14: standing, then
    /// the walk (contact, pass, contact with the other foot, pass), then
    /// the braced stance of a blow.
    hems: [[&'static str; 3]; 6],
    /// The right shoulder: where the weapon arm starts.
    shoulder: (i32, i32),
    free: Free,
    /// Her lips, where the whistle goes.
    mouth: (i32, i32),
    view: View,
    /// Per weapon (staff, whistle, flail): held, wind-up, blow,
    /// follow-through.
    grips: [[Grip; 4]; 3],
}

/// Facing the camera: both horns rising over the hood, her face framed by
/// dark hair, the mantle clasped at her throat, the staff planted at her
/// right (on the left of the screen).
const SOUTH: Side = Side {
    body: [
        ".....w....w.....",
        ".....YgGGgY.....",
        "....gSGGGGSg....",
        "....gGGGGGGg....",
        "....gBffffBg....",
        "....gfoffofg....",
        "....ggffffgg....",
        "...gGGGyyGGGg...",
        "...gGSSSsssgg...",
        "....bbbyybbb....",
        "....SSSStsss....",
    ],
    mantle: ["...GGggggggggg..", "..Gggggggggggg..", "..Gggggggggggg..", "...gggggggggg..."],
    mantle_front: false,
    trail: 0,
    hems: [
        ["....SSSsssst....", "...SSSSsssstt...", ".....kb...bk...."],
        ["....SSSsssst....", "..SSSSssssst....", "...kbb.........."],
        ["....SSSssst.....", "....SSSsssst....", "......kbb......."],
        ["....SSSsssst....", "....SSSSsssstt..", "..........bbk..."],
        ["....SSSssst.....", "....SSSsssst....", "......kbb......."],
        ["...SSSSsssst....", "..SSSSSssssstt..", "..kbb......bbk.."],
    ],
    shoulder: (4, 9),
    free: Free { shoulder: (11, 9), rest: (12, 11), out: (13, 8), front: true },
    mouth: (7, 7),
    view: View::Front,
    grips: [
        [
            grip(2, 10, 0, -1, true),
            grip(2, 7, 0, -1, true),
            grip(3, 6, 0, 1, true).short(1),
            grip(3, 10, 0, -1, true),
        ],
        [grip(3, 11, 0, -1, true), grip(7, 7, 1, 0, true), grip(7, 7, 1, 0, true), grip(5, 9, 1, 0, true)],
        [
            grip(3, 10, -1, -1, true).slack(),
            grip(2, 6, 1, -1, true),
            grip(3, 5, -1, -1, true),
            grip(3, 9, -1, 1, true),
        ],
    ],
};

/// Three-quarters toward the camera and to the right: her face turned
/// right, the horns sweeping back to the left, the staff hand near.
const SOUTH_EAST: Side = Side {
    body: [
        "....w....w......",
        ".....YgGGgY.....",
        "....gSGGGGSg....",
        "....gGGGGGGGg...",
        "....gGGBffffg...",
        "....ggGfofofg...",
        ".....ggGffffg...",
        "...gGGGGGyGGg...",
        "...gGSSSSsssg...",
        "....bbbbbybb....",
        "....SSSSStss....",
    ],
    mantle: ["...GGgggggggg...", "..Gggggggggg....", "..Gggggggggg....", "...ggggggggg...."],
    mantle_front: false,
    trail: -1,
    hems: [
        ["....SSSssssst...", "...SSSSssssst...", ".....bbk.bbk...."],
        ["....SSSssssst...", "...SSSSssssstt..", "...........bbk.."],
        ["....SSSsssst....", "....SSSssssst...", "......bbk......."],
        ["....SSSssssst...", "..SSSSSsssst....", "...bbk.........."],
        ["....SSSsssst....", "....SSSssssst...", "......bbk......."],
        ["...SSSSssssst...", "..SSSSSssssstt..", "..bbk......bbk.."],
    ],
    shoulder: (5, 9),
    free: Free { shoulder: (11, 9), rest: (12, 11), out: (14, 8), front: false },
    mouth: (10, 7),
    view: View::Right,
    grips: [
        [
            grip(3, 10, 0, -1, true),
            grip(3, 7, 0, -1, true),
            grip(6, 7, 1, 1, true).short(2),
            grip(4, 10, 0, -1, true),
        ],
        [grip(4, 11, 0, -1, true), grip(10, 7, 1, 0, true), grip(10, 7, 1, 0, true), grip(8, 9, 1, 0, true)],
        [
            grip(3, 10, -1, -1, true).slack(),
            grip(3, 6, -1, -1, true),
            grip(5, 5, 1, -1, true),
            grip(6, 9, 1, 1, true),
        ],
    ],
};

/// Side on, facing right: the hood's profile, her face at its opening,
/// the horns sweeping back over the left, the mantle hanging behind.
const EAST: Side = Side {
    body: [
        ".w....gGGg......",
        "..YYSgGGGGg.....",
        "....SgGGGGGg....",
        "....gGGGGBff....",
        "....gGGGGfof....",
        "....ggGGGfff....",
        ".....ggGGff.....",
        "....gGGGGyGg....",
        "....gGGSSSss....",
        ".....bbbbybb....",
        ".....SSSSsst....",
    ],
    mantle: ["....gg..........", "...Ggg..........", "...Gggg.........", "...ggg.........."],
    mantle_front: false,
    trail: -1,
    hems: [
        [".....SSSssst....", ".....SSSsssst...", ".....kbb.bbk...."],
        [".....SSSssst....", "....SSSSssssst..", "...kb.....bbk..."],
        [".....SSSssst....", ".....SSSsssst...", "......kbbk......"],
        [".....SSSssst....", "....SSSSssssst..", "...bk.....kbb..."],
        [".....SSSssst....", ".....SSSsssst...", "......kbbk......"],
        ["....SSSSssst....", "...SSSSSsssstt..", "..kb.......bbk.."],
    ],
    shoulder: (8, 9),
    free: Free { shoulder: (7, 9), rest: (6, 11), out: (5, 8), front: false },
    mouth: (11, 6),
    view: View::Right,
    grips: [
        [
            grip(12, 10, 0, -1, true),
            grip(8, 7, -1, -1, true),
            grip(9, 8, 1, 0, true).short(2),
            grip(12, 10, 0, -1, true),
        ],
        [
            grip(10, 10, 1, -1, true),
            grip(11, 6, 1, 0, true),
            grip(11, 6, 1, 0, true),
            grip(10, 9, 1, 0, true),
        ],
        [
            grip(11, 10, 1, -1, true).slack(),
            grip(7, 6, -1, -1, true),
            grip(10, 5, 1, -1, true),
            grip(11, 9, 1, 1, true),
        ],
    ],
};

/// Three-quarters away and to the right: the back of the hood with a
/// glimpse of her cheek, both horns, the mantle over her back, the staff
/// hand on the near side.
const NORTH_EAST: Side = Side {
    body: [
        "...w......w.....",
        "....Y.gGGgY.....",
        "....SgGGGGGg....",
        "...gGGGGGGgf....",
        "...gGGGgGGgf....",
        "...ggGGgGggf....",
        "....gggGggg.....",
        "...SSSSSssss....",
        "...SSSSSssss....",
        "...bbbbbbbbb....",
        "...SSSSSssss....",
    ],
    mantle: ["..GGGGGgggg.....", "..GGGyGgggg.....", "...GGGygggg.....", "....GGgg........"],
    mantle_front: true,
    trail: -1,
    hems: [
        ["....SSSSssss....", "...SSSSSsssst...", ".....bb..bb....."],
        ["....SSSSssss....", "...SSSSSssssst..", "..........bk...."],
        ["....SSSSsss.....", "....SSSSssss....", ".......bb......."],
        ["....SSSSssss....", "..SSSSSSssss....", ".....bk........."],
        ["....SSSSsss.....", "....SSSSssss....", ".......bb......."],
        ["...SSSSSssss....", "..SSSSSSssssst..", "....bb.....bk..."],
    ],
    shoulder: (11, 9),
    free: Free { shoulder: (4, 9), rest: (3, 11), out: (2, 8), front: true },
    mouth: (11, 6),
    view: View::Back,
    grips: [
        [
            grip(13, 10, 0, -1, true),
            grip(13, 7, 0, -1, true),
            grip(10, 7, 1, -1, true).short(1),
            grip(13, 10, 0, -1, true),
        ],
        [
            grip(13, 11, 0, -1, true),
            grip(11, 6, 1, -1, true),
            grip(11, 6, 1, -1, true),
            grip(12, 9, 1, 0, true),
        ],
        [
            grip(12, 10, 1, -1, true).slack(),
            grip(12, 6, -1, -1, true),
            grip(10, 5, 1, -1, true),
            grip(12, 9, 1, -1, true),
        ],
    ],
};

/// Away from the camera: the back of the hood, both horns, the pointed
/// mantle over her back, the staff at her right (on the right of the
/// screen).
const NORTH: Side = Side {
    body: [
        ".....w....w.....",
        ".....YgGGgY.....",
        "....gSGGGGSg....",
        "....gGGGGGGg....",
        "....gGGGgGgg....",
        "....ggGGgGgg....",
        ".....gggGgg.....",
        "...SSSSSssss....",
        "...SSSSSssss....",
        "...bbbbbbbbb....",
        "...SSSSSssss....",
    ],
    mantle: ["...GGGGGGgggg...", "...GGGGyGgggg...", "....GGGyggg.....", "......Ggg......."],
    mantle_front: true,
    trail: 0,
    hems: [
        ["....SSSSssss....", "...SSSSSsssst...", ".....bb..bb....."],
        ["....SSSSssss....", "...SSSSSssssst..", "..........bk...."],
        ["....SSSSsss.....", "....SSSSssss....", ".......bb......."],
        ["....SSSSssss....", "..SSSSSSsssst...", ".....kb........."],
        ["....SSSSsss.....", "....SSSSssss....", ".......bb......."],
        ["...SSSSSssss....", "..SSSSSSssssst..", "....bb....bb...."],
    ],
    shoulder: (12, 9),
    free: Free { shoulder: (3, 9), rest: (3, 11), out: (2, 8), front: true },
    mouth: (8, 6),
    view: View::Back,
    grips: [
        [
            grip(13, 10, 0, -1, true),
            grip(13, 8, 0, -1, true),
            grip(11, 6, 0, -1, true),
            grip(13, 10, 0, -1, true),
        ],
        [
            grip(13, 11, 0, -1, true),
            grip(10, 6, 0, -1, false),
            grip(10, 6, 0, -1, false),
            grip(12, 9, 1, 0, true),
        ],
        [
            grip(12, 10, 1, -1, true).slack(),
            grip(13, 6, 1, -1, true),
            grip(11, 5, -1, -1, true),
            grip(13, 9, 1, -1, true),
        ],
    ],
};

/// Three-quarters away and to the left: the back of the hood with a
/// glimpse of her cheek on the left, the mantle over her back, the staff
/// hand on the far side, half hidden.
const NORTH_WEST: Side = Side {
    body: [
        ".....w......w...",
        ".....YgGGg.Y....",
        "....gGGGGGgS....",
        "....fgGGGGGGg...",
        "....fgGGgGGgg...",
        "....fggGgGggg...",
        ".....gggGggg....",
        "....SSSSsssss...",
        "....SSSSsssss...",
        "....bbbbbbbbb...",
        "....SSSSsssss...",
    ],
    mantle: [".....GGGGGgggg..", ".....GGGGGyggg..", "......GGGGyggg..", ".........ggg...."],
    mantle_front: true,
    trail: 1,
    hems: [
        ["....SSSSssss....", "...SSSSSsssst...", ".....bb..bb....."],
        ["....SSSSssss....", "...SSSSSsssst...", ".........kb....."],
        [".....SSSssss....", "....SSSSssss....", ".......bb......."],
        ["....SSSSssss....", "..SSSSSSssss....", "....kb.........."],
        [".....SSSssss....", "....SSSSssss....", ".......bb......."],
        ["...SSSSSssss....", "..SSSSSSssssst..", "...kb.....bb...."],
    ],
    shoulder: (11, 9),
    free: Free { shoulder: (4, 9), rest: (4, 11), out: (2, 8), front: true },
    mouth: (5, 6),
    view: View::Back,
    grips: [
        [
            grip(13, 10, 0, -1, false),
            grip(13, 7, 0, -1, false),
            grip(7, 7, -1, -1, true).short(2),
            grip(13, 10, 0, -1, false),
        ],
        [
            grip(12, 11, 0, -1, false),
            grip(5, 6, -1, -1, false),
            grip(5, 6, -1, -1, false),
            grip(10, 9, -1, 0, false),
        ],
        [
            grip(12, 10, 1, -1, false).slack(),
            grip(12, 6, 1, -1, false),
            grip(9, 5, -1, -1, false),
            grip(11, 9, -1, -1, false),
        ],
    ],
};

/// Side on, facing left: her face at the hood's opening on the left, the
/// horns sweeping back over the right, the staff hand on the far side.
const WEST: Side = Side {
    body: [
        "......gGGg....w.",
        ".....gGGGGgSYY..",
        "....gGGGGGgS....",
        "....ffBGGGGg....",
        "....fofGGGGg....",
        "....fffGGGgg....",
        ".....ffGGgg.....",
        "....GgyGGGgg....",
        "....SSSSSsgg....",
        "....bbybbbb.....",
        "....SSSSsst.....",
    ],
    mantle: ["..........gg....", "..........ggg...", ".........Gggg...", "..........ggg..."],
    mantle_front: false,
    trail: 1,
    hems: [
        ["....SSSsss......", "...SSSSssss.....", "....kbb.bbk....."],
        ["....SSSsss......", "..SSSSSssssst...", "...kbb.....bk..."],
        ["....SSSsss......", "...SSSSssss.....", "......kbbk......"],
        ["....SSSsss......", "..SSSSSssssst...", "...bbk.....kb..."],
        ["....SSSsss......", "...SSSSssss.....", "......kbbk......"],
        ["....SSSSsss.....", "..SSSSSsssstt...", "..kbb.......bk.."],
    ],
    shoulder: (8, 9),
    free: Free { shoulder: (8, 9), rest: (8, 11), out: (3, 8), front: true },
    mouth: (4, 6),
    view: View::Left,
    grips: [
        [
            grip(3, 10, 0, -1, false),
            grip(9, 7, 1, -1, false),
            grip(6, 8, -1, 0, false).short(2),
            grip(3, 10, 0, -1, false),
        ],
        [
            grip(5, 11, -1, 0, false),
            grip(4, 6, -1, 0, true),
            grip(4, 6, -1, 0, true),
            grip(6, 9, -1, 0, false),
        ],
        [
            grip(4, 10, -1, -1, true).slack(),
            grip(11, 6, 1, -1, false),
            grip(6, 5, -1, -1, false),
            grip(6, 9, -1, 1, false),
        ],
    ],
};

/// Three-quarters toward the camera and to the left: her face turned
/// left, the horns sweeping back to the right, the free hand near, the
/// staff hand on the far side, behind her.
const SOUTH_WEST: Side = Side {
    body: [
        "......w....w....",
        ".....YgGGgY.....",
        "....gSGGGGSg....",
        "...gGGGGGGGg....",
        "...gffffBGGg....",
        "...gfofofGgg....",
        "...gffffGgg.....",
        "...gGGyGGGGgg...",
        "...gSSSSsssgg...",
        "....bbybbbbb....",
        "....SSStssss....",
    ],
    mantle: ["....GGgggggggg..", "....Gggggggggg..", "....ggggggggggg.", "....gggggggggg.."],
    mantle_front: false,
    trail: 1,
    hems: [
        ["...SSSSsssss....", "...SSSSsssss....", "....kbb.kbb....."],
        ["...SSSSsssss....", "..SSSSSssssst...", "..kbb..........."],
        ["....SSSsssss....", "...SSSSsssss....", ".......kbb......"],
        ["...SSSSsssss....", "....SSSSssssst..", ".........kbb...."],
        ["....SSSsssss....", "...SSSSsssss....", ".......kbb......"],
        ["...SSSSsssss....", "..SSSSSssssstt..", "..kbb......kbb.."],
    ],
    shoulder: (4, 9),
    free: Free { shoulder: (11, 9), rest: (12, 11), out: (13, 8), front: true },
    mouth: (5, 7),
    view: View::Left,
    grips: [
        [
            grip(3, 10, 0, -1, false),
            grip(3, 7, 0, -1, false),
            grip(8, 7, -1, 1, true).short(2),
            grip(4, 10, 0, -1, false),
        ],
        [
            grip(3, 11, 0, -1, false),
            grip(5, 7, -1, 0, true),
            grip(5, 7, -1, 0, true),
            grip(5, 9, -1, 0, true),
        ],
        [
            grip(3, 10, -1, -1, true).slack(),
            grip(4, 6, 1, -1, false),
            grip(4, 5, -1, -1, true),
            grip(5, 9, -1, 1, true),
        ],
    ],
};

/// The eight facings in [`crate::FACINGS`] order.
const SIDES: [&Side; 8] = [&SOUTH, &SOUTH_EAST, &EAST, &NORTH_EAST, &NORTH, &NORTH_WEST, &WEST, &SOUTH_WEST];

/// Cloth that hangs free and moves as she does: a mantle, a cape, a
/// hood's tail.
struct Cloth {
    /// The cloth alone, from frame row `top` down.
    rows: &'static [&'static str],
    top: i32,
    /// Drawn over the body (seen from behind) rather than behind it.
    front: bool,
    /// Hangs from the hood, so it bobs with the head.
    head: bool,
    /// How far the hem follows the billow: 1 for a free mantle.
    give: f32,
}

/// What she wears seen from one side: the body above the hem (hood, face,
/// mantle and robe, frame rows 1 to 11) and the cloth.
#[derive(Clone, Copy)]
struct Dress {
    body: [&'static str; 11],
    cloths: &'static [Cloth],
}

/// A whole look: her own, or an outfit (see [`Outfit`]).
struct Wear {
    /// Colours the look's art uses beyond the shared palette.
    key: &'static [(char, Rgba)],
    /// The look from each facing; `None` for her own (drawn in [`SIDES`]).
    dresses: Option<[Dress; 8]>,
    /// The sleeves of both arms, and her hands.
    sleeve: Rgba,
    hand: Rgba,
    /// Recolours for each of the three rows of the robe's hem and her
    /// feet (drawn in her own sand robe).
    hem: [&'static [(Rgba, Rgba)]; 3],
    /// Recolours for the look's two flickering states (flames that dance
    /// from frame to frame), taken in turn.
    flicker: [&'static [(Rgba, Rgba)]; 2],
}

impl Wear {
    fn dress(&self, side: usize) -> Dress {
        match &self.dresses {
            Some(dresses) => dresses[side],
            None => Dress { body: SIDES[side].body, cloths: std::slice::from_ref(&OWN_MANTLES[side]) },
        }
    }
}

const fn own_mantle(side: &'static Side) -> Cloth {
    Cloth { rows: &side.mantle, top: 8, front: side.mantle_front, head: false, give: 1.0 }
}

/// Her own jade mantle from each side.
static OWN_MANTLES: [Cloth; 8] = [
    own_mantle(&SOUTH),
    own_mantle(&SOUTH_EAST),
    own_mantle(&EAST),
    own_mantle(&NORTH_EAST),
    own_mantle(&NORTH),
    own_mantle(&NORTH_WEST),
    own_mantle(&WEST),
    own_mantle(&SOUTH_WEST),
];

/// Her own look.
const OWN: Wear =
    Wear { key: &[], dresses: None, sleeve: TAN, hand: SKIN, hem: [&[], &[], &[]], flicker: [&[], &[]] };

fn wear(outfit: Option<Outfit>) -> &'static Wear {
    match outfit {
        None => &OWN,
        Some(Outfit::EmberPriestess) => &outfits::EMBER_PRIESTESS,
        Some(Outfit::MoonWyrm) => &outfits::MOON_WYRM,
        Some(other) => unreachable!("{other:?} is not Evrenya's"),
    }
}

/// How the mantle hangs in one frame: its hem moved `sway` pixels
/// sideways, raised `lift` pixels, and spread `flare` pixels to each side.
#[derive(Clone, Copy, Default)]
struct Billow {
    sway: i32,
    lift: i32,
    flare: i32,
}

const REST: Billow = Billow { sway: 0, lift: 0, flare: 0 };

/// How far a frame sinks: everything above the hem, and the head again on
/// its own (a footfall jolts it down into the shoulders).
#[derive(Clone, Copy)]
struct Bob {
    body: i32,
    head: i32,
    /// How far the shoulders rise as a breath fills the chest, the head and
    /// the hands keeping still.
    chest: i32,
}

const UP: Bob = Bob { body: 0, head: 0, chest: 0 };
const DOWN: Bob = Bob { body: 1, head: 0, chest: 0 };
const JOLT: Bob = Bob { body: 0, head: 1, chest: 0 };
const INHALE: Bob = Bob { body: 0, head: 0, chest: 1 };

/// The mantle bent by `billow`: each row moves in proportion to how far
/// down it hangs, so the shoulders stay put and the hem moves most.
/// `give` scales how far the hem follows (1 for a free mantle, less for
/// cloth held close).
fn billowed(mantle: &Canvas, billow: Billow, give: f32) -> Canvas {
    let rows: Vec<i32> = (0..mantle.height() as i32)
        .filter(|&y| (0..mantle.width() as i32).any(|x| mantle.get(x, y)[3] > 0))
        .collect();
    let (Some(&top), Some(&bottom)) = (rows.first(), rows.last()) else { return mantle.clone() };
    let span = (bottom - top).max(1) as f32;
    let (left, right) = (0..mantle.width() as i32)
        .filter(|&x| rows.iter().any(|&y| mantle.get(x, y)[3] > 0))
        .fold((i32::MAX, i32::MIN), |(l, r), x| (l.min(x), r.max(x)));
    let centre = (left + right) as f32 / 2.0;
    let mut out = Canvas::new(mantle.width(), mantle.height());
    for &y in &rows {
        let t = (y - top) as f32 / span * give;
        let dx = (billow.sway as f32 * t).round() as i32;
        let dy = -((billow.lift as f32 * t).round() as i32);
        let stretch = 1.0 + 2.0 * billow.flare as f32 * t / (right - left + 1) as f32;
        let xs: Vec<i32> = (0..mantle.width() as i32).filter(|&x| mantle.get(x, y)[3] > 0).collect();
        let (lo, hi) = (xs[0], xs[xs.len() - 1]);
        let to = |x: i32| (centre + (x as f32 - centre) * stretch).round() as i32;
        for x in to(lo)..=to(hi) {
            let from = (centre + (x as f32 - centre) / stretch).round() as i32;
            let color = mantle.get(from.clamp(lo, hi), y);
            if color[3] > 0 {
                out.set(x + dx, y + dy, color);
            }
        }
    }
    out
}

/// How far the staff's butt reaches back past the hand.
const STAFF_BUTT: i32 = 4;

/// The dragon skull on the staff, looking `view`: horns, a white brow,
/// `e` the eye sockets (which glow when she strikes) and the snout. The
/// staff meets it under the column [`skull_neck`] gives.
fn skull_art(view: View) -> [&'static str; 4] {
    match view {
        View::Front => ["Y..Y", "wSSw", "ewwe", ".sw."],
        View::Right => ["Y...", "wSSw", "Seww", ".tsS"],
        View::Left => ["...Y", "wSSw", "wweS", "Sst."],
        View::Back => ["Y.Y", "wSw", "SSs", ".s."],
    }
}

fn skull_neck(view: View) -> i32 {
    if view == View::Left { 2 } else { 1 }
}

/// The way the skull looks when the staff points `dir`: along the staff
/// when it is levelled, otherwise the way she looks.
fn skull_view(dir: (i32, i32), view: View) -> View {
    match dir {
        (0, 1) => View::Front,
        (0, _) => view,
        (x, _) if x > 0 => View::Right,
        _ => View::Left,
    }
}

/// The staff's tip, the last pixel of the shaft past the hand.
fn staff_tip(grip: Grip) -> (i32, i32) {
    (grip.hand.0 + grip.dir.0 * grip.len, grip.hand.1 + grip.dir.1 * grip.len)
}

/// The top-left pixel of the skull on a staff held in `grip`: over the
/// tip, or hanging under it when the staff points down.
fn skull_corner(grip: Grip, view: View) -> (i32, i32) {
    let (tx, ty) = staff_tip(grip);
    let x = tx - skull_neck(view);
    let y = match grip.dir {
        (_, 1) => ty + 1,
        (0, _) => ty - 4,
        _ => ty - 2,
    };
    (x, y)
}

/// `grip` with the staff shortened, then drawn back along itself, until
/// the skull is inside the frame (with room for the outline).
fn fitted(grip: Grip, view: View) -> Grip {
    let view = skull_view(grip.dir, view);
    let wide = skull_art(view)[0].len() as i32;
    let inside = |g: Grip| {
        let (x, y) = skull_corner(g, view);
        x >= 1 && x + wide <= 15 && (1..=11).contains(&y)
    };
    let mut grip = grip;
    while !inside(grip) && grip.len > 1 {
        grip.len -= 1;
    }
    for _ in 0..4 {
        if inside(grip) {
            break;
        }
        grip.hand = (grip.hand.0 - grip.dir.0, grip.hand.1 - grip.dir.1);
    }
    grip
}

/// How far the flail reaches past the hand to its chain's last link, swung.
const CHAIN_REACH: i32 = 4;

/// The links of the chain between the haft and the ball as it hangs.
const HANGING_LINKS: i32 = 2;

/// The flail's iron ball hanging at rest (#504), lit from the upper left; a
/// spike glints on it.
const REST_BALL: [[Rgba; 3]; 3] =
    [[STONE_LIGHT, WHITE, STONE], [STONE, STONE, STONE_DARK], [STEEL, STONE_DARK, STONE_DARK]];

/// `grip` drawn back along the swung flail until the chain's last link is
/// inside the frame (with room for the outline).
fn fitted_chain(grip: Grip) -> Grip {
    let mut grip = grip;
    for _ in 0..4 {
        let (x, y) = (grip.hand.0 + grip.dir.0 * CHAIN_REACH, grip.hand.1 + grip.dir.1 * CHAIN_REACH);
        if grip.slack || ((1..=14).contains(&x) && (1..=14).contains(&y)) {
            break;
        }
        grip.hand = (grip.hand.0 - grip.dir.0, grip.hand.1 - grip.dir.1);
    }
    grip
}

/// A line of `color` from `from` to `to`, leaving out both ends.
fn sleeve(canvas: &mut Canvas, from: (i32, i32), to: (i32, i32), color: Rgba) {
    let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs());
    for i in 1..steps {
        let x = from.0 + ((to.0 - from.0) as f32 * i as f32 / steps as f32).round() as i32;
        let y = from.1 + ((to.1 - from.1) as f32 * i as f32 / steps as f32).round() as i32;
        canvas.set(x, y, color);
    }
}

/// Draws what she holds in `grip`, with her sleeve from `shoulder` to the
/// hand in `wear`'s colours; `swing` sways the flail's hanging ball.
fn draw_arm(canvas: &mut Canvas, arm: Arm, side: &Side, grip: Grip, swing: i32, wear: &Wear) {
    let (hx, hy) = grip.hand;
    let (dx, dy) = grip.dir;
    let at = |k: i32| (hx + dx * k, hy + dy * k);
    match arm {
        Arm::Staff => {
            // Old bone, darkened: tan above the hand, bark below, the butt
            // shod dark.
            for k in -STAFF_BUTT..=grip.len {
                let (x, y) = at(k);
                let color = match k {
                    k if k == -STAFF_BUTT => BARK_DARK,
                    k if k < 0 => BARK,
                    _ => TAN,
                };
                canvas.set(x, y, color);
            }
            let view = skull_view(grip.dir, side.view);
            let (cx, cy) = skull_corner(grip, view);
            for (y, row) in skull_art(view).iter().enumerate() {
                for (x, c) in row.chars().enumerate() {
                    let color = match c {
                        'Y' => CREAM,
                        'S' => SAND_LIGHT,
                        's' => SAND,
                        't' => TAN,
                        'w' => WHITE,
                        'e' => BARK_DARK,
                        _ => continue,
                    };
                    canvas.set(cx + x as i32, cy + y as i32, color);
                }
            }
        }
        Arm::Whistle => {
            // A bone whistle, gold-bound by the hand, pale to its tip.
            for (k, color) in [(1, GOLD), (2, WHITE), (3, CREAM)] {
                let (x, y) = at(k);
                canvas.set(x, y, color);
            }
        }
        Arm::Flail => {
            // A short dark haft, then the chain's links: hanging from its
            // end with the spiked ball at rest, or flying out from it,
            // swung, toward the ball that circles her (a sprite of its own,
            // so none is drawn here: there would be two).
            let (x, y) = at(1);
            canvas.set(x, y, BARK);
            let link = |k: i32| if k % 2 == 0 { STEEL } else { STONE_LIGHT };
            if grip.slack {
                for k in 0..HANGING_LINKS {
                    canvas.set(x, y + 1 + k, link(k));
                }
                // The ball sways in toward her as she walks.
                let (x, y) = (x - dx * swing.abs(), y + 1 + HANGING_LINKS);
                for (row, pixels) in REST_BALL.iter().enumerate() {
                    for (column, &color) in pixels.iter().enumerate() {
                        canvas.set(x - 1 + column as i32, y + row as i32, color);
                    }
                }
            } else {
                for k in 2..=CHAIN_REACH {
                    let (x, y) = at(k);
                    canvas.set(x, y, link(k));
                }
            }
        }
    }
    // The arm: a sleeve (sand in her own robe) from the shoulder to the
    // hand.
    sleeve(canvas, side.shoulder, grip.hand, wear.sleeve);
    canvas.set(hx, hy, wear.hand);
}

/// Her free arm, with the hand at `hand`.
fn draw_free(canvas: &mut Canvas, free: Free, hand: (i32, i32), wear: &Wear) {
    sleeve(canvas, free.shoulder, hand, wear.sleeve);
    canvas.set(hand.0, hand.1, wear.hand);
}

/// Two notes rising from the whistle at `mouth`, drifting the way she
/// looks (`toward`), `rise` pixels up: each a gold head on a pale stem.
fn notes(canvas: &mut Canvas, mouth: (i32, i32), toward: i32, rise: i32) {
    let dir = if toward == 0 { 1 } else { toward };
    for (ox, oy) in [(2, -1), (4, -4)] {
        let (x, y) = (mouth.0 + dir * ox, mouth.1 + oy - rise);
        // Kept inside the frame, with room for the outline.
        let x = x.clamp(1, 13);
        let y = y.clamp(3, 13);
        canvas.set(x, y, GOLD);
        canvas.set(x + 1, y - 1, CREAM);
        canvas.set(x + 1, y - 2, CREAM);
    }
}

/// `color` laid over `canvas` at `(x, y)` with `alpha`: blended into
/// what is there, or left see-through over nothing.
fn tint(canvas: &mut Canvas, x: i32, y: i32, color: Rgba, alpha: f32) {
    let under = canvas.get(x, y);
    if under[3] == 0 {
        canvas.set(x, y, [color[0], color[1], color[2], (alpha * 255.0) as u8]);
    } else {
        let mix = |a: u8, b: u8| (a as f32 * (1.0 - alpha) + b as f32 * alpha).round() as u8;
        canvas.set(
            x,
            y,
            [mix(under[0], color[0]), mix(under[1], color[1]), mix(under[2], color[2]), under[3]],
        );
    }
}

/// The skull's eyes lit and a soft glow round it, `heat` from 1 (embers)
/// to 3 (blazing), drawn over the outlined frame.
fn glow(canvas: &mut Canvas, grip: Grip, view: View, heat: i32) {
    let (sx, sy) = skull_corner(grip, view);
    let (cx, cy) = (sx as f32 + 1.5, sy as f32 + 1.5);
    let radius = 1.5 + heat as f32;
    for y in 0..16 {
        for x in 0..16 {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d > 2.2 && d <= radius {
                let fade = 1.0 - (d - 2.2) / (radius - 2.2 + 0.5);
                let color = if d < 3.0 { GOLD } else { ORANGE };
                tint(canvas, x, y, color, (0.25 + 0.2 * heat as f32) * fade);
            }
        }
    }
    for (y, row) in skull_art(view).iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == 'e' {
                canvas.set(sx + x as i32, sy + y as i32, if heat > 1 { CREAM } else { GOLD });
            }
        }
    }
}

/// The pale ring the flail's chain leaves as it whirls round the hand at
/// `hand`, from `from` round to `to` (directions), brightest where the
/// chain is now.
fn whirl(canvas: &mut Canvas, hand: (i32, i32), from: (i32, i32), to: (i32, i32)) {
    let angle = |(x, y): (i32, i32)| (y as f32).atan2(x as f32);
    let (start, end) = (angle(from), angle(to));
    let mut turn = end - start;
    if turn <= 0.0 {
        turn += std::f32::consts::TAU;
    }
    let steps = 40;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        if t > 0.9 {
            break;
        }
        let a = start + turn * t;
        let x = (hand.0 as f32 + 4.0 * a.cos()).round() as i32;
        let y = (hand.1 as f32 + 3.0 * a.sin()).round() as i32;
        if (0..16).contains(&x) && (0..15).contains(&y) {
            tint(canvas, x, y, STEEL, 0.3 + 0.55 * t);
        }
    }
}

/// What a blow adds on top of the frame.
#[derive(Clone, Copy)]
enum Flourish {
    None,
    /// The skull aglow, this hot.
    Glow(i32),
    /// Notes rising this far from the whistle, her free hand flung out.
    Call(i32),
    /// The chain's whirl, from this direction round to the grip's.
    Whirl((i32, i32)),
}

/// One frame of `side` in `wear`: the hem, and over it everything above
/// lowered by `bob`, the cloth bent by `billow` and the weapon in `grip`;
/// `flicker` picks which of the look's two flickering states shows.
#[allow(clippy::too_many_arguments)]
fn frame(
    side: usize,
    wear: &Wear,
    arm: Arm,
    hem: &[&str; 3],
    bob: Bob,
    billow: Billow,
    grip: Grip,
    swing: i32,
    flourish: Flourish,
    flicker: usize,
) -> Canvas {
    let dress = wear.dress(side);
    let side = SIDES[side];
    let lit = |canvas: Canvas| canvas.swapped(wear.flicker[flicker % 2]);
    let dip = bob.body;
    let grip = match arm {
        Arm::Staff => fitted(grip, side.view),
        Arm::Whistle => grip,
        Arm::Flail => fitted_chain(grip),
    };
    let cloths: Vec<(&Cloth, Canvas)> = dress
        .cloths
        .iter()
        .map(|cloth| {
            let mut canvas = Canvas::new(16, 16);
            canvas.blit(&art_keyed(cloth.rows, wear.key), 0, cloth.top);
            (cloth, lit(billowed(&canvas, billow, cloth.give)))
        })
        .collect();
    let mut weapon = Canvas::new(16, 16);
    draw_arm(&mut weapon, arm, side, grip, swing, wear);
    let calling = matches!(flourish, Flourish::Call(_));
    let mut free = Canvas::new(16, 16);
    draw_free(&mut free, side.free, if calling { side.free.out } else { side.free.rest }, wear);
    // The head (frame rows 1 to 7) bobs on its own over the shoulders.
    let mut body = Canvas::new(16, 16);
    body.blit(&super::hero::chest(&art_keyed(&dress.body[7..], wear.key), bob.chest), 0, 0);
    body.blit(&art_keyed(&dress.body[..7], wear.key), 0, 1 + bob.head);
    let body = lit(body);
    let mut skirt = Canvas::new(16, 16);
    for (y, (row, swaps)) in hem.iter().zip(wear.hem).enumerate() {
        skirt.blit(&art(&[row]).swapped(swaps), 0, 12 + y as i32);
    }

    let mut out = Canvas::new(16, 16);
    let cloth_layer = |out: &mut Canvas, front: bool| {
        for (cloth, canvas) in cloths.iter().filter(|(cloth, _)| cloth.front == front) {
            out.blit(canvas, 0, dip + if cloth.head { bob.head } else { 0 });
        }
    };
    if !grip.front {
        out.blit(&weapon, 0, dip);
    }
    if !side.free.front {
        out.blit(&free, 0, dip);
    }
    cloth_layer(&mut out, false);
    out.blit(&skirt, 0, 0);
    out.blit(&body, 0, dip);
    cloth_layer(&mut out, true);
    if side.free.front {
        out.blit(&free, 0, dip);
    }
    if grip.front {
        out.blit(&weapon, 0, dip);
    }
    if let Flourish::Call(rise) = flourish {
        let mut sound = Canvas::new(16, 16);
        notes(&mut sound, side.mouth, -side.trail.signum(), rise);
        out.blit(&sound, 0, dip);
    }
    for x in 0..16 {
        out.set(x, 15, CLEAR);
    }
    let out = out.recolored(GREEN, JADE).recolored(GREEN_DEEP, JADE_DEEP);
    let mut out = out.outlined(OUTLINE);
    // The grip where it ends up, lowered with the body.
    let sunk = Grip { hand: (grip.hand.0, grip.hand.1 + dip), ..grip };
    match flourish {
        Flourish::Glow(heat) => glow(&mut out, sunk, skull_view(grip.dir, side.view), heat),
        Flourish::Whirl(from) => whirl(&mut out, sunk.hand, from, grip.dir),
        _ => {}
    }
    out
}

fn weapon_index(arm: Arm) -> usize {
    match arm {
        Arm::Staff => 0,
        Arm::Whistle => 1,
        Arm::Flail => 2,
    }
}

/// How the mantle hangs while she walks: settled at each footfall,
/// swinging away from the leading foot, lifted and trailing as her legs
/// pass.
fn walk_billows(side: &Side) -> [Billow; 4] {
    let trail = if side.trail == 0 {
        Billow { sway: 0, lift: 1, flare: 1 }
    } else {
        Billow { sway: side.trail, lift: 1, flare: 0 }
    };
    let (a, b) = if side.trail == 0 { (1, -1) } else { (side.trail, 0) };
    [Billow { sway: a, ..REST }, trail, Billow { sway: b, ..REST }, trail]
}

/// Idle, four frames a facing: at rest, the shoulders rising with a breath,
/// the mantle stirring after them, and settling again. The head and
/// the hands (and the flail's ball) keep still, so the eyes never leave their place.
pub fn idle(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let held = side.grips[weapon_index(arm)][0];
            let stir = Billow { sway: if side.trail == 0 { 1 } else { side.trail }, ..REST };
            // Breathing in lifts the shoulders; the cloth follows a frame later.
            [(UP, REST, 0), (INHALE, REST, 0), (INHALE, stir, 1), (UP, stir, 1)].map(
                |(bob, billow, flicker)| {
                    frame(i, wear, arm, &side.hems[0], bob, billow, held, 0, Flourish::None, flicker)
                },
            )
        })
        .collect()
}

/// Walk, four frames a facing: contact, pass, contact with the other
/// foot, pass, her feet taking turns under the swaying hem and the head
/// jolting down a pixel at each footfall.
pub fn walk(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|s| {
            let side = SIDES[s];
            let held = side.grips[weapon_index(arm)][0];
            let billows = walk_billows(side);
            (0..4).map(move |i| {
                frame(
                    s,
                    wear,
                    arm,
                    &side.hems[1 + i],
                    if i % 2 == 0 { JOLT } else { UP },
                    billows[i],
                    held,
                    [0, 1, 0, -1][i],
                    Flourish::None,
                    i,
                )
            })
        })
        .collect()
}

/// Strike, three frames a facing, played once through. The staff: raised
/// high as the skull's eyes kindle, thrust out the way she looks with the
/// skull ablaze, then drawn back with its glow fading. The whistle: put to
/// her lips, blown as her free hand flings out toward the foe and notes
/// rise, then lowered. The flail: swung up behind her, whirled round over
/// her head, and let fly forward.
pub fn strike(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let grips = side.grips[weapon_index(arm)];
            let flung = if side.trail == 0 {
                Billow { sway: 0, lift: 1, flare: 1 }
            } else {
                Billow { sway: 2 * side.trail, lift: 1, flare: 0 }
            };
            let settle = Billow { sway: side.trail, ..REST };
            let (first, second, third) = match arm {
                Arm::Staff => (Flourish::Glow(1), Flourish::Glow(3), Flourish::Glow(1)),
                Arm::Whistle => (Flourish::None, Flourish::Call(0), Flourish::Call(2)),
                Arm::Flail => (Flourish::None, Flourish::Whirl(grips[1].dir), Flourish::None),
            };
            [
                frame(i, wear, arm, &side.hems[0], UP, REST, grips[1], 0, first, 0),
                frame(i, wear, arm, &side.hems[5], DOWN, flung, grips[2], 0, second, 1),
                frame(i, wear, arm, &side.hems[5], DOWN, settle, grips[3], 0, third, 0),
            ]
        })
        .collect()
}

/// Dash, flinch and fall (see [`super::deeds`]), from every side.
pub fn deeds(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    let poses: Vec<super::deeds::Poses> = (0..SIDES.len())
        .map(|i| {
            let side = SIDES[i];
            let blown = |by: i32| match side.trail {
                0 => Billow { sway: 0, lift: 2, flare: 1 },
                trail => Billow { sway: by * trail, lift: 1, flare: 0 },
            };
            let held = side.grips[weapon_index(arm)][0];
            // The staff falls along her body, under her.
            let laid = match arm {
                Arm::Staff => grip(if side.trail < 0 { 9 } else { 6 }, 10, 0, -1, false),
                _ => held,
            };
            let pose = |hem: usize, bob, billow| {
                frame(i, wear, arm, &side.hems[hem], bob, billow, held, 0, Flourish::None, 0)
            };
            super::deeds::Poses {
                ready: pose(0, DOWN, blown(1)),
                stride: pose(5, DOWN, blown(3)),
                reel: pose(5, UP, blown(-2)),
                limp: pose(0, UP, REST),
                down: frame(i, wear, arm, &side.hems[0], UP, REST, laid, 0, Flourish::None, 0),
            }
        })
        .collect();
    super::deeds::frames(&poses)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_facing_is_drawn_sixteen_wide() {
        for side in SIDES {
            for row in side.body.iter().chain(&side.mantle).chain(side.hems.iter().flatten()) {
                assert_eq!(row.chars().count(), 16, "{row:?}");
            }
        }
        for wear in outfits::ALL {
            for dress in wear.dresses.expect("an outfit is drawn from every side") {
                for row in dress.body.iter().chain(dress.cloths.iter().flat_map(|cloth| cloth.rows)) {
                    assert_eq!(row.chars().count(), 16, "{row:?}");
                }
            }
        }
    }

    /// The flail's chain is whole and inside the frame (with room for the
    /// outline) in every pose, and at rest hangs with the ball at its end,
    /// seen from every side. Swung, it has none: that ball flies on its own
    /// (#504).
    #[test]
    fn the_flails_chain_and_ball_are_never_cut_off() {
        let iron = [STEEL, STONE_LIGHT, STONE, STONE_DARK, WHITE];
        let drawn = |grip: Grip, side: &Side, swing: i32| {
            let mut wide = Canvas::new(48, 48);
            let moved = |(x, y): (i32, i32)| (x + 16, y + 16);
            let grip = Grip { hand: moved(grip.hand), ..grip };
            draw_arm(&mut wide, Arm::Flail, &Side { shoulder: grip.hand, ..*side }, grip, swing, &OWN);
            (0..48)
                .flat_map(|y| (0..48).map(move |x| (x, y)))
                .filter(|&(x, y)| iron.contains(&wide.get(x, y)))
                .map(|(x, y)| (x - 16, y - 16))
                .collect::<Vec<_>>()
        };
        for (i, side) in SIDES.iter().enumerate() {
            let grips = side.grips[weapon_index(Arm::Flail)];
            for (pose, grip) in grips.into_iter().enumerate() {
                for swing in [-1, 0, 1] {
                    let seen = drawn(fitted_chain(grip), side, swing);
                    let whole = if pose == 0 { HANGING_LINKS as usize + 9 } else { 3 };
                    assert_eq!(seen.len(), whole, "facing {i}, pose {pose}");
                    assert!(
                        seen.iter().all(|(x, y)| (1..=14).contains(x) && (1..=14).contains(y)),
                        "facing {i}, pose {pose}: {seen:?}"
                    );
                }
            }
            assert!(grips[0].slack && grips[1..].iter().all(|grip| !grip.slack));
            assert!(drawn(grips[0], side, 0).iter().all(|&(_, y)| y >= grips[0].hand.1));
        }
        for outfit in [None, Some(Outfit::EmberPriestess), Some(Outfit::MoonWyrm)] {
            for (i, frame) in idle(Arm::Flail, outfit).iter().enumerate() {
                let ball = (12..15).flat_map(|y| (0..16).map(move |x| (x, y)));
                let shown = ball.filter(|&(x, y)| iron.contains(&frame.get(x, y))).count();
                assert!(shown >= 7, "{outfit:?}, frame {i}: the ball is hidden ({shown})");
            }
        }
    }

    /// An outfit's art uses only its own colours and the shared palette's:
    /// no character in it is left unkeyed (and so drawn see-through).
    #[test]
    fn outfit_art_is_fully_keyed() {
        for wear in outfits::ALL {
            for dress in wear.dresses.unwrap() {
                for row in dress.body.iter().chain(dress.cloths.iter().flat_map(|cloth| cloth.rows)) {
                    let canvas = art_keyed(&[row], wear.key);
                    let drawn = (0..16).filter(|&x| canvas.get(x, 0)[3] > 0).count();
                    let marked = row.chars().filter(|&c| c != '.').count();
                    assert_eq!(drawn, marked, "{row:?}");
                }
            }
        }
    }

    /// An outfit is never drawn in the ground's greens, so no dye can
    /// reach it and it never melts into the grass.
    #[test]
    fn outfits_wear_no_green() {
        for outfit in [Outfit::EmberPriestess, Outfit::MoonWyrm] {
            for arm in [Arm::Staff, Arm::Whistle, Arm::Flail] {
                let frames = [idle(arm, Some(outfit)), walk(arm, Some(outfit)), strike(arm, Some(outfit))];
                for frame in frames.iter().flatten() {
                    for y in 0..16 {
                        for x in 0..16 {
                            let color = frame.get(x, y);
                            assert!(
                                ![GREEN, GREEN_DEEP, JADE, JADE_DEEP].contains(&color),
                                "{outfit:?} at {x},{y}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// An outfit's cloth moves as she walks, like her own mantle.
    #[test]
    fn outfit_cloth_sways_on_the_walk() {
        for outfit in [Outfit::EmberPriestess, Outfit::MoonWyrm] {
            let wear = wear(Some(outfit));
            for (i, side) in SIDES.iter().enumerate() {
                let held = side.grips[0][0];
                let billows = walk_billows(side);
                let pose = |billow| {
                    frame(i, wear, Arm::Staff, &side.hems[1], UP, billow, held, 0, Flourish::None, 0)
                        .into_rgba()
                };
                assert_ne!(pose(REST), pose(billows[1]), "{outfit:?} facing {i} doesn't sway");
            }
        }
    }

    /// The Ember Priestess's crown of flames dances: it differs from one
    /// step of the walk to the next even where nothing else would.
    #[test]
    fn the_ember_crown_flickers() {
        let wear = wear(Some(Outfit::EmberPriestess));
        for (i, side) in SIDES.iter().enumerate() {
            let held = side.grips[0][0];
            let pose = |flicker| {
                frame(i, wear, Arm::Staff, &side.hems[0], UP, REST, held, 0, Flourish::None, flicker)
                    .into_rgba()
            };
            assert_ne!(pose(0), pose(1), "facing {i}");
        }
    }

    /// Her hood and mantle are the jade on her, which a dye recolours:
    /// they show in every frame, and the robe's hem and her feet are never
    /// jade.
    #[test]
    fn only_the_hood_and_mantle_are_jade() {
        let jade = |frame: &Canvas, rows: std::ops::Range<i32>| {
            rows.flat_map(|y| (0..16).map(move |x| (x, y)))
                .filter(|&(x, y)| [JADE, JADE_DEEP].contains(&frame.get(x, y)))
                .count()
        };
        for arm in [Arm::Staff, Arm::Whistle, Arm::Flail] {
            for frame in idle(arm, None).iter().chain(&walk(arm, None)).chain(&strike(arm, None)) {
                assert!(jade(frame, 0..12) > 20, "{arm:?}: the hood and mantle show");
                assert_eq!(jade(frame, 13..16), 0, "{arm:?}: the hem is sand");
            }
        }
    }
}
