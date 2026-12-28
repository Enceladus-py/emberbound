//! The bosses that call lesser monsters to them (the `Summoner` pattern),
//! sculpted once and drawn from every side ([`crate::sculpt`]) as the
//! elder dragons are ([`super::dragons`]), each facing holding the same
//! frames: a cycle of drifting, then rearing up to chant, then the call.
//!
//! Each has a shape of its own: the Frost shaman's antlered skull over a bell
//! of hide (#192), the Bog witch's hump and crooked hat and the Leech
//! mother's coils (#194), the Imp lord's wings (#195), and, of the encore
//! (#359), the Goblin King's mantle of leaves and the Cinder Caller's horned
//! mask and burning hands.
//!
//! Measures are in pixels. A figure's left (`y` above 0) is on the right of
//! the picture as it faces the camera.

use super::companion::{Age, Figure, Pose, dragon};
use crate::canvas::{Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, COAL, CORAL, CREAM, FROST, GOLD, GRASS, GREEN, ICE, LIME, MAROON, ORANGE, OUTLINE, PLUM,
    RED, SAND, SAND_LIGHT, SKY, STEEL, STONE, STONE_DARK, STONE_LIGHT, TAN, VENOM, VIOLET, WHITE,
};
use crate::sculpt::{Point, Ramp};

const SUMMONER: Age = Age { size: 32, scale: 1.0, head: 1.0, neck: 0.0, wing: 1.0 };
/// How far above the picture's bottom edge they stand.
const GROUND: f32 = 4.5;

/// A dozen places evenly round a circle.
const ROUND: [(f32, f32); 12] = [
    (1.0, 0.0),
    (0.866, 0.5),
    (0.5, 0.866),
    (0.0, 1.0),
    (-0.5, 0.866),
    (-0.866, 0.5),
    (-1.0, 0.0),
    (-0.866, -0.5),
    (-0.5, -0.866),
    (0.0, -1.0),
    (0.5, -0.866),
    (0.866, -0.5),
];

/// What a frame has them do, over how it moves.
#[derive(Clone, Copy)]
struct Act {
    pose: Pose,
    /// Reared up, gathering the call; and calling.
    rears: bool,
    calls: bool,
    /// How far the body has risen.
    rise: f32,
}

/// Draws a summoner from every side.
fn summoner(draw: impl Fn(&mut Figure, Act)) -> Vec<Canvas> {
    dragon(SUMMONER, GROUND, |f, pose| {
        f.lift = 0.0;
        let (rears, calls) = (pose.thrust < 0.0, pose.roars);
        let rise = if rears { 1.0 } else { pose.late.max(0.0) * 0.8 };
        draw(f, Act { pose, rears, calls, rise });
    })
}

/// Cloth hung in folds through `rings` (a middle and how wide), from the
/// hem up, every other fold catching the light. `ragged` lifts every other
/// point of the hem.
fn cloth(f: &mut Figure, rings: &[(Point, f32)], ragged: f32, [dark, middle, light]: Ramp) {
    for (tier, pair) in rings.windows(2).enumerate() {
        let at = |ring: usize, i: usize| {
            let ((x, y), ([cx, cy, cz], r)) = (ROUND[i % 12], pair[ring]);
            let up = if tier == 0 && ring == 0 && i % 2 == 1 { ragged } else { 0.0 };
            [cx + x * r, cy + y * r, cz + up]
        };
        for i in 0..12 {
            let colors = [dark, if i % 2 == 0 { middle } else { light }];
            f.fin([at(0, i), at(0, i + 1), at(1, i)], colors);
            f.fin([at(1, i), at(1, i + 1), at(0, i + 1)], colors);
        }
    }
}

/// Single pixels round a body `r` wide at `middle`, in turn of `colors`.
fn beads(f: &mut Figure, [x, y, z]: Point, r: f32, colors: [Rgba; 2]) {
    for (i, (dx, dy)) in ROUND.iter().enumerate() {
        f.dot([x + dx * r, y + dy * r, z], colors[i % 2]);
    }
}

/// A flat round in the plane of `across` and `up`.
fn round(f: &mut Figure, middle: Point, across: Point, up: Point, r: f32, colors: [Rgba; 2]) {
    let at = |i: usize| {
        let (a, b) = ROUND[i % 12];
        std::array::from_fn(|k| middle[k] + (across[k] * a + up[k] * b) * r)
    };
    for i in 0..12 {
        f.fin([middle, at(i), at(i + 1)], colors);
    }
}

/// A fire `size` round, its tongue leaning by `lean`.
fn flame(f: &mut Figure, [x, y, z]: Point, size: f32, lean: f32) {
    f.ball([x, y, z], size, [RED, ORANGE, ORANGE]);
    f.ball([x, y, z + size * 0.35], size * 0.6, [ORANGE, GOLD, CREAM]);
    f.chain(
        &[([x, y, z + size * 0.7], size * 0.55), ([x, y + lean, z + size * 2.0], 0.4)],
        [ORANGE, GOLD, GOLD],
    );
}

/// A pair of eyes, `apart` from the middle.
fn eyes(f: &mut Figure, [x, y, z]: Point, apart: f32, color: Rgba) {
    for side in [-1.0, 1.0] {
        f.dot([x, y + side * apart, z], color);
    }
}

