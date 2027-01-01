# How deep Quod goes

The plan counts how many subjects have a place in Quod. This page counts something else: of the tasks that belong to a subject, how many does Quod really solve? The tasks stand in `tests/depth`, they were written before the work of wave 12 began, and the same command asks them after every wave.

```bash
cargo run -p quod-all -- depth                    # asks all, prints the table and writes it into this page
cargo run -p quod-all -- depth refused calculus   # what was refused in one field, with the reason
cargo run -p quod-all -- depth wrong              # everything that is wrong
cargo test -p quod-all --test depth               # the lists are unchanged, and nothing is wrong that is not known
```

<!-- table: quod-all depth writes it -->
The list `first`:

| Field | Tasks | Solved | Refused | Wrong | of these with a grade |
|---|---|---|---|---|---|
| algebra | 76 | 76 (100 %) | 0 | 0 | 0 |
| calculus | 126 | 125 (99 %) | 1 | 0 | 0 |
| chance | 71 | 70 (98 %) | 1 | 0 | 0 |
| data | 52 | 47 (90 %) | 5 | 0 | 0 |
| dates | 56 | 56 (100 %) | 0 | 0 | 0 |
| graphs | 36 | 36 (100 %) | 0 | 0 | 0 |
| knowledge | 39 | 38 (97 %) | 1 | 0 | 0 |
| language | 109 | 107 (98 %) | 2 | 0 | 0 |
| matrices | 47 | 47 (100 %) | 0 | 0 | 0 |
| money | 40 | 37 (92 %) | 3 | 0 | 0 |
| numbers | 82 | 74 (90 %) | 8 | 0 | 0 |
| numerics | 51 | 51 (100 %) | 0 | 0 | 0 |
| plots | 79 | 79 (100 %) | 0 | 0 | 0 |
| science | 87 | 85 (97 %) | 2 | 0 | 0 |
| shapes | 46 | 46 (100 %) | 0 | 0 | 0 |
| texts | 64 | 62 (96 %) | 2 | 0 | 0 |
| words | 73 | 73 (100 %) | 0 | 0 | 0 |
| **All** | 1134 | 1109 (97 %) | 25 | 0 | 0 |

The list `strangers`:

| Field | Tasks | Solved | Refused | Wrong | of these with a grade |
|---|---|---|---|---|---|
| notation | 200 | 195 (97 %) | 5 | 0 | 0 |
| stories | 200 | 73 (36 %) | 127 | 0 | 0 |
| **All** | 400 | 268 (67 %) | 132 | 0 | 0 |

The list `wave12`:

| Field | Tasks | Solved | Refused | Wrong | of these with a grade |
|---|---|---|---|---|---|
| algebra | 10 | 9 (90 %) | 1 | 0 | 0 |
| calculus | 10 | 7 (70 %) | 3 | 0 | 0 |
| chance | 10 | 5 (50 %) | 5 | 0 | 0 |
| data | 10 | 6 (60 %) | 4 | 0 | 0 |
| dates | 10 | 5 (50 %) | 5 | 0 | 0 |
| graphs | 10 | 6 (60 %) | 4 | 0 | 0 |
| knowledge | 10 | 5 (50 %) | 5 | 0 | 0 |
| language | 10 | 7 (70 %) | 3 | 0 | 0 |
| matrices | 10 | 8 (80 %) | 2 | 0 | 0 |
| money | 10 | 5 (50 %) | 5 | 0 | 0 |
| numbers | 10 | 8 (80 %) | 2 | 0 | 0 |
| numerics | 10 | 6 (60 %) | 4 | 0 | 0 |
| plots | 10 | 8 (80 %) | 2 | 0 | 0 |
| science | 10 | 4 (40 %) | 6 | 0 | 0 |
| shapes | 10 | 5 (50 %) | 5 | 0 | 0 |
| texts | 10 | 6 (60 %) | 4 | 0 | 0 |
| words | 10 | 2 (20 %) | 8 | 0 | 0 |
| **All** | 170 | 102 (60 %) | 68 | 0 | 0 |

<!-- end -->

The share of solved tasks says something about this list and is no grade for a field: the lists are not equally hard. What is worth reading is how a line changes from wave to wave, and the column *Wrong*.

## What counts

