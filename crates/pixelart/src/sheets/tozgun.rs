//! Tozgun, the Ranger, drawn from all eight sides of the isometric view
//! (see [`crate::FACINGS`]): a peaked teal hood lit along its crown, its
//! point flopping back, a short teal mantle with a ragged hem clasped in
//! gold at the throat, a quiver of red-fletched arrows slung across his
//! back from the right shoulder, a tan jerkin, brown breeches and dark
//! boots. He carries a longbow as tall as he is in his left hand, or a
//! crossbow or a glaive in his right.
//!
//! Each facing is drawn by hand in layers: the body (hood, face, mantle
//! and jerkin), the hanging back of the mantle, the quiver, the legs in
//! each step, and both arms with what they hold, placed per facing and per
//! moment of the strike. The hood and mantle are drawn in the art's
//! greens and turned teal afterwards, so a dye finds them (see
//! [`super::hero::cloth_parts`]).

use crate::Outfit;
use crate::canvas::{CLEAR, Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, COAL, CREAM, GOLD, GREEN, GREEN_DEEP, LIME, OUTLINE, RED, SAND, SKIN, STEEL, STONE,
    STONE_LIGHT, TAN, WHITE, art, art_keyed,
};

mod outfits;

/// What Tozgun holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    Longbow,
    Crossbow,
    Glaive,
}

/// A hand at a pixel of the frame, drawn in front of the body or behind it.
#[derive(Clone, Copy)]
struct Hand {
    at: (i32, i32),
    front: bool,
}

const fn hand(x: i32, y: i32, front: bool) -> Hand {
    Hand { at: (x, y), front }
}

/// The longbow at one moment: the left hand on its grip, whether it is
/// held upright or level (aimed straight into or out of the screen, its
/// limbs then reach left and right), which way its tips curve back on the
/// screen (-1 left or up, 1 right or down), how far it is bent (0 slack to
/// 2 full draw), and the right hand, on the string with an arrow nocked or
/// not.
#[derive(Clone, Copy)]
struct BowPose {
    grip: Hand,
    level: bool,
    bend: i32,
    flex: usize,
    right: Hand,
    nocked: bool,
}

const fn bow(grip: Hand, bend: i32, flex: usize, right: Hand, nocked: bool) -> BowPose {
    BowPose { grip, level: false, bend, flex, right, nocked }
}

/// A longbow held level.
const fn level_bow(grip: Hand, bend: i32, flex: usize, right: Hand, nocked: bool) -> BowPose {
    BowPose { grip, level: true, bend, flex, right, nocked }
}

/// The crossbow at one moment: the right hand on the stock, the way it
/// points (a step of -1, 0 or 1 on each axis), whether a bolt is laid on
/// it, whether it is going off, and the left hand under its fore-end.
#[derive(Clone, Copy)]
struct CrossbowPose {
    hand: Hand,
    dir: (i32, i32),
    loaded: bool,
    flash: bool,
    brace: Option<Hand>,
}

const fn xbow(hand: Hand, dir: (i32, i32), loaded: bool, flash: bool, brace: Option<Hand>) -> CrossbowPose {
    CrossbowPose { hand, dir, loaded, flash, brace }
}

/// The glaive at one moment: the right hand, and where the disc's hub sits
/// (gone once thrown).
#[derive(Clone, Copy)]
struct GlaivePose {
    hand: Hand,
    disc: Option<(i32, i32)>,
}

const fn glaive(hand: Hand, disc: Option<(i32, i32)>) -> GlaivePose {
    GlaivePose { hand, disc }
}

/// One of the eight facings, drawn by hand.
struct Side {
    /// Hood, face, mantle, jerkin and belt: frame rows 1 to 11.
    body: [&'static str; 11],
    /// The back of the mantle, hanging free, from frame row 1 down.
    cloak: &'static [&'static str],
    /// The mantle hangs over the body (seen from behind) rather than behind it.
    cloak_front: bool,
    /// The quiver across his back, from frame row 1 down: over the mantle
    /// from behind, behind him from the front.
    quiver: &'static [&'static str],
    /// Which way the mantle trails on the screen as he walks: -1 left, 1
    /// right, 0 straight back into or out of the screen.
    trail: i32,
    /// The legs, frame rows 12 to 14: standing, then the walk (contact,
    /// pass, contact with the other foot, pass), then the braced stance of
    /// a shot.
    legs: [[&'static str; 3]; 6],
    /// Which way he shoots on the screen.
    aim: (i32, i32),
    /// The right shoulder, then the left: where each arm starts.
    shoulders: [(i32, i32); 2],
    /// Where each free hand hangs, right then left.
    rests: [Hand; 2],
    /// The longbow held, at full draw, loosed, and the hand back to the quiver.
    bow: [BowPose; 4],
    /// The crossbow carried, levelled, kicking as it shoots, and lowered.
    crossbow: [CrossbowPose; 4],
    /// The glaive held, drawn back across the body, flung, and the arm
    /// following through.
    glaive: [GlaivePose; 4],
}

const FRONT_STAND: [&str; 3] = [".....BB..BB.....", ".....bk..bk.....", ".....kk..kk....."];
const FRONT_STEP_A: [&str; 3] = [".....BB..BB.....", ".....bk..kk.....", "....bkk........."];
const FRONT_STEP_B: [&str; 3] = [".....BB..BB.....", ".....bk..bk.....", "..........kkk..."];
const FRONT_BRACE: [&str; 3] = [".....BB..BB.....", "....bk....bk....", "...bkk....kkk..."];

const BACK_STAND: [&str; 3] = [".....BB..BB.....", ".....bk..bk.....", ".....kk..kk....."];
const BACK_STEP_A: [&str; 3] = [".....BB..BB.....", ".....kk..bk.....", ".........kk....."];
const BACK_STEP_B: [&str; 3] = [".....BB..BB.....", ".....bk..kk.....", ".....kk........."];
const BACK_BRACE: [&str; 3] = [".....BB..BB.....", "....bk....bk....", "....kk....kk...."];

const SOUTH: Side = Side {
    body: [
        ".......L........",
        "......LGg.......",
        ".....LGGGg......",
        "....LGGGGGg.....",
        "....GggggggG....",
        "....GfoffofG....",
        "....gGffffGg....",
        "...LGGGyGGGGg...",
        "...GGGtttBGGg...",
        "....gbbbybbg....",
        "....BttttBBB....",
    ],
    cloak: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "..LGGGGGGGGGGg..",
        "..GGGGGGGGGGGg..",
        "..gGGGGGGGGGGg..",
        "..ggGGGGGGGGGg..",
    ],
    cloak_front: false,
    quiver: &[
        "................",
        "................",
        "..R.............",
        "..wR............",
        "...rB...........",
        "....B...........",
    ],
    trail: 0,
    legs: [FRONT_STAND, FRONT_STEP_A, FRONT_STAND, FRONT_STEP_B, FRONT_STAND, FRONT_BRACE],
    aim: (0, 1),
    shoulders: [(4, 8), (11, 8)],
    rests: [hand(3, 10, true), hand(12, 10, true)],
    bow: [
        bow(hand(14, 8, true), -1, 0, hand(3, 10, true), false),
        level_bow(hand(8, 11, true), -1, 2, hand(8, 8, true), true),
        level_bow(hand(8, 11, true), -1, 0, hand(4, 8, true), false),
        level_bow(hand(8, 11, true), -1, 0, hand(3, 6, true), false),
    ],
    crossbow: [
        xbow(hand(5, 9, true), (0, 1), true, false, None),
        xbow(hand(8, 7, true), (0, 1), true, false, Some(hand(10, 9, true))),
        xbow(hand(8, 6, true), (0, 1), false, true, Some(hand(10, 8, true))),
        xbow(hand(8, 8, true), (0, 1), false, false, Some(hand(10, 10, true))),
    ],
    glaive: [
        glaive(hand(3, 10, true), Some((2, 11))),
        glaive(hand(3, 7, true), Some((2, 6))),
        glaive(hand(5, 10, true), Some((6, 12))),
        glaive(hand(7, 10, true), None),
    ],
};

