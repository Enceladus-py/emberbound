#!/usr/bin/env bash
# The Twin Daggers with their reach kept: damage and width.
set -euo pipefail
mkdir -p probe
for n in shipped d11 d12 d13 d12w; do
    data=()
    [ $n = shipped ] || data=(--data scripts/balance/variants/$n)
    ./target/release/sim balance --threads 4 --seeds 7000 --bots duel,kite --runs 30 --realms all --loadouts duelist:twin_daggers --minutes 9 "${data[@]}" --csv probe/$n.csv > probe/$n.md
done
python3 - <<'PY'
import csv, collections, statistics as st
for n in ("shipped", "d11", "d12", "d13", "d12w"):
    g = collections.defaultdict(list)
    for r in csv.DictReader(open(f"probe/{n}.csv")): g[r["bot"]].append(r)
    for bot, runs in sorted(g.items()):
        b = [int(r["dragons_slain"]) for r in runs]; s = [float(r["seconds"]) for r in runs]
        print("RESULT", n, bot, len(runs), f"{st.fmean(s):.0f} s, {60*sum(int(r['kills']) for r in runs)/sum(s):.0f}, {st.fmean(b):.2f} ({st.stdev(b)/len(b)**.5:.2f})")
PY
