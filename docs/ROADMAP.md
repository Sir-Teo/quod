# Roadmap

**The goal: everything people use Mathematica and Wolfram|Alpha for, and what MATLAB, Desmos, GeoGebra, Excel, R and Mathcad add to it, in one free system.** They are the starting subset, not the finish line.

Quod is not a chatbot and contains no AI. It computes. Everything in it is our own Rust, with no third-party crates.

## One system, three doors

| Door | For | What it is |
|---|---|---|
| **Ask** | anyone | One box. A structured page: how the question was read, the result, plots, other forms, steps, properties, sources |
| **Notebook** | serious work | Text, mathematics, code and live graphics in one document |
| **Language** | programmers | The Wolfram-style language on the command line, as a Rust library and as WebAssembly |

They share one engine and one kind of result. Any answer of Ask opens as a notebook cell today; asking about a cell in plain words comes next. Wolfram sells these as separate products.

## What goes beyond both

1. **The document carries its engine.** A notebook saves as a single HTML file with Quod inside. Anyone can open it, change a number and re-run it, offline, with nothing to install, and years from now it still computes the same answers.
2. **Answers are maps, not formulas.** `Integrate[x^n, {x, 0, 1}]` is `1/(n+1)` for `n > -1` and diverges otherwise. Say so, and draw it.
3. **Never a dead end.** Exact form, else digits that are guaranteed, else a labelled estimate, else a useful refusal.
4. **Questions about results.** `Why[%]` gives the argument, `When[a == b]` the exact condition that makes it true, `Sources[%]` the data behind it.
5. **Facts are values.** `population of France / area of France` carries units, date, source and uncertainty through the arithmetic.
6. **Results you can take hold of.** Drag a root, a payment or a point on a curve and the inputs solve backwards.
7. **Every result can leave.** As Rust, C, WebAssembly, LaTeX, SVG, or a link that recomputes itself.

## The map