const SOUTH_EAST: Side = Side {
    body: [
        "......L.........",
        ".....LGg........",
        ".....LGGGg......",
        "....LGGGGGGg....",
        "....LGGgggggG...",
        "....GGGfofofG...",
        "....gGGGfffGg...",
        "...LGGGGGyGGg...",
        "...GGGGGtttBg...",
        "....gbbbbbybg...",
        "....BBtttttB....",
    ],
    cloak: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "..LGGGGGGGGG....",
        "..GGGGGGGGGG....",
        "..gGGGGGGGGG....",
        "..g.gGGGGGg.....",
    ],
    cloak_front: false,
    quiver: &[
        "................",
        "................",
        "..R.............",
        "..wR............",
        "..rwB...........",
        "...BB...........",
    ],
    trail: -1,
    legs: [
        [".....BB..BB.....", ".....bk..bk.....", ".....kkb.kkb...."],
        [".....BB..BB.....", ".....bk..kk.....", "......kkb......."],
        [".....BB..BB.....", ".....bk..bk.....", ".....kkb.kkb...."],
        [".....BB..BB.....", ".....bk...bk....", "..........kkb..."],
        [".....BB..BB.....", ".....bk..bk.....", ".....kkb.kkb...."],
        [".....BB..BB.....", "....bk.....bk...", "....kk.....kkb.."],
    ],
    aim: (1, 1),
    shoulders: [(4, 8), (12, 8)],
    rests: [hand(3, 10, true), hand(13, 10, false)],
    bow: [
        bow(hand(13, 8, false), -1, 0, hand(3, 10, true), false),
        bow(hand(12, 8, true), -1, 2, hand(9, 7, true), true),
        bow(hand(12, 8, true), -1, 0, hand(6, 7, true), false),
        bow(hand(12, 9, true), -1, 0, hand(4, 6, true), false),
    ],
    crossbow: [
        xbow(hand(9, 10, true), (1, 0), true, false, None),
        xbow(hand(7, 7, true), (1, 1), true, false, Some(hand(9, 10, true))),
        xbow(hand(7, 7, true), (1, 0), false, true, Some(hand(9, 8, true))),
        xbow(hand(7, 8, true), (1, 1), false, false, None),
    ],
    glaive: [
        glaive(hand(3, 10, true), Some((2, 11))),
        glaive(hand(3, 7, true), Some((2, 6))),
        glaive(hand(8, 10, true), Some((10, 12))),
        glaive(hand(10, 10, true), None),
    ],
};

const EAST: Side = Side {
    body: [
        "....L...........",
        "....LGGg........",
        ".....LGGGg......",
        ".....LGGGGGg....",
        ".....GGGGgggG...",
        ".....gGGGfof....",
        "......gGGfff....",
        ".....LGGGGtt....",
        ".....GGGGGtB....",
        ".....gbbbbyb....",
        ".....BBtttB.....",
    ],
    cloak: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....LG.........",
        "....LGG.........",
        "...gGGG.........",
        "...g.gG.........",
    ],
    cloak_front: false,
    quiver: &[
        "................",
        "................",
        "................",
        "..Rw............",
        "..wR............",
        "...B............",
        "...Bt...........",
        "....B...........",
    ],
    trail: -1,
    legs: [
        [".....bbBB.......", ".....kkbb.......", ".....kkkbb......"],
        [".....bbBB.......", "....bb..Bb......", "...kk....bkk...."],
        ["......bBB.......", "......bbb.......", "......kkkb......"],
        [".....BBbb.......", "....Bb..bb......", "...bkk....kk...."],
        ["......bBB.......", "......bbb.......", "......kkkb......"],
        [".....bbBB.......", "....bb...Bb.....", "..kk......bkk..."],
    ],
    aim: (1, 0),
    shoulders: [(7, 8), (9, 8)],
    rests: [hand(7, 10, true), hand(9, 10, false)],
    bow: [
        bow(hand(13, 8, false), -1, 0, hand(7, 10, true), false),
        bow(hand(12, 7, true), -1, 2, hand(8, 7, true), true),
        bow(hand(12, 7, true), -1, 0, hand(6, 7, true), false),
        bow(hand(11, 8, true), -1, 0, hand(5, 6, false), false),
    ],
    crossbow: [
        xbow(hand(8, 10, true), (1, 0), true, false, None),
        xbow(hand(8, 8, true), (1, 0), true, false, Some(hand(11, 8, false))),
        xbow(hand(7, 8, true), (1, -1), false, true, Some(hand(9, 7, false))),
        xbow(hand(8, 9, true), (1, 0), false, false, None),
    ],
    glaive: [
        glaive(hand(7, 10, true), Some((8, 11))),
        glaive(hand(4, 8, true), Some((2, 8))),
        glaive(hand(11, 8, true), Some((13, 8))),
        glaive(hand(12, 9, true), None),
    ],
};

