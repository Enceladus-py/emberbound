//! Odhan, the Emberseer, drawn from all eight sides of the isometric view
//! (see [`crate::FACINGS`]): a tall violet hat on a gold band, its soft tip
//! flopping back, a wide brim over a white beard and long white hair, a
//! violet bell robe to the ground with a gold sash, and an ember staff, a
//! flame tome or a meteor rod always in his right hand.
//!
//! Each facing is drawn by hand in layers, like Tamrin (see
//! [`super::tamrin`]): the head (hat, face and beard), the robe's body
//! with the free hand, the robe's hem with his feet peeking out in each
//! step, and the right arm with what it holds, placed by a grip (where the
//! staff's butt, the hand and the staff's tip are). The hat's tip sways
//! back as he walks, and what he holds goes behind him when his right hand
//! is on the far side (north-west, west and south-west).
//!
//! The violet and plum are his hat and robe alone, so a dye recolours
//! exactly those.

use crate::Outfit;
use crate::canvas::{CLEAR, Canvas, Rgba};
use crate::palette::{BARK, BARK_DARK, CREAM, GOLD, OUTLINE, SKIN, VIOLET, art, art_keyed};

mod outfits;

/// What Odhan holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    Staff,
    Tome,
    Rod,
}

/// What he holds at one moment: the staff's butt, the hand and the tip
/// (for the tome, the book sits on the hand and the tip is where its fire
/// reaches), and whether it is drawn in front of the body.
#[derive(Clone, Copy)]
struct Grip {
    butt: (i32, i32),
    hand: (i32, i32),
    tip: (i32, i32),
    front: bool,
}

#[allow(clippy::too_many_arguments)]
const fn grip(bx: i32, by: i32, hx: i32, hy: i32, tx: i32, ty: i32, front: bool) -> Grip {
    Grip { butt: (bx, by), hand: (hx, hy), tip: (tx, ty), front }
}

