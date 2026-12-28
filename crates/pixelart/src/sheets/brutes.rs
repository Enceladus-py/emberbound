//! The bosses that charge and slam, sculpted once and drawn from every side
//! ([`crate::sculpt`]): Bozbek the Yeti chieftain, Bogbas the Drowned
//! captain, Akratun the Scorpion queen, Kordag the Obsidian colossus and
//! Kumkan the Dune Breaker.
//!
//! Each facing holds a cycle of walking, then rearing up for the blow (fists,
//! anchor or sting raised) and striking it. Measures are in pixels.

use super::companion::{Age, Figure, Pose, dragon};
use crate::canvas::{Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, COAL, CORAL, CREAM, FROST, GOLD, GRASS, GREEN, GREEN_DEEP, ICE, MAROON, ORANGE, OUTLINE,
    RED, SAND, SKY, STEEL, STONE, STONE_DARK, STONE_LIGHT, TAN, VENOM, WHITE,
};
use crate::sculpt::{Point, Ramp, between};

/// A figure in a 32x32 picture, measured in its pixels.
const BRUTE: Age = Age { size: 32, scale: 1.0, head: 1.0, neck: 0.0, wing: 1.0 };

const IRON: Ramp = [STONE_DARK, STONE_LIGHT, STEEL];
const BRONZE: Ramp = [BARK, ORANGE, GOLD];

/// Where a hand or fist is as it walks (`hangs`, swinging with the opposite
/// leg), rears up (`raised`) and strikes (`struck`), for the side it is on.
fn blow(pose: Pose, side: f32, [hangs, raised, struck]: [Point; 3]) -> Point {
    let [x, y, z] = if pose.thrust < 0.0 {
        raised
    } else if pose.thrust > 0.0 {
        struck
    } else {
        let swing = pose.swing * side;
        [hangs[0] - swing * 2.4, hangs[1], hangs[2] + swing.abs() * 0.8]
    };
    [x, y * side, z]
}

/// A pair of legs, stepping one after the other: planted for a blow.
fn legs(f: &mut Figure, pose: Pose, (hip, wide): (f32, f32), (thigh, foot): (f32, f32), ramp: Ramp) {
    for side in [-1.0, 1.0] {
        let step = if pose.thrust == 0.0 { pose.swing * side } else { 0.0 };
        let lifted = if pose.thrust == 0.0 { (pose.late * side).max(0.0) * 1.2 } else { 0.0 };
        let sole = [0.6 + step * 2.4, side * wide, foot * 0.8 + lifted];
        f.chain(&[([-0.4, side * wide * 0.8, hip], thigh), (sole, foot * 0.9)], ramp);
        f.ball([sole[0] + 1.0, sole[1], sole[2] - 0.2], foot, ramp);
    }
}

/// Both eyes on the front of a face `r` round at `at`.
fn eyes(f: &mut Figure, [x, y, z]: Point, r: f32, apart: f32, color: Rgba) {
    for side in [-1.0, 1.0] {
        f.dot([x + r * 0.85, y + side * apart, z + 0.4], color);
    }
}

