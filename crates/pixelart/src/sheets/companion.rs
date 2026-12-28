//! The dragon friends at three ages, sculpted once and drawn from every side
//! ([`crate::sculpt`]): Cinder, the ember dragon, round and coral with a
//! cream belly and ember wings; Volta, the storm dragon, of her build in
//! violet, with a glowing crest; Rime, a long ice serpent with frill fins for
//! wings and a crest of icicles, swimming through the air; Mossback, wingless
//! and four-legged under a domed shell of mossy bark, with antlers; Umbra,
//! thin, long-necked and wading, with ragged wings of shadow and ember eyes;
//! and Aurelion, the sun dragon of Kumsar, with a crown of sun rays, white
//! feathered wings and a flame at the tip of her tail.
//!
//! Each facing holds [`FLIGHT`] frames of a wingbeat (a swim, a trot) and
//! then [`BREATH`] of breathing at a foe: the head thrown back, then forward
//! with the jaws open.

use crate::canvas::{Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, BLUE, COAL, CORAL, CREAM, FROST, GOLD, GRASS, GREEN, GREEN_DEEP, ICE, LIME, MAROON,
    NAVY, ORANGE, OUTLINE, PLUM, RED, SAND, SKY, STEEL, STONE_DARK, STONE_LIGHT, TAN, VENOM, VIOLET, WHITE,
};
use crate::sculpt::{Point, Ramp, Sculpt, turned};

/// The frames a side that go round while a dragon flies.
pub const FLIGHT: usize = 6;
/// The frames a side after those, shown as it breathes at a foe.
pub const BREATH: usize = 2;

/// A wingbeat: how high the wings stand, from 1 (raised) to -1 (swept down).
/// Down fast and up slowly, as a bird's.
const BEAT: [f32; FLIGHT] = [1.0, 0.45, -0.65, -1.0, -0.45, 0.4];
/// How far the body is lifted by it, in pixels: up after the downstroke.
const LIFT: [f32; FLIGHT] = [0.0, 0.0, 0.5, 1.0, 1.0, 0.5];
/// One slow swing to and fro over the cycle.
const SWING: [f32; FLIGHT] = [0.0, 0.87, 0.87, 0.0, -0.87, -0.87];

/// How grown a dragon is: what changes of its build.
#[derive(Clone, Copy)]
pub(super) struct Age {
    /// The picture's side, in pixels.
    pub size: u32,
    /// The whole's scale, and what the head, the neck and the wings add.
    pub scale: f32,
    pub head: f32,
    pub neck: f32,
    pub wing: f32,
}

const HATCHLING: Age = Age { size: 18, scale: 1.12, head: 1.08, neck: 0.0, wing: 1.0 };
const FLEDGLING: Age = Age { size: 26, scale: 1.36, head: 0.98, neck: 0.7, wing: 1.1 };
const DRAKE: Age = Age { size: 28, scale: 1.62, head: 0.88, neck: 1.3, wing: 1.2 };

/// How a frame stands.
#[derive(Clone, Copy)]
pub(super) struct Pose {
    /// The wings, from raised to swept down.
    pub beat: f32,
    pub lift: f32,
    /// The tail's swing, and the same a little later.
    pub swing: f32,
    pub late: f32,
    /// How far the head is thrust forward (back if below 0).
    pub thrust: f32,
    /// Whether the jaws are open.
    pub roars: bool,
}

impl Pose {
    fn of(frame: usize) -> Self {
        let flying = |frame: usize| Self {
            beat: BEAT[frame],
            lift: LIFT[frame],
            swing: SWING[frame],
            late: SWING[(frame + FLIGHT - 1) % FLIGHT],
            thrust: 0.0,
            roars: false,
        };
        match frame.checked_sub(FLIGHT) {
            None => flying(frame),
            Some(0) => Self { beat: 0.9, thrust: -0.8, ..flying(0) },
            Some(_) => Self { beat: -0.5, thrust: 1.0, roars: true, ..flying(2) },
        }
    }
}

/// A figure at an age: its measures in a hatchling's pixels.
pub(super) struct Figure<'a> {
    s: &'a mut Sculpt,
    age: Age,
    pub lift: f32,
}

