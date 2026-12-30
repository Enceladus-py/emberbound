//! Input adapter: translates keyboard, mouse and touch into the devices'
//! live [`Intent`] on the [`CommandQueue`] (which the command handler turns
//! into each step's `PlayerIntent`) and this frame's [`MenuInput`], and keeps
//! [`emberbound_core::InputMode`] in step with the device the player last used.

mod device;
mod keyboard;
mod mouse;
mod touch;

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowFocused, WindowOccluded};
use emberbound_core::{
    CommandQueue, InputMode, MapButton, MenuInput, ObjectivesButton, PauseButton, RunPhase,
};
use emberbound_domain::command::Intent;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<touch::Fingers>()
            .init_resource::<mouse::MouseActivity>()
            .add_systems(Startup, device::guess_input_mode)
            .add_systems(
                PreUpdate,
                (
                    device::follow_last_device,
                    mouse::track_activity,
                    touch::read_touches,
                    combine,
                    watch_window,
                )
                    .chain()
                    .after(bevy::input::InputSystems),
            );
    }
}

/// What the fingers asked for this frame, before merging with the keyboard.
#[derive(Debug, Clone, Copy, Default)]
struct TouchIntent {
    movement: Vec2,
    attack: bool,
    dash: bool,
    tap: Option<Vec2>,
    swipe: i32,
    aim: Option<Vec2>,
    /// A finger came down on the HUD's pause button.
    pause: bool,
}

/// A vector as a command [`emberbound_domain::command::Point`].
fn point(v: Vec2) -> (f32, f32) {
    (v.x, v.y)
}

/// Merges every device into the live intent and this frame's menu presses.
fn combine(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    fingers: Res<touch::Fingers>,
    time: Res<Time<Real>>,
    activity: Res<mouse::MouseActivity>,
    mode: Res<InputMode>,
    phase: Option<Res<State<RunPhase>>>,
    (window, camera, hero): mouse::AimQueries,
    buttons: (Res<PauseButton>, Res<ObjectivesButton>, Res<MapButton>),
    mut queue: ResMut<CommandQueue>,
    mut menu: ResMut<MenuInput>,
    mut button_press: Local<bool>,
) {
    let (mut keyboard, keyboard_menu) = keyboard::read(&keys, &mouse);
    // A click on the HUD's buttons is no swing, from where it began until it
    // lifts; a held attack aimed across them goes on.
    if mouse.just_pressed(MouseButton::Left) {
        *button_press =
            window.single().ok().and_then(Window::cursor_position).is_some_and(|cursor| {
                buttons.0.hits(cursor) || buttons.1.hits(cursor) || buttons.2.hits(cursor)
            });
    }
    if *button_press {
        keyboard.attack = keyboard::read(&keys, &ButtonInput::default()).0.attack;
    }
    let touch = fingers.intent;
    let mouse_aim =
        mouse::aim(&time, &activity, *mode, window.single().ok(), camera.single().ok(), hero.single().ok());
    let movement = if touch.movement != Vec2::ZERO { touch.movement } else { keyboard.movement };
    // Sticks and keys push across the screen; in a turned view (#339) that
    // is a turned step across the ground. The mouse aims through the camera,
    // which already knows the turn.
    let view = emberbound_core::ViewAngle::get();
    let movement = view.steer(movement);
    let touch_aim = touch.aim.map(|aim| view.steer(aim));
    // A dash pressed on a menu must not fire when the fight resumes.
    let fighting = phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting);
    queue.set_live(Intent {
        movement: point(movement),
        attack: keyboard.attack || touch.attack,
        dash: fighting && (keyboard.dash || touch.dash),
        aim: touch_aim.or(mouse_aim).map(point),
    });
    // Fingers press menu buttons by tapping them (see `tap`).
    // ... and pause a fight on the HUD's pause button.
    *menu = MenuInput {
        tap: touch.tap,
        swipe: touch.swipe,
        pause: keyboard_menu.pause || touch.pause,
        ..keyboard_menu
    };
}

/// Notes when the window loses focus or is hidden, or the page's "turn your
/// device" notice lies over it, so a fight pauses.
fn watch_window(
    mut focus: MessageReader<WindowFocused>,
    mut occlusion: MessageReader<WindowOccluded>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut menu: ResMut<MenuInput>,
) {
    let lost_focus = focus.read().any(|event| !event.focused);
    let hidden = occlusion.read().any(|event| event.occluded);
    let upright = window.single().is_ok_and(|window| upright(window.width(), window.height()));
    menu.unwatched = lost_focus || hidden || upright && device::rotate_notice_shows();
}

/// Whether a window of this size is what a page calls portrait.
fn upright(width: f32, height: f32) -> bool {
    height >= width
}
