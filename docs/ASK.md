# Ask: a line of text in, a page out

The web page and `quod ask` call `quod_all::door::open`. It asks the [areas](AREAS.md) first and then the readers described here, and both give the same kind of page. A text that begins with `maths:`, `facts:` or `everyday:` goes straight to these readers.

`quod-ask` reads a question in everyday words, school notation, LaTeX or the language, and answers it with a page: how it was read, the result with its grade, and cards that belong to this kind of question. It is a program of fixed rules. The same text always gives the same page.

## Calling it

```rust
let mut brain = quod_engine::Engine::new();
let cx = quod_ask::Context::of_locale("en-GB", Some((2026, 12, 31)));
let mut asked = quod_ask::open("days until Christmas", &cx, &mut brain);
show(&asked.page);                                   // the answer is there
while let Some(card) = asked.next(&mut brain, 100_000_000) {
    add(card);                                       // slow cards follow, each with its own budget of work
}
```

`Asked::finish` computes everything at once. `Page::json` and `Page::text` write the page. `Context` holds what the text can't say: the date, and whether 12/3/2024 has the day first. Without a date, "days until Christmas" is refused.

The evaluator stands behind the trait `Brain` (`run`, `answer`, `answer_text`, `fresh`), implemented for `quod_kernel::Kernel`. Another evaluator needs only these four functions.

On the command line: `quod ask "..."`, with `--json`, `--proof` or `--lean` (only the proof file of a statement), `--today 2026-12-31`, `--day-first` or `--month-first`. Without a question it reads standard input, for working of several lines.

In the browser, `quod-wasm` has these functions. The input of the first three is `2026-12-31 en-GB`, a new line and the question.

| Function | Returns |
|---|---|
| `quod_ask()` | the page |
| `quod_answer()` | the answer of a session, for a cell of the notebook. Definitions stay. For a question in words it has the headline of the page, its notes and sources, its `formula` in MathML if the headline is one, and `cards`: the other cards of the page, each with its plain `text` as well |
| `quod_names()` | the functions of the areas, `[[name, how it is called, what it does], ...]`, for the suggestions of the notebook |
| `quod_lend()` | takes a file that calculations may read, until the page is closed: its name, a new line and its bytes; a name alone takes it back. Nothing is returned |
| `quod_ask_reading()` | `{"reading": ...}`: how the text would be read, for showing it while somebody types; null where it is not understood or would take long to settle |
| `quod_ask_next(millions)` | `{"card": ..., "more": true}` until `card` is null |
| `quod_value()` | `{"value": "..."}`: what a call gives, as text, without touching the session; null if there is no value. The fields of a sheet of exercises ask with it |
| `quod_plot(svg)` | a picture drawn again: `{"scene": ...}`, or `{"svg": "..."}` if `svg` is 1, or `{"error": "..."}`. The input is the window `x0 x1 y0 y1` with the width and height in pixels, or only the size, ` draft` behind them for fewer points, then a new line and the `source` of the scene |
| `quod_pull()` | the call behind a drawing computed again after one of its handles was moved: `{"card": ..., "reading": "...", "query": "...", "call": "..."}` or `{"error": "..."}`. `query` asks for the page about it, `call` draws it. The input is `number x y` with the place in the units of the picture, or `number value 0` for a slider, and ` draft` behind it while something is moving: then `"draft": true` is in the reply, the picture may be coarser, and it has to be asked for again without the word before anybody keeps it. It ends with a new line and the `source` of the card |
| `quod_turn()` | a `layout` with `live` after an input in it was moved or a button pressed: `{"card": ...}` or `{"error": "..."}`. The input is the number of the button or an empty line, one line `letter`, tab, `value` for each letter, an empty line, and the `source` in `live` |
| `quod_report()` | the page asked for last, with the cards that were fetched, as a document: `{"text": "..."}` or `{"error": "..."}`. The input is `html`, `md`, `tex` or `quod` |

