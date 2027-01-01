# The game on phones

## The path: native Bevy

Phones get a native build of the game, not the web build in a wrapper (decided in December 2026, #73). The web build
stays for the browser. The full comparison, with sources, is the write-up in #266.

- **Why.** Vulkan, threads and native audio, where a wrapped web build has WebGL2 on one thread. The store features to
  come (purchases, ads, achievements) are Kotlin or Swift work on either path, so a wrapper would save little.
- **The fallback**, should native get stuck: a Capacitor app around the `trunk` build.

Risks to watch:

- **Graphics drivers.** Mali and Adreno drivers are Bevy's known weak spot on Android. Two dependencies are patched for
  them, see [third_party/README.md](../third_party/README.md). A Redmi Note 10S (Mali-G76, Android 11) closed and
  a Galaxy S25 (Adreno 830, Android 17) froze without them; both run the game with them. Frame times are still to be
  measured (#73).
- **Thin tooling.** There is no maintained one-step Rust tool for Android apps, so the Gradle project here is ours to
  keep. Its versions are tied to Bevy's (see the last section).
- **Gaps in winit's Android backend.** It has no name for the Back button (we map it), and does not report the
  safe area: the screen's buttons may sit under a camera hole.
- **Old phones.** The app allows Android 8, which the audio needs. Bevy's docs ask for Android 12 with `GameActivity`;
  Android 13 and 14 have been tried on the emulator, and 11 and 17 on phones.

## Android

`crates/android` is the game as a native library, and `mobile/android` is the small Gradle project that packs it into an
app around `GameActivity`.

It builds two apps, side by side on a phone with saves of their own:

| Edition | App | What it is |
|---|---|---|
| `game` | *Alazar* | The game as players get it: everything is earned |
| `everything` | *Alazar TEST* | Everything owned and open, and a wallet filled again at every start (`Profile::open_everything`) |

Both hold the same library, built without the `unlocked` feature: `MainActivity` tells it which edition it is in.

### A build for every merge

`.github/workflows/android.yml` builds both after every merge to `main` that touches more than docs and scenarios, and
puts `alaz.apk`, `alaz-test.apk` and `alaz-play.aab` (the `game` edition for Google Play, below) on the
[`android-latest` pre-release](https://github.com/Enceladus-py/emberbound/releases/tag/android-latest)
(the link stays the same). The old files stay up until the new ones are there (`scripts/publish-apks.sh`), and a failed
upload is tried again. When merges come faster than builds, only the last is built. They
are signed with the key in the repository secrets `ANDROID_KEYSTORE` (the `.jks` file in base64, its key named `alaz`)
and `ANDROID_KEYSTORE_PASSWORD`. **Keep a copy of that key**: with another one, no phone takes an update, and
uninstalling deletes the save.

**Versions** (#446). `version` in the root `Cargo.toml` is the only place the version is written. A build's number is how
many commits `main` has (`-Pbuild=512`): its `versionName` is `0.9.0-build.512`, which the game's settings show too, and
its `versionCode` 30,000,000 and the number, as the first builds took their date for one. The number is not part
of `GAME_VERSION`: replays are refused when that differs.

**A release**: change `version` in `Cargo.toml` and in `scenarios/replays/*.ron`, run `cargo update --workspace` for the
lock file. Always build with `-Pbuild`: Google Play takes each version code once, and only above the last one.

### Google Play

Uploads are by hand: download `alaz-play.aab` from the pre-release and add it to a track in the Play Console (*Test and
release*). Google Play takes bundles (`.aab`), not APKs, and signs the APKs it makes of them itself.

- **The key** in the repository secrets signs the bundle and becomes the *upload key* with the first upload. If it is
  lost, Google can take a new one; the key players' phones check is Google's (Play App Signing).
- **A phone holds the game from one place.** The APK from the pre-release and the game from Google Play have the same ID
  but, with a key Google made, not the same signature: uninstall the one (its save goes too) before installing the other.
  *Alazar TEST* is another app and can stay.
- **`targetSdk`** must be recent for uploads: 36 (Android 16) since 31 August 2026
  ([the rule](https://support.google.com/googleplay/android-developer/answer/11926878)); it goes up each year.

### What you need

- Rust, with the Android target, and [cargo-ndk](https://github.com/bbqsrc/cargo-ndk):

  ```bash
  rustup target add aarch64-linux-android
  cargo install cargo-ndk --locked
  ```

- The Android SDK with the platform 36, build tools 35 and NDK `28.2.13676358`. In Android Studio they are under
  *SDK Manager* (the NDK is on the *SDK Tools* tab, with *Show Package Details*). With only Google's
  [command-line tools](https://developer.android.com/studio#command-line-tools-only):

  ```bash
  for package in platform-tools platforms/android-36 build-tools/35.0.0 ndk/28.2.13676358; do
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
./gradlew assembleGameDebug    # .\gradlew.bat on Windows
```

Gradle runs `cargo ndk` itself. The APK is `mobile/android/app/build/outputs/apk/game/debug/app-game-debug.apk`
(`assembleEverythingDebug` builds the test edition, `assembleRelease` both as the workflow does). It is a debug APK (signed with this computer's debug key), but the game inside is the optimised release build.

| Option | What it does |
|---|---|
| `-Pabi=x86_64` | Builds for the emulator on a PC (needs `rustup target add x86_64-linux-android`). The default is `arm64-v8a`, for phones |
| `-PcargoProfile=sim` | Builds faster (no link-time optimisation), for a larger APK |
| `-PcargoFeatures=cheats` | Adds the debug keys. Never for players |

### Install

**With a cable.** On the phone, turn on *Developer options → USB debugging*, connect it and allow the computer, then:

```bash
adb install -r mobile/android/app/build/outputs/apk/game/debug/app-game-debug.apk
```

**Without one.** Send the APK to the phone (a drive, a message to yourself), open it there, and let the app you opened
it with install unknown apps when Android asks.

The phone needs Android 8 or newer and a 64-bit ARM processor. An APK built on another computer has another debug key:
uninstall the old one first, which also deletes its saves.

### Look at what it does

```bash
adb logcat -s RustStdoutStderr:* bevy:* AndroidRuntime:* DEBUG:*
adb shell run-as com.kozragames.alazar.debug cat files/emberbound-profile.txt    # the save
```

**Without a cable**, use the screen a debug APK opens on (`TestActivity`, in `app/src/debug`, never in a release
build). *Play* starts the game. After a crash, open the app again: the screen shows how the last starts ended and the
end of their logs, and *Share report* sends that text to an app you choose. Read it before sending.

### How the phone's side works

- **Start**: `MainActivity` loads `libemberbound_android.so`, whose `android_main` calls `emberbound::play()`, as the
  desktop and web program does.
- **Loading**: `LoadingScreen` draws the web page's loading scene over the game until it draws (`src/loading.rs` calls
  `MainActivity.gameReady`). Its sprites and font come out of `index.html`; the scene itself is written in both.
- **Screen**: landscape both ways round, without the system's bars. `configChanges` in the manifest names every change
  Android could restart the activity for, which would end the run.
- **Saves** go to the app's private storage (`src/profile.rs`).
- **Going away** pauses the fight, saves the profile and silences the sounds. Closing the app ends its process: the
  game's event loop can start only once in a process (`MainActivity.onDestroy`).
- **Vibration** goes through `MainActivity.vibrate` (`src/haptics.rs`).
- **Play stats** of players who share them go through `MainActivity.sendStats` (`src/analytics.rs`), when the build has the
  repository's `STATS_URL`. The day's ranking goes through `MainActivity.askRanking` and `rankingAnswer`
  (`src/ranking.rs`) to the same server. These and Google Play Games are all the app's internet permission is for;
  `inspectGameReleaseManifest` (CI) fails if a library brings another permission.
- **Google Play Games**, for players who link the game to it, is `PlayGamesAccount` ([below](#google-play-games-and-game-center)).
- **Sharing** a run's result opens the system's share sheet through `MainActivity.share` (`crates/ui/src/share.rs`).
- **Back** does what Escape does: it pauses a fight and leaves a menu. The manifest turns `enableOnBackInvokedCallback`
  off for it: with a `targetSdk` of 36, Android 16 and later would not send the key.
- **App ID**: `com.kozragames.alazar`, with `.test` for the test edition and `.debug` for debug APKs. It cannot change
  once uploaded to Google Play. The Java package stays `io.github.enceladuspy.alaz`, which nobody sees.
- **`androidx.games:games-activity`** must stay the version the `android-activity` crate in `Cargo.lock` was made for:
  its README names it. Check it when Bevy is updated.

## iOS

An early build, to see that the game runs: the release through TestFlight is #75. There is no Xcode project.
`scripts/ios-app.sh` builds the game's own program (`src/main.rs`) for iOS and puts it in an app folder with
`mobile/ios/Info.plist`; the game needs no other files.

`.github/workflows/ios.yml` runs by hand (*Actions → iOS → Run workflow*), on pull requests that change these files, and
each night if `main` has changed. From `main`, once the app has run in the simulator, it puts `Alaz-unsigned.ipa` on the
[`nightly` pre-release](https://github.com/Enceladus-py/emberbound/releases/tag/nightly) (the link stays the same).
When a run on `main` fails, `ios-retry.yml` runs its failed jobs again after 20 minutes, and once more after another 40:
GitHub sometimes has no Mac free. It needs no Apple account, and keeps for 14 days:

| Artifact | What it is |
|---|---|
| `ios-simulator-run` | Screenshots and logs of a new player's first minutes on an iPad and an iPhone simulator. The job fails if the game stops, not if it looks wrong: look at them |
| `alaz-unsigned-ipa` | The app for a real iPhone, which must be signed before it installs |

**Name and ID**: `Alazar` and `com.kozragames.alazar` (`mobile/ios/Info.plist`), the same as on Android. The ID cannot
change once the app is in App Store Connect. Builds up to 451 had another ID: they stay beside a newer one, with their save.

On a Mac with Xcode 26:

```bash
rustup target add aarch64-apple-ios-sim aarch64-apple-ios
brew install cameroncooke/axe/axe    # taps in the simulator, for the next line
scripts/ios-app.sh simulator && scripts/ios-smoke.sh ios-run iPad
scripts/ios-app.sh device
```

**Not Xcode 27 yet.** Apple wants apps built with it to use UIKit's scene life cycle
([TN3187](https://developer.apple.com/documentation/technotes/tn3187-migrating-to-the-uikit-scene-based-life-cycle)), which
winit 0.30 does not, so they may not start. Check when Bevy is updated; until then the workflow stays on `macos-26`.

**Signing.** An iPhone takes only apps signed with a certificate from Apple; a key of our own, as on Android, does not
do. With a free Apple ID, a tool such as Sideloadly or AltStore signs the `.ipa` for your own phone, for 7 days at a
time. Builds for others (TestFlight, the App Store) need the paid Apple Developer Program.

**Vibration, sharing and web pages** go through `crates/core/src/ios.rs`. iOS has knocks, not lengths: a heavy one for the
fatal hit, a lighter one for the others.

**The silent switch** needs nothing from us: an app that does not say what its sound is for gets iOS's default (`soloAmbient`),
which the switch silences. Still to be heard on a phone.

**What Apple wants declared** is in `mobile/ios/PrivacyInfo.xcprivacy`: the play stats, and the reasons for two of the system
functions it asks about. `scripts/ios-app.sh` fails if the game starts to use another. Keep it in step with
[store/forms.md](store/forms.md).

**The loading screen** is the web page's: `src/loading.rs` hands `index.html` to a web view over the game, which iOS runs in a
process of its own, so it moves while the game starts. A change to the scene there shows here by itself.

**The notch.** iOS tells how far the camera cut-out and the round corners reach in; the HUD and what lies along the left and right
edges of the menus move in by it (`crates/ui/src/notch.rs`). `?notch=62` (`EMBERBOUND_NOTCH=62`) shows it anywhere, as the
Screenshots workflow does for its phone.

**Still missing** (#75): signing with an upload to TestFlight.

## Google Play Games and Game Center

A player can link the game to their account at the phone's game service, and then sees its achievements there (#143).
It is off until they press *Link* in Settings or over the achievements; how it works is in [systems.md](systems.md). Each
store has to know the game and its achievements first, which takes its owner's account. Until then the game does not
speak of it, and nothing else is missing.

Both companies advise signing players in as the game starts. This game asks first, as it does for the play stats.

`scripts/achievements.sh` writes what both stores ask about the achievements, pictures included, into `target/store`.

### Google Play Games

Google's own guide is [Set up Google Play Games Services](https://developer.android.com/games/pgs/console/setup). The
game has to be an app in the Play Console first, as a game, with a bundle uploaded (an internal test will do): only then
does Google show the key it signs with.

1. In the [Play Console](https://play.google.com/console), under *Grow users → Play Games Services → Setup and management
   → Configuration*, say that the game uses no Google APIs yet. It asks for a Google Cloud project, which is made first
   in the [Cloud console](https://console.cloud.google.com/projectcreate) and needs no billing. *Use* accepts Google's
   terms.
2. *Edit properties* there: the name, in **English (United States)** as the default, and **Turkish** under *Manage
   translations → Select languages*. Without it the import refuses the Turkish texts (*Locale not supported*).
3. In *Credentials* there, *Configure* leads to the consent screen in Google Cloud: for everyone (external), with the
   scopes `games` and `games_lite`, and a box that agrees to Google's user data policy. Publish it.
4. *Add credential → Android → Create OAuth client*, for the package `com.kozragames.alazar`, once for each key the game
   may be signed with:
   - Google's own, for the game from Google Play. *Protected with Play → Play Store protection → Manage Play app
     signing* lists them. An app that is *Quantum-ready* there [has three](https://support.google.com/googleplay/android-developer/answer/9842756),
     and the credential's own page shows only one: copy the SHA-1 of all;
   - ours, for the APK from the pre-release:
     `52:6C:8F:3B:4E:DB:40:51:05:21:8A:D9:EB:65:EC:38:D7:06:69:57`
     (`keytool -printcert -jarfile alaz-play.aab` prints it).

   After each, back in the Play Console: *Done*, pick the new client in the list, *Save changes*.

   With any other key, and in the `.debug` app, Google refuses the sign-in.
5. Under *Achievements*, *Import achievements* takes `play-achievements.zip`. If they come without pictures, take
   `play-achievements-2.zip`: two help pages of Google's spell the name of one file differently. An achievement that is
   published can't be deleted, or changed between steps and none, or between hidden and not.
6. Under *Testers*, add who tries it before it is published, yourself too. It can take two hours to count.
7. Take the IDs as Android's XML (*Get resources*, on the achievements page) and save them as
   `mobile/android/games-ids.xml`. They are no secret. A test checks that every achievement has one. From the next
   build on, the game offers the link.
8. When the game goes out, publish the Play Games project (*Publishing*) at least two hours before it. That page lists
   what it still lacks: a description, a category and pictures, as on the store page.

A new achievement needs an entry there and a new `games-ids.xml`; so does a new English name, which Google's file goes by.

### Game Center

Needs the paid Apple Developer Program and a build signed for it (#75), for Apple refuses any other.

1. In App Store Connect, add the app (`com.kozragames.alazar`) and turn Game Center on for it, and for the app ID.
2. Add each achievement from `achievements/game-center/achievements.tsv`. The ID must be the one in the table.
3. Sign the app with `mobile/ios/Alazar.entitlements`.
4. Set the repository variable `GAME_CENTER` to `1`: from the next build on, the game offers the link.

Simulator builds always offer it, so that the code runs somewhere, but nobody can sign in there.
