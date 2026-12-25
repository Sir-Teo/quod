# Networks

For everybody with things that are joined: streets, friends, tasks, relatives. A network has points and lines between them. Write the lines as pairs, `a-b`, with a comma between them.

## The shortest way

Write the length behind the pair, with its unit if you like. Pull the points in the picture where you want them.

```ask
shortest route from Rome to Milan with Rome-Florence 270 km, Florence-Bologna 100 km, Bologna-Milan 210 km
```

```ask
shortest round trip with a-b 10, a-c 15, a-d 20, b-c 35, b-d 25, c-d 30
```

- FindShortestPath
- GraphDistance
- FindShortestTour
- FindSpanningTree
- GraphCenter
- GraphDiameter

## What comes first

An arrow goes one way only. That is what a list of tasks needs, where some have to be done before others.

```ask
order the tasks shop->cook, cook->eat, eat->wash, shop->bake, bake->eat
```

- TopologicalSort
- FindCycle
- AcyclicGraphQ
- FindMaximumFlow

## Colours and lines

Neighbours on a map get different colours. A figure can be drawn in one line if at most two of its points have an odd number of lines.

```ask
how many colours do I need for a-b, b-c, c-a, c-d
```

```ask
can you draw a-b, b-c, c-d, d-a, a-c, b-d, d-e, e-c in one line
```

- ChromaticNumber
- VertexColoring
- BipartiteGraphQ
- OneLineQ
- FindEulerianPath
- PlanarGraphQ

## Who is who

```ask
what is my mother's brother's son to me
```

```ask
what is a first cousin once removed
```

- FamilyRelation
- RelationBack
- CousinMeaning
- SharedDNA
- AncestorCount

## Who is in the middle

```ask
betweenness of a-b, b-c, c-a, c-d
```

- BetweennessCentrality
- ClosenessCentrality
- PageRankCentrality
- VertexDegree
- ConnectedComponents
- CutVertices

## Networks with a name

```quod
GraphPlot[PetersenGraph[]]
```

- Graph
- CompleteGraph
- CycleGraph
- GridGraph
- PetersenGraph
- GraphPlot

## Limits

- Some questions have no quick way: a round trip is worked out exactly for up to 13 places, and with more you get a sentence and no guess.
- Two places have one line between them. For two streets between the same places put a point on one of them.

## Not there yet

- Goods sent through a network at the lowest cost.
- Groups of friends in a large network.