`web/worker.js` wraps them. The page compiles the core and sends it with `{core, tool, parts}`: `tool` unpacks the parts of the engine, and `parts` has those that an earlier worker fetched, so that a stopped worker is replaced at once. When a question comes to a function that is in no part that is here, the worker fetches it in the middle of the answer (`web/join.js`), says `{waiting: true}` and `{waiting: false}` around that, and sends the page the module of it with `{part, module}`. A table that few questions need comes in the same way (`quod_pack`, which the module imports as it does its clock); without a connection the reply is a `crash` with `missing`, which says so. A file that somebody opens in the page goes to the worker as `{kind: 'lend', name, bytes}`, and without `bytes` it is taken back. Then the page posts `{id, kind, ...}`:

- `ask` with `text`, `today`, `locale`: replies `{id, out, ms}`, then `{id, card, more}` for every card and `{id, done: true}` at the end. If `out.more` is false, nothing follows. Definitions of earlier questions are forgotten, so the same address gives the same page. A new question stops the cards of the old one.
- `reading` with the same fields: replies `{id, reading, formula}`.
- `pull` with `source`, `handle` and `at`: replies `{id, card, reading, query, call}` or `{id, error}`.
- `turn` with `text`, the input of `quod_turn`: replies `{id, card}` or `{id, error}`.
- `report` with `text`, `today`, `locale` and `format`: asks the question again with all cards and replies `{id, text}` or `{id, error}`.
- `plot` with `source`, `box` (the numbers above) and `svg`: replies `{id, scene}`, `{id, svg}` or `{id, error}`.

`web/cards.js` draws the cards for the page and for the notebook.

What the page does under the hand, on Ask and in the notebook alike, and what `scripts/check-web.js` holds it to:

- While an answer comes in, nothing that is read moves. The old answer turns pale as soon as the question changes, and goes when the new one is there.
- A formula that is too wide is first set smaller, then goes on in the next line before a sign (`broken` in `cards.js`), and only then scrolls in its own row, whose edge fades. The page itself never scrolls sideways, from 320 px on.
- The wheel and one finger that moves up or down move the page. A picture is moved with the mouse or with two fingers, and made larger with its buttons, two fingers, or Ctrl and the wheel. A slider that the finger only passes stays where it was.
- On a touch screen a button below the box begins a new line, and Enter computes. Every control is at least 44 px high for a finger.
- A menu opens upwards where there is no room below. Arrows move in it, Escape leads back to its button, and Tab past its end closes it. The notebook has the focus in a panel as soon as the panel opens.
- Pages are printed on white, with wide formulas broken and without controls.

A name of at least two letters that a page gave to a value is kept in the browser. A later question that is not understood, and has such a name in it, is asked once more with `name = value` in front. The address then holds these lines too, so it gives the same page to everybody.

## How a text is read

The order is fixed and the first reader that understands the whole text answers.

Before all of them comes the notation of other programs (`crates/quod-ask/src/notation`): MATLAB, Python with NumPy and SymPy, Maple, PARI, R, pocket calculators, Desmos and GeoGebra. Their commas, colons, braces, percent signs and backslashes mean something else than in a question, and a reader that does not know them would make a list, a ratio or a product of them. `spell.rs` first brings the signs to one form (`x <- c(2, 4)`, `[1...5]`, `ROUND(3,14; 1)`), then a text that is notation from beginning to end becomes a tree. `data/notation.tsv` says what each call is in Quod's language, `solve(f, x)` or `integrate(f, (x, 0, 1))`; a program with arrays goes to the area `marrays`; `A = (1, 2)` is a point, and braces behind a formula are its range. What is understood and cannot be done is refused, with a form that works and has the numbers of the question. What means two things, `a[1]` or `1:5`, is not decided here. `notation/tests.tsv` shows some 1,250 texts with what becomes of them, ordinary questions among them, which have to pass untouched.

