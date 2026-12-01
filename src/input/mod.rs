//! Input adapter: translates keyboard, mouse and touch into the
//! device-independent [`PlayerIntent`] that gameplay reads, and keeps
//! [`emberbound_core::InputMode`] in step with the device the player last used.

mod device;
mod keyboard;
mod mouse;
mod touch;

use bevy::prelude::*;
use emberbound_core::{InputMode, PlayerIntent};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<touch::Fingers>()
            .init_resource::<mouse::MouseActivity>()
            .add_systems(Startup, device::guess_input_mode)
            .add_systems(
                PreUpdate,
                (device::follow_last_device, mouse::track_activity, touch::read_touches, combine)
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
    aim: Option<Vec2>,
}

/// Merges every device into this frame's [`PlayerIntent`].
fn combine(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    fingers: Res<touch::Fingers>,
    time: Res<Time<Real>>,
    activity: Res<mouse::MouseActivity>,
    mode: Res<InputMode>,
    (window, camera, hero): mouse::AimQueries,
    mut intent: ResMut<PlayerIntent>,
) {
    let keyboard = keyboard::read(&keys, &mouse);
    let touch = fingers.intent;
    let mouse_aim =
        mouse::aim(&time, &activity, *mode, window.single().ok(), camera.single().ok(), hero.single().ok());
    let movement = if touch.movement != Vec2::ZERO { touch.movement } else { keyboard.movement };
    *intent = PlayerIntent {
        movement,
        attack: keyboard.attack || touch.attack,
        // Held until a gameplay step has seen it (see `PlayerIntent::dash`).
        dash: keyboard.dash || touch.dash || intent.dash,
        aim: touch.aim.or(mouse_aim),
        // Fingers press menu buttons by tapping them (see `tap`).
        confirm: keyboard.confirm,
        pause: keyboard.pause,
        navigate: keyboard.navigate,
        back: keyboard.back,
        minimap: keyboard.minimap,
        choice: keyboard.choice,
        tap: touch.tap,
    };
}
