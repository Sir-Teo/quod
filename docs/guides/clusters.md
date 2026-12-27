# Groups and learning from data

For whoever has points or a table and asks which rows belong together, or which column can be told from the others: students in a first course, and people with a spreadsheet. Every method is asked for by its name, and every answer says its settings.

## How far apart

```ask
euclidean distance between (1,2) and (4,6)
```

`manhattan distance`, `chebyshev distance`, `cosine similarity` and others work the same way and stay exact.

- EuclideanDistance
- ManhattanDistance
- ChessboardDistance
- CosineSimilarity
- JaccardSimilarity
- DistanceMatrix

## Groups

```ask
k-means 2 clusters (1,1), (1.5,2), (3,4), (5,7), (3.5,5), (4.5,5), (3.5,4.5)
```

Up to twelve different points all divisions are counted, and on a line the best one can be found without trying, so there no better groups exist. With more points k-means starts twenty times by chance and says how often it came to the best result. An exercise with given centres is worked out turn by turn: `k-means of (1,1), (2,1), (5,4), (6,5) starting from (1,1), (2,1)`.

```ask
dendrogram of (1,1), (2,1), (5,4), (6,5), (6,3)
```

```ask
dbscan of 1, 2, 3, 10, 11, 12, 25 with radius 1.5 and minimum 2
```

- KMeans
- KMeansSteps
- KMeansChoices
- ClusterTree
- HierarchicalClusters
- Dendrogram
- DBSCAN
- SilhouetteScore
- ClusterPlot

## The scale of the columns

A distance adds up all columns. If one is in grams and one in millimetres, the grams decide nearly everything. The program takes the columns as they are and says so; `Scale -> "Standard"` lets them count alike.

```quod
KMeans[{{1, 1000}, {2, 5000}, {8, 1500}, {9, 5200}}, 2, Scale -> "Standard"]
```

- PrincipalComponentAnalysis
- ComponentPlot
- NearestNeighbours
- NeighbourVote

## With a table of your own

Copy the rows out of a spreadsheet, paste them, and write the question in a line above: `k-means 3 groups`, `decision tree for species`, `dendrogram`, `pca scaled`, `random forest for price`. The first row holds the names of the columns.

```quod
DecisionTreePlot[DecisionTree[PalmerPenguins[], "species", Depth -> 2]]
```

- DecisionTree
- TreeRules
- TreePredict
- RandomForest
- PalmerPenguins

## Is it any good?

A tree knows the rows it was made from by heart. How good it is, only rows can tell that it has not seen:

```quod
CrossValidation[PalmerPenguins[], "species", "DecisionTree"]
```

The answer stands beside what whoever always guesses the most frequent class would reach. For counts from elsewhere there is `f1 score tp=50 fp=10 fn=5 tn=35`.

- CrossValidation
- HoldOutTest
- ConfusionFigures
- ClassifierQuality
- PredictionErrors
- AreaUnderROC
- AdjustedRandIndex
- GiniImpurity
- InformationGain

## Not there yet

Mixtures of normal curves, support vectors and boosting. Neural networks are not offered, and nothing here chooses a method without saying which.
