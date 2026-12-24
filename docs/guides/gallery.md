# Gallery

Small things to look at and to change. Open one, turn a number, and see what happens.

More of them, with sliders, are in the notebook [A box of toys](tutorial:toys).

## Two notes that beat

Move `w` close to 8. The two waves help each other, then they cancel. Two guitar strings that are almost in tune sound like this.

```quod
Manipulate[Plot[Sin[8 x] + Sin[w x], {x, 0, 30}], {{w, 9}, 8, 10}]
```

## A flower from one cosine

Count the leaves for k = 2, 3, 4 and 5. The odd numbers and the even ones follow different rules.

```quod
Manipulate[PolarPlot[Cos[k t], {t, 0, 2 Pi}], {{k, 5}, 1, 9, 1}]
```

## Knots of light

One swing goes sideways, one up and down. Make both numbers equal and the whole knot falls into a line.

```quod
Manipulate[ParametricPlot[{Sin[a t], Sin[b t]}, {t, 0, 2 Pi}], {{a, 3}, 1, 7, 1}, {{b, 4}, 1, 7, 1}]
```

## A wheel on a wheel

A coin rolls around another one, and a point on its edge draws this. With `n` the coin in the middle grows. For n = 1 both have the same size, and the curve is the shape of light at the bottom of a cup.

```quod
Manipulate[ParametricPlot[{(n + 1) Cos[t] - Cos[(n + 1) t], (n + 1) Sin[t] - Sin[(n + 1) t]}, {t, 0, 2 Pi}], {{n, 1}, 1, 9, 1}]
```

## A butterfly

One formula, twelve times around. The small last part shifts each round a little, and that makes the veins of the wings.

```quod
PolarPlot[Exp[Sin[t]] - 2 Cos[4 t] + Sin[(2 t - Pi)/24]^5, {t, 0, 24 Pi}]
```

## A heart

Sines and cosines only. Change the 13 to 8 and see what is left of it.

```quod
ParametricPlot[{16 Sin[t]^3, 13 Cos[t] - 5 Cos[2 t] - 2 Cos[3 t] - Cos[4 t]}, {t, 0, 2 Pi}]
```

## Straight lines make a curve

120 points on a circle, each joined to the one with twice its number. Nobody drew the heart in the middle. Write 6 in place of both 4s for three times the number.

```quod
Graphics[Table[Line[{{Cos[2 Pi k/120], Sin[2 Pi k/120]}, {Cos[4 Pi k/120], Sin[4 Pi k/120]}}], {k, 0, 119}]]
```

## Seeds of a sunflower

Each seed is turned by 137.508 degrees from the one before. Write 137 or 138 in both places: the even spread breaks into arms with gaps.

```quod
ListPlot[Table[{Sqrt[n] Cos[n 137.508 Degree], Sqrt[n] Sin[n 137.508 Degree]}, {n, 1, 500}]]
```

## Seven points, one line

You can draw this star without lifting the pen. With 8 points and every second one you cannot.

```quod
StarPolygon[7, 3]
```

## Rings from whole numbers

Every place has the number i² + j², and its colour is what is left after dividing by 41. Nobody asked for circles beside the middle one, and there they are.

```quod
ArrayPlot[Table[Mod[i^2 + j^2, 41], {i, -40, 40}, {j, -40, 40}]]
```

## Times tables in colour

The table of 22 times 22, but only what is left after dividing by 23. No row has a colour twice. With 24 in place of 23 it has.

```quod
MatrixPlot[Table[Mod[i j, 23], {i, 1, 22}, {j, 1, 22}]]
```

## Everybody shakes hands

Twelve people, and each shakes hands with each. Count the lines: 66.

```quod
CompleteGraph[12]
```

## A drop in the pond

Turn it. From above there are only rings, because the height depends only on how far you are from the middle.

```quod
Plot3D[Sin[x^2 + y^2]/(x^2 + y^2 + 1), {x, -4, 4}, {y, -4, 4}]
```

## A saddle

In the middle it is flat, and still it is neither a top nor a bottom. One way it goes up, across it goes down.

```quod
Plot3D[x^2 - y^2, {x, -2, 2}, {y, -2, 2}]
```

## A ring

A small circle travels around a large one. Write 1 in place of both 3s and the hole closes.

```quod
ParametricPlot3D[{(3 + Cos[v]) Cos[u], (3 + Cos[v]) Sin[u], Sin[v]}, {u, 0, 2 Pi}, {v, 0, 2 Pi}]
```

## The strip with one side

Follow the edge with your finger. After one round you are on the other side, and after two you are back.

```quod
ParametricPlot3D[{(1 + v Cos[u/2]) Cos[u], (1 + v Cos[u/2]) Sin[u], v Sin[u/2]}, {u, 0, 2 Pi}, {v, -0.4, 0.4}]
```

## A bumpy planet

A ball whose radius goes up and down. Change the fives and count the bumps around the middle.

```quod
SphericalPlot3D[1 + Sin[5 p] Sin[5 t]/5, {t, 0, Pi}, {p, 0, 2 Pi}]
```

