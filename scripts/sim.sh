#!/usr/bin/env bash
# The headless sim, built lean: gameplay only, with no window, renderer, sound
# or system libraries, in the `sim` profile (fast to build, fast to run).
# The first build takes a few minutes; after a gameplay change, seconds.
#
#   scripts/sim.sh --check                      # every scenario: failures + changed outcomes only
#   scripts/sim.sh --check --data /tmp/data     # same, with edited tuning (no rebuild)
#   scripts/sim.sh --check --bless              # accept new outcomes into scenarios/outcomes.txt
#   scripts/sim.sh scripts/ten_minutes.ron --dump every:600
#   scripts/sim.sh balance --runs 40 --realms all
#
# Set CARGO_TARGET_DIR to share one build cache between helpers.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -q --profile sim -p emberbound --no-default-features --features unlocked --bin sim
exec "${CARGO_TARGET_DIR:-target}/sim/sim" "$@"
