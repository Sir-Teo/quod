//! Methods asked for by name with a table: `k-means with 3 groups`, `decision tree for play`, above or below the rows. Every
//! word has to be understood; a word that is not is named, and nothing is computed.
use crate::base::*;
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

const WHAT: &[(&str, &str)] = &[
    ("cross validation", "CrossValidation"), ("cross validate", "CrossValidation"), ("cross validated", "CrossValidation"), ("cross-validation", "CrossValidation"),
    ("k means", "KMeans"), ("kmeans", "KMeans"), ("k-means", "KMeans"), ("dbscan", "DBSCAN"), ("density clusters", "DBSCAN"), ("density clustering", "DBSCAN"),
    ("dendrogram", "Dendrogram"), ("hierarchical clustering", "ClusterTree"), ("hierarchical clusters", "ClusterTree"), ("hierarchical cluster analysis", "ClusterTree"), ("agglomerative clustering", "ClusterTree"), ("tree of clusters", "ClusterTree"), ("cluster tree", "ClusterTree"),
    ("principal component analysis", "PrincipalComponentAnalysis"), ("principal components", "PrincipalComponentAnalysis"), ("pca", "PrincipalComponentAnalysis"),
    ("decision tree", "DecisionTree"), ("random forest", "RandomForest"), ("how many clusters", "HowManyGroups"), ("how many groups", "HowManyGroups"), ("elbow method", "HowManyGroups"),
    ("k nearest neighbours", "NearestNeighbours"), ("k nearest neighbors", "NearestNeighbours"), ("nearest neighbours", "NearestNeighbours"), ("nearest neighbors", "NearestNeighbours"), ("knn", "NearestNeighbours"),
    ("cluster", "KMeans"), ("clustering", "KMeans"), ("clusters", "KMeans"), ("distance matrix", "DistanceMatrix"), ("matrix of distances", "DistanceMatrix"),
];
const FILL: &str = "a an the this that these those my our with on from of for to in into and by using please make show me give find do run get calculate compute draw plot chart picture graph build train fit create grow learn data table dataset rows columns column points use as predict predicting predicts tell target is are there have should i it at most groups group clusters cluster clustering k means analysis method result what which best number scatter";

