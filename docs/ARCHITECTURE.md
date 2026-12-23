# How it works

## One question, start to finish

1. **Read.** `natural.rs` turns the text into an expression. Input containing `f[...]` is parsed as Wolfram-style code; everything else as school notation. A word it doesn't know is refused by name, never split into variables. The interpretation is always shown.
2. **Evaluate.** `eval.rs` applies definitions, control flow and list operations, and hands mathematics to the algorithm modules.
3. **Verify.** `verify.rs` picks a check that suits the result and shows the checker the question as it was typed, so an evaluator bug can't hide. The outcome sets the grade.
4. **Present.** Conditions, steps, a plot and related results are added. The command line and the browser render the same data (`quod --json` shows it).

## How answers are verified

| Result | Exact check |
|---|---|
| Antiderivative | differentiate with the checker's own rules, prove equal to the integrand |
| Definite integral | the above, plus interval arithmetic showing continuity on the whole range |
| Rewriting (factor, simplify, ...) | prove input and output equal |
| Solutions | substitute each one; for polynomials, multiply the factors back to prove none is missing |
| Finite sum | induction on the upper limit |
| Differential equation | substitute the solution and its derivatives |
| Matrix inverse, determinant, eigenvalues | multiply back, permutation formula, characteristic polynomial |
| Decimal digits | interval arithmetic that encloses the true value |
| Integer factors | multiply back; deterministic primality test below 3.3 × 10²⁴ |

**"Proved" can't be awarded by accident.** `quod-check` returns a `Proof` value that no other crate can create, and `verdict.rs` accepts nothing else for that grade. The one exception is a value that is exact by definition, such as a legal conversion factor. A proof that something equals itself earns no badge, and the conditions a proof needs are always shown.

When the exact check doesn't succeed, a numerical one is tried, and success earns "checked". Limits, series and infinite sums only have numerical checks today.

### The checker

`quod-check` writes an expression as a fraction of polynomials in its roots, exponentials, logarithms and trigonometric functions, then reduces it using relations that hold for them. If the numerator becomes zero, the expression is zero wherever it is defined. It answers "yes" or "not proved", never "no". Branch-dependent claims such as `Sqrt[x^2] = x` must be refused. A result that still contains an unfinished operation is never graded above "unverified".

## Rules for contributors

- No third-party crates. Independent tools may be used in tests.
- Never raise a grade to make a result look better. A wrong "proved" is the most serious kind of bug.
- Anything lost in simplification (a zero denominator, a negative logarithm) must appear as a condition.
- Every wrong answer that is found becomes a line in `tests/trust/`, the trust gate. Lines are never weakened to make it pass.
- New algorithms need a check, a unit test, and where possible a problem generator in `tests/oracle/compare.py`.

## The browser build

`quod-wasm` exports nine C functions: reserve an input buffer, answer, preview, reset, and five for [pages](ASK.md): ask, compute the next card, read a question while it is typed, draw a picture again, and compute the call behind a drawing that was pulled. `web/worker.js` calls them off the main thread, so Stop can end a runaway computation. Every question of Ask starts from a clean state. The notebook has a module of its own for its document and uses the same engine.

## Questions in everyday words

A question goes to the [areas](AREAS.md) first: subjects such as figures, graphs or planets, each one list of entries on top of the new kernel. `quod-all` holds the list, `quod-host` reads the question against the wordings of all areas at once, so that no area wins because it was asked first; if two fit equally well, the page shows both. `quod_all::door::open` is the one function that the web page and the command line call.

What the areas do not understand goes to the older readers. `quod-ask` sits above the evaluator and the specialised crates. It reads a line of text, asks whichever of them understands it, and returns a page. [Ask](ASK.md) describes the order of the readers and the form of the page.

## The next evaluator

A new kernel (`quod-kernel`), in which every value carries its conditions, is being built beside the engine. `quod --kernel` answers with it, for testing, and the areas run on it; the engine and the notebook do not yet. [The foundation](FOUNDATION.md) describes it, the layers below it, and how the change is made in steps.
