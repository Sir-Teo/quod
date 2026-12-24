# Equations

For everybody who looks for the number behind the letter. Quod says how many solutions there are, how sure it is of that, and shows the way.

## One unknown

```ask
solve 3x + 5 = 20
```

```quod
Solve[x^2 - 5 x + 6 == 0, x]
```

In the language an equation has two equal signs. One sign gives a name to something.

- Solve
- SolveFor
- QuadraticFormula
- CompletedSquare
- SolveByFactors
- Discriminant

## Several unknowns

```quod
Solve[{x + y == 10, x - y == 4}, {x, y}]
```

- Solve
- SimultaneousEquations
- LinearSolve
- Eliminate
- GroebnerBasis

## Larger, smaller, between

```quod
Reduce[x^2 < 9, x]
```

- Reduce
- Minimize
- Maximize
- FindInstance
- LinearProgramming

## Angles

```ask
solve sin x = 1/2
```

- SolveAngles
- SolveInDegrees

## When there is no formula

Many equations have a solution and no formula for it. Then you get a decimal number, and Quod says where it looked.

```quod
FindRoot[x Exp[x] == 1, {x, 1}]
```

- NSolve
- FindRoot
- FindMinimum
- FindMaximum

The tutorial [Equations with every step](tutorial:equations) lets you turn the balance yourself.

## Not there yet

- `ApplySides` and `SolveAlways`.
- Best values with thousands of unknowns.