1. Lines that give names to values and then use them, `rent = 900`, `food = 400`, `rent + food`, are a small calculation (`quod-all`, `names.rs`). Other lines are somebody's working, if `quod-work` can follow them.
2. `maths:`, `facts:` or `everyday:` in front names the reader.
3. Input in the language, such as `Solve[x^2 == 2, x]`, goes to the evaluator.
4. Wordings that would be misread are put into a form that means the same, and the page says so if the meaning was chosen: `6x^2/2x` is `6x^2/(2x)` because the letter stands above and below the line, and `E` and `I` are quantities in `solve V = IR for I`.
5. Texts that mean two things are settled by a list with one rule each: Mercury is the planet, `12/3/2024` is a date, `2, 5, 8, 11` is a sequence, `ln x^2` is `ln(x^2)`. The page names the rule and links to the other reading.
6. Phrases of this crate; then money, dates and chance (`quod-life`); then facts (`quod-facts`); then school notation. If another reader gets a different number from the same text, the page links to it.
7. The same with the words in another order ("x^2 - 9 factor") or in the words of `claims`, `wording`, `everyday` and `school`, then with misspelt words corrected. A correction is always shown. It costs the answer its grade unless what was typed is no word at all and only one known word is near it: "derivitive" can be nothing else, "friction" is no misspelt "fraction" (`data/slips.txt`, made by `scripts/ask/slips.py`).
8. Otherwise the page says why there is no answer, or names the word that was not understood and offers up to three questions that do work. Each was tried before it is offered.

No reader may skip a word. A phrase has to fit the text from beginning to end, and only words that carry no meaning ("please", "the") may be optional in it.

The phrases are sorted by subject, one file each in `crates/quod-ask/src`:

| File | Reads |
|---|---|
| `asks/frames` | situations with several quantities: bought and sold, a change in percent, growth, loans, saving, fuel, break-even, paint, shadows. Each is a file in `data/asks/` with its quantities, rules, sentences and examples; the word of the question names the quantity, every word and every number needs a place, and two readings that differ give no answer |
| `asks/roots` | what stands under a root: a unit (`square root of 50 m^2`), or a sum whose end was not said, which is asked back |
| `asks/parts` | two named parts of a whole (a ratio, a mixture, so many more of the one than of the other) and an amount that is so many percent of another one: each name is compared |
| `asks/same` | `data/asks/same.txt`: sentences that ask the same as a shorter one (`what must I add to 37 to get 100`), limits in which n counts, and a word of school before a formula in the language |
| `claims` | somebody's own result: "is 3/4 + 1/2 = 4/6 right" |
| `wording` | other ways to ask the same, small questions, and reasons for questions that nobody can answer |
| `graph` | pictures |
| `numbers`, `sets`, `lines`, `shapes`, `matrix` | arithmetic, logic, coordinates, geometry, linear algebra |
| `laws`, `topics` | formulas of physics, chemistry and finance |
| `family` | curves with letters in them, `y = a x^2 + b x + c`: what is true of all of them, and a picture with sliders |
| `sums`, `calc`, `fields` | series, calculus, several variables and differential equations |
| `methods` | named methods, orthogonal polynomials, remainders, distributions |
| `everyday` | shopping, cooking, sport and puzzles |
| `tally` | stories of a few sentences, read before all others: what there is, what one of each costs or holds, how it changes, what is asked for. See "Stories" below |
| `abroad` | short notes in the school words of other countries, "ggT von 24 und 36", "20 Prozent von 50". Only where one word is enough; the answer stays English and a note says how the word was read |
| `told` | the one place where stories are answered: it asks the readers of this crate and `quod-story`, each on its own, and compares. See "Two readers" below |
| `story` | word problems about numbers, ages and amounts: every sentence becomes an equation, and one that cannot is named in the refusal |
| `tales` | stories that are one known question: a stone that falls, two trains, a tank with two pipes. A word that is on no list keeps the story from being told |
| `change` | things that come and go: "Tim has 45 marbles, gives 12 to Lea and loses 5". One number and one known verb in every clause, all about one thing, or nothing is answered |
| `rates` | one rate and one question about it, in any units that fit: "A cyclist covers 5 km in 25 minutes. How long will 8 miles take her?" Every number has to be used and every word has to be known, so "uphill" or "with a break" ends it |
| `plots` | two or three sentences that every schoolbook has, whose numbers go into one calculation: fields and tiles, paint, a pool, shadows, mixtures, what a lamp costs |
| `labels` | a name beside each value: "visitors 2021: 340, 2022: 410 increase in percent" |
| `argue` | an argument in everyday words, "If it rains, the street is wet. The street is wet. Does it rain?": each statement gets a letter, and logic says whether the last one follows |
| `aloud` | sums as they are read aloud: "twice the sum of 3 and 4" is 2*(3 + 4). What is named holds together, and where the words at the end may belong to the last number alone the page names the other reading too |
| `late` | the last wordings, tried when everybody else has given up |