const NORTH_EAST: Side = Side {
    body: [
        "........L.......",
        ".......LGg......",
        "......LGGGg.....",
        ".....LGGGGGg....",
        "....LGGGGGGG....",
        "....GGGGGGGgf...",
        ".....ggggggg....",
        "....tBBBBBBB....",
        "....BBBBBBBB....",
        "...bbbbbbbbb....",
        "....BBBBBBB.....",
    ],
    cloak: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "...LGGGGGGGg....",
        "...GGGGGGGGg....",
        "...gGg.Gg.gg....",
    ],
    cloak_front: true,
    quiver: &[
        "................",
        "................",
        "................",
        "................",
        "...........R....",
        "..........Rwr...",
        "..........rBB...",
        ".........ByB....",
        "........BtB.....",
        ".......BtB......",
        "......bB........",
    ],
    trail: -1,
    legs: [
        BACK_STAND,
        [".....BB..BB.....", ".....kk..bk.....", "..........kb...."],
        BACK_STAND,
        [".....BB..BB.....", ".....bk..kk.....", ".....kk........."],
        BACK_STAND,
        [".....BB..BB.....", "....kk....bk....", "....kk.....kb..."],
    ],
    aim: (1, -1),
    shoulders: [(11, 8), (4, 8)],
    rests: [hand(12, 10, true), hand(3, 10, false)],
    bow: [
        bow(hand(1, 8, false), 1, 0, hand(12, 10, true), false),
        bow(hand(13, 6, false), -1, 2, hand(11, 7, true), true),
        bow(hand(13, 6, false), -1, 0, hand(13, 9, true), false),
        bow(hand(13, 7, false), -1, 0, hand(12, 5, true), false),
    ],
    crossbow: [
        xbow(hand(10, 10, true), (1, 0), true, false, None),
        xbow(hand(10, 8, true), (1, -1), true, false, None),
        xbow(hand(10, 8, true), (0, -1), false, true, None),
        xbow(hand(11, 9, true), (1, -1), false, false, None),
    ],
    glaive: [
        glaive(hand(12, 10, true), Some((13, 11))),
        glaive(hand(12, 6, true), Some((13, 5))),
        glaive(hand(12, 6, true), Some((13, 3))),
        glaive(hand(13, 7, true), None),
    ],
};

const NORTH: Side = Side {
    body: [
        ".......L........",
        "......LGg.......",
        ".....LGGGg......",
        "....LGGGGGg.....",
        "....GGGGGGGg....",
        "....GGGGGGgg....",
        ".....gggggg.....",
        "....tBBBBBBB....",
        "....BBBBBBBB....",
        "...bbbbbbbbb....",
        "....BBBBBBBB....",
    ],
    cloak: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "...LGGGGGGGGg...",
        "...GGGGGGGGGg...",
        "...gGg.gGg.gGg..",
    ],
    cloak_front: true,
    quiver: &[
        "................",
        "................",
        "................",
        "................",
        "...........R....",
        "..........wRr...",
        "..........rBB...",
        ".........ByB....",
        "........BtB.....",
        ".......BtB......",
        "......bB........",
    ],
    trail: 0,
    legs: [BACK_STAND, BACK_STEP_A, BACK_STAND, BACK_STEP_B, BACK_STAND, BACK_BRACE],
    aim: (0, -1),
    shoulders: [(11, 8), (4, 8)],
    rests: [hand(12, 10, true), hand(3, 10, true)],
    bow: [
        bow(hand(1, 8, true), 1, 0, hand(12, 10, true), false),
        level_bow(hand(8, 3, false), 1, 2, hand(12, 5, true), true),
        level_bow(hand(8, 3, false), 1, 0, hand(13, 7, true), false),
        level_bow(hand(8, 4, false), 1, 0, hand(12, 4, true), false),
    ],
    crossbow: [
        xbow(hand(11, 11, true), (0, -1), true, false, None),
        xbow(hand(10, 7, true), (0, -1), true, false, Some(hand(8, 7, false))),
        xbow(hand(10, 8, true), (0, -1), false, true, Some(hand(8, 8, false))),
        xbow(hand(10, 8, true), (0, -1), false, false, None),
    ],
    glaive: [
        glaive(hand(12, 10, true), Some((13, 11))),
        glaive(hand(12, 6, true), Some((13, 5))),
        glaive(hand(11, 5, true), Some((10, 2))),
        glaive(hand(10, 6, false), None),
    ],
};

const NORTH_WEST: Side = Side {
    body: [
        ".......L........",
        "......LGg.......",
        ".....LGGGg......",
        "....LGGGGGg.....",
        "....LGGGGGGG....",
        "...fGGGGGGGg....",
        ".....gggggg.....",
        "....tBBBBBBB....",
        "....BBBBBBBB....",
        "....bbbbbbbbb...",
        ".....BBBBBBB....",
    ],
    cloak: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....LGGGGGGGg...",
        "....GGGGGGGGg...",
        "....gGg.gGg.gg..",
    ],
    cloak_front: true,
    quiver: &[
        "................",
        "................",
        "................",
        "................",
        "............R...",
        "...........wRr..",
        "...........rBB..",
        "..........ByB...",
        ".........BtB....",
        "........BtB.....",
        ".......bB.......",
    ],
    trail: 1,
    legs: [
        BACK_STAND,
        [".....BB..BB.....", ".....kk..bk.....", ".........kk....."],
        BACK_STAND,
        [".....BB..BB.....", ".....bk..kk.....", "....bk.........."],
        BACK_STAND,
        [".....BB..BB.....", "....bk....kk....", "...bk.....kk...."],
    ],
    aim: (-1, -1),
    shoulders: [(12, 8), (4, 8)],
    rests: [hand(13, 10, false), hand(3, 10, true)],
    bow: [
        bow(hand(1, 8, true), 1, 0, hand(13, 10, false), false),
        bow(hand(2, 6, true), 1, 2, hand(6, 7, false), true),
        bow(hand(2, 6, true), 1, 0, hand(9, 8, false), false),
        bow(hand(2, 7, true), 1, 0, hand(11, 5, false), false),
    ],
    crossbow: [
        xbow(hand(12, 11, false), (0, -1), true, false, None),
        xbow(hand(7, 8, true), (-1, -1), true, false, Some(hand(5, 7, true))),
        xbow(hand(7, 8, true), (0, -1), false, true, Some(hand(5, 8, true))),
        xbow(hand(7, 9, true), (-1, -1), false, false, None),
    ],
    glaive: [
        glaive(hand(13, 10, false), Some((14, 11))),
        glaive(hand(13, 7, false), Some((14, 6))),
        glaive(hand(5, 6, true), Some((3, 4))),
        glaive(hand(4, 7, true), None),
    ],
};

