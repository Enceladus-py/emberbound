#!/usr/bin/env bash
# Draws the store page's pictures into target/store (docs/store/README.md):
#
#   scripts/store.sh [WIDTHxHEIGHT]
#
# The screenshots play the real game in a window, so they need a screen (or a
# virtual one, as in .github/workflows/shots.yml) at least that large.
set -euo pipefail
cd "$(dirname "$0")/.."
size="${1:-1920x1080}"
out=target/store
mkdir -p "$out"
cargo run -q -p emberbound_pixelart --example icon -- "$out"
rm -f "$out"/icon-192.png "$out"/apple-touch-icon.png "$out"/favicon.png
cargo run -q -p emberbound_pixelart --example banner -- "$out/banner.png"
cargo run --release --bin shots -- "$out/en" "$size" store
cargo run --release --bin shots -- "$out/tr" "$size" store-tr