Two readers in `crates/quod-all` put questions together. `versus` compares two things of which each is asked by itself, and `inner` answers a question inside another one: "derivative of x^3 as python code", "population of france plus population of spain". The inner answer has to be one line, and it stands above the steps.

When the evaluator leaves an integral, sum, limit, equation or optimum unanswered, the specialised crates are asked (`depth.rs`), and their status and conditions are taken over.

## Statements

"is it true that ...", "prove that ...", "for all ...", "if ... then ..." and rules such as `(a+b)^2 = a^2 + 2 a b + b^2` go to `quod-prove` before any other reader (`quod-all`, `proofs.rs`). It reads the tree of what was typed, before anything is calculated, looks for numbers that contradict it, and only then for a proof. The grade is made from the proof file itself, which the checker reads again at the door; if its sentence is not the statement that is shown, there is no answer.

A number and a unit on both sides, as in `1 h = 3600 s`, is no statement about letters: the conversion of units says whether it is right, with a link to the letters if both units have one. `3 m = 3 s` and `0^0 = 1` are neither true nor false, and the page says why. A statement whose conditions no number fits is proved, and the title says that it says nothing.

An equation stays an equation. Without such words a relation is a statement only if it can be proved, or if both sides speak of the same two or more letters and a sum under a power, root or line is taken apart wrongly. So `x^2 = 5x` is solved, `x y = x + y` is a curve, and both have a link to the other reading. Statements with functions that `quod-prove` doesn't know, such as ArcSin, are left to the older reader of claims, which has no file to offer. Sine, cosine and tangent stand in a file as two unknown functions with seven suppositions, the addition formulas among them, so the grade is `follows`. A false one is refused with rounded values, and its grade is `checked`.

`the population of France is 68 million` gets the figure of the source beside it and no verdict.

### A proof line by line

A text whose first line is a statement ("Prove: ...", or a sentence with "if", "for every" or "there is") and that goes on below it is a sheet: a person proves something there. `quod_prove::sheet` judges each line by itself. It looks for numbers that fit everything above and not this line, then for a proof of the line from as few of the lines above as will do. A line that is wrong, open or not read is not used further down. If the lines above cannot all be so, as in a proof by contradiction, a line counts only if it follows from a part of them that can.

Words that name a part open a box: `Case 1: n is even`, `Suppose n is odd`, `By induction on n`, `Start: n = 1`, `Step: from n to n + 1`, `From left to right`. What was found inside is not known outside; the box gives back what it has shown. A supposition that is no case, no opposite and no direction makes the statement narrower, and the rest stays open.

At the end the lines are put together to one proof file for the statement (`compose.rs`). The proof is called complete only if every part is closed, no line is left that did not hold, and the checker accepts a file. If these lines could not be put into one, the machine's own proof is offered, and the page says so. The words `hint` on lines at the end ask for that many steps of a proof from there.

`tests/sheets.tsv` has wrong lines of the kind pupils write, proofs that are never complete, and whole ones.

## The page as JSON, version 1

`version` changes only when a program that reads the old form would misread the new one. New fields and new kinds of cards can appear without that, so skip what you don't know.

| Field | Meaning |
|---|---|
| `version` | 1 |
| `query` | the text as typed |
| `reading` | see below |
| `answer` | see below, or null |
| `problem` | null, or `message`, `word` (what was not understood, or null) and `nearest`: links that work, which share the words that carry the question, or nothing |
| `cards` | the cards that are ready |
| `more` | true while `next` can add cards |

A **piece** is `{"text"}`, or `{"text", "mathml", "tex"}` for a formula. A **link** is `{"text", "query"}`: ask `query` when it is chosen.

**`reading`**: `area` ("geometry"), `text` (the question in other words), `say` (the same as a list of strings and pieces, with its formulas typeset), `math` (the formula it is about, or null), `corrected` (list of `{"from", "to"}`), `conventions` (sentences) and `others` (links to readings that were not taken).

**`answer`**: `title`, `lines` (pieces, one for each result), `value` (the unrounded result in the language, or null), `decimal`, `unit`, `grade`, `badge` (true if the page vouches for the result), `reason` (one sentence) and `conditions` (pieces; the result holds when all of them do).

