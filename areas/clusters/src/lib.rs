//! Groups in data and rules learned from data: distances, k-means, trees of clusters, density clusters, neighbours, principal
//! components, decision trees and forests, and how good all of that is.
//!
//! Typical questions: euclidean distance between (1,2) and (4,6) | k-means 2 clusters (1,1),(2,1),(5,4),(6,5) | dendrogram of
//! (1,1),(2,1),(5,4) | f1 score tp=50 fp=10 fn=5 | gini impurity of 9 yes 5 no | a pasted table with "decision tree for play"
//! Truth: own Python that goes through all divisions of up to twelve points, forms every tree of clusters straight from the
//! definition, and takes eigenvalues with mpmath 1.3 in 30 digits; the examples of the tests are made up for it
//! Traps: columns in other units decide alone, so what was done about the scale is always said; a start chosen by chance may miss
//! the best groups; equal distances; a tree knows its own rows by heart, so it is judged on others; classes of very unequal size
//! Later: mixtures of normal curves, support vectors, boosting
#![forbid(unsafe_code)]
use quod_area::{pack, say, Area, Basis::{Exact, Machine, Sampled}, Cx, Entry, Out, Pack, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;
mod ask;
mod base;
mod components;
mod dense;
mod forest;
mod kmeans;
mod linked;
mod near;
mod quality;
mod read;
use base::distance;

/// What gives `Findings` whose parts `ClusterValue` takes out.
const RESULTS: &[&str] = &["KMeans", "HowManyGroups", "HierarchicalClusters", "DBSCAN", "ClusterTree", "TreeOfDistances", "PrincipalComponentAnalysis", "NeighbourVote", "TreePredict", "HoldOutTest", "CrossValidation", "ConfusionFigures", "ClassifierQuality", "PredictionErrors"];
const REFEREE: &str = "compared with an own Python program that goes through every case, and mpmath 1.3 in 30 digits";
const MACQUEEN: &str = "J. MacQueen, Some methods for classification and analysis of multivariate observations (1967); S. Lloyd, Least squares quantization in PCM (1982)";
const CART: &str = "L. Breiman, J. Friedman, R. Olshen and C. Stone, Classification and Regression Trees (1984)";
static PENGUINS: Pack = pack!("../data/penguins.csv");
fn penguins(cx: &mut Cx, _: &[Expr]) -> R {
    let mut s = Source::new("palmerpenguins 0.1.1, A. Horst, A. Hill and K. Gorman (2020), doi 10.5281/zenodo.3960218", "measured by K. Gorman and the Palmer Station LTER, 2007 to 2009");
    s.licence = "CC0 1.0".into();
    s.retrieved = "2026-12-27".into();
    cx.source(Arc::new(s));
    cx.note(say!("344 penguins of three species on three islands. Gaps are where a bird was not measured"));
    let t = cx.value(&Expr::call("SemanticImportString", vec![Expr::str(PENGUINS.text())]))?;
    Ok(Out::Done(t))
}

pub const AREA: Area = Area::new("clusters", "Groups and learning from data", &[
    // ---------- what people type ----------
    Entry::kind("ClusterPoints", "points as (1, 1), (2, 1), (5, 4), numbers on a line as 1, 2, 9, 10, or a table", base::is_points).read(read::points).said(read::said_points)
        .samples(&[("(1, 1), (2, 1), (5, 4), (6, 5)", "{{1, 1}, {2, 1}, {5, 4}, {6, 5}}"), ("1, 2, 9, 10", "{1, 2, 9, 10}")]),
    Entry::kind("TreeSource", "points, or the answer of ClusterTree", |e| base::is_points(e) || ask::is_result(e)).read(read::points).said(read::said_points).samples(&[("(1, 1), (2, 1), (5, 4)", "{{1, 1}, {2, 1}, {5, 4}}")]),
    Entry::kind("ClusterPoint", "one point: (1, 2) or 1, 2, 3", read::is_point).read(read::point).said(read::said_point).samples(&[("(1, 2)", "{1, 2}"), ("(3, 1)", "{3, 1}")]),
    Entry::kind("PointPair", "two points: (1, 2) and (4, 6)", read::is_two).read(read::two).said(read::said_two).samples(&[("(1, 2) and (4, 6)", "{{1, 2}, {4, 6}}")]),
    Entry::kind("LabelledPoints", "points with a class: (1, 1) red, (5, 5) blue", |e| read::is_labelled(e) || quod_area::tables::Table::of(e).is_some()).read(read::labelled).said(read::said_labelled).samples(&[("(1, 1) red, (2, 1) red, (5, 4) blue, (6, 5) blue", "{{{1, 1}, \"red\"}, {{2, 1}, \"red\"}, {{5, 4}, \"blue\"}, {{6, 5}, \"blue\"}}")]),
    Entry::kind("GroupNumber", "how many groups or neighbours: 3, three", |e| e.as_i64().is_some_and(|n| n > 0)).read(read::whole).samples(&[("2", "2"), ("three", "3")]),
    Entry::kind("GroupNumberOrNone", "how many groups, or Automatic", |e| e.is_sym("Automatic") || e.as_i64().is_some()).read(read::whole).said(|e| if e.is_sym("Automatic") { "a fitting number of".into() } else { e.to_string() }).samples(&[("2", "2"), ("three", "3")]),
    Entry::kind("DistanceName", "a distance: Euclidean, Manhattan, Chessboard, SquaredEuclidean, Canberra, BrayCurtis, Cosine or Correlation", base::is_distance).read(read::distance).samples(&[("manhattan", "\"Manhattan\""), ("cosine", "\"Cosine\"")]),
    Entry::kind("LinkageName", "how groups are compared: Single, Complete, Average or Ward", linked::is_linkage).read(read::linkage).samples(&[("single", "\"Single\""), ("ward", "\"Ward\"")]),
    Entry::kind("ColumnScale", "what is done to the columns first: \"None\", \"Standard\" (mean 0, standard deviation 1) or \"Range\" (from 0 to 1)", |e| matches!(e.as_str(), Some("None" | "Standard" | "Range"))).samples(&[("\"Standard\"", "\"Standard\"")]),
    Entry::kind("SplitMeasure", "how mixed a group is: \"Gini\" or \"Entropy\"", |e| matches!(e.as_str(), Some("Gini" | "Entropy"))).samples(&[("\"Entropy\"", "\"Entropy\"")]),
    Entry::kind("SplitForm", "\"Two\" ways at each question, or \"Many\", one for each name", |e| matches!(e.as_str(), Some("Two" | "Many"))).samples(&[("\"Many\"", "\"Many\"")]),
    Entry::kind("LearningMethod", "DecisionTree, RandomForest or NearestNeighbours", forest::is_method).read(read::method).samples(&[("decision tree", "\"DecisionTree\"")]),
    Entry::kind("ConfusionCounts", "tp = 50, fp = 10, fn = 5, tn = 35", read::is_confusion).read(read::confusion).said(read::said_confusion).samples(&[("tp = 50, fp = 10, fn = 5, tn = 35", "{\"tp\" -> 50, \"fp\" -> 10, \"fn\" -> 5, \"tn\" -> 35}"), ("50 true positives, 10 false positives and 5 false negatives", "{\"tp\" -> 50, \"fp\" -> 10, \"fn\" -> 5}")]),
    Entry::kind("ClassCounts", "how many of each class: 9 yes, 5 no", read::is_counts).read(read::counts).said(read::said_labels).samples(&[("9 yes, 5 no", "{9, 5}"), ("9, 5", "{9, 5}")]),
    Entry::kind("NamedCounts", "how many of each class, with their names: 9 yes, 5 no", read::is_counts).read(read::named_counts).said(read::said_labels).samples(&[("9 yes, 5 no", "{9, 5}"), ("3 cats and 4 dogs", "{3, 4}")]),
    Entry::kind("LabelList", "one label after the other: 0, 1, 1 or cat, dog, dog", read::is_labels).read(read::labels).said(read::said_labels).samples(&[("0, 1, 1, 0", "{0, 1, 1, 0}"), ("cat, dog, dog", "{\"cat\", \"dog\", \"dog\"}")]),
    Entry::kind("PartOfAll", "a share: 0.8 or 80 %", |e| quod_area::draw::num(e).is_some_and(|x| (0.0..=1.0).contains(&x))).read(read::share).samples(&[("0.8", "4/5"), ("80 %", "4/5")]),
    Entry::kind("LearnedTree", "the answer of DecisionTree or RandomForest", forest::is_tree).samples(&[("DecisionTree[Tabular[{\"size\" -> {1, 2, 8, 9}, \"kind\" -> {\"a\", \"a\", \"b\", \"b\"}}], \"kind\"]", "DecisionTree[Tabular[{\"size\" -> {1, 2, 8, 9}, \"kind\" -> {\"a\", \"a\", \"b\", \"b\"}}], \"kind\"]")]),
    Entry::kind("ClusterResult", "the answer of a method of this area", ask::is_result).samples(&[("KMeans[{1, 2, 9, 10}, 2]", "KMeans[{1, 2, 9, 10}, 2]")]),
    Entry::kind("MethodWords", "a method and its settings: k-means 3 groups", |e| e.as_str().is_some()).read(|t| (!t.contains('\n') && ask::names_method(t)).then(|| base::s(t.trim()))).said(|e| e.as_str().unwrap_or("").into()).samples(&[("k-means 2 groups", "\"k-means 2 groups\""), ("dendrogram", "\"dendrogram\"")]),
    Entry::kind("TableOfPoints", "a table, or its text", |e| e.as_str().is_some() || quod_area::tables::Table::of(e).is_some()).read(|t| ask::looks(t).then(|| base::s(t.trim()))).said(|e| e.as_str().map_or("with its columns".into(), |t| format!("of {} lines", t.lines().count()))).samples(&[("x,y\n1,1\n2,1\n5,4", "\"x,y\\n1,1\\n2,1\\n5,4\"")]),
    Entry::kind("TableRow", "one row: {\"outlook\" -> \"sunny\", \"wind\" -> 3}", forest::is_row).samples(&[("{\"size\" -> 3}", "{\"size\" -> 3}")]),

    Entry::kind("TrainingData", "what somebody would train a network on, in any words", |e| e.as_str().is_some()).read(|t| Some(base::s(t.trim()))).samples(&[("my photos", "\"my photos\""), ("1, 2, 3", "\"1, 2, 3\"")]),
    Entry::kind("RadiusOrNone", "how far a neighbour may be: 1.5; Automatic is refused, because the choice decides the groups", |e| e.is_sym("Automatic") || quod_area::draw::num(e).is_some()).read(read::cell).samples(&[("1.5", "3/2"), ("2", "2")]),

    // ---------- distances ----------
    Entry::run("EuclideanDistance[u: ClusterPoint, v: ClusterPoint] -> Any", "the straight way from one point to another", Exact, |cx, a| distance(cx, a, "Euclidean")).cite(REFEREE).ask(&["(euclidean|euclidian) distance (between|of|from|for) [the] [(points|vectors)] {u} (and|to|,) {v}", "(euclidean|euclidian|l2) distance {u} {v}", "how far apart are [the points] {u} (and|,) {v}", "how far (is|is it) from {u} to {v}"])
        .cards(&[("Along the axes", "ManhattanDistance[u, v]"), ("The largest difference", "ChessboardDistance[u, v]")])
        .examples(&[("euclidean distance between (1,2) and (4,6)", "5"), ("EuclideanDistance[{1, 2, 3}, {4, 5, 7}]", "Sqrt[34]"), ("euclidean distance from (0,0,0) to (1,1,1)", "Sqrt[3]"), ("EuclideanDistance[{1, 2}, {1, 2, 3}]", "refused equally many")])
        .laws(&["EuclideanDistance[{a, b}, {c, d}]^2 == SquaredEuclideanDistance[{a, b}, {c, d}]"]),
    Entry::run("SquaredEuclideanDistance[u: ClusterPoint, v: ClusterPoint] -> Any", "the square of the straight way, which k-means adds up", Exact, |cx, a| distance(cx, a, "SquaredEuclidean")).cite(REFEREE).ask(&["squared euclidean distance (between|of|from|for) [the] [(points|vectors)] {u} (and|to|,) {v}", "squared euclidean distance {u} {v}"])
        .examples(&[("squared euclidean distance between (1,2) and (4,6)", "25"), ("SquaredEuclideanDistance[{1/2, 0}, {0, 1}]", "5/4")]),
    Entry::run("ManhattanDistance[u: ClusterPoint, v: ClusterPoint] -> Any", "the way along the axes, as in a town with square blocks", Exact, |cx, a| distance(cx, a, "Manhattan")).cite(REFEREE).ask(&["(manhattan|taxicab|taxi cab|city block|cityblock|l1) distance (between|of|from|for) [the] [(points|vectors)] {u} (and|to|,) {v}", "(manhattan|taxicab|taxi cab|city block|cityblock|l1) distance {u} {v}"])
        .examples(&[("manhattan distance between (1,2) and (4,6)", "7"), ("taxicab distance from (0,0) to (3,-4)", "7"), ("ManhattanDistance[{1, 2, 3}, {4, 0, 3}]", "5")]),
    Entry::run("ChessboardDistance[u: ClusterPoint, v: ClusterPoint] -> Any", "the largest difference in one coordinate: the moves of a king on a chessboard", Exact, |cx, a| distance(cx, a, "Chessboard")).cite(REFEREE).ask(&["(chebyshev|chebychev|chessboard|maximum norm) distance (between|of|from|for) [the] [(points|vectors)] {u} (and|to|,) {v}", "(chebyshev|chebychev|chessboard|maximum norm) distance {u} {v}"])
        .examples(&[("chebyshev distance between (1,2) and (4,6)", "4"), ("ChessboardDistance[{0, 0}, {-5, 3}]", "5")]),
    Entry::run("MinkowskiDistance[u: ClusterPoint, v: ClusterPoint, p: Number] -> Any", "the distance with the power p: 1 is Manhattan, 2 is Euclidean, and for large p it nears the largest difference", Exact, base::minkowski).cite(REFEREE).ask(&["minkowski distance (between|of|from|for) [the] [(points|vectors)] {u} (and|to) {v} (with p|with p of|p|for p|of order|with power) [=] {p}"])
        .examples(&[("minkowski distance between (0,0) and (3,4) with p = 3", "91^(1/3)"), ("MinkowskiDistance[{0, 0}, {3, 4}, 2]", "5"), ("MinkowskiDistance[{0, 0}, {3, 4}, 1/2]", "refused 1 or more")]),
    Entry::run("CanberraDistance[u: ClusterPoint, v: ClusterPoint] -> Any", "the differences, each divided by the sizes of both numbers together, so small numbers count as much as large ones", Exact, |cx, a| distance(cx, a, "Canberra")).cite(REFEREE).ask(&["canberra distance (between|of|from|for) [the] [(points|vectors)] {u} (and|to|,) {v}", "canberra distance {u} {v}"])
        .examples(&[("canberra distance between (1,2) and (3,2)", "1/2"), ("CanberraDistance[{1, 2}, {3, 6}]", "1"), ("CanberraDistance[{0, 1}, {0, 3}]", "1/2")]),
    Entry::run("BrayCurtisDistance[u: ClusterPoint, v: ClusterPoint] -> Any", "all differences together, divided by all sums: how unlike two counts of species are", Exact, |cx, a| distance(cx, a, "BrayCurtis")).cite(REFEREE).ask(&["(bray curtis|bray-curtis) (distance|dissimilarity) [(between|of|from|for)] [the] [(points|vectors|counts)] {u} (and|to|,) {v}", "(bray curtis|bray-curtis) (distance|dissimilarity) {u} {v}"])
        .examples(&[("bray curtis distance between (6,7,4) and (10,0,6)", "13/33"), ("BrayCurtisDistance[{0, 0}, {0, 0}]", "refused nothing to divide by")]),
    Entry::run("CosineSimilarity[u: ClusterPoint, v: ClusterPoint] -> Any", "the cosine of the angle between two vectors: 1 for the same direction, 0 for a right angle", Exact, |cx, a| distance(cx, a, "CosineSimilarity")).cite(REFEREE).ask(&["(cosine similarity|cos similarity) [(between|of|from|for)] [the] [(points|vectors)] {u} (and|to|,) {v}", "(cosine similarity|cos similarity) {u} {v}"])
        .examples(&[("cosine similarity of (1,0) and (1,1)", "1/Sqrt[2]"), ("cosine similarity between (1,2,3) and (2,4,6)", "1"), ("CosineSimilarity[{3, 4}, {4, 3}]", "24/25"), ("CosineSimilarity[{0, 0}, {1, 1}]", "refused no direction")]),
    Entry::run("CosineDistance[u: ClusterPoint, v: ClusterPoint] -> Any", "1 less the cosine of the angle between two vectors", Exact, |cx, a| distance(cx, a, "Cosine")).cite(REFEREE).ask(&["cosine distance (between|of|from|for) [the] [(points|vectors)] {u} (and|to|,) {v}", "cosine distance {u} {v}"])
        .examples(&[("cosine distance between (3,4) and (4,3)", "1/25"), ("CosineDistance[{1, 0}, {0, 1}]", "1")]).laws(&["CosineDistance[{a, b}, {c, d}] == 1 - CosineSimilarity[{a, b}, {c, d}]"]),
    Entry::run("CorrelationDistance[u: ClusterPoint, v: ClusterPoint] -> Any", "1 less the correlation of two rows of numbers", Exact, |cx, a| distance(cx, a, "Correlation")).cite(REFEREE).ask(&["correlation distance (between|of|from|for) [the] [(points|vectors)] {u} (and|to|,) {v}", "correlation distance {u} {v}"])
        .examples(&[("correlation distance between (1,2,3) and (3,2,1)", "2"), ("CorrelationDistance[{1, 2, 3}, {2, 4, 6}]", "0"), ("CorrelationDistance[{1, 2, 4}, {1, 3, 2}]", "1 - Sqrt[3/28]")]),
    Entry::run("JaccardSimilarity[a: LabelList, b: LabelList] -> Number", "what two sets have in common, as a share of all that is in either", Exact, |cx, a| {
        let [x, y] = [&a[0], &a[1]].map(|e| quality::classes(e).1);
        let both = x.iter().filter(|n| y.contains(n)).count();
        cx.note(say!("{n} in common of {m} in all. Whatever stands twice counts once", n = both, m = x.len() + y.len() - both));
        Ok(Out::Done(Expr::frac(both as i64, (x.len() + y.len() - both) as i64)))
    }).cite(REFEREE).ask(&["jaccard (similarity|index|coefficient) (between|of|for) [the] [(sets|lists)] {a} (and|with) {b}"])
        .examples(&[("jaccard similarity of {1,2,3} and {2,3,4}", "1/2"), ("JaccardSimilarity[{\"a\", \"b\"}, {\"b\", \"c\", \"d\"}]", "1/4")]),
    Entry::run("DistanceMatrix[data: ClusterPoints, DistanceFunction -> DistanceName = \"Euclidean\", Scale -> ColumnScale = \"None\"] -> List", "the distance of every point to every other one, as a table", Machine, base::matrix).cite(REFEREE)
        .ask(&["(distance matrix|matrix of distances|table of distances|pairwise distances) (of|for|between) [the] [points] {data}"])
        .examples(&[("distance matrix of (0,0), (3,4), (6,8)", "{{0., 5., 10.}, {5., 0., 5.}, {10., 5., 0.}}"), ("DistanceMatrix[{{0, 0}, {3, 4}}, DistanceFunction -> \"Manhattan\"]", "{{0., 7.}, {7., 0.}}")]),

    // ---------- groups ----------
    Entry::run("KMeans[data: ClusterPoints, k: GroupNumberOrNone = Automatic, Scale -> ColumnScale = \"None\", Start -> Any = Automatic, Runs -> Integer = 20] -> Findings", "groups around centres, so that the squares of the distances to them add up to as little as possible", Machine, kmeans::kmeans).cite(MACQUEEN)
        .cards(&[("The points in their groups", "ClusterPlot[#]"), ("How many groups?", "KMeansChoices[data]"), ("A tree of clusters", "Dendrogram[data]")])
        .ask(&[
            "(k-means|k means|kmeans|run k-means|run kmeans|do k-means|apply k-means|use k-means) [(clustering|clusters|cluster analysis|algorithm)] [(of|for|on|with)] [the] [(points|numbers|data)] [:] {data} (with|into|in|using|k =|and|, k =|with k =|for k =) {k} [(clusters|groups|centres|centers|centroids)]",
            "(k-means|k means|kmeans|run k-means|run kmeans|do k-means|apply k-means|use k-means) [clustering] [(with|into|in|using|k =|with k =|for k =)] {k} (clusters|groups|centres|centers|centroids) [(of|for|on|from|with)] [the] [(points|numbers|data)] [:] {data}",
            "(k-means|k means|kmeans) (with k =|k =|for k =) {k} [(of|for|on|from|with)] [the] [(points|numbers|data)] [:] {data}",
            "(k-means|k means|kmeans|run k-means|run kmeans|do k-means|apply k-means|use k-means) [(clustering|clusters|cluster analysis|algorithm)] [(of|for|on|with)] [the] [(points|numbers|data)] [:] {data}",
            "[(what are|where are|find)] [the] (centroids|cluster centres|cluster centers) (of|for|in) [the] [(points|numbers|data)] [:] {data} (with|for|in|into) {k} (clusters|groups)",
        ])
        .examples(&[
            ("ClusterValue[KMeans[{{1, 1}, {3/2, 2}, {3, 4}, {5, 7}, {7/2, 5}, {9/2, 5}, {7/2, 9/2}}, 2], \"Labels\"]", "{1, 1, 2, 2, 2, 2, 2}"),
            ("ClusterValue[KMeans[{{1, 1}, {3/2, 2}, {3, 4}, {5, 7}, {7/2, 5}, {9/2, 5}, {7/2, 9/2}}, 2], \"sum of squares within\"]", "8.525"), ("ClusterValue[KMeans[{{1, 1}, {3/2, 2}, {3, 4}, {5, 7}, {7/2, 5}, {9/2, 5}, {7/2, 9/2}}, 3], \"Centres\"]", "{{1.25, 1.5}, {3.625, 4.625}, {5., 7.}}"),
            ("ClusterValue[KMeans[{{1, 1}, {3/2, 2}, {3, 4}, {5, 7}, {7/2, 5}, {9/2, 5}, {7/2, 9/2}}, 3], \"mean silhouette\"]", "0.5393780865186858"),
            ("k-means 2 clusters (1,1), (2,1), (5,4), (6,5)", "KMeans[{{1, 1}, {2, 1}, {5, 4}, {6, 5}}, 2]"), ("k means of 1, 2, 3, 10, 11, 12, 25 with 3 clusters", "KMeans[{1, 2, 3, 10, 11, 12, 25}, 3]"),
            ("ClusterValue[KMeans[{1, 2, 3, 10, 11, 12, 25}, 3], \"Labels\"]", "{1, 1, 1, 2, 2, 2, 3}"), ("ClusterValue[KMeans[{1, 2, 3, 10, 11, 12, 25}, 2], \"sum of squares within\"]", "125.5"), ("ClusterValue[KMeans[{1, 2, 3, 10, 11, 12, 25}], \"Centres\"]", "{2., 11., 25.}"),
            ("KMeans[{{1, 1}, {2, 2}}, 3]", "refused more than the 2 different points"), ("KMeans[{{1, 1}, {2, 2}, {1, 1}}, 0]", "refused at least one group"),
        ]),
    Entry::run("GroupPoints[data: ClusterPoints, k: GroupNumberOrNone = Automatic] -> Findings", "groups in points or numbers when no method was named: k-means is taken, and that is said", Machine, ask::groups).cite(MACQUEEN)
        .ask(&["(cluster|group) [(the|these|my)] [(points|numbers|data|values)] (into|in) {k} (clusters|groups) [:] {data}", "(cluster|group) [(the|these|my)] [(points|numbers|data|values)] [:] {data} (into|in|with|using) {k} (clusters|groups)", "(cluster|find clusters in|find groups in|clustering of|find the clusters in|cluster analysis of) [(the|these|my)] [(points|numbers|data|values)] [:] {data}", "(sort|divide|split|separate|put) [(the|these|my)] [(points|numbers|data|values)] (into|in) {k} clusters [:] {data}", "(sort|divide|split|separate|put) [(the|these|my)] [(points|numbers|data|values)] [:] {data} (into|in) {k} clusters", "[do] (one-dimensional|one dimensional|1d) clustering (of|for) [(the|these)] [(numbers|data|values)] [:] {data}", "[find] {k} clusters (in|of|for|from) [(the|these|my)] [(points|numbers|data|values)] [:] {data}"])
        .examples(&[("cluster these points into 2 groups: (1,1), (2,1), (5,4), (6,5)", "GroupPoints[{{1, 1}, {2, 1}, {5, 4}, {6, 5}}, 2]"), ("cluster 1, 2, 9, 10", "GroupPoints[{1, 2, 9, 10}]"), ("ClusterValue[GroupPoints[{1, 2, 9, 10}, 2], \"Sizes\"]", "{2, 2}")]),
    Entry::run("KMeansSteps[data: ClusterPoints, start: ClusterPoints] -> Tabular", "k-means by hand: every turn from the centres that are given, as an exercise wants it", Machine, kmeans::steps).cite(MACQUEEN)
        .ask(&["(k-means|k means|kmeans) [(steps|step by step|iterations|by hand)] [(of|for|on|with)] [the] [points] {data} (starting from|starting at|with starting centres|with starting centers|with initial centres|with initial centers|with initial centroids|start at|start from|from centres|from centers) {start}"])
        .examples(&[
            ("k-means of (1,1), (2,1), (5,4), (6,5) starting from (1,1), (2,1)", "KMeansSteps[{{1, 1}, {2, 1}, {5, 4}, {6, 5}}, {{1, 1}, {2, 1}}]"),
            ("TableColumn[KMeansSteps[{1, 2, 9, 10}, {{1}, {2}}], \"nearest to 1\"]", "{\"1\", \"1, 2\", \"1, 2\"}"), ("TableColumn[KMeansSteps[{1, 2, 9, 10}, {{1}, {2}}], \"centre 2\"]", "{\"2\", \"7\", \"9.5\"}"),
        ]),
    Entry::run("KMeansChoices[data: ClusterPoints, most: Integer = 8, Scale -> ColumnScale = \"None\"] -> Tabular", "how many groups: the sum of squares and the silhouette of k-means for each number", Machine, kmeans::compare).cite("P. Rousseeuw, Silhouettes: a graphical aid to the interpretation and validation of cluster analysis (1987)")
        .cards(&[("The elbow", "Chart[#, {\"x\" -> \"groups\", \"y\" -> \"sum of squares within\"}, {\"line\", \"points\"}, {}]")])
        .examples(&[("TableColumn[KMeansChoices[{1, 2, 3, 10, 11, 12, 25}, 3], \"sum of squares within\"]", "{418.857142857143, 125.5, 4.}"), ("Part[Normal[TableColumn[KMeansChoices[{1, 2, 3, 10, 11, 12, 25}, 3], \"mean silhouette\"]], 3]", "0.7289682539682539")]),
    Entry::run("HowManyGroups[data: ClusterPoints, Scale -> ColumnScale = \"None\"] -> Findings", "the number of groups for which the silhouette of k-means is largest, of 2 to 8", Machine, kmeans::how_many).cite("P. Rousseeuw, Silhouettes: a graphical aid to the interpretation and validation of cluster analysis (1987)")
        .cards(&[("Every number of groups", "KMeansChoices[data]")])
        .ask(&["how many (clusters|groups) (are|are there|should i use|fit) (in|for) [(the|these)] [(points|numbers|data|values)] [:] {data}", "[the] (elbow method|elbow plot|elbow curve|best number of clusters|optimal number of clusters|number of clusters) (for|of|in) [(the|these)] [(points|numbers|data|values)] [:] {data}"])
        .examples(&[("how many clusters are in 1, 2, 3, 10, 11, 12, 25", "HowManyGroups[{1, 2, 3, 10, 11, 12, 25}]"), ("ClusterValue[HowManyGroups[{1, 2, 3, 10, 11, 12, 25}], \"groups\"]", "3"), ("HowManyGroups[{1, 2}]", "refused at least three different points")]),

    Entry::run("ClusterTree[data: ClusterPoints, Linkage -> LinkageName = \"Average\", DistanceFunction -> DistanceName = \"Euclidean\", Scale -> ColumnScale = \"None\"] -> Findings", "a tree of clusters: the two nearest groups are joined, again and again, with the distance of every step", Machine, linked::tree).cite("G. Lance and W. Williams (1967); compared with the definitions, by an own Python program that forms every group anew")
        .cards(&[("The tree", "Dendrogram[#]")])
        .ask(&["(hierarchical clustering|hierarchical cluster analysis|agglomerative clustering|cluster tree|tree of clusters) (of|for|on|from) [the] [(points|data|numbers)] [:] {data}", "{Linkage} [linkage] (clustering|hierarchical clustering|linkage clustering) (of|for|on|from) [the] [(points|data|numbers)] [:] {data}", "(hierarchical clustering|agglomerative clustering|cluster tree) (of|for|on|from) [the] [points] {data} (with|using|by) {Linkage} [linkage]"])
        .examples(&[
            ("hierarchical clustering of (1,1), (2,1), (5,4), (6,5), (6,3)", "ClusterTree[{{1, 1}, {2, 1}, {5, 4}, {6, 5}, {6, 3}}]"), ("single linkage clustering of (1,1), (2,1), (5,4), (6,5)", "ClusterTree[{{1, 1}, {2, 1}, {5, 4}, {6, 5}}, Linkage -> \"Single\"]"),
            ("ClusterValue[ClusterTree[{{1, 1}, {2, 1}, {5, 4}, {6, 5}, {6, 3}}, Linkage -> \"Single\"], \"Merges\"]", "{{1, 2, 1., 2}, {3, 4, 1.4142135623730951, 2}, {5, 7, 1.4142135623730951, 3}, {6, 8, 4.242640687119285, 5}}"),
            ("ClusterValue[ClusterTree[{{1, 1}, {2, 1}, {5, 4}, {6, 5}, {6, 3}}, Linkage -> \"Complete\"], \"Merges\"]", "{{1, 2, 1., 2}, {3, 4, 1.4142135623730951, 2}, {5, 7, 2., 3}, {6, 8, 6.4031242374328485, 5}}"),
            ("ClusterValue[ClusterTree[{{1, 1}, {2, 1}, {5, 4}, {6, 5}, {6, 3}}], \"Merges\"]", "{{1, 2, 1., 2}, {3, 4, 1.4142135623730951, 2}, {5, 7, 1.7071067811865475, 3}, {6, 8, 5.1933199893631, 5}}"),
            ("ClusterValue[ClusterTree[{{1, 1}, {2, 1}, {5, 4}, {6, 5}, {6, 3}}, Linkage -> \"Ward\"], \"Merges\"]", "{{1, 2, 1., 2}, {3, 4, 1.4142135623730951, 2}, {5, 7, 1.8257418583505538, 3}, {6, 8, 7.954034615631659, 5}}"),
            ("ClusterTree[{{1, 1}, {2, 1}, {5, 4}}, Linkage -> \"Ward\", DistanceFunction -> \"Manhattan\"]", "refused only the Euclidean"),
        ]),
    Entry::run("TreeOfDistances[distances: List, Linkage -> LinkageName = \"Average\"] -> Findings", "a tree of clusters from a table of distances, without the points", Machine, linked::of_distances).cite("G. Lance and W. Williams (1967)")
        .cards(&[("The tree", "Dendrogram[#]")])
        .examples(&[("ClusterValue[TreeOfDistances[{{0, 3, 7}, {3, 0, 5}, {7, 5, 0}}], \"Merges\"]", "{{1, 2, 3., 2}, {3, 4, 6., 3}}"), ("ClusterValue[TreeOfDistances[{{0, 3, 7}, {3, 0, 5}, {7, 5, 0}}, Linkage -> \"Single\"], \"Merges\"]", "{{1, 2, 3., 2}, {3, 4, 5., 3}}"), ("TreeOfDistances[{{0, 3}, {4, 0}}]", "refused the same distance there and back")]),
    Entry::run("HierarchicalClusters[data: ClusterPoints, k: GroupNumber, Linkage -> LinkageName = \"Average\", DistanceFunction -> DistanceName = \"Euclidean\", Scale -> ColumnScale = \"None\"] -> Findings", "the groups that a tree of clusters has when it is cut into k parts", Machine, linked::groups).cite("G. Lance and W. Williams (1967)")
        .cards(&[("The points in their groups", "ClusterPlot[#]"), ("The tree", "Dendrogram[#]")])
        .ask(&["(hierarchical clustering|agglomerative clustering|hierarchical clusters) (of|for|on|from) [the] [points] {data} (into|in|with|cut into) {k} (clusters|groups|parts)"])
        .examples(&[("hierarchical clustering of (1,1), (2,1), (5,4), (6,5), (6,3) into 2 groups", "HierarchicalClusters[{{1, 1}, {2, 1}, {5, 4}, {6, 5}, {6, 3}}, 2]"), ("ClusterValue[HierarchicalClusters[{{1, 1}, {2, 1}, {5, 4}, {6, 5}, {6, 3}}, 2], \"Labels\"]", "{1, 1, 2, 2, 2}"), ("ClusterValue[HierarchicalClusters[{5, 1, 2, 9}, 3, Linkage -> \"Single\"], \"Labels\"]", "{2, 1, 1, 3}"), ("HierarchicalClusters[{1, 2, 3}, 4]", "refused from 1 to 3")]),
    Entry::run("Dendrogram[data: TreeSource, Linkage -> LinkageName = \"Average\", DistanceFunction -> DistanceName = \"Euclidean\", Scale -> ColumnScale = \"None\"] -> Drawing", "the drawing of a tree of clusters: what is joined far to the right is far apart", Machine, linked::dendrogram).cite("G. Lance and W. Williams (1967)")
        .ask(&["[(show|draw|make)] [a] (dendrogram|tree diagram of clusters|tree diagram of the clusters) (of|for|from) [the] [(points|data|numbers)] [:] {data}", "{Linkage} [linkage] dendrogram (of|for|from) [the] [(points|data|numbers)] [:] {data}"])
        .examples(&[("dendrogram of (1,1), (2,1), (5,4), (6,5)", "Dendrogram[{{1, 1}, {2, 1}, {5, 4}, {6, 5}}]"), ("Dendrogram[KMeans[{1, 2, 9}, 2]]", "refused Only a tree")]),
    Entry::run("DBSCAN[data: ClusterPoints, radius: RadiusOrNone = Automatic, minimum: Integer = 4, DistanceFunction -> DistanceName = \"Euclidean\", Scale -> ColumnScale = \"None\"] -> Findings", "groups where points lie close together, of any shape, and points that belong to none", Machine, dense::dbscan).cite("M. Ester, H.-P. Kriegel, J. Sander and X. Xu, A density-based algorithm for discovering clusters in large spatial databases with noise (1996)")
        .cards(&[("The points in their groups", "ClusterPlot[#]"), ("Which radius?", "NeighbourDistances[data, 3]")])
        .ask(&["(dbscan|density clustering|density clusters|density based clustering) [(of|for|on|with)] [the] [points] [:] {data} (with radius|radius|with eps|eps|with epsilon|epsilon|with distance|with r) [=] {radius} (and minimum|minimum|and min points|min points|min samples|and min samples|and minpts|minpts|and at least|and) [=] {minimum} [(points|neighbours|neighbors)]", "(dbscan|density clustering|density clusters|density based clustering) [(of|for|on|with)] [the] [points] [:] {data} (with radius|radius|with eps|eps|with epsilon|epsilon) [=] {radius}", "(which|which points|which numbers|what) are [the] (outliers|noise) (in|of) [the] [points] {data} (by|with|using) dbscan [with] (radius|eps|epsilon) [=] {radius} [and] (minimum|min points|min samples|minpts) [=] {minimum}", "(dbscan|density clustering) [with] (radius|eps|epsilon) [=] {radius} [and] (minimum|min points|min samples|minpts) [=] {minimum} (of|for|on|in) [the] [points] [:] {data}", "(dbscan|density clustering|density clusters|density based clustering) [(of|for|on|with)] [the] [points] [:] {data}"])
        .examples(&[("DBSCAN[{1, 2, 3}]", "refused needs a radius"), ("dbscan of 1, 2, 3, 10, 11, 12, 25 with radius 1.5 and minimum 2", "DBSCAN[{1, 2, 3, 10, 11, 12, 25}, 3/2, 2]"), ("ClusterValue[DBSCAN[{1, 2, 3, 10, 11, 12, 25}, 3/2, 2], \"Labels\"]", "{1, 1, 1, 2, 2, 2, 0}"), ("ClusterValue[DBSCAN[{{0, 0}, {0, 1}, {1, 0}, {1, 1}, {5, 5}}, 1, 3], \"points inside\"]", "4"), ("ClusterValue[DBSCAN[{1, 5, 9}, 1, 2], \"Labels\"]", "{0, 0, 0}"), ("DBSCAN[{1, 2, 3}, 0]", "refused above 0")]),
    Entry::run("NeighbourDistances[data: ClusterPoints, k: GroupNumber = 3, DistanceFunction -> DistanceName = \"Euclidean\", Scale -> ColumnScale = \"None\"] -> Tabular", "how far every point is from its k-th neighbour, from far to near: it helps to choose the radius of DBSCAN", Machine, dense::far_to).cite("M. Ester, H.-P. Kriegel, J. Sander and X. Xu (1996)")
        .examples(&[("NeighbourDistances[{1, 2, 4, 8}, 1]", "Tabular[{\"place\" -> {1, 2, 3, 4}, \"distance\" -> {4., 2., 1., 1.}}]")]),
    Entry::run("SilhouetteScore[data: ClusterPoints, labels: LabelList] -> Number", "how well points sit in their groups, from -1 to 1: near 1 they are much nearer to their own group than to the next", Machine, kmeans::silhouette).cite("P. Rousseeuw, Silhouettes: a graphical aid to the interpretation and validation of cluster analysis (1987)")
        .ask(&["silhouette [(score|coefficient)] (of|for) [the] [points] {data} (with labels|labels|with groups|in groups|with classes) {labels}"])
        .examples(&[("SilhouetteScore[{1, 2, 3, 10, 11, 12, 25}, {1, 1, 1, 2, 2, 2, 3}]", "0.7289682539682539"), ("silhouette score of 1, 2, 3, 10, 11, 12, 25 with labels 0, 0, 0, 0, 0, 0, 1", "0.5636276456462792"), ("SilhouetteScore[{1, 2, 3}, {1, 1, 1}]", "refused at least two")]),
    Entry::run("ClusterPlot[result: ClusterResult] -> Chart", "the points in the colours of their groups", Machine, ask::plot).cite(MACQUEEN)
        .examples(&[("ClusterPlot[KMeans[{{1, 1}, {2, 1}, {5, 4}, {6, 5}}, 2]]", "Chart[Tabular[{\"x\" -> {1., 2., 5., 6.}, \"y\" -> {1., 1., 4., 5.}, \"group\" -> {\"group 1\", \"group 1\", \"group 2\", \"group 2\"}}], {\"x\" -> \"x\", \"y\" -> \"y\", \"colour\" -> \"group\"}, {\"points\"}, {}]")]),
    Entry::run("ClusterValue[result: ClusterResult, name: Text] -> Any", "one part of an answer: \"Labels\", \"Centres\", \"Sizes\", \"Merges\", \"Directions\", \"Class\" and others", Machine, ask::value).cite(REFEREE)
        .examples(&[("ClusterValue[KMeans[{1, 2, 9, 10}, 2], \"Centres\"]", "{1.5, 9.5}"), ("ClusterValue[KMeans[{1, 2, 9, 10}, 2], \"Colour\"]", "refused has no Colour")]),

    // ---------- neighbours ----------
    Entry::run("NearestNeighbours[data: ClusterPoints, point: ClusterPoint, k: GroupNumber = 3, DistanceFunction -> DistanceName = \"Euclidean\", Scale -> ColumnScale = \"None\"] -> Tabular", "the points that lie nearest to a new one, with their distances", Machine, near::nearest).cite(REFEREE)
        .ask(&["[the] {k} nearest (neighbours|neighbors|points) (of|to|for) {point} (in|among|from|out of|of) [the] [points] {data}", "(nearest neighbours|nearest neighbors|nearest points|closest points) (of|to|for) {point} (in|among|from|out of|of) [the] [points] {data}"])
        .examples(&[("2 nearest neighbours of (2,2) in (1,1), (2,1), (5,4), (6,5)", "NearestNeighbours[{{1, 1}, {2, 1}, {5, 4}, {6, 5}}, {2, 2}, 2]"), ("TableColumn[NearestNeighbours[{{1, 1}, {2, 1}, {5, 4}, {6, 5}}, {2, 2}, 2], \"row\"]", "{2, 1}"), ("NearestNeighbours[{{1, 1}, {2, 1}}, {1, 1, 1}]", "refused 2 numbers")]),
    Entry::run("NeighbourVote[data: LabelledPoints, point: ClusterPoint, k: GroupNumber = 3, DistanceFunction -> DistanceName = \"Euclidean\", Scale -> ColumnScale = \"None\"] -> Findings", "the class that most of the nearest points have (k nearest neighbours)", Machine, near::vote).cite("T. Cover and P. Hart, Nearest neighbor pattern classification (1967)")
        .ask(&["(knn|k-nn|k nearest neighbours|k nearest neighbors|nearest neighbour vote|nearest neighbor vote) (of|for|at) [the] [point] {point} (in|among|from|with|using|and) [the] [points] {data} (with k|k|and k|for k) = {k}", "(knn|k-nn|k nearest neighbours|k nearest neighbors|nearest neighbour vote|nearest neighbor vote) (of|for|at) [the] [point] {point} (in|among|from|with|using|and) [the] [points] {data}", "(classify|class of) [the] [point] {point} (by|with) {k} (nearest neighbours|nearest neighbors|neighbours|neighbors) (in|among|from|using|of) [the] [points] {data}"])
        .examples(&[("knn for (2,2) among (1,1) red, (2,1) red, (5,4) blue, (6,5) blue with k = 3", "NeighbourVote[{{{1, 1}, \"red\"}, {{2, 1}, \"red\"}, {{5, 4}, \"blue\"}, {{6, 5}, \"blue\"}}, {2, 2}, 3]"), ("ClusterValue[NeighbourVote[{{{1, 1}, \"red\"}, {{2, 1}, \"red\"}, {{5, 4}, \"blue\"}, {{6, 5}, \"blue\"}}, {2, 2}, 3], \"Class\"]", "\"red\""), ("ClusterValue[NeighbourVote[{{{1}, \"a\"}, {{3}, \"b\"}}, {2}, 2], \"Class\"]", "Missing[]")]),
    Entry::run("NeighbourMean[points: ClusterPoints, values: List, point: ClusterPoint, k: GroupNumber = 3, DistanceFunction -> DistanceName = \"Euclidean\", Scale -> ColumnScale = \"None\"] -> Number", "the mean of the values at the nearest points", Machine, near::average).cite("T. Cover and P. Hart (1967)")
        .examples(&[("NeighbourMean[{1, 2, 4, 8}, {10, 20, 40, 80}, {3}, 2]", "30."), ("NeighbourMean[{1, 2}, {10}, {3}, 1]", "refused needs one number")]),

    // ---------- fewer columns ----------
    Entry::run("PrincipalComponentAnalysis[data: ClusterPoints, Scale -> ColumnScale = \"None\"] -> Findings", "the directions in which points spread the most, and how much of the spread each holds", Machine, components::analysis).cite("K. Pearson, On lines and planes of closest fit (1901); compared with mpmath 1.3, eigsy")
        .cards(&[("The first two components", "ComponentPlot[#]"), ("With all columns alike", "ScaledComponentAnalysis[data]")])
        .ask(&["(pca|principal component analysis|principal components) (of|for|on|from) [the] [(points|data)] [:] {data}"])
        .examples(&[("pca of (2,1), (3,5), (4,3), (5,6), (6,7), (7,8)", "PrincipalComponentAnalysis[{{2, 1}, {3, 5}, {4, 3}, {5, 6}, {6, 7}, {7, 8}}]"), ("ClusterValue[PrincipalComponentAnalysis[{{2, 1}, {3, 5}, {4, 3}, {5, 6}, {6, 7}, {7, 8}}], \"Variances\"]", "{9.849202059924642, 0.4507979400753579}"), ("ClusterValue[PrincipalComponentAnalysis[{{2, 1}, {3, 5}, {4, 3}, {5, 6}, {6, 7}, {7, 8}}], \"Directions\"]", "{{0.569594837762601, 0.821925617555626}, {0.821925617555626, -0.569594837762601}}"), ("PrincipalComponentAnalysis[{{1, 1}, {1, 1}, {1, 1}}]", "refused All points are equal"), ("PrincipalComponentAnalysis[{1, 2, 3}]", "refused at least two columns")]),
    Entry::means("ScaledComponentAnalysis[data: ClusterPoints] -> Findings", "principal components after every column was divided by its standard deviation, so that all count alike", "PrincipalComponentAnalysis[data, Scale -> \"Standard\"]").cite("K. Pearson (1901)")
        .ask(&["(scaled|standardized|standardised) (pca|principal component analysis|principal components) (of|for|on|from) [the] [(points|data)] [:] {data}"])
        .examples(&[("ClusterValue[ScaledComponentAnalysis[{{1, 10}, {2, 30}, {3, 20}}], \"Shares\"]", "{0.75, 0.25}")]),
    Entry::run("PrincipalComponents[data: ClusterPoints, Scale -> ColumnScale = \"None\"] -> List", "every point measured along the principal components, the first of them in front", Machine, components::components).cite("K. Pearson (1901); compared with mpmath 1.3")
        .examples(&[("PrincipalComponents[{{0, 0}, {1, 1}, {2, 2}}]", "{{-1.4142135623730951, 0.}, {0., 0.}, {1.4142135623730951, 0.}}")]),
    Entry::run("ComponentPlot[data: TreeSource, Scale -> ColumnScale = \"None\"] -> Chart", "the points in the plane of the first two components", Machine, components::plot).cite("K. Pearson (1901)")
        .examples(&[("Part[ComponentPlot[{{2, 1}, {3, 5}, {4, 3}, {5, 6}}], 3]", "{\"points\"}")]),

    // ---------- learning from a table ----------
    Entry::run("DecisionTree[table: Tabular, target: Text, Depth -> Integer = 4, Smallest -> Integer = 1, Measure -> SplitMeasure = \"Gini\", Splits -> SplitForm = \"Two\"] -> Findings", "questions one after the other that lead to a class or a number, learned from a table", Machine, forest::tree).cite(CART)
        .cards(&[("The tree", "DecisionTreePlot[#]"), ("Its rules", "TreeRules[#]"), ("How good on new rows?", "CrossValidation[table, target, \"DecisionTree\"]")])
        .examples(&[
            ("TableColumn[TreeRules[DecisionTree[Tabular[{\"size\" -> {1, 2, 3, 7, 8, 9}, \"kind\" -> {\"small\", \"small\", \"small\", \"big\", \"big\", \"big\"}}], \"kind\"]], \"if\"]", "{\"size at most 5\", \"size above 5\"}"),
            ("DecisionTree[Tabular[{\"a\" -> {1, 2, 3, 4}, \"b\" -> {\"x\", \"x\", \"x\", \"x\"}}], \"b\"]", "refused the same in every row"), ("DecisionTree[Tabular[{\"a\" -> {1, 2, 3, 4}, \"b\" -> {\"x\", \"y\", \"x\", \"y\"}}], \"c\"]", "refused c"),
        ]),
    Entry::run("TreePredict[tree: LearnedTree, row: TableRow] -> Findings", "what a decision tree or a forest says of a new row, and why", Machine, forest::predict).cite(CART)
        .examples(&[("ClusterValue[TreePredict[DecisionTree[Tabular[{\"size\" -> {1, 2, 3, 7, 8, 9}, \"kind\" -> {\"small\", \"small\", \"small\", \"big\", \"big\", \"big\"}}], \"kind\"], {\"size\" -> 6}], \"Class\"]", "\"big\""), ("TreePredict[DecisionTree[Tabular[{\"size\" -> {1, 2, 3, 7, 8, 9}, \"kind\" -> {\"small\", \"small\", \"small\", \"big\", \"big\", \"big\"}}], \"kind\"], {\"colour\" -> \"red\"}]", "refused does not say")]),
    Entry::run("TreeRules[tree: LearnedTree] -> Tabular", "a decision tree as a list of rules, one for each end", Machine, forest::rules).cite(CART)
        .examples(&[("TreeRules[DecisionTree[Tabular[{\"size\" -> {1, 2, 8, 9}, \"price\" -> {10, 12, 30, 34}}], \"price\", Depth -> 1]]", "Tabular[{\"if\" -> {\"size at most 5\", \"size above 5\"}, \"then\" -> {11., 32.}, \"rows\" -> {2, 2}, \"standard deviation\" -> {1., 2.}}]")]),
    Entry::run("DecisionTreePlot[tree: LearnedTree] -> Drawing", "a decision tree as a drawing: a ring for a question, a full point for an end", Machine, forest::plot).cite(CART)
        .examples(&[("Head[DecisionTreePlot[DecisionTree[Tabular[{\"size\" -> {1, 2, 8, 9}, \"price\" -> {10, 12, 30, 34}}], \"price\", Depth -> 1]]]", "Drawing")]),
    Entry::run("RandomForest[table: Tabular, target: Text, Trees -> Integer = 100] -> Findings", "many decision trees that vote, each made from other rows and columns chosen by chance", Sampled, forest::forest).cite("L. Breiman, Random forests (2001)")
        .cards(&[("Every row judged unseen", "CrossValidation[table, target, \"RandomForest\"]")])
        .examples(&[("RandomForest[Tabular[{\"a\" -> {1, 2, 3, 4}, \"b\" -> {\"x\", \"y\", \"x\", \"y\"}}], \"b\", Trees -> 2]", "refused from 5 to 1000"), ("ClusterValue[TreePredict[RandomForest[Tabular[{\"size\" -> {1, 2, 3, 4, 11, 12, 13, 14}, \"kind\" -> {\"small\", \"small\", \"small\", \"small\", \"big\", \"big\", \"big\", \"big\"}}], \"kind\"], {\"size\" -> 2}], \"Class\"]", "\"small\"")]),
    Entry::run("SplitRows[table: Tabular, share: PartOfAll = 0.2] -> List", "a table in two parts by chance: the rows to learn from, and those kept aside for a test", Sampled, forest::split).cite(REFEREE)
        .examples(&[("Map[Length, SplitRows[Tabular[{\"a\" -> {1, 2, 3, 4, 5, 6, 7, 8, 9, 10}}], 0.3]]", "{7, 3}"), ("SplitRows[Tabular[{\"a\" -> {1, 2}}], 1]", "refused between 0 and 1")]),
    Entry::run("HoldOutTest[table: Tabular, target: Text, method: LearningMethod, Share -> PartOfAll = 0.2] -> Findings", "how good a method is on rows that it has never seen", Sampled, forest::hold_out).cite(CART)
        .examples(&[("ClusterValue[HoldOutTest[Tabular[{\"size\" -> {1, 2, 3, 4, 5, 11, 12, 13, 14, 15}, \"kind\" -> {\"small\", \"small\", \"small\", \"small\", \"small\", \"big\", \"big\", \"big\", \"big\", \"big\"}}], \"kind\", \"DecisionTree\"], \"Accuracy\"]", "1"), ("HoldOutTest[Tabular[{\"a\" -> {1, 2, 3, 4}, \"b\" -> {\"x\", \"y\", \"x\", \"y\"}}], \"b\", \"DecisionTree\"]", "refused too few")]),
    Entry::run("CrossValidation[table: Tabular, target: Text, method: LearningMethod, parts: Integer = 5] -> Findings", "every row judged once by a method that has seen only the others, beside what guessing would reach", Sampled, forest::cross).cite(CART)
        .examples(&[("ClusterValue[CrossValidation[Tabular[{\"size\" -> {1, 2, 3, 4, 5, 11, 12, 13, 14, 15}, \"kind\" -> {\"small\", \"small\", \"small\", \"small\", \"small\", \"big\", \"big\", \"big\", \"big\", \"big\"}}], \"kind\", \"NearestNeighbours\"], \"Accuracy\"]", "1"), ("CrossValidation[Tabular[{\"a\" -> {1, 2, 3, 4}, \"b\" -> {\"x\", \"y\", \"x\", \"y\"}}], \"b\", \"DecisionTree\", 1]", "refused 2 to 50 parts")]),
    Entry::run("ClusterQuestion[words: MethodWords, data: TableOfPoints] -> Any", "a method asked for by name with a pasted table: k-means 3 groups, decision tree for play, dendrogram", Machine, ask::question).pasted(ask::pasted).ask(&["{words} (with|for) the table {data}"]).cite(MACQUEEN)
        .examples(&[("ClusterValue[ClusterQuestion[\"k-means 2 groups\", \"x,y\\n1,1\\n2,1\\n5,4\\n6,5\"], \"Labels\"]", "{1, 1, 2, 2}"), ("ClusterQuestion[\"k-means 2 purple groups\", \"x,y\\n1,1\\n2,1\\n5,4\\n6,5\"]", "refused purple"), ("ClusterQuestion[\"dbscan\", \"x,y\\n1,1\\n2,1\\n5,4\\n6,5\"]", "refused needs a radius")]),

    // ---------- quality ----------
    Entry::run("ConfusionFigures[counts: ConfusionCounts] -> Findings", "precision, recall, F1, accuracy and specificity from true and false positives and negatives", Exact, quality::figures).cite(REFEREE)
        .ask(&["(precision recall and f1|precision|f1 score|f1|f1-score|recall|mcc|matthews correlation|matthews correlation coefficient|precision and recall|accuracy|sensitivity|specificity|accuracy precision recall|precision, recall and f1|sensitivity and specificity|confusion matrix|classification metrics) [(of|for|with|from|if|given)] [:] {counts}"])
        .examples(&[("f1 score tp=50 fp=10 fn=5 tn=35", "ConfusionFigures[{\"tp\" -> 50, \"fp\" -> 10, \"fn\" -> 5, \"tn\" -> 35}]"), ("precision and recall with 50 true positives, 10 false positives and 5 false negatives", "ConfusionFigures[{\"tp\" -> 50, \"fp\" -> 10, \"fn\" -> 5}]"), ("ClusterValue[ConfusionFigures[{\"tp\" -> 50, \"fp\" -> 10, \"fn\" -> 5, \"tn\" -> 35}], \"F1\"]", "20/23"), ("ClusterValue[ConfusionFigures[{\"tp\" -> 50, \"fp\" -> 10, \"fn\" -> 5, \"tn\" -> 35}], \"Specificity\"]", "7/9"), ("ClusterValue[ConfusionFigures[{\"tp\" -> 50, \"fp\" -> 10, \"fn\" -> 5, \"tn\" -> 35}], \"correlation of Matthews\"]", "0.6975184488828855")]),
    Entry::run("F1Score[precision: PartOfAll, recall: PartOfAll] -> Number", "the harmonic mean of precision and recall", Exact, quality::f1).cite(REFEREE)
        .ask(&["(f1 score|f1|f1-score) (for|of|with|from|if) (precision|a precision of|precision of) [=] {precision} (and|,|and a) recall [(of|=)] {recall}", "(f1 score|f1|f1-score) (for|of|with|from|if) recall [(of|=)] {recall} (and|,) precision [(of|=)] {precision}"])
        .examples(&[("f1 score for precision 0.8 and recall 0.5", "8/13"), ("f1 score with precision 80 % and recall 50 %", "8/13"), ("F1Score[0, 0]", "refused divide by 0")]),
    Entry::run("ConfusionTable[truth: LabelList, said: LabelList] -> Tabular", "how often each class in truth was said to be which", Exact, quality::table).cite(REFEREE)
        .ask(&["confusion (matrix|table) (of|for) (truth|true|actual|true labels|actual labels) [:] {truth} [(and|,|vs|versus|against)] (predicted|said|predictions|predicted labels) [:] {said}"])
        .examples(&[("ConfusionTable[{\"cat\", \"cat\", \"dog\", \"dog\", \"dog\"}, {\"cat\", \"dog\", \"dog\", \"dog\", \"cat\"}]", "Tabular[{\"in truth\" -> {\"cat\", \"dog\"}, \"said cat\" -> {1, 1}, \"said dog\" -> {1, 2}}]"), ("ConfusionTable[{1, 0}, {1, 0, 1}]", "refused equally long")]),
    Entry::run("ClassifierQuality[truth: LabelList, said: LabelList] -> Findings", "accuracy, and for each class precision, recall and F1, from the true classes and those that were said", Machine, quality::classifier).cite("J. Cohen, A coefficient of agreement for nominal scales (1960), for kappa")
        .cards(&[("The table of confusions", "ConfusionTable[truth, said]")])
        .ask(&["(accuracy|classification report|quality|f1 score|precision and recall) (of|for|with) (truth|true|actual|true labels|actual labels) [:] {truth} (and|,|vs|versus|against) (predicted|said|predictions|predicted labels) [:] {said}"])
        .examples(&[("accuracy of true labels 1, 0, 1, 1 and predicted 1, 0, 0, 1", "ClassifierQuality[{1, 0, 1, 1}, {1, 0, 0, 1}]"), ("ClusterValue[ClassifierQuality[{1, 0, 1, 1}, {1, 0, 0, 1}], \"Accuracy\"]", "3/4")]),
    Entry::run("PredictionErrors[truth: LabelList, predicted: LabelList] -> Findings", "how far predicted numbers are from the true ones: MAE, RMSE, R squared and MAPE", Machine, quality::errors).cite(REFEREE)
        .ask(&["(rmse|mae|mse|mean absolute error|mean squared error|root mean squared error|root mean square error|prediction errors|r squared) (of|for|with|between) (truth|true|actual|true values|actual values|observed) [:] {truth} (and|,|vs|versus|against) (predicted|predictions|predicted values|forecast|estimated) [:] {predicted}"])
        .examples(&[("rmse of actual 3, 5, 8, 9 and predicted 2, 5, 9, 11", "PredictionErrors[{3, 5, 8, 9}, {2, 5, 9, 11}]"), ("ClusterValue[PredictionErrors[{3, 5, 8, 9}, {2, 5, 9, 11}], \"RMSE\"]", "1.224744871391589"), ("ClusterValue[PredictionErrors[{3, 5, 8, 9}, {2, 5, 9, 11}], \"R squared\"]", "0.7362637362637363"), ("PredictionErrors[{3, 5}, {2, 5, 9}]", "refused equally long")]),
    Entry::run("AreaUnderROC[truth: LabelList, scores: LabelList] -> Number", "how well scores put one class above the other: 1 always, 1/2 no better than chance", Exact, quality::auc).cite("J. Hanley and B. McNeil, The meaning and use of the area under a receiver operating characteristic curve (1982)")
        .ask(&["(auc|roc auc|area under the roc curve|area under roc curve) (of|for|with) [(labels|truth|true labels)] [:] {truth} (and|with) scores [:] {scores}"])
        .examples(&[("auc of labels 0, 0, 1, 1, 1, 0 and scores 0.1, 0.4, 0.35, 0.8, 0.7, 0.7", "13/18"), ("AreaUnderROC[{0, 1, 2}, {1, 2, 3}]", "refused exactly two classes")]),
    Entry::run("RandIndex[a: LabelList, b: LabelList] -> Number", "how far two divisions into groups agree: the share of pairs that both keep together or both keep apart", Exact, quality::rand).cite("W. Rand, Objective criteria for the evaluation of clustering methods (1971)").ask(&["rand index (of|between|for) {a} (and|with) {b}"])
        .examples(&[("rand index of 1,1,2,2,3,3 and 1,1,1,2,2,2", "2/3")]),
    Entry::run("AdjustedRandIndex[a: LabelList, b: LabelList] -> Number", "how far two divisions into groups agree beyond chance: 1 fully, 0 as chance would", Exact, quality::adjusted).cite("L. Hubert and P. Arabie, Comparing partitions (1985)").ask(&["adjusted rand index (of|between|for) {a} (and|with) {b}"])
        .examples(&[("adjusted rand index of 1,1,2,2,3,3 and 1,1,1,2,2,2", "8/33"), ("AdjustedRandIndex[{1, 1, 2}, {5, 5, 4}]", "1")]),
    Entry::run("GiniImpurity[counts: ClassCounts] -> Number", "how mixed classes are: the chance that two drawn with putting back are different", Exact, quality::gini).cite(CART).ask(&["gini (impurity|index of impurity|impurity index) [(of|for|with)] {counts}", "gini [index] of a (node|split|leaf|group|set|class) (with|of) {counts}"])
        .examples(&[("gini impurity of 9 yes 5 no", "45/98"), ("gini impurity of 9, 5", "45/98"), ("gini index of a node with 9 yes and 5 no", "45/98"), ("GiniImpurity[{4, 0}]", "0"), ("GiniImpurity[{0, 0}]", "refused how many there are")]),
    Entry::run("ClassEntropy[counts: NamedCounts] -> Number", "how mixed classes are, in bits", Machine, quality::entropy).cite("C. Shannon, A Mathematical Theory of Communication (1948)").ask(&["(entropy|class entropy|shannon entropy) [(of|for|with)] {counts}", "entropy of (a split|a node|classes|class counts|the classes|a set) (of|with) {counts}"])
        .examples(&[("entropy of a node with 9 yes and 5 no", "0.9402859586706311"), ("ClassEntropy[{1, 1}]", "1.")]),
    Entry::run("InformationGain[parts: List, Measure -> SplitMeasure = \"Entropy\"] -> Number", "how much less mixed the classes are after a question; one list of counts for each answer", Machine, quality::gain).cite("J. R. Quinlan, Induction of decision trees (1986)").ask(&["information gain (of|for) [the] [split] {parts}"])
        .examples(&[("information gain of {{2, 3}, {4, 0}, {3, 2}}", "0.24674981977443915"), ("InformationGain[{{2, 3}, {4, 0}, {3, 2}}, Measure -> \"Gini\"]", "0.11632653061224489"), ("InformationGain[{{2, 3}}]", "refused Each part")]),

    // ---------- data ----------
    Entry::run("PalmerPenguins[] -> Tabular", "344 penguins of three species, measured at Palmer Station in Antarctica: a table to try methods on", Exact, penguins).cite("A. Horst, A. Hill and K. Gorman, palmerpenguins 0.1.1 (2020), CC0 1.0")
        .ask(&["(palmer penguins|palmerpenguins|penguins data|penguin data|penguins dataset|penguin dataset|palmer penguins data|palmer penguins dataset)"])
        .examples(&[("palmer penguins", "PalmerPenguins[]"), ("Length[PalmerPenguins[]]", "344")]),

    // ---------- not offered ----------
    Entry::run("Classify[data: Any, target: Any = Automatic] -> Any", "not offered, because it would choose a method without saying which: ask for DecisionTree, RandomForest or NeighbourVote", Exact, ask::silent).examples(&[("Classify[{1, 2}, {3, 4}]", "refused asked for by name")]).cite(REFEREE),
    Entry::run("Predict[data: Any, target: Any = Automatic] -> Any", "not offered, because it would choose a method without saying which: ask for CurveFit, LinearModelFit or DecisionTree", Exact, ask::silent).examples(&[("Predict[{1, 2}, {3, 4}]", "refused asked for by name")]).cite(REFEREE),
    Entry::run("FindClusters[data: Any, k: Any = Automatic] -> Any", "not offered, because it would choose a method without saying which: ask for KMeans, HierarchicalClusters or DBSCAN", Exact, ask::silent).examples(&[("FindClusters[{1, 2, 9}]", "refused KMeans")]).cite(REFEREE),
    Entry::run("DimensionReduce[data: Any, n: Any = Automatic] -> Any", "not offered, because it would choose a method without saying which: ask for PrincipalComponents", Exact, ask::silent).examples(&[("DimensionReduce[{{1, 2}, {3, 4}}, 1]", "refused PrincipalComponentAnalysis")]).cite(REFEREE),
    Entry::run("NetTrain[net: Any, data: Any] -> Any", "not offered: Quod has no neural networks", Exact, ask::layers).examples(&[("NetTrain[1, {2, 3}]", "refused no neural networks")]).cite(REFEREE),
    Entry::run("NeuralNetworks[about: TrainingData = \"data\"] -> Any", "not offered: Quod has no neural networks", Exact, ask::layers).examples(&[("train a neural network", "refused no neural networks"), ("train a neural network on 1, 2, 3", "refused no neural networks"), ("train a neural network on my photos", "refused no neural networks")]).cite(REFEREE)
        .ask(&["(train|build|make|use|create) (a|my own|an artificial) (neural network|neural net|deep learning model) [(on|with|for|from|to) {about}]", "(neural network|neural net|deep learning) (for|on|with) {about}"]),
    Entry::planned("GaussianMixture[data: ClusterPoints, k: Integer] -> Findings", "groups that overlap, each a normal curve; until then KMeans and DBSCAN").ask(&["(gaussian mixture|gaussian mixture model|gmm) (of|for|on) [the] [points] {data} with {k} [(groups|clusters|components)]"]),
    Entry::planned("SupportVectors[table: LabelledPoints] -> Findings", "the widest border between two classes; until then DecisionTree and NeighbourVote").ask(&["(support vector machine|svm|support vectors) (of|for|on|with) [the] [points] {table}"]),
    Entry::planned("GradientBoosting[table: LabelledPoints] -> Findings", "trees that correct each other; until then RandomForest").ask(&["(gradient boosting|xgboost|boosted trees) (of|for|on|with) [the] [points] {table}"]),
]);
