//! # Emberbound 3D view
//!
//! The game drawn in 3D pixel art: every realm, hero, monster, boss and
//! dragon, every frame of their animations. Presentation only: gameplay,
//! collision and the 2D camera are untouched, and a run plays out exactly
//! as it would flat.
//!
//! ## How it lines up with the 2D game
//!
//! A 3D scene is rendered by an angled orthographic camera into a small
//! image, one texel per world unit (one art pixel), and that image is laid
//! in the 2D world under everything else ([`Stage`]). What the 3D view does
//! not draw itself (the interface, damage numbers) stays 2D on top.
//!
//! The 3D camera looks down at [`PITCH`] with no turn, and a point `(x, y)`
//! of the 2D world stands at `(x, h, -y / sin PITCH)` in 3D ([`to_3d`]).
//! Seen through that camera, every point of the ground lands exactly where
//! the 2D camera shows it, and something `h` tall rises `h cos PITCH` up the
//! screen. Models standing up are stretched by `1 / cos PITCH`, so their
//! pixel art shows at exactly its own size, where the flat sprite would be.
//!
//! The camera snaps to whole world units, and so does everything that walks,
//! so the image's texels sit on the same grid as the art's pixels. The image
//! itself is laid where the hero glides over the screen ([`Glide`]).
//!
//! ## The look
//!
//! - [`voxel`]: every sprite frame of the game is puffed into a small voxel
//!   model. The world's own (trees, rocks, effects) lose their dark outline,
//!   so light and shadow shape them; heroes and creatures keep it, so they
//!   read at a glance against the world.
//! - [`twins`]: each world sprite gets a 3D twin that copies its frame,
//!   flip, tint, size, turn and place every frame. The 2D sprite stays,
//!   untouched, and keeps driving the animation; it is only kept out of
//!   the 2D camera's view.
//! - [`terrain`]: the realm's tile art on flat ground, its trees, rocks and
//!   ruins as still voxel models, grass tufts that
//!   bend away from the hero, and water a step below its banks.
//! - [`light`]: one warm sun with soft shadows and a cool sky, per realm.
//! - [`lamps`]: in the dark realms, the hero's lantern and lamps along the
//!   way; in the camp, its fire's light.
//! - [`sky`]: the stars past the camp's cliff.
//! - [`finish`]: a light colour grade and vignette over the image.
//! - [`ambience`]: a few motes of pollen or flakes of snow in the air.
//! - [`steps`]: the puffs the hero's steps kick up.
//! - [`life`]: creatures hop as they walk, lean into it and breathe standing.
//!
//! Everything is cheap on purpose, for phones: one shadow cascade, no
//! anti-aliasing, one full-screen pass at the art's own resolution, models
//! that share meshes and materials (a horde of slimes draws in a few
//! batches), and only the faces the camera or the sun can see.

// Presentation only: its maths never feeds a run, so the platform's float functions are fine here (#410).
#![allow(clippy::disallowed_methods)]

mod ambience;
mod finish;
mod lamps;
mod life;
mod light;
mod sky;
mod steps;
mod storm;
mod terrain;
mod twins;
mod voxel;

use bevy::camera::visibility::VisibilitySystems;
use bevy::camera::{RenderTarget, ScalingMode};
use bevy::image::ImageSampler;
use bevy::light::ShadowFilteringMethod;
use bevy::light::cluster::GlobalClusterSettings;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::{DebandDither, Msaa, Tonemapping};
use bevy::transform::TransformSystems;
use emberbound_core::ground::FALLBACK_HALF_VIEW;
use emberbound_core::{
    GameState, HeroState, MainCamera, Player, RunSetup, View3d, ViewAngle, WORLD_SCREENS, layer, world_shown,
};

/// How steeply the 3D camera looks down: 35 degrees below the horizon, low
/// enough that models show their bodies, high enough to see the field.
pub const PITCH: f32 = 0.610_865_24;
/// `sin PITCH`: how much of a step into the screen shows on it.
pub(crate) const SIN_PITCH: f32 = 0.573_576_4;
/// `cos PITCH`: how much of a height shows on the screen.
const COS_PITCH: f32 = 0.819_152_04;
/// How far back from the ground it looks at the 3D camera stands.
const CAMERA_DISTANCE: f32 = 240.0;
/// The far end of what the 3D camera draws, and of the sun's shadows.
const CAMERA_FAR: f32 = 500.0;
/// Where a hero's feet are, below the middle of their 16 pixel sprite.
const FEET_Y: f32 = -7.0;

