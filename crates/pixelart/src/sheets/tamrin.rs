//! Tamrin, the Wyrmwarden, drawn from all eight sides of the isometric
//! view (see [`crate::FACINGS`]): an open steel helm with a red horsehair
//! crest (a fin from the front, a plume running back from the side), a
//! short red cape, a blue tunic and brown boots, with a sword, a
//! greatsword or a spear always in his right hand.
//!
//! Each facing is drawn by hand in layers: the body (helm, face, tunic and
//! the free arm), the cape, the legs in each step, and the right arm with
//! its weapon, placed by a grip (where the hand is and where the weapon
//! points). The cape sways and trails as he moves, and the weapon goes
//! behind him when his right hand is on the far side (west, north-west and
//! south-west).

use crate::Outfit;
use crate::canvas::{CLEAR, Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, BLUE, CREAM, GOLD, OUTLINE, SKIN, STEEL, STONE, STONE_LIGHT, TAN, WHITE, art, art_keyed,
};

mod outfits;

/// What Tamrin holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    Sword,
    Greatsword,
    Spear,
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

/// One of the eight facings, drawn by hand.
struct Side {
    /// Helm, face, tunic, belt and the free arm: frame rows 1 to 11.
    body: [&'static str; 11],
    /// The cape alone, from frame row 1 down.
    cape: &'static [&'static str],
    /// The cape hangs over the body (seen from behind) rather than behind it.
    cape_front: bool,
    /// Which way the cape trails on the screen as he walks: -1 left, 1
    /// right, 0 straight back into or out of the screen.
    trail: i32,
    /// The legs, frame rows 12 to 14: standing, then the walk (contact,
    /// pass, contact with the other foot, pass), then the lunge of a blow.
    legs: [[&'static str; 3]; 6],
    /// The right shoulder: where the weapon arm starts.
    shoulder: (i32, i32),
    /// Per weapon (sword, greatsword, spear): held, wind-up, swing,
    /// follow-through.
    grips: [[Grip; 4]; 3],
}

// The legs share a few shapes: navy breeches over brown boots.
const FRONT_STAND: [&str; 3] = [".....nn..nn.....", ".....Bb..Bb.....", ".....bb..bb....."];
const FRONT_STEP_A: [&str; 3] = [".....nn..nn.....", ".....Bb..bb.....", "....Bbb........."];
const FRONT_STEP_B: [&str; 3] = [".....nn..nn.....", ".....Bb..Bb.....", "..........bbb..."];
const FRONT_LUNGE: [&str; 3] = [".....nn..nn.....", "....Bb....Bb....", "....bb....bb...."];

const BACK_STAND: [&str; 3] = [".....nn..nn.....", ".....Bb..Bb.....", ".....bb..bb....."];
const BACK_STEP_A: [&str; 3] = [".....nn..nn.....", ".....bb..Bb.....", ".........bb....."];
const BACK_STEP_B: [&str; 3] = [".....nn..nn.....", ".....Bb..bb.....", ".....bb........."];
const BACK_LUNGE: [&str; 3] = [".....nn..nn.....", "....Bb....Bb....", "....bb....bb...."];

/// Facing the camera: the crest a fin over the brow, both eyes, the cape
/// showing at his sides and between his legs, the sword low in his right
/// hand (on the left of the screen).
const SOUTH: Side = Side {
    body: [
        ".......rm.......",
        ".....43rm21.....",
        "....443rm321....",
        "....43333321....",
        "....3foffof1....",
        "....3ffffff1....",
        ".....2ffff2.....",
        "...433UUuu332...",
        "....UUUUuuuu2...",
        "....bbbyybbbf...",
        "....UUUuuuuu....",
    ],
    cape: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "...mmmmmmmmmm...",
        "..rmmmmmmmmmmr..",
        "..rmmmmmmmmmmr..",
        "..rmmmmmmmmmmr..",
        "...rmmmmmmmmr...",
    ],
    cape_front: false,
    trail: 0,
    legs: [FRONT_STAND, FRONT_STEP_A, FRONT_STAND, FRONT_STEP_B, FRONT_STAND, FRONT_LUNGE],
    shoulder: (3, 8),
    grips: [
        [grip(3, 10, 0, 1, true), grip(2, 7, 0, -1, true), grip(8, 10, 1, 0, true), grip(9, 10, 1, 1, true)],
        [grip(2, 10, 0, -1, true), grip(2, 8, 0, -1, true), grip(7, 10, 1, 0, true), grip(8, 9, 1, 1, true)],
        [grip(2, 9, 0, -1, true), grip(4, 5, 0, 1, true), grip(5, 7, 0, 1, true), grip(5, 6, 0, 1, true)],
    ],
};

/// Three-quarters toward the camera and to the right: the face turned
/// right, the plume falling back to the left, the near (sword) shoulder
/// broad and forward.
const SOUTH_EAST: Side = Side {
    body: [
        ".....rrrm.......",
        "....r443321.....",
        "....r4433321....",
        "....m33333321...",
        "....233fofof1...",
        "....2233ffff1...",
        ".....222fff2....",
        "...433UUUuuu32..",
        "....UUUUuuuu2...",
        "....bbbbybbbf...",
        "....UUUUuuuu....",
    ],
    cape: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "...mmmmmmmmm....",
        "..rmmmmmmmmm....",
        "..rmmmmmmmmm....",
        "..rrmmmmmmmm....",
        "...rrmmmmmm.....",
    ],
    cape_front: false,
    trail: -1,
    legs: [
        [".....nn..nn.....", ".....Bb..Bb.....", ".....bbB.bbB...."],
        [".....nn..nn.....", ".....Bb..bb.....", "......bbB......."],
        [".....nn..nn.....", ".....Bb..Bb.....", ".....bbB.bbB...."],
        [".....nn..nn.....", ".....Bb...Bb....", "..........bbB..."],
        [".....nn..nn.....", ".....Bb..Bb.....", ".....bbB.bbB...."],
        [".....nn..nn.....", "....Bb.....Bb...", "....bb.....bbB.."],
    ],
    shoulder: (4, 8),
    grips: [
        [grip(4, 10, 0, 1, true), grip(2, 7, 0, -1, true), grip(6, 9, 1, 1, true), grip(9, 11, 1, 0, true)],
        [grip(3, 10, 0, -1, true), grip(2, 8, 0, -1, true), grip(5, 8, 1, 1, true), grip(8, 11, 1, 0, true)],
        [grip(3, 9, 0, -1, true), grip(3, 6, 1, 1, true), grip(4, 7, 1, 1, true), grip(4, 6, 1, 1, true)],
    ],
};

