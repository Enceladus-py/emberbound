//! A sculptor for creatures seen from every side: pose a figure once in
//! three dimensions out of balls, limbs, fins and single pixels, and
//! [`turned`] draws it in each of the [`FACINGS`], in flat palette colours, frame
//! by frame. The light falls from the upper left whichever way the
//! figure turns, and where one part passes before another the one behind gets
//! a dark edge, as a pixel artist would draw it.
//!
//! A figure's own axes, in pixels: `x` forward, `y` to its left, `z` up from
//! the ground under its middle. Only arithmetic and square roots are used,
//! so the same art comes out on every machine.

use crate::FACINGS;
use crate::canvas::{Canvas, Rgba};

/// A point of a figure: forward, left, up.
pub type Point = [f32; 3];

/// The colours of a surface, from shade to light.
pub type Ramp = [Rgba; 3];

/// How far the eye looks down on a figure: the sine and cosine of the tilt.
const TILT: (f32, f32) = (0.4, 0.916_515_1);
/// Where the light comes from: right, up and toward the eye.
const LIGHT: Point = [-0.44, 0.76, 0.48];
/// How lit a surface is where its middle and its light colour start.
const MIDDLE_FROM: f32 = 0.12;
const LIGHT_FROM: f32 = 0.9;
/// How much nearer (pixels) one part must be to cast an edge on another.
const EDGE_DEPTH: f32 = 1.7;
/// How far a [`Sculpt::dot`] reaches out of the surface it sits on.
const DOT_REACH: f32 = 0.9;

const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The sine and cosine of each facing's turn from the camera.
const TURNS: [(f32, f32); FACINGS] = [
    (0.0, 1.0),
    (HALF, HALF),
    (1.0, 0.0),
    (HALF, -HALF),
    (0.0, -1.0),
    (-HALF, -HALF),
    (-1.0, 0.0),
    (-HALF, HALF),
];

#[derive(Clone, Copy)]
struct Cell {
    depth: f32,
    color: Rgba,
    /// The colour of an edge falling on it; `None` where none does.
    edge: Option<Rgba>,
}

/// One frame of a figure being drawn from one side.
pub struct Sculpt {
    width: i32,
    height: i32,
    ground: f32,
    turn: (f32, f32),
    cells: Vec<Option<Cell>>,
}

impl Sculpt {
    fn new((width, height): (u32, u32), ground: f32, facing: usize) -> Self {
        Self {
            width: width as i32,
            height: height as i32,
            ground,
            turn: TURNS[facing],
            cells: vec![None; (width * height) as usize],
        }
    }

    /// Where `point` is seen: right, down, and how near the eye.
    fn seen(&self, [x, y, z]: Point) -> Point {
        let (sin, cos) = self.turn;
        let right = x * sin + y * cos;
        let near = x * cos - y * sin;
        [
            self.width as f32 * 0.5 + right,
            self.height as f32 - self.ground - (z * TILT.1 - near * TILT.0),
            z * TILT.0 + near * TILT.1,
        ]
    }

