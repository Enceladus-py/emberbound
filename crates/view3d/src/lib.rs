//! # Emberbound 3D view
//!
//! Yarpak Woods drawn in 3D pixel art, behind a setting ("3D Yarpak Woods",
//! off by default). Presentation only: gameplay, collision and the 2D
//! camera are untouched, and the run plays out exactly as it would flat.
//!
//! ## How it lines up with the 2D game
//!
//! A low-poly 3D scene is rendered by an angled orthographic camera into a
//! small image, one texel per world unit (one art pixel), and that image is
//! laid in the 2D world as the ground ([`Stage`]). The 2D camera keeps
//! drawing everything else on top of it: projectiles, effects, pickups,
//! dragons, the companion and the HUD.
//!
//! The 3D camera looks down at [`PITCH`] with no turn, and a point `(x, y)`
//! of the 2D world stands at `(x, h, -y / sin PITCH)` in 3D ([`to_3d`]).
//! Seen through that camera, every point of the ground lands exactly where
//! the 2D camera shows it, and something `h` tall rises `h cos PITCH` up the
//! screen. So the 3D hero stands where the 2D hero is, and a 3D tree on a
//! tree tile blocks where the tile blocks.
//!
//! The camera snaps to whole world units and its image is laid in whole
//! units too, so its texels sit on the same grid as the sprites' pixels.
//!
//! ## What is 3D
//!
//! - [`terrain`]: the realm's own tile art on flat ground, trees, rocks and
//!   ruins as low-poly models with outlines, tufts of grass and flowers
//!   that bend away from the hero.
//! - [`hero`]: the hero as a blocky low-poly figure that walks and swings.
//! - [`monsters`]: every monster as its own animated sprite, stood upright
//!   in the scene so trees hide it and the sun casts its shadow.
//! - [`steps`]: the puffs the hero's steps kick up.
//!
//! The 2D hero and monsters stay, hidden, and keep driving the animation.

mod hero;
mod lowpoly;
mod monsters;
mod props;
mod steps;
mod terrain;

use bevy::camera::{RenderTarget, ScalingMode};
use bevy::image::ImageSampler;
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};
use bevy::render::view::{DebandDither, Msaa, Tonemapping};
use bevy::transform::TransformSystems;
use emberbound_core::ground::{FALLBACK_HALF_VIEW, GroundLook};
use emberbound_core::{GameState, HeroState, MainCamera, PlayerProfile, RunSetup, View3d, layer};

/// How steeply the 3D camera looks down: 40 degrees below the horizon.
pub const PITCH: f32 = 0.698_131_7;
/// `sin PITCH`: how much of a step into the screen shows on it.
const SIN_PITCH: f32 = 0.642_787_6;
/// `cos PITCH`: how much of a height shows on the screen (the tests check the
/// view against it).
#[cfg(test)]
const COS_PITCH: f32 = 0.766_044_4;
/// How far back from the ground it looks at the 3D camera stands.
const CAMERA_DISTANCE: f32 = 220.0;
/// The far end of what the 3D camera draws, and of the sun's shadows.
const CAMERA_FAR: f32 = 460.0;
/// Ground the loaded terrain has not reached yet (the forest's dark green).
const FALLBACK_GROUND: Color = Color::srgb(0.118, 0.329, 0.251);

/// Sunlight, in lux. With the camera's default exposure, sunlit ground
/// facing up comes out about as bright as its tile art (`AMBIENT` gives
/// about three fifths of it, the sun the rest), and ground in shade at
/// about three fifths.
const SUN: f32 = 1_650.0;
const AMBIENT: f32 = 1_370.0;
/// Where the sunlight goes: from the upper left and a little in front, so
/// trees cast their shadows right and a little back.
const SUN_TRAVEL: Vec3 = Vec3::new(0.6, -1.0, -0.45);
/// Shadow map size: small enough for phones, sharp enough at a texel per
/// world unit.
const SHADOW_MAP: usize = 1024;

/// The 3D view of the woods. Add with the presentation plugins.
pub struct View3dPlugin;

