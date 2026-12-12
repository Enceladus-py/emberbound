//! The ground in 3D: the realm's own tile art on flat ground, lit by the
//! sun and shaded by what stands on it; trees, rocks and ruins on their
//! tiles; tufts of grass and flowers that bend away from the hero.
//!
//! Streamed in chunks around the camera like the flat ground, from the
//! same baked chunk images ([`emberbound_core::ground`]). There are no
//! ledges or raised blocks: the hero never jumps, so the ground is flat.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use emberbound_core::ground::{
    CHUNK_TILES, GroundLook, bake_chunk, chunks_over, chunks_to_bake, tile_hash, view_area,
};
use emberbound_core::{GameState, HeroState, MainCamera, Player, SpriteLibrary, Terrain};
use emberbound_domain::world::{TILE_SIZE, Tile, WorldMap};

use crate::props::{Props, SCALE};
use crate::{SIN_PITCH, to_3d};

/// Chunks drawn beyond the edge of the view, and kept until this far.
const DRAW_MARGIN: i32 = 1;
const KEEP_MARGIN: i32 = 2;
/// Grass within this many world units of the hero bends away.
const BEND_REACH: f32 = 14.0;
/// How far grass right at the hero's feet leans, in radians.
const BEND_MOST: f32 = 0.9;

/// The flat quad every chunk's ground is drawn on, one chunk wide, its
/// bottom-left corner at the origin.
#[derive(Resource, Debug)]
pub(crate) struct ChunkQuad(Handle<Mesh>);

impl FromWorld for ChunkQuad {
    fn from_world(world: &mut World) -> Self {
        Self(world.resource_mut::<Assets<Mesh>>().add(chunk_quad()))
    }
}

/// One chunk of ground lying flat, stretched into the screen so that, seen
/// at [`crate::PITCH`], it covers its chunk of the 2D world.
fn chunk_quad() -> Mesh {
    let side = CHUNK_TILES as f32 * TILE_SIZE;
    let depth = side / SIN_PITCH;
    let positions = vec![[0.0, 0.0, 0.0], [side, 0.0, 0.0], [side, 0.0, -depth], [0.0, 0.0, -depth]];
    // The image's top row is the chunk's far edge.
    let uvs = vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

/// The chunks drawn right now, each one entity with everything on it as
/// children.
#[derive(Resource, Debug, Default)]
pub(crate) struct Shown(HashMap<(i32, i32), Entity>);

/// A tuft or flower that bends away from the hero.
#[derive(Component, Debug)]
pub(crate) struct Grass {
    /// Where it grows, in 3D.
    at: Vec3,
    /// Its turn about the vertical, standing straight.
    turn: Quat,
}

/// Bakes and lays the chunks coming into view, and drops those well out
/// of it.
pub(crate) fn stream(
    mut commands: Commands,
    terrain: Res<Terrain>,
    library: Res<SpriteLibrary>,
    hero: Res<HeroState>,
    quad: Res<ChunkQuad>,
    props: Res<Props>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shown: ResMut<Shown>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
) {
    let tiles = terrain.tiles();
    let look = GroundLook::of(hero.realm);
    let view = view_area(camera.single().ok(), Vec2::from(tiles.spawn_point()));
    let (keep_min, keep_max) = chunks_over(view, KEEP_MARGIN);
    shown.0.retain(|&(x, y), chunk| {
        let keep = (keep_min.x..=keep_max.x).contains(&x) && (keep_min.y..=keep_max.y).contains(&y);
        if !keep {
            commands.entity(*chunk).despawn();
        }
        keep
    });
    for (chunk_x, chunk_y) in
        chunks_to_bake(&terrain, view, DRAW_MARGIN, |chunk| shown.0.contains_key(&chunk))
    {
        let (left, bottom) = (chunk_x * CHUNK_TILES, chunk_y * CHUNK_TILES);
        let image = images.add(bake_chunk(tiles, &library, look, left, bottom));
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(image),
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            ..default()
        });
        let corner = Vec2::new(left as f32, bottom as f32) * TILE_SIZE;
        let origin = to_3d(corner, 0.0);
        let chunk = commands
            .spawn((
                Mesh3d(quad.0.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(origin),
                NotShadowCaster,
                DespawnOnExit(GameState::InRun),
            ))
            .id();
        for y in bottom..bottom + CHUNK_TILES {
            for x in left..left + CHUNK_TILES {
                dress_tile(&mut commands, &props, chunk, origin, tiles.tile(x, y), x, y);
            }
        }
        shown.0.insert((chunk_x, chunk_y), chunk);
    }
}

