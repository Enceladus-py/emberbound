//! How the ground looks, shared by everything that draws it: the flat
//! ground of `world` and the 3D view of `view3d`.
//!
//! Each realm draws the same kinds of tile in its own look ([`GroundLook`]):
//! Yarpak Woods in green, Buzkar in snow and ice, Kumsar in sand, Sazkara
//! in dark water and reeds, Kulzar in basalt and lava. The ground
//! is baked into small chunk images ([`bake_chunk`]) of [`CHUNK_TILES`] tiles a side,
//! streamed in and out around the camera ([`chunks_over`], [`view_area`],
//! [`chunks_to_bake`]). Where a realm's land has relief (Kumsar's dunes),
//! [`shade_relief`] lights the slopes that face the sun and shades the
//! ones turned away, so the flat ground reads as rolling sand.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use emberbound_domain::profile::RealmId;
use emberbound_domain::world::{TILE_SIZE, Tile, TileSource};
use wgpu_types::{Extent3d, TextureDimension, TextureFormat};

use crate::{GameState, SpriteId, SpriteLibrary, Terrain, VIEW_HEIGHT};

/// Edge length of a baked ground chunk, in tiles.
pub const CHUNK_TILES: i32 = 8;
/// Half the widest view the camera is assumed to show before it has
/// worked out its real area (an ultra-wide 2.4:1 window).
pub const FALLBACK_HALF_VIEW: Vec2 = Vec2::new(VIEW_HEIGHT * 1.2, VIEW_HEIGHT * 0.5);

/// The sprites a realm draws its ground with, one for each kind of tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundLook {
    grass: SpriteId,
    tall_grass: SpriteId,
    flowers: SpriteId,
    dirt: SpriteId,
    sand: SpriteId,
    /// Animated: every tile of it steps through the frames together.
    water: SpriteId,
    tree: SpriteId,
    rock: SpriteId,
    ruin: SpriteId,
}

impl GroundLook {
    /// Yarpak Woods: green meadows, oaks and pines, and rippling water.
    pub const WOODS: Self = Self {
        grass: SpriteId::TileGrass,
        tall_grass: SpriteId::TileTallGrass,
        flowers: SpriteId::TileFlowers,
        dirt: SpriteId::TileDirt,
        sand: SpriteId::TileSand,
        water: SpriteId::TileWater,
        tree: SpriteId::Tree,
        rock: SpriteId::Rock,
        ruin: SpriteId::Ruin,
    };

    /// Buzkar: snowfields, frozen ponds and dark pines.
    pub const SNOW: Self = Self {
        grass: SpriteId::TileSnow,
        tall_grass: SpriteId::TileSnowReeds,
        flowers: SpriteId::TileSnowBlooms,
        dirt: SpriteId::TileFrozenEarth,
        sand: SpriteId::TileSnowShore,
        water: SpriteId::TileIce,
        tree: SpriteId::SnowPine,
        rock: SpriteId::SnowRock,
        ruin: SpriteId::SnowRuin,
    };

    /// Kumsar: dunes, oases, cacti and bleached bones.
    pub const DUNES: Self = Self {
        grass: SpriteId::TileDune,
        tall_grass: SpriteId::TileDuneScrub,
        flowers: SpriteId::TileDuneBlooms,
        dirt: SpriteId::TileHardpan,
        sand: SpriteId::TileOasisShore,
        water: SpriteId::TileOasis,
        tree: SpriteId::Cactus,
        rock: SpriteId::SandRock,
        ruin: SpriteId::BleachedBones,
    };

    /// Sazkara: dark bog, reed beds, fog, black water and drowned trees.
    pub const MARSH: Self = Self {
        grass: SpriteId::TileBog,
        tall_grass: SpriteId::TileMarshReeds,
        flowers: SpriteId::TileMarshMist,
        dirt: SpriteId::TileMud,
        sand: SpriteId::TileMarshShore,
        water: SpriteId::TileDarkWater,
        tree: SpriteId::DrownedTree,
        rock: SpriteId::MarshRock,
        ruin: SpriteId::SunkenRuin,
    };

