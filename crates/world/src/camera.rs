//! The main camera: follows the hero (inside the map, if it has an edge)
//! and shakes on impact.

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::render::view::{DebandDither, Msaa};
use bevy::window::PrimaryWindow;
use emberbound_core::{
    GameState, MainCamera, Player, PlayerProfile, RunSetup, ScreenShake, Terrain, VIEW_HEIGHT, ViewAngle,
};
use emberbound_domain::math;
use emberbound_domain::world::TileSource;

/// How quickly the camera closes the gap to the hero (1/s); the gap shrinks
/// by `e^(-FOLLOW_RATE * dt)` each frame, whatever the frame rate.
const FOLLOW_RATE: f32 = 9.0;
/// Shake offset in world units at full trauma.
const SHAKE_STRENGTH: f32 = 6.0;
/// Trauma lost per second.
const SHAKE_DECAY: f32 = 1.5;
/// Share of the shake left on Low graphics quality (#70): a slow phone
/// shows each frame for longer, so a big kick reads as a jump.
const LOW_QUALITY_SHAKE: f32 = 0.4;
/// Aspect ratio assumed while the window has no usable size.
const FALLBACK_ASPECT: f32 = 16.0 / 9.0;
/// The least height the view shows, in world units: on a phone held
/// sideways (wider than 16:9) the view comes in to keep a 16:9 screen's
/// width, down to this, so heroes and monsters draw larger where the
/// screen is smallest.
const PHONE_VIEW_HEIGHT: f32 = 180.0;

/// How far across the ground the corners of a turned view may reach, in
/// world units: inside the ring monsters come in on (`director.ron`'s
/// `spawning.ring`, from 235), with room for a creature's size, so none is
/// ever seen appearing.
const TURNED_REACH: f32 = 222.0;
/// The least and most a turned view shows, in world units tall.
const TURNED_VIEW_HEIGHT: (f32, f32) = (140.0, 200.0);

/// How tall a view of `aspect` (width over height) is, in world units.
/// Straight from above: [`VIEW_HEIGHT`] up to 16:9, then as wide as a 16:9
/// view, but at least [`PHONE_VIEW_HEIGHT`] tall. Turned (isometric, #339):
/// as tall as keeps its corners within [`TURNED_REACH`], so a wider screen
/// comes in closer and its heroes and monsters draw larger.
fn view_height(aspect: f32) -> f32 {
    view_height_at(ViewAngle::get(), aspect)
}

/// [`view_height`] at a given angle.
fn view_height_at(angle: ViewAngle, aspect: f32) -> f32 {
    if angle.is_flat() {
        return (VIEW_HEIGHT * FALLBACK_ASPECT / aspect).clamp(PHONE_VIEW_HEIGHT, VIEW_HEIGHT);
    }
    // The corner of a view `h` tall reaches `h / 2` times this.
    let per_height = angle.corner_reach(Vec2::new(aspect, 1.0));
    (2.0 * TURNED_REACH / per_height).clamp(TURNED_VIEW_HEIGHT.0, TURNED_VIEW_HEIGHT.1)
}

/// Where everybody at the Hearth camp stands, with their names, across.
const CAMP_WIDTH: f32 = 296.0;
/// The most the camp's view steps back to show it, in world units tall.
const CAMP_VIEW_HEIGHT: f32 = 240.0;

/// The camp's view: a tablet's (4:3) steps back until the whole camp is in it.
fn camp_view_height(height: f32, aspect: f32) -> f32 {
    height.max((CAMP_WIDTH / aspect).min(CAMP_VIEW_HEIGHT))
}

/// The window's aspect, or the fallback while it has no usable size.
fn aspect_of(window: Option<&Window>) -> f32 {
    window
        .filter(|window| window.width() > 0.0 && window.height() > 0.0)
        .map_or(FALLBACK_ASPECT, |window| window.width() / window.height())
}

