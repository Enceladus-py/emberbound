//! Endless world: terrain generated chunk by chunk from a seed.
//!
//! Part of the world context (see [`crate::world`]); it uses the same
//! [`Tile`]s and grid conventions, but over unbounded `i32` coordinates.
//! Every tile is a pure function of `(seed, x, y)`: noise is sampled from a
//! lattice hashed from global coordinates, so a chunk never needs its
//! neighbours to agree with them and revisiting an area gives the same
//! ground. A realm's [`TerrainMix`] sets how the ground is laid out
//! (Emberwood's by default). The hero starts in a clearing around tile `(0, 0)`.

use crate::math;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use crate::realm::{Layout, TerrainMix};
use crate::world::Tile;

/// Edge length of a chunk in tiles.
pub const CHUNK_SIZE: i32 = 32;

/// Chunk holding the tile at global grid coordinates, and the tile's
/// position inside that chunk.
pub fn chunk_coords(x: i32, y: i32) -> ((i32, i32), (i32, i32)) {
    (
        (x.div_euclid(CHUNK_SIZE), y.div_euclid(CHUNK_SIZE)),
        (x.rem_euclid(CHUNK_SIZE), y.rem_euclid(CHUNK_SIZE)),
    )
}

/// A square block of generated terrain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    coords: (i32, i32),
    tiles: Vec<Tile>,
}

impl Chunk {
    /// Chunk coordinates (in chunks, not tiles).
    pub fn coords(&self) -> (i32, i32) {
        self.coords
    }

    /// Global grid coordinates of the chunk's bottom-left tile.
    pub fn origin(&self) -> (i32, i32) {
        (self.coords.0 * CHUNK_SIZE, self.coords.1 * CHUNK_SIZE)
    }

    /// Tile at local coordinates in `0..CHUNK_SIZE`.
    ///
    /// # Panics
    /// If the coordinates are outside the chunk.
    pub fn tile(&self, lx: i32, ly: i32) -> Tile {
        assert!(
            (0..CHUNK_SIZE).contains(&lx) && (0..CHUNK_SIZE).contains(&ly),
            "({lx}, {ly}) is outside the chunk"
        );
        self.tiles[(ly * CHUNK_SIZE + lx) as usize]
    }
}

/// Generates chunk `(cx, cy)` of Emberwood's ground for `seed`.
/// Deterministic, and seamless with every neighbouring chunk.
pub fn generate_chunk(seed: u64, cx: i32, cy: i32) -> Chunk {
    generate_realm_chunk(seed, &TerrainMix::default(), cx, cy)
}

/// Generates chunk `(cx, cy)` of the ground laid out by `mix` for `seed`.
/// Deterministic, and seamless with every neighbouring chunk.
pub fn generate_realm_chunk(seed: u64, mix: &TerrainMix, cx: i32, cy: i32) -> Chunk {
    let (ox, oy) = (cx * CHUNK_SIZE, cy * CHUNK_SIZE);
    let tiles = (0..CHUNK_SIZE)
        .flat_map(|ly| (0..CHUNK_SIZE).map(move |lx| terrain_at(seed, mix, ox + lx, oy + ly)))
        .collect();
    Chunk { coords: (cx, cy), tiles }
}

/// Noise layers; each gets its own lattice from the seed.
mod layer {
    pub const ELEVATION: u64 = 1;
    pub const FOREST: u64 = 2;
    pub const MEADOW: u64 = 3;
    pub const TREE: u64 = 4;
    pub const ROCK: u64 = 5;
    pub const RUIN: u64 = 6;
    /// Kumsar's dunes: how the rows bend, how wide each lane is, where
    /// rock gathers, and the scrub at the dunes' feet.
    pub const WARP: u64 = 7;
    pub const LANE: u64 = 8;
    pub const OUTCROP: u64 = 9;
    pub const SCRUB: u64 = 10;
    /// Sazkara's channels: where they run, and how they wind.
    pub const CHANNEL: u64 = 11;
    pub const DRIFT_X: u64 = 12;
    pub const DRIFT_Y: u64 = 13;
    /// Buzkar's broad frozen lakes.
    pub const LAKE: u64 = 14;
}