/// The 3D view. Add with the presentation plugins.
pub struct View3dPlugin;

impl Plugin for View3dPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<View3d>();
        terrain::register(app);
        twins::register(app);
        app.init_resource::<twins::BodyLight>().init_resource::<sky::Skies>();
        steps::register(app);
        finish::register(app);
        // The world is on screen in a run, in the Hearth camp (#424) and in the undercity.
        for screen in WORLD_SCREENS {
            app.add_systems(OnEnter(screen), decide.after(RunSetup::Reset).before(RunSetup::Spawn))
                .add_systems(
                    OnEnter(screen),
                    (set_up, light::set_up, lamps::set_up, terrain::set_up_water, ambience::set_up)
                        .in_set(RunSetup::Spawn)
                        .run_if(shown),
                );
        }
        app.add_systems(
            OnEnter(GameState::Hearth),
            (lamps::light_fire, sky::set_up).in_set(RunSetup::Spawn).run_if(shown),
        )
        .add_systems(
            PostUpdate,
            (
                (
                    follow_camera,
                    terrain::stream,
                    terrain::water,
                    // Gameplay frozen (a boon pick, a pause) keeps its velocity: no steps then.
                    steps::kick_up.run_if(
                        emberbound_core::fighting
                            .or_else(in_state(GameState::Hearth))
                            .or_else(in_state(GameState::Undercity)),
                    ),
                    steps::drift,
                    terrain::bend_grass,
                    terrain::cut_away,
                    terrain::throw_shadows,
                    storm::blow,
                    ambience::drift,
                    lamps::follow_hero,
                    lamps::place,
                    lamps::flicker,
                    lamps::light_torches,
                    sky::follow,
                )
                    .chain()
                    .before(TransformSystems::Propagate),
                // The twins copy where their sprites ended up, parents
                // and all, and whether they are shown.
                twins::mirror
                    .after(TransformSystems::Propagate)
                    .after(VisibilitySystems::VisibilityPropagate)
                    .before(VisibilitySystems::CheckVisibility),
                twins::hide_twinned.after(VisibilitySystems::CheckVisibility),
                light::follow_quality,
                light::wear_on.run_if(in_state(GameState::InRun)),
            )
                .in_set(View3dSystems)
                .run_if(world_shown)
                .run_if(shown),
        );
    }

    fn finish(&self, app: &mut App) {
        // On an iPad the GPU sorting the lights is one of the two jobs that may have crashed it: the CPU
        // does it, as on Android. Bevy's own plugin, added earlier, has made the setting by now.
        if cfg!(target_os = "ios")
            && let Some(mut clusters) = app.world_mut().get_resource_mut::<GlobalClusterSettings>()
        {
            clusters.gpu_clustering = None;
        }
    }
}

/// Everything the 3D view does each frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct View3dSystems;

/// Whether this run is drawn in 3D.
fn shown(view3d: Res<View3d>) -> bool {
    view3d.0
}

/// Every run is drawn in 3D. Decided before the ground is first drawn, so
/// the flat ground never streams in.
fn decide(mut view3d: ResMut<View3d>) {
    view3d.0 = true;
}

/// Where a point `p` of the 2D world, `height` above the ground, stands in 3D.
///
/// The 2D world shows on the screen turned and squashed by the
/// [`ViewAngle`] (#339); its 3D ground is laid the same way, so that seen
/// through the 3D camera every point of it lands where the 2D camera shows
/// it.
pub(crate) fn to_3d(p: Vec2, height: f32) -> Vec3 {
    on_screen(ViewAngle::get().to_screen(p)) + Vec3::Y * height
}

/// A direction on the 2D ground as a direction on the 3D ground, so that
/// something pointing along it is seen pointing where the 2D camera shows
/// `direction`.
pub(crate) fn ground_direction(direction: Vec2) -> Vec3 {
    on_screen(ViewAngle::get().to_screen(direction))
}

/// A step on the screen (right and up, in world units) as a step across
/// the 3D ground that shows as that step.
pub(crate) fn on_screen(step: Vec2) -> Vec3 {
    Vec3::new(step.x, 0.0, -step.y / SIN_PITCH)
}

/// A step on the screen as the step across the 2D world's ground that
/// shows as it.
pub(crate) fn screen_to_ground(step: Vec2) -> Vec2 {
    ViewAngle::get().to_ground(step)
}

