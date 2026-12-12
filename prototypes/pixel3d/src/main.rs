//! Prototype: Alaz in "3D pixel art".
//!
//! A low-poly 3D clearing of Yarpak Woods is rendered by a fixed, angled
//! orthographic camera into a small image (216 texels on its short side, the
//! game's view height), which is then scaled up with nearest filtering so every
//! texel is a crisp square of screen pixels. Faces are flat-shaded with real sun
//! shadows, and each prop has a one-texel plum outline (an "inverted hull").
//!
//! The camera moves in whole texels and the upscaled image is shifted by the
//! leftover fraction, so the picture slides smoothly instead of shimmering.
//!
//! Run: `cargo run --release -p emberbound_pixel3d`
//! Keys: WASD / arrows walk, Q / E turn the view, [ / ] pixel size,
//! P pixels on/off, O outlines on/off. Mouse or touch: hold to walk that way.

mod hero;
mod lowpoly;
mod scene;

use bevy::camera::{RenderTarget, ScalingMode};
use bevy::image::ImageSampler;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::render::view::{DebandDither, Msaa, Tonemapping};
use bevy::window::{PrimaryWindow, WindowResolution};
use hero::MoveIntent;

/// Texels per world unit: one ground tile is 16 texels across, as in the game.
pub const PIXELS_PER_UNIT: f32 = 16.0;
/// How thick the outline is, in texels.
pub const OUTLINE_TEXELS: f32 = 1.0;
/// The view heights to choose from with [ and ], in texels. 216 matches the game.
const VIEW_HEIGHTS: [f32; 4] = [144.0, 180.0, 216.0, 270.0];
/// How far below the horizon the camera looks.
const PITCH_DEGREES: f32 = 40.0;
/// How quickly the camera catches up with the hero (1/s).
const FOLLOW_RATE: f32 = 6.0;

/// Marks the outline shells, so O can hide them.
#[derive(Component)]
pub struct Outline;

/// The camera that renders the 3D world into the small image.
#[derive(Component)]
struct WorldCamera;

/// The sprite that shows the small image, scaled up, on the window.
#[derive(Component)]
struct Display;

/// The camera that draws the display sprite on the window.
#[derive(Component)]
struct DisplayCamera;

#[derive(Resource)]
struct Pixelation {
    image: Handle<Image>,
    /// Index into [`VIEW_HEIGHTS`].
    view: usize,
    /// Off renders at the window's own resolution, to compare.
    on: bool,
    /// Screen pixels per texel, as last fitted.
    scale: f32,
    /// Texels in the small image, as last fitted.
    size: UVec2,
    /// World units per texel, as last fitted.
    texel: f32,
}

#[derive(Resource)]
struct Rig {
    /// The point the camera looks at (follows the hero).
    focus: Vec3,
    /// The view's turn about the vertical axis: now, and where Q / E sent it.
    yaw: f32,
    yaw_target: f32,
}

/// Settings for an unattended run that saves a screenshot and quits.
#[derive(Resource)]
struct Capture {
    path: String,
    walk: bool,
    frames: u32,
}

fn main() {
    let capture = std::env::var("PIXEL3D_SCREENSHOT").ok().map(|path| Capture {
        path,
        walk: std::env::var("PIXEL3D_WALK").is_ok(),
        frames: 0,
    });
    let yaw =
        std::env::var("PIXEL3D_YAW").ok().and_then(|y| y.parse::<f32>().ok()).unwrap_or(45.0).to_radians();
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()).set(WindowPlugin {
        primary_window: Some(Window {
            title: "Alaz - 3D pixel art prototype".into(),
            resolution: WindowResolution::new(1152, 648),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb_u8(0x1e, 0x54, 0x40)))
    .insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.75, 0.82, 1.0),
        brightness: 450.0,
        ..default()
    })
    .insert_resource(bevy::light::DirectionalLightShadowMap { size: 2048 })
    .insert_resource(Rig { focus: Vec3::ZERO, yaw, yaw_target: yaw })
    .init_resource::<MoveIntent>()
    .add_systems(Startup, (setup_render, scene::spawn_woods, hero::spawn_hero).chain())
    .add_systems(
        Update,
        (
            read_input,
            hero::walk,
            hero::animate,
            scene::flicker,
            fit_render_target,
            follow_and_snap,
            toggle_outlines,
        )
            .chain(),
    );
    if let Some(capture) = capture {
        app.insert_resource(capture).add_systems(Update, capture_and_quit);
    }
    println!(
        "Keys: WASD/arrows walk, Q/E turn the view, [ ] pixel size, P pixels on/off, O outlines on/off. \
         Mouse or touch: hold to walk that way."
    );
    app.run();
}

