#!/bin/sh
# Build the engine and the notebook for the browser. Needs only cargo and the wasm32 target.
set -eu
cd "$(dirname "$0")/.."
T=target/wasm32-unknown-unknown/web
export RUSTFLAGS="-C link-arg=-zstack-size=16777216"
cargo build --profile web --target wasm32-unknown-unknown -p quod-wasm
cp $T/quod_wasm.wasm web/quod.wasm
cargo build --profile web --target wasm32-unknown-unknown -p quod-notebook --lib --features host
cp $T/quod_notebook.wasm web/notebook.wasm
ls -lh web/quod.wasm web/notebook.wasm | awk '{print $9, $5}'
