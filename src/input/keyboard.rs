//! Keyboard and mouse.

use bevy::input::keyboard::NativeKeyCode;
use bevy::prelude::*;
use emberbound_core::{MenuInput, PlayerIntent};

/// Android's Back button (or gesture), its `KEYCODE_BACK`: winit has no name
/// for it. It does what Escape does.
pub(super) const ANDROID_BACK: KeyCode = KeyCode::Unidentified(NativeKeyCode::Android(4));

/// This frame's gameplay intent and menu presses from the keyboard and
/// mouse buttons alone (the cursor aims elsewhere, see `mouse`).
pub(super) fn read(
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
) -> (PlayerIntent, MenuInput) {
    let axis = |negative: [KeyCode; 2], positive: [KeyCode; 2]| {
        keys.any_pressed(positive) as i8 as f32 - keys.any_pressed(negative) as i8 as f32
    };
    let movement = Vec2::new(
        axis([KeyCode::KeyA, KeyCode::ArrowLeft], [KeyCode::KeyD, KeyCode::ArrowRight]),
        axis([KeyCode::KeyS, KeyCode::ArrowDown], [KeyCode::KeyW, KeyCode::ArrowUp]),
    );

    let intent = PlayerIntent {
        movement: movement.normalize_or_zero(),
        attack: keys.any_pressed([KeyCode::Space, KeyCode::KeyJ]) || mouse.pressed(MouseButton::Left),
        dash: keys.any_just_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::KeyK]),
        aim: None,
    };
    let menu = MenuInput {
        confirm: keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]),
        pause: keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyP, ANDROID_BACK]),
        navigate: IVec2::new(
            keys.any_just_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) as i32
                - keys.any_just_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) as i32,
            keys.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) as i32
                - keys.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) as i32,
        ),
        back: keys.any_just_pressed([KeyCode::Escape, KeyCode::Backspace, ANDROID_BACK]),
        map: keys.just_pressed(KeyCode::KeyM),
        minimap: keys.just_pressed(KeyCode::KeyL),
        choice: [
            [KeyCode::Digit1, KeyCode::Numpad1],
            [KeyCode::Digit2, KeyCode::Numpad2],
            [KeyCode::Digit3, KeyCode::Numpad3],
        ]
        .iter()
        .position(|pair| keys.any_just_pressed(*pair)),
        skip: keys.just_pressed(KeyCode::Tab),
        tap: None,
        swipe: 0,
        unwatched: false,
    };
    (intent, menu)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads the devices with `held` down, `pressed` of them just now.
    fn read_with(held: &[KeyCode], pressed: &[KeyCode]) -> (PlayerIntent, MenuInput) {
        let mut keys = ButtonInput::<KeyCode>::default();
        for key in held {
            keys.press(*key);
        }
        keys.clear();
        for key in pressed {
            keys.press(*key);
        }
        read(&keys, &ButtonInput::default())
    }

    #[test]
    fn androids_back_button_pauses_and_goes_back() {
        let (_, menu) = read_with(&[], &[ANDROID_BACK]);
        assert!(menu.pause && menu.back);
    }

    #[test]
    fn held_keys_walk_and_swing() {
        let (intent, _) = read_with(&[KeyCode::KeyW, KeyCode::KeyD, KeyCode::Space], &[]);
        assert!(
            (intent.movement - Vec2::new(1.0, 1.0).normalize()).length() < 1e-6,
            "diagonals are not faster"
        );
        assert!(intent.attack);
        assert!(!intent.dash, "a held dash key does not dash again");
        let (intent, _) = read_with(&[KeyCode::ArrowLeft, KeyCode::ArrowRight], &[]);
        assert_eq!(intent.movement, Vec2::ZERO, "opposite keys cancel");
    }

    #[test]
    fn presses_dash_pause_and_choose() {
        let (intent, menu) = read_with(&[], &[KeyCode::ShiftLeft, KeyCode::Escape, KeyCode::Digit2]);
        assert!(intent.dash);
        assert!(menu.pause && menu.back);
        assert_eq!(menu.choice, Some(1));
        let (_, menu) = read_with(&[], &[KeyCode::Enter, KeyCode::KeyM, KeyCode::ArrowUp]);
        assert!(menu.confirm && menu.map && !menu.minimap);
        assert!(!menu.skip, "only Tab skips");
        assert_eq!(menu.navigate, IVec2::Y);
        let (_, menu) = read_with(&[], &[KeyCode::Tab]);
        assert!(menu.skip && !menu.back && !menu.pause, "skipping the tutorial neither pauses nor leaves");
    }
}
