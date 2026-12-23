#!/bin/sh
# Build the notebook for the browser: the document core and, if it is missing, the engine.
# Needs only cargo and the wasm32 target.
set -eu
cd "$(dirname "$0")/../.."
export RUSTFLAGS="-C link-arg=-zstack-size=16777216"
T=target/wasm32-unknown-unknown/release
cargo build --release --target wasm32-unknown-unknown -p quod-notebook --lib --features host
cp $T/quod_notebook.wasm web/notebook.wasm
if [ ! -f web/quod.wasm ] || [ "${1:-}" = all ]; then
  cargo build --release --target wasm32-unknown-unknown -p quod-wasm
  cp $T/quod_wasm.wasm web/quod.wasm
fi
ls -lh web/notebook.wasm web/quod.wasm | awk '{print $9, $5}'