/// One of the eight facings, drawn by hand.
struct Side {
    /// Hat, face and beard: frame rows 1 to 7. The top two rows are the
    /// hat's soft tip, which sways.
    head: [&'static str; 7],
    /// The robe from the shoulders to below the sash, with the free hand:
    /// frame rows 8 to 11.
    body: [&'static str; 4],
    /// The hem and feet, frame rows 12 to 14: standing, then the walk
    /// (contact, pass, contact with the other foot, pass), then the braced
    /// stance of a cast.
    legs: [[&'static str; 3]; 6],
    /// Which way the hat's tip trails on the screen as he moves: -1 left,
    /// 1 right, 0 straight back into or out of the screen.
    trail: i32,
    /// The right shoulder: where the arm starts.
    shoulder: (i32, i32),
    /// Whether the fire of a cast shows over him (it flies toward the
    /// camera or clear of him) rather than behind him.
    fire_front: bool,
    /// Per weapon (staff, tome, rod): held, wind-up, cast, follow-through.
    grips: [[Grip; 4]; 3],
}

// The bell robe's hem over his boots, seen from the front or back: the hem
// swings to the side, away from each foot as it comes forward from under
// it, and the feet pass under its middle.
const FRONT_STAND: [&str; 3] = ["..PPPPPPPppppp..", "..PPPPPPpppppp..", ".....Bb...Bb...."];
const FRONT_STEP_A: [&str; 3] = ["..PPPPPPPppppp..", "...PPPPPppppppp.", "...BBb.....b...."];
const FRONT_PASS: [&str; 3] = ["..PPPPPPPppppp..", "..PPPPPPpppppp..", "......BBb......."];
const FRONT_STEP_B: [&str; 3] = ["..PPPPPPPppppp..", ".PPPPPPPpppppp..", ".....b.....BBb.."];
const FRONT_BRACE: [&str; 3] = ["..PPPPPPPppppp..", ".PPPPPPPPpppppp.", "...BBb....BBb..."];

const BACK_STAND: [&str; 3] = ["..PPPPPPPppppp..", "..PPPPPPpppppp..", ".....bb...bb...."];
const BACK_STEP_A: [&str; 3] = ["..PPPPPPPppppp..", "...PPPPPppppppp.", "....bb.....k...."];
const BACK_PASS: [&str; 3] = ["..PPPPPPPppppp..", "..PPPPPPpppppp..", ".......bk......."];
const BACK_STEP_B: [&str; 3] = ["..PPPPPPPppppp..", ".PPPPPPPpppppp..", ".....k.....bb..."];
const BACK_BRACE: [&str; 3] = ["..PPPPPPPppppp..", ".PPPPPPPPpppppp.", "....bb....bb...."];

/// Facing the camera: the hat's tip crooked up behind the cone, both eyes
/// under the brim, the beard down his chest, the staff in his right hand
/// (on the left of the screen).
const SOUTH: Side = Side {
    head: [
        "........Pp......",
        ".......PPp......",
        "......PPPpp.....",
        ".....yyyyyy.....",
        "...PPPPPPPppp...",
        "...pwfoffofwp...",
        "....wwwwwww4....",
    ],
    body: ["...PPwwwww4pp...", "..PPPPww43pppp..", "..PPyyyyyyytpf..", "...PPPPyPPppp..."],
    legs: [FRONT_STAND, FRONT_STEP_A, FRONT_PASS, FRONT_STEP_B, FRONT_PASS, FRONT_BRACE],
    trail: 0,
    shoulder: (3, 8),
    fire_front: true,
    grips: [
        [
            grip(2, 14, 2, 10, 2, 5, true),
            grip(3, 13, 2, 8, 2, 4, true),
            grip(1, 6, 3, 9, 6, 12, true),
            grip(1, 7, 3, 10, 5, 12, true),
        ],
        [
            grip(2, 12, 2, 12, 2, 12, true),
            grip(2, 10, 2, 10, 2, 10, true),
            grip(4, 11, 4, 11, 6, 13, true),
            grip(3, 11, 3, 11, 5, 13, true),
        ],
        [
            grip(2, 13, 2, 10, 2, 5, true),
            grip(2, 9, 2, 6, 2, 2, true),
            grip(1, 7, 3, 9, 6, 12, true),
            grip(1, 8, 3, 10, 6, 13, true),
        ],
    ],
};

/// Three-quarters toward the camera and to the right: the face turned
/// right, the hat's tip leaning back to the left.
const SOUTH_EAST: Side = Side {
    head: [
        ".....Pp.........",
        "......PPp.......",
        "......PPPp......",
        ".....yyyyyy.....",
        "...PPPPPPPppp...",
        "...pwwffofofp...",
        ".....wwwwwww4...",
    ],
    body: ["...PPPwwwww4p...", "..PPPPPww43ppp..", "..PPyyyyyyytpf..", "...PPPPPyPppp..."],
    legs: [FRONT_STAND, FRONT_STEP_A, FRONT_PASS, FRONT_STEP_B, FRONT_PASS, FRONT_BRACE],
    trail: -1,
    shoulder: (4, 8),
    fire_front: true,
    grips: [
        [
            grip(2, 14, 2, 10, 2, 5, true),
            grip(3, 13, 2, 8, 2, 4, true),
            grip(2, 6, 5, 9, 9, 12, true),
            grip(2, 7, 5, 10, 8, 12, true),
        ],
        [
            grip(2, 12, 2, 12, 2, 12, true),
            grip(2, 10, 2, 10, 2, 10, true),
            grip(6, 11, 6, 11, 9, 12, true),
            grip(5, 11, 5, 11, 8, 12, true),
        ],
        [
            grip(2, 13, 2, 10, 2, 5, true),
            grip(2, 9, 2, 6, 2, 2, true),
            grip(2, 7, 5, 9, 9, 12, true),
            grip(2, 8, 5, 10, 9, 13, true),
        ],
    ],
};

/// Side on, facing right: the hat's tip flopping back over the brim to the
/// left, the face to the right, the beard jutting forward, the staff held
/// out in front.
const EAST: Side = Side {
    head: [
        "...PP...........",
        "....PPPp........",
        ".....PPPPp......",
        ".....yyyyyy.....",
        "...PPPPPPPPpp...",
        ".....wwffoffp...",
        ".....4wwwwww....",
    ],
    body: ["....PPPwwww4....", "....PPPPPPw4....", "....Pyyyyyyt....", "....PPPPPppp...."],
    legs: [
        ["...PPPPPPppp....", "...PPPPPPpppp...", "......kBBb......"],
        ["...PPPPPPppp....", "..PPPPPPPppppp..", "...kk.....BBb..."],
        ["...PPPPPPppp....", "...PPPPPPpppp...", ".....kBBb......."],
        ["...PPPPPPppp....", "..PPPPPPPppppp..", "...BBb....kkk..."],
        ["...PPPPPPppp....", "...PPPPPPpppp...", ".....kBBb......."],
        ["...PPPPPPppp....", "..PPPPPPPPpppp..", "..kk.......BBb.."],
    ],
    trail: -1,
    shoulder: (8, 8),
    fire_front: true,
    grips: [
        [
            grip(13, 14, 13, 9, 13, 5, true),
            grip(13, 12, 13, 7, 13, 4, true),
            grip(6, 10, 9, 10, 12, 10, true),
            grip(6, 11, 9, 11, 12, 11, true),
        ],
        [
            grip(13, 12, 13, 12, 13, 12, true),
            grip(13, 7, 13, 7, 13, 7, true),
            grip(12, 10, 12, 10, 13, 9, true),
            grip(12, 10, 12, 10, 13, 9, true),
        ],
        [
            grip(13, 13, 13, 10, 13, 5, true),
            grip(14, 9, 12, 6, 11, 2, true),
            grip(9, 8, 11, 10, 12, 12, true),
            grip(9, 9, 11, 11, 13, 13, true),
        ],
    ],
};

/// Three-quarters away and to the right: the back of the hat with its tip
/// flopped down over the band to the left, white hair down his back, a
/// glimpse of cheek, the staff hand on the near side.
const NORTH_EAST: Side = Side {
    head: [
        "......PPp.......",
        ".....PPPPp......",
        "....PPPPPpp.....",
        "....pyyyyyy.....",
        "...PPPPPPPPpp...",
        "...pwwww43f.....",
        ".....3w43w......",
    ],
    body: ["...PPPPPPpppp...", "..PPPPPPPppppp..", "..PPyyyyyyytp...", "...PPPPPPPppp..."],
    legs: [BACK_STAND, BACK_STEP_A, BACK_PASS, BACK_STEP_B, BACK_PASS, BACK_BRACE],
    trail: -1,
    shoulder: (11, 8),
    fire_front: true,
    grips: [
        [
            grip(13, 14, 13, 9, 13, 5, true),
            grip(13, 12, 13, 7, 13, 4, true),
            grip(10, 13, 12, 9, 12, 4, true),
            grip(10, 13, 12, 9, 12, 5, true),
        ],
        [
            grip(13, 12, 13, 12, 13, 12, true),
            grip(13, 8, 13, 8, 13, 8, true),
            grip(12, 9, 12, 9, 13, 5, true),
            grip(12, 9, 12, 9, 13, 6, true),
        ],
        [
            grip(13, 13, 13, 10, 13, 5, true),
            grip(13, 9, 13, 6, 13, 2, true),
            grip(10, 13, 12, 9, 13, 5, true),
            grip(10, 13, 12, 10, 13, 6, true),
        ],
    ],
};

/// Away from the camera: the hat's tip folded back down over the band,
/// long white hair over the robe's back, the staff at his right (on the
/// right of the screen), the free hand at his left.
const NORTH: Side = Side {
    head: [
        "......PP........",
        "......PPp.......",
        "......PPpp......",
        ".....yyyyyy.....",
        "...PPPPPPPppp...",
        "...pwwwww43p....",
        ".....3ww43......",
    ],
    body: ["...PPPPPPpppp...", "..PPPPpPPppppp..", "..fPyyyyyyytp...", "...PPPPPPPppp..."],
    legs: [BACK_STAND, BACK_STEP_A, BACK_PASS, BACK_STEP_B, BACK_PASS, BACK_BRACE],
    trail: 0,
    shoulder: (12, 8),
    fire_front: true,
    grips: [
        [
            grip(13, 14, 13, 9, 13, 5, true),
            grip(13, 12, 13, 7, 13, 4, true),
            grip(14, 13, 13, 9, 12, 3, true),
            grip(14, 13, 13, 9, 12, 4, true),
        ],
        [
            grip(13, 12, 13, 12, 13, 12, true),
            grip(13, 8, 13, 8, 13, 8, true),
            grip(13, 9, 13, 9, 12, 4, true),
            grip(13, 9, 13, 9, 12, 5, true),
        ],
        [
            grip(13, 13, 13, 10, 13, 5, true),
            grip(13, 9, 13, 6, 13, 2, true),
            grip(14, 13, 13, 9, 12, 4, true),
            grip(14, 13, 13, 9, 12, 5, true),
        ],
    ],
};

/// Three-quarters away and to the left: the hat's tip flopped down to the
/// right, a glimpse of cheek on the left, the free hand near, the staff
/// hand on the far side, half hidden.
const NORTH_WEST: Side = Side {
    head: [
        ".......PPp......",
        "......PPPPp.....",
        ".....PPPPPpp....",
        ".....yyyyyyp....",
        "...PPPPPPPPpp...",
        ".....fwwww43p...",
        "......www43.....",
    ],
    body: ["...PPPPPPpppp...", "..PPPPPPPppppp..", "..fPyyyyyyytp...", "...PPPPPPPppp..."],
    legs: [BACK_STAND, BACK_STEP_A, BACK_PASS, BACK_STEP_B, BACK_PASS, BACK_BRACE],
    trail: 1,
    shoulder: (11, 8),
    fire_front: false,
    grips: [
        [
            grip(13, 14, 13, 9, 13, 5, false),
            grip(13, 12, 13, 7, 13, 4, false),
            grip(13, 12, 12, 8, 4, 4, false),
            grip(13, 12, 12, 8, 5, 4, false),
        ],
        [
            grip(13, 12, 13, 12, 13, 12, false),
            grip(13, 8, 13, 8, 13, 8, false),
            grip(12, 9, 12, 9, 3, 4, false),
            grip(12, 9, 12, 9, 4, 4, false),
        ],
        [
            grip(13, 13, 13, 10, 13, 5, false),
            grip(13, 9, 13, 6, 13, 2, false),
            grip(13, 12, 11, 9, 3, 5, false),
            grip(13, 12, 11, 9, 4, 6, false),
        ],
    ],
};

/// Side on, facing left: the hat's tip flopping back to the right, the
/// face to the left, the free hand hanging near, the staff on the far
/// side, half hidden.
const WEST: Side = Side {
    head: [
        "...........Pp...",
        "........PPPp....",
        "......PPPPp.....",
        ".....yyyyyy.....",
        "...PPPPPPPPpp...",
        "...pffoffww.....",
        "....wwwwww4.....",
    ],
    body: ["....wwww4PPp....", "....w4PPPPpp....", "....PyyPyyyp....", "....PPPfPppp...."],
    legs: [
        ["....PPPPPPppp...", "...PPPPPPpppp...", "......BBbk......"],
        ["....PPPPPPppp...", "..PPPPPPPppppp..", "...BBb.....kk..."],
        ["....PPPPPPppp...", "...PPPPPPpppp...", ".......BBbk....."],
        ["....PPPPPPppp...", "..PPPPPPPppppp..", "...kkk....BBb..."],
        ["....PPPPPPppp...", "...PPPPPPpppp...", ".......BBbk....."],
        ["....PPPPPPppp...", "..PPPPPPPPpppp..", "..BBb.......kk.."],
    ],
    trail: 1,
    shoulder: (8, 8),
    fire_front: true,
    grips: [
        [
            grip(2, 14, 2, 9, 2, 5, false),
            grip(2, 12, 2, 7, 2, 4, false),
            grip(9, 10, 6, 10, 3, 10, false),
            grip(9, 11, 6, 11, 3, 11, false),
        ],
        [
            grip(2, 12, 2, 12, 2, 12, false),
            grip(2, 7, 2, 7, 2, 7, false),
            grip(3, 10, 3, 10, 2, 9, false),
            grip(3, 10, 3, 10, 2, 9, false),
        ],
        [
            grip(2, 13, 2, 10, 2, 5, false),
            grip(1, 9, 3, 6, 4, 2, false),
            grip(6, 8, 4, 10, 3, 12, false),
            grip(6, 9, 4, 11, 2, 13, false),
        ],
    ],
};

/// Three-quarters toward the camera and to the left: the face turned left,
/// the hat's tip leaning back to the right, the free hand near, the staff
/// hand on the far side, behind him.
const SOUTH_WEST: Side = Side {
    head: [
        ".........Pp.....",
        ".......PPp......",
        "......PPPp......",
        ".....yyyyyy.....",
        "...PPPPPPPppp...",
        "...pfofoffwwp...",
        "...wwwwwww4.....",
    ],
    body: ["...Pwwwww4Ppp...", "..PPPPww43pppp..", "..PPyyyyyyytpf..", "...PPPPyPPppp..."],
    legs: [FRONT_STAND, FRONT_STEP_A, FRONT_PASS, FRONT_STEP_B, FRONT_PASS, FRONT_BRACE],
    trail: 1,
    shoulder: (3, 8),
    fire_front: true,
    grips: [
        [
            grip(2, 14, 2, 9, 2, 5, false),
            grip(2, 12, 2, 7, 2, 4, false),
            grip(6, 6, 4, 9, 3, 12, false),
            grip(6, 7, 4, 10, 3, 12, false),
        ],
        [
            grip(2, 12, 2, 12, 2, 12, false),
            grip(2, 9, 2, 9, 2, 9, false),
            grip(3, 11, 3, 11, 2, 13, false),
            grip(3, 11, 3, 11, 2, 13, false),
        ],
        [
            grip(2, 13, 2, 10, 2, 5, false),
            grip(2, 9, 2, 6, 2, 2, false),
            grip(6, 7, 4, 9, 2, 12, false),
            grip(6, 8, 4, 10, 2, 13, false),
        ],
    ],
};

/// The eight facings in [`crate::FACINGS`] order.
const SIDES: [&Side; 8] = [&SOUTH, &SOUTH_EAST, &EAST, &NORTH_EAST, &NORTH, &NORTH_WEST, &WEST, &SOUTH_WEST];

/// How a fire burns at one moment of a frame.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fire {
    /// A small flame licking up, in one of two flickers.
    Rest(usize),
    /// Gathering: a bright orb.
    Gather,
    /// The cast's flare.
    Flare,
    /// Dying embers.
    Embers,
}

/// A small glyph drawn centred on `at`: `.` is left as it is.
fn glyph(canvas: &mut Canvas, at: (i32, i32), rows: &[&str]) {
    let art = art(rows);
    let (w, h) = (art.width() as i32, art.height() as i32);
    canvas.blit(&art, at.0 - w / 2, at.1 - h / 2);
}

/// A small flame standing on `at`.
fn flame(canvas: &mut Canvas, at: (i32, i32), flicker: usize) {
    let rows: &[&str] =
        if flicker.is_multiple_of(2) { &["..O", ".Oy", "OYy", ".y."] } else { &["O..", "yO.", "yYO", ".y."] };
    glyph(canvas, (at.0, at.1 - 2), rows);
}

/// Fire centred on `at`.
fn fire(canvas: &mut Canvas, at: (i32, i32), fire: Fire) {
    match fire {
        Fire::Rest(flicker) => flame(canvas, at, flicker),
        Fire::Gather => glyph(canvas, at, &["O...O", "..y..", ".yYy.", "..y..", "O...O"]),
        Fire::Flare => glyph(canvas, at, &[".OOO.", "OyyyO", "OyYyO", "OyyyO", ".OOO."]),
        Fire::Embers => glyph(canvas, at, &["y...O", ".O...", "..yO.", ".OYy.", "..O.."]),
    }
}

/// The pixels of a straight line from `a` to `b`, both ends included.
fn line(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs());
    (0..=steps)
        .map(|i| {
            let t = if steps == 0 { 0.0 } else { i as f32 / steps as f32 };
            (a.0 + ((b.0 - a.0) as f32 * t).round() as i32, a.1 + ((b.1 - a.1) as f32 * t).round() as i32)
        })
        .collect()
}

/// The arm, from `shoulder` to the hand: a sleeve and a bare hand, in
/// `wear`'s colours (a violet sleeve in his own look).
fn draw_hand(canvas: &mut Canvas, wear: &Wear, shoulder: (i32, i32), hand: (i32, i32)) {
    let path = line(shoulder, hand);
    for &(x, y) in &path[1..path.len().saturating_sub(1)] {
        canvas.set(x, y, wear.sleeve);
    }
    canvas.set(hand.0, hand.1, wear.hand);
}

/// Draws what he holds in `grip` (with the arm from `shoulder`) and its
/// fire: the arm and weapon on `held`, the fire on `blaze`.
fn draw_arm(
    held: &mut Canvas,
    blaze: &mut Canvas,
    wear: &Wear,
    arm: Arm,
    shoulder: (i32, i32),
    grip: Grip,
    burn: Fire,
) {
    match arm {
        Arm::Staff => {
            // A long ash staff, dark at its foot, with gold claws holding
            // the ember at its head.
            let shaft = line(grip.butt, grip.tip);
            for (i, &(x, y)) in shaft.iter().enumerate() {
                held.set(x, y, if i == 0 { BARK_DARK } else { BARK });
            }
            held.set(grip.tip.0, grip.tip.1, GOLD);
            draw_hand(held, wear, shoulder, grip.hand);
            match burn {
                Fire::Rest(_) | Fire::Gather => {
                    let at = if burn == Fire::Gather { (grip.tip.0, grip.tip.1 - 1) } else { grip.tip };
                    fire(blaze, at, burn);
                }
                _ => fire(blaze, grip.tip, burn),
            }
        }
        Arm::Rod => {
            // A short dark rod crowned with a cracked meteor rock, its
            // cracks glowing.
            for &(x, y) in &line(grip.butt, grip.tip) {
                held.set(x, y, BARK_DARK);
            }
            draw_hand(held, wear, shoulder, grip.hand);
            let (x, y) = grip.tip;
            let hot = !matches!(burn, Fire::Rest(_));
            glyph(held, (x, y), &[".2O", "2yO", "O21"]);
            if hot {
                held.set(x, y, CREAM);
                held.set(x - 1, y, GOLD);
                held.set(x, y + 1, GOLD);
            }
            match burn {
                Fire::Flare => fire(blaze, (x, y), Fire::Flare),
                Fire::Embers => fire(blaze, (x, y - 1), Fire::Embers),
                Fire::Gather => {
                    for (dx, dy) in [(-2, 0), (2, 0), (0, -2)] {
                        blaze.set(x + dx, y + dy, GOLD);
                    }
                }
                Fire::Rest(_) => {}
            }
        }
        Arm::Tome => {
            // An open red tome resting on his palm, its pages lit.
            draw_hand(held, wear, shoulder, grip.hand);
            let (x, y) = grip.hand;
            glyph(held, (x, y - 1), &["wSw", "rrm", "..."]);
            match burn {
                Fire::Rest(_) | Fire::Gather => {
                    let at = if burn == Fire::Gather { (x, y - 4) } else { (x, y - 2) };
                    fire(blaze, at, burn);
                }
                Fire::Flare => {
                    // A jet from the pages to where it bursts.
                    for &(jx, jy) in &line((x, y - 2), grip.tip) {
                        blaze.set(jx, jy, GOLD);
                    }
                    fire(blaze, grip.tip, Fire::Flare);
                    blaze.set(x, y - 2, CREAM);
                }
                Fire::Embers => fire(blaze, grip.tip, Fire::Embers),
            }
        }
    }
}

/// Cloth that hangs free and moves as he does: a mantle, ribbons, a
/// headdress's streamers.
struct Cloth {
    /// The cloth alone, from frame row 1 down.
    rows: &'static [&'static str],
    /// Drawn over the robe (seen from behind) rather than behind it.
    front: bool,
    /// Hangs from the head, so it bobs with it.
    head: bool,
    /// How far the hem follows the billow: 1 for free cloth.
    give: f32,
}

/// What he wears seen from one side: the head (frame rows 1 to 7), the
/// robe's body with the free hand (frame rows 8 to 11), and the cloth.
#[derive(Clone, Copy)]
struct Dress {
    head: [&'static str; 7],
    body: [&'static str; 4],
    /// How many of the head's top rows are a soft tip that sways (two for
    /// his own floppy hat, none for stiff headgear).
    tip: usize,
    cloths: &'static [Cloth],
}

/// A whole look: his own, or an outfit (see [`Outfit`]).
struct Wear {
    /// Colours the look's art uses beyond the shared palette.
    key: &'static [(char, Rgba)],
    /// The look from each facing; `None` for his own (drawn in [`SIDES`]).
    dresses: Option<[Dress; 8]>,
    /// The staff arm's sleeve and hand.
    sleeve: Rgba,
    hand: Rgba,
    /// Recolours for the hem and feet (drawn in violet, plum and browns).
    legs: &'static [(Rgba, Rgba)],
}

impl Wear {
    fn dress(&self, side: usize) -> Dress {
        match &self.dresses {
            Some(dresses) => dresses[side],
            None => Dress { head: SIDES[side].head, body: SIDES[side].body, tip: 2, cloths: &[] },
        }
    }
}

/// His own look.
const OWN: Wear = Wear { key: &[], dresses: None, sleeve: VIOLET, hand: SKIN, legs: &[] };

fn wear(outfit: Option<Outfit>) -> &'static Wear {
    match outfit {
        None => &OWN,
        Some(Outfit::StormKam) => &outfits::STORM_KAM,
        Some(Outfit::Starweaver) => &outfits::STARWEAVER,
        Some(other) => unreachable!("{other:?} is not Odhan's"),
    }
}

/// How the cloth hangs in one frame: its hem moved `sway` pixels sideways,
/// raised `lift` pixels, and spread `flare` pixels to each side.
#[derive(Clone, Copy, Default)]
struct Billow {
    sway: i32,
    lift: i32,
    flare: i32,
}

const REST: Billow = Billow { sway: 0, lift: 0, flare: 0 };

/// The cloth bent by `billow`: each row moves in proportion to how far
/// down the cloth it hangs, so where it is tied stays put and the hem moves
/// most. `give` scales how far the hem follows.
fn billowed(cloth: &Canvas, billow: Billow, give: f32) -> Canvas {
    let rows: Vec<i32> = (0..cloth.height() as i32)
        .filter(|&y| (0..cloth.width() as i32).any(|x| cloth.get(x, y)[3] > 0))
        .collect();
    let (Some(&top), Some(&bottom)) = (rows.first(), rows.last()) else { return cloth.clone() };
    let span = (bottom - top).max(1) as f32;
    let (left, right) = (0..cloth.width() as i32)
        .filter(|&x| rows.iter().any(|&y| cloth.get(x, y)[3] > 0))
        .fold((i32::MAX, i32::MIN), |(l, r), x| (l.min(x), r.max(x)));
    let centre = (left + right) as f32 / 2.0;
    let mut out = Canvas::new(cloth.width(), cloth.height());
    for &y in &rows {
        let t = (y - top) as f32 / span * give;
        let dx = (billow.sway as f32 * t).round() as i32;
        let dy = -((billow.lift as f32 * t).round() as i32);
        let stretch = 1.0 + 2.0 * billow.flare as f32 * t / (right - left + 1) as f32;
        let xs: Vec<i32> = (0..cloth.width() as i32).filter(|&x| cloth.get(x, y)[3] > 0).collect();
        let (lo, hi) = (xs[0], xs[xs.len() - 1]);
        let to = |x: i32| (centre + (x as f32 - centre) * stretch).round() as i32;
        for x in to(lo)..=to(hi) {
            // The source pixel this one is stretched from.
            let from = (centre + (x as f32 - centre) / stretch).round() as i32;
            let color = cloth.get(from.clamp(lo, hi), y);
            if color[3] > 0 {
                out.set(x + dx, y + dy, color);
            }
        }
    }
    out
}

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

/// One moment of a frame: the feet, how far he sinks, how far the hat's
/// tip swings, how the cloth hangs, what he holds and how its fire burns.
#[derive(Clone, Copy)]
struct Pose<'a> {
    legs: &'a [&'static str; 3],
    bob: Bob,
    sway: i32,
    billow: Billow,
    grip: Grip,
    burn: Fire,
}