/// The Yeti chieftain: hulking and hunched in storm-grey fur, arms to the
/// ground on fists of ice, a crown of ice over a dark face with red eyes and
/// tusks, war paint on his shoulders and a string of bones on his chest.
pub fn yeti_chieftain() -> Vec<Canvas> {
    const FUR: Ramp = [STONE, STEEL, WHITE];
    const HIDE: Ramp = [COAL, STONE_DARK, STONE];
    const FIST: Ramp = [SKY, ICE, FROST];
    dragon(BRUTE, 4.0, |f, pose| {
        f.lift = 0.0;
        legs(f, pose, (7.0, 3.6), (2.8, 2.2), [STONE_DARK, STONE, STONE_LIGHT]);
        let lean = pose.thrust * 1.6;
        f.ball([-1.0, 0.0, 10.0], 6.0, FUR);
        f.ball([lean * 0.6, 0.0, 14.5], 7.0, FUR);
        // A belt of hide, and bones strung across his chest.
        for y in [-4.0, -2.0, 0.0, 2.0, 4.0_f32] {
            f.dot([5.2 - y * y * 0.12, y, 8.0], BARK);
            f.dot([6.6 + lean * 0.6 - y * y * 0.12, y, 11.6 + y.abs() * 0.8], CREAM);
        }
        for side in [-1.0, 1.0] {
            let shoulder = [lean, side * 6.6, 16.6];
            let fist = blow(pose, side, [[2.6, 10.0, 4.2], [1.6, 7.4, 21.4], [8.4, 5.4, 4.0]]);
            let elbow = between(shoulder, fist, 0.5);
            f.chain(
                &[(shoulder, 3.6), ([elbow[0] - 0.8, elbow[1] + side * 1.4, elbow[2]], 2.8), (fist, 2.6)],
                FUR,
            );
            f.ball(fist, 3.0, FIST);
            f.dot([fist[0] + 1.8, fist[1], fist[2] + 1.8], WHITE);
            for down in [0.0, 1.4] {
                let paint = [shoulder[0] + 1.6, shoulder[1] + side * 2.6, shoulder[2] + 1.6 - down];
                f.line(paint, [paint[0] - 2.6, paint[1], paint[2]], RED);
            }
        }
        // The head, sunk between them.
        let head = [5.4 + lean, 0.0, 18.8 - pose.thrust.max(0.0)];
        f.ball(head, 4.4, FUR);
        f.ball([head[0] + 1.9, 0.0, head[2] - 0.4], 3.7, HIDE);
        eyes(f, [head[0] + 2.2, 0.0, head[2]], 3.7, 1.5, RED);
        for side in [-1.0, 1.0] {
            let jaw = [head[0] + 5.4, side * 1.7, head[2] - 2.4];
            f.line(jaw, [jaw[0], jaw[1], jaw[2] + 1.4], CREAM);
        }
        if pose.roars {
            f.dot([head[0] + 5.0, -0.5, head[2] - 2.2], MAROON);
            f.dot([head[0] + 5.0, 0.5, head[2] - 2.2], MAROON);
        }
        for (y, tall) in [(-3.0, 2.2), (-1.5, 3.4), (0.0, 4.4), (1.5, 3.4), (3.0, 2.2)] {
            let foot = [head[0] - 0.4, y, head[2] + 3.6 - f32::abs(y) * 0.35];
            f.chain(&[(foot, 0.9), ([foot[0] - 0.4, y * 1.2, foot[2] + tall], 0.4)], FIST);
        }
    })
}

