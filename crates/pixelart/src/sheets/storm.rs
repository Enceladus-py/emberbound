//! The storm and frost boons' effects: a lightning arc chaining between two
//! monsters, a bolt striking from the sky, and a ring of frost spreading
//! over the ground.
//!
//! Drawn to rest the eye: one-pixel lines in a pale blue-white with a soft
//! blue or violet edge here and there, mostly empty space, and no white
//! blobs. Every pixel that shows is at least 160 opaque, since the 3D view
//! drops fainter ones.

use super::hash;
use crate::canvas::{Canvas, Rgba};
use crate::palette::{FROST, ICE, SKY, VIOLET, WHITE};

/// The hot core of a bolt: a pale blue-white, never pure white.
const CORE: Rgba = FROST;

/// `color` at opacity `alpha` (kept at 160 or more, so the 3D view keeps it).
fn faded(color: Rgba, alpha: u8) -> Rgba {
    [color[0], color[1], color[2], alpha.max(160)]
}

/// The pixels of a one-pixel line through `points` in order, each step to an
/// 8-neighbour, without repeating a joint.
fn trace(points: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut path = vec![points[0]];
    for pair in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            let x = x0 as f32 + (x1 - x0) as f32 * t;
            let y = y0 as f32 + (y1 - y0) as f32 * t;
            path.push((x.round() as i32, y.round() as i32));
        }
    }
    path
}

/// The soft edge of a bolt: some of the pixels beside its core, on the side
/// `across` (a unit step across the line), in sky blue or now and then
/// violet. `share` (out of 100) is how many get one.
fn edge(frame: &mut Canvas, path: &[(i32, i32)], across: (i32, i32), share: u32, seed: u32) {
    for (i, &(x, y)) in path.iter().enumerate() {
        let roll = hash(x as u32, y as u32, seed);
        if roll % 100 >= share {
            continue;
        }
        let side = if (roll / 100).is_multiple_of(2) { 1 } else { -1 };
        let (ex, ey) = (x + across.0 * side, y + across.1 * side);
        if frame.get(ex, ey)[3] > 0 || path.contains(&(ex, ey)) {
            continue;
        }
        let color = if (roll / 200 + i as u32).is_multiple_of(5) { VIOLET } else { SKY };
        frame.set(ex, ey, faded(color, 180));
    }
}

/// Lays a bolt's core along `path`: pale blue-white, the odd pixel white.
/// Pixels whose hash falls under `gaps` (out of 100) are left out, so a
/// fading bolt breaks up.
fn core(frame: &mut Canvas, path: &[(i32, i32)], gaps: u32, seed: u32) {
    for &(x, y) in path {
        let roll = hash(x as u32, y as u32, seed ^ 0x5bd1);
        if roll % 100 < gaps {
            continue;
        }
        let color = if (roll / 100).is_multiple_of(9) { WHITE } else { CORE };
        frame.set(x, y, color);
    }
}

/// A jagged lightning arc (32x8) from the middle of the left edge to the
/// middle of the right one, stretched and turned in game to span two
/// monsters: a new jag each frame so it flickers, a small fork off it in
/// the second, and in the third it thins and breaks up.
pub fn chain_arc() -> Vec<Canvas> {
    let arc = |seed: u32, gaps: u32, edges: u32, fork: bool| {
        let mut frame = Canvas::new(32, 8);
        // A joint every three to five pixels, kinked up or down, mostly
        // turning back the other way at each.
        let mut points = vec![(0, 4)];
        let (mut x, mut dir) = (0, if seed.is_multiple_of(2) { 1 } else { -1 });
        while x < 25 {
            x += 3 + (hash(x as u32, 0, seed) % 3) as i32;
            if hash(x as u32, 2, seed) % 10 < 7 {
                dir = -dir;
            }
            let jag = 1 + (hash(x as u32, 1, seed) % 2) as i32;
            points.push((x.min(28), (4 + dir * jag).clamp(1, 6)));
        }
        points.push((31, 4));
        let path = trace(&points);
        edge(&mut frame, &path, (0, 1), edges, seed);
        if fork {
            // A short twig leaving the first joint with room for it, slanting
            // forward and away from where the main line turns next.
            let twig = points.windows(2).skip(1).find_map(|pair| {
                let ((fx, fy), (_, ny)) = (pair[0], pair[1]);
                let dir = if ny > fy { -1 } else { 1 };
                (0..8).contains(&(fy + dir * 2)).then_some((fx, fy, dir))
            });
            if let Some((fx, fy, dir)) = twig {
                let twig = trace(&[(fx, fy), (fx + 2, fy + dir), (fx + 4, fy + dir * 2)]);
                for (i, &(x, y)) in twig.iter().enumerate().skip(1) {
                    frame.set(x, y, faded(if i + 1 == twig.len() { SKY } else { ICE }, 200));
                }
            }
        }
        core(&mut frame, &path, gaps, seed);
        frame
    };
    vec![arc(71, 0, 40, false), arc(72, 0, 30, true), arc(73, 30, 12, false)]
}

