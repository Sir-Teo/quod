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
| `quod-code`: compiled numerics | Built for machine numbers, intervals, balls, complex numbers and derivatives. Only the kernel and tests use it. |
| `quod-kernel`: evaluation with conditions | Built with a small set of functions. **No user reaches it yet**: `quod-engine` still answers every question. |
| Loop bytecode, full pattern matching, the function library, the bridge from the old engine | Designed. See [work packages](#work-packages). |

## Crates

```
quod-num     Int Rat RealBall ComplexBall Iv C64 Ring, primes, constants, work (the meter)
quod-expr    Expr Sym Leaf, parsers, printing, wire (the saved form)            uses num
quod-poly    Poly Sparse UPoly Gens, gcd, factoring, Groebner bases             uses num expr
quod-code    Program Scalar Numeric Func Elementary: compiled numerics          uses num expr
quod-check   Proof, and the checkers that alone can make one                    uses num expr poly
quod-kernel  Kernel Cx Prov Val Fact Registry Record Step                       uses all of the above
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
    fn sources(&self) -> &[Arc<Source>] { &[] }                 // name, claim, valid, licence, retrieved
}
```

A leaf prints, compares, hashes, sorts and saves as `to_expr()`, so a file that holds one can be read by a build without that crate. That expression is the whole identity of the leaf: two leaves with equal expressions are one value, and their difference is zero. **Everything that tells two values apart has to be in `to_expr()`.** Two independent measurements of 5.0 ± 0.1 are different values, so a type for measurements has to number its measurements there.

**What every expression knows.** A content hash that is the same on every machine, size, depth, flags (`quod_expr::flag`: contains a pattern, a machine number, an infinity, ...), and a 64-bit set of the definable symbols in it. Flags and the set may overstate and never understate, so a clear bit proves absence.

**Depth and sharing.** Equality, hashing, ordering, substitution, `visit`, `rebuild` and dropping do not use the native stack in proportion to depth, and look at a large shared part once. Printing, TeX and the parser have a stated limit instead. A small value can print without end because parts are shared, so printing spends as well. Your own functions should do the same: use `visit` and `rebuild_with`, or stop at a depth and say so.

| To do this | write |
|---|---|
| build | `Expr::of(sym::PLUS, v)`, `Expr::fn1`, `fn2`, `Expr::call("Name", v)`, `Expr::list(v)`, `Expr::from(3)`, `Expr::frac(1, 2)` |
| take apart | `e.args_if(sym::POWER)` or `e.args_of("Power")` with a slice pattern; `e.head_sym()`, `e.as_rat()`, `e.as_i64()` |
| search | `e.contains(&x)`, `e.any(..)`, `e.visit(..)` |
| change | `e.subst_raw(&from, &to)`, `e.rebuild(..)`, `e.with_args(v)`, `e.set_at(k, v)` |

**Saved form** (`quod_expr::wire`). A short header, names as text, objects numbered so that sharing survives, and a checksum. Damaged or hostile bytes give an error. `tests/wire_v1.hex` is a file written by version 1; it must stay readable forever. A changed writer gets a new version number and another frozen file, and old readers are never removed.

## Numbers and the meter

`Int` is 16 bytes; big values are shared. `RealBall` and `ComplexBall` are numbers of any precision with a guaranteed error bound, `Iv` and `C64` their machine-precision relatives. Code for polynomials and matrices should be written once over `Ring` (`Integers`, `SmallInts`, `Rationals`, `Zp`) instead of once per number type.

A `Ring` has exact elements. An operation that is itself a computation, such as a product in an algebraic extension, may run out of budget, and what it returns then means nothing. So every algorithm over a ring returns an `Option` and asks `work::stopped()` before it gives an answer (`tests/rings.rs` in `quod-poly`). Balls are not a ring: `is_zero` has no answer for them.

All limits on work live in `quod_num::work`:

```rust
pub fn within<T>(lim: Limits, f: impl FnOnce() -> T) -> Ran<T>;   // steps, bytes, clock, stop button; nests
pub fn spend(n: u64) -> bool;                                     // false: stop now
pub fn reserve(bytes: u64) -> Option<Reserved>;                   // before allocating a megabyte or more
pub fn share(units: u64) -> Shared;                               // for other threads: Shared::enter, then settle
```

- Every loop whose length depends on the input spends. One unit is about one 64-bit multiplication.
- Once the meter has stopped a computation, `spend` keeps answering false, and no result of that computation may be shown.
- `Limits.bytes` counts from the start of the computation, not from the start of the process.
- Threads that work on one question draw on one budget. `enter` carries the limits and the precision, on the calling thread too; `settle` charges the caller and says why a worker stopped.
- What cannot be finished says so: `is_prime`, `next_prime` and `bernoulli` return an `Option`. A ball that grows too large to store becomes one that knows nothing; it does not stop the computation around it.
- Arithmetic on `Int` never looks at the meter and is always right, because proofs rest on it. Whoever multiplies numbers of unknown size charges `Int::mul_cost` first.

The meter is the only state outside values that can influence a computation, and it can only stop it or widen a bound. Other per-thread state must be a cache of a pure function. `GAVE_UP` in `quod-poly`, and `FACTOR_OK` and `MEMO` in the engine, are older than this rule and have to go.

### Compiled numerics

`quod_code::compile` turns formulas into a `Program`, and `Program::run` computes them in any `Scalar`: `f64`, `Iv`, `C64`, `RealBall`, `ComplexBall`, or `Dual<S>` for a derivative along a direction. `run` returns `None` where there is no finite value or where a function cannot be done in that kind of number. Where intervals or balls leave a comparison undecided, the result covers both branches.

A function is a `Numeric`: `real` over a slice of machine numbers, and `iv`, `ball`, `complex`, `complex_ball` and `partial` for what its author can do. The bounds must contain the value; an estimate is not allowed there. `Elementary` builds one of a single variable from plain functions. `Func::Made` holds a function made while Quod runs, such as an interpolation. In a package, `cx.compile` knows all functions of the table.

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
| `Cx` | All that a built-in can do: ask for a value, state a condition, ask an assumption, name a source, spend, refuse, add a step or a note. It cannot remove a condition. |
| `Fact`, `Truth` | A decided statement together with the assumptions it used. `Unknown` is a normal outcome. |
| `Registry`, `Function`, `Package` | The one table of functions: arguments, attributes, help, examples, derivative, domain, numeric form. A package may bring rules in the language as well (`prelude`). |
| `Record` | The result every screen will show: value, conditions, sources, evidence, steps, notes. Its grade is computed from its parts; there is no way to set it. |
| `Step` | One line of an explanation, with the lines that show why under it. `rule` names a sentence that screens have in every language. |
| `Refusal` | A kind of no (`Input`, `Unsupported`, `Undefined`, `Budget`, `Cancelled`) and one sentence for a person. |

**Evaluation** is one loop over its own stack, so recursion depth of a program is a budget and not a crash. Pattern variables and local variables become slots of a frame when a definition is made; a call fills slots and copies nothing. Definitions are tried from the most specific to the most general, and equally specific ones in the order in which they were made.

A built-in has two ways to get a value:

- `cx.value(e)` returns it, for functions that sample, search or iterate. What the value depended on goes into the result by itself. These calls wait on the native stack, so at most 16 can be inside each other; more is a refusal.
- `Out::Then(e, rest)` hands over `rest` to be continued. It takes no native stack. Use it where the nesting depends on the data.

`cx.attempt(e, units)` is `value` for something that may fail: it returns the refusal instead of passing it on, and the result is then no better than *checked*, because another budget might have given a value. It does not catch a stop button, the caller's own limits, or a `Throw`. **Never build a second kernel inside a function.** It would know nothing of the user's definitions and assumptions, and would lose every condition; `tests/rules.rs` rejects it.

**Conditions.** When a built-in calls `cx.need(p)`: if the assumptions decide `p`, the assumptions used become the condition; if `p` is false, the call is `Indeterminate`; otherwise `p` travels with the value. Whatever is *decided* on the way (a branch, a matching rule, the end of a loop) makes everything after it depend on what decided it. `r /. x -> 1` substitutes in the conditions as well.

A condition also says why it is there (`Why`): a rewrite needed it, the user assumed it, it is a default (variables are real), or it is **undecided**. The last kind belongs to what did *not* happen. After `f[x_] := 1 /; x > 3`, the call `f[u]` stays as it is, and that is right only where `u > 3` is not true. The answer says `taking !u > 3`. The same holds for an `If` that stays open:

- Names that its branches would have assigned depend on its test, also when a function called there would have assigned them. `If[u>3, b=1]; b` is `b`, `taking !u > 3`.
- If a branch would have left the place where it stands (`Throw`, `Return`, `Break`, `Continue`), everything up to the `Catch`, loop or definition that would have caught it depends on the test.
- The branches take along the values of the loop variables and `Block` names around them, so that they mean the same when they are decided later.

Values that do not depend on such a decision do not mention it: `If[u>3, b=1]; 5` is `5`.

**Remembering.** An evaluated expression is not evaluated again until a symbol it mentions changes. Rules with conditions can change their mind without that, so nothing that mentions such a symbol is remembered.

**Grades.** They are worked out from the weakest thing the value rests on (`Basis`).

| Grade | Meaning |
|---|---|
| `Proved` | The checker accepted a claim about exactly this value, or about each element of this list. |
| `Exact` | Definitions and exact arithmetic, perhaps from proved claims (`Record::evidence`), but none is about this value itself. A screen must not call it "proved". |
| `Certified` | Rigorous bounds, or a certificate that was checked again, but not by the independent checker. |
| `Sourced` | Follows exactly from figures that a named source states. |
| `Checked` | Machine numbers, or agreement at sample points. |
| `Unverified` | A method said so. |
| `NoClaim` | A refusal, or the question unchanged. |

**Steps** are only made after `Kernel::explain(true)`; `cx.explains()` tells a function whether anyone will read them.

### What the kernel does not do

- `arith.rs` and `builtins.rs` hold 65 functions, enough to try every kind of entry, and 20 commands that only refuse. `Simplify` only cancels common factors, `Integrate` knows polynomials, `ReplaceAll` takes literal rules.
- There is no loop bytecode, no assignment to parts, no up values, no assignment of attributes, no `Clear`, no `Cases` or `MatchQ`. The 20 commands are those that would change something (`Clear`, `AppendTo`, `For`, ...): refusing them means they cannot be ignored silently.
- Patterns: `Flat` functions are not matched by grouping, a sequence pattern that is not the last element of an `Orderless` function only takes one element, and tests inside `Except` are not looked at when definitions are ordered. Such a rule may fail to apply; it does not apply wrongly.
- Definitions, compiled numerics and conversion to polynomials are written with functions that call themselves. They refuse input nested deeper than 2000 levels. Values may be nested much deeper.
- A built-in cannot show progress or a preview, cannot ask for random numbers, and asks for its values one after the other. Each can be added to `Cx` later without changing a function that exists.

### Known gaps

Found by attacking this code, and left for the package named. Most of them refuse, leave a question as it is, or say too much. Three can mislead: names that later become lists, the fourth argument of `If`, and the thread state in the last row.

| Gap | For |
|---|---|
| `add[a_][b_] := ...` is refused | 2 |
| `Table`, `Sum` and `Do` take one iterator; more are refused | 4 |
| The parser reads `n_:5` as a pattern named `n_`, so optional arguments need `Optional[n_, 5]`. It has no `x..`, `f[1] =.` and `<|a -> b|>`. The old engine shares this. | 3, 4 |
| `Sqrt[x^2]` gives `Abs[x]`, but `(x^2)^(1/2)` stays `Sqrt[x^2]`. Both are right, and `===` calls them different. | 5 |
| Powers with an enormous result, such as `10^(10^9)`, are refused. | 5 |
| Names are taken as numbers: with `f[x_] := x - x`, `f[y]` is `0` even if `y` later becomes a list | 6 |
| A condition is read again with the values that names have when it is needed. If a name got a value in between, the answer may be `Indeterminate` where a value was right. | 6 |
| A `/;` test that assigns something is evaluated again when the answer is used later. `x > a && Module[...]` with an assignment inside states a condition that was not needed. | 6 |
| `If[test, a, b, c]` gives `c` when the test is undecided, as in Mathematica. That is a statement about the question as typed, like `===`. It does not stay true when a number is put in, and no condition says so. | 6 |
| `Block[{t}, ...]` where `t` is a parameter that received something other than a name is refused | 2 |
| An undecided `If` in a `Block` that defines functions makes the whole result depend on its test | 6 |
| Three kinds of expression do not read back as printed, all of them raw trees that evaluation never returns; machine infinities print as `Infinity` | 4 |
| `GAVE_UP` in `quod-poly` and `FACTOR_OK` and `MEMO` in the engine belong to a thread instead of a value. `quod-special`, `quod-work`, `quod-reals` and `quod-sums` keep a budget of their own per thread. | 7, M8, M10 |

## Invariants

A change that breaks one of these is wrong even if every answer looks right. Tests are in `quod-kernel` unless another crate is named.

| # | Invariant | Enforced by | Tests |
|---|---|---|---|
| 1 | No condition disappears between a rewrite and the screen | `Val` is closed, `Cx` cannot remove one, every exit from a call joins them | `conditions_are_never_lost`, `conditions_survive_every_exit`, `semilattice`, `tests/breaks.rs`, compile-fail examples in `prov.rs` |
| 2 | Rewriting first and putting numbers in later agrees with putting them in first | every rewrite calls `cx.need` or `cx.needs` | `tests/points.rs` (random expressions, values and holes), `tests/programs.rs` (random programs with assignments, scopes, loops and jumps) |
| 3 | What was decided under a condition carries it, and so does what did not happen because a condition was undecided | the registers `path` and `open`, `Kernel::waits`, `Kernel::detached` | `undecided_conditions_are_said`, `what_did_not_happen_is_a_consequence`, `an_undecided_jump_does_not_outlive_its_place`, `an_undecided_branch_keeps_its_surroundings`, `tests/programs.rs` |
| 4 | Conditions belong to elements where that is known | `Prov::parts` | `conditions_belong_to_elements` |
| 5 | "Proved" needs a proof about this very question and value | `Proof` can only be made in `quod-check`; the `answers` function of the table entry; `Prov` keeps with a proof the value it is about | `a_proof_must_be_about_this_answer`, `a_proof_is_about_the_value_shown`, `a_rule_changes_what_was_proved` |
| 6 | Sources follow values | read from leaves before each built-in | `sources_follow_values`, `sources_and_steps` |
| 7 | A condition that failed to evaluate is a failure, never `False` | the kernel raises an error again that a built-in dropped | `conditions_do_not_swallow_errors_or_go_stale` |
| 8 | Nothing remembered is out of date | change counters, never remembering conditional rules | same test, and the staleness cases of `semantics.tsv` |
| 9 | No name is captured, no local variable dies while it is used | slots, renaming in `lower::close`, `Kernel::escape`, serial numbers that no two kernels share | `nothing_is_captured`, `variables_live_as_long_as_they_are_used`, `variables_of_other_sessions` |
| 10 | Depth and sharing are a budget, never a crash | explicit stacks, stated limits | `deep_and_wide`, `depth_and_sharing_are_no_danger`; `deep_values_of_every_kind_can_be_dropped_and_compared`, `ordering_does_not_depend_on_the_native_stack` in `quod-expr` |
| 11 | After a refusal the kernel is as good as before, and an abandoned loop leaves nothing behind | `Kernel::unwind` | `budgets`, `abandoned_rounds_leave_nothing_behind` |
| 12 | Nothing computed while the budget ran out is shown | `Kernel::answer` asks the meter, algorithms over a `Ring` ask it themselves | `budgets`, `a_stopped_ring_operation_is_never_an_answer` in `quod-poly`, `running_out_never_makes_a_ball_wrong` in `quod-num` |
| 13 | A file is not evidence | `Saved` has no grade and no way to a `Proof` | `records_are_kept_but_not_believed` |
| 14 | A file written once is readable forever | names instead of numbers, frozen files | `frozen_v1`, `damage_is_noticed` in `quod-expr` |
| 15 | How a value is stored never shows | facts are those of the ordinary expression | `storage_does_not_show_inside`, `order_is_an_order` in `quod-expr` |
| 16 | A ball or interval contains the true value | outward rounding | `tests/enclosures.rs` in `quod-num` |
| 17 | Sessions are independent, and nothing depends on what a thread did before | no global state but the table of names | `forks_are_independent`, `no_second_kernel_and_no_hidden_state` |
| 18 | Compiled and interpreted evaluation agree exactly | **Designed**, with the bytecode | - |

The weak point, stated plainly: a function added with `.run` is trusted to state its conditions. The types cannot check that. `tests/points.rs` and `tests/programs.rs` find common mistakes; they do not find a branch cut that nobody samples. **Add your function to the generator of one of them.**

### The semantic cases

`crates/quod-kernel/tests/semantics.tsv` holds 237 small programs with the answers the Wolfram Language gives. 158 pass today; the other 79 name the work package they wait for. The test fails when a passing case breaks, *and* when a waiting case starts to pass and is still marked as waiting, so the list cannot go stale. When your work makes one pass, empty its second field. Add a line for every wrong answer you find.

### Where Quod differs from Mathematica on purpose

| Input | Mathematica | Quod's kernel | Why |
|---|---|---|---|
| `x/x` | `1` | `1`, valid when `x != 0` | never claim too much |
| `x^a x^b` | `x^(a+b)` | the same, valid when `x != 0` or both exponents are positive | `0^2 0^(-1)` has no value and `0^1` has |
| `f[x_] := 1 /; x > 3; f[u]` | `f[u]` | `f[u]`, taking `!u > 3` | true only as long as nothing is known about `u` |
| `Table[If[u > 1, j, 0], {j, 2}]` | `{If[u > 1, j, 0], If[u > 1, j, 0]}` | `{If[u > 1, 1, 0], If[u > 1, 2, 0]}` | `j` means nothing outside the loop |
| `f[y_] = y/y; f[0]` | `1` | `Indeterminate`, with a note | `0/0` has no value |
| `Sqrt[x^2]` | `Sqrt[x^2]` | `Abs[x]`, taking `x` real | variables are real unless said otherwise, and the answer says so |
| `1.0*10^400`, too large for a machine number | a big number | a refusal that suggests exact digits | a machine number cannot hold it |
| messages | beside the output | notes and refusals in the record | nothing important in passing |

## Adding a function to the kernel

`crates/quod-kernel/tests/package.rs` is a complete package that adds two functions from outside; the test runs it. In short:

```rust
pub const PACKAGE: Package = Package { name: "samples", version: "1", prelude: "", functions: &[
    Function::new("Harmonic", "Harmonic[n] is 1 + 1/2 + ... + 1/n").args(1, 1).run(Basis::Exact, harmonic).examples(&[("Harmonic[4]", "25/12")]),
    Function::new("PowerRule", "PowerRule[x^n, x] is an antiderivative").args(2, 2)
        .search(power_rule, |a, v, claim| *claim == Expr::fn2(sym::EQUAL, Expr::fn2(sym::D, v.clone(), a[1].clone()), a[0].clone()))
        .examples(&[("PowerRule[x^2, x]", "x^3/3")]),
]};
let kernel = Kernel::new(Registry::new(&[CORE, PACKAGE])?);
```

1. **Choose the kind.** `.run` is for definitions: what it returns is true because that is what the function means. Its first argument says what the results rest on; `Basis::Exact` is a claim that a reviewer has to agree with, and rigorous bounds are `Basis::Certified`. `.search` is for everything that looks for an answer. If you hesitate, it is a search.
2. **A search shows its find to the checker.** Return `Found::Proved(value, proof)` with a proof from `quod-check`, or `Found::Weak(value, basis)`. The second argument of `.search` says which claim would establish the answer; without a match, the proof is ignored and the answer is unverified. The kernel evaluates what was found, so it need not be in normal form. Where the arguments are undefined is added as a condition by the kernel; `.binds` names the variables that the answer does not speak about, such as the one of a definite integral.
3. **State conditions.** `cx.need(p)` when the result holds only where `p` does. `cx.needs(from, kept)` when `from` disappears from the result: it collects where `from` was defined. `cx.under(v, conditions)` when they concern one element of a list only. `cx.machine()` when machine arithmetic was used, `cx.rests_on(basis)` for anything else that is weaker than the table says, `cx.source(..)` for data. `cx.incomplete()` when solutions may be missing.
4. **Return `Out::Same`** when you have nothing to say, and `cx.refuse(kind, sentence)` when the question cannot be answered. The sentence says what is wrong and what to do, without internal names. Never panic. Pass errors of `cx` on with `?`; to try something that may fail, use `cx.attempt`.
5. **Spend** in every loop, before the work.
6. **Set the table entry**: number of arguments, attributes, an example (each one is a test), `.domain` if the function is undefined somewhere, `.derivative` with one entry per argument, and `.numeric(&F)` with a `Numeric` for a function with numeric values, of any number of arguments. `.on_head` says what `F[data][x]` does when values of the function are functions. `attr::ACTS` marks a function that changes definitions, prints or jumps: the kernel then knows that not running it is a decision. Raise `.revision` when an answer may change.
7. **Test**: an example, a refusal, a line in `semantics.tsv`, and the function in the generator of `tests/points.rs`.

Rules that are easier to write in the language go into the package's `prelude`. It runs once when the table is made, and its names are then protected.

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
| M3 | Open feature branches merge M2 and run the script | Built |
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

Processor time of the whole process, release build, best of 4 runs (kernel: best of 5), on a shared four-core machine that was doing other work. Ratios are good to about 15 %, absolute numbers are not. "Before" and "now" are the program users have, before and after steps M1 and M2; "kernel" is the new evaluator, which they do not have yet, measured again after its repair (best of 6, quiet machine).

| Program | Before | Now | Kernel |
|---|---|---|---|
| start and answer `1` | 3 ms | 3 ms | 2 ms |
| the single-line questions of the trust gate, one process each | 22.7 s | 20.8 s | - |
| recursive `fib[25]` | 343 ms | 277 ms | 89 ms |
| 300 memoised values | 10 ms | 11 ms | 3 ms |
| 1000 stored values, 20,000 look-ups | 730 ms | 429 ms | 13 ms |
| Ackermann (2, 150) | 68 ms | 60 ms | 20 ms |
| 50,000 calls with `Module` | 339 ms | 280 ms | 80 ms |
| `Do` with 1,000,000 additions | 1,490 ms, 103 MB | 1,020 ms, 20 MB | 311 ms |
| `Table` of 1,000,000 machine numbers | 1,120 ms, 110 MB | 677 ms, 35 MB | 523 ms, 72 MB |
| sort 100,000 calls `h[n]` | 5,490 ms, 81 MB | 3,310 ms, 44 MB | cannot sort yet |
| replace in 50,000 calls | 160 ms | 106 ms | no patterns in rules yet |
| `Expand[(a+b+c+d)^20]` | 32 ms | 21 ms | no `Expand` yet |
| recursion 50,000 deep | refused | refused | 27 ms |

The browser module grew from 3.40 to 3.47 MB. With compiled loops (work package 8) `Do` and `Table` above are meant to take about 10 ms each; that is a target, not a measurement. Carrying undecided conditions made the `Do` loop 14 % slower than it was before the repair, on the same day and machine; the other lines did not change by more than the noise. Mathematica was not available for comparison.

A change that makes one of these 20 % slower needs a reason.

## Known risks

1. **Two evaluators** exist until M10. Results may differ, which is why M5 compares them question by question.
2. **Too many conditions.** People stop reading them. They are kept per element and dropped when an assumption implies them; how many typical answers show has to be measured at M6.
3. **The checker and the `answers` functions are trusted.** Keep the latter to one line and review them like the checker.
4. **Remembering uses 64 buckets.** A program with hundreds of definitions evaluates large structures more often than necessary. That is slower, never wrong.
5. **Real by default** surprises people in complex analysis. The kernel says so on each answer that used it.
