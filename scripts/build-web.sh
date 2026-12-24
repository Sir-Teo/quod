#!/bin/sh
# Build the engine and the notebook for the browser. Needs only cargo and the wasm32 target.
set -eu
cd "$(dirname "$0")/.."
T=target/wasm32-unknown-unknown/web
# scripts/hot.txt has the names of functions in the newer way of writing them
export RUSTFLAGS="-C link-arg=-zstack-size=16777216 -C symbol-mangling-version=v0"
cargo build --profile web --target wasm32-unknown-unknown -p quod-wasm
cargo build --profile web --target wasm32-unknown-unknown -p quod-notebook --lib --features host
RUSTFLAGS= cargo build --release -p quod-split
target/release/quod-split $T/quod_wasm.wasm web/quod.wasm scripts/hot.txt web/core.wasm web/rest.wasm
target/release/quod-split $T/quod_notebook.wasm web/notebook.wasm