    /// Kulzar: black basalt under falling ash, cinder scrub, lava rivers
    /// with molten banks, charred trees and basalt boulders.
    pub const CALDERA: Self = Self {
        grass: SpriteId::TileBasalt,
        tall_grass: SpriteId::TileCinderScrub,
        flowers: SpriteId::TileAshfall,
        dirt: SpriteId::TileScorched,
        sand: SpriteId::TileMoltenBank,
        water: SpriteId::TileLava,
        tree: SpriteId::CharredTree,
        rock: SpriteId::BasaltRock,
        ruin: SpriteId::AshenRuin,
    };

    /// The undercity: worn flagstones all over (#549).
    pub const HALL: Self = Self {
        grass: SpriteId::TileHall,
        tall_grass: SpriteId::TileHall,
        flowers: SpriteId::TileHall,
        dirt: SpriteId::TileHall,
        sand: SpriteId::TileHall,
        water: SpriteId::TileDarkWater,
        tree: SpriteId::BasaltRock,
        rock: SpriteId::BasaltRock,
        ruin: SpriteId::AshenRuin,
    };

    /// How the ground of `screen` looks, with the run (or the camp) in `realm`.
    pub fn on(screen: GameState, realm: RealmId) -> Self {
        if screen == GameState::Undercity { Self::HALL } else { Self::of(realm) }
    }

    /// How the run's realm looks.
    pub fn of(realm: RealmId) -> Self {
        match realm {
            RealmId::Emberwood => Self::WOODS,
            RealmId::Frostfang => Self::SNOW,
            RealmId::Sunscar => Self::DUNES,
            RealmId::Marsh => Self::MARSH,
            RealmId::Caldera => Self::CALDERA,
        }
    }

    /// The ground sprite under a tile. Obstacles stand on the open ground.
    pub fn ground(&self, tile: Tile) -> SpriteId {
        match tile {
            Tile::Grass | Tile::Tree | Tile::Rock | Tile::Ruin => self.grass,
            Tile::TallGrass => self.tall_grass,
            Tile::Flowers => self.flowers,
            Tile::Dirt => self.dirt,
            Tile::Sand => self.sand,
            Tile::Water => self.water,
        }
    }

    /// The sprite of the water, which ripples.
    pub fn water(&self) -> SpriteId {
        self.water
    }

    /// The sprite standing on a tile, if it is an obstacle.
    pub fn obstacle(&self, tile: Tile) -> Option<SpriteId> {
        match tile {
            Tile::Tree => Some(self.tree),
            Tile::Rock => Some(self.rock),
            Tile::Ruin => Some(self.ruin),
            _ => None,
        }
    }
}

/// How a step kicks up the ground: bits that hop and fall back (grass,
/// reeds, petals), a cloud that drifts up and spreads (dust, sand, snow
/// powder), or drops that splash (water, ice chips).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Bits,
    Dust,
    Splash,
}

/// An sRGB colour from the game's palette (`crates/pixelart/src/palette.rs`),
/// mostly from the world's colours the ground is drawn in.
const fn rgb(hex: u32) -> Color {
    Color::srgb(
        ((hex >> 16) & 0xff) as f32 / 255.0,
        ((hex >> 8) & 0xff) as f32 / 255.0,
        (hex & 0xff) as f32 / 255.0,
    )
}

/// Woods: lime and grass green, cream petals, sand and pale tan dust, sky
/// spray. Buzkar: snow, its blue shade, frozen earth, ice. Kumsar: pale
/// sand and coral blooms.
const LIME: Color = rgb(0x5c8250);
const GRASS: Color = rgb(0x4a7044);
const CREAM: Color = rgb(0xfdf1b0);
const SAND: Color = rgb(0xcfa766);
const TAN: Color = rgb(0xa97a4a);
const SKY: Color = rgb(0x4f9cb4);
const FOAM: Color = rgb(0xb6e0ea);
const SNOW: Color = rgb(0xe6edf5);
const SNOW_SHADE: Color = rgb(0xa3b6d2);
const FROZEN_EARTH: Color = rgb(0x6f7182);
const ICE: Color = rgb(0xaee3f2);
const SAND_LIGHT: Color = rgb(0xefdba6);
const CORAL: Color = rgb(0xee6a4c);
const BOG: Color = rgb(0x3e5a46);
const REED: Color = rgb(0x7a8450);
const MUD: Color = rgb(0x4b3b30);
const MUD_LIGHT: Color = rgb(0x6a5442);
const BLACK_WATER: Color = rgb(0x2b4248);
const MIST: Color = rgb(0xc3cfc8);
const ASH: Color = rgb(0xa3a8b8);
const BASALT: Color = rgb(0x45414f);
const EMBER: Color = rgb(0xf5932e);
const LAVA_GLOW: Color = rgb(0xfacd4e);

