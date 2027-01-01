# The foundation

This document describes the lower layers of Quod: numbers, expressions, and the kernel, which has replaced the old evaluator. It is for people who work on the code. [How it works](ARCHITECTURE.md) describes the program as users have it today.

Two marks are used throughout:

- **Built**: in the repository, with tests.
- **Designed**: decided, not written. Do not rely on it, and do not describe it to users.

| Part | State |
|---|---|
| `quod-num`: integers, meter, balls, intervals, rings | Built. The engine uses the integers and the meter; the rest waits for its users. |
| `quod-expr`: expressions, saved form | Built, used by everything. |
| `quod-poly`: packed and dense polynomials, conversion | Built beside the old `Poly`, which the engine still uses. |
| `quod-code`: compiled numerics | Built for machine numbers, intervals, balls, complex numbers and derivatives. Only the kernel and tests use it. |
| `quod-kernel`: evaluation with conditions | Built: the language (definitions, patterns, scopes, control), lists and strings, matrices, arithmetic, algebra, simplification and assumptions, statistics, random numbers, contexts and packages, tests, 720 names in all. It answers every question: the command line, the web page, the notebook and the areas. |
| `quod-bridge`: what the kernel does not have itself, from the algorithms of `quod-engine` and the crates for special functions, integrals, sums, real algebra and machine numbers: 164 more names (calculus, vector fields, probability distributions, equations, transforms, recurrences, least values, statements about all numbers, differential equations, matrix decompositions, plots, units) | Built. The engine has no evaluator of its own any more: its searches, such as `Integrate` and `Solve`, are plain functions of their arguments, and the bridge asks them. Outside the bridge it is used for reading questions, drawing curves and laying out steps. |
| Loop bytecode, the function library | Designed. See [work packages](#work-packages). |

## Crates

```
quod-num     Int Rat RealBall ComplexBall Iv C64 Ring, primes, constants, work (the meter)
quod-expr    Expr Sym Leaf, parsers, printing, wire (the saved form)            uses num
quod-poly    Poly Sparse UPoly Gens, gcd, factoring, Groebner bases             uses num expr
quod-code    Program Scalar Numeric Func Elementary: compiled numerics          uses num expr
quod-check   Proof, and the checkers that alone can make one                    uses num expr poly proof
quod-proof   the checker of proof files, see proof/FORMAT.md                    uses nothing, ever
quod-prove   statements in, proof files out; not trusted                        uses num expr poly proof
quod-numeric matrices of machine numbers                                        uses num expr
quod-special special functions with error bounds                                uses num expr
quod-kernel  Kernel Cx Prov Val Fact Registry Record Step                       uses all of the above
quod-engine  algorithms: integrals, equations, steps                             uses num expr poly check
quod-bridge  the searches of the engine and the feature crates for the kernel  uses kernel engine special integrate
                                                                                    sums reals numeric
```

Dependencies only point upwards in this list. `quod-check` must never depend on `quod-kernel` or `quod-engine`, or the checker would trust what it checks. There is no third-party code anywhere, and `#![forbid(unsafe_code)]` stands in every crate but four. Each of those denies it and has one file that is allowed to use it; `unsafe_code_is_in_four_files` in `quod-kernel/tests/rules.rs` lists the files and fails for any other.

| File | What it needs | Why it stays |
|---|---|---|
| `quod-numeric/src/x86.rs` | processor instructions for the innermost loop of the matrix product, behind two safe types that only exist where the processor has them | the compiler does not use wide registers for this loop by itself, and all of dense linear algebra waits for it; the results have the same bits as those of the portable version beside it |
| `quod-wasm/src/wire.rs`, `quod-notebook/src/wire.rs`, `quod-unpack/src/wire.rs` | functions with fixed names (`#[no_mangle]`), so that a web page can find them | the only way in; there is no `unsafe` block in them. The first also declares the clock that the page lends (`safe fn quod_now`), and a declaration of something outside has to be marked |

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
- The clock, the stop button and the memory are looked at after every 65,536 units, and also after a number of calls, so that many small charges cannot delay it. **What is not charged cannot be stopped.** The goal is that a program ends within about a second of its time, whatever it does. It holds for the functions of the kernel, which `tests/limits.rs` tries one by one, and for the packages in the bridge that rest on `quod-sums`, `quod-reals` and `quod-numeric`. It does not hold everywhere in the searches of `quod-engine`; see the [known gaps](#known-gaps). Copying a list, sorting it (n log n) and building it are work.
- People wait by the clock on the wall. A test must not: it would call a quick function slow because something else runs on the machine. Tests measure with `quod_num::Busy` how long their thread has computed, and `set_clock(Busy::seconds)` gives questions ten seconds of their own. Linux keeps that number in a file; elsewhere it cannot be had without unsafe code, so there limits in tests are still those of the wall and need a machine with time to spare.
- A computation with limits of its own inside another one (`within` inside `within`) carries on the count of the outer one towards the next look at the clock. Thousands of short ones therefore cannot put it off.
- Walking, comparing, hashing and rebuilding an expression charge themselves. What a function does with the pieces it has to charge.
- Arithmetic on `Int` and `Rat` with `+ * /` never fails and is always right, because proofs rest on it. Wherever a person decides how large the numbers are, use `try_mul`, `try_divrem`, `try_pow`, `try_root`, `try_gcd` and `try_add`: they charge as they go and return `None` when the budget is gone.
- Showing a result happens after the meter. `Expr::text(most)` works out only the digits that are shown.

The meter is the only state outside values that can influence a computation, and it can only stop it or widen a bound. Other per-thread state must be a cache of a pure function. These places have per-thread state today, and `no_second_kernel_and_no_hidden_state` fails for any other:

| Place | What it keeps | Until |
|---|---|---|
| `quod-num` | the meter, the precision, tables of constants and primes | for good |
| `quod-expr/src/expr.rs` | expressions waiting to be dropped | for good |
| `quod-wasm/src/wire.rs`, `quod-notebook/src/wire.rs` | the one session of a page, and the buffers to talk to it | for good |
| `quod-unpack/src/wire.rs` | the one file that is being unpacked | as long as the module lives, which is for that file |
| `quod-reals/src/modp.rs` | a table of primes | for good |
| `quod-engine/src/integrate.rs` | the last eight definite integrals, because each is asked for twice: when it is found, and when it is tested. One that ran out of budget is not kept | for good |
| `quod-prove/src/sheet.rs` | verdicts on lines of a proof that is being written, so that a new line does not work out the older ones again; each depends only on the line and what stands above it | for good |
| `quod-work/src/real.rs` | the budget of one report and signs already found; both are reset when a report starts | M8 |

### Compiled numerics

`quod_code::compile` turns formulas into a `Program`, and `Program::run` computes them in any `Scalar`: `f64`, `Iv`, `C64`, `RealBall`, `ComplexBall`, or `Dual<S>` for a derivative along a direction. `run` returns `None` where there is no finite value or where a function cannot be done in that kind of number. Where intervals or balls leave a comparison undecided, the result covers both branches.

A function is a `Numeric`: `real` over a slice of machine numbers, and `iv`, `ball`, `complex`, `complex_ball` and `partial` for what its author can do. The bounds must contain the value; an estimate is not allowed there.

**A machine 0 means that the value is 0.** `real` returns `0.0` only if the true value for exactly these inputs is zero, and NaN where the value is too small for a machine number or has lost digits for that reason; `quod_code::nonzero` does the second half. Otherwise `Exp[-1000.] == 0` would be `True`. The kernel does not rely on it alone: where a function of the table gives `0.0`, it is confirmed with `ball` if the function has one. A value that is not 0 and too small for a machine number keeps its digits as a number with a precision, as one that is too large does: `10.^-400` is `1.00000000000000*^-400`. Compiled programs follow the same rule in every operation, products and powers included. `zero_means_zero` tries every numeric entry of the table. **Loops over whole matrices and lists of machine numbers are outside of this**, unless they check it themselves: a product or a sum of such numbers can become a `0.0` that is not a true 0. `Dot`, `Det`, `Variance`, `Covariance`, `ListConvolve` and `CharacteristicPolynomial` look. Whoever writes such a loop has to look for lost terms; the state is under [known gaps](#known-gaps).

`Elementary` builds one of a single variable from plain functions. `Func::Made` holds a function made while Quod runs, such as an interpolation. In a package, `cx.compile` knows all functions of the table.

**A function with a `ball` works in formulas with exact numbers too.** Comparisons, `N`, `Floor` and their like take the value of any number of functions of the table (`digits::is_constant(cx, e)`), whichever package they come from: `Zeta[3] > 1` is `True`, `Floor[10 Zeta[3]]` is `12`, `N[BesselJ[0, 1], 50]` has 50 digits.

## The kernel

**Built, and what the program answers with.** Its purpose is to make one promise structural instead of a matter of care: *a condition, a doubt or a source never gets lost between the rewrite that caused it and the screen.*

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

**Patterns** are compiled once, when a definition or rule is made (`language/pat.rs`). The matcher walks its own stack, gives one way of matching after another, and stops in between when a test needs the evaluator (`language/fit.rs`), so `/;` and `?` can choose among the ways. `Flat`, `Orderless`, `OneIdentity`, `Optional`, `Repeated`, `Longest` and the others work together in any combination. Every way that is tried is charged for: a pattern such as `{x___, y___, z___, x___}` on a long list ends in a refusal and not in a hang. Large sets of rules are looked up by the value or the head of the expression and not one after the other (`eval/sets.rs`); `Dispatch` is accepted and changes nothing.

**A complex number is one thing**, although arithmetic keeps `2 + 3 I` as a sum. To a program it has the head `Complex` and no parts, `I` as well, and in `2 + 3 I + x` it is one of two terms. `Complex[a_, b_]` in a pattern takes it apart, as `Rational[p_, q_]` does a fraction, and `Complex[a, b]` makes one. `language/view.rs` is the only place that knows this. Whatever shows heads or parts to a program asks there: patterns and searching do so themselves, and a function of the table with `attr::PARTS` (all of `data/`) gets its arguments with such numbers as one part.

**`Return[v]`** ends the definition or function it stands in, and passes through `Module`, `With`, `Block` and loops. `Return[v, Module]` and the like end the nearest one of that kind.

A built-in has two ways to get a value:

- `cx.value(e)` returns it, for functions that sample, search or iterate. What the value depended on goes into the result by itself. These calls wait on the native stack, so at most 16 can be inside each other; more is a refusal.
- `Out::Then(e, rest)` hands over `rest` to be continued. It takes no native stack. Use it where the nesting depends on the data.

`cx.attempt(e, units)` is `value` for something that may fail: it returns the refusal instead of passing it on, and the result is then no better than *checked*, because another budget might have given a value. It does not catch a stop button, the caller's own limits, or a `Throw`. **Never build a second kernel inside a function.** It would know nothing of the user's definitions and assumptions, and would lose every condition; `tests/rules.rs` rejects it.

**Conditions.** When a built-in calls `cx.need(p)`: if the assumptions decide `p`, the assumptions used become the condition; if `p` is false, the call is `Indeterminate`; otherwise `p` travels with the value. Whatever is *decided* on the way (a branch, a matching rule, the end of a loop) makes everything after it depend on what decided it. `r /. x -> 1` substitutes in the conditions as well.

A condition also says why it is there (`Why`): a rewrite needed it, the user assumed it, it is a default (variables are real), or it is **undecided**. The last kind belongs to what did *not* happen. After `f[x_] := 1 /; x > 3`, the call `f[u]` stays as it is, and that is right only where `u > 3` is not true. The condition `!u > 3` belongs to the call itself:

- As long as that very call is still in the result, nothing is shown. `f[u]` still says all of it, and is decided when `u` gets a value.
- Whoever looks at the call receives the condition. `EvenQ[f[u]]` is `False`, `taking !u > 3`, and so are `f[u] === 1`, `f[u][[1]]`, `Length[f[u]]` and a pattern or rule that was compared with it. A built-in looks at its arguments unless its entry has `NUMERIC` or `GENERIC` (moves or passes on what it gets), and a `Resume` looks unless `looks()` says otherwise.
- **A number in a pattern against a name without a value is undecided too.** After `f[0] = 1; f[x_] := 2 x`, `f[u]` is `2 u`, `taking u != 0`: the first definition did not apply, and that is right only where `u` is not 0. It is the same as `f[x_] := 1 /; x == 0`. `Switch`, `MatchQ`, `Cases`, `Count`, `Position`, `FreeQ`, `MemberQ`, `Replace`, `ReplaceAll` and their relatives say it too: `MemberQ[{u}, 0]` is `False`, `taking u != 0`.

The same holds for an `If` that stays open:

- Names that its branches would have assigned depend on its test, also when a function called there would have assigned them. `If[u>3, b=1]; b` is `b`, `taking !u > 3`.
- If a branch would have left the place where it stands (`Throw`, `Return`, `Break`, `Continue`), everything up to the `Catch`, loop or definition that would have caught it depends on the test.
- The branches take along the values of the loop variables and `Block` names around them, so that they mean the same when they are decided later.

Values that do not depend on such a decision do not mention it: `If[u>3, b=1]; 5` is `5`.

**A name that runs over a range** (the index of a sum, the variable of an integral, limit, series, derivative or equation) stands for many numbers at once. Evaluating the body once with the name in it says something about all of them only if nothing in the body asked what the name *is*: `EvenQ[k]` is `False` for a name, and so is every test of its kind. The rules are these:

- **A sum, product or table over numbers goes through them one by one, as the definition says.** `Sum` and `Product` ask for a formula only for more than 20,000 terms (`LONG` in `eval/control.rs`), or if an end of the range is not a number. A formula is accepted only after it has been compared with real terms, for a dozen upper limits, and it says from where on it holds.
- **`cx.at_once(body, x, given, span)` evaluates a body for all `x`** and is the only way in which a function should do it. `Span` says what matters: every whole number, an interval, the neighbourhood of a point, every real number. It refuses with a sentence if something in the body asks for a single number. A condition on `x` that was undecided splits the body into cases, which become one `Piecewise`. A condition that a rewrite needs is proved from the range, or it fails at isolated points only and an integral does not see them (`scattered`), or there is no answer.
- **A condition on such a name never reaches the screen**, because nobody could check it. An entry with `.covers()` refuses an answer that would still have one.
- **The body is held** (`HOLD_ALL` or `HOLD_FIRST`), so that the function sees it before it has been evaluated without knowing about the range. A function in front and the one behind it have to hold the same arguments; the registry refuses the table otherwise.
- A name that has a value outside gets another name inside: `x = 5; Integrate[x^2, {x, 0, 1}]` is `1/3`. Where the answer speaks about the name, as `D[x^2, x]` does, there is a refusal.

**Undefined and not covered are two things.** `cx.need(p)`: where `p` fails there is no value, and the call is `Indeterminate`. `cx.covers(p)` (`Why::Formula`): the formula was found for `p`, and elsewhere there may be a value that it does not give. `Sum[k, {k, 3, n}] /. n -> 1` is 0, but the formula holds from `n = 2` on, so this is a refusal that says so.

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
| `NoClaim` | A refusal, or the question handed back, whatever kind of function it asks for: `Range[x]`, `1/x == 0`, `Assuming[x >= 0, x > 0]`, `Sqrt[7]`. Also what is said about the words of a call that nobody has a function for (`Basis::Nothing`): `Length[Quartiles[{1, 2, 3}]]` is `1`, with a note that there is no function `Quartiles`. |

**What a screen shows.** The command line, the page and the notebook give each condition once and leave out one that another implies (`a != 0` beside `a > 0`). A script (`quod --file`) prints values on the output, and beside them, on the error stream, conditions and every grade other than proved and exact, so that the output can go on to another program and nothing is lost:

```
$ cat a.m
g[x_] := 1/x; g[x]*x
$ quod --file a.m
1
  valid when  x != 0
```

**Steps** are only made after `Kernel::explain(true)`; `cx.explains()` tells a function whether anyone will read them.

### Sessions: files, the clock, chance

**The kernel has no access to anything outside.** Whoever makes one lends it what it may use, by implementing `Outside`; each method refuses unless it is written:

```rust
pub trait Outside: Send + Sync {
    fn seconds(&self) -> Option<f64> { None }                    // Timing, AbsoluteTiming, TimeConstrained
    fn read(&self, name: &str) -> Result<String, String> { .. }  // Get, Needs
    fn seed(&self) -> Option<u64> { None }                       // where random numbers begin
    fn now(&self) -> Option<i64> { None }                        // the time that the record of a file names
    fn reach(&self, w: &Wish) -> Result<Got, String> { .. }      // read, write, replace, append, list, remove, make a folder, fetch
}
kernel.lend_outside(Arc::new(host));
```

`quod` at the terminal reads files below the present folder and packages beside the script; `--allow-read <folder>` opens more. It writes, renames and deletes only below a folder that was given with `--allow-write <folder>`. The web page reads the files that somebody chose there. Lines given with `--batch` and tests get nothing: `Get` says that files cannot be read here, `Timing` that there is no clock. Areas reach files only through `reach` ([AREAS.md](AREAS.md)), and every file that was read is a source in the record.

- **Random numbers** come from our own generator (xoshiro256**, started with splitmix64) and always from a seed. An input that used one says which seed its numbers follow from; after `SeedRandom[seed]` the same input gives the same answer, and the record keeps the seed. Without a host every session begins with the same seed. They are not for passwords or keys. The grade is *checked*, because nothing exact can be said about a number that was drawn.
- **`Sow` and `Reap`**, `TimeConstrained`, `MemoryConstrained` and `Quiet` go through definitions like `Catch`. What stopped inside `TimeConstrained` leaves no value behind that depended on the time, and the answer is no better than *checked*.
- **Contexts.** A name is looked up in `$ContextPath` when a statement is read. `BeginPackage`, `Begin` and their ends work as documented for Mathematica. A package read with `Needs` runs once, statement by statement (`quod_expr::program` finds where each one ends), and an error says in which statement.
- **`Message[f::tag, ...]`** adds a note with the text of `f::tag`, or of `General::tag` where `f` has none; `Off`, `On` and `Quiet` silence it, `Check` hears it, also for named messages only, and `$MessageList` holds what the statement has sent so far. `$Failed`, `Missing` and `Failure` are ordinary values; `Enclose` and `Confirm` pass a failure up.
- **Leaving early.** `Throw`, `Abort`, `Goto`, `Return` and the end of a time limit go through the same frames. `CheckAbort` catches an abort, `AbortProtect` holds it back, and `WithCleanup` runs its last argument in every case, also after a refusal. A refusal is not an abort: no program can catch a spent budget.
- **Scripts.** `quod --file` runs each line that ends an expression as a statement of its own, like `Get`, and an error names the line. `$ScriptCommandLine` and `$InputFileName` are set, and `Exit[n]` gives the code.
- **Tests in the language.** `VerificationTest[input, wanted, messages]` gives a `TestResultObject`; `TestReport` runs a list of them or a file. A test that is refused counts as failed with the text of the refusal, and does not stop the others.
- **`ParallelTable` and its relatives** give what the plain functions give, one after the other: there is one kernel.
- **A function that is not known** stands for itself, and the answer says so, also when only a part of it is taken: `Blorp[3][[1]]` is `3` with the note that `Blorp` is not known, and a suggestion if a known name is close.

### Lists, strings, associations and matrices

The folder `data/` holds 303 names. What to know before adding one:

- **An assignment to a part changes the list where it is**, if nobody else holds it: `l[[i]] = v`, `as[k] = v`, `AppendTo`, and also `l = Append[l, x]` and `s = s <> t` (`language/eval/update.rs`). The variable gives its value up for the moment of the change, so a loop over n elements takes time in proportion to n. If something else still holds the list, it is copied first, and `m = l; l[[1]] = 5` leaves `m` alone.
- **Associations are persistent trees** beside the order of insertion (`quod-expr/src/assoc.rs`). An assignment copies one path, also when the old value is still held.
- **Each element keeps its own conditions.** `{x/x, 2}[[2]]` is `2` without a condition; `Total[{x/x, 1}]` is `2`, valid when `x != 0`. A function that moves elements uses `pick`, `list` or `rebuilt`, which move their conditions with them. One that decides something from the elements (`Sort`, `Union`, `Select`) states what the decision rests on, for the result as a whole.
- **A test that is neither true nor false counts as not true, and the answer says so**: `Select[{1, x, 3}, # > 2 &]` is `{3}`, taking `!x > 2`. An order that cannot be found (`Sort[{x, 1}, Greater]`) is refused, because leaving the elements where they are would look sorted.
- **What is not a list yet stays a question**: `Reverse[x]`, `Join[{1}, x]`, `Max[x, 1]`. So does a function of a call that has no answer: `Length[Solve[eq, x]]` for an equation that nobody can solve. A call without an answer may stand for anything. Only a call of a `NUMERIC` function (a formula) and of one marked `FORM` (a relation, a quantity: data that has rules) has parts of its own.
- **Matrices of machine numbers stay blocks of numbers** from one function to the next (`data/machine.rs`, over `quod-numeric`): products, determinants, inverses, systems, least squares, eigenvalues and eigenvectors, singular values, QR, LU and Cholesky, `MatrixExp`, rank, norms. Exact matrices have methods of their own beside them (`data/matrix.rs`). A result that is 0 only because machine numbers cannot hold it is refused, and a matrix that cannot be told from a singular one has no inverse.
- **Patterns for text** become a regular expression of our own (`data/regex.rs`). It follows all possibilities at once and never goes back, so a pattern takes time in proportion to text times pattern, unless it refers back to a group (`x_ ~~ x_`). It chooses the match that Perl would choose.

### Forms and assumptions

**One normal form.** Sums, products and powers are brought into one form as they are made (`arithmetic/arith.rs`): roots of numbers without square factors, `Log` of numbers without powers, sines and cosines at multiples of Pi/12, Pi/10 and Pi/8 where they have short values, whole turns taken off. What two parts have in common is only put together where it is true for all complex values, or the condition is stated.

**Arguments are counted before a function looks at them**, also before a listable function goes over a list: `Sin[2, {}]` is a mistake and not `{}`. What an option or one more argument does stands in the first sentence that `?name` shows. The calls with more arguments, options and operators that are tested are `tests/semantics/forms.tsv`.

**Roots by number.** `Root[f, k]` is a constant like `Pi`: `arithmetic/roots.rs` puts a disc with exactly one root in it around each root, so that the order, every digit, `<` and `Floor` are certain. Two pairs of roots with the same real part have an order only where the polynomial is even or odd; otherwise nothing is said.

**What follows from equations.** `Simplify[e, x + y == 5 && x y == 6]` divides `e` by a Groebner basis of what is 0 and keeps the shorter form (`arithmetic/given.rs`). The signs of a symmetric matrix (`PositiveDefiniteMatrixQ` and its relatives) come from exact elimination; where names or roots are in it, from the leading minors that `cx.decide` can tell from 0; for machine numbers the bridge is asked.

**Rewriting on request.** `Expand`, `Factor`, `Together`, `Apart` and the rest work on `quod-poly`; `TrigExpand`, `TrigToExp`, `PowerExpand` and their like are in `arithmetic/transform.rs`. `Simplify` and `FullSimplify` (`arithmetic/simplify.rs`) are a search: each entry of `WAYS` proposes a form, the shortest are tried again, and `ComplexityFunction` or `cost` measures. A result has to be proved equal by `quod-check`, or agree to many digits at random points where the assumptions hold (*checked*); otherwise the formula stays as it is. To teach it something, add a line to `WAYS`.

**What a formula looks like** is right only where its coefficients are not 0. `Exponent[a x^2 + x, x]` is `2`, valid when `a != 0`, and `CoefficientList`, `PolynomialQuotient` and `PolynomialGCD` say the same of theirs.

**Comparing.** `==` and `!=` are not decided by variables being real by default: `x^2 + 1 == 0` stays an equation, and `Solve` finds `I` and `-I`. An order does say that it takes them for real: `x > x - 1` is `True`, taking `x` real. **A number with digits, typed or computed, is compared as far as its digits go**, whichever reader read it: `Pi == 3.141592653589793` is `True` and `Pi == 3.14` is `False`, both *checked* and never *exact*.

**Assumptions.** `cx.decide(p)` asks `assume/facts.rs`: what was stated, the range of every part of a formula, whole and even numbers, remainders, sums of squares, and linear combinations of the inequalities that were stated. It answers `Some(true)`, `Some(false)` or `None`, and what it used becomes a condition of the result. An answer that depends on names is built as a `Piecewise` and returned with `Out::Eval`: its cases are decided then, or when the names get values (`SolveLinear` in `tests/package.rs`). `cx.case(e, given)` computes one case under its own condition. Mark a function with `CASES` if the cases of its result cover those of its argument.

`cx.trial(units, f)` tries something that may be given up: what was looked at on the way counts only if the result is taken.

### What the kernel does not do

- There are 781 names: 261 of the language, 308 for data, 199 for arithmetic and algebra, 13 for assumptions. 137 of them have no rule and stand for themselves (`Rule`, `Blank`, ...). By themselves the packages of the kernel integrate polynomials only and cannot differentiate, take limits or solve equations; the [bridge](#the-bridge) does that.
- `$Assumptions` can be set and cleared like a variable, but not inside `Block` and not with `AppendTo`; `Assuming` is there for that.
- The attribute `Stub` is refused, because nothing would come of it; `Constant`, `ReadProtected` and `Temporary` are kept and change nothing yet. No built-in function sends a message: it refuses or adds a note.
- `SetDirectory` knows folders below the one where the program was started and no others; `Trace` shows what the arguments and the user's own rules do, and what a function such as `Table` does inside is one step; `Method -> ...` is accepted with a note that the way is chosen by itself. Packages from a server (`PacletInstall`, `ResourceFunction`) are not there. `Format` rules count where text is made, and nested styles are not kept.
- Lists are never compiled. The determinant and inverse of a matrix with names in it are written out up to 5040 terms. Eigenvalues of exact matrices come from the bridge; of machine numbers the kernel finds them. `SingularValueDecomposition` needs machine numbers, and `MatrixExp` of an exact matrix is there for two rows, for diagonal matrices and for those with a power that is 0. There are no sparse matrices, no generalised eigenvalues and no `SchurDecomposition`. `Compile` makes a function on machine numbers that is not faster than others. `VectorAngle` and `Projection` are not written.
- Patterns for text test with `LetterQ`, `DigitQ`, `UpperCaseQ` and `LowerCaseQ`; other tests and conditions are refused. Regular expressions agree with those of Python's `re` (`tests/regex.tsv` holds 400 random ones with the answers of Python); looking behind needs a pattern of one length, as there. Conditional groups and `\p{...}` are not there.
- Definitions, compiled numerics and conversion to polynomials are written with functions that call themselves. They refuse input nested deeper than 2000 levels. Values may be nested much deeper.
- A built-in cannot show progress or a preview, and asks for its values one after the other. Each can be added to `Cx` later without changing a function that exists.

### Known gaps

Found by attacking this code, and left for the package named. Most of them refuse, leave a question as it is, or say too much. **These can mislead**, because an answer is right for the question as typed and nothing says that it may change when a name gets a value: names that later become lists, repeated and typed patterns, `===` between names, numbers against sums and calls with names in rules and searches, the degree and the coefficients of a polynomial whose leading coefficient is a name, the fourth argument of `If`. **These can be wrong**: anything that asks whether `I` is a complex number.

| Gap | For |
|---|---|
| Whether a call is looked at once more when a later argument changed what an earlier one means is not settled: `c + (c := 5)` uses the new value, `If[c > (c := 2), 5] + 2` keeps `c` as it was written | 2 |
| `If[u > 0, Throw[1], Throw[2]]; 5` in a `Catch` is `5`, taking both `u > 0` and `!u > 0`. That can never hold, so it says too much, not too little. | 6 |
| Powers with an enormous result, such as `10^(10^9)`, are refused. | 5 |
| Repeated and typed patterns ask how an expression is written, as in Mathematica (known from its documentation). `d[x_, x_]` does not match `d[u, v]`, and `x_Integer` does not match `u`, without a condition, although `u` and `v` may become equal or whole numbers later. The same goes for `===`. | 3, 6 |
| Numbers in patterns are compared with names only, also inside lists and calls: `MatchQ[{u}, {4}]` is `False`, taking `u != 4`. With `f[0] = 1; f[x_] := 2 x`, `f[u + 1]` is `2 (u + 1)` without a condition, and so is a symbol, text or call in a pattern against a name (`f[a] = 1; f[u]`). Searching and replacing do the same: `Cases[{u + 1}, 1]` is `{}` without a condition. | 3, 6 |
| A typed pattern asks how a name in a list is written: `Cases[{u}, _Integer]` and `Count[{u}, _List]` leave `u` out without a condition; `Select[{u}, ListQ]` states one. | 3, 6 |
| `PolynomialGCD` states a condition for names that only some of the polynomials have. Where all have the same names, nothing says which of them is a parameter: the divisor of `x - a` and `x + a` is `1` without a condition, and for `a = 0` it is `x`. `Factor`, `Variables` and `PolynomialQ` describe the formula as it stands as well. | 5 |
| `I` has no form as a name of its own: `Hold[2 + 3 I]` already holds the number, where Mathematica holds a sum with the symbol `I` in it (reasoned). | 3 |
| The answer to a question with a condition that turned out not to hold is `Indeterminate`, with a note, and not worked out again (the command line and the page say that it says nothing about this case): after `r = MemberQ[{u}, 0]; u = 0`, `r` is not `True`. | 6 |
| The solver of `quod-engine` does some work without charging, so it can run past the ten seconds: `Solve[Nest[Sin[#] + x &, x, 40] == 0, x]` ends after 12.7 s. In the browser, Stop ends it at once, because it ends the worker. The sums, derivatives and limits that used to do the same now stop in time. | 9 |
| A function that looks at an open `If` inside a list states the conditions of both branches: `{If[u>3,2,1]} === {2}` is `False`, `taking !u > 3, u > 3`. That can never hold, so it says too much, not too little. | 6 |
| A condition is read again with the values that names have when it is needed, also inside a `Block` or loop that gives them others. If a name got a value in between, the answer may be `Indeterminate` where a value was right. | 6 |
| A `/;` test that assigns something is evaluated again when the answer is used later. `x > a && Module[...]` with an assignment inside states a condition that was not needed. | 6 |
| `If[test, a, b, c]` gives `c` when the test is undecided, as in Mathematica. That is a statement about the question as typed, like `===`. It does not stay true when a number is put in, and no condition says so. | 6 |
| `Block[{t}, ...]` where `t` is a parameter that received something other than a name is refused | 2 |
| An undecided `If` in a `Block` that defines functions makes the whole result depend on its test | 6 |
| Three kinds of expression do not read back as printed, all of them raw trees that evaluation never returns; machine infinities print as `Infinity` | 4 |
| `quod-work` keeps a budget of its own per thread. The full list is [above](#numbers-and-the-meter). | M8 |
| `D[x!, x]` and `D[x -> x^2, x]` stay as they are. | 9, 12 |
| Integrals and sums with a case that depends on a second name are answered where the test is linear in the variable: `Integrate[If[y < x, 1, 0], {x, 0, 1}, {y, 0, 1}]`, `Sum[If[k > m, 1, 0], {k, 1, n}]`. Others stay, such as `Integrate[If[x^2 < a, 1, 0], {x, 0, 1}]`, and so does a symbolic product with cases. | 9 |
| A condition such as `Log[x] + x != 0` under an integral is not proved to fail at isolated points only, because of the branches of the logarithm, and there is no answer. | 6, 9 |
| Names stand for real numbers in an order, a root or a conjugate where nothing else is said. The answer says so each time. See [known risks](#known-risks). | 6 |
| `N` of a sum without a closed form stays, as in `N[Sum[1/k^3, {k, 1, Infinity}]]`. | 9 |
| Integrals with a name in the limits or the formula are answered for sums of `x^p E^(-a x)`, `x^p E^(-a x^2)`, powers and rational functions over a half line or the whole one, with the condition for which they exist. A sine or cosine times a rational function over the whole line, or an even one over half of it, is answered by residues. Others stay: `Integrate[Cos[x]/(x - I), {x, -Infinity, Infinity}]`. | 9 |
| `SeriesCoefficient` reaches the 60th power, and the 2000th for a quotient of two polynomials; further out it refuses. `Series` stops at the 60th power and says so with its `O[x^61]`. A general `n` has no answer. | 9 |
| `Factor` with `Extension` works for one variable, or two of the same degree in each term, and for roots of rational numbers; `Probability` for events that are intervals, or for distributions with few values. `x == ProductLog[a]` is not found by `Solve[x E^x == a, x]`. | 9 |
| `Resolve` and `Reduce` with quantifiers speak about real numbers, or whole numbers in one variable, and not about complex ones. | 12 |
| An `InterpolatingFunction` has no value outside of its range, where Mathematica extrapolates with a message (from memory). | 12 |
| Elements are compared as they are written: `DeleteDuplicates[{x, 1}]` and `Counts[{x, 1}]` treat `x` and `1` as different without a condition, as `===` does. The same goes for keys: `<\|a -> 1\|>[b]` is `Missing["KeyAbsent", b]`. | 6 |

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
| 8 | Nothing remembered is out of date | change counters, never remembering conditional rules | same test, and the staleness cases in `tests/semantics` |
| 9 | No name is captured, no local variable dies while it is used | slots, renaming in `lower::close`, `Kernel::escape`, serial numbers that no two kernels share | `nothing_is_captured`, `variables_live_as_long_as_they_are_used`, `variables_of_other_sessions` |
| 10 | Depth and sharing are a budget, never a crash | explicit stacks, stated limits | `deep_and_wide`, `depth_and_sharing_are_no_danger`; `deep_values_of_every_kind_can_be_dropped_and_compared`, `ordering_does_not_depend_on_the_native_stack` in `quod-expr` |
| 11 | After a refusal the kernel is as good as before, and an abandoned loop leaves nothing behind | `Kernel::unwind` | `budgets`, `abandoned_rounds_leave_nothing_behind` |
| 12 | Nothing computed while the budget ran out is shown | `Kernel::answer` asks the meter, algorithms over a `Ring` ask it themselves | `budgets`, `a_stopped_ring_operation_is_never_an_answer` in `quod-poly`, `running_out_never_makes_a_ball_wrong` in `quod-num` |
| 13 | A file is not evidence | `Saved` has no grade and no way to a `Proof` | `records_are_kept_but_not_believed` |
| 14 | A file written once is readable forever | names instead of numbers, frozen files | `frozen_v1`, `damage_is_noticed` in `quod-expr` |
| 15 | How a value is stored never shows | facts are those of the ordinary expression | `storage_does_not_show_inside`, `order_is_an_order` in `quod-expr` |
| 16 | A ball or interval contains the true value | outward rounding | `tests/enclosures.rs` in `quod-num` |
| 17 | Sessions are independent, and nothing depends on what a thread did before | no global state but the table of names | `forks_are_independent`, `no_second_kernel_and_no_hidden_state` |
| 18 | A program ends within about a second of its time. Holds for the kernel's own functions and the packages on `quod-sums`, `quod-reals` and `quod-numeric`; not for all searches of `quod-engine` ([gaps](#known-gaps)) | every loop, copy and long number charges the meter; the meter looks at the clock | `tests/limits.rs`, which runs every function of the kernel's table on something large; `the_limits_of_a_question_hold_for_all_packages` in `quod-bridge`; `short_computations_do_not_put_off_the_clock` in `quod-num` |
| 19 | A machine 0 is a true 0, also in sums of products, determinants, variances, covariances and integrals | `Numeric::real`, `quod_code::nonzero`, confirmation with `ball`, `data/machine.rs` | `zero_means_zero`, the `small_` cases in `data.tsv` |
| 20 | Compiled and interpreted evaluation agree exactly | **Designed**, with the bytecode | - |
| 21 | Matching finds what a search through all possibilities finds, in the same order | `pat.rs` | `tests/patterns.rs`: 8,000 random patterns against the matcher in `tests/matcher/`, which is written to be read and not to be fast; `ReplaceList` compares every way |
| 22 | Slots, remembered values, ordered definitions and prepared rules change nothing but the time | - | `tests/reference.rs`: random programs against a small evaluator that remembers nothing |
| 23 | Lists, strings and dictionaries behave as plain ones do | - | `tests/semantics/random.tsv`: 1500 random calls with the answers of Python; `scripts/random-data.py` makes as many more as wanted |
| 24 | A call with senseless arguments is answered or refused | arguments are checked before use | `any_call_answers_or_refuses`: 20,000 random calls of every function |
| 25 | `decide` says `True` or `False` only where that holds at every point its assumptions allow, and names all of these | `Look::rely` in `assume/facts.rs` | `tests/decide.rs`: 20,000 random questions, up to 50 points each |
| 26 | A condition on a name that runs over a range is settled over the whole range, or there is no answer | `Cx::over`, `.covers()`, `Registry::backed` | `tests/ranges.tsv` in `quod-bridge`: 103 questions with numbers from Python, SymPy and mpmath |

The weak point, stated plainly: a function added with `.run` is trusted to state its conditions. The types cannot check that. `tests/points.rs` and `tests/programs.rs` find common mistakes; they do not find a branch cut that nobody samples. **Add your function to the generator of one of them.**

### The semantic cases

The files in `crates/quod-kernel/tests/semantics/`, one for each folder of the kernel, `values.tsv` for numbers and formulas, `random.tsv`, `session.tsv` for contexts, packages, random numbers and `Reap`, `sympy.tsv` with answers of SymPy, mpmath and Python, `wolfram.tsv` with cases on definitions, patterns and control taken from the documentation of the Wolfram Language, and `tutorial.tsv` with small programs of the kind that tutorials have, hold 4659 small programs with the answers that language gives. All but one pass (`dfun`: the derivative of a function defined by cases); a case that does not names the work package it waits for. The test fails when a passing case breaks, *and* when a waiting case starts to pass and is still marked as waiting, so the list cannot go stale. When your work makes one pass, empty its second field. Add a line for every wrong answer you find.

```
python3 scripts/random-data.py 100000 7 > $PWD/target/cases.tsv
QUOD_CASES=$PWD/target/cases.tsv cargo test -p quod-kernel --test semantics
python3 scripts/sympy-cases.py > crates/quod-kernel/tests/semantics/sympy.tsv      # needs SymPy
python3 scripts/mpmath-cases.py > crates/quod-bridge/tests/packages.tsv            # needs mpmath
```

**The trust gate** (`tests/trust`) asks the kernel, with everything the bridge puts behind it, questions whose answers are known. The rules are explained in `tests/trust/harness.rs`. `proved` also accepts *exact* and *certified*, because the kernel does not call plain arithmetic proved. A question that needs nearly all of its ten seconds may be answered in one run and declined in the next on a busy machine, so the number of declined questions can differ by one or two; a wrong answer is never excused by that.

### Where Quod differs from Mathematica on purpose

What Mathematica does is taken from its documentation, or worked out from it by reasoning; none was at hand to try.

| Input | Mathematica | Quod's kernel | Why |
|---|---|---|---|
| `x/x` | `1` | `1`, valid when `x != 0` | never claim too much |
| `x^a x^b` | `x^(a+b)` | the same, valid when `x != 0` or both exponents are positive | `0^2 0^(-1)` has no value and `0^1` has |
| `f[x_] := 1 /; x > 3; EvenQ[f[u]]` | `False` | `False`, taking `u <= 3`; `f[u]` alone is `f[u]` in both | true only as long as nothing is known about `u` |
| `f[0] = 1; f[x_] := 2 x; f[u]` | `2 u` | `2 u`, taking `u != 0` | `f[0]` is 1 and not 0 |
| `Exp[-1000.] == 0` | a message that the number is too small, and an answer (reasoned; versions may differ) | a refusal that suggests exact digits | a machine number cannot hold it, and 0 would be wrong |
| `Throw[5]` without `Catch` | a message, and `Hold[Throw[5]]` | a refusal that says where `Catch` belongs | the program did not end as meant |
| `Fold[f, 0, 5]`, `Nest[f, x, -1]` | a message, and the call | a refusal | 5 is not an empty list |
| `Table[If[u > 1, j, 0], {j, 2}]` | `{If[u > 1, j, 0], If[u > 1, j, 0]}` | `{If[u > 1, 1, 0], If[u > 1, 2, 0]}` | `j` means nothing outside the loop |
| `f[y_] = y/y; f[0]` | `1` | `Indeterminate`, with a note | `0/0` has no value |
| `Switch[u, 1, a, _, b]` | `b` | `b`, taking `u != 1` | the same as for definitions |
| `Count[x, _]`, `MemberQ[x, 1]`, `Cases[x, _]` with a name `x` | `0`, `False`, `{}` (reasoned) | stay as they are, and so does `Length[Cases[x, _]]` | `x` may become a list |
| `Length[If[u > 1, {1}, {}]]` | `3` (reasoned) | stays as it is | it is not about the `If` but about what comes of it |
| `Check[1/0, r]` | `r`, and a message | `r` | `1/0` is `ComplexInfinity` without a message, and `Check` hears of it |
| `ToString[1 + x]` | `"1 + x"` | `"x + 1"` | formulas are written with the highest power first everywhere |
| `Pi = 3`, `Protect[p]; p = 3`, `Block[{Print = f}, ...]` | a message, and the program goes on; built-in functions can be replaced in `Block` | a refusal | the program would go on with something else than was written |
| `$VersionNumber` | the version | `13.`, the version whose language is followed; `$Version` says Quod | packages compare it with what they need |
| `Return[v]` | leaves the nearest construct; which one that is depends on details (documented for `Do`, `Module` and others with a second argument) | leaves the definition or function | one rule that can be remembered |
| `Table[i, {i, n}]` | a message, and the call | a refusal | the number of steps is not known |
| `f[x_] := x - x; a = f[y]; y = {1, 2}; a` | `{0, 0}` or `0`, depending on when `a` was computed | `Indeterminate`, with a note that `y` was taken for a number | what was said about a number need not hold for a list |
| `Log[10000]`, `Log[1/3]` | as typed (reasoned) | `4 Log[10]`, `-Log[3]` | one normal form, so that equal logarithms cancel |
| `Arg[0]` | `0` | a refusal | 0 has no angle |
| `x > x - 1` | as typed (reasoned) | `True`, taking `x` real | true for every real number, and `I` has no place in an order |
| `x + 1 == x` | as typed or `False` (reasoned) | `False`; `Indeterminate` once `x` is `Infinity` | names stand for numbers, and infinity is none |
| `Exponent[a x^2 + x, x]`, `CoefficientList`, `PolynomialGCD[x^2 - a^2, x - 1]` | `2`, a list, `1` | the same, valid when the coefficient or `1 - a^2` is not 0 | it is the degree only then |
| `MemberQ[{u}, 0]`, `{u, 1} /. {0 -> 5}`, `Replace[u, {0 -> 1, _ -> 2}]` | `False`, `{u, 1}`, `2` | the same, taking `u != 0` | the same as for definitions |
| `Pi == 3.141592653589793` | `True` | `True`, graded *checked* | the digits agree, and there are no others to compare |
| `RandomInteger[10]` | a number | a number, with the seed that gives it again | an answer can be checked by somebody else |
| `Get`, `Needs`, `Timing` | always there | only where the host lends files and a clock | a question from a web page must not read files |
| `Timing[e]` | processor time | the time of the clock, no better than *checked* | a host lends one clock |
| `Reap[Sow[1]; e, patt]` where a tag fits no pattern | goes to the next `Reap` around it (reasoned) | the same | |
| `Variance[{a, b}]`, `Covariance`, `Correlation` | formulas with `Conjugate` | the same without it, taking the names real | as for `Sqrt[x^2]` |
| `Integrate[Exp[-a x], {x, 0, Infinity}]` | `ConditionalExpression[1/a, Re[a] > 0]` | `1/a`, valid when `a > 0` | conditions stand beside the value |
| `Compile[{x}, x^2][3]` | `9.`, by a compiled program | `9.`, worked out like any other function on machine numbers | it would only be faster |
| `Conjugate[x]` | `Conjugate[x]` | `x`, taking `x` real | as for `Sqrt[x^2]` |
| `Simplify` finds a shorter form that cannot be checked | the shorter form | the form as typed, with a note | an answer may be refused, never wrong |
| `Simplify[Log[x] + Log[y]]` and other steps that hold for some numbers only | as typed | as typed; with `x > 0 && y > 0` it is `Log[x y]` in both | |
| `PowerExpand[Sqrt[x^2]]` | `x`, without a word | `x`, valid when `x >= 0` | the conditions are what `PowerExpand` assumes |
| `Sqrt[x^2]` | `Sqrt[x^2]` | `Abs[x]`, taking `x` real | variables are real unless said otherwise, and the answer says so |
| `{1, 2}[[5]]`, `First[{}]`, `Take[{1, 2}, 5]`, `StringTake["abc", 5]` | a message, and the call | a refusal that says how many there are | the program did not get what it asked for |
| `ToString[1/3 + 0.1]` | a text with 6 digits | all digits, as they are shown elsewhere | nothing is lost on the way to a text and back |
| `Inverse[{{a, b}, {c, d}}]`, `LinearSolve[{{a}}, {b}]` | the general answer | the same, valid when the determinant is not 0 | there is no inverse otherwise |
| `Sort[{x, 1}, Greater]` | some order (reasoned) | a refusal | it is not known which is greater |
| `10.^-400`, too small for a machine number | a big number | a refusal that suggests exact digits | nothing small may be taken for 0 |
| messages | beside the output | notes and refusals in the record | nothing important in passing |

## Where things are in the kernel

| Folder of `quod-kernel/src` | Holds | Cases |
|---|---|---|
| `language/` | the evaluator (`eval.rs`, `eval/`), definitions (`defs`, `order`, `lower`), patterns (`pat`), searching and replacing (`search`), scoping, control, contexts, files and messages (`session`), names, failures and settings (`more`), tests written in the language (`checks`), random numbers (`random`) | `tests/semantics/language.tsv`, `wolfram.tsv`, `session.tsv`, `tutorial.tsv` |
| `data/` | parts (`part`), lists, order, associations, functional programming (`func`), sums (`numbers`), statistics (`stats`), statements (`logic`), bits (`bits`), sequences (`seq`), matrices, strings and their patterns (`regex`) | `data.tsv`, `random.tsv`, `sympy.tsv` |
| `arithmetic/` | the normal form (`arith`), values with certain digits (`digits`), digits and precision (`precision`), whole numbers (`integers`), named numbers and partitions (`counting`), classical polynomials (`classical`), polynomials (`poly`), simplification | `arithmetic.tsv`, `values.tsv` |
| `assume/` | assumptions, `decide` | `assume.tsv` |
| beside them | what all four use: `prov`, `cx`, `registry`, `record` | |

Each folder has one `Package` constant with its functions, and `PACKAGES` in `lib.rs` is the only list of them. Work on one folder should not need a change in another. A change to the four shared files is a change to the interface: make it alone, and first.

## The bridge

`quod_bridge::registry(more)` makes the table for the whole program: the kernel's packages, then `more`, and *behind* them the functions of `quod-engine` and the feature crates (`Registry::backed`). A function behind another of the same name is asked only when the one in front has nothing to say or does not take that number of arguments. So a function that is added to the kernel replaces the one behind it without a change here, and it may start with the cases it knows. Six do: `Integrate`, `Sum`, `Product`, `Normal`, `Gamma` and `Factorial`. When a function of the kernel covers everything that the one behind it did, its row in the bridge is deleted.

- The searches of the engine (`searches.rs`) get arguments that are values already, and never evaluate anything themselves. `names.rs` lists the names the engine can do something with, so that a call that was left standing is told from an answer.
- A proof becomes `Found::Proved`, and only for the claim that `claims.rs` lists for that function. Anything else keeps its basis: `Sampled` for a numerical test, `Unchecked` without one. A contradicted answer is refused. Conditions are expressions.
- A list of solutions is `Proved` if the checker accepted that each is one *and* that there are no others. The equation is the one that was typed: `Solve[x^3/x == 0, x]` has no solution. A solution that contradicts a condition goes, and one for which that is open carries it. `tests/solutions.tsv` holds what is shown, the grade and the conditions; add a line for every wrong answer you find.
- **A number may be 0 without looking like it**: `Sqrt[3 + 2 Sqrt[2]] - 1 - Sqrt[2]`. `digits::vanishes` asks the checker about sums of constants that are 0 to many digits, and `plus`, the circular functions, elimination and the polynomials rely on it. Never divide by a constant that is only not *known* to be 0.
- The closed form of a sum states from where on it holds. It is proved by induction, starting at the empty sum if the formula is right there: `Sum[k, {k, 1, n}]` is valid when `n >= 0` and `n` is a whole number.
- **Products** (`products.rs`): linear factors become factorials or quotients of `Gamma`, powers are added up by `Sum`. The formula is *certified* if the first factor is right and each factor more takes it to the next, by the checker, and otherwise compared with products that were multiplied out. An endless product whose factors go to a number other than 1 is 0 or grows without bound.
- An index that starts at 1/2 or stops at Pi goes up in steps of 1 while it is not above the end. A sum from minus to plus infinity is two sums, and both have to have a value.
- `NSolve` gives the solutions of `Solve` as decimals. They are looked at before they are rounded, and rounding leaves them *checked* at best.
- `Sum`, `Product`, `Integrate`, `NIntegrate`, `Limit`, `Series`, `D`, `Solve`, `Plot` and the like take their body as it was typed and work it out with `cx.at_once`. `tests/ranges.tsv` holds what is asked about names that run over a range; add a line for every wrong answer you find.
- The engine works on the kernel's meter, so budgets, the clock and the stop button reach it. Its `expand`, `plus`, `times`, `canon`, limits and solver charge as they go, and hand back what they have as soon as the budget is gone. `tests/bridge.rs` presses the button in the middle of hard questions and lets the clock run out in others.
- `quod-integrate` is asked first for integrals and `quod-check` differentiates what it finds. A definite integral from an antiderivative is `Certified`: that it is continuous in between comes from interval arithmetic, not from the checker.
- `quod-special` gives values in every kind of number, special values and derivatives.
- **`quod-sums`** (`sums.rs`): recurrences, generating functions, Laplace, Fourier and Z transforms and their inverses, Fourier series, convergence. Each answer is put to an independent test: a recurrence is run and compared, a transform is compared with its defining integral. What only passed that is *checked*, or *unverified* where there was no test.
- **`quod-reals`** (`reals.rs`): `Reduce` for inequalities, `Resolve`, `FindInstance`, `Minimize` and its relatives. Exact, by cylindrical decomposition. A witness or a counterexample is put into the statement again.
- **`quod-numeric`** (`decimals.rs`, `matrices.rs`): `FindRoot`, `FindMinimum`, `NMinimize`, `LinearProgramming`, `Fit`, `FindFit`, `Interpolation`, `NDSolve`, `Fourier`, and the decompositions of matrices. *Certified* only with a proven bound; otherwise *checked*, and the note says what was compared.
- **Integrals to infinity** with names in them (`improper.rs`) are matched against a short list of families, each with the condition for which it exists: `Integrate[Exp[-a x], {x, 0, Infinity}]` is `1/a`, valid when `a > 0`.
- **Integrals over the whole line and endless products** (`endless.rs`): residues of a rational function times a sine or cosine, and products of rational functions through `Gamma`. Every formula is compared with numbers: *checked* if that worked, *unverified* if not. A product that diverges is refused.
- **Cases, steps and mass in one point** (`pieces.rs`): an integral or a sum over a case is cut where the case changes, with `Min` and `Max` for the ends. `Floor` is integrated as the constant it is between two whole numbers, `DiracDelta` through the zeros of its argument.
- **Distributions** (`chance.rs`): one table with a row for each, which holds formulas for the density, the distribution function, mean and variance as text; everything else (`Quantile`, `Probability`, `Expectation`, `RandomVariate`) reads that table. An area for probability can take over a function by defining it in front of the bridge.
- **Fields and matrices** (`fields.rs`), **factors with roots** (`extension.rs`, by the norm).
- These crates have no budget of their own any more. They charge the kernel's meter, one unit for each operation of a formula and in advance for whole matrices, and stop when it stops.
- `reply.rs` turns a record into the lines that the command line and the trust gate show, and holds the limits of one question: ten seconds, a gigabyte and 3 billion units. `beside.rs` adds what is shown with an answer (working, a picture, related questions) and writes it all as JSON. Questions in words are read by `natural.rs` of the engine; the kernel evaluates the expression.

`tests/table.rs` checks the whole table, kernel and bridge, against itself: examples, derivatives against certain slopes, domains against where there are values, bounds against values, that no function that could be asked before the kernel is missing, and that no argument is ignored in silence. `tests/trust.rs` asks the trust gate of the kernel. `tests/packages.rs` compares the packages with mpmath, tries what they say about conditions, and gives each more to do than it can. `tests/oracle/compare.py` compares the program with SymPy.

## Adding a function to the kernel

`crates/quod-kernel/tests/package.rs` is a complete package that adds two functions from outside; the test runs it. In short:

```rust
pub const PACKAGE: Package = Package { name: "samples", version: "1", prelude: "", functions: &[
    Function::new("Harmonic", "Harmonic[n] is 1 + 1/2 + ... + 1/n").args(1, 1).run(Basis::Exact, harmonic).examples(&[("Harmonic[4]", "25/12")]),
    Function::new("PowerRule", "PowerRule[x^n, x] is an antiderivative").args(2, 2)
        .search(power_rule, |a, v, claim| *claim == Expr::fn2(sym::EQUAL, Expr::fn2(sym::D, v.clone(), a[1].clone()), a[0].clone()))
        .examples(&[("PowerRule[x^2, x]", "x^3/3")]),
]};
let kernel = Kernel::new(Registry::new(&[PACKAGE])?);
```

1. **Choose the kind.** `.run` is for definitions: what it returns is true because that is what the function means. Its first argument says what the results rest on; `Basis::Exact` is a claim that a reviewer has to agree with, and rigorous bounds are `Basis::Certified`. `.search` is for everything that looks for an answer. If you hesitate, it is a search.
2. **A search shows its find to the checker.** Return `Found::Proved(value, proof)` with a proof from `quod-check`, or `Found::Weak(value, basis)`. The second argument of `.search` says which claim would establish the answer; without a match, the proof is ignored and the answer is unverified. The kernel evaluates what was found, so it need not be in normal form. `Found::Again(question)` passes on another question that has the same answer by definition, such as `Assuming[p, Simplify[e]]` for `Simplify[e, p]`; it adds no doubt of its own. Where the arguments are undefined is added as a condition by the kernel; `.binds` names the variables that the answer does not speak about, such as the one of a definite integral. `.nearly` adds that finitely many values of them make no difference, and `.covers` that the answer has to hold for all of them.
3. **State conditions.** A bound variable must not appear in any of them. `cx.need(p)` when there is a value only where `p` holds, `cx.covers(p)` when your formula says nothing about the rest. If the function has a variable of its own, hold the body and evaluate it with `cx.at_once`. `cx.needs(from, kept)` when `from` disappears from the result: it collects where `from` was defined. `cx.under(v, conditions)` when they concern one element of a list only. `cx.machine()` when machine arithmetic was used, `cx.rests_on(basis)` for anything else that is weaker than the table says, `cx.source(..)` for data. `cx.incomplete()` when solutions may be missing.
4. **Return `Out::Same`** when you have nothing to say, and `cx.refuse(kind, sentence)` when the question cannot be answered. The sentence says what is wrong and what to do, without internal names. Never panic. Pass errors of `cx` on with `?`; to try something that may fail, use `cx.attempt`.
5. **Spend** in every loop, before the work, and for every argument list that is copied (`cx.spend(n)`; n log n if it is sorted). Numbers of any size need the `try_` functions. Ask whether an argument is an atom before you take its arguments: `5` has none, and is not an empty list.
6. **Set the table entry**: number of arguments, attributes, an example (each one is a test), `.domain` if the function is undefined somewhere, `.derivative` with one entry per argument, and `.numeric(&F)` with a `Numeric` for a function with numeric values, of any number of arguments. `.on_head` says what `F[data][x]` does when values of the function are functions. Slots `#`, `#2` stand for the arguments in both; a rule for another number of arguments is not used. `.whole_lists()` keeps a numeric function such as `Max` from being applied to the elements of a list one by one. `attr::STANDS` says that a call without an answer stands for something else, a list perhaps, and that the function leaves such calls among its arguments alone; `attr::FORM` that its own calls are data with parts; `attr::PARTS` that it looks at parts and is to see complex numbers as one. `attr::GENERIC` says that the function only moves its arguments and never looks at them; when in doubt leave it out, which at worst states a condition too many. `attr::ACTS` marks a function that changes definitions, prints or jumps: the kernel then knows that not running it is a decision. Raise `.revision` when an answer may change.
7. **Test**: an example, a refusal, a line in your file of `tests/semantics/`, the function in the generator of `tests/points.rs`, and a program in `tests/limits.rs` that gives it too much to do (the test names functions that have none).

Rules that are easier to write in the language go into the package's `prelude`. It runs once when the table is made, and its names are then protected. It must not contain a rule with `/;` or a pattern with a test: `Registry::new` refuses it. A rule like that can change its mind at any time, so the evaluator has to look again at every expression whose names share a bucket with it, and programs of users became slower with the square of their length.

New functions of the language go into the kernel or into a file of `quod-bridge`, and subjects into [areas](AREAS.md#where-a-new-thing-goes). `quod-engine` gets algorithms only, plain functions of their arguments that the bridge calls: it depends neither on the kernel nor on the bridge nor on anything that reads sentences, and a test holds that (`the_engine_knows_no_kernel_and_no_sentences`). [How it works](ARCHITECTURE.md#rules-for-contributors) has the rules for all of it.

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
| M5 | A bridge package offers every function of the old engine that the kernel lacks to the kernel. A verdict with a proof becomes `Found::Proved`, anything else is unchecked. The trust gate runs with both, and every difference is judged. | Built |
| M6 | The command line, then the web page, use `Kernel` and show `Record` | Built |
| M7 | Functions move from the engine into packages, one group at a time | Built. The language, lists, digits and whole numbers are the kernel's; calculus, equations, sums, products and numeric integration are plain functions in `searches.rs` and in the bridge |
| M8 | Duplicates go: one interval type, one polynomial type, one compiler of numerics, one meter | The meter is done for `quod-sums`, `quod-reals` and `quod-numeric`; the rest is designed |
| M9 | Notebooks store records and keep reading their old files | Built |
| M10 | The old evaluator, matcher and `Ball` are deleted | The evaluator and the matcher are. `Ball` in `quod-num` waits for M8, because `quod-engine/src/numeric` and `quod-reals` compute with it. The algorithms of the engine stay behind the bridge: they are the only code for what they do, and need no evaluator. Without the evaluator the first half of the page has 6.72 MB, 2.66 MB compressed, instead of 6.74 and 2.67, the other half 18.55 and 6.99 instead of 18.63 and 7.02 |

The functions of prime numbers and divisors (`Prime`, `NextPrime`, `Divisors`, `EulerPhi`, `PowerMod`, `Fibonacci`, `FactorInteger` and others) are functions of the kernel since (`arithmetic/primes.rs`), without a bridge, and so are the tests of whole numbers (`EvenQ`, `Divisible`, `CoprimeQ`) and `Normal`. What stands behind the bridge, and what it would take: `Solve`, `NSolve`, `Reduce`, `DSolve`, `Limit`, `Series`, `Integrate`, `NIntegrate` and `Sum` are searches that need no evaluator (`searches.rs` in front of `solve.rs`, `series.rs`, `ode.rs`, `integrate.rs`, `discrete.rs`). `Product` is `products.rs` and `endless.rs` in the bridge itself. What keeps them out of the kernel is the meter: they count in the budget of `quod_num::work` and not with `Cx`. `simplify.rs` serves those searches and is called directly by the studies of graphs and the working in `quod-work`, `numeric.rs` by pictures and samples: both wait for M8 and for these callers. The reader of questions (`natural.rs`), units and `answer.rs` are not evaluation. The bridge, the notebook and the trust gate read questions with them without `quod-ask`, so they stay where they are.

### Work packages

The numbers are those in the second field of the semantic cases.

| # | Package | Done when |
|---|---|---|
| 1 | Numbers | every ball function encloses the value at 100,000 random points; `N[e, digits]` prints only digits that are certain |
| 2 | Evaluator | attributes, up values, clearing; its cases pass; random programs agree with a small reference evaluator that remembers nothing. **Built** |
| 3 | Patterns | flat, orderless, optional and repeated patterns agree with brute force on 5,000 random patterns; every search spends. **Built** |
| 4 | Core language | lists, strings, control and associations, with conditions per element; assignment to parts in place. **Built** |
| 5 | Arithmetic and simplification (built) | every rewrite is in `every_form` or its neighbours in `tests/points.rs` |
| 6 | Assumptions, bound variables, answers by cases (built, but for the gaps above) | `tests/decide.rs`; `SolveLinear[a x == b, x]` in `tests/package.rs` gives cases |
| 7 | Polynomials (large products, gcd and factoring work on packed exponents; `Poly` itself is still a map) | gcd and factoring on `Sparse`; `Poly` becomes a wrapper |
| 8 | Compiled loops | same results as interpreted, conditions and refusals included |
| 9 | Table, bridge, self-test (built, but for the gaps above) | step M5; every table entry checks its examples, derivative and domain |
| 10 | Records and screens (built) | steps M6 and M9; damaged files give errors only |
| 11 | Leaves | quantities, measured values, algebraic numbers |
| 12-14 | Attaching the feature crates (`quod-special`, `quod-integrate`, `quod-sums`, `quod-reals` and `quod-numeric` are attached; their duplicates remain) | their own tests pass and their duplicates are gone |
| 15 | Keeping the gates | trust gate, semantic cases, speed, browser build on every merge |

## Speed

Processor time of the whole process, release build, on a shared four-core machine that was doing other work. Ratios are good to about 15 %, absolute numbers are not. "Before" and "now" are the program users have, before and after steps M1 and M2 (best of 4 runs). "Kernel, first" is the new evaluator before the packages for the language, data, arithmetic and assumptions, "kernel" the same with all of them; those two were measured in alternating runs (best of 7).

| Program | Before | Now | Kernel, first | Kernel |
|---|---|---|---|---|
| start and answer `1` | 3 ms | 3 ms | 1.3 ms | 1.9 ms |
| the single-line questions of the trust gate, one process each | 22.7 s | 20.8 s | 21.8 s with the bridge | 46.0 s with the bridge, 22.8 s for the old engine in the same run; see below |
| recursive `fib[25]` | 343 ms | 277 ms | 87 ms | 88 ms |
| 300 memoised values | 10 ms | 11 ms | 3 ms | 3 ms |
| 200,000 memoised values | | | 394 ms | 453 ms |
| 1000 stored values, 20,000 look-ups | 730 ms | 429 ms | 13 ms | 14 ms |
| Ackermann (2, 150) | 68 ms | 60 ms | 19 ms | 20 ms |
| 50,000 calls with `Module` | 339 ms | 280 ms | 78 ms | 75 ms |
| `Do` with 1,000,000 additions | 1,490 ms, 103 MB | 1,020 ms, 20 MB | 297 ms | 308 ms |
| `While` with 300,000 rounds | | | 816 ms | 379 ms |
| `Table` of 1,000,000 machine numbers | 1,120 ms, 110 MB | 677 ms, 35 MB | 496 ms, 72 MB | 381 ms, 66 MB |
| `Table[x^k + k x, {k, 50000}]` | | | 82 ms | 100 ms |
| make and sort 100,000 calls `h[n]` | 5,490 ms, 81 MB | 3,310 ms, 44 MB | no `Sort` (*) | 74 ms, 23 MB |
| replace in 50,000 calls | 160 ms | 106 ms | no patterns there | 64 ms |
| `Expand[(a+b+c+d)^20]` | 32 ms | 21 ms | no `Expand` | 6 ms |
| recursion 50,000 deep | refused | refused | 25 ms | 26 ms |

(*) This table used to say 36 ms here. That build does not have `Sort`, so the number was for another program.


What has no end is refused early: `FixedPoint` after 100,000 steps if nobody gave a number, and a product that would have more than 200,000 terms before it is multiplied out. With the bridge, the 1,378 trust questions now take 8 s, optimised for tests and in one process.

**The clock of a browser.** WebAssembly has none, so the page hands over its own when it starts the module, and `quod_num::work::set_clock` keeps it. An endless loop stops after 10.0 s in node 22 as it does at the terminal. The Stop button ends the worker.

**What the switch cost, and what of it is repaired.** "Before" is the last program without the kernel (M5), "switch" the first with it (M6), "now" the same with the repairs below. One machine, the three in turn, best of 12 runs or more, start of the program included:

| At the terminal, ms | before | switch | now |
|---|---|---|---|
| `2+2` | 3.0 | 11.3 | 7.5 |
| `ask 2+2` | 19.2 | 28.0 | 9.0 |
| `ask expand (a+b)^5` | 15.5 | 30.0 | 14.0 |
| `ask simplify (x^2-1)/(x-1)` | 20.6 | 35.7 | 22.3 |
| `ask plot sin x` | 148 | 157 | 20.2 |
| `ask sum of k^2 from k=1 to n` | 25.1 | 35.7 | 15.7 |
| `ask solve x+y=3, x-y=1` | 7.0 | 17.4 | 12.5 |
| `ask population of France` | 98 | 108 | 56 |

| In the browser's module (node 22), ms, median of 60 | before | switch | now |
|---|---|---|---|
| first answer after loading | 14.4 | 50.9 | 39.5 |
| first page after that | 66 | 65 | 39 |
| `expand (a+b)^5` | 4.3 | 15.2 | 9.1 |
| `simplify (x^2-1)/(x-1)` | 10.9 | 19.5 | 19.5 |
| `sum of k^2 from k=1 to n` | 7.1 | 12.1 | 7.5 |
| `plot sin x` | 15.4 | 16.7 | 16.6 |
| `solve x+y=3, x-y=1` | 4.4 | 4.9 | 4.9 |

What was wrong: every start parsed all signatures, wordings, laws and units, and unpacked all tables of facts; now each is read when a question comes to it. The simplifiers worked on the same part again for every form they tried, and factored the same polynomials again. A question about nothing in particular built the index of all cities in order to learn that it names none. The browser still pays for the table of functions, and the page of `simplify` for a second simplifier and a longer study of its graph; there no single cause is left.

`Integrate[Product[Sin[x/k]/(x/k), {k, 1, 13, 2}], {x, 0, Infinity}]` took 0.2 s before because it was refused; written out as a product, the old program needed 3.4 s. The switch answered it in 2.4 s, and `ask` in 4.7 s because it computed it twice; now both take 1.5 s. `Limit[Log[x]/x^(1/100), x -> Infinity]` takes 1.3 s in all three. `Solve[Nest[Sin[#] + x &, x, 40] == 0, x]` compared formulas of millions of parts after its ten seconds were over: it ended after 359 s before, 15.6 s with the switch, and 12.7 s now. What is left is giving back two gigabytes of formulas.

**Size.** The browser module is 15.96 MB, 5.79 MB compressed (11.0 and 4.0 before the switch). Code is 14.4 MB of it, texts and tables 1.5 MB. The largest crates: the kernel 2.3 MB, Ask 1.8, the old engine 1.5, sums 1.3, expressions 0.8, everyday life, real algebra, graphics, workings and integration 0.6 to 0.7 each. All twelve areas together are 0.05 MB of code. The evaluator of the old engine went with M10. The rest is not smaller, but the page no longer waits for it: `core.wasm` has 7.85 MB, 3.09 MB compressed, and answers what the simple test questions of school, money, units, places, dates, science and numbers ask; `rest.wasm`, 7.43 and 2.68 MB, follows. In Chrome with a line of 1 MB/s, 0.1 s delay and a processor slowed four times, the first answer to `2+2` comes after 4.2 s instead of 7.1; a question that needs the rest, such as eigenvalues, still after 7.0 s. How often that happens was tried with a list made from half of the test questions: of the other half, seven in eight of those simple kinds needed only the core, and about half when algebra, calculus, plots and what people really asked are counted too.

*In December 2026, with 20 areas,* the first half had grown to 10.42 MB, 3.95 MB compressed (`gzip -9`), and every new area added to it. Now it has 7.84 MB, 2.99 MB compressed; the other half has 9.14 and 3.38 MB, the document of the notebook 1.92 and 0.65 MB. What each step saved, compressed: tables that seldom matter are packs, files of their own that the page fetches when a question reads them, 0.30 MB; `opt-level = "z"` for all but the nine crates that calculate, 0.36 MB; texts and tables are cut in two like the code, so what only the second half uses lies there, 0.17 MB; each entry of an area is a function of its own for the browser, so the texts of entries that everyday questions do not touch are in the second half as well, together with less that is hot without need, 0.12 MB. A new area adds to the first half only what the questions in `scripts/hot.js` read of it, and its lines in the index.

*With 28 areas* it was 8.52 and 3.22 MB, and is now 7.42 and 2.92 MB; the other half has 10.19 and 3.82 MB. Compressed, the kernel, the polynomials and the real algebra built for size save 0.11 MB (20 hard questions took 5.19 s instead of 5.14 s); the index of the areas, whose numbers are now steps from one to the next in as few bytes as they need, 0.07 MB; the closures of one function told apart, so that one that is used does not bring all the others, 0.06 MB; and a first half that holds only its own functions, those named most often with the shortest numbers, 0.06 MB.

*With 36 areas* it was 7.94 and 3.12 MB, and is now 7.55 and 2.96 MB; the other half has 11.85 and 4.45 MB. The search through many kinds of integrals and the drawing of a map wait for the second half, and what a few questions share is weighed together. Of the 418 questions 384 are answered by the first half alone. At the terminal ten ordinary questions took 0.21 s together before these eight areas and take 0.25 s now, the bare start 4 ms as before. Every start opened the 590 kinds of all areas.

*The first half cut inside of functions* (still 36 areas) has 5.44 and 2.19 MB, the other half 15.40 and 5.84 MB: a branch that no everyday question comes to is a function of its own in the second half (`crates/quod-split/src/parts.rs`), and Node finds the branches out at every build (`scripts/hot.js`). 379 of the 418 questions are answered by the first half alone. A start opens no kind any more, a question opens those that it can mean, and a function of an area is made when its name occurs. With the development build a start takes 1.6 ms for its table and its registry with 36 areas and 1.8 ms with 236, and a first question 4.4 and 5.4 ms (`cargo run -p quod-all --example scale -- start`). The names of a packed table have eleven bits each instead of four, in the same room, so 29 tables are fetched for the 418 questions and the typing before them instead of 40; most of the others were fetched because a word looked like the name of a person and was none.

*With 51 areas* the first half has 6.74 and 2.67 MB (6.25 and 2.48 MB with 43), the other half 18.63 and 7.02 MB (16.94 and 6.39). 378 of 416 questions are answered by the first half alone, and 36 tables are fetched for them all; before the names of planets of other stars were told from sums by how they begin, that table alone was fetched for 230. In Node ten ordinary questions with a fresh start each take 0.48 s together instead of 0.44 s, and a start 11 ms instead of 10. At the terminal ten questions take 0.31 s, the bare start 10 ms, on a machine that other work shares.

*With 58 areas* the first half has 7.30 and 2.84 MB, the other half 19.84 and 7.49 MB. 376 of 416 questions are answered by the first half alone, two fewer than before, because the seven areas brought the first half to its limit of 2.85 MB: two of the questions from the tests that need the most and share the least wait for the second half now (`SPARED` in `scripts/hot.js`). 35 tables are fetched for all of them. At first there were 298: a title such as *Romeo and Juliet* was looked for in the table of works at every question of several words. Now sums of the titles that several works share lie in the program, 2.5 KB, and the marks of a packed table spend fewer bits on keys such as *Vertigo (1958 film)*, which nobody types, and so more on the others. In Node ten ordinary questions with a fresh start each take 0.64 s together, and 0.57 s on the same day with the 51 areas; a start 9.6 ms instead of 9.1. At the terminal ten questions take 0.49 s; a bare start 4 ms.

*The first half without the names of the areas* (still 58 areas) has 6.23 and 2.48 MB, the other half 19.82 and 7.50 MB. The first ten questions in Node, each with a fresh start, take 0.32 s together instead of 0.41 s, compiling the first half 6.5 ms instead of 10, a start 6.6 instead of 12.6, and the first answer 25 ms instead of 35, measured one after the other on a machine at rest. 378 of 416 questions are answered by the first half alone, two more than before. Ordinary questions had become slower, by 13 % with the last seven areas, because a text that no phrase takes was given to every kind that reads by itself: 66 of them looked up their foods, rivers and chords for 345 of the 416 questions, and hundreds more for the pieces of a phrase. So the tables of names had to be in the first half as well. What each step saved, compressed:

- A kind says which signs or names its texts have, and the index keeps them in 21 bits a name (`quod_area::signs`). Readers are not asked about other texts, and neither they nor their tables need be there. With that four more tables could become packs, foods, living things, things in space and the latest figures of countries: 0.08 MB. The questions fetch 72 tables now, and 35 before, most of the new ones 3 to 22 KB; the lemmas for a kinetic energy are 56 KB.
- The index of all areas is numbers of as few bits as they need, in blocks, and takes 0.12 MB instead of 0.24.
- A function of the first half calls one of the other through an empty place in the table of functions, and has no small body of its own to wait: 0.08 MB. If such a place is met before the other half is there, the page starts the question again.
- The lemmas and laws for the proof file are packs, which the page keeps for work without a connection: 0.06 MB.

`scripts/build-web.sh` now ends with what each area and each crate costs. An area costs 12 KB on average, the largest 39; all together 0.70 MB of the 2.48.

*With 66 areas* the first half has 6.45 and 2.56 MB, the other half 21.5 and 8.1 MB: the eight areas of wave 8 cost the first download 55 KB, the most of it circuits (16), code (11), fluids (10) and machines (9). The first ten questions in Node, each with a fresh start, take 0.33 s together, compiling the first half 6.2 ms, a start 6.3, and the first answer 26 ms; the version before wave 8 took 0.40 s, 9, 12 and 35 ms on the same day. 378 of 416 questions are answered by the first half alone, and 72 tables are fetched for all of them. The build fails above 3.4 MB now. That limit is a guard against a table or a reader that got into the first half by mistake; it is no reason to leave out a function, an answer or a sentence.

*With 74 areas* the first half has 6.85 and 2.70 MB, the other half 24.1 and 9.12 MB. Wave 9 cost the first download 145 KB: its eight areas 88 KB by their own code and data (logic 25, series 17, regions 13, trials 9, curves 9, domains 7, tiles 6, clusters 1), what the repairs added to the older areas about 9, and the core, the index and the proofs the rest. 378 of 416 questions are answered by the first half alone, and 74 tables are fetched for all of them. The first ten questions in Node, each with a fresh start, take 0.62 s together and took 0.58 s before wave 9, on the same machine shared with other work.

*With 82 areas* the first half has 7.16 and 2.81 MB, the other half 26.4 and 9.99 MB. Wave 10 cost the first download 108 KB: its eight areas 67 KB by their own code and data (counting 15, motionlaws 14, groups 12, numberfields 8, belief 7, tensors 5, ideals 3, automata 3), and the core, the index, the proofs and the repairs of older areas the rest. An area costs 11 KB on average. 379 of 416 questions are answered by the first half alone, and 74 tables are fetched for all of them. The first ten questions in Node, each with a fresh start, take 0.52 s together and took 0.49 s before wave 10, compiling the first half 5.4 ms instead of 5.2, a start 9.0 instead of 8.7, and the first answer 39 ms instead of 36, measured one after the other on the same day. At the terminal ten questions take 0.29 s instead of 0.28; a bare start 4 ms as before.

*With 87 areas* the first half has 8.10 and 3.18 MB, the other half 28.4 and 10.8 MB. Wave 11 with the repairs of the published version cost the first download 370 KB, more than any wave before it, and its five areas only 40 KB of that by their own code and data (frames 12, symmetry 9, fixed 8, links 8, meshes 3). The rest is the reader of word problems, the readings that ask back, the proofs and the notebook's side of the kernel; `quod_ask` alone has 391 KB now. An area costs 11 KB on average, all 87 together 0.97 MB. 222 KB are left up to the limit of 3.4 MB at which the build stops, so the next wave has to begin with what the older readers cost.

*What was in the first half for nothing.* 145 KB of the first download, 3.18 to 3.03 MB, went without a change to any answer. Dates, times and drawings were values of a form that the index did not know, so seven questions such as `easter 2027` showed them to every kind and opened some 900 entries each; the index knows these forms now, and 1,770 entries are in the first half instead of 2,420 (96 KB). The table of the kernel's functions was a `const` and stood there three times; as a `static` it stands there once (about 40 KB). The table for the check sum of links is computed, the table of known sentences for proofs is read only if a question has one of its words, and a name of a mechanical system is looked for in a list of names. The page is ready as fast as before from the own machine, and on a line of 8 Mbit/s the first answer comes about 0.1 s earlier (4.2 instead of 4.3 s, ten questions in Chromium). What is left to gain is mostly in `quod_ask`: 371 KB, of which the deep part of the stories is run by fewer than ten everyday questions that are no stories.

*With the second reader of stories* the first half has 7.61 and 3.06 MB, 26 KB more than before it, the other half 29.9 and 11.3 MB. `quod-story` costs the first download 9 KB: of its 811 KB everyday questions run 10, the part that takes a text into sentences to see whether it is a story. Its grammar and its lists of words wait in the other half. So a story waits for both halves.

*A core, and parts on demand.* Whoever looked at the two halves with questions that are not in the list saw that the list had hidden something: of 239 fresh questions, as people type them, the first half alone answered about 20. Everybody else waited for all 14.5 MB, half a minute on a line of 8 Mbit/s. Now there are the core and 252 parts by subject, and a question fetches those it comes to, 9 on average with about 1.2 MB, and they stay. Each measured on the same machine, shared with other work, in Chromium with a line of 8 Mbit/s, 0.1 s delay and a processor slowed four times (`node scripts/first-answer.js`):

| | before | now |
|---|---|---|
| first download of the engine | 3.07 MB | 2.34 MB |
| everything | 14.5 MB | 12.7 MB |
| first visit, the answer to an everyday question (the middle of ten) | 4.2 s | 3.1 s |
| first visit, the answer to a fresh question (the middle of five) | 27.3 s | 5.3 s |
| second visit, everyday | 1.5 s | 1.2 s |
| second visit, fresh | 12.8 s | 1.5 s |

What did it: the parts themselves; a packer that follows the instructions of WebAssembly (`crates/quod-unpack`), a quarter to a third smaller than `gzip -9`; the core asked for in the head of the page, before any script runs; a worker that starts while the core comes in; the unpacked core kept for the next visit. A question that nobody understands fetches 1.2 MB, because the entries of all areas are looked through for something like it. In making it, a function that gives several values to another module lost some of them in the optimizing compiler of a browser engine, now and then and only after it had run for a while; so a piece that is cut out of a function gives one value back and the others in globals.

*An area that is left out costs everything its index.* When two areas have a kind of the same name, one of them is left out at the start with a note; the index that was made with the program then fits no longer and is made anew at every start, which reads the tables of all areas. Such a build looks smaller and is slower. `every_area_is_sound` fails for it, so run it after every join and not only at the end.

Building for size does not make the page slower than it was, because reading a question now opens about six entries and not three hundred: the first cards of the 108 questions typed in `scripts/hot.js` take 0.54 s together in Node on a machine shared with other work, 4 ms in the middle, and took about 0.9 s before. Of the 418 questions there, 383 are answered by the first half alone, and 9 of them fetch a table. While somebody types, no table was meant to be fetched, but the list of cities was, for nearly every question; that is repaired. Reading the lists of areas at every start (about a third of `ask 2+2` now) grows with their number and is the next thing to look at.

The module of the notebook's document is 2.1 MB. With compiled loops (work package 8) `Do` and `Table` above are meant to take about 10 ms each; that is a target, not a measurement.

*Heavy calculations.* `scripts/speed.sh` works out 63 ordinary tasks at three sizes (long products, factors of polynomials, determinants, integrals, sums, equations) and compares the times with tests/speed/tasks.tsv; a task that became three times slower makes it fail. The times are scaled by a small calculation of the machine's pace, and `--write` sets them anew. Long integers are multiplied by transforms, divided by reciprocals, and their common divisors found by halves; factors and common divisors of polynomials in one variable, determinants, row reductions and characteristic polynomials of whole matrices are found modulo primes of one word and accepted only with a bound or an exact test. At the largest sizes a product takes 104 ms instead of 952, the factors of a dense polynomial 39 instead of 335, a common divisor of polynomials 8 instead of 3235, 100,000 digits of Pi 80 ms where the budget ended before.

Mathematica was not available for comparison.

Lists, texts and associations in the kernel, wall time in seconds without the start and the making of the data, one run each on a busy machine. Every line grows in proportion to n, or to n log n.

| n = | 100,000 | 300,000 | 1,000,000 |
|---|---|---|---|
| sort numbers in mixed order | 0.01 | 0.01 | 0.12 |
| sort texts | 0.08 | 0.32 | 1.05 |
| `SortBy[l, -# &]` | 0.05 | 0.17 | 0.53 |
| `GroupBy[l, EvenQ]` | 0.04 | 0.14 | 0.42 |
| `Counts`, all different | 0.04 | 0.20 | 1.00 |
| `Tally` of texts | 0.03 | 0.18 | 0.72 |
| `DeleteDuplicates` | 0.02 | 0.11 | 0.45 |
| `AppendTo[a, i]` in a loop | 0.03 | 0.10 | 0.31 |
| `a = Append[a, i]` in a loop | 0.05 | 0.13 | 0.45 |
| `a[[i]] = v` in a loop | 0.07 | 0.22 | 0.71 |
| `m[[i, 1]] = v` in a loop, n/2 rounds | 0.06 | 0.18 | 0.60 |
| `as[i] = v` in a loop | 0.13 | 0.41 | 1.69 |
| `s = s <> "ab"` in a loop | 0.04 | 0.13 | 0.42 |
| `StringReplace`, 10 n characters | 0.00 | 0.02 | 0.06 |
| `StringSplit`, 10 n characters | 0.03 | 0.09 | 0.30 |
| `StringCases` with a regular expression, 10 n characters | 0.07 | 0.20 | 0.65 |
| `Total[Select[Map[#^2 &, l], EvenQ]]` | 0.10 | 0.30 | 0.97 |

Matrices of machine numbers, 500 by 500 and full, wall time in milliseconds, the best of three on a machine where other programs kept more than four cores busy. NumPy was not at hand, so `quod-numeric` by itself, called from Rust in the same minute, stands beside the kernel. A second run on the same machine differed by up to half.

| | Kernel | `quod-numeric` |
|---|---|---|
| `m . m` | 25 | 13 |
| `LinearSolve[m, v]` | 26 | 16 |
| `Inverse[m]` | 64 | 34 |
| `Det[m]`, `LUDecomposition[m]` | 26, 19 | 8, 13 |
| `Eigenvalues[m]`, `Eigenvectors[m]` | 386, 1560 | 359, 1340 |
| `Eigenvalues[s]`, `Eigensystem[s]`, symmetric | 129, 345 | 96, 209 |
| `SingularValueList[m]`, `SingularValueDecomposition[m]` | 191, 521 | 169, 483 |
| `QRDecomposition[m]` | 128 | 95 |
| `PseudoInverse[m]`, `MatrixExp[m/20]` | 840, 188 | 515, 241 (`m`) |
| `m + m`, `m^2`, `Sin[m]`, `Total[m]` | 2, 7, 82, 0.3 | |

What the kernel adds is a second look: how far off the result may be, and whether a 0 is one.

300 formulas through `Simplify` take about 4 s in one process with little optimisation, the slowest a quarter of a second.

A change that makes one of these 20 % slower needs a reason.

## Known risks

1. **What stands behind the bridge does not carry conditions by itself.** The engine and the feature crates return an expression and a list of conditions, and the bridge has to pass on both. There is one evaluator since M10.
2. **Too many conditions.** People stop reading them. They are kept per element and dropped when an assumption implies them. Measured at M6 over the 2,547 questions of `tests/ask` and `tests/trust`: of 2,349 pages with an answer, 2,224 show no condition, 105 one, 19 two and one three. A screen gives each condition once, puts bounds on one name together (`-1 < x <= 1`), solves `x - 1 != 0` for the name, and leaves out what the formula on the screen shows by itself, as in `1/x`.
3. **The checker and the `answers` functions are trusted.** Keep the latter to one line and review them like the checker.
4. **Remembering uses 64 buckets.** A program with hundreds of definitions evaluates large structures more often than necessary. That is slower, never wrong.
5. **Real by default** surprises people in complex analysis. The kernel says so on each answer that used it.