impl Figure<'_> {
    fn at(&self, [x, y, z]: Point) -> Point {
        let k = self.age.scale;
        [x * k, y * k, z * k + self.lift]
    }

    pub fn ball(&mut self, at: Point, r: f32, ramp: Ramp) {
        self.s.ball(self.at(at), r * self.age.scale, ramp);
    }

    pub fn chain(&mut self, joints: &[(Point, f32)], ramp: Ramp) {
        let joints: Vec<_> = joints.iter().map(|&(at, r)| (self.at(at), r * self.age.scale)).collect();
        self.s.chain(&joints, ramp);
    }

    pub fn line(&mut self, from: Point, to: Point, color: Rgba) {
        self.s.line(self.at(from), self.at(to), color);
    }

    pub fn fin(&mut self, corners: [Point; 3], colors: [Rgba; 2]) {
        self.s.fin(corners.map(|corner| self.at(corner)), colors);
    }

    pub fn dot(&mut self, at: Point, color: Rgba) {
        self.s.dot(self.at(at), color);
    }

    /// Both eyes, on the front corners of a head `r` round at `head`, a
    /// glint above each where the head is big enough for it.
    fn eyes(&mut self, [x, y, z]: Point, r: f32, color: Rgba) {
        for side in [-1.0, 1.0] {
            let eye = [x + r * 0.7, y + side * r * 0.62, z + r * 0.12];
            self.dot(eye, color);
            if color == OUTLINE && r * self.age.scale > 2.2 {
                self.dot([eye[0] - r * 0.1, eye[1], eye[2] + 1.1 / self.age.scale], WHITE);
            }
        }
    }

    /// A pair of wings of skin between two bones, from the shoulders at
    /// `root` (its `y` out to each side), `span` long.
    fn wings(&mut self, root: Point, span: f32, beat: f32, skin: [Rgba; 2], bone: Rgba) {
        let span = span * self.age.wing;
        // Spread as they pass the middle, drawn in a little at the ends of the beat.
        let out = (1.0 - beat * beat * 0.35) * span;
        let up = beat * span * 0.8;
        for side in [-1.0, 1.0] {
            let from = [root[0] + 0.4, root[1] * side, root[2]];
            let wrist = [root[0] + 0.5, (root[1] + out * 0.45) * side, root[2] + up * 0.7 + span * 0.15];
            let tip = [root[0] - span * 0.5, (root[1] + out) * side, root[2] + up];
            let trail =
                [root[0] - span * 0.85, (root[1] + out * 0.45) * side, root[2] + up * 0.2 - span * 0.42];
            let back = [root[0] - span * 0.5, root[1] * side * 0.6, root[2] - span * 0.3];
            self.fin([from, wrist, trail], skin);
            self.fin([wrist, tip, trail], skin);
            self.fin([from, trail, back], skin);
            self.line(from, wrist, bone);
            self.line(wrist, tip, bone);
            self.line(wrist, trail, bone);
        }
    }
}

/// Draws a dragon of every age's build (or an elder, see [`super::dragons`])
/// from every side.
pub(super) fn dragon(age: Age, ground: f32, pose: impl Fn(&mut Figure, Pose)) -> Vec<Canvas> {
    creature(age, ground, FLIGHT + BREATH, |f, _, stands| pose(f, stands))
}

/// Draws a creature with `frames` frames a side, each posed by `pose` (given
/// the frame too): of its moving alone, or with more deeds than a dragon's.
pub(super) fn creature(
    age: Age,
    ground: f32,
    frames: usize,
    pose: impl Fn(&mut Figure, usize, Pose),
) -> Vec<Canvas> {
    turned((age.size, age.size), ground, frames, |s, frame| {
        let stands = Pose::of(frame);
        pose(&mut Figure { s, age, lift: stands.lift }, frame, stands);
    })
    .into_iter()
    .map(|frame| frame.outlined(OUTLINE))
    .collect()
}

/// The colours of a dragon of Cinder's build.
#[derive(Clone, Copy)]
struct Hide {
    skin: Ramp,
    belly: Ramp,
    wing: [Rgba; 2],
    bone: Rgba,
    horn: Rgba,
    maw: Rgba,
    /// Whether a crest glows between the horns.
    crest: bool,
}