/// Side on, facing right: the crest runs over the helm and down its back,
/// the face to the right, the cape hanging behind.
const EAST: Side = Side {
    body: [
        ".....rrrrm......",
        "....r44333......",
        "....r443333.....",
        "....m4333332....",
        ".....2333fof....",
        ".....2233fff....",
        "......222ff.....",
        ".....U433uu.....",
        ".....UUUuuu.....",
        ".....bbbbyb.....",
        ".....UUUuuu.....",
    ],
    cape: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....mr.........",
        "....rrm.........",
        "...rrmm.........",
        "...rrmm.........",
        "...rmm..........",
    ],
    cape_front: false,
    trail: -1,
    legs: [
        [".....kknn.......", ".....bbBB.......", ".....bbbBB......"],
        [".....kknn.......", "....kk..nB......", "...bb....bBB...."],
        ["......knn.......", "......kBB.......", "......kbbB......"],
        [".....nnkk.......", "....nB..kk......", "...bBB....bb...."],
        ["......knn.......", "......kBB.......", "......kbbB......"],
        [".....kknn.......", "....kk...nB.....", "..bb......bBB..."],
    ],
    shoulder: (7, 8),
    grips: [
        [grip(9, 9, 1, 1, true), grip(6, 8, -1, -1, true), grip(9, 9, 1, 0, true), grip(9, 10, 1, 1, true)],
        [grip(12, 10, 0, -1, true), grip(6, 8, -1, -1, true), grip(8, 9, 1, 0, true), grip(8, 9, 1, 1, true)],
        [grip(12, 9, 0, -1, true), grip(5, 9, 1, 0, true), grip(7, 9, 1, 0, true), grip(6, 9, 1, 0, true)],
    ],
};

