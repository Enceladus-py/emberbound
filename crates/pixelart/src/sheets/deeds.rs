//! What a hero does now and then, beside standing, walking and striking:
//! dashing, flinching from a blow and falling. One sheet a look, drawn from
//! all eight sides, twelve frames a side in the order [`crate::Deed`] names.
//!
//! Each hero's own file poses their body, cloth and weapon ([`Poses`]);
//! here those poses are leaned, dropped to their knees and toppled, so every
//! weapon and outfit moves alike. The frames are 24 pixels square, the
//! hero in them as large as ever, so nothing that leans or lies is cut off.

use crate::canvas::{Canvas, Rgba};
use crate::palette::{OUTLINE, SKIN};

/// The side of a frame, and the room it has round a hero's 16 pixels.
const SIDE: i32 = 24;
pub const ROOM: i32 = 4;
/// The row the soles stand on.
const SOLES: i32 = ROOM + 14;
/// The first row of the legs.
const HIPS: i32 = ROOM + 12;
/// The facings seen from the side.
const EAST: usize = 2;
const WEST: usize = 6;
/// The colour of a shut eye: a shadow on the skin.
const LID: Rgba = crate::canvas::rgb(0xb8775c);

/// A hero posed in one facing, as their own file draws them.
pub struct Poses {
    /// Knees bent, about to spring or just landed.
    pub ready: Canvas,
    /// In full stride, the cloth streaming out behind.
    pub stride: Canvas,
    /// Struck: the cloth thrown forward past them.
    pub reel: Canvas,
    /// Upright, the cloth hanging.
    pub limp: Canvas,
    /// The same, to be laid on the ground.
    pub down: Canvas,
}

/// Which way facing `facing` looks across the screen: -1 left, 1 right, 0
/// into or out of it.
fn across(facing: usize) -> i32 {
    [0, 1, 1, 1, 0, -1, -1, -1][facing % crate::FACINGS]
}

/// `pose` in the middle of a frame, without the outline round it.
fn placed(pose: &Canvas) -> Canvas {
    let mut out = Canvas::new(SIDE as u32, SIDE as u32);
    out.blit(pose, ROOM, ROOM);
    let framed = out.clone();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let open =
                [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| framed.get(x + dx, y + dy)[3] == 0);
            if framed.get(x, y) == OUTLINE && open {
                out.set(x, y, crate::canvas::CLEAR);
            }
        }
    }
    out
}

/// Every pixel of a frame taken from where `from` says, as drawn there.
fn moved(canvas: &Canvas, from: impl Fn(i32, i32) -> (i32, i32)) -> Canvas {
    let mut out = Canvas::new(SIDE as u32, SIDE as u32);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (sx, sy) = from(x, y);
            out.set(x, y, canvas.get(sx, sy));
        }
    }
    out
}

/// Leaning: the soles stay, the crown goes `by` pixels to the right.
fn leaned(canvas: &Canvas, by: i32) -> Canvas {
    moved(canvas, |x, y| {
        let up = (SOLES - y).clamp(0, 14) as f32 / 14.0;
        (x - (by as f32 * up).round() as i32, y)
    })
}

/// Sinking at the knees: all above the hips comes down `by` pixels over
/// the legs, whose soles stay.
fn sunk(canvas: &Canvas, by: i32) -> Canvas {
    moved(canvas, |x, y| if y >= HIPS + by.min(2) { (x, y) } else { (x, y - by) })
}

/// Off the ground by `by` pixels.
fn raised(canvas: &Canvas, by: i32) -> Canvas {
    canvas.shifted(0, -by)
}

/// Lying on the ground, the head to the left (`toward` -1) or the right,
/// pressed `flat` pixels flatter by the landing.
fn lying(canvas: &Canvas, toward: i32, flat: i32) -> Canvas {
    let left = canvas.turned_left();
    let turned = if toward < 0 { left } else { left.turned_left().turned_left() };
    let rows: Vec<i32> = (0..SIDE).filter(|&y| (0..SIDE).any(|x| turned.get(x, y)[3] > 0)).collect();
    let (Some(&top), Some(&bottom)) = (rows.first(), rows.last()) else { return turned };
    let deep = bottom - top + 1;
    let height = deep - flat;
    let first = SOLES - height + 1;
    moved(&turned, |x, y| {
        let row = y - first;
        if (0..height).contains(&row) { (x, top + (row * 2 + 1) * deep / (height * 2)) } else { (-1, -1) }
    })
}

/// The eyes shut: each dark pixel of the face with skin beside it.
fn eyes_shut(canvas: &Canvas) -> Canvas {
    let mut out = canvas.clone();
    for y in ROOM..ROOM + 8 {
        for x in ROOM..SIDE - ROOM {
            let beside = [-1, 1].iter().any(|dx| canvas.get(x + dx, y) == SKIN);
            if canvas.get(x, y) == OUTLINE && beside {
                out.set(x, y, LID);
            }
        }
    }
    out
}

/// The deeds of a hero posed as `poses` in each facing, a facing after
/// another.
pub fn frames(poses: &[Poses]) -> Vec<Canvas> {
    (0..poses.len()).flat_map(|facing| facing_frames(facing, poses)).collect()
}

fn facing_frames(facing: usize, all_poses: &[Poses]) -> [Canvas; 12] {
    let poses = &all_poses[facing];
    let ahead = across(facing);
    let [ready, stride, reel, limp] = [&poses.ready, &poses.stride, &poses.reel, &poses.limp].map(placed);
    let shut = eyes_shut(&limp);
    // They fall back, away from where they look; seen from the front or
    // from behind, to one side.
    let back = match facing {
        0 => -1,
        4 => 1,
        _ => -ahead,
    };
    // They land on their back, always seen from the side: a face and a
    // shape to know them by, whichever way they looked.
    let down = eyes_shut(&placed(&all_poses[if back < 0 { EAST } else { WEST }].down));
    // Into the screen or out of it a lean shows as a stoop.
    let stoop = i32::from(ahead == 0);
    let all = [
        // The dash: the spring, two of the stride, and the skid.
        leaned(&sunk(&ready, 1 + stoop), ahead),
        raised(&leaned(&sunk(&stride, stoop), 4 * ahead), 1),
        leaned(&sunk(&stride, 1 + stoop), 3 * ahead),
        leaned(&sunk(&ready, 1), -2 * ahead),
        // The flinch: thrown back off their feet, and catching themselves.
        raised(&leaned(&reel, 3 * back - stoop * back), 1),
        leaned(&sunk(&limp, 1 + stoop), back),
        // The fall: struck, the knees giving, over, down, a last bounce, still.
        raised(&leaned(&reel, 3 * back), 1),
        leaned(&sunk(&shut, 2), 3 * back),
        leaned(&sunk(&shut, 3), 8 * back),
        lying(&down, back, 3),
        raised(&lying(&down, back, 0), 1),
        lying(&down, back, 1),
    ];
    all.map(|frame| frame.outlined(OUTLINE))
}
