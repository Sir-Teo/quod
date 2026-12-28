# Land, regions and solids

For everybody who has corners and wants an area, for solids with a name, and for models in a file. The corners are worked with as fractions, so a point on the border is on the border and not a hair beside it.

## A plot of land

Type the corners in the order in which you walk round. A unit behind the last one holds for all of them.

```ask
area of a plot of land with corners (0,0), (30,0), (30,20), (0,25) m
```

```ask
draw a field with corners (0,0), (100,0), (80,50) m
```

Pull a corner in the plan, and its sides and its area change. The page has the area in hectares and acres as well, and the length of a fence.

Do you know only the sides? Then the area is not settled, because four sides can be pushed together. You get the most that it can be. One diagonal more settles it:

```ask
area of a field with sides 30 m, 40 m, 40 m, 30 m and diagonal 50 m
```

```ask
how many acres is a rectangular plot of 100 m by 80 m
```

```ask
area of a triangular field with sides 50 m, 60 m and 70 m
```

- LandArea
- LandAcres
- LandHectares
- LandSquareMetres
- LandSquareFeet
- LandPlan
- FenceLength
- LandCentre
- MeasuredPolygonArea
- MeasuredPolygonPerimeter
- RectangularLand
- TriangularLand
- LargestLandArea
- LandFromDiagonal
- PolygonTriangles
- GridPoints
- PickArea
- PlotConvexQ

## Inside, outside, how far

```ask
is (1,2) inside the polygon (0,0), (4,0), (4,4), (0,4)
```

```ask
distance from (7,4) to the polygon (0,0), (4,0), (4,4), (0,4)
```

```ask
what is the overlap of the squares (0,0),(2,0),(2,2),(0,2) and (1,1),(3,1),(3,3),(1,3)
```

The edge belongs to a shape. In a call a region may be put together from others:

```quod
RegionMember[RegionDifference[Disk[{0, 0}, 3], Disk[{0, 0}, 1]], {2, 1}]
```

- Polygon
- Triangle
- Disk
- Ball
- RegionUnion
- FigureOverlap
- CornersContain
- PointBounds
- RegionIntersection
- RegionDifference
- ImplicitRegion
- RegionMember
- RegionOutsideQ
- RegionEdgeQ
- RegionDistance
- RegionNearest
- RegionPicture
- Area
- Perimeter
- Volume
- SurfaceArea
- RegionMeasure
- RegionCentroid
- RegionBounds
- CircleOverlap
- EqualCircleOverlap
- CircleOverlapPlot

## Many points

```ask
which shop is nearest to (2,3): baker (1,1), butcher (5,5), market (3,2)
```

```ask
voronoi diagram of (0,0), (4,0), (4,3), (0,3), (1,1)
```

- NearestPlace
- PlacesByDistance
- PlacesPlan
- ClosestPair
- FarthestPair
- ConvexHull
- HullArea
- ConvexHullPlot
- SmallestCircle
- SmallestCirclePlot
- DelaunayMesh
- DelaunayPlot
- VoronoiPlot
- VoronoiAreas

## Solids with a name

```ask
volume of a truncated icosahedron with edge 1
```

```ask
how many pentagons does a football have
```

```ask
draw a snub cube
```

- PolyhedronVolume
- PolyhedronFormula
- PolyhedronSurface
- PolyhedronEdge
- PolyhedronPlot
- PolyhedronFacts
- PolyhedronFaceCount
- PolyhedronEdgeCount
- PolyhedronCornerCount
- FacesOfKind
- ArchimedeanSolids
- EulerCharacteristic

## Models in a file

A mesh is points and the faces between them, as in a file for a 3D printer. STL, OBJ and OFF are read and written. These files have no unit, so none is said. A volume is given only if the mesh is closed, and it is worked out along all three axes, which has to give the same.

```quod
MeshFacts[PolyhedronMesh["cuboctahedron", 2]]
```

- PolyhedronMesh
- MeshFromFile
- MeshFromText
- MeshToText
- MeshToFile
- FileVolume
- MeshFacts
- MeshCounts
- MeshCoordinates
- ClosedMeshQ
- MeshPlot

## Not there yet

- Solids that are put together or cut out of each other, as one mesh with a volume.
- The area of a region that is given by a rule.
- Dividing a plot into equal parts.
- Repairing a mesh with holes.
