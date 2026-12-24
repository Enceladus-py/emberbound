//! The ground on the maps, in the realm's colours, turned the way the screen
//! shows it (#339): up the map is up the screen, so where a goal lies on the
//! map is the way to push the stick.
//!
//! An endless run keeps only the ground round the hero loaded, and drops
//! what lies behind. The maps show more than that, so they keep the same
//! world on the side ([`MapGround`]): its ground is a pure function of the
//! run's seed and realm, so what it shows is the ground the hero will find
//! there, never a guess. It is worked out a chunk or so a frame, and ground
//! not worked out yet is left blank.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use emberbound_core::{GameState, RunSetup, Terrain, ViewAngle};
use emberbound_domain::chunk::{CHUNK_SIZE, ChunkedWorld, chunk_coords};
use emberbound_domain::profile::RealmId;
use emberbound_domain::world::{TILE_SIZE, Tile, WorldMap};

/// Chunks kept: far more than both maps show at once, at a kilobyte each.
const CAPACITY: usize = 400;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<MapGround>().add_systems(
        OnEnter(GameState::InRun),
        (|terrain: Res<Terrain>, mut ground: ResMut<MapGround>| *ground = MapGround::of(&terrain))
            .after(RunSetup::Reset)
            .before(RunSetup::Spawn),
    );
}

/// The run's ground as the maps read it.
#[derive(Resource, Default)]
pub(crate) enum MapGround {
    #[default]
    None,
    Valley(WorldMap),
    Endless(ChunkedWorld),
}

/// Where a world position lies on the maps' plane: in tiles, as the screen
/// turns and squashes the ground, y up.
pub(crate) fn plane(world: Vec2) -> Vec2 {
    ViewAngle::get().to_screen(world) / TILE_SIZE
}

/// The world position at a point of the maps' plane.
fn world_at(plane: Vec2) -> Vec2 {
    ViewAngle::get().to_ground(plane * TILE_SIZE)
}

/// A stretch of the maps' plane to be drawn as a picture: `size` pixels,
/// `per_tile` of them a tile, round `centre`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Area {
    centre: Vec2,
    pub size: UVec2,
    per_tile: f32,
}

impl Area {
    /// An even number of pixels each way, at least `size`, round (to the
    /// nearest pixel) the world position `centre`. Every picture's pixels
    /// lie on one grid, so two that overlap show the same ground alike.
    pub fn around(centre: Vec2, size: Vec2, per_tile: f32) -> Self {
        let size = (size / 2.0).ceil().max(Vec2::ONE).as_uvec2() * 2;
        Self { centre: (plane(centre) * per_tile).round() / per_tile, size, per_tile }
    }

    /// Its middle, on the maps' plane.
    pub fn centre(&self) -> Vec2 {
        self.centre
    }

    /// Its size on the maps' plane, in tiles.
    pub fn tiles(&self) -> Vec2 {
        self.size.as_vec2() / self.per_tile
    }

    /// The chunks it shows any of, those nearest its middle first.
    fn chunks(&self) -> Vec<(i32, i32)> {
        let half = self.tiles() / 2.0;
        let corners = [half, -half, half * Vec2::new(1.0, -1.0), half * Vec2::new(-1.0, 1.0)]
            .map(|corner| world_at(self.centre + corner));
        let min = corners.into_iter().reduce(Vec2::min).unwrap_or_default();
        let max = corners.into_iter().reduce(Vec2::max).unwrap_or_default();
        let ((x0, y0), _) = chunk_coords_at(min);
        let ((x1, y1), _) = chunk_coords_at(max);
        let side = CHUNK_SIZE as f32 * TILE_SIZE;
        let from_middle =
            |(cx, cy): (i32, i32)| plane((Vec2::new(cx as f32, cy as f32) + 0.5) * side) - self.centre;
        // How far a chunk reaches from its middle on the plane, each way.
        let reach = [Vec2::new(side, side), Vec2::new(side, -side)]
            .map(|corner| plane(corner / 2.0).abs())
            .into_iter()
            .fold(Vec2::ZERO, Vec2::max);
        let mut chunks: Vec<(i32, i32)> = (y0..=y1)
            .flat_map(|cy| (x0..=x1).map(move |cx| (cx, cy)))
            .filter(|&chunk| from_middle(chunk).abs().cmple(half + reach).all())
            .collect();
        chunks.sort_by(|&a, &b| from_middle(a).length_squared().total_cmp(&from_middle(b).length_squared()));
        chunks
    }
}

/// The chunk a world position lies in, and the tile in it.
fn chunk_coords_at(world: Vec2) -> ((i32, i32), (i32, i32)) {
    let (x, y) = WorldMap::tile_coords(world.x, world.y);
    chunk_coords(x, y)
}