/// A number in `[0, 1)` for a tile, steady from run to run.
fn roll(x: i32, y: i32, salt: u32) -> f32 {
    (tile_hash(x, y, salt) % 1024) as f32 / 1024.0
}

/// Puts on tile `(x, y)` what stands or grows there, as a child of its
/// chunk (whose origin is `origin` in 3D).
fn dress_tile(
    commands: &mut Commands,
    props: &Props,
    chunk: Entity,
    origin: Vec3,
    tile: Tile,
    x: i32,
    y: i32,
) {
    let centre = Vec2::from(WorldMap::tile_center(x, y));
    let turn = Quat::from_rotation_y(roll(x, y, 2) * std::f32::consts::TAU);
    // Somewhere on the tile, away from its edges.
    let spot = |salt: u32| {
        let jitter = Vec2::new(roll(x, y, salt) - 0.5, roll(x, y, salt + 1) - 0.5) * TILE_SIZE * 0.7;
        to_3d(centre + jitter, 0.0)
    };
    let obstacle = match tile {
        Tile::Tree if roll(x, y, 3) < 0.6 => Some(&props.pine),
        Tile::Tree => Some(&props.oak),
        Tile::Rock => Some(&props.rock),
        Tile::Ruin => Some(&props.ruin),
        _ => None,
    };
    if let Some(shape) = obstacle {
        // On the tile's centre, where it blocks.
        let size = SCALE * (0.9 + roll(x, y, 4) * 0.25);
        let transform = Transform::from_translation(to_3d(centre, 0.0) - origin)
            .with_rotation(turn)
            .with_scale(Vec3::splat(size));
        commands.entity(chunk).with_child(props.outlined(shape, transform));
        return;
    }
    let mut grow = |mesh: &Handle<Mesh>, at: Vec3, salt: u32| {
        let turn = Quat::from_rotation_y(roll(x, y, salt) * std::f32::consts::TAU);
        let size = SCALE * (0.85 + roll(x, y, salt + 1) * 0.3);
        commands.entity(chunk).with_child((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(props.lit.clone()),
            Transform::from_translation(at - origin).with_rotation(turn).with_scale(Vec3::splat(size)),
            Grass { at, turn },
            NotShadowCaster,
        ));
    };
    match tile {
        Tile::TallGrass => {
            grow(&props.tuft, spot(10), 12);
            grow(&props.tuft, spot(14), 16);
        }
        Tile::Flowers => {
            let flower = &props.flowers[tile_hash(x, y, 18) % props.flowers.len()];
            grow(flower, spot(20), 22);
            grow(&props.tuft, spot(24), 26);
        }
        Tile::Grass if roll(x, y, 28) < 0.3 => grow(&props.tuft, spot(30), 32),
        _ => {}
    }
}

/// Grass near the hero leans away from them, more the nearer it is, and
/// stands straight again once they have passed.
pub(crate) fn bend_grass(
    hero: Query<&Transform, (With<Player>, Without<Grass>)>,
    mut grass: Query<(&Grass, &mut Transform)>,
) {
    let Ok(hero) = hero.single() else { return };
    // The hero's feet, on the 3D ground.
    let feet = to_3d(hero.translation.truncate() + Vec2::Y * crate::hero::FEET_Y, 0.0);
    for (blade, mut transform) in &mut grass {
        let away = (blade.at - feet).with_y(0.0);
        let distance = away.length();
        let lean = if distance < BEND_REACH && distance > 0.01 {
            let axis = Vec3::Y.cross(away / distance);
            Quat::from_axis_angle(axis, BEND_MOST * (1.0 - distance / BEND_REACH)) * blade.turn
        } else {
            blade.turn
        };
        if transform.rotation != lean {
            transform.rotation = lean;
        }
    }
}

fn forget(mut shown: ResMut<Shown>) {
    // The entities went with the previous run's state.
    shown.0.clear();
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<Shown>()
        .init_resource::<ChunkQuad>()
        .init_resource::<Props>()
        .add_systems(OnEnter(GameState::InRun), forget);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chunk's ground, seen at the pitch, covers exactly its chunk of
    /// the 2D world.
    #[test]
    fn a_chunk_quad_covers_its_chunk() {
        let mesh = chunk_quad();
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions")
        };
        let side = CHUNK_TILES as f32 * TILE_SIZE;
        let far = Vec3::from(positions[2]);
        assert!((far - to_3d(Vec2::new(side, side), 0.0)).length() < 1e-3);
    }

    #[test]
    fn rolls_are_steady_and_in_range() {
        for (x, y) in [(0, 0), (-5, 17), (1000, -3)] {
            let r = roll(x, y, 7);
            assert!((0.0..1.0).contains(&r));
            assert_eq!(r, roll(x, y, 7));
        }
    }
}
