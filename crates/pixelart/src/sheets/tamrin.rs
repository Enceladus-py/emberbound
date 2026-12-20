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

use crate::canvas::{CLEAR, Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, BLUE, CREAM, GOLD, OUTLINE, SKIN, STEEL, STONE, STONE_LIGHT, TAN, WHITE, art,
};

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
}

const UP: Bob = Bob { body: 0, head: 0 };
const DOWN: Bob = Bob { body: 1, head: 0 };
const JOLT: Bob = Bob { body: 0, head: 1 };

/// The cape bent by `billow`: each row moves in proportion to how far down
/// the cape it hangs, so the shoulders stay put and the hem moves most.
fn billowed(cape: &Canvas, billow: Billow) -> Canvas {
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
        let t = (y - top) as f32 / span;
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

/// Draws a weapon held in `grip`, with the arm from `shoulder` to the hand.
fn draw_arm(canvas: &mut Canvas, arm: Arm, shoulder: (i32, i32), grip: Grip) {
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
            guard(canvas, at(1), grip.dir, 1);
            blade(canvas, 3, WHITE, STONE_LIGHT);
        }
        Arm::Greatsword => {
            // The long grip shows below the hand: two-handed.
            let (px, py) = at(-1);
            canvas.set(px, py, BARK_DARK);
            guard(canvas, at(1), grip.dir, 1);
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
    // The arm: a blue sleeve from the shoulder to the hand.
    let (sx, sy) = shoulder;
    let steps = (hx - sx).abs().max((hy - sy).abs());
    for i in 1..steps {
        let x = sx + ((hx - sx) as f32 * i as f32 / steps as f32).round() as i32;
        let y = sy + ((hy - sy) as f32 * i as f32 / steps as f32).round() as i32;
        canvas.set(x, y, BLUE);
    }
    canvas.set(hx, hy, SKIN);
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
fn guard(canvas: &mut Canvas, at: (i32, i32), dir: (i32, i32), half: i32) {
    let across = (-dir.1, dir.0);
    for k in -half..=half {
        canvas.set(at.0 + across.0 * k, at.1 + across.1 * k, GOLD);
    }
}

/// One frame: the legs, and over them everything above the hips lowered
/// by `bob`, the cape bent by `billow` and the weapon in `grip`.
fn frame(
    side: &Side,
    arm: Arm,
    legs: &[&str; 3],
    bob: Bob,
    billow: Billow,
    grip: Grip,
    swung_from: Option<Grip>,
) -> Canvas {
    let dip = bob.body;
    let grip = fitted(arm, grip);
    let mut cape = Canvas::new(16, 16);
    cape.blit(&art(side.cape), 0, 1);
    let cape = billowed(&cape, billow);
    let mut weapon = Canvas::new(16, 16);
    draw_arm(&mut weapon, arm, side.shoulder, grip);
    // The head (frame rows 1 to 7) bobs on its own over the shoulders.
    let mut body = Canvas::new(16, 16);
    body.blit(&art(&side.body[7..]), 0, 8);
    body.blit(&art(&side.body[..7]), 0, 1 + bob.head);

    let mut out = Canvas::new(16, 16);
    if !grip.front {
        out.blit(&weapon, 0, dip);
    }
    if !side.cape_front {
        out.blit(&cape, 0, dip);
    }
    out.blit(&art(legs), 0, 12);
    out.blit(&body, 0, dip);
    if side.cape_front {
        out.blit(&cape, 0, dip);
    }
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

/// Idle, four frames a facing: standing, then breathing out a pixel lower
/// with the cape stirring.
pub fn idle(arm: Arm) -> Vec<Canvas> {
    SIDES
        .iter()
        .flat_map(|side| {
            let held = side.grips[weapon_index(arm)][0];
            let stir = Billow { sway: if side.trail == 0 { 1 } else { side.trail }, ..REST };
            // Each breath held two frames, so at the walk's 8 fps he
            // breathes twice a second rather than bobbing.
            let (rest, breath) = (
                frame(side, arm, &side.legs[0], UP, REST, held, None),
                frame(side, arm, &side.legs[0], DOWN, stir, held, None),
            );
            [rest.clone(), rest, breath.clone(), breath]
        })
        .collect()
}

/// Walk, four frames a facing: contact, pass, contact with the other
/// foot, pass, the head jolting down a pixel at each footfall.
pub fn walk(arm: Arm) -> Vec<Canvas> {
    SIDES
        .iter()
        .flat_map(|side| {
            let held = side.grips[weapon_index(arm)][0];
            let billows = walk_billows(side);
            (0..4).map(move |i| {
                frame(
                    side,
                    arm,
                    &side.legs[1 + i],
                    if i % 2 == 0 { JOLT } else { UP },
                    billows[i],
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
pub fn strike(arm: Arm) -> Vec<Canvas> {
    SIDES
        .iter()
        .flat_map(|side| {
            let grips = side.grips[weapon_index(arm)];
            let flung = if side.trail == 0 {
                Billow { sway: 0, lift: 1, flare: 1 }
            } else {
                Billow { sway: 2 * side.trail, lift: 1, flare: 0 }
            };
            [
                frame(side, arm, &side.legs[0], UP, REST, grips[1], None),
                frame(side, arm, &side.legs[5], DOWN, flung, grips[2], Some(grips[1])),
                frame(side, arm, &side.legs[5], DOWN, Billow { sway: side.trail, ..REST }, grips[3], None),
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
            for row in side.body.iter().chain(side.cape).chain(side.legs.iter().flatten()) {
                assert_eq!(row.chars().count(), 16, "{row:?}");
            }
        }
    }
}
