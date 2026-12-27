# Proofs that anybody can check

Quod can write an answer down as a **proof file**: plain text that holds every step. A small program, the **checker**, reads the file and says in its own words what it proves, and from what. You need not trust Quod for that, nor the people who made it. This folder needs nothing else from Quod.

```
$ python3 -I second/check.py good/quotient.proof
PROVED  for all x: if not x = 1 then (x ^ 2 - 1)/(x - 1) = x + 1
The condition can hold: checked.
  41 steps; axioms: inverse, pos_zero
```

## Check a file

There are two checkers. They were written by different authors who did not see each other's work, only [FORMAT.md](FORMAT.md) and [base.txt](base.txt).

| | You need | Command |
|---|---|---|
| second, in Python | Python 3.11 or later, nothing else | `python3 -I second/check.py FILE` |
| first, in Rust | the Rust compiler, nothing else | in the folder above: `cargo run --release -p quod-proof -- FILE` |

Both must say the same, letter by letter. If they differ, one of them has a fault: please tell us, with the file.

## Read the answer

- `PROVED` : it follows from the axioms in `base.txt` alone, which are the usual ones of logic and numbers.
- `IF ... THEN ...` : it follows **from what stands after IF**. The checker does not know whether that is true. A law of nature or a figure from a table always stands there.
- `WHERE`, `ABOUT` : words that the file made up. Read them; a file may call 3 `pi`, and then it says so here.
- `NOT SHOWN ...` : nobody showed that the suppositions can be true together, or that the condition can ever hold. From a contradiction everything follows.
- `REFUSED in line N` : this file is no proof. The statement may be true all the same.

Compare the sentence with the one you meant. No checker can do that for you.

## Do not trust the checkers either

- **Read one.** `second/check.py` is a single file, and the ten rules are its functions `rule_...`.
- **Write a third** from `FORMAT.md`. The files in `good/`, `told/` and `false/` say what it must answer. `python3 second/test.py` compares the second checker with all of them.
- **Ask Lean.** `python3 -I lean/judge.py --lean PATH/TO/lean good/*.proof` turns every step into a theorem of [Lean 4](https://lean-lang.org) and lets Lean check it (without Mathlib). `lean/Quod.lean` proves each axiom of `base.txt` from one assumption, that there are real numbers. Lean 4.37.1 accepted all files of `good/` and `told/` (21 files, 457 steps) and 125 files of steps made at random by `lean/wild.py` (31,250 steps). It also accepted all 356 files that Quod itself wrote for the statements of `tests/proofs.tsv` and for some 800 more that were made to mislead it, one by one as Quod offers them for Lean. Of the files for the second slice (primes, divisors, roots, if and only if) it was asked about 50, and of those that show which laws a formula of mechanics follows from about all 59. It accepted all of them. For the slice with functions, limits, sequences and sentences that mix "for every" and "there is" it was asked about 493 files and accepted 491. The other two were the same statement about a sequence called x, a letter that the axioms use for a number; this fault was in the writing for Lean and not in the proof, it is repaired, and Lean accepts the file now. Of the files for balances, chances, birthdays and means it was asked about 21 and accepted all. For sums below a number, rules with two earlier terms, sine and cosine, solutions of equations and statements of letters it was asked about 349 files and accepted all, and so did the second checker. The largest files that Quod offers were among them: birthdays of 120 people, 120 years of interest and the mean of 40 numbers take it about a minute each.
- **Damage a file.** `python3 -I damage.py PATH/TO/quod-proof 100000 2` changes names and numbers in good files and lets both checkers judge the result. In 100,000 damaged files they never differed. 7,438 were still accepted, with 175 new sentences. We read these: each is true, or stands behind an IF or WHERE that says why it is not.
- **Ask what 1/0 is.** It does not matter: a statement is shown only if the file proves that it never speaks of such a thing. Why this is enough is proved in `lean/Independent.lean`; `python3 -I second/door.py 1 20000` tries it on random statements.

What this does not show: that the checkers have no fault. They are small, written twice, and judged by Lean on the files named above. No more is claimed.