const CINDER: Hide = Hide {
    skin: [RED, CORAL, CORAL],
    belly: [SAND, CREAM, CREAM],
    wing: [ORANGE, GOLD],
    bone: MAROON,
    horn: GOLD,
    maw: MAROON,
    crest: false,
};

const VOLTA: Hide = Hide {
    skin: [PLUM, VIOLET, VIOLET],
    belly: [STONE_LIGHT, STEEL, WHITE],
    wing: [BLUE, SKY],
    bone: NAVY,
    horn: VENOM,
    maw: NAVY,
    crest: true,
};

fn winged(age: Age, hide: Hide) -> Vec<Canvas> {
    dragon(age, 2.3 * age.scale, |f, pose| {
        let (neck, big) = (f.age.neck, f.age.head);
        let sway = pose.swing * 0.9;
        // The tail, curling up to a horn-coloured tip.
        let tip = [-6.0, sway * 1.5, 4.6 + pose.late * 0.4];
        f.chain(
            &[([-1.6, 0.0, 2.6], 1.5), ([-3.6, sway * 0.5, 2.0], 1.1), ([-5.4, sway, 2.8], 0.8), (tip, 0.5)],
            hide.skin,
        );
        f.dot(tip, hide.horn);
        // Body, belly and the legs tucked under in flight.
        f.ball([-0.6, 0.0, 3.2], 2.4, hide.skin);
        f.ball([0.5, 0.0, 3.2], 2.1, hide.belly);
        for side in [-1.0, 1.0] {
            let kick = pose.swing * side * 0.4;
            f.chain(&[([-0.4, side * 1.6, 1.8], 1.0), ([-0.2 + kick, side * 1.7, 0.5], 0.8)], hide.skin);
        }
        // Neck and head.
        let head = [1.5 + neck * 0.5 + pose.thrust, 0.0, 6.3 + neck * 1.1 - pose.thrust.abs() * 0.5];
        let r = 2.3 * big;
        f.chain(&[([0.0, 0.0, 4.4], 1.6), (head, 1.5)], hide.skin);
        f.ball([1.0 + neck * 0.3, 0.0, 4.4 + neck * 0.4], 1.3, hide.belly);
        f.ball(head, r, hide.skin);
        let snout = [head[0] + r * 0.95, 0.0, head[2] - r * 0.3];
        f.ball(snout, r * 0.6, hide.skin);
        if pose.roars {
            let jaw = [snout[0] - r * 0.1, 0.0, snout[2] - r * 0.7];
            f.ball(jaw, r * 0.45, hide.belly);
            f.dot([snout[0] + r * 0.4, 0.0, snout[2] - r * 0.35], hide.maw);
        }
        f.eyes(head, r, OUTLINE);
        for side in [-1.0, 1.0] {
            let brow = [head[0] - r * 0.2, side * r * 0.55, head[2] + r * 0.75];
            let horn = [brow[0] - 1.5, side * (r * 0.55 + 0.5), brow[2] + 1.5];
            f.line(brow, horn, hide.horn);
        }
        if hide.crest {
            let top = head[2] + r;
            f.fin(
                [
                    [head[0] + r * 0.5, 0.0, top - 0.3],
                    [head[0] - r * 1.1, 0.0, top + 1.6],
                    [head[0] - r, 0.0, top - 1.0],
                ],
                [hide.horn; 2],
            );
        }
        f.wings([-0.8, 1.3, 4.6], 4.6, pose.beat, hide.wing, hide.bone);
    })
}

const ICE_HIDE: Ramp = [BLUE, SKY, ICE];

