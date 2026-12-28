//! Taskurt, the Bastion, drawn from all eight sides of the isometric view
//! (see [`crate::FACINGS`]): a flat-topped steel great helm with an eye
//! slit, a gold ridge down its face and a gold fin on top, broad steel
//! pauldrons, a gold tabard over his armour and a stone-grey cloak, with a
//! round steel-rimmed shield on his left arm and a mace in his right hand,
//! or a warhammer or a halberd in both hands, the shield then slung on his
//! back.
//!
//! Each facing is drawn by hand in layers, as Tamrin's are (see
//! [`super::tamrin`]): the body, the cloak, the legs in each step, the
//! shield and the weapon arm, placed by a grip. The shield shows its face
//! from the front, its wooden back from behind, and is hidden behind him
//! where his left arm is on the far side; the weapon goes behind him where
//! his right arm is (west, north-west and south-west), but for a weapon in
//! both hands held out ahead of him (west). Only the cloak and
//! the shield's face are drawn in the stone greys a dye recolours: his
//! armour is shaded in a cooler iron.

use crate::Outfit;
use crate::canvas::{CLEAR, Canvas, Rgba, rgb};
use crate::palette::{
    BARK, BARK_DARK, CREAM, GOLD, OUTLINE, PLUM, STEEL, STONE_LIGHT, TAN, VIOLET, WHITE, art, art_keyed,
};

mod outfits;

/// The shade of his armour, drawn as `P` (and turned from violet): a cool
/// slate, apart from the stone grey of his cloak, so a dye leaves it be.
const IRON: Rgba = rgb(0x6c7a94);
/// The armour's deepest shade, drawn as `p`.
const IRON_DARK: Rgba = rgb(0x434c63);

/// What Taskurt holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    Mace,
    Hammer,
    Halberd,
}

/// The weapon in the hand at one moment: the hand's pixel, the direction
/// the weapon points (one of eight, a step of -1, 0 or 1 on each axis),
/// and whether it is drawn in front of the body.
#[derive(Clone, Copy)]
struct Grip {
    hand: (i32, i32),
    dir: (i32, i32),
    front: bool,
}

const fn grip(x: i32, y: i32, dx: i32, dy: i32, front: bool) -> Grip {
    Grip { hand: (x, y), dir: (dx, dy), front }
}

/// Where the shield is drawn among the layers of a frame.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Layer {
    /// Behind him, under the cloak.
    Back,
    /// Over the body, under a cloak worn over it.
    Mid,
    /// Over everything but a weapon in front.
    Front,
}

/// Which way the shield is turned to the camera: its face, its edge or
/// its back, square on or turned to a side.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Face,
    FaceLeft,
    FaceRight,
    EdgeRight,
    EdgeLeft,
    Back,
    BackLeft,
    BackRight,
}

/// The shield in one facing: how it is turned, its top-left corner in the
/// frame, and its layer.
#[derive(Clone, Copy)]
struct Shield {
    view: View,
    at: (i32, i32),
    layer: Layer,
}

const fn shield(view: View, x: i32, y: i32, layer: Layer) -> Shield {
    Shield { view, at: (x, y), layer }
}

/// A shield's art seen each way, in [`View`] order.
type Shields = [&'static [&'static str]; 8];

/// His own round steel-rimmed shield.
const OWN_SHIELDS: Shields =
    [FACE, FACE_LEFT, FACE_RIGHT, EDGE_RIGHT, EDGE_LEFT, BACK, BACK_LEFT, BACK_RIGHT];

// The shield, seen from each side: its face (stone grey, a dye's colours,
// with a gold boss) inside a steel rim, or its wooden back, his gauntlet
// through the straps.
const FACE: &[&str] = &[".w44P.", "42211p", "42Yy1p", "41yt1p", "31111p", ".3Ppp."];
const FACE_LEFT: &[&str] = &[".w4.", "421p", "4Yyp", "3ytp", "311p", ".3p."];
const FACE_RIGHT: &[&str] = &[".w4.", "421p", "42Yp", "41tp", "311p", ".3p."];
const EDGE_RIGHT: &[&str] = &["4.", "3p", "3y", "3t", "3p", "p."];
const EDGE_LEFT: &[&str] = &[".4", "p3", "y3", "t3", "p3", ".p"];
const BACK: &[&str] = &[".w43P.", "4BBBbp", "4k44kp", "3BBBbp", "3Bbbbp", ".3Ppp."];
const BACK_LEFT: &[&str] = &[".w4.", "4BBp", "4k4p", "3BBp", "3bbp", ".3p."];
const BACK_RIGHT: &[&str] = &[".w4.", "4BBp", "4k4p", "3BBp", "3bbp", ".3p."];

