//! The sentinels, sculpted once and drawn from every side
//! ([`crate::sculpt`]) as the elder dragons are ([`super::dragons`]): Sinbek,
//! the Tomb guardian (#193); Yeltun, the Ash wraith queen (#195); and the
//! encore's Buzgoz, the Ice Watcher, and Sazgoz, the Reed Watcher (#359).
//!
//! Each facing holds a cycle of moving, then the two poses of a sweep: its
//! eyes kindling as it winds up, and blazing while its beams turn.
//!
//! Measures are in pixels.

use super::companion::{Age, Figure, dragon};
use crate::canvas::Canvas;
use crate::palette::{
    BARK, BARK_DARK, BLUE, COAL, CREAM, FROST, GOLD, GRASS, GRASS_SHADE, ICE, LIME, NAVY, ORANGE, RED, SKY,
    STEEL, STONE, STONE_DARK, STONE_LIGHT, TAN, VENOM, WHITE,
};
use crate::sculpt::{Point, Ramp};

/// A picture 32 pixels a side, its figure measured in pixels.
const SENTINEL: Age = Age { size: 32, scale: 1.0, head: 1.0, neck: 0.0, wing: 1.0 };

const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The eight points round a circle.
const ROUND: [(f32, f32); 8] =
    [(1.0, 0.0), (D, D), (0.0, 1.0), (-D, D), (-1.0, 0.0), (-D, -D), (0.0, -1.0), (D, -D)];

/// A squared block from `foot` to `top` (the middles of its two ends), each
/// end as far to its sides as given: forward and to the left.
fn block(f: &mut Figure, foot: (Point, [f32; 2]), top: (Point, [f32; 2]), ramp: Ramp) {
    let ring = |([x, y, z], [deep, wide]): (Point, [f32; 2])| {
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].map(|(a, b)| [x + a * deep, y + b * wide, z])
    };
    let (low, high) = (ring(foot), ring(top));
    for i in 0..4 {
        let next = (i + 1) % 4;
        f.fin([low[i], low[next], high[next]], [ramp[0], ramp[1]]);
        f.fin([low[i], high[next], high[i]], [ramp[0], ramp[1]]);
    }
    f.fin([high[0], high[1], high[2]], [ramp[2]; 2]);
    f.fin([high[0], high[2], high[3]], [ramp[2]; 2]);
}