| Grade | Meaning | Badge |
|---|---|---|
| `proved` | the checker returned a proof | yes |
| `follows` | the checker accepted a proof file that starts from suppositions: laws, figures or values, which the card `rests` names | yes |
| `exact` | worked out exactly by one method, without a second one to confirm it | yes |
| `certified` | every digit shown is guaranteed by error bounds | yes |
| `checked` | numerical evidence agrees; not a proof | yes |
| `sourced` | read from a named source | yes |
| `derived` | exact arithmetic on sourced figures | yes |
| `estimate` | a number without a guarantee | no |
| `unverified` | no independent check | no |
| `none` | nothing is claimed, as for a picture | no |

A grade is about the arithmetic and says nothing about the reading. So `quod_ask::honest` takes the grade away where the question was guessed: a word was read as another one (`corrected`), or a wording had no place for it ("Not used in the answer"). It is called at the two exits, `door::open` for a page and `reply::told` for the terminal and the notebook, and nowhere does a page leave without it. A page that is made from another one takes its guesses along (`Reading::inherit`). The page then says so. Where the words leave open which number is which, as in "3 eggs make 12 pancakes, how many for 40", the page asks back (`crates/quod-ask/src/roles.rs`).

**Cards** have `id`, `kind`, `title` and the fields of their kind:

| `kind` | Fields |
|---|---|
| `plot` | `scene`, the scene of `quod-graphics`. Dots and bars of a chart have `rows`, the number of the row in the table for each mark |
| `drawing` | `svg`: the picture, with colours from the page's own style; `source`: what `quod_pull` needs, empty if nothing can be moved; `code`: the call that draws it; `handles`: how many places can be pulled, sliders included; `sliders`: `handle`, `name`, `value`, `from`, `to` for each number that is changed beside the picture |
| `number-line` | `spans`: `from`, `to` (numbers, null at infinity), `fromText`, `toText`, `fromClosed`, `toClosed` |
| `steps` | `steps`: `say` (list of strings and pieces), `math` (piece or null), `from` (null, or the equation that `math` follows from), `checked`, `steps` |
| `rows` | `rows`: `label`, `value` (piece), `grade`, `query` (or null). Ids: `properties`, `shape`, `calculus`, `forms`, `features`, `alternatives` |
| `table` | `head`, `rows`: lists of strings. Id `names`: names and their values, which the page keeps for later questions |
| `bars` | `bars`: `label`, `height`, `marked` |
| `layout` | `html`: markup with the classes `qb-…` of `cards.css` and no styles, with all text escaped; `code`: the call that makes it. If something in it can be moved, `live`: `source`, `said` (sentences) and `inputs`, each with `name`, `value`, `look` (`slider`, `buttons`, `menu`, `tick`, `field`, `hidden`), perhaps `label`, and `from`, `to`, `step` or `choices` with `names`. The k-th element with `data-input="a"` is the place of the k-th input for `a`; an element with `data-press` is a button |
| `notes` | `notes`: sentences. Ids: `notes`, `assumptions` |
| `links` | `links`. Id: `related`; each was tried and works |
| `sources` | `sources`: `claim`, `value`, `valid`, `source`, `licence`, `url`, `retrieved`. Always show this card: the licences ask for it |
| `code` | `code`: input for the notebook with the same result. Left out where the notebook cannot compute it yet |
| `files` | `said`: what the checker of proof files said, to be shown letter by letter; `files`: `name`, `about`, `text` for each file to take along. Id: `proof` |
| `working` | `report`: the report of `quod-work`; with `proof: true` a proof line by line: `lines` (`number`, `source`, `status`, `word`, `depth`, `read`, `why`, `how`), `hints`, `hint` (the text that asks for one more, or null) and `forms` (`text`, `query`) |

## Stories

"Mia buys 3 notebooks at 2.40 each and a pen for 1.80. She pays with a 20 euro note. How much change does she get?" No reader in `tally` is made for shopping, or for any other kind of story:

1. `lex.rs` finds the numbers, units and words.
2. `parse.rs` makes a fact of every number: what it counts, per what, whose it is, with which verb it stands, whether that verb adds or takes away. The question becomes the unit that is wanted and the words it speaks of.
3. `settle.rs` brings a number to what it changes before anything is multiplied: 20 dollars off belong to the price of one jacket and not to the sum for three or to the note it is paid with, "2 dollars less for children" is a price of its own, and two boxes that are sold take their pencils with them. If the story does not say which price or whose boxes, it ends there.
4. `solve.rs`, `special.rs` and `common.rs` hold ways of working: a product of rates, a sum of changes, the way to a goal, two that work together. All of them are tried.

An answer may be refused, but not be wrong with confidence. So a result counts only if

- the units end in what was asked for,
- every number of the story has a say in it: with a slightly different number in its place another answer has to come out (`heeded`),
- every word has its place as well (`account.rs`): a unit, a verb, a thing, a step, a time, a word that the way of working asks for, or one of a short list that says nothing for the sum, each with its reason. A name is told by where it stands, for a thing may be called anything; a word that says a step is taken out, and if the same comes out nobody listened to it. A word that no entry takes ends the story, and the page names it: "Tom finds 5 and mislays 3" answers that "mislays" was not understood,
- two shares told one after the other are shares of what was there before the first of them, unless the rest is named or something came or went in between, and a pure product never answers what is left,
- no two ways end in different numbers: a story that can be read in two ways is refused, and both are named,
- people, boxes and tickets come out whole, or it says how they were rounded; whoever buys gets whole packs and cans for his money,
- who asks how many were eaten or sold gets those, and not what is left,
- money goes the other way than the things: who buys pays, who sells or works is paid, and where nobody says which way it goes there is no answer,
- a price or a share belongs to the number and the word that stand beside it, and who asks for one of several things, or for the reduction itself, does not get the sum or the new price.

`whom.rs` says who gives and who gets: "her aunt gives her 15" and "she gives her aunt 15" have the same verb and the same number, and only the direction tells them apart. If money goes between others, or two purses are told of, there is no answer. What somebody needs or wants to buy is an aim and is never added to what is there ("still needed"), and a question about the discount or the saving is answered by the difference of two prices and not by the price that is paid.

"The shop has 5 employees" in the middle of a story therefore ends it in a refusal, and so does "every second one is free". Sentences without a number are held to the same rule. A word that ordinary stories need is taught as an entry that says where it may stand, with a story as its example, and is called harmless only if it is. A new kind of story is best added as a fact that is read better, and as a new way only if none of the others can reach it. Ways that cannot be checked by changing a number are named in `read`.

### Two readers

The arithmetic of a story is easy to check, its reading is not: a sum can be right to the last digit and answer another question. So every story is read twice. The readers of this crate go by numbers, units and known turns of speech; the crate `quod-story` takes each sentence apart by a grammar and makes equations of its verbs. They share no rules and no word lists. `told.rs` compares, and nobody else decides about it:

| Readers of `quod-ask` | `quod-story` | The page |
|---|---|---|
| an answer | the same | the answer with its grade; two readers came to it on their own |
| an answer | another one | no answer. Both readings, sentence by sentence, and the question which one is meant |
| an answer | every sentence read, but it finds the question open, in doubt or against itself | no answer, and what is missing |
| an answer | a sentence that can mean two things | no answer, and what is open in that sentence |
| an answer | stops at a sentence, and there is a turn in the story that the older readers have no rule for | no answer, and the sentence with that turn |
| an answer | stops at a sentence | the answer without a grade, how it was read, and which sentence the other did not understand |
| none | an answer | the answer without a grade, and how each sentence was read |

Results are the same if they are the same amount: 240 cents and $2.40, 150 minutes and 2 hours 30 minutes, but not 5 hours and 5 o'clock.

The third row costs answers that would have been right. It was measured on some six thousand stories with known answers: where the grammar read everything and found the question open, the older readers were wrong more than twice as often as right. Where it only stopped in the middle they were right more often than wrong, so that is the sixth row. What `quod-story` knows it cannot do (the way around a garden, a price that changes after the first hour, a day that is used only in part) stands in its `limits.rs` and counts as stopping, for then the story is not to blame.