impl MapGround {
    pub fn of(terrain: &Terrain) -> Self {
        match terrain {
            Terrain::Valley(map) => Self::Valley(map.clone()),
            Terrain::Endless(world) => {
                Self::Endless(ChunkedWorld::with_terrain(world.seed(), CAPACITY, *world.terrain()))
            }
        }
    }

    /// Works out up to `budget` more chunks of `area`, those nearest its
    /// middle first. Returns how many it did and whether all are there now.
    pub fn load(&mut self, area: Area, budget: usize) -> (usize, bool) {
        let Self::Endless(world) = self else { return (0, true) };
        let missing: Vec<(i32, i32)> =
            area.chunks().into_iter().filter(|&(cx, cy)| !world.is_loaded(cx, cy)).collect();
        for &(cx, cy) in missing.iter().take(budget) {
            world.chunk(cx, cy);
        }
        (missing.len().min(budget), missing.len() <= budget)
    }

    /// The tile at `(x, y)`, or `None` past a valley's edge and where the
    /// ground is not worked out yet.
    pub fn tile(&self, x: i32, y: i32) -> Option<Tile> {
        match self {
            Self::None => None,
            Self::Valley(map) => ((0..map.width() as i32).contains(&x)
                && (0..map.height() as i32).contains(&y))
            .then(|| map.tile(x, y)),
            Self::Endless(world) => world.loaded_tile(x, y),
        }
    }

    /// A picture of `area`, in `realm`'s colours; clear where
    /// [`MapGround::tile`] knows nothing.
    pub fn bake(&self, realm: RealmId, area: Area) -> Image {
        let size = area.size.max(UVec2::ONE);
        let mut pixels = Vec::with_capacity((size.x * size.y * 4) as usize);
        let per_tile = if area.per_tile > 0.0 { area.per_tile } else { 1.0 };
        let half = size.as_vec2() / 2.0;
        // A pixel right and a pixel down, as steps over the ground.
        let (right, down) = (world_at(Vec2::X / per_tile), world_at(Vec2::NEG_Y / per_tile));
        let corner = world_at(area.centre + Vec2::new(-half.x, half.y) / per_tile);
        for row in 0..size.y {
            for column in 0..size.x {
                let at = corner + right * (column as f32 + 0.5) + down * (row as f32 + 0.5);
                let (x, y) = WorldMap::tile_coords(at.x, at.y);
                pixels.extend(self.tile(x, y).map_or([0; 4], |tile| tile_color(realm, tile)));
            }
        }
        Image::new(
            Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        )
    }
}

/// Whether a ground colour is light enough that a pale mark on it is lost.
pub(super) fn is_pale([r, g, b, _]: [u8; 4]) -> bool {
    let luma = 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
    luma > 160.0
}

/// The maps' colour for a tile in `realm`: the woods in their own greens,
/// every other realm in the colours its card on the realm screen uses, so
/// Buzkar's snow isn't shown as grass; all of them deepened, as the world
/// itself is, so the icons stand out on it.
pub(super) fn tile_color(realm: RealmId, tile: Tile) -> [u8; 4] {
    let [r, g, b, a] = plain_color(realm, tile);
    let grey = (u32::from(r) * 2 + u32::from(g) * 5 + u32::from(b)) / 8;
    let deepen = |channel: u8| ((u32::from(channel) * 3 + grey) * DEPTH / 400) as u8;
    [deepen(r), deepen(g), deepen(b), a]
}

/// How bright the maps' ground is, in percent of its colours.
const DEPTH: u32 = 74;

fn plain_color(realm: RealmId, tile: Tile) -> [u8; 4] {
    if realm != RealmId::Emberwood {
        let [r, g, b] = crate::realms::tile_color(realm, tile);
        return [r, g, b, 0xff];
    }
    match tile {
        Tile::Grass | Tile::Flowers => [0x5a, 0xa8, 0x4e, 0xff],
        Tile::TallGrass => [0x4f, 0x9c, 0x4a, 0xff],
        Tile::Dirt => [0x8a, 0x5a, 0x3a, 0xff],
        Tile::Sand => [0xdc, 0xc0, 0x84, 0xff],
        Tile::Water => [0x3b, 0x6c, 0xba, 0xff],
        Tile::Tree => [0x1e, 0x54, 0x40, 0xff],
        Tile::Rock | Tile::Ruin => [0x73, 0x73, 0x8a, 0xff],
    }
}

#[cfg(test)]
mod tests {
    use emberbound_core::GameRng;
    use emberbound_domain::world;

    use super::*;

