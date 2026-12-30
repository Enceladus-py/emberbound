//! World context: the valley map and its generation.
//!
//! World space: one unit is one art pixel. Tile `(0, 0)` covers world
//! `(0, 0)..(TILE_SIZE, TILE_SIZE)`; x grows right and y grows up.

use crate::chunk::ChunkedWorld;
use crate::ports::RandomSource;

/// Edge length of a tile in world units.
pub const TILE_SIZE: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Tile {
    Grass,
    TallGrass,
    Flowers,
    Dirt,
    Sand,
    Water,
    Tree,
    Rock,
    Ruin,
}

impl Tile {
    /// Whether creatures on foot can stand here.
    pub fn is_walkable(self) -> bool {
        !matches!(self, Tile::Water | Tile::Tree | Tile::Rock | Tile::Ruin)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorldMap {
    width: u32,
    height: u32,
    tiles: Vec<Tile>,
}

impl WorldMap {
    /// A map with the given tiles, row by row from `y = 0` upwards. Maps for
    /// play come from [`generate`]; this is for small hand-made layouts.
    ///
    /// # Panics
    /// If `tiles` does not hold exactly `width * height` tiles.
    pub fn from_tiles(width: u32, height: u32, tiles: Vec<Tile>) -> Self {
        assert_eq!(tiles.len(), (width * height) as usize, "a {width}x{height} map needs that many tiles");
        Self { width, height, tiles }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Size of the whole map in world units.
    pub fn world_size(&self) -> (f32, f32) {
        (self.width as f32 * TILE_SIZE, self.height as f32 * TILE_SIZE)
    }

    /// Tile at grid coordinates; anything outside the map is solid forest.
    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return Tile::Tree;
        }
        self.tiles[(y as u32 * self.width + x as u32) as usize]
    }

    /// Grid coordinates of the tile containing a world position.
    pub fn tile_coords(wx: f32, wy: f32) -> (i32, i32) {
        ((wx / TILE_SIZE).floor() as i32, (wy / TILE_SIZE).floor() as i32)
    }

    /// World position of the centre of a tile.
    pub fn tile_center(x: i32, y: i32) -> (f32, f32) {
        ((x as f32 + 0.5) * TILE_SIZE, (y as f32 + 0.5) * TILE_SIZE)
    }

    /// Whether a walker of the given radius fits at a world position.
    pub fn is_walkable_at(&self, wx: f32, wy: f32, radius: f32) -> bool {
        TileSource::is_walkable_at(self, wx, wy, radius)
    }

    /// Where the hero starts: the centre of the map (always a clearing).
    pub fn spawn_point(&self) -> (f32, f32) {
        Self::tile_center(self.width as i32 / 2, self.height as i32 / 2)
    }

    /// Number of walkable tiles reachable on foot from the spawn point.
    pub fn reachable_from_spawn(&self) -> usize {
        let start = (self.width as i32 / 2, self.height as i32 / 2);
        let mut seen = vec![false; self.tiles.len()];
        let mut stack = vec![start];
        let mut count = 0;
        while let Some((x, y)) = stack.pop() {
            if !self.tile(x, y).is_walkable() {
                continue;
            }
            let index = (y as u32 * self.width + x as u32) as usize;
            if std::mem::replace(&mut seen[index], true) {
                continue;
            }
            count += 1;
            stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        count
    }

    pub fn walkable_count(&self) -> usize {
        self.tiles.iter().filter(|t| t.is_walkable()).count()
    }
}

/// Read access to the ground, whatever backs it: the finite [`WorldMap`] or
/// the endless [`ChunkedWorld`]. Collision, spawning and the start of a run
/// go through this, so they work the same on either.
pub trait TileSource {
    /// Tile at grid coordinates. Ground that does not exist (outside a finite
    /// map, or not loaded yet in an endless one) is solid.
    fn tile(&self, x: i32, y: i32) -> Tile;

    /// Where the hero starts, in world units. Always walkable.
    fn spawn_point(&self) -> (f32, f32);

    /// Size of the map in world units, or `None` when it has no edge.
    fn bounds(&self) -> Option<(f32, f32)>;

    /// How high the land stands at a point in tile units, in tiles, where
    /// it has relief (Kumsar's dunes); `None` where it is flat. Only the
    /// ground's shading reads it: everything walks the same flat grid.
    fn relief(&self, _fx: f32, _fy: f32) -> Option<f32> {
        None
    }

    /// Whether a walker of the given radius fits at a world position.
    fn is_walkable_at(&self, wx: f32, wy: f32, radius: f32) -> bool {
        [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].iter().all(|(sx, sy)| {
            let (tx, ty) = WorldMap::tile_coords(wx + sx * radius, wy + sy * radius);
            self.tile(tx, ty).is_walkable()
        })
    }
}

impl TileSource for WorldMap {
    fn tile(&self, x: i32, y: i32) -> Tile {
        WorldMap::tile(self, x, y)
    }

    fn spawn_point(&self) -> (f32, f32) {
        WorldMap::spawn_point(self)
    }

    fn bounds(&self) -> Option<(f32, f32)> {
        Some(self.world_size())
    }
}

/// Only loaded chunks are ground: call [`ChunkedWorld::load_around`] for the
/// area in play before reading it through this trait.
impl TileSource for ChunkedWorld {
    fn tile(&self, x: i32, y: i32) -> Tile {
        self.loaded_tile(x, y).unwrap_or(Tile::Tree)
    }

    fn spawn_point(&self) -> (f32, f32) {
        WorldMap::tile_center(0, 0)
    }

    fn bounds(&self) -> Option<(f32, f32)> {
        None
    }

    fn relief(&self, fx: f32, fy: f32) -> Option<f32> {
        crate::chunk::relief(self.seed(), self.terrain(), fx, fy)
    }
}

/// Shortest walking distances from every tile of a rectangular window to
/// one target tile. Walkers follow it downhill to reach the target around
/// ponds, copses and rocks. Outside the window there is no route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowField {
    /// Grid coordinates of the window's bottom-left tile.
    origin: (i32, i32),
    width: i32,
    height: i32,
    target: (i32, i32),
    /// Steps to the target per tile; [`FlowField::UNREACHABLE`] if cut off.
    steps: Vec<u16>,
}

impl FlowField {
    const UNREACHABLE: u16 = u16::MAX;

