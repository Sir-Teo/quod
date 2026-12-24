# How far to trust an answer

For everybody who will use an answer for something. Every result has a mark that says how it was checked, from proved to unverified.

## The marks

- **Proved**: a second program, the checker, reached the same result on a way of its own.
- **Exact**: worked out by rules that always hold, with nothing rounded, but not checked a second time.
- **Certified**: the true value was caught between two bounds, so every digit shown is right.
- **Checked**: a test found nothing wrong. That is a good sign and not a proof.
- **Sourced**: read from a table, and the table is named.
- **Derived**: worked out from sourced figures.
- **Unverified**: one method, nothing that confirms it. Look twice.

## See them at work

```quod
Integrate[x Cos[x], x]
```

```quod
N[Gamma[1/3], 30]
```

```quod
Solve[Cos[x] == x, x]
```

```ask
population of France
```

## What a mark does not say

A mark is about the calculation and not about the question. A proved answer to a question that was read wrongly is still not your answer, so read the line above it first.

The conditions count as well. **Valid when** says for which values a formula holds.

```quod
Integrate[x^n, x]
```

The tutorial [What the marks mean](tutorial:marks) shows each of them with an exercise.

## Not there yet

- Formulas from daily life say that no person has read them over. Until somebody did, they are at best **checked**.
- Many results about lists, tables and texts are **exact** and have no second way.
