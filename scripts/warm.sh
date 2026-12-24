#!/bin/bash
# Begin in a fresh checkout with what another one has built, in seconds instead of ten minutes:
#     scripts/warm.sh ../quod
# Cargo goes by the times of files. A file that is the same in both gets the time it has there, every other one is new
# now, so whatever differs is built again. Nothing is written to the other checkout; it should not be building meanwhile.
set -eu
from=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
[ "$from" != "$PWD" ] && [ -d "$from/target/debug" ] || { echo "$from has nothing built that could be taken" >&2; exit 1; }
[ ! -e target/debug ] || { echo "There is a target/debug here already" >&2; exit 1; }
mkdir -p target
cp -a "$from/target/debug" target/debug
git ls-files -z --cached --others --exclude-standard | while IFS= read -r -d '' f; do
    if cmp -s "$from/$f" "$f"; then touch -r "$from/$f" "$f"; else touch "$f"; fi
done