/// The terrain at one global tile, laid out by `mix` (see [`TerrainMix`]).
/// The rules are the finite valley's ([`crate::world::generate`]) minus the
/// forest wall around it; Emberwood's patches are larger and further apart.
fn terrain_at(seed: u64, mix: &TerrainMix, x: i32, y: i32) -> Tile {
    let from_origin = ((x as f32).powi(2) + (y as f32).powi(2)).sqrt();
    if from_origin < 2.0 {
        return Tile::Dirt;
    }
    if from_origin < 5.0 {
        return Tile::Grass;
    }
    if let Layout::Dunes { wind, spacing, lane } = mix.layout {
        return dunes_at(seed, mix, Dunes::new(wind, spacing, lane), x, y);
    }
    if let Layout::Channels { spacing, width, crossing } = mix.layout {
        return channels_at(seed, mix, Channels::new(spacing, width, crossing), x, y);
    }
    if let Layout::Drifts { wind, spacing } = mix.layout {
        return drifts_at(seed, mix, Dunes::new(wind, spacing, DRIFT_TROUGH), x, y);
    }
    if let Layout::Flows { downhill, spacing, width } = mix.layout {
        return flows_at(seed, mix, Channels::flowing(downhill, spacing, width), x, y);
    }
    let (pond, thicket) = match mix.layout {
        Layout::Glades { pond, thicket } => (pond, thicket),
        _ => (7, 5),
    };
    let mut e = value_noise(seed, layer::ELEVATION, pond, x, y);
    let mut f = value_noise(seed, layer::FOREST, thicket, x, y);
    if matches!(mix.layout, Layout::Glades { .. }) {
        // A run opens in a glade: large as they are, no pond or thicket
        // closes round the hero's clearing.
        let near = (1.0 - from_origin / OPEN_GLADE).max(0.0);
        e += (0.5 - e) * near;
        f -= f * near;
    }
    let m = value_noise(seed, layer::MEADOW, 4, x, y);
    let chance = |layer, p| unit(hash(seed, layer, x, y)) < p;

    if e < mix.water {
        Tile::Water
    } else if e < mix.sand {
        Tile::Sand
    } else if f > mix.forest && chance(layer::TREE, mix.tree_chance) {
        Tile::Tree
    } else if e > mix.rock_above && chance(layer::ROCK, mix.rock_chance) {
        Tile::Rock
    } else if chance(layer::RUIN, mix.ruin_chance) {
        Tile::Ruin
    } else if m > mix.flowers {
        Tile::Flowers
    } else if m < mix.tall_grass {
        Tile::TallGrass
    } else if e > mix.dirt {
        Tile::Dirt
    } else {
        Tile::Grass
    }
}

/// Kumsar's rows of dunes, ready to be read at any point.
#[derive(Debug, Clone, Copy)]
struct Dunes {
    /// Where the wind blows, a unit vector over the grid.
    wind: (f32, f32),
    spacing: f32,
    lane: f32,
}

/// Where a point lies in its row of dunes: on the flat lane between two
/// dunes, or on a dune, `slope` from its foot (0) up the windward side to
/// the crest and down the steep lee side to the next lane (1).
#[derive(Debug, Clone, Copy, PartialEq)]
enum DunePart {
    Lane,
    Dune { slope: f32 },
}

/// How far up the windward side a dune's crest stands, as a share of the
/// dune: the lee side beyond it is short and steep.
const CREST: f32 = 0.78;

impl Dunes {
    fn new(wind_degrees: f32, spacing: f32, lane: f32) -> Self {
        let angle = wind_degrees.to_radians();
        Self {
            wind: (math::cos(angle), math::sin(angle)),
            spacing: spacing.max(4.0),
            lane: lane.clamp(0.0, 0.95),
        }
    }

    /// The part of its row a point in tile units (a tile's centre is half
    /// a tile in) lies on. The rows lie across the wind and wander, and
    /// their lanes widen into pans and narrow to nothing.
    fn part(&self, seed: u64, fx: f32, fy: f32) -> DunePart {
        let across = fx * self.wind.0 + fy * self.wind.1;
        // The rows bend, a little over a row's width at most.
        let bend = (smooth_noise(seed, layer::WARP, 13.0, fx, fy) - 0.5) * self.spacing * 1.4;
        let phase = ((across + bend) / self.spacing).rem_euclid(1.0);
        let lane = self.lane * (0.35 + 1.3 * smooth_noise(seed, layer::LANE, 11.0, fx, fy));
        if phase < lane { DunePart::Lane } else { DunePart::Dune { slope: (phase - lane) / (1.0 - lane) } }
    }

    /// How high the sand stands at a point, in tiles: nothing on a lane,
    /// rising gently up the windward side to the crest and falling
    /// steeply down the lee.
    fn height(&self, seed: u64, fx: f32, fy: f32) -> f32 {
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        let rise = match self.part(seed, fx, fy) {
            DunePart::Lane => 0.0,
            DunePart::Dune { slope } if slope < CREST => smooth(slope / CREST),
            DunePart::Dune { slope } => 1.0 - smooth((slope - CREST) / (1.0 - CREST)),
        };
        rise * self.spacing * 0.16
    }
}

/// Kumsar's ground at one global tile: rows of dunes across the wind with
/// lanes of hardpan between them, the rare oasis, rock in clusters and
/// bones in the lanes, scrub at the dunes' feet and cacti on their lower
/// slopes (see [`Layout::Dunes`]).
fn dunes_at(seed: u64, mix: &TerrainMix, dunes: Dunes, x: i32, y: i32) -> Tile {
    let e = value_noise(seed, layer::ELEVATION, 9, x, y);
    let chance = |layer, p| unit(hash(seed, layer, x, y)) < p;
    if e < mix.water {
        return Tile::Water;
    }
    if e < mix.sand {
        return Tile::Sand;
    }
    if e < mix.sand + 0.035 && chance(layer::MEADOW, 1.0 - mix.flowers) {
        return Tile::Flowers;
    }
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    match dunes.part(seed, fx, fy) {
        DunePart::Lane => {
            let outcrop = value_noise(seed, layer::OUTCROP, 6, x, y);
            if outcrop > mix.rock_above && chance(layer::ROCK, mix.rock_chance) {
                Tile::Rock
            } else if chance(layer::RUIN, mix.ruin_chance) {
                Tile::Ruin
            } else {
                Tile::Dirt
            }
        }
        DunePart::Dune { slope } if slope < mix.tall_grass && chance(layer::SCRUB, 0.6) => Tile::TallGrass,
        DunePart::Dune { slope } if slope < 0.4 => {
            let f = value_noise(seed, layer::FOREST, 5, x, y);
            if f > mix.forest && chance(layer::TREE, mix.tree_chance) { Tile::Tree } else { Tile::Grass }
        }
        DunePart::Dune { .. } => Tile::Grass,
    }
}