const WEST: Side = Side {
    body: [
        "...........L....",
        "........LGGg....",
        "......LGGGg.....",
        "....LGGGGGg.....",
        "...LgggGGGGg....",
        "....fofGGGg.....",
        "....fffGGg......",
        "....ttLGGGg.....",
        "....BtGGGGg.....",
        "....bybbbbg.....",
        "....BtttBB......",
    ],
    cloak: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".........Gg.....",
        ".........GGg....",
        ".........GGGg...",
        ".........Gg.g...",
    ],
    cloak_front: false,
    quiver: &[
        "................",
        "................",
        "................",
        "............wR..",
        "............Rw..",
        "...........tB...",
        "...........B....",
        "..........B.....",
    ],
    trail: 1,
    legs: [
        [".......BBbb.....", ".......bbkk.....", "......bbkkk....."],
        [".......BBbb.....", "......bB..bb....", "....kkb....kk..."],
        [".......BBb......", ".......bbb......", "......bkkk......"],
        [".......bbBB.....", "......bb..bB....", "....kk....kkb..."],
        [".......BBb......", ".......bbb......", "......bkkk......"],
        [".......BBbb.....", ".....bB...bb....", "...kkb......kk.."],
    ],
    aim: (-1, 0),
    shoulders: [(8, 8), (7, 8)],
    rests: [hand(8, 10, false), hand(6, 10, true)],
    bow: [
        bow(hand(2, 8, true), 1, 0, hand(8, 10, false), false),
        bow(hand(3, 7, true), 1, 2, hand(7, 7, true), true),
        bow(hand(3, 7, true), 1, 0, hand(9, 7, false), false),
        bow(hand(4, 8, true), 1, 0, hand(10, 6, false), false),
    ],
    crossbow: [
        xbow(hand(8, 10, true), (-1, 0), true, false, None),
        xbow(hand(8, 8, true), (-1, 0), true, false, Some(hand(5, 8, true))),
        xbow(hand(9, 8, true), (-1, -1), false, true, Some(hand(6, 7, true))),
        xbow(hand(8, 9, true), (-1, 0), false, false, None),
    ],
    glaive: [
        glaive(hand(5, 10, false), Some((3, 11))),
        glaive(hand(11, 8, false), Some((13, 8))),
        glaive(hand(4, 8, true), Some((2, 8))),
        glaive(hand(3, 9, true), None),
    ],
};

const SOUTH_WEST: Side = Side {
    body: [
        ".........L......",
        "........LGg.....",
        "......LGGGg.....",
        "....LGGGGGGg....",
        "...LgggggGGG....",
        "...GfofofGGg....",
        "...gGfffGGgg....",
        "...LGGyGGGGGg...",
        "...gBtttGGGGg...",
        "...gbybbbbbg....",
        "....BtttttBB....",
    ],
    cloak: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....LGGGGGGGGG..",
        "....GGGGGGGGGGg.",
        "....GGGGGGGGGGg.",
        ".....gGGGGGg.g..",
    ],
    cloak_front: false,
    quiver: &[
        "................",
        "................",
        "................",
        "............wR..",
        "............Rw..",
        "...........BrB..",
        "...........BB...",
    ],
    trail: 1,
    legs: [
        [".....BB..BB.....", ".....bk..bk.....", "....bkk.bkk....."],
        [".....BB..BB.....", ".....kk..bk.....", "........bkk....."],
        [".....BB..BB.....", ".....bk..bk.....", "....bkk.bkk....."],
        [".....BB..BB.....", "....bk...kk.....", "...bkk.........."],
        [".....BB..BB.....", ".....bk..bk.....", "....bkk.bkk....."],
        [".....BB..BB.....", "...bk.....kk....", "..bkk.....kk...."],
    ],
    aim: (-1, 1),
    shoulders: [(3, 8), (11, 8)],
    rests: [hand(2, 10, false), hand(12, 10, true)],
    bow: [
        bow(hand(14, 8, true), -1, 0, hand(2, 10, false), false),
        bow(hand(2, 8, true), 1, 2, hand(6, 7, true), true),
        bow(hand(2, 8, true), 1, 0, hand(9, 7, true), false),
        bow(hand(2, 9, true), 1, 0, hand(11, 6, false), false),
    ],
    crossbow: [
        xbow(hand(7, 10, true), (-1, 0), true, false, None),
        xbow(hand(8, 7, true), (-1, 1), true, false, Some(hand(6, 9, true))),
        xbow(hand(8, 7, true), (-1, 0), false, true, Some(hand(6, 8, true))),
        xbow(hand(8, 8, true), (-1, 1), false, false, None),
    ],
    glaive: [
        glaive(hand(2, 10, false), Some((1, 11))),
        glaive(hand(2, 6, false), Some((1, 5))),
        glaive(hand(4, 11, true), Some((3, 13))),
        glaive(hand(5, 11, true), None),
    ],
};

/// The eight facings in [`crate::FACINGS`] order.
const SIDES: [&Side; 8] = [&SOUTH, &SOUTH_EAST, &EAST, &NORTH_EAST, &NORTH, &NORTH_WEST, &WEST, &SOUTH_WEST];

