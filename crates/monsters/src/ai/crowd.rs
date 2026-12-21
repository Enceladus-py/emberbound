//! Keeps the horde from stacking into a single blob.

use bevy::prelude::*;
use emberbound_core::{Body, Monster, Tuning, Velocity};

// The speed of the push at full overlap (`push_speed`, units a second) and
// the personal space on top of the two body radii (`personal_space`) are
// data: `ai.crowd` in `assets/data/bestiary.ron`.
/// Below this many monsters every pair is checked: the grid would cost more
/// than it saves.
const GRID_FROM: usize = 32;
/// Beyond this distance from the origin the grid is not trusted (its cell
/// numbers would lose precision) and every pair is checked.
const GRID_REACH: f32 = 1.0e6;

/// Soft separation: overlapping monsters nudge each other apart. Pushes are
/// summed in order of place (x, then y, then size), not query order: float
/// sums depend on their order, and the query's changes as presentation
/// moves monsters between tables. Not entity order either: which entity
/// numbers monsters get depends on the order earlier ones were despawned
/// in, which follows query order too (#396).
///
/// A crowd of hundreds (#70) is sorted into a grid of cells wider than any
/// two monsters can reach, so each monster looks only at the 3 x 3 cells
/// around it, keeps the few in reach and sums their pushes in order of place.
/// A monster out of reach adds nothing to a push, so the pushes are the very
/// same floats as checking every pair (`the_grid_pushes_exactly_as_every_pair_does`).
pub(super) fn keep_apart(
    tuning: Res<Tuning>,
    mut monsters: Query<(Entity, &Transform, &Body, &mut Velocity), With<Monster>>,
    mut crowd: Local<Crowd>,
) {
    let Crowd { bodies, lookup, cells, near } = &mut *crowd;
    let crowd_ai = &tuning.bestiary.ai.crowd;
    let space = crowd_ai.personal_space;
    bodies.clear();
    bodies
        .extend(monsters.iter().map(|(entity, t, body, _)| (entity, t.translation.truncate(), body.radius)));
    bodies.sort_unstable_by(|a, b| {
        (a.1.x.total_cmp(&b.1.x)).then(a.1.y.total_cmp(&b.1.y)).then(a.2.total_cmp(&b.2)).then(a.0.cmp(&b.0))
    });
    lookup.clear();
    lookup.extend(bodies.iter().enumerate().map(|(index, &(entity, ..))| (entity, index)));
    lookup.sort_unstable_by_key(|&(entity, _)| entity);
    let grid = Grid::of(bodies, cells, space);
    for (entity, _, _, mut velocity) in &mut monsters {
        let Ok(found) = lookup.binary_search_by_key(&entity, |&(entity, _)| entity) else { continue };
        let index = lookup[found].1;
        let push = match grid {
            Some(grid) => {
                grid.in_reach(index, bodies, cells, near, space);
                push_on(index, bodies, space, near.iter().map(|&other| other as usize))
            }
            None => push_on(index, bodies, space, 0..bodies.len()),
        };
        if push != Vec2::ZERO {
            velocity.0 += push.clamp_length_max(1.0) * crowd_ai.push_speed;
        }
    }
}

/// The push on body `index` from the bodies at `others` (indices in order
/// of place, ascending; any not in reach add nothing), keeping `space` beyond
/// the two radii.
fn push_on(
    index: usize,
    bodies: &[(Entity, Vec2, f32)],
    space: f32,
    others: impl Iterator<Item = usize>,
) -> Vec2 {
    let mut push = Vec2::ZERO;
    for other in others {
        if other == index {
            continue;
        }
        let (away, distance, reach) = gap(bodies, index, other, space);
        if distance >= reach {
            continue;
        }
        // Perfectly stacked pairs split along a direction unique to each.
        let direction = away.try_normalize().unwrap_or(Vec2::from_angle(index as f32));
        push += direction * (1.0 - distance / reach);
    }
    push
}

/// From body `other` to body `index`: the way, the distance and how close
/// the two may come before they push (`space` beyond their radii).
fn gap(bodies: &[(Entity, Vec2, f32)], index: usize, other: usize, space: f32) -> (Vec2, f32, f32) {
    let (_, position, radius) = bodies[index];
    let (_, other_position, other_radius) = bodies[other];
    let away = position - other_position;
    (away, away.length(), radius + other_radius + space)
}

/// What [`keep_apart`] keeps between steps, so a step allocates nothing.
#[derive(Default)]
pub(super) struct Crowd {
    /// Every monster: entity, position, radius; sorted by place.
    bodies: Vec<(Entity, Vec2, f32)>,
    /// Each monster's index in `bodies`, sorted by entity.
    lookup: Vec<(Entity, usize)>,
    /// Each body's cell and its index in `bodies`, sorted by cell.
    cells: Vec<(i64, u32)>,
    /// The bodies in reach of one body, in order of place.
    near: Vec<u32>,
}

/// Square cells, wider than the longest reach between two bodies.
#[derive(Debug, Clone, Copy)]
struct Grid {
    cell: f32,
}

