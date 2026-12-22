#!/bin/sh
# Builds the package of the current system, for players: rust/packages/dino-odyssey-SYSTEM.zip
# Usage: package.sh macos | windows | linux
set -eu
cd "$(dirname "$0")/.."
system="$1"
build="${CARGO_TARGET_DIR:-target}"
output="$PWD/packages"
work="$(mktemp -d)"
trap 'rm -r "$work"' EXIT
mkdir -p "$output"

case "$system" in
macos)
  # One program for both kinds of Mac.
  for target in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release --target "$target"
  done
  contents="$work/Dino Odyssey.app/Contents"
  mkdir -p "$contents/MacOS" "$work/icon.iconset"
  lipo -create -output "$contents/MacOS/dino-odyssey" \
    "$build/aarch64-apple-darwin/release/dino-odyssey" "$build/x86_64-apple-darwin/release/dino-odyssey"
  cargo run --quiet --example pack -- "$contents/Resources"
  for size in 16 32 128 256 512; do
    sips -z "$size" "$size" packaging/icon.png --out "$work/icon.iconset/icon_${size}x${size}.png" >/dev/null
  done
  iconutil -c icns "$work/icon.iconset" -o "$contents/Resources/icon.icns"
  version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
  sed "s/VERSION/$version/" packaging/Info.plist > "$contents/Info.plist"
  codesign --force --sign - "$work/Dino Odyssey.app"
  ditto -c -k --keepParent "$work/Dino Odyssey.app" "$output/dino-odyssey-macos.zip"
  ;;
windows)
  cargo build --release
  mkdir -p "$work/Dino Odyssey"
  cp "$build/release/dino-odyssey.exe" "$work/Dino Odyssey/"
  cargo run --quiet --example pack -- "$work/Dino Odyssey"
  (cd "$work" && 7z a -tzip -bso0 package.zip "Dino Odyssey")
  mv "$work/package.zip" "$output/dino-odyssey-windows.zip"
  ;;
linux)
  cargo build --release
  mkdir -p "$work/dino-odyssey"
  cp "$build/release/dino-odyssey" "$work/dino-odyssey/"
  cargo run --quiet --example pack -- "$work/dino-odyssey"
  tar -czf "$output/dino-odyssey-linux.tar.gz" -C "$work" dino-odyssey
  ;;
*)
  echo "unknown system: $system" >&2
  exit 1
  ;;
esac
ls -l "$output"
