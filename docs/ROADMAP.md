# Roadmap

**The goal: everything people use Mathematica and Wolfram|Alpha for, in one free system that is better than both.** They are the starting subset, not the finish line.

Quod is not a chatbot and contains no AI. It computes. Everything in it is our own Rust, with no third-party crates.

## One system, three doors

| Door | For | What it is |
|---|---|---|
| **Ask** | anyone | One box. A structured page: how the question was read, the result, plots, other forms, steps, properties, sources |
| **Notebook** | serious work | Text, mathematics, code and live graphics in one document |
| **Language** | programmers | The Wolfram-style language on the command line, as a Rust library and as WebAssembly |

They share one engine and one kind of result, so any answer opens as a notebook cell and any cell can be asked in plain words. Wolfram sells these as separate products.

## What goes beyond both

1. **The document carries its engine.** A notebook saves as a single HTML file with Quod inside. Anyone can open it, change a number and re-run it, offline, with nothing to install, and years from now it still computes the same answers.
2. **Answers are maps, not formulas.** `Integrate[x^n, {x, 0, 1}]` is `1/(n+1)` for `n > -1` and diverges otherwise. Say so, and draw it.
3. **Never a dead end.** Exact form, else digits that are guaranteed, else a labelled estimate, else a useful refusal.
4. **Questions about results.** `Why[%]` gives the argument, `When[a == b]` the exact condition that makes it true, `Sources[%]` the data behind it.
5. **Facts are values.** `population of France / area of France` carries units, date, source and uncertainty through the arithmetic.
6. **Results you can take hold of.** Drag a root, a payment or a point on a curve and the inputs solve backwards.
7. **Every result can leave.** As Rust, C, WebAssembly, LaTeX, SVG, or a link that recomputes itself.

## The map

| Area | Mathematica has | State here |
|---|---|---|
| Honest grading | no equivalent | being rebuilt |
| Algebra, calculus, equations | very deep | good basics; new integrator in progress |
| Special functions | very deep | rigorous, any precision: in progress |
| Exact reals, inequalities, `Reduce` | deep | in progress |
| Matrices, ODEs, optimization, FFT | very deep | in progress |
| Statistics, probability, finance, dates | deep | in progress |
| Chemistry, constants, planets, countries | very broad | core with sources: in progress |
| 2D and 3D graphics | excellent | in progress |
| Notebook | excellent, paid | in progress |
| Kernel: packed arrays, compiled functions, parallelism | good | being designed; comes before features are joined |
| Transforms, recurrences, hypergeometric sums | deep | next |
| Partial differential equations | good | next |
| Graphs, geometry, strings, sets, data import | broad | next |
| Assumptions and proof export (Lean) | partial | next |
| Images, sound, signals, control, maps | broad | later |
| Live feeds: weather, markets, sport | licensed data | not planned; needs paid sources and a server |

## Projects that stand alone

The number library, the plotter, the checker, the fact packs and the notebook format are separate crates that others can use without the rest. Two larger ideas come after the notebook: **Sheet**, a spreadsheet whose cells hold exact values, units and unknowns, and **Forge**, which turns a formula into fast code with a stated error bound.

## Order of work

1. **No wrong answer with a badge.** The trust gate (`tests/trust`) blocks everything else.
2. **The foundation.** One kernel that every engine is written against, before any of them is joined to it: fast exact numbers, compact expressions, packed arrays, a real evaluator, assumptions, and results that carry their conditions and evidence.
3. **Ask**: the new engines joined behind one box.
4. **Notebook** with live 2D and 3D graphics, and single-file documents.
5. **Depth**, area by area, with a published score: solved, refused, wrong.

"Better than Mathematica" is a claim to be earned with that score, so it is not made anywhere yet.