/// The Drowned captain: a gaunt sailor in a rotting red coat with gold
/// buttons, a pale skull of a face with sunken venom-green eyes and a beard
/// of weed under a tricorne, a hook for one hand and a great anchor in the
/// other.
pub fn drowned_captain() -> Vec<Canvas> {
    const COAT: Ramp = [MAROON, RED, CORAL];
    const BONE: Ramp = [SKY, ICE, FROST];
    const WEED: Ramp = [GREEN_DEEP, GREEN, GRASS];
    dragon(BRUTE, 4.0, |f, pose| {
        f.lift = 0.0;
        legs(f, pose, (6.0, 2.4), (1.6, 1.6), [COAL, BARK_DARK, BARK]);
        let lean = pose.thrust * 1.4;
        // The coat: skirts flaring to the knee, a narrow waist, broad cuffs.
        for (x, y) in [(-2.4, -2.2), (-2.4, 2.2), (0.8, -3.0), (0.8, 3.0), (-3.0, 0.0)] {
            f.chain(&[([x * 0.6, y * 0.7, 10.0], 2.4), ([x - pose.late * 0.4, y * 1.2, 5.0], 2.0)], COAT);
        }
        f.chain(&[([-0.4, 0.0, 9.6], 3.6), ([lean, 0.0, 14.4], 4.2)], COAT);
        for z in [8.4, 10.6, 12.8, 15.0] {
            f.dot([3.9 + lean * (z - 8.0) * 0.14, 0.0, z], GOLD);
        }
        f.dot([3.0, -2.2, 6.4], WEED[2]);
        f.dot([-3.6, 2.4, 11.8], WEED[2]);
        for side in [-1.0, 1.0] {
            f.ball([lean, side * 4.2, 16.0], 2.4, COAT);
            f.line([lean + 1.8, side * 5.4, 17.4], [lean - 1.6, side * 5.4, 17.4], GOLD);
        }
        // The hook, held out to one side.
        let hook = blow(pose, 1.0, [[4.4, 7.4, 9.4], [2.0, 8.4, 15.0], [5.0, 7.4, 11.0]]);
        f.chain(&[([lean, 4.6, 15.4], 1.9), (hook, 1.5)], COAT);
        f.line([hook[0] + 1.2, hook[1], hook[2]], [hook[0] + 3.4, hook[1], hook[2] - 0.6], IRON[2]);
        f.line([hook[0] + 3.4, hook[1], hook[2] - 0.6], [hook[0] + 3.0, hook[1], hook[2] + 1.8], IRON[2]);
        // The anchor: a shaft from the ring to the crown, its flukes curling up.
        let grip = blow(pose, -1.0, [[3.6, 8.2, 11.0], [0.2, 6.4, 19.4], [6.2, 4.4, 9.4]]);
        f.chain(&[([lean, -4.6, 15.4], 1.9), (grip, 1.6)], COAT);
        let along: Point = match pose.thrust {
            back if back < 0.0 => [-0.6, 0.0, 0.8],
            ahead if ahead > 0.0 => [0.75, 0.0, -0.66],
            _ => [0.1, 0.0, -1.0],
        };
        let on = |by: f32| -> Point { std::array::from_fn(|i| grip[i] + along[i] * by) };
        f.chain(&[(on(-6.0), 0.8), (on(7.0), 1.1)], IRON);
        f.ball(on(-6.6), 1.4, IRON);
        for side in [-1.0, 1.0] {
            let (crown, tip) = (on(7.0), on(4.0));
            let bend = [crown[0], crown[1] + side * 3.4, crown[2] - along[2]];
            f.chain(&[(crown, 1.2), (bend, 1.0), ([tip[0], tip[1] + side * 4.8, tip[2]], 0.6)], IRON);
        }
        f.chain(&[(on(-4.4), 1.0), (on(-4.0), 1.0)], [BARK_DARK, BARK, TAN]);
        // The head.
        let head = [1.8 + lean, 0.0, 19.8];
        f.ball(head, 3.4, BONE);
        for side in [-1.0, 1.0] {
            let eye = [head[0] + 2.8, side * 1.3, head[2] + 0.2];
            f.dot([eye[0], eye[1], eye[2] + 1.0], OUTLINE);
            f.dot(eye, VENOM);
        }
        for (y, long) in [(-1.8, 3.0), (-0.6, 4.4), (0.6, 4.0), (1.8, 3.2)] {
            f.chain(
                &[([head[0] + 2.0, y, head[2] - 2.0], 1.0), ([head[0] + 2.2, y, head[2] - 2.0 - long], 0.6)],
                WEED,
            );
        }
        if pose.roars {
            f.dot([head[0] + 3.4, 0.0, head[2] - 1.6], OUTLINE);
        }
        // The tricorne: a crown, and a brim turned up into three corners.
        let felt: Ramp = [COAL, BARK_DARK, BARK];
        let top = head[2] + 3.2;
        f.ball([head[0] - 0.4, 0.0, top + 0.6], 2.9, felt);
        let corners: [Point; 3] = [
            [head[0] + 4.2, 0.0, top + 1.6],
            [head[0] - 3.4, 4.8, top + 1.4],
            [head[0] - 3.4, -4.8, top + 1.4],
        ];
        for i in 0..3 {
            let (a, b) = (corners[i], corners[(i + 1) % 3]);
            f.fin([a, b, [head[0], 0.0, top]], [felt[0], felt[1]]);
            f.line([a[0], a[1], a[2] + 0.5], [b[0], b[1], b[2] + 0.5], GOLD);
        }
    })
}