/// Sinbek, the Tomb guardian: a sphinx of dark slate risen from its
/// plinth, stalking on four heavy legs, bands of gold round its body and
/// glowing cracks in its flanks, its stern face framed by a headdress striped
/// gold and navy, with a cobra at its brow and a braided beard. Its eyes and
/// cracks glow; they blaze white and gold as it sweeps.
pub fn tomb_guardian() -> Vec<Canvas> {
    const SLATE: Ramp = [STONE_DARK, STONE, STONE];
    const FACE: Ramp = [STONE_LIGHT, STONE_LIGHT, STEEL];
    const GILT: Ramp = [ORANGE, GOLD, GOLD];
    const CLOTH: Ramp = [NAVY, NAVY, BLUE];
    dragon(Age { scale: 1.14, ..SENTINEL }, 4.8, |f, pose| {
        f.lift = 0.0;
        let (still, reach) = (pose.thrust != 0.0, pose.thrust);
        let kindled = pose.roars || reach < 0.0;
        let crack = if pose.roars {
            CREAM
        } else if kindled || pose.swing > 0.5 {
            GOLD
        } else {
            ORANGE
        };
        // It sinks on its haunches to sweep.
        let sink = 1.8 + if still { 1.2 } else { pose.late.abs() * 0.4 };
        for (x, side, step) in [(4.5, 1.0, 1.0), (-6.0, 1.0, -1.0), (4.5, -1.0, -1.0), (-6.0, -1.0, 1.0)] {
            let stride = if still { 0.0 } else { pose.swing * step * 1.8 };
            let up = if still { 0.0 } else { (pose.late * step).max(0.0) * 1.3 };
            let foot = [x + stride, side * 4.3, 1.4 + up];
            f.chain(&[([x, side * 3.8, 7.0 - sink], 2.6), (foot, 1.7)], SLATE);
            f.ball([foot[0] + 1.3, foot[1], foot[2] - 0.2], 1.5, FACE);
        }
        let tip = [-11.0, pose.late * 2.0, 12.0];
        f.chain(&[([-8.0, 0.0, 9.0 - sink], 1.3), ([-11.0, pose.swing, 7.5 - sink], 0.9), (tip, 0.8)], SLATE);
        f.ball(tip, 1.3, GILT);
        for y in [-0.9, 0.9] {
            f.chain(&[([-5.5, y, 9.0 - sink], 4.1), ([4.0, y, 9.6 - sink], 4.4)], SLATE);
        }
        // Gold bands over its back, and the cracks between them.
        for x in [-6.4, -2.0] {
            let at = |(y, z): (f32, f32)| [x, y * 5.2, 9.2 - sink + z * 4.4];
            for (a, b) in
                [((-1.0, -0.2), (-D, D)), ((-D, D), (0.0, 1.0)), ((0.0, 1.0), (D, D)), ((D, D), (1.0, -0.2))]
            {
                f.line(at(a), at(b), GOLD);
            }
        }
        for side in [-1.0, 1.0] {
            f.line([-4.6, side * 4.9, 11.0 - sink], [-3.6, side * 5.2, 8.4 - sink], crack);
            f.line([-3.6, side * 5.2, 8.4 - sink], [-4.4, side * 4.9, 7.0 - sink], crack);
            f.line([0.4, side * 5.3, 10.0 - sink], [1.6, side * 5.2, 7.4 - sink], crack);
        }
        // The headdress: striped bands one on another, its lappets falling
        // to the breast.
        let head = [6.4 + reach * 1.2, pose.swing * 0.3, 17.6 - sink + reach.max(0.0) * 0.8];
        let [x, y, z] = head;
        f.chain(&[([3.6, 0.0, 10.0 - sink], 3.8), ([x - 1.0, y, z - 3.0], 3.0)], SLATE);
        for (i, (up, r)) in
            [(-4.4, 3.2), (-2.6, 3.6), (-0.8, 3.7), (1.0, 3.4), (2.4, 2.8)].into_iter().enumerate()
        {
            let wide = [3.0, 2.6, 2.0, 1.4, 0.8][i];
            let ends = [-wide, wide].map(|side| ([x - 2.4, y + side, z + up], r));
            f.chain(&ends, if i % 2 == 0 { GILT } else { CLOTH });
        }
        for side in [-1.0, 1.0] {
            for (i, down) in [1.6, 3.2, 4.8, 6.4, 8.0].into_iter().enumerate() {
                f.ball(
                    [x + 0.2, y + side * (4.4 + down * 0.1), z - down],
                    1.5,
                    if i % 2 == 0 { CLOTH } else { GILT },
                );
            }
        }
        // The face, its beard and the cobra at its brow.
        f.chain(&[([x + 0.6, y, z + 0.2], 3.6), ([x + 1.0, y, z - 1.8], 3.0)], FACE);
        for (y_from, y_to) in [(-2.4, 0.0), (0.0, 2.4)] {
            f.line([x + 3.3, y + y_from, z + 2.2], [x + 3.6, y + y_to, z + 2.2], GOLD);
        }
        for side in [-1.0, 1.0] {
            let eye = [x + 4.0, y + side * 1.3, z + 0.5];
            f.line([eye[0], eye[1], eye[2] + 1.0], [eye[0] - 0.7, eye[1] + side, eye[2] + 1.0], COAL);
            let glow = match (pose.roars, kindled) {
                (true, _) => WHITE,
                (_, true) => CREAM,
                _ => ORANGE,
            };
            f.line(eye, [eye[0] - 0.7, eye[1] + side, eye[2]], glow);
            if pose.roars {
                // The glow spills down its cheeks.
                f.line(
                    [eye[0], eye[1] + side * 0.6, eye[2] - 0.9],
                    [eye[0], eye[1] + side * 0.6, eye[2] - 2.2],
                    GOLD,
                );
            }
        }
        f.line([x + 4.0, y - 0.8, z - 2.0], [x + 4.0, y + 0.8, z - 2.0], STONE_DARK);
        f.chain(&[([x + 3.2, y, z - 4.0], 1.0), ([x + 3.6, y, z - 6.4], 0.7)], GILT);
        f.line([x + 1.6, y, z + 3.2], [x + 2.2, y, z + 4.6], ORANGE);
        f.dot([x + 2.8, y, z + 4.8], RED);
    })
}