fn setup_render(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let size = UVec2::new(386, 218);
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    let image = images.add(image);

    commands.spawn((
        Camera3d::default(),
        Camera { order: -1, ..default() },
        RenderTarget::Image(image.clone().into()),
        Projection::Orthographic(OrthographicProjection::default_3d()),
        // Pixel art wants hard edges and exact palette colours.
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        Transform::default(),
        WorldCamera,
    ));
    commands.spawn((
        Camera2d,
        Camera { order: 0, ..default() },
        Msaa::Off,
        Projection::Orthographic(OrthographicProjection::default_2d()),
        DisplayCamera,
    ));
    commands
        .spawn((Sprite { image: image.clone(), custom_size: Some(size.as_vec2()), ..default() }, Display));

    // The sun, from the upper left, with one shadow cascade over the visible area.
    commands.spawn((
        DirectionalLight {
            illuminance: 4_000.0,
            color: Color::srgb(1.0, 0.96, 0.88),
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-5.0, 10.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 0.1,
            maximum_distance: 80.0,
            first_cascade_far_bound: 80.0,
            ..default()
        }
        .build(),
    ));

    // `size` zero forces the first fit.
    commands.insert_resource(Pixelation {
        image,
        view: 2,
        on: true,
        scale: 0.0,
        size: UVec2::ZERO,
        texel: 1.0 / PIXELS_PER_UNIT,
    });
}

/// Keys, mouse and touch become a walking direction on the ground, relative to
/// the view; Q / E, [ / ] and P change the view.
fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Query<&Window, With<PrimaryWindow>>,
    capture: Option<Res<Capture>>,
    time: Res<Time>,
    mut rig: ResMut<Rig>,
    mut pixels: ResMut<Pixelation>,
    mut intent: ResMut<MoveIntent>,
) {
    let mut screen = Vec2::ZERO;
    for (key, dir) in [
        (KeyCode::KeyW, Vec2::Y),
        (KeyCode::ArrowUp, Vec2::Y),
        (KeyCode::KeyS, -Vec2::Y),
        (KeyCode::ArrowDown, -Vec2::Y),
        (KeyCode::KeyA, -Vec2::X),
        (KeyCode::ArrowLeft, -Vec2::X),
        (KeyCode::KeyD, Vec2::X),
        (KeyCode::ArrowRight, Vec2::X),
    ] {
        if keys.pressed(key) {
            screen += dir;
        }
    }
    // Hold the mouse or a finger: walk towards it from the middle of the screen.
    if let Ok(window) = window.single() {
        let middle = Vec2::new(window.width(), window.height()) * 0.5;
        let pointer = touches
            .iter()
            .next()
            .map(|t| t.position())
            .or_else(|| mouse.pressed(MouseButton::Left).then(|| window.cursor_position()).flatten());
        if let Some(p) = pointer {
            let d = p - middle;
            if d.length() > 12.0 {
                screen += Vec2::new(d.x, -d.y).normalize();
            }
        }
    }
    if let Some(capture) = capture
        && capture.walk
    {
        let t = time.elapsed_secs() * 0.8;
        screen = Vec2::new(t.cos(), t.sin());
    }
    let screen = screen.clamp_length_max(1.0);
    // Screen right and screen up, laid on the ground (x, z).
    let (sin, cos) = rig.yaw.sin_cos();
    let right = Vec2::new(cos, -sin);
    let up = Vec2::new(-sin, -cos);
    intent.0 = right * screen.x + up * screen.y;

    if keys.just_pressed(KeyCode::KeyQ) {
        rig.yaw_target += std::f32::consts::FRAC_PI_4;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        rig.yaw_target -= std::f32::consts::FRAC_PI_4;
    }
    if keys.just_pressed(KeyCode::BracketLeft) {
        pixels.view = pixels.view.saturating_sub(1);
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        pixels.view = (pixels.view + 1).min(VIEW_HEIGHTS.len() - 1);
    }
    if keys.just_pressed(KeyCode::KeyP) {
        pixels.on = !pixels.on;
    }
}