/// One frame of facing `i` in `wear`: the hem and feet, and over them the
/// robe and head lowered by `bob`, the hat's tip swung `sway` pixels, the
/// cloth bent by `billow` and what he holds in `grip`.
fn frame(i: usize, wear: &Wear, arm: Arm, pose: Pose) -> Canvas {
    let side = SIDES[i];
    let dress = wear.dress(i);
    let Pose { legs, bob, sway, billow, grip, burn } = pose;
    let dip = bob.body;
    let mut held = Canvas::new(16, 16);
    let mut blaze = Canvas::new(16, 16);
    draw_arm(&mut held, &mut blaze, wear, arm, side.shoulder, grip, burn);
    let cloths: Vec<(&Cloth, Canvas)> = dress
        .cloths
        .iter()
        .map(|cloth| {
            let mut canvas = Canvas::new(16, 16);
            canvas.blit(&art_keyed(cloth.rows, wear.key), 0, 1);
            (cloth, billowed(&canvas, billow, cloth.give))
        })
        .collect();

    // The head bobs on its own over the shoulders; the hat's soft tip (its
    // top row, and the next with a wide swing) sways.
    let tip = dress.tip;
    let mut head = Canvas::new(16, 16);
    head.blit(&art_keyed(&dress.head[tip..], wear.key), 0, 1 + tip as i32);
    if tip >= 2 {
        head.blit(&art_keyed(&dress.head[1..2], wear.key), sway / 2, 2);
    }
    if tip >= 1 {
        head.blit(&art_keyed(&dress.head[..1], wear.key), sway, 1);
    }
    let mut body = Canvas::new(16, 16);
    body.blit(&super::hero::chest(&art_keyed(&dress.body, wear.key), bob.chest), 0, 0);
    body.blit(&head, 0, bob.head);

    let mut out = Canvas::new(16, 16);
    let cloth_layer = |out: &mut Canvas, front: bool| {
        for (cloth, canvas) in cloths.iter().filter(|(cloth, _)| cloth.front == front) {
            out.blit(canvas, 0, dip + if cloth.head { bob.head } else { 0 });
        }
    };
    if !grip.front {
        out.blit(&held, 0, dip);
    }
    if !side.fire_front {
        out.blit(&blaze, 0, dip);
    }
    cloth_layer(&mut out, false);
    out.blit(&art(legs).swapped(wear.legs), 0, 12);
    out.blit(&body, 0, dip);
    cloth_layer(&mut out, true);
    if grip.front {
        out.blit(&held, 0, dip);
    }
    if side.fire_front {
        out.blit(&blaze, 0, dip);
    }
    for x in 0..16 {
        out.set(x, 15, CLEAR);
    }
    out.outlined(OUTLINE)
}