/// Sazkara's channels, ready to be read at any point.
#[derive(Debug, Clone, Copy)]
struct Channels {
    spacing: f32,
    width: f32,
    crossing: i32,
    /// For Kulzar's rivers, the way the lava flows, a unit vector over the
    /// grid: the rivers run long that way and short across it.
    flow: Option<(f32, f32)>,
}

/// How far round the hero's clearing the channels keep away, in tiles.
const OPEN_START: f32 = 12.0;

/// How far round the hero's clearing Yarpak Woods thins out, in tiles.
const OPEN_GLADE: f32 = 26.0;

/// How often a bridge of cooled basalt crosses Kulzar's lava for sure, in
/// tiles downhill (other crusts lie where they fall).
const CRUST_CROSSING: i32 = 18;

/// How much longer a lava river runs downhill than across.
const FLOW_STRETCH: f32 = 3.5;

/// How far past the water a channel's muddy, reedy bank reaches, in tiles.
const BANK: f32 = 1.6;

impl Channels {
    fn new(spacing: f32, width: f32, crossing: i32) -> Self {
        Self {
            spacing: spacing.max(6.0),
            width: width.clamp(0.02, 0.6),
            crossing: crossing.max(6),
            flow: None,
        }
    }

    /// Kulzar's lava rivers, running towards `downhill` degrees.
    fn flowing(downhill: f32, spacing: f32, width: f32) -> Self {
        let angle = downhill.to_radians();
        Self { flow: Some((math::cos(angle), math::sin(angle))), ..Self::new(spacing, width, CRUST_CROSSING) }
    }

    /// The noise whose middle contour the channels follow, pushed about
    /// by two more layers so that they wind and loop.
    fn field(&self, seed: u64, fx: f32, fy: f32) -> f32 {
        let (fx, fy) = match self.flow {
            // Lay the noise out along the flow, squashed that way.
            Some((ax, ay)) => ((fx * ax + fy * ay) / FLOW_STRETCH, fy * ax - fx * ay),
            None => (fx, fy),
        };
        let drift = self.spacing * 1.8;
        let dx = (smooth_noise(seed, layer::DRIFT_X, drift, fx, fy) - 0.5) * self.spacing;
        let dy = (smooth_noise(seed, layer::DRIFT_Y, drift, fx, fy) - 0.5) * self.spacing;
        smooth_noise(seed, layer::CHANNEL, self.spacing, fx + dx, fy + dy)
    }

    /// How far a point in tile units lies from the middle of the nearest
    /// channel, in tiles (the contour's distance over its slope).
    fn distance(&self, seed: u64, fx: f32, fy: f32) -> f32 {
        let c = self.field(seed, fx, fy);
        let gx = self.field(seed, fx + 0.5, fy) - self.field(seed, fx - 0.5, fy);
        let gy = self.field(seed, fx, fy + 0.5) - self.field(seed, fx, fy - 0.5);
        let slope = (gx * gx + gy * gy).sqrt().max(1.0 / self.spacing / 8.0);
        // The water keeps clear of the hero's clearing, so a run opens on
        // dry ground with room to fight.
        let open = (OPEN_START - (fx * fx + fy * fy).sqrt()).max(0.0);
        (c - 0.5).abs() / slope + open
    }

    /// How wide the water runs either side of a channel's middle, in tiles.
    fn half_width(&self) -> f32 {
        self.width * self.spacing * 0.5
    }

    /// Whether a tile lies on one of the boardwalks, two tiles wide, that
    /// bridge the water every `crossing` tiles each way. Both meet at the
    /// hero's clearing.
    /// On Kulzar's rivers the crossings lie straight across the flow.
    fn on_boardwalk(&self, x: i32, y: i32) -> bool {
        match self.flow {
            Some((ax, ay)) => {
                let along = x as f32 * ax + y as f32 * ay;
                along.rem_euclid(self.crossing as f32) < 2.0
            }
            None => x.rem_euclid(self.crossing) < 2 || y.rem_euclid(self.crossing) < 2,
        }
    }

    /// How high the ground stands at a point, in tiles: nothing in the
    /// channels, rising over the bank to a low crown on each hummock.
    fn height(&self, seed: u64, fx: f32, fy: f32) -> f32 {
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        let reach = self.spacing * 0.35;
        let rise = ((self.distance(seed, fx, fy) - self.half_width()) / reach).clamp(0.0, 1.0);
        smooth(rise) * self.spacing * 0.08
    }
}

