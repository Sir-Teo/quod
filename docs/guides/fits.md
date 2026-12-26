# Curves through data

For everybody with a row of measurements: a line through points, a curve with a name, or a formula of your own. The answer names the errors of its letters and what it takes for granted.

## A line

```ask
line of best fit (1,2),(2,3),(3,5),(4,4)
```

Two lists do as well: `linear regression x 1 2 3 y 2 4 6`. In the picture the points can be pulled, and the line follows. The shaded band is where the line itself lies, with 95% confidence, if the points scatter about a line by chance.

- CurveFit
- FitPlot
- RSquared
- SlopeError
- SlopeInterval
- ResidualPlot
- RobustLine
- WeightedFit

## A curve with a name

```ask
exponential fit (0,5),(1,3),(2,2),(3,1.1),(4,0.7)
```

`types of regression` lists all of them: parabola and other powers, growth and decay, S-shaped curves, bells, waves. Some have questions of their own:

```ask
half-life from (0,100),(5,60),(10,37),(15,22)
```

- FitCurves
- HalfLifeFit
- EnzymeFit
- EffectiveDoseFit

The curve is found where the squares of the misses in y are smallest. Spreadsheets draw an exponential or power trend line through the *logarithms* instead, so their figures differ a little.

## Your own formula

```ask
fit y = a exp(-k t) + c to (0,90),(5,68),(10,53),(15,43),(20,36),(30,28)
```

x, t, s, n or z stands for the data; every other letter is looked for.

- NonlinearModelFit
- LinearModelFit
- Fit
- FindFit

## What would it be at ...?

```ask
predict y at x = 6 from (1,2),(2,3),(3,5),(4,4),(5,6)
```

Two ranges belong to it. The narrow one is for the curve, the wide one for a new measurement. Outside of your points both rest on the hope that everything goes on as before, and the answer says so.

- PredictFrom
- ModelPredict
- ReadBack
- ModelInverse
- ModelValue
- ModelResiduals
- ResidualsFrom

## Which curve?

```ask
which curve fits (1,2.1),(2,7.8),(3,18.5),(4,31),(5,51),(6,72)
```

A curve with more letters always comes nearer, so each letter has a price here. A good fit does not prove a formula, and **no fit shows what causes what**.

- CompareCurves
- BetterCurve

## Through every point

```ask
interpolate between (1,10) and (3,20) at 2
```

This is for a table that is right, with nothing between its lines. `cubic spline through (0,0),(1,1),(2,0)` is the smooth way, and a curve of Bézier only touches its ends.

- InterpolateAt
- CubicSpline
- SplineAt
- SplinePlot
- Interpolation
- BezierPlot
- BezierPoint

## Not there yet

- Smooth curves without a formula (LOESS), and B-splines.
- Errors in x as well as in y.
- Curves that are given by a differential equation.