fn rime(age: Age) -> Vec<Canvas> {
    dragon(age, 2.5, |f, pose| {
        let (neck, big) = (f.age.neck, f.age.head);
        // A wave runs down her, head to tail.
        let wave = |lag: usize, by: f32| -> f32 {
            let (a, b) = (pose.swing, pose.late);
            by * [a, (a + b) * 0.5, b, b - a][lag]
        };
        let coils = [
            ([1.2, 0.0, 5.6 + neck], 1.2),
            ([0.9, wave(0, 0.5), 3.6], 1.5),
            ([-0.8, wave(1, 1.1), 1.9], 1.7),
            ([-3.0, wave(2, 1.5), 1.8], 1.3),
            ([-5.0, wave(3, 1.6), 3.4], 1.0),
            ([-5.8, wave(3, 1.8), 4.8], 0.5),
        ];
        f.chain(&coils, ICE_HIDE);
        // Her pale throat.
        f.chain(&[([1.9, 0.0, 5.4 + neck], 0.9), ([1.6, wave(0, 0.5), 3.4], 1.1)], [ICE, FROST, WHITE]);
        // The fan of her tail.
        let end = coils[5].0;
        for up in [-1.0, 1.0] {
            f.fin(
                [end, [end[0] - 0.9, end[1], end[2] + 1.3 * up + 0.8], [end[0] - 0.2, end[1], end[2] + 1.6]],
                [SKY, FROST],
            );
        }
        let head = [1.8 + neck * 0.3 + pose.thrust, 0.0, 7.1 + neck * 1.2 - pose.thrust.abs() * 0.4];
        let r = 2.0 * big;
        f.chain(&[(coils[0].0, 1.2), (head, 1.2)], ICE_HIDE);
        f.ball(head, r, ICE_HIDE);
        f.ball([head[0] + r * 1.0, 0.0, head[2] - r * 0.3], r * 0.55, ICE_HIDE);
        if pose.roars {
            f.ball([head[0] + r * 0.9, 0.0, head[2] - r], r * 0.4, [ICE, FROST, WHITE]);
            f.dot([head[0] + r * 1.4, 0.0, head[2] - r * 0.7], NAVY);
        }
        f.eyes(head, r, OUTLINE);
        // A crest of icicles down the back of her head.
        for (back, tall) in [(0.0, 2.0), (0.7, 1.8), (1.3, 1.2)] {
            let from = [head[0] - back * r, 0.0, head[2] + r * (0.9 - back * 0.4)];
            f.line(from, [from[0] - 0.8, 0.0, from[2] + tall], if back == 0.7 { ICE } else { WHITE });
        }
        // Frill fins, rowing with the beat.
        let reach = 3.2 * f.age.wing;
        for side in [-1.0, 1.0] {
            let root = [0.2, side * 1.3, 4.0 + neck * 0.5];
            let tip = [
                -1.8,
                side * (1.3 + reach * (1.0 - pose.beat.abs() * 0.35)),
                root[2] + pose.beat * reach * 0.6,
            ];
            let low = [-2.0, side * 1.6, root[2] - 1.0];
            f.fin([root, tip, low], [SKY, FROST]);
            f.line(root, tip, WHITE);
        }
    })
}

const SHELL: Ramp = [BARK_DARK, BARK, TAN];
const MOSS: Ramp = [GREEN_DEEP, GREEN, GRASS];

