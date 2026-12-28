//! The three elder dragons, and Buzhan's and Kulhan's true forms, sculpted
//! once and drawn from every side ([`crate::sculpt`]) as the dragon friends
//! are ([`super::companion`]), each facing holding the same frames: a cycle
//! of moving, then rearing back and striking.
//!
//! Each has a shape of its own: the Moss Wyrm, wingless, rears out of its
//! coils under a crown of antlers (#269); the Frost Wyrm flies on fans of
//! ice shards over a long coiled tail (#267), and Buzhan's true form is that
//! wyrm grown and crowned; the Ashen Tyrant, wingless and armoured, walks on
//! pillar legs with lava in its cracks (#268); and Kulhan's true form has
//! shed the armour and spread burning wings.
//!
//! Measures are in 48ths of the picture's side.

use super::companion::{Age, Figure, Pose, dragon};
use crate::canvas::{Canvas, Rgba};
use crate::palette::{
    BARK, BLUE, COAL, CREAM, FROST, GOLD, GRASS, GREEN, GREEN_DEEP, ICE, LIME, MAROON, NAVY, ORANGE, OUTLINE,
    RED, SAND, SKY, STONE, STONE_DARK, STONE_LIGHT, TAN, WHITE,
};
use crate::sculpt::{Point, Ramp, between};

/// An elder in a picture `size` pixels a side, drawn `grown` times as big as
/// its measures.
const fn elder(size: u32, grown: f32) -> Age {
    Age { size, scale: size as f32 / 48.0 * grown, head: 1.0, neck: 0.0, wing: 1.0 }
}

/// Both eyes of an elder: a glowing slit under a dark brow, on the front
/// corners of a head `r` round at `head`.
fn glare(f: &mut Figure, [x, y, z]: Point, r: f32, color: Rgba) {
    for side in [-1.0, 1.0] {
        let eye = [x + r * 0.72, y + side * r * 0.6, z + r * 0.25];
        f.line(
            [eye[0] - 0.7, eye[1] + side * 0.6, eye[2] + 1.2],
            [eye[0] + 0.8, eye[1], eye[2] + 0.8],
            OUTLINE,
        );
        f.line(eye, [eye[0] - 0.9, eye[1] + side * 0.7, eye[2] + 0.1], color);
    }
}

/// A flat spike or scale standing on `base`, `wide` along the body and
/// pointing at `tip`.
fn spike(f: &mut Figure, base: Point, tip: Point, wide: f32, colors: [Rgba; 2]) {
    let [x, y, z] = base;
    f.fin([[x + wide * 0.5, y, z], tip, [x - wide * 0.5, y, z]], colors);
}

/// The head of an elder `r` round at `at`: a long muzzle, and a jaw that
/// drops as it roars over a glowing maw. `ramp` is its hide, `jaw` its throat.
fn head(f: &mut Figure, at: Point, r: f32, roars: bool, ramp: Ramp, jaw: Ramp, maw: Rgba) {
    let [x, y, z] = at;
    f.ball(at, r, ramp);
    let nose = [x + r * 1.75, y, z - r * 0.3];
    f.chain(&[([x + r * 0.5, y, z - r * 0.1], r * 0.75), (nose, r * 0.5)], ramp);
    let drop = if roars { 1.25 } else { 0.62 };
    let chin = [x + r * if roars { 1.25 } else { 1.45 }, y, z - r * drop];
    f.chain(&[([x + r * 0.2, y, z - r * 0.55], r * 0.55), (chin, r * 0.34)], jaw);
    if roars {
        for ahead in [0.9, 1.3, 1.6] {
            f.ball([x + r * ahead, y, z - r * 0.72], r * 0.24, [maw; 3]);
        }
        for side in [-1.0, 1.0] {
            f.dot([nose[0] + r * 0.1, y + side * r * 0.3, nose[2] - r * 0.5], WHITE);
        }
    }
    for side in [-1.0, 1.0] {
        f.dot([nose[0] + r * 0.35, y + side * r * 0.25, nose[2] + r * 0.25], OUTLINE);
    }
}