/// Sizes the small image to the window: a whole number of screen pixels per
/// texel, and one spare texel on every side for the sub-texel shift.
fn fit_render_target(
    window: Query<&Window, With<PrimaryWindow>>,
    mut pixels: ResMut<Pixelation>,
    mut images: ResMut<Assets<Image>>,
    mut world_camera: Query<&mut Projection, (With<WorldCamera>, Without<DisplayCamera>)>,
    mut display_camera: Query<&mut Projection, (With<DisplayCamera>, Without<WorldCamera>)>,
    mut display: Query<&mut Sprite, With<Display>>,
) {
    let Ok(window) = window.single() else { return };
    let physical = UVec2::new(window.physical_width(), window.physical_height()).max(UVec2::ONE);
    // Whole screen pixels per texel, so the short side shows about the chosen height.
    let pixel_scale = (physical.x.min(physical.y) as f32 / VIEW_HEIGHTS[pixels.view]).round().max(1.0);
    // Smooth mode draws at full resolution over the same world area.
    let (scale, texel) = if pixels.on {
        (pixel_scale, 1.0 / PIXELS_PER_UNIT)
    } else {
        (1.0, 1.0 / (PIXELS_PER_UNIT * pixel_scale))
    };
    let size = (physical.as_vec2() / scale).ceil().as_uvec2() + UVec2::splat(2);
    if let Ok(mut projection) = display_camera.single_mut() {
        *projection = Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed { width: physical.x as f32, height: physical.y as f32 },
            ..OrthographicProjection::default_2d()
        });
    }
    if size == pixels.size && scale == pixels.scale && texel == pixels.texel {
        return;
    }
    pixels.size = size;
    pixels.scale = scale;
    pixels.texel = texel;
    if let Some(mut image) = images.get_mut(&pixels.image) {
        image.resize(Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 });
    }
    if let Ok(mut projection) = world_camera.single_mut() {
        *projection = Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed { width: size.x as f32 * texel, height: size.y as f32 * texel },
            near: 0.1,
            far: 200.0,
            ..OrthographicProjection::default_3d()
        });
    }
    if let Ok(mut sprite) = display.single_mut() {
        sprite.custom_size = Some(size.as_vec2() * scale);
    }
}

/// Follows the hero, moves the camera in whole texels and shifts the upscaled
/// image by what is left over, so the view glides instead of shimmering.
fn follow_and_snap(
    time: Res<Time>,
    mut rig: ResMut<Rig>,
    pixels: Res<Pixelation>,
    window: Query<&Window, With<PrimaryWindow>>,
    hero: Query<&Transform, (With<hero::Hero>, Without<WorldCamera>, Without<Display>)>,
    mut camera: Query<&mut Transform, (With<WorldCamera>, Without<Display>, Without<hero::Hero>)>,
    mut display: Query<&mut Transform, (With<Display>, Without<WorldCamera>, Without<hero::Hero>)>,
) {
    let dt = time.delta_secs();
    if let Ok(hero) = hero.single() {
        let target = hero.translation + Vec3::Y * 0.5;
        let gap = target - rig.focus;
        rig.focus += gap * (1.0 - (-FOLLOW_RATE * dt).exp());
    }
    let yaw_gap = rig.yaw_target - rig.yaw;
    rig.yaw += yaw_gap * (1.0 - (-8.0 * dt).exp());
    if yaw_gap.abs() < 0.001 {
        rig.yaw = rig.yaw_target;
    }

    let rotation = Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(-PITCH_DEGREES.to_radians());
    let right = rotation * Vec3::X;
    let up = rotation * Vec3::Y;
    let back = rotation * Vec3::Z;

    // The focus in the view's own axes, snapped to the texel grid.
    let texel = pixels.texel;
    let (x, y) = (rig.focus.dot(right), rig.focus.dot(up));
    let (sx, sy) = ((x / texel).round() * texel, (y / texel).round() * texel);
    let snapped = rig.focus + right * (sx - x) + up * (sy - y);
    if let Ok(mut camera) = camera.single_mut() {
        *camera = Transform::from_translation(snapped + back * 60.0).with_rotation(rotation);
    }

    // The snap moved the picture by a fraction of a texel; slide the upscaled
    // image back by as many screen pixels. Its corner stays on a whole screen
    // pixel, so texels stay square and sharp.
    let Ok(window) = window.single() else { return };
    let physical = Vec2::new(window.physical_width() as f32, window.physical_height() as f32);
    let shown = pixels.size.as_vec2() * pixels.scale;
    let shift = -Vec2::new(x - sx, y - sy) / texel * pixels.scale;
    let corner = (-shown * 0.5 + shift + physical * 0.5).round() - physical * 0.5;
    if let Ok(mut display) = display.single_mut() {
        display.translation = (corner + shown * 0.5).extend(0.0);
    }
}

fn toggle_outlines(keys: Res<ButtonInput<KeyCode>>, mut outlines: Query<&mut Visibility, With<Outline>>) {
    if keys.just_pressed(KeyCode::KeyO) {
        for mut visibility in &mut outlines {
            *visibility = match *visibility {
                Visibility::Hidden => Visibility::Inherited,
                _ => Visibility::Hidden,
            };
        }
    }
}

/// For an unattended run: wait for the scene to settle, save a screenshot, quit.
fn capture_and_quit(mut commands: Commands, mut capture: ResMut<Capture>, mut exit: MessageWriter<AppExit>) {
    capture.frames += 1;
    if capture.frames == 90 {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(capture.path.clone()));
    }
    if capture.frames == 90 + 30 {
        exit.write(AppExit::Success);
    }
}
