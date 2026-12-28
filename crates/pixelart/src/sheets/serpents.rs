//! The great serpents, sculpted once and drawn from every side
//! ([`crate::sculpt`]) as the elder dragons are ([`super::dragons`]): Yedra,
//! Sazkara's Hydra (#194), with the heads it fights with and what is left of
//! one once it is cut; and Sahrak, Kumsar's Sand serpent (#193).
//!
//! Measures are in pixels.

use super::companion::{Age, BREATH, FLIGHT, Figure, creature};
use crate::canvas::{Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, BLUE, COAL, CORAL, CREAM, GOLD, GREEN, GREEN_DEEP, MAROON, NAVY, ORANGE, RED, SAND,
    SAND_LIGHT, SKY, STONE_DARK, TAN, VENOM, WHITE,
};
use crate::sculpt::{Point, Ramp, between};

const fn sized(size: u32) -> Age {
    Age { size, scale: 1.0, head: 1.0, neck: 0.0, wing: 1.0 }
}

const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The eight points round a circle.
const ROUND: [(f32, f32); 8] =
    [(1.0, 0.0), (D, D), (0.0, 1.0), (-D, D), (-1.0, 0.0), (-D, -D), (0.0, -1.0), (D, -D)];

const SCALES: Ramp = [NAVY, BLUE, SKY];
const PALE: Ramp = [SAND, SAND_LIGHT, CREAM];

/// A flat round of `color` on the ground at `middle`, `r` pixels round.
fn pool(f: &mut Figure, middle: Point, r: f32, color: Rgba) {
    for (i, (x, y)) in ROUND.into_iter().enumerate() {
        let (a, b) = ROUND[(i + 1) % 8];
        let [mx, my, mz] = middle;
        f.fin([middle, [mx + x * r, my + y * r, mz], [mx + a * r, my + b * r, mz]], [color; 2]);
    }
}

/// The Hydra's body: a great mound of deep blue scales rising out of black
/// water, a ridge of venom-bright spines along its back to a tail, a pale
/// breast at the waterline and three thick necks arching up from it and down
/// into the water ahead, to come up again where its heads sway. It heaves as
/// it wades, and the ripples round it spread.
pub fn hydra_body() -> Vec<Canvas> {
    creature(sized(32), 8.6, FLIGHT, |f, _, pose| {
        f.lift = 0.0;
        let (sway, late) = (pose.swing, pose.late);
        pool(f, [0.0, 0.0, -0.6], 13.4 + sway * 0.7, GREEN_DEEP);
        pool(f, [0.0, 0.0, -0.4], 12.2 + sway * 0.7, GREEN);
        pool(f, [0.0, 0.0, -0.2], 11.2 + late * 0.7, COAL);
        let heave = late * 0.6;
        // The tail, breaking the water behind.
        f.chain(
            &[([-6.0, 0.0, 3.0], 3.4), ([-9.4, sway * 1.4, 1.4], 2.2), ([-12.0, sway * 2.4, 3.6], 0.9)],
            SCALES,
        );
        f.chain(&[([-3.4, 0.0, 4.4 + heave], 6.2), ([1.6, 0.0, 4.8 + heave], 6.6)], SCALES);
        f.chain(&[([4.4, -1.8, 3.0 + heave], 4.6), ([4.4, 1.8, 3.0 + heave], 4.6)], PALE);
        for z in [1.6, 3.6] {
            f.line([9.1, -3.4, z + heave], [9.1, 3.4, z + heave], TAN);
        }
        // Scales down its flanks.
        for side in [-1.0, 1.0] {
            for (x, z) in [(-6.6, 4.6), (-3.8, 6.4), (-1.0, 4.4), (1.6, 7.0), (-4.6, 2.4)] {
                f.dot([x, side * 6.4, z + heave], NAVY);
            }
        }
        for (x, z, tall) in [(-9.0, 5.2, 2.2), (-6.4, 9.2, 2.6), (-3.2, 10.6, 3.2), (0.0, 11.4, 2.8)] {
            let foot = [x, 0.0, z + heave];
            f.fin(
                [
                    [x + 1.4, 0.0, z + heave - 0.6],
                    [x - 1.4, 0.0, z + heave + tall],
                    [x - 1.4, 0.0, z + heave - 0.6],
                ],
                [VENOM; 2],
            );
            f.dot(foot, VENOM);
        }
        // The necks.
        for (i, side) in [0.0, -1.0, 1.0].into_iter().enumerate() {
            let bend = [sway, late, -late][i] * 0.8;
            let neck = if side == 0.0 {
                [
                    ([-1.0, 0.0, 9.0 + heave], 2.8),
                    ([0.6, bend * 0.5, 17.0], 2.3),
                    ([4.4, bend, 20.4], 2.1),
                    ([8.6, bend, 17.0], 1.9),
                    ([10.8, bend * 0.6, 9.0], 1.7),
                    ([11.2, 0.0, -0.4], 1.5),
                ]
            } else {
                [
                    ([-2.0, side * 3.4, 7.6 + heave], 2.8),
                    ([-2.4, side * 6.6 + bend * 0.5, 13.6], 2.2),
                    ([0.4, side * 9.4 + bend, 17.0], 2.0),
                    ([4.2, side * 10.8 + bend, 13.6], 1.8),
                    ([6.0, side * 11.2 + bend * 0.6, 7.0], 1.6),
                    ([6.4, side * 11.2, -0.4], 1.4),
                ]
            };
            f.chain(&neck, SCALES);
            for pair in neck.windows(2) {
                // Venom spines down the outer curve.
                let [x, y, z] = between(pair[0].0, pair[1].0, 0.5);
                let back = minus_way(pair[0].0, pair[1].0);
                f.dot([x + back[0] * pair[0].1, y, z + back[1] * pair[0].1], VENOM);
            }
            let [x, y, _] = neck[5].0;
            f.ball([x, y, -0.4], 1.7, [GREEN_DEEP, GREEN_DEEP, GREEN]);
        }
    })
}