/// The Scorpion queen: crimson, plated in bands, crowned in gold, two heavy
/// pincers ahead of her and her tail arched over her back to a swollen sting
/// dripping venom. Rearing up she draws it back and opens her claws; striking
/// she drives it over her head.
pub fn scorpion_queen() -> Vec<Canvas> {
    const SHELL: Ramp = [MAROON, RED, CORAL];
    dragon(Age { scale: 0.93, ..BRUTE }, 7.0, |f, pose| {
        f.lift = 0.0;
        // Four pairs of jointed legs, rippling.
        for (i, x) in [2.6, 0.2, -2.4, -5.0].into_iter().enumerate() {
            for side in [-1.0, 1.0] {
                let turn = if i % 2 == 0 { side } else { -side };
                let step = if pose.thrust == 0.0 { pose.swing * turn } else { 0.0 };
                let knee = [x + step * 0.6, side * 6.4, 7.4 + (pose.late * turn).max(0.0)];
                let foot = [x * 1.3 + step * 1.8, side * 10.0, (pose.late * turn).max(0.0) * 1.4];
                f.chain(&[([x, side * 3.0, 4.6], 1.1), (knee, 0.9)], SHELL);
                f.chain(&[(knee, 0.8), (foot, 0.5)], [COAL, MAROON, RED]);
            }
        }
        // The body, a dark seam between its plates.
        for (x, r) in [(-6.4, 3.0), (-3.6, 3.7), (-0.4, 4.1), (3.0, 4.0)] {
            f.ball([x, 0.0, 5.4], r, SHELL);
            f.chain(&[([x - 1.8, -2.2, 7.0], 0.7), ([x - 1.8, 2.2, 7.0], 0.7)], [MAROON; 3]);
        }
        // The tail, over her back.
        let reach = pose.thrust;
        let sway = pose.swing * 0.7;
        let sting =
            if reach > 0.0 { [9.0, 0.0, 14.0] } else { [-0.6 + reach * 6.0, sway, 20.6 - reach.abs()] };
        let arch =
            if reach > 0.0 { [1.0, 0.0, 21.0] } else { [-6.4 + reach * 3.0, sway, 21.4 + reach * 1.6] };
        let joints = [
            [-8.0, 0.0, 6.0],
            [-11.0 + reach.min(0.0), 0.0, 10.4],
            [-10.4 + reach.max(0.0) * 4.0, sway * 0.5, 16.0],
            arch,
            sting,
        ];
        for (i, pair) in joints.windows(2).enumerate() {
            let r = 2.4 - i as f32 * 0.25;
            for t in [0.0, 0.34, 0.67] {
                f.ball(between(pair[0], pair[1], t), r, SHELL);
            }
            f.ball(pair[0], r * 0.72, [MAROON; 3]);
        }
        f.ball(sting, 2.4, [MAROON, ORANGE, GOLD]);
        let point = if reach > 0.0 { [12.4, 0.0, 10.6] } else { [sting[0] + 3.0, sting[1], sting[2] - 2.0] };
        f.chain(&[(sting, 1.0), (point, 0.5)], [COAL, STONE_DARK, STONE]);
        f.dot(point, VENOM);
        f.dot([point[0], point[1], point[2] - 1.4], VENOM);
        // Her head, crowned.
        let head = [6.0, 0.0, 6.4];
        f.ball(head, 3.2, SHELL);
        eyes(f, head, 3.2, 1.3, GOLD);
        for (y, tall) in [(-2.0, 1.8), (0.0, 3.0), (2.0, 1.8)] {
            f.line([5.6, y, 9.0], [5.4, y * 1.2, 9.2 + tall], GOLD);
        }
        f.line([5.8, -2.2, 9.0], [5.8, 2.2, 9.0], GOLD);
        // The pincers: an arm, a palm, and two fingers that open.
        let open = if reach < 0.0 { 1.9 } else { 0.9 };
        for side in [-1.0, 1.0] {
            let palm = [
                9.6 + reach.max(0.0) * 1.4,
                side * (6.2 - reach.max(0.0) * 1.6),
                5.6 - pose.late * side * 0.5,
            ];
            f.chain(&[([4.4, side * 3.4, 5.4], 1.5), ([6.4, side * 6.6, 6.2], 1.4), (palm, 1.8)], SHELL);
            f.ball(palm, 2.5, SHELL);
            for finger in [-1.0, 1.0] {
                let root = [palm[0] + 1.4, palm[1] + finger * 1.4, palm[2]];
                f.chain(
                    &[(root, 1.2), ([palm[0] + 4.6, palm[1] + finger * open, palm[2] + 0.3], 0.6)],
                    SHELL,
                );
            }
        }
    })
}

