# Areas: how a subject gets into Quod

A subject such as graphs, planets or triangles is one folder in `areas/`, one crate, and in it one list, `AREA`, of entries. An entry is one name of the language with everything that belongs to it: what it does, how people ask for it, examples, laws, sources. From this one list the program makes the functions of the language, the reading of questions, the page with its cards, help, completion, credits and most of the tests.

This page is for people who write or read an area. What comes when is in the [plan](PLAN.md).

## The parts

| Crate | Job |
|---|---|
| `quod-area` | the contract: entries, kinds, units, pictures, sentences. An area sees this, `quod-expr`, `quod-num` and `quod-code`, and nothing else |
| `areas/*` | the subjects. None knows another, or the kernel, or the page |
| `quod-host` | joins areas to the kernel: reads questions, chooses the form, builds the page, solves formulas, checks entries |
| `quod-all` | the list of areas, one line each in its `Cargo.toml`, and the files that settle questions between areas |
| `quod-data` | tables of facts: their format, and a tool that makes, checks and packs them |
| `quod-split` | cuts the engine for the browser into a core, which everyday questions need, and the rest, which the page fetches afterwards. No area has to do anything for it |

A question goes to the areas first. What they do not understand, the older readers of `quod-ask` answer, until each of those has become an area as well. `crates/quod-all/older.tsv` lists where the older reader still leads, with the reason.

## Entries

Take the first form that is enough.

| You have | Entry |
|---|---|
| figures from a source | `facts`: every column becomes a function, phrases, a card, largest and smallest. Over 50,000 bytes `packed` |
| one formula between quantities | `relation`: answers for each of its letters |
| several formulas over the same letters | `system`: whatever is given, everything that follows |
| something other functions can express | `means` |
| a function the kernel has already | `known`: only wordings, examples, laws |
| an algorithm | `run`; if it looks for an answer, `search` with a claim for the checker |
| a new sort of thing | `value`, `stored` (kept in a compact form), `kind` (given by a test), `measure` (a rare kind of quantity) |
| one step of a working | `rule`: a name, a sentence, the left and the right side, and a hint |
| no time | `planned`: understood, and refused with a sentence |

```rust
Entry::relation("KineticEnergy[m: Mass, v: Speed] -> Energy", "the energy of a body that moves", "m v^2/2")
    .ask(&["kinetic energy"])
    .valid(&["v < Quantity[299792458, \"m/s\"]"])
    .taken("By Newton, for speeds far below that of light.")
    .cite("Feynman Lectures I, 4")
    .examples(&[("speed of a 2 kg ball with kinetic energy 9 J", "Quantity[3, \"m/s\"]")]),
```

A complete small area with every form once is `crates/quod-all/tests/samples/triangles.rs`. Copy it.

**Signatures** are written `Name[a: Kind, b: Kind = default, Option -> Kind = default] -> Kind`. Use the name the Wolfram Language has where the thing exists there. A constant has no brackets: `$MachineEpsilon -> Number`. The result has to be of the kind that is promised; the checks look.

**Wordings** (`ask`): `{x}` is a parameter, `(a|b)` one of them, `(a|)` or `[a]` may be missing, ` & ` stands between pieces in any order. Each needs a word of its own, so `{x} of {y}` is refused, and round brackets do not stand inside round brackets. The letter of a formula need not be mentioned: `period of {f}` is enough for `FunctionPeriod[f: Formula, x: Variable]`.

**Kinds** say what an argument can be. General: Any, Held, Number, Integer, Truth, List, Text (in quotes), Words (a name without quotes), Formula, Variable, Quantity, Entity, Drawing. Quantities: Length, Mass, Speed and some fifty more, with their units, in `crates/quod-area/src/lib.rs`; Size is a length or a plain number. If a common kind or unit is missing, it is added there and not in an area.

**Forms that areas share** are in `crates/quod-area/src/forms.rs`: `NumericArray`, `Tabular`, `TimeSeries`, `Model`, `LinearSystem`, `Chart`, `TestResult`, `FittedModel`, `Diagram`. An area that produces or takes one of these uses the shared form, so that results of one area can go into another.

## What a function can do