/// Sazkara's ground at one global tile: channels of dark water with
/// muddy, reedy banks and drowned ruins, crossed by boardwalks and muddy
/// fords, between hummocks of reeds and grass with pools, dead trees and
/// mossy stones (see [`Layout::Channels`]).
fn channels_at(seed: u64, mix: &TerrainMix, channels: Channels, x: i32, y: i32) -> Tile {
    let chance = |layer, p| unit(hash(seed, layer, x, y)) < p;
    let walk = channels.on_boardwalk(x, y);
    let d = channels.distance(seed, x as f32 + 0.5, y as f32 + 0.5);
    let water = channels.half_width();
    if d < water {
        let ford = value_noise(seed, layer::SCRUB, 6, x, y) > 0.74;
        return if walk {
            Tile::Dirt
        } else if ford {
            Tile::Sand
        } else {
            Tile::Water
        };
    }
    if d < water + BANK {
        return if !walk && chance(layer::RUIN, mix.ruin_chance * 3.0) {
            Tile::Ruin
        } else if chance(layer::OUTCROP, mix.tall_grass) {
            Tile::TallGrass
        } else {
            Tile::Sand
        };
    }
    let crown = ((d - water - BANK) / (channels.spacing * 0.3)).min(1.0);
    let e = value_noise(seed, layer::ELEVATION, 9, x, y);
    if e < mix.water {
        return if walk { Tile::Dirt } else { Tile::Water };
    }
    if e < mix.sand {
        return Tile::Sand;
    }
    let f = value_noise(seed, layer::FOREST, 5, x, y);
    let m = value_noise(seed, layer::MEADOW, 4, x, y);
    if f > mix.forest && chance(layer::TREE, mix.tree_chance) {
        Tile::Tree
    } else if crown > mix.rock_above && chance(layer::ROCK, mix.rock_chance) {
        Tile::Rock
    } else if chance(layer::RUIN, mix.ruin_chance) {
        Tile::Ruin
    } else if m > mix.flowers {
        Tile::Flowers
    } else if m < mix.tall_grass {
        Tile::TallGrass
    } else if crown > mix.dirt {
        Tile::Dirt
    } else {
        Tile::Grass
    }
}

/// How far past the lava Kulzar's molten bank reaches, in tiles.
const MOLTEN_BANK: f32 = 0.9;

/// How many terraces Kulzar's basalt steps up in between two rivers.
const TERRACES: f32 = 3.0;

/// Kulzar's ground at one global tile: braided rivers of lava with
/// narrow molten banks and crusts of cooled basalt across them, between
/// terraces of basalt with cinder cones, charred trees, burnt shrines,
/// ash and scrub (see [`Layout::Flows`]).
fn flows_at(seed: u64, mix: &TerrainMix, rivers: Channels, x: i32, y: i32) -> Tile {
    let chance = |layer, p| unit(hash(seed, layer, x, y)) < p;
    let d = rivers.distance(seed, x as f32 + 0.5, y as f32 + 0.5);
    let lava = rivers.half_width();
    if d < lava {
        let crust = rivers.on_boardwalk(x, y) || value_noise(seed, layer::DRIFT_X, 6, x, y) > 0.66;
        return if crust { Tile::Grass } else { Tile::Water };
    }
    if d < lava + MOLTEN_BANK {
        return Tile::Sand;
    }
    let cone = value_noise(seed, layer::OUTCROP, 6, x, y);
    let f = value_noise(seed, layer::FOREST, 5, x, y);
    let m = value_noise(seed, layer::MEADOW, 4, x, y);
    if cone > mix.rock_above && chance(layer::ROCK, mix.rock_chance) {
        Tile::Rock
    } else if f > mix.forest && chance(layer::TREE, mix.tree_chance) {
        Tile::Tree
    } else if chance(layer::RUIN, mix.ruin_chance) {
        Tile::Ruin
    } else if m > mix.flowers {
        Tile::Flowers
    } else if d < lava + MOLTEN_BANK + 1.5 {
        Tile::Dirt
    } else if m < mix.tall_grass {
        Tile::TallGrass
    } else {
        Tile::Grass
    }
}

/// How much of the way between two of Buzkar's drifts the wind has
/// scoured down to frozen earth.
const DRIFT_TROUGH: f32 = 0.3;

/// How high Buzkar's drifts stand next to Kumsar's dunes of the same
/// spacing: low, so their shading reads as soft snow on white ground and
/// not as dark stains.
const DRIFT_HEIGHT: f32 = 0.4;

/// How wide the ring of pines round one of Buzkar's lakes is, on the
/// lake noise's own scale.
const PINE_RING: f32 = 0.09;

/// Buzkar's broad frozen lakes: smooth noise over a wide lattice, read
/// at a point in tile units. The land rises round the hero's clearing,
/// so the run never starts on an island.
fn lake_noise(seed: u64, fx: f32, fy: f32) -> f32 {
    let from_origin = (fx * fx + fy * fy).sqrt();
    let rise = (1.0 - from_origin / START_SHORE).max(0.0) * 0.6;
    smooth_noise(seed, layer::LAKE, 15.0, fx, fy) + rise
}

/// Whether a point on one of Buzkar's lakes lies on a pressure ridge: a
/// winding band of snowy ice two tiles wide, along the middle
/// contour of its own noise, about every `RIDGE_SPACING` tiles.
fn on_pressure_ridge(seed: u64, fx: f32, fy: f32) -> bool {
    let at = |fx: f32, fy: f32| smooth_noise(seed, layer::DRIFT_X, RIDGE_SPACING, fx, fy);
    let c = at(fx, fy);
    let gx = at(fx + 0.5, fy) - at(fx - 0.5, fy);
    let gy = at(fx, fy + 0.5) - at(fx, fy - 0.5);
    let slope = (gx * gx + gy * gy).sqrt().max(1.0 / RIDGE_SPACING / 8.0);
    (c - 0.5).abs() / slope < 1.1
}

/// How far apart Buzkar's pressure ridges run over the ice, in tiles.
const RIDGE_SPACING: f32 = 9.0;

