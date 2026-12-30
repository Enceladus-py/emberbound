#!/usr/bin/env bash
# One part of the measurement: a set of numbers (w_* weapons, k_* Kulzar) from a seed on.
set -euo pipefail
chmod +x target/release/sim
mkdir -p out
set_=$1 seeds=$2
data=()
[ "${set_#*_}" = shipped ] || data=(--data "scripts/balance/variants/${set_#*_}")
if [ "${set_%%_*}" = w ]; then
    what=(--bots duel,kite --runs 10 --realms all --loadouts all --minutes 9)
else
    what=(--bots duel,kite --runs 12 --realms caldera --loadouts all --gear legendary --minutes 15)
fi
time ./target/release/sim balance --threads 4 --seeds "$seeds" "${what[@]}" "${data[@]}" \
    --csv "out/$set_.csv" --journal "out/$set_.journal.csv" > "out/$set_.md"
wc -l out/*