/// Cloth that hangs free and moves as he does: a mantle, a veil's tail,
/// a turban's loose end.
struct Cloth {
    /// The cloth alone, from frame row 1 down.
    rows: &'static [&'static str],
    /// Drawn over the body (seen from behind) rather than behind it.
    front: bool,
    /// Hangs from the head, so it bobs with it.
    head: bool,
    /// How far the hem follows the billow: 1 for a free mantle.
    give: f32,
}

/// What he wears seen from one side: the body above the hips (headgear,
/// face, mantle and jerkin, frame rows 1 to 11), the cloth and the quiver
/// (from frame row 1 down, layered as his own).
#[derive(Clone, Copy)]
struct Dress {
    body: [&'static str; 11],
    cloths: &'static [Cloth],
    quiver: &'static [&'static str],
}

/// A whole look: his own, or an outfit (see [`Outfit`]).
struct Wear {
    /// Colours the look's art uses beyond the shared palette.
    key: &'static [(char, Rgba)],
    /// The look from each facing; `None` for his own (drawn in [`SIDES`]).
    dresses: Option<[Dress; 8]>,
    /// The sleeves and hands, right then left.
    sleeves: [Rgba; 2],
    hands: [Rgba; 2],
    /// The fletching of the arrow on the string.
    fletch: Rgba,
    /// Recolours for the legs (drawn in brown breeches and dark boots).
    legs: &'static [(Rgba, Rgba)],
}

impl Wear {
    fn dress(&self, side: usize) -> Dress {
        match &self.dresses {
            Some(dresses) => dresses[side],
            None => Dress {
                body: SIDES[side].body,
                cloths: std::slice::from_ref(&OWN_CLOAKS[side]),
                quiver: SIDES[side].quiver,
            },
        }
    }
}

const fn own_cloak(side: &Side) -> Cloth {
    Cloth { rows: side.cloak, front: side.cloak_front, head: false, give: 1.0 }
}

/// His own mantle's back from each side.
static OWN_CLOAKS: [Cloth; 8] = [
    own_cloak(&SOUTH),
    own_cloak(&SOUTH_EAST),
    own_cloak(&EAST),
    own_cloak(&NORTH_EAST),
    own_cloak(&NORTH),
    own_cloak(&NORTH_WEST),
    own_cloak(&WEST),
    own_cloak(&SOUTH_WEST),
];

/// His own look.
const OWN: Wear =
    Wear { key: &[], dresses: None, sleeves: [BARK, BARK], hands: [SKIN, SKIN], fletch: RED, legs: &[] };

fn wear(outfit: Option<Outfit>) -> &'static Wear {
    match outfit {
        None => &OWN,
        Some(Outfit::Snowveil) => &outfits::SNOWVEIL,
        Some(Outfit::DuneFalconer) => &outfits::DUNE_FALCONER,
        Some(other) => unreachable!("{other:?} is not Tozgun's"),
    }
}

/// How the mantle hangs in one frame: its hem moved `sway` pixels sideways,
/// raised `lift` pixels, and spread `flare` pixels to each side.
#[derive(Clone, Copy, Default)]
struct Billow {
    sway: i32,
    lift: i32,
    flare: i32,
}

const REST: Billow = Billow { sway: 0, lift: 0, flare: 0 };

/// How far a frame sinks: everything above the hips, and the head again
/// on its own (a footfall jolts it down into the shoulders).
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
fn billowed(cloak: &Canvas, billow: Billow, give: f32) -> Canvas {
    let rows: Vec<i32> = (0..cloak.height() as i32)
        .filter(|&y| (0..cloak.width() as i32).any(|x| cloak.get(x, y)[3] > 0))
        .collect();
    let (Some(&top), Some(&bottom)) = (rows.first(), rows.last()) else { return cloak.clone() };
    let span = (bottom - top).max(1) as f32;
    let (left, right) = (0..cloak.width() as i32)
        .filter(|&x| rows.iter().any(|&y| cloak.get(x, y)[3] > 0))
        .fold((i32::MAX, i32::MIN), |(l, r), x| (l.min(x), r.max(x)));
    let centre = (left + right) as f32 / 2.0;
    let mut out = Canvas::new(cloak.width(), cloak.height());
    for &y in &rows {
        let t = (y - top) as f32 / span * give;
        let dx = (billow.sway as f32 * t).round() as i32;
        let dy = -((billow.lift as f32 * t).round() as i32);
        let stretch = 1.0 + 2.0 * billow.flare as f32 * t / (right - left + 1) as f32;
        let xs: Vec<i32> = (0..cloak.width() as i32).filter(|&x| cloak.get(x, y)[3] > 0).collect();
        let (lo, hi) = (xs[0], xs[xs.len() - 1]);
        let to = |x: i32| (centre + (x as f32 - centre) * stretch).round() as i32;
        for x in to(lo)..=to(hi) {
            let from = (centre + (x as f32 - centre) / stretch).round() as i32;
            let color = cloak.get(from.clamp(lo, hi), y);
            if color[3] > 0 {
                out.set(x + dx, y + dy, color);
            }
        }
    }
    out
}

/// The pixels of a straight line from `a` to `b`, both ends included.
fn line(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs());
    (0..=steps)
        .map(|i| {
            if steps == 0 {
                return a;
            }
            let t = i as f32 / steps as f32;
            (a.0 + ((b.0 - a.0) as f32 * t).round() as i32, a.1 + ((b.1 - a.1) as f32 * t).round() as i32)
        })
        .collect()
}

/// An arm: a sleeve from the shoulder to the hand, and the hand.
fn draw_arm(canvas: &mut Canvas, shoulder: (i32, i32), hand: (i32, i32), sleeve: Rgba, skin: Rgba) {
    let path = line(shoulder, hand);
    for &(x, y) in path.iter().skip(1).take(path.len().saturating_sub(2)) {
        canvas.set(x, y, sleeve);
    }
    canvas.set(hand.0, hand.1, skin);
}

/// How far each limb of the longbow has curved back, pixel by pixel from
/// the grip to the tip, slack and bent.
const LIMB: [[i32; 7]; 3] = [[0, 0, 0, 0, 1, 1, 2], [0, 0, 0, 1, 1, 2, 2], [0, 0, 1, 1, 2, 2, 3]];

