//! The hero seen through what covers them: where a horde, a dragon or a wide
//! tree stands between them and the camera, they show through it in their own
//! colours with a golden rim, so the player never loses them in a crowd.
//!
//! It is the hero's twin again, on the same model at the same place, and four
//! more a pixel to each side for the rim. Their pixels are drawn only where
//! something nearer is already there ([`Through`]). The graphics card settles
//! it, pixel by pixel: nothing here looks for what stands in front.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline, MaterialPlugin,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use emberbound_core::{GameState, HeroState, Player, Riding, SpriteLibrary, hero_tumble};

use crate::facing_camera;
use crate::twins::{Twin, Twins};

/// The rim's colour: the gold of the ring under the hero.
const RIM: Color = Color::srgb(1.0, 0.78, 0.32);
/// How much nearer the camera than the hero a thing must be to count as in
/// front, in world units: enough that the steps of their own model do not.
/// The rim, cut out round them, waits for a little more, so it never shows
/// where they don't.
const CLEAR: f32 = 0.5;
const RIM_CLEAR: f32 = 1.5;
/// Where each copy stands from the hero, right and up on the screen and
/// towards the camera: the rim's, then the hero's own.
const COPIES: [Vec3; 5] = [
    Vec3::new(-1.0, 0.0, RIM_CLEAR),
    Vec3::new(1.0, 0.0, RIM_CLEAR),
    Vec3::new(0.0, -1.0, RIM_CLEAR),
    Vec3::new(0.0, 1.0, RIM_CLEAR),
    Vec3::new(0.0, 0.0, CLEAR),
];
/// Puts the hero's own copy after the rim in the order they are drawn, far
/// too little to move it in depth.
const OVER_RIM: f32 = 8.0;
/// Which of them is the hero's own.
const OWN: usize = COPIES.len() - 1;

/// Draws a material only where something nearer has been drawn.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
#[bind_group_data(Plain)]
pub(crate) struct Through {
    plain: bool,
}

/// Whether the model is drawn all in the material's colour, not its own.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Plain(bool);

impl From<&Through> for Plain {
    fn from(through: &Through) -> Self {
        Self(through.plain)
    }
}

impl MaterialExtension for Through {
    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = &mut descriptor.depth_stencil {
            // Depth runs the other way round: the nearer, the greater.
            depth.depth_compare = Some(CompareFunction::Less);
            depth.depth_write_enabled = Some(false);
        }
        if key.bind_group_data.0 {
            // The models carry their colours in their corners.
            let colors = "VERTEX_COLORS".into();
            descriptor.vertex.shader_defs.retain(|def| *def != colors);
            if let Some(fragment) = &mut descriptor.fragment {
                fragment.shader_defs.retain(|def| *def != colors);
            }
        }
        Ok(())
    }
}

type Seen = ExtendedMaterial<StandardMaterial, Through>;

/// One of the [`COPIES`] of the hero, seen through what covers them.
#[derive(Component, Debug)]
pub(crate) struct SeenThrough(usize);

/// Keeps the hero's copies on their twin's model and place. A rider has none:
/// they would show through the dragon under them. Nor has one rolled up in
/// the Volley Roll, too deep a ball not to count as in front of itself.
pub(crate) fn follow(
    twins: Res<Twins>,
    screen: Res<State<GameState>>,
    (state, sprites): (Res<HeroState>, Res<SpriteLibrary>),
    hero: Query<(Entity, &Sprite, Has<Riding>), With<Player>>,
    bodies: Query<(&Mesh3d, &GlobalTransform, &InheritedVisibility), (With<Twin>, Without<SeenThrough>)>,
    mut seen: Query<(&SeenThrough, &mut Mesh3d, &mut GlobalTransform, &mut InheritedVisibility)>,
    mut materials: ResMut<Assets<Seen>>,
    mut commands: Commands,
) {
    let body = hero.single().ok().filter(|(_, sprite, riding)| {
        !riding && hero_tumble(state.weapon).is_none_or(|ball| sprite.image != sprites.image(ball))
    });
    let body = body.and_then(|(hero, ..)| twins.of(hero)).and_then(|twin| bodies.get(twin).ok());
    let shown = body.is_some_and(|(_, _, visible)| visible.get());
    let visibility = if shown { InheritedVisibility::VISIBLE } else { InheritedVisibility::HIDDEN };
    for (copy, mut mesh, mut place, mut shows) in &mut seen {
        shows.set_if_neq(visibility);
        if let Some((model, at, _)) = body {
            mesh.set_if_neq(model.clone());
            let step = facing_camera() * COPIES[copy.0];
            *place = GlobalTransform::from(Transform::from_translation(step)) * *at;
        }
    }
    if !seen.is_empty() {
        return;
    }
    let Some((model, ..)) = body else { return };
    let mut material = |plain, base_color, depth_bias| {
        let base = StandardMaterial {
            base_color,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias,
            ..default()
        };
        MeshMaterial3d(materials.add(Seen { base, extension: Through { plain } }))
    };
    let (rim, own) = (material(true, RIM, 0.0), material(false, Color::WHITE, OVER_RIM));
    for copy in 0..COPIES.len() {
        // Placed and shown from the next frame on, once it exists.
        commands.spawn((
            model.clone(),
            if copy == OWN { own.clone() } else { rim.clone() },
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            SeenThrough(copy),
            DespawnOnExit(*screen.get()),
        ));
    }
}

pub(crate) fn register(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Seen>::default());
}
