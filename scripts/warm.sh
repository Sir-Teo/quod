#!/bin/bash
# Begin in a fresh checkout with what another one has built, in seconds instead of ten minutes:
#     scripts/warm.sh ../quod
# That is the build for trying things out and the one that scripts/test.sh makes, with the settings used there, and the one of
# --profile quick if there is one. Cargo goes by the times of files. A file that is the same in both gets the time it has
# there, every other one is new now, so whatever differs is built again. Nothing is written to the other checkout; it
# should not be building meanwhile.
set -eu
from=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
[ "$from" != "$PWD" ] && [ -d "$from/target/debug" ] || { echo "$from has nothing built that could be taken" >&2; exit 1; }
[ ! -e target/debug ] && [ ! -e target/quick ] || { echo "There is a build here already" >&2; exit 1; }
mkdir -p target
# test-times: how long each test program took, so that the longest begin first
for d in debug quick test-times; do
    [ -e "$from/target/$d" ] || continue
    # The libraries are most of the size. Cargo and rustc never write into one, they put a new file in its place, so both
    # checkouts can hold the same file. On another disk they are copied
    link=l; probe=$(find "$from/target/$d" -name '*.rlib' -print -quit)
    [ -n "$probe" ] && ln "$probe" target/.probe 2>/dev/null && rm target/.probe || link=
    (cd "$from/target" && find "$d" -path "$d/incremental" -prune -o -type f \( -name '*.rlib' -o -name '*.rmeta' \) -print0 |
        xargs -0r cp -p$link --parents -t "$OLDPWD/target")
    # Not Cargo's incremental state, which nothing here uses, nor the linked test programs, which are linked again in seconds
    (cd "$from/target" && find "$d" -path "$d/incremental" -prune -o -name '*.rlib' -o -name '*.rmeta' -o \
        -type f -path "$d/deps/*" ! -name '*.*' -prune -o -type f -print0 | tar -cf - --null -T -) | tar -C target -xpf -
done
git ls-files -z --cached --others --exclude-standard | while IFS= read -r -d '' f; do
    if cmp -s "$from/$f" "$f"; then touch -r "$from/$f" "$f"; else touch "$f"; fi
done
# A test that finds its files by the folder of its crate has the other checkout's folder in it, and Cargo does not look at
# that: it would test the other files. Such programs are built again.
grep -ls '^# env-dep:CARGO_MANIFEST_DIR=' target/*/deps/*.d target/*/examples/*.d | while IFS= read -r f; do
    n=${f##*-}
    rm -rf "${f%/*/*}"/.fingerprint/*-"${n%.d}"
done
