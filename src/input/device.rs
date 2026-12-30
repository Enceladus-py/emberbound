//! Which device the player is using, so the UI can speak their language.

use bevy::prelude::*;
use emberbound_core::InputMode;

use super::keyboard::ANDROID_BACK;

/// Starts in touch mode on phones and tablets, before the first tap, so
/// the first screen already speaks to fingers.
pub(super) fn guess_input_mode(mut mode: ResMut<InputMode>) {
    if primary_pointer_is_coarse() {
        *mode = InputMode::Touch;
    }
}

/// Switches mode whenever the other kind of device is used. A phone's Back
/// button is no keyboard.
pub(super) fn follow_last_device(
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    mut mode: ResMut<InputMode>,
) {
    let next = if touches.any_just_pressed() {
        InputMode::Touch
    } else if keys.get_just_pressed().any(|key| *key != ANDROID_BACK) {
        InputMode::Keyboard
    } else {
        return;
    };
    mode.set_if_neq(next);
}

#[cfg(target_arch = "wasm32")]
fn primary_pointer_is_coarse() -> bool {
    web_sys::window()
        .and_then(|window| window.match_media("(pointer: coarse)").ok().flatten())
        .is_some_and(|query| query.matches())
}

/// Whether the page's "turn your device" notice covers the game: the same
/// question `index.html` asks for its `#rotate`.
#[cfg(target_arch = "wasm32")]
pub(super) fn rotate_notice_shows() -> bool {
    web_sys::window()
        .and_then(|window| window.match_media("(orientation: portrait) and (pointer: coarse)").ok().flatten())
        .is_some_and(|query| query.matches())
}

/// The apps are held in landscape and have no such notice.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn rotate_notice_shows() -> bool {
    false
}

/// Natively, only the phone builds are held in the hands.
#[cfg(not(target_arch = "wasm32"))]
fn primary_pointer_is_coarse() -> bool {
    cfg!(any(target_os = "android", target_os = "ios"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mode after `key` is pressed by a player who was using touch.
    fn after(key: KeyCode) -> InputMode {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(key);
        let mut app = App::new();
        app.insert_resource(keys)
            .init_resource::<Touches>()
            .insert_resource(InputMode::Touch)
            .add_systems(Update, follow_last_device);
        app.update();
        *app.world().resource::<InputMode>()
    }

    #[test]
    fn a_key_switches_to_the_keyboard_but_a_phones_back_button_does_not() {
        assert_eq!(after(KeyCode::KeyW), InputMode::Keyboard);
        assert_eq!(after(ANDROID_BACK), InputMode::Touch);
    }
}