/// The step across the ground that puts what stands at `at` in the 2D world on
/// a whole texel of the picture. Always there, its pixels meet the picture's
/// the same way however far it has walked, and it keeps its shape; and all
/// that stands at the same place takes the same step.
pub(crate) fn onto_grid(at: Vec2) -> Vec3 {
    let shows = ViewAngle::get().to_screen(at);
    on_screen(shows.round() - shows)
}

/// The camera's turn: looking down at [`PITCH`].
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

/// Spawns the 3D camera and the quad that shows its image, graded.
fn set_up(
    mut commands: Commands,
    hero: Res<HeroState>,
    screen: Res<State<GameState>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut finishes: ResMut<Assets<finish::Finish>>,
) {
    let scope = DespawnOnExit(*screen.get());
    // Sized on the first frame, from the 2D camera's view.
    let target = images.add(stage_image(UVec2::splat(2)));
    commands.insert_resource(Stage { target: target.clone(), size: UVec2::splat(2) });
    let mood = light::Mood::on(*screen.get(), hero.realm);

    commands.spawn((
        Camera3d::default(),
        Camera { order: -1, clear_color: ClearColorConfig::Custom(mood.void), ..default() },
        RenderTarget::Image(target.clone().into()),
        Projection::Orthographic(OrthographicProjection {
            near: 0.0,
            far: CAMERA_FAR,
            ..OrthographicProjection::default_3d()
        }),
        // Pixel art wants hard edges and the art's own colours; the finish
        // pass grades them.
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        // Soft enough to hide the shadow map's steps, cheap on phones.
        ShadowFilteringMethod::Hardware2x2,
        Transform::from_rotation(facing_camera()),
        StageCamera,
        scope.clone(),
    ));
    // A `Mesh2d` rather than a `Sprite`, like the flat ground (#47).
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(finishes.add(finish::Finish::new(target, mood))),
        Transform::from_xyz(0.0, 0.0, layer::GROUND),
        StageDisplay,
        scope,
    ));
}

/// An image of `size` texels for the 3D scene to be drawn into.
fn stage_image(size: UVec2) -> Image {
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    image
}

/// The smallest even number of texels that covers `extent` world units
/// with a unit to spare on each side, whatever the rounding of the centre.
fn texels(extent: f32) -> u32 {
    let needed = (extent + 2.0).ceil() as u32;
    needed + needed % 2
}

/// What the 2D camera shows: its centre and the size of its view, in
/// screen units (world units across and up the screen).
pub(crate) fn main_view((transform, projection): (&Transform, &Projection)) -> (Vec2, Vec2) {
    let view = match projection {
        Projection::Orthographic(ortho) if ortho.area.width() > 0.0 => ortho.area.size(),
        _ => FALLBACK_HALF_VIEW * 2.0,
    };
    (transform.translation.truncate(), view)
}

/// What the 2D camera shows of the 2D world's ground: its centre, and the
/// size of the box round it that covers the screen.
pub(crate) fn ground_view(camera: (&Transform, &Projection)) -> (Vec2, Vec2) {
    let area = emberbound_core::ground::view_area(Some(camera), camera.0.translation.truncate());
    (camera.0.translation.truncate(), area.size())
}

/// Keeps the hero gliding over the screen.
///
/// In the image the hero stands on whole texels, while the 2D camera follows
/// where they truly are. Laid by the camera alone, the image would show them
/// jumping back and forth by a whole art pixel, dozens of times a second: on
/// a large, quick screen, a blur (#75). So the image is laid off by as much
/// as the hero was moved to reach a texel, and it is the ground that passes in
/// whole pixels. While the camera stays where it is, the ground has to as
/// well: the step fades with how much of the hero's way the camera goes along.
#[derive(Debug, Default)]
struct Glide {
    /// Where the hero and the camera were last seen, on the screen.
    last: Option<(Vec2, Vec2)>,
    /// How much of the hero's way the camera goes along, 0 to 1, eased.
    along: f32,
}

impl Glide {
    /// How quickly the camera's setting off or stopping is taken up.
    const EASE_PER_SECOND: f32 = 15.0;