/// One of the eight facings, drawn by hand.
struct Side {
    /// Helm, pauldrons, tabard, belt and the left arm: frame rows 1 to 11.
    body: [&'static str; 11],
    /// The cloak alone, from frame row 8 down.
    cloak: &'static [&'static str],
    /// The cloak hangs over the body (seen from behind) rather than behind it.
    cloak_front: bool,
    /// Which way the cloak trails on the screen as he walks: -1 left, 1
    /// right, 0 straight back into or out of the screen.
    trail: i32,
    /// The legs, frame rows 12 to 14: standing, then the walk (contact,
    /// pass, contact with the other foot, pass), then the braced stance of
    /// a blow.
    legs: [[&'static str; 3]; 6],
    /// The right shoulder: where the weapon arm starts.
    shoulder: (i32, i32),
    /// The shield on his left arm, beside the mace.
    shield: Shield,
    /// How far the shield is raised in the mace's wind-up, blow and
    /// follow-through.
    guard: [(i32, i32); 3],
    /// The shield slung on his back, beside a two-handed weapon.
    slung: Shield,
    /// Per weapon (mace, warhammer, halberd): held, wind-up, blow,
    /// follow-through.
    grips: [[Grip; 4]; 3],
}

// The legs: dark mail at the thigh, steel greaves and sabatons.
const FRONT_STAND: [&str; 3] = [".....pp..pp.....", ".....43..3P.....", "....443..43P...."];
const FRONT_STEP_A: [&str; 3] = [".....pp..pp.....", ".....43..Pp.....", "....443........."];
const FRONT_STEP_B: [&str; 3] = [".....pp..pp.....", ".....Pp..43.....", ".........43P...."];
const FRONT_BRACE: [&str; 3] = [".....pp..pp.....", "....43....3P....", "...443....43P..."];

const BACK_STAND: [&str; 3] = [".....pp..pp.....", ".....3P..3P.....", ".....Pp..Pp....."];
const BACK_STEP_A: [&str; 3] = [".....pp..pp.....", ".....Pp..3P.....", ".........Pp....."];
const BACK_STEP_B: [&str; 3] = [".....pp..pp.....", ".....3P..Pp.....", ".....Pp........."];
const BACK_BRACE: [&str; 3] = [".....pp..pp.....", "....3P....3P....", "....Pp....Pp...."];

/// Facing the camera: the eye slit split by the gold ridge, the tabard
/// down his front, the shield held up on his left (the right of the
/// screen), the mace raised in his right.
const SOUTH: Side = Side {
    body: [
        ".......y........",
        "....w44y44P.....",
        "....444y43P.....",
        "....3kkykkP.....",
        "....443y43P.....",
        "....P4333PP.....",
        "..w44pPPPp43P...",
        "..3P4Yyyyt3P3...",
        "....4Yyyyt3.P...",
        "....bbbybbb.4...",
        "....P3Yyt3P.....",
    ],
    cloak: &[
        "...222222221....",
        "...222222221....",
        "..22222222211...",
        "..22222222211...",
        "..22222222211...",
    ],
    cloak_front: false,
    trail: 0,
    legs: [FRONT_STAND, FRONT_STEP_A, FRONT_STAND, FRONT_STEP_B, FRONT_STAND, FRONT_BRACE],
    shoulder: (2, 8),
    shield: shield(View::Face, 9, 8, Layer::Front),
    guard: [(0, -2), (0, -2), (0, -1)],
    slung: shield(View::Face, 8, 4, Layer::Back),
    grips: [
        [grip(2, 9, 0, -1, true), grip(2, 7, 0, -1, true), grip(3, 9, 0, 1, true), grip(3, 10, 0, 1, true)],
        [grip(1, 8, 0, -1, true), grip(2, 7, 0, -1, true), grip(5, 8, 1, 1, true), grip(5, 9, 1, 1, true)],
        [grip(3, 9, 0, -1, true), grip(3, 7, 0, -1, true), grip(4, 8, 1, 1, true), grip(4, 10, 1, 0, true)],
    ],
};

/// Three-quarters toward the camera and to the right: the slit and ridge
/// turned right, the near (mace) pauldron broad, the shield held out on
/// the far arm, to the right.
const SOUTH_EAST: Side = Side {
    body: [
        ".......yy.......",
        "....w434y4P.....",
        "....4434y3P.....",
        "....43Pkykk.....",
        "....4433y3P.....",
        "....P3P33Pp.....",
        "..w443pPPPp3P...",
        "..3P43Yyyyt3....",
        ".....3Yyyyt3P...",
        ".....bbbbybb4...",
        ".....P3Yyt3P....",
    ],
    cloak: &[
        "...22222221.....",
        "..2222222211....",
        "..2222222211....",
        "..2222222211....",
        "..222222221.....",
    ],
    cloak_front: false,
    trail: -1,
    legs: [
        [".....pp..pp.....", ".....43..3P.....", ".....443.43P...."],
        [".....pp..pp.....", ".....43..Pp.....", "......443......."],
        [".....pp..pp.....", ".....43..3P.....", ".....443.43P...."],
        [".....pp..pp.....", ".....Pp...43....", "..........43P..."],
        [".....pp..pp.....", ".....43..3P.....", ".....443.43P...."],
        [".....pp..pp.....", "....43.....3P...", "....443....43P.."],
    ],
    shoulder: (3, 8),
    shield: shield(View::FaceRight, 10, 8, Layer::Front),
    guard: [(0, -2), (1, -2), (0, -1)],
    slung: shield(View::FaceLeft, 2, 4, Layer::Back),
    grips: [
        [grip(2, 9, 0, -1, true), grip(2, 7, 0, -1, true), grip(6, 10, 1, 1, true), grip(6, 11, 1, 0, true)],
        [grip(1, 8, 0, -1, true), grip(3, 7, 0, -1, true), grip(6, 8, 1, 1, true), grip(6, 9, 1, 1, true)],
        [grip(3, 9, 0, -1, true), grip(3, 7, 0, -1, true), grip(5, 8, 1, 1, true), grip(5, 10, 1, 0, true)],
    ],
};

/// Side on, facing right: the fin along the top of the helm, the ridge
/// and slit at its front, the cloak hanging behind, the shield on the far
/// arm seen edge on beyond him.
const EAST: Side = Side {
    body: [
        ".....yyY........",
        "....w4443y......",
        "....44433y......",
        "....4433ky......",
        "....4333Py......",
        "....P33PPt......",
        "...w443Yyt......",
        "...3P43Yyt......",
        "....P43Yyt......",
        "....bbbbyb......",
        "....P43Yyt......",
    ],
    cloak: &[
        "....221.........",
        "...2221.........",
        "...2221.........",
        "...2221.........",
        "...221..........",
        "....21..........",
    ],
    cloak_front: false,
    trail: -1,
    legs: [
        [".....ppPP.......", ".....PP43.......", ".....PP443......"],
        [".....ppPP.......", "....pP..P3......", "...Pp....443...."],
        ["......pPP.......", "......P43.......", "......P443......"],
        [".....PPpp.......", "....43..pP......", "...443....Pp...."],
        ["......pPP.......", "......P43.......", "......P443......"],
        [".....ppPP.......", "....pP...P3.....", "..Pp......443..."],
    ],
    shoulder: (6, 8),
    shield: shield(View::EdgeRight, 10, 7, Layer::Back),
    guard: [(0, -1), (1, -2), (1, -1)],
    slung: shield(View::EdgeLeft, 2, 6, Layer::Mid),
    grips: [
        [grip(8, 10, 1, -1, true), grip(6, 7, -1, -1, true), grip(8, 9, 1, 0, true), grip(8, 10, 1, 1, true)],
        [grip(9, 11, 1, -1, true), grip(6, 7, -1, -1, true), grip(8, 8, 1, 1, true), grip(8, 9, 1, 1, true)],
        [grip(9, 12, 1, -1, true), grip(7, 8, -1, -1, true), grip(8, 8, 1, 1, true), grip(8, 10, 1, 0, true)],
    ],
};

/// Three-quarters away and to the right: the back of the helm with the
/// end of the slit at its edge, the cloak over his back, the weapon hand
/// near and the shield's back just showing beyond him.
const NORTH_EAST: Side = Side {
    body: [
        "......yy........",
        "....w4y44P3.....",
        "....44y43P3.....",
        "....4433Pkk.....",
        "....P433P3P.....",
        "....P333PPp.....",
        "...w4p333p43P...",
        "...3P33333P.....",
        "...P33333PP.....",
        "...bbbbbbbb.....",
        "....P333PP......",
    ],
    cloak: &[
        "....2222221.....",
        "...222222211....",
        "...212221211....",
        "...212221211....",
        "...yyyyyyyt.....",
    ],
    cloak_front: true,
    trail: -1,
    legs: [
        BACK_STAND,
        [".....pp..pp.....", ".....Pp..3P.....", "..........3P...."],
        BACK_STAND,
        [".....pp..pp.....", ".....3P..Pp.....", ".....Pp........."],
        BACK_STAND,
        [".....pp..pp.....", "....Pp....3P....", "....Pp.....3P..."],
    ],
    shoulder: (12, 8),
    shield: shield(View::BackLeft, 1, 7, Layer::Back),
    guard: [(0, -1), (0, -2), (0, -1)],
    slung: shield(View::FaceRight, 5, 7, Layer::Front),
    grips: [
        [
            grip(12, 9, 0, -1, true),
            grip(12, 7, 0, -1, true),
            grip(10, 9, 1, -1, true),
            grip(10, 11, 1, 0, true),
        ],
        [
            grip(8, 11, 1, -1, true),
            grip(12, 8, 0, -1, true),
            grip(9, 9, 1, -1, true),
            grip(9, 11, 1, 0, true),
        ],
        [
            grip(8, 12, 1, -1, true),
            grip(12, 8, 0, -1, true),
            grip(8, 10, 1, -1, true),
            grip(8, 11, 1, 0, true),
        ],
    ],
};

/// Away from the camera: the fin running down the back of the helm, the
/// cloak over his back with its gold hem, the shield's back on his left arm
/// (the left of the screen), the weapon in his right.
const NORTH: Side = Side {
    body: [
        ".......y........",
        "....w44y44P.....",
        "....444y43P.....",
        "....444433P.....",
        "....P44333P.....",
        "....P333PPp.....",
        "..w44p333p43P...",
        "..34P33333P.....",
        "..P4P33333P.....",
        "..4bbbbbbbb.....",
        "....P3333P......",
    ],
    cloak: &[
        "....22222221....",
        "....22222211....",
        "...2212221211...",
        "...2212221211...",
        "...yyyyyyyyyt...",
    ],
    cloak_front: true,
    trail: 0,
    legs: [BACK_STAND, BACK_STEP_A, BACK_STAND, BACK_STEP_B, BACK_STAND, BACK_BRACE],
    shoulder: (12, 8),
    shield: shield(View::Back, 1, 7, Layer::Front),
    guard: [(0, -1), (0, -2), (0, -1)],
    slung: shield(View::Face, 5, 7, Layer::Front),
    grips: [
        [
            grip(12, 9, 0, -1, true),
            grip(11, 9, 1, -1, true),
            grip(10, 7, 0, -1, true),
            grip(8, 10, -1, 0, false),
        ],
        [
            grip(8, 11, 1, -1, true),
            grip(10, 10, 1, -1, true),
            grip(10, 8, 0, -1, true),
            grip(8, 10, -1, 0, false),
        ],
        [
            grip(8, 12, 1, -1, true),
            grip(9, 11, 1, -1, true),
            grip(10, 8, 0, -1, true),
            grip(8, 10, -1, 0, false),
        ],
    ],
};

/// Three-quarters away and to the left: the end of the slit on the left
/// edge of the helm, the shield's back held out near, the weapon hand on
/// the far side, half hidden.
const NORTH_WEST: Side = Side {
    body: [
        ".......yy.......",
        "....w3w4y4P.....",
        "....43P4y3P.....",
        "....kkP433P.....",
        "....43P333P.....",
        "....P3P3PPp.....",
        "..w44p3333p4P...",
        "..34P333333P....",
        "..P4P333333P....",
        "..4.bbbbbbbb....",
        ".....P3333P.....",
    ],
    cloak: &[
        ".....22222221...",
        ".....222222211..",
        ".....212221211..",
        ".....212221211..",
        ".....yyyyyyyyt..",
    ],
    cloak_front: true,
    trail: 1,
    legs: [
        BACK_STAND,
        [".....pp..pp.....", ".....Pp..3P.....", ".........Pp....."],
        BACK_STAND,
        [".....pp..pp.....", ".....3P..Pp.....", "....3P.........."],
        BACK_STAND,
        [".....pp..pp.....", "....3P....Pp....", "...3P.....Pp...."],
    ],
    shoulder: (11, 8),
    shield: shield(View::BackRight, 1, 8, Layer::Front),
    guard: [(0, -1), (-1, -2), (0, -1)],
    slung: shield(View::FaceLeft, 7, 7, Layer::Front),
    grips: [
        [
            grip(12, 9, 0, -1, false),
            grip(10, 8, 1, -1, false),
            grip(7, 6, -1, -1, false),
            grip(5, 11, -1, 0, true),
        ],
        [
            grip(12, 10, 0, -1, false),
            grip(10, 8, 1, -1, false),
            grip(8, 7, -1, -1, false),
            grip(6, 11, -1, 0, true),
        ],
        [
            grip(12, 10, 0, -1, false),
            grip(9, 9, 1, -1, false),
            grip(9, 8, -1, -1, false),
            grip(8, 11, -1, 0, true),
        ],
    ],
};

/// Side on, facing left: the ridge and slit at the front of the helm on
/// the left, the shield held out near, its face turned to the left, the
/// weapon arm on the far side: the mace behind him, raised over the shield's
/// rim, a weapon in both hands carried ahead of him.
const WEST: Side = Side {
    body: [
        "........Yyy.....",
        "......yw4443....",
        "......y44443....",
        "......yk4433....",
        "......y4333P....",
        "......t433PP....",
        "......Yyt4w43...",
        "......Yyt43P3...",
        "......Yyt34P....",
        "......bybbbb....",
        "......Yyt34P....",
    ],
    cloak: &[
        ".........122....",
        ".........1222...",
        ".........1222...",
        ".........1222...",
        "..........122...",
        "..........12....",
    ],
    cloak_front: false,
    trail: 1,
    legs: [
        [".......PPpp.....", ".......34PP.....", "......344PP....."],
        [".......PPpp.....", "......3P..Pp....", "....344....pP..."],
        [".......PPp......", ".......34P......", "......344P......"],
        [".......ppPP.....", "......Pp..34....", "....pP....344..."],
        [".......PPp......", ".......34P......", "......344P......"],
        [".......PPpp.....", ".....3P...Pp....", "...344......pP.."],
    ],
    shoulder: (9, 8),
    shield: shield(View::FaceLeft, 3, 8, Layer::Front),
    guard: [(0, -1), (-1, -2), (-1, -1)],
    slung: shield(View::EdgeRight, 12, 6, Layer::Mid),
    grips: [
        [
            grip(7, 10, -1, -1, false),
            grip(9, 8, 1, -1, false),
            grip(7, 8, -1, 0, true),
            grip(7, 10, -1, 1, true),
        ],
        [
            grip(6, 11, -1, -1, true),
            grip(10, 8, 1, -1, false),
            grip(7, 8, -1, 1, true),
            grip(7, 9, -1, 1, true),
        ],
        [
            grip(6, 12, -1, -1, true),
            grip(9, 10, 1, -1, false),
            grip(8, 8, -1, 1, true),
            grip(8, 10, -1, 0, true),
        ],
    ],
};

/// Three-quarters toward the camera and to the left: the slit and ridge
/// turned left, the shield held up near, on the right of the screen, the
/// weapon hand on the far side, behind him.
const SOUTH_WEST: Side = Side {
    body: [
        ".....yy.........",
        "....w4y4P3P.....",
        "....44y4P3P.....",
        "....kkykP3P.....",
        "....43y3P3P.....",
        "....P333PPp.....",
        "..w4pPPPp343P...",
        "..P4Yyyyt3P4P...",
        "...4Yyyyt3P.3...",
        "...bybbbbbb.4...",
        "...P3Yyt3P......",
    ],
    cloak: &[
        ".....22222222...",
        ".....222222221..",
        ".....222222221..",
        ".....222222221..",
        "......22222221..",
    ],
    cloak_front: false,
    trail: 1,
    legs: [
        [".....pp..pp.....", ".....43..3P.....", "....443.43P....."],
        [".....pp..pp.....", ".....Pp..3P.....", "........43P....."],
        [".....pp..pp.....", ".....43..3P.....", "....443.43P....."],
        [".....pp..pp.....", "....43...Pp.....", "...443.........."],
        [".....pp..pp.....", ".....43..3P.....", "....443.43P....."],
        [".....pp..pp.....", "...43.....3P....", "..443.....43P..."],
    ],
    shoulder: (3, 8),
    shield: shield(View::Face, 8, 8, Layer::Front),
    guard: [(0, -2), (-1, -2), (0, -1)],
    slung: shield(View::FaceRight, 10, 4, Layer::Back),
    grips: [
        [
            grip(2, 9, 0, -1, false),
            grip(4, 8, -1, -1, false),
            grip(5, 9, -1, 1, true),
            grip(6, 11, 0, 1, true),
        ],
        [
            grip(1, 8, 0, -1, false),
            grip(5, 7, -1, -1, false),
            grip(6, 8, -1, 1, true),
            grip(6, 9, -1, 1, true),
        ],
        [
            grip(3, 9, 0, -1, false),
            grip(5, 8, -1, -1, false),
            grip(7, 8, -1, 1, true),
            grip(7, 10, -1, 0, true),
        ],
    ],
};

/// The eight facings in [`crate::FACINGS`] order.
const SIDES: [&Side; 8] = [&SOUTH, &SOUTH_EAST, &EAST, &NORTH_EAST, &NORTH, &NORTH_WEST, &WEST, &SOUTH_WEST];

/// Cloth that hangs free and moves as he does: a cloak, a pelt, a hem.
struct Cloth {
    /// The cloth alone, from frame row `top` down.
    rows: &'static [&'static str],
    top: i32,
    /// Drawn over the body (seen from behind) rather than behind it.
    front: bool,
    /// How far the hem follows the billow: 1 for a free cloak.
    give: f32,
}

/// What he wears seen from one side: the body above the hips (helm,
/// pauldrons, chest, belt and the left arm, frame rows 1 to 11) and the
/// cloth.
#[derive(Clone, Copy)]
struct Dress {
    body: [&'static str; 11],
    cloths: &'static [Cloth],
}

/// A whole look: his own, or an outfit (see [`Outfit`]).
struct Wear {
    /// Colours the look's art uses beyond the shared palette.
    key: &'static [(char, Rgba)],
    /// The look from each facing; `None` for his own (drawn in [`SIDES`]).
    dresses: Option<[Dress; 8]>,
    /// The shield, seen each way.
    shields: Shields,
    /// The weapon arm's vambrace and gauntlets.
    sleeve: Rgba,
    hand: Rgba,
    /// Recolours for the legs (drawn in steel greaves over dark mail).
    legs: &'static [(Rgba, Rgba)],
}

impl Wear {
    fn dress(&self, side: usize) -> Dress {
        match &self.dresses {
            Some(dresses) => dresses[side],
            None => Dress { body: SIDES[side].body, cloths: std::slice::from_ref(&OWN_CLOAKS[side]) },
        }
    }
}

const fn own_cloak(side: &Side) -> Cloth {
    Cloth { rows: side.cloak, top: 8, front: side.cloak_front, give: 1.0 }
}

/// His own stone-grey cloak from each side.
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
    Wear { key: &[], dresses: None, shields: OWN_SHIELDS, sleeve: STONE_LIGHT, hand: STEEL, legs: &[] };

fn wear(outfit: Option<Outfit>) -> &'static Wear {
    match outfit {
        None => &OWN,
        Some(Outfit::CaveBear) => &outfits::CAVE_BEAR,
        Some(Outfit::FrostWarden) => &outfits::FROST_WARDEN,
        Some(other) => unreachable!("{other:?} is not Taskurt's"),
    }
}

/// How the cloak hangs in one frame: its hem moved `sway` pixels sideways,
/// raised `lift` pixels, and spread `flare` pixels to each side.
#[derive(Clone, Copy, Default)]
struct Billow {
    sway: i32,
    lift: i32,
    flare: i32,
}

const REST: Billow = Billow { sway: 0, lift: 0, flare: 0 };

/// How a frame moves him: everything above the hips sunk by `body`, and the
/// shoulders risen by `chest` as a breath fills it, the head and the hands
/// keeping still.
#[derive(Clone, Copy)]
struct Bob {
    body: i32,
    chest: i32,
}

const UP: Bob = Bob { body: 0, chest: 0 };
const DOWN: Bob = Bob { body: 1, chest: 0 };
const INHALE: Bob = Bob { body: 0, chest: 1 };

/// The cloak bent by `billow`: each row moves in proportion to how far
/// down the cloak it hangs, so the shoulders stay put and the hem moves
/// most. `give` scales how far the hem follows (1 for a free cloak, less
/// for cloth held close).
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
            // The source pixel this one is stretched from.
            let from = (centre + (x as f32 - centre) / stretch).round() as i32;
            let color = cloak.get(from.clamp(lo, hi), y);
            if color[3] > 0 {
                out.set(x + dx, y + dy, color);
            }
        }
    }
    out
}