/// Fits the view to the window's shape (see [`view_height`]), and to the camp
/// (and the undercity's halls and the ember vale, as wide) while the hero is there.
fn fit_view(
    window: Query<&Window, With<PrimaryWindow>>,
    screen: Res<State<GameState>>,
    mut camera: Single<&mut Projection, With<MainCamera>>,
) {
    let aspect = aspect_of(window.single().ok());
    let run = view_height(aspect);
    let height = if matches!(screen.get(), GameState::Hearth | GameState::Undercity | GameState::EmberVale) {
        camp_view_height(run, aspect)
    } else {
        run
    };
    // The store page's pictures, taken from closer by (temporary branch).
    let height = std::env::var("SHOTS_CLOSE").ok().and_then(|v| v.parse().ok()).unwrap_or(height);
    if let Projection::Orthographic(ortho) = camera.as_mut()
        && !matches!(ortho.scaling_mode, ScalingMode::FixedVertical { viewport_height } if viewport_height == height)
    {
        ortho.scaling_mode = ScalingMode::FixedVertical { viewport_height: height };
    }
}

/// Where the camera rests without shake. Kept apart from the camera's
/// `Transform` so that shake offsets never leak into the follow position.
#[derive(Resource, Debug, Default)]
pub(crate) struct CameraFocus(Vec2);