/// Three-quarters away and to the right: the helm's back with a glimpse of
/// the cheek, the plume down its left, the cape over his back, the sword
/// hand on the near side.
const NORTH_EAST: Side = Side {
    body: [
        "........rm......",
        ".....4rrm31.....",
        "....4rm33321....",
        "....m3333321....",
        "....m333332f....",
        "....2333321f....",
        ".....222211.....",
        "...uuuuuuu433...",
        "...uuuuuuuuu....",
        "...bbbbbbbbb....",
        "....uuuuuuu.....",
    ],
    cape: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "...rrrrrrm......",
        "...rrrrrrmm.....",
        "...rrmrrrmm.....",
        "...rrmrrmmm.....",
    ],
    cape_front: true,
    trail: -1,
    legs: [
        BACK_STAND,
        [".....nn..nn.....", ".....bb..Bb.....", "..........bB...."],
        BACK_STAND,
        [".....nn..nn.....", ".....Bb..bb.....", ".....bb........."],
        BACK_STAND,
        [".....nn..nn.....", "....bb....Bb....", "....bb.....bB..."],
    ],
    shoulder: (11, 8),
    grips: [
        [
            grip(12, 9, 0, 1, true),
            grip(12, 6, 0, -1, true),
            grip(10, 9, 1, -1, true),
            grip(10, 11, 1, 0, true),
        ],
        [
            grip(13, 10, 0, -1, true),
            grip(12, 7, 0, -1, true),
            grip(9, 10, 1, -1, true),
            grip(9, 11, 1, 0, true),
        ],
        [
            grip(13, 9, 0, -1, true),
            grip(8, 11, 1, -1, true),
            grip(8, 10, 1, -1, true),
            grip(8, 11, 1, -1, true),
        ],
    ],
};

/// Away from the camera: the back of the helm with the plume down its
/// middle, the cape over his back, the sword at his right (on the right of
/// the screen).
const NORTH: Side = Side {
    body: [
        ".......rm.......",
        ".....43rm21.....",
        "....443rm321....",
        "....433rm321....",
        "....333mm221....",
        "....3333m221....",
        ".....222211.....",
        "...433uuuu332...",
        "...2uuuuuuuu....",
        "...fbbbbbbbb....",
        "....uuuuuuuu....",
    ],
    cape: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....rrrrmm.....",
        "....rrrrrmmm....",
        "....rrmrrmmm....",
        "....rrmrrmmm....",
    ],
    cape_front: true,
    trail: 0,
    legs: [BACK_STAND, BACK_STEP_A, BACK_STAND, BACK_STEP_B, BACK_STAND, BACK_LUNGE],
    shoulder: (12, 8),
    grips: [
        [
            grip(12, 10, 0, 1, true),
            grip(10, 10, 1, -1, true),
            grip(10, 6, 0, -1, true),
            grip(6, 10, -1, 0, false),
        ],
        [
            grip(13, 10, 0, -1, true),
            grip(8, 10, 1, -1, true),
            grip(10, 7, 0, -1, true),
            grip(7, 10, -1, 0, false),
        ],
        [
            grip(13, 9, 0, -1, true),
            grip(12, 10, 0, -1, true),
            grip(11, 8, 0, -1, true),
            grip(11, 9, 0, -1, true),
        ],
    ],
};

/// Three-quarters away and to the left: the plume down the right of the
/// helm, the cape over his back, the free hand near, the sword hand on the
/// far side, half hidden.
const NORTH_WEST: Side = Side {
    body: [
        "......rm........",
        ".....43rrm1.....",
        "....44333rm1....",
        "....4333333m....",
        "....f333332m....",
        "....f3333221....",
        ".....222211.....",
        "...433uuuuuuu...",
        "...2uuuuuuuu....",
        "...fbbbbbbbb....",
        "....uuuuuuuu....",
    ],
    cape: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "......rrrrrm....",
        ".....rrrrrrmm...",
        ".....rrmrrrmm...",
        ".....rrmrrmmm...",
    ],
    cape_front: true,
    trail: 1,
    legs: [
        BACK_STAND,
        [".....nn..nn.....", ".....bb..Bb.....", ".........bb....."],
        BACK_STAND,
        [".....nn..nn.....", ".....Bb..bb.....", "....bB.........."],
        BACK_STAND,
        [".....nn..nn.....", "....Bb....bb....", "...bB.....bb...."],
    ],
    shoulder: (11, 8),
    grips: [
        [
            grip(11, 10, 0, 1, false),
            grip(10, 7, 1, -1, false),
            grip(7, 6, -1, -1, false),
            grip(5, 11, -1, 0, true),
        ],
        [
            grip(12, 10, 0, -1, false),
            grip(9, 8, 1, -1, false),
            grip(8, 7, -1, -1, false),
            grip(6, 11, -1, 0, true),
        ],
        [
            grip(12, 9, 0, -1, false),
            grip(9, 10, -1, -1, false),
            grip(8, 9, -1, -1, false),
            grip(8, 10, -1, -1, false),
        ],
    ],
};

