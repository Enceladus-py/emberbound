//! The ground: baked into small chunk images, with water and obstacles as
//! sprites on top, streamed in and out around the camera.
//!
//! Drawing every tile as a sprite would be thousands of sprites, which
//! phones feel every frame. Ground never changes during a run, so each
//! chunk is drawn once on the CPU when it comes into view and dropped
//! (with its water and obstacles) once it is well out of view. The chunks
//! of terrain this reads are kept loaded around the hero by
//! [`keep_terrain_loaded`].
//!
//! Chunks are drawn as a `Mesh2d` quad with a `ColorMaterial` rather than a
//! `Sprite`. On Adreno GPUs under WebGL2 (Galaxy S25, #47) the sprite
//! pipeline samples each sprite at a single texel, so every chunk came out
//! as one flat colour. The mesh pipeline passes texture coordinates per
//! vertex instead of per instance.
//!
//! Each realm draws the same kinds of tile in its own look ([`GroundLook`]):
//! Yarpak Woods in green, Buzkar in snow and ice, Kumsar in sand, Sazkara
//! in dark water and reeds, Kulzar in basalt and lava.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;
use emberbound_core::{
    GameSet, GameState, HeroState, MainCamera, Player, RunSetup, SpriteId, SpriteLibrary, Terrain,
    VIEW_HEIGHT, layer,
};
use emberbound_domain::profile::RealmId;
use emberbound_domain::world::{TILE_SIZE, Tile, TileSource, WorldMap};

use crate::camera;
use crate::ysort::{DepthOrigin, StaticDepth};

/// Frames per second of the water ripple.
const WATER_FPS: f32 = 2.5;
/// Edge length of a baked ground chunk, in tiles.
const CHUNK_TILES: i32 = 8;
/// Water ripples just above the baked ground.
const WATER_Z: f32 = layer::GROUND + 0.1;
/// Chunks drawn beyond the edge of the view on every side, so walking
/// never reveals a gap.
const DRAW_MARGIN: i32 = 1;
/// Chunks are dropped only this far beyond the view, so walking back and
/// forth over a chunk border does not bake the same chunk again and again.
const KEEP_MARGIN: i32 = 2;
/// Half the widest view the camera is assumed to show before it has
/// worked out its real area (an ultra-wide 2.4:1 window).
const FALLBACK_HALF_VIEW: Vec2 = Vec2::new(VIEW_HEIGHT * 1.2, VIEW_HEIGHT * 0.5);

