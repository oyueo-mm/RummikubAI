#!/bin/sh
# Build the WebAssembly core and pack it with the trained weights into research/rummi-data.js.
set -eu
cd "$(dirname "$0")"
RUSTFLAGS="-C target-feature=+simd128" cargo build --release --lib --target wasm32-unknown-unknown
node ../scripts/pack-core.mjs target/wasm32-unknown-unknown/release/rummi.wasm weights/value.bin