impl Plugin for View3dPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<View3d>();
        terrain::register(app);
        hero::register(app);
        monsters::register(app);
        steps::register(app);
        app.add_systems(OnEnter(GameState::InRun), decide.after(RunSetup::Reset).before(RunSetup::Spawn))
            .add_systems(OnEnter(GameState::InRun), set_up.in_set(RunSetup::Spawn).run_if(shown))
            .add_systems(
                PostUpdate,
                (
                    follow_camera,
                    terrain::stream,
                    hero::follow,
                    hero::animate,
                    monsters::stand_up,
                    // Gameplay frozen (a boon pick, a pause) keeps its velocity: no steps then.
                    steps::kick_up.run_if(emberbound_core::fighting),
                    steps::drift,
                    terrain::bend_grass,
                )
                    .chain()
                    .in_set(View3dSystems)
                    .before(TransformSystems::Propagate)
                    .run_if(in_state(GameState::InRun))
                    .run_if(shown),
            );
    }
}

/// Everything the 3D view does each frame, after the camera and every actor
/// have moved for the frame and before transforms are propagated.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct View3dSystems;

/// Whether this run is drawn in 3D.
fn shown(view3d: Res<View3d>) -> bool {
    view3d.0
}

/// A run is drawn in 3D when the player turned it on and the realm is drawn
/// like the woods. Decided once the run's realm is known, before the
/// ground is first drawn.
fn decide(profile: Res<PlayerProfile>, hero: Res<HeroState>, mut view3d: ResMut<View3d>) {
    view3d.0 = profile.settings.view_3d && GroundLook::of(hero.realm) == GroundLook::WOODS;
}

/// Where a point `p` of the 2D world, `height` above the ground, stands in 3D.
pub(crate) fn to_3d(p: Vec2, height: f32) -> Vec3 {
    Vec3::new(p.x, height, -p.y / SIN_PITCH)
}

/// A direction on the 2D screen as a direction on the 3D ground, so that
/// something pointing along it is seen pointing along `direction`.
pub(crate) fn ground_direction(direction: Vec2) -> Vec3 {
    Vec3::new(direction.x, 0.0, -direction.y / SIN_PITCH)
}

/// Turned to face the 3D camera, so that an upright quad shows at its own
/// size, pixel for pixel.
pub(crate) fn facing_camera() -> Quat {
    Quat::from_rotation_x(-PITCH)
}

/// The image the 3D scene is drawn into, and its size in texels.
#[derive(Resource, Debug)]
struct Stage {
    target: Handle<Image>,
    size: UVec2,
}

/// The camera that draws the 3D scene into the [`Stage`].
#[derive(Component, Debug)]
struct StageCamera;

/// The quad that shows the [`Stage`] in the 2D world.
#[derive(Component, Debug)]
struct StageDisplay;

/// Spawns the 3D camera, the quad that shows its image, and the sun.
fn set_up(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let scope = DespawnOnExit(GameState::InRun);
    // Sized on the first frame, from the 2D camera's view.
    let mut image = Image::new_target_texture(2, 2, TextureFormat::Rgba8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    let target = images.add(image);
    commands.insert_resource(Stage { target: target.clone(), size: UVec2::splat(2) });

    commands.spawn((
        Camera3d::default(),
        Camera { order: -1, clear_color: ClearColorConfig::Custom(FALLBACK_GROUND), ..default() },
        RenderTarget::Image(target.clone().into()),
        Projection::Orthographic(OrthographicProjection {
            near: 0.0,
            far: CAMERA_FAR,
            ..OrthographicProjection::default_3d()
        }),
        // Pixel art wants hard edges and the palette's own colours.
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        Transform::from_rotation(facing_camera()),
        StageCamera,
        scope.clone(),
    ));
    // A `Mesh2d` rather than a `Sprite`, like the flat ground (#47).
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(materials.add(ColorMaterial { texture: Some(target), ..default() })),
        Transform::from_xyz(0.0, 0.0, layer::GROUND),
        StageDisplay,
        scope.clone(),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: SUN,
            color: Color::srgb(1.0, 0.97, 0.9),
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::default().looking_to(SUN_TRAVEL, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 1.0,
            maximum_distance: CAMERA_FAR,
            first_cascade_far_bound: CAMERA_FAR,
            ..default()
        }
        .build(),
        scope,
    ));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.85, 0.9, 1.0),
        brightness: AMBIENT,
        ..default()
    });
    commands.insert_resource(DirectionalLightShadowMap { size: SHADOW_MAP });
}

/// The smallest even number of texels that covers `extent` world units
/// with a unit to spare on each side, whatever the rounding of the centre.
fn texels(extent: f32) -> u32 {
    let needed = (extent + 2.0).ceil() as u32;
    needed + needed % 2
}