struct Read { what: &'static str, k: Option<Expr>, radius: Option<Expr>, least: Option<Expr>, scale: Option<&'static str>, link: Option<Expr>, picture: bool, test: Option<Expr>, columns: Vec<String> }
/// Words of the question that stand together, taken out of it.
fn take(t: &mut String, w: &str) -> bool {
    let full = format!(" {w} ");
    let Some(k) = t.find(&full) else { return false };
    t.replace_range(k..k + full.len(), " | ");
    true
}
fn read(q: &str, t: &Table) -> Result<Read, String> {
    let mut w = format!(" {} ", fold(q).replace(['?', ',', ':', ';', '"', '\''], " ").replace('=', " = ").split_whitespace().map(|x| x.trim_end_matches('.')).collect::<Vec<_>>().join(" "));
    let mut r = Read { what: "", k: None, radius: None, least: None, scale: None, link: None, picture: false, test: None, columns: vec![] };
    // Columns first, the longest name first: a column may be called "group"
    let mut names: Vec<&String> = t.columns.iter().map(|c| &c.name).collect();
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    let mut first: Vec<(usize, String)> = vec![];
    for n in names {
        for form in [fold(n), fold(n).replace('_', " ")] {
            if let Some(k) = w.find(&format!(" {form} ")) { let gap = "#".repeat(form.len()); w.replace_range(k + 1..k + 1 + form.len(), &gap); first.push((k, n.clone())); break }
        }
    }
    first.sort();
    r.columns = first.into_iter().map(|c| c.1).collect();
    let w = &mut w.replace('#', " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let mut w = format!(" {w} ");
    for (name, link) in [("single linkage", "Single"), ("complete linkage", "Complete"), ("average linkage", "Average"), ("ward linkage", "Ward"), ("ward's method", "Ward"), ("ward s method", "Ward"), ("ward", "Ward")] { if r.link.is_none() && take(&mut w, name) { r.link = Some(s(link)) } }
    for name in ["scaled columns", "scaled", "standardized", "standardised", "normalized", "normalised", "with scaling"] { if take(&mut w, name) { r.scale = Some("Standard") } }
    for name in ["not scaled", "unscaled", "without scaling"] { if take(&mut w, name) { r.scale = Some("None") } }
    for name in ["test", "tested", "test set", "kept aside", "accuracy of", "accuracy"] { if take(&mut w, name) && r.test.is_none() { r.test = Some(Expr::frac(1, 5)) } }
    for name in ["plot", "chart", "draw", "picture", "graph", "scatter plot"] { if take(&mut w, name) { r.picture = true } }
    for (words, what) in WHAT {
        if take(&mut w, words) {
            // "cross validation of a decision tree" names two
            if r.what.is_empty() { r.what = what } else if r.what == "CrossValidation" && r.link.is_none() { r.link = Some(s(*what)) } else if r.what != *what && *words != "cluster" && *words != "clusters" && *words != "clustering" { return Err("Ask for one method at a time".into()) }
        }
    }
    if r.what.is_empty() { return Err("Name the method: k-means, DBSCAN, dendrogram, principal components, decision tree, random forest, nearest neighbours".into()) }
    let v: Vec<&str> = w.split_whitespace().filter(|x| *x != "|" && *x != "=").collect();
    for (i, x) in v.iter().enumerate() {
        let before = if i > 0 { v[i - 1] } else { "" };
        let n = crate::read::whole(x).or_else(|| quod_area::unit::exact(x).filter(|e| e.as_rat().is_some()));
        match n {
            Some(n) => match before {
                "radius" | "eps" | "epsilon" | "distance" => r.radius = Some(n),
                "minpts" | "minimum" | "least" | "min_samples" => r.least = Some(n),
                _ if r.k.is_none() => r.k = Some(n),
                _ => return Err(format!("It is not clear what the number {x} is for")),
            },
            None if ["radius", "eps", "epsilon", "minpts", "minimum", "least", "min_samples"].contains(x) => {}
            None if FILL.split(' ').any(|f| f == *x) => {}
            None => return Err(format!("The word \"{x}\" was not understood. The columns are {}", joined(&t.columns.iter().map(|c| c.name.clone()).collect::<Vec<_>>()))),
        }
    }
    Ok(r)
}
fn opt(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::sym(k), v])
}
/// The call that a question stands for.
fn plan(cx: &mut Cx, q: &str, e: &Expr, t: &Table) -> R<Result<Expr, String>> {
    let r = match read(q, t) { Ok(r) => r, Err(e) => return Ok(Err(e)) };
    let c = |h: &str, a: Vec<Expr>| Expr::call(h, a);
    let mut some = e.clone();
    let learns = matches!(r.what, "DecisionTree" | "RandomForest" | "CrossValidation") || r.what == "NearestNeighbours";
    let mut v = vec![];
    if learns {
        let Some(goal) = r.columns.first() else { return Ok(Err(format!("Say which column is to be told, as in \"{} for {}\"", match r.what { "RandomForest" => "random forest", "DecisionTree" => "decision tree", _ => "cross validation of a decision tree" }, t.columns.last().map_or("", |c| &c.name)))) };
        if r.columns.len() > 1 {
            let mut own = vec![];
            for n in r.columns[1..].iter().chain([goal]) { if let Some(x) = t.column(n) { own.push(Column::of(cx, n, &x.list())?) } }
            some = Table::new(own).expr(cx)?;
        }
        let (cross, k) = (r.what == "CrossValidation", r.k.clone());
        let method = |r: &Read| if r.what == "CrossValidation" { r.link.clone().filter(crate::forest::is_method).unwrap_or(s("DecisionTree")) } else { s(r.what) };
        if r.what == "CrossValidation" || r.what == "NearestNeighbours" && r.test.is_none() { v.extend([some, s(goal.clone()), method(&r)]); if let Some(k) = k.filter(|_| cross) { v.push(k) } return Ok(Ok(c("CrossValidation", v))) }
        if let Some(share) = &r.test { return Ok(Ok(c("HoldOutTest", vec![some, s(goal.clone()), method(&r), opt("Share", share.clone())]))) }
        v.extend([some, s(goal.clone())]);
        if let Some(k) = r.k { v.push(opt(if r.what == "RandomForest" { "Trees" } else { "Depth" }, k)) }
        let call = c(r.what, v);
        return Ok(Ok(if r.picture && r.what == "DecisionTree" { c("DecisionTreePlot", vec![call]) } else { call }));
    }
    if !r.columns.is_empty() {
        let mut own = vec![];
        for n in &r.columns { if let Some(x) = t.column(n) { own.push(Column::of(cx, n, &x.list())?) } }
        some = Table::new(own).expr(cx)?;
    }
    v.push(some);
    match r.what {
        "KMeans" => if let Some(k) = &r.k { v.push(k.clone()) },
        "DBSCAN" => {
            let Some(radius) = r.radius else { return Ok(Err("DBSCAN needs a radius: \"dbscan radius 2 minimum 4\". NeighbourDistances helps to choose it".into())) };
            v.push(radius);
            if let Some(n) = r.least.or(r.k.clone()) { v.push(n) }
        }
        "ClusterTree" | "Dendrogram" => if let Some(l) = r.link { v.push(opt("Linkage", l)) },
        _ => {}
    }
    let mut head = r.what;
    if head == "ClusterTree" { if let Some(k) = r.k { head = "HierarchicalClusters"; v.insert(1, k) } }
    // Columns of a table are measured in different units more often than not
    if let Some(x) = r.scale { v.push(opt("Scale", s(x))) }
    let call = c(head, v.clone());
    Ok(Ok(match (r.picture, head) {
        (true, "KMeans" | "DBSCAN" | "HierarchicalClusters") => c("ClusterPlot", vec![call]),
        (true, "PrincipalComponentAnalysis") => c("ComponentPlot", vec![call]),
        (true, "ClusterTree") => c("Dendrogram", v),
        _ => call,
    }))
}
/// `ClusterQuestion[words, table or its text]`
pub fn question(cx: &mut Cx, a: &[Expr]) -> R {
    let q = a[0].as_str().unwrap_or("");
    if q.len() > 1000 { return cx.refuse(No::Input, "This question is too long") }
    let t = if a[1].as_str().is_some() { cx.value(&Expr::call("SemanticImportString", vec![a[1].clone()]))? } else { a[1].clone() };
    let Some(table) = Table::of(&t) else { return cx.refuse(No::Input, "This text is no table with named columns") };
    cx.spend(effort(&[q.len(), table.columns.len(), 20]) + effort(&[table.rows, table.columns.len(), 40]))?;
    match plan(cx, q, &t, &table)? {
        Ok(e) => {
            if fold(q).contains("cluster") && e.head_name() == Some("KMeans") && !fold(q).contains("means") { unnamed(cx) }
            Ok(Out::Eval(e))
        }
        Err(t) => cx.refuse(No::Input, say!("{t}", t)),
    }
}
fn unnamed(cx: &mut Cx) {
    cx.note("No method was named, so this is k-means, which looks for round groups. DBSCAN finds groups of any shape, and HierarchicalClusters joins the nearest ones step by step; they may answer otherwise")
}
/// `GroupPoints[data, k]`: "cluster these numbers", with no method named.
pub fn groups(cx: &mut Cx, a: &[Expr]) -> R {
    unnamed(cx);
    Ok(Out::Eval(Expr::call("KMeans", a.to_vec())))
}
pub fn names_method(l: &str) -> bool {
    let w = format!(" {} ", fold(l).replace([',', '?', ':'], " "));
    l.len() < 300 && WHAT.iter().any(|m| w.contains(&format!(" {} ", m.0)))
}
/// Lines that look like a table.
pub fn looks(t: &str) -> bool {
    t.trim().lines().count() > 2 && t.trim().lines().take(3).all(|l| l.contains([',', '\t', ';', '|']) || l.split_whitespace().count() > 1)
}
/// A line with the name of a method above or below lines that look like a table.
pub fn pasted(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.len() > 5_000_000 || !t.contains('\n') { return None }
    let (first, rest) = t.split_once('\n')?;
    let (above, last) = t.rsplit_once('\n')?;
    let (q, rows) = if names_method(first) && looks(rest) { (first, rest) } else if names_method(last) && looks(above) { (last, above) } else { return None };
    Some(Expr::call("ClusterQuestion", vec![s(q.trim().trim_end_matches([':', '?', '.'])), s(rows.trim())]))
}
/// `ClusterPlot[result]`: the points in the colours of their groups.
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((_, b)), Some(label)) = (made(&a[0]), part(&a[0], "Labels")) else { return cx.refuse(No::Input, "This draws the answer of KMeans, HierarchicalClusters or DBSCAN") };
    let p = points(cx, &b[0])?;
    let label: Vec<i64> = (0..label.len()).filter_map(|k| label.at(k)?.as_i64()).collect();
    if label.len() != p.x.len() { return cx.refuse(No::Input, "The groups and the points do not belong together") }
    let group = list(label.iter().map(|g| s(if *g == 0 { "in no group".into() } else { format!("group {g}") })).collect());
    let col = |k: usize| Column::floats(&p.names[k], "", p.x.iter().map(|x| x[k]).collect());
    let ((c, y), line) = if p.wide() == 1 { ((vec![col(0), Column::of(cx, "group", &group)?], "group".to_string()), true) } else { ((vec![col(0), col(1), Column::of(cx, "group", &group)?], p.names[1].clone()), false) };
    if p.wide() > 2 { cx.note(say!("Only the first two of {n} columns are drawn. Groups may be apart in another one: ComponentPlot shows the two directions with the most spread", n = p.wide())) }
    if p.names.iter().any(|n| n == "group") { return cx.refuse(No::Unsupported, "A column is called group, as the groups are. Rename it") }
    let mut roles = vec![rule("x", s(p.names[0].clone())), rule("y", s(y))];
    if !line { roles.push(rule("colour", s("group"))) }
    let t = Table::new(c).expr(cx)?;
    Ok(Out::Done(Expr::call("Chart", vec![t, list(roles), list(vec![s("points")]), list(vec![])])))
}
/// `ClusterValue[result, name]`
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[1].as_str().unwrap_or("");
    if let Some(v) = part(&a[0], name).filter(|_| name != "Names") { return Ok(Out::Done(v.clone())) }
    let all: Vec<String> = a[0].args_of("Findings").and_then(|f| f.get(1)).map_or(vec![], |r| r.args().iter().filter_map(|r| r.args_of("Rule")?[0].as_str().map(String::from)).filter(|n| n != "Names").collect());
    cx.refuse(No::Input, say!("This result has no {name}. It has {all}", name, all = joined(&all)))
}
pub fn is_result(e: &Expr) -> bool {
    made(e).is_some_and(|m| crate::RESULTS.contains(&m.0))
}
/// The names of what is not offered, with those that are.
pub fn silent(cx: &mut Cx, _: &[Expr]) -> R {
    cx.refuse(No::Unsupported, "Quod does not choose a method for you without saying so. The ones that are here are asked for by name: KMeans, HierarchicalClusters and DBSCAN make groups; DecisionTree, RandomForest and NeighbourVote tell a class; PrincipalComponentAnalysis makes few columns of many; CrossValidation says how good they are")
}
/// Layers of neural networks.
pub fn layers(cx: &mut Cx, _: &[Expr]) -> R {
    cx.refuse(No::Unsupported, "Quod has no neural networks. What learns from a table here is DecisionTree, RandomForest and NeighbourVote, and CrossValidation tests them")
}
