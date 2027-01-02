# The plan: breadth first, in waves

Quod should do what people use Mathematica, Wolfram|Alpha, MATLAB, Desmos, GeoGebra, Excel, R and Mathcad for. This is the order in which subjects are added. Each is an [area](AREAS.md): one folder, one author, one second reader. Anybody who knows a subject can [take part](AREAS.md#taking-part). The plan has no dates.

Breadth comes first: a first version of every area before a deep version of any. A first version answers the usual questions, refuses the rest with a sentence, and passes the same checks as everything else. Depth follows area by area.

## The waves

| Wave | Areas | Subject |
|---|---|---|
| 1 | lists, strings, school, numerals, figures, mechanics, body, clock | what everybody types first |
| 2 | layout, plots, files, formats, society, home, sky, food | the look, the files and the day |
| 3 | tables, chance, prices, words, heat, nature, solutions, equations | numbers from the world, science at school, differential equations |
| 4 | electricity, controls, documents, maps, earth, people, computing, practice | living documents, the Earth and its people, practising |
| 5 | nuclei, waves, places, games, graphs, vectors, tests, constructions | matter, waves and places; networks, vectors, tests, constructions |
| 6 | chronicle, sport, space, colours, signals, choices, fits, sheet | the world remembered; signals, best choices, fits, the sheet |
| 7 | arts, sound, engineering, tax, measuring, models, feedback, proofs | arts and sound; measuring, models, control, evidence |
| 8 | images, circuits, fluids, machines, marrays, code, worlds, lessons | pictures, circuits, fluids and machines, MATLAB files, lessons |
| 9 | logic, curves, regions, series, domains, clusters, trials, tiles | mathematics further on: logic, curves, regions, series, residues |
| 10 | groups, ideals, numberfields, tensors, automata, counting, belief, motionlaws | modern algebra, chance and motion in depth |
| 11 | meshes, frames, fixed, links, symmetry | fields on meshes, frames, transmission, symmetry |

Beside waves 1 and 2 the kernel gets what areas cannot give it: messages, packages, contexts, missing values, time limits, names and attributes, held expressions, tests written in the language.

Libraries come beside a wave, at most two at a time: reading spreadsheet formulas and files (before wave 6), reading MATLAB files (wave 8), events and samples in time (wave 8), rings and matrices over them (wave 9).

The order follows one rule: everyday questions first, and in every early wave something for daily life, for school and for work. Specialist subjects come later; none is dropped.

## What is there today

The areas of waves 1 to 11 are built and joined, but for `tax`, whose tables need a person who keeps them every year. Counted with `cargo run -p quod-all -- score`:

| Wave | Area | Names | of these planned | Wordings | Examples |
|---|---|---|---|---|---|
| 1 | `lists` | 173 | 11 | 255 | 305 |
| 1 | `strings` | 134 | 18 | 248 | 273 |
| 1 | `school` | 217 | 38 | 296 | 478 |
| 1 | `numerals` | 155 | 12 | 284 | 442 |
| 1 | `figures` | 107 | 2 | 164 | 248 |
| 1 | `mechanics` | 129 | 1 | 393 | 302 |
| 1 | `clock` | 89 | 2 | 163 | 253 |
| 1 | `body` | 77 | 77 | 130 | 142 |
| 2 | `layout` | 13 | 6 | 36 | 27 |
| 2 | `plots` | 27 | 12 | 96 | 36 |
| 2 | `files` | 61 | 15 | 54 | 119 |
| 2 | `formats` | 31 | 1 | 44 | 133 |
| 2 | `society` | 36 | 4 | 115 | 93 |
| 2 | `home` | 79 | 3 | 260 | 189 |
| 2 | `sky` | 59 | 4 | 162 | 98 |
| 2 | `food` | 37 | 3 | 121 | 107 |
| 3 | `tables` | 40 | 1 | 2 | 150 |
| 3 | `chance` | 96 | 1 | 209 | 256 |
| 3 | `prices` | 40 | 4 | 95 | 136 |
| 3 | `words` | 36 | 2 | 101 | 147 |
| 3 | `heat` | 81 | 1 | 222 | 192 |
| 3 | `nature` | 60 | 4 | 154 | 173 |
| 3 | `solutions` | 80 | 7 | 182 | 231 |
| 3 | `equations` | 25 | 6 | 35 | 70 |
| 4 | `electricity` | 105 | 9 | 320 | 218 |
| 4 | `controls` | 55 | 22 | 88 | 108 |
| 4 | `documents` | 60 | 30 | 77 | 65 |
| 4 | `maps` | 45 | 1 | 158 | 120 |
| 4 | `earth` | 49 | 2 | 177 | 136 |
| 4 | `people` | 84 | 4 | 384 | 142 |
| 4 | `computing` | 64 | 2 | 175 | 144 |
| 4 | `practice` | 20 | 5 | 55 | 101 |
| 5 | `nuclei` | 101 | 5 | 261 | 199 |
| 5 | `waves` | 79 | 3 | 215 | 140 |
| 5 | `places` | 57 | 2 | 213 | 167 |
| 5 | `games` | 70 | 3 | 182 | 239 |
| 5 | `graphs` | 92 | 4 | 161 | 271 |
| 5 | `vectors` | 96 | 1 | 146 | 237 |
| 5 | `tests` | 61 | 1 | 173 | 300 |
| 5 | `constructions` | 55 | 3 | 74 | 186 |
| 6 | `chronicle` | 42 | 2 | 166 | 89 |
| 6 | `sport` | 68 | 3 | 295 | 225 |
| 6 | `space` | 79 | 4 | 285 | 135 |
| 6 | `colours` | 51 | 2 | 128 | 114 |
| 6 | `signals` | 57 | 3 | 63 | 128 |
| 6 | `choices` | 40 | 4 | 86 | 94 |
| 6 | `fits` | 38 | 2 | 64 | 104 |
| 6 | `sheet` | 23 | 1 | 29 | 65 |
| 7 | `arts` | 69 | 8 | 186 | 90 |
| 7 | `sound` | 88 | 2 | 217 | 271 |
| 7 | `engineering` | 81 | 15 | 185 | 128 |
| 7 | `measuring` | 29 | 3 | 67 | 122 |
| 7 | `models` | 41 | 4 | 28 | 147 |
| 7 | `feedback` | 54 | 7 | 108 | 133 |
| 7 | `proofs` | 28 | 0 | 55 | 79 |
| 8 | `images` | 76 | 7 | 141 | 166 |
| 8 | `circuits` | 45 | 4 | 98 | 97 |
| 8 | `fluids` | 76 | 3 | 161 | 211 |
| 8 | `machines` | 44 | 4 | 75 | 97 |
| 8 | `marrays` | 6 | 0 | 14 | 57 |
| 8 | `code` | 30 | 3 | 68 | 97 |
| 8 | `worlds` | 32 | 6 | 102 | 99 |
| 8 | `lessons` | 24 | 3 | 58 | 106 |
| 9 | `logic` | 48 | 0 | 84 | 130 |
| 9 | `curves` | 70 | 6 | 129 | 183 |
| 9 | `regions` | 78 | 4 | 124 | 229 |
| 9 | `series` | 42 | 2 | 110 | 198 |
| 9 | `domains` | 55 | 2 | 62 | 129 |
| 9 | `clusters` | 65 | 9 | 94 | 194 |
| 9 | `trials` | 54 | 3 | 112 | 243 |
| 9 | `tiles` | 37 | 1 | 90 | 110 |
| 10 | `groups` | 78 | 1 | 176 | 236 |
| 10 | `ideals` | 24 | 0 | 40 | 88 |
| 10 | `numberfields` | 67 | 3 | 140 | 213 |
| 10 | `tensors` | 73 | 4 | 151 | 173 |
| 10 | `automata` | 74 | 4 | 128 | 170 |
| 10 | `counting` | 74 | 4 | 96 | 230 |
| 10 | `belief` | 40 | 4 | 71 | 138 |
| 10 | `motionlaws` | 41 | 2 | 90 | 112 |
| 11 | `meshes` | 29 | 3 | 51 | 40 |
| 11 | `frames` | 24 | 5 | 43 | 26 |
| 11 | `fixed` | 26 | 2 | 72 | 99 |
| 11 | `links` | 68 | 4 | 165 | 215 |
| 11 | `symmetry` | 74 | 3 | 185 | 232 |

`layout` and `plots` look small because the values they add, such as `Style` and `PieChart`, are counted as kinds of things and not as names.

`body` is switched off as a whole until a doctor or a nurse has read it: its questions are understood, and the answer says who has to read it first. Only the body mass index is answered, by the older reader. What is planned is understood and refused with a sentence. Of wave 2 these are left: where a star stands at an hour, maps of the sky, and passes of satellites (`sky`); flags, crime, armed forces and forecasts (`society`); depth of field, curtains and roof tiles (`home`); losses in cooking, glycaemic index and substitutes (`food`); 12 further kinds of charts (`plots`); streams and running other programs (`files`); MATLAB files (`formats`).

Of wave 3 these are left: example tables until a person has read their licences (`tables`); named lotteries and Markov chains (`chance`); income tax, which every country changes every year (`prices`); word origins and other languages (`words`); radiation between surfaces and walls of several layers (`heat`); what animals eat and where they live (`nature`); solubility, equilibrium constants, cell voltages, half reactions, drawings and names of molecules (`solutions`); partial, delayed and boundary eigenvalue problems, and the methods of Lie and Kovacic (`equations`). Yields of bonds, prices of options and how long savings last (`prices`) are built and switched off until somebody from the field has read them.

Of wave 4 these are left: the resistor for a LED of which only the colour is known, lead batteries emptied quickly (`electricity`); keys and certificates, a cron line from words (`computing`); distances and times by road (`maps`); tides and the earthquakes of the last days (`earth`); what a first name means (`people`); clocks, points pulled in a picture, films and forms with two ends or two directions (`controls`); slides, looks of one's own, and every command that reaches into the notebook that is open (`documents`); mixed sheets, sheets by school year, word problems and guided work (`practice`). What a person owns and private lives stay out. Voltage drop, the resistance of a wire, wire gauges and three-phase power are built and switched off until an electrician has read them; for the size of a cable or a fuse Quod only says that an electrician has to answer.

Of wave 5 these are left: activities along a decay chain, cross sections, orbitals of molecules (`nuclei`); several lenses in a row, noise through a wall, the lines of glowing gases (`waves`); postcodes outside the United States and street addresses (`places`); the best move in chess and Rubik's cube (`games`); a small graph inside a large one, colours of edges, the cheapest flow, communities (`graphs`); the Jordan form and vector potentials (`vectors`); two causes at once, Tukey's test, survival times, equivalence (`tests`); loci, circles that touch three circles, folding (`constructions`). The dose at a distance and behind a shield is built and switched off until somebody from radiation protection has read it. Unlike the plan above, `places` has counties and postcodes for the United States only, takes the speakers of languages from Unicode CLDR and not from Glottolog, and has no dams or railways.

Of wave 6 these are left: causes of events, numbers of the fallen, and texts from archives (`chronicle`); leagues and clubs, and who won each event of the Olympic Games (`sport`), because no free source was found; satellites that are up now, launches to come and people in space today, which need the network (`space`); names of paints, which belong to their makers, the main colours of a photo, and colour profiles (`colours`); filters with equal ripple, continuous wavelets and the convolution of two formulas (`signals`); quadratic and cone problems, large models and the timetable of a school (`choices`); smoothing point by point and B-splines (`fits`); books of several sheets as one value, and pivot charts (`sheet`). Unlike the plan above, `colours` can show a picture as a colour-blind person sees it, and the 1,166 events of `chronicle` are those with articles in the most languages, not 10,000. Since wave 7 `chronicle` and `sport` rest on tables that are free for every use, mostly Wikidata, and hold nothing of Wikipedia any more, and the cells of a sheet can be typed into.

Of wave 7 these are left: income tax as a whole (`tax`): every country has rules of its own that change every year, so its tables need a person who keeps them, and until there is one the question is understood and refused; how many words a book has, on which album a song is, what a film took, plots, lyrics and ratings, which have no free table or belong to others (`arts`); notes on a staff and MIDI files (`sound`); the torque of bolts, clearance holes, wrenches, fits such as H7/g6 and rolled shapes, whose tables are not free, trusses, beams on more than two supports, fatigue and welds, and what a beam, a bolt or a hook may carry, which stays with those who are answerable for it (`engineering`); several results with common errors, other shapes than the bell curve through a formula, tests between laboratories (`measuring`); mixed models, robust errors, weights of surveys, competing risks (`models`); delays in a loop, best gains, the Kalman filter, answers to any input, lead and lag, the Nichols chart (`feedback`); certificates for inequalities of any shape and for geometry (`proofs`).

Still to come with wave 3: joining the readers of the older crates into the areas that now answer the same questions, and retiring them; and a pass over the questions that Ask reads in an odd way, whose answers now say what was read.

Of wave 8 these are left: reading a text in a picture, naming what it shows, faces, taking away a background, turning points into lines and drawings into points, which are refused with a sentence, the first four because nothing in Quod guesses (`images`); signals of any shape in time, the gain for small signals, noise, and gates (`circuits`); refrigerants and their cycles, until a person has read the licence and the papers of the coefficients, and open channels (`fluids`); bodies in space, dry friction, dead times and files of Modelica (`machines`); complex numbers, lists of structs, tables, patterns of texts, files, pictures with three axes and differential equations in the notation of MATLAB, and files of its own kind (`marrays`); running a program in other languages than that one, writing a program for a wish, and filters as code (`code`); a double pendulum and worlds with rules of one's own (`worlds`); profiles that leave functions out, lessons in other languages than English, lessons put together by a teacher, and a teacher who has read the twenty that are there (`lessons`). The results of MATLAB code were compared with NumPy where both mean the same, not with MATLAB or GNU Octave, which were not at hand.

Of wave 9 these are left: proofs of statements over sets of any kind and with quantifiers inside each other, and circuits of gates (`logic`); numbers written by the powers of a prime, polynomials in several letters modulo others, and elliptic curves (`domains`); the functions of Meijer, Mathieu, Heun, Struve and Lerch, links, and a knot from the crossings of its drawing (`curves`); solids put together or cut out of each other, cells as a mesh, meshes of regions that a rule gives, and dividing land into equal parts (`regions`); ARIMA models and differential equations with chance in them (`series`); a Weibull distribution fitted to times of failure, plans that a computer searches, and the printed tables of standards, which are protected (`trials`); mixtures of normal curves, support vectors and boosting (`clusters`, where six more names are counted as planned that will not come: `Classify`, `Predict`, `FindClusters`, `DimensionReduce`, `NetTrain` and `NeuralNetworks` say which methods to ask for by name); shapes with mirror lines and bars for ratios (`tiles`). A season whose length nobody names is refused.

Of wave 10 these are left: solving Rubik's cube from its colours, characters, and groups given by rules between their generators (`groups`); modules, and ideals near one point (`ideals`); fields of higher degree than 2, the conductor of a curve and heights of its points (`numberfields`); the Weyl tensor, covariant derivatives, brackets of two fields and turns with a shift in one (`tensors`); drawing one's own pattern of cells, sorting networks, machines with a stack, and programs with variables (`automata`); drawings of an order, block designs, matroids and generating functions as things to count with (`counting`); models with several levels, checking a model against data that it makes itself, and how many more tries would settle a question (`belief`); robots with many joints, and fields (`motionlaws`). Rings of beads and coloured cubes are counted by `groups`, and the largest amount that coins cannot make by `numberfields`, whichever words ask for them. How long algorithms take, codes by Huffman, the steps of Collatz and equations of Euler and Lagrange for a formula of one's own are not understood yet.

Of wave 11 these are left: partial differential equations of any form, stress and heat in solids in space, and how a thick body cools in air (`meshes`); at which load a frame buckles and how fast it vibrates, and, on purpose, whether something is strong enough, what it may carry and which section is the lightest that does, because an engineer has to answer for that (`frames`); finding the shortest words for a filter, and rounding errors of programs with floating point numbers (`fixed`); channels that fade, several antennas, the eye of a signal, turbo and polar codes (`links`); crystals from a file, magnetic groups, and the symmetry of a pattern in a photo (`symmetry`).

Of wave 12 these are left: stories, of which the grammar understands a third when strangers write them (`docs/DEPTH.md`); programs of NumPy and R with steps that change a list, which are refused, and could be translated for the array programs of `marrays`, whose 2,200 random programs all agreed with GNU Octave; functions built on other functions in one line, `f(x) := x^2; g(x) := f(x) + 1; g(3)`; and proofs typed into one line, which take too long before they are refused.

No person has read an entry of these areas yet, so their answers count as "checked" unless the checker proved them or the kernel's own functions gave them. Reading them is the next thing that somebody can do for Quod. Begin with `body`, with the entries of `electricity` that wait for an electrician and with the dose in `nuclei`, then with the 26 laws in `crates/quod-prove/src/laws.txt`, because proofs rest on their wording, then with entries where a mistake costs something: the strengths of materials and the threads in `engineering`, concrete, paint and electricity in `home`, nutrients in `food`, the chance to live to an age in `society`. In `people` the file `inventions.txt` was written by hand and has the thinnest sources, the numbers of speakers in `places` are totals over countries and rough, and the word parts and lists of forms in `words` were written by hand too. In `chronicle` some 490 events have dates, winners or remarks by hand (`tools/events.txt`), and in `sport` the rules and sizes were written down from the books of rules. In `sport` the medals of the Games of 2022 and 2024 were looked up one by one on a page that names no licence; whether such figures may stand in the table is a question for the owner. `quod-all review NAME` lists what waits.

Beside them `elements`, `molecules` and `planets` can compute something, with the numbers, units and shared forms that belong to the contract itself. What the areas do not read of money, chance, statistics, countries and much of the calculus is still answered by the older readers of `quod-ask`, which become areas one after the other.

## How much of the others this covers

Counted from three maps: the names of functions weighted by how often public Mathematica projects use them, the topics of Wolfram|Alpha weighted by how often people ask, and 466 features of other products that studies rated from 1 to 5. The weights are judgements. The table says how much has a place once a wave is finished, in a first version. It does not say that it is as deep as theirs.

| After wave | Names of functions, by use | Questions, by how often asked | Features of the others rated 4 or 5 |
|---|---|---|---|
| 1 | 66 % | 38 % | 13 % |
| 2 | 89 % | 50 % | 24 % |
| 3 | 89 % | 65 % | 30 % |
| 4 | 93 % | 74 % | 43 % |
| 5 | 94 % | 81 % | 55 % |
| 6 | 95 % | 86 % | 61 % |
| 7 | 96 % | 90 % | 70 % |
| 8 | 96 % | 90 % | 82 % |
| 9 | 97 % | 91 % | 85 % |
| 10 | 97 % | 91 % | 91 % |
| 11 | 97 % | 91 % | 94 % |

The table is a forecast that counts a subject as soon as its area is there. What people get today is counted by asking: `cargo run -p quod-all -- everyday` puts the 1,886 questions of `tests/ask/everyday.tsv` to the page and compares the answers with truths that were worked out elsewhere. With wave 4 came 14 questions about practising, with wave 5 twenty about graphs, families and constructions, with wave 6 nineteen about sheets and best choices, with waves 8 to 11 those of their own areas, about word problems, tables on one line and proofs; and for a name typed alone, such as that of Marie Curie, the first card counts as part of the answer, because the answer itself is only the name. The questions are our own words, short notes and whole sentences, each subject with as many as fits how often it is asked. Those whose area is still to come count as well.

| | Asked | Right | Refused | Not understood | Wrong |
|---|---|---|---|---|---|
| All, after wave 1 | 1,271 | 790 (62 %) | 94 | 375 | 12 |
| All, after the reader was widened | 1,271 | 842 (66 %) | 79 | 347 | 3 |
| All, after wave 2 | 1,271 | 911 (72 %) | 67 | 292 | 1 |
| All, after wave 3 | 1,271 | 1,002 (79 %) | 53 | 216 | 0 |
| All, after wave 4 | 1,285 | 1,086 (85 %) | 48 | 151 | 0 |
| All, after wave 5 | 1,305 | 1,175 (90 %) | 39 | 91 | 0 |
| All, after wave 6 | 1,324 | 1,227 (92 %) | 33 | 64 | 0 |
| All, after wave 7 | 1,324 | 1,245 (94 %) | 33 | 46 | 0 |
| All, after wave 8 | 1,421 | 1,351 (95 %) | 35 | 35 | 0 |
| All, after wave 9 | 1,706 | 1,636 (95 %) | 39 | 31 | 0 |
| All, after wave 10 | 1,815 | 1,746 (96 %) | 38 | 31 | 0 |
| All, after wave 11 | 1,886 | 1,818 (96 %) | 38 | 30 | 0 |
| All, after wave 12 | 1,886 | 1,818 (96 %) | 38 | 30 | 0 |
| of these the 87 areas that are there | 1,872 | 1,810 (96 %) | 38 | 24 | 0 |
| and questions that no area has yet | 14 | 8 (57 %) | 0 | 6 | 0 |

`quod-all everyday NAME` shows the questions of one area that have no right answer, and `quod-all everyday each` every question. Whoever builds an area begins there. The rules of the reader and the areas of waves 2 to 11 were written with this list in sight, so it says how much of the everyday is covered, and nothing about questions that nobody thought of. For those, 200 fresh questions with their answers were put to wave 7 once, before anything was repaired after them: 177 right, 1 refused, 21 not understood, 1 wrong. The wrong one, the angle of a slope of 1 in 12, and most of the others are repaired since. Another 200 were put to wave 8 in the same way: 165 right, 3 refused, 31 not understood, 1 wrong. The wrong one, *how many litres per 100 km is 40 mpg*, which was answered in gallons, and 26 of the others are repaired since. After wave 9 it was 206 questions: 173 right, 4 refused, 25 not understood, 4 wrong. In the wrong ones a tax was asked for and the price without it was given, a rise and then a fall of 20 % was taken for something else, a temperature below absolute zero was converted, and arrangements of letters were taken for words of the dictionary. These four and 26 of the others are repaired since. After wave 10 it was 205 questions: 169 right (5 of them were to be refused), 33 not understood, 3 wrong. The wrong ones: litres per 100 km from miles per gallon with "US gallons" in brackets, the speed for a marathon in 3:30, which was taken for minutes, and a distance on a map with its scale. These three and all of the others are repaired since, but for a dose by weight and the rate of a drip, which wait for a doctor or a nurse.

After wave 11 stories are read twice: by the readers of `quod-ask`, which go by numbers and turns of speech, and by `quod-story`, which goes by a grammar and shares no rules with them. Only what both come to gets a grade, and where they disagree the page shows both readings and gives no answer ([Two readers](ASK.md#two-readers)). The figures above stayed as they were: 1,818 right, none wrong. Next: the turns at which the grammar stops, for until then such an answer has no grade.

Of the 466 features 58 are refused on purpose, and 77 wait without a wave.

## What stays out

| Not done | Why |
|---|---|
| Live weather, share prices, exchange rates | Quod works without a network. A value you type in, with its date, is possible |
| Language models, photos of exercises, handwriting | no AI in the product: a misread photo gives a sure answer to another question |
| Methods that choose themselves in silence (`Classify`, `Predict`) | a guess without a name. Methods by name are welcome |
| Drivers for measuring devices | a page in the browser cannot; files they wrote can be read |
| Simulink's place in cars and aircraft, CAD, contact, crash, large flow problems | certified tool chains and decades of work; a poor copy would be dangerous |
| Optimisation with hundreds of thousands of unknowns, clusters, graphics cards | others do that well, some of them free. Quod proves small ones |
| Interpreters for Python, R, VBA; classes and windows of MATLAB | second engines whose value is in their packages |
| Editing together, accounts, boards with access rights | they need a server. A file and a link are the limit, and that buys privacy and a long life |
| Text of building codes and standards | not ours to publish; an office can enter its own formulas |
| Code from programs under the GPL | Quod is MIT. We work from papers, and may use such programs as judges |
| The words "compatible", "best", "no errors" | only counted results are published |

## A wave, from beginning to end

1. One person makes the crates of the wave: folder, line in `crates/quod-areas/Cargo.toml`, all names as `planned` with usage and wordings. After that no author touches a shared file.
2. Each author fills one folder ([how](AREAS.md)).
3. Whoever joins them runs `quod-all lock` and looks at every question of another area that is read differently.
4. A second person reads each entry and signs it; where a mistake can hurt somebody, one from the field, and until then the entry is off. 50 questions per area that the author has not seen are asked, and the misses are sorted into not understood, refused and wrong. A wrong one stops the wave.
5. `quod-all freeze`, and the figures on this page are counted again.

The contract may still change during wave 1. After it, it is frozen.

### Rules for the authors of one wave

- [Where a new thing goes](AREAS.md#where-a-new-thing-goes) comes first: whoever writes there meets nobody.
- One author writes in `quod-ask`, one in `quod-area`, one in `quod-bridge`. Whoever else needs something there hands it in: the wording, the kind, the function with its example.
- An area that takes a subject over from the older readers does not delete their entries. Its author hands in the patterns, and the author of `quod-ask` or whoever joins the wave deletes them. Until then `crates/quod-all/older.tsv` says who leads.
- Begin with `scripts/warm.sh`, and count on 6 GB of disk for each checkout, 12 with a build for the browser.
- Before you hand in, look at what your change does to answers: `quod-all answers` [before and after](AREAS.md#working-on-an-area).
- The numbers in the README and in `scripts/sizes.tsv` are not yours. A part that had to grow gets a reason there, and nothing else.
- `quod-all depth refused FIELD` shows what [the measurement](DEPTH.md) asks of your field and does not get. A fault that you repair leaves `tests/depth/known.tsv`; the lists themselves are frozen.

### What whoever joins a wave does

1. Free the disk: the `target` of a checkout goes when all of it is in what is kept and nothing builds there any more.
2. `quod-all answers` and `quod-all retold`, once before the join.
3. Merge. `scripts/gone.sh` names lines that one side had taken out of the lists that merge by themselves. Cargo writes `Cargo.lock` anew.
4. The answers again. Every line that changed was somebody's intention, or it is a fault.
5. `scripts/check.sh`. If a part of the first download has grown too much, its author gets it back or gives the reason: [what an area costs](AREAS.md#what-an-area-costs). Then `quod-all sizes target/costs.tsv > scripts/sizes.tsv`, and only now the numbers in the README and on this page.
6. `quod-all depth` writes [the table](DEPTH.md) anew. Somebody who has not seen the code adds a list of fresh tasks, which is asked once before anything is repaired.
7. Note the free disk and how long building and testing took each author, for the next plan.

## The areas

For each: what the first version covers, typical questions, data, where the true values come from, the traps, and what is left for later. The number is an estimate of its functions.

### Wave 1: what everybody types first

**`lists`** (90). Functions on lists, associations and functions of functions that need only their arguments: padding, reshaping, picking, sorting by, counting by, key tests.
*sort 5, 3, 9* · *remove duplicates from 1, 2, 2, 3* · *which items are in both lists*.
Data: none. Truth: Python (list, itertools, collections), hand-made tables; laws such as `Sort[ReverseSort[x]] == Sort[x]`. Traps: Negative and `UpTo` positions; empty lists; functions that hold their arguments (`Held` kind); `Counts` and `GroupBy` must give associations, not lists as today; order of ties. Later: Query, sparse arrays, trees; speed on packed arrays.

**`strings`** (75). Searching, trimming, padding, templates, format texts (`sprintf`), classes of characters, distance between texts, counting words, sentences and syllables, readability.
*how many words are in "..."* · *is "level" a palindrome* · *edit distance between kitten and sitting*.
Data: none (Unicode classes that Rust's core already has). Truth: Python `str`, `re`, `textwrap`, `string.Template`; published readability examples. Traps: Letters of more than one code point; patterns of strings belong to the kernel's matcher, not to a second one; text given by a person must not be read as a formula. Later: Full regular expressions, text search, grammar, interpretation of free text.

**`school`** (80). No new mathematics: wordings, page cards and names for what the kernel can do. Range, degree, lines, distance between points, area between curves, extrema, inflection points, cross product, completing the square, plus small functions (Variables, PolynomialQ, CoefficientRules, SolveValues, Eliminate, SeriesCoefficient, Residue).
*area between x^2 and x* · *range of sqrt(4-x^2)* · *tangent to x^3 at 2* · *complete the square x^2+6x+1* · *sum of 1/n^2*.
Data: none. Truth: The checker itself (derivative of the integral, substitution); SymPy for the rest; the corpora of the present Ask chain as a lock. Traps: `a(n)` read as a product; letters that are units; conditions lost between card and answer; claims for `search` entries must mention all arguments. Later: Integral equations, implicit regions, better search for closed forms.

**`numerals`** (95). Roman and other numerals, numbers in words, bases, digits, rounding rules, scientific notation, bit operations, two's complement, IEEE numbers, continued fractions, partitions, Chinese remainders.
*2024 in roman numerals* · *255 in hexadecimal* · *how do you write 1,234,567 in words* · *3.14159 to 3 places* · *best fraction for pi below 1000*.
Data: Unicode numeral characters (Unicode License v3). Truth: Python `format`, `int(x, base)`, `struct`, `fractions`, `decimal` for every rounding rule; SymPy for number theory. Traps: "round" has at least five rules, the page names the one used; long and short scale of "billion"; digits of an inexact number end where its precision ends. Later: Cunningham chains, sieves over ranges, proofs of primality for thousands of digits; lattices and curves are in `numberfields`.

**`figures`** (60). Formulas for plane figures, solids, coordinate geometry and conics as relations: area, perimeter, diagonal, volume, surface, centre, radius of the inscribed circle, distances, angles; triangle from any three given parts; a scaled drawing for each.
*area of a circle with radius 5* · *triangle with sides 3, 4, 5* · *volume of a cone r=3 h=7* · *radius of a sphere with volume 100* · *is (1,2) inside the circle ...*.
Data: none, written by us. Truth: The formulas proved by the checker from an integral where possible; two routes for each figure (Heron against base times height); published tables of polyhedra. Traps: Two triangles for two sides and an angle; impossible figures refused with the inequality that fails; which letter is which; radius against diameter. Later: Constructions, regions, proofs of theorems.

**`mechanics`** (90). Quantities and kinds of quantity for the whole program (length, mass, time, speed, force, energy, ...), unit conversion, meaning of a quantity ("as heavy as"), and relations: motion, force, work, power, momentum, friction, springs, pendulum, levers, orbits.
*how far does a ball fall in 3 s* · *force to accelerate 10 kg at 2 m/s^2* · *escape velocity of mars* · *what unit is kg m^2/s^3* · *80 dB*.
Data: CODATA constants (present). Truth: Checker solves the relation and puts the answer back; units checked by machine; textbook examples typed in by hand with their page. Traps: `Mass`, `Speed`, `Force` and the other common kinds come from the contract and are not defined here; `g` as gram or gravity; degrees Celsius as a point and as a difference; torque and energy have the same unit. Later: Rigid bodies, vectors in 3D, air resistance with differential equations.

**`body`** (50). Body mass index, energy use, pulse zones, body fat, dates of pregnancy, blood alcohol, laboratory units (mg/dL to mmol/L), clinical calculators, risk of a test result.
*bmi 180 cm 75 kg* · *calories burned running 30 minutes 70 kg* · *due date for last period 3 march* · *glucose 100 mg/dl in mmol/l*.
Data: only formulas at first. Compendium of Physical Activities, about 150 rows, once its authors have answered a letter: free for commercial use and please cite, but values must not be changed nor activities combined, so it is not an open licence. The figures stay as they are, one row per activity, their terms on the credits page, outside our own licence; formulas with their papers; later openFDA (CC0) names only. Truth: Worked examples from the papers; a second formula for the same quantity shows the spread. Traps: Always a range and the name of the formula, no diagnosis and no dose; adults and children differ; every entry read by a second person before it counts. Later: Growth curves (CDC tables, public domain), more languages of laboratories.

**`clock`** (60). Points and lengths of time, time zones, moving between calendars, holidays by rule, week numbers, Unix time, ranges of dates.
*3 pm in New York in Berlin* · *days until christmas* · *when is easter 2030* · *what time is it in tokyo* · *meeting time for London and Sydney* · *23 december 2026 in the hebrew calendar*.
Data: IANA time zones 2026f, 55 KB (public domain); GeoNames zone column (CC BY 4.0); holiday rules written by us with the law as source. Truth: Python `zoneinfo`, `datetime`, `calendar`; published tables of Easter and of the Hebrew and Islamic calendars. Traps: Hours that exist twice or never; zones of the future depend on governments, show the edition; "now" comes from the door and is written into the record; 03/04/2026 has two readings. Later: Working hours, recurring events, historical calendars by country.

### Wave 2: the look, the files and the day

**`layout`** (75). Values that arrange others: Grid, Row, Column, Style, Framed, Panel, TableForm, MatrixForm, NumberForm, ScientificForm, Superscript, font and alignment options. One kind `Layout` with one drawing to a tree of boxes that all doors draw.
*none of its own; it is the look of others (`show as a table`)*.
Data: none. Truth: Pictures compared with frozen trees of boxes; number forms against Python `format`. Traps: A layout is a wrapper: arithmetic with it must not swallow it silently; what is saved is the expression, not the boxes; text from people is escaped in one place. Later: Typesetting of long formulas, own box language, page breaks, PDF.

**`plots`** (150). The options of all plots (Frame, Ticks, GridLines, PlotStyle, labels, legends, ranges, colours by value), array, matrix, contour, density and complex plots, plots of lists, pie and date charts, GraphicsGrid, text on graphics; charts from the columns of a table (`Chart`: x, y, colour, small multiples, every point by group, box plot, survival steps) with a row number for each mark.
*plot sin x from 0 to 10 with a grid* · *bar chart of 3, 5, 2* · *pie chart of rent 900, food 400, rest 300*.
Data: none. Truth: The scene as data: positions of ticks, points and colours compared with hand-computed ones; range covers every point; pictures looked at by a person once. Traps: Every option must be used or refused by name, never ignored; labels that cover each other; colour blindness; the compiled formula of `quod-code` must agree with exact values at samples. Later: Themes, mesh functions, regions in 3D, light.

**`files`** (110). Names of files, folders, reading and writing, streams, `Get`, `Put`, `Import`, `Export`, `Needs`, web requests, own programs; all only through the door's `World`.
*open my file (only the file dialog)*.
Data: none. Truth: Python `pathlib`, `os.path`, `io` on a memory world; a test that no call works without permission. Traps: Path rules differ by system; nothing outside the allowed folder, also not through links; a notebook from others starts without any right; results from outside carry time and hash. Later: Databases, sockets, long downloads.

**`formats`** (60). Text and bytes to values and back, without opening anything: CSV, TSV, JSON, XML, plain text, tables, WAV, PNG, GIF, SVG, BMP, compressed data, base64; XLSX with formulas and stored results, both ways; .mat files of versions 4 to 7.2.
*paste a table*.
Data: none. Truth: Python `csv`, `json`, `xml.etree`, `wave`, `zlib`, `zipfile`; .mat files written by Octave on the test machine; damaged files made by machine; reading what was written gives the same value. Traps: Decompression that never ends (budget); numbers in CSV with commas or months; spreadsheet dates; "export then import" loses types and must say so. Later: .mat 7.3, dta, sav and xpt, Parquet, NetCDF, FITS, TDMS, PDF, JPEG, DXF, STL and 3MF, video.

**`society`** (70). Facts by country and year from the tables that Quod has: population, ages, health, schooling, income, crime, work, farms, armed forces, energy; flags; school marks; life expectancy; pages by school grade.
*population of France in 1980* · *countries with the highest life expectancy* · *chance to live from 65 to 90* · *flag of brazil* · *average of 1.7, 2.3, 3.0*.
Data: World Bank WDI (CC BY 4.0, present), UN population prospects (CC BY 3.0 IGO), US life tables (public domain), FAOSTAT (CC BY 4.0, plus terms against implied endorsement), flag-icons (MIT). Truth: Second publication for a sample of countries; sums of regions. Traps: Year always shown; disputed areas and names; "largest" with missing values says how many were compared; forecasts are not facts. Later: Regions, own indices, maps over time.

**`home`** (90). Relations for paint, tiles, concrete, carpets, electricity cost, fuel, travel time, stopping distance, unit prices, mixing, photography, sewing, aquaria, clothing and paper sizes; loan, savings, tax-free money sums of `quod-life`.
*how much paint for a 4 x 5 m room 2.5 m high* · *cost of running a 60 W bulb all night at 0.30 per kWh* · *which is cheaper 750 g for 3.20 or 1 kg for 4* · *eu shoe size 42 in us*.
Data: Size tables written by hand from public standards, source per table. Truth: Worked by two formulas; units checked; tables compared with a second publication. Traps: Sizes are agreements and differ by maker, say so; waste allowance is an assumption and shown; money has no unit conversion without a date. Later: Building rules by country.

**`sky`** (60). Position of sun, moon and planets, rise and set, twilight, phases, seasons, eclipses, conjunctions; facts of planets and moons.
*sunrise tomorrow in Madrid* · *next full moon* · *when is the summer solstice 2027* · *distance to mars today* · *is there a solar eclipse in 2027*.
Data: Coefficients of VSOP87 and ELP (published in papers; no licence text found, a person must decide), NASA/JPL tables (credit). Truth: NASA eclipse catalogue, published almanac pages (as test values only), USNO examples. Traps: Time scales (TT against UT) and the uncertain length of future days; horizon with refraction; polar days have no sunrise; place names with several meanings. Later: Stars, satellites from elements that the person brings, sky map.

**`food`** (50). Nutrients of a food or a list of foods, portions, comparison, cups to grams, scaling of recipes, share of the daily need.
*calories in 2 eggs and a slice of bread* · *protein in 200 g lentils* · *1 cup of flour in grams* · *which nuts have the most iron*.
Data: USDA FoodData Central, SR Legacy and Foundation, 410 KB (CC0). Truth: Sums checked by a second program; portions against the table; energy against 4-9-4 rule as a plausibility check. Traps: Raw or cooked; the food chosen is always named; missing values are not zero; American foods; edition of 2018. Later: Vitamins loss by cooking, own food lists.

### Wave 3: numbers from the world, science at school, differential equations

**`tables`** (75). Table as a value: columns with kinds and units, gaps, filter, group, join, pivot, summary, cleaning (doubtful entries, similar spellings, dates read in two ways), an account of the rows after every step, and all questions on facts for a table the person brings; definitions of mathematical words.
*(pasted table) average of price by city* · *rows with age above 30* · *join these two lists*.
Data: none, person's own; glossary written by us; three small example tables (`ExampleData`) that may be passed on, among them Palmer penguins (CC0), after a person has read the licence. Truth: Python `csv` with `statistics`; laws (sum of groups equals the total). Traps: Guessed types of columns shown before they are used; missing cells; units in headings; a million rows need packed columns. Later: Tabular with all options, links to databases, SQL as another spelling.

**`chance`** (85). Distributions as values with density, distribution function, quantile, mean and samples; describing data; dice, cards, lottery, poker, random choices, test results (Bayes). Tests, models and fits have areas of their own.
*probability of two sixes in 5 dice* · *normal distribution 100, 15 above 130* · *mean and deviation of 3, 5, 8* · *flip a coin* · *fit a line to ...*.
Data: none. Truth: mpmath, Python `statistics` and `math`, exact sums for discrete cases, published tables. Traps: Sample or whole population; tails far out need the logarithm; random results carry their seed; one- or two-sided test shown. Later: 35 functions: mixtures, multivariate, copulas, fitting by likelihood.

**`prices`** (60). Exchange by date, value of old money, pay per hour, month and year, bonds, annuities, return and risk, retirement sums, prices of raw materials, national economy figures.
*100 dollars in euros in june 2015* · *what was 10 dollars in 1950 worth in 2020* · *25 an hour per year* · *bond yield ...*.
Data: ECB month averages 38 KB (free with source, state the averaging), US consumer prices 2 KB (public domain), World Bank commodity prices (check the file itself) and WDI (CC BY 4.0, some series excluded). Truth: ECB pages for single dates, BLS calculator examples, Python `decimal` for money. Traps: Never a rate without its date; refuse "now"; averages differ from daily rates; hours per year are an assumption that is shown. Later: Options pricing with models, more countries.

**`words`** (45). Definitions, synonyms, words with a pattern, anagrams, rhymes, syllables, frequency, abbreviations, word cloud.
*anagrams of listen* · *what does "ephemeral" mean* · *rhymes with orange* · *5 letter words ending in ch*.
Data: Open English WordNet 2.6 MB (CC BY 4.0), CMU dictionary 752 KB (BSD style), SCOWL 1 MB (MIT-like); three packs, loaded when asked. Truth: Counts and samples against the source files with Python; every result word is in the list. Traps: Offensive words marked and not offered by themselves; American pronunciation; "not in the list" is not "no word". Later: Word origins, other languages' lists.

**`heat`** (65). Gas laws, specific heat, mixing, conduction, expansion, efficiency, dew point, wind chill, standard atmosphere, boiling of water by height, flow basics (Reynolds). Steam, refrigerants and cycles are in `fluids`.
*dew point at 25 C and 60 %* · *boiling point of water at 3000 m* · *air pressure at 10 km* · *heat 2 L of water from 20 to 100 C*.
Data: US Standard Atmosphere 1976 (US government work), NASA Glenn table 300 KB. Truth: The check values printed in the atmosphere document; two routes for each relation. Traps: Range of each formula is a condition, refused outside; gauge or absolute pressure; temperature differences. Later: Statistical physics, radiation between surfaces.

**`nature`** (85). Heredity (squares, blood groups), DNA to protein, population models, facts of animals, plants, dinosaurs, breeds, the human body, classification; medicines by name and class only.
*can two blue eyed parents ...* · *translate ATGGCC* · *how long do elephants live* · *speed of a cheetah* · *growth 2 % per year from 1000*.
Data: AnAge (CC BY 3.0), PanTHERIA (no copyright restriction), Wikidata (CC0), ITIS (US government), openFDA (CC0). Truth: Codon tables, probabilities by full enumeration, two sources for famous figures. Traps: Record against typical value; eye colour is not one gene; reading frame; no medical advice. Later: Alignment of sequences, genes, proteins, phylogeny.

**`solutions`** (90). Moles, dilution, concentration, pH and buffers, equilibrium, reaction energy, limiting reagent, oxidation numbers, electron configuration, naming of simple compounds, periodic table as a picture, colligative properties.
*ph of 0.1 M acetic acid* · *dilute 12 M to 1 M, 500 mL* · *balance C3H8 + O2 -> CO2 + H2O* · *oxidation number of Mn in KMnO4* · *electron configuration of iron*.
Data: Elements (present), NASA Glenn coefficients (US government work); a small own table of acid constants with a source per line, not the IUPAC collection. Truth: Balance checked by counting atoms; pH from the exact equation, solved again by another route; textbook tables. Traps: Two dissociation steps; activity ignored must be said; mass units of concentration; names with several structures. Later: Molecules drawn, functional groups, all of organic naming.

**`equations`** (70). Ordinary differential equations: 28 textbook types by name, linear systems, start and boundary values, series solutions, slope fields, numerical solutions with a bound where possible. Page: type, steps, singular solutions, where a solution ends.
*y' = (x+y)/x* · *solve y'' + 4y = sin 2x, y(0)=0, y'(0)=1* · *which type is y' + y = x y^3* · *slope field of y' = x - y*.
Data: none; 500 exercises typed from textbooks that are out of copyright, as a test only. Truth: Putting the solution in, by the checker; the numerical ones with two step sizes and `quod-numeric` (`vode`) as bound; SymPy as a judge. Traps: Lost solutions (dividing by y); constants of integration have names; a solution through a pole; stiff equations; "solved" only with all solutions or with a sentence. Later: Lie symmetry, Kovacic in full, delay equations, boundary problems with a free parameter.

### Wave 4: living documents, the Earth and its people, practising

**`electricity`** (60). Ohm's law, power, resistors and capacitors in series and parallel, dividers, RC and RL times, alternating current, colour codes, wire tables, voltage drop, battery life, fields of coils and charges. The first version is there; wires, voltage drop and three phases wait for an electrician. Still open: circuits with several loops and sources, transistors, Peukert's law.
*resistor brown black red* · *12 V and 4 ohm, what current* · *100 and 220 ohm in parallel* · *wire for 20 A over 30 m*.
Data: Tables of wire sizes and code colours, written from public standards. Truth: Checker on the relations; circuits solved a second time by the matrix of nodes. Traps: Peak against effective value; one or three phases; building rules differ by country and the page says that it does not replace them. Later: Circuits as values are in `circuits`; three-phase networks, machines.

**`controls`** (65). Slider, checkbox, menu, input field, tabs, Dynamic, Manipulate, Animate, buttons, progress. A control is a value; the notebook door draws it and sends back expressions.
*none of its own; pages use it for "change this number"*.
Data: none. Truth: A door without a screen: a list of events in, a list of values out; frozen. Traps: Cells that call each other for ever; work in progress must stop when the slider moves; nothing executes when a file is opened. Later: Own controls, touch, access for blind people beyond labels.

**`documents`** (65). The notebook as a value: cells, groups, styles, reading and writing cells, creating documents, page of an answer as a document, output as HTML, Markdown and LaTeX; a page without code with its inputs on top; the report for a checker (formula, numbers put in, result; assumptions, sources, checks).
*open this in the notebook*.
Data: none. Truth: Saved and read back is the same; old saved files as a frozen set. Traps: The format is public for decades; pages carry revision and editions of what they used; changing a document from inside itself. Later: Style sheets, printing, slides, several authors.

**`maps`** (75). Places as values, distance, direction, area, projections, maps with borders, countries, cities, mountains, rivers, lakes, islands, shape of the Earth.
*distance from Oslo to Rome* · *map of south america* · *highest mountains in africa* · *countries bordering austria*.
Data: Natural Earth 24-144 KB (public domain), GeoNames (CC BY 4.0, present), Wikidata cuts of mountains, rivers, lakes (CC0). Truth: Vincenty and Karney test sets for distances; neighbours symmetrical; area of a country from its border against the table. Traps: Whose view of a border; places with the same name; 180th meridian; lengths of rivers differ by source: show both. Later: Routes on roads, terrain, many projections.

**`earth`** (80). Geological ages, earthquakes, volcanoes, minerals, climate of a place, carbon dioxide and temperature by year, tides from constants, compass direction, gravity.
*when was the jurassic* · *hardness of quartz* · *how much stronger is magnitude 7 than 5* · *average temperature in lima in july* · *magnetic declination in cairo*.
Data: ICS chart (CC BY 4.0), USGS catalogue (public domain, cut by magnitude), Wikidata minerals (CC0), NOAA CO2 and NASA GISTEMP (free with acknowledgement), climate normals (cite; no formal licence), WMM2025 (public domain). Truth: Test values published with WMM2025; second source for a sample. Traps: WMM ends in 2029, refuse later; catalogues are incomplete before 1970; the baseline of an anomaly is named. Later: Weather files that the person brings.

**`people`** (60). Lives of persons with dates, places and professions; heads of state; Nobel and other prizes; first names and surnames by year.
*when was marie curie born* · *how old was mozart when he died* · *nobel prize physics 1921* · *how common is the name emma*.
Data: Wikidata cut (CC0; dead or holders of public office only), Nobel API (CC0), US Social Security names (CC0), US Census surnames (public domain). Truth: Second source for famous persons; ages computed from dates. Traps: No private facts of living people; persons of the same name shown side by side; age of the living needs today's date. Later: Family trees of rulers.

**`computing`** (65). Bytes and data rates, screen sizes, characters and scripts, text codes, checksums, hashes, old ciphers, Morse, bar codes' numbers, network addresses, cryptography from the map. The first version is there, with QR codes. Still open: keys and certificates, a cron line from words.
*sha256 of hello* · *how long to download 5 GB at 50 Mbit/s* · *unicode for euro sign* · *morse code sos* · *192.168.1.0/24*.
Data: Unicode names 174 KB (Unicode License v3). Truth: Python `hashlib`, `zlib`, `base64`, `ipaddress`, `unicodedata`; test vectors of the standards. Traps: MB against MiB, say which; a hash depends on the encoding of the text; ciphers for learning are named as unsafe. Later: Public key methods, certificates.

**`practice`** (40). Exercises made backwards from a clean answer: 20 kinds at three levels; the answer is judged for value and for form ("fully factorised", "as a fraction", "to 3 digits"); hints by the rules of the steps; sheets with a key.
*practice problems for quadratic equations* · *ten fraction exercises with answers* · *another one like this*.
Data: none. Truth: 10,000 made exercises of each kind solved by the engine; none with two readings. Traps: Same seed, same sheet, for ever (edition per pattern); form is judged on what was typed, before anything is simplified; right work is never marked wrong: "I read this as". Later: Exercises in every area through `.practice`, guided mode in all of calculus.

### Wave 5: matter, waves and places; networks, vectors, tests, constructions

**`nuclei`** (75). Isotopes, decay, dating, binding energy, particles, constants, photon and electron energies, hydrogen, uncertainty, relativity, black holes, cosmology basics.
*half life of carbon 14* · *how old is a sample with 25 % c-14* · *mass of a muon* · *time dilation at 0.9 c* · *schwarzschild radius of the sun*.
Data: NUBASE2020/AME2020 117 KB (CC BY 3.0), PDG 2026 32 KB (CC BY 4.0), CODATA 2022 (present). Truth: Second table (AME against NUBASE), Q values recomputed from masses, PDG booklet. Traps: Isomers; limits instead of values ("> 10^20 y") are not numbers; measured values with their uncertainty; which cosmological constants. Later: Decay chains as differential equations, quantum chemistry.

**`waves`** (55). Waves, Doppler effect, sound levels, lenses, mirrors, refraction, diffraction, interference, oscillators, colours of light; ray drawing.
*wavelength of 100 MHz* · *lens f=50 mm object at 2 m* · *critical angle of glass* · *sound level of two 60 dB sources*.
Data: A choice of refractive indices from refractiveindex.info (CC0). Truth: Relations by the checker; published design examples. Traps: Sign rules of lenses, name the one used; levels add by power; limits of the thin lens. Later: Several lenses, polarisation, spectra.

**`places`** (85). States and counties of the USA, regions elsewhere, buildings, bridges, dams, airports, postcodes, languages of the world, aircraft, ships and railways as facts.
*distance from JFK to LHR* · *tallest building in asia* · *population of texas* · *zip code 10001* · *how many people speak swahili*.
Data: US Census (public domain), OurAirports 211 KB (public domain), GeoNames postcodes (CC BY 4.0), Wikidata cuts, Glottolog (CC BY 4.0). Truth: Totals of parts; coordinates inside the country's border; second source for the first hundred. Traps: Same names; what counts as height; dated numbers of speakers. Later: More countries at depth.

**`games`** (45). Matrix games, chess positions and moves, sudoku, puzzles, riddles; naming a number sequence by finding a rule (not a database), jokes that are not answers.
*solve this sudoku* · *next number in 2, 6, 12, 20* · *best move is not offered, legal moves are*.
Data: Lichess openings (CC0). Truth: Every solution checked by the rules; counts of chess positions (perft). Traps: A sequence has endless continuations: always say "one rule that fits"; OEIS is not used (share-alike). Later: Search for good moves, more games.

**`graphs`** (95). The seven sample functions to the full set: degrees, paths, trees, flows, colouring, matching, centrality, components, random graphs, products, drawing with labels and weights; family relations as a graph.
*shortest path from A to D in ...* · *is this graph bipartite* · *what is my mother's brother's son to me*.
Data: none. Truth: Laws over random graphs (length of a shortest path against all paths in small graphs); published numbers of named graphs; every answer that has a witness is checked by the witness. Traps: Directed or not; loops and double edges; NP-hard questions need a budget and an honest "at most"; layouts must be the same each time. Later: 19 further functions of the map, isomorphism of large graphs, planarity drawing.

**`vectors`** (80). Gradient, divergence, curl, Laplacian in common coordinates, line and surface integrals, projections, rotation matrices, Euler angles and frames, special matrices, tests of matrices, norms, orthogonal bases, principal components; numerical linear algebra under its usual names (LU, QR, SVD, eigenvalues of decimals).
*curl of (y, -x, 0)* · *angle between (1,2) and (3,4)* · *is this matrix positive definite*.
Data: none. Truth: Identities (curl of a gradient), exact arithmetic against machine arithmetic, SymPy. Traps: Order of angles in spherical coordinates; decimals of small matrices refused today; exact and inexact mixed; order of eigenvectors. Later: Large sparse systems, matrix functions.

**`tests`** (60). Twenty-five statistical tests by name with one common result: estimate, interval, effect size, p, assumptions with a picture each. A page that asks at most three questions and names the test that fits and why. Power and sample size; correction for many tests. Pasted data may be written as in R or Python: `c(1, 2, 3)`, `[1, 2, 3]`.
*compare 5,7,8 and 9,10,12* · *is 60 heads of 100 fair* · *chi square 10 20 30 40* · *check t(28) = 2.20, p = .01* · *how many people for 80 % power*.
Data: none. Truth: Small rank tests counted completely; published worked examples; R run as a judge beside it (nothing copied). Traps: Same or different persons; ties; one or two sides always shown; assumptions are "supposed", never proved; the user confirms the test, Quod never picks in silence. Later: Repeated measures with gaps, equivalence, tests by permutation for any statistic, Bayesian standard cases.

**`constructions`** (55). Geometry by construction: points, lines, circles, crossings, bisectors, reflection, turning, scaling, loci, measuring; what follows moves with what is pulled; the construction as numbered text; "is that always so?" for five kinds of statement.
*angle bisector of A(0,0) B(4,0) C(0,3)* · *circle through (0,0),(1,0),(0,1)* · *is triangle (0,0),(1,0),(0,1) right* · *reflect (2,3) in y = x*.
Data: none. Truth: Statements become polynomials. "Proved" only when the factors of the combination are found and `quod-check` multiplies them out, a check that has to be written first; without them "checked" or "can't tell". A false one is refuted by an exact position; 60 classical theorems and 60 false neighbours. Traps: A crossing that jumps to the other one while pulling; special positions belong to the answer; "looks so" is never an answer; needs handles in the plane and the clicking tools of door step 2. Later: Opening `.ggb` files, conics by construction, solid geometry, statements with order (between, inside).

### Wave 6: the world remembered; signals, best choices, fits, the sheet

**`chronicle`** (65). Events with dates, wars and battles, empires, on this day, time lines, intervals between events.
*when was the battle of hastings* · *what happened on 9 november* · *how long after 1492 was 1776* · *time line of the roman emperors*.
Data: Wikidata cut of about 10,000 items (CC0), chosen by number of languages. Truth: Second source for the 500 most asked; dates consistent (end after begin). Traps: Julian and Gregorian dates; only as exact as the source; disputed events: neutral names, source shown. Later: Causes and text, archives.

**`sport`** (60). Rules, sizes and scoring of sports, world cups, Olympic medals, results of national teams, champions by year, pace tables (extended).
*who won the world cup in 1998* · *size of a basketball court* · *medals of norway 2022* · *brazil against germany results*.
Data: International results (CC0) 317 KB, openfootball (public domain), Wikidata (CC0). Truth: Sums of medals against official tables; tournament trees consistent. Traps: Edition date on every page; changed medals after doping; countries that no longer exist. Later: Leagues only if a free source appears.

**`space`** (70). Stars, constellations, galaxies and nebulae, exoplanets, comets, asteroids, meteor showers, launches, missions, rocket equation.
*how far is sirius* · *brightest stars* · *when are the perseids* · *delta v of ...*.
Data: Wikidata (CC0) and IAU star names (free), NASA Exoplanet Archive (acknowledgement, no licence shown), JPL small bodies (NASA material, credit), GCAT (CC BY 4.0). Truth: Distance and parallax consistent, Kepler's third law on every planet with both values. Traps: Magnitude is smaller for brighter; do not use HYG or Hipparcos (terms); dated snapshots. Later: Orbits by integration, visibility.

**`colours`** (45). Named colours, colour spaces, mixing, contrast, harmony, colour of a wavelength or temperature, palettes for plots, images of colours.
*rgb of coral* · *hex of cmyk 0 50 100 0* · *contrast of #777 on white* · *colour of light at 550 nm*.
Data: CSS and SVG names (facts of a standard), color-names (MIT); not Pantone. Truth: Python `colorsys`, published values of CIE conversions, contrast examples of the web guidelines. Traps: White point; colours outside the screen's range are marked; perceived colour of a wavelength is a model. Later: Colour profiles, colour blindness simulation.

**`signals`** (75). Fourier, Laplace and Z transforms as functions with wordings, windows, filters from a specification (Butterworth, Chebyshev, equal ripple; smallest order; the demand proved for every frequency), spectra, peaks, wavelets, correlation.
*fourier transform of exp(-x^2)* · *low pass filter 1 kHz at 8 kHz*.
Data: none. Truth: Direct sums, mpmath quadrature, pairs from published tables; `quod-numeric` FFT against the definition. Traps: Several conventions of the transform: named on the page; frequency in Hz or radians; edges of the signal. Later: Continuous wavelets, adaptive filters, filter banks.

**`choices`** (50). The best of many: `Minimize` and its relatives, linear and whole-number planning, conditions in words, assignment, timetables, knapsack; answer with why nothing better exists, which limits bind, what one more unit brings; nonlinear ones with conditions.
*maximise 3x + 5y with x <= 4, 2y <= 12, 3x + 2y <= 18* · *cheapest mix with 20 % protein* · *who works when*.
Data: none. Truth: The bound computed again in fractions (`lp.rs` dual); small whole-number problems counted completely; a planted wrong best must be rejected. Traps: "Best found" is not "best": the gap is always named; no solution comes with the smallest set of limits that contradict; unbounded; a local minimum is called local. Later: Quadratic and cone problems, large models, column generation.

**`fits`** (55). Curves through data: interpolation, splines, straight lines and polynomials, 25 named curves (growth, decay, dose and response, Michaelis-Menten, Gauss, power law) as text entries, or a formula of the user; parameters with units and intervals, band, residuals, two curves compared, value read back.
*fit a line to (1,2),(2,3),(3,5)* · *fit y = a exp(-k t) to ...* · *EC50 of these data* · *y1 ~ a x1^2 + b*.
Data: none. Truth: Exact least squares in fractions; nonlinear ones from several starts with an interval test of the minimum; NIST problems outside the repository until a person has read the terms. Traps: Several minima: say so; an interval from a linear approximation is named as one; weights; fitting logarithms is another question; never outside the data without a word. Later: Smoothing, robust fits, peaks in spectra, curves given by a differential equation.

**`sheet`** (65). Spreadsheet functions under their usual names (the 100 most used, the first 40 at once), references and ranges, lookups, conditional sums; checking a file: formulas that differ from their neighbours, typed numbers in a column of formulas, ranges that stop short, names turned into dates.
*check this spreadsheet* · *=SUMIF(A1:A9,">5")* · *=PMT(5%/12,360,-200000)*.
Data: none. Truth: Python by hand; files with planted errors must be found completely; 100 public files with fewer than one false alarm in five. Traps: `=-2^2` is 4 there and -4 here: an imported formula keeps its meaning and is written `(-2)^2`; 1900 as a leap year; text that looks like a number; cells never go through the reader of plain English. Later: Pivot charts, arrays that spill, the other 300 functions.

### Wave 7: arts and sound; measuring, models, control, evidence

**`arts`** (65). Films, books, music and paintings as facts by title, maker and year; units of verse and paper formats.
*who painted guernica* · *films by kurosawa* · *when was hamlet written*.
Data: Wikidata cut (CC0), Metropolitan Museum and National Gallery open data (CC0), MusicBrainz core (CC0). Truth: Second source for the most asked; maker alive when the work appeared. Traps: Works of the same title; no plot texts or pictures with rights; ratings are not shipped. Later: Editions, places of works.

**`sound`** (60). Sounds as packed numbers: tones, noise, envelopes, cut, mix, play, spectrum; notes, scales, chords, intervals, tuning, beats per minute, decibels.
*play a C major chord* · *frequency of A4* · *notes in d minor* · *transpose C E G up 3*.
Data: none. Truth: Formulas of tuning; spectrum of a pure tone; Python `wave`; music theory tables from two books. Traps: Needs `Data::F32` or `I16`; clicks at the ends; C# and Db are different names; H in German is B. Later: MIDI, speech, room acoustics.

**`engineering`** (70). Beams, columns, stress, thread tables, materials, energy production, safety factors, gear ratios, bearings, fits of shafts and holes. Trusses, frames and sections are in `frames`.
*deflection of a 3 m beam with 500 N in the middle* · *density of aluminium 6061* · *m8 thread pitch* · *tensile strength of steel*.
Data: Materials from NASA and other US publications, collected line by line; section tables written from public dimensions; Ember energy data (CC BY 4.0). Truth: Beam formulas proved from the differential equation by the checker; worked examples. Traps: Values of materials are ranges; direction of load; not a design approval, said on every page. Later: Fatigue, fracture, more materials against temperature.

**`tax`** (30). Income tax of the USA for given years, then one country after the other, each as its own table with year; net pay; tax by step as a table.
*income tax on 60000 in 2025 single* · *marginal rate at 90000*.
Data: Rates from the governments' own pages, by year, as facts files. Truth: Examples in the official instructions; a second person for each table. Traps: Refuse years without a table; deductions are assumptions and shown; not advice; work every year, so only with someone who keeps it. Later: More countries, contributions.

**`measuring`** (45). Measurements with uncertainty: what each input adds (budget), standard and expanded uncertainty, rounding to a sensible digit, weighted means, calibration lines, agreement of two results, tolerance chains by worst case and by chance.
*2.30 +- 0.05 times 4.1 +- 0.1* · *mean of 9.8, 10.1, 9.9 with its error* · *does 5.2 +- 0.1 agree with 5.0 +- 0.05* · *tolerance of three parts 10 +- 0.1*.
Data: none. Truth: Python `fractions`; the examples printed in JCGM 100; simulation with a fixed seed inside its bounds. Traps: The same measurement twice is not two; a rectangle is not a bell; first order fails near a minimum, say so; percent of value or of full scale. Later: Whole distributions through a formula (JCGM 101), interlaboratory tests.

**`models`** (60). Models on the columns of a table: linear with groups, analysis of variance with comparisons afterwards, logistic, Poisson, Kaplan-Meier, log-rank, Cox; one result kind with coefficients, intervals, prediction, checks and pictures.
*(table open) does price depend on size and city* · *survival curves by group* · *odds ratio of smoking*.
Data: Palmer penguins (CC0 by its CRAN page, to be read again before use). Truth: Exact normal equations for small tables; likelihood at its top by the slope test; R as a judge beside it. Traps: Which group is the reference; complete separation in logistic models; rows left out are counted and named; shares explained never read as cause. Later: Mixed models, robust errors, surveys with weights, competing risks.

**`feedback`** (60). Control: transfer functions and state matrices as one kind, series, parallel and closed loops, step response, Bode, Nyquist, root locus, margins, Routh, PID, state feedback, observers, sampling. The page proves for which gains a loop is stable.
*step response of 1/(s^2+s+1)* · *is this system stable* · *for which K is K/(s(s+1)(s+5)) stable in closed loop* · *PID for 10 % overshoot*.
Data: none. Truth: Routh and Sturm in fractions against the roots; simulation with two step sizes; tests of python-control (BSD) and ControlSystems.jl (MIT) with their notices. Traps: Unstable pole and zero that cancel are named; margin with several crossings; phase in one unwrapped line; stable in the sampled model is not stable in the plant. Later: Kalman filter, models from measurements, robust and predictive control, nonlinear loops.

**`proofs`** (45). Evidence that others can check: certificates of identities, antiderivatives, factorisations with primality, membership in an ideal, sums of squares, telescoping sums; a readable text and a Lean 4 file for each; induction and "show that" for a short list of forms.
*show that sqrt(2) is irrational* · *prove a^2 + b^2 >= 2ab* · *certificate for 2^127 - 1 is prime* · *sum of k^2 with proof*.
Data: none. Truth: `quod-check` reads each certificate; planted wrong ones are rejected; 200 exports run through Lean on our machine, if the owner allows it as a test tool. Traps: Conditions become hypotheses, never comments; no gap in an exported file; "passed in Lean" is a remark beside our own grade. Later: Inequalities by cylindrical decomposition, geometry, export of steps.

### Wave 8: pictures, circuits, fluids and machines, MATLAB files, lessons

**`images`** (85). Images as packed bytes: size, crop, scale, turn, channels, thresholds, blur, edges, components, histogram, arithmetic, drawing on images, QR and bar codes both ways.
*qr code for "hello"* · *make this picture grey* · *size of this image*.
Data: none. Truth: Small images worked out by hand, laws (turning four times), convolution against the direct sum; QR against the examples of the standard. Traps: Needs `Data::U8` first and writer version 2; colour space with or without gamma; borders; memory asked before it is taken. Later: Segmentation, features, text in pictures, video.

**`circuits`** (50). Circuits as values: parts and nodes, written as text, SPICE netlist or drawing; all voltages and currents; transfer function in letters; alternating current, switching on, diodes and transistors with simple laws; drawing.
*divider 10k 4.7k at 12 V* · *Vout/Vin of an RC low pass* · *current through R3 in ...*.
Data: none; part laws from textbooks, no maker's models. Truth: Node equations against loop equations; energy balance; exact in letters against numbers. Traps: Floating nodes and short loops are named; direction of arrows; several working points of a nonlinear circuit: all in the range, or "one found". Later: Real part models brought by the user, noise, digital circuits.

**`fluids`** (45). Properties of water and steam, humid air, dry air and ten refrigerants from any two of temperature, pressure, enthalpy, entropy and quality; T-s, p-h and humid-air charts with the states drawn in; Rankine, refrigeration, Otto and Brayton cycles; flow in pipes and pumps.
*enthalpy of steam at 10 bar and 250 C* · *boiling pressure of R134a at 5 C* · *cooling cycle between -10 and 40 C* · *pressure drop of 3 L/s in 50 m of 40 mm pipe*.
Data: IAPWS-IF97 (publication allowed if IAPWS is named), CoolProp coefficients (MIT, a person reads licence and papers first). Truth: The check values printed in the IAPWS documents; two routes to each state. Traps: Outside the range is refused with the range; boiling is a corner; reference state of enthalpy; the error of the source is not the rounding error. Later: Mixtures, combustion, cycles from parts.

**`machines`** (45). Systems in time: parts and equations put together to one `Model`, events, samples, sampled controllers, a block diagram as text and picture, thirty parts (mass, spring, resistor, tank, heater, motor), curves with sliders. Differential equations by formula are in `equations`, control in `feedback`, fields in `meshes`.
*mass on a spring with friction* · *tank that fills and drains* · *heater with a switch at 20 and 22 degrees*.
Data: none. Truth: Exact solutions of linear systems; kept quantities; two step sizes; events found by bracketing. Traps: Too many or too few equations are named with their part; units in every equation; switching without end in a finite time; order of blocks must not matter. Later: Hydraulics, thermal networks, larger Modelica subset.

**`marrays`** (260). The meaning of MATLAB's functions on arrays: columns first, growing, `end`, logical masks, broadcasting, `NaN` and `Inf`, whole numbers that stop at their limits; about 260 functions as spellings of what `NumericArray`, `vectors`, `signals`, `plots`, `strings` and `chance` compute, in a name space of their own.
*none of its own; dropped .m files and cells with that notation*.
Data: none; the list of names by use is our own count. Truth: Octave run as a judge beside it (GPL: nothing copied, neither code nor tests); 200 public scripts under free licences with a published number of solved, refused and wrong. Traps: `sum` of one row; `length` against `size`; 1 x 0 arrays; `a(3)=5` creates; a missing function stops the run at a named line; a result is never above machine grade. Later: Cells, structs, `sprintf` in full and tables (500 functions), classes only if asked for.

**`code`** (45). Formulas, filters, controllers, fits and small programs as source in C, Rust, Python, MATLAB, Fortran, JavaScript and Excel, with a test beside it that runs the same numbers; expressions of SymPy, Maple, Maxima, TI and Excel read back.
*(a + b)^2/c as python code* · *this filter as C* · *sqrt(x)\*%pi from Maxima*.
Data: none. Truth: Written source compiled and run against the exact value on 1,000 points where a compiler stands on the test machine; written and read back is the same expression. Traps: `1/2` is 0 in C; `^` in Python; powers of whole numbers overflow; the error of the written code is stated, or that nobody knows it. Later: Whole programs, code without memory allocation, other languages.

**`worlds`** (40). Fourteen small worlds with one recipe (state, rule, picture, controls): pendulum, throw, spring, planet, gas, waves, circuit, populations, predator and prey, coins piling up, queue, epidemic, heat in a rod, traffic. Every world shows its equations and can be changed.
*simulate a pendulum* · *predator and prey* · *flip 1000 coins* · *throw a ball at 45 degrees on the moon*.
Data: none. Truth: Exact solutions where they exist; kept quantities watched (energy, number); seed fixed. Traps: The picture is a draft without a grade; a model is not the world: its limits stand beside it; chaos: the course after some time is not a prediction. Later: Worlds written by teachers, two coupled worlds.

**`lessons`** (35). A document with an order: try first, locked answers, notes for the teacher; twenty sheets written by us; a report from the files a class hands in: who got how far, which slip is common; profiles that leave functions out.
*lesson on quadratic equations* · *sheet about fractions for grade 7*.
Data: Own sheets and those of others under CC BY 4.0, if the owner agrees. Truth: Every sheet solved by the engine in every edition; a second person reads each. Traps: No names are asked and nothing leaves the machine; locked is not secret in a file, say so; languages need people, not counts. Later: 100 sheets, more grades and countries.

### Wave 9: mathematics further on: logic, curves, regions, series, residues

**`logic`** (45). Truth tables, normal forms, satisfiability with a witness, sets as values, Venn drawing, quantifiers over finite sets, proofs of simple statements.
*truth table of p and (q or not r)* · *is (p implies q) or (q implies p) always true* · *A = {1,2,3}, B = {2,4}: union*.
Data: none. Truth: All rows of the table; witness for "can be true", all rows or a proof log for "cannot". Traps: "or" in a sentence is not always logic; empty set; number of rows doubles with each letter. Later: First-order proofs, larger SAT, regular languages.

**`curves`** (65). Named curves and surfaces, fractals, tilings, knots, remaining special functions with their pages.
*plot a cardioid* · *area of an astroid* · *mandelbrot set* · *bessel function J0 zeros*.
Data: none, written by us. Truth: Length and area by certified integration; special functions by mpmath and `quod-special`. Traps: Names with several forms; budget for deep zooms; branch cuts named. Later: 30 special functions of the map (Meijer G, Heun, Mathieu).

**`regions`** (65). Regions as values: membership, area, volume, hulls, Voronoi and Delaunay meshes, polyhedra, meshes in files.
*volume of a dodecahedron with edge 2* · *convex hull of these points*.
Data: none. Truth: Euler's formula, volume by two ways, exact predicates against machine arithmetic. Traps: Nearly equal points need exact predicates (`quod-num`); open and closed borders. Later: Boolean operations on solids, 3D printing.

**`series`** (60). Time series as values, moving averages, trend, season, autocorrelation, simple forecasts with range, Markov chains, queues, reliability; rare and historical units.
*moving average of ...* · *steady state of this Markov chain* · *queue with 10 arrivals an hour*.
Data: none; units written by hand from public domain books. Truth: Exact solution of small chains; simulation with fixed seed inside bounds. Traps: Gaps and unequal steps; a forecast is never more than Checked; units of the same name in different countries. Later: ARIMA, stochastic differential equations, logs of measuring devices with limits.

**`domains`** (55). Mathematics over something else: whole numbers modulo n, finite fields, algebraic extensions, polynomials and matrices over them: factoring, inverse, linear systems, tables of a field, normal forms (Hermite, Smith). One option `Over`; `Modulus` and `Extension` are read as it.
*factor x^4+1 modulo 5* · *inverse of x+1 in GF(9)* · *solve 3x = 4 mod 7* · *multiplication table of GF(9)* · *x^2 = 2 in Q(sqrt 2)*.
Data: none; polynomials for the fields computed, their choice named. Truth: Axioms over all elements of small fields; multiplying out; SymPy and brute force. Traps: Modulo a number that is not prime; elements of two domains are refused, not mixed; which root is meant; needs `quod-algebra` first. Later: p-adic numbers, function fields, large sparse matrices.

**`clusters`** (50). Distances, k-means, trees of clusters, density clusters, nearest neighbours, reduction of dimensions, decision trees and forests, measures of quality, a test part kept aside. Every method by its name.
*cluster these numbers* · *nearest neighbours of ...* · *decision tree for this table*.
Data: Palmer penguins (CC0), others only with a clear licence. Truth: Python by hand on small sets; order of rows does not matter; the best k-means of up to 12 points by counting all. Traps: Results depend on start values: seed in the record; never more than Checked; scale of the columns; a silent choice of method (`Classify`, `Predict`) and the layers of neural networks are not offered until the owner decides, although "Gain" counts their names. Later: Neural networks as mathematics, features of texts.

**`trials`** (45). Plans of experiments (factorial, blocks, response surfaces), control charts with their rules, process capability, study of a measuring system, acceptance sampling, reliability.
*control chart of ...* · *cpk with limits 9.9 and 10.1* · *plan for 3 factors at 2 levels* · *sample size for a lot of 500*.
Data: constants of control charts computed, not copied. Truth: Constants by integration; published worked examples; plans checked for balance. Traps: Short or long term spread; the rules that raise an alarm are chosen and shown; words "stable" and "capable" are not the same. Later: Optimal plans, mixtures, sequential tests.

**`tiles`** (40). Pictures for the first school years that can be pulled: number line, fraction bars, ten-frames, place value, balance, clock face, algebra tiles, area of a product, money, column addition and long division step by step.
*show 3/4 as a bar* · *27 + 35 with blocks* · *long division 845 : 6* · *half past four on a clock*.
Data: none. Truth: The picture says the same as the numbers for all small cases; two teachers look at them. Traps: Written methods differ by country (long division has at least five forms); coins by currency; words fit for children; everything works without colour and by keyboard. Later: More manipulatives, sounds, large print.

### Wave 10: modern algebra, chance and motion in depth

**`groups`** (45). Permutations, cycles, finite groups given by generators: order, elements, membership, orbits, subgroups and their lattice up to order 200, classes, isomorphism of small groups, Cayley tables, named groups.
*cycles of (1 3 2)(4 5)* · *order of the monster group* · *subgroups of S4* · *is Z6 isomorphic to S3* · *how many ways to colour a cube with 3 colours*.
Data: none; small groups are constructed, no copy of a library. Truth: Axioms for all elements; order from a stabiliser chain against counting; known numbers of groups. Traps: Left or right product is named; names with several meanings (D4 or D8); budget for large groups. Later: Characters, finitely presented groups, Sylow subgroups of large groups.

**`ideals`** (35). Polynomial systems as ideals: membership with factors, intersection, quotient, elimination, dimension, radical, primary parts of small ones; other orders of terms and a faster basis.
*is x^2 - y in the ideal (x - y, y^2 - y)* · *eliminate t from x = t^2, y = t^3* · *implicit equation of a parametric curve*.
Data: none. Truth: Membership by multiplying out the factors; the basis reduces every generator to 0; two orders give the same ideal. Traps: Growth without warning: budget; over the real numbers or the complex ones; the kernel's `GroebnerBasis` keeps no factors today. Later: Modules, free resolutions, local rings.

**`numberfields`** (45). Quadratic fields with class number and unit, Pell and other equations in whole numbers, lattice reduction, "which formula gives 2.4048", elliptic curves over Q and modulo p: adding points, torsion, counting, rank as two bounds with the reasons.
*x^2 - 61 y^2 = 1* · *class number of Q(sqrt(-23))* · *points on y^2 = x^3 - x + 1 modulo 101* · *which formula gives 0.6931471*.
Data: none; published tables as a test only. Truth: Points put into the curve; Hasse bound; class numbers by counting forms. Traps: A bound is never shown as the value; results under an unproved hypothesis carry it; a formula for a decimal is a guess and called so. Later: General number fields, isogenies, larger ranks.

**`tensors`** (40). Quaternions, products and contractions of tensors, indices, the Levi-Civita symbol; from a metric: Christoffel symbols, Riemann, Ricci and scalar curvature, geodesics; curvature of curves and surfaces.
*christoffel symbols of the sphere* · *ricci scalar of the schwarzschild metric* · *quaternion for 90 degrees about z* · *curvature of a torus*.
Data: none. Truth: Bianchi identities; flat metrics in odd coordinates give 0; published metrics. Traps: Signs and order of indices differ between books: the page names the choice; where the coordinates fail; size of intermediate formulas. Later: Abstract indices, forms, bundles.

**`automata`** (45). Cellular automata, Turing machines, L-systems, algorithms shown step by step (sorting, search), random walks, finite state machines and simple state charts with "can this state be reached", proved.
*rule 30* · *game of life glider* · *show quicksort on 5 2 8 1* · *smallest machine for (ab)\**.
Data: none. Truth: Published patterns, laws (glider moves by one after four steps). Traps: Endless machines: budget; numbering of rules. Later: Regular languages and grammars.

**`counting`** (45). Partitions, tableaux, posets, words, lattice paths, generating functions as objects, recurrences found and proved from the first terms, inclusion and exclusion, designs, matroids of small size.
*partitions of 10 into distinct parts* · *young tableaux of shape 4,2,1* · *how many ways to change a dollar* · *recurrence of 1, 3, 13, 63*.
Data: none. Truth: Lists counted completely for small sizes against formulas; two proofs by different routes. Traps: Order counts or does not: the page asks or says; "a rule that fits" is not a proof. Later: Species, symmetric functions, asymptotics.

**`belief`** (45). Bayes for own models: one to three unknowns, discrete ones summed exactly, others by bounded integration, then by sampling with warnings; standard pairs in closed form; prior, posterior and prediction as pictures; comparison of models.
*coin with 7 heads of 10, uniform prior* · *how sure is it that A is better than B, 12 of 100 against 18 of 110* · *update after a second test*.
Data: none. Truth: Closed forms; exact sums; samplers against both with a fixed seed. Traps: The prior is always shown and can be changed; a sample is never more than Sampled; chains that have not mixed refuse to answer. Later: Hierarchical models, Hamiltonian sampling, model checking.

**`motionlaws`** (35). Equations of motion from energies: Lagrange, Hamilton, constraints, small oscillations and their modes, kept quantities, rigid bodies, joined pendulums; the equations go on to `equations` and `worlds`.
*equations of a double pendulum* · *lagrangian of a bead on a turning hoop* · *modes of two coupled masses*.
Data: none. Truth: Newton's way against Lagrange's; energy along the solution; limits of small angles. Traps: Forces that take energy; coordinates that depend on each other; signs of angles. Later: Robots with many joints, fields.

### Wave 11: fields on meshes, frames, transmission, symmetry

**`meshes`** (45). Partial differential equations: heat, waves, potential, plane stress on a triangle mesh with conditions at the border; separation of variables on simple shapes; sections under torsion; the field as one value with a picture and an estimate of the error.
*temperature in a plate with one hot side* · *string plucked in the middle* · *stress around a hole in a plate*.
Data: none. Truth: Exact solutions on rectangle, disc and strip; three meshes with the order of convergence; the published NAFEMS ellipse case. Traps: A coloured picture proves nothing: error estimate always; corners where stress has no limit; at most some 10^5 unknowns, else refused. Later: Solids in space, contact and flow stay out; adaptive meshes.

**`frames`** (40). Properties of cross-sections, trusses, continuous beams, plane frames with shear, moment and deflection; standard sections written from public dimensions; the lightest section that carries a load.
*moment of inertia of an I section 200 x 100* · *forces in this truss* · *frame with 10 kN/m* · *lightest beam for ...*.
Data: Section dimensions from public standards line by line; no text of building codes. Truth: Equilibrium in fractions; energy method against stiffness method; beam formulas of `engineering`. Traps: Mechanisms (too few bars) are named; signs of moments; no approval, on every page; needs a reader from the field. Later: Buckling of frames, space frames, vibration.

**`fixed`** (35). Numbers with a fixed point: word length, scaling, rounding, overflow, noise of rounding; filters and controllers with rounded coefficients; "never overflows for inputs up to 1", proved by intervals.
*0.1 as Q15* · *does this filter overflow with 16 bits* · *range of a signed 12 bit number with 8 bits after the point*.
Data: none. Truth: All values of short words counted; interval bound against the worst input found. Traps: Shifting rounds down; two ways to wrap; the bound is safe but not always tight. Later: Choice of word lengths by itself, floating point errors of programs.

**`links`** (40). Digital transmission: modulation, noise, error rates, capacity, error-correcting codes (Hamming, Reed-Solomon, convolution, LDPC), spectra, link budgets.
*bit error rate of QPSK at 7 dB* · *encode 1011 with hamming(7,4)* · *capacity of 20 MHz at 15 dB*.
Data: none. Truth: Formula against simulation with a fixed seed; codes over all short words; decoding undoes any allowed error. Traps: Per bit or per symbol; dB of power or of voltage; bits first or last. Later: Channels that fade, several antennas, synchronisation.

**`symmetry`** (35). Point groups of molecules, the 17 wallpaper and 230 space groups, characters, crystal lattices, planes and spacing, X-ray angles.
*point group of ammonia* · *symmetry of this pattern* · *distance of the 111 planes in copper*.
Data: Group tables constructed from generators, not copied from the International Tables. Truth: Group axioms; numbers 17 and 230 reached by our own listing; characters by orthogonality. Traps: Several settings of the same group; Hermann-Mauguin and Schoenflies names; needs `groups`. Later: Vibrations and selection rules, magnetic groups.