    /// The colour of a picture's pixel.
    fn pixel(image: &Image, area: Area, column: u32, row: u32) -> [u8; 4] {
        let index = ((row * area.size.x + column) * 4) as usize;
        image.data.as_ref().unwrap()[index..index + 4].try_into().unwrap()
    }

    #[test]
    fn the_picture_shows_the_ground_as_the_screen_does_and_nothing_past_its_edge() {
        let map = world::generate(40, 24, &mut GameRng::new(3));
        let ground = MapGround::of(&Terrain::Valley(map.clone()));
        let middle = Vec2::new(20.0, 12.0) * TILE_SIZE;
        let area = Area::around(middle, Vec2::new(160.0, 80.0), 2.5);
        assert_eq!(area.size, UVec2::new(160, 80));
        let image = ground.bake(RealmId::Emberwood, area);
        let (mut shown, mut clear) = (0, 0);
        for (column, row) in (0..160).step_by(7).flat_map(|c| (0..80).step_by(3).map(move |r| (c, r))) {
            let off = Vec2::new(column as f32 + 0.5 - 80.0, 40.0 - row as f32 - 0.5) / 2.5;
            let at = world_at(area.centre() + off);
            let (x, y) = WorldMap::tile_coords(at.x, at.y);
            let inside = (0..40).contains(&x) && (0..24).contains(&y);
            let wanted = if inside { tile_color(RealmId::Emberwood, map.tile(x, y)) } else { [0; 4] };
            assert_eq!(pixel(&image, area, column, row), wanted, "({x}, {y})");
            if inside { shown += 1 } else { clear += 1 }
        }
        assert!(shown > 50 && clear > 50, "{shown} shown, {clear} clear");
    }

    #[test]
    fn two_pictures_that_overlap_agree_on_every_pixel() {
        let mut ground = MapGround::of(&Terrain::endless(4));
        let area = |hero: Vec2| Area::around(hero, Vec2::splat(60.0), 1.9);
        let (one, two) = (area(Vec2::new(100.0, 40.0)), area(Vec2::new(213.0, 97.0)));
        ground.load(one, usize::MAX);
        ground.load(two, usize::MAX);
        let moved = ((two.centre() - one.centre()) * 1.9).round().as_ivec2();
        let (first, second) = (ground.bake(RealmId::Marsh, one), ground.bake(RealmId::Marsh, two));
        let mut same = 0;
        for (column, row) in (0..60).flat_map(|c| (0..60).map(move |r| (c, r))) {
            let (c, r) = (column - moved.x, row + moved.y);
            if (0..60).contains(&c) && (0..60).contains(&r) {
                same += i32::from(
                    pixel(&first, one, column as u32, row as u32) == pixel(&second, two, c as u32, r as u32),
                );
            }
        }
        let shared = (60 - moved.x.abs()) * (60 - moved.y.abs());
        // A pixel whose middle falls on a tile's very edge may round either way.
        assert!(shared > 1000 && same * 100 >= shared * 99, "{same} of {shared}, moved {moved}");
    }

    #[test]
    fn far_ground_is_worked_out_a_little_at_a_time_and_is_the_runs_own() {
        let mut run = Terrain::endless(4);
        let mut ground = MapGround::of(&run);
        let far = Vec2::new(300.5, -89.5) * TILE_SIZE;
        let area = Area::around(far, Vec2::new(300.0, 200.0), 2.0);
        assert_eq!(ground.tile(300, -90), None, "nothing is made up");
        let (did, whole) = ground.load(area, 2);
        assert!(did == 2 && !whole);
        assert!(ground.tile(300, -90).is_some(), "the middle comes first");
        for _ in 0..60 {
            ground.load(area, 2);
        }
        assert_eq!(ground.load(area, 2), (0, true));
        let image = ground.bake(RealmId::Emberwood, area);
        assert!(image.data.unwrap().chunks(4).all(|pixel| pixel[3] == 0xff), "all of it is there");
        run.load_around(far);
        for (dx, dy) in [(0, 0), (-30, 12), (25, -31)] {
            let (x, y) = (300 + dx, -90 + dy);
            assert_eq!(ground.tile(x, y), Some(run.tiles().tile(x, y)), "({x}, {y})");
        }
    }

    #[test]
    fn buzkar_is_mapped_in_snow_not_grass() {
        let snow = tile_color(RealmId::Frostfang, Tile::Grass);
        assert!(is_pale(snow), "Buzkar's snow should count as pale ground");
        assert!(!is_pale(tile_color(RealmId::Emberwood, Tile::Grass)));
        assert!(snow[..3].iter().all(|&channel| channel >= 0xa0), "pale snow: {snow:?}");
        let [r, g, b, _] = tile_color(RealmId::Emberwood, Tile::Grass);
        assert!(g > r && g > b, "green grass");
    }
}
