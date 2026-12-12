# Mobile release path: native Bevy or a wrapped web build

Spike for #73. It decides how Alaz reaches Google Play and the App Store, and feeds #74 (Android), #75 (iOS), #76 (purchases and ads), #77 (cloud save) and #143 (achievements). Researched in December 2026 against Bevy 0.20.1 and wgpu 30 (from `Cargo.lock`). Nothing here was built or measured on a phone yet: claims marked *(unverified)* are not checked against a source or the code.

## Recommendation

**Ship natively with Bevy, Android first, and keep the WebAssembly build for the browser only.** Every feature the store versions need (Play Billing, StoreKit 2, AdMob, Play Games Services, Game Center) is a Kotlin or Swift SDK on both paths, so a wrapper saves the build tooling but not the integration work. The native path also brings Vulkan and Metal, worker threads, low-latency audio and no App Store "repackaged website" risk. It costs us a hand-written platform shell (Gradle for Android, an Xcode project from a spec for iOS), since the Rust mobile build tools are deprecated or unmaintained. Before building that shell, measure the stress scenario in mobile Chrome and Safari (`?debug`, then `X` in a `cheats` build). Those browser engines also run the wrapped build, so this gives the wrapped path's number for free. If the native Android prototype hits a blocker we can't fix within its time box, fall back to Capacitor, not to a TWA.

## Comparison

| | Native Bevy (Gradle and Xcode shells) | Capacitor wrapping the wasm build | Trusted Web Activity (Android only) |
|---|---|---|---|
| Effort to a first store build | Medium-high: shells, `cdylib`/`staticlib` targets, a few code fixes | Low: the `dist/` folder from `trunk build` goes in as is | Lowest, Android only |
| Performance | Vulkan/GLES (Android), Metal (iOS); multi-threaded | WebGL2 only (the build enables `webgl2`); single-threaded wasm | Same as Chrome |
| Audio | cpal on AAudio (Android) and CoreAudio (iOS) | Web Audio in a WebView, unlock quirks (already handled in `index.html`) | Same as Chrome |
| Store risk | Low | Moderate on iOS (guideline 4.2) | None on Play; no iOS |
| IAP / rewarded ads | Kotlin/Swift glue over a C ABI into the `Store` port | Plugins (RevenueCat, AdMob plugins) through a JS bridge | Play Billing via the Digital Goods API; **no AdMob** |
| Play Games / Game Center / cloud save | Kotlin/Swift glue | Community plugins *(quality unverified)* | **No PGS** (no web SDK) |
| CI | Ubuntu job (NDK, cargo-ndk, Gradle); macOS job (Xcode) | The same two jobs plus Node and Capacitor | Ubuntu job (Bubblewrap) |
| Main risks | Driver bugs on low-end Mali/Adreno; thin Rust mobile tooling; Bevy bugs on mobile | WebGL-over-Metal slowness on iOS; audio latency; 4.2 rejection | Rules out #143 and ads |

## Native Bevy