The fourth and the fifth row came out of the first blind round: every wrong answer in it was one that an older reader gave alone, and nearly all of them had a turn in the story that this reader walks past ("and his 3 friends", "instead of", "tomorrow", "in the first hour"). `turns.txt` lists such turns, each with what it leaves open. The list only takes answers away, and never one on which both readers agree.

Turns that lean on what was told before ("all but 9 of them", "gives 5 to each of 9 children", "how many is that in April") are said again in plain words by `retell.rs` of `quod-story` before its grammar reads them, and each such step stands in the account of the reading. Stories without a number that only put people or things in order ("Who is the tallest?") are answered by its `rank.rs`, and only if every order that fits the story has the same one in that place.

A text counts as a story if it tells something before it asks (`story` in `told.rs`): it has a number and a question, two sentences or more, or one sentence that tells something with a verb; it has no signs of a formula and at most 2000 characters. "15% of 80", "loan 200000 at 4% for 30 years" and "3 kg in pounds" are none. For them `quod-story` is not asked, and their grade and their time stay what they were. What the calculator of an area makes of a story falls under the table as everything else does.

### Readers with lists

Two readers of stories have lists of their own, `rates.rs` and `late.rs`. What they make of a story, or of a statement with two numbers and a question after it, keeps its grade only if the wording has a place for every word or if the tally, which accounts for all of them, comes to the same number (`by_pattern` in `roles.rs`). Otherwise the page shows the result without a grade and says that a pattern read it. Two readers that agree outweigh that.

## The order of those that turn a sentence

Before a reader works something out, others may say the sentence in other words. Who is asked, and when, stands in lists with a line for each (`teller.rs`):

| List | File | What it is |
|---|---|---|
| `BEFORE` | `plainly.rs` | tables and roads, in a text of any length |
| `TURNED` | `plainly.rs` | what would be read, but not as it is meant. One after the other, until one says something |
| `EARLY` | `late.rs` | the same with a sign for each: only the first entry whose sign occurs is tried |
| `TAIL` | `late.rs` | after `EARLY`, where that read nothing |
| `LATER` | `late.rs` | when nobody has understood the text |
| `ASKERS` | `read.rs` | the readers with answers of their own |

An entry has a name and a specimen: a sentence that it reads and that no entry above it takes. A test asks them all. So a new entry goes where its own sentences reach it, and if it takes those of another one, the test names both. What an entry makes of a sentence is a `Said`: the text, what the page says about it, the words that have no place in it, and by whom it is. It gets on a page by `Reading::retold`, and `quod-all answers` writes in a column of its own which entry it was. An entry can also say `Stop`: it knows what the sentence is and that something is missing, and nobody after it is asked.

## Tests

`tests/ask/*.tsv` holds the questions with their true answers; `crates/quod-ask/tests/corpus.rs` explains the rules. The truths are written by `scripts/ask/corpus.py`, which computes them with SymPy and mpmath. The trust gate in `tests/trust` is asked in the same way; `tests/ask/trust-differences.tsv` lists every question where a page says something else than the evaluator, with the reason.

`tests/ask/bare.tsv` holds bare words, abbreviations and half sentences ("csv", "after 5", "how much"), and what may be said about each: mostly nothing. A word that is no formula is not multiplied letter by letter.

`tests/ask/everyday.tsv` has a form of its own, which its first lines explain. It is no test that has to pass but a yardstick: `quod-all everyday` counts how many of its questions are answered right, refused, not understood and answered wrongly.

`tests/depth` is the second yardstick: tasks of every field, in words and in code, chosen without regard to what Quod can do. `quod-all depth` counts them, and [its page](DEPTH.md) says how; a wrong answer there fails a test.

`tests/stories.tsv` holds word problems of two and three sentences with their answers, and others where a word more or less has to end in a refusal; `crates/quod-all/tests/stories.rs` asks them as the web page does.

The files `asked-*` come from people who asked without having seen the program, and from sets of our own. Each line is a question that was once refused or answered badly. They show that a mistake does not come back. They do not show how well new questions are understood, because the readers were written with these questions in sight. To measure that, write new questions and count before you fix anything.

```bash
cargo test -p quod-ask
ASK=geometry cargo test -p quod-ask --test corpus everyday -- --nocapture
```