/// How far the weapon reaches past the hand, to its tip.
fn reach(arm: Arm) -> i32 {
    match arm {
        Arm::Mace => 5,
        Arm::Hammer => 5,
        Arm::Halberd => 6,
    }
}

/// `grip` drawn back along the weapon until its tip is inside the frame
/// (with room for the outline), so no weapon is cut off at the edge.
fn fitted(arm: Arm, grip: Grip) -> Grip {
    let mut grip = grip;
    for _ in 0..4 {
        let tip = (grip.hand.0 + grip.dir.0 * reach(arm), grip.hand.1 + grip.dir.1 * reach(arm));
        if (1..=14).contains(&tip.0) && (1..=14).contains(&tip.1) {
            break;
        }
        grip.hand = (grip.hand.0 - grip.dir.0, grip.hand.1 - grip.dir.1);
    }
    grip
}

/// Draws a weapon held in `grip`, with the arm from `shoulder` to the
/// hand: its head (the mace's flanges, the hammer's head, the halberd's
/// blade) and, apart, the haft and the arm, in `wear`'s vambrace and
/// gauntlets. A two-handed weapon shows his other gauntlet low on the haft.
fn draw_arm(arm: Arm, shoulder: (i32, i32), grip: Grip, wear: &Wear) -> (Canvas, Canvas) {
    let (mut head, mut rest) = (Canvas::new(16, 16), Canvas::new(16, 16));
    let (hx, hy) = grip.hand;
    let (dx, dy) = grip.dir;
    let at = |k: i32| (hx + dx * k, hy + dy * k);
    let put = |canvas: &mut Canvas, (x, y): (i32, i32), color: Rgba| canvas.set(x, y, color);
    // Square to the haft, and the side of it an axe blade hangs on: below
    // a level or slanting haft, away from the body beside an upright one.
    let across = (-dy, dx);
    let side = if across.1 != 0 {
        across.1.signum()
    } else if hx < 8 {
        -across.0.signum()
    } else {
        across.0.signum()
    };
    let off = |(x, y): (i32, i32), k: i32| (x + across.0 * side * k, y + across.1 * side * k);
    match arm {
        Arm::Mace => {
            put(&mut rest, at(1), BARK_DARK);
            put(&mut rest, at(2), BARK);
            // A gilded, flanged head, bright against his steel and his
            // cloak alike, and a steel spike at its tip.
            put(&mut head, off(at(3), -1), CREAM);
            put(&mut head, at(3), GOLD);
            put(&mut head, off(at(3), 1), TAN);
            put(&mut head, off(at(4), -1), GOLD);
            put(&mut head, at(4), GOLD);
            put(&mut head, off(at(4), 1), TAN);
            put(&mut head, at(5), STEEL);
        }
        Arm::Hammer => {
            for k in -2..=2 {
                put(&mut rest, at(k), if k < 0 { BARK_DARK } else { BARK });
            }
            put(&mut rest, at(-2), wear.hand);
            put(&mut rest, at(3), GOLD);
            // A broad head square to the haft, lit steel toward the light
            // (up and to the left) and dark iron away from it.
            let block = [-1, 0, 1].map(|j| [off(at(4), j), off(at(5), j)]).concat();
            let lit = |(x, y): (i32, i32)| -(x + 2 * y);
            let mid = block.iter().map(|&p| lit(p)).sum::<i32>() as f32 / 6.0;
            for p in block {
                let l = lit(p) as f32 - mid;
                let color = if l > 1.5 {
                    WHITE
                } else if l > 0.0 {
                    STEEL
                } else if l > -1.5 {
                    VIOLET
                } else {
                    PLUM
                };
                put(&mut head, p, color);
            }
        }
        Arm::Halberd => {
            for k in -2..=4 {
                put(&mut rest, at(k), if k < 0 { BARK_DARK } else { BARK });
            }
            put(&mut rest, at(-2), wear.hand);
            // An axe blade on one side, a hook on the other, a gold socket
            // and a spike on top.
            put(&mut head, off(at(3), 1), STONE_LIGHT);
            put(&mut head, off(at(3), 2), STONE_LIGHT);
            put(&mut head, off(at(4), 1), WHITE);
            put(&mut head, off(at(4), 2), STEEL);
            put(&mut head, off(at(5), 1), STEEL);
            put(&mut head, off(at(4), -1), VIOLET);
            put(&mut head, at(5), GOLD);
            put(&mut head, at(6), WHITE);
        }
    }
    // A head slanting on a diagonal haft is drawn on a checkerboard: fill
    // its gaps, so it reads as solid metal.
    if dx != 0 && dy != 0 {
        let gaps: Vec<(i32, i32, Rgba)> = (0..16)
            .flat_map(|y| (0..16).map(move |x| (x, y)))
            .filter(|&(x, y)| head.get(x, y)[3] == 0)
            .filter_map(|(x, y)| {
                let (l, r, u, d) =
                    (head.get(x - 1, y), head.get(x + 1, y), head.get(x, y - 1), head.get(x, y + 1));
                let filled = |a: Rgba, b: Rgba| a[3] > 0 && b[3] > 0;
                if filled(l, r) && filled(u, d) { Some((x, y, d)) } else { None }
            })
            .collect();
        for (x, y, color) in gaps {
            head.set(x, y, color);
        }
    }
    // The arm: a steel vambrace from the shoulder to the gauntlet.
    let (sx, sy) = shoulder;
    let steps = (hx - sx).abs().max((hy - sy).abs());
    for i in 1..steps {
        let x = sx + ((hx - sx) as f32 * i as f32 / steps as f32).round() as i32;
        let y = sy + ((hy - sy) as f32 * i as f32 / steps as f32).round() as i32;
        rest.set(x, y, wear.sleeve);
    }
    rest.set(hx, hy, wear.hand);
    (head, rest)
}

