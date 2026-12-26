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

A message says what is wrong and lets the program go on. The text belongs to the name, and the marked places are filled in.

```quod
half::odd = "`1` is odd"; half[n_] := If[EvenQ[n], n/2, Message[half::odd, n]; $Failed]; {half[10], half[7]}
```

`Confirm` and its relatives check a value on the way. If one of them is not satisfied, the program leaves `Enclose` at once, with a `Failure` or with what you say there.

```quod
root[x_] := Enclose[Sqrt[ConfirmBy[x, # >= 0 &]], "no root here" &];
{root[9], root[-9]}
```

- Message
- Check
- Quiet
- Enclose
- Confirm
- ConfirmBy
- Failure
- Catch
- Throw
- TimeConstrained

## Does it do what it should?

Write down what has to come out. A test stays true when you change the program later, or it tells you.

```quod
TestReport[{VerificationTest[1 + 1, 2], VerificationTest[StringLength["rhythm"], 7]}]["TestsFailedCount"]
```

One has failed, because rhythm has six letters.

- VerificationTest
- TestReport
- Assert

## Share it

A package keeps its helpers to itself and shows only the names that you want. `Needs` reads it from a file.

```quod
BeginPackage["Rings`"]; ring::usage = "ring[a, b] is the area between two circles.";
Begin["`Private`"]; ring[a_, b_] := Pi (b^2 - a^2);
End[]; EndPackage[]; ring[1, 2]
```

- BeginPackage
- EndPackage
- Begin
- End
- Needs

## How long did it take?

- Timing
- AbsoluteTiming
- RepeatedTiming

The tutorial is [Your own functions and rules](tutorial:programs). If you know Mathematica, read [Coming from Mathematica](tutorial:mathematica).

A formula for a program in Python, C or Excel is in [Formulas in programs](guide:code).

## Not there yet

- Stopping inside a program to look at its values, and `Trace`. Put `Echo` around a part to see it.
- Classes and objects.