fn weapon_index(arm: Arm) -> usize {
    match arm {
        Arm::Staff => 0,
        Arm::Tome => 1,
        Arm::Rod => 2,
    }
}

/// How the cloth hangs while he walks: swinging to the side away from the
/// leading foot at each footfall, and lifted and trailing behind him as his
/// feet pass.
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
/// the cloth stirring after them, and settling again, the flame
/// flickering. The head and
/// the hands keep still, so the eyes never leave their place.
pub fn idle(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let held = side.grips[weapon_index(arm)][0];
            let stir = Billow { sway: if side.trail == 0 { 1 } else { side.trail }, ..REST };
            (0..4).map(move |f| {
                let (bob, billow) = [(UP, REST), (INHALE, REST), (INHALE, stir), (UP, stir)][f];
                let pose =
                    Pose { legs: &side.legs[0], bob, sway: 0, billow, grip: held, burn: Fire::Rest(f) };
                frame(i, wear, arm, pose)
            })
        })
        .collect()
}

/// Walk, four frames a facing: contact, pass, contact with the other
/// foot, pass, the head jolting down a pixel at each footfall and the
/// hat's tip and the cloth trailing behind him as his feet pass.
pub fn walk(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let held = side.grips[weapon_index(arm)][0];
            let sways = if side.trail == 0 { [1, 0, -1, 0] } else { [0, side.trail, 0, side.trail] };
            let billows = walk_billows(side);
            (0..4).map(move |f| {
                let bob = if f % 2 == 0 { JOLT } else { UP };
                let pose = Pose {
                    legs: &side.legs[1 + f],
                    bob,
                    sway: sways[f],
                    billow: billows[f],
                    grip: held,
                    burn: Fire::Rest(f),
                };
                frame(i, wear, arm, pose)
            })
        })
        .collect()
}

