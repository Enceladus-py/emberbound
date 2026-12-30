#!/usr/bin/env bash
set -uo pipefail
mkdir -p probe
python3 scripts/balance/probe.py 2>&1 | tee probe/probe.txt
./target/sim/sim --replay scenarios/replays/native_run_27s.ron > probe/replay.txt 2>&1
exit 0
