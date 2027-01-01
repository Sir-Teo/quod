#!/bin/bash
# How long about sixty heavy but ordinary calculations take, each at three sizes, against the times in tests/speed/tasks.tsv.
# It fails if one has become three times slower. The list takes about half a minute, the optimised build before it some minutes.
#     scripts/speed.sh                    everything
#     scripts/speed.sh factor large       tasks with this in their name, or of this size
#     scripts/speed.sh --write            the times of today into the list: after a change that is meant
#     scripts/speed.sh --show product     whole answers
# The build lies in a folder of its own, 2 GB large: target/speed. Delete it when you are done.
set -eu
cd "$(dirname "$0")/.."
export CARGO_INCREMENTAL=0
cargo build --offline --locked --profile quick --target-dir target/speed -p quod-bridge --example speed
exec target/speed/quick/examples/speed "$@"
