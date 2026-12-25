# Constructions

For everybody who draws with a ruler and a compass, and for those who want to know why it works. Every drawing here can be pulled: move a red point with the mouse, a finger or the arrow keys, and the rest follows.

## With ruler and compass

```ask
how do I bisect an angle with a compass
```

```ask
can a regular 17-gon be constructed
```

- CompassSteps
- CompassPossibleQ
- ConstructiblePolygonQ
- ConstructibleAngleQ

## A drawing of your own

Give points their places, and everything else a name and what it is. Each step may use what stands before it.

```ask
draw A=(0,0), B=(4,0), C=(1,3), t = triangle A B C, k = circumcircle A B C
```

Steps are `midpoint A B`, `line A B`, `segment A B`, `circle M A`, `circle M radius 2`, `perpendicular to l through P`, `parallel to l through P`, `perpendicular bisector A B`, `angle bisector A B C` with the corner in the middle, `foot P on l`, `mirror P in l`, `turn P around M by 60`, `meet l m`, `tangent k P`, `circumcircle A B C`, `incircle A B C`, `centroid A B C`, `orthocentre A B C`, `distance A B` and `area A B C`. Where a line meets a circle twice, `second` behind the step takes the other place.

- Construction
- ConstructionPlot
- ConstructionValues
- ConstructionPart

## Is that always so?

```ask
do the altitudes of a triangle meet in one point
```

Many of these get a proof with a file that a small separate program has checked. It speaks of coordinates, and the page says which. For the others many positions are tried, and the page says that this is no proof. If something is false, you see a position in which it fails.

```ask
do the diagonals of a rectangle meet at right angles
```

You can ask about your own drawing too:

```ask
is it always true that MN is parallel to AB in A=(0,0), B=(4,0), C=(1,3), M = midpoint A C, N = midpoint B C
```

- PlaneStatementQ
- StatementText
- AlwaysTrueQ
- CounterPosition

## With coordinates

```ask
what shape is (0,0), (2,1), (3,3), (1,2)
```

- AngleBisector
- AngleAtPoint
- TriangleKind
- QuadrilateralKind
- TriangleCentre
- Incircle
- CircleTangents
- LineMeetsCircle
- FootOfPerpendicular
- DividingPoint

## Not there yet

- The curve that a point draws while another one moves.
- Constructions in space.
