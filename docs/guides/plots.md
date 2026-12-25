# Plots and charts

For everybody who wants to see it. Curves, points, bars and surfaces from one line, with zoom, notable points and a table behind the picture.

## Curves

```quod
Plot[Sin[x]/x, {x, -20, 20}]
```

Several curves go into one list. `PlotRange -> {-2, 2}` sets the height of the window.

- Plot
- PolarPlot
- ParametricPlot
- LogPlot
- LogLogPlot
- DiscretePlot

## Your own numbers

```quod
ListLinePlot[{12, 15, 11, 18, 21, 19}]
```

- ListPlot
- ListLinePlot
- BarChart
- PieChart
- Histogram
- BoxWhiskerChart

## Places in the plane

```quod
ContourPlot[Sin[x] Sin[y], {x, -4, 4}, {y, -4, 4}]
```

- ContourPlot
- DensityPlot
- RegionPlot
- VectorPlot
- StreamPlot
- ArrayPlot
- MatrixPlot

## In space

Turn it with a finger or the mouse.

```quod
Plot3D[Cos[x y], {x, -2, 2}, {y, -2, 2}]
```

- Plot3D
- ParametricPlot3D
- SphericalPlot3D
- RevolutionPlot3D
- ListPointPlot3D

## Move it

`Manipulate` puts a slider under the picture.

```quod
Manipulate[Plot[Sin[a x], {x, 0, 10}], {{a, 2}, 1, 6}]
```

Menus, fields and buttons are in [Sliders and buttons](guide:controls).

- Manipulate
- Show
- Graphics
- GraphicsRow
- GraphicsGrid

## In words

```ask
plot x^2 and 2x + 3
```

Try [Functions you can pull](tutorial:functions), or look around in the [gallery](guide:gallery).

## Not there yet

- Colours for functions of a complex number.
- Dates along the axis, bubbles, rings, and clouds of words.
- Names for the curves that you choose yourself.
