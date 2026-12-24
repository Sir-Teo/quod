#!/bin/bash
# The whole test suite, several test programs at a time, the longest first. `cargo test` runs them one after another.
#     scripts/test.sh                  everything
#     scripts/test.sh -p quod-kernel   what cargo's own words choose
# JOBS=n sets how many run at once (default: one less than there are cores). Every program runs, also after a failure.
set -u
cd "$(dirname "$0")/.."
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL-0} CARGO_PROFILE_DEV_DEBUG=${CARGO_PROFILE_DEV_DEBUG-0} CARGO_PROFILE_TEST_DEBUG=${CARGO_PROFILE_TEST_DEBUG-0}
[ $# -gt 0 ] || set -- --workspace
jobs=${JOBS:-$(($(nproc) > 1 ? $(nproc) - 1 : 1))}
out=$PWD/target/test-out; times=$PWD/target/test-times
rm -rf "$out"; mkdir -p "$out"
# Cargo says where each program is and from which folder it has to run: the runner writes that down instead of running it
host=$(rustc -vV | sed -n 's/^host: //p' | tr 'a-z-' 'A-Z_')
printf '#!/bin/bash\nprintf "%%s\\t%%s\\n" "$PWD" "$1" >> "%s/list"\n' "$out" > "$out/note"; chmod +x "$out/note"
env "CARGO_TARGET_${host}_RUNNER=$out/note" cargo test --offline --locked "$@" --lib --bins --tests > "$out/build" 2>&1 || { tail -40 "$out/build"; exit 1; }
one() {
    n=$(basename "$2"); n=${n%-*}__$(basename "$1"); s=$(date +%s%N)
    (cd "$1" && RUST_TEST_THREADS=2 CARGO_MANIFEST_DIR=$1 "$2") > "$OUT/$n.txt" 2>&1; c=$?
    printf '%s\t%s\t%s\n' $((($(date +%s%N) - s) / 1000000)) "$n" $c >> "$OUT/done"
}
export -f one; export OUT=$out
touch "$times"
while IFS=$'\t' read -r dir exe; do
    n=$(basename "$exe"); n=${n%-*}__$(basename "$dir")
    printf '%s\t%s\t%s\n' "$(awk -F'\t' -v n="$n" '$2==n{print $1; exit}' "$times")" "$dir" "$exe"
done < "$out/list" | sort -rn | cut -f2,3 | tr '\t\n' '\0\0' | xargs -0 -n2 -P "$jobs" bash -c 'one "$0" "$1"'
awk -F'\t' '!s[$2]++' "$out/done" "$times" > "$out/t" && cp "$out/t" "$times"
cargo test --offline --locked "$@" --doc > "$out/doc.txt" 2>&1; doc=$?
grep -h '^test .*FAILED$\|panicked at' "$out"/*.txt
grep -h '^test result' "$out"/*.txt | awk -v n="$(wc -l < "$out/list")" -v m="$(wc -l < "$out/done")" '{p+=$4; f+=$6; i+=$8} END {print n " programs, " m " run: " p " passed, " f " failed, " i " ignored"}'
# A program that died without a result counts as well
bad=$(awk -F'\t' '$3 != 0 {print "  " $2 " (" $3 ")"}' "$out/done")
[ -z "$bad" ] && [ $doc -eq 0 ] && [ "$(wc -l < "$out/list")" = "$(wc -l < "$out/done")" ] && exit 0
echo "Not clean:"; echo "$bad"; [ $doc -eq 0 ] || echo "  the examples in the documentation"
echo "Output: target/test-out"; exit 1