    fn put(&mut self, x: i32, y: i32, cell: Cell) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let at = &mut self.cells[(y * self.width + x) as usize];
        if at.is_none_or(|there| there.depth < cell.depth) {
            *at = Some(cell);
        }
    }

    /// A ball `r` pixels round.
    pub fn ball(&mut self, at: Point, r: f32, ramp: Ramp) {
        let [cx, cy, depth] = self.seen(at);
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let out = r * r - dx * dx - dy * dy;
                if out < 0.0 {
                    continue;
                }
                let out = out.sqrt();
                let lit = (dx * LIGHT[0] - dy * LIGHT[1] + out * LIGHT[2]) / r;
                let shade = usize::from(lit > MIDDLE_FROM) + usize::from(lit > LIGHT_FROM);
                self.put(x, y, Cell { depth: depth + out, color: ramp[shade], edge: Some(ramp[0]) });
            }
        }
    }

    /// A limb between two points, as round as given at each end.
    pub fn limb(&mut self, from: (Point, f32), to: (Point, f32), ramp: Ramp) {
        let steps = (distance(from.0, to.0) * 2.0).ceil().max(1.0);
        for step in 0..=steps as i32 {
            let t = step as f32 / steps;
            self.ball(between(from.0, to.0, t), from.1 + (to.1 - from.1) * t, ramp);
        }
    }

    /// Limbs one after another through `joints`: a tail, a neck.
    pub fn chain(&mut self, joints: &[(Point, f32)], ramp: Ramp) {
        for pair in joints.windows(2) {
            self.limb(pair[0], pair[1], ramp);
        }
    }

    /// A line a pixel thin: a horn, a wing's bone.
    pub fn line(&mut self, from: Point, to: Point, color: Rgba) {
        let steps = (distance(from, to) * 2.0).ceil().max(1.0);
        for step in 0..=steps as i32 {
            let [x, y, depth] = self.seen(between(from, to, step as f32 / steps));
            self.put(
                x.floor() as i32,
                y.floor() as i32,
                Cell { depth: depth + DOT_REACH * 0.5, color, edge: None },
            );
        }
    }

    /// A thin skin between three points, seen from both sides: a wing, a fin.
    /// `colors` are its shade, for a side turned from the light, and its own.
    pub fn fin(&mut self, corners: [Point; 3], [shade, color]: [Rgba; 2]) {
        let [a, b, c] = corners.map(|corner| self.seen(corner));
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if area.abs() < 0.2 {
            // Edge on: its long side alone.
            self.line(corners[0], corners[1], color);
            return;
        }
        // The side facing the eye, and how the light falls on it.
        let (u, v) = (minus(b, a), minus(c, a));
        let mut normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        if normal[2] < 0.0 {
            normal = normal.map(|part| -part);
        }
        let lit = normal[0] * LIGHT[0] - normal[1] * LIGHT[1] + normal[2] * LIGHT[2] > 0.0;
        let low = |i: usize| a[i].min(b[i]).min(c[i]).floor() as i32;
        let high = |i: usize| a[i].max(b[i]).max(c[i]).ceil() as i32;
        for y in low(1)..=high(1) {
            for x in low(0)..=high(0) {
                let p = [x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]];
                let s = (p[0] * v[1] - v[0] * p[1]) / area;
                let t = (u[0] * p[1] - p[0] * u[1]) / area;
                if s < 0.0 || t < 0.0 || s + t > 1.0 {
                    continue;
                }
                let depth = a[2] + u[2] * s + v[2] * t;
                self.put(x, y, Cell { depth, color: if lit { color } else { shade }, edge: Some(shade) });
            }
        }
    }

    /// One pixel on the surface near `at`, hidden when it is turned away: an
    /// eye, a nostril, a glowing seam.
    pub fn dot(&mut self, at: Point, color: Rgba) {
        let [x, y, depth] = self.seen(at);
        self.put(x.floor() as i32, y.floor() as i32, Cell { depth: depth + DOT_REACH, color, edge: None });
    }

    /// The frame, its inner edges drawn.
    fn finish(self) -> Canvas {
        let mut canvas = Canvas::new(self.width as u32, self.height as u32);
        let cell = |x: i32, y: i32| {
            let inside = x >= 0 && y >= 0 && x < self.width && y < self.height;
            inside.then(|| self.cells[(y * self.width + x) as usize]).flatten()
        };
        for y in 0..self.height {
            for x in 0..self.width {
                let Some(here) = cell(x, y) else { continue };
                let behind = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .filter_map(|(dx, dy)| cell(x + dx, y + dy))
                    .any(|next| next.depth > here.depth + EDGE_DEPTH);
                canvas.set(x, y, here.edge.filter(|_| behind).unwrap_or(here.color));
            }
        }
        canvas
    }
}

