#!/bin/sh
# Build the engine and the notebook for the browser. Needs only cargo and the wasm32 target.
set -eu
cd "$(dirname "$0")/.."
T=target/wasm32-unknown-unknown/web
# The lists of functions have their names in the newer way of writing them
export RUSTFLAGS="-C link-arg=-zstack-size=16777216 -C symbol-mangling-version=v0"
cargo build --profile web --target wasm32-unknown-unknown -p quod-wasm
cargo build --profile web --target wasm32-unknown-unknown -p quod-notebook --lib --features host
RUSTFLAGS= cargo build --release -p quod-split
# What everyday questions run makes the first half. Node finds it out for this very engine; the list that is kept here
# may be older, which costs time and never an answer. The tables behind the names of the two halves go into the second one
HOT=scripts/hot.txt
if command -v node > /dev/null && node scripts/hot.js target/hot.txt; then HOT=target/hot.txt; fi
target/release/quod-split $T/quod_wasm.wasm $HOT web/core.wasm web/rest.wasm \
  areas/society/src/figures.txt areas/food/src/figures.txt areas/sky/src/series.txt areas/clock/src/zones.txt \
  crates/quod-facts/data/towns.txt
target/release/quod-split $T/quod_notebook.wasm web/notebook.wasm
