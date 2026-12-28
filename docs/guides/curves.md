# Curves, fractals, tilings and knots

For everybody who has heard a name and wants to see the thing, and for those who need its equation, its length or its dimension.

## Curves with a name

```ask
plot a cardioid
```

Every answer says its equation, because books differ in what the letter a means.

```ask
area of an astroid with a = 3 cm
```

```ask
plot a rose curve with 8 petals
```

```ask
draw a lissajous curve with frequencies 3 and 2
```

```ask
draw a hypocycloid with radii 4 and 1
```

- NamedCurvePlot
- CurveEquation
- CurveParametric
- NamedCurveArea
- NamedCurveLength
- NamedCurveFacts
- NamedCurves
- RoseCurvePlot
- RosePetalArea
- LissajousPlot
- SpirographPlot
- EpicycloidPlot
- HelixLength
- SineArchLength
- HelixPlot

## Curves that you write down

```ask
area of the cardioid r = 1 + cos(theta)
```

```ask
arc length of a cycloid x = t - sin t, y = 1 - cos t from 0 to 2 pi
```

```ask
surface area when y = sqrt(x) from 0 to 4 is rotated about the x axis
```

Without angles the area of a curve in polar coordinates is that of the whole figure, counted once, also if the curve is drawn twice in a full turn.

- PolarArea
- WayLength
- RevolutionSurface

## Surfaces

```ask
plot a mobius strip
```

- NamedSurfacePlot
- NamedSurfaceFacts
- NamedSurfaces
- GabrielsHornVolume

## Fractals

```ask
draw a koch snowflake
```

```ask
perimeter of a koch snowflake after 5 steps with side 9 cm
```

```ask
fractal dimension of the sierpinski triangle
```

The picture of the Mandelbrot set can be moved and made closer, down to a width of 10^(-11). Its black dots did not leave in the number of steps that is said; that is no proof that they never would. Whether one number belongs is answered only where it is certain.

```ask
is -1 in the mandelbrot set
```

- FractalPlot
- FractalFacts
- FractalDimension
- FractalAfter
- Fractals
- MandelbrotSetPlot
- MandelbrotSetMemberQ
- JuliaSetPlot

## Tilings

```ask
which regular polygons tile the plane
```

```ask
draw a penrose tiling
```

- TilingPlot
- RegularTilings
- UniformTilings
- PolygonTilesQ
- CirclePackingDensity
- SpherePackingDensity

## Knots

```ask
jones polynomial of the figure eight knot
```

A knot may be given as a braid whose ends are joined: `KnotFacts[{-1, 2, -1, 2}]`. Its polynomials are worked out in two ways that have to agree.

- KnotPlot
- KnotFacts
- KnotCrossings
- AlexanderPolynomial
- JonesPolynomial
- TricolorableQ
- MirrorKnotQ
- Knots

## Special functions

Gamma, Zeta, Erf, the Bessel functions and many more are in the kernel and take any number. Here are zeros, further functions, and where the value of a function jumps.

```ask
second zero of the bessel function j1
```

```ask
branch cut of the logarithm
```

- BranchCuts
- SpecialFunctionFacts
- BesselJZero
- BesselJZeros
- BesselYZero
- AiryAiZero
- ZetaZero
- SphericalBesselJ
- SphericalBesselY
- DawsonF
- Gudermannian
- InverseGudermannian
- BernsteinBasis
- ZernikeR
- SphericalHarmonicY
- EllipticF
- EllipticPi
- JacobiSN
- JacobiCN
- JacobiDN

## Not there yet

- Links of several rings, and finding out which knot a drawing shows.
- The functions of Meijer, Mathieu, Heun, Struve and Lerch.
- Pictures of the Mandelbrot set that are closer than a width of 10^(-11).