/// The Obsidian colossus: a giant of black volcanic glass on pillar legs,
/// shards jutting from its shoulders, a small head sunk between them, a
/// molten core in its chest and veins of lava that flare as it raises its
/// fists.
pub fn obsidian_colossus() -> Vec<Canvas> {
    const GLASS: Ramp = [COAL, STONE_DARK, STONE];
    const SHARD: Ramp = [STONE_DARK, STONE, STONE_LIGHT];
    dragon(BRUTE, 4.0, |f, pose| {
        f.lift = 0.0;
        let hot = pose.thrust != 0.0 || pose.swing > 0.5;
        let (vein, core) = if hot { (GOLD, WHITE) } else { (ORANGE, GOLD) };
        legs(f, pose, (7.4, 4.0), (3.2, 2.9), GLASS);
        let lean = pose.thrust * 1.4;
        f.ball([-0.4, 0.0, 9.6], 5.2, GLASS);
        f.chain(&[([lean, -3.0, 15.4], 6.0), ([lean, 3.0, 15.4], 6.0)], GLASS);
        // The core, and veins running from it.
        let heart = [6.2 + lean, 0.0, 14.4];
        f.ball([heart[0] - 1.2, 0.0, heart[2]], 2.2, [RED, ORANGE, vein]);
        f.dot([heart[0] + 0.8, 0.0, heart[2] + 0.4], core);
        for side in [-1.0, 1.0] {
            let bend = [heart[0] - 0.4, side * 3.4, heart[2] + 2.4];
            f.line([heart[0], side * 1.8, heart[2] + 0.6], bend, vein);
            f.line(bend, [heart[0] - 2.0, side * 5.6, heart[2] + 0.6], vein);
            f.line([heart[0] - 0.2, side * 1.2, heart[2] - 1.6], [4.4, side * 2.2, 8.0], vein);
            f.line([-5.2 + lean, side * 1.6, 18.0], [-5.6, side * 2.8, 11.0], vein);
        }
        for side in [-1.0, 1.0] {
            let shoulder = [lean, side * 8.0, 17.6];
            let fist = blow(pose, side, [[2.0, 11.4, 6.0], [1.6, 7.6, 21.2], [8.6, 5.2, 4.4]]);
            let elbow = between(shoulder, fist, 0.5);
            f.chain(
                &[(shoulder, 3.6), ([elbow[0] - 0.6, elbow[1] + side * 0.8, elbow[2]], 2.5), (fist, 2.8)],
                GLASS,
            );
            f.ball(fist, 3.3, GLASS);
            f.line(
                [fist[0] + 2.8, fist[1] - 1.0, fist[2] + 1.6],
                [fist[0] + 2.8, fist[1] + 1.0, fist[2] + 0.4],
                vein,
            );
            for (x, out, tall) in [(-1.6, 1.0, 5.0), (1.0, 2.4, 3.8)] {
                let foot = [shoulder[0] + x, shoulder[1] - side * 0.6, shoulder[2] + 2.4];
                f.chain(&[(foot, 1.5), ([foot[0] - 0.8, foot[1] + side * out, foot[2] + tall], 0.4)], SHARD);
            }
        }
        let head = [2.8 + lean, 0.0, 22.0 - pose.thrust.max(0.0)];
        f.ball(head, 3.0, SHARD);
        f.chain(
            &[([head[0] - 0.6, 0.0, head[2] + 2.0], 1.4), ([head[0] - 1.6, 0.0, head[2] + 4.6], 0.4)],
            SHARD,
        );
        eyes(f, head, 3.0, 1.4, ORANGE);
    })
}

