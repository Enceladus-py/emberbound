//! A tapped walk's way over a floor with things on it, shared by the Hearth
//! camp ([`crate::hub`]) and the undercity ([`crate::undercity`]). Menus only:
//! nothing here runs in a run's gameplay step.

/// Somewhere to walk about in.
pub trait Floor {
    /// Whether the hero can stand at `at` with `berth` to spare round
    /// everything.
    fn roomy(&self, at: (f32, f32), berth: f32) -> bool;
    /// `at` moved by `step`, sliding along whatever is in the way.
    fn walk(&self, at: (f32, f32), step: (f32, f32)) -> (f32, f32);
    /// The corners of everywhere the hero can walk, on the way's grid.
    fn bounds(&self) -> ((f32, f32), (f32, f32));
}

/// A tapped walk's way round things: how closely it checks a straight line,
/// how far that may let it graze something, how much berth it gives things,
/// the spacing of the grid it searches, and how far along it aims at once.
const LOOK_EVERY: f32 = 1.0;
pub(crate) const GRAZE: f32 = 0.05;
const BERTH: f32 = 0.6;
pub const GRID: f32 = 6.0;
const SIGHT: f32 = 60.0;

/// One step of at most `stride` from `at` to `goal`, round whatever is in the
/// way; `None` once there. `way` is the walk's own, kept between its steps:
/// the corner it is making for, so the way round is only searched at corners.
pub fn step_to(
    floor: &impl Floor,
    at: (f32, f32),
    goal: (f32, f32),
    stride: f32,
    way: &mut Option<(f32, f32)>,
) -> Option<(f32, f32)> {
    let (dx, dy) = (goal.0 - at.0, goal.1 - at.1);
    let left = (dx * dx + dy * dy).sqrt();
    if left <= 0.5 {
        return None;
    }
    let towards = if clear(floor, at, goal) {
        *way = None;
        goal
    } else {
        let far = |spot: (f32, f32)| (spot.0 - at.0).abs() + (spot.1 - at.1).abs() > 0.01;
        *way = way
            .filter(|&corner| far(corner) && clear(floor, at, corner))
            .or_else(|| way_round(floor, at, goal));
        way.unwrap_or(goal)
    };
    let (dx, dy) = (towards.0 - at.0, towards.1 - at.1);
    let stretch = (dx * dx + dy * dy).sqrt().max(0.001);
    let stride = stride.min(stretch);
    let step = (dx / stretch * stride, dy / stretch * stride);
    let next = (at.0 + step.0, at.1 + step.1);
    // Checked in steps, a line may graze something between two of them,
    // or cross a corner of the woods: that is stepped over whole.
    let along = |by: f32| (at.0 + dx / stretch * by, at.1 + dy / stretch * by);
    let over = |by: &f32| *by <= stretch && floor.roomy(along(*by), -GRAZE);
    Some(if floor.roomy(next, -GRAZE) {
        next
    } else if let Some(by) = (1..=8).map(|n| stride + n as f32 * LOOK_EVERY / 4.0).find(over) {
        along(by)
    } else {
        floor.walk(at, step)
    })
}

/// Whether the hero can walk straight from `from` to `to`, keeping a
/// little clear of things on the way. Checked at steps counted back from
/// `to`, so the answer stays the same all along the line.
pub fn clear(floor: &impl Floor, from: (f32, f32), to: (f32, f32)) -> bool {
    let (dx, dy) = (from.0 - to.0, from.1 - to.1);
    let length = (dx * dx + dy * dy).sqrt();
    (0..(length / LOOK_EVERY).ceil() as u32).all(|step| {
        let back = step as f32 * LOOK_EVERY;
        // Where the hero stands they may be right up against something.
        let berth = if length - back > GRID * 0.5 { BERTH } else { 0.0 };
        floor.roomy((to.0 + dx / length * back, to.1 + dy / length * back), berth)
    })
}

/// The point in sight of `at` that the shortest way to `goal` leads
/// through, found on a coarse grid; `None` if there is no way.
fn way_round(floor: &impl Floor, at: (f32, f32), goal: (f32, f32)) -> Option<(f32, f32)> {
    let (low, high) = floor.bounds();
    let (columns, rows) = (((high.0 - low.0) / GRID) as i32 + 1, ((high.1 - low.1) / GRID) as i32 + 1);
    let point = |(x, y): (i32, i32)| (x as f32 * GRID + low.0, y as f32 * GRID + low.1);
    let index = |(x, y): (i32, i32)| (y * columns + x) as usize;
    let gap = |a: (f32, f32), b: (f32, f32)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    // How far each open point is from the goal, spreading out from it.
    let mut far = vec![f32::INFINITY; (columns * rows) as usize];
    let mut edge = std::collections::VecDeque::new();
    for y in 0..rows {
        for x in 0..columns {
            let spot = point((x, y));
            if gap(spot, goal) < GRID * 1.5 && floor.roomy(spot, 0.0) && clear(floor, spot, goal) {
                far[index((x, y))] = gap(spot, goal);
                edge.push_back((x, y));
            }
        }
    }
    // Nothing further from the goal than the hero is on the shortest way.
    let mut reach = f32::INFINITY;
    while let Some(cell) = edge.pop_front() {
        let so_far = far[index(cell)];
        if so_far > reach {
            continue;
        }
        let short = gap(point(cell), at);
        if short < GRID * 1.5 && clear(floor, point(cell), at) {
            reach = reach.min(so_far + short);
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let next = (cell.0 + dx, cell.1 + dy);
            if !(0..columns).contains(&next.0) || !(0..rows).contains(&next.1) {
                continue;
            }
            let reached = so_far + gap(point(cell), point(next));
            if reached + 0.01 < far[index(next)] && clear(floor, point(next), point(cell)) {
                far[index(next)] = reached;
                edge.push_back(next);
            }
        }
    }
    (0..rows)
        .flat_map(|y| (0..columns).map(move |x| (x, y)))
        .filter(|&cell| far[index(cell)].is_finite())
        .map(|cell| (point(cell), far[index(cell)]))
        .filter(|&(spot, _)| gap(at, spot) > 0.01 && gap(at, spot) < SIGHT && clear(floor, at, spot))
        .min_by(|a, b| (a.1 + gap(at, a.0)).total_cmp(&(b.1 + gap(at, b.0))))
        .map(|(spot, _)| spot)
}
