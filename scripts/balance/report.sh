#!/usr/bin/env bash
# Weapons and the Imp Lord (#709), measured on this branch only.
set -euo pipefail
sim=./target/release/sim
out=$(mktemp -d)
v=scripts/balance/variants
play() { # name, then the arguments
    local name=$1; shift
    "$sim" balance --threads 4 --csv "$out/$name.csv" --journal "$out/$name.journal.csv" "$@" > "$out/$name.md"
}
weapons=(--bots duel,kite --runs 30 --seeds 7000 --realms all --loadouts all --minutes 9)
play w_shipped "${weapons[@]}"
for name in mild strong; do play "w_$name" "${weapons[@]}" --data "$v/$name"; done
kulzar=(--bots duel,kite --runs 12 --seeds 7000 --realms caldera --loadouts all --gear legendary --minutes 15)
play k_shipped "${kulzar[@]}"
for name in imp_mild imp_soft; do play "k_$name" "${kulzar[@]}" --data "$v/$name"; done
python3 scripts/balance/table.py "$out"
