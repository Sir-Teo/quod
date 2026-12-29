"""Networks: ways, trees, flows, colours."""
import itertools
from make import *

topic('ways')
E = {(1, 2): 4, (1, 3): 1, (3, 2): 2, (2, 4): 5, (3, 4): 9}


def far(edges, s, both=True):
    n = {i for e in edges for i in e}; d = {i: float('inf') for i in n}; d[s] = 0
    for _ in n:
        for (u, v), w in edges.items():
            d[v] = min(d[v], d[u] + w)
            if both:
                d[u] = min(d[u], d[v] + w)
    return d


assert far(E, 1)[4] == 8
G = 'Graph[{1 <-> 2, 1 <-> 3, 3 <-> 2, 2 <-> 4, 3 <-> 4}, EdgeWeight -> {4, 1, 2, 5, 9}]'
t(f'FindShortestPath[{G}, 1, 4]', 'value {1, 3, 2, 4}', 'python')
t(f'GraphDistance[{G}, 1, 4]', 'value 8', 'python')
says('shortest path from A to D with A-B 4, A-C 1, C-B 2, B-D 5, C-D 9', '{A, C, B, D} || A, C, B, D', 'python')
W = [(0, 0), (4, 0), (4, 3), (0, 3), (2, 5)]
dist = lambda p, q: mp.hypot(p[0] - q[0], p[1] - q[1])
best_ = min(sum(dist(W[c[i]], W[c[(i + 1) % 5]]) for i in range(5)) for c in ((0,) + p for p in itertools.permutations(range(1, 5))))
close('First[FindShortestTour[{{0, 0}, {4, 0}, {4, 3}, {0, 3}, {2, 5}}]]', best_, 'python')
t('FindShortestTour[{{0, 0}, {1, 0}, {5, 0}, {2, 0}}][[1]]', 'value 10')
says('does the complete graph on 5 points have an eulerian cycle', 'yes || true || 1, 2, 3', 'law')
t('EulerianGraphQ[CompleteGraph[6]]', 'value False', 'law')
t('HamiltonianGraphQ[PetersenGraph[]]', 'value False', 'law')
topic('measures')
t('VertexDegree[Graph[{1 <-> 2, 1 <-> 3, 1 <-> 4, 3 <-> 4}]]', 'value {3, 1, 2, 2}')
t('GraphDiameter[CycleGraph[9]]', 'value 4', 'law')
t('BetweennessCentrality[Graph[{1 <-> 2, 2 <-> 3, 3 <-> 4}]]', 'value {0, 2, 2, 0} || {1 -> 0, 2 -> 2, 3 -> 2, 4 -> 0}')
t('Normal[AdjacencyMatrix[Graph[{1 -> 2, 2 -> 3}]]]', 'value {{0, 1, 0}, {0, 0, 1}, {0, 0, 0}}')
t('PageRankCentrality[Graph[{1 -> 2, 2 -> 3, 3 -> 1}], 0.85]', 'close {1/3, 1/3, 1/3} || {1 -> 1/3, 2 -> 1/3, 3 -> 1/3}', 'law')
t('VertexConnectivity[CompleteGraph[{3, 4}]]', 'value 3', 'law')
t('GlobalClusteringCoefficient[Graph[{1 <-> 2, 2 <-> 3, 3 <-> 1, 3 <-> 4}]]', 'value 3/5')
topic('parts and shapes')
t('ConnectedComponents[Graph[{1 <-> 2, 3 <-> 4, 4 <-> 5}]]', 'value {{3, 4, 5}, {1, 2}} || {{1, 2}, {3, 4, 5}}')
t('IsomorphicGraphQ[CompleteGraph[{2, 2}], CycleGraph[4]]', 'value True', 'law')
t('PlanarGraphQ[CompleteGraph[{3, 3}]]', 'value False', 'law')
t('BipartiteGraphQ[CycleGraph[7]]', 'value False', 'law')
says('length of the minimum spanning tree of A-B 4, A-C 1, C-B 2, B-D 5, C-D 9', '8')
t('TopologicalSort[Graph[{"cut" -> "sew", "sew" -> "iron", "cut" -> "iron"}]]', 'value {"cut", "sew", "iron"}')
says('chromatic number of the petersen graph', '3', 'law')
t('ChromaticPolynomial[CycleGraph[4], k]', 'exact (k - 1)^4 + (k - 1)', 'law')
t('FindClique[Graph[{1 <-> 2, 2 <-> 3, 1 <-> 3, 3 <-> 4}]]', 'value {{1, 2, 3}} || {1, 2, 3}')
t('EdgeCount[NestGraph[{2 #, 2 # + 1} &, 1, 3]]', 'value 14')
t('FindMaximumFlow[Graph[{1 -> 2, 1 -> 3, 2 -> 4, 3 -> 4}, EdgeCapacity -> {3, 6, 4, 2}], 1, 4]', 'value 5')
says('best way to assign 2 workers to 2 jobs with costs A 4 7, B 3 9', '10')
says('maximum matching of a-x, a-y, b-x, c-y', '{{a, y}, {b, x}} || {{a, x}, {c, y}} || {{b, x}, {c, y}}')
topic('drawings')
drawn('Graph[{"in" -> "mix", "mix" -> "out"}, VertexLabels -> "Name"]', 'in', 'mix', 'out')
drawn('Graph[{1 <-> 2, 2 <-> 3}, EdgeLabels -> {(1 <-> 2) -> "road"}]', 'road')
drawn('Graph[{1 <-> 2, 2 <-> 3}, VertexStyle -> Red]', 'colour red')
drawn('GraphPlot[{1 -> 2, 2 -> 3, 3 -> 1}]')
drawn('GraphPlot[CycleGraph[6], GraphLayout -> "CircularEmbedding"]')
drawn('HighlightGraph[CycleGraph[5], {1, 2}]')
drawn('TreePlot[{1 -> 2, 1 -> 3, 3 -> 4}]')
drawn('LayeredGraphPlot[{1 -> 2, 1 -> 3, 3 -> 4}]')
