//! Monsters in the 3D view: each one's own animated sprite, stood upright
//! on the ground where the monster is and turned to face the camera, so it
//! shows pixel for pixel as it does flat, while trees in front hide it and
//! the sun casts its shadow. The 2D monster is hidden and keeps animating;
//! its stand-in copies its frame every frame.

use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{GameState, Monster};

use crate::{facing_camera, to_3d};

/// Tints are rounded to this many steps a channel, so a flashing monster
/// reuses a handful of materials instead of making one a frame.
const TINT_STEPS: f32 = 8.0;

/// What a stand-in's quad is cut from: an atlas, a frame of it, whether it
/// is mirrored, and the sprite's anchor (as bits).
type QuadKey = (AssetId<TextureAtlasLayout>, usize, bool, [u32; 2]);

/// The stand-ins, and the quads and materials they share.
#[derive(Resource, Debug, Default)]
pub(crate) struct StandIns {
    by_monster: HashMap<Entity, Entity>,
    quads: HashMap<QuadKey, Handle<Mesh>>,
    materials: HashMap<(AssetId<Image>, [u8; 4]), Handle<StandardMaterial>>,
}

/// A monster's stand-in in the 3D view.
#[derive(Component, Debug)]
pub(crate) struct StandIn;

/// A quad showing `frame` of an atlas `size` texels big, `anchor` at the
/// origin and its bottom edge raised by `-anchor.y` of its height (a flyer's
/// hover), in the quad's own plane.
fn quad(frame: URect, size: UVec2, flip: bool, anchor: Vec2) -> Mesh {
    let (w, h) = (frame.width() as f32, frame.height() as f32);
    let (left, right) = ((-0.5 - anchor.x) * w, (0.5 - anchor.x) * w);
    let (bottom, top) = (-anchor.y * h, (1.0 - anchor.y) * h);
    let size = size.as_vec2();
    let (mut u0, mut u1) = (frame.min.x as f32 / size.x, frame.max.x as f32 / size.x);
    if flip {
        std::mem::swap(&mut u0, &mut u1);
    }
    let (v_top, v_bottom) = (frame.min.y as f32 / size.y, frame.max.y as f32 / size.y);
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![[left, bottom, 0.0], [right, bottom, 0.0], [right, top, 0.0], [left, top, 0.0]],
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_0,
            vec![[u0, v_bottom], [u1, v_bottom], [u1, v_top], [u0, v_top]],
        )
        .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

/// A tint rounded to [`TINT_STEPS`] a channel.
fn rounded_tint(color: Color) -> [u8; 4] {
    color.to_srgba().to_f32_array().map(|c| (c.clamp(0.0, 1.0) * TINT_STEPS).round() as u8)
}