/// The longbow, its limbs reaching six pixels up and down from the grip,
/// and its string, pulled to `nock` when drawn, the arrow on it fletched
/// in `fletch`.
fn draw_bow(canvas: &mut Canvas, pose: BowPose, aim: (i32, i32), fletch: Rgba) {
    let (gx, gy) = pose.grip.at;
    let limb = LIMB[pose.flex];
    // A drawn bow's tips come in a pixel as it bends.
    let reach = if pose.flex == 2 { 5 } else { 6 };
    let at = |t: i32, up: bool| {
        let (along, back) = (if up { -t } else { t }, pose.bend * limb[t as usize]);
        if pose.level { (gx + along, gy + back) } else { (gx + back, gy + along) }
    };
    let tips = (at(reach, true), at(reach, false));
    // The string first, so the limbs cover its ends.
    let string = if pose.nocked {
        let mut s = line(tips.0, pose.right.at);
        s.extend(line(pose.right.at, tips.1));
        s
    } else if pose.bend != 0 && !pose.level {
        line(tips.0, tips.1)
    } else {
        Vec::new()
    };
    for (x, y) in string {
        canvas.set(x, y, if pose.nocked { STONE_LIGHT } else { STONE });
    }
    for t in 0..=reach {
        for up in [true, false] {
            let (x, y) = at(t, up);
            // Dark wood, lit along the upper (or left) limb.
            let color = if t == reach {
                COAL
            } else if up && (1..4).contains(&t) {
                TAN
            } else {
                BARK_DARK
            };
            canvas.set(x, y, color);
        }
    }
    if pose.nocked {
        // The arrow from the string past the grip: red fletching at the
        // nock, a pale shaft and a steel head.
        let head = (gx + aim.0 * 2, gy + aim.1 * 2);
        let shaft = line(pose.right.at, head);
        for (i, &(x, y)) in shaft.iter().enumerate() {
            let color = if i == 0 {
                fletch
            } else if i + 1 == shaft.len() {
                WHITE
            } else {
                SAND
            };
            canvas.set(x, y, color);
        }
    }
}

/// Where the crossbow's prod sits: three pixels out along its stock (four
/// when it lies across the screen, where it shows longer).
fn nose(pose: CrossbowPose) -> (i32, i32) {
    let (dx, dy) = pose.dir;
    let length = if dx == 0 { 3 } else { 4 };
    (pose.hand.at.0 + dx * length, pose.hand.at.1 + dy * length)
}

/// The crossbow: a dark stock from behind the hand, a steel prod across
/// its nose and, when loaded, a bolt's head.
fn draw_crossbow(canvas: &mut Canvas, pose: CrossbowPose) {
    let (hx, hy) = pose.hand.at;
    let (dx, dy) = pose.dir;
    let tip = nose(pose);
    for (i, (x, y)) in line((hx - dx, hy - dy), tip).into_iter().enumerate() {
        canvas.set(x, y, if i == 0 { COAL } else { BARK_DARK });
    }
    let across = (-dy, dx);
    for k in -2..=2 {
        let color = match k {
            -2 | 2 => STONE,
            -1 => STEEL,
            0 => STONE_LIGHT,
            _ => STONE_LIGHT,
        };
        canvas.set(tip.0 + across.0 * k, tip.1 + across.1 * k, color);
    }
    if pose.loaded {
        canvas.set(tip.0 + dx, tip.1 + dy, WHITE);
    }
}

/// The glaive: a steel disc lit at its top left round a dark hub.
fn draw_disc(canvas: &mut Canvas, at: (i32, i32)) {
    let (x, y) = at;
    for (ox, oy, color) in [
        (-1, -1, WHITE),
        (0, -1, STEEL),
        (1, -1, STONE_LIGHT),
        (-1, 0, STEEL),
        (0, 0, COAL),
        (1, 0, STONE),
        (-1, 1, STONE_LIGHT),
        (0, 1, STONE),
        (1, 1, STONE),
    ] {
        canvas.set(x + ox, y + oy, color);
    }
}

/// The two layers of what his arms hold, behind the body and in front of
/// it, for `arm` at moment `phase` (0 held, then the three of the strike).
fn gear(side: &Side, arm: Arm, phase: usize, wear: &Wear) -> (Canvas, Canvas) {
    let mut layers = [Canvas::new(16, 16), Canvas::new(16, 16)];
    let layer = |h: Hand| usize::from(h.front);
    let [right_shoulder, left_shoulder] = side.shoulders;
    let right_arm = |canvas: &mut Canvas, hand: (i32, i32)| {
        draw_arm(canvas, right_shoulder, hand, wear.sleeves[0], wear.hands[0]);
    };
    let left_arm = |canvas: &mut Canvas, hand: (i32, i32)| {
        draw_arm(canvas, left_shoulder, hand, wear.sleeves[1], wear.hands[1]);
    };
    match arm {
        Arm::Longbow => {
            let pose = side.bow[phase];
            draw_bow(&mut layers[layer(pose.grip)], pose, side.aim, wear.fletch);
            left_arm(&mut layers[layer(pose.grip)], pose.grip.at);
            right_arm(&mut layers[layer(pose.right)], pose.right.at);
        }
        Arm::Crossbow => {
            let pose = side.crossbow[phase];
            let left = pose.brace.unwrap_or(side.rests[1]);
            left_arm(&mut layers[layer(left)], left.at);
            draw_crossbow(&mut layers[layer(pose.hand)], pose);
            right_arm(&mut layers[layer(pose.hand)], pose.hand.at);
        }
        Arm::Glaive => {
            let pose = side.glaive[phase];
            let left = side.rests[1];
            left_arm(&mut layers[layer(left)], left.at);
            if let Some(disc) = pose.disc {
                draw_disc(&mut layers[layer(pose.hand)], disc);
            }
            right_arm(&mut layers[layer(pose.hand)], pose.hand.at);
        }
    }
    let [back, front] = layers;
    (back, front)
}