impl GroundLook {
    /// What a step on a tile kicks up, and in which two colours: grass bits
    /// on grass, dust on paths, sand on the shore, spray in water, snow in
    /// Buzkar, sand on Kumsar's dunes and green bits on its oasis rims,
    /// and mud and dark water in Sazkara, and ash and sparks in Kulzar.
    pub fn step_puff(&self, tile: Tile) -> (StepKind, [Color; 2]) {
        if *self == Self::HALL {
            return (StepKind::Dust, [ASH, BASALT]);
        }
        if *self == Self::CALDERA {
            return match tile {
                Tile::Water | Tile::Sand => (StepKind::Bits, [EMBER, LAVA_GLOW]),
                _ => (StepKind::Dust, [ASH, BASALT]),
            };
        }
        if *self == Self::MARSH {
            return match tile {
                Tile::Water => (StepKind::Splash, [BLACK_WATER, MIST]),
                Tile::Dirt | Tile::Sand => (StepKind::Splash, [MUD, MUD_LIGHT]),
                Tile::Flowers => (StepKind::Dust, [MIST, BOG]),
                _ => (StepKind::Bits, [REED, BOG]),
            };
        }
        if *self == Self::DUNES {
            return match tile {
                Tile::Water => (StepKind::Splash, [SKY, FOAM]),
                Tile::Sand => (StepKind::Bits, [LIME, GRASS]),
                Tile::Flowers => (StepKind::Bits, [CORAL, SAND]),
                Tile::Dirt => (StepKind::Dust, [SAND, TAN]),
                _ => (StepKind::Dust, [SAND_LIGHT, SAND]),
            };
        }
        let snow = *self == Self::SNOW;
        match (tile, snow) {
            (Tile::Water, false) => (StepKind::Splash, [SKY, FOAM]),
            (Tile::Water, true) => (StepKind::Splash, [ICE, SNOW]),
            (Tile::Dirt, false) => (StepKind::Dust, [SAND, TAN]),
            (Tile::Dirt, true) => (StepKind::Dust, [FROZEN_EARTH, SNOW_SHADE]),
            (Tile::Sand, false) => (StepKind::Dust, [CREAM, SAND]),
            (Tile::Flowers, false) => (StepKind::Bits, [CREAM, LIME]),
            (_, false) => (StepKind::Bits, [LIME, GRASS]),
            (_, true) => (StepKind::Dust, [SNOW, SNOW_SHADE]),
        }
    }
}

/// Deterministic, well-mixed hash of a tile position; picks sprite variants
/// so a map always looks the same without consuming the game's randomness.
/// `salt` decorrelates the ground from the obstacle standing on it.
pub fn tile_hash(x: i32, y: i32, salt: u32) -> usize {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ salt;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    h as usize
}

/// The chunks (in [`CHUNK_TILES`] units) overlapping a world rectangle
/// grown by `margin` chunks on every side.
pub fn chunks_over(area: Rect, margin: i32) -> (IVec2, IVec2) {
    let chunk = CHUNK_TILES as f32 * TILE_SIZE;
    let min = (area.min / chunk).floor().as_ivec2() - IVec2::splat(margin);
    let max = (area.max / chunk).floor().as_ivec2() + IVec2::splat(margin);
    (min, max)
}

/// The world area a camera shows, or a wide area around `fallback_centre`
/// before it has worked out its real area.
pub fn view_area(camera: Option<(&Transform, &Projection)>, fallback_centre: Vec2) -> Rect {
    let Some((transform, projection)) = camera else {
        return Rect::from_center_half_size(fallback_centre, FALLBACK_HALF_VIEW);
    };
    let area = match projection {
        Projection::Orthographic(ortho) if ortho.area.width() > 0.0 => ortho.area,
        _ => Rect::from_center_half_size(Vec2::ZERO, FALLBACK_HALF_VIEW),
    };
    // The camera may be turned and squashed (an isometric view, #339): the
    // ground it shows is its screen's corners on the ground, boxed.
    let corners = [area.min, area.max, Vec2::new(area.min.x, area.max.y), Vec2::new(area.max.x, area.min.y)]
        .map(|corner| transform.transform_point(corner.extend(0.0)).truncate());
    corners.iter().skip(1).fold(Rect::from_corners(corners[0], corners[0]), |rect, &p| rect.union_point(p))
}