    /// Floods outwards from `target` over the whole map (4-connected).
    pub fn towards(map: &WorldMap, target: (i32, i32)) -> Self {
        Self::flood(map, target, (0, 0), (map.width as i32, map.height as i32))
    }

    /// Floods outwards from `target` over the square of tiles within
    /// `radius` of it, so the cost stays the same on an endless world.
    pub fn around(tiles: &dyn TileSource, target: (i32, i32), radius: i32) -> Self {
        let radius = radius.max(0);
        let side = 2 * radius + 1;
        Self::flood(tiles, target, (target.0 - radius, target.1 - radius), (side, side))
    }

    fn flood(
        tiles: &dyn TileSource,
        target: (i32, i32),
        origin: (i32, i32),
        (width, height): (i32, i32),
    ) -> Self {
        let mut field =
            Self { origin, width, height, target, steps: vec![Self::UNREACHABLE; (width * height) as usize] };
        let Some(start) = field.index(target.0, target.1) else { return field };
        field.steps[start] = 0;
        let mut queue = std::collections::VecDeque::from([target]);
        while let Some((x, y)) = queue.pop_front() {
            let next = field.steps_at(x, y) + 1;
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if let Some(i) = field.index(nx, ny)
                    && field.steps[i] == Self::UNREACHABLE
                    && tiles.tile(nx, ny).is_walkable()
                {
                    field.steps[i] = next;
                    queue.push_back((nx, ny));
                }
            }
        }
        field
    }

    pub fn target(&self) -> (i32, i32) {
        self.target
    }