/// What a strike leaves in the air for a moment: a pale streak where the
/// arrow flew, a flash at the crossbow's nose, or the arc the glaive swept.
fn trail_of(side: &Side, arm: Arm, phase: usize) -> Vec<((i32, i32), Rgba)> {
    let fade = |color: Rgba, alpha: f32| [color[0], color[1], color[2], alpha as u8];
    match (arm, phase) {
        (Arm::Longbow, 2) => {
            let (gx, gy) = side.bow[2].grip.at;
            let (ax, ay) = side.aim;
            (2..6).map(|k| ((gx + ax * k, gy + ay * k), fade(CREAM, 250.0 - 40.0 * (k - 2) as f32))).collect()
        }
        (Arm::Crossbow, _) if side.crossbow[phase].flash => {
            let pose = side.crossbow[phase];
            let (dx, dy) = pose.dir;
            let (nx, ny) = nose(pose);
            let (nx, ny) = (nx + dx, ny + dy);
            vec![
                ((nx, ny), WHITE),
                ((nx + dx, ny + dy), fade(CREAM, 230.0)),
                ((nx - dy, ny + dx), fade(GOLD, 200.0)),
                ((nx + dy, ny - dx), fade(GOLD, 200.0)),
            ]
        }
        (Arm::Glaive, 2) => {
            let (Some(from), Some(to)) = (side.glaive[1].disc, side.glaive[2].disc) else {
                return Vec::new();
            };
            // The swing turns about the middle of the arm as it lets go.
            let (shoulder, hand) = (side.shoulders[0], side.glaive[2].hand.at);
            let centre = ((shoulder.0 + hand.0) / 2, (shoulder.1 + hand.1) / 2);
            let angle = |(x, y): (i32, i32)| ((y - centre.1) as f32).atan2((x - centre.0) as f32);
            let radius = |(x, y): (i32, i32)| (((x - centre.0).pow(2) + (y - centre.1).pow(2)) as f32).sqrt();
            let (start, end) = (angle(from), angle(to));
            let mut turn = end - start;
            if turn > std::f32::consts::PI {
                turn -= std::f32::consts::TAU;
            } else if turn < -std::f32::consts::PI {
                turn += std::f32::consts::TAU;
            }
            // Only the last stretch of the swing shows, just behind the
            // disc, brightest where it left the hand.
            let turn = turn.clamp(-1.7, 1.7);
            let r = radius(to);
            (0..14)
                .map(|i| {
                    let t = i as f32 / 14.0;
                    let a = end - turn * (1.0 - t);
                    let x = (centre.0 as f32 + r * a.cos()).round() as i32;
                    let y = (centre.1 as f32 + r * a.sin()).round() as i32;
                    ((x, y), fade(CREAM, 70.0 + 170.0 * t))
                })
                .filter(|&(at, _)| at != to)
                .collect()
        }
        _ => Vec::new(),
    }
}

/// One frame of `side` in `wear`: the legs, and over them everything above
/// the hips lowered by `bob`, the cloth bent by `billow`, and the arms at
/// `phase`.
#[allow(clippy::too_many_arguments)]
fn frame(
    side: usize,
    wear: &Wear,
    arm: Arm,
    legs: &[&str; 3],
    bob: Bob,
    billow: Billow,
    phase: usize,
) -> Canvas {
    let dress = wear.dress(side);
    let side = SIDES[side];
    let dip = bob.body;
    let cloths: Vec<(&Cloth, Canvas)> = dress
        .cloths
        .iter()
        .map(|cloth| {
            let mut canvas = Canvas::new(16, 16);
            canvas.blit(&art_keyed(cloth.rows, wear.key), 0, 1);
            (cloth, billowed(&canvas, billow, cloth.give))
        })
        .collect();
    let mut quiver = Canvas::new(16, 16);
    quiver.blit(&art_keyed(dress.quiver, wear.key), 0, 1);
    let (back, front) = gear(side, arm, phase, wear);
    // The head (frame rows 1 to 7) bobs on its own over the shoulders.
    let mut body = Canvas::new(16, 16);
    body.blit(&super::hero::chest(&art_keyed(&dress.body[7..], wear.key), bob.chest), 0, 0);
    body.blit(&art_keyed(&dress.body[..7], wear.key), 0, 1 + bob.head);

    let mut out = Canvas::new(16, 16);
    let cloth_layer = |out: &mut Canvas, front: bool| {
        for (cloth, canvas) in cloths.iter().filter(|(cloth, _)| cloth.front == front) {
            out.blit(canvas, 0, dip + if cloth.head { bob.head } else { 0 });
        }
    };
    out.blit(&back, 0, dip);
    cloth_layer(&mut out, false);
    if !side.cloak_front {
        out.blit(&quiver, 0, dip);
    }
    out.blit(&art(legs).swapped(wear.legs), 0, 12);
    out.blit(&body, 0, dip);
    cloth_layer(&mut out, true);
    if side.cloak_front {
        out.blit(&quiver, 0, dip);
    }
    out.blit(&front, 0, dip);
    for x in 0..16 {
        out.set(x, 15, CLEAR);
    }
    let out = out.swapped(&[
        (GREEN, super::hero::HOOD),
        (GREEN_DEEP, super::hero::HOOD_DEEP),
        (LIME, super::hero::HOOD_LIGHT),
    ]);
    let mut out = out.outlined(OUTLINE);
    for ((x, y), color) in trail_of(side, arm, phase) {
        let (x, y) = (x, y + dip);
        if (0..16).contains(&x) && (0..15).contains(&y) {
            let under = out.get(x, y);
            if under[3] == 0 || under == OUTLINE || color[3] == 255 {
                out.set(x, y, color);
            }
        }
    }
    out
}

/// How the mantle hangs while he walks: settled at each footfall, swinging
/// away from the leading foot, and lifted and trailing as his legs pass.
fn walk_billows(side: &Side) -> [Billow; 4] {
    let trail = if side.trail == 0 {
        Billow { sway: 0, lift: 1, flare: 1 }
    } else {
        Billow { sway: 2 * side.trail, lift: 1, flare: 0 }
    };
    let (a, b) = if side.trail == 0 { (1, -1) } else { (side.trail, 0) };
    [Billow { sway: a, ..REST }, trail, Billow { sway: b, ..REST }, trail]
}

/// Idle, four frames a facing: at rest, the shoulders rising with a breath,
/// the mantle stirring after them, and settling again. The head and
/// the hands keep still, so the eyes never leave their place.
pub fn idle(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let stir = Billow { sway: if side.trail == 0 { 1 } else { side.trail }, ..REST };
            // Breathing in lifts the shoulders; the cloth follows a frame later.
            [(UP, REST), (INHALE, REST), (INHALE, stir), (UP, stir)]
                .map(|(bob, billow)| frame(i, wear, arm, &side.legs[0], bob, billow, 0))
        })
        .collect()
}