/// The way out of the arch of a neck running `from` one joint `to` the next:
/// forward and up.
fn minus_way(from: Point, to: Point) -> [f32; 2] {
    let (x, z) = (to[0] - from[0], to[2] - from[2]);
    let long = (x * x + z * z).sqrt().max(0.1);
    [-z / long, x / long]
}

/// One of the Hydra's heads on its long neck, up out of the water behind it:
/// a blue serpent's head with gold eyes, a venom crest, a pale jaw and a venom
/// drip. It sways; it draws back with its jaws shut before it spits, then
/// gapes on a red maw and fangs.
pub fn hydra_head() -> Vec<Canvas> {
    creature(sized(16), 4.0, FLIGHT + BREATH, |f, frame, pose| {
        let (sway, late) = (pose.swing * 0.5, pose.late * 0.4);
        f.lift = 0.0;
        let reach = pose.thrust * 0.8;
        let head = [1.0 + reach, sway, 6.9 + late + if frame == FLIGHT { 0.6 } else { 0.0 }];
        let [x, y, z] = head;
        f.chain(
            &[
                ([-3.8, 0.0, 0.2], 1.6),
                ([-4.4 + reach * 0.4, sway * 0.4, 3.2], 1.6),
                ([-2.6 + reach * 0.8, sway * 0.8, 5.8], 1.6),
                (head, 1.8),
            ],
            SCALES,
        );
        f.ball(head, 2.8, SCALES);
        let up = if pose.roars { 0.8 } else { 0.0 };
        f.chain(&[([x + 1.0, y, z + up * 0.5], 2.0), ([x + 4.0, y, z - 0.4 + up], 1.3)], SCALES);
        let drop = if pose.roars { 3.0 } else { 1.5 };
        f.chain(&[([x + 0.6, y, z - 1.4], 1.3), ([x + 3.4, y, z - drop], 0.9)], PALE);
        if pose.roars {
            f.chain(&[([x + 1.8, y, z - 0.9], 1.1), ([x + 3.2, y, z - 1.1], 0.8)], [MAROON, RED, RED]);
            for side in [-1.0, 1.0] {
                f.dot([x + 4.6, y + side * 0.8, z - 0.9], WHITE);
            }
        } else {
            f.line([x + 3.8, y + 0.6, z - 2.2], [x + 3.8, y + 0.6, z - 3.4 - late], VENOM);
        }
        for side in [-1.0, 1.0] {
            f.dot([x + 1.9, y + side * 1.8, z + 1.1], GOLD);
            f.dot([x + 1.1, y + side * 2.3, z + 1.1], COAL);
        }
        for (back, tall) in [(0.6, 1.5), (2.0, 1.4)] {
            f.line([x - back, y, z + 2.0], [x - back - 1.2, y, z + 2.0 + tall], VENOM);
        }
    })
}