/// A bolt striking from the sky (16x48), landing at the bottom centre
/// (`8, 47`): it reaches two thirds of the way down, strikes the ground
/// with a small flat flash, thins with a few sparks, and leaves only a
/// fading flicker.
pub fn sky_bolt() -> Vec<Canvas> {
    // One jagged path from the top to the impact point: a kink every four
    // to six pixels, mostly turning back the other way at each.
    let mut points = vec![(9, 0)];
    let (mut y, mut x, mut dir) = (0, 9, -1);
    while y < 38 {
        y += 4 + (hash(y as u32, 0, 81) % 3) as i32;
        if hash(y as u32, 2, 81) % 10 < 7 {
            dir = -dir;
        }
        x = (x + dir * (2 + (hash(y as u32, 1, 81) % 2) as i32)).clamp(4, 12);
        points.push((x, y.min(42)));
    }
    points.push((8, 47));
    let path = trace(&points);
    let above = |frame_y: i32| path.iter().copied().filter(|&(_, y)| y <= frame_y).collect::<Vec<_>>();

    let mut frames = Vec::new();

    // 1: the leader reaching down two thirds of the way.
    let mut reach = Canvas::new(16, 48);
    let leader = above(31);
    edge(&mut reach, &leader, (1, 0), 30, 82);
    core(&mut reach, &leader, 0, 82);
    frames.push(reach);

    // 2: the full strike, two pixels wide through its middle, and a small
    // flat flash where it lands.
    let mut strike = Canvas::new(16, 48);
    edge(&mut strike, &path, (1, 0), 45, 83);
    for &(x, y) in &path {
        if (12..=40).contains(&y) && !hash(x as u32, y as u32, 84).is_multiple_of(3) {
            strike.set(x + 1, y, faded(ICE, 220));
        }
    }
    core(&mut strike, &path, 0, 83);
    for (x, color) in [(5, SKY), (6, ICE), (7, CORE), (8, WHITE), (9, CORE), (10, ICE), (11, SKY)] {
        strike.set(x, 47, color);
    }
    strike.set(4, 47, faded(VIOLET, 180));
    strike.set(12, 47, faded(VIOLET, 180));
    for (x, color) in [(7, ICE), (9, ICE)] {
        strike.set(x, 46, color);
    }
    frames.push(strike);

    // 3: thinner, breaking up, a few sparks thrown off where it struck.
    let mut thin = Canvas::new(16, 48);
    edge(&mut thin, &path, (1, 0), 15, 85);
    core(&mut thin, &path, 15, 85);
    for (x, y, color) in
        [(5, 45, ICE), (11, 44, ICE), (3, 46, SKY), (13, 46, SKY), (6, 47, ICE), (10, 47, ICE)]
    {
        thin.set(x, y, faded(color, 210));
    }
    frames.push(thin);

    // 4: an after-flicker in the lower half and two sparks drifting out.
    let mut after = Canvas::new(16, 48);
    let low: Vec<(i32, i32)> = path.iter().copied().filter(|&(_, y)| y >= 26).collect();
    for &(x, y) in &low {
        if hash(x as u32, y as u32, 86) % 100 < 45 {
            let color = if y % 4 == 0 { VIOLET } else { SKY };
            after.set(x, y, faded(color, 190));
        }
    }
    after.set(4, 43, faded(ICE, 190));
    after.set(12, 42, faded(ICE, 190));
    frames.push(after);

    frames
}