/// Kamayaz, Buzkar's Frost shaman: a bell of stitched hide with a belt of
/// bone beads, a grey wolf pelt over the shoulders, the face hidden behind
/// the long skull of an elk whose antlers spread wide, a frame drum on one
/// arm and a staff crowned with an ice crystal. Rearing, they lift the staff
/// and the skull's eyes burn; calling, the crystal blazes over the drum.
pub fn frost_shaman() -> Vec<Canvas> {
    const HIDE: Ramp = [BARK_DARK, BARK, BARK];
    const PELT: Ramp = [STONE_DARK, STONE, STONE_LIGHT];
    const BONE: Ramp = [STONE_LIGHT, WHITE, WHITE];
    const HORN: Ramp = [STONE, STONE_LIGHT, STEEL];
    summoner(|f, act| {
        let Act { pose, rears, calls, rise } = act;
        let sway = pose.swing * 1.4;
        cloth(
            f,
            &[
                ([-pose.late * 0.5, sway, 0.3], 7.0),
                ([0.0, 0.0, 7.5 + rise], 5.0),
                ([0.0, 0.0, 14.0 + rise], 3.4),
            ],
            1.2,
            [BARK_DARK, BARK, TAN],
        );
        beads(f, [0.0, 0.0, 8.0 + rise], 5.2, [SAND_LIGHT, MAROON]);
        // The pelt, its tail down the back.
        for (x, y) in ROUND {
            f.ball([x * 2.4 - 0.4, y * 4.2, 13.6 + rise - y.abs() * 0.8], 1.9, PELT);
        }
        f.chain(&[([-3.4, 0.0, 13.0 + rise], 1.6), ([-5.8, -sway, 6.5], 0.9)], PELT);
        // The staff in the left hand, the drum on the right arm.
        let (raise, ahead) = if rears {
            (2.0, 0.0)
        } else if calls {
            (1.0, 2.6)
        } else {
            (pose.late * 0.4, 0.0)
        };
        let hand = [3.4 + ahead, 7.0, 11.0 + raise];
        f.chain(&[([0.0, 4.0, 13.0 + rise], 1.8), (hand, 1.3)], HIDE);
        f.chain(
            &[([hand[0], 7.6, 0.6 + raise], 0.6), ([hand[0], 7.6, 19.0 + raise], 0.6)],
            [BARK_DARK, BARK, TAN],
        );
        let crystal = [hand[0], 7.6, 20.6 + raise];
        f.ball(
            crystal,
            if calls { 2.5 } else { 1.6 },
            if calls { [ICE, WHITE, WHITE] } else { [SKY, ICE, FROST] },
        );
        f.line(crystal, [crystal[0], crystal[1], crystal[2] + 2.2], if calls || rears { WHITE } else { ICE });
        if calls {
            for (x, y) in ROUND.into_iter().step_by(2) {
                f.dot([crystal[0] + x * 3.6, crystal[1] + y * 3.6, crystal[2] + 0.5], FROST);
            }
        }
        for (y, z) in [(1.2, 16.2), (-1.2, 15.4)] {
            f.dot([hand[0], 7.6 + y + pose.late * 0.4, z + raise], SAND_LIGHT);
        }
        let drum = [if calls { 5.8 } else { 4.4 }, -6.4, 9.0 + rise + if calls { 1.6 } else { 0.0 }];
        f.chain(&[([0.0, -4.0, 13.0 + rise], 1.8), ([drum[0] - 1.6, -6.0, drum[2]], 1.3)], HIDE);
        round(f, drum, [0.35, 0.94, 0.0], [-0.3, 0.0, 0.95], 3.3, [BARK_DARK; 2]);
        let skin = if calls { [SAND_LIGHT, CREAM] } else { [TAN, SAND] };
        round(f, [drum[0] + 0.5, drum[1] - 0.1, drum[2]], [0.35, 0.94, 0.0], [-0.3, 0.0, 0.95], 2.4, skin);
        f.dot([drum[0] + 0.8, drum[1], drum[2]], RED);
        // The elk's skull.
        let nod = if rears { 1.0 } else { -pose.swing * 0.2 };
        let head = [1.2 + pose.thrust * 0.8, 0.0, 18.4 + rise];
        f.ball([head[0] - 0.8, 0.0, head[2] - 0.8], 2.9, PELT);
        f.ball(head, 2.7, BONE);
        f.chain(&[(head, 1.9), ([head[0] + 4.4, 0.0, head[2] - 3.0 + nod], 1.2)], BONE);
        eyes(f, [head[0] + 4.9, 0.0, head[2] - 2.6 + nod], 0.7, STONE_DARK);
        for side in [-1.0, 1.0] {
            let eye = [head[0] + 2.1, side * 1.9, head[2] + 0.2];
            f.ball(eye, 0.75, [COAL; 3]);
            f.dot([eye[0] + 0.4, eye[1] + side * 0.2, eye[2]], if rears || calls { SKY } else { COAL });
            // Antlers: out, then up, with tines ahead and behind.
            let root = [head[0] - 0.6, side * 1.8, head[2] + 2.0];
            let fork = [root[0] - 1.0, side * 5.4, root[2] + 1.6];
            let top = [root[0] - 1.6, side * 8.0, root[2] + 3.4];
            f.chain(&[(root, 0.8), (fork, 0.8), (top, 0.5)], HORN);
            f.chain(&[(fork, 0.6), ([fork[0] + 1.4, side * 4.8, fork[2] + 2.2], 0.5)], HORN);
            f.chain(&[(fork, 0.6), ([fork[0] - 2.2, side * 6.4, fork[2] + 1.8], 0.5)], HORN);
        }
    })
}