/// A cut neck out of the water, its end at `top`.
fn cut_neck(f: &mut Figure, end: Ramp) {
    f.lift = 0.0;
    f.chain(&[([0.0, 0.0, 0.6], 3.9), ([0.0, 0.0, 4.6], 3.0)], SCALES);
    f.chain(&[([0.0, 0.0, 5.8], 2.9), ([0.0, 0.0, 6.6], 2.4)], end);
}

/// What is left of a cut head: the blue neck's raw stump, red where it was
/// cut, bleeding down its sides. Unless it is burned shut, a new head grows
/// from it. The same from every side.
pub fn hydra_stump() -> Vec<Canvas> {
    let mut frames = creature(sized(16), 4.0, FLIGHT, |f, frame, pose| {
        cut_neck(f, [MAROON, RED, RED]);
        // It throbs, and drips run down it in turn.
        f.ball([0.4, 0.0, 8.2 + pose.late * 0.4], 1.3 + pose.swing * 0.3, [RED, CORAL, CORAL]);
        for (i, (x, y)) in [(0.8, -0.6), (0.95, 0.4), (0.3, 0.95)].into_iter().enumerate() {
            let run = ((frame + i * 2) % FLIGHT) as f32 * 0.8;
            f.line([x * 3.2, y * 3.2, 5.6], [x * 3.6, y * 3.6, 4.6 - run], RED);
        }
    });
    frames.truncate(FLIGHT);
    frames
}

/// A stump burned shut: charred black and grey, a last ember glowing in the
/// scar. No head grows from it again. The same from every side.
pub fn hydra_scar() -> Vec<Canvas> {
    let mut frames = creature(sized(16), 4.0, 1, |f, _, _| {
        cut_neck(f, [COAL, COAL, STONE_DARK]);
        for (x, y, z) in [(3.1, -1.0, 4.0), (3.0, 1.2, 3.0), (2.0, -2.6, 2.6)] {
            f.line([x, y, 5.4], [x * 1.1, y * 1.1, z], COAL);
        }
        f.dot([2.0, -0.4, 7.8], ORANGE);
        f.dot([1.6, 0.9, 8.0], STONE_DARK);
    });
    frames.truncate(1);
    frames
}

/// The frame past the Sand serpent's strike in which it leaps, clear of
/// the sand.
const LEAP: usize = FLIGHT + BREATH;