| Area | Mathematica has | State here |
|---|---|---|
| Honest grading | no equivalent | works: every result says how far it was checked |
| Algebra, calculus, equations | very deep | good basics, with an integrator by the Risch method |
| Special functions | very deep | rigorous, any precision; answered in Ask |
| Exact reals, inequalities, `Reduce` | deep | works for polynomials; answered in Ask |
| Matrices, optimization, FFT | very deep | the first two answered in Ask |
| Ordinary differential equations | very deep | the usual textbook types by name, linear systems, start values, slope fields; every formula is put back into its equation |
| Statistics, probability, finance, dates | deep | first versions as areas: distributions, dice, cards, tests; prices of earlier years; the rest answered in Ask |
| Chemistry, constants, planets, countries | very broad | a core with sources, answered in Ask; pH, dilution and balanced reactions as an area |
| Heat, living things, words | very broad | first versions as areas: gas and weather formulas, animals and heredity, an English dictionary with rhymes and anagrams |
| Stories with numbers, from school and daily life | broad in Wolfram\|Alpha | read twice, by known turns of speech and by a grammar; only what both come to gets a grade, and the page shows how the sentences were read |
| Tables that people paste | broad | first version: groups, filters, joins, gaps, and questions in plain words |
| 2D and 3D graphics | excellent | live in Ask; the notebook draws in 2D; charts with options that are used or refused by name |
| Notebook | excellent, paid | works in the browser and saves as one file; computes with the kernel and all areas |
| Kernel: packed arrays, compiled functions, parallelism | good | built; everything runs on it, much of the calculus still through the older engine behind it |
| Transforms, recurrences, hypergeometric sums | deep | basics answered in Ask |
| Partial differential equations | good | next |
| Graphs, geometry, mechanics | broad | first versions as areas: figures and motions solved from any parts that settle them, shortest paths |
| Lists, strings, numerals, clock | broad | first versions as areas, asked in plain words; time zones and calendars with their edition |
| Files and formats | broad | first versions: CSV, JSON, XML, workbooks, archives, pictures and sound as values, both ways; files only with leave. MATLAB files are next |
| Daily life: food, home, sky, society | broad in Wolfram\|Alpha | first versions as areas, with their sources |
| Assumptions and proof export (Lean) | partial | works for statements about numbers and formulas: a [proof file](../proof/README.md) for two small checkers and for Lean 4; also proofs of your own, line by line; certificates for primes, factorisations, derivatives, integrals, sums and limits |
| Maps, the Earth, people | very broad | first versions as areas: distances, borders and maps of our own; earthquakes, volcanoes, climate; lives, offices and prizes |
| Electricity, computers and codes | broad | first versions as areas: circuits of one source, colour codes, filters; addresses, check digits, characters, QR codes |
| Exercises | in a product of its own | first version: sheets on 36 topics, answers judged for value and form, hints |
| Controls and documents | excellent | first versions: forms and sliders on every page, notebooks as values and as web page, Markdown or LaTeX |
| Best choices, curves through points, signals, spreadsheets | broad | first versions as areas: linear and whole-number planning with the reason why nothing is better, 25 curves by name with intervals, transforms and filters, more than 150 functions of spreadsheets and the checking of files |
| History, sport, stars and space flight, colours | very broad | first versions as areas, each table with its source and date; no leagues and no live results |
| Books, films, music, paintings | very broad | first version as an area: some 11,000 works from free data; no plots, lyrics or ratings |
| Sound | broad | first version: tones, chords, scales, tempo, heard, drawn and saved as WAV. Reading sound files is next |
| Engineering | broad | first version: beams on two supports, sections, stresses, threads, gears, figures of materials with their range; no design approval, and no load that something "may" carry |
| Measured values, statistical models | deep | first versions: error budgets, rounding, agreement; linear, logistic, Poisson and Cox models and survival curves on the columns of a table |
| Control | very deep | first version: step, Bode, Nyquist, root locus, margins, for which gains a loop is stable, PID, state feedback |
| Images | broad | first version: open, size, crop, turn, scale, light and colour, blur, edges, comparing, QR and bar codes made and read; nothing guesses what a picture shows |
| Circuits, systems in time | deep | first versions: direct and alternating current in fractions and letters, diodes and transistors by simple laws, what happens on switching; masses, tanks, heaters, motors and block diagrams with events. No Modelica files, no models of makers |
| Steam, air, pipes | broad in special programs | first version: water and steam by IAPWS-IF97, damp air, pressure loss, pumps, ideal cycles; refrigerants later |
| Programs with arrays in the notation of MATLAB | the original | first version: the everyday functions and plots of a small program, computed by Quod itself; no classes, windows or toolboxes |
| Formulas as code | broad | first version: formulas and fits written for 16 languages, and lines of those languages read back with the meaning they have there |
| Small worlds and lessons | broad in products for schools | first versions: fourteen simulations with sliders and their equations, twenty lessons with hints, marking and notes for the teacher |
| Statements, sets, residues, finite fields | deep | first versions: truth tables, normal forms, Venn drawings, counting with sets; arithmetic, equations, polynomials and matrices modulo a number or over a finite field. No p-adic numbers |
| Curves with a name, fractals, tilings, knots | very broad | first version: named curves and surfaces with their equations, lengths and areas; fractals, tilings, polynomials of knots, zeros and integrals of special functions |
| Regions and meshes | very deep | first version: plots of land, membership, area, hulls, triangles, cells, solids with a name, meshes from files. Solids are not cut out of each other yet |
| Values over time, waiting lines | deep | first version: averages, trend, season, forecasts with a range, Markov chains, desks and queues, measures of former times. No ARIMA |
| Experiments and quality | broad in special programs | first version: plans, control charts, capability, gauges, sampling, how long things last |
| Permutations and groups, ideals | deep in special programs | first versions as areas: subgroups up to 240 elements, all groups of an order up to 47 but 32, colourings by Burnside's lemma; elimination, membership with factors, curves without their parameter. Characters and a solver for the cube are next |
| Whole numbers, quadratic fields, elliptic curves | very deep | first version: Pell equations, class numbers and units, sums of squares, reduced lattices, points and torsion of curves, the rank as two bounds; what rests on a conjecture says so. No fields of higher degree |
| Tensors, curved space, quaternions | deep | first version: from a metric the Christoffel symbols, Riemann, Ricci and scalar curvature and the straightest lines; curvature of surfaces; turns in space. Signs and the order of indices are named |
| Automata and algorithms | very broad | first version: cells in one and two dimensions, Turing machines, growing words, random walks, sorting and searching step by step, smallest machines for patterns |
| Counting | broad | first version: some thirty kinds of questions in plain words, partitions, tableaux, paths, rules found for a sequence and proved where they can be. No generating functions as values |
| Bayes for own models | deep | first version: shares, rates and means in closed form or by bounded integration, two of them compared, whole models by sums or seeded samples; the prior is always shown. No models with levels |
| Motion from energies | good | first version: equations of Lagrange and Hamilton, constraints, kept quantities, small oscillations, films of up to three joined pendulums |
| Heat, waves and stress on a shape | very deep in special programs | first version: the resting temperature in flat plates with straight sides, heat and waves on a line held at both ends, twisted bars of any cross-section, drums, pulled sheets and the stress round a hole; what a mesh gives has an estimate of its error. No solids in space, contact or flow |
| Trusses, frames, sections | deep in special programs | first version: forces in trusses, beams over several supports and plane frames, exact where the numbers are; figures of sections. It never says that something is strong enough |
| Numbers with a fixed point | deep, with code for chips | first version: values as Q15 and the like, overflow, rounding noise, filters with rounded coefficients and a bound for what they can reach |
| Transmission | very deep | first version: error rates, capacity, Hamming, Reed-Solomon and convolution codes, check sums, line codes, link budgets. No fading channels |
| Symmetry of molecules, patterns and crystals | special programs | first version: point groups with their characters, the 17 wallpaper and 230 space groups from their own generators, planes, spacings and X-ray angles. No files of crystals |
| Groups and rules learned from data | very broad | first version, each method by its name: k-means, trees of clusters, density, neighbours, principal components, decision trees and forests, and how good they are on new rows. No neural networks |
| Pictures for the first school years | other products | first version: number line, fractions, blocks, tiles, clock, coins and the written methods, which can be pulled |
| Live feeds: weather, markets, sport | licensed data | not planned; needs paid sources and a server |

## Projects that stand alone

The number library, the plotter, the checker, the fact packs and the notebook format are separate crates that others can use without the rest. Two larger ideas come after the notebook: **Sheet**, a spreadsheet whose cells hold exact values, units and unknowns (the area `sheet` is its first part: formulas, checks, files and a sheet to type into), and **Forge**, which turns a formula into fast code with a stated error bound.

## Order of work

1. **No wrong answer with a badge.** The trust gate (`tests/trust`) blocks everything else.
2. **The foundation.** One kernel that every engine is written against, before any of them is joined to it: fast exact numbers, compact expressions, packed arrays, a real evaluator, assumptions, and results that carry their conditions and evidence.
3. **Ask**: the new engines joined behind one box. The page is there: live graphs, steps, sources, links, use without a connection. Next: more questions understood.
4. **Notebook** with live 2D and 3D graphics, and single-file documents.
5. **Breadth**, in eleven waves of areas: [the plan](PLAN.md) lists all 85, what each covers first and what stays out. All eleven are built, but for income tax.
6. **Depth**, area by area after that, with a published score: solved, refused, wrong.

"Better than Mathematica" is a claim to be earned with that score, so it is not made anywhere yet.
