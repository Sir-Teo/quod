# Quod

A computer algebra system in Rust that says how far each answer has been verified.

Ask in plain words (`integrate x^2 sin x`, `solve y'' + y = sin(2x)`, `60 mph to m/s`) or in Wolfram-style code (`fib[n_] := fib[n-1] + fib[n-2]`). It runs in a terminal or entirely inside a browser tab. No server, no account, no third-party crates.

```
$ quod "simplify (x^2-1)/(x-1)"
read as  Simplify[(x^2 - 1)/(x - 1)]

  x + 1

[proved] The checker proved the answer equal to the input
valid when  x != 1
```

## Grades

| Grade | Meaning |
|---|---|
| **Proved** | An exact check succeeded. For an integral, the answer was differentiated and shown equal to the integrand. |
| **Checked** | Numerical evidence agrees. This is not a proof. |
| **Unverified** | No independent check exists yet, or none succeeded. |

The checker lives in its own crate and shares no simplification or calculus code with the engine. It does share the number, expression and polynomial crates, so a bug there could affect both. "Proved" means checked by this program, not by a formal proof assistant.

For equations, "proved" covers the solutions shown. The reason line says whether completeness was proved as well.

## Run it

You need a recent stable Rust toolchain (developed on 1.90).

Terminal:

```bash
cargo run --release -p quod-cli
```

Browser:

```bash
rustup target add wasm32-unknown-unknown
sh scripts/build-web.sh
python3 -m http.server 8731 --directory web
```

Then open <http://localhost:8731>. Any static file host works; the engine is one WebAssembly file of about 10 MB, 3.6 MB when the server compresses it.

Questions in everyday words get a whole page, with plots, properties, steps and sources:

```
$ quod ask "is 6, 8, 10 a right triangle"
$ quod ask "area between y = x and y = x^2"
$ quod ask --json "half life of carbon-14"
```

Other modes: `quod --steps "..."`, `quod --json "..."`, `quod --batch` (one question per line), `quod --file script.wl`.

## What works today

- **Numbers:** exact integers and rationals of any size, factoring, primality, decimals to any precision with every digit guaranteed
- **Algebra:** expand, factor over the rationals (several variables), simplify, partial fractions, Gröbner bases
- **Calculus:** derivatives, integrals, limits, series, sums, with steps for derivatives and integrals
- **Equations:** polynomial, trigonometric, exponential and radical equations, polynomial systems, inequalities, linear and separable differential equations with initial conditions
- **Matrices:** determinant, inverse, rank, null space, eigenvalues and eigenvectors
- **Language:** pattern matching, rules, recursion, `Module`/`Block`/`With`, functional operators
- **Units:** conversions with exact legal definitions

## What doesn't yet

Quod covers a small part of what Mathematica does. Missing so far: most special functions, assumptions (variables are taken to be real), partial and most nonlinear differential equations, 3D graphics, data import, statistics, saved notebooks, and world knowledge of the Wolfram|Alpha kind. See the [roadmap](docs/ROADMAP.md).

## Tests

```bash
cargo test --workspace
```

`tests/oracle/compare.py` generates random problems and compares the answers with SymPy. SymPy is used only for testing:

```bash
cargo build --release -p quod-cli && python3 tests/oracle/compare.py 1 50
```

## Layout

| Crate | Job |
|---|---|
| `quod-num` | integers, rationals, primes, rigorous interval arithmetic |
| `quod-expr` | expressions, both parsers, MathML and TeX output, saved form |
| `quod-poly` | polynomials, factoring, Gröbner bases |
| `quod-check` | the independent checker |
| `quod-engine` | evaluator, calculus, solvers, plain-English input, graded answers |
| `quod-kernel`, `quod-code` | the next evaluator and compiled numerics; [in construction](docs/FOUNDATION.md), not used by the engine yet |
| `quod-ask` | [questions in everyday words](docs/ASK.md), answered with a page; joins the crates below |
| `quod-cli` | the `quod` command |
| `quod-wasm` | the engine as a WebAssembly module |

Used by `quod-ask`, not by the engine itself:

| Crate | Job |
|---|---|
| `quod-work` | checks a page of working and finds the line where it breaks |
| `quod-life` | everyday questions: money, dates, chance, statistics |
| `quod-facts` | countries, elements, chemistry, constants and planets, with sources |
| `quod-special` | Gamma, Bessel, zeta and other special functions with error bounds |
| `quod-integrate` | antiderivatives by the Risch method and special forms |
| `quod-numeric` | numerical integrals, roots, optimisation, differential equations, matrices |
| `quod-graphics` | plots in two and three dimensions |
| `quod-notebook` | notebooks, saved as single files; not connected yet |
| `quod-reals` | exact real algebra, `Reduce` and quantifiers |
| `quod-sums` | sums, recurrences and transforms |

Each crate can be used on its own. [How it works](docs/ARCHITECTURE.md) explains the design, [the foundation](docs/FOUNDATION.md) the lower layers.

## Licence

[MIT](LICENSE). Use it, change it, ship it.

The facts in `crates/quod-facts/data` (countries, elements, constants, planets) come from public sources and keep
their own terms, mostly CC BY 4.0, which asks for visible credit. They are listed in
[DATA-LICENSES.md](crates/quod-facts/data/DATA-LICENSES.md). The half-lives in `crates/quod-ask/data` are CC BY 3.0, see
[there](crates/quod-ask/data/DATA-LICENSES.md).
