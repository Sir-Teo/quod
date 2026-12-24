# Programs

For everybody whose calculation has several steps. Names that stay inside, loops, decisions, and what to do when something goes wrong.

## Several steps

`Module` keeps its names to itself, so nothing outside is changed.

```quod
Module[{a = 3, b = 4}, Sqrt[a^2 + b^2]]
```

- Module
- With
- Block
- CompoundExpression

## Decide

```quod
Table[Which[Mod[n, 15] == 0, "FizzBuzz", Mod[n, 3] == 0, "Fizz", Mod[n, 5] == 0, "Buzz", True, n], {n, 1, 15}]
```

- If
- Which
- Switch

## Repeat

```quod
Module[{n = 27, steps = 0}, While[n != 1, n = If[EvenQ[n], n/2, 3 n + 1]; steps++]; steps]
```

Often a list does it without a loop: see [Lists](guide:lists).

- Do
- For
- While
- Break
- Continue
- NestWhile

## Collect on the way

```quod
Last[Reap[Do[If[PrimeQ[2^n - 1], Sow[n]], {n, 1, 31}]]]
```

- Sow
- Reap
- AppendTo
- Print
- Echo

## When it goes wrong

- Check
- Quiet
- Catch
- Throw
- TimeConstrained
- Message

## How long did it take?

- Timing
- AbsoluteTiming
- RepeatedTiming

The tutorial is [Your own functions and rules](tutorial:programs). If you know Mathematica, read [Coming from Mathematica](tutorial:mathematica).

## Not there yet

- Stopping inside a program to look at its values.
- Classes and objects.
