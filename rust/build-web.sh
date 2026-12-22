#!/bin/sh
# Builds the version for web browsers into rust/dist (or the folder given as an argument),
# ready to upload to any static host.
set -eu
target="${1:-dist}"
case "$target" in /*) ;; *) target="$(cd "$(dirname "$0")" && pwd)/$target" ;; esac
cd "$(dirname "$0")"

cargo build --release --target wasm32-unknown-unknown
mkdir -p "$target"
cargo run --quiet --example pack -- --shrink "$target"
cp web/index.html web/mq_js_bundle.js packaging/icon.png "$target/"
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/dino-odyssey.wasm" "$target/"

echo "Done. To try it: python3 -m http.server --directory $target"