/// Side on, facing left: the face to the left, the plume and the cape
/// behind him on the right, his free arm hanging near, the sword hand on
/// the far side, half hidden.
const WEST: Side = Side {
    body: [
        "......rrrrm.....",
        "......44333r....",
        ".....443332r....",
        "....4433332m....",
        "....fof3332.....",
        "....fff3321.....",
        ".....ff222......",
        ".....UU433u.....",
        ".....UUu2uu.....",
        ".....bybfbb.....",
        ".....UUuuuu.....",
    ],
    cape: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".........rm.....",
        ".........rrm....",
        ".........rrmm...",
        ".........rrmm...",
        "..........rmm...",
    ],
    cape_front: false,
    trail: 1,
    legs: [
        [".......nnkk.....", ".......BBbb.....", "......BBbbb....."],
        [".......nnkk.....", "......Bn..kk....", "....BBb....bb..."],
        [".......nnk......", ".......BBk......", "......Bbbk......"],
        [".......kknn.....", "......kk..Bn....", "....bb....BBb..."],
        [".......nnk......", ".......BBk......", "......Bbbk......"],
        [".......nnkk.....", ".....Bn...kk....", "...BBb......bb.."],
    ],
    shoulder: (8, 8),
    grips: [
        [
            grip(7, 10, -1, 1, false),
            grip(9, 7, 1, -1, false),
            grip(5, 9, -1, 0, false),
            grip(5, 10, -1, 1, false),
        ],
        [
            grip(4, 10, 0, -1, false),
            grip(9, 8, 1, -1, false),
            grip(6, 9, -1, 0, false),
            grip(6, 9, -1, 1, false),
        ],
        [
            grip(3, 9, 0, -1, false),
            grip(10, 9, -1, 0, false),
            grip(8, 9, -1, 0, false),
            grip(9, 9, -1, 0, false),
        ],
    ],
};

/// Three-quarters toward the camera and to the left: the face turned left,
/// the plume falling back to the right, the free arm near, the sword hand
/// on the far side, behind him.
const SOUTH_WEST: Side = Side {
    body: [
        ".......rrrm.....",
        ".....443332r....",
        "....4433332r....",
        "...43333332m....",
        "...3fofof221....",
        "...3ffff3221....",
        "....3fff221.....",
        "..32UUUUuu433...",
        "....UUUUuuuu2...",
        "....bbbybbbbf...",
        "....UUUUuuuu....",
    ],
    cape: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....mmmmmmmmm...",
        "....mmmmmmmmmr..",
        "....mmmmmmmmmr..",
        "....mmmmmmmmrr..",
        ".....mmmmmmrr...",
    ],
    cape_front: false,
    trail: 1,
    legs: [
        [".....nn..nn.....", ".....Bb..Bb.....", "....Bbb.Bbb....."],
        [".....nn..nn.....", ".....bb..Bb.....", "........Bbb....."],
        [".....nn..nn.....", ".....Bb..Bb.....", "....Bbb.Bbb....."],
        [".....nn..nn.....", "....Bb...bb.....", "...Bbb.........."],
        [".....nn..nn.....", ".....Bb..Bb.....", "....Bbb.Bbb....."],
        [".....nn..nn.....", "...Bb.....bb....", "..Bbb.....bb...."],
    ],
    shoulder: (3, 8),
    grips: [
        [
            grip(4, 10, 0, 1, false),
            grip(5, 8, -1, -1, false),
            grip(5, 9, -1, 1, false),
            grip(8, 10, 0, 1, true),
        ],
        [
            grip(3, 10, 0, -1, false),
            grip(6, 9, -1, -1, false),
            grip(6, 8, -1, 1, false),
            grip(8, 8, 0, 1, true),
        ],
        [grip(3, 9, 0, -1, false), grip(9, 6, -1, 1, true), grip(8, 7, -1, 1, true), grip(8, 6, -1, 1, true)],
    ],
};

/// The eight facings in [`crate::FACINGS`] order.
const SIDES: [&Side; 8] = [&SOUTH, &SOUTH_EAST, &EAST, &NORTH_EAST, &NORTH, &NORTH_WEST, &WEST, &SOUTH_WEST];