fn mossback(age: Age) -> Vec<Canvas> {
    dragon(Age { neck: age.neck * 0.5, ..age }, 2.7 * age.scale, |f, pose| {
        // He plods: a leg forward, a leg back, his shell rocking.
        f.lift *= 0.5;
        for (x, side, step) in [(1.6, 1.0, 1.0), (-2.6, 1.0, -1.0), (1.6, -1.0, -1.0), (-2.6, -1.0, 1.0)] {
            let foot = [x + pose.swing * step * 0.9, side * 1.9, 0.5 + (pose.late * step).max(0.0) * 0.6];
            f.chain(&[([x, side * 1.6, 2.2], 1.1), (foot, 0.9)], MOSS);
            f.dot([foot[0] + 0.6, foot[1], 0.1], TAN);
        }
        f.chain(&[([-3.0, 0.0, 2.2], 1.2), ([-5.4, pose.swing * 0.9, 1.8], 0.6)], MOSS);
        f.chain(&[([-2.4, 0.0, 2.4], 1.7), ([1.4, 0.0, 2.4], 1.7)], MOSS);
        // The dome of bark, moss on top and knots down its sides.
        f.chain(&[([-1.9, 0.0, 3.9], 2.4), ([0.1, 0.0, 4.0], 2.4)], SHELL);
        f.ball([-0.9, 0.0, 5.0], 2.0, SHELL);
        for (x, y) in [(-2.0, 0.6), (-0.9, -0.5), (0.1, 0.7), (-1.2, 1.4), (-0.5, -1.5)] {
            f.dot([x, y, 6.9 - y.abs() * 0.5], if y > 0.65 { LIME } else { GRASS });
        }
        for (x, z) in [(-2.8, 4.2), (-0.8, 3.7), (0.8, 4.3)] {
            for side in [-1.0, 1.0] {
                f.dot([x, side * 2.3, z], TAN);
            }
        }
        let (neck, big) = (f.age.neck, f.age.head);
        let nod = pose.late * 0.25;
        let head = [3.4 + neck * 0.4 + pose.thrust * 0.4, 0.0, 5.3 + neck + nod];
        let r = 2.1 * big;
        f.chain(&[([1.4, 0.0, 3.0], 1.5), (head, 1.4)], MOSS);
        f.ball([head[0] - 0.4, 0.0, head[2] - 1.9], 1.2, [SAND, CREAM, CREAM]);
        f.ball(head, r, [GREEN, GRASS, GRASS]);
        f.ball([head[0] + r * 0.9, 0.0, head[2] - r * 0.35], r * 0.6, MOSS);
        f.dot([head[0] + r * 1.45, 0.0, head[2] - r * 0.2], TAN);
        if pose.roars {
            f.ball([head[0] + r * 0.8, 0.0, head[2] - r], r * 0.45, [SAND, CREAM, CREAM]);
            f.dot([head[0] + r * 1.35, 0.0, head[2] - r * 0.7], BARK_DARK);
        }
        f.eyes(head, r, OUTLINE);
        // Antlers, branching.
        for side in [-1.0, 1.0] {
            let brow = [head[0] - 0.3, side * r * 0.5, head[2] + r * 0.8];
            let fork = [brow[0] - 0.4, side * (r * 0.5 + 0.9), brow[2] + 1.1];
            f.line(brow, fork, BARK_DARK);
            f.line(fork, [fork[0] - 0.3, fork[1] + side * 0.4, fork[2] + 1.0], BARK_DARK);
            f.line(fork, [fork[0] + 1.0, fork[1] + side * 0.6, fork[2] + 0.7], BARK_DARK);
        }
    })
}

const SHADOW: Ramp = [COAL, COAL, STONE_DARK];

fn umbra(age: Age) -> Vec<Canvas> {
    dragon(age, 2.4 * age.scale, |f, pose| {
        let (neck, big) = (f.age.neck, f.age.head);
        // Long wading legs, one after the other.
        for side in [-1.0, 1.0] {
            let step = pose.swing * side * 1.0;
            let knee = [0.3 + step * 0.4, side * 0.9, 1.6];
            f.line([-0.4, side * 0.8, 3.0], knee, COAL);
            f.line(knee, [step, side * 1.0, 0.2], STONE_DARK);
            f.dot([step + 0.8, side * 1.0, 0.1], STONE_LIGHT);
        }
        f.chain(
            &[([-1.6, 0.0, 3.6], 1.0), ([-4.2, pose.swing * 0.6, 3.4], 0.6), ([-6.0, pose.late, 4.2], 0.4)],
            SHADOW,
        );
        f.chain(&[([-1.4, 0.0, 3.8], 1.5), ([0.6, 0.0, 4.2], 1.5)], SHADOW);
        let head = [2.6 + neck * 0.3 + pose.thrust, 0.0, 8.0 + neck * 1.0 - pose.thrust.abs() * 0.7];
        let r = 1.55 * big.max(0.85);
        // The S of her neck.
        f.chain(&[([0.8, 0.0, 4.6], 1.1), ([1.9, 0.0, 6.0 + neck * 0.4], 0.8), (head, 0.8)], SHADOW);
        f.ball(head, r, SHADOW);
        f.chain(
            &[(head, 1.0), ([head[0] + r * 1.7, 0.0, head[2] - 0.5], 0.5)],
            [COAL, STONE_DARK, STONE_DARK],
        );
        if pose.roars {
            f.chain(&[(head, 0.8), ([head[0] + r * 1.3, 0.0, head[2] - 1.7], 0.5)], SHADOW);
            f.dot([head[0] + r * 1.2, 0.0, head[2] - 1.0], VIOLET);
        }
        f.eyes(head, r, ORANGE);
        for side in [-1.0, 1.0] {
            let brow = [head[0] - 0.3, side * r * 0.5, head[2] + r * 0.8];
            f.line(brow, [brow[0] - 1.5, side * (r * 0.5 + 0.6), brow[2] + 1.4], STONE_LIGHT);
        }
        f.wings([-0.6, 0.9, 4.9], 4.9, pose.beat, [PLUM, VIOLET], COAL);
    })
}

