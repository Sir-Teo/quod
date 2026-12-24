# Networks

For everybody with things that are joined: friends, streets, web pages. A network has points and lines between them.

## Build one

```quod
Graph[{{1, 2}, {2, 3}, {3, 4}, {4, 1}, {1, 3}}]
```

- Graph
- CompleteGraph
- GraphPlot

## Ask it

```quod
FindShortestPath[Graph[{{"home", "park"}, {"park", "school"}, {"home", "shop"}, {"shop", "bank"}, {"bank", "school"}}], "home", "school"]
```

- FindShortestPath
- ConnectedQ
- GraphDiameter
- VertexDegree
- VertexCount
- EdgeCount
- AverageDegree

## Everybody shakes hands

In a complete network everybody is joined with everybody. Seven people shake 21 hands.

```quod
EdgeCount[CompleteGraph[7]]
```

## Not there yet

- Lines with a length, so that the shortest way counts metres and not steps.
- Arrows in one direction only.
- Colouring a map with few colours.
