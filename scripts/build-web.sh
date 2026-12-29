#!/bin/sh
# Build the engine, the notebook and the documentation for the browser. Needs only cargo and the wasm32 target.
set -eu
cd "$(dirname "$0")/.."
T=target/wasm32-unknown-unknown/web
# The lists of functions have their names in the newer way of writing them
export RUSTFLAGS="-C link-arg=-zstack-size=16777216 -C symbol-mangling-version=v0"
# The notes of the linker tell quod-split which texts and tables belong to which functions
cargo rustc --profile web --target wasm32-unknown-unknown -p quod-wasm --lib -- -C link-arg=--emit-relocs
cargo build --profile web --target wasm32-unknown-unknown -p quod-notebook --lib --features host
RUSTFLAGS= cargo build --release -p quod-split -p quod-data
# The tables that their crates call a pack (crates/quod-area/src/pack.rs) lie beside the engine, one file each
target/release/quod-data packs web/packs areas/* crates/quod-facts crates/quod-prove
# What everyday questions run makes the first half. Node finds it out for this very engine, down to the branches of its
# functions; the list that is kept here names functions only and may be older, which costs time and never an answer
HOT=scripts/hot.txt
SIZES=
if command -v node > /dev/null && node scripts/hot.js target/hot.txt; then HOT=target/hot.txt SIZES=scripts/sizes.tsv; fi
target/release/quod-split $T/quod_wasm.wasm $HOT web/core.wasm web/rest.wasm target/costs.tsv target/heavy.tsv
target/release/quod-split $T/quod_notebook.wasm web/notebook.wasm
# What each area and each crate costs the first half, compressed; the build fails if the whole is above the limit, or if a part
# has grown much since the last join and scripts/sizes.tsv gives no reason. Without Node the halves are others and the parts are
# not compared. A new area should cost a few KB: docs/AREAS.md, "What an area costs". target/heavy.tsv has the single functions
RUSTFLAGS= cargo run --profile quick -p quod-all -- size target/costs.tsv web/core.wasm 3400000 $SIZES
# The documentation: every example is worked out anew. It fails if one of them no longer gives what it did or a link leads nowhere
RUSTFLAGS= cargo run --profile quick -p quod-all -- docs web/docs
