# Judges: Quod against other free programs

This folder asks Quod and other programs the same questions and compares the answers. The other programs are test tools on the computer of whoever runs this. They are no part of Quod, nothing here is needed to build it, and no check on GitHub runs it.

```bash
python3 tests/judges/run.py example 1 20            # field, seed, cases of each kind
python3 tests/judges/run.py all 7 50 --jobs 2
python3 tests/judges/run.py example 1 20 --teeth    # spoil the agreed answers and see that it is noticed
python3 tests/judges/teeth.py                       # test of the frame itself
scripts/judges.sh 7 6                               # all fields with the Quod of this folder; without a seed it takes the day
```

`scripts/check.sh` runs the last one as its part `judges`. Where the programs are missing, the part says so and compares nothing.

The same field, seed and count give the same questions. Everything that is not "agree" is written to `out/<field>-<seed>.tsv`, with the question, how Quod read it, its grade, all answers and the reason. `--all` writes the agreed ones too.

| Verdict | Meaning |
|---|---|
| agree | every judge that answered agrees |
| quod-refused | Quod gave no answer, or the question came back. Never counted as right |
| disagree | every judge that could be compared contradicts Quod, and they do not contradict each other. Also: Quod stopped, read something else than expected, or gave a decimal where an exact value was asked for |
| judges-disagree | some agree with Quod and some do not, or they contradict each other |
| not-comparable | the answers cannot be read, no judge had an answer, or none was precise enough |
| skipped | no judge for this case is installed |

"Coarse" is said of an agreement where Quod guarantees more digits than the judge can test.

## The judges on Ubuntu

```bash
sudo apt install octave octave-control octave-signal octave-statistics octave-optim pari-gp maxima gap-core r-base-core units glpk-utils z3
python3 -m venv judges && judges/bin/pip install numpy scipy networkx pint statsmodels pandas python-flint sympy mpmath
```

Where Quod and the Python programs are is said in `tests/judges/local.json`, which is not committed, or in the variables `JUDGES_QUOD`, `JUDGES_PYTHON` and `JUDGES_SYMPY`:

```json
{"quod": "/path/to/quod", "python": "/path/to/judges/bin/python", "sympy": "/path/to/judges/bin/python"}
```

Otherwise it is `target/release/quod`, then `target/debug/quod`, and `python3`. A judge that is missing is skipped and named. mpmath is needed for more than its own answers: it evaluates formulas, so without it roots, functions and everything else with an irrational number in it are skipped.

Each judge has a licence of its own. They are called as separate programs, and none of their code, tests, examples or data may be copied into this folder.

## How values are compared

Values are compared, not texts (`frame/compare.py`). An exact number has no error. A decimal that Quod calls certified may be off by half a unit in its last digit. Any other decimal of Quod may be off by `rel`, one part in 10^10 unless the case says otherwise. A decimal of a judge may be off by the digits it is trusted for, which stand in `DIGITS` in `frame/drivers.py`. There is no absolute tolerance unless a case gives `abs`, so a machine zero such as 1e-17 does not equal 0 by itself. Formulas are evaluated with 60 and with 90 digits, and the difference tells how far the value can be trusted.

| Kind | Equal if |
|---|---|
| `number` | the same value, real or complex |
| `digits` | every digit that stands there is right |
| `list` | the same entries in the same order; also matrices |
| `set` | the same elements in any order, and as often, unless `multiplicity=False`. `{{x -> 1}}` counts as `{1}`; with several names a solution is a list, sorted by name |
| `bool`, `text` | the same truth, the same words |
| `function` | the same value at ten points, or the same yes or no at a hundred points for a condition such as `x < 2` |
| `upto-constant` | the difference is the same at every point |
| `directions` | the same vectors in any order, each up to a factor |
| `span` | the vectors span the same space, and not the whole one |
| `contains` | Quod's interval holds the judge's value |
| `holds` | the judge tested Quod's own answer and returned true or 0 |
| `check` | a function of the case says so |

## A new field

A field is one file, `fields/<name>.py`, with a function `cases(r, count)`. `r` is a random generator with the seed in it, and `count` says how many cases of each kind to yield. `fields/example.py` shows each way of asking. No other file has to change. A file whose name starts with `_` is not part of `all`.

```python
from frame import *

def cases(r, count):
    for _ in range(count):
        f = f'Sin[{r.randint(1, 9)}*x]/x'
        yield Case(f'Limit[{f}, x -> 0]', [maxima(f'limit({to(f, "maxima")},x,0)'), sympy(f'limit({to(f, "sympy")},x,0)')], 'number', 'limit')
```

N[..] has to give a number: if a function or a name is left in the answer, that is never an agreement, even if the frame could work it out.

## The fields and what was found

| File | About |
|---|---|
| `fields/algebra.py` | whole numbers, polynomials, equations, inequalities, groups, finite fields, counting |
| `fields/analysis.py` | derivatives, integrals, limits, series, sums, differential equations, special functions, transforms |
| `fields/matrices.py` | matrices, numerics, fits, optimisation, signals, control, array programs |
| `fields/chance.py` | distributions, data, tests, graphs, units, dates, money |
| `known.tsv` | the faults found so far, one line for a cause, the most harmful first; then what is open and what was refuted |
| `stored_*.py` | the right answers stored in Quod's own tests, worked out again by other means |

A run ends with 1 as soon as something disagrees. Look a disagreement up in `known.tsv` first. A line goes when the fault is repaired and the field agrees.

`stored_chance.py` and the others use packages of both Python environments. If these are two, put the second one into `PYTHONPATH`.

## What it proves

- An agreement says that two programs with different authors and methods came to the same value, and that the comparison would have noticed another one. `--teeth` spoils each agreed answer in up to three places and lists what was not noticed. Look at each of those: some changes are no mistake, such as another constant of integration, and others show a comparison that is too weak.
- It does not say that Quod understood the question, if the question for the judge was made with the same misunderstanding. The column "read as" and the option `reading` are for that.
- Equal at some points is no proof that two formulas are equal. Points that are drawn at random do not find a wrong single point, such as `<` in place of `<=`. Name such points with `points`.
- A disagreement is not yet a fault of Quod. Judges have faults of their own, and conventions differ: branch cuts, sample or population, rules for quantiles, the scale of a Fourier transform, order, constants. Find out who is right by a third way.
- Two judges are not always two opinions: SciPy, Octave and R share numerical libraries, and SymPy works with mpmath.
- Some answers are tested less than they look. Fits are only as sharp as the judge (6 to 7 digits), the answers of the control and damping pages are rounded to 7 digits, conditions are tested at points, and conditions that stand beside an answer are not judged at all.
- The cases are those somebody thought of. A field that agrees everywhere has not been shown to be free of faults.