/// Cloth that hangs free and moves as he does: a cape, a coat's skirt, a
/// helm's tassel.
struct Cloth {
    /// The cloth alone, from frame row 1 down.
    rows: &'static [&'static str],
    /// Drawn over the body (seen from behind) rather than behind it.
    front: bool,
    /// Hangs from the helm, so it bobs with the head.
    head: bool,
    /// How far the hem follows the billow: 1 for a free cape.
    give: f32,
}

/// What he wears seen from one side: the body above the hips (helm, face,
/// chest, belt and the free arm, frame rows 1 to 11) and the cloth.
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
    /// The weapon arm's sleeve and hand, and the sword's crossguard.
    sleeve: Rgba,
    hand: Rgba,
    guard: Rgba,
    /// Recolours for the legs (drawn in navy breeches and brown boots).
    legs: &'static [(Rgba, Rgba)],
}

impl Wear {
    fn dress(&self, side: usize) -> Dress {
        match &self.dresses {
            Some(dresses) => dresses[side],
            None => Dress { body: SIDES[side].body, cloths: std::slice::from_ref(&OWN_CAPES[side]) },
        }
    }
}

const fn own_cape(side: &Side) -> Cloth {
    Cloth { rows: side.cape, front: side.cape_front, head: false, give: 1.0 }
}

/// His own red cape from each side.
static OWN_CAPES: [Cloth; 8] = [
    own_cape(&SOUTH),
    own_cape(&SOUTH_EAST),
    own_cape(&EAST),
    own_cape(&NORTH_EAST),
    own_cape(&NORTH),
    own_cape(&NORTH_WEST),
    own_cape(&WEST),
    own_cape(&SOUTH_WEST),
];

/// His own look.
const OWN: Wear = Wear { key: &[], dresses: None, sleeve: BLUE, hand: SKIN, guard: GOLD, legs: &[] };

fn wear(outfit: Option<Outfit>) -> &'static Wear {
    match outfit {
        None => &OWN,
        Some(Outfit::Ashsteppe) => &outfits::ASHSTEPPE,
        Some(Outfit::AshenBastion) => &outfits::ASHEN_BASTION,
        Some(Outfit::SkyWolf) => &outfits::SKY_WOLF,
        Some(other) => unreachable!("{other:?} is not Tamrin's"),
    }
}

/// How the cape hangs in one frame: its hem moved `sway` pixels sideways,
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

