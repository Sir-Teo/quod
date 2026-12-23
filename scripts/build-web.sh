#!/bin/sh
# Build the engine for the browser. Needs only cargo and the wasm32 target.
set -eu
cd "$(dirname "$0")/.."
RUSTFLAGS="-C link-arg=-zstack-size=16777216" \
  cargo build --profile web --target wasm32-unknown-unknown -p quod-wasm
cp target/wasm32-unknown-unknown/web/quod_wasm.wasm web/quod.wasm
ls -lh web/quod.wasm | awk '{print "web/quod.wasm", $5}'
