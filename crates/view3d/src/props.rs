//! The shapes the woods are built from, each made once and shared by every
//! copy so that all copies of one draw together: pines, oaks, rocks, a
//! ruined pillar, grass tufts and flowers, with their outline shells.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::Face;
use emberbound_domain::world::TILE_SIZE;

use crate::lowpoly::{LowPoly, hex};

// The game's palette (crates/pixelart/src/palette.rs).
pub(crate) const OUTLINE: [u8; 3] = hex(0x2b1b33);
pub(crate) const COAL: [u8; 3] = hex(0x1d1a24);
pub(crate) const STONE_DARK: [u8; 3] = hex(0x45414f);
pub(crate) const STONE: [u8; 3] = hex(0x73738a);
pub(crate) const STONE_LIGHT: [u8; 3] = hex(0xa3a8b8);
pub(crate) const STEEL: [u8; 3] = hex(0xd3d9e2);
pub(crate) const RED: [u8; 3] = hex(0xc23a3e);
pub(crate) const MAROON: [u8; 3] = hex(0x7c2238);
pub(crate) const GOLD: [u8; 3] = hex(0xfacd4e);
pub(crate) const CREAM: [u8; 3] = hex(0xfdf1b0);
pub(crate) const BARK_DARK: [u8; 3] = hex(0x54362e);
pub(crate) const BARK: [u8; 3] = hex(0x8a5a3a);
pub(crate) const SKIN: [u8; 3] = hex(0xf2bd96);
pub(crate) const GREEN_DEEP: [u8; 3] = hex(0x1e5440);
pub(crate) const GREEN: [u8; 3] = hex(0x38824a);
pub(crate) const GRASS_SHADE: [u8; 3] = hex(0x4f9c4a);
pub(crate) const GRASS: [u8; 3] = hex(0x5aa84e);
pub(crate) const LIME: [u8; 3] = hex(0x98d660);
pub(crate) const NAVY: [u8; 3] = hex(0x263468);
pub(crate) const PINK: [u8; 3] = hex(0xe86a9a);
pub(crate) const SKY: [u8; 3] = hex(0x5fafe4);

/// Shapes are built a tile to a unit and drawn this many world units to it.
pub(crate) const SCALE: f32 = TILE_SIZE;
/// Outlines are one world unit (one texel) thick.
pub(crate) const OUTLINE_UNITS: f32 = 1.0;

/// A shape and its outline shell.
#[derive(Debug, Clone)]
pub(crate) struct Outlined {
    pub body: Handle<Mesh>,
    pub hull: Handle<Mesh>,
}

impl Outlined {
    /// Builds a shape drawn at `scale` world units to its unit, with an
    /// outline one world unit thick.
    pub(crate) fn new(meshes: &mut Assets<Mesh>, shape: &LowPoly, scale: f32) -> Self {
        Self { body: meshes.add(shape.mesh()), hull: meshes.add(shape.hull(OUTLINE_UNITS / scale)) }
    }
}

/// The shared materials and shapes.
#[derive(Resource, Debug)]
pub(crate) struct Props {
    /// Lit, rough, no shine: the colour comes from each vertex.
    pub lit: Handle<StandardMaterial>,
    /// The outline shell: unlit plum, only its back faces.
    pub outline: Handle<StandardMaterial>,
    pub pine: Outlined,
    pub oak: Outlined,
    pub rock: Outlined,
    pub ruin: Outlined,
    /// Small enough to go without outlines or shadows.
    pub tuft: Handle<Mesh>,
    pub flowers: [Handle<Mesh>; 3],
}

impl FromWorld for Props {
    fn from_world(world: &mut World) -> Self {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let lit = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            ..default()
        });
        let outline = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(OUTLINE[0], OUTLINE[1], OUTLINE[2]),
            unlit: true,
            cull_mode: Some(Face::Front),
            ..default()
        });
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let flowers = [CREAM, PINK, SKY].map(|petals| meshes.add(flower(petals).mesh()));
        Self {
            lit,
            outline,
            pine: Outlined::new(&mut meshes, &pine(), SCALE),
            oak: Outlined::new(&mut meshes, &oak(), SCALE),
            rock: Outlined::new(&mut meshes, &rock(), SCALE),
            ruin: Outlined::new(&mut meshes, &ruin(), SCALE),
            tuft: meshes.add(tuft().mesh()),
            flowers,
        }
    }
}