/// How far from the hero's clearing Buzkar's land rises out of its lakes,
/// in tiles.
const START_SHORE: f32 = 24.0;

/// Buzkar's ground at one global tile: broad frozen lakes ringed by
/// pines, and between them snowfields carved by the wind into drifts with
/// rows of pines on their crests and scoured earth and ice spires in the
/// troughs (see [`Layout::Drifts`]).
fn drifts_at(seed: u64, mix: &TerrainMix, drifts: Dunes, x: i32, y: i32) -> Tile {
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    // Nothing stands in the way round the hero's clearing: the run opens
    // on open snow with room to fight.
    let open = fx * fx + fy * fy < OPEN_START * OPEN_START;
    let chance = |layer, p| !open && unit(hash(seed, layer, x, y)) < p;
    let lake = lake_noise(seed, fx, fy);
    if lake < mix.water {
        // Snowy pressure ridges wind over the ice, and can be walked.
        return if on_pressure_ridge(seed, fx, fy) { Tile::Sand } else { Tile::Water };
    }
    if lake < mix.sand {
        return Tile::Sand;
    }
    if lake < mix.sand + PINE_RING && chance(layer::TREE, mix.tree_chance) && !on_pressure_ridge(seed, fx, fy)
    {
        return Tile::Tree;
    }
    let f = value_noise(seed, layer::FOREST, 5, x, y);
    let m = value_noise(seed, layer::MEADOW, 4, x, y);
    match drifts.part(seed, fx, fy) {
        DunePart::Lane => {
            let spire = value_noise(seed, layer::OUTCROP, 6, x, y);
            if spire > mix.rock_above && chance(layer::ROCK, mix.rock_chance) {
                Tile::Rock
            } else if chance(layer::RUIN, mix.ruin_chance) {
                Tile::Ruin
            } else if m < mix.dirt {
                Tile::Dirt
            } else {
                Tile::Grass
            }
        }
        DunePart::Dune { slope } if (0.45..CREST).contains(&slope) && f > 1.0 - mix.forest => {
            if chance(layer::SCRUB, mix.tree_chance) { Tile::Tree } else { Tile::Grass }
        }
        DunePart::Dune { .. } if m > mix.flowers => Tile::Flowers,
        DunePart::Dune { .. } if m < mix.tall_grass => Tile::TallGrass,
        DunePart::Dune { .. } => Tile::Grass,
    }
}

/// How high the ground stands at a point in tile units, in tiles, for a
/// realm whose land has relief (Kumsar's dunes, Sazkara's hummocks,
/// Kulzar's terraces, Buzkar's drifts); `None` where the land is flat.
/// Presentation shades the ground by it, so it never changes a run.
pub fn relief(seed: u64, mix: &TerrainMix, fx: f32, fy: f32) -> Option<f32> {
    match mix.layout {
        Layout::Patches | Layout::Glades { .. } => None,
        Layout::Dunes { wind, spacing, lane } => Some(Dunes::new(wind, spacing, lane).height(seed, fx, fy)),
        Layout::Channels { spacing, width, crossing } => {
            Some(Channels::new(spacing, width, crossing).height(seed, fx, fy))
        }
        // The drifts rise everywhere but on the frozen lakes and their shores.
        Layout::Drifts { wind, spacing } => Some(if lake_noise(seed, fx, fy) < mix.sand {
            0.0
        } else {
            Dunes::new(wind, spacing, DRIFT_TROUGH).height(seed, fx, fy) * DRIFT_HEIGHT
        }),
        Layout::Flows { downhill, spacing, width } => {
            // The basalt steps up from the rivers in terraces.
            let rivers = Channels::flowing(downhill, spacing, width);
            let rise = rivers.height(seed, fx, fy) / (rivers.spacing * 0.08);
            Some((rise * TERRACES).floor() / TERRACES * rivers.spacing * 0.1)
        }
    }
}

/// [`value_noise`] at any point, not only a tile's corner: smooth value
/// noise in `[0, 1)` between lattice points `cell` tiles apart.
fn smooth_noise(seed: u64, layer: u64, cell: f32, fx: f32, fy: f32) -> f32 {
    let (gx, gy) = ((fx / cell).floor(), (fy / cell).floor());
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let tx = smooth(fx / cell - gx);
    let ty = smooth(fy / cell - gy);
    let (gx, gy) = (gx as i32, gy as i32);
    let at = |ix: i32, iy: i32| unit(hash(seed, layer, ix, iy));
    let bottom = at(gx, gy) + (at(gx + 1, gy) - at(gx, gy)) * tx;
    let top = at(gx, gy + 1) + (at(gx + 1, gy + 1) - at(gx, gy + 1)) * tx;
    bottom + (top - bottom) * ty
}

/// Smooth value noise in `[0, 1)` at tile `(x, y)`, interpolated between
/// random lattice points every `cell` tiles. Integer lattice maths keeps it
/// exact however far from the origin the hero wanders.
fn value_noise(seed: u64, layer: u64, cell: i32, x: i32, y: i32) -> f32 {
    let (gx, gy) = (x.div_euclid(cell), y.div_euclid(cell));
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let tx = smooth(x.rem_euclid(cell) as f32 / cell as f32);
    let ty = smooth(y.rem_euclid(cell) as f32 / cell as f32);
    let at = |ix: i32, iy: i32| unit(hash(seed, layer, ix, iy));
    let bottom = at(gx, gy) + (at(gx + 1, gy) - at(gx, gy)) * tx;
    let top = at(gx, gy + 1) + (at(gx + 1, gy + 1) - at(gx, gy + 1)) * tx;
    bottom + (top - bottom) * ty
}

