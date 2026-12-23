# How it works

## One question, start to finish

1. **Read.** `natural.rs` turns the text into an expression. Input containing `f[...]` is parsed as Wolfram-style code; everything else as school notation. A word it doesn't know is refused by name, never split into variables. The interpretation is always shown.
2. **Evaluate.** `eval.rs` applies definitions, control flow and list operations, and hands mathematics to the algorithm modules.
3. **Verify.** `answer.rs` picks a check that suits the result and runs it. The outcome sets the grade.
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

When the exact check doesn't succeed, a numerical one is tried, and success earns "checked". Limits, series and infinite sums only have numerical checks today.

### The checker

`quod-check` writes an expression as a fraction of polynomials in its roots, exponentials, logarithms and trigonometric functions, then reduces it using relations that hold for them. If the numerator becomes zero, the expression is zero wherever it is defined. It answers "yes" or "not proved", never "no". Branch-dependent claims such as `Sqrt[x^2] = x` must be refused.

## Rules for contributors

- No third-party crates. Independent tools may be used in tests.
- Never raise a grade to make a result look better. A wrong "proved" is the most serious kind of bug.
- Anything lost in simplification (a zero denominator, a negative logarithm) must appear as a condition.
- New algorithms need a check, a unit test, and where possible a problem generator in `tests/oracle/compare.py`.

## The browser build

`quod-wasm` exports four C functions: reserve an input buffer, answer, preview, reset. `web/worker.js` calls them off the main thread, so Stop can end a runaway computation. Definitions made earlier in the session are then replayed.