/// A thin ring of ice spreading over the ground from the centre (48x48),
/// drawn flat and scaled to the power's reach: from about six pixels out to
/// about twenty-two, pale ice with frost on its rim, white glints and a few
/// tiny shards standing out of it; the last frame thins and breaks up. The
/// centre stays clear.
pub fn frost_ring() -> Vec<Canvas> {
    let ring = |radius: f32, thickness: f32, gaps: u32, alpha: u8, seed: u32| {
        let mut frame = Canvas::new(48, 48);
        for y in 0..48 {
            for x in 0..48 {
                let (dx, dy) = (x as f32 + 0.5 - 24.0, y as f32 + 0.5 - 24.0);
                let depth = radius - dx.hypot(dy);
                if !(0.0..thickness).contains(&depth) {
                    continue;
                }
                let roll = hash(x as u32, y as u32, seed);
                if roll % 100 < gaps {
                    continue;
                }
                let color = if (roll / 100).is_multiple_of(17) {
                    WHITE
                } else if depth < 0.9 {
                    FROST
                } else {
                    ICE
                };
                frame.set(x, y, faded(color, alpha));
            }
        }
        // Six small shards standing out of the ring, turning a little as it
        // spreads: a spike of frost pointing outward on an ice root.
        let spikes = if radius < 9.0 { 1.0 } else { 2.0 };
        for k in 0..6 {
            let angle = (k as f32 + 0.15 * radius / 6.0) * std::f32::consts::TAU / 6.0
                + (hash(k, 0, seed) % 10) as f32 * 0.03;
            let (cos, sin) = (angle.cos(), angle.sin());
            let at = |out: f32| ((24.0 + cos * out).floor() as i32, (24.0 + sin * out).floor() as i32);
            let (rx, ry) = at(radius - 0.5);
            frame.set(rx, ry, faded(ICE, alpha));
            for step in 1..=spikes as i32 {
                let (sx, sy) = at(radius - 0.5 + step as f32);
                frame.set(sx, sy, faded(if step == spikes as i32 { WHITE } else { FROST }, alpha));
            }
        }
        frame
    };
    vec![
        ring(6.0, 1.6, 0, 255, 91),
        ring(10.0, 2.0, 0, 245, 92),
        ring(14.0, 1.8, 6, 230, 93),
        ring(18.0, 1.5, 14, 210, 94),
        ring(22.0, 1.1, 40, 180, 95),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alpha(frame: &Canvas, x: i32, y: i32) -> u8 {
        frame.get(x, y)[3]
    }

    fn opaque(frame: &Canvas) -> usize {
        (0..frame.height() as i32)
            .flat_map(|y| (0..frame.width() as i32).map(move |x| (x, y)))
            .filter(|&(x, y)| alpha(frame, x, y) > 0)
            .count()
    }

    #[test]
    fn every_shown_pixel_survives_the_3d_view() {
        for frames in [chain_arc(), sky_bolt(), frost_ring()] {
            for frame in &frames {
                let faint = (0..frame.height() as i32)
                    .flat_map(|y| (0..frame.width() as i32).map(move |x| (x, y)))
                    .filter(|&(x, y)| (1..160).contains(&alpha(frame, x, y)))
                    .count();
                assert_eq!(faint, 0);
            }
        }
    }

    #[test]
    fn the_chain_arc_spans_edge_to_edge_and_flickers() {
        let frames = chain_arc();
        assert_eq!(frames.len(), 3);
        for frame in &frames[..2] {
            assert!(alpha(frame, 0, 4) > 0 && alpha(frame, 31, 4) > 0, "it reaches both ends");
        }
        assert!(frames.windows(2).all(|pair| pair[0] != pair[1]), "a new jag each frame");
        assert!(opaque(&frames[2]) < opaque(&frames[0]), "the last frame breaks up");
        // Thin: never more than a third of the strip lit.
        assert!(frames.iter().all(|frame| opaque(frame) < 32 * 8 / 3));
    }

    #[test]
    fn the_sky_bolt_lands_at_the_bottom_centre() {
        let frames = sky_bolt();
        assert_eq!(frames.len(), 4);
        assert_eq!(alpha(&frames[0], 8, 47), 0, "the leader has not landed yet");
        assert!((40..48).all(|y| (0..16).all(|x| alpha(&frames[0], x, y) == 0)));
        assert!(alpha(&frames[1], 8, 47) > 0, "the strike lands at the bottom centre");
        assert!((0..16).any(|x| alpha(&frames[1], x, 0) > 0), "from the top");
        assert!(opaque(&frames[3]) < opaque(&frames[2]) && opaque(&frames[2]) < opaque(&frames[1]));
    }

    #[test]
    fn the_frost_ring_spreads_round_a_clear_centre() {
        let frames = frost_ring();
        assert_eq!(frames.len(), 5);
        let reach = |frame: &Canvas| {
            (0..48)
                .flat_map(|y| (0..48).map(move |x| (x, y)))
                .filter(|&(x, y)| alpha(frame, x, y) > 0)
                .map(|(x, y)| (x - 24).abs().max((y - 24).abs()))
                .max()
                .unwrap_or(0)
        };
        let reaches: Vec<i32> = frames.iter().map(reach).collect();
        assert!(reaches.windows(2).all(|pair| pair[0] < pair[1]), "it spreads: {reaches:?}");
        for frame in &frames {
            assert!((22..26).all(|y| (22..26).all(|x| alpha(frame, x, y) == 0)), "the centre is clear");
        }
    }
}