impl Grid {
    /// Sorts `bodies` into `cells`, or `None` when every pair is to be
    /// checked: a small crowd, or a position or size the grid can't place.
    /// Bodies keep `space` beyond their two radii.
    fn of(bodies: &[(Entity, Vec2, f32)], cells: &mut Vec<(i64, u32)>, space: f32) -> Option<Grid> {
        cells.clear();
        if bodies.len() < GRID_FROM {
            return None;
        }
        let mut widest = 0.0_f32;
        for &(_, position, radius) in bodies {
            let placeable = position.is_finite() && position.abs().max_element() < GRID_REACH;
            if !placeable || !radius.is_finite() || radius < 0.0 {
                return None;
            }
            widest = widest.max(radius);
        }
        // A quarter wider than the longest reach, so rounding can never put
        // two bodies within reach more than one cell apart.
        let grid = Grid { cell: (2.0 * widest + space) * 1.25 + 1.0 };
        cells.extend(bodies.iter().enumerate().map(|(index, &(_, position, _))| {
            let (x, y) = grid.cell_of(position);
            (key(x, y), index as u32)
        }));
        cells.sort_unstable();
        Some(grid)
    }

    fn cell_of(self, position: Vec2) -> (i32, i32) {
        ((position.x / self.cell).floor() as i32, (position.y / self.cell).floor() as i32)
    }

    /// The bodies in reach of body `index` (by the same test as
    /// [`push_on`]), in order of place. Only the 3 x 3 cells around it can
    /// hold one.
    fn in_reach(
        self,
        index: usize,
        bodies: &[(Entity, Vec2, f32)],
        cells: &[(i64, u32)],
        near: &mut Vec<u32>,
        space: f32,
    ) {
        near.clear();
        let (x, y) = self.cell_of(bodies[index].1);
        for column in x - 1..=x + 1 {
            // A column's three cells are one run of the sorted keys.
            let (low, high) = (key(column, y - 1), key(column, y + 1));
            let from = cells.partition_point(|&(cell, _)| cell < low);
            let to = from + cells[from..].partition_point(|&(cell, _)| cell <= high);
            near.extend(cells[from..to].iter().map(|&(_, other)| other).filter(|&other| {
                // `push_on` skips `distance >= reach`; the grid only holds
                // finite positions, so no NaN tells the two tests apart.
                let (_, distance, reach) = gap(bodies, index, other as usize, space);
                other as usize != index && distance < reach
            }));
        }
        near.sort_unstable();
    }
}

/// A cell's sort key: by column, then by row.
fn key(x: i32, y: i32) -> i64 {
    (i64::from(x) << 32) + i64::from(y) + (1 << 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped personal space.
    const SPACE: f32 = 2.0;

    #[test]
    fn the_tests_play_the_shipped_personal_space() {
        assert_eq!(emberbound_domain::bestiary::Bestiary::shipped().ai.crowd.personal_space, SPACE);
    }

    /// A deterministic scatter of `count` bodies of mixed sizes, some
    /// stacked, some touching, most apart.
    fn horde(count: usize, spread: f32) -> Vec<(Entity, Vec2, f32)> {
        let mut seed = 0x9E37_79B9_u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f32 / u32::MAX as f32
        };
        (0..count)
            .map(|i| {
                let position = Vec2::new(next() - 0.5, next() - 0.5) * spread;
                // Every seventh sits right on the same spot as the others.
                let position = if i % 7 == 6 { Vec2::splat(-3.0) } else { position };
                (Entity::from_raw_u32(i as u32 + 1).unwrap(), position, 3.0 + 9.0 * next())
            })
            .collect()
    }

    #[test]
    fn the_grid_pushes_exactly_as_every_pair_does() {
        for (count, spread) in [(40, 60.0), (300, 400.0), (300, 120.0), (500, 2000.0)] {
            let bodies = horde(count, spread);
            let (mut cells, mut near) = (Vec::new(), Vec::new());
            let grid = Grid::of(&bodies, &mut cells, SPACE).expect("a crowd this size uses the grid");
            for index in 0..bodies.len() {
                grid.in_reach(index, &bodies, &cells, &mut near, SPACE);
                let fast = push_on(index, &bodies, SPACE, near.iter().map(|&other| other as usize));
                let every_pair = push_on(index, &bodies, SPACE, 0..bodies.len());
                assert_eq!(fast.to_array().map(f32::to_bits), every_pair.to_array().map(f32::to_bits));
            }
        }
    }

    #[test]
    fn cells_sort_by_column_then_row_across_zero() {
        let mut keys = [key(0, 0), key(-1, 5), key(0, -1), key(-1, -7), key(1, i32::MIN), key(0, 1)];
        keys.sort_unstable();
        assert_eq!(keys, [key(-1, -7), key(-1, 5), key(0, -1), key(0, 0), key(0, 1), key(1, i32::MIN)]);
    }

    #[test]
    fn small_crowds_and_odd_positions_check_every_pair() {
        let mut cells = Vec::new();
        assert!(Grid::of(&horde(GRID_FROM - 1, 100.0), &mut cells, SPACE).is_none());
        let mut lost = horde(100, 100.0);
        lost[3].1 = Vec2::new(f32::NAN, 0.0);
        assert!(Grid::of(&lost, &mut cells, SPACE).is_none());
        lost[3].1 = Vec2::new(2.0e6, 0.0);
        assert!(Grid::of(&lost, &mut cells, SPACE).is_none());
    }
}