A function gets its arguments and a `Cx`. Through it, and only through it, it can:

- ask for values (`value`), decide a statement (`decide`, where `None` means "not known" and never "no"), try something that may fail (`attempt`);
- solve a `Model` with units (`solve`). An area never writes a solver of its own;
- compile a formula for thousands of values (`compile`);
- state conditions (`need`, `needs`, `under`), suppositions such as "the values are independent" (`supposes`), and that there may be more answers (`incomplete`);
- name a source (`source`), say how a case was taken (`note`), show its working (`step`, only if `explains`);
- ask for random numbers (`random`); the same question gives the same numbers, and the page names the seed;
- charge work before doing it (`spend`), ask before taking a megabyte (`room`), and refuse with a sentence (`refuse`).

There is no clock, no network, no file and no state between calls.

**Quantities** can be added, multiplied, raised to powers, compared, sorted and averaged like numbers, with exact factors. **Measured values** are `Around[value, error]`. Each remembers what it was measured from, so that `x - x` is 0 and not 0 ± 0.14.

**Pictures** are made with `draw::Picture` and its named colours. They are data, with a sentence for people who cannot see them. A place that can be pulled is a `handle`: a point, the line, path or plane it can move on, and what changes in the call. Pulling it computes the call again and draws the new picture; the page does nothing on its own.

**What an answer rests on** (`Basis`): `Exact` only for exact arithmetic, never with a machine number on the way; `Certified` for computed bounds; `Machine`, `Sampled`, `Sourced`. "Proved" cannot be claimed: only the checker gives it, for a `Claim::Whole`, which says what makes any answer right.

## Tables of facts

```text
#edition	2026-12
#source	NASA/JPL Solar System Dynamics	NASA data, free to use with credit	2026-12-23
#source	NASA Planetary Fact Sheet	US government work, public domain	2026-12-23	MeanTemperature
key	names	MeanRadius:km:mean radius,radius	MeanTemperature:degC:mean temperature
Mars	mars	3389.50	-65
```

The first source stands for all columns that no other line names. A figure that is true for a year has it behind a sign: `68287487@2025`; the page then says so. A missing figure is an empty field, never `n/a` or 0. Only the key is unique: two towns may share a name, and the page asks which is meant.

A table costs nothing until somebody asks for it. At the start only the names of the columns are read; the rows are unpacked for the first question that needs one of them. So a table can be long, but an area must not look through its own rows in order to say whether it understands a text: that would unpack them for every question. The names of cities have a small file beside them (`cities.marks`, made by `cargo run -p quod-facts --example marks`) which says "surely not a city" without the table; it is made again whenever the table changes, and a test compares the two.

Make the table with a recipe (`areas/planets/src/planets.recipe` is an example) and `quod-data make`, so that the next edition is one command. A test compares every table with its recipe.

## Rules

1. One area, one folder, one author at a time. No area depends on another or on the kernel. Reach a function of another area by its name: `Out::Eval(Expr::call("AtomicMass", ...))`.
2. Text before code. Rust only when a table, a formula or a definition is not enough.
3. Refuse with a sentence that says what is wrong and what to do. Never guess. Never ignore an argument, an option or a word.
4. Say how the case is taken: which convention, rounding, root, year.
5. State every condition the answer needs.
6. The first example comes from outside, from a book, a paper or a table, and `cite` says from where. An answer of your own program is not evidence for itself.
7. Data has a source, a licence, a date and an edition. Share-alike, non-commercial and unclear data stay out.
8. Published names, the order of arguments and saved forms do not change. New things come as options with a default. If an answer changes, raise `revision`.
9. In formulas write constants as fractions, `Quantity[980665/100000, "m/s^2"]`: `9.80665` is a machine number and takes "exact" away.
10. Where a mistake can hurt (health, electricity, building, money): a range and the name of the formula, no advice, and no release before a person from the field has read it.
11. No number, unit or drawing that is made up "for now". What is not done is `planned`.
12. If the contract lacks something, change the contract, once, for everybody. Do not build a way around it.

## What an area costs

Signatures, wordings, conditions and laws are text, and are parsed when a question comes to them. In release builds a mistake in one would show only then, so test builds and `quod-all gate` parse them all. Do not rely on a user to find it.