/// Well-mixed 64-bit hash of a lattice point (SplitMix64 finaliser).
fn hash(seed: u64, layer: u64, x: i32, y: i32) -> u64 {
    let mut h = seed
        ^ layer.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (x as u32 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (y as u32 as u64).wrapping_mul(0x94D0_49BB_1331_11EB).rotate_left(32);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

/// Maps a hash to `[0, 1)`.
fn unit(h: u64) -> f32 {
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// Hashes a chunk's key, two small integers, with one rotate, xor and
/// multiply per word (FxHash's step). Movement and pathing look tiles up
/// several times per monster per step, and the standard SipHash was the
/// largest single cost of a crowded step (#70). The map is only looked up,
/// and evicted by its unique use ticks, never walked in hash order, so the
/// hasher changes no run.
#[derive(Debug, Clone, Copy, Default)]
struct ChunkKeyHasher(u64);

impl ChunkKeyHasher {
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

impl Hasher for ChunkKeyHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.add(u64::from(byte));
        }
    }

    fn write_i32(&mut self, n: i32) {
        self.add(u64::from(n as u32));
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

type Chunks = HashMap<(i32, i32), (Chunk, u64), BuildHasherDefault<ChunkKeyHasher>>;

/// The endless world, generated lazily. Chunks load when a tile in them is
/// asked for; once more than `capacity` are loaded the least recently used
/// ones are dropped, so walking back over recent ground stays cheap while
/// memory stays flat on a long walk.
#[derive(Debug, Clone)]
pub struct ChunkedWorld {
    seed: u64,
    capacity: usize,
    /// How the realm's ground is laid out.
    mix: TerrainMix,
    /// Loaded chunks with the tick they were last used on.
    chunks: Chunks,
    tick: u64,
}

impl ChunkedWorld {
    /// Emberwood's world for `seed` that keeps at most `capacity` chunks
    /// (at least one).
    pub fn new(seed: u64, capacity: usize) -> Self {
        Self::with_terrain(seed, capacity, TerrainMix::default())
    }

    /// A world for `seed` whose ground is laid out by `mix`, keeping at most
    /// `capacity` chunks (at least one).
    pub fn with_terrain(seed: u64, capacity: usize, mix: TerrainMix) -> Self {
        Self { seed, capacity: capacity.max(1), mix, chunks: Chunks::default(), tick: 0 }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// How this world's ground is laid out.
    pub fn terrain(&self) -> &TerrainMix {
        &self.mix
    }

    /// Maximum number of chunks kept loaded.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Number of chunks currently loaded.
    pub fn loaded_count(&self) -> usize {
        self.chunks.len()
    }

    /// Whether chunk `(cx, cy)` is loaded right now.
    pub fn is_loaded(&self, cx: i32, cy: i32) -> bool {
        self.chunks.contains_key(&(cx, cy))
    }

    /// Tile at global grid coordinates, loading its chunk if needed.
    pub fn tile_at(&mut self, x: i32, y: i32) -> Tile {
        let ((cx, cy), (lx, ly)) = chunk_coords(x, y);
        self.chunk(cx, cy).tile(lx, ly)
    }

    /// Tile at global grid coordinates if its chunk is loaded; never loads.
    pub fn loaded_tile(&self, x: i32, y: i32) -> Option<Tile> {
        let ((cx, cy), (lx, ly)) = chunk_coords(x, y);
        self.chunks.get(&(cx, cy)).map(|(chunk, _)| chunk.tile(lx, ly))
    }

    /// Chunk `(cx, cy)`, loading it if needed and marking it recently used.
    pub fn chunk(&mut self, cx: i32, cy: i32) -> &Chunk {
        self.touch(cx, cy);
        self.evict();
        &self.chunks[&(cx, cy)].0
    }

    /// Loads every chunk within `radius` chunks (a square) of the chunk
    /// holding tile `(x, y)`, then evicts the least recently used chunks
    /// outside it. Capacity grows if the square would not fit.
    pub fn load_around(&mut self, x: i32, y: i32, radius: i32) {
        let ((cx, cy), _) = chunk_coords(x, y);
        let radius = radius.max(0);
        let side = (2 * radius + 1) as usize;
        self.capacity = self.capacity.max(side * side);
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                self.touch(cx + dx, cy + dy);
            }
        }
        self.evict();
    }

    fn touch(&mut self, cx: i32, cy: i32) {
        self.tick += 1;
        let (seed, mix, tick) = (self.seed, self.mix, self.tick);
        self.chunks.entry((cx, cy)).or_insert_with(|| (generate_realm_chunk(seed, &mix, cx, cy), tick)).1 =
            tick;
    }

    fn evict(&mut self) {
        while self.chunks.len() > self.capacity {
            let Some(oldest) = self.chunks.iter().min_by_key(|(_, (_, used))| *used).map(|(key, _)| *key)
            else {
                return;
            };
            self.chunks.remove(&oldest);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::RealmId;
    use crate::world::{TILE_SIZE, TileSource, WorldMap};

    #[test]
    fn chunk_coords_split_negative_tiles_correctly() {
        assert_eq!(chunk_coords(0, 0), ((0, 0), (0, 0)));
        assert_eq!(chunk_coords(31, 32), ((0, 1), (31, 0)));
        assert_eq!(chunk_coords(-1, -32), ((-1, -1), (31, 0)));
        assert_eq!(chunk_coords(-33, 5), ((-2, 0), (31, 5)));
    }

    #[test]
    fn same_seed_and_coords_give_the_same_chunk() {
        for (cx, cy) in [(0, 0), (3, -7), (-120, 45), (100_000, -100_000)] {
            assert_eq!(generate_chunk(42, cx, cy), generate_chunk(42, cx, cy));
        }
        assert_ne!(generate_chunk(1, 4, 4), generate_chunk(2, 4, 4), "seeds should matter");
        assert_ne!(generate_chunk(1, 4, 4).tiles, generate_chunk(1, 5, 4).tiles, "chunks should differ");
    }

    #[test]
    fn chunks_tile_seamlessly() {
        let seed = 7;
        let (cx, cy) = (2, -3);
        let here = generate_chunk(seed, cx, cy);
        let right = generate_chunk(seed, cx + 1, cy);
        let above = generate_chunk(seed, cx, cy + 1);
        let (ox, oy) = here.origin();

        // Every tile matches the global terrain, whichever chunk holds it.
        for (chunk, (x0, y0)) in
            [(&here, (ox, oy)), (&right, (ox + CHUNK_SIZE, oy)), (&above, (ox, oy + CHUNK_SIZE))]
        {
            for l in 0..CHUNK_SIZE {
                for edge in [0, CHUNK_SIZE - 1] {
                    assert_eq!(
                        chunk.tile(edge, l),
                        terrain_at(seed, &TerrainMix::default(), x0 + edge, y0 + l)
                    );
                    assert_eq!(
                        chunk.tile(l, edge),
                        terrain_at(seed, &TerrainMix::default(), x0 + l, y0 + edge)
                    );
                }
            }
        }

        // The noise is continuous across the seam: no bigger jump there than
        // anywhere inside a chunk.
        let step = |x: i32, y: i32, dx: i32, dy: i32| {
            (value_noise(seed, layer::ELEVATION, 7, x, y)
                - value_noise(seed, layer::ELEVATION, 7, x + dx, y + dy))
            .abs()
        };
        let mut inside = 0.0f32;
        for y in oy..oy + CHUNK_SIZE {
            for x in ox..ox + CHUNK_SIZE - 1 {
                inside = inside.max(step(x, y, 1, 0));
            }
        }
        for l in 0..CHUNK_SIZE {
            assert!(step(ox + CHUNK_SIZE - 1, oy + l, 1, 0) <= inside + 1e-6);
            assert!(step(ox + l, oy + CHUNK_SIZE - 1, 0, 1) <= inside + 1e-6);
        }
    }

    #[test]
    fn hero_origin_is_a_walkable_clearing_with_room_to_roam() {
        for seed in 0..400 {
            let mut world = ChunkedWorld::new(seed * 7919, 16);
            for y in -3..=3 {
                for x in -3..=3 {
                    assert!(world.tile_at(x, y).is_walkable(), "seed {seed}: ({x}, {y}) is blocked");
                }
            }
            // The clearing opens onto plenty of walkable ground.
            let radius: i32 = 40;
            let mut seen = std::collections::HashSet::new();
            let mut stack = vec![(0i32, 0i32)];
            while let Some((x, y)) = stack.pop() {
                if x.abs() > radius
                    || y.abs() > radius
                    || !world.tile_at(x, y).is_walkable()
                    || !seen.insert((x, y))
                {
                    continue;
                }
                stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
            let area = (2 * radius + 1).pow(2) as usize;
            assert!(seen.len() > area / 3, "seed {seed}: only {} tiles reachable", seen.len());
        }
    }

    #[test]
    fn world_tiles_match_generated_chunks() {
        let mut world = ChunkedWorld::new(9, 4);
        let chunk = generate_chunk(9, -1, 2);
        let (ox, oy) = chunk.origin();
        for ly in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                assert_eq!(world.tile_at(ox + lx, oy + ly), chunk.tile(lx, ly));
            }
        }
        assert_eq!(world.loaded_count(), 1);
    }

    #[test]
    fn least_recently_used_chunks_are_evicted() {
        let mut world = ChunkedWorld::new(3, 3);
        world.tile_at(0, 0); // chunk (0, 0)
        world.tile_at(CHUNK_SIZE, 0); // chunk (1, 0)
        world.tile_at(2 * CHUNK_SIZE, 0); // chunk (2, 0)
        world.tile_at(1, 1); // (0, 0) is used again, so (1, 0) is now oldest
        world.tile_at(3 * CHUNK_SIZE, 0); // chunk (3, 0) pushes one out
        assert_eq!(world.loaded_count(), 3);
        assert!(world.is_loaded(0, 0) && world.is_loaded(2, 0) && world.is_loaded(3, 0));
        assert!(!world.is_loaded(1, 0));
        assert_eq!(world.loaded_tile(CHUNK_SIZE, 0), None);

        // Coming back regenerates identical ground.
        let before = generate_chunk(3, 1, 0);
        assert_eq!(world.chunk(1, 0), &before);
    }

    #[test]
    fn a_long_walk_keeps_memory_flat() {
        let mut world = ChunkedWorld::new(11, 12);
        for step in 0..2_000 {
            let x = step * 4;
            world.load_around(x, -x / 2, 1);
            assert!(world.loaded_count() <= 12);
            let ((cx, cy), _) = chunk_coords(x, -x / 2);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    assert!(world.is_loaded(cx + dx, cy + dy), "the hero's surroundings stay loaded");
                }
            }
        }
        assert!(!world.is_loaded(0, 0), "the start was left far behind");
    }

    #[test]
    fn load_around_grows_capacity_to_fit_the_window() {
        let mut world = ChunkedWorld::new(5, 4);
        world.load_around(0, 0, 2);
        assert_eq!(world.capacity(), 25);
        assert_eq!(world.loaded_count(), 25);
    }

    /// How far a hero walks straight on through `mix` before something is in
    /// the way, in tiles: the middle of many walks from open ground.
    fn usual_walk(mix: TerrainMix) -> f32 {
        const BODY: f32 = 5.0;
        let mut walks = Vec::new();
        for seed in 1..=6 {
            let mut world = ChunkedWorld::with_terrain(seed, 200, mix);
            world.load_around(0, 0, 3);
            for (sx, sy) in (-60..60).step_by(9).flat_map(|x| (-60..60).step_by(9).map(move |y| (x, y))) {
                let (x, y) = WorldMap::tile_center(sx, sy);
                if !world.is_walkable_at(x, y, BODY) {
                    continue;
                }
                for heading in 0..8 {
                    let angle = heading as f32 * std::f32::consts::FRAC_PI_4 + 0.13;
                    let (dx, dy) = (math::cos(angle), math::sin(angle));
                    let blocked = |step: &u32| {
                        let far = *step as f32 * 4.0;
                        !world.is_walkable_at(x + dx * far, y + dy * far, BODY)
                    };
                    let steps = (0..120).find(blocked).unwrap_or(120);
                    walks.push(steps as f32 * 4.0 / TILE_SIZE);
                }
            }
        }
        walks.sort_by(f32::total_cmp);
        walks[walks.len() / 2]
    }

    #[test]
    fn the_woods_leave_room_to_run_and_are_still_woods() {
        let mix = crate::realm::Realms::shipped().realms[&RealmId::Emberwood].terrain;
        // The slowest hero covers 4.4 tiles a second.
        let usual = usual_walk(mix);
        assert!(usual >= 12.0, "blocked after {usual} tiles");
        let crowded = TerrainMix {
            water: 0.24,
            sand: 0.30,
            forest: 0.66,
            tree_chance: 0.55,
            rock_above: 0.74,
            rock_chance: 0.35,
            ruin_chance: 0.006,
            layout: Layout::Patches,
            ..mix
        };
        assert!(usual_walk(crowded) < 5.0, "what it was before #437");

        let mut world = ChunkedWorld::with_terrain(3, 200, mix);
        world.load_around(0, 0, 3);
        let tiles = || (-90..90).flat_map(|x| (-90..90).map(move |y| (x, y)));
        let trees = tiles().filter(|&(x, y)| world.tile(x, y) == Tile::Tree).count();
        assert!(trees * 100 >= tiles().count() * 6, "{trees} trees");
    }

    #[test]
    fn a_realms_mix_lays_out_its_ground() {
        // Emberwood's mix is the default ground.
        assert_eq!(generate_realm_chunk(42, &TerrainMix::default(), 3, -2), generate_chunk(42, 3, -2));
        // A mix that floods everything below the highest ground leaves only
        // the starting clearing dry, and no tree or ruin anywhere.
        let flooded = TerrainMix { water: 1.0, sand: 1.0, ..TerrainMix::default() };
        let far = generate_realm_chunk(42, &flooded, 3, -2);
        assert!(far.tiles.iter().all(|&tile| tile == Tile::Water));
        let mut world = ChunkedWorld::with_terrain(42, 4, flooded);
        assert_eq!(world.terrain(), &flooded);
        assert_eq!(world.tile_at(0, 0), Tile::Dirt, "the clearing stays");
        assert_eq!(world.tile_at(100, 100), Tile::Water);
    }

    /// Buzkar's lakes are ringed by pines (#267): far more of the ground
    /// just past a lake's shore is pine than of the snowfields between
    /// the lakes, which hold only the rows along the drifts' crests.
    #[test]
    fn buzkar_rings_its_lakes_with_pines() {
        let realms = crate::realm::Realms::shipped();
        let mix = realms.spec(crate::profile::RealmId::Frostfang).terrain;
        let Layout::Drifts { wind, spacing } = mix.layout else { panic!("Buzkar lies in drifts") };
        let drifts = Dunes::new(wind, spacing, DRIFT_TROUGH);
        let (mut ring, mut ring_pines, mut field, mut field_pines) = (0.0, 0.0, 0.0, 0.0);
        for seed in 1..=3 {
            for y in -90..90 {
                for x in -90..90 {
                    let lake = lake_noise(seed, x as f32 + 0.5, y as f32 + 0.5);
                    let pine = f32::from(u8::from(drifts_at(seed, &mix, drifts, x, y) == Tile::Tree));
                    if (mix.sand..mix.sand + PINE_RING).contains(&lake) {
                        ring += 1.0;
                        ring_pines += pine;
                    } else if lake > mix.sand + 2.0 * PINE_RING {
                        field += 1.0;
                        field_pines += pine;
                    }
                }
            }
        }
        let (ring, field) = (ring_pines / ring, field_pines / field);
        assert!(ring > field * 2.5, "pines round a lake {ring}, out in the snow {field}");
    }
}
