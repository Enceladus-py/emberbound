#!/usr/bin/env bash
# Plays the first minute of target/ios/simulator/Alaz.app in a simulator as a new player:
# taps through the opening story, walks and talks a little, with a screenshot of each step.
# Fails if the game stops. Pictures and logs go to the folder given.
#
#   scripts/ios-smoke.sh ios-run/ipad iPad    # or iPhone
#
# The taps need AXe (`brew install cameroncooke/axe/axe`).
set -euo pipefail
usage="usage: scripts/ios-smoke.sh OUT_DIR iPhone|iPad"
out="${1:?$usage}"
kind="${2:?$usage}"
app="$(dirname "$0")/../target/ios/simulator/Alaz.app"
id=io.github.enceladuspy.alaz
mkdir -p "$out"
out="$(cd "$out" && pwd)"

# The last one listed: of the newest iOS installed.
listed="$(xcrun simctl list devices available | grep -E "^ +$kind" | tail -1)"
echo "$listed"
device="$(echo "$listed" | grep -oE '[0-9A-F]{8}(-[0-9A-F]{4}){3}-[0-9A-F]{12}')"
xcrun simctl bootstatus "$device" -b
xcrun simctl install "$device" "$app"

launched="$(SIMCTL_CHILD_RUST_BACKTRACE=1 xcrun simctl launch "$device" "$id")"
echo "$launched"
pid="${launched##*: }"

shots=0
# Waits, checks the game still runs, and takes a picture of the step just made.
step() {
    sleep "$2"
    # A simulated app is a process of the Mac's.
    if ! kill -0 "$pid" 2>/dev/null; then
        echo "::error::The game stopped at: $1 ($kind)."
        finish
        exit 1
    fi
    shots=$((shots + 1))
    local picture
    picture="$out/$(printf %02d "$shots")-$1.png"
    xcrun simctl io "$device" screenshot "$picture" 2>/dev/null
    # Taken as the device is held upright: turned to how the game is played.
    sips -r 270 "$picture" > /dev/null
}

finish() {
    xcrun simctl spawn "$device" log show --last 10m --style compact \
        --predicate 'process == "emberbound"' > "$out/log.txt" || true
    cp ~/Library/Logs/DiagnosticReports/emberbound*.ips "$out/" 2>/dev/null || true
    xcrun simctl shutdown "$device" || true
}

# The middle of the screen, which is the same spot however the device is held.
size="$(sips -g pixelWidth -g pixelHeight "$(xcrun simctl io "$device" screenshot "$out/size.png" > /dev/null 2>&1; echo "$out/size.png")")"
rm "$out/size.png"
scale=3
[ "$kind" = iPad ] && scale=2
x=$(($(echo "$size" | awk '/pixelWidth/ {print $2}') / scale / 2))
y=$(($(echo "$size" | awk '/pixelHeight/ {print $2}') / scale / 2))
tap() { axe tap -x "$x" -y "$y" --udid "$device" > /dev/null; }

step opening 20
# Eight lines: a tap finishes each, another goes on.
for line in 1 2 3 4 5 6 7 8; do
    tap
    step "story-$line" 2
    tap
    sleep 2
done
step camp 3
step camp-later 15
# Again from the start, now that the story is told.
xcrun simctl terminate "$device" "$id"
launched="$(xcrun simctl launch "$device" "$id")"
pid="${launched##*: }"
step reopened 20
finish
echo "The game ran through on the $kind."