    /// How far to lay the image from the texel grid, on the screen, with the
    /// `hero` and the `camera` there now, `dt` seconds after the last time.
    fn step(&mut self, hero: Vec2, camera: Vec2, dt: f32) -> Vec2 {
        if let Some((hero_was, camera_was)) = self.last.replace((hero, camera)) {
            let way = hero - hero_was;
            // Standing still, whatever was kept up holds: nothing jumps.
            if way.length_squared() > 1e-8 {
                let along = ((camera - camera_was).dot(way) / way.length_squared()).clamp(0.0, 1.0);
                self.along += (along - self.along) * (1.0 - (-Self::EASE_PER_SECOND * dt).exp());
            }
        }
        (hero - hero.round()) * self.along
    }
}

/// Points the 3D camera at what the 2D camera shows, snapped to whole world
/// units, sizes its image to the 2D camera's view, and lays the image there
/// ([`Glide`]).
fn follow_camera(
    time: Res<Time>,
    hero: Query<&Transform, (With<Player>, Without<StageCamera>, Without<StageDisplay>)>,
    mut glide: Local<Glide>,
    main: Query<(&Transform, &Projection), (With<MainCamera>, Without<StageCamera>, Without<StageDisplay>)>,
    mut stage: ResMut<Stage>,
    mut images: ResMut<Assets<Image>>,
    mut finishes: ResMut<Assets<finish::Finish>>,
    mut camera: Query<
        (&mut Transform, &mut Projection, &mut RenderTarget),
        (With<StageCamera>, Without<MainCamera>),
    >,
    mut display: Query<
        (&mut Transform, &MeshMaterial2d<finish::Finish>),
        (With<StageDisplay>, Without<MainCamera>, Without<StageCamera>),
    >,
) {
    let Ok(main) = main.single() else { return };
    let (centre, view) = main_view(main);
    let size = UVec2::new(texels(view.x), texels(view.y));
    let (Ok((mut transform, mut projection, mut target)), Ok((mut display, finish))) =
        (camera.single_mut(), display.single_mut())
    else {
        return;
    };
    if size != stage.size {
        // A new image, handed to both the camera that draws it and the finish
        // that shows it. One resized in place stays blank on the screen: the
        // finish goes on showing the texture it was first bound to (#433: a
        // phone turning, or going fullscreen, as the game opens).
        stage.target = images.add(stage_image(size));
        stage.size = size;
        *target = RenderTarget::Image(stage.target.clone().into());
        if let Some(mut finish) = finishes.get_mut(&finish.0) {
            finish.stage = stage.target.clone();
        }
    }
    // Snapped to whole texels on the screen, so the art's pixels sit on the
    // image's grid however the world is turned.
    let angle = ViewAngle::get();
    let camera = angle.to_screen(centre);
    let off = match hero.iter().next() {
        Some(hero) => glide.step(angle.to_screen(hero.translation.truncate()), camera, time.delta_secs()),
        None => Vec2::ZERO,
    };
    let laid = angle.to_ground(camera.round() + off);
    let centre = angle.to_ground(camera.round());
    let rotation = facing_camera();
    transform.rotation = rotation;
    transform.translation = to_3d(centre, 0.0) + rotation * Vec3::Z * CAMERA_DISTANCE;
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        let (w, h) = (stage.size.x as f32, stage.size.y as f32);
        if !matches!(ortho.scaling_mode, ScalingMode::Fixed { width, height } if width == w && height == h) {
            ortho.scaling_mode = ScalingMode::Fixed { width: w, height: h };
        }
    }
    // Turned and squashed as the 2D camera is, so it shows square on
    // the screen.
    let (turn, squash) = angle.camera();
    display.translation = laid.extend(layer::GROUND);
    display.rotation = turn;
    display.scale = stage.size.as_vec2().extend(1.0) * squash;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pitch_constants_agree() {
        assert!((PITCH.sin() - SIN_PITCH).abs() < 1e-6);
        assert!((PITCH.cos() - COS_PITCH).abs() < 1e-6);
        assert!((PITCH.to_degrees() - 35.0).abs() < 1e-4);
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
        let view = ViewAngle::get();
        for p in [Vec2::ZERO, Vec2::new(17.0, 93.0), Vec2::new(-120.0, -64.5)] {
            let seen = on_screen(to_3d(p, 0.0));
            assert!((seen - view.to_screen(p - centre)).length() < 1e-3, "{p} lands at {seen}");
            let raised = on_screen(to_3d(p, 10.0));
            assert!((raised.y - seen.y - 10.0 * COS_PITCH).abs() < 1e-3);
        }
        // A step along a ground direction shows as that direction.
        let step = on_screen(to_3d(Vec2::ZERO, 0.0) + ground_direction(Vec2::new(3.0, 4.0)));
        let origin = on_screen(to_3d(Vec2::ZERO, 0.0));
        assert!((step - origin - view.to_screen(Vec2::new(3.0, 4.0))).length() < 1e-3);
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

    /// A hero walking with the camera behind them glides over the screen; one
    /// walking past a camera that stays leaves the ground where it is.
    #[test]
    fn a_walking_hero_glides_and_a_still_view_stays_still() {
        const DT: f32 = 1.0 / 120.0;
        let pace = Vec2::new(61.0, -43.0) * DT;
        let (mut hero, mut camera, mut glide) = (Vec2::ZERO, Vec2::ZERO, Glide::default());
        let mut shown = Vec::new();
        for _ in 0..360 {
            hero += pace;
            camera = camera.lerp(hero, 1.0 - (-9.0 * DT).exp());
            // Where the image shows the hero, from the middle of the screen.
            shown.push(hero.round() + glide.step(hero, camera, DT) - camera);
        }
        let jump = |at: &[Vec2]| at.windows(2).map(|two| (two[1] - two[0]).length()).fold(0.0, f32::max);
        assert!(jump(&shown[180..]) < 0.05, "{}", jump(&shown[180..]));
        let mut glide = Glide::default();
        for _ in 0..360 {
            hero += pace;
            assert_eq!(glide.step(hero, camera, DT), Vec2::ZERO);
        }
    }

    /// A change of the window's size gives the camera and the finish one and
    /// the same new image (#433).
    #[test]
    fn a_change_of_size_hands_out_one_new_image() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Assets::<Image>::default())
            .insert_resource(Assets::<finish::Finish>::default())
            .add_systems(Update, follow_camera);
        let world = app.world_mut();
        let first = world.resource_mut::<Assets<Image>>().add(stage_image(UVec2::splat(2)));
        let finish = finish::Finish::new(first.clone(), light::Mood::CAMP);
        let finish = world.resource_mut::<Assets<finish::Finish>>().add(finish);
        world.insert_resource(Stage { target: first.clone(), size: UVec2::splat(2) });
        let main = world.spawn((MainCamera, Transform::default(), view_of(300.0, 150.0))).id();
        world.spawn((
            StageCamera,
            Transform::default(),
            Projection::Orthographic(OrthographicProjection::default_3d()),
            RenderTarget::Image(first.clone().into()),
        ));
        world.spawn((StageDisplay, Transform::default(), MeshMaterial2d(finish.clone())));
        let mut seen = first;
        for (width, height) in [(300.0, 150.0), (260.0, 170.0)] {
            *app.world_mut().get_mut::<Projection>(main).unwrap() = view_of(width, height);
            app.update();
            let world = app.world_mut();
            let shown = world.resource::<Assets<finish::Finish>>().get(&finish).unwrap().stage.clone();
            assert_ne!(shown, seen, "a new image");
            let drawn = world.query_filtered::<&RenderTarget, With<StageCamera>>().single(world).unwrap();
            assert!(matches!(drawn, RenderTarget::Image(image) if image.handle == shown), "drawn into");
            let size = world.resource::<Assets<Image>>().get(&shown).unwrap().size();
            assert_eq!(size, UVec2::new(texels(width), texels(height)));
            app.update();
            assert_eq!(app.world().resource::<Stage>().target, shown, "kept while the size is");
            seen = shown;
        }
    }

    /// A 2D camera's view of `width` by `height`.
    fn view_of(width: f32, height: f32) -> Projection {
        let mut ortho = OrthographicProjection::default_2d();
        ortho.area = Rect::from_center_size(Vec2::ZERO, Vec2::new(width, height));
        Projection::Orthographic(ortho)
    }

    /// The ground at the top and bottom of the view, and a tall model at
    /// the bottom, all lie between the camera's near and far ends.
    #[test]
    fn the_camera_sees_the_whole_view() {
        // Depth along the camera's view of ground `dy` up the screen from
        // the middle, and of something `h` high.
        let forward = facing_camera() * Vec3::NEG_Z;
        let depth = |dy: f32, h: f32| CAMERA_DISTANCE + to_3d(Vec2::new(0.0, dy), h).dot(forward);
        let half = FALLBACK_HALF_VIEW.y;
        assert!(depth(half, 0.0) < CAMERA_FAR);
        assert!(depth(-half, 80.0) > 0.0);
    }
}