/// The Dune Breaker: dark sandstone banded in bronze, a ram's head low
/// between great pauldrons, horns curling round from its brow, a nose ring, a
/// disc on its chest, and two huge fists on long arms.
pub fn dune_breaker() -> Vec<Canvas> {
    const ROCK: Ramp = [BARK_DARK, BARK, TAN];
    const HORN: Ramp = [STONE_DARK, STONE, STONE_LIGHT];
    dragon(BRUTE, 4.0, |f, pose| {
        f.lift = 0.0;
        legs(f, pose, (6.4, 3.8), (2.8, 2.3), ROCK);
        let lean = pose.thrust * 1.6;
        f.ball([-0.6, 0.0, 9.6], 5.4, ROCK);
        f.ball([lean * 0.8, 0.0, 14.6], 6.6, ROCK);
        // A bronze belt and the disc on its chest.
        for y in [-4.0, -3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 4.0_f32] {
            f.dot([4.9 - y * y * 0.14, y, 7.8], if y == 0.0 { GOLD } else { ORANGE });
            f.dot([-5.9 + y * y * 0.14, y, 7.8], ORANGE);
        }
        f.ball([5.4 + lean * 0.8, 0.0, 12.2], 1.9, BRONZE);
        for side in [-1.0, 1.0] {
            let shoulder = [lean, side * 7.0, 17.0];
            let fist = blow(pose, side, [[2.8, 10.6, 4.4], [1.6, 7.6, 21.2], [8.8, 5.2, 4.2]]);
            let elbow = between(shoulder, fist, 0.5);
            let elbow = [elbow[0] - 0.8, elbow[1] + side * 1.0, elbow[2]];
            f.chain(&[(shoulder, 3.0), (elbow, 2.4), (fist, 2.6)], ROCK);
            f.ball(fist, 3.3, ROCK);
            let cuff = between(elbow, fist, 0.55);
            f.ball(cuff, 2.8, BRONZE);
            for knuckle in [-1.4, 0.0, 1.4] {
                f.dot([fist[0] + 3.0, fist[1] + knuckle, fist[2] + 1.0], GOLD);
            }
            // The pauldrons, a stud on each.
            f.ball([shoulder[0], shoulder[1] + side * 0.4, shoulder[2] + 1.2], 3.9, BRONZE);
            f.dot([shoulder[0] + 1.0, shoulder[1] + side * 3.0, shoulder[2] + 3.4], CREAM);
        }
        // The ram's head, low and forward.
        let head = [7.0 + lean, 0.0, 17.4 - pose.thrust.max(0.0) * 1.6];
        f.ball(head, 3.6, ROCK);
        f.ball([head[0] + 0.2, 0.0, head[2] + 1.6], 2.9, BRONZE);
        f.chain(
            &[([head[0] + 2.2, 0.0, head[2] - 0.8], 2.2), ([head[0] + 4.4, 0.0, head[2] - 2.0], 1.6)],
            [TAN, SAND, CREAM],
        );
        eyes(f, [head[0], 0.0, head[2] + 0.2], 3.8, 2.0, if pose.thrust == 0.0 { RED } else { ORANGE });
        f.dot([head[0] + 6.0, 0.0, head[2] - 3.4], GOLD);
        if pose.roars {
            f.dot([head[0] + 5.8, -0.6, head[2] - 2.6], MAROON);
            f.dot([head[0] + 5.8, 0.6, head[2] - 2.6], MAROON);
        }
        for side in [-1.0, 1.0] {
            // Round from the brow, back, down and forward again.
            let curl = [
                ([head[0] - 0.2, side * 2.6, head[2] + 3.0], 1.7),
                ([head[0] - 2.4, side * 5.0, head[2] + 3.4], 1.6),
                ([head[0] - 2.6, side * 6.4, head[2] + 0.4], 1.4),
                ([head[0] + 0.2, side * 6.4, head[2] - 1.6], 1.1),
                ([head[0] + 2.4, side * 5.8, head[2] - 0.2], 0.6),
            ];
            f.chain(&curl, HORN);
            for joint in &curl[1..4] {
                f.dot([joint.0[0], joint.0[1] + side * joint.1, joint.0[2]], CREAM);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FACINGS;
    use crate::sheets::companion::{BREATH, FLIGHT};

    const PER: usize = FLIGHT + BREATH;

    /// Nothing is cut off at the picture's edge, whichever way it turns, and
    /// the poses of a blow are seen in no step of the walk.
    #[test]
    fn every_brute_fits_its_picture_and_strikes_as_it_never_walks() {
        for (name, frames) in [
            ("chieftain", yeti_chieftain()),
            ("captain", drowned_captain()),
            ("queen", scorpion_queen()),
            ("colossus", obsidian_colossus()),
            ("breaker", dune_breaker()),
        ] {
            assert_eq!(frames.len(), FACINGS * PER, "{name}");
            for (i, frame) in frames.iter().enumerate() {
                let (w, h) = (frame.width() as i32, frame.height() as i32);
                let cut = (0..w)
                    .flat_map(|x| [(x, 0), (x, h - 1)])
                    .chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]))
                    .filter(|&(x, y)| ![[0, 0, 0, 0], OUTLINE].contains(&frame.get(x, y)))
                    .count();
                assert_eq!(cut, 0, "{name}: facing {}, frame {}", i / PER, i % PER);
            }
            for side in frames.chunks(PER) {
                for deed in &side[FLIGHT..] {
                    assert_eq!(side.iter().filter(|frame| *frame == deed).count(), 1, "{name}");
                }
            }
        }
    }
}