const GILT: Ramp = [ORANGE, GOLD, GOLD];

fn aurelion(age: Age) -> Vec<Canvas> {
    dragon(age, 2.4 * age.scale, |f, pose| {
        let (neck, big) = (f.age.neck, f.age.head);
        let sway = pose.swing;
        let tip = [-5.7, sway * 1.3, 3.6];
        f.chain(
            &[([-1.4, 0.0, 2.6], 1.3), ([-3.6, sway * 0.5, 1.6], 0.9), ([-5.0, sway, 2.2], 0.6), (tip, 0.5)],
            GILT,
        );
        // The flame at its tip, flickering.
        f.ball([tip[0] - 0.2, tip[1], tip[2] + 0.7], 1.1, [RED, ORANGE, GOLD]);
        f.line(tip, [tip[0] - 0.3, tip[1], tip[2] + 2.3 + pose.late * 0.6], ORANGE);
        f.dot([tip[0], tip[1], tip[2] + 0.6], CREAM);
        f.ball([-0.6, 0.0, 3.3], 2.0, GILT);
        f.ball([0.4, 0.0, 3.4], 1.7, [SAND, CREAM, WHITE]);
        for side in [-1.0, 1.0] {
            let kick = pose.swing * side * 0.4;
            f.chain(&[([-0.3, side * 1.3, 1.8], 0.9), ([kick, side * 1.4, 0.5], 0.7)], GILT);
        }
        let head = [2.3 + neck * 0.4 + pose.thrust * 0.8, 0.0, 7.9 + neck * 1.1 - pose.thrust.abs() * 0.5];
        let r = 1.9 * big;
        // A crown of rays behind her head.
        let crown = [head[0] - r * 0.5, 0.0, head[2] + r * 0.1];
        for (out, up) in [(-1.0, 0.25), (-0.72, 0.8), (0.0, 1.1), (0.72, 0.8), (1.0, 0.25)] {
            let ray = |far: f32| [crown[0] - 0.3, out * far, crown[2] + up * far];
            f.line(ray(r * 0.8), ray(r + 1.6), if up == 0.8 { ORANGE } else { GOLD });
        }
        f.chain(&[([0.2, 0.0, 4.6], 1.3), ([1.2, 0.0, 6.0 + neck * 0.4], 0.9), (head, 0.9)], GILT);
        f.ball(head, r, GILT);
        f.chain(&[(head, r * 0.7), ([head[0] + r * 1.3, 0.0, head[2] - r * 0.4], r * 0.45)], GILT);
        if pose.roars {
            f.ball([head[0] + r * 0.9, 0.0, head[2] - r], r * 0.4, [SAND, CREAM, WHITE]);
            f.dot([head[0] + r * 1.4, 0.0, head[2] - r * 0.7], RED);
        }
        f.eyes(head, r, OUTLINE);
        f.wings([-0.6, 1.1, 4.8], 4.8, pose.beat, [STEEL, WHITE], CREAM);
    })
}

pub fn hatchling() -> Vec<Canvas> {
    winged(HATCHLING, CINDER)
}

pub fn fledgling() -> Vec<Canvas> {
    winged(FLEDGLING, CINDER)
}

pub fn drake() -> Vec<Canvas> {
    winged(DRAKE, CINDER)
}

pub fn volta_hatchling() -> Vec<Canvas> {
    winged(HATCHLING, VOLTA)
}

pub fn volta_fledgling() -> Vec<Canvas> {
    winged(FLEDGLING, VOLTA)
}

pub fn volta_drake() -> Vec<Canvas> {
    winged(DRAKE, VOLTA)
}

pub fn rime_hatchling() -> Vec<Canvas> {
    rime(HATCHLING)
}

pub fn rime_fledgling() -> Vec<Canvas> {
    rime(FLEDGLING)
}

pub fn rime_drake() -> Vec<Canvas> {
    rime(DRAKE)
}

pub fn mossback_hatchling() -> Vec<Canvas> {
    mossback(HATCHLING)
}

pub fn mossback_fledgling() -> Vec<Canvas> {
    mossback(FLEDGLING)
}

