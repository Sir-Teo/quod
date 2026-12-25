# Differential equations

For everybody who knows how something changes and wants to know what it is. Type y' for the slope and y'' for how the slope changes.

## Solve it

```ask
solve y' = 2y, y(0) = 3
```

Without a start value there are many solutions. `C[1]` and `C[2]` stand for numbers that you may choose:

```ask
y'' + y = 0
```

- DSolve
- SolutionCurves

A swing that calms down:

```quod
ODEPlot[{{y''[x] + y'[x]/2 + 4 y[x] == 0, y[0] == 1, y'[0] == 0}, y, x}, {0, 20}]
```

- ODEPlot

## See it before you solve it

Each short line shows which way a solution goes at that point. Follow the lines with your finger.

```ask
slope field of y' = x - y
```

- SlopeFieldPlot

## Two things that change each other

Hares to the right, foxes upwards. More hares feed more foxes, more foxes leave fewer hares, and round it goes.

```ask
phase portrait of x' = x(1 - y), y' = y(x - 1)
```

- PhasePortraitPlot
- DFixedPoints
- SolveODESystem

## Where does it come to rest?

```ask
equilibrium solutions of y' = y(1 - y)
```

- EquilibriumSolutions
- ODEInterval

## No formula? Go in small steps

Most equations have no solution that can be written down. The value can still be found, with a bound for the error:

```ask
y' = x^2 + y^2, y(0) = 0, value at 1
```

By hand it goes like this. The true value is 1.64872, so five steps are not many:

```ask
euler's method for y' = y, y(0) = 1, h = 0.1, find y(0.5)
```

- ODEValue
- EulerMethod
- ODESteps
- NDSolve

## For your homework

```ask
is y = e^(2x) a solution of y'' - 4y = 0
```

```ask
what type of differential equation is y' + y = y^2
```

- CheckODESolution
- ODEType
- IntegratingFactor
- CharacteristicEquation
- PowerSeriesSolution

New to all this? [When the change is all you know](tutorial:change) begins with a cup of coffee.

## Not there yet

- Partial differential equations, such as the one for heat in a rod.
- Equations in which an earlier value stands.
- For which numbers a boundary problem has solutions.