/// Stands every monster up in the 3D view, with the frame its sprite shows,
/// and drops the stand-ins of monsters that are gone.
pub(crate) fn stand_up(
    mut commands: Commands,
    mut stand_ins: ResMut<StandIns>,
    layouts: Res<Assets<TextureAtlasLayout>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut monsters: Query<(Entity, &Transform, &Sprite, Option<&Anchor>, &mut Visibility), With<Monster>>,
    mut shown: Query<
        (&mut Transform, &mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>),
        (With<StandIn>, Without<Monster>),
    >,
) {
    let StandIns { by_monster, quads, materials: tints } = &mut *stand_ins;
    let mut seen = HashSet::with_capacity(by_monster.len());
    for (monster, transform, sprite, anchor, mut visibility) in &mut monsters {
        // A sprite with no atlas frame to copy (none in the game yet) stays flat.
        let Some((layout, frame)) = sprite.texture_atlas.as_ref().and_then(|atlas| {
            let layout = layouts.get(&atlas.layout)?;
            Some((layout, *layout.textures.get(atlas.index)?))
        }) else {
            visibility.set_if_neq(Visibility::Inherited);
            continue;
        };
        visibility.set_if_neq(Visibility::Hidden);
        let atlas = sprite.texture_atlas.as_ref().expect("checked above");
        let anchor = anchor.map_or(Vec2::ZERO, |anchor| anchor.0);
        let key = (atlas.layout.id(), atlas.index, sprite.flip_x, [anchor.x.to_bits(), anchor.y.to_bits()]);
        let mesh = quads
            .entry(key)
            .or_insert_with(|| meshes.add(quad(frame, layout.size, sprite.flip_x, anchor)))
            .clone();
        let tint = rounded_tint(sprite.color);
        let material = tints
            .entry((sprite.image.id(), tint))
            .or_insert_with(|| {
                let [r, g, b, a] = tint.map(|c| c as f32 / TINT_STEPS);
                materials.add(StandardMaterial {
                    base_color: Color::srgba(r, g, b, a),
                    base_color_texture: Some(sprite.image.clone()),
                    unlit: true,
                    alpha_mode: AlphaMode::Mask(0.5),
                    cull_mode: None,
                    ..default()
                })
            })
            .clone();
        // Feet on the ground at the bottom of the unlifted sprite; a
        // flyer's hover lifts the quad off them (see `quad`).
        let scale = transform.scale.truncate().abs();
        let feet = transform.translation.truncate() - Vec2::Y * frame.height() as f32 * 0.5 * scale.y;
        let placed = Transform::from_translation(to_3d(feet, 0.0))
            .with_rotation(facing_camera())
            .with_scale(scale.extend(1.0));
        seen.insert(monster);
        match by_monster.get(&monster).and_then(|stand_in| shown.get_mut(*stand_in).ok()) {
            Some((mut at, mut shown_mesh, mut shown_material)) => {
                *at = placed;
                if shown_mesh.0 != mesh {
                    shown_mesh.0 = mesh;
                }
                if shown_material.0 != material {
                    shown_material.0 = material;
                }
            }
            None => {
                let stand_in = commands
                    .spawn((
                        StandIn,
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        placed,
                        DespawnOnExit(GameState::InRun),
                    ))
                    .id();
                by_monster.insert(monster, stand_in);
            }
        }
    }
    by_monster.retain(|monster, stand_in| {
        let alive = seen.contains(monster);
        if !alive {
            commands.entity(*stand_in).despawn();
        }
        alive
    });
}

fn forget(mut stand_ins: ResMut<StandIns>) {
    // The stand-ins went with the previous run's state.
    stand_ins.by_monster.clear();
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<StandIns>().add_systems(OnEnter(GameState::InRun), forget);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corners(mesh: &Mesh) -> Vec<[f32; 3]> {
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions")
        };
        positions.clone()
    }

    #[test]
    fn a_walker_stands_on_its_feet_and_a_flyer_hovers() {
        let frame = URect::new(16, 0, 32, 24);
        let walker = corners(&quad(frame, UVec2::new(64, 24), false, Vec2::ZERO));
        assert_eq!(walker[0], [-8.0, 0.0, 0.0]);
        assert_eq!(walker[2], [8.0, 24.0, 0.0]);
        let flyer = corners(&quad(frame, UVec2::new(64, 24), false, Vec2::new(0.0, -6.0 / 24.0)));
        assert_eq!(flyer[0], [-8.0, 6.0, 0.0]);
    }

    #[test]
    fn a_mirrored_frame_swaps_its_sides() {
        let frame = URect::new(16, 0, 32, 16);
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
            quad(frame, UVec2::new(64, 16), true, Vec2::ZERO).attribute(Mesh::ATTRIBUTE_UV_0).cloned()
        else {
            panic!("no uvs")
        };
        assert_eq!(uvs[0], [0.5, 1.0]);
        assert_eq!(uvs[1], [0.25, 1.0]);
    }

    #[test]
    fn tints_round_to_a_few_steps() {
        assert_eq!(rounded_tint(Color::WHITE), [8, 8, 8, 8]);
        assert_eq!(
            rounded_tint(Color::srgba(0.51, 0.0, 1.0, 0.49)),
            rounded_tint(Color::srgba(0.5, 0.0, 1.0, 0.5))
        );
    }
}
