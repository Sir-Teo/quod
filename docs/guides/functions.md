# Functions

For everybody who does the same thing twice. Give a calculation a name and use it like any other function.

## Name a calculation

The underline in `x_` means: whatever stands here. `:=` means: work it out when it is used.

```quod
area[r_] := Pi r^2; area[3]
```

```quod
greet[name_] := "Hello " <> name; greet["Mia"]
```

- Set
- SetDelayed
- Clear
- Function

## Different cases

Quod tries the most special line first, so an exact value wins over `n_`.

```quod
sign[0] := "zero"; sign[n_ /; n < 0] := "below"; sign[n_] := "above"; {sign[-3], sign[0], sign[7]}
```

- If
- Which
- Switch
- Piecewise
- Condition

## Functions without a name

For a function that is used once, a name is too much.

```quod
Select[Range[30], Mod[#, 7] == 0 &]
```

- Function
- Slot
- Composition
- Identity

## Again and again

```quod
NestList[2 # &, 1, 10]
```

```quod
FixedPoint[(# + 2/#)/2 &, 1.0]
```

- Nest
- NestList
- NestWhile
- FixedPoint
- Fold
- FoldList

## Ask a function about itself

```quod
FunctionDomain[Sqrt[4 - x^2], x]
```

- FunctionDomain
- FunctionRange
- FunctionParity
- FunctionPeriod
- StationaryPoints
- InflectionPoints

Longer things, with steps and loops, are in [Programs](guide:programs), and the tutorial is [Your own functions and rules](tutorial:programs).

## Not there yet

- `InverseFunction`.
- A function that calls itself many times is slow. A loop or `NestList` is the better way.
