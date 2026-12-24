//! The Android app's native library. `GameActivity` (see `mobile/android`)
//! loads it and calls `android_main`, which `#[bevy_main]` writes: it keeps
//! the activity's handle for Bevy and starts the game. How to build it is in
//! `docs/mobile.md`.

#![cfg(target_os = "android")]

use bevy::prelude::bevy_main;

#[bevy_main]
fn main() {
    // Set by `MainActivity` in the app's test edition.
    let test = std::env::var_os("ALAZ_TEST_EDITION").is_some();
    emberbound::play_edition(if test { emberbound::Edition::Test } else { emberbound::Edition::Full });
}
