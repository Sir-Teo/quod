# The foundation

This document describes the lower layers of Quod: numbers, expressions, and the new kernel that will replace the evaluator. It is for people who work on the code. [How it works](ARCHITECTURE.md) describes the program as users have it today.

Two marks are used throughout:

- **Built**: in the repository, with tests.
- **Designed**: decided, not written. Do not rely on it, and do not describe it to users.

| Part | State |
|---|---|
| `quod-num`: integers, meter, balls, intervals, rings | Built. The engine uses the integers and the meter; the rest waits for its users. |
| `quod-expr`: expressions, saved form | Built, used by everything. |
| `quod-poly`: packed and dense polynomials, conversion | Built beside the old `Poly`, which the engine still uses. |
| `quod-code`: compiled numerics | Built for machine numbers and their derivatives; only tests use it. Balls, intervals and complex numbers are designed. |
| `quod-kernel`: evaluation with conditions | Built with a small set of functions. **No user reaches it yet**: `quod-engine` still answers every question. |
| Loop bytecode, full pattern matching, the function library, the bridge from the old engine | Designed. See [work packages](#work-packages). |

## Crates

```
quod-num     Int Rat RealBall ComplexBall Iv C64 Ring, primes, constants, work (the meter)
quod-expr    Expr Sym Leaf, parsers, printing, wire (the saved form)            uses num
quod-poly    Poly Sparse UPoly Gens, gcd, factoring, Groebner bases             uses num expr
quod-code    Program Scalar Elementary: compiled numerics                       uses num expr
quod-check   Proof, and the checkers that alone can make one                    uses num expr poly
quod-kernel  Kernel Cx Prov Val Fact Registry Record                            uses all of the above
quod-engine  today's evaluator, solvers and answers                             uses num expr poly check
```

Dependencies only point upwards in this list. `quod-check` must never depend on `quod-kernel` or `quod-engine`, or the checker would trust what it checks. There is no `unsafe` in these crates and no third-party code anywhere.

## Expressions

```rust
pub struct Expr(/* private: 16 bytes, cheap to clone */);

pub enum Node<'a> {
    Int(&'a Int), Rat(&'a Rat), Real(&'a f64), Dec(&'a Rat, &'a u32), Str(&'a str), Sym(&'a Sym),
    Fn(&'a Expr, &'a [Expr]),
}
```

**Seven shapes, for good.** `e.node()` shows an expression as one of these. Match on it without a wildcard: an eighth shape will not be added. Lists of machine numbers are stored flat, associations have an index, and other crates can add values of their own, but `node()` shows all of them as the ordinary expression they stand for. Code that has never heard of compact storage is still correct; code that wants the speed asks with `as_packed`, `at` or `as_leaf`.

**New kinds of value are leaves.** A quantity or a date implements `Leaf`:

```rust
pub trait Leaf: Any + Send + Sync {
    fn to_expr(&self) -> Expr;                                   // must be a call, head[...]
    fn enclosure(&self) -> Option<RealBall> { None }
    fn sources(&self) -> &[Arc<str>] { &[] }
}
```

A leaf prints, compares, hashes, sorts and saves as `to_expr()`, so a file that holds one can be read by a build without that crate.

**What every expression knows.** A content hash that is the same on every machine, size, depth, flags (`quod_expr::flag`: contains a pattern, a machine number, an infinity, ...), and a 64-bit set of the definable symbols in it. Flags and the set may overstate and never understate, so a clear bit proves absence.

**Depth and sharing.** Equality, hashing, ordering, substitution, `visit`, `rebuild` and dropping do not use the native stack in proportion to depth, and look at a large shared part once. Your own functions should do the same: use `visit` and `rebuild_with`, or stop at a depth and say so.

| To do this | write |
|---|---|
| build | `Expr::of(sym::PLUS, v)`, `Expr::fn1`, `fn2`, `Expr::call("Name", v)`, `Expr::list(v)`, `Expr::from(3)`, `Expr::frac(1, 2)` |
| take apart | `e.args_if(sym::POWER)` or `e.args_of("Power")` with a slice pattern; `e.head_sym()`, `e.as_rat()`, `e.as_i64()` |
| search | `e.contains(&x)`, `e.any(..)`, `e.visit(..)` |
| change | `e.subst_raw(&from, &to)`, `e.rebuild(..)`, `e.with_args(v)`, `e.set_at(k, v)` |

**Saved form** (`quod_expr::wire`). A short header, names as text, objects numbered so that sharing survives, and a checksum. Damaged or hostile bytes give an error. `tests/wire_v1.hex` is a file written by version 1; it must stay readable forever. A changed writer gets a new version number and another frozen file, and old readers are never removed.

## Numbers and the meter

`Int` is 16 bytes; big values are shared. `RealBall` and `ComplexBall` are numbers of any precision with a guaranteed error bound, `Iv` and `C64` their machine-precision relatives. Code for polynomials and matrices should be written once over `Ring` (`Integers`, `SmallInts`, `Rationals`, `Zp`) instead of once per number type.

All limits on work live in `quod_num::work`:

```rust
pub fn within<T>(lim: Limits, f: impl FnOnce() -> T) -> Ran<T>;   // steps, bytes, clock, stop button; nests
pub fn spend(n: u64) -> bool;                                     // false: stop now
pub fn reserve(bytes: u64) -> Option<Reserved>;                   // before allocating a megabyte or more
```

- Every loop whose length depends on the input spends. One unit is about one 64-bit multiplication.
- Once the meter has stopped a computation, `spend` keeps answering false, and no result of that computation may be shown.
- Arithmetic on `Int` never looks at the meter and is always right, because proofs rest on it. Whoever multiplies numbers of unknown size charges `Int::mul_cost` first.

The meter is the only state outside values that can influence a computation, and it can only stop it or widen a bound. Other per-thread state must be a cache of a pure function. `GAVE_UP` in `quod-poly`, and `FACTOR_OK` and `MEMO` in the engine, are older than this rule and have to go.

## The kernel

**Built, not yet used by the program.** Its purpose is to make one promise structural instead of a matter of care: *a condition, a doubt or a source never gets lost between the rewrite that caused it and the screen.*

```rust
let mut k = quod_kernel::session();
let r = k.input("x/x")?;
assert_eq!(r.show(), "1\n  valid when  x != 0");
```

| Type | What it is |
|---|---|
| `Prov` | What a value depends on: conditions, how well it is supported (`Basis`), proofs, sources. Joining is associative, commutative and idempotent. A list may keep one `Prov` per element. |
| `Val` | An expression with its `Prov`. Only the evaluator can take the expression out, and then it joins the `Prov` into the result. |
| `Cx` | All that a built-in can do: state a condition, ask an assumption, spend, refuse, leave a note. It cannot evaluate, assign, or remove a condition. |
| `Fact`, `Truth` | A decided statement together with the assumptions it used. `Unknown` is a normal outcome. |
| `Registry`, `Function`, `Package` | The one table of functions: arguments, attributes, help, examples, derivative, domain, compiled form. |
| `Record` | The result every screen will show. Its grade is computed from its parts; there is no way to set it. |
| `Refusal` | A kind of no (`Input`, `Unsupported`, `Undefined`, `Budget`, `Cancelled`) and one sentence for a person. |

**Evaluation** is one loop over its own stack. Nothing calls the evaluator from inside: a built-in that needs a value returns `Out::Then(expression, rest)`. Recursion depth is therefore a budget and not a crash. Pattern variables and local variables become slots of a frame when a definition is made; a call fills slots and copies nothing.

**Conditions.** When a built-in calls `cx.need(p)`: if the assumptions decide `p`, the assumptions used become the condition; if `p` is false, the call is `Indeterminate`; otherwise `p` travels with the value. Whatever is *decided* on the way (a branch, a matching rule, the end of a loop) makes everything after it depend on what decided it. `r /. x -> 1` substitutes in the conditions as well.

**Remembering.** An evaluated expression is not evaluated again until a symbol it mentions changes. Rules with conditions can change their mind without that, so nothing that mentions such a symbol is remembered.

**Grades.** `Proved`: rests on claims the checker accepted. `Exact`: definitions and exact arithmetic only, nothing to prove. `Checked`: machine numbers or sampling. `Unverified`: a method said so. `NoClaim`: a refusal, or the question unchanged. A screen must not show `Exact` as "proved".

### What the kernel does not do

- `arith.rs` and `builtins.rs` hold 63 functions, enough to try every kind of entry, and 20 commands that only refuse. `Simplify` only cancels common factors, `Integrate` knows polynomials, `ReplaceAll` takes literal rules.
- There is no loop bytecode, no assignment to parts, no up values, no assignment of attributes, no `Clear`, no list of steps, no `Cases` or `MatchQ`. The 20 commands are those that would change something (`Clear`, `AppendTo`, `For`, ...): refusing them means they cannot be ignored silently.
- Patterns: `Flat` functions are not matched by grouping, and a sequence pattern that is not the last element of an `Orderless` function only takes one element. Such a rule may fail to apply; it does not apply wrongly.
- The parser reads `n_:5` as a pattern named `n_`, so optional arguments need `Optional[n_, 5]`. The old engine shares this fault.
- Definitions, compiled numerics and conversion to polynomials are written with functions that call themselves. They refuse input nested deeper than 2000 levels. Values may be nested much deeper.
- An assignment inside a function that an untaken branch *would have called* does not give the variable a condition. An assignment written in the branch itself does.
- When both `x^a` and `x^b` have symbolic exponents, `x^a x^b` becomes `x^(a+b)` without the condition `x != 0`, as in Mathematica.

## Invariants

A change that breaks one of these is wrong even if every answer looks right. Tests are in `quod-kernel` unless another crate is named.

| # | Invariant | Enforced by | Tests |
|---|---|---|---|
| 1 | No condition disappears between a rewrite and the screen | `Val` is closed, `Cx` cannot remove one, every exit from a call joins them | `conditions_are_never_lost`, `conditions_survive_every_exit`, `semilattice`, compile-fail examples in `prov.rs` |
| 2 | Rewriting first and putting numbers in later agrees with putting them in first | every rewrite calls `cx.need` or `cx.needs` | `before_and_after` (random expressions, values and holes) |
| 3 | What was decided under a condition carries it | the `path` register and `Kernel::decided` | last cases of `conditions_are_never_lost` |
| 4 | Conditions belong to elements where that is known | `Prov::parts` | `conditions_belong_to_elements` |
| 5 | "Proved" needs a proof about this very question and value | `Proof` can only be made in `quod-check`; the `answers` function of the table entry | `a_proof_must_be_about_this_answer` |
| 6 | Sources follow values | read from leaves before each built-in | `sources_follow_values` |
| 7 | A condition that failed to evaluate is a failure, never `False` | no evaluation outside the loop | `conditions_do_not_swallow_errors_or_go_stale` |
| 8 | Nothing remembered is out of date | change counters, never remembering conditional rules | same test, and the staleness cases of `semantics.tsv` |
| 9 | No name is captured, no local variable dies while it is used | slots, renaming in `lower::close`, `Kernel::escape` | `nothing_is_captured`, `variables_live_as_long_as_they_are_used` |
| 10 | Depth and sharing are a budget, never a crash | explicit stacks, stated limits | `deep_and_wide`, `depth_and_sharing_are_no_danger`; `deep_values_of_every_kind_can_be_dropped_and_compared` in `quod-expr` |
| 11 | After a refusal the kernel is as good as before, and an abandoned loop leaves nothing behind | `Kernel::unwind` | `budgets`, `abandoned_rounds_leave_nothing_behind` |
| 12 | Nothing computed while the budget ran out is shown | `Kernel::answer` asks the meter | `budgets` |
| 13 | A file is not evidence | `Saved` has no grade and no way to a `Proof` | `records_are_kept_but_not_believed` |
| 14 | A file written once is readable forever | names instead of numbers, frozen files | `frozen_v1`, `damage_is_noticed` in `quod-expr` |
| 15 | How a value is stored never shows | facts are those of the ordinary expression | `storage_does_not_show_inside`, `order_is_an_order` in `quod-expr` |
| 16 | A ball or interval contains the true value | outward rounding | `tests/enclosures.rs` in `quod-num` |
| 17 | Sessions are independent | no global state but the table of names | `forks_are_independent` |
| 18 | Compiled and interpreted evaluation agree exactly | **Designed**, with the bytecode | - |

The weak point, stated plainly: a function added with `.run` is trusted to state its conditions. The types cannot check that. `before_and_after` finds common mistakes; it does not find a branch cut that nobody samples. **Add your function to that test.**

### The semantic cases

`crates/quod-kernel/tests/semantics.tsv` holds 237 small programs with the answers the Wolfram Language gives. 158 pass today; the other 79 name the work package they wait for. The test fails when a passing case breaks, *and* when a waiting case starts to pass and is still marked as waiting, so the list cannot go stale. When your work makes one pass, empty its second field. Add a line for every wrong answer you find.

### Where Quod differs from Mathematica on purpose

| Input | Mathematica | Quod's kernel | Why |
|---|---|---|---|
| `x/x` | `1` | `1`, valid when `x != 0` | never claim too much |
| `f[y_] = y/y; f[0]` | `1` | `Indeterminate`, with a note | `0/0` has no value |
| `Sqrt[x^2]` | `Sqrt[x^2]` | `Abs[x]`, taking `x` real | variables are real unless said otherwise, and the answer says so |
| `1.0*10^400`, too large for a machine number | a big number | a refusal that suggests exact digits | a machine number cannot hold it |
| messages | beside the output | notes and refusals in the record | nothing important in passing |

## Adding a function to the kernel

`crates/quod-kernel/tests/package.rs` is a complete package that adds two functions from outside; the test runs it. In short:

```rust
pub const PACKAGE: Package = Package { name: "samples", version: "1", prelude: "", functions: &[
    Function::new("Harmonic", "Harmonic[n] is 1 + 1/2 + ... + 1/n").args(1, 1).run(harmonic).examples(&[("Harmonic[4]", "25/12")]),
    Function::new("PowerRule", "PowerRule[x^n, x] is an antiderivative").args(2, 2)
        .search(power_rule, |a, v, claim| *claim == Expr::fn2(sym::EQUAL, Expr::fn2(sym::D, v.clone(), a[1].clone()), a[0].clone()))
        .examples(&[("PowerRule[x^2, x]", "x^3/3")]),
]};
let kernel = Kernel::new(Registry::new(&[CORE, PACKAGE])?);
```

1. **Choose the kind.** `.run` is for definitions: what it returns is true because that is what the function means. `.search` is for everything that looks for an answer. If you hesitate, it is a search.
2. **A search shows its find to the checker.** Return `Found::Proved(value, proof)` with a proof from `quod-check`, or `Found::Weak(value, basis)`. The second argument of `.search` says which claim would establish the answer; without a match, the proof is ignored and the answer is unverified.
3. **State conditions.** `cx.need(p)` when the result holds only where `p` does. `cx.needs(from, kept)` when `from` disappears from the result: it collects where `from` was defined. `cx.machine()` when machine arithmetic was used. `cx.incomplete()` when solutions may be missing.
4. **Return `Out::Same`** when you have nothing to say, and `cx.refuse(kind, sentence)` when the question cannot be answered. The sentence says what is wrong and what to do, without internal names. Never panic.
5. **Spend** in every loop, before the work.
6. **Set the table entry**: number of arguments, attributes, an example (each one is a test), `.domain` if the function is undefined somewhere, `.derivative` and `.numeric` for a real function of one variable. Raise `.revision` when an answer may change.
7. **Test**: an example, a refusal, a line in `semantics.tsv`, and the function in the generator of `tests/points.rs`.

Until the kernel is in use, features for users still go into `quod-engine`, by the rules in [How it works](ARCHITECTURE.md#rules-for-contributors).

## Bringing older code over

`Expr` used to dereference to `Node`. A branch that starts from before the change needs two steps after merging:

```bash
python3 scripts/migrate-expr.py . -p quod-yourcrate     # commit first; it edits in place
cargo test --workspace
```

The script asks the compiler where the old forms are and rewrites only those places: `match &**e` becomes `match e.node()`. What it does not know it lists. For new code: use `args_of`, `args_if`, `as_i64`; return conditions as expressions and not as text; keep no per-thread state; and do not write another interval, polynomial or bytecode type.

## Migration

The program ships after every step, and the trust gate (`tests/trust`) passes at each one.

| Step | Change | State |
|---|---|---|
| M1 | `quod-num` rebuilt | Built |
| M2 | `quod-expr` rebuilt, everything that uses it moved | Built |
| M3 | Open feature branches merge M2 and run the script | next |
| M4 | `quod-code` and `quod-kernel` beside the engine, unused | Built |
| M5 | A bridge package offers every function of the old engine to the kernel. A verdict with a proof becomes `Found::Proved`, anything else is unchecked. The trust gate runs with both, and every difference is judged. | Designed |
| M6 | The command line, then the web page, use `Kernel` and show `Record` | Designed |
| M7 | Functions move from the engine into packages, one group at a time; each move deletes its branch in `eval.rs` | Designed |
| M8 | Duplicates go: one interval type, one polynomial type, one compiler of numerics | Designed |
| M9 | Notebooks store records and keep reading their old files | Designed |
| M10 | The old evaluator, matcher, bridge and `Ball` are deleted | Designed |

### Work packages

The numbers are those in `semantics.tsv`.

| # | Package | Done when |
|---|---|---|
| 1 | Numbers | every ball function encloses the value at 100,000 random points; `N[e, digits]` prints only digits that are certain |
| 2 | Evaluator | attributes, up values, clearing; its cases pass; random programs agree with a small reference evaluator that remembers nothing |
| 3 | Patterns | flat, orderless, optional and repeated patterns agree with brute force on 5,000 random patterns; every search spends |
| 4 | Core language | lists, strings, control and associations, with conditions per element; assignment to parts in place |
| 5 | Arithmetic and simplification | every rewrite is in `before_and_after` |
| 6 | Assumptions, bound variables, answers by cases | `decide` never contradicts random samples; `Solve[a x == b, x]` gives cases |
| 7 | Polynomials | gcd and factoring on `Sparse`; `Poly` becomes a wrapper |
| 8 | Compiled loops | same results as interpreted, conditions and refusals included |
| 9 | Table, bridge, self-test | step M5; every table entry checks its examples, derivative and domain |
| 10 | Records and screens | steps M6 and M9; damaged files give errors only |
| 11 | Leaves | quantities, measured values, algebraic numbers |
| 12-14 | Attaching the feature crates | their own tests pass and their duplicates are gone |
| 15 | Keeping the gates | trust gate, semantic cases, speed, browser build on every merge |

## Speed

Processor time of the whole process, release build, best of 4 runs (kernel: best of 5), on a shared four-core machine that was doing other work. Ratios are good to about 15 %, absolute numbers are not. "Before" and "now" are the program users have, before and after steps M1 and M2; "kernel" is the new evaluator, which they do not have yet.

| Program | Before | Now | Kernel |
|---|---|---|---|
| start and answer `1` | 3 ms | 3 ms | 2 ms |
| the single-line questions of the trust gate, one process each | 22.7 s | 20.8 s | - |
| recursive `fib[25]` | 343 ms | 277 ms | 85 ms |
| 300 memoised values | 10 ms | 11 ms | 3 ms |
| 1000 stored values, 20,000 look-ups | 730 ms | 429 ms | 11 ms |
| Ackermann (2, 150) | 68 ms | 60 ms | 19 ms |
| 50,000 calls with `Module` | 339 ms | 280 ms | 72 ms |
| `Do` with 1,000,000 additions | 1,490 ms, 103 MB | 1,020 ms, 20 MB | 258 ms |
| `Table` of 1,000,000 machine numbers | 1,120 ms, 110 MB | 677 ms, 35 MB | 496 ms, 171 MB |
| sort 100,000 calls `h[n]` | 5,490 ms, 81 MB | 3,310 ms, 44 MB | cannot sort yet |
| replace in 50,000 calls | 160 ms | 106 ms | no patterns in rules yet |
| `Expand[(a+b+c+d)^20]` | 32 ms | 21 ms | no `Expand` yet |
| recursion 50,000 deep | refused | refused | 32 ms |

The browser module grew from 3.40 to 3.47 MB. With compiled loops (work package 8) `Do` and `Table` above are meant to take about 10 ms each; that is a target, not a measurement. Mathematica was not available for comparison.

A change that makes one of these 20 % slower needs a reason.

## Known risks

1. **Two evaluators** exist until M10. Results may differ, which is why M5 compares them question by question.
2. **Too many conditions.** People stop reading them. They are kept per element and dropped when an assumption implies them; how many typical answers show has to be measured at M6.
3. **The checker and the `answers` functions are trusted.** Keep the latter to one line and review them like the checker.
4. **Remembering uses 64 buckets.** A program with hundreds of definitions evaluates large structures more often than necessary. That is slower, never wrong.
5. **Real by default** surprises people in complex analysis. The kernel says so on each answer that used it.
