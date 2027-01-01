#!/usr/bin/env bash
# Plays the first minute of target/ios/simulator/Alaz.app in a simulator as a new player:
# starts the first run and taps through its boons, with a screenshot of each step.
# Fails if the game stops, not if a tap does not arrive. Pictures and logs go to the folder given.
#
#   scripts/ios-smoke.sh ios-run/ipad iPad    # or iPhone
#
# The taps need AXe (`brew install cameroncooke/axe/axe`).
set -euo pipefail
usage="usage: scripts/ios-smoke.sh OUT_DIR iPhone|iPad"
out="${1:?$usage}"
kind="${2:?$usage}"
app="$(dirname "$0")/../target/ios/simulator/Alaz.app"
id=com.kozragames.alazar
mkdir -p "$out"
out="$(cd "$out" && pwd)"

# The last one listed: of the newest iOS installed.
listed="$(xcrun simctl list devices available | grep -E "^ +$kind" | tail -1)"
echo "$listed"
device="$(echo "$listed" | grep -oE '[0-9A-F]{8}(-[0-9A-F]{4}){3}-[0-9A-F]{12}')"
xcrun simctl bootstatus "$device" -b
xcrun simctl install "$device" "$app"

# Pictures of the start, one after the other: the loading screen, and the game under it. Named by the
# seconds since the start at which each was asked for and there, as a busy Mac takes long over one.
watch_start() {
    local from=$SECONDS asked picture="$out/start.png"
    while [ $((SECONDS - from)) -lt 30 ]; do
        asked=$((SECONDS - from))
        if xcrun simctl io "$device" screenshot "$picture" > /dev/null 2>&1; then
            sips -r 270 "$picture" > /dev/null
            mv "$picture" "$out/$1-$(printf '%02d-%02d' "$asked" $((SECONDS - from)))s.png"
        fi
        sleep 1
    done
}

# Starts the game; what it prints, a panic's message too, goes to files of that name.
launch() {
    local launched
    watch_start "$1" &
    launched="$(SIMCTL_CHILD_RUST_BACKTRACE=1 xcrun simctl launch \
        --stdout="$out/$1-stdout.txt" --stderr="$out/$1-stderr.txt" "$device" "$id")"
    echo "$launched"
    pid="${launched##*: }"
}

# The middle of the screen, which is the same spot however the device is held, and a little to either
# side of it: one of those is below the middle as the game is played, on the tutorial's first button.
xcrun simctl io "$device" screenshot "$out/size.png" 2> /dev/null
size="$(sips -g pixelWidth -g pixelHeight "$out/size.png")"
rm "$out/size.png"
scale=3
[ "$kind" = iPad ] && scale=2
x=$(($(echo "$size" | awk '/pixelWidth/ {print $2}') / scale / 2))
y=$(($(echo "$size" | awk '/pixelHeight/ {print $2}') / scale / 2))
aside=$((x * 12 / 100))
# AXe counts an iPhone's points as it is held for the game, on its side, but an iPad's upright.
if [ "$kind" = iPhone ]; then
    middle=$x x=$y y=$middle
fi

launch first-start

shots=0
# Waits, checks the game still runs, and takes a picture of the step just made.
step() {
    sleep "$2"
    # A simulated app is a process of the Mac's.
    if ! kill -0 "$pid" 2>/dev/null; then
        echo "::error::The game stopped at: $1 ($kind)."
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
# However this ends: a simulator left running slows the next one.
trap finish EXIT

# On a busy Mac AXe may lose the simulator. That says nothing of the game, which after a few plays on untouched.
taps=3
tap() { # how far aside of the middle
    [ "$taps" -gt 0 ] || return 0
    local at_x=$x at_y=$y
    if [ "$kind" = iPhone ]; then at_y=$((y + $1)); else at_x=$((x + $1)); fi
    if ! perl -e 'alarm 90; exec @ARGV' axe tap -x "$at_x" -y "$at_y" --udid "$device" > /dev/null; then
        taps=$((taps - 1))
        echo "::warning::A tap failed; after $taps more the rest runs without any ($kind)."
    fi
}

wait # for the pictures of the start
step opening 1
# A new player starts in a run. Tapping the middle picks a boon when one is offered.
for part in 1 2 3 4 5 6 7 8 9 10 11 12; do
    case $((part % 3)) in
        1) tap "$aside" ;;
        2) tap "-$aside" ;;
        0) tap 0 ;;
    esac
    step "run-$part" 10
done
# Again from the start, by a player who linked the game to Game Center: this app is not signed for it, so
# nobody gets signed in, and the game must go on all the same.
xcrun simctl terminate "$device" "$id"
save="$(xcrun simctl get_app_container "$device" "$id" data)/Library/Application Support/emberbound/emberbound-profile.txt"
echo "settings.game_account=1" >> "$save"
launch second-start
wait
step reopened 1
echo "The game ran through on the $kind."
