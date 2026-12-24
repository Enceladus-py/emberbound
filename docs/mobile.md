# The game on phones

## The path: native Bevy

Phones get a native build of the game, not the web build in a wrapper (decided in December 2026, #73). The web build
stays for the browser. The full comparison, with sources, is the write-up in #266.

- **Why.** Vulkan, threads and native audio, where a wrapped web build has WebGL2 on one thread. The store features to
  come (purchases, ads, achievements) are Kotlin or Swift work on either path, so a wrapper would save little.
- **The fallback**, should native get stuck: a Capacitor app around the `trunk` build.

Risks to watch:

- **Graphics drivers.** Mali and Adreno drivers are Bevy's known weak spot on Android. Two dependencies are patched for
  them, see [third_party/README.md](../third_party/README.md). A Redmi Note 10S (Mali-G76, Android 11) no longer closes
  with the patches. A Galaxy S25 (Adreno 830) froze before the last of them and is still to be tried with it. Frame
  times are still to be measured (#73).
- **Thin tooling.** There is no maintained one-step Rust tool for Android apps, so the Gradle project here is ours to
  keep. Its versions are tied to Bevy's (see the last section).
- **Gaps in winit's Android backend.** It has no name for the Back button (we map it), and does not report the
  safe area: the screen's buttons may sit under a camera hole.
- **Old phones.** The app allows Android 8, which the audio needs. Bevy's docs ask for Android 12 with `GameActivity`;
  Android 13 and 14 have been tried on the emulator, and 11 on a phone.

## Android

`crates/android` is the game as a native library, and `mobile/android` is the small Gradle project that packs it into an
app around `GameActivity`.

This builds a **debug APK** to install by hand. Signed release builds, CI and Google Play are #74.

### What you need

- Rust, with the Android target, and [cargo-ndk](https://github.com/bbqsrc/cargo-ndk):

  ```bash
  rustup target add aarch64-linux-android
  cargo install cargo-ndk --locked
  ```

- The Android SDK with the platform 35, build tools 35 and NDK `28.2.13676358`. In Android Studio they are under
  *SDK Manager* (the NDK is on the *SDK Tools* tab, with *Show Package Details*). With only Google's
  [command-line tools](https://developer.android.com/studio#command-line-tools-only):

  ```bash
  for package in platform-tools platforms/android-35 build-tools/35.0.0 ndk/28.2.13676358; do
      android sdk install "$package"
  done
  ```

  The SDK has a licence to accept first.
- A JDK, 17 or newer. Android Studio brings one, in its `jbr` folder.

Tell the build where they are:

```bash
export ANDROID_HOME="$HOME/Android/Sdk"          # macOS: ~/Library/Android/sdk
export JAVA_HOME="/path/to/android-studio/jbr"
```

```powershell
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:JAVA_HOME = "C:\Program Files\Android\Android Studio\jbr"
```

### Build

```bash
cd mobile/android
./gradlew assembleDebug        # .\gradlew.bat on Windows
```

Gradle runs `cargo ndk` itself. The APK is `mobile/android/app/build/outputs/apk/debug/app-debug.apk`. It is a debug
APK (signed with this computer's debug key), but the game inside is the optimised release build.

| Option | What it does |
|---|---|
| `-Pabi=x86_64` | Builds for the emulator on a PC (needs `rustup target add x86_64-linux-android`). The default is `arm64-v8a`, for phones |
| `-PcargoProfile=sim` | Builds faster (no link-time optimisation), for a larger APK |
| `-PcargoFeatures=cheats` | Adds the debug keys. Never for players |

### Install

**With a cable.** On the phone, turn on *Developer options → USB debugging*, connect it and allow the computer, then:

```bash
adb install -r mobile/android/app/build/outputs/apk/debug/app-debug.apk
```

**Without one.** Send the APK to the phone (a drive, a message to yourself), open it there, and let the app you opened
it with install unknown apps when Android asks.

The phone needs Android 8 or newer and a 64-bit ARM processor. An APK built on another computer has another debug key:
uninstall the old one first, which also deletes its saves.

### Look at what it does

```bash
adb logcat -s RustStdoutStderr:* bevy:* AndroidRuntime:* DEBUG:*
adb shell run-as io.github.enceladuspy.alaz.debug cat files/emberbound-profile.txt    # the save
```

**Without a cable**, use the screen a debug APK opens on (`TestActivity`, in `app/src/debug`, never in a release
build). *Play* starts the game. After a crash, open the app again: the screen shows how the last starts ended and the
end of their logs, and *Share report* sends that text to an app you choose. Read it before sending.

### How the phone's side works

- **Start**: `MainActivity` loads `libemberbound_android.so`, whose `android_main` calls `emberbound::play()`, as the
  desktop and web program does.
- **Screen**: landscape both ways round, without the system's bars. `configChanges` in the manifest names every change
  Android could restart the activity for, which would end the run.
- **Saves** go to the app's private storage (`src/profile.rs`).
- **Going away** pauses the fight, saves the profile and silences the sounds. Closing the app ends its process: the
  game's event loop can start only once in a process (`MainActivity.onDestroy`).
- **Vibration** goes through `MainActivity.vibrate` (`src/haptics.rs`).
- **Back** does what Escape does: it pauses a fight and leaves a menu.
- **App ID**: `io.github.enceladuspy.alaz.debug`. The ID for the stores is still to be chosen (#74).
- **`androidx.games:games-activity`** must stay the version the `android-activity` crate in `Cargo.lock` was made for:
  its README names it. Check it when Bevy is updated.
