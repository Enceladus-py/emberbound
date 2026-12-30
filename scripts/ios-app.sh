#!/usr/bin/env bash
# Builds the iOS app, on a Mac with Xcode. See docs/mobile.md.
#
#   scripts/ios-app.sh simulator    # target/ios/simulator/Alaz.app, for the simulator
#   scripts/ios-app.sh device       # target/ios/device/Alaz.app and Alaz-unsigned.ipa, to be signed
#
# PROFILE picks the cargo profile (default: release), BUILD the build's number (default: 1).
set -euo pipefail
cd "$(dirname "$0")/.."

case "${1:-}" in
    simulator) target=aarch64-apple-ios-sim platform=iPhoneSimulator ;;
    device) target=aarch64-apple-ios platform=iPhoneOS ;;
    *) echo "usage: scripts/ios-app.sh simulator|device" >&2; exit 2 ;;
esac
profile="${PROFILE:-release}"
# Read by rustc and the C compiler too.
export IPHONEOS_DEPLOYMENT_TARGET=16.0

# Not `unlocked`: on a phone, everything is earned (as in crates/android).
cargo build --locked --target "$target" --profile "$profile" --bin emberbound \
    --no-default-features --features presentation

out="target/ios/$1"
app="$out/Alaz.app"
rm -rf "$out"
mkdir -p "$app"
cp "${CARGO_TARGET_DIR:-target}/$target/$profile/emberbound" "$app/"
cp mobile/ios/Info.plist mobile/ios/PrivacyInfo.xcprivacy "$app/"
# As the web version's are: the repository keeps no image files.
cargo run --locked --quiet -p emberbound_pixelart --example icon -- "$app" ios

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
plutil -insert CFBundleShortVersionString -string "$version" "$app/Info.plist"
plutil -insert CFBundleVersion -string "${BUILD:-1}" "$app/Info.plist"
plutil -insert MinimumOSVersion -string "$IPHONEOS_DEPLOYMENT_TARGET" "$app/Info.plist"
plutil -insert CFBundleSupportedPlatforms -json "[\"$platform\"]" "$app/Info.plist"
plutil -lint "$app/Info.plist" "$app/PrivacyInfo.xcprivacy"

# Apple refuses an app that uses one of these without a reason in PrivacyInfo.xcprivacy.
used="$(nm -u "$app/emberbound")"
while read -r category functions; do
    if grep -qE "^ *_($functions)\$" <<< "$used" && ! grep -q "APICategory$category<" "$app/PrivacyInfo.xcprivacy"; then
        echo "::error::The game uses $category ($functions): give the reason in PrivacyInfo.xcprivacy." >&2
        exit 1
    fi
done <<'END'
FileTimestamp stat|fstat|fstatat|lstat|getattrlist|getattrlistbulk|fgetattrlist|getattrlistat
SystemBootTime mach_absolute_time
DiskSpace statfs|statvfs|fstatfs|fstatvfs
UserDefaults OBJC_CLASS_\$_NSUserDefaults
END

if [ "$1" = simulator ]; then
    # The simulator takes a signature made without a certificate; a phone does not.
    codesign --force --sign - "$app"
else
    mkdir "$out/Payload"
    cp -R "$app" "$out/Payload/"
    (cd "$out" && zip -qr Alaz-unsigned.ipa Payload && rm -r Payload)
fi
echo "Built $app"