/// Puskara, Sazkara's Bog witch: a hunched crone in a ragged plum cloak
/// mottled with moss, a hump on her back, a sallow hooked nose and one red
/// eye under a great crooked hat dripping weed, and a crooked staff with a
/// lantern on its hook. Rearing, she straightens and lifts it; calling, she
/// thrusts it out and it flares.
pub fn bog_witch() -> Vec<Canvas> {
    const CLOAK: Ramp = [PLUM, PLUM, VIOLET];
    const HAT: Ramp = [BARK_DARK, BARK, TAN];
    const FACE: Ramp = [TAN, SAND_LIGHT, SAND_LIGHT];
    summoner(|f, act| {
        let Act { pose, rears, calls, rise } = act;
        let sway = pose.swing * 1.5;
        let up = if rears { 1.6 } else { rise };
        cloth(
            f,
            &[
                ([-1.0 - pose.late * 0.6, sway, 0.2], 7.2),
                ([-0.8, 0.0, 7.0 + up], 5.4),
                ([-0.2, 0.0, 13.0 + up], 3.2),
            ],
            1.6,
            [PLUM, PLUM, VIOLET],
        );
        // The hump, patched and mossy.
        f.ball([-3.0, 0.0, 11.6 + up], 4.4, CLOAK);
        for (x, y, z) in [(-6.4, 1.4, 13.6), (-5.4, -2.6, 13.8), (-4.0, 3.6, 13.4), (-7.0, -0.8, 11.2)] {
            f.ball([x, y, z + up], 0.9, [GREEN, GRASS, LIME]);
        }
        beads(f, [-0.9, 0.0, 6.0 + up], 5.9, [GREEN, PLUM]);
        // Her staff, crooked, and the lantern on its hook.
        let (raise, ahead) = if rears {
            (3.0, 0.5)
        } else if calls {
            (1.4, 1.6)
        } else {
            (pose.late * 0.4, 0.0)
        };
        let hand = [4.0 + ahead, 6.4, 9.6 + raise];
        f.chain(&[([0.4, 3.4, 11.6 + up], 1.9), (hand, 1.6)], CLOAK);
        f.ball([hand[0] + 0.8, hand[1] + 0.6, hand[2]], 1.0, FACE);
        let (x, y) = (hand[0] + 0.8, 7.2);
        f.chain(
            &[
                ([x, y, 0.6 + raise], 0.6),
                ([x - 0.6, y, 10.0 + raise], 0.6),
                ([x, y + 0.4, 18.6 + raise], 0.6),
                ([x + 1.0, y + 0.8, 20.4 + raise], 0.6),
                ([x + 2.4, y + 0.8, 20.2 + raise], 0.5),
            ],
            [BARK_DARK, BARK, TAN],
        );
        let lamp = [x + 2.6, y + 0.4 + pose.swing * 0.5, 16.8 + raise];
        f.line([x + 2.6, y + 0.8, 20.0 + raise], lamp, STONE_DARK);
        f.ball(
            lamp,
            if calls { 2.5 } else { 1.7 },
            if calls { [VENOM, CREAM, WHITE] } else { [LIME, VENOM, CREAM] },
        );
        f.ball([lamp[0], lamp[1], lamp[2] + 1.7], 0.8, [COAL, STONE_DARK, STONE]);
        if calls {
            for (dx, dy) in ROUND.into_iter().step_by(2) {
                f.dot([lamp[0] + dx * 3.0, lamp[1] + dy * 3.0, lamp[2]], VENOM);
            }
        }
        // Her other hand: tucked in, or clawing at the air.
        let claw = if rears {
            [4.0, -6.0, 15.0]
        } else if calls {
            [6.4, -5.6, 12.4]
        } else {
            [4.6, -3.2 + pose.swing * 0.4, 9.0]
        };
        f.chain(&[([0.4, -3.4, 11.6 + up], 1.9), (claw, 1.4)], CLOAK);
        f.ball([claw[0] + 0.9, claw[1], claw[2] + 0.6], 1.0, FACE);
        // Her face, low and forward, and the hooked nose.
        let head = [3.2 + pose.thrust * 0.9, 0.0, 14.8 + up * 1.2];
        f.ball(head, 2.9, FACE);
        f.chain(
            &[([head[0] + 2.4, 0.0, head[2] + 0.2], 0.9), ([head[0] + 4.4, 0.0, head[2] - 1.2], 0.6)],
            FACE,
        );
        f.dot([head[0] + 2.4, -1.5, head[2] + 0.8], RED);
        f.dot([head[0] + 2.4, 1.5, head[2] + 0.8], if rears || calls { RED } else { BARK_DARK });
        for side in [-0.6, 0.6] {
            f.dot([head[0] + 2.4, side, head[2] - 1.9], if calls { MAROON } else { BARK });
        }
        // The hat: a wide brim, a band, and a crooked peak.
        let brim = [head[0] - 1.4, 0.0, head[2] + 2.9];
        round(f, brim, [1.0, 0.0, 0.06], [0.0, 1.0, 0.0], 6.2, [BARK_DARK, BARK]);
        let bend = pose.swing * 0.5;
        f.chain(
            &[
                ([brim[0] - 0.2, 0.0, brim[2] + 1.0], 2.9),
                ([brim[0] - 1.0, bend * 0.4, brim[2] + 4.0], 1.8),
                ([brim[0] - 3.2, bend, brim[2] + 6.4], 1.1),
                ([brim[0] - 5.8, bend * 1.6, brim[2] + 6.2], 0.6),
            ],
            HAT,
        );
        beads(f, [brim[0] - 0.2, 0.0, brim[2] + 1.0], 2.9, [GOLD, CREAM]);
        for i in [1, 4, 6, 9] {
            let (dx, dy) = ROUND[i];
            let edge = [brim[0] + dx * 6.0, dy * 6.0, brim[2]];
            f.line(edge, [edge[0], edge[1] + pose.late * 0.4, edge[2] - 2.2], GREEN);
        }
    })
}

