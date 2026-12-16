#!/usr/bin/env bash
# Builds the web version into dist/. It needs the Rust target wasm32-unknown-unknown,
# wasm-bindgen in the version Cargo.lock names, wasm-opt from binaryen, and cargo-about.
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
# With the version in their names, a browser never mixes the files of two releases.
# wasm-bindgen would take what follows a dot for an extension.
name="eternal-sleep-${version//./-}"

cargo build --release --locked --lib --bin eternal-sleep --target wasm32-unknown-unknown
rm -rf dist
mkdir dist
wasm-bindgen --target web --no-typescript --out-dir dist --out-name "$name" \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/eternal-sleep.wasm"
wasm-opt -Os --strip-debug --strip-producers --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
  --enable-mutable-globals --enable-reference-types --enable-multivalue \
  "dist/${name}_bg.wasm" -o "dist/${name}_bg.wasm"
size=$(wc -c < "dist/${name}_bg.wasm" | tr -d ' ')
sed -e "s/{{NAME}}/$name/" -e "s/{{SIZE}}/$size/" web/index.html > dist/index.html
sed "s/{{NAME}}/$name/" web/worker.js > dist/worker.js
cp web/manifest.webmanifest web/*.png assets/icon.ico LICENSE assets/fonts/OFL.txt dist
cargo about generate --locked --fail about.hbs -o dist/THIRD-PARTY.html
echo "dist: $size bytes of program, $(gzip -c "dist/${name}_bg.wasm" | wc -c | tr -d ' ') compressed"