/// The Sand serpent, Sahrak: a great cobra reared out of a mound of sand,
/// its body banded gold and black, a dark hood spread wide behind its head over
/// a pale barred throat, and red eyes. It sways as it crawls; it draws back
/// with its hood flared before it spits, then strikes, hissing, jaws open on
/// its fangs; and it leaps from the sand in one long arc.
pub fn sand_serpent() -> Vec<Canvas> {
    creature(sized(32), 7.8, LEAP + 1, |f, frame, pose| {
        f.lift = 0.0;
        if frame == LEAP {
            return leaping(f);
        }
        let (sway, late, reach) = (pose.swing, pose.late, pose.thrust);
        // The sand it lies in, heaped up and rolling.
        for (i, (x, y)) in ROUND.into_iter().enumerate() {
            let heave = [sway, late, -sway, -late][i % 4];
            f.ball([x * 6.2 - 1.0, y * 8.6, 0.4 + heave * 0.4], 2.6 + heave * 0.3, DUNE);
        }
        f.ball([-1.0, 0.0, -0.4], 6.0, DUNE);
        // A coil and the tail's tip breaking the sand behind.
        let coil = [
            ([-1.0, 5.6, 1.4], 2.4),
            ([-5.0, 5.0 + sway * 0.4, 3.4], 2.3),
            ([-7.4, 0.0, 3.8 + late * 0.5], 2.1),
            ([-5.8, -5.4 - sway * 0.4, 2.4], 1.8),
            ([-3.0, -8.4, 2.6 + late * 0.6], 1.2),
            ([-1.6, -9.6, 5.0 + late], 0.6),
        ];
        banded(f, &coil, 0);
        // It rears in an S out of the middle.
        let head = [3.4 + reach * 3.4, sway * 1.9, 19.4 - reach.max(0.0) * 2.4 + reach.min(0.0) * -0.6];
        let neck = [
            ([-1.0, 1.0, 1.4], 3.2),
            ([1.6, sway * 0.4, 6.0], 3.1),
            ([-1.6 + reach, late * 1.0, 11.2], 2.8),
            ([0.0 + reach * 2.4, sway * 1.6, 16.0 - reach.max(0.0) * 1.4], 2.6),
        ];
        banded(f, &neck, 0);
        cobra(f, neck[3].0, head, if reach == 0.0 { late * 0.4 } else { 1.6 }, pose.roars);
    })
}

const DUNE: Ramp = [TAN, SAND, SAND_LIGHT];

/// A body through `joints`, banded gold and black.
fn banded(f: &mut Figure, joints: &[(Point, f32)], first: usize) {
    let mut band = first;
    for pair in joints.windows(2) {
        for step in 0..4 {
            let at = |t: f32| (between(pair[0].0, pair[1].0, t), pair[0].1 + (pair[1].1 - pair[0].1) * t);
            let ramp = if band % 3 == 2 { [COAL, COAL, BARK_DARK] } else { [ORANGE, GOLD, GOLD] };
            f.chain(&[at(step as f32 * 0.25), at(step as f32 * 0.25 + 0.2)], ramp);
            band += 1;
        }
    }
}

/// Its hood spread behind `nape` by `flare`, and its head at `head`.
fn cobra(f: &mut Figure, nape: Point, head: Point, flare: f32, hisses: bool) {
    let [nx, ny, nz] = nape;
    let [x, y, z] = head;
    let wide = 6.4 + flare;
    for side in [-1.0, 1.0] {
        let (top, out) = ([x - 1.6, y + side * 0.8, z + 1.6], [nx - 0.6, ny + side * wide, nz + 1.6]);
        let low = [nx - 0.6, ny + side * 1.6, nz - 5.4];
        let mid = [nx + 0.4, ny, nz];
        let under = [nx - 0.6, ny + side * wide * 0.8, nz - 2.4];
        f.fin([top, out, mid], [BARK_DARK, BARK]);
        f.fin([out, under, mid], [BARK_DARK, BARK]);
        f.fin([under, low, mid], [BARK_DARK, BARK]);
        // The rim, and the eye-spot on it.
        f.line(top, out, BARK_DARK);
        f.line(out, under, BARK_DARK);
        f.line(under, low, BARK_DARK);
        for ahead in [-1.4, 0.8] {
            f.dot([nx + ahead, ny + side * wide * 0.66, nz + 0.6], TAN);
        }
    }
    // The pale throat, barred.
    f.chain(&[([nx + 1.0, ny, nz + 1.0], 2.1), ([nx + 1.3, ny, nz - 4.0], 2.0)], PALE);
    for down in [-0.6, -2.8, -5.0] {
        f.line([nx + 3.3, ny - 1.3, nz + down], [nx + 3.3, ny + 1.3, nz + down], BARK_DARK);
    }
    const HIDE: Ramp = [ORANGE, GOLD, GOLD];
    f.chain(&[(nape, 2.4), (head, 2.4)], HIDE);
    f.ball(head, 2.9, HIDE);
    let up = if hisses { 0.9 } else { 0.0 };
    f.chain(&[([x + 1.0, y, z + up * 0.5], 2.4), ([x + 3.8, y, z - 0.5 + up], 1.6)], HIDE);
    let drop = if hisses { 3.6 } else { 1.7 };
    f.chain(&[([x + 0.6, y, z - 1.4], 1.6), ([x + 3.0, y, z - drop], 1.2)], PALE);
    if hisses {
        f.chain(&[([x + 1.8, y, z - 1.2], 1.4), ([x + 3.2, y, z - 1.5], 1.0)], [MAROON, RED, RED]);
        for side in [-1.0, 1.0] {
            f.line([x + 4.6, y + side, z - 0.8], [x + 4.6, y + side, z - 2.0], WHITE);
            f.line([x + 4.0, y, z - 2.6], [x + 6.4, y + side * 0.9, z - 2.4], RED);
        }
    }
    for side in [-1.0, 1.0] {
        let eye = [x + 2.3, y + side * 2.0, z + 1.1];
        f.dot(eye, RED);
        f.dot([eye[0] - 0.8, eye[1] + side * 0.4, eye[2]], RED);
        f.line([eye[0], eye[1], eye[2] + 1.0], [eye[0] - 1.2, eye[1] + side * 0.5, eye[2] + 1.2], BARK_DARK);
    }
}

