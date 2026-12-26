#!/usr/bin/env bash
# Starts target/ios/simulator/Alaz.app in an iPhone simulator, takes screenshots while it
# runs, and fails if the game stops. Pictures and logs go to the folder given.
#
#   scripts/ios-smoke.sh ios-run
set -euo pipefail
out="${1:?usage: scripts/ios-smoke.sh OUT_DIR}"
app="$(dirname "$0")/../target/ios/simulator/Alaz.app"
id=io.github.enceladuspy.alaz
mkdir -p "$out"
out="$(cd "$out" && pwd)"

# The last iPhone listed: of the newest iOS installed.
device="$(xcrun simctl list devices available | grep -E '^ +iPhone' | tail -1 | grep -oE '[0-9A-F]{8}(-[0-9A-F]{4}){3}-[0-9A-F]{12}')"
xcrun simctl list devices available | grep "$device"
xcrun simctl bootstatus "$device" -b
xcrun simctl install "$device" "$app"

launched="$(SIMCTL_CHILD_RUST_BACKTRACE=1 xcrun simctl launch \
    --stdout="$out/stdout.txt" --stderr="$out/stderr.txt" "$device" "$id")"
echo "$launched"
pid="${launched##*: }"

alive=yes
for seconds in 10 20 40 60; do
    sleep $((seconds - ${before:-0}))
    before=$seconds
    # A simulated app is a process of the Mac's.
    if ! kill -0 "$pid" 2>/dev/null; then
        alive=no
        break
    fi
    xcrun simctl io "$device" screenshot "$out/after-${seconds}s.png"
    # Taken as the phone is held upright: turned to how the game is played.
    sips -r 270 "$out/after-${seconds}s.png" > /dev/null
done

xcrun simctl spawn "$device" log show --last 5m --style compact \
    --predicate 'process == "emberbound"' > "$out/log.txt" || true
cp ~/Library/Logs/DiagnosticReports/emberbound*.ips "$out/" 2>/dev/null || true
if [ "$alive" = no ]; then
    echo "::error::The game stopped within $seconds seconds."
    tail -50 "$out/stdout.txt" "$out/stderr.txt" "$out/log.txt" || true
    exit 1
fi
xcrun simctl terminate "$device" "$id"
echo "The game ran for $seconds seconds."