## A vase from a sine

Turn a curve around an axis and it becomes a body. Potters do the same with their hands.

```quod
ParametricPlot3D[{(2 + Sin[v]) Cos[u], (2 + Sin[v]) Sin[u], v}, {u, 0, 2 Pi}, {v, 0, 6}]
```

## A chocolate box

Lines of equal height, as on a map for hikers. Where they lie close together the way is steep.

```quod
ContourPlot[Sin[x] + Sin[y] + Sin[x + y], {x, -8, 8}, {y, -8, 8}]
```

## Follow the stream

Put a leaf on the water at any point and follow the line. There are two whirls, and one place in the middle where the ways part.

```quod
StreamPlot[{y, x - x^3}, {x, -2, 2}, {y, -2, 2}]
```

## Little lines, large curves

Each short line shows which way to go at that point. Whoever follows them draws a solution of the equation without calculating anything.

```ask
slope field of y' = x - y
```

## Hares and foxes

Hares to the right, foxes upwards. Many hares feed many foxes, many foxes leave few hares, and round it goes, for ever.

```ask
phase portrait of x' = x(1 - y), y' = y(x - 1)
```

## Learning to be a sine

Three simple formulas try to follow the wave. Each has one part more, and each stays with it a little longer.

```quod
Plot[{Sin[x], x, x - x^3/6, x - x^3/6 + x^5/120}, {x, -7, 7}, PlotRange -> {-3, 3}]
```

## Corners from round waves

Five smooth waves together, and the result is almost a box. The little horns at the edges never go away, however many waves you add.

```quod
Plot[Sin[x] + Sin[3 x]/3 + Sin[5 x]/5 + Sin[7 x]/7 + Sin[9 x]/9, {x, 0, 13}]
```

## Too fast to draw

Near 0 this goes up and down without end. No screen can show it, and the lines below the picture say so.

```quod
Plot[Sin[1/x], {x, 0, 1/4}]
```

## Two dice

Seven comes most often, because six pairs make it and only one pair makes twelve.

```ask
all sums of two dice
```

## Ten dice, two thousand times

A bell appears that nobody asked for. Write 3000 in place of 2000: the throws are others, the bell stays.

```quod
Histogram[Table[Total[RandomInteger[{1, 6}, 10]], {2000}]]
```

## A yes among a thousand

A thousand people, ten of them ill, and a test that is right 95 times out of 100. Look at all who get a yes, and how few of them are ill.

```quod
TestPicture[1/100, 95/100, 95/100]
```

## A wave with three screws

Three letters, three sliders: how high, how often, and where it begins.

```ask
y = a sin(b x + c)
```

## Three middles of a triangle

A triangle has not one middle but several. Three of them always lie on one line: the centroid, the circumcentre and the orthocentre.

```ask
centers of the triangle (0, 0), (5, 1), (1, 4)
```

## Throw a ball

Pull the angle. The farthest throw is at 45 degrees, and 30 and 60 come down at the same place.

```ask
throw a ball at 20 m/s at 60 degrees
```

## Why slower is safer

Pull the speed from 50 to 100. The braking part does not double, it becomes four times as long.

```ask
stopping distance at 50 km/h
```

## Sixteen ways to be a pea

Both parents carry two hidden letters. Count the boxes with a large A and a large B: 9 of 16. Gregor Mendel counted more than 500 peas to see it.

```quod
PunnettSquare["AaBb", "AaBb"]
```

## All there is

118 elements. What stands below each other behaves alike, and that was known before anybody knew why.

```quod
PeriodicTablePlot[]
```

## The drop that turns it

Pour a base into an acid. For a long time almost nothing happens, and then a few drops change everything.

```ask
titration of 20 ml of 0.1 M HCl with 0.1 M NaOH
```

## Tea on Mount Everest

Up there water boils at 70 degrees. You can put your tea bag in, but it will not become a good tea.

```ask
at what temperature does water boil on mount everest
```

## The planets today

Seen from above. The inner planets run, the outer ones crawl: change the year and see who has moved.

```ask
where are the planets on 24 december 2026
```

## The moon today

A full moon at Christmas. Put your own birthday in.

```ask
moon phase on 24 december 2026
```

## The light in Oslo

In December the day has six hours, in June almost nineteen. Try Quito, where nothing happens at all.

```ask
plot day length in Oslo
```

## One day, three cities

Where is it evening when you have breakfast? The picture shows which hours all three share.

```ask
draw the day in London, New York and Tokyo
```

## A country grows

Sixty years in one picture. Try another country, and look which one shrinks.

```ask
population of Germany over time
```

## What a hundred dollars bought

What cost 100 dollars in 1950 cost more than 1,000 in 2020. The things are the same, the money got smaller. Try 1920, and look for the years in which it grew.

```ask
what was 100 dollars in 1950 worth in 2020
```

## Words inside a word

Six letters, and so much in them. Put your own name in.

```ask
words from the letters listen
```
