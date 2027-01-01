# Areas: how a subject gets into Quod

A subject such as graphs, planets or triangles is one folder in `areas/`, one crate, and in it one list, `AREA`, of entries. An entry is one name of the language with everything that belongs to it: what it does, how people ask for it, examples, laws, sources. From this one list the program makes the functions of the language, the reading of questions, the page with its cards, help, completion, credits and most of the tests.

This page is for people who write or read an area. What comes when is in the [plan](PLAN.md).

## The parts

| Crate | Job |
|---|---|
| `quod-area` | the contract: entries, kinds, units, pictures, sentences. An area sees this, `quod-expr`, `quod-num`, `quod-code` and, where it has to do with polynomials or matrices over exact rings, `quod-poly`, and nothing else. It hands on `quod-document` as `quod_area::document`, and the solver of differential equations of `quod-numeric` as `quod_area::ode` |
| `areas/*` | the subjects. None knows another, or the kernel, or the page |
| `quod-host` | joins areas to the kernel: reads questions, chooses the form, builds the page, solves formulas, checks entries |
| `quod-areas` | the list of areas, one line each in its `Cargo.toml` |
| `quod-all` | all of them as one program, with an index made while it is built, and the files that settle questions between areas |
| `quod-data` | tables of facts: their format, and a tool that makes, checks and packs them |
| `quod-split` | cuts the engine for the browser into a core, the functions and the branches in them that everyday questions come to, and parts by subject that the page fetches when a question comes to them; packs both, while large tables are packs, see below; and says what each crate and area costs the core |
| `quod-unpack` | unpacks them in the browser, in a module of its own that is small enough to come first |

**Look here before you write it yourself**: `quod_poly::linear` has matrices with exact entries (rows made simple, determinants, the forms of Hermite and Smith), `quod_num::C64` complex machine numbers, `quod_area::ode` the solver of differential equations, `quod_area::series` values in the course of time, `quod_area::tables` tables, `quod_area::flate` packed bytes and `quod_area::pixels` pictures made of points.

A question goes to the areas first. What they do not understand, the older readers of `quod-ask` answer, until each of those has become an area as well. `crates/quod-all/older.tsv` lists where the older reader still leads, with the reason.

## Where a new thing goes

Several people work on Quod at the same time. Two of them seldom meet in one file if each thing goes to its place:

| New | Goes to | Shared file |
|---|---|---|
| a wording of a subject that has an area | the entry in `areas/X` | none; one line in `settled.tsv` if two areas claim a word |
| a wording that has to be turned round before anybody reads it | `quod-ask`: an entry in a table of patterns, or one with a specimen in a [list of readers](ASK.md#the-order-of-those-that-turn-a-sentence), with an example that it takes and one that it must leave | that file, written by the one author of `quod-ask` |
| a story over several sentences | `quod-story`: a word or an event in `data/`, with stories in `tests/stories.tsv`; never the same rule in `quod-ask` as well, for the two check each other | none |
| a function of an area, a card or a line of an answer | the entry in `areas/X` | none |
| a function of the core | a new file in `crates/quod-bridge/src`, or its family in `quod-kernel` | one line in the table, one in `names.tsv` |
| a card on every answer | the door of `quod-all` | that file |
| a picture of a subject | `areas/X`, with `quod_area::draw` | none |
| a rule for proofs | a file in `crates/quod-prove/src/ways`; for an area `.proof(...)` at its entry | one line |
| a test of an entry | the area: examples, `readings.tsv`, its tests | none |
| an everyday question | its section of `tests/ask/everyday.tsv` | merges by itself |
| a task for the depth measurement | a new folder under `tests/depth`; [the frozen lists](DEPTH.md#frozen-lists) stay as they are | none |
| an algorithm behind the bridge | `quod-engine`, `quod-numeric` and the others: plain functions of their arguments | none |

What a crate may know, from the bottom to the top. A test holds the lines marked with a star (`crates/quod-all/tests/rules.rs`):

| Crate | Knows | Never knows |
|---|---|---|
| `quod-engine`, `quod-numeric`, `quod-reals` and the like | mathematics; `quod-engine` also the units of `quod-area` | the kernel, the bridge, sentences (* for `quod-engine`) |
| `quod-kernel` | the language, its rules and limits | the engine, sentences |
| `quod-bridge` | the kernel and the algorithms, and turns one into the other | sentences, areas |
| `areas/X` | `quod-area` and the crates named above | another area, the door, the page (*) |
| `quod-area` | the contract | any area (*) |
| `quod-host` | phrases, tables and the gate, for whichever areas it is given | an area by its name (*) |
| `quod-ask`, `quod-life`, `quod-facts` | words, and their own older answers | the areas |
| `quod-story` | numbers and its own words: how a story is read | every other reader, `quod-ask` first of all |
| `quod-all` | everything: it decides the order, finishes pages, checks | the inside of an area. The names of areas stand in `older.tsv` and `settled.tsv` and not in code (*) |

A list to which several authors add merges by itself, with a test for what two sides can say against each other, or it is a folder with a file for each. In `quod-ask` a new or moved entry that turns a sentence into another has an example that it takes and one that it must leave, and it uses each of its gaps, or says which words are lost. How a wave is planned and joined is in [the plan](PLAN.md#a-wave-from-beginning-to-end).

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
| one step of a working | `rule`: a name, a sentence, the left and the right side, and a hint; the step names it, `cx.step("PowerRule", from, to)` |
| no time | `planned`: understood, and refused with a sentence |

```rust
Entry::relation("KineticEnergy[m: Mass, v: Speed] -> Energy", "the energy of a body that moves", "m v^2/2")
    .ask(&["kinetic energy"])
    .valid(&["v < Quantity[299792458, \"m/s\"]"])
    .taken("By Newton, for speeds far below that of light.")
    .cite("Feynman Lectures I, 4")
    .examples(&[("speed of a 2 kg ball with kinetic energy 9 J", "Quantity[3, \"m/s\"]")]),
```

**What a formula follows from.** A relation or a system can name the laws under it. The answer then says "It rests on ...", and offers a proof file that anybody can check:

```rust
    .rests(|| "W: Work[W, F, s]; Newton2[F, m, a]; Speeding[v, 0, a, t]; Way[s, 0, v, t]")
```

- For a relation the line begins with the letter of the result and a colon. A system has no such beginning: all its equations have to follow. Letters are those of the formula; other letters are free.
- `Work[W, F, s]` is a law of the book `crates/quod-prove/src/laws.txt`, by its short name and with your letters in its places. A place takes a formula too: `Speeding[0, v, -a, t]` is braking.
- `m > 0` and `d != 0` are conditions. `s == p + b: first the driver reacts, then the car brakes` is something that is supposed, with words for it. Put in as few of these as you can: whoever reads the answer sees all of them.
- `so v^2 r == G M` supposes nothing. It is a step on the way, which is proved, for a formula that is not found in one go.
- Leave out constants with their units: `Quantity[980665/100000, "m/s^2"]` is read as g and named. Units are not in the file: a letter stands for a size with its unit.
- A test reads every line. It refuses one from which the formula does not follow, and says for which numbers; one that contradicts itself; and one with a law that is not needed.
- The grade does not change. The laws say what the formula rests on, and not that our reading of the question is right.
- **A fit is no law**: do not write one for a formula that somebody measured, such as those for the needs of a body. A new law needs `kind`, `says`, `holds`, `source` and `read by: nobody yet`. Only a person who has compared it with the source may write a name there.

Try lines without building the program: `cargo run -p quod-prove --example rests < lines.tsv`.

**Showing the answer itself.** Where a certificate of the area proofs says the same as an answer, or a part of it, the entry names it, and the page offers the file:

```rust
    .proof(&[("", "IdealCertificate[f, polynomials]")])
```

- The call has the names of the parameters, and `#` is the answer. It can also give a list of certificates. The first line that gives one counts; one that is refused changes nothing, so a "no" needs no case of its own.
- With an empty sentence the certificates have to show **all** that the answer says. It is then graded "proved". Otherwise the sentence says what they show and what they do not, and the grade stays.
- Put the answer into the call where it can be wrong: `DerivativeClaimCertificate[Last[s], Last[#], Symbol["t"]]` shows this answer, `DerivativeCertificate[...]` shows whatever the program finds.

A complete small area with every form once is `crates/quod-all/tests/samples/triangles.rs`. Copy it. Formulas with a coefficient are in `coefficients.rs` beside it, and one tiny entry each for a table, a chart, a layout, a file and a draft in `desk.rs`.

**The files** of an area are `areas/body/src/lib.rs`, which begins with `//!` and what it is about, and `areas/body/Cargo.toml`:

```toml
[package]
name = "area-body"
version.workspace = true
edition.workspace = true
publish.workspace = true
license.workspace = true

[dependencies]
quod-area.workspace = true
quod-expr.workspace = true   # as soon as there is Rust code: Expr
quod-num.workspace = true    # whole numbers and fractions of any size: Int, Rat
```

`quod-code` and `quod-poly` may stand there too, and nothing else. A new area also needs its line in `crates/quod-areas/Cargo.toml`, `area-body = { path = "../../areas/body" }`. That is all: the list of areas is made from these lines. For a wave they are added once, before the authors start.

**Signatures** are written `Name[a: Kind, b: Kind = default, Option -> Kind = default] -> Kind`. Use the name the Wolfram Language has where the thing exists there. A constant has no brackets: `$MachineEpsilon -> Number`. The result has to be of the kind that is promised; the checks look.

**Wordings** (`ask`): `{x}` is a parameter, `(a|b)` one of them, `(a|)` or `[a]` may be missing, ` & ` stands between pieces in any order. Each needs a word of its own, so `{x} of {y}` is refused, and round brackets do not stand inside round brackets. The letter of a formula need not be mentioned: `period of {f}` is enough for `FunctionPeriod[f: Formula, x: Variable]`.

The first wording of a formula has the names of the thing itself, `kinetic energy|energy of motion`, and people put the values and the names of the letters around it as they like. Further wordings are phrases as everywhere, with a gap for every letter that is given: `acceleration of {m} pushed with {NewtonForce}` asks for the letter that is missing, and in a system the letter behind an arrow, `how high does it fly at {v} -> h`; without one it asks for everything that follows. Behind the arrow stand also values that the words imply: `how far from rest at {a} in {t} -> s, u = 0 m/s`. The page shows them with the others.

**Kinds** say what an argument can be. General: Any, Held, Number, Integer, Truth, List, Text (in quotes), Words (a name without quotes), Formula, Variable, Quantity, Entity, Drawing, Image, NumericArray, Tabular, Chart, Layout, Picture. Quantities: Length, Mass, Speed and some fifty more, with their units, in `crates/quod-area/src/lib.rs`; Size is a length or a plain number. If a common kind or unit is missing, it is added there and not in an area.

- *Number* is any number, also one that is not written out: `Sqrt[2]`, `ArcTan[2]`, `Zeta[3]`. It never has a unit. "5 %" is not a Number, because nobody could say whether 5 or 0.05 is meant.
- *Share* is a part of a whole, from 0 to 1. People type `0.75` or `75 %`: efficiencies, rates, chances.
- *Text* stands in quotes; *Words* are up to four words without quotes, or anything in quotes.
- *List* is a list in braces: numbers, texts in quotes, formulas and lists of them. *Quantities* is one of quantities, `{3 m, 2 cm}`. A wording cannot be filled with *Any* or *Held*; such a parameter is for calls.
- Length, Mass, Time and others cannot be below 0, and a formula refuses such a value or result. Where a side matters, as with a focal length or a height above a level, take Displacement.
- **A kind that looks its texts up says what they have.** A kind with `.read` and `.cards` is asked about every text that no phrase takes, so that `eiffel tower` alone gets an answer; so is one without cards that has `.only` or `.names` and whose first sample is a call of an area, `("p -> q, p therefore q", "ArgumentCheck[...]")`: the entry of that name gives the cards; and one that stands in a phrase about every piece of a question that the phrase may mean: `area of {x}` asks for a mountain, a lake and a country. There are hundreds of such readers, and without a word from you the browser needs your names and tables for the first question of everybody. So write `.only("db|decibel")` for signs or `.names(things::names)` for a function that calls back with every name you look up, or both, and the reader is given no other text. Of the names the index keeps a number for the longest word, whatever its ending, or for the first two together where all are short, and neither the names nor the function are in the browser for it. In a sign `a&b` wants both pieces in any order, `~` is a digit, `^` a capital letter, `?` a digit or a letter from a to f, `\r` the end of a line, a tab (`\t`) one of the signs `&`, `^` and `|` themselves, and `~&` a digit together with one of the names: `crates/quod-area/src/signs.rs`. The gate tries samples and examples, and a build with checks every text that comes to the reader: one that it takes and that has none of your signs and names stops there, because users would get no answer. A kind that takes any words says nothing, and must then not touch a table.
- If only some values make sense, make a kind of your own: `Entry::kind("Age", "an age in years", is_age).read(age).samples(&[("30", "30"), ("45 years", "45")])`. The checks try the samples of a kind in every place, and with Integer they would ask for the pulse at age -3.

**A plain number beside quantities** (a friction coefficient, a magnification, a number of ropes) is a letter of the kind Number, Share or Integer. It has no unit whatever the others have, and it is no sign that somebody has forgotten theirs. The result may be one as well.

```rust
Entry::relation("SlidingForce[mu: Number, n: Force] -> Force", "the friction of a body that slides", "mu n")
    .letters(&[("mu", "friction coefficient"), ("n", "normal force|pressing force")])
```

`letters` says what people call a letter. Without it, it is called as its kind is, and by its own name if that is a word: `height: Length` is asked for as height, length or distance. A number has no such words, so a short name needs them. A plain number without a name is given to a coefficient only if nothing else is missing.

**Questions for a formula**: the first phrase of `ask` is its name, with other names behind `|` (`"kinetic energy|energy of motion"`); the letters may then come in any order and with their names. Every further phrase is a whole question and has all letters but one, the one it asks for.

**Units of results** are those of the kind: seconds, joules, metres, or the unit of length that was given. Where people expect others, say so with `.units(&["h", "kcal"])`; each serves the letters that it fits. Of several for the same kind, written from large to small as in `&["F", "mF", "µF", "nF"]`, the largest is taken in which the number is not below 1.

**Angles** are numbers in a `relation` or a `system`. In a `means` and in Rust they are quantities, and `Sin`, `Cos` and `Tan` take them.

**Forms that areas share** are in `crates/quod-area/src/forms.rs`: `NumericArray`, `Tabular`, `TimeSeries`, `Model`, `LinearSystem`, `Chart`, `TestResult`, `FittedModel`, `Findings` (figures with a sentence), `Diagram`. An area that produces or takes one of these uses the shared form, so that results of one area can go into another.

**Tables** are read and made with `quod_area::tables`. `Table::of(&e)` gives the columns: each has a name, a kind (number, text, truth, date or any other thing), a unit and gaps. `t.need(cx, "price")?` finds a column or refuses with the names that there are. `column.numbers()` gives the numbers without a copy where it can, with NaN where a value is missing: a gap is never a 0, so say how many you left out. `column.at(k)` is one value with its unit, `None` for a gap. Back it goes with `Column::floats(name, unit, values)` or `Column::of(cx, name, list)` and `Table::new(columns).expr(cx)`. In the language that is `Tabular[{"day" -> {1, 2}, "rain" -> {3 mm, Missing[]}}]`, `TableColumn`, `Length`, and `Normal` for plain lists. `NumericArray[list]` is the same for numbers alone: a million of them take 8 megabytes, and `Total` adds them up at once, whole numbers exactly. Page, notebook and terminal show the first rows and say how many there are.

**Values in the course of time** are a `TimeSeries`: `TimeSeries[{{DateObject[{2024, 1, 1}], 3}, ...}]`, or `TimeSeries[{3, 5, 4}, {0, Quantity[2, "s"]}]` with a start and a step, which from a date may be `"Month"`. Rust reads one with `quod_area::series::Series::of(&e)`: times (days since 1970 for dates), the step if it is always the same, values with NaN in a gap, the unit. `Series::with(&e, values, unit)` gives other values the same times. A kind of data that takes lists of numbers should take a series as well.

**Charts** are values as well: `Chart[table, {"x" -> "day", "y" -> "price", "colour" -> "shop", "group" -> "year"}, {"points", "line", "bars"}, {"title" -> "Prices"}]`. An area makes one and draws nothing. `x` may be a column of names, `colour` names (up to eight, with a legend) or numbers (shades), `group` says which points one line joins. A role, layer or option that does not exist is refused by name. Every mark keeps the number of its row, and rows with gaps are counted in a note. All drawing is in `crates/quod-graphics/src/chart.rs`: a new role, layer or option goes there and serves page, notebook, SVG and terminal.

**Layouts** arrange other values: `Entry::layout("Boxed", "a value in a frame", boxed)`, where `boxed` turns the call into `layout::Boxes`: text, any value, rows, columns, grids, frames, a look, something above or below, fences. The call itself stays the value, so that nothing is lost and whoever wants the content takes it out of the call. It is drawn in one place, `crates/quod-host/src/layout.rs`, as markup for page and notebook and as lines for the terminal, and only there text from people is escaped: hand over the text as it is, and never markup. Whoever calculates with a layout gets a sentence, without a word from you. `Grid[{{1, 2}, {3, 4}}]` is there already. `layout::look` reads the styles that people type, `Red`, `Bold`, `18`, `FontColor -> Red`, and `layout::grid` the options of rows and columns; both refuse what they do not know by its name. `.why(...)` on the entry puts that sentence on the page: `Entry::layout("Grid", "...", |e| grid(e).ok()).why(|e| grid(e).err())`. A `Grid` has `gaps`, the room between columns and rows from 0 to 4, and a `Look` can be underlined or marked.

**Pictures that are calls**: `Entry::picture("PieChart", "the parts of a whole")` is a kind whose values quod-graphics draws, `PieChart[{3, 5}, ChartLabels -> {"a", "b"}]`. `.held()` keeps the arguments as they were typed, for a picture with a variable in it. A result of the kind `Picture` may be any of them. The options are read in `crates/quod-graphics/src/options.rs`, which uses each one or refuses it by its name; `quod_graphics::known` lists them.

## What a function can do

A function gets its arguments and a `Cx`. Through it, and only through it, it can:

- ask for values (`value`), decide a statement (`decide`, where `None` means "not known" and never "no"), try something that may fail (`attempt`);
- solve a `Model` with units (`solve`). An area never writes a solver of its own;
- compile a formula for thousands of values (`compile`);
- state conditions (`need`, `needs`, `under`), suppositions such as "the values are independent" (`supposes`), and that there may be more answers (`incomplete`);
- name a source (`source`), say how a case was taken (`note`), show its working (`step`, only if `explains`);
- ask for random numbers (`random`); the same question gives the same numbers, and the page names the seed;
- charge work before doing it (`spend`), ask before taking a megabyte (`room`), and refuse with a sentence (`refuse`).

Sentences with values in them are patterns, so that they can be translated: `cx.note(say!("By Tanaka it is {n}", n = 177))`. A `String` made with `format!` is not accepted.

It has no clock and no state between calls, and files and the network only as the next paragraph says.

**Files** are read and written through the `Cx` and in no other way: `read`, `write` (a new file only), `replace` (writes over one), `append`, `list`, `remove`, `folder` (makes one), and `fetch` for an address. An entry that uses one of them is marked with `.acts()`; without the mark it is refused. Nothing is allowed by itself. Whoever runs the program lends the rights, and otherwise the answer is a sentence like "This calculation wants to read the file a.csv, and nothing here has given it leave to do so". So pass the error on with `?` and write no sentence of your own. `--batch` has no rights. The page and the notebook lend the files that somebody chose there with the button “Open a file”, by dropping or by pasting them, and nothing else. At the terminal files below the present folder can be read, and others with `--allow-read <folder>`; to write, rename or delete anything takes `--allow-write <folder>`, also in the present folder (`--allow-write .`). Links and `..` do not lead out. Nothing is written over an existing file unless the person says so: an entry that saves something has the option `OverwriteTarget -> False` and uses `replace` only when it is `True`; `write` refuses by itself. The record names every file that was read as a source, with its size, SHA-256 and the time in UTC. Bytes that are in the question itself (`ImportString`) need no right: keep the part that understands a format apart from the part that opens the file. The gate lends every example two files in memory, `example.txt` (`one`, `two`, each with a line end) and `example.csv` (`a,b`, `1,2`, `3,4`), and room for more; `quod_host::shelf::Shelf` is the same for tests.

**Texts that are pasted** as a whole, such as the lines of a table, fit no phrase. One entry says `.pasted(fn(&str) -> Option<Expr>)`: the call that the text stands for, or nothing. It is asked before all phrases about every text with several lines or with a bracket in front, so it says no at once, and it claims only what can be nothing else, because no other reader is asked afterwards. `area-formats` has the one there is.

**A drawing as a file**: `cx.svg(&e)` gives a `Drawing`, a `Chart` or a graph as the text of an SVG file. Compressed data is packed and unpacked by `quod_area::flate`, which needs to be told how large the result may become.

**Pictures made of points**: `Image[data]` holds a `NumericArray` of kind `"U8"`, rows from above, with 1 (grey), 3 (colours) or 4 channels (colours and how solid they are). `quod_area::pixels::Pixels` reads one, makes one and writes it as PNG. A drawing shows one with the shape `{"image", {{x0, y0}, {x1, y1}}, "the PNG in base64"}`; a large one is made smaller for that, and the value stays whole.

**Drafts.** While somebody drags a point, the picture is computed again as a draft, and once more in full when nothing moves. Ask for the number of steps with `cx.fine(800)`: it gives 800, and a hundred in a draft. Everything else stays the same, above all the axes. `cx.drafts()` tells it for other savings. You need not say anything: a draft is called one wherever it is shown, has no grade, cannot be kept, and may change nothing outside.

**Quantities** can be added, multiplied, raised to powers, compared, sorted and averaged like numbers, with exact factors. **Measured values** are `Around[value, error]`. Each remembers what it was measured from, so that `x - x` is 0 and not 0 ± 0.14.

**Cards of a function** know what it was asked with: in `.cards(&[("Graph", "CurveView[f, x]")])` the names of the parameters stand for the arguments, and `#` for the result. A graph of formulas is the value `Hold[Plot[f, {x, a, b}]]`, `Hold[Plot[f, x]]` for a window where something happens, or `Hold[ContourPlot[...]]`: the library for graphs draws it, and people can move and enlarge it.

**How a kind is said back**: the page repeats what it understood, and a point that is kept as `{1, 2}` should be repeated as `(1, 2)`. A kind says how with `.said(fn(&Expr) -> String)`; without it the value is printed as it is.

**Pictures** are made with `draw::Picture` and its named colours. They are data, with a sentence for people who cannot see them. A place that can be pulled is a `handle`: a point, the line, path or plane it can move on, and what changes in the call. Pulling it computes the call again and draws the new picture; the page does nothing on its own.

**Points in the plane that can be pulled**, as in `ConstructionPlot`: one handle with `Way::Plane` for each point, and behind each `.grip(say!("the point {name}", name), Some([1, 2]))`: what it is called, and the grid that it keeps to, here halves. Where the picture has a mark of its own, such as the name of a vertex, `.bare(...)` does the same without a ring over it. The page takes the mouse, a finger and the keyboard, all in one place, `drawing` in `web/cards.js`: around the small circle there is a larger one that a finger can hit, of two points close together the nearer one is taken, Tab goes from point to point, the arrow keys move one step of the grid and with Shift four. A step works for a line, a path and a slider as well: the keys then go from one number to the next, and round a closed path without an end. After every move the sentence of the picture (`say`) is read out, so put into it what has changed. Hold the window still while somebody pulls: the call needs an option such as `Frame`, and the handle sets it to the window that is there. If two things follow from a point, such as the two crossings of a line and a circle, choose between them by a rule that does not depend on where the points were before, and say the rule.

**What an answer rests on** (`Basis`): `Exact` only for exact arithmetic, never with a machine number on the way; `Certified` for computed bounds; `Machine`, `Sampled`, `Sourced`. `Sourced` is for what is read from a table: a call with names only then says so on the page. A call with an amount says that it was worked out. Two words correct this where it is wrong: `.read_off()` where a bare number is a name in the table (`WebStatus[404]`), `.worked_out()` where the entry calculates from names alone (the distance of two airports). "Proved" cannot be claimed: only the checker gives it, for a `Claim::Whole`, which says what makes any answer right.

### The rules of a working

A line of a working names the rule that made it, and that name is an entry:

```rust
Entry::rule("CommonDenominator", "write both fractions with the same denominator", "a_/b_ + c_/d_", "(a d)/(b d) + (c b)/(b d)").hint("Which number is a multiple of both denominators?")
```

The sentence stands on the page beside the line, so it says what is done, not why it is clever. The hint is what a teacher would say to somebody who is stuck: it leads to this step and does not take it. A rule of another area is named like one of your own; `cx.rule(name)` gives its sentence and its hint.

Every rule has a page of its own with its sentence, its hint and an example. The example is the first one of your area whose working names the rule; if there is none, or a plainer one, give the rule one itself, a call with its value, `.examples(&[("Call[...]", "value")])`. `check` finds a rule that no example uses, a name in `.step(` or `Line::new(` that is no entry, also in a branch that no example comes to, and `cargo test -p quod-all --test rules` looks at all areas at once.

## Tables of facts

```text
#edition	2026-12
#source	NASA/JPL Solar System Dynamics	NASA data, free to use with credit	2026-12-23
#source	NASA Planetary Fact Sheet	US government work, public domain	2026-12-23	MeanTemperature
key	names	MeanRadius:km:mean radius,radius	MeanTemperature:degC:mean temperature
Mars	mars	3389.50	-65
```

A column is `Name:unit or kind:words,words`. Without a unit it is a number: `BoilingOrder::order,rank`, with nothing between the two signs. `Name:Integer:words`, `Name:Text:words` and `Name:Shire:words` (a row of another table) are the others.

The first source stands for all columns that no other line names. A figure that is true for a year has it behind a sign: `68287487@2025`; the page then says so. A missing figure is an empty field, never `n/a` or 0. Only the key is unique: two towns may share a name, and the page asks which is meant.

A table costs nothing until somebody asks for it. At the start only the names of the columns are read; the rows are unpacked for the first question that needs one of them. So a table can be long, but an area must not look through its own rows in order to say whether it understands a text: that would unpack them for every question. The names of cities have a small file beside them (`cities.marks`, made by `cargo run -p quod-facts --example marks`) which says "surely not a city" without the table; it is made again whenever the table changes, and a test compares the two.

**A table that few questions need is a pack.** Put `pack!` where `include_str!` would be, and one word more:

```rust
static ZONES: Pack = pack!("zones.txt");          // ZONES.text() is the whole text, for a table that an entry reads itself
Entry::fetched("Prices", "prices by year", &PRICES)   // instead of Entry::packed, for a table of facts
```

The terminal program has the file inside, as before. The page fetches it for the first question that reads it, keeps it for later without a connection, and puts it into a notebook that is saved as one page if that notebook has used it. Nothing else changes: the author writes `ZONES.text()` and gets the text. So do not touch it in order to say whether a question is understood; read it when the answer is computed. A pack is worth its own request from about 20 KB compressed (`gzip -9`), if fewer than one question in fifty needs it. `quod-data packs web/packs areas/* crates/quod-facts crates/quod-prove` in `scripts/build-web.sh` finds every `pack!` in the sources and writes the files, each named after its content, so an old copy is never taken for a new one.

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
9. In formulas write constants as fractions, `Quantity[980665/100000, "m/s^2"]`: `9.80665` is a machine number and takes "exact" away. The gate lists such formulas.
10. Where a mistake can hurt (health, electricity, building, money): a range and the name of the formula, no advice, and no release before a person from the field has read it.
11. No number, unit or drawing that is made up "for now". What is not done is `planned`.
12. If the contract lacks something, change the contract, once, for everybody. Do not build a way around it.

## What an area costs

Next to nothing at the start, however many there are. While `quod-all` is built, its `build.rs` asks the areas for everything that has to be known about all of them at once: which names there are, which words occur in which wording, which entry belongs to which kind. The program carries that index (`quod_host::index`) as bytes and looks things up in it.

A start opens nothing: neither an area, nor a kind, nor a table, nor a function. An entry is opened when a question can mean it, and the index says so.

- **Functions** are made when their name occurs (`quod_kernel::Shelf`). Only definitions for functions of the kernel itself, such as adding two quantities, and names without arguments run at the start.
- **Kinds** are opened by number (`quod_host::table::Kinds`). The index knows their names, what each belongs to, what stands in for what and which can be turned into which. It also knows what the values of each look like, tried with the samples and examples of all areas, so that the kind of an answer is found without asking 700 of them. A build with checks asks them all the same and stops where the two differ: then the kind needs a sample that shows such a value.
- **Tables** are unpacked when a name in the question can be one of theirs.

The first download is the core of the engine; what it lacks the page fetches in parts by subject while it answers ([ARCHITECTURE.md](ARCHITECTURE.md)). So an area adds to the first download only its lines in the index and what the questions in `scripts/hot.js` read of it. Put a question there only if many people ask it. `scripts/build-web.sh` ends with a table of what every area and every crate costs the first download, and fails if the whole is above its limit. The same again without a build is `quod-all size target/costs.tsv web/core.qz 2550000 scripts/sizes.tsv`.

`scripts/sizes.tsv` is what the last join left. A crate or an area that has grown by more than 25 KB since then, or a new one above 25 KB, fails the build as well, because every visitor pays for it. `target/heavy.tsv` says which functions it is, the heaviest first, with the bytes of their code and of the texts and tables that only they name. Mostly it is one of these, and none has to be in the core: a table (make it a pack), a reader that works a text through before it says no (let it look for its words first), a list of texts that is built in code (`vec!` or an array of `String`; make it one text, or a `const` table), a list of names inside a table of everything (a list with only the names is enough to say no), a `pub const` list that several crates use (each gets a copy; make it a `static`), or a value of an unusual form, which every kind of every area is asked about (`SHAPES` in `quod-host`, `table.rs`). Then look which question of `scripts/hot.js` runs it: `node scripts/hot.js why quod_ask.tally` names them. If the growth has to be, the line of the part in `scripts/sizes.tsv` gets the reason behind a tab; a new part gets a line with 0 bytes and the reason. Only whoever joins a wave writes the numbers anew, `quod-all sizes target/costs.tsv > scripts/sizes.tsv`, and the reasons go with it.

An area above some 10 KB there has a table that should be a pack, or a kind that is asked about too many texts. `cargo run --profile quick -p quod-all --example scale -- start` measures the start with none, ours, and up to 200 more areas.

Signatures, wordings, conditions and laws are text, and are parsed when a question comes to them. In release builds a mistake in one would show only then, so test builds and `quod-all gate` parse them all. Do not rely on a user to find it.

## Working on an area

Stay with one command. It runs the gate, plants mistakes, and looks whether your area changes how questions of others are read or what was saved long ago:

```sh
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo run -p quod-all -- check mechanics
```

Measured on four cores that other builds kept busy: after a change in one area 6 seconds to build and 1 to check. After a change in `quod-host` it is half a minute, after one in `quod-area` up to 6 minutes, because nearly everything rests on it; collect what the contract lacks and change it once. The first build of a fresh checkout takes 10 minutes. Take it over from another checkout instead, with the settings above, in 10 seconds:

```sh
scripts/warm.sh ../quod      # copies 2 GB, and only what differs is built again
```

`scripts/test.sh` has the same settings, so it uses what is built already. For questions this build is quick enough. If you measure speed, or ask thousands of questions, `cargo build --profile quick` takes 4 minutes from nothing where a release takes 11, and answers about as fast.

The whole test suite is for whoever puts the areas together, and not for every author after every change: eight of them would build the same programs eight times.

In the browser a `usize` has 32 bits, and `v.len() < 1 << 40` does not even compile there. `cargo check --target wasm32-unknown-unknown -p area-mechanics` tells you in seconds, before whoever joins the areas finds out.

The program ends with 0 if there is no fault, no planted mistake went unnoticed, and nothing changed for others. Faults have to go. "look at" is for you to decide. Beside it:

```sh
cargo run -p quod-all -- page "average degree of 1-2, 2-3"   # the answer as the web page gives it
cargo run -p quod-all -- eval 'GraphDiameter[Graph[{{1, 2}}]]'
cargo run -p quod-all -- gate graphs      # only the checks of the area
cargo run -p quod-all -- teeth graphs     # only the planted mistakes
cargo run -p quod-all -- review graphs    # what a second reader still has to read
```

Once, when you hand in, or when several areas come together:

```sh
cargo run -p quod-all -- lock             # writes how the questions are read
cargo run -p quod-all -- freeze           # at the end of a wave: keeps calls and values as they are saved today
scripts/test.sh -p quod-all               # all of it, for all areas, several test programs at a time
```

**What a change does to answers** shows a file made before it and one made after it: some 25,000 questions, those of the documentation, of the files in `tests` (statements and proofs line by line as well), and a specimen of every entry in `quod-ask`, each with the whole page. Every line in the difference was meant, or it is a fault. `retold` is the same for what the sentences are turned into, without an answer:

```sh
cargo run -p quod-all -- answers before.txt              # ten minutes of one processor, shared out over all there are
cargo run -p quod-all -- answers part.txt ask/units 1/5  # only these files (docs, trust, proofs, specimens ...), and of them every fifth question
cargo run -p quod-all -- answers own.txt @mine.txt       # the lines of a file of your own
cargo run -p quod-all -- retold turned.txt ask           # three minutes for all, seconds without the documentation
```

**Lists that several authors write in** merge by themselves (`.gitattributes`): `settled.tsv`, `everyday.tsv`, `names.tsv`, `order.txt` and the manifest of `quod-areas`. `tests/lists.rs` in `quod-all` refuses what two sides say against each other there. After a merge `scripts/gone.sh "$(git merge-base HEAD^1 HEAD^2)" HEAD^1 HEAD^2` names the lines that one side had taken out and that are there again.

If your area is missing from the answers, the program says why in its first line: an area with a mistake that nothing can be done about is left out, and the others work.

**The gate** tries every example, every wording with every sample of its kinds, every law, formulas in units, in ranges and backwards, and some twenty senseless arguments in every place. It also changes every option and every argument with a default, and lists those that make no difference to anything. It wants a refusal with a sentence, no panic, no long work without `spend`, a source for everything sourced, and results of the promised kind.

**Teeth** change the answers of a function (one more, a thousandth more, the opposite, a part lost) and run its examples and laws. A change that nobody notices is a missing test.

**The lock**, `readings.tsv` in each folder, holds how each question is read today. If a new area changes the reading of an old question, the test fails until somebody has looked at it. Words that two areas want are settled in `crates/quod-all/settled.tsv`, with the reason; the other reading is offered on the page if it has an answer. Two areas cannot have a kind of the same name: the second one is left out, and `check` says so.

**Saved forms**, `frozen.tsv` in each folder, are calls and values as they were saved once. They must be readable for ever and still mean something. Lines are added and never changed.

**The review**, `reviewed.tsv`, is signed by a person who is not the author. Until then the answers of an entry count as "checked" and not as "exact". A change of the entry or its code makes the review due again. The reader looks for what no machine finds: a forgotten condition, a wrong formula with right units whose example was made from the same formula, a figure copied wrongly, a title that promises too much. A program can compare an entry with other programs and may write that down with `program:` in the place of the reader. It is useful, and it is no review: grade and wording stay those of an entry that nobody has read. All that is signed today, nine entries about graphs, is of this kind.

If the gate says "the kernel has ... by now", these functions were planned here and have come into the kernel since. They work already. Change `planned` to `known` and add an example. The other way round, `known` for a name that the kernel does not have leaves the area out, with a list of all such names.

**Laws** compare numbers, quantities and lists with `==`. Between texts and between True and False write `===`: `PalindromeQ[t] === (StringReverse[t] === t)`; the kernel leaves `True == False` as it is.

## Taking part

Everybody who knows a subject is welcome, whatever their title. No programming is needed for the first three.

- **Report a wrong answer.** Send the question, the answer and what is right, with a place to read it up if you have one. This is the most useful thing of all: a wrong answer comes before every new feature.
- **Read and sign an entry.** `cargo run -p quod-all -- review figures` lists what waits. Read the entry and its examples, try it with numbers of your own, and put the printed line with your name and the date into `reviewed.tsv` of the area. Never sign your own entry or one you have not read. If you doubt something, say so instead: that helps as much.
- **Translate.** `graphs.de.tsv` in `areas/graphs/src` shows the form: the name, what it does, and how people ask for it in your language.
- **Write an area.** One folder and one file. This page is all there is to know, and `areas/graphs` is one to copy from.

**Where a mistake can hurt somebody** (health, money, electricity, building) an entry stays off until a person from the field has read it: a doctor or a nurse for doses and body values, somebody who does this work for taxes and loans, an electrician for wires and fuses, an engineer for beams. Write `.expert("an electrician")` behind such an entry, or behind the whole area. Whoever asks is told who has to read it first; `gate` and `teeth` try it all the same. The calculators that are older than the areas (loans and tips in `quod-life`, the body mass index in `quod-facts`) answer already and have had no such reader either: they are first in line.

## The page of a function

`quod-all docs <folder>` writes the documentation from the entries: a page for every name, the examples by topic, the indexes, the search, and the guides and tutorials in `docs/guides` and `docs/tutorials`. `scripts/build-web.sh` puts it into `web/docs`, which is not kept. Nothing on a page is typed twice: every answer is worked out when the page is made. What you write in an entry is what people read, so for a good page:

- **The sentence.** It has to say to somebody who has never heard the name what comes out. "the area inside a line around these corners" is good; "in the order p" only makes sense behind something else.
- **The names of the parameters.** They stand in the call and in the details: `corners`, not `l`. The words of a kind say what may stand there, so give a kind of your own two samples.
- **The first example** is what people see first, before they read. Take the plainest one, and one with a picture if there is one. Then the typical case, then an unusual one. It stands alone at the top, right under the ways to write a call; the others come below, up to 14 in all, the next three at once.
- **An option** needs an example that sets it. It goes under Options.
- **A refusal** needs an example too, `("PolygonArea[{{0, 0}, {1, 1}}]", "refused at least three corners")`. The page shows what the program says, so read whether it helps.
- **`ask`** gives the part "Ask in words" and the words by which the search finds the page. Think of the word a child would type.
- **`cite`, `law` and the certainty** fill "How far to trust it" and "What always holds".

A name of the kernel gets its sentence and its examples from its row there. Where the row says too little they stand in `crates/quod-all/src/docs/names.tsv`; its subject is in `subjects.tsv`, and what an option of a picture does in `options.tsv`. Questions for the examples by topic come from `tests/ask/everyday.tsv`, in the groups and the order of `topics.tsv`, where each group has a line that says what is in it.

Look at your page: `quod help Name` shows it in the terminal, `quod-all docs <folder>` writes all of them. It says which examples do not answer, which links lead nowhere, which names have no sentence or no example, and where the page of the program and the kernel do not say the same. `cargo test -p quod-all --test docs` fails if one of these numbers has grown.

A guide is a text whose first line is `# Title` and whose first paragraph says whom it is for; `order.txt` beside it has the groups and the order. A name in backticks becomes a link, a list of names a table with their own sentences, and a block that begins with ` ```quod ` or ` ```ask ` an example that is worked out and can be changed (` ```quod refused ` for one that shows a refusal). A tutorial is a notebook without its results, and opens as one; a cell that shows a refusal has `refused=yes` in its line.

## Done means

- `gate`: no fault, and you have looked at every line "has several readings" and "look at".
- `teeth`: 0 not noticed.
- At least 30 typical questions stand as examples, half of them with a value from a source of truth outside.
- What you did not build is still `planned`, with its wordings. A name that people try and that will not come is `planned` as well; its sentence begins with "not offered" and says what to ask for instead.
- You hand in with the folder: words that need a line in `settled.tsv`, kinds and units you missed, what you left out, and what you are unsure of.

## Not in the contract yet

Named here so that nobody builds a way around them: several results in one cell and names that live in a cell only; inequalities and best values in `Model` (it finds, it does not optimise yet, and says so); dates on the axis of a chart; the network, for which `fetch` is there and no program gives leave yet; kinds for fields on a mesh.