## Working on an area

```sh
cargo run -p quod-all -- page "average degree of 1-2, 2-3"   # the answer as the web page gives it
cargo run -p quod-all -- eval 'GraphDiameter[Graph[{{1, 2}}]]'
cargo run -p quod-all -- gate graphs      # every check of the area
cargo run -p quod-all -- teeth graphs     # plants wrong answers and sees whether a test notices
cargo run -p quod-all -- lock             # writes how the questions are read
cargo run -p quod-all -- freeze           # at the end of a wave: keeps calls and values as they are saved today
cargo run -p quod-all -- review graphs    # what still waits for a person to read it
cargo test -p quod-all                    # all of it, for all areas
```

**The gate** tries every example, every wording with every sample of its kinds, every law, formulas in units, in ranges and backwards, and some twenty senseless arguments in every place. It wants a refusal with a sentence, no panic, no long work without `spend`, a source for everything sourced, and results of the promised kind.

**Teeth** change the answers of a function (one more, a thousandth more, the opposite, a part lost) and run its examples and laws. A change that nobody notices is a missing test.

**The lock**, `readings.tsv` in each folder, holds how each question is read today. If a new area changes the reading of an old question, the test fails until somebody has looked at it. Words that two areas want are settled in `crates/quod-all/settled.tsv`, with the reason.

**Saved forms**, `frozen.tsv` in each folder, are calls and values as they were saved once. They must be readable for ever and still mean something. Lines are added and never changed.

**The review**, `reviewed.tsv`, is signed by a person who is not the author. Until then the answers of an entry count as "checked" and not as "exact". A change of the entry or its code makes the review due again. The reader looks for what no machine finds: a forgotten condition, a wrong formula with right units whose example was made from the same formula, a figure copied wrongly, a title that promises too much. A program can compare an entry with other programs and may write that down with `program:` in the place of the reader. It is useful, and it is no review: grade and wording stay those of an entry that nobody has read. All that is signed today, nine entries about graphs, is of this kind.

If the gate says "the kernel has it by now", the function was planned here and has come into the kernel since. It works already. Change `planned` to `known` and add an example.

## Taking part

Everybody who knows a subject is welcome, whatever their title. No programming is needed for the first three.

- **Report a wrong answer.** Send the question, the answer and what is right, with a place to read it up if you have one. This is the most useful thing of all: a wrong answer comes before every new feature.
- **Read and sign an entry.** `cargo run -p quod-all -- review figures` lists what waits. Read the entry and its examples, try it with numbers of your own, and put the printed line with your name and the date into `reviewed.tsv` of the area. Never sign your own entry or one you have not read. If you doubt something, say so instead: that helps as much.
- **Translate.** `graphs.de.tsv` in `areas/graphs/src` shows the form: the name, what it does, and how people ask for it in your language.
- **Write an area.** One folder and one file. This page is all there is to know, and `areas/graphs` is one to copy from.

**Where a mistake can hurt somebody** (health, money, electricity, building) an entry stays off until a person from the field has read it: a doctor or a nurse for doses and body values, somebody who does this work for taxes and loans, an electrician for wires and fuses, an engineer for beams. Write `.expert("an electrician")` behind such an entry, or behind the whole area. Whoever asks is told who has to read it first; `gate` and `teeth` try it all the same. The calculators that are older than the areas (loans and tips in `quod-life`, the body mass index in `quod-facts`) answer already and have had no such reader either: they are first in line.

## Done means

- `gate`: no fault, and you have looked at every line "has several readings" and "look at".
- `teeth`: 0 not noticed.
- At least 30 typical questions stand as examples, half of them with a value from a source of truth outside.
- What you did not build is still `planned`, with its wordings.
- You hand in with the folder: words that need a line in `settled.tsv`, kinds and units you missed, what you left out, and what you are unsure of.

## Not in the contract yet

Named here so that nobody builds a way around them: several results in one cell and names that live in a cell only; inequalities and best values in `Model` (it finds, it does not optimise yet, and says so); intermediate drafts of long computations; kinds for fields on a mesh and for rings and domains; tables that are read only when a question needs them.