/// The cape bent by `billow`: each row moves in proportion to how far down
/// the cape it hangs, so the shoulders stay put and the hem moves most.
/// `give` scales how far the hem follows (1 for a free cape, less for
/// cloth held close, like a coat's skirt).
fn billowed(cape: &Canvas, billow: Billow, give: f32) -> Canvas {
    let rows: Vec<i32> = (0..cape.height() as i32)
        .filter(|&y| (0..cape.width() as i32).any(|x| cape.get(x, y)[3] > 0))
        .collect();
    let (Some(&top), Some(&bottom)) = (rows.first(), rows.last()) else { return cape.clone() };
    let span = (bottom - top).max(1) as f32;
    let (left, right) = (0..cape.width() as i32)
        .filter(|&x| rows.iter().any(|&y| cape.get(x, y)[3] > 0))
        .fold((i32::MAX, i32::MIN), |(l, r), x| (l.min(x), r.max(x)));
    let centre = (left + right) as f32 / 2.0;
    let mut out = Canvas::new(cape.width(), cape.height());
    for &y in &rows {
        let t = (y - top) as f32 / span * give;
        let dx = (billow.sway as f32 * t).round() as i32;
        let dy = -((billow.lift as f32 * t).round() as i32);
        let stretch = 1.0 + 2.0 * billow.flare as f32 * t / (right - left + 1) as f32;
        let xs: Vec<i32> = (0..cape.width() as i32).filter(|&x| cape.get(x, y)[3] > 0).collect();
        let (lo, hi) = (xs[0], xs[xs.len() - 1]);
        let to = |x: i32| (centre + (x as f32 - centre) * stretch).round() as i32;
        for x in to(lo)..=to(hi) {
            // The source pixel this one is stretched from.
            let from = (centre + (x as f32 - centre) / stretch).round() as i32;
            let color = cape.get(from.clamp(lo, hi), y);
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
        Arm::Sword => 4,
        Arm::Greatsword => 7,
        Arm::Spear => 7,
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

/// Draws a weapon held in `grip`, with the arm from `shoulder` to the hand,
/// sleeved, gloved and with the sword's guard in `wear`'s colours.
fn draw_arm(canvas: &mut Canvas, arm: Arm, shoulder: (i32, i32), grip: Grip, wear: &Wear) {
    let (hx, hy) = grip.hand;
    let (dx, dy) = grip.dir;
    let at = |k: i32| (hx + dx * k, hy + dy * k);
    // The blade's second row of pixels sits beside its edge: below a level
    // or slanting blade, and on the outer side of an upright one.
    let beside = if dx == 0 { if hx < 8 { (-1, 0) } else { (1, 0) } } else { (0, 1) };
    let blade = |canvas: &mut Canvas, len: i32, edge: Rgba, flat: Rgba| {
        for k in 2..2 + len {
            let (x, y) = at(k);
            let last = k == 1 + len;
            if !last {
                canvas.set(x + beside.0, y + beside.1, flat);
            }
            canvas.set(x, y, if last { STEEL } else { edge });
        }
    };
    match arm {
        Arm::Sword => {
            guard(canvas, at(1), grip.dir, 1, wear.guard);
            blade(canvas, 3, WHITE, STONE_LIGHT);
        }
        Arm::Greatsword => {
            // The long grip shows below the hand: two-handed.
            let (px, py) = at(-1);
            canvas.set(px, py, BARK_DARK);
            guard(canvas, at(1), grip.dir, 1, wear.guard);
            blade(canvas, 6, STEEL, STONE);
        }
        Arm::Spear => {
            // A long ash haft, longer behind the hand when held upright.
            let back = if grip.dir == (0, -1) { 5 } else { 3 };
            for k in -back..=3 {
                let (x, y) = at(k);
                canvas.set(x, y, if k < 0 { BARK } else { TAN });
            }
            let (x, y) = at(4);
            canvas.set(x, y, GOLD);
            // A leaf-shaped head, broad at its base.
            let (x, y) = at(5);
            canvas.set(x, y, WHITE);
            canvas.set(x - dy, y + dx, STONE_LIGHT);
            canvas.set(x + dy, y - dx, STONE_LIGHT);
            let (x, y) = at(6);
            canvas.set(x, y, WHITE);
            canvas.set(x + beside.0, y + beside.1, STONE_LIGHT);
            let (x, y) = at(7);
            canvas.set(x, y, STEEL);
        }
    }
    // The arm: a sleeve from the shoulder to the hand.
    let (sx, sy) = shoulder;
    let steps = (hx - sx).abs().max((hy - sy).abs());
    for i in 1..steps {
        let x = sx + ((hx - sx) as f32 * i as f32 / steps as f32).round() as i32;
        let y = sy + ((hy - sy) as f32 * i as f32 / steps as f32).round() as i32;
        canvas.set(x, y, wear.sleeve);
    }
    canvas.set(hx, hy, wear.hand);
}

/// The pale smear a blade leaves as it swings from `from` to `to`: an arc
/// round the hand, out where the blade's tip passed, fading toward where it
/// started. A blade swung behind him smears only where nothing else is.
fn smear(canvas: &mut Canvas, arm: Arm, from: Grip, to: Grip) {
    let angle = |(x, y): (i32, i32)| (y as f32).atan2(x as f32);
    let (start, end) = (angle(from.dir), angle(to.dir));
    let mut turn = end - start;
    if turn > std::f32::consts::PI {
        turn -= std::f32::consts::TAU;
    } else if turn < -std::f32::consts::PI {
        turn += std::f32::consts::TAU;
    }
    let r = reach(arm) as f32;
    let (cx, cy) = (to.hand.0 as f32, to.hand.1 as f32);
    let steps = 24;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        // Leave the blade itself, at the end of the swing, unsmeared.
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

/// A crossguard `half` pixels to each side of `at`, square to `dir`.
fn guard(canvas: &mut Canvas, at: (i32, i32), dir: (i32, i32), half: i32, color: Rgba) {
    let across = (-dir.1, dir.0);
    for k in -half..=half {
        canvas.set(at.0 + across.0 * k, at.1 + across.1 * k, color);
    }
}

/// One frame of `side` in `wear`: the legs, and over them everything above
/// the hips lowered by `bob`, the cloth bent by `billow` and the weapon in
/// `grip`.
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
            canvas.blit(&art_keyed(cloth.rows, wear.key), 0, 1);
            (cloth, billowed(&canvas, billow, cloth.give))
        })
        .collect();
    let mut weapon = Canvas::new(16, 16);
    draw_arm(&mut weapon, arm, side.shoulder, grip, wear);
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
    if !grip.front {
        out.blit(&weapon, 0, dip);
    }
    cloth_layer(&mut out, false);
    out.blit(&art(legs).swapped(wear.legs), 0, 12);
    out.blit(&body, 0, dip);
    cloth_layer(&mut out, true);
    if grip.front {
        out.blit(&weapon, 0, dip);
    }
    for x in 0..16 {
        out.set(x, 15, CLEAR);
    }
    let mut out = out.outlined(OUTLINE);
    if let Some(from) = swung_from.filter(|_| arm != Arm::Spear) {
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
        Arm::Sword => 0,
        Arm::Greatsword => 1,
        Arm::Spear => 2,
    }
}

/// How the cape hangs while he walks: settled at each footfall, swinging
/// to the side away from the leading foot, and lifted and trailing behind
/// him as his legs pass.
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
/// the cape stirring after them, and settling again. The head and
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
                .map(|(bob, billow)| frame(i, wear, arm, &side.legs[0], bob, billow, held, None))
        })
        .collect()
}