/// Clear of the sand, its body one long arc behind its open jaws.
fn leaping(f: &mut Figure) {
    let arc = [
        ([-12.4, 0.0, 1.4], 0.7),
        ([-10.6, 0.0, 6.4], 1.6),
        ([-6.6, 0.0, 11.4], 2.4),
        ([-1.6, 0.0, 14.0], 2.9),
        ([3.0, 0.0, 14.0], 2.8),
    ];
    banded(f, &arc, 1);
    cobra(f, [4.0, 0.0, 13.6], [7.4, 0.0, 12.6], 0.0, true);
    // Sand streaming off it.
    for (x, y, z) in
        [(-9.0, 2.6, 4.0), (-6.0, -3.0, 6.4), (-3.0, 2.8, 8.0), (-11.0, -2.0, 1.6), (0.0, -2.6, 7.0)]
    {
        f.dot([x, y, z], SAND);
        f.dot([x - 0.6, y, z - 2.0], TAN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FACINGS;
    use crate::palette::OUTLINE;

    fn serpents() -> [(&'static str, Vec<Canvas>, usize); 5] {
        [
            ("hydra", hydra_body(), FACINGS * FLIGHT),
            ("head", hydra_head(), FACINGS * (FLIGHT + BREATH)),
            ("stump", hydra_stump(), FLIGHT),
            ("scar", hydra_scar(), 1),
            ("serpent", sand_serpent(), FACINGS * (LEAP + 1)),
        ]
    }

    /// Nothing is cut off at the picture's edge, whichever way it turns.
    #[test]
    fn every_serpent_fits_its_picture() {
        for (name, frames, count) in serpents() {
            assert_eq!(frames.len(), count, "{name}");
            for (i, frame) in frames.iter().enumerate() {
                let last = frame.width() as i32 - 1;
                let cut = (0..=last)
                    .flat_map(|k| [(k, 0), (k, last), (0, k), (last, k)])
                    .find(|&(x, y)| ![[0, 0, 0, 0], OUTLINE].contains(&frame.get(x, y)));
                assert_eq!(cut, None, "{name}: frame {i}");
            }
        }
    }

    /// No two frames of a facing are the same picture: it moves in all of
    /// its cycle, and strikes as it never moves.
    #[test]
    fn every_frame_of_a_serpent_is_its_own() {
        for (name, frames, count) in serpents() {
            let per = if count > FACINGS { count / FACINGS } else { count };
            for (facing, side) in frames.chunks(per).enumerate() {
                for (i, frame) in side.iter().enumerate() {
                    assert!(!side[..i].contains(frame), "{name}: facing {facing}, frame {i}");
                }
            }
        }
    }
}
