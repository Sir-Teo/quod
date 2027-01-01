#!/bin/bash
# Quod against the other free programs on this computer, with questions that are new every day: tests/judges/README.md.
#     scripts/judges.sh [seed] [count]      SEED and COUNT do the same; the seed is the day unless it is told
# For the own machine only, and no part of Quod: where the programs are missing it says so and ends well.
set -u
cd "$(dirname "$0")/.."
seed=${1:-${SEED:-$(date +%Y%m%d)}}; count=${2:-${COUNT:-6}}
# First line: without these no question can be compared. Second line: judges that are left out
tools=$(python3 -I - <<'P'
import shutil, subprocess, sys
sys.path.insert(0, 'tests/judges')
from frame.drivers import setting
def lacks(name, needs):
    program = setting(name, 'python3')
    return [m for m in needs.split() if subprocess.run([program, '-c', 'import ' + m], capture_output=True).returncode]
others = {'Octave': 'octave-cli', 'R': 'Rscript', 'PARI': 'gp', 'Maxima': 'maxima', 'GAP': 'gap', 'GNU units': 'units', 'GLPK': 'glpsol', 'Z3': 'z3'}
gone = [n for n, p in others.items() if not shutil.which(p)]
must = sorted({*lacks('python', 'numpy scipy networkx'), *lacks('sympy', 'sympy mpmath')})
if len(gone) == len(others): must += gone
print(', '.join(must)); print(', '.join(gone))
P
) || exit 1
{ read -r must; read -r gone; } <<< "$tools"
if [ -n "$must" ]; then echo "SKIPPED, nothing was compared. Missing here: $must. How to get it: tests/judges/README.md"; exit 0; fi
[ -z "${gone:-}" ] || echo "Without these judges, which are not on this computer: $gone"
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL-0} CARGO_PROFILE_DEV_DEBUG=${CARGO_PROFILE_DEV_DEBUG-0}
cargo build --offline --locked -q -p quod-cli || exit 1
python3 tests/judges/run.py all "$seed" "$count" --jobs "${JOBS:-2}" --quod "$PWD/target/debug/quod"