/// The pale smear a weapon leaves as it swings from `from` to `to`: an arc
/// round the hand, out where its head passed, fading toward where it
/// started. A weapon swung behind him smears only where nothing else is.
fn smear(canvas: &mut Canvas, arm: Arm, from: Grip, to: Grip) {
    let angle = |(x, y): (i32, i32)| (y as f32).atan2(x as f32);
    let (start, end) = (angle(from.dir), angle(to.dir));
    let mut turn = end - start;
    if turn > std::f32::consts::PI {
        turn -= std::f32::consts::TAU;
    } else if turn < -std::f32::consts::PI {
        turn += std::f32::consts::TAU;
    }
    // Half a turn could go either way: over the top from one side to the
    // other, and from straight up to straight down on his outer side.
    if (turn.abs() - std::f32::consts::PI).abs() < 1e-3 {
        let leftward = if from.dir.0 == 0 { to.hand.0 < 8 } else { from.dir.0 > 0 };
        turn = if leftward { -turn.abs() } else { turn.abs() };
    }
    let r = reach(arm) as f32 - 0.5;
    let (cx, cy) = (to.hand.0 as f32, to.hand.1 as f32);
    let steps = 24;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        // Leave the weapon itself, at the end of the swing, unsmeared.
        if t > 0.8 {
            break;
        }
        let a = start + turn * t;
        for (depth, alpha) in [(0.0, 150.0 + 100.0 * t), (1.0, 70.0 + 110.0 * t)] {
            let x = (cx + (r - depth) * a.cos()).round() as i32;
            let y = (cy + (r - depth) * a.sin()).round() as i32;
            if (1..=14).contains(&x) && (1..=14).contains(&y) && canvas.get(x, y)[3] == 0 {
                let [red, green, blue, _] = CREAM;
                canvas.set(x, y, [red, green, blue, alpha as u8]);
            }
        }
    }
}