    /// Where something at a world position must go for a walker at the
    /// target to reach it: the middle of the nearest tile with a route.
    /// `None` if its own tile has one, or lies outside the window.
    pub fn landing(&self, wx: f32, wy: f32) -> Option<(f32, f32)> {
        let (x, y) = WorldMap::tile_coords(wx, wy);
        if self.steps[self.index(x, y)?] != Self::UNREACHABLE {
            return None;
        }
        let window = (0..self.height).flat_map(|y| (0..self.width).map(move |x| (x, y)));
        window
            .zip(&self.steps)
            .filter(|(_, steps)| **steps != Self::UNREACHABLE)
            .map(|((x, y), _)| WorldMap::tile_center(x + self.origin.0, y + self.origin.1))
            .min_by(|a, b| {
                let far = |(x, y): &(f32, f32)| (x - wx) * (x - wx) + (y - wy) * (y - wy);
                far(a).total_cmp(&far(b))
            })
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x - self.origin.0, y - self.origin.1);
        (x >= 0 && y >= 0 && x < self.width && y < self.height).then(|| (y * self.width + x) as usize)
    }

    fn steps_at(&self, x: i32, y: i32) -> u16 {
        self.index(x, y).map_or(Self::UNREACHABLE, |i| self.steps[i])
    }

    /// Walking steps from a tile to the target, if it can be reached.
    pub fn steps(&self, x: i32, y: i32) -> Option<u32> {
        let steps = self.steps_at(x, y);
        (steps != Self::UNREACHABLE).then_some(steps as u32)
    }

    /// Unit direction a walker at this world position should head in. `None`
    /// when already on the target tile or when the target cannot be reached.
    /// Diagonal moves never cut across the corner of an obstacle.
    pub fn direction(&self, wx: f32, wy: f32) -> Option<(f32, f32)> {
        let (x, y) = WorldMap::tile_coords(wx, wy);
        let here = self.steps_at(x, y);
        if here == 0 || here == Self::UNREACHABLE {
            return None;
        }
        let mut best: Option<(u16, bool, (i32, i32))> = None;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let diagonal = dx != 0 && dy != 0;
            let steps = self.steps_at(x + dx, y + dy);
            let open_corner = !diagonal
                || (self.steps_at(x + dx, y) != Self::UNREACHABLE
                    && self.steps_at(x, y + dy) != Self::UNREACHABLE);
            if steps >= here || !open_corner {
                continue;
            }
            // Fewest steps wins; a diagonal breaks ties because it is shorter.
            if best.is_none_or(|(s, d, _)| steps < s || (steps == s && diagonal && !d)) {
                best = Some((steps, diagonal, (x + dx, y + dy)));
            }
        }
        let (_, _, (tx, ty)) = best?;
        let (cx, cy) = WorldMap::tile_center(tx, ty);
        let (dx, dy) = (cx - wx, cy - wy);
        let length = (dx * dx + dy * dy).sqrt();
        (length > f32::EPSILON).then_some((dx / length, dy / length))
    }
}

/// Smooth value noise sampled from a coarse lattice of random values.
struct ValueNoise {
    cols: usize,
    values: Vec<f32>,
    cell: f32,
}

impl ValueNoise {
    fn new(width: u32, height: u32, cell: f32, rng: &mut dyn RandomSource) -> Self {
        let cols = (width as f32 / cell).ceil() as usize + 2;
        let rows = (height as f32 / cell).ceil() as usize + 2;
        Self { cols, values: (0..cols * rows).map(|_| rng.next_f32()).collect(), cell }
    }

    fn sample(&self, x: f32, y: f32) -> f32 {
        let (gx, gy) = (x / self.cell, y / self.cell);
        let (x0, y0) = (gx.floor() as usize, gy.floor() as usize);
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        let (tx, ty) = (smooth(gx.fract()), smooth(gy.fract()));
        let at = |x: usize, y: usize| self.values[y * self.cols + x];
        let top = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * tx;
        let bottom = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * tx;
        top + (bottom - top) * ty
    }
}

/// Longest distance a walker moves between two collision checks. Half a
/// tile can never skip over an obstacle.
const MAX_STEP: f32 = TILE_SIZE * 0.5;

