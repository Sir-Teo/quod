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
| algebra | 76 | 55 (72 %) | 20 | 1 | 1 |
| calculus | 126 | 97 (76 %) | 29 | 0 | 0 |
| chance | 71 | 37 (52 %) | 34 | 0 | 0 |
| data | 52 | 35 (67 %) | 17 | 0 | 0 |
| dates | 56 | 31 (55 %) | 24 | 1 | 1 |
| graphs | 36 | 16 (44 %) | 19 | 1 | 0 |
| knowledge | 39 | 34 (87 %) | 5 | 0 | 0 |
| language | 109 | 86 (78 %) | 23 | 0 | 0 |
| matrices | 47 | 40 (85 %) | 7 | 0 | 0 |
| money | 40 | 24 (60 %) | 15 | 1 | 1 |
| numbers | 82 | 71 (86 %) | 11 | 0 | 0 |
| numerics | 51 | 28 (54 %) | 23 | 0 | 0 |
| plots | 79 | 38 (48 %) | 38 | 3 | 1 |
| science | 87 | 58 (66 %) | 28 | 1 | 1 |
| shapes | 46 | 25 (54 %) | 21 | 0 | 0 |
| texts | 64 | 40 (62 %) | 24 | 0 | 0 |
| words | 73 | 35 (47 %) | 38 | 0 | 0 |
| **All** | 1134 | 750 (66 %) | 376 | 8 | 5 |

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

## What this does not measure

- Files on the disk, sound that is played, photographs, printing.
- The notebook and the command line. The questions go to the answer page; that both doors say the same is the business of `crates/quod-all/tests/doors.rs`.
- Speed, except that a task which runs out of its work budget is refused.
- How good a picture looks. A text or a colour that is missing is found, a curve in the wrong place is not.
- Live data. Quod has none, and no task asks for a price of today.
- How often people ask something. Every task counts the same.

What people type in everyday words has a [yardstick of its own](ASK.md#tests), `quod-all everyday`.