/// One frame of `side` in `wear`: the legs, and over them everything above
/// the hips lowered by `dip`, the cloth bent by `billow`, the shield (raised
/// by `guard` beside the mace) and the weapon in `grip`.
#[allow(clippy::too_many_arguments)]
fn frame(
    side: usize,
    wear: &Wear,
    arm: Arm,
    legs: &[&str; 3],
    bob: Bob,
    billow: Billow,
    grip: Grip,
    swung_from: Option<Grip>,
    guard: (i32, i32),
) -> Canvas {
    let dress = wear.dress(side);
    let side = SIDES[side];
    let dip = bob.body;
    let grip = fitted(arm, grip);
    let cloths: Vec<(&Cloth, Canvas)> = dress
        .cloths
        .iter()
        .map(|cloth| {
            let mut canvas = Canvas::new(16, 16);
            canvas.blit(&art_keyed(cloth.rows, wear.key), 0, cloth.top);
            (cloth, billowed(&canvas, billow, cloth.give))
        })
        .collect();
    let cloth_layer = |out: &mut Canvas, front: bool| {
        for (_, canvas) in cloths.iter().filter(|(cloth, _)| cloth.front == front) {
            out.blit(canvas, 0, dip);
        }
    };
    let (head, haft) = draw_arm(arm, side.shoulder, grip, wear);
    let shield = if arm == Arm::Mace {
        Shield { at: (side.shield.at.0 + guard.0, side.shield.at.1 + guard.1), ..side.shield }
    } else {
        side.slung
    };
    let mut disc = Canvas::new(16, 16);
    disc.blit(&art_keyed(wear.shields[shield.view as usize], wear.key), shield.at.0, shield.at.1);
    // A shield held in front of him keeps its own dark rim, so it stands
    // apart from the armour behind it.
    let disc = if shield.layer == Layer::Front { disc.outlined(OUTLINE) } else { disc };
    let mut weapon = head;
    weapon.blit(&haft, 0, 0);

    let mut out = Canvas::new(16, 16);
    if !grip.front {
        out.blit(&weapon, 0, dip);
    }
    if shield.layer == Layer::Back {
        out.blit(&disc, 0, dip);
    }
    cloth_layer(&mut out, false);
    out.blit(&art(legs).swapped(wear.legs), 0, 12);
    out.blit(&super::hero::chest(&art_keyed(&dress.body[7..], wear.key), bob.chest), 0, dip);
    out.blit(&art_keyed(&dress.body[..7], wear.key), 0, 1 + dip);
    if shield.layer == Layer::Mid {
        out.blit(&disc, 0, dip);
    }
    cloth_layer(&mut out, true);
    if shield.layer == Layer::Front {
        out.blit(&disc, 0, dip);
    }
    if grip.front {
        out.blit(&weapon, 0, dip);
    }
    for x in 0..16 {
        out.set(x, 15, CLEAR);
    }
    let mut out = out.recolored(VIOLET, IRON).recolored(PLUM, IRON_DARK).outlined(OUTLINE);
    if let Some(from) = swung_from {
        let mut arc = Canvas::new(16, 16);
        smear(&mut arc, arm, fitted(arm, from), grip);
        for y in 0..16 {
            for x in 0..16 {
                let color = arc.get(x, y);
                let under = out.get(x, y + dip);
                if color[3] > 0 && (grip.front || under[3] == 0 || under == OUTLINE) {
                    out.set(x, y + dip, color);
                }
            }
        }
    }
    out
}

