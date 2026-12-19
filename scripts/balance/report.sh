#!/usr/bin/env bash
# The balance report the Balance workflow prints: the shipped tuning, then
# each variant in scripts/balance/variants/<name>/ (only the files it
# changes), on the same seeded runs.
set -euo pipefail
sim=./target/release/sim
args=(balance --bots kite,aggressive --runs 40 --minutes 15 --threads 4)
echo "## shipped"
"$sim" "${args[@]}" --realms "${REALMS:-emberwood}"
for dir in scripts/balance/variants/*/; do
    [ -d "$dir" ] || continue
    echo "## variant $(basename "$dir")"
    "$sim" "${args[@]}" --realms "${REALMS:-emberwood}" --data "$dir"
done
