#!/usr/bin/env bash
# Quick check of one or more crates: rustfmt, clippy (-D warnings) and tests,
# printing one line per crate when all is well and only what failed otherwise.
#
#   scripts/check.sh domain            # an engine-free crate: seconds
#   scripts/check.sh monsters combat   # gameplay crates, built lean (no system libraries)
#   scripts/check.sh sim               # the app's gameplay lib: scenarios, replays, determinism
#   scripts/check.sh game              # the whole app with presentation (needs the native libs)
#
# Crates: simharness domain pixelart sound stats core world combat monsters ui audio view3d sim game.
# `ui`, `audio`, `view3d` and `game` need pkg-config libasound2-dev libudev-dev
# libwayland-dev libxkbcommon-dev; everything else builds without them.
# `world` checks gameplay only; its drawing (the `view` feature) is checked by `game`.
# CI still runs the full workspace; this is the inner loop.
set -uo pipefail
cd "$(dirname "$0")/.."
[ $# -gt 0 ] || { sed -n '2,14p' "$0"; exit 2; }

log=$(mktemp)
trap 'rm -f "$log"' EXIT
status=0

for crate in "$@"; do
    case "$crate" in
        sim)  pkg=emberbound; flags=(--no-default-features --features unlocked --lib) ;;
        game) pkg=emberbound; flags=(--all-features) ;;
        simharness) pkg=simharness; flags=() ;;
        # Everything open, as CI's --all-features and the game's own builds have it.
        ui)   pkg=emberbound_ui; flags=(--features emberbound_domain/unlocked) ;;
        domain|pixelart|sound|stats|core|world|combat|monsters|audio|view3d)
              pkg="emberbound_$crate"; flags=() ;;
        *) echo "unknown crate: $crate"; status=2; continue ;;
    esac
    step() { # name, command...
        local name=$1; shift
        if ! "$@" >"$log" 2>&1; then
            echo "FAIL $crate $name"
            # The test failures, else compiler errors and warnings, else the tail.
            if grep -q '^failures:' "$log"; then
                sed -n '/^failures:/,$p' "$log" | head -80
            elif grep -qE '^(error|warning)' "$log"; then
                grep -E '^(error|warning)' -A12 "$log" | grep -vE '^warning: .*generated [0-9]+ warning|^error: could not compile' | head -80
            else
                tail -40 "$log"
            fi
            status=1
            return 1
        fi
    }
    step fmt cargo fmt -p "$pkg" --check || continue
    # `${flags[@]+...}`: an empty array under `set -u` on macOS's bash 3.2.
    step clippy cargo clippy -q -p "$pkg" ${flags[@]+"${flags[@]}"} --all-targets -- -D warnings || continue
    step test cargo test -q -p "$pkg" ${flags[@]+"${flags[@]}"} || continue
    passed=$(grep -Eo '[0-9]+ passed' "$log" | awk '{n += $1} END {print n + 0}')
    echo "ok   $crate ($passed tests)"
done
exit $status
