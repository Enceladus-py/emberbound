#!/usr/bin/env bash
set -uo pipefail
mkdir -p probe
./target/sim/sim --check --bless > probe/check.txt 2>&1
cp scenarios/outcomes.txt probe/outcomes.txt
./target/sim/sim --replay scenarios/replays/native_run_27s.ron > probe/replay.txt 2>&1
tail -5 probe/check.txt
exit 0