pub fn mossback_drake() -> Vec<Canvas> {
    mossback(DRAKE)
}

pub fn umbra_hatchling() -> Vec<Canvas> {
    umbra(HATCHLING)
}

pub fn umbra_fledgling() -> Vec<Canvas> {
    umbra(FLEDGLING)
}

pub fn umbra_drake() -> Vec<Canvas> {
    umbra(DRAKE)
}

pub fn aurelion_hatchling() -> Vec<Canvas> {
    aurelion(HATCHLING)
}

pub fn aurelion_fledgling() -> Vec<Canvas> {
    aurelion(FLEDGLING)
}

pub fn aurelion_drake() -> Vec<Canvas> {
    aurelion(DRAKE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FACINGS;

    type Drawn = fn() -> Vec<Canvas>;

    /// Every dragon with a build of its own, against Cinder at its age.
    const OWN_BUILDS: [(&str, [Drawn; 3]); 4] = [
        ("Rime", [rime_hatchling, rime_fledgling, rime_drake]),
        ("Mossback", [mossback_hatchling, mossback_fledgling, mossback_drake]),
        ("Umbra", [umbra_hatchling, umbra_fledgling, umbra_drake]),
        ("Aurelion", [aurelion_hatchling, aurelion_fledgling, aurelion_drake]),
    ];

    fn covered(canvas: &Canvas) -> Vec<bool> {
        let (w, h) = (canvas.width() as i32, canvas.height() as i32);
        (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| canvas.get(x, y)[3] > 0).collect()
    }

    /// At every age, seen from its left or right, a fifth or more of the pixels
    /// either sprite covers over its frames is covered by only one (#267, #269,
    /// #270); from the other sides, where small bodies overlap more, an eighth.
    #[test]
    fn each_dragon_has_a_shape_of_its_own() {
        const SIDE: usize = FLIGHT + BREATH;
        for (name, ages) in OWN_BUILDS {
            for (theirs, cinders) in ages.into_iter().zip([hatchling as Drawn, fledgling, drake]) {
                let (theirs, cinders) = (theirs(), cinders());
                for (side, (ours, cinder)) in theirs.chunks(SIDE).zip(cinders.chunks(SIDE)).enumerate() {
                    let all = |frames: &[Canvas]| frames.iter().flat_map(covered).collect::<Vec<_>>();
                    let (ours, cinder) = (all(ours), all(cinder));
                    let either = ours.iter().zip(&cinder).filter(|(a, b)| **a || **b).count();
                    let one = ours.iter().zip(&cinder).filter(|(a, b)| a != b).count();
                    let share = if side % 4 == 2 { 5 } else { 8 };
                    assert!(
                        one * share >= either,
                        "{name}, side {side}: only {one} of {either} pixels differ"
                    );
                }
            }
        }
    }

    /// No wing, horn or tail is cut off by the edge of its picture.
    #[test]
    fn every_dragon_fits_its_picture() {
        let cinders: [(&str, [Drawn; 3]); 1] = [("Cinder", [hatchling, fledgling, drake])];
        for (name, ages) in OWN_BUILDS.into_iter().chain(cinders) {
            for (age, drawn) in ages.into_iter().enumerate() {
                for (i, frame) in drawn().iter().enumerate() {
                    let last = frame.width() as i32 - 1;
                    let cut = (0..=last).find(|&k| {
                        [(k, 0), (k, last), (0, k), (last, k)]
                            .iter()
                            .any(|&(x, y)| frame.get(x, y)[3] > 0 && frame.get(x, y) != OUTLINE)
                    });
                    assert!(cut.is_none(), "{name} at age {age}, frame {i} touches the edge: {cut:?}");
                }
            }
        }
    }

    /// Every frame of the wingbeat and the breath is a picture of its own.
    #[test]
    fn dragons_move_in_every_frame() {
        for (name, ages) in OWN_BUILDS {
            for drawn in ages {
                let frames = drawn();
                assert_eq!(frames.len(), FACINGS * (FLIGHT + BREATH));
                for side in frames.chunks(FLIGHT + BREATH) {
                    for (i, pair) in side.windows(2).enumerate() {
                        assert_ne!(pair[0], pair[1], "{name} holds still at frame {i}");
                    }
                }
            }
        }
    }
}