/// Draws a figure from every side: for each of the [`FACINGS`] in order,
/// `frames` frames of `size` pixels, each posed by `pose` (given the frame).
/// Its feet stand `ground` pixels above the bottom edge.
pub fn turned(
    size: (u32, u32),
    ground: f32,
    frames: usize,
    pose: impl Fn(&mut Sculpt, usize),
) -> Vec<Canvas> {
    (0..FACINGS)
        .flat_map(|facing| (0..frames).map(move |frame| (facing, frame)))
        .map(|(facing, frame)| {
            let mut sculpt = Sculpt::new(size, ground, facing);
            pose(&mut sculpt, frame);
            sculpt.finish()
        })
        .collect()
}

/// The point `t` of the way from `from` to `to`.
pub fn between(from: Point, to: Point, t: f32) -> Point {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
}

fn minus(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}

fn distance(a: Point, b: Point) -> f32 {
    minus(a, b).iter().map(|part| part * part).sum::<f32>().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{CORAL, GOLD, ORANGE, RED, WHITE};

    const SKIN: Ramp = [RED, CORAL, ORANGE];
    const SIZE: (u32, u32) = (16, 16);

    fn count(canvas: &Canvas, color: Rgba) -> usize {
        (0..16).flat_map(|y| (0..16).map(move |x| (x, y))).filter(|&(x, y)| canvas.get(x, y) == color).count()
    }

    fn middle(canvas: &Canvas, color: Rgba) -> Option<f32> {
        let found: Vec<i32> = (0..16)
            .flat_map(|y| (0..16).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) == color)
            .map(|(x, _)| x)
            .collect();
        (!found.is_empty()).then(|| found.iter().sum::<i32>() as f32 / found.len() as f32 + 0.5)
    }

    /// Eyes on the front of a head are seen from the front, on their side in
    /// profile, and not at all from behind.
    #[test]
    fn a_figure_turns_round_the_screen_from_the_camera() {
        let sides = turned(SIZE, 2.0, 1, |s, _| {
            s.ball([0.0, 0.0, 5.0], 4.0, SKIN);
            for side in [-1.0, 1.0] {
                s.dot([3.2, side * 1.6, 6.0], WHITE);
            }
        });
        assert_eq!(sides.len(), FACINGS);
        let eyes: Vec<usize> = sides.iter().map(|side| count(side, WHITE)).collect();
        assert_eq!(eyes[0], 2, "both from the front: {eyes:?}");
        assert_eq!(eyes[3..=5], [0, 0, 0], "none from behind: {eyes:?}");
        assert!(middle(&sides[2], WHITE).unwrap() > 8.0, "east looks right");
        assert!(middle(&sides[6], WHITE).unwrap() < 8.0, "west looks left");
    }

    /// What is nearer covers what is behind, from whichever side.
    #[test]
    fn the_nearer_part_covers_the_one_behind() {
        let sides = turned(SIZE, 2.0, 1, |s, _| {
            s.ball([3.0, 0.0, 5.0], 2.0, [GOLD; 3]);
            s.ball([-3.0, 0.0, 5.0], 2.0, SKIN);
        });
        assert!(count(&sides[0], GOLD) > count(&sides[4], GOLD), "gold leads: whole from the front");
        assert!(count(&sides[2], GOLD) > 0 && count(&sides[2], CORAL) > 0, "side by side from the side");
    }

    /// The shape of a figure alike on both sides is mirrored; its light isn't.
    #[test]
    fn west_is_easts_shape_mirrored() {
        let sides = turned(SIZE, 2.0, 1, |s, _| {
            s.limb(([-4.0, 0.0, 3.0], 1.0), ([2.0, 0.0, 5.0], 2.5), SKIN);
        });
        for y in 0..16 {
            for x in 0..16 {
                let solid = |side: usize, x: i32| sides[side].get(x, y)[3] > 0;
                assert_eq!(solid(2, x), solid(6, 15 - x), "({x}, {y})");
            }
        }
    }
}
