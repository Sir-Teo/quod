# Quod

**Try it in your browser: [Ask a question](https://teozeng.dev/quod/), [open the notebook](https://teozeng.dev/quod/notebook.html) or [read the documentation](https://teozeng.dev/quod/docs/index.html).** Nothing to install, no account, and what you type stays on your device.

Quod is a computer algebra system in Rust that says how far each answer has been verified. When it is not sure, it says so or refuses. It is for pupils who want to see the steps and for people who do mathematics for a living.

Ask in plain words or in Wolfram-style code:

| | |
|---|---|
| `integrate x^2 sin x` | the antiderivative, with steps and a graph |
| `solve y'' + y = sin(2x)` | the solutions of a differential equation, proved |
| `60 mph to m/s` | units, with exact legal definitions |
| `chance of at least one 6 in 4 rolls` | the exact fraction, and 1,000 tries for comparison |
| `ph of 0.1 M acetic acid` | worked out from the equilibrium |
| `Prove: if n is odd then n^2 is odd`, and below it your own proof | which lines follow, which don't, and what is still open |
| `fib[n_] := fib[n-1] + fib[n-2]` | a small program |

It runs in a terminal or entirely inside a browser tab. No server, no artificial intelligence, no third-party code.

```
$ quod "simplify (x^2-1)/(x-1)"
read as  Simplify[(x^2 - 1)/(x - 1)]

  x + 1

[proved] The checker proved it, whatever way it was found
valid when  x != 1
```

## Grades

| Grade | Meaning |
|---|---|
| **Proved** | An independent checker proved it. For an integral, the answer was differentiated and shown equal to the integrand. |
| **Exact** | Worked out by rules that always hold, or hold under the conditions shown. No second method confirmed it. |
| **Certified** | Rigorous bounds guarantee every digit. |
| **Sourced** | It follows from the source named with it. |
| **Checked** | Numerical evidence agrees, or machine numbers were used. This is not a proof. |
| **Unverified** | No independent check exists yet, or none succeeded. |

The checker lives in its own crate and shares no simplification or calculus code with the engine. It does share the number, expression and polynomial crates, so a bug there could affect both. "Proved" means checked by this program, not by a formal proof assistant.

For equations, "proved" covers the whole claim: each solution shown is one, and there are no others. If only the first is certain, the grade is "checked" or lower, and the reason line says what was proved.

## Run it

The [live site](https://teozeng.dev/quod/) needs nothing. To run it yourself you need a recent stable Rust toolchain.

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

Then open <http://localhost:8731>. Any static file host works. The engine is WebAssembly in pieces, compressed by our own packer: a core of 2.5 MB that everyday questions wait for, and 250 parts, 11 MB together, of which a question fetches those it needs while the rest follows in the background; the notebook adds 0.5 MB when it is opened, and a question about a town, food or a word fetches the table it needs, less than 1 MB or, for the dictionary, 4 MB. After the first visit both work without a connection.

The first page is **Ask**: one box, and a page for every question with the result, how far it was checked, steps, graphs you can drag and zoom, properties and sources. The address holds the question, so a page can be linked and bookmarked. Any result opens in the **Notebook** (`notebook.html`), which keeps text, mathematics, code and graphics in one document.

The same pages in the terminal:

```
$ quod ask "is 6, 8, 10 a right triangle"
$ quod ask "area between y = x and y = x^2"
$ quod ask --json "half life of carbon-14"
```

Other modes: `quod --steps "..."`, `quod --json "..."`, `quod --batch` (one question per line), `quod --file script.wl`. A calculation can read the files below the folder where you start it. It writes, renames and deletes only with `--allow-write <folder>`.

## What works today

- **Numbers:** exact integers and rationals of any size, factoring, primality, decimals to any precision with every digit guaranteed
- **Algebra:** expand, factor over the rationals (several variables), simplify, partial fractions, Gröbner bases
- **Calculus:** derivatives, integrals, limits, series, sums, with steps for derivatives and integrals
- **Equations:** polynomial, trigonometric, exponential and radical equations, polynomial systems, inequalities
- **Matrices:** determinant, inverse, rank, null space, eigenvalues and eigenvectors
- **Language:** pattern matching, rules, recursion, `Module`/`Block`/`With`, functional operators
- **Units:** conversions with exact legal definitions
- **Graphics:** curves, surfaces, vector fields, polar and parametric plots, that say where a gap or spike could hide
- **Differential equations:** the usual types by name, linear systems, start values, slope fields; every formula is put back into its equation
- **Everyday questions:** money, dates, statistics, geometry, logic
- **Chance:** dice, cards, coins, lotteries, birthdays, medical tests, distributions, random numbers with their seed
- **Tables:** paste one and ask about it: averages by group, rows that fit, joins, gaps, doubtful entries
- **Prices:** what money of earlier years is worth today, inflation, raw materials, pay per hour and year, each with its source and date
- **Words:** meanings, synonyms, rhymes, anagrams, plurals, syllables
- **Heat and weather:** heating, melting, mixing, cooling, wind chill, dew point, boiling at a height
- **Living things:** animals and dinosaurs in figures, heredity, DNA to protein
- **Solutions:** pH, dilution, molarity, reactions balanced, electron configurations
- **Electricity:** Ohm's law, resistors and capacitors in rows and side by side, colour codes, dividers, filters, batteries, with circuit drawings
- **Computers and codes:** sizes of files and screens, network addresses, check digits, colours, characters, QR codes, old ciphers
- **Maps and the Earth:** distances and directions on the ellipsoid, borders, mountains, rivers, lakes, maps; earthquakes, volcanoes, minerals, climate, ages of the Earth
- **People:** lives, public offices, prizes, inventions, first names and surnames, each with its source and date
- **Practising:** exercises on 36 topics at three levels, checked as you type, with hints, solutions and sheets to print
- **Forms and documents:** sliders, menus and ready calculators; notebooks as web page, Markdown or LaTeX
- **Facts with sources:** countries, elements and compounds, constants, planets, distances
- **Lists and texts:** sorting, picking, grouping, comparing; letters, words, palindromes, distances between texts
- **Numbers as they are written:** Roman and other numerals, number words, bases, rounding, scientific notation, floating point
- **School:** tangents, areas, factors, sequences, functions, with the working
- **Figures and motion:** figures and solids worked out from any parts that settle them, with drawings you can pull; force, energy, falling and thrown bodies, friction, orbits
- **The clock:** times in other towns, holidays, week numbers, other calendars
- **Food and home:** what is in a meal, cups to grams, recipes for more people; paint, tiles, concrete, fuel, electricity, sizes of shoes and paper
- **The sky:** sunrise and sunset for a town, phases of the moon, eclipses, seasons, how far a planet is
- **People and countries:** some eighty figures by year with their source, the chance to live to an age, school marks
- **Files:** a pasted table, CSV or JSON becomes a table with charts; workbooks, archives, pictures and sound in the language, with your leave
- **Atoms and light:** isotopes and what is left of them, dating, particles, relativity, black holes; waves, sound levels, lenses, mirrors, colours
- **Places:** states and provinces, counties, airports and their codes, high buildings, bridges, ships and aircraft, languages, each with its source and date
- **Games and puzzles:** sudoku, chess positions, number sequences with one rule that fits, Nim, jugs, magic squares, simple matrix games
- **Networks and families:** shortest ways, round trips, flows, colourings, trees; what your mother's brother's son is to you
- **Vectors and fields:** products, angles, gradient, divergence, curl, line and surface integrals, rotations, decompositions of matrices
- **Statistical tests:** some thirty by name, with what they suppose, the size of the effect, power and sample size
- **Constructions:** with compass and straightedge, step by step; points of a triangle, and whether a statement of geometry always holds
- **Best choices:** the cheapest mix, a suitcase, who does which job, the plan of a project, a tournament; with the reason why nothing is better
- **Curves through points:** lines, splines and 25 named curves, with intervals and what is left over; reading a value back
- **Signals:** Fourier, Laplace and Z transforms, spectra, filters from a specification, peaks
- **Spreadsheets:** formulas as you know them, what each part of one does, and checks that find a typed number among formulas
- **History:** wars, battles, revolutions, treaties and discoveries with their dates; what happened on a day; who was in office then
- **Sport:** rules, sizes of fields, champions, Olympic medals, world records, results of national teams, running paces
- **Stars and space flight:** stars, constellations, planets of other stars, comets, nights of shooting stars, missions, rockets
- **Colours:** names, codes, mixing, contrast, palettes, what a colour-blind person sees
- **Books, films, music, paintings:** who made what and when, casts, prizes, works by a person; forms and metres of verse
- **Music and sound:** chords, scales, keys, transposing, tempo, tunings, heard and saved as WAV
- **Engineering:** beams, sections, stresses, screw threads, gears, wind and water power, figures of materials; no design approval
- **Measured values:** `2.30 ± 0.05` goes through every formula with its error; budgets, rounding, whether two results agree
- **Models of a table:** what goes along with price or churn, with odds ratios, survival curves and what a model supposes
- **Control:** step, Bode and Nyquist, root locus, margins, for which gains a loop is stable, PID
- **Pictures and codes:** crop, turn, scale, colours, blur and edges on your own device; QR and bar codes made and read
- **Circuits:** voltages and currents of any circuit written part by part, in numbers or letters, with diodes, transistors and alternating current
- **Systems in time:** springs, tanks, heaters, motors and thermostats put together from parts, with their equations
- **Water, steam and air:** steam tables, damp air, pressure loss in pipes, pumps, engines as ideal cycles
- **MATLAB-style programs:** small programs with arrays run here, with plots
- **Formulas as code:** in Python, C, Excel and 13 other languages, and lines of code read back
- **Small worlds and lessons:** fourteen simulations with sliders, and lessons in which you try first
- **Statements and sets:** truth tables, always true or not, equivalent or not, Venn drawings, how many are in both
- **Counting modulo a number:** equations, factors, roots and matrices modulo n and in finite fields
- **Curves and patterns:** curves with a name, fractals, tilings, knots
- **Land and solids:** the area of a plot from its corners, points inside or outside, hulls, the nearest shop, solids such as a football
- **Values over time:** moving averages, trend, season, forecasts with their range, waiting lines, old measures
- **Experiments and quality:** plans in random order, control charts, capability, samples, how long things last
- **Groups in data:** clusters, neighbours, decision trees and how good they are, each method by its name
- **First school years:** number line, fractions, blocks, coins, a clock, and long division as different countries write it
- **Puzzles and symmetry:** moves of Rubik's cube, sliding tiles, perfect shuffles, colourings up to turns, permutations, finite groups and their subgroups
- **Equations without solving:** x + y = 5 and xy = 6, what is x² + y²; the equation of a moving point's curve; ideals, with the factors that prove it
- **Whole numbers and curves:** x² - 61y² = 1 with its solutions, sums of squares, class numbers, points on elliptic curves, "which formula gives 0.6931471"
- **Curved space and turns:** Christoffel symbols and curvature of a surface or a metric, straightest lines, quaternions
- **Machines of small steps:** the Game of Life, rule 30, Turing machines, sorting methods as a film, the smallest machine for a pattern such as `(ab)*`
- **In how many ways:** seats, teams, codes, coins, paths and partitions, with the reason, and whether the order counts
- **How sure is it:** from 7 heads in 10, or 12 of 100 against 18 of 110, with what was believed before in plain sight
- **Laws of motion from energies:** double pendulums, beads on hoops, coupled masses: their equations, their modes and a film
- **Fields on a shape:** the temperature in a plate, a plucked string, a drum, a twisted bar, stress around a hole, as a picture, and with an estimate of the error where a mesh was used
- **Trusses and frames:** forces in every bar, beams over several supports, moments of a section; whether something is strong enough is for an engineer to say
- **Numbers on a chip:** 0.1 as Q15, what overflows, rounding noise, whether a filter stays in its range
- **Sending data:** error rates of QPSK and others, capacity of a channel, Hamming and Reed-Solomon codes, link budgets
- **Symmetry:** the point group of ammonia, the 17 patterns of wallpaper, the 230 space groups, planes and X-ray angles of crystals
- **Certificates:** "certificate for 2^127 - 1 is prime" gives a file that a small separate program checks
- **Other areas:** molecules
- **Is it always true?** "is it true that (a+b)^2 = a^2 + b^2" gets numbers for which it fails, or a [proof file](proof/README.md) that two small checkers and Lean 4 can read, or "I can't tell". What rests on a law of nature is called *follows*, and the law is named
- **Your own working:** pasted line by line, it finds the first line that does not follow

## What doesn't yet

Quod covers a small part of what Mathematica, Wolfram|Alpha or MATLAB do. [The plan](docs/PLAN.md) says what comes in which order, and what stays out. Some names and wordings are already understood and answered with "This cannot be computed yet". Questions about the body (energy use, pulse, due dates, laboratory values) are built and switched off until a doctor or a nurse has read them. Yields of bonds and prices of options wait for somebody from that field, voltage drop, wire gauges and three-phase power for an electrician, doses of radiation for somebody from radiation protection. Missing so far: partial differential equations beyond heat and waves on a line and the resting temperature in a plate, many nonlinear differential equations, files of MATLAB, the properties of refrigerants, and much world knowledge of the Wolfram|Alpha kind. Some of what Ask answers, such as 3D plots, the notebook cannot draw yet. See the [roadmap](docs/ROADMAP.md).

## Tests

```bash
scripts/test.sh          # cargo test --workspace does the same, one program after another
```

`scripts/check.sh` runs everything that has to hold before a version is published: these tests with the gate over all areas, the second proof checker, the web pages in a browser, the comparison with SymPy and, where they are installed, with the [other free programs](tests/judges/README.md). It runs on our own machine; GitHub only builds and publishes the web pages.

The web pages are tested in a real browser. This asks 52 questions on a small light and a large dark screen, saves a notebook without a connection, and fails on errors, sideways scrolling, missing labels, poor contrast or a request to another server. It needs [Playwright](https://playwright.dev) for Node:

```bash
sh scripts/build-web.sh && node scripts/check-web.js
```

`cargo run -p quod-all -- depth` counts how many tasks of each field are solved, refused and answered wrongly: [how deep Quod goes](docs/DEPTH.md).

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
| `quod-proof` | the checker of [proof files](proof/FORMAT.md), which needs nothing else from Quod; also a program, `quod-proof FILE` |
| `quod-prove` | reads statements and proofs line by line, looks for numbers against them and for proofs, and writes proof files, also for Lean 4; nothing in it is trusted |
| `quod-kernel`, `quod-code` | the [evaluator](docs/FOUNDATION.md), in which every value carries its conditions, and compiled numerics |
| `quod-bridge` | what the kernel does not have itself, from the engine and the specialised crates; replies as screens show them |
| `quod-engine` | older calculus, solvers and checks behind the bridge; plain-English input |
| `quod-ask` | [questions in everyday words](docs/ASK.md), answered with a page; joins the crates below |
| `quod-story` | reads word problems by a grammar, as a second reader beside those of `quod-ask`; an answer has a grade only if both agree |
| `quod-area`, `areas/*` | [subjects](docs/AREAS.md) such as figures, graphs or planets: one folder and one list of entries each |
| `quod-areas`, `quod-host`, `quod-all` | list the areas, join them to the kernel, read questions, build pages, check every entry |
| `quod-data` | tables of facts: format, sources, a tool that makes and packs them |
| `quod-cli` | the `quod` command |
| `quod-wasm` | the engine as a WebAssembly module |

Specialised crates, each usable by itself:

| Crate | Job |
|---|---|
| `quod-work` | checks a page of working and finds the line where it breaks |
| `quod-life` | everyday questions: money, dates, chance, statistics |
| `quod-facts` | countries, elements, chemistry, constants and planets, with sources |
| `quod-special` | Gamma, Bessel, zeta and other special functions with error bounds |
| `quod-integrate` | antiderivatives by the Risch method and special forms |
| `quod-numeric` | numerical integrals, roots, optimisation, differential equations, matrices |
| `quod-graphics` | plots in two and three dimensions |
| `quod-document` | the notebook as a value: its file, its cells, its controls, export |
| `quod-notebook` | notebooks with an engine, saved as single files |
| `quod-reals` | exact real algebra, `Reduce` and quantifiers |
| `quod-sums` | sums, recurrences and transforms |

Each crate can be used on its own. [How it works](docs/ARCHITECTURE.md) explains the design, [the foundation](docs/FOUNDATION.md) the lower layers, [areas](docs/AREAS.md) how to add a subject.

## Licence

[MIT](LICENSE). Use it, change it, ship it.

The facts in `crates/quod-facts/data` (countries, elements, constants, planets) come from public sources and keep
their own terms, mostly CC BY 4.0, which asks for visible credit. They are listed in
[DATA-LICENSES.md](crates/quod-facts/data/DATA-LICENSES.md). The tables of the areas name their sources in their first lines. The site credits all of them in `web/credits.html`; a test fails if one is missing there.

The figures of materials in `areas/heat` were read in works of the United States, which are in the public domain, and in the data sets of
EnergyPlus under its BSD licence. `areas/heat/src/matter.rs` names the source of each figure.

The events in `areas/chronicle` and the champions and medals in `areas/sport` come from Wikidata (CC0) and from facts looked up one by one;
the `DATA-LICENSES.md` of each area names every source.