/// Strike, three frames a facing, played once through: the wind-up (the
/// fire gathering), the cast (the fire flaring at what he aims at) and the
/// follow-through (its embers), over a braced stance, the hat's tip and
/// the cloth flung back by the blast.
pub fn strike(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let wear = wear(outfit);
    (0..SIDES.len())
        .flat_map(|i| {
            let side = SIDES[i];
            let grips = side.grips[weapon_index(arm)];
            let flung = if side.trail == 0 { 1 } else { 2 * side.trail };
            let blown = if side.trail == 0 {
                Billow { sway: 0, lift: 1, flare: 1 }
            } else {
                Billow { sway: 2 * side.trail, lift: 1, flare: 0 }
            };
            let settling = Billow { sway: side.trail, ..REST };
            let pose = |legs, bob, sway, billow, grip, burn| Pose { legs, bob, sway, billow, grip, burn };
            [
                frame(i, wear, arm, pose(&side.legs[0], UP, 0, REST, grips[1], Fire::Gather)),
                frame(i, wear, arm, pose(&side.legs[5], DOWN, flung, blown, grips[2], Fire::Flare)),
                frame(i, wear, arm, pose(&side.legs[5], DOWN, side.trail, settling, grips[3], Fire::Embers)),
            ]
        })
        .collect()
}