const MOSSY: Ramp = [GREEN_DEEP, GREEN, GRASS];
const BARKED: Ramp = [BARK, TAN, SAND];

/// The Moss Wyrm: a serpent of the deep woods, reared out of its coils.
pub fn moss() -> Vec<Canvas> {
    const D: f32 = 0.707;
    /// Round the coils, from under its breast to the tail.
    const RING: [(f32, f32); 8] =
        [(1.0, 0.0), (D, D), (0.0, 1.0), (-D, D), (-1.0, 0.0), (-D, -D), (0.0, -1.0), (D, -D)];
    dragon(elder(48, 0.95), 8.5, |f, pose| {
        f.lift = 0.0;
        // The coils heave one after the other as it glides.
        let heave = [pose.swing, pose.late, -pose.swing, -pose.late];
        let mut coils: Vec<(Point, f32)> = RING
            .iter()
            .enumerate()
            .map(|(i, (x, y))| ([x * 9.0 - 2.0, y * 9.5, 3.6 + heave[i % 4] * 0.6], 4.4 - i as f32 * 0.16))
            .collect();
        // The tail leaves them, its tip up with a tuft of leaves.
        let tip = [-15.5, -7.0 + pose.late * 1.5, 8.5];
        coils.extend([([-3.0, -13.0, 2.6], 2.6), ([-11.5, -12.0 + pose.swing, 3.0], 1.9), (tip, 0.9)]);
        f.chain(&coils, MOSSY);
        f.ball([tip[0], tip[1], tip[2] + 1.0], 1.7, [GREEN, GRASS, LIME]);
        f.ball([tip[0] - 1.0, tip[1] + 1.0, tip[2] + 2.4], 1.2, [GRASS, LIME, LIME]);
        // Moss in tufts on the coils.
        for (i, (x, y)) in RING.iter().enumerate() {
            f.ball([x * 9.4 - 2.0, y * 9.9, 7.2 + heave[i % 4] * 0.6], 1.7, [GRASS, LIME, LIME]);
        }
        // Rearing: back in an S, then forward to the head.
        let (sway, reach) = (pose.swing * 1.3, pose.thrust);
        let rise = [
            ([-1.0, 0.0, 6.0], 5.2),
            ([-4.0, sway * 0.5, 13.0], 4.9),
            ([-1.5 + reach * 1.5, sway, 20.0], 4.0),
            ([3.5 + reach * 4.0, sway, 25.0 - reach.max(0.0) * 3.0], 3.4),
        ];
        f.chain(&rise, MOSSY);
        for pair in rise.windows(2) {
            for t in [0.15, 0.5, 0.85] {
                let [x, y, z] = between(pair[0].0, pair[1].0, t);
                let r = pair[0].1 + (pair[1].1 - pair[0].1) * t;
                // Scales that catch the light down its flanks.
                for side in [-1.0, 1.0] {
                    f.dot([x - r * 0.1, y + side * r, z + 1.0], LIME);
                    f.dot([x + r * 0.3, y + side * r * 0.95, z - 1.4], GRASS);
                }
                // Bark plates down its front, a mane of leaves down its back.
                f.ball([x + r * 0.42, y, z - 0.6], r * 0.68, BARKED);
                f.line([x + r * 1.08, y - r * 0.4, z - 1.6], [x + r * 1.08, y + r * 0.4, z - 1.6], BARK);
                spike(f, [x - r * 0.7, y, z + 0.4], [x - r - 3.6, y, z + 2.8], 3.4, [GRASS, LIME]);
            }
        }
        let skull = [6.5 + reach * 4.5, sway, 28.0 - reach * 2.6];
        head(f, skull, 4.1, pose.roars, MOSSY, BARKED, LIME);
        glare(f, skull, 4.1, GOLD);
        for side in [-1.0, 1.0] {
            // Antlers, sweeping out and up, three tines on each.
            let root = [skull[0] - 0.8, skull[1] + side * 2.0, skull[2] + 3.2];
            let fork = [root[0] - 2.4, root[1] + side * 3.4, root[2] + 2.6];
            let top = [fork[0] - 0.4, fork[1] + side * 2.8, fork[2] + 4.6];
            f.chain(&[(root, 0.9), (fork, 0.8), (top, 0.5)], [BARK, SAND, CREAM]);
            f.chain(
                &[(fork, 0.6), ([fork[0] + 2.4, fork[1] + side * 0.4, fork[2] + 3.6], 0.5)],
                [BARK, SAND, CREAM],
            );
            let high = between(fork, top, 0.55);
            f.chain(&[(high, 0.6), ([high[0] - 2.4, high[1], high[2] + 2.4], 0.5)], [BARK, SAND, CREAM]);
            // A beard of moss.
            f.ball([skull[0] + 1.8, skull[1] + side * 1.6, skull[2] - 3.8], 1.4, [GRASS, LIME, LIME]);
        }
    })
}