fn spawn_camera(mut commands: Commands) {
    // Turned and squashed as the world is shown (#339).
    let (rotation, scale) = ViewAngle::get().camera();
    commands.spawn((
        Camera2d,
        MainCamera,
        Transform { rotation, scale, ..default() },
        // Pixel art needs neither anti-aliasing nor dithering, and both add
        // render passes that some mobile WebGL2 drivers get wrong (#47).
        Msaa::Off,
        DebandDither::Disabled,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical { viewport_height: VIEW_HEIGHT },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Half of the world area the camera shows, from the window's aspect ratio.
fn half_view(window: Option<&Window>) -> Vec2 {
    let aspect = aspect_of(window);
    let height = view_height(aspect);
    Vec2::new(height * aspect, height) * 0.5
}

/// Keeps the view inside the map, if it has an edge. On an axis where the
/// map is smaller than the view, the map is centred instead.
fn clamp_to_map(target: Vec2, map: &dyn TileSource, half_view: Vec2) -> Vec2 {
    let Some((width, height)) = map.bounds() else { return target };
    let size = Vec2::new(width, height);
    let clamp_axis = |value: f32, size: f32, half: f32| {
        if size > half * 2.0 { value.clamp(half, size - half) } else { size * 0.5 }
    };
    Vec2::new(clamp_axis(target.x, size.x, half_view.x), clamp_axis(target.y, size.y, half_view.y))
}

/// A new run starts with the camera already on the hero's start position
/// and without leftover shake.
pub(crate) fn snap_to_start(
    terrain: Res<Terrain>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<CameraFocus>,
    mut shake: ResMut<ScreenShake>,
    mut camera: Single<&mut Transform, With<MainCamera>>,
) {
    let (x, y) = terrain.tiles().spawn_point();
    focus.0 = clamp_to_map(Vec2::new(x, y), terrain.tiles(), half_view(window.single().ok()));
    shake.trauma = 0.0;
    camera.translation = focus.0.extend(camera.translation.z);
}

/// Eases the focus towards the hero.
fn follow_hero(
    time: Res<Time>,
    terrain: Res<Terrain>,
    window: Query<&Window, With<PrimaryWindow>>,
    hero: Single<&Transform, With<Player>>,
    mut focus: ResMut<CameraFocus>,
) {
    let target = clamp_to_map(hero.translation.truncate(), terrain.tiles(), half_view(window.single().ok()));
    let blend = 1.0 - math::exp(-FOLLOW_RATE * time.delta_secs());
    focus.0 = focus.0.lerp(target, blend);
}

/// Places the camera at the focus plus this frame's shake, and lets the
/// trauma fade. The offset is trauma squared, so small hits barely register
/// while big ones kick. Players who turned screen shake off get none, and
/// Low graphics quality a gentler one ([`LOW_QUALITY_SHAKE`]).
pub(crate) fn apply_shake(
    time: Res<Time>,
    focus: Res<CameraFocus>,
    profile: Res<PlayerProfile>,
    mut shake: ResMut<ScreenShake>,
    mut camera: Single<&mut Transform, With<MainCamera>>,
) {
    let mut offset = Vec2::ZERO;
    if shake.trauma > 0.0 {
        // Two incommensurate sine pairs: smooth, never repeating visibly.
        let t = time.elapsed_secs();
        let noise = Vec2::new(
            math::sin(t * 47.0) * 0.6 + math::sin(t * 83.0 + 1.7) * 0.4,
            math::sin(t * 59.0 + 4.1) * 0.6 + math::sin(t * 71.0 + 2.3) * 0.4,
        );
        if profile.settings.screen_shake {
            let share = if profile.settings.graphics.is_low() { LOW_QUALITY_SHAKE } else { 1.0 };
            offset = noise * shake.trauma * shake.trauma * SHAKE_STRENGTH * share;
        }
        shake.trauma = (shake.trauma - SHAKE_DECAY * time.delta_secs()).max(0.0);
    }
    let position = (focus.0 + offset).extend(camera.translation.z);
    if camera.translation != position {
        camera.translation = position;
    }
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<CameraFocus>()
        .add_systems(Startup, spawn_camera)
        .add_systems(PreUpdate, fit_view)
        .add_systems(OnEnter(GameState::InRun), snap_to_start.in_set(RunSetup::Spawn))
        .add_systems(Update, (follow_hero, apply_shake).chain().run_if(in_state(GameState::InRun)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A phone held sideways sees as wide a field as a 16:9 screen, with
    /// everything drawn larger; 16:9 and squarer screens see as before.
    #[test]
    fn a_wide_phone_comes_in_to_a_16_9_width() {
        let view_height = |aspect| view_height_at(ViewAngle::FLAT, aspect);
        assert_eq!(view_height(16.0 / 9.0), VIEW_HEIGHT);
        assert_eq!(view_height(4.0 / 3.0), VIEW_HEIGHT);
        let phone = 844.0 / 390.0;
        assert!(view_height(phone) < VIEW_HEIGHT && view_height(phone) >= PHONE_VIEW_HEIGHT);
        assert!(view_height(phone) * phone >= VIEW_HEIGHT * 16.0 / 9.0 - 0.01);
        assert_eq!(view_height(3.0), PHONE_VIEW_HEIGHT, "never closer than the phone's height");
    }

    /// The whole camp fits a tablet's view, and a wider screen sees it as
    /// close as before.
    #[test]
    fn a_tablet_steps_back_to_see_the_whole_camp() {
        let camp = |aspect: f32| {
            let run = view_height_at(ViewAngle::ISOMETRIC, aspect);
            (run, camp_view_height(run, aspect))
        };
        let tablet = 4.0 / 3.0;
        assert!(camp(tablet).1 > camp(tablet).0 && camp(tablet).1 * tablet >= CAMP_WIDTH - 0.01);
        let phone = 844.0 / 390.0;
        assert_eq!(camp(phone).1, camp(phone).0);
        assert_eq!(camp(0.5).1, CAMP_VIEW_HEIGHT, "never a speck, however narrow");
    }

    /// Turned, the view's corners stay inside the ring monsters come in on,
    /// and a phone held sideways comes in closer than a 16:9 screen.
    #[test]
    fn a_turned_view_never_shows_monsters_arriving() {
        let iso = ViewAngle::ISOMETRIC;
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 844.0 / 390.0, 2.4] {
            let height = view_height_at(iso, aspect);
            let reach = iso.corner_reach(Vec2::new(height * aspect, height) * 0.5);
            assert!(reach <= TURNED_REACH + 0.01, "{aspect}: {reach}");
        }
        assert!(view_height_at(iso, 844.0 / 390.0) < view_height_at(iso, 16.0 / 9.0));
    }
}