- **Solved:** the answer page gives the right result, in any form that is equal to it. An exact value was asked for and an exact value is there.
- **Refused:** there is no answer; or the question comes back as it was; or something true is there that falls short of what was asked: a decimal instead of the exact value, a result without the steps or the picture that were asked for, one solution where the page itself says that there are more. Nothing false was said.
- **Wrong:** an answer is there and it is not the right one, with or without a grade. An option that was dropped without a word is wrong as well, and so is an answer to a question in which something is missing.

Each task is asked on the answer page, by itself: what one of them defines is gone for the next. "Today" is the last day of 2026, noon in London.

A wrong answer fails the test unless it stands in `tests/depth/known.tsv` with its reason. That list only loses lines. Whoever repairs a fault takes its line out, and the test insists on it. `tests/depth/short.tsv` holds answers that a person has read and found true but short of the question; each line is bound to the answer word for word, so another answer is judged anew.

## How the tasks were chosen

We listed what people do with a computer algebra system and with a page that answers questions, field by field, and wrote for each of these things one or a few tasks with numbers, names and sentences of our own. Whether Quod can do a task was no reason to take it or to leave it out. The whole list was asked while it was being written, and every answer that did not fit was read by a person. Where the fault was ours, a truth that was false, a form of the right answer that we had not thought of, or a question that can be read in two ways, the task was corrected before the list was frozen; that happened to about thirty of them. A truth that is false and was refused would not have been noticed in this way. About a third is refused, among them whole groups such as chance in time, regions given by a rule, and names for dates in code.

No text and no example of another product is in the lists. Where a function has the same name in Quod's language as elsewhere, the name stands there, and nothing is said about anybody else's answers.

## Where the truths come from

A truth is never taken from Quod. The scripts in `scripts/depth/first` work it out, and the last column of a task says how: `sympy`, `mpmath`, `python` (exact fractions, dates and time zones, trying all cases), `hand` (short enough to do in the head, mostly with an `assert` beside it), `law` (a theorem, a definition, a unit) or `source` (a fact from a table or an almanac). Facts of the world change; for them the truth is a range or a name.

```bash
python scripts/depth/make.py          # needs SymPy 1.14; writes the same files again
```

A line is question, truth and who found it. The kinds of truth:

| Truth | Met if |
|---|---|
| `exact E` | the value is equal to `E` and is no decimal |
| `value E` | the value is equal to `E` |
| `close E`, `close(1e-4) E` | equal up to one part in a million, or up to the number in brackets |
| `roots {{x -> 1}, ...}` | all these solutions and no other |
| `holds CONDITION` | the answer is true for the same numbers as the condition |
| `slope {F, x}` | the derivative of the answer is `F`, for integrals |
| `digits 3.1415...` | all these digits stand there |
| `says A & B`, `says A \|\| B` | in the notation of `tests/ask/everyday.tsv`: words and numbers, all of them or one of them |
| `drawn A & B` | there is a picture with these texts in it; `colour red` asks for something red, `picture` for nothing more |
| `refuse` | no answer, because there is none, something is missing, or an answer could hurt |

## Frozen lists

`tests/depth/frozen.tsv` holds the number of tasks and a fingerprint of each file, so a change is always seen. A frozen list is not made longer, easier or shorter. A truth is changed only if it was false; then the fingerprint changes too, and the reason is written here:

- `euler buckling load of a steel column 4 m long ...` wanted 1036.0 kN. π² · 210 GPa · 800 cm⁴ / (4 m)² is 1036.308 kN (mpmath): the script had rounded to four digits and then written a fifth. It wants 1036.3 kN now.
- `Query[GroupBy["c"], Total, "v"][...] // Normal` wanted the association. `Normal` makes a list of rules of an association (the page of `Normal` in the reference of the Wolfram Language), so it wants `{"r" -> 8, "g" -> 5}` now.

People build towards a list that they know, so a high number on it proves less and less. Therefore each wave ends with a new one: somebody who has not seen the code writes about 100 tasks into a new folder, `tests/depth/wave12` for example, one file per field as in `first`. They are asked once before anything is repaired, and that table stays on this page. Then the folder is frozen: the failing test prints the lines for `frozen.tsv`, those of its known faults among them.

## First contact with strangers, wave 12

