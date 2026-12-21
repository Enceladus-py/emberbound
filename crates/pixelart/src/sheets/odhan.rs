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
use crate::canvas::{CLEAR, Canvas};
use crate::palette::{BARK, BARK_DARK, CREAM, GOLD, OUTLINE, SKIN, VIOLET, art};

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

/// The arm, from `shoulder` to the hand: a violet sleeve and a bare hand.
fn draw_hand(canvas: &mut Canvas, shoulder: (i32, i32), hand: (i32, i32)) {
    let path = line(shoulder, hand);
    for &(x, y) in &path[1..path.len().saturating_sub(1)] {
        canvas.set(x, y, VIOLET);
    }
    canvas.set(hand.0, hand.1, SKIN);
}

/// Draws what he holds in `grip` (with the arm from `shoulder`) and its
/// fire: the arm and weapon on `held`, the fire on `blaze`.
fn draw_arm(held: &mut Canvas, blaze: &mut Canvas, arm: Arm, shoulder: (i32, i32), grip: Grip, burn: Fire) {
    match arm {
        Arm::Staff => {
            // A long ash staff, dark at its foot, with gold claws holding
            // the ember at its head.
            let shaft = line(grip.butt, grip.tip);
            for (i, &(x, y)) in shaft.iter().enumerate() {
                held.set(x, y, if i == 0 { BARK_DARK } else { BARK });
            }
            held.set(grip.tip.0, grip.tip.1, GOLD);
            draw_hand(held, shoulder, grip.hand);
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
            draw_hand(held, shoulder, grip.hand);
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
            draw_hand(held, shoulder, grip.hand);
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

/// One frame: the hem and feet, and over them the robe and head lowered by
/// `bob`, the hat's tip swung `sway` pixels, and what he holds in `grip`.
fn frame(side: &Side, arm: Arm, legs: &[&str; 3], bob: Bob, sway: i32, grip: Grip, burn: Fire) -> Canvas {
    let dip = bob.body;
    let mut held = Canvas::new(16, 16);
    let mut blaze = Canvas::new(16, 16);
    draw_arm(&mut held, &mut blaze, arm, side.shoulder, grip, burn);

    // The head bobs on its own over the shoulders; the tip of the hat (its
    // top row, and the next with a wide swing) sways.
    let mut head = Canvas::new(16, 16);
    head.blit(&art(&side.head[2..]), 0, 3);
    head.blit(&art(&side.head[1..2]), sway / 2, 2);
    head.blit(&art(&side.head[..1]), sway, 1);
    let mut body = Canvas::new(16, 16);
    body.blit(&art(&side.body), 0, 8);
    body.blit(&head, 0, bob.head);

    let mut out = Canvas::new(16, 16);
    if !grip.front {
        out.blit(&held, 0, dip);
    }
    if !side.fire_front {
        out.blit(&blaze, 0, dip);
    }
    out.blit(&art(legs), 0, 12);
    out.blit(&body, 0, dip);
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

/// Idle, four frames a facing: standing, then breathing out a pixel lower,
/// each held two frames, the flame flickering.
pub fn idle(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let _ = outfit;
    SIDES
        .iter()
        .flat_map(|side| {
            let held = side.grips[weapon_index(arm)][0];
            (0..4).map(move |i| {
                let bob = if i < 2 { UP } else { DOWN };
                frame(side, arm, &side.legs[0], bob, 0, held, Fire::Rest(i / 2))
            })
        })
        .collect()
}

/// Walk, four frames a facing: contact, pass, contact with the other
/// foot, pass, the head jolting down a pixel at each footfall and the
/// hat's tip trailing behind him as his feet pass.
pub fn walk(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let _ = outfit;
    SIDES
        .iter()
        .flat_map(|side| {
            let held = side.grips[weapon_index(arm)][0];
            let sways = if side.trail == 0 { [1, 0, -1, 0] } else { [0, side.trail, 0, side.trail] };
            (0..4).map(move |i| {
                let bob = if i % 2 == 0 { JOLT } else { UP };
                frame(side, arm, &side.legs[1 + i], bob, sways[i], held, Fire::Rest(i))
            })
        })
        .collect()
}

/// Strike, three frames a facing, played once through: the wind-up (the
/// fire gathering), the cast (the fire flaring at what he aims at) and the
/// follow-through (its embers), over a braced stance, the hat's tip flung
/// back by the blast.
pub fn strike(arm: Arm, outfit: Option<Outfit>) -> Vec<Canvas> {
    let _ = outfit;
    SIDES
        .iter()
        .flat_map(|side| {
            let grips = side.grips[weapon_index(arm)];
            let flung = if side.trail == 0 { 1 } else { 2 * side.trail };
            [
                frame(side, arm, &side.legs[0], UP, 0, grips[1], Fire::Gather),
                frame(side, arm, &side.legs[5], DOWN, flung, grips[2], Fire::Flare),
                frame(side, arm, &side.legs[5], DOWN, side.trail, grips[3], Fire::Embers),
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
            for row in side.head.iter().chain(&side.body).chain(side.legs.iter().flatten()) {
                assert_eq!(row.chars().count(), 16, "{row:?}");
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
                        draw_arm(&mut held, &mut blaze, arm, (-9, -9), grip, burn);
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