/// Moves a walker from `position` by `delta`, where `open(x, y)` says
/// whether it fits at a point: one axis at a time, so it slides along
/// obstacles instead of sticking to them, in steps short enough not to
/// tunnel. A walker that already overlaps an obstacle (spawned or shoved
/// there) moves freely until it is out again.
///
/// With `assist` above 0 (the hero's corner assist), a walker pushing
/// mostly along one axis into an obstacle, with an opening at most
/// `assist` units to its side, is eased sideways towards the opening as
/// fast as it pushes: so a one-tile gap (a sand tile between water) can be
/// entered without lining up to the pixel.
pub fn slide(
    open: impl Fn(f32, f32) -> bool,
    position: (f32, f32),
    delta: (f32, f32),
    assist: f32,
) -> (f32, f32) {
    let (mut x, mut y) = position;
    let steps = (delta.0.abs().max(delta.1.abs()) / MAX_STEP).ceil().max(1.0);
    let (sx, sy) = (delta.0 / steps, delta.1 / steps);
    for _ in 0..steps as u32 {
        let stuck = !open(x, y);
        if stuck || open(x + sx, y) {
            x += sx;
        } else if sx.abs() > sy.abs()
            && let Some(side) = opening(&open, (x, y), (sx, 0.0), assist)
        {
            y += side.signum() * side.abs().min(sx.abs());
        }
        if stuck || open(x, y + sy) {
            y += sy;
        } else if sy.abs() > sx.abs()
            && let Some(side) = opening(&open, (x, y), (0.0, sy), assist)
        {
            x += side.signum() * side.abs().min(sy.abs());
        }
    }
    (x, y)
}

/// The nearest sideways offset, at most `reach` units across `push`, from
/// which a walker at `at` could take the step `push`, with open ground all
/// the way there; `None` when there is none.
fn opening(open: &impl Fn(f32, f32) -> bool, at: (f32, f32), push: (f32, f32), reach: f32) -> Option<f32> {
    if reach <= 0.0 {
        return None;
    }
    // Across the push: y for a push along x, x for one along y.
    let across = |offset: f32| if push.0 != 0.0 { (at.0, at.1 + offset) } else { (at.0 + offset, at.1) };
    let mut blocked = [false, false];
    let mut offset = 1.0;
    while offset <= reach {
        for (index, sign) in [1.0f32, -1.0].into_iter().enumerate() {
            if blocked[index] {
                continue;
            }
            let (ax, ay) = across(sign * offset);
            if !open(ax, ay) {
                blocked[index] = true;
            } else if open(ax + push.0, ay + push.1) {
                return Some(sign * offset);
            }
        }
        if blocked == [true, true] {
            return None;
        }
        offset += 1.0;
    }
    None
}