/// Emsana, Sazkara's Leech mother: a bloated ringed leech coiled in a mound,
/// her red underside to the ground, her neck reared to a great round mouth
/// ringed with teeth, her brood clinging to her coils. Rearing, she swells
/// and throws her mouth back; calling, it gapes wide and lunges.
pub fn leech_mother() -> Vec<Canvas> {
    const SLIME: Ramp = [PLUM, VIOLET, VIOLET];
    const RINGED: Ramp = [COAL, PLUM, PLUM];
    const UNDER: Ramp = [MAROON, RED, CORAL];
    summoner(|f, act| {
        let Act { pose, rears, calls, .. } = act;
        let heave = [pose.swing, pose.late, -pose.swing, -pose.late];
        let swell = if rears { 0.5 } else { 0.0 };
        // Her red underside spreads under the coils; two rounds of them.
        for (x, y) in ROUND {
            f.ball([x * 6.6 - 1.0, y * 7.2, 1.5], 1.9, UNDER);
        }
        for (i, (x, y)) in ROUND.into_iter().enumerate() {
            let up = heave[i % 4] * 0.45;
            let hide = if i % 3 == 0 { RINGED } else { SLIME };
            f.ball([x * 6.0 - 1.0, y * 6.6, 4.4 + up], 3.0 + swell, hide);
        }
        for (i, (x, y)) in ROUND.into_iter().enumerate() {
            let hide = if i % 3 == 1 { RINGED } else { SLIME };
            f.ball([x * 3.2 - 1.4, y * 3.6, 7.8 + heave[(i + 1) % 4] * 0.4], 2.8 + swell, hide);
        }
        // Her tail lies out behind.
        f.chain(
            &[
                ([-6.0, 3.0, 3.0], 2.2),
                ([-9.4, 1.0 + pose.swing, 2.4], 1.5),
                ([-11.4, -1.6 + pose.late, 3.4], 0.7),
            ],
            SLIME,
        );
        // The neck, ringed, in an S.
        let sway = pose.swing * 1.1;
        let (reach, high) = if rears {
            (-2.6, 1.6)
        } else if calls {
            (3.0, -1.6)
        } else {
            (0.0, pose.late * 0.3)
        };
        let joints = [
            [-1.4, 0.0, 9.0],
            [-2.0 + reach * 0.3, sway * 0.4, 12.4],
            [-1.0 + reach * 0.6, sway * 0.8, 15.6 + high * 0.6],
            [1.4 + reach, sway, 18.4 + high],
        ];
        for (i, pair) in joints.windows(2).enumerate() {
            f.chain(&[(pair[0], 3.0 - i as f32 * 0.2), (pair[1], 2.8 - i as f32 * 0.2)], SLIME);
            let [x, y, z] = pair[1];
            f.ball([x - 0.1, y, z - 1.4], 3.05 - i as f32 * 0.2, RINGED);
            f.ball([x + 1.4, y, z - 0.6], 1.9, UNDER);
        }
        // The mouth: a lip, a ring of teeth, and the red throat.
        let [x, y, z] = joints[3];
        let wide = if calls {
            4.6
        } else if rears {
            3.4
        } else {
            3.9
        };
        let tilt = if rears { 0.5 } else { 0.15 };
        f.ball([x, y, z], 3.2, SLIME);
        // The way it looks: ahead, and up as she rears.
        let (out, up) = ([1.0, 0.0, tilt], [-tilt, 0.0, 1.0]);
        let at =
            |far: f32, a: f32, b: f32| [x + out[0] * far + up[0] * b, y + a, z + out[2] * far + up[2] * b];
        for (a, b) in ROUND {
            f.ball(at(1.8, a * wide * 0.82, b * wide * 0.82), 1.1, [MAROON, VIOLET, VIOLET]);
        }
        round(f, at(3.3, 0.0, 0.0), [0.0, 1.0, 0.0], up, wide * 0.86, [COAL; 2]);
        for (i, (a, b)) in ROUND.into_iter().enumerate() {
            if i % 2 == 0 || calls {
                f.dot(at(3.5, a * wide * 0.72, b * wide * 0.72), WHITE);
            }
        }
        round(f, at(3.7, 0.0, 0.0), [0.0, 1.0, 0.0], up, wide * 0.5, [RED, CORAL]);
        f.dot(at(4.0, 0.0, 0.0), if calls { COAL } else { MAROON });
        if calls {
            f.dot(at(4.0, 0.8, 0.0), COAL);
            f.dot(at(4.0, 0.0, 0.8), COAL);
        }
        // Her brood, squirming.
        let wriggle = pose.late * 0.8;
        for (from, to) in [
            ([3.0, 7.6, 7.0], [2.0, 9.4 + wriggle * 0.4, 9.4]),
            ([-5.0, -7.0, 7.0], [-6.6, -8.2 + wriggle * 0.4, 9.6]),
            ([3.4, -6.4, 7.0], [5.6, -7.2 + wriggle * 0.6, 8.6]),
        ] {
            f.chain(&[(from, 1.2), (to, 0.9)], [MAROON, MAROON, RED]);
            f.dot([to[0], to[1], to[2] + 0.6], CORAL);
        }
    })
}

