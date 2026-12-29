# How it works

## One question, start to finish

1. **Read.** `natural.rs` turns the text into an expression. Input containing `f[...]` is parsed as Wolfram-style code; everything else as school notation. A word it doesn't know is refused by name, never split into variables. The interpretation is always shown.
2. **Evaluate.** `Kernel::answer` applies definitions, control flow and mathematics, and gives a `Record`: the value, every condition it holds under, how well it is supported, notes, sources and steps. What the kernel has no function for goes through `quod-bridge` to the older algorithms.
3. **Verify.** Each function says what its result rests on. Where the kernel's own rules do not amount to a proof, `verify.rs` picks a check that suits the result and shows the checker the question as it was typed, so an evaluator bug can't hide. A contradiction withdraws the answer.
4. **Present.** `reply.rs` turns the record into words and conditions, `beside.rs` adds working, a picture and related results. The command line, the browser and the notebook render the same data (`quod --json` shows it).

## How answers are verified

| Result | Exact check |
|---|---|
| Antiderivative | differentiate with the checker's own rules, prove equal to the integrand |
| Definite integral | the above, plus interval arithmetic showing continuity on the whole range; the checker does not see the second half, so this is certified and not proved |
| Rewriting (factor, simplify, ...) | prove input and output equal |
| Solutions | substitute each one, and follow the equations to every place where a solution can be, to prove none is missing (`norm/whole.rs`) |
| Finite sum | induction on the upper limit |
| Differential equation | substitute the solution and its derivatives; for linear ones and for values at a point, count the solutions (`curves.rs`) |
| Matrix inverse, determinant, eigenvalues | multiply back, permutation formula, characteristic polynomial |
| Decimal digits | interval arithmetic that encloses the true value |
| Integer factors | multiply back; deterministic primality test below 3.3 × 10²⁴ |

**"Proved" can't be awarded by accident.** `quod-check` returns a `Proof` value that no other crate can create, and `verdict.rs` accepts nothing else for that grade. The one exception is a value that is exact by definition, such as a legal conversion factor. A proof that something equals itself earns no badge, and the conditions a proof needs are always shown. The kernel accepts a claim only about the question as it was typed (`Record::settle`): once `Zeta[2]` has become `Pi^2/6` by a formula, `Pi^2/6 == Pi^2/6` says nothing about `Zeta[2]`, and the answer stays exact. The grade on the screen is read from that record and from nowhere else.

When the exact check doesn't succeed, a numerical one is tried, and success earns "checked". Limits, series and infinite sums only have numerical checks today. A grade covers the whole claim: where each solution is proved but not that there are no others, it is "checked" at most, and the sentence beside it says which part is certain.

### The checker

`quod-check` writes an expression as a fraction of polynomials in its roots, exponentials, logarithms and trigonometric functions, then reduces it using relations that hold for them. If the numerator becomes zero, the expression is zero wherever it is defined. It answers "yes" or "not proved", never "no". Branch-dependent claims such as `Sqrt[x^2] = x` must be refused. A result that still contains an unfinished operation is never graded above "unverified".

## Rules for contributors

- No third-party crates. Independent tools may be used in tests.
- Never raise a grade to make a result look better. A wrong "proved" is the most serious kind of bug.
- Anything lost in simplification (a zero denominator, a negative logarithm) must appear as a condition.
- Every wrong answer that is found becomes a line in `tests/trust/`, the trust gate. Lines are never weakened to make it pass.
- New algorithms need a check, a unit test, and where possible a problem generator in `tests/oracle/compare.py`.

## The browser build

`quod-wasm` exports twelve C functions: reserve an input buffer, answer, preview, reset, say which records of a notebook file are out of date, name the functions of the areas, take a file that somebody chose, and five for [pages](ASK.md): ask, compute the next card, read a question while it is typed, draw a picture again, and compute the call behind a drawing that was pulled. `web/worker.js` calls them off the main thread, so Stop can end a runaway computation, and lends the module its clock, so that one question ends by itself after ten seconds. Every question of Ask starts from a clean state. The notebook has a module of its own for its document and uses the same engine.