/// The colours of a wyrm of ice.
struct Ice {
    size: u32,
    grown: f32,
    hide: Ramp,
    belly: Ramp,
    shard: [Rgba; 2],
    edge: Rgba,
    eye: Rgba,
    /// Whether it wears the crown of its true form.
    crowned: bool,
}

/// The Frost Wyrm of the woods.
pub fn frost() -> Vec<Canvas> {
    wyrm(&Ice {
        size: 48,
        grown: 1.1,
        hide: [BLUE, SKY, ICE],
        belly: [ICE, FROST, WHITE],
        shard: [SKY, ICE],
        edge: WHITE,
        eye: NAVY,
        crowned: false,
    })
}

/// Buzhan at home: grown, darker, and crowned with ice.
pub fn frost_true() -> Vec<Canvas> {
    wyrm(&Ice {
        size: 64,
        grown: 1.08,
        hide: [NAVY, BLUE, SKY],
        belly: [SKY, ICE, FROST],
        shard: [BLUE, ICE],
        edge: FROST,
        eye: WHITE,
        crowned: true,
    })
}

fn wyrm(ice: &Ice) -> Vec<Canvas> {
    dragon(elder(ice.size, ice.grown), 9.0 * ice.size as f32 / 48.0, |f, pose| {
        f.lift *= 1.5;
        let (sway, reach) = (pose.swing, pose.thrust);
        // The tail, long and coiling behind, a shard at its tip.
        let tip = [-16.0, 5.0 + pose.late * 2.0, 8.0];
        let tail = [
            ([-4.0, 0.0, 8.0], 4.0),
            ([-9.0, -3.0 - sway, 5.0], 3.2),
            ([-14.0, -2.0 - sway * 1.5, 4.0], 2.3),
            ([-16.5, 2.0 + pose.late, 5.0], 1.6),
            (tip, 0.9),
        ];
        f.chain(&tail, ice.hide);
        f.fin(
            [
                [tip[0], tip[1] - 1.2, tip[2]],
                [tip[0] - 0.5, tip[1] + 1.5, tip[2] + 6.0],
                [tip[0], tip[1] + 1.6, tip[2]],
            ],
            ice.shard,
        );
        // The body, its pale breast, and the forelegs held under it.
        f.chain(&[([-4.0, 0.0, 9.0], 5.0), ([2.0, 0.0, 12.0], 5.4)], ice.hide);
        f.chain(&[([0.0, 0.0, 8.5], 4.4), ([4.6, 0.0, 12.5], 4.0)], ice.belly);
        for side in [-1.0, 1.0] {
            let paw = [5.5 + pose.late * side * 0.8, side * 4.6, 4.0];
            f.chain(&[([1.5, side * 4.4, 9.0], 2.0), ([3.0, side * 5.2, 5.8], 1.5), (paw, 1.4)], ice.hide);
            for claw in [-0.9, 0.0, 0.9] {
                f.dot([paw[0] + 1.4, paw[1] + claw, paw[2] - 0.8], ice.edge);
            }
            let heel = [-4.5 - sway * side, side * 4.6, 2.6];
            f.chain(&[([-4.5, side * 4.0, 7.5], 2.4), (heel, 1.5)], ice.hide);
        }
        // Neck and head.
        let skull = [9.0 + reach * 2.2, sway * 0.6, 24.0 - reach.abs() * 1.0 - reach * 1.4];
        let neck = [([3.0, 0.0, 14.5], 3.9), ([4.0 + reach, sway * 0.4, 19.5], 2.9), (skull, 2.7)];
        f.chain(&neck, ice.hide);
        f.ball([5.6 + reach, sway * 0.4, 17.4], 2.3, ice.belly);
        // Icicles down its spine, longest between the wings.
        for (x, z, tall) in [
            (-8.0, 8.6, 3.0),
            (-5.0, 13.0, 4.2),
            (-1.6, 15.8, 5.0),
            (0.6, 19.0, 4.0),
            (2.0 + reach, 22.0, 3.4),
        ] {
            spike(f, [x, 0.0, z], [x - 2.4, 0.0, z + tall], 2.6, ice.shard);
        }
        head(f, skull, 3.8, pose.roars, ice.hide, ice.belly, ice.edge);
        glare(f, skull, 3.8, ice.eye);
        for side in [-1.0, 1.0] {
            let brow = [skull[0] - 1.2, skull[1] + side * 2.2, skull[2] + 2.6];
            f.chain(
                &[(brow, 1.0), ([brow[0] - 4.6, brow[1] + side * 1.8, brow[2] + 3.4], 0.5)],
                [SKY, FROST, WHITE],
            );
        }
        if ice.crowned {
            for (y, tall) in [(-2.4, 3.4), (-1.2, 5.0), (0.0, 6.4), (1.2, 5.0), (2.4, 3.4)] {
                let foot = [skull[0] - 0.4, skull[1] + y, skull[2] + 3.2];
                f.chain(
                    &[(foot, 0.8), ([foot[0] - 1.0, foot[1] * 1.0 + y * 0.6, foot[2] + tall], 0.4)],
                    [ICE, FROST, WHITE],
                );
            }
        }
        // Wings: four shards fanned from each shoulder, the beat in them all.
        let out = 1.0 - pose.beat * pose.beat * 0.25;
        for side in [-1.0, 1.0] {
            let root = [-0.5, side * 4.0, 15.0];
            for (i, (back, wide, up, long)) in [
                (1.0, 3.6, 1.15, 14.0),
                (-3.5, 6.4, 0.6, 16.0),
                (-7.0, 7.0, -0.1, 15.0),
                (-9.0, 5.0, -0.75, 12.0),
            ]
            .into_iter()
            .enumerate()
            {
                let long = if ice.crowned { long * 1.16 } else { long };
                let rise = (up + pose.beat * 0.6) * long * 0.62;

                let tip = [root[0] + back, side * (4.0 + wide * 2.0 * out), root[2] + rise];
                let mid = between(root, tip, 0.5);
                let colors = if i % 2 == 0 { ice.shard } else { [ice.shard[0], ice.edge] };
                f.fin([root, tip, [mid[0] + 1.6, mid[1] - side * 1.4, mid[2] + 1.8]], colors);
                f.fin(
                    [root, tip, [mid[0] - 1.6, mid[1] + side * 1.4, mid[2] - 1.8]],
                    [ice.shard[0], ice.shard[1]],
                );
                f.line(root, tip, ice.edge);
            }
        }
    })
}