/// Walk, four frames a facing: contact, pass, contact with the other
/// foot, pass, the head jolting down a pixel at each footfall.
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
                    if step % 2 == 0 { JOLT } else { UP },
                    billows[step],
                    held,
                    None,
                )
            })
        })
        .collect()
}

/// Strike, three frames a facing, played once through: the wind-up, the
/// swing (or the thrust) and the follow-through, over a lunge, the cape
/// flung back by the blow.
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
                frame(i, wear, arm, &side.legs[0], UP, REST, grips[1], None),
                frame(i, wear, arm, &side.legs[5], DOWN, flung, grips[2], Some(grips[1])),
                frame(i, wear, arm, &side.legs[5], DOWN, Billow { sway: side.trail, ..REST }, grips[3], None),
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
            let pose =
                |legs: usize, bob, billow| frame(i, wear, arm, &side.legs[legs], bob, billow, held, None);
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
            for row in side.body.iter().chain(side.cape).chain(side.legs.iter().flatten()) {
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

    /// An outfit's cloth moves as he walks, like his own cape.
    #[test]
    fn outfit_cloth_sways_on_the_walk() {
        for outfit in [Outfit::Ashsteppe, Outfit::AshenBastion, Outfit::SkyWolf] {
            let wear = wear(Some(outfit));
            for (i, side) in SIDES.iter().enumerate() {
                let held = side.grips[0][0];
                let billows = walk_billows(side);
                let still = frame(i, wear, Arm::Sword, &side.legs[1], UP, REST, held, None);
                let swayed = frame(i, wear, Arm::Sword, &side.legs[1], UP, billows[1], held, None);
                assert_ne!(still.into_rgba(), swayed.into_rgba(), "{outfit:?} facing {i} doesn't sway");
            }
        }
    }

    /// The Sky Wolf's hood shows the wolf's two ears, apart, from every side.
    #[test]
    fn sky_wolf_ears_stand_apart_from_every_side() {
        for (i, dress) in outfits::SKY_WOLF.dresses.unwrap().iter().enumerate() {
            let tips: Vec<usize> =
                dress.body[0].char_indices().filter(|&(_, c)| c != '.').map(|(x, _)| x).collect();
            let gaps = tips.windows(2).filter(|pair| pair[1] > pair[0] + 1).count();
            assert_eq!(gaps, 1, "facing {i}: {:?}", dress.body[0]);
        }
    }

    /// The Sky Wolf's tail swings on its own as he walks, from every side.
    #[test]
    fn sky_wolf_tail_swings_on_the_walk() {
        for (i, dress) in outfits::SKY_WOLF.dresses.unwrap().iter().enumerate() {
            let tail = dress.cloths.last().expect("a tail");
            let mut canvas = Canvas::new(16, 16);
            canvas.blit(&art_keyed(tail.rows, outfits::SKY_WOLF.key), 0, 1);
            let billows = walk_billows(SIDES[i]);
            let (still, swung) =
                (billowed(&canvas, REST, tail.give), billowed(&canvas, billows[1], tail.give));
            assert_ne!(still.into_rgba(), swung.into_rgba(), "facing {i}'s tail doesn't swing");
        }
    }
}
