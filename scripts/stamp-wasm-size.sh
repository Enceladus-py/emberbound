#!/bin/sh
# Writes the built game's size into the page, for its loading bar (#438): the
# server sends it compressed, so the browser is never told how much is coming.
# Trunk runs it after a build, with the page and the game in $TRUNK_STAGING_DIR.
set -eu
dir="${1:-$TRUNK_STAGING_DIR}"
bytes=0
for wasm in "$dir"/*.wasm; do
    bytes=$(wc -c < "$wasm" | tr -d ' ')
done
sed "s/data-wasm-bytes=\"[0-9]*\"/data-wasm-bytes=\"$bytes\"/" "$dir/index.html" > "$dir/index.html.new"
mv "$dir/index.html.new" "$dir/index.html"
echo "stamped the page: $bytes bytes of game"