/// Cinkagan, Kulzar's Imp lord: a fat red imp with a coral pot belly and a
/// gold belt, a wide grin of fangs, great horns sweeping out from under a
/// crown of fire, bat wings, an arrow-tipped tail, goat legs and a gold
/// sceptre crowned with a fire orb. Rearing, he spreads his wings and lifts
/// it; calling, he thrusts it out ablaze.
pub fn imp_lord() -> Vec<Canvas> {
    const RIND: Ramp = [MAROON, RED, RED];
    const PAUNCH: Ramp = [RED, CORAL, CORAL];
    const HORN: Ramp = [SAND, SAND_LIGHT, CREAM];
    summoner(|f, act| {
        let Act { pose, rears, calls, rise } = act;
        let step = if rears || calls { 0.0 } else { pose.swing };
        // Goat legs, stepping.
        for side in [-1.0, 1.0] {
            let stride = step * side * 2.0;
            let hoof = [stride + 0.6, side * 2.8, 0.9 + (pose.late * side).max(0.0) * 0.9];
            f.chain(&[([-0.4, side * 2.8, 6.0], 2.0), ([-1.4 + stride * 0.5, side * 3.0, 3.2], 1.2)], RIND);
            f.chain(&[([-1.4 + stride * 0.5, side * 3.0, 3.2], 1.1), (hoof, 0.9)], RIND);
            f.ball([hoof[0] + 0.3, hoof[1], hoof[2]], 1.1, [COAL, COAL, STONE_DARK]);
        }
        // The tail, its arrow up.
        let tip = [-9.6, pose.swing * 2.2, 8.4 + pose.late * 0.6];
        f.chain(&[([-3.0, 0.0, 6.0], 1.1), ([-6.8, pose.swing, 3.6], 0.8), (tip, 0.6)], RIND);
        f.fin(
            [
                [tip[0], tip[1] - 1.8, tip[2]],
                [tip[0] - 0.6, tip[1], tip[2] + 3.0],
                [tip[0], tip[1] + 1.8, tip[2]],
            ],
            [RED, CORAL],
        );
        // The belly.
        f.ball([-0.6, 0.0, 9.4 + rise], 5.0, RIND);
        f.ball([0.9, 0.0, 9.0 + rise], 4.4, PAUNCH);
        beads(f, [0.0, 0.0, 6.6 + rise], 4.9, [GOLD, GOLD]);
        f.ball([5.0, 0.0, 6.4 + rise], 0.9, [ORANGE, CREAM, CREAM]);
        f.dot([5.6, 0.0, 9.4 + rise], MAROON);
        // Wings: three fingers of skin from each shoulder.
        let beat = if rears { 1.0 } else { pose.beat * 0.55 };
        for side in [-1.0, 1.0] {
            let at = |x: f32, out: f32, z: f32| {
                [x - out * 0.25, side * (2.6 + out), 13.0 + rise + z + beat * out * 0.34]
            };
            let (root, wrist) = (at(-3.0, 0.0, 0.0), at(-3.8, 5.6, 3.6));
            let tips = [at(-4.4, 9.8, 2.0), at(-5.2, 8.6, -4.0), at(-5.2, 5.0, -6.0)];
            let hip = [-3.6, side * 2.4, 8.0 + rise];
            f.fin([wrist, tips[0], tips[1]], [MAROON, CORAL]);
            f.fin([wrist, tips[1], tips[2]], [MAROON, RED]);
            f.fin([wrist, tips[2], hip], [MAROON, CORAL]);
            f.fin([root, wrist, hip], [MAROON, RED]);
            f.chain(&[(root, 0.9), (wrist, 0.7)], RIND);
            for finger in tips {
                f.line(wrist, finger, MAROON);
            }
        }
        // His arms: a sceptre in the left, the right beckoning.
        let (raise, ahead) = if rears {
            (4.6, 0.0)
        } else if calls {
            (2.4, 3.6)
        } else {
            (pose.late * 0.5, 0.0)
        };
        let hand = [3.4 + ahead, 6.8, 9.4 + raise];
        f.chain(&[([0.0, 4.2, 11.4 + rise], 1.5), (hand, 1.3)], RIND);
        f.chain(
            &[([hand[0] + 0.6, 7.2, 2.4 + raise], 0.6), ([hand[0] + 0.6, 7.2, 14.6 + raise], 0.6)],
            [ORANGE, GOLD, CREAM],
        );
        let orb = [hand[0] + 0.6, 7.2, 16.4 + raise];
        flame(
            f,
            orb,
            if calls {
                2.5
            } else if rears {
                2.1
            } else {
                1.7
            },
            pose.late * 0.5,
        );
        let palm = if rears {
            [2.6, -7.0, 14.4]
        } else if calls {
            [6.6, -5.4, 12.6]
        } else {
            [3.8, -6.0, 8.8 - pose.late * 0.6]
        };
        f.chain(&[([0.0, -4.2, 11.4 + rise], 1.5), (palm, 1.3)], RIND);
        if rears || calls {
            flame(f, [palm[0] + 0.4, palm[1], palm[2] + 1.6], 1.2, 0.0);
        }
        // The head: a wide grin under horns and a crown of fire.
        let head = [1.4 + pose.thrust * 0.8, 0.0, 16.6 + rise];
        f.ball(head, 3.8, RIND);
        let (x, z) = (head[0], head[2]);
        for side in [-1.0, 1.0] {
            f.line([x + 2.9, side * 2.4, z + 1.6], [x + 3.5, side * 0.8, z + 1.0], COAL);
            f.dot([x + 3.4, side * 1.6, z + 0.2], CREAM);
            f.dot([x + 3.0, side * 2.4, z + 0.3], GOLD);
            let ear = [x - 0.2, side * 5.4, z + 0.8];
            f.fin([[x + 0.6, side * 3.2, z + 1.0], ear, [x - 0.4, side * 3.2, z - 0.8]], [MAROON, RED]);
            let brow = [x - 0.8, side * 3.0, z + 2.6];
            let bend = [x - 1.0, side * 5.8, z + 3.2];
            f.chain(&[(brow, 0.9), (bend, 0.8), ([x - 0.4, side * 7.4, z + 6.0], 0.4)], HORN);
        }
        let grin = if calls { [-1.2, -2.0, -2.8].as_slice() } else { [-1.6].as_slice() };
        for &down in grin {
            for i in -2..=2 {
                let y = i as f32;
                let edge = down == grin[0];
                let color = if edge && i % 2 == 0 { WHITE } else { COAL };
                f.dot([x + 3.5 - y.abs() * 0.35, y, z + down], color);
            }
        }
        for (i, (dx, dy)) in ROUND.into_iter().enumerate().step_by(2) {
            let tall = if i % 4 == 0 { 2.6 } else { 1.8 } + if rears || calls { 1.0 } else { 0.0 };
            let foot = [x + dx * 1.9 - 0.3, dy * 1.9, z + 3.7];
            f.ball(foot, 0.9, [ORANGE, GOLD, GOLD]);
            f.line(foot, [foot[0], foot[1] + pose.late * 0.4, foot[2] + tall], ORANGE);
        }
    })
}