The engine reaches the page in two halves. `scripts/build-web.sh` builds one module, and `crates/quod-split` cuts it: what the questions in `scripts/hot.js` run is `core.wasm`, everything else `rest.wasm`. It cuts inside of functions as well. The build first makes an engine that sets a mark wherever a branch begins, asks it the questions, and each branch that none of them comes to is a function of its own in the rest. The texts and tables that only functions of the rest read go there too; the linker's notes (`--emit-relocs`) say which function reads what. For this, each entry of an area is a function of its own in the browser (`Area::later`), so code outside an area takes its entries with `entry(k)` and `all()`, never from the list `entries`, which is empty there. The page answers as soon as the core is there and fetches the rest in the background. Functions of the rest have places in the table of functions that both halves share, and the core calls them there. As long as the rest is not joined on, these places are empty: a question that comes to one stops, and the page asks it again when the rest is there, so an answer cannot depend on the cut; `node scripts/hot.js check` compares the halves with the whole. The build asks these questions again each time where there is Node, and otherwise takes the list `scripts/hot.txt`, which has functions only. An old list costs time and never an answer. What each crate and each area has in the first half is compared with `scripts/sizes.tsv`, and a part that has grown much stops the build ([AREAS.md](AREAS.md#what-an-area-costs)). Large tables that few questions need are in neither half: they are packs ([AREAS.md](AREAS.md#tables-of-facts)), files of `web/packs` that the worker fetches while it computes the answer, and that the service worker keeps. A notebook saved as a page carries both halves and the packs it has used. The notebook shows its document as soon as its own small module is there and fetches both halves behind it, because the questions in `scripts/hot.js` do not cover what its cells need; the line at the lower edge says how far that is. The open page has all of its parts in memory, so saving works without a connection and never mixes two versions.

## Questions in everyday words

A question goes to the [areas](AREAS.md) first: subjects such as figures, graphs or planets, each one list of entries on top of the new kernel. `quod-areas` holds the list, `quod-all` carries an index of them that is made while it is built, `quod-host` reads the question against the wordings of all areas at once, so that no area wins because it was asked first; if two fit equally well, the page shows both. `quod_all::door::open` is the one function that the web page and `quod ask` call. A line in the notebook or at the terminal goes through `quod_all::reply`: formulas and definitions to the kernel, and a sentence that its reader does not know to the readers of the page. It shows what the page shows: headline, notes and sources, then the working, tables and pictures as cards. The date is lent by whoever asks, and an answer that depends on it says which day it took.

What the areas do not understand goes to the older readers. `quod-ask` sits above the evaluator and the specialised crates. It reads a line of text, asks whichever of them understands it, and returns a page. [Ask](ASK.md) describes the order of the readers and the form of the page.

A text that tells something and then asks is read twice, by the readers of `quod-ask` and by `quod-story`, which knows nothing of them: a grammar, a list of verbs with what they do to amounts, and equations between named quantities. Only what both come to gets a grade. `quod_ask::told` compares them, and it is the only place that does ([Ask](ASK.md#two-readers)).

## The kernel

In `quod-kernel` every value carries its conditions. It answers everything: the command line, the page, the notebook and the areas. It is the only evaluator. The algorithms of `quod-engine` stand behind `quod-bridge` as plain functions of their arguments. [The foundation](FOUNDATION.md) describes the kernel, the layers below it, and how the change is made in steps.

## Notebook files

A cell keeps its result as text, with the grade, conditions, notes and sources, and a `record`: the kernel's own account of the answer, with the revision of each function that was used. When a file is opened, the page asks the engine which records are out of date and says so beside the answer. A saved answer is shown as saved until the cell runs again; a file is not evidence. Files from before there were records open as they did.