/// Walk, four frames a facing: contact, pass, contact with the other
/// foot, pass, the head jolting down a pixel at each footfall and the
/// mantle trailing as the legs pass.
pub fn walk(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let billows = walk_billows(side);
            (0..4).map(move |step| {
                frame(
                    i,
                    wear,
                    arm,
                    &side.legs[1 + step],
                    if step % 2 == 0 { JOLT } else { UP },
                    billows[step],
                    0,
                )
            })
        })
        .collect()
}

/// Strike, three frames a facing, played once through over a braced
/// stance: the longbow at full draw, loosed with a streak where the arrow
/// flew, then the hand back to the quiver; the crossbow levelled, kicking
/// up with a flash, then lowered; the glaive drawn back across the body,
/// flung in a sweeping arc, then the arm following through.
pub fn strike(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let flung = if side.trail == 0 {
                Billow { sway: 0, lift: 1, flare: 1 }
            } else {
                Billow { sway: 2 * side.trail, lift: 1, flare: 0 }
            };
            [
                frame(i, wear, arm, &side.legs[5], UP, REST, 1),
                frame(i, wear, arm, &side.legs[5], DOWN, flung, 2),
                frame(i, wear, arm, &side.legs[5], UP, Billow { sway: side.trail, ..REST }, 3),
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
            let pose = |legs: usize, bob, billow| frame(i, wear, arm, &side.legs[legs], bob, billow, 0);
            super::deeds::Poses {
                ready: pose(0, DOWN, blown(1)),
                stride: pose(5, DOWN, blown(3)),
                reel: pose(5, UP, blown(-2)),
                limp: pose(0, UP, REST),
                down: pose(0, UP, REST),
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
            for row in side.body.iter().chain(side.cloak).chain(side.quiver).chain(side.legs.iter().flatten())
            {
                assert_eq!(row.chars().count(), 16, "{row:?}");
            }
        }
        for wear in outfits::ALL {
            for dress in wear.dresses.expect("an outfit is drawn from every side") {
                for row in dress
                    .body
                    .iter()
                    .chain(dress.cloths.iter().flat_map(|cloth| cloth.rows))
                    .chain(dress.quiver)
                {
                    assert_eq!(row.chars().count(), 16, "{row:?}");
                }
            }
        }
    }

    /// The glaive at rest shows from every side:
    /// turned to the left it is ahead of him, not behind his
    /// back (#476).
    #[test]
    fn the_held_glaive_is_seen_from_every_side() {
        for (i, idle) in idle(Arm::Glaive, None).chunks(4).enumerate() {
            let (hx, hy) = SIDES[i].glaive[0].disc.unwrap();
            let steel = (-1..=1)
                .flat_map(|y| (-1..=1).map(move |x| (hx + x, hy + y)))
                .filter(|&(x, y)| [WHITE, STEEL, STONE_LIGHT, STONE].contains(&idle[0].get(x, y)));
            assert!(steel.count() >= 4, "facing {i}");
        }
        assert!(WEST.glaive[0].disc.unwrap().0 < 6 && EAST.glaive[0].disc.unwrap().0 > 6);
    }

    /// The longbow he holds has its string towards his body and its belly
    /// away from it, from every side (#466).
    #[test]
    fn the_held_bow_has_its_string_towards_him() {
        for (i, side) in SIDES.iter().enumerate() {
            let held = side.bow[0];
            let inward = if held.grip.at.0 < 8 { 1 } else { -1 };
            assert_eq!((held.level, held.bend), (false, inward), "facing {i}");
        }
    }

    /// An outfit's art uses only its own colours and the shared palette's:
    /// no character in it is left unkeyed (and so drawn see-through), and
    /// none is drawn in the ground's greens.
    #[test]
    fn outfit_art_is_fully_keyed() {
        let greens = [GREEN, GREEN_DEEP, LIME, crate::palette::GRASS, crate::palette::GRASS_SHADE];
        for wear in outfits::ALL {
            for dress in wear.dresses.unwrap() {
                for row in dress
                    .body
                    .iter()
                    .chain(dress.cloths.iter().flat_map(|cloth| cloth.rows))
                    .chain(dress.quiver)
                {
                    let canvas = art_keyed(&[row], wear.key);
                    let drawn = (0..16).filter(|&x| canvas.get(x, 0)[3] > 0).count();
                    let marked = row.chars().filter(|&c| c != '.').count();
                    assert_eq!(drawn, marked, "{row:?}");
                    for x in 0..16 {
                        assert!(
                            !greens.contains(&canvas.get(x, 0)),
                            "{row:?} is drawn in the ground's green"
                        );
                    }
                }
            }
        }
    }

    /// An outfit's cloth moves as he walks and as he strikes, like his own
    /// mantle.
    #[test]
    fn outfit_cloth_sways_on_the_walk() {
        for outfit in [Outfit::Snowveil, Outfit::DuneFalconer] {
            let wear = wear(Some(outfit));
            for (i, side) in SIDES.iter().enumerate() {
                let billows = walk_billows(side);
                let still = frame(i, wear, Arm::Longbow, &side.legs[1], UP, REST, 0);
                let swayed = frame(i, wear, Arm::Longbow, &side.legs[1], UP, billows[1], 0);
                assert_ne!(still.into_rgba(), swayed.into_rgba(), "{outfit:?} facing {i} doesn't sway");
            }
        }
    }

    /// With no outfit he is drawn exactly as his own look, and an outfit
    /// keeps his frame count.
    #[test]
    fn outfits_keep_his_moves() {
        for arm in [Arm::Longbow, Arm::Crossbow, Arm::Glaive] {
            for outfit in [Outfit::Snowveil, Outfit::DuneFalconer] {
                assert_eq!(idle(arm, Some(outfit)).len(), idle(arm, None).len());
                assert_eq!(walk(arm, Some(outfit)).len(), walk(arm, None).len());
                assert_eq!(strike(arm, Some(outfit)).len(), strike(arm, None).len());
            }
        }
    }
}