/// `grip` moved `by` pixels across and behind him.
fn under(grip: Grip, by: i32) -> Grip {
    let across = |(x, y): (i32, i32)| (x + by, y);
    Grip { butt: across(grip.butt), hand: across(grip.hand), tip: across(grip.tip), front: false }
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
            let grip = side.grips[weapon_index(arm)][0];
            let pose = |legs: usize, bob, sway: i32, billow, burn| {
                let legs = &side.legs[legs];
                frame(i, wear, arm, Pose { legs, bob, sway: sway * side.trail, billow, grip, burn })
            };
            super::deeds::Poses {
                ready: pose(0, DOWN, 1, blown(1), Fire::Rest(0)),
                stride: pose(5, DOWN, 2, blown(3), Fire::Rest(1)),
                reel: pose(5, UP, -1, blown(-2), Fire::Rest(2)),
                // His fire goes out as he does.
                limp: pose(0, UP, 0, REST, Fire::Embers),
                // What he held lies under him, not across his face.
                down: frame(
                    i,
                    wear,
                    arm,
                    Pose {
                        legs: &side.legs[0],
                        bob: UP,
                        sway: 0,
                        billow: REST,
                        grip: under(grip, 4 * side.trail),
                        burn: Fire::Embers,
                    },
                ),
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
            for row in side.head.iter().chain(&side.body).chain(side.legs.iter().flatten()) {
                assert_eq!(row.chars().count(), 16, "{row:?}");
            }
        }
        for wear in outfits::ALL {
            for dress in wear.dresses.expect("an outfit is drawn from every side") {
                let cloth = dress.cloths.iter().flat_map(|cloth| cloth.rows);
                for row in dress.head.iter().chain(&dress.body).chain(cloth) {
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
                let cloth = dress.cloths.iter().flat_map(|cloth| cloth.rows);
                for row in dress.head.iter().chain(&dress.body).chain(cloth) {
                    let canvas = art_keyed(&[row], wear.key);
                    let drawn = (0..16).filter(|&x| canvas.get(x, 0)[3] > 0).count();
                    let marked = row.chars().filter(|&c| c != '.').count();
                    assert_eq!(drawn, marked, "{row:?}");
                }
            }
        }
    }

    /// An outfit's cloth moves as he walks, from every side.
    #[test]
    fn outfit_cloth_sways_on_the_walk() {
        for outfit in [Outfit::StormKam, Outfit::Starweaver] {
            let wear = wear(Some(outfit));
            for (i, side) in SIDES.iter().enumerate() {
                let pose = Pose {
                    legs: &side.legs[1],
                    bob: UP,
                    sway: 0,
                    billow: REST,
                    grip: side.grips[0][0],
                    burn: Fire::Rest(0),
                };
                let still = frame(i, wear, Arm::Staff, pose);
                let swayed = frame(i, wear, Arm::Staff, Pose { billow: walk_billows(side)[1], ..pose });
                assert_ne!(still.into_rgba(), swayed.into_rgba(), "{outfit:?} facing {i} doesn't sway");
            }
        }
    }

    /// An outfit never wears the ground's greens, which melt into the grass.
    #[test]
    fn outfits_wear_no_ground_green() {
        use crate::palette::{GRASS, GRASS_SHADE, GREEN, GREEN_DEEP, LIME};
        for outfit in [Outfit::StormKam, Outfit::Starweaver] {
            for arm in [Arm::Staff, Arm::Tome, Arm::Rod] {
                for canvas in idle(arm, Some(outfit)).into_iter().chain(walk(arm, Some(outfit))) {
                    for y in 0..16 {
                        for x in 0..16 {
                            let color = canvas.get(x, y);
                            assert!(
                                ![GREEN_DEEP, GREEN, GRASS_SHADE, GRASS, LIME].contains(&color),
                                "{outfit:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// The violet and plum a dye recolours are his hat and robe alone:
    /// nothing he holds, and no fire, is drawn in them.
    #[test]
    fn only_the_hat_and_robe_are_violet() {
        for arm in [Arm::Staff, Arm::Tome, Arm::Rod] {
            for side in SIDES {
                for grip in side.grips[weapon_index(arm)] {
                    for burn in [Fire::Rest(0), Fire::Gather, Fire::Flare, Fire::Embers] {
                        let (mut held, mut blaze) = (Canvas::new(16, 16), Canvas::new(16, 16));
                        draw_arm(&mut held, &mut blaze, &OWN, arm, (-9, -9), grip, burn);
                        for y in 0..16 {
                            for x in 0..16 {
                                assert_ne!(blaze.get(x, y), VIOLET);
                                assert_ne!(held.get(x, y), crate::palette::PLUM);
                            }
                        }
                    }
                }
            }
        }
    }
}