fn weapon_index(arm: Arm) -> usize {
    match arm {
        Arm::Mace => 0,
        Arm::Hammer => 1,
        Arm::Halberd => 2,
    }
}

/// How the cloak hangs while he walks: settled at each heavy footfall,
/// swinging to the side away from the leading foot, and lifted and
/// trailing behind him as his legs pass.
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
/// the cloak stirring after them, and settling again. The head and
/// the hands keep still, so the eyes never leave their place.
pub fn idle(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let held = side.grips[weapon_index(arm)][0];
            let stir = Billow { sway: if side.trail == 0 { 1 } else { side.trail }, ..REST };
            // Breathing in lifts the shoulders; the cloth follows a frame later.
            [(UP, REST), (INHALE, REST), (INHALE, stir), (UP, stir)]
                .map(|(bob, billow)| frame(i, wear, arm, &side.legs[0], bob, billow, held, None, (0, 0)))
        })
        .collect()
}

/// Walk, four frames a facing: contact, pass, contact with the other
/// foot, pass. He is heavy: his whole body sinks a pixel onto each
/// footfall and rises as his legs pass.
pub fn walk(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let held = side.grips[weapon_index(arm)][0];
            let billows = walk_billows(side);
            (0..4).map(move |step| {
                frame(
                    i,
                    wear,
                    arm,
                    &side.legs[1 + step],
                    if step % 2 == 0 { DOWN } else { UP },
                    billows[step],
                    held,
                    None,
                    (0, 0),
                )
            })
        })
        .collect()
}

