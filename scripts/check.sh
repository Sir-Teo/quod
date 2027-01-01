#!/bin/bash
# Everything that has to hold before a version is published. It runs on the own machine; GitHub only builds and publishes the pages.
#     scripts/check.sh                   all parts
#     scripts/check.sh sources proofs    only these: sources suite proofs web halves browser sympy judges
# What cannot disturb each other runs side by side. PYTHON names a Python that has SymPy, for the part sympy.
# The part judges asks other free programs (Octave, R, PARI, Maxima, GAP, SciPy) the same questions. It is for the own machine only, and
# says that it was skipped where they are missing: tests/judges/README.md
set -u
cd "$(dirname "$0")/.."
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL-0} CARGO_PROFILE_DEV_DEBUG=${CARGO_PROFILE_DEV_DEBUG-0} CARGO_PROFILE_TEST_DEBUG=${CARGO_PROFILE_TEST_DEBUG-0}
out=$PWD/target/check; mkdir -p "$out"; rm -f "$out"/*.txt "$out/failed"
want=" ${*:-sources suite proofs web halves browser sympy judges} "
for p in $want; do case " sources suite proofs web halves browser sympy judges " in *" $p "*) ;; *) echo "There is no part $p"; exit 2 ;; esac; done
part() { # name, command
    [[ $want == *" $1 "* ]] || return 0
    local s=$SECONDS
    if bash -c "$2" > "$out/$1.txt" 2>&1; then echo "ok      $1, $((SECONDS - s)) s: $(tail -n 1 "$out/$1.txt" | cut -c1-120)"
    else echo "$1" >> "$out/failed"; echo "FAILED  $1, $((SECONDS - s)) s, target/check/$1.txt ends:"; tail -n 20 "$out/$1.txt"; fi
}
part sources '! grep "^source" Cargo.lock && cargo metadata --format-version 1 --locked --offline > /dev/null && echo "no third-party crates"'
part proofs 'python3 -I proof/second/test.py && python3 -I proof/second/door.py 1 5000' &
# With the gate over all areas and wrong answers planted in each: crates/quod-all/tests/areas.rs
part suite 'scripts/test.sh'
wait
part web 'sh scripts/build-web.sh'
part halves 'node scripts/hot.js check' &
part browser 'node scripts/check-web.js' &
part sympy 'cargo build --release --offline --locked -q -p quod-cli && "${PYTHON:-python3}" tests/oracle/compare.py 1 25' &
wait
# Alone, because every question has its seconds
part judges 'scripts/judges.sh'
[ ! -s "$out/failed" ] && echo "Everything holds." && exit 0
echo "Not clean: $(tr '\n' ' ' < "$out/failed")"; exit 1