/// Yeltun, the Ash wraith queen: a tall shade adrift over the ground in a
/// gown of pale ash that frays to tatters at its hem, wide ragged sleeves
/// draped to bony hands, a gold clasp at her throat, and under a crown of
/// embers a hood with only dark and two burning eyes in it. She raises her
/// arms to call the wind, then casts them wide as it sweeps.
pub fn wraith_queen() -> Vec<Canvas> {
    const ASH: Ramp = [STONE, STONE_LIGHT, STEEL];
    dragon(SENTINEL, 4.8, |f, pose| {
        f.lift *= 0.7;
        let (sway, late) = (pose.swing, pose.late);
        let reach = pose.thrust;
        let kindled = pose.roars || reach < 0.0;
        // The gown, trailing behind her as she drifts.
        let hem = [-1.6, sway * 0.6, 4.2];
        let lean = reach * 1.2;
        f.chain(
            &[
                ([lean, 0.0, 16.0], 2.9),
                ([-0.2 + lean * 0.5, 0.0, 12.0], 3.0),
                ([-1.0, sway * 0.3, 7.5], 4.7),
                (hem, 5.7),
            ],
            ASH,
        );
        for (i, (x, y)) in ROUND.into_iter().enumerate() {
            // Pleats down it, and the tatters they end in.
            let wave = if i % 2 == 0 { sway } else { late };
            f.line([x * 3.1 - 0.2, y * 3.1, 12.0], [x * 5.6 + hem[0], y * 5.6 + hem[1], 5.0], STONE);
            for turn in [-0.3, 0.3] {
                let (x, y) = (x - y * turn, y + x * turn);
                let at = |out: f32, z: f32| [hem[0] + x * out, hem[1] + y * out, z];
                let (left, right) =
                    (at(5.6, 4.6), [hem[0] + (x - y * 0.36) * 5.6, hem[1] + (y + x * 0.36) * 5.6, 4.6]);
                let end = at(6.8 + wave * 0.6, 0.4 + turn * wave * 2.0);
                f.fin([left, right, [end[0] - 0.8, end[1], end[2]]], [STONE_DARK, STONE]);
            }
        }
        // Embers drifting up from the gown.
        for (i, (x, y)) in [(3.0, 5.0), (-5.0, 3.6), (2.6, -5.4), (-5.4, -3.0)].into_iter().enumerate() {
            let rise = [late, sway, -late, -sway][i] * 1.6;
            f.dot([x, y, 7.0 + rise], if i % 2 == 0 { ORANGE } else { GOLD });
        }
        // Sleeves: held out, thrown up to call, or cast wide and forward.
        for side in [-1.0, 1.0] {
            let drift = sway * side * 0.7;
            let shoulder = [lean, side * 2.6, 16.6];
            let (elbow, hand, low) = if pose.roars {
                ([3.6, side * 6.6, 17.0], [6.6, side * 10.2, 18.6], [-0.6, side * 9.6, 9.4])
            } else if reach < 0.0 {
                ([-0.6, side * 6.6, 18.4], [0.4, side * 9.6, 20.8], [-1.6, side * 10.2, 13.0])
            } else {
                (
                    [1.0, side * 6.4, 14.6 + drift],
                    [2.8, side * 9.4, 11.4 + drift],
                    [-1.4, side * 8.4, 5.6 - drift],
                )
            };
            f.fin([shoulder, elbow, low], [STONE, STONE_LIGHT]);
            f.fin([elbow, hand, low], [STONE, STONE_LIGHT]);
            f.line(low, [low[0], low[1], low[2] - 1.6], STONE);
            f.chain(&[(shoulder, 1.9), (elbow, 1.5), (hand, 1.1)], ASH);
            for finger in [-0.6, 0.6] {
                let from = [hand[0] + 0.8, hand[1] + side * 0.6, hand[2]];
                let tip = if kindled { 2.0 } else { -1.8 };
                f.line(from, [from[0] + 0.8, from[1] + finger, from[2] + tip], WHITE);
            }
        }
        // The hood, empty but for her eyes.
        let head = [0.4 + lean * 1.3, 0.0, 19.2];
        let [x, y, z] = head;
        f.chain(&[([x - 1.4, y, z - 2.6], 2.6), ([x - 0.4, y, z], 3.4)], ASH);
        f.chain(&[([x + 1.4, y, z - 0.8], 2.3), ([x + 1.5, y, z + 0.4], 2.4)], [COAL; 3]);
        for side in [-1.0, 1.0] {
            let eye = [x + 3.7, y + side * 1.2, z];
            let glow = if pose.roars {
                WHITE
            } else if kindled {
                CREAM
            } else {
                GOLD
            };
            f.dot(eye, glow);
            f.dot([eye[0] - 0.4, eye[1] + side, eye[2] + if kindled { 0.9 } else { 0.0 }], ORANGE);
        }
        f.dot([x + 2.4, y, z - 3.8], ORANGE);
        f.dot([x + 2.4, y, z - 4.6], GOLD);
        // Her crown of embers.
        for (i, (a, b)) in ROUND.into_iter().enumerate() {
            let foot = [x - 0.4 + a * 2.5, y + b * 2.5, z + 2.6];
            let next = ROUND[(i + 1) % 8];
            f.line(foot, [x - 0.4 + next.0 * 2.5, y + next.1 * 2.5, z + 2.6], GOLD);
            let flicker = if i % 2 == 0 { sway } else { late } * 0.5;
            let tall = if i % 2 == 0 { 2.6 } else { 1.6 } + flicker + if kindled { 0.8 } else { 0.0 };
            f.line(
                foot,
                [foot[0] + a * 0.4, foot[1] + b * 0.4, foot[2] + tall],
                if i % 2 == 0 { ORANGE } else { GOLD },
            );
        }
    })
}

