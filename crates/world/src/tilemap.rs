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
//! in dark water and reeds, Kulzar in basalt and lava. While a run
//! is drawn in 3D ([`View3d`]), the 3D view draws the ground instead.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::ground::{
    self, CHUNK_TILES, GroundLook, bake_chunk, chunks_over, shade_relief, tile_hash, view_area,
};
use emberbound_core::{
    GameSet, GameState, HeroState, MainCamera, Player, RunSetup, SpriteLibrary, Terrain, View3d, layer,
};
use emberbound_domain::world::{TILE_SIZE, Tile, TileSource, WorldMap};

use crate::camera;
use crate::ysort::{DepthOrigin, StaticDepth};

/// Frames per second of the water ripple.
const WATER_FPS: f32 = 2.5;
/// Water ripples just above the baked ground.
const WATER_Z: f32 = layer::GROUND + 0.1;
/// Chunks drawn beyond the edge of the view on every side, so walking
/// never reveals a gap.
const DRAW_MARGIN: i32 = 1;
/// Chunks are dropped only this far beyond the view, so walking back and
/// forth over a chunk border does not bake the same chunk again and again.
const KEEP_MARGIN: i32 = 2;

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
    view3d: Res<View3d>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
) {
    // The 3D view draws the ground, water and obstacles itself.
    if view3d.0 {
        return;
    }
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
/// loaded (see [`ground::chunks_to_bake`]).
fn chunks_to_bake(terrain: &Terrain, view: Rect, shown: &ShownGround) -> Vec<(i32, i32)> {
    ground::chunks_to_bake(terrain, view, DRAW_MARGIN, |chunk| shown.0.contains_key(&chunk))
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
    let mut image = bake_chunk(tiles, library, look, left, bottom);
    shade_relief(&mut image, tiles, left, bottom);
    let image = ground.images.add(image);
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
                            library.animated(look.water(), WATER_FPS),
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
    app.init_resource::<View3d>()
        .init_resource::<ShownGround>()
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
    use emberbound_core::VIEW_HEIGHT;

    use super::*;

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