/// The Ashen Tyrant: basalt plates, a clubbed tail, horns swept ahead and
/// lava glowing in the cracks of its hide, brighter as it breathes in.
pub fn ashen() -> Vec<Canvas> {
    const HIDE: Ramp = [COAL, STONE_DARK, STONE];
    const PLATE: Ramp = [STONE_DARK, STONE, STONE_LIGHT];
    const HORN: Ramp = [STONE, STONE_LIGHT, CREAM];
    dragon(elder(64, 0.93), 9.0, |f, pose| {
        f.lift = 0.0;
        let hot = pose.roars || pose.swing > 0.5 || pose.thrust < 0.0;
        let crack = if hot { ORANGE } else { RED };
        let heave = pose.late * 0.4;
        // Pillar legs: two by two across, a foot lifted as it passes.
        for (x, side, step) in [(6.5, 1.0, 1.0), (-7.0, 1.0, -1.0), (6.5, -1.0, -1.0), (-7.0, -1.0, 1.0)] {
            let stride = if pose.thrust == 0.0 { pose.swing * step * 2.2 } else { 0.0 };
            let foot = [x + stride, side * 6.8, 2.6 + (pose.late * step).max(0.0) * 1.4];
            f.chain(&[([x, side * 5.6, 11.0], 4.4), (foot, 3.3)], HIDE);
            f.line(
                [foot[0] + 3.2, foot[1] - 1.0, foot[2] + 3.4],
                [foot[0] + 3.0, foot[1] + 0.6, foot[2] + 1.0],
                crack,
            );
            for claw in [-1.8, 0.0, 1.8] {
                f.ball([foot[0] + 3.0, foot[1] + claw, foot[2] - 1.8], 0.9, HORN);
            }
        }
        // The clubbed tail, swinging low.
        let club = [-18.5, pose.late * 3.0, 9.0];
        f.chain(&[([-9.0, 0.0, 12.0], 5.2), ([-14.5, pose.swing * 1.6, 8.6], 3.4), (club, 2.8)], HIDE);
        f.ball(club, 3.6, PLATE);
        for (y, z) in [(3.2, 0.6), (-3.2, 0.6), (0.0, 3.6)] {
            let from = [club[0], club[1] + y * 0.7, club[2] + z * 0.8];
            f.chain(&[(from, 1.0), ([club[0] - 1.6, club[1] + y * 1.8, club[2] + z * 1.9], 0.4)], HORN);
        }
        // The body, heavy at the shoulder.
        f.chain(&[([-7.0, 0.0, 14.0 + heave], 7.4), ([5.0, 0.0, 15.0 + heave], 8.4)], HIDE);
        // Cracks along its flanks and across its breast.
        for side in [-1.0, 1.0] {
            for path in [
                [[-11.0, 5.2, 14.0], [-8.4, 7.0, 11.6], [-6.0, 7.2, 14.6]],
                [[-3.0, 7.7, 11.0], [-0.6, 7.9, 14.6], [2.0, 8.2, 12.2]],
                [[4.6, 8.3, 17.0], [7.0, 8.0, 13.6], [9.8, 6.6, 15.8]],
            ] {
                for pair in path.windows(2) {
                    let at = |[x, y, z]: Point| [x, y * side, z + heave];
                    f.line(at(pair[0]), at(pair[1]), crack);
                }
            }
        }
        // Plates of basalt over its back, a spine on each.
        for (x, r) in [(-11.0, 3.4), (-6.0, 4.2), (-0.5, 4.8), (5.0, 5.0)] {
            let top = 20.6 + (x + 11.0) * 0.12 + heave;
            for side in [-1.0, 1.0] {
                f.ball([x, side * 3.8, top - 2.4], r * 0.86, PLATE);
            }
            f.ball([x, 0.0, top - 1.2], r, PLATE);
            f.chain(&[([x - 0.6, 0.0, top + r - 1.6], 1.4), ([x - 2.6, 0.0, top + r + 3.6], 0.5)], HORN);
        }
        // The head, low and forward: thrown up, then thrust out to roar.
        let reach = pose.thrust;
        let skull = [12.6 + reach * 0.6, pose.swing * 0.5, 15.6 - reach * 2.4 + heave];
        f.chain(&[([8.0, 0.0, 16.0 + heave], 6.4), (skull, 4.6)], HIDE);
        head(f, skull, 5.0, pose.roars, PLATE, [MAROON, RED, crack], GOLD);
        glare(f, skull, 5.0, GOLD);
        for side in [-1.0, 1.0] {
            // Great horns out from the brow and swept ahead, a small one behind.
            let brow = [skull[0] - 1.0, skull[1] + side * 3.6, skull[2] + 3.4];
            let bend = [brow[0] + 0.4, brow[1] + side * 4.2, brow[2] + 3.0];
            f.chain(
                &[(brow, 1.6), (bend, 1.3), ([bend[0] + 4.6, bend[1] - side * 0.4, bend[2] + 5.0], 0.5)],
                HORN,
            );
            f.chain(
                &[
                    ([brow[0] - 2.0, brow[1], brow[2]], 1.1),
                    ([brow[0] - 4.6, brow[1] + side * 1.4, brow[2] + 3.4], 0.4),
                ],
                HORN,
            );
        }
    })
}