/// Tokmak, the Goblin King of Yarpak, drawn in greens and worn in his
/// goblins' violet: a fat goblin under a three-pointed gold crown set with a
/// ruby, long ears out to the sides, a toothy grin over a round belly and a
/// gold belt, a mantle of autumn leaves over a cloak of bark, and a thorn
/// sceptre with a venom-green bud. Rearing, he lifts it; calling, he
/// bellows and the bud bursts open.
pub fn goblin_king() -> Vec<Canvas> {
    const SKIN: Ramp = [GREEN, GRASS, LIME];
    const BELLY: Ramp = [GRASS, LIME, LIME];
    const LEAVES: [Ramp; 3] = [[MAROON, RED, CORAL], [RED, ORANGE, GOLD], [ORANGE, GOLD, CREAM]];
    summoner(|f, act| {
        let Act { pose, rears, calls, rise } = act;
        let step = if rears || calls { 0.0 } else { pose.swing };
        for side in [-1.0, 1.0] {
            let foot = [1.6 + step * side * 1.8, side * 2.8, 1.2 + (pose.late * side).max(0.0) * 0.8];
            f.chain(&[([0.4, side * 2.8, 4.4], 2.0), (foot, 1.4)], SKIN);
            f.chain(
                &[(foot, 1.5), ([foot[0] + 2.2, foot[1] + side * 0.4, 1.0], 1.1)],
                [BARK_DARK, BARK, TAN],
            );
        }
        // The cloak, open at the front, its hem of fallen leaves.
        let sway = pose.swing * 1.5;
        let drape = |x: f32, y: f32, r: f32, z: f32, by: f32| [x * r - 1.6, y * r + by, z];
        for i in 2..10 {
            let ((ax, ay), (bx, by)) = (ROUND[i], ROUND[i + 1]);
            let low = [drape(ax, ay, 7.4, 1.6, sway), drape(bx, by, 7.4, 1.6, sway)];
            let high = [drape(ax, ay, 4.4, 14.0 + rise, 0.0), drape(bx, by, 4.4, 14.0 + rise, 0.0)];
            let colors = [BARK_DARK, if i % 2 == 0 { BARK } else { TAN }];
            f.fin([low[0], low[1], high[0]], colors);
            f.fin([high[0], high[1], low[1]], colors);
            f.ball([low[0][0], low[0][1], 1.6], 1.1, LEAVES[i % 3]);
        }
        // The belly over a gold belt.
        f.ball([0.2, 0.0, 8.0 + rise], 5.2, SKIN);
        f.ball([1.8, 0.0, 8.2 + rise], 4.2, BELLY);
        beads(f, [0.4, 0.0, 5.6 + rise], 5.2, [GOLD, GOLD]);
        f.ball([5.4, 0.0, 5.4 + rise], 1.0, [ORANGE, CREAM, CREAM]);
        f.dot([6.2, 0.0, 9.0 + rise], GREEN);
        // The mantle.
        for (i, (x, y)) in ROUND.into_iter().enumerate() {
            f.ball([x * 3.4 - 0.4, y * 5.0, 12.6 + rise], 1.7, LEAVES[i % 3]);
        }
        // The sceptre, and the fist he shakes.
        let (raise, ahead) = if rears {
            (4.4, 0.0)
        } else if calls {
            (2.6, 3.2)
        } else {
            (pose.late * 0.5, 0.0)
        };
        let hand = [3.8 + ahead, 7.0, 8.6 + raise];
        f.chain(&[([0.4, 4.6, 11.6 + rise], 1.6), (hand, 1.5)], SKIN);
        let shaft = [hand[0] + 0.8, 7.4];
        f.chain(
            &[([shaft[0], shaft[1], 1.6 + raise], 0.6), ([shaft[0], shaft[1], 15.6 + raise], 0.6)],
            [BARK_DARK, BARK, TAN],
        );
        let bud = [shaft[0], shaft[1], 17.4 + raise];
        for (i, (y, z)) in ROUND.into_iter().enumerate().step_by(2) {
            let far = if calls { 3.6 } else { 2.4 };
            let x = if i % 4 == 0 { 0.7 } else { -0.7 };
            f.line(bud, [bud[0] + x * far, bud[1] + y * far * 0.8, bud[2] + z * far], RED);
        }
        f.ball(
            bud,
            if calls { 2.2 } else { 1.5 },
            if calls { [VENOM, CREAM, WHITE] } else { [MAROON, VENOM, VENOM] },
        );
        let fist = if rears {
            [2.8, -7.4, 14.0]
        } else if calls {
            [7.0, -5.4, 11.6]
        } else {
            [4.2, -6.2, 8.0 - pose.late * 0.6]
        };
        f.chain(&[([0.4, -4.6, 11.6 + rise], 1.6), (fist, 1.5)], SKIN);
        // The head: wide, long-eared, grinning.
        let (x, z) = (1.8 + pose.thrust * 0.8, 16.4 + rise);
        f.chain(&[([x, -1.4, z], 3.4), ([x, 1.4, z], 3.4)], SKIN);
        f.ball([x + 3.4, 0.0, z - 0.2], 0.9, BELLY);
        let flap = pose.late * 0.6;
        for side in [-1.0, 1.0] {
            let ear = [x - 1.0, side * 10.4, z + 2.4 + flap];
            f.fin([[x + 0.8, side * 4.2, z + 1.4], ear, [x - 0.4, side * 4.0, z - 1.6]], [GREEN, LIME]);
            f.line([x + 0.8, side * 4.2, z + 1.4], ear, GRASS);
            f.dot([x + 3.1, side * 1.8, z + 0.6], GOLD);
            f.dot([x + 3.0, side * 2.7, z + 0.6], GOLD);
            f.line([x + 2.9, side * 3.2, z + 2.0], [x + 3.2, side * 1.4, z + 1.4], COAL);
        }
        let grin = if calls { [-1.4, -2.2, -3.0].as_slice() } else { [-2.0].as_slice() };
        for &down in grin {
            for i in -3..=3 {
                let y = i as f32 * 0.9;
                let tooth = down == grin[0] && i % 2 == 0;
                f.dot([x + 3.2 - y.abs() * 0.2, y, z + down], if tooth { WHITE } else { COAL });
            }
        }
        // The crown.
        for (i, (dx, dy)) in ROUND.into_iter().enumerate() {
            let foot = [x + dx * 2.7 - 0.2, dy * 3.6, z + 3.7];
            f.ball(foot, 0.8, [ORANGE, GOLD, GOLD]);
            if i % 3 == 0 {
                f.chain(
                    &[(foot, 0.8), ([foot[0] + dx * 0.4, foot[1] + dy * 0.6, z + 6.7], 0.5)],
                    [ORANGE, GOLD, CREAM],
                );
            }
        }
        f.dot([x + 3.4, 0.0, z + 4.0], RED);
    })
}