/// Points the 3D camera at what the 2D camera shows, snapped to whole world
/// units, sizes its image to the 2D camera's view, and lays the image there.
fn follow_camera(
    main: Query<(&Transform, &Projection), (With<MainCamera>, Without<StageCamera>, Without<StageDisplay>)>,
    mut stage: ResMut<Stage>,
    mut images: ResMut<Assets<Image>>,
    mut camera: Query<(&mut Transform, &mut Projection), (With<StageCamera>, Without<MainCamera>)>,
    mut display: Query<&mut Transform, (With<StageDisplay>, Without<MainCamera>, Without<StageCamera>)>,
) {
    let Ok((main, projection)) = main.single() else { return };
    let view = match projection {
        Projection::Orthographic(ortho) if ortho.area.width() > 0.0 => ortho.area.size(),
        _ => FALLBACK_HALF_VIEW * 2.0,
    };
    let size = UVec2::new(texels(view.x), texels(view.y));
    if size != stage.size
        && let Some(mut image) = images.get_mut(&stage.target)
    {
        image.resize(Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 });
        stage.size = size;
    }
    let centre = main.translation.truncate().round();
    let Ok((mut transform, mut projection)) = camera.single_mut() else { return };
    let rotation = facing_camera();
    transform.rotation = rotation;
    transform.translation = to_3d(centre, 0.0) + rotation * Vec3::Z * CAMERA_DISTANCE;
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        let (w, h) = (stage.size.x as f32, stage.size.y as f32);
        if !matches!(ortho.scaling_mode, ScalingMode::Fixed { width, height } if width == w && height == h) {
            ortho.scaling_mode = ScalingMode::Fixed { width: w, height: h };
        }
    }
    if let Ok(mut display) = display.single_mut() {
        display.translation = centre.extend(layer::GROUND);
        display.scale = stage.size.as_vec2().extend(1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pitch_constants_agree() {
        assert!((PITCH.sin() - SIN_PITCH).abs() < 1e-6);
        assert!((PITCH.cos() - COS_PITCH).abs() < 1e-6);
        assert!((PITCH.to_degrees() - 40.0).abs() < 1e-4);
    }

    /// Seen through the 3D camera, a point of the ground lands where the 2D
    /// camera shows it, and a height rises `cos PITCH` of itself.
    #[test]
    fn the_ground_lines_up_with_the_flat_world() {
        let rotation = facing_camera();
        let (right, up) = (rotation * Vec3::X, rotation * Vec3::Y);
        let centre = Vec2::new(40.0, -25.0);
        let eye = to_3d(centre, 0.0) + rotation * Vec3::Z * CAMERA_DISTANCE;
        let on_screen = |p: Vec3| Vec2::new((p - eye).dot(right), (p - eye).dot(up));
        for p in [Vec2::ZERO, Vec2::new(17.0, 93.0), Vec2::new(-120.0, -64.5)] {
            let seen = on_screen(to_3d(p, 0.0));
            assert!((seen - (p - centre)).length() < 1e-3, "{p} lands at {seen}");
            let raised = on_screen(to_3d(p, 10.0));
            assert!((raised.y - seen.y - 10.0 * COS_PITCH).abs() < 1e-3);
        }
        // A step along a ground direction shows as that direction.
        let step = on_screen(to_3d(Vec2::ZERO, 0.0) + ground_direction(Vec2::new(3.0, 4.0)));
        let origin = on_screen(to_3d(Vec2::ZERO, 0.0));
        assert!((step - origin - Vec2::new(3.0, 4.0)).length() < 1e-3);
    }

    #[test]
    fn the_stage_is_even_and_covers_the_view() {
        assert_eq!(texels(216.0), 218);
        assert_eq!(texels(384.0), 386);
        assert_eq!(texels(383.4), 386);
        for extent in [100.0, 216.0, 517.3] {
            let size = texels(extent);
            assert_eq!(size % 2, 0);
            assert!(size as f32 >= extent + 2.0);
        }
    }

    #[test]
    fn a_quad_facing_the_camera_shows_at_its_own_size() {
        let rotation = facing_camera();
        let up = rotation * Vec3::Y;
        let forward = rotation * -Vec3::Z;
        // The quad's own up is the screen's up, and its face looks back at
        // the camera.
        assert!((up - Vec3::new(0.0, COS_PITCH, -SIN_PITCH)).length() < 1e-5);
        assert!((rotation * Vec3::Z).dot(forward) < -0.999);
    }
}