/// Kulhan at home: the armour burnt away, wings of ember spread.
pub fn ashen_true() -> Vec<Canvas> {
    const HIDE: Ramp = [COAL, MAROON, RED];
    const BREAST: Ramp = [RED, ORANGE, GOLD];
    const HORN: Ramp = [STONE_DARK, STONE_LIGHT, GOLD];
    dragon(elder(64, 1.04), 10.0, |f, pose| {
        f.lift *= 1.5;
        let (sway, reach) = (pose.swing, pose.thrust);
        // A long tail with a blade of flame.
        let tip = [-15.0, sway * 2.0 + pose.late, 19.0];
        f.chain(
            &[
                ([-4.0, 0.0, 9.0], 4.2),
                ([-10.5, sway, 6.4], 3.1),
                ([-15.6, sway * 1.6, 11.0], 2.1),
                (tip, 1.0),
            ],
            HIDE,
        );
        spike(f, tip, [tip[0] - 2.4, tip[1], tip[2] + 6.0 + pose.late * 0.8], 3.4, [RED, ORANGE]);
        spike(f, tip, [tip[0] - 1.0, tip[1], tip[2] + 3.6], 1.8, [ORANGE, GOLD]);
        f.chain(&[([-4.0, 0.0, 10.0], 5.2), ([2.5, 0.0, 13.0], 5.8)], HIDE);
        f.chain(&[([0.5, 0.0, 9.4], 4.4), ([5.0, 0.0, 13.0], 4.2)], BREAST);
        for z in [9.0_f32, 11.6, 14.2] {
            f.line([8.8 - (13.0 - z).abs() * 0.3, -2.4, z], [8.8 - (13.0 - z).abs() * 0.3, 2.4, z], MAROON);
        }
        for side in [-1.0, 1.0] {
            let paw = [6.5 - sway * side * 0.8, side * 5.6, 4.0];
            f.chain(&[([2.0, side * 4.8, 10.0], 2.3), ([3.4, side * 6.0, 6.4], 1.7), (paw, 1.5)], HIDE);
            let heel = [-4.0 + sway * side, side * 5.0, 1.8];
            f.chain(&[([-4.5, side * 4.2, 8.0], 2.9), (heel, 1.8)], HIDE);
            for claw in [-1.0, 0.0, 1.0] {
                f.dot([paw[0] + 1.6, paw[1] + claw, paw[2] - 0.8], GOLD);
                f.dot([heel[0] + 1.9, heel[1] + claw, heel[2] - 0.8], GOLD);
            }
        }
        // The neck in an S, spines of flame down it and the back.
        let skull = [10.0 + reach * 2.4, sway * 0.6, 26.0 - reach.abs() * 1.0 - reach * 1.6];
        f.chain(&[([3.0, 0.0, 16.0], 4.2), ([3.4 + reach, sway * 0.4, 21.4], 3.1), (skull, 2.9)], HIDE);
        f.ball([5.4 + reach, sway * 0.4, 18.6], 2.3, BREAST);
        for (x, z, tall) in [
            (-9.0, 8.8, 2.8),
            (-5.4, 14.0, 3.8),
            (-1.6, 17.2, 4.4),
            (0.0, 21.0, 4.0),
            (1.6 + reach, 24.6, 3.4),
        ] {
            spike(f, [x, 0.0, z], [x - 2.6, 0.0, z + tall], 2.6, [RED, ORANGE]);
        }
        head(f, skull, 4.0, pose.roars, HIDE, BREAST, GOLD);
        glare(f, skull, 4.0, CREAM);
        for side in [-1.0, 1.0] {
            let brow = [skull[0] - 1.4, skull[1] + side * 2.4, skull[2] + 2.8];
            let bend = [brow[0] - 4.0, brow[1] + side * 2.4, brow[2] + 1.8];
            f.chain(&[(brow, 1.2), (bend, 0.9), ([bend[0] - 1.8, bend[1], bend[2] + 4.4], 0.4)], HORN);
        }
        burning_wings(f, pose);
    })
}

