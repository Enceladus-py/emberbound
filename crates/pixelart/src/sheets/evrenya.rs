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

use super::hero::{JADE, JADE_DEEP};
use crate::Outfit;
use crate::canvas::{CLEAR, Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, CREAM, GOLD, GREEN, GREEN_DEEP, ORANGE, OUTLINE, SAND, SAND_LIGHT, SKIN, STEEL,
    STONE_LIGHT, TAN, WHITE, art,
};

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
}

const fn grip(x: i32, y: i32, dx: i32, dy: i32, front: bool) -> Grip {
    Grip { hand: (x, y), dir: (dx, dy), front, len: 6 }
}

impl Grip {
    /// The same grip with the staff running only `len` past the hand: held
    /// short, or pointed at the camera.
    const fn short(self, len: i32) -> Grip {
        Grip { len, ..self }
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
            grip(3, 11, -1, -1, true),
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
            grip(4, 11, -1, -1, true),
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
            grip(11, 11, 1, -1, true),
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
            grip(12, 11, 1, -1, true),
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
            grip(13, 11, 1, -1, true),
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
            grip(12, 11, 1, -1, false),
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
            grip(9, 11, -1, -1, false),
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
            grip(3, 11, -1, -1, false),
            grip(4, 6, 1, -1, false),
            grip(4, 5, -1, -1, true),
            grip(5, 9, -1, 1, true),
        ],
    ],
};

/// The eight facings in [`crate::FACINGS`] order.
const SIDES: [&Side; 8] = [&SOUTH, &SOUTH_EAST, &EAST, &NORTH_EAST, &NORTH, &NORTH_WEST, &WEST, &SOUTH_WEST];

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
}

const UP: Bob = Bob { body: 0, head: 0 };
const DOWN: Bob = Bob { body: 1, head: 0 };
const JOLT: Bob = Bob { body: 0, head: 1 };

/// The mantle bent by `billow`: each row moves in proportion to how far
/// down it hangs, so the shoulders stay put and the hem moves most.
fn billowed(mantle: &Canvas, billow: Billow) -> Canvas {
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
        let t = (y - top) as f32 / span;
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
/// hand; `swing` sways the flail's chain a pixel either way.
fn draw_arm(canvas: &mut Canvas, arm: Arm, side: &Side, grip: Grip, swing: i32) {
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
            // A short dark haft, then the chain's links rising from it
            // toward the ball that circles her.
            let (x, y) = at(1);
            canvas.set(x, y, BARK);
            for k in 2..=4 {
                let (x, y) = at(k);
                let off = if k == 4 { swing } else { 0 };
                let (x, y) = if dx == 0 { (x + off, y) } else { (x, y + off) };
                canvas.set(x, y, if k % 2 == 0 { STEEL } else { STONE_LIGHT });
            }
        }
    }
    // The arm: a sand sleeve from the shoulder to the hand.
    sleeve(canvas, side.shoulder, grip.hand, TAN);
    canvas.set(hx, hy, SKIN);
}

/// Her free arm, with the hand at `hand`.
fn draw_free(canvas: &mut Canvas, free: Free, hand: (i32, i32)) {
    sleeve(canvas, free.shoulder, hand, TAN);
    canvas.set(hand.0, hand.1, SKIN);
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

/// One frame: the hem, and over it everything above lowered by `bob`, the
/// mantle bent by `billow` and the weapon in `grip`.
fn frame(
    side: &Side,
    arm: Arm,
    hem: &[&str; 3],
    bob: Bob,
    billow: Billow,
    grip: Grip,
    swing: i32,
    flourish: Flourish,
) -> Canvas {
    let dip = bob.body;
    let grip = if arm == Arm::Staff { fitted(grip, side.view) } else { grip };
    let mut mantle = Canvas::new(16, 16);
    mantle.blit(&art(&side.mantle), 0, 8);
    let mantle = billowed(&mantle, billow);
    let mut weapon = Canvas::new(16, 16);
    draw_arm(&mut weapon, arm, side, grip, swing);
    let calling = matches!(flourish, Flourish::Call(_));
    let mut free = Canvas::new(16, 16);
    draw_free(&mut free, side.free, if calling { side.free.out } else { side.free.rest });
    // The head (frame rows 1 to 7) bobs on its own over the shoulders.
    let mut body = Canvas::new(16, 16);
    body.blit(&art(&side.body[7..]), 0, 8);
    body.blit(&art(&side.body[..7]), 0, 1 + bob.head);

    let mut out = Canvas::new(16, 16);
    if !grip.front {
        out.blit(&weapon, 0, dip);
    }
    if !side.free.front {
        out.blit(&free, 0, dip);
    }
    if !side.mantle_front {
        out.blit(&mantle, 0, dip);
    }
    out.blit(&art(hem), 0, 12);
    out.blit(&body, 0, dip);
    if side.mantle_front {
        out.blit(&mantle, 0, dip);
    }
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

/// Idle, four frames a facing: standing, then breathing out a pixel lower
/// with the mantle stirring, each held two frames.
pub fn idle(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let _ = outfit;
    SIDES
        .iter()
        .flat_map(|side| {
            let held = side.grips[weapon_index(arm)][0];
            let stir = Billow { sway: if side.trail == 0 { 1 } else { side.trail }, ..REST };
            let (rest, breath) = (
                frame(side, arm, &side.hems[0], UP, REST, held, 0, Flourish::None),
                frame(side, arm, &side.hems[0], DOWN, stir, held, 1, Flourish::None),
            );
            [rest.clone(), rest, breath.clone(), breath]
        })
        .collect()
}

/// Walk, four frames a facing: contact, pass, contact with the other
/// foot, pass, her feet taking turns under the swaying hem and the head
/// jolting down a pixel at each footfall.
pub fn walk(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let _ = outfit;
    SIDES
        .iter()
        .flat_map(|side| {
            let held = side.grips[weapon_index(arm)][0];
            let billows = walk_billows(side);
            (0..4).map(move |i| {
                frame(
                    side,
                    arm,
                    &side.hems[1 + i],
                    if i % 2 == 0 { JOLT } else { UP },
                    billows[i],
                    held,
                    [0, 1, 0, -1][i],
                    Flourish::None,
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
    let _ = outfit;
    SIDES
        .iter()
        .flat_map(|side| {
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
                frame(side, arm, &side.hems[0], UP, REST, grips[1], 0, first),
                frame(side, arm, &side.hems[5], DOWN, flung, grips[2], 0, second),
                frame(side, arm, &side.hems[5], DOWN, settle, grips[3], 0, third),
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
            for row in side.body.iter().chain(&side.mantle).chain(side.hems.iter().flatten()) {
                assert_eq!(row.chars().count(), 16, "{row:?}");
            }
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
