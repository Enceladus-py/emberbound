# emberbound_android

The Android app's native library: `android_main` around `emberbound::play` (`src/lib.rs`).
Empty on every other platform. Build steps and how the phone's side works:
[docs/mobile.md](../../docs/mobile.md). The Gradle project is `mobile/android`.

What differs on Android lives where it belongs, not here: the save folder in `src/profile.rs`,
the Back button in `src/input/keyboard.rs`, silence in the background in `crates/audio/src/lib.rs`.