/// Generates a valley: meadows, ponds, copses and ruins, walled in by forest
/// with a guaranteed clearing in the middle.
pub fn generate(width: u32, height: u32, rng: &mut dyn RandomSource) -> WorldMap {
    let (width, height) = (width.max(16), height.max(16));
    let elevation = ValueNoise::new(width, height, 7.0, rng);
    let forest = ValueNoise::new(width, height, 5.0, rng);
    let meadow = ValueNoise::new(width, height, 4.0, rng);
    let (cx, cy) = (width as f32 / 2.0, height as f32 / 2.0);

    let mut tiles = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        for x in 0..width {
            let (fx, fy) = (x as f32, y as f32);
            let border = x < 2 || y < 2 || x >= width - 2 || y >= height - 2;
            let from_centre = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            let e = elevation.sample(fx, fy);
            let f = forest.sample(fx, fy);
            let m = meadow.sample(fx, fy);

            let tile = if border {
                Tile::Tree
            } else if from_centre < 5.0 {
                if from_centre < 2.0 { Tile::Dirt } else { Tile::Grass }
            } else if e < 0.24 {
                Tile::Water
            } else if e < 0.30 {
                Tile::Sand
            } else if f > 0.66 && rng.chance(0.55) {
                Tile::Tree
            } else if e > 0.74 && rng.chance(0.35) {
                Tile::Rock
            } else if rng.chance(0.006) {
                Tile::Ruin
            } else if m > 0.68 {
                Tile::Flowers
            } else if m < 0.34 {
                Tile::TallGrass
            } else if e > 0.62 {
                Tile::Dirt
            } else {
                Tile::Grass
            };
            tiles.push(tile);
        }
    }
    WorldMap { width, height, tiles }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::TestRng;

    #[test]
    fn a_hand_made_map_keeps_its_layout() {
        let map = WorldMap::from_tiles(
            3,
            2,
            vec![Tile::Grass, Tile::Rock, Tile::Grass, Tile::Water, Tile::Dirt, Tile::Sand],
        );
        assert_eq!((map.width(), map.height()), (3, 2));
        assert_eq!(map.tile(1, 0), Tile::Rock);
        assert_eq!(map.tile(0, 1), Tile::Water);
        assert_eq!(map.tile(2, 1), Tile::Sand);
        assert_eq!(map.tile(3, 0), Tile::Tree, "outside is still forest");
    }

    #[test]
    #[should_panic]
    fn a_hand_made_map_needs_every_tile() {
        WorldMap::from_tiles(2, 2, vec![Tile::Grass; 3]);
    }

    #[test]
    fn spawn_is_open_and_borders_are_sealed() {
        for seed in 1..20 {
            let map = generate(64, 48, &mut TestRng(seed));
            let (sx, sy) = map.spawn_point();
            assert!(map.is_walkable_at(sx, sy, 6.0));
            for x in 0..64 {
                assert!(!map.tile(x, 0).is_walkable() && !map.tile(x, 47).is_walkable());
            }
            for y in 0..48 {
                assert!(!map.tile(0, y).is_walkable() && !map.tile(63, y).is_walkable());
            }
        }
    }

    #[test]
    fn most_of_the_valley_is_reachable() {
        for seed in 1..40 {
            let map = generate(72, 72, &mut TestRng(seed * 7919));
            let (reachable, walkable) = (map.reachable_from_spawn(), map.walkable_count());
            assert!(walkable > 72 * 72 / 2, "seed {seed}: too little open ground");
            assert!(
                reachable as f32 > walkable as f32 * 0.85,
                "seed {seed}: only {reachable}/{walkable} reachable"
            );
        }
    }

    #[test]
    fn outside_the_map_is_solid() {
        let map = generate(32, 32, &mut TestRng(1));
        assert_eq!(map.tile(-1, 5), Tile::Tree);
        assert_eq!(map.tile(5, 99), Tile::Tree);
        assert!(!map.is_walkable_at(-20.0, 10.0, 4.0));
    }

    #[test]
    fn coordinates_round_trip() {
        let (wx, wy) = WorldMap::tile_center(3, 9);
        assert_eq!(WorldMap::tile_coords(wx, wy), (3, 9));
        assert_eq!(WorldMap::tile_coords(-0.5, 0.0), (-1, 0));
    }

    #[test]
    fn flow_field_leads_every_reachable_tile_to_the_target() {
        let map = generate(48, 48, &mut TestRng(99));
        let target = (24, 24);
        let field = FlowField::towards(&map, target);
        assert_eq!(field.steps(24, 24), Some(0));
        let mut walked = 0;
        for y in 0..48 {
            for x in 0..48 {
                let Some(mut remaining) = field.steps(x, y) else { continue };
                // Follow the field tile by tile: it must strictly descend.
                let (mut tx, mut ty) = (x, y);
                while remaining > 0 {
                    let (wx, wy) = WorldMap::tile_center(tx, ty);
                    let (dx, dy) = field.direction(wx, wy).expect("reachable tile has a way on");
                    (tx, ty) = WorldMap::tile_coords(wx + dx * TILE_SIZE * 1.2, wy + dy * TILE_SIZE * 1.2);
                    assert!(map.tile(tx, ty).is_walkable(), "field led into an obstacle");
                    let next = field.steps(tx, ty).unwrap();
                    assert!(next < remaining);
                    remaining = next;
                }
                assert_eq!((tx, ty), target);
                walked += 1;
            }
        }
        assert_eq!(walked, map.reachable_from_spawn());
    }

    #[test]
    fn flow_field_has_no_direction_where_cut_off() {
        let map = generate(32, 32, &mut TestRng(5));
        let field = FlowField::towards(&map, (16, 16));
        assert_eq!(field.direction(-50.0, -50.0), None);
        let (cx, cy) = WorldMap::tile_center(16, 16);
        assert_eq!(field.direction(cx, cy), None);
        assert_eq!(field.steps(0, 0), None, "the forest border is solid");
    }

    #[test]
    fn a_finite_map_reads_the_same_through_the_trait() {
        let map = generate(32, 32, &mut TestRng(3));
        let source: &dyn TileSource = &map;
        for y in -2..34 {
            for x in -2..34 {
                assert_eq!(source.tile(x, y), map.tile(x, y));
            }
        }
        assert_eq!(source.spawn_point(), map.spawn_point());
        assert_eq!(source.bounds(), Some(map.world_size()));
    }

    #[test]
    fn an_endless_world_reads_loaded_ground_and_treats_the_rest_as_solid() {
        let mut world = ChunkedWorld::new(21, 16);
        world.load_around(0, 0, 1);
        let source: &dyn TileSource = &world;
        assert_eq!(source.bounds(), None);
        let (sx, sy) = source.spawn_point();
        assert!(source.is_walkable_at(sx, sy, 6.0));
        for (x, y) in [(0, 0), (-30, 17), (63, -32)] {
            assert_eq!(Some(source.tile(x, y)), world.loaded_tile(x, y));
        }
        let far = 10 * crate::chunk::CHUNK_SIZE;
        assert_eq!(world.loaded_tile(far, 0), None);
        assert_eq!(source.tile(far, 0), Tile::Tree);
    }

    #[test]
    fn walkable_at_agrees_with_the_tiles_under_the_walker() {
        let mut world = ChunkedWorld::new(8, 16);
        world.load_around(0, 0, 1);
        let map = generate(48, 48, &mut TestRng(8));
        for source in [&world as &dyn TileSource, &map] {
            for ty in -20..60 {
                for tx in -20..60 {
                    let (wx, wy) = WorldMap::tile_center(tx, ty);
                    // A small walker sits inside one tile: it fits exactly
                    // where that tile is walkable.
                    assert_eq!(source.is_walkable_at(wx, wy, 2.0), source.tile(tx, ty).is_walkable());
                }
            }
        }
    }

    #[test]
    fn a_windowed_flow_field_routes_around_obstacles_far_from_the_origin() {
        let mut world = ChunkedWorld::new(13, 64);
        let target = (5_000, -3_000);
        world.load_around(target.0, target.1, 1);
        // Pick a walkable target tile close by.
        let target = (0..64)
            .map(|i| (target.0 + i, target.1))
            .find(|&(x, y)| world.tile_at(x, y).is_walkable())
            .expect("some open ground");
        let radius = 24;
        let field = FlowField::around(&world, target, radius);
        assert_eq!(field.steps(target.0, target.1), Some(0));
        assert_eq!(field.steps(target.0 + radius + 1, target.1), None, "outside the window");
        let mut routed = 0;
        for y in target.1 - radius..=target.1 + radius {
            for x in target.0 - radius..=target.0 + radius {
                let Some(mut remaining) = field.steps(x, y) else { continue };
                assert!(world.tile_at(x, y).is_walkable());
                let (mut tx, mut ty) = (x, y);
                while remaining > 0 {
                    let (wx, wy) = WorldMap::tile_center(tx, ty);
                    let (dx, dy) = field.direction(wx, wy).expect("reachable tile has a way on");
                    (tx, ty) = WorldMap::tile_coords(wx + dx * TILE_SIZE * 1.2, wy + dy * TILE_SIZE * 1.2);
                    let next = field.steps(tx, ty).expect("the route stays in the window");
                    assert!(next < remaining);
                    remaining = next;
                }
                routed += 1;
            }
        }
        assert!(routed > (2 * radius + 1).pow(2) as usize / 3, "only {routed} tiles routed");
    }

    /// A map drawn in text, top row first: `~` water, `s` sand, `#` rock,
    /// anything else grass.
    fn drawn(rows: &[&str]) -> WorldMap {
        let tiles = rows
            .iter()
            .rev()
            .flat_map(|row| {
                row.chars().map(|c| match c {
                    '~' => Tile::Water,
                    's' => Tile::Sand,
                    '#' => Tile::Rock,
                    _ => Tile::Grass,
                })
            })
            .collect();
        WorldMap::from_tiles(rows[0].len() as u32, rows.len() as u32, tiles)
    }

    /// Water, sand, water across the map (#369): the sand is the only way
    /// north.
    const FORD: &[&str] = &[".......", ".......", "~~~s~~~", ".......", "......."];
    const BODY: f32 = 5.0;
    const ASSIST: f32 = 8.0;

    /// Walks north from `(x, centre of row 0)` for `seconds` at 60 steps a
    /// second and the hero's pace, and returns where the walker ends.
    fn walk_north(map: &WorldMap, x: f32, assist: f32, drift: f32) -> (f32, f32) {
        let open = |wx: f32, wy: f32| map.is_walkable_at(wx, wy, BODY);
        let mut at = (x, WorldMap::tile_center(0, 0).1);
        for _ in 0..120 {
            at = slide(open, at, (drift / 60.0, 70.0 / 60.0), assist);
        }
        at
    }

    #[test]
    fn a_sand_tile_between_water_tiles_lets_the_hero_through_off_centre() {
        let map = drawn(FORD);
        let centre = WorldMap::tile_center(3, 0).0;
        // Anywhere over the sand tile, pushing straight on or with a thumb's
        // drift either way.
        for off in [-7.5, -6.0, -4.0, 0.0, 4.0, 6.0, 7.5] {
            for drift in [0.0, 10.0, -10.0] {
                let (x, y) = walk_north(&map, centre + off, ASSIST, drift);
                assert!(y > 3.0 * TILE_SIZE, "from {off} off centre, drifting {drift}: stuck at ({x}, {y})");
                assert!(map.is_walkable_at(x, y, BODY));
            }
        }
        // Without the assist the hero only gets through when lined up to
        // within a few units: the bug.
        let (_, y) = walk_north(&map, centre + 6.0, 0.0, 0.0);
        assert!(y < 2.0 * TILE_SIZE, "no assist, no way through: {y}");
    }

    #[test]
    fn the_assist_only_eases_towards_an_opening_it_can_reach() {
        let map = drawn(FORD);
        // Two tiles off, the gap is too far: the hero stays at the shore.
        let far = WorldMap::tile_center(1, 0).0;
        let (x, y) = walk_north(&map, far, ASSIST, 0.0);
        assert!(y < 2.0 * TILE_SIZE && (x - far).abs() < 0.01, "eased from afar to ({x}, {y})");
        // A wall with no gap at all: nothing to ease towards.
        let wall = drawn(&[".......", "#######", "......."]);
        let open = |wx: f32, wy: f32| wall.is_walkable_at(wx, wy, BODY);
        let start = WorldMap::tile_center(3, 0);
        let moved = (0..60).fold(start, |at, _| slide(open, at, (0.0, 2.0), ASSIST));
        assert_eq!(moved.0, start.0);
        assert!(moved.1 < TILE_SIZE);
    }

    #[test]
    fn sliding_on_open_ground_moves_by_the_full_delta() {
        let map = drawn(&["......", "......", "......", "......"]);
        let open = |wx: f32, wy: f32| map.is_walkable_at(wx, wy, BODY);
        let start = WorldMap::tile_center(2, 2);
        let moved = slide(open, start, (13.0, -9.5), ASSIST);
        assert!((moved.0 - start.0 - 13.0).abs() < 1e-4 && (moved.1 - start.1 + 9.5).abs() < 1e-4);
    }
}