/// Buzgoz, the Ice Watcher: a totem of blue ice-stone on a grey plinth,
/// crowned with ice shards, carved fins out at its sides, an icicle hung from
/// one, and one great round eye with a slit pupil under a heavy brow, above a
/// fanged mouth. It walks its plinth from corner to corner, rocking; its
/// eye and runes take the light as it winds up, and blaze as it sweeps.
pub fn ice_sentinel() -> Vec<Canvas> {
    const STONY: Ramp = [NAVY, BLUE, BLUE];
    const RIME: Ramp = [BLUE, SKY, ICE];
    const PLINTH: Ramp = [STONE_DARK, STONE, STONE_LIGHT];
    dragon(SENTINEL, 5.4, |f, pose| {
        let reach = pose.thrust;
        let kindled = pose.roars || reach < 0.0;
        // Rocking from side to side, its raised side swinging ahead.
        f.lift = if reach == 0.0 { pose.swing.abs() * 0.9 } else { 0.0 };
        let lean = |z: f32| [reach * z * 0.09 + pose.late * 0.3, pose.swing * z * 0.09];
        let at = |x: f32, y: f32, z: f32| [lean(z)[0] + x, lean(z)[1] + y, z];
        block(f, (at(0.0, 0.0, 0.0), [6.6, 6.6]), (at(0.0, 0.0, 2.6), [5.8, 5.8]), PLINTH);
        block(f, (at(0.0, 0.0, 2.6), [3.9, 3.9]), (at(0.0, 0.0, 10.0), [4.3, 4.3]), STONY);
        block(f, (at(0.0, 0.0, 5.4), [4.5, 4.5]), (at(0.0, 0.0, 6.6), [4.5, 4.5]), PLINTH);
        block(f, (at(0.0, 0.0, 9.4), [4.9, 4.9]), (at(0.0, 0.0, 10.8), [4.9, 4.9]), RIME);
        block(f, (at(0.0, 0.0, 10.8), [5.0, 5.4]), (at(0.0, 0.0, 19.4), [5.2, 5.6]), STONY);
        block(f, (at(0.4, 0.0, 19.4), [5.8, 6.2]), (at(0.4, 0.0, 21.0), [5.4, 5.8]), [BLUE, SKY, SKY]);
        // Runes on every side of the pillar, and carvings down its back.
        let rune = if kindled {
            FROST
        } else if pose.swing > 0.5 {
            ICE
        } else {
            SKY
        };
        for (x, y) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
            for (along, z) in [(-1.6, 8.4), (1.6, 8.4), (0.0, 7.4)] {
                f.dot(at(x * 4.2 - y * along, y * 4.2 + x * along, z), rune);
            }
        }
        for z in [12.8, 15.0, 17.2] {
            f.line(at(-5.2, -2.6, z), at(-5.2, 0.0, z - 1.2), rune);
            f.line(at(-5.2, 0.0, z - 1.2), at(-5.2, 2.6, z), rune);
        }
        // The crown of shards.
        for (y, x, tall) in
            [(-4.6, 1.4, 2.4), (-2.4, -2.2, 3.2), (0.0, 0.4, 4.8), (2.4, -2.2, 3.2), (4.6, 1.4, 2.4)]
        {
            let ramp = if kindled { [ICE, FROST, WHITE] } else { [SKY, ICE, FROST] };
            f.chain(&[(at(x, y, 20.8), 1.5), (at(x - 0.6, y * 1.12, 21.4 + tall), 0.5)], ramp);
        }
        // The fins at its sides, and the icicle under one.
        for side in [-1.0, 1.0] {
            let tip = at(-1.4, side * 11.0, 19.0);
            f.fin([at(1.4, side * 5.2, 17.6), tip, at(0.6, side * 5.2, 12.2)], [NAVY, BLUE]);
            f.fin([at(-1.8, side * 5.2, 17.6), tip, at(0.6, side * 5.2, 12.2)], [NAVY, BLUE]);
            f.line(at(1.4, side * 5.2, 17.6), tip, SKY);
            f.line(tip, at(-1.4, side * 11.0, 20.6), ICE);
        }
        f.line(at(-0.4, 8.4, 15.6), at(-0.4, 8.4, 12.4), ICE);
        // The eye.
        let eye = at(3.4, 0.0, 15.6);
        f.ball(eye, 4.1, [COAL; 3]);
        let iris = if pose.roars {
            [WHITE; 3]
        } else if kindled {
            [ICE, FROST, WHITE]
        } else {
            [SKY, ICE, FROST]
        };
        f.ball([eye[0] + 1.6, eye[1], eye[2]], 3.1, iris);
        if !pose.roars {
            let look = if kindled { 0.0 } else { pose.late * 0.8 };
            f.line([eye[0] + 4.7, look, eye[2] - 1.5], [eye[0] + 4.7, look, eye[2] + 1.5], NAVY);
        }
        // The mouth, gaping as it sweeps.
        let gape = if pose.roars { 0.0 } else { 0.8 };
        for z in [11.2, 11.2 + 0.8 - gape] {
            f.line(at(5.5, -2.6, z), at(5.5, 2.6, z), COAL);
        }
        for y in [-1.8, 1.8] {
            f.dot(at(5.7, y, 11.0), WHITE);
        }
    })
}