/// Strike, three frames a facing, played once through: the wind-up, the
/// blow and the follow-through, over a braced stance, the cloak flung back
/// by the blow. With the mace his shield comes up as he swings.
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
            [
                frame(i, wear, arm, &side.legs[0], UP, REST, grips[1], None, side.guard[0]),
                frame(i, wear, arm, &side.legs[5], DOWN, flung, grips[2], Some(grips[1]), side.guard[1]),
                frame(
                    i,
                    wear,
                    arm,
                    &side.legs[5],
                    DOWN,
                    Billow { sway: side.trail, ..REST },
                    grips[3],
                    None,
                    side.guard[2],
                ),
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
            // A long haft falls along his body rather than standing up from it.
            let laid = match arm {
                Arm::Mace => held,
                _ => grip(if side.trail < 0 { 9 } else { 6 }, 10, 0, -1, false),
            };
            let pose = |legs: usize, bob, billow| {
                frame(i, wear, arm, &side.legs[legs], bob, billow, held, None, side.guard[0])
            };
            super::deeds::Poses {
                ready: pose(0, DOWN, blown(1)),
                stride: pose(5, DOWN, blown(3)),
                reel: pose(5, UP, blown(-2)),
                limp: pose(0, UP, REST),
                down: frame(i, wear, arm, &side.legs[0], UP, REST, laid, None, side.guard[0]),
            }
        })
        .collect();
    super::deeds::frames(&poses)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the cloak and the shield's face are drawn in the stone greys a
    /// dye recolours: his armour, legs and weapons never are.
    #[test]
    fn only_the_cloak_and_the_shield_face_take_a_dye() {
        for side in SIDES {
            for row in side.body.iter().chain(side.legs.iter().flatten()) {
                assert!(!row.contains(['1', '2']), "{row:?}");
            }
        }
        for arm in [Arm::Mace, Arm::Hammer, Arm::Halberd] {
            for side in SIDES {
                for grip in side.grips[weapon_index(arm)] {
                    let (head, haft) = draw_arm(arm, side.shoulder, fitted(arm, grip), &OWN);
                    for canvas in [head, haft] {
                        for y in 0..16 {
                            for x in 0..16 {
                                let color = canvas.get(x, y);
                                assert!(
                                    color != crate::palette::STONE && color != crate::palette::STONE_DARK
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// The shield is on his left arm from every side, and a two-handed
    /// weapon slings the whole shield on his back.
    #[test]
    fn the_shield_stays_on_his_left_arm() {
        // Facing the camera his left arm is on the right of the screen;
        // facing away, on the left.
        assert!(SOUTH.shield.at.0 > 7 && SOUTH_EAST.shield.at.0 > 7 && SOUTH_WEST.shield.at.0 > 7);
        assert!(NORTH.shield.at.0 < 8 && NORTH_WEST.shield.at.0 < 8 && WEST.shield.at.0 < 8);
        assert!(SIDES.iter().all(|side| OWN_SHIELDS[side.slung.view as usize].len() == 6));
    }

    /// Side on, he carries each weapon ahead of him, whichever way he faces
    /// (#476).
    #[test]
    fn the_weapon_at_rest_points_the_way_he_faces() {
        for (side, ahead) in [(&EAST, 1), (&WEST, -1)] {
            for arm in [Arm::Mace, Arm::Hammer, Arm::Halberd] {
                let held = side.grips[weapon_index(arm)][0];
                assert_eq!(held.dir.0, ahead, "{arm:?}");
                let head = draw_arm(arm, side.shoulder, fitted(arm, held), &OWN).0;
                let shown = (0..16).flat_map(|y| (0..16).map(move |x| (x, y))).filter(|&(x, y)| {
                    let past = if ahead > 0 { x > 9 } else { x < 6 };
                    past && head.get(x, y)[3] > 0
                });
                assert!(shown.count() >= 4, "{arm:?}: its head is hidden, facing {ahead}");
            }
        }
    }

    /// A blow from behind him to before him goes over his head, whichever
    /// way he faces: nothing is smeared under his feet or behind his back.
    #[test]
    fn a_blow_swings_over_his_head() {
        for (side, ahead) in [(&EAST, 1), (&WEST, -1)] {
            for arm in [Arm::Hammer, Arm::Halberd] {
                let grips = side.grips[weapon_index(arm)];
                let (from, to) = (fitted(arm, grips[1]), fitted(arm, grips[2]));
                let mut arc = Canvas::new(16, 16);
                smear(&mut arc, arm, from, to);
                let low = (0..16)
                    .flat_map(|y| (0..16).map(move |x| (x, y)))
                    .filter(|&(x, y)| arc.get(x, y)[3] > 0)
                    .filter(|&(x, y)| y > to.hand.1 && (x - to.hand.0) * ahead < 0);
                assert_eq!(low.count(), 0, "{arm:?}, facing {ahead}");
            }
        }
    }

    #[test]
    fn every_facing_is_drawn_sixteen_wide() {
        for side in SIDES {
            for row in side.body.iter().chain(side.cloak).chain(side.legs.iter().flatten()) {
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

    /// An outfit's shield is the size of his own seen the same way, so it
    /// sits on his arm and his back where his own does.
    #[test]
    fn outfit_shields_fit_where_his_own_does() {
        for wear in outfits::ALL {
            for (theirs, own) in wear.shields.iter().zip(OWN_SHIELDS) {
                assert_eq!(theirs.len(), own.len());
                for (row, own_row) in theirs.iter().zip(own) {
                    assert_eq!(row.chars().count(), own_row.chars().count(), "{row:?}");
                }
            }
        }
    }

    /// An outfit's art uses only its own colours and the shared palette's:
    /// no character in it is left unkeyed (and so drawn see-through).
    #[test]
    fn outfit_art_is_fully_keyed() {
        for wear in outfits::ALL {
            let dresses = wear.dresses.unwrap();
            let rows = dresses
                .iter()
                .flat_map(|dress| dress.body.iter().chain(dress.cloths.iter().flat_map(|cloth| cloth.rows)))
                .chain(wear.shields.iter().flat_map(|shield| shield.iter()));
            for row in rows {
                let canvas = art_keyed(&[row], wear.key);
                let width = row.chars().count() as i32;
                let drawn = (0..width).filter(|&x| canvas.get(x, 0)[3] > 0).count();
                let marked = row.chars().filter(|&c| c != '.').count();
                assert_eq!(drawn, marked, "{row:?}");
            }
        }
    }

    /// An outfit's cloth moves as he walks and strikes, like his own cloak.
    #[test]
    fn outfit_cloth_sways_on_the_walk() {
        for outfit in [Outfit::CaveBear, Outfit::FrostWarden] {
            let wear = wear(Some(outfit));
            for (i, side) in SIDES.iter().enumerate() {
                let held = side.grips[0][0];
                let billows = walk_billows(side);
                let still = frame(i, wear, Arm::Mace, &side.legs[1], UP, REST, held, None, (0, 0));
                let swayed = frame(i, wear, Arm::Mace, &side.legs[1], UP, billows[1], held, None, (0, 0));
                assert_ne!(still.into_rgba(), swayed.into_rgba(), "{outfit:?} facing {i} doesn't sway");
            }
        }
    }

    /// No outfit is drawn in the ground's greens, which melt into the grass.
    #[test]
    fn outfits_keep_off_the_ground_greens() {
        use crate::palette::{GRASS, GRASS_SHADE, GREEN, GREEN_DEEP, LIME};
        for wear in outfits::ALL {
            for (c, color) in wear.key {
                assert!(![GREEN_DEEP, GREEN, GRASS_SHADE, GRASS, LIME].contains(color), "{c:?}");
            }
            let dresses = wear.dresses.unwrap();
            for dress in dresses {
                for row in dress.body.iter().chain(dress.cloths.iter().flat_map(|cloth| cloth.rows)) {
                    assert!(!row.contains(['g', 'G', 'h', 'l', 'L', 'o']), "{row:?}");
                }
            }
        }
    }
}
