#!/usr/bin/env bash
# The outcomes as they are now, and two scenarios over other seeds.
set -uo pipefail
sim=./target/sim/sim
mkdir -p probe
"$sim" --check --bless --verbose > probe/check.txt 2>&1
cp scenarios/outcomes.txt probe/outcomes.txt
for s in knight:drowned_knight gear:gear_drop_pickup; do
    for seed in 1 2 3 4 5 6 7 8 9 10; do
        sed "0,/seed: [0-9]*/s//seed: $seed/" "scenarios/${s#*:}.ron" > "probe/${s%:*}-$seed.ron"
    done
done
# One at a time, each with its own verdict.
ls probe/*.ron | xargs -P 4 -I{} sh -c "$sim --check {} > {}.txt 2>&1"
for seed in 1 2 3 4 5 6 7 8 9 10; do
    "$sim" probe/gear-$seed.ron --dump every:1 | cut -c1-6000 | gzip > probe/gear-$seed.jsonl.gz
done
"$sim" --replay scenarios/replays/native_run_27s.ron > probe/replay.txt 2>&1
git diff --stat
grep -c . probe/check.txt
for f in probe/*.ron.txt; do echo "== $f"; grep -E "expected|scenario\(s\)" "$f"; done
exit 0