**State of the engine.** Bevy 0.20 (released October 2026) builds for Android and iOS, but its release notes say nothing about mobile, and its own mobile example still uses the deprecated `cargo-apk` with NativeActivity. In 0.20, `default_platform` (pulled in by our `2d` and `ui` features) does **not** include `android-game-activity`, so we would enable it ourselves. GameActivity is the better long-term choice: it is based on AppCompat, has IME support and fits the Jetpack SDKs, but it needs a Gradle build (`androidx.games:games-activity`). `cargo-apk` is deprecated in favour of `xbuild`, which is now marked unmaintained. The practical route is **cargo-ndk to build `libemberbound.so`, inside our own Gradle project**. On iOS, the route is a static library inside an Xcode project generated from a spec (XcodeGen or similar), so no hand-edited project files are committed (#75).

**Rendering.** Natively, Bevy asks wgpu for every backend, so Android gets Vulkan with GLES as the fallback and iOS gets Metal. `bevy_render` 0.20 carries workarounds keyed on Adreno model and Mali driver version: low-end drivers are a known problem, not a solved one. `crates/view3d` is built for phones: one shadow cascade, a 1024 shadow map (512 on Low), `Msaa::Off`, no tonemapping, and a one-texel-per-pixel WGSL finish pass. Naga translates it to SPIR-V and MSL as it does to GLSL ES for the web, so we expect no rewrite *(unverified on device)*. Plan for a per-device fallback (force GLES or Low quality) on old Mali/Adreno drivers (#70).

**What breaks or needs work (from the code):**
- *Saves on Android.* `profile.rs` finds its directory from `APPDATA`/`HOME`/`XDG_DATA_HOME`. iOS sets `HOME` to the app sandbox, so `~/Library/Application Support` works. Android apps don't reliably set these *(unverified)*, so `data_dir()` falls back to an empty relative path and every save would only log a warning. Use the activity's internal data path instead.
- *Entry point.* There is no `[lib] crate-type = ["cdylib", "staticlib"]` and no `#[bevy_main]`. The window setup in `main.rs` (canvas, `fit_canvas_to_parent`) is web-only.
- *Orientation and fullscreen* live in `index.html` (rotate notice, `screen.orientation.lock`). Natively they move to `AndroidManifest.xml` (`sensorLandscape`, immersive) and `Info.plist`.
- *Haptics* are a no-op off wasm (`haptics.rs`). They need Vibrator (Android) and UIImpactFeedbackGenerator (iOS) behind the same plugin.
- *Hot reload* (`hot_reload.rs`) is compiled into every non-wasm build. It only turns on if `assets/data/` exists, so it is harmless, but gate it off for `android`/`ios`.
- *Lifecycle* is already handled: the profile saves on `AppLifecycle::WillSuspend`, focus loss and occlusion. Audio pause and resume on suspend still needs a check on device.
- *Touch* (`src/input/touch.rs`) reads Bevy's touches, which winit provides on both platforms. The HUD's fixed 32/16 px padding stands in for safe-area insets; that is fine on Android, but on iOS we should read the real insets *(winit support unverified)*.
- *Audio.* cpal uses AAudio through the NDK on Android and AVFAudio on iOS. Respecting the silent switch for music (#75) means setting the `AVAudioSession` category to ambient, which we would do in Swift if cpal doesn't *(cpal's default unverified)*.

**Store SDKs.** There are no maintained Rust crates for this. The rustunit `bevy_ios_iap` and `bevy_ios_gamecenter` crates last shipped for Bevy 0.15 (2024). The pattern is a small Kotlin/Swift layer per SDK, called from Rust through JNI (Android) and a C ABI (iOS), behind `emberbound_domain::ports::Store` and `Achievements`, with replies coming back as messages. Gameplay crates stay SDK-free, as #76 requires.

## Wrapped web build

**Capacitor** puts the existing `dist/` folder into an Android WebView and an iOS WKWebView (Capacitor 8 needs Android 7 and iOS 15). It reuses the WebGL2 build, the audio unlock in `index.html` and localStorage saves. RevenueCat has a Capacitor SDK over Play Billing and StoreKit. AdMob is available only through plugins: one is labelled experimental and needs a paid plan, and the others are community-maintained. PGS and Game Center would also rely on community plugins.

Costs:
- WebAssembly here runs single-threaded, and the renderer is WebGL2 only.
- WebKit has a long-open bug about game frame rates dropping with WebGL on Metal.
- WebGPU shipped in Safari 26, but whether WKWebView exposes it is *unverified*.
- Web Audio in a WebView adds latency over AAudio *(no reliable numbers found)*.
- On iOS, guideline 4.2 rejects apps that are a "repackaged website". A full game is not that, but the same game is free to play on our website, so a reviewer could see it that way *(risk level unverified)*.

**TWA** wraps Chrome and is the cheapest route onto Play, and Play Billing works there through the Digital Goods API. But it has no AdMob, and PGS has no web SDK (only Java/Kotlin, Unity and C++), so it cannot meet #76 or #143.

## App size and startup

The deployed web build (the `github-pages` CI artifact) is about 10.6 MB compressed, and it has to compile its wasm at every cold start on the phone. A native arm64 `.so` built with `opt-level = "s"`, LTO and strip should land in the same range compressed, with no wasm compile at start *(estimate)*. Both paths compile render pipelines on first use.

## First steps on the native path

**#73 (finish the spike):** measure the stress scenario in mobile Chrome and Safari on two reference phones. Then build a sideloadable Android APK: cargo-ndk plus a minimal Gradle project with GameActivity, the Android save path, manifest orientation. Measure the same scenario natively and add the numbers here. Time-box it; if blocked, switch to Capacitor.

**#74 (Android):**
- `mobile/android/` Gradle project: GameActivity, `targetSdk 36` (required for new apps and updates since 31 August 2026), arm64-v8a, immersive landscape, icon and splash.
- NDK r28 or later, which aligns to 16 KB pages by default (required for updates from 1 February 2027).
- Lifecycle audio check and native haptics.
- A tag-triggered workflow on `ubuntu-latest`: Rust target, NDK, cargo-ndk, `gradle bundleRelease`, signed with a keystore from secrets, `.aab` as an artifact.
- Play internal-track upload with a service-account key, or as a documented manual step.

**#75 (iOS):**
- `mobile/ios/` project spec, a `staticlib` target, Info.plist (landscape only), safe-area insets, audio session category, haptics.
- A tag-triggered `macos-latest` job (standard runners are free on public repositories): `xcodebuild archive` and an export with upload, signed with an App Store Connect API key or certificate and profile from secrets.

Build steps for both go in `docs/mobile.md`, as #74 and #75 ask. Signing secrets only reach tag workflows, never pull requests from forks.

## Questions for the owner

1. Do you have a Google Play developer account and an Apple Developer Program membership? Which should come first: Play alone, or both stores together?
2. What budget is there for paid services (RevenueCat, a Capawesome plan, a backend for cloud save and receipt checks), or should we stay on the platform services (PGS saved games, iCloud)?
3. Which two phones are the reference devices for #70, ideally one low-end Android?
4. Should the free web version stay public once the store versions ship? This affects the iOS 4.2 risk and whether the stores' prices or rewards would differ from the web.
5. What package ID and bundle ID should we use (needed before the first upload; it can't be changed afterwards)?
6. How long is the time box for the native Android prototype before we fall back to Capacitor?

## Sources

- [Bevy 0.20 release notes](https://bevy.org/news/bevy-0-20/)
- [Bevy examples README (mobile)](https://github.com/bevyengine/bevy/blob/main/examples)
- [Bevy android_basic example (mirror)](https://git.adamlamers.com/PublicArchive/bevy/src/branch/main/examples/mobile/android_basic)
- [cargo-apk: deprecated in favour of xbuild](https://docs.rs/crate/cargo-apk/latest)
- [xbuild (unmaintained)](https://github.com/rust-mobile/xbuild)
- [android-activity: GameActivity vs NativeActivity](https://docs.rs/crate/android-activity/0.6.1/source/README.md)
- [Google Play target API level requirements](https://developer.android.com/google/play/requirements/target-sdk)
- [Support 16 KB page sizes](https://developer.android.com/guide/practices/page-sizes?hl=en)
- [Play Games Services platform authentication](https://developer.android.com/games/pgs/platform-authentication)
- [Play Billing in a Trusted Web Activity](https://developer.chrome.com/docs/android/trusted-web-activity/receive-payments-play-billing?hl=en)
- [Capacitor 8 support policy](https://capacitorjs.com/docs/v8/main/reference/support-policy)
- [RevenueCat Capacitor SDK](https://revenuecat.com/docs/getting-started/installation/capacitor)
- [Capawesome AdMob plugin](https://capawesome.io/docs/sdks/capacitor/admob/)
- [Google Ad Placement API (H5 games, browser only)](https://developers.google.com/ad-placement/apis)
- [WebGPU in major browsers](https://web.dev/blog/webgpu-supported-major-browsers)
- [Apple forums: WebGPU in iOS WebView](https://developer.apple.com/forums/thread/781602)
- [WebKit bug 255987: game performance with WebGL via Metal](https://bugs.webkit.org/show_bug.cgi?id=255987)
- [App Store guideline 4.2 and web wrappers (summary)](https://www.mobiloud.com/blog/app-store-review-guidelines-webview-wrapper)
- [bevy_ios_iap](https://lib.rs/crates/bevy_ios_iap), [bevy_ios_gamecenter](https://lib.rs/crates/bevy_ios_gamecenter)
- [GitHub Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions)
- Local: `Cargo.lock`; bevy 0.20.1 `Cargo.toml` features; `bevy_render` 0.20.1 `settings.rs` and `lib.rs`; cpal 0.17.3 `Cargo.toml`.
