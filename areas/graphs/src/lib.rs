//! Graphs: a value of its own, algorithms, a picture.
#![forbid(unsafe_code)]
use quod_area::{draw::Picture, Area, Basis::{Exact, Machine}, Cx, Entry, No, Out, Say, Stored, R, say};
use quod_expr::{Expr, Leaf};

pub const AREA: Area = Area::new("graphs", "Graphs and networks", &[
    Entry::stored::<Net>("Graph", "a graph").read(typed).short(|e| match e.args() { [v, e] => format!("a graph with {} vertices and {} edges", v.len(), e.len()), _ => "a graph".into() })
        .samples(&[("1-2, 2-3, 3-1, 3-4", "Graph[{{1,2},{2,3},{3,1},{3,4}}]"), ("a-b, c-d", "Graph[{{a,b},{c,d}}]"), ("1-2, 2-3", "Graph[{{1,2},{2,3}}]"), ("5-6, 6-7, 7-8, 8-9, 9-5, 5-7", "Graph[{{5,6},{6,7},{7,8},{8,9},{9,5},{5,7}}]")])
        .cards(&[("Picture", "GraphPlot[#]"), ("Vertices", "VertexCount[#]"), ("Edges", "EdgeCount[#]"), ("Average degree", "AverageDegree[#]"), ("In one piece", "ConnectedQ[#]"), ("Diameter", "GraphDiameter[#]")]),
    Entry::kind("Vertex", "a vertex", |e| e.is_atom()).read(vertex).samples(&[("1", "1"), ("2", "2")]),
    Entry::run("Graph[edges: List, more: List = {}] -> Graph", "a graph from pairs of vertices, or from vertices and pairs", Exact, graph).cite("definition").examples(&[("Graph[{{2,1},{1,2}}]", "Graph[{1,2},{{1,2}}]"), ("Graph[{{1,2,3}}]", "refused an edge")]),
    Entry::means("CompleteGraph[n: Integer] -> Graph", "every vertex joined to every other", "Graph[Range[n], Subsets[Range[n], {2}]]").valid(&["n >= 1"]).ask(&["complete graph (with|on) {n} (vertices|nodes|points)"]).laws(&["EdgeCount[CompleteGraph[Mod[n, 7] + 1]] == (Mod[n, 7] + 1) Mod[n, 7]/2"]).examples(&[("CompleteGraph[2]", "Graph[{1,2},{{1,2}}]"), ("EdgeCount[CompleteGraph[5]]", "10"), ("CompleteGraph[-2]", "refused only where n >= 1")]),
    Entry::means("VertexList[g: Graph] -> List", "the vertices", "Part[g, 1]").examples(&[("VertexList[Graph[{{b,a}}]]", "{a,b}")]),
    Entry::means("VertexCount[g: Graph] -> Integer", "how many vertices there are", "Length[Part[g, 1]]").ask(&["number of (vertices|nodes) (in|of) {g}"]).examples(&[("VertexCount[Graph[{{1,2}}]]", "2")]),
    Entry::means("EdgeCount[g: Graph] -> Integer", "how many edges there are", "Length[Part[g, 2]]").ask(&["number of edges (in|of) {g}"]).examples(&[("EdgeCount[Graph[{{1,2}}]]", "1")]),
    Entry::means("AverageDegree[g: Graph] -> Number", "edges at a vertex, on average", "2 EdgeCount[g]/VertexCount[g]").ask(&["average degree of {g}"]).examples(&[("average degree of 1-2, 2-3", "4/3")]),
    Entry::run("VertexDegree[g: Graph, v: Vertex] -> Integer", "how many edges end at a vertex", Exact, degree).ask(&["(degree|valency) of (vertex|node) {v} in {g}"])
        .laws(&["Total[Map[Function[w, VertexDegree[g, w]], VertexList[g]]] == 2 EdgeCount[g]"]).examples(&[("degree of node 3 in 1-2, 2-3, 3-1, 3-4", "3")]),
    Entry::run("FindShortestPath[g: Graph, from: Vertex, to: Vertex] -> List", "a path with the fewest edges, {} if there is none", Exact, path).ask(&["shortest (path|route|way) & from {from} to {to} & in {g}", "how to get from {from} to {to} in {g}"])
        .laws(&["Length[FindShortestPath[g, from, to]] == Length[FindShortestPath[g, to, from]]"]).cite("breadth-first search").examples(&[("shortest path from 1 to 4 in 1-2, 2-3, 3-1, 3-4", "{1,3,4}"), ("in a-b, b-c the shortest route from a to c", "{a,b,c}"), ("FindShortestPath[Graph[{{1,2}}], 1, 9]", "refused no vertex 9"), ("FindShortestPath[5, 1, 2]", "refused needs a graph")]),
    Entry::run("ConnectedQ[g: Graph] -> Truth", "is there a way from every vertex to every other?", Exact, |cx, a| { let g = cx.stored(&a[0])?; Ok(Out::Done(Expr::bool(far(cx, g, 0)?.iter().all(Option::is_some)))) }).ask(&["is {g} connected"])
        .laws(&["!ConnectedQ[g] || EdgeCount[g] >= VertexCount[g] - 1"]).examples(&[("is a-b, c-d connected", "False")]),
    Entry::run("GraphDiameter[g: Graph] -> Any", "the longest of all shortest paths", Exact, diameter).ask(&["diameter of {g}"]).laws(&["GraphDiameter[g] <= VertexCount[g] - 1 || !ConnectedQ[g]"]).examples(&[("diameter of the complete graph with 6 vertices", "1"), ("GraphDiameter[Graph[{{a,b},{c,d}}]]", "Infinity")]),
    Entry::run("GraphPlot[g: Graph, Radius -> Number = 80] -> Drawing", "a picture of a graph with its vertices on a circle", Machine, plot).ask(&["(draw|plot) {g}"]).examples(&[("GraphPlot[Graph[{{1,2}}]]", "Drawing[{{\"line\", {{0., 80.}, {0., -80.}}, \"dim\", 1.}, {\"disc\", {0., 80.}, 9., \"ground\"}, {\"circle\", {0., 80.}, 9., \"ink\", 1.}, {\"text\", {0., 80.}, \"1\", \"ink\", 0}, {\"disc\", {0., -80.}, 9., \"ground\"}, {\"circle\", {0., -80.}, 9., \"ink\", 1.}, {\"text\", {0., -80.}, \"2\", \"ink\", 0}}, {\"range\" -> {{-100., 100.}, {-100., 100.}}, \"say\" -> Say[\"{v} vertices on a circle and {e} edges between them\", {\"v\" -> 2, \"e\" -> 1}]}, {}]"), ("GraphPlot[Graph[{{1,2}}], Radius -> 80] === GraphPlot[Graph[{{1,2}}]]", "True"), ("GraphPlot[Graph[{{1,2}}], Radius -> 40] === GraphPlot[Graph[{{1,2}}]]", "False")]),
    Entry::planned("ChromaticNumber[g: Graph] -> Integer", "the fewest colours so that no edge joins two of the same").ask(&["chromatic number of {g}"]),
]).languages(&[("de", include_str!("graphs.de.tsv"))]);
/// Vertices in canonical order, edges as places in that order.
pub struct Net {
    v: Vec<Expr>,
    e: Vec<(usize, usize)>,
}
impl Leaf for Net {
    fn to_expr(&self) -> Expr {
        let e = self.e.iter().map(|e| Expr::list(vec![self.v[e.0].clone(), self.v[e.1].clone()])).collect();
        Expr::call("Graph", vec![Expr::list(self.v.clone()), Expr::list(e)])
    }
}
impl Stored for Net {
    fn from_expr(e: &Expr) -> Option<Net> {
        match e.args() { [v, e] => net(v, e).ok(), _ => None }
    }
}
fn graph(cx: &mut Cx, a: &[Expr]) -> R {
    let (more, pairs) = if a[1].is_empty() && a[0].args().iter().all(Expr::is_list) { (&a[1], &a[0]) } else { (&a[0], &a[1]) };
    cx.spend(100 * (more.len() + pairs.len()) as u64)?;
    net(more, pairs).map_or_else(|m| cx.refuse(No::Input, m), |n| Ok(Out::Done(Expr::leaf(n))))
}
fn net(more: &Expr, pairs: &Expr) -> Result<Net, Say> {
    let mut v = more.args().to_vec();
    for p in pairs.args() {
        if p.len() != 2 || !p.is_list() {
            return Err(say!("{p} is not an edge: an edge is a list of its two vertices", p));
        }
        v.extend(p.args().iter().cloned());
    }
    v.sort_by(quod_expr::cmp);
    v.dedup();
    let at = |x: &Expr| v.binary_search_by(|y| quod_expr::cmp(y, x)).unwrap_or(0);
    let mut e: Vec<_> = pairs.args().iter().map(|p| (at(&p.args()[0]), at(&p.args()[1]))).map(|(a, b)| (a.min(b), a.max(b))).collect();
    e.sort();
    e.dedup();
    Ok(Net { v, e })
}
/// Distance and previous vertex on the way from `s`.
fn far(cx: &Cx, g: &Net, s: usize) -> R<Vec<Option<(usize, usize)>>> {
    cx.spend(4 * (g.v.len() + g.e.len()) as u64)?;
    let mut next = vec![vec![]; g.v.len()];
    g.e.iter().for_each(|&(a, b)| { next[a].push(b); next[b].push(a); });
    let mut d = vec![None; g.v.len()];
    if s < d.len() {
        d[s] = Some((0, s));
    }
    let mut todo = std::collections::VecDeque::from([s]);
    while let Some((x, n)) = todo.pop_front().and_then(|x| Some((x, d.get(x).copied()??.0))) {
        for &y in &next[x] {
            if d[y].is_none() {
                d[y] = Some((n + 1, x));
                todo.push_back(y);
            }
        }
    }
    Ok(d)
}
fn find(cx: &Cx, g: &Net, v: &Expr) -> R<usize> {
    g.v.iter().position(|x| x == v).map_or_else(|| cx.refuse(No::Input, say!("The graph has no vertex {v}", v)), Ok)
}
fn degree(cx: &mut Cx, a: &[Expr]) -> R {
    let g: &Net = cx.stored(&a[0])?;
    let k = find(cx, g, &a[1])?;
    cx.spend(g.e.len() as u64)?;
    Ok(Out::Done(Expr::from(g.e.iter().map(|e| (e.0 == k) as i64 + (e.1 == k) as i64).sum::<i64>())))
}
fn path(cx: &mut Cx, a: &[Expr]) -> R {
    let g: &Net = cx.stored(&a[0])?;
    let (s, t) = (find(cx, g, &a[1])?, find(cx, g, &a[2])?);
    let d = far(cx, g, t)?;
    let mut v = vec![];
    let mut at = d[s].map(|_| s);
    while let Some(x) = at {
        v.push(g.v[x].clone());
        at = if x == t { None } else { d[x].map(|p| p.1) };
    }
    Ok(Out::Done(Expr::list(v)))
}
fn diameter(cx: &mut Cx, a: &[Expr]) -> R {
    let g: &Net = cx.stored(&a[0])?;
    let mut most = 0;
    for s in 0..g.v.len() {
        for x in far(cx, g, s)? {
            let Some((n, _)) = x else { return Ok(Out::Done(Expr::sym("Infinity"))) };
            most = most.max(n);
        }
    }
    Ok(Out::Done(Expr::from(most as i64)))
}
fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let g: &Net = cx.stored(&a[0])?;
    cx.spend(100 * (g.v.len() + g.e.len()) as u64)?;
    let r = a[1].as_rat().map(|r| r.to_f64()).filter(|r| (1.0..=100.0).contains(r));
    let Some(r) = r else { return cx.refuse(No::Input, "The radius of the picture has to be between 1 and 100") };
    let p = |k: usize| { let t = std::f64::consts::TAU * k as f64 / g.v.len() as f64; [r * t.sin(), r * t.cos()] };
    let mut s = Picture::new([-100.0, 100.0], [-100.0, 100.0]);
    s = g.e.iter().fold(s, |s, e| s.line([p(e.0), p(e.1)], "dim", 1.0));
    s = g.v.iter().enumerate().fold(s, |s, (k, v)| s.disc(p(k), 9.0, "ground").circle(p(k), 9.0, "ink", 1.0).text(p(k), v.to_string(), "ink", 0));
    Ok(Out::Done(s.say(say!("{v} vertices on a circle and {e} edges between them", v = g.v.len(), e = g.e.len())).done()))
}
/// `1-2, 2-3` or `a-b, b-c`
fn typed(t: &str) -> Option<Expr> {
    // x-3 is a difference, and iodine-131 a substance: one edge alone is no graph that somebody would type
    if !t.contains(',') {
        return None;
    }
    let pair = |p: &str| p.trim().split_once('-').and_then(|(a, b)| Some(Expr::list(vec![vertex(a)?, vertex(b)?])));
    Some(Expr::call("Graph", vec![Expr::list(t.split(',').map(pair).collect::<Option<_>>()?)]))
}
fn vertex(t: &str) -> Option<Expr> {
    let ok = !t.is_empty() && t.chars().all(char::is_alphanumeric) && (t.chars().all(|c| c.is_ascii_digit()) || t.starts_with(char::is_alphabetic));
    if !ok { None } else if t.starts_with(|c: char| c.is_ascii_digit()) { quod_expr::parse(t).ok() } else { Some(Expr::sym(t)) }
}