impl Props {
    /// A shape with its outline as a child.
    pub(crate) fn outlined(&self, shape: &Outlined, transform: Transform) -> impl Bundle {
        (
            Mesh3d(shape.body.clone()),
            MeshMaterial3d(self.lit.clone()),
            transform,
            children![(Mesh3d(shape.hull.clone()), MeshMaterial3d(self.outline.clone()), NotShadowCaster)],
        )
    }
}

/// A pine: three tiers of needles on a short trunk, two tiles tall.
fn pine() -> LowPoly {
    let mut lp = LowPoly::default();
    lp.prism(Vec3::ZERO, 0.12, 0.5, 5, 0.3, BARK_DARK);
    lp.cone(Vec3::Y * 0.35, 0.62, 0.9, 6, 0.0, GREEN_DEEP);
    lp.cone(Vec3::Y * 0.85, 0.48, 0.8, 6, 0.5, GREEN);
    lp.cone(Vec3::Y * 1.3, 0.32, 0.7, 6, 0.0, GRASS_SHADE);
    lp
}

/// An oak: a round crown on a trunk.
fn oak() -> LowPoly {
    let mut lp = LowPoly::default();
    lp.prism(Vec3::ZERO, 0.13, 0.75, 5, 0.0, BARK);
    lp.ico(Vec3::Y * 1.12, Vec3::new(0.62, 0.55, 0.62), Quat::from_rotation_y(0.4), GREEN);
    lp.ico(Vec3::new(0.22, 1.4, 0.12), Vec3::splat(0.34), Quat::from_rotation_x(0.6), GRASS);
    lp
}

/// A boulder with a lighter stone leaning on it.
fn rock() -> LowPoly {
    let mut lp = LowPoly::default();
    lp.ico(Vec3::Y * 0.2, Vec3::new(0.44, 0.34, 0.36), Quat::from_rotation_y(0.3), STONE);
    lp.ico(Vec3::new(0.26, 0.1, 0.22), Vec3::splat(0.16), Quat::from_rotation_z(0.5), STONE_LIGHT);
    lp
}

/// A broken pillar on a worn plinth, a fallen block beside it.
fn ruin() -> LowPoly {
    let mut lp = LowPoly::default();
    lp.cuboid(Vec3::Y * 0.07, Vec3::new(0.4, 0.07, 0.36), STONE_DARK);
    lp.prism(Vec3::Y * 0.14, 0.2, 0.7, 6, 0.2, STONE_LIGHT);
    lp.prism(Vec3::Y * 0.84, 0.23, 0.1, 6, 0.4, STONE);
    lp.cuboid(Vec3::new(0.3, 0.08, 0.25), Vec3::new(0.11, 0.08, 0.09), STONE);
    lp
}

/// Three blades of grass.
fn tuft() -> LowPoly {
    let mut lp = LowPoly::default();
    for (dx, dz, h, color) in [(-0.05, 0.0, 0.2, GRASS), (0.04, 0.03, 0.28, LIME), (0.0, -0.05, 0.17, LIME)] {
        lp.cone(Vec3::new(dx, 0.0, dz), 0.045, h, 3, dx * 9.0, color);
    }
    lp
}

/// A flower: a stem and a little head of petals.
fn flower(petals: [u8; 3]) -> LowPoly {
    let mut lp = LowPoly::default();
    lp.prism(Vec3::ZERO, 0.015, 0.22, 3, 0.0, GRASS);
    lp.ico(Vec3::Y * 0.25, Vec3::new(0.06, 0.04, 0.06), Quat::IDENTITY, petals);
    lp.ico(Vec3::Y * 0.27, Vec3::splat(0.025), Quat::IDENTITY, GOLD);
    lp
}