/// A great pair of wings: an arm to the wrist, three fingers fanned from it
/// and burning skin between them.
fn burning_wings(f: &mut Figure, pose: Pose) {
    let out = 1.0 - pose.beat * pose.beat * 0.2;
    for side in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| [x, side * (4.2 + y * out), 16.0 + z + pose.beat * y * 0.7];
        let (root, wrist) = (at(0.0, 0.0, 0.0), at(1.6, 7.5, 5.0));
        let tips = [at(-3.0, 17.5, 4.0), at(-7.0, 15.5, -5.0), at(-10.0, 9.5, -9.0)];
        let hip = [-6.0, side * 3.6, 9.5];
        f.fin([wrist, tips[0], tips[1]], [RED, ORANGE]);
        f.fin([wrist, tips[1], tips[2]], [MAROON, RED]);
        f.fin([wrist, tips[2], hip], [RED, ORANGE]);
        f.fin([root, wrist, hip], [MAROON, RED]);
        f.chain(&[(root, 1.5), (wrist, 1.0)], [COAL, MAROON, RED]);
        for tip in tips {
            f.line(wrist, tip, GOLD);
        }
        f.chain(
            &[(wrist, 0.8), ([wrist[0] + 1.6, wrist[1], wrist[2] + 2.0], 0.5)],
            [STONE_LIGHT, GOLD, GOLD],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FACINGS;
    use crate::sheets::companion::{BREATH, FLIGHT};

    const PER: usize = FLIGHT + BREATH;

    fn elders() -> [(&'static str, Vec<Canvas>); 5] {
        [
            ("moss", moss()),
            ("frost", frost()),
            ("ashen", ashen()),
            ("frost true", frost_true()),
            ("ashen true", ashen_true()),
        ]
    }

    /// The pixels a frame covers.
    fn shape(canvas: &Canvas) -> Vec<bool> {
        let (w, h) = (canvas.width() as i32, canvas.height() as i32);
        (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| canvas.get(x, y)[3] > 0).collect()
    }

    /// The elders share a tool, not a shape (#267, #268, #269): seen from the
    /// side, a quarter or more of the pixels either of two covers is covered by
    /// only one.
    #[test]
    fn each_elder_has_a_shape_of_its_own() {
        let elders = elders();
        for (i, (one, ours)) in elders.iter().enumerate() {
            for (two, theirs) in &elders[i + 1..] {
                if ours[0].width() != theirs[0].width() {
                    continue;
                }
                for facing in [2, 6] {
                    let (ours, theirs) = (shape(&ours[facing * PER]), shape(&theirs[facing * PER]));
                    let either = ours.iter().zip(&theirs).filter(|(a, b)| **a || **b).count();
                    let differ = ours.iter().zip(&theirs).filter(|(a, b)| a != b).count();
                    assert!(differ * 4 >= either, "{one} and {two}, facing {facing}: {differ} of {either}");
                }
            }
        }
    }

    /// Nothing is cut off at the picture's edge, whichever way it turns.
    #[test]
    fn every_elder_fits_its_picture() {
        for (name, frames) in elders() {
            assert_eq!(frames.len(), FACINGS * PER, "{name}");
            for (i, frame) in frames.iter().enumerate() {
                let (w, h) = (frame.width() as i32, frame.height() as i32);
                let rim = (0..w)
                    .flat_map(|x| [(x, 0), (x, h - 1)])
                    .chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]))
                    .filter(|&(x, y)| ![[0, 0, 0, 0], OUTLINE].contains(&frame.get(x, y)))
                    .count();
                assert_eq!(rim, 0, "{name}: facing {}, frame {}", i / PER, i % PER);
            }
        }
    }

    /// Rearing back and striking are poses of their own on every side.
    #[test]
    fn every_elder_strikes_as_it_never_moves() {
        for (name, frames) in elders() {
            for side in frames.chunks(PER) {
                for deed in &side[FLIGHT..] {
                    assert!(side.iter().filter(|frame| *frame == deed).count() == 1, "{name}");
                }
            }
        }
    }
}
