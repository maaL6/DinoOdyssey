#!/bin/sh
# Builds the version for web browsers into rust/dist, ready to upload to any static host.
set -eu
cd "$(dirname "$0")"

cargo build --release --target wasm32-unknown-unknown

mkdir -p dist
cp web/index.html web/mq_js_bundle.js dist/
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/dino-odyssey.wasm" dist/

# Only what the game loads: the folders also hold sources and drafts.
for folder in font sound images/button images/menu images/menu/help images/skin_selector \
              images/elements images/elements/background images/elements/dino_skin images/elements/bullet_skin; do
  mkdir -p "dist/$folder"
  find "../$folder" -maxdepth 1 -type f \
    ! -name 'BUTTONS.png' ! -name 'button layout.png' ! -name 'next.png' \
    ! -name 'labtube[123].png' ! -name 'G*C.png' ! -name 'OK.png' \
    -exec cp {} "dist/$folder/" \;
done

echo "Done. To try it: python3 -m http.server --directory $(pwd)/dist"