/// The sprites a realm draws its ground with, one for each kind of tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GroundLook {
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
    const WOODS: Self = Self {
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
    const SNOW: Self = Self {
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
    const DUNES: Self = Self {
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
    const MARSH: Self = Self {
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
    const CALDERA: Self = Self {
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

    /// How the run's realm looks.
    fn of(realm: RealmId) -> Self {
        match realm {
            RealmId::Emberwood => Self::WOODS,
            RealmId::Frostfang => Self::SNOW,
            RealmId::Sunscar => Self::DUNES,
            RealmId::Marsh => Self::MARSH,
            RealmId::Caldera => Self::CALDERA,
        }
    }

    /// The ground sprite under a tile. Obstacles stand on the open ground.
    fn ground(&self, tile: Tile) -> SpriteId {
        match tile {
            Tile::Grass | Tile::Tree | Tile::Rock | Tile::Ruin => self.grass,
            Tile::TallGrass => self.tall_grass,
            Tile::Flowers => self.flowers,
            Tile::Dirt => self.dirt,
            Tile::Sand => self.sand,
            Tile::Water => self.water,
        }
    }

    /// The sprite standing on a tile, if it is an obstacle.
    fn obstacle(&self, tile: Tile) -> Option<SpriteId> {
        match tile {
            Tile::Tree => Some(self.tree),
            Tile::Rock => Some(self.rock),
            Tile::Ruin => Some(self.ruin),
            _ => None,
        }
    }
}

/// Deterministic, well-mixed hash of a tile position; picks sprite variants
/// so a map always looks the same without consuming the game's randomness.
/// `salt` decorrelates the ground from the obstacle standing on it.
fn tile_hash(x: i32, y: i32, salt: u32) -> usize {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ salt;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    h as usize
}

/// The quad every ground chunk is drawn on: one chunk wide, with its
/// bottom-left corner at the origin.
#[derive(Resource, Debug)]
struct ChunkQuad(Handle<Mesh>);

impl FromWorld for ChunkQuad {
    fn from_world(world: &mut World) -> Self {
        let side = CHUNK_TILES as f32 * TILE_SIZE;
        let quad =
            Mesh::from(Rectangle::new(side, side)).translated_by(Vec3::new(side * 0.5, side * 0.5, 0.0));
        Self(world.resource_mut::<Assets<Mesh>>().add(quad))
    }
}

/// The chunks drawn right now, with the entities that make up each one.
#[derive(Resource, Debug, Default)]
struct ShownGround(HashMap<(i32, i32), Vec<Entity>>);

/// Loads the terrain around the hero before anything reads it this frame.
fn keep_terrain_loaded(hero: Query<&Transform, With<Player>>, mut terrain: ResMut<Terrain>) {
    let Ok(hero) = hero.single() else { return };
    let position = hero.translation.truncate();
    // Checked through `Deref` first so the terrain is only marked changed
    // when the hero actually reaches new ground.
    if !terrain.is_loaded_around(position) {
        terrain.load_around(position);
    }
}

/// The chunks (in [`CHUNK_TILES`] units) overlapping a world rectangle
/// grown by `margin` chunks on every side.
fn chunks_over(area: Rect, margin: i32) -> (IVec2, IVec2) {
    let chunk = CHUNK_TILES as f32 * TILE_SIZE;
    let min = (area.min / chunk).floor().as_ivec2() - IVec2::splat(margin);
    let max = (area.max / chunk).floor().as_ivec2() + IVec2::splat(margin);
    (min, max)
}

/// The world area the camera shows.
fn view_area(camera: Option<(&Transform, &Projection)>, fallback_centre: Vec2) -> Rect {
    let Some((transform, projection)) = camera else {
        return Rect::from_center_half_size(fallback_centre, FALLBACK_HALF_VIEW);
    };
    let centre = transform.translation.truncate();
    match projection {
        Projection::Orthographic(ortho) if ortho.area.width() > 0.0 => {
            Rect::from_corners(centre + ortho.area.min, centre + ortho.area.max)
        }
        _ => Rect::from_center_half_size(centre, FALLBACK_HALF_VIEW),
    }
}

/// Bakes the chunks coming into view and drops those well out of it.
fn stream_ground(
    mut commands: Commands,
    terrain: Res<Terrain>,
    library: Res<SpriteLibrary>,
    depth: Res<DepthOrigin>,
    quad: Res<ChunkQuad>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut shown: ResMut<ShownGround>,
    hero: Res<HeroState>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
) {
    let tiles = terrain.tiles();
    let look = GroundLook::of(hero.realm);
    let view = view_area(camera.single().ok(), Vec2::from(tiles.spawn_point()));

    let (keep_min, keep_max) = chunks_over(view, KEEP_MARGIN);
    shown.0.retain(|&(x, y), entities| {
        let keep = (keep_min.x..=keep_max.x).contains(&x) && (keep_min.y..=keep_max.y).contains(&y);
        if !keep {
            for entity in entities.drain(..) {
                commands.entity(entity).despawn();
            }
        }
        keep
    });

    for (chunk_x, chunk_y) in chunks_to_bake(&terrain, view, &shown) {
        let ground = GroundAssets { look, quad: &quad.0, images: &mut images, materials: &mut materials };
        let entities = spawn_chunk(&mut commands, tiles, &library, &depth, ground, chunk_x, chunk_y);
        shown.0.insert((chunk_x, chunk_y), entities);
    }
}

/// The chunks around `view` that are not drawn yet and whose terrain is
/// loaded. A chunk over unloaded terrain would bake as forest and stay that
/// way, so it waits for a later frame, once [`keep_terrain_loaded`] has
/// caught up.
fn chunks_to_bake(terrain: &Terrain, view: Rect, shown: &ShownGround) -> Vec<(i32, i32)> {
    let (min, max) = chunks_over(view, DRAW_MARGIN);
    let mut chunks = Vec::new();
    for chunk_y in min.y..=max.y {
        for chunk_x in min.x..=max.x {
            let corner = IVec2::new(chunk_x, chunk_y) * CHUNK_TILES;
            if !shown.0.contains_key(&(chunk_x, chunk_y))
                && terrain.is_area_loaded(corner, corner + IVec2::splat(CHUNK_TILES - 1))
            {
                chunks.push((chunk_x, chunk_y));
            }
        }
    }
    chunks
}

/// What a chunk's ground is drawn with.
struct GroundAssets<'a> {
    look: GroundLook,
    quad: &'a Handle<Mesh>,
    images: &'a mut Assets<Image>,
    materials: &'a mut Assets<ColorMaterial>,
}

/// Spawns the ground image, water and obstacles of one chunk.
fn spawn_chunk(
    commands: &mut Commands,
    tiles: &dyn TileSource,
    library: &SpriteLibrary,
    depth: &DepthOrigin,
    ground: GroundAssets,
    chunk_x: i32,
    chunk_y: i32,
) -> Vec<Entity> {
    let scope = DespawnOnExit(GameState::InRun);
    let (left, bottom) = (chunk_x * CHUNK_TILES, chunk_y * CHUNK_TILES);
    let look = ground.look;
    let image = ground.images.add(bake_chunk(tiles, library, look, left, bottom));
    // Keeps the default blended mode, so the chunk is drawn in the same
    // pass and z-order as the sprites around it, just like the old sprite.
    let material = ground.materials.add(ColorMaterial { texture: Some(image), ..default() });
    let mut entities = vec![
        commands
            .spawn((
                Mesh2d(ground.quad.clone()),
                MeshMaterial2d(material),
                Transform::from_xyz(left as f32 * TILE_SIZE, bottom as f32 * TILE_SIZE, layer::GROUND),
                scope.clone(),
            ))
            .id(),
    ];

    for y in bottom..bottom + CHUNK_TILES {
        for x in left..left + CHUNK_TILES {
            let tile = tiles.tile(x, y);
            let (cx, cy) = WorldMap::tile_center(x, y);
            if tile == Tile::Water {
                // Water frames are an animation; every tile ripples in step.
                entities.push(
                    commands
                        .spawn((
                            library.animated(look.water, WATER_FPS),
                            Transform::from_xyz(cx, cy, WATER_Z),
                            scope.clone(),
                        ))
                        .id(),
                );
            }
            if let Some(id) = look.obstacle(tile) {
                // Anchored by its foot to the bottom edge of the tile. It
                // never moves, so it is depth-sorted only when spawned or
                // when the depth origin moves.
                let foot = cy - TILE_SIZE * 0.5;
                entities.push(
                    commands
                        .spawn((
                            library.sprite_frame(id, tile_hash(x, y, 1)),
                            Anchor::BOTTOM_CENTER,
                            Transform::from_xyz(cx, foot, depth.depth(foot)),
                            StaticDepth,
                            scope.clone(),
                        ))
                        .id(),
                );
            }
        }
    }
    entities
}

/// Draws the ground of the chunk whose bottom-left tile is `(left,
/// bottom)`, in the realm's look.
fn bake_chunk(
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

fn forget_ground(mut shown: ResMut<ShownGround>) {
    // The entities themselves went with the previous run's state.
    shown.0.clear();
}

/// Gameplay: the terrain stays loaded around the hero.
pub(crate) fn register(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        keep_terrain_loaded
            .after(GameSet::Movement)
            .before(GameSet::Combat)
            .run_if(in_state(GameState::InRun)),
    );
}

/// Presentation: the ground is drawn around the camera.
pub(crate) fn register_view(app: &mut App) {
    app.init_resource::<ShownGround>()
        .init_resource::<ChunkQuad>()
        .add_systems(OnEnter(GameState::InRun), forget_ground.in_set(RunSetup::Reset))
        .add_systems(
            OnEnter(GameState::InRun),
            stream_ground.in_set(RunSetup::Spawn).after(camera::snap_to_start),
        )
        .add_systems(Update, stream_ground.after(camera::apply_shake).run_if(in_state(GameState::InRun)));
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

    /// Every chunk `chunks_over` reaches for a view.
    fn chunk_count(view: Rect) -> usize {
        let (min, max) = chunks_over(view, DRAW_MARGIN);
        ((max.x - min.x + 1) * (max.y - min.y + 1)) as usize
    }

    #[test]
    fn a_very_wide_view_never_bakes_ground_over_unloaded_terrain() {
        let mut terrain = Terrain::endless(9);
        let (sx, sy) = terrain.tiles().spawn_point();
        let terrain_chunk = 32.0 * TILE_SIZE;
        // Stand just inside a terrain-chunk border, so loaded ground ends
        // one terrain chunk away on the right, and look through a very
        // wide (5:1) window.
        let hero = Vec2::new(((sx / terrain_chunk).floor() + 1.0) * terrain_chunk - 8.0, sy);
        terrain.load_around(hero);
        let view = Rect::from_center_half_size(hero, Vec2::new(VIEW_HEIGHT * 2.5, VIEW_HEIGHT * 0.5));

        let mut shown = ShownGround::default();
        let baked = chunks_to_bake(&terrain, view, &shown);
        assert!(!baked.is_empty());
        assert!(baked.len() < chunk_count(view), "the view should reach past the loaded terrain");
        let Terrain::Endless(world) = &terrain else { unreachable!() };
        for &(cx, cy) in &baked {
            for ty in 0..CHUNK_TILES {
                for tx in 0..CHUNK_TILES {
                    let (x, y) = (cx * CHUNK_TILES + tx, cy * CHUNK_TILES + ty);
                    assert!(
                        world.loaded_tile(x, y).is_some(),
                        "chunk ({cx}, {cy}) covers unloaded tile ({x}, {y})"
                    );
                }
            }
            shown.0.insert((cx, cy), Vec::new());
        }

        // Once the terrain further right loads, the skipped chunks are baked.
        terrain.load_around(hero + Vec2::new(terrain_chunk, 0.0));
        let late = chunks_to_bake(&terrain, view, &shown);
        assert_eq!(baked.len() + late.len(), chunk_count(view));
        assert!(late.iter().all(|chunk| !baked.contains(chunk)));
    }

    #[test]
    fn a_valley_bakes_every_chunk_in_view() {
        let terrain = Terrain::default();
        let view = view_area(None, Vec2::ZERO);
        assert_eq!(chunks_to_bake(&terrain, view, &ShownGround::default()).len(), chunk_count(view));
    }
}