/// Sazgoz, the Reed Watcher: a drowned idol, a great stone head sunk to its
/// jaw in the mud it drags along, moss thick on its crown and strands of weed
/// hung from its brow, a crack down one side. In its one eye socket hangs a
/// lantern, its flame warm against the cold stone; under a worn nose its mouth
/// gapes on black water, wider as it sweeps and the lantern blazes. Reeds
/// and cattails stand behind it.
pub fn reed_watcher() -> Vec<Canvas> {
    const ROCK: Ramp = [STONE_DARK, STONE, STONE_LIGHT];
    const MOSS: Ramp = [GRASS_SHADE, GRASS, LIME];
    const MUD: Ramp = [BARK_DARK, BARK, BARK];
    dragon(SENTINEL, 6.4, |f, pose| {
        f.lift = 0.0;
        let (sway, late, reach) = (pose.swing, pose.late, pose.thrust);
        let kindled = pose.roars || reach < 0.0;
        // The mud heaves round it as it drags itself on.
        for (i, (x, y)) in ROUND.into_iter().enumerate() {
            let heave = [sway, late, -sway, -late][i % 4];
            f.ball([x * 8.6 - 0.8, y * 9.2, 0.6 + heave * 0.4], 2.4 + heave * 0.3, MUD);
            let (a, b) = (x * D - y * D, x * D + y * D);
            f.dot([a * 0.92 * 11.0 - 0.8, b * 11.0, 1.4], if heave > 0.0 { TAN } else { BARK_DARK });
        }
        // The head, nodding and rocking.
        let at = |x: f32, y: f32, z: f32| [x + reach * z * 0.07 - 0.6, y + sway * z * 0.05, z + late * 0.35];
        f.chain(&[(at(0.0, 0.0, 5.0), 7.6), (at(0.2, 0.0, 7.0), 7.8)], ROCK);
        f.chain(&[(at(0.2, 0.0, 7.0), 7.8), (at(0.2, 0.0, 11.4), 8.2)], [STONE, STONE, STONE_LIGHT]);
        f.chain(&[(at(-2.0, -1.4, 14.2), 6.6), (at(-1.4, 1.2, 15.4), 6.2)], MOSS);
        for (x, y) in [(2.8, 2.4), (-0.6, -3.6), (-3.4, 1.8), (-5.4, -2.4), (1.6, -1.0), (-1.2, 4.6)] {
            f.dot(at(x - 1.0, y, 20.8 - (x * x + y * y) * 0.09), VENOM);
        }
        // A heavy brow, a worn nose, and the weed that hangs from the moss.
        f.chain(&[(at(5.0, -4.8, 15.6), 1.6), (at(6.4, 0.0, 17.0), 1.7), (at(5.0, 4.8, 15.6), 1.6)], ROCK);
        for (i, (x, y)) in ROUND.into_iter().enumerate() {
            let (a, b) = (x * 0.92 - y * 0.38, y * 0.92 + x * 0.38);
            let swing = if i % 2 == 0 { sway } else { late } * 0.9;
            let long = if i % 2 == 0 { 9.0 } else { 6.0 };
            if a > 0.85 {
                // Not over its eye.
                continue;
            }
            f.line(
                at(a * 8.0, b * 8.0, 14.4),
                at(a * 8.8 - b * swing, b * 8.8 + a * swing, 14.4 - long),
                if i % 2 == 0 { GRASS } else { GRASS_SHADE },
            );
        }
        // The lantern in its socket.
        let eye = at(5.6, 0.0, 11.8);
        f.ball(eye, 4.0, [COAL; 3]);
        let flame = match (pose.roars, kindled || sway > 0.5) {
            (true, _) => [GOLD, WHITE, WHITE],
            (_, true) => [ORANGE, GOLD, CREAM],
            _ => [ORANGE, ORANGE, GOLD],
        };
        let glow = [eye[0] + 2.9, eye[1], eye[2]];
        f.ball(glow, if kindled { 2.7 } else { 2.2 }, flame);
        f.line(
            [glow[0] + 1.4, glow[1] - 1.0, glow[2] + 2.4],
            [glow[0] + 1.4, glow[1] + 1.0, glow[2] + 2.4],
            BARK,
        );
        f.line(
            [glow[0] + 1.4, glow[1] - 1.0, glow[2] - 2.6],
            [glow[0] + 1.4, glow[1] + 1.0, glow[2] - 2.6],
            BARK,
        );
        f.ball(at(7.8, 0.0, 6.4), 1.5, [STONE, STONE_LIGHT, STONE_LIGHT]);
        let gape = if pose.roars { 2.3 } else { 1.3 };
        f.chain(&[(at(6.6, -2.4, 3.4), gape), (at(6.6, 2.4, 3.4), gape)], [COAL; 3]);
        f.line(at(6.8 + gape, -2.0, 2.8), at(6.8 + gape, 2.0, 2.8), NAVY);
        // The crack.
        for pair in [[3.0, 8.2, 13.0], [1.6, 8.6, 10.0], [2.6, 8.2, 7.0], [1.4, 7.8, 4.0]].windows(2) {
            let ([a, b, c], [d, e, g]) = (pair[0], pair[1]);
            f.line(at(a, b, c), at(d, e, g), COAL);
        }
        // Reeds and cattails, bent by its passing.
        for (i, (x, y, tall)) in [
            (-8.6, 6.4, 20.0),
            (-10.4, 2.0, 14.0),
            (-8.8, -6.6, 17.0),
            (-3.0, -11.4, 13.0),
            (-2.6, 11.4, 15.0),
        ]
        .into_iter()
        .enumerate()
        {
            let bend = if i % 2 == 0 { sway } else { late } * 0.9;
            let top = [x - 0.8, y + bend, tall];
            f.line([x, y, 0.5], top, if i % 2 == 0 { GRASS } else { GRASS_SHADE });
            if i % 2 == 0 {
                f.line(top, [top[0], top[1], top[2] - 2.6], BARK_DARK);
                f.line([top[0], top[1] + 0.9, top[2]], [top[0], top[1] + 0.9, top[2] - 2.6], BARK);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FACINGS;
    use crate::palette::OUTLINE;
    use crate::sheets::companion::{BREATH, FLIGHT};

    const PER: usize = FLIGHT + BREATH;

    fn sentinels() -> [(&'static str, Vec<Canvas>); 4] {
        [
            ("guardian", tomb_guardian()),
            ("queen", wraith_queen()),
            ("ice", ice_sentinel()),
            ("reed", reed_watcher()),
        ]
    }

    /// Nothing is cut off at the picture's edge, whichever way it turns.
    #[test]
    fn every_sentinel_fits_its_picture() {
        for (name, frames) in sentinels() {
            assert_eq!(frames.len(), FACINGS * PER, "{name}");
            for (i, frame) in frames.iter().enumerate() {
                let last = frame.width() as i32 - 1;
                let cut = (0..=last)
                    .flat_map(|k| [(k, 0), (k, last), (0, k), (last, k)])
                    .find(|&(x, y)| ![[0, 0, 0, 0], OUTLINE].contains(&frame.get(x, y)));
                assert_eq!(cut, None, "{name}: facing {}, frame {}", i / PER, i % PER);
            }
        }
    }

    /// No two frames of a facing are the same picture: it moves in all of
    /// its cycle, and winds up and sweeps as it never moves.
    #[test]
    fn every_frame_of_a_sentinel_is_its_own() {
        for (name, frames) in sentinels() {
            for (facing, side) in frames.chunks(PER).enumerate() {
                for (i, frame) in side.iter().enumerate() {
                    assert!(!side[..i].contains(frame), "{name}: facing {facing}, frame {i}");
                }
            }
        }
    }
}