/// The chunks around `view` (grown by `margin` chunks) that are not drawn
/// yet and whose terrain is loaded. A chunk over unloaded terrain would bake
/// as forest and stay that way, so it waits for a later frame, once the
/// terrain around the hero has caught up.
pub fn chunks_to_bake(
    terrain: &Terrain,
    view: Rect,
    margin: i32,
    shown: impl Fn((i32, i32)) -> bool,
) -> Vec<(i32, i32)> {
    let (min, max) = chunks_over(view, margin);
    let mut chunks = Vec::new();
    for chunk_y in min.y..=max.y {
        for chunk_x in min.x..=max.x {
            let corner = IVec2::new(chunk_x, chunk_y) * CHUNK_TILES;
            if !shown((chunk_x, chunk_y))
                && terrain.is_area_loaded(corner, corner + IVec2::splat(CHUNK_TILES - 1))
            {
                chunks.push((chunk_x, chunk_y));
            }
        }
    }
    chunks
}

/// Draws the ground of the chunk whose bottom-left tile is `(left,
/// bottom)`, in the realm's look. Water is drawn in its first frame.
pub fn bake_chunk(
    tiles: &dyn TileSource,
    library: &SpriteLibrary,
    look: GroundLook,
    left: i32,
    bottom: i32,
) -> Image {
    let tile_px = TILE_SIZE as usize;
    let side = CHUNK_TILES as usize * tile_px;
    let mut pixels = vec![0u8; side * side * 4];
    for ty in 0..CHUNK_TILES {
        for tx in 0..CHUNK_TILES {
            let (x, y) = (left + tx, bottom + ty);
            let frame = library.pixels(look.ground(tiles.tile(x, y)), tile_hash(x, y, 0));
            // Images are stored top row first while world y grows upwards.
            let top = (CHUNK_TILES - 1 - ty) as usize * tile_px;
            let left = tx as usize * tile_px;
            for row in 0..tile_px {
                let dst = ((top + row) * side + left) * 4;
                let src = row * tile_px * 4;
                pixels[dst..dst + tile_px * 4].copy_from_slice(&frame[src..src + tile_px * 4]);
            }
        }
    }
    Image::new(
        Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// How strongly a slope's tilt to or from the sun lights or shades it:
/// gently, so the dunes shape the land without striping the field the
/// creatures cross (#338).
const RELIEF_STRENGTH: f32 = 0.35;
/// The darkest and brightest a slope gets, as a share of its colour.
const RELIEF_RANGE: (f32, f32) = (0.75, 1.15);
/// How many pixels apart the relief light is worked out (see
/// [`shade_relief`]); it divides a chunk's side.
const RELIEF_STEP: usize = 4;
/// Where the sunlight comes from over the ground, in world units (x to
/// the right, y up the screen): low on the lower left, as `view3d`'s sun
/// travels to the upper right and away.
const SUN_FROM: Vec2 = Vec2::new(-0.7, -0.5);

/// How much a slope of the given rise per tile along x and y is lit (above
/// 1) or shaded (below 1) by the sun.
pub fn relief_light(slope: Vec2) -> f32 {
    (1.0 - RELIEF_STRENGTH * slope.dot(SUN_FROM)).clamp(RELIEF_RANGE.0, RELIEF_RANGE.1)
}

/// Lights and shades a baked chunk (see [`bake_chunk`]) by the land's
/// relief, if it has any (Kumsar's dunes): sunward slopes warm and bright,
/// slopes turned away dimmed towards blue. Flat land is left as it is.
pub fn shade_relief(image: &mut Image, tiles: &dyn TileSource, left: i32, bottom: i32) {
    let side = (CHUNK_TILES * TILE_SIZE as i32) as usize;
    let px = 1.0 / TILE_SIZE;
    // A pixel's centre in tile units, its column from the left and its row
    // from the top (a column or row may step past the image, for the slopes).
    let at = |column: i32, row: i32| {
        (
            left as f32 + (column as f32 + 0.5) * px,
            bottom as f32 + CHUNK_TILES as f32 - (row as f32 + 0.5) * px,
        )
    };
    let (fx, fy) = at(0, 0);
    if tiles.relief(fx, fy).is_none() {
        return;
    }
    let Some(data) = image.data.as_mut() else { return };
    // The light is worked out every `RELIEF_STEP` pixels and blended in
    // between: reading the height at every pixel costs a few milliseconds a
    // chunk, and the dunes are far wider than the step.
    let nodes = side / RELIEF_STEP + 1;
    let ring = nodes + 2;
    let mut heights = vec![0.0f32; ring * ring];
    for row in 0..ring {
        for column in 0..ring {
            let step = RELIEF_STEP as i32;
            let (fx, fy) = at((column as i32 - 1) * step, (row as i32 - 1) * step);
            heights[row * ring + column] = tiles.relief(fx, fy).unwrap_or(0.0);
        }
    }
    let height = |column: usize, row: usize| heights[row * ring + column];
    let mut light = vec![1.0f32; nodes * nodes];
    for row in 0..nodes {
        for column in 0..nodes {
            let (c, r) = (column + 1, row + 1);
            // Rise per tile, with world y growing up the image.
            let slope = Vec2::new(height(c + 1, r) - height(c - 1, r), height(c, r - 1) - height(c, r + 1))
                / (2.0 * RELIEF_STEP as f32 * px);
            light[row * nodes + column] = relief_light(slope);
        }
    }
    for row in 0..side {
        let (r, ty) = (row / RELIEF_STEP, (row % RELIEF_STEP) as f32 / RELIEF_STEP as f32);
        for column in 0..side {
            let (c, tx) = (column / RELIEF_STEP, (column % RELIEF_STEP) as f32 / RELIEF_STEP as f32);
            let node = |c: usize, r: usize| light[r * nodes + c];
            let top = node(c, r) + (node(c + 1, r) - node(c, r)) * tx;
            let under = node(c, r + 1) + (node(c + 1, r + 1) - node(c, r + 1)) * tx;
            let light = top + (under - top) * ty;
            if (light - 1.0).abs() < 0.01 {
                continue;
            }
            // Lit sand warms, shaded sand cools.
            let tint = if light > 1.0 {
                [light, 1.0 + (light - 1.0) * 0.8, 1.0 + (light - 1.0) * 0.4]
            } else {
                [light, light + (1.0 - light) * 0.1, light + (1.0 - light) * 0.35]
            };
            let pixel = &mut data[(row * side + column) * 4..][..3];
            for (channel, factor) in pixel.iter_mut().zip(tint) {
                *channel = (f32::from(*channel) * factor).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TILES: [Tile; 9] = [
        Tile::Grass,
        Tile::TallGrass,
        Tile::Flowers,
        Tile::Dirt,
        Tile::Sand,
        Tile::Water,
        Tile::Tree,
        Tile::Rock,
        Tile::Ruin,
    ];

    /// Regression: Yarpak Woods is drawn with the sprites it always was.
    #[test]
    fn the_woods_keep_their_look() {
        let woods = GroundLook::of(RealmId::Emberwood);
        let ground = TILES.map(|tile| woods.ground(tile));
        use SpriteId::*;
        assert_eq!(
            ground,
            [
                TileGrass,
                TileTallGrass,
                TileFlowers,
                TileDirt,
                TileSand,
                TileWater,
                TileGrass,
                TileGrass,
                TileGrass
            ]
        );
        let obstacles = TILES.map(|tile| woods.obstacle(tile));
        assert_eq!(obstacles[..6], [None; 6]);
        assert_eq!(obstacles[6..], [Some(Tree), Some(Rock), Some(Ruin)]);
    }

    /// Buzkar (#190) is drawn in snow and ice: every kind of tile has a
    /// sprite of its own there, and none of them is the woods'.
    #[test]
    fn buzkar_is_drawn_in_snow_and_ice() {
        let (snow, woods) = (GroundLook::of(RealmId::Frostfang), GroundLook::WOODS);
        assert_eq!(snow, GroundLook::SNOW);
        assert_eq!(snow.ground(Tile::Grass), SpriteId::TileSnow);
        assert_eq!(snow.ground(Tile::Water), SpriteId::TileIce);
        assert_eq!(snow.obstacle(Tile::Tree), Some(SpriteId::SnowPine));
        for tile in TILES {
            assert_ne!(snow.ground(tile), woods.ground(tile), "{tile:?}");
            assert_eq!(snow.obstacle(tile).is_some(), woods.obstacle(tile).is_some(), "{tile:?}");
            if let Some(pine) = snow.obstacle(tile) {
                assert_ne!(Some(pine), woods.obstacle(tile), "{tile:?}");
            }
        }
    }

    /// Sazkara (#194) is drawn in dark water and reeds: every kind of tile
    /// has a sprite of its own there, none of the other realms'.
    #[test]
    fn sazkara_is_drawn_in_dark_water_and_reeds() {
        let marsh = GroundLook::of(RealmId::Marsh);
        assert_eq!(marsh, GroundLook::MARSH);
        assert_eq!(marsh.ground(Tile::Water), SpriteId::TileDarkWater);
        assert_eq!(marsh.ground(Tile::TallGrass), SpriteId::TileMarshReeds);
        assert_eq!(marsh.obstacle(Tile::Tree), Some(SpriteId::DrownedTree));
        for other in [GroundLook::WOODS, GroundLook::SNOW, GroundLook::DUNES] {
            for tile in TILES {
                assert_ne!(marsh.ground(tile), other.ground(tile), "{tile:?}");
                assert_eq!(marsh.obstacle(tile).is_some(), other.obstacle(tile).is_some(), "{tile:?}");
                if let Some(obstacle) = marsh.obstacle(tile) {
                    assert_ne!(Some(obstacle), other.obstacle(tile), "{tile:?}");
                }
            }
        }
        // Black water splashes, mud squelches.
        assert_eq!(marsh.step_puff(Tile::Water).0, StepKind::Splash);
        assert_eq!(marsh.step_puff(Tile::Dirt).0, StepKind::Splash);
    }

    /// Kumsar (#193) is drawn in sand: every kind of tile has a sprite of
    /// its own there, neither the woods' nor Buzkar's.
    #[test]
    fn kumsar_is_drawn_in_sand() {
        let dunes = GroundLook::of(RealmId::Sunscar);
        assert_eq!(dunes, GroundLook::DUNES);
        assert_eq!(dunes.ground(Tile::Grass), SpriteId::TileDune);
        assert_eq!(dunes.ground(Tile::Water), SpriteId::TileOasis);
        assert_eq!(dunes.obstacle(Tile::Tree), Some(SpriteId::Cactus));
        assert_eq!(dunes.obstacle(Tile::Ruin), Some(SpriteId::BleachedBones));
        for other in [GroundLook::WOODS, GroundLook::SNOW] {
            for tile in TILES {
                assert_ne!(dunes.ground(tile), other.ground(tile), "{tile:?}");
                assert_eq!(dunes.obstacle(tile).is_some(), other.obstacle(tile).is_some(), "{tile:?}");
                if let Some(obstacle) = dunes.obstacle(tile) {
                    assert_ne!(Some(obstacle), other.obstacle(tile), "{tile:?}");
                }
            }
        }
        // Sand kicks up as dust, the oasis splashes.
        assert_eq!(dunes.step_puff(Tile::Grass).0, StepKind::Dust);
        assert_eq!(dunes.step_puff(Tile::Water).0, StepKind::Splash);
    }

    /// Kulzar (#195) is drawn in basalt and lava: every kind of tile has a
    /// sprite of its own there, none of the other realms'.
    #[test]
    fn kulzar_is_drawn_in_basalt_and_lava() {
        let caldera = GroundLook::of(RealmId::Caldera);
        assert_eq!(caldera, GroundLook::CALDERA);
        assert_eq!(caldera.ground(Tile::Water), SpriteId::TileLava);
        assert_eq!(caldera.ground(Tile::Sand), SpriteId::TileMoltenBank);
        assert_eq!(caldera.obstacle(Tile::Rock), Some(SpriteId::BasaltRock));
        for other in [GroundLook::WOODS, GroundLook::SNOW, GroundLook::DUNES, GroundLook::MARSH] {
            for tile in TILES {
                assert_ne!(caldera.ground(tile), other.ground(tile), "{tile:?}");
                assert_eq!(caldera.obstacle(tile).is_some(), other.obstacle(tile).is_some(), "{tile:?}");
                if let Some(obstacle) = caldera.obstacle(tile) {
                    assert_ne!(Some(obstacle), other.obstacle(tile), "{tile:?}");
                }
            }
        }
        // Basalt kicks up ash; the lava and its banks throw sparks.
        assert_eq!(caldera.step_puff(Tile::Grass), (StepKind::Dust, [ASH, BASALT]));
        assert_eq!(caldera.step_puff(Tile::Water), (StepKind::Bits, [EMBER, LAVA_GLOW]));
    }

    /// Every realm kicks up its own ground: grass in the woods, snow in
    /// Buzkar, dust on paths and spray in water.
    #[test]
    fn steps_kick_up_the_ground_they_land_on() {
        let (woods, snow) = (GroundLook::WOODS, GroundLook::SNOW);
        assert_eq!(woods.step_puff(Tile::Grass).0, StepKind::Bits);
        assert_eq!(woods.step_puff(Tile::Dirt).0, StepKind::Dust);
        assert_eq!(woods.step_puff(Tile::Water).0, StepKind::Splash);
        assert_eq!(snow.step_puff(Tile::Grass), (StepKind::Dust, [SNOW, SNOW_SHADE]));
        for tile in TILES {
            assert_ne!(woods.step_puff(tile).1, snow.step_puff(tile).1, "{tile:?}");
        }
    }

    #[test]
    fn chunks_over_covers_the_area_and_its_margin() {
        let chunk = CHUNK_TILES as f32 * TILE_SIZE;
        let area = Rect::new(-10.0, 5.0, chunk + 1.0, chunk - 1.0);
        assert_eq!(chunks_over(area, 0), (IVec2::new(-1, 0), IVec2::new(1, 0)));
        assert_eq!(chunks_over(area, 2), (IVec2::new(-3, -2), IVec2::new(3, 2)));
    }

    #[test]
    fn the_view_falls_back_to_a_wide_area_around_the_start() {
        let area = view_area(None, Vec2::new(100.0, 50.0));
        assert_eq!(area.center(), Vec2::new(100.0, 50.0));
        assert_eq!(area.half_size(), FALLBACK_HALF_VIEW);
    }

    /// Kumsar's dunes are lit on the side facing the low sun (from the
    /// lower left) and shaded on the side turned away; flat ground stays
    /// as it was baked.
    #[test]
    fn dunes_catch_the_sun_on_one_side() {
        assert_eq!(relief_light(Vec2::ZERO), 1.0);
        // Rising to the right and up faces the sun on the lower left.
        assert!(relief_light(Vec2::new(0.5, 0.3)) > 1.1);
        assert!(relief_light(Vec2::new(-0.5, -0.3)) < 0.9);
        // A steep lee face is dark but never black.
        assert_eq!(relief_light(Vec2::new(-5.0, -5.0)), RELIEF_RANGE.0);

        use emberbound_domain::chunk::ChunkedWorld;
        use emberbound_domain::realm::{Layout, TerrainMix};
        let blank = || {
            Image::new(
                Extent3d { width: 128, height: 128, depth_or_array_layers: 1 },
                TextureDimension::D2,
                vec![200; 128 * 128 * 4],
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::RENDER_WORLD,
            )
        };
        let mut flat = blank();
        shade_relief(&mut flat, &ChunkedWorld::new(3, 4), 8, 8);
        assert_eq!(flat.data, blank().data, "the woods are flat");

        let dunes =
            TerrainMix { layout: Layout::Dunes { wind: 35.0, spacing: 10.0, lane: 0.36 }, ..default() };
        let mut shaded = blank();
        shade_relief(&mut shaded, &ChunkedWorld::with_terrain(3, 4, dunes), 8, 8);
        let data = shaded.data.unwrap();
        let reds: Vec<u8> = data.chunks(4).map(|pixel| pixel[0]).collect();
        assert!(reds.iter().any(|&red| red > 210), "some slopes are lit");
        assert!(reds.iter().any(|&red| red < 190), "some slopes are shaded");
    }
}