/// Kozhan, Kulzar's Cinder Caller: a fire priest in a long robe of pale
/// homespun with a gold hem, a maroon stole stitched in gold, a maroon hood
/// round a mask of pale bone with a red brand, two grey horns, and fire
/// burning in both bare hands, held out wide. Rearing, the priest lifts
/// both; calling, throws them forward and the flames leap.
pub fn cinder_caller() -> Vec<Canvas> {
    const ROBE: Ramp = [BARK, TAN, SAND];
    const HOOD: Ramp = [MAROON, MAROON, RED];
    const MASK: Ramp = [SAND, SAND_LIGHT, CREAM];
    const HORN: Ramp = [STONE_DARK, STONE, STONE_LIGHT];
    summoner(|f, act| {
        let Act { pose, rears, calls, rise } = act;
        let hem = [-pose.late * 0.6, pose.swing * 1.5, 0.4];
        cloth(f, &[(hem, 6.0), ([0.0, 0.0, 6.8 + rise], 3.9), ([0.0, 0.0, 14.0 + rise], 3.0)], 0.0, ROBE);
        for (i, (x, y)) in ROUND.into_iter().enumerate() {
            let (nx, ny) = ROUND[(i + 1) % 12];
            let at = |x: f32, y: f32| [hem[0] + x * 6.1, hem[1] + y * 6.1, 1.0];
            f.line(at(x, y), at(nx, ny), if i % 2 == 0 { GOLD } else { ORANGE });
        }
        // The stole, down the front and a tail of it down the back.
        for side in [-1.0, 1.0] {
            let path = [[2.9 * side, 13.6 + rise], [4.1 * side, 6.8 + rise], [6.2 * side + hem[0], 1.8]];
            for (from, to) in [(path[0], path[1]), (path[1], path[2])] {
                for (y, color) in [(-1.0, MAROON), (0.0, GOLD), (1.0, MAROON)] {
                    let sway = |z: f32| y + hem[1] * (1.0 - z / 14.0);
                    f.line([from[0], sway(from[1]), from[1]], [to[0], sway(to[1]), to[1]], color);
                }
            }
        }
        // Arms out wide, wide-sleeved, a fire in each hand.
        for side in [-1.0, 1.0] {
            let bob = pose.swing * side * 0.6;
            let hand = if rears {
                [1.0, side * 8.0, 17.4]
            } else if calls {
                [7.0, side * 6.4, 13.4]
            } else {
                [2.6, side * 9.0, 11.0 + bob]
            };
            let shoulder = [0.0, side * 2.8, 12.6 + rise];
            let cuff = crate::sculpt::between(shoulder, hand, 0.8);
            f.chain(&[(shoulder, 1.6), (cuff, 1.9)], ROBE);
            f.ball([cuff[0], cuff[1], cuff[2] - 0.8], 1.8, [MAROON, MAROON, GOLD]);
            f.ball(hand, 1.1, [TAN, SAND, SAND_LIGHT]);
            let size = if calls {
                2.4
            } else if rears {
                2.0
            } else {
                1.5 + pose.late * side * 0.2
            };
            flame(f, [hand[0] + 0.4, hand[1] + side * 0.4, hand[2] + 1.0 + size * 0.7], size, bob);
        }
        // The hood, the mask and the horns.
        let head = [0.6 + pose.thrust * 0.8, 0.0, 17.4 + rise];
        f.ball([head[0] - 0.6, 0.0, head[2]], 3.6, HOOD);
        f.chain(
            &[([head[0] - 1.6, 0.0, head[2] + 1.0], 2.6), ([head[0] - 4.6, 0.0, head[2] - 0.6], 0.9)],
            HOOD,
        );
        f.ball([head[0] + 1.6, 0.0, head[2] - 0.3], 2.8, MASK);
        let (x, z) = (head[0] + 4.1, head[2]);
        for side in [-1.0, 1.0] {
            let glow = if rears || calls { GOLD } else { RED };
            f.dot([x - 0.2, side * 1.4, z + 0.2], glow);
            f.dot([x - 0.5, side * 2.1, z + 0.2], OUTLINE);
            f.dot([x - 0.2, side * 1.4, z - 0.9], BARK_DARK);
            let brow = [head[0] - 0.2, side * 2.6, head[2] + 2.2];
            let bend = [head[0] - 1.4, side * 5.4, head[2] + 3.6];
            f.chain(&[(brow, 1.0), (bend, 0.8), ([head[0] - 1.4, side * 6.4, head[2] + 7.0], 0.4)], HORN);
        }
        f.dot([x - 0.4, 0.0, z + 1.6], RED);
        f.dot([x - 0.1, 0.0, z + 0.7], RED);
        if calls {
            f.dot([x, -0.5, z - 1.7], COAL);
            f.dot([x, 0.5, z - 1.7], COAL);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FACINGS;
    use crate::sheets::companion::{BREATH, FLIGHT};

    const PER: usize = FLIGHT + BREATH;

    fn summoners() -> [(&'static str, Vec<Canvas>); 6] {
        [
            ("shaman", frost_shaman()),
            ("witch", bog_witch()),
            ("mother", leech_mother()),
            ("imp lord", imp_lord()),
            ("goblin king", goblin_king()),
            ("cinder caller", cinder_caller()),
        ]
    }

    /// Nothing is cut off at the picture's edge, whichever way it turns.
    #[test]
    fn every_summoner_fits_its_picture() {
        let mut cut = Vec::new();
        for (name, frames) in summoners() {
            assert_eq!(frames.len(), FACINGS * PER, "{name}");
            for (i, frame) in frames.iter().enumerate() {
                let last = frame.width() as i32 - 1;
                let over = (0..=last)
                    .flat_map(|k| [(k, 0), (k, last), (0, k), (last, k)])
                    .find(|&(x, y)| ![[0; 4], OUTLINE].contains(&frame.get(x, y)));
                cut.extend(over.map(|at| (name, i / PER, i % PER, at)));
            }
        }
        assert!(cut.is_empty(), "(who, facing, frame, where): {cut:?}");
    }

    /// Every frame moves, and rearing up and calling are poses of their own
    /// on every side.
    #[test]
    fn every_summoner_calls_as_it_never_drifts() {
        for (name, frames) in summoners() {
            for (facing, side) in frames.chunks(PER).enumerate() {
                for (i, frame) in side.iter().enumerate() {
                    let same = side.iter().filter(|other| *other == frame).count();
                    assert_eq!(same, 1, "{name}: facing {facing}, frame {i}");
                }
            }
        }
    }
}