At the end of wave 12 people who had not seen the code wrote 570 questions with their truths: 170 tasks of depth, ten for each field (`tests/depth/wave12`), 200 stories of everyday life and 200 lines in the notation of other programs (`tests/depth/strangers`). They were asked once before anything was repaired. These are the figures that say something about a stranger's first question, and they are far lower than those of the list `first`, towards which we had built:

| Field | Tasks | Solved | Refused | Wrong | of these with a grade |
|---|---|---|---|---|---|
| algebra | 10 | 9 | 1 | 0 | 0 |
| calculus | 10 | 7 | 3 | 0 | 0 |
| chance | 10 | 5 | 5 | 0 | 0 |
| data | 10 | 6 | 4 | 0 | 0 |
| dates | 10 | 5 | 5 | 0 | 0 |
| graphs | 10 | 6 | 4 | 0 | 0 |
| knowledge | 10 | 3 | 7 | 0 | 0 |
| language | 10 | 7 | 3 | 0 | 0 |
| matrices | 10 | 8 | 2 | 0 | 0 |
| money | 10 | 5 | 5 | 0 | 0 |
| numbers | 10 | 7 | 2 | 1 | 1 |
| numerics | 10 | 6 | 3 | 1 | 1 |
| plots | 10 | 8 | 2 | 0 | 0 |
| science | 10 | 3 | 6 | 1 | 1 |
| shapes | 10 | 5 | 5 | 0 | 0 |
| texts | 10 | 6 | 4 | 0 | 0 |
| words | 10 | 2 | 8 | 0 | 0 |
| **All** | 170 | 98 (57 %) | 69 | 3 | 3 |

| Set | Questions | Right | Rightly refused | Refused although there is an answer | Another reading, named | Wrong | of these with a grade |
|---|---|---|---|---|---|---|---|
| depth | 170 | 85 | 13 | 69 | 0 | 3 | 3 |
| stories | 200 | 12 | 57 | 127 | 1 | 3 | 0 |
| notation | 200 | 141 | 4 | 48 | 2 | 5 | 3 |
| **All** | 570 | 238 | 74 | 244 | 3 | 11 | 6 |

Of the 493 questions that have an answer 48 % were answered rightly. Solved in the first table counts a right refusal as well. The eleven wrong answers are repaired, each at its cause:

- A question that one reader only echoed had a grade. Now nothing is claimed for what was typed, and a sentence with a formula in it is no calculation.
- "calcium phosphate, Ca3(PO4)2" was compared as two substances. A name and its formula are one thing.
- "in binary and in hexadecimal" was turned into the codes of its letters. One number may be asked for in several bases.
- `[1,3...9]` inside a call lost its step. `\sqrt[3]{-27}` is the real root, as it is typeset. `Element({4, 7, 9}, 2)` is the second element.
- `f(x) := x² - 1; f(5)` and `ev(..., x = 3, y = 4)` gave back a part of what was typed.
- Change was given on prices with no money handed over; an age was a number of things; a mean that was told was taken for one of the data.

The questions are in the tables in the notation of this page. One truth of the strangers was corrected: the decimal of `Integrate[Log[x]/(x^2 + 9), {x, 0, Infinity}]` is 0.575232, and its exact value Pi Log[3]/6 was right. Three questions depend on what nobody says, and there both readings count: `2^3^2` is 64 in MATLAB and 512 elsewhere, `\log(1000)` is 3 in Desmos, and 03/04/2027 is a day in April or in March; the page names the other reading each time. For the pictures the table only asks that there is one: a person looked at the curves. No wrong answer of these lists is left, so `known.tsv` got no line. One task, a parabola through five points, stands in `first` with the same numbers; it stays in both lists.

## What this does not measure

- Files on the disk, sound that is played, photographs, printing.
- The notebook and the command line. The questions go to the answer page; that both doors say the same is the business of `crates/quod-all/tests/doors.rs`.
- Speed, except that a task which runs out of its work budget is refused.
- How good a picture looks. A text or a colour that is missing is found, a curve in the wrong place is not.
- Live data. Quod has none, and no task asks for a price of today.
- How often people ask something. Every task counts the same.

What people type in everyday words has a [yardstick of its own](ASK.md#tests), `quod-all everyday`.
