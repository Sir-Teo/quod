//! What stands behind the edges of a graph: numbers for them, names, colours and places. Every one is used or refused, because a
//! picture without the label that somebody asked for looks like an answer.
use crate::net::{length, parts, rule, sign, Net};
use quod_area::{draw, layout, say, Say};
use quod_expr::Expr;
use quod_num::Rat;

/// The options of `Graph`, in the order of its signature.
pub const NAMES: &[&str] = &["EdgeWeight", "EdgeCapacity", "DirectedEdges", "VertexLabels", "EdgeLabels", "VertexStyle", "EdgeStyle", "VertexSize", "VertexShapeFunction", "GraphLayout", "VertexCoordinates", "GraphHighlight", "PlotLabel"];
type Text<T> = Result<T, Say>;

pub fn unset(v: &Expr) -> bool {
    v.is_sym("Automatic")
}
/// `Labeled[1 <-> 2, "road"]`, `Style[1 -> 2, Red]`
pub fn dressed_edge(p: &Expr) -> bool {
    matches!(p.head_name(), Some("Labeled" | "Style")) && p.args().first().is_some_and(|e| sign(e).is_some() || dressed_edge(e))
}
fn bare(e: &Expr, edge: bool, more: &mut Vec<(&'static str, Expr)>) -> Text<Expr> {
    let (label, style) = if edge { ("EdgeLabels", "EdgeStyle") } else { ("VertexLabels", "VertexStyle") };
    match (e.head_name(), e.args()) {
        (Some("Labeled"), [x, l]) => { let x = bare(x, edge, more)?; more.push((label, Expr::call("Rule", vec![x.clone(), l.clone()]))); Ok(x) }
        (Some("Style"), [x, s @ ..]) if !s.is_empty() => { let x = bare(x, edge, more)?; more.push((style, Expr::call("Rule", vec![x.clone(), Expr::call("Directive", s.to_vec())]))); Ok(x) }
        (Some("Labeled" | "Style"), _) => Err(say!("{e} has to name the vertex or the edge first and one label, or its styles, behind it", e)),
        _ => Ok(e.clone()),
    }
}
/// A graph with everything that was said about it.
pub fn dressed(more: &[Expr], pairs: &[Expr], given: &[Expr]) -> Text<Net> {
    let mut own = vec![];
    let more: Vec<Expr> = more.iter().map(|v| bare(v, false, &mut own)).collect::<Text<_>>()?;
    let mut list: Vec<Expr> = pairs.iter().map(|p| bare(p, true, &mut own)).collect::<Text<_>>()?;
    let mut rules: Vec<(&str, Expr)> = vec![];
    for r in given {
        let Some([n, v]) = r.args_of("Rule") else { return Err(say!("{r} is no option of a graph. An option is written VertexLabels -> \"Name\"", r)) };
        let Some(n) = NAMES.iter().find(|k| n.is_sym(k)) else { return Err(say!("A graph has no option {n}. Its options are {all}", n, all = NAMES.join(", "))) };
        if !unset(v) { rules.push((n, v.clone())) }
    }
    let take = |n: &str| rules.iter().find(|r| r.0 == n).map(|r| &r.1);
    match take("DirectedEdges") {
        None => {}
        Some(v) if v.is_sym("True") || v.is_sym("False") => {
            let to = if v.is_sym("True") { "Rule" } else { "TwoWayRule" };
            for p in &mut list {
                let Some((a, b, w, _)) = parts(p) else { continue };
                let e = Expr::call(to, vec![a.clone(), b.clone()]);
                *p = match w { Some(w) => Expr::list(vec![e, w.clone()]), None => e };
            }
        }
        Some(v) => return Err(say!("DirectedEdges is True or False, and not {v}", v)),
    }
    // A number for each edge, in the order in which the edges were written, or with their names
    let numbers = |name: &'static str, v: &Expr| -> Text<Vec<Option<Expr>>> {
        if !v.is_list() { return Err(say!("{name} needs a list with a number for each edge, and got {v}", name, v)) }
        if v.args().iter().any(|r| r.args_of("Rule").is_some()) {
            let mut all = vec![None; list.len()];
            for r in v.args() {
                let Some([k, w]) = r.args_of("Rule") else { return Err(say!("Write {name} as a list of numbers or as a list of edges with their numbers, and not mixed", name)) };
                let Some(at) = parts(k).and_then(|k| list.iter().position(|p| parts(p).is_some_and(|p| same(&p, &k)))) else { return Err(say!("{k} is no edge of this graph", k)) };
                all[at] = Some(w.clone());
            }
            return Ok(all);
        }
        if v.len() != list.len() { return Err(say!("{name} needs as many numbers as there are edges. There are {n} edges and {m} numbers", name, n = list.len(), m = v.len())) }
        Ok(v.args().iter().cloned().map(Some).collect())
    };
    let cap = match take("EdgeCapacity") { Some(v) => Some(numbers("EdgeCapacity", v)?), None => None };
    if let Some(v) = take("EdgeWeight") {
        let w = numbers("EdgeWeight", v)?;
        for (p, w) in list.iter_mut().zip(&w) {
            let Some((a, b, old, arrow)) = parts(p) else { continue };
            if old.is_some() { return Err("An edge has a number already, so EdgeWeight cannot give it another one".into()) }
            // An edge that is not named among the weights counts 1, as every edge does without one
            let w = w.clone().unwrap_or(Expr::from(1));
            *p = Expr::list(vec![Expr::call(if arrow { "Rule" } else { "TwoWayRule" }, vec![a.clone(), b.clone()]), w]);
        }
    }
    let mut g = Net::of(&more, &list)?;
    if let Some(cap) = cap {
        let mut all: Vec<Option<Rat>> = vec![None; g.e.len()];
        for (p, c) in list.iter().zip(cap) {
            let Some(c) = c else { return Err("EdgeCapacity needs a number for every edge: without one nobody knows how much it lets through".into()) };
            let Some(c) = length(&c).filter(|c| c.1.is_empty() && !c.0.is_neg()).map(|c| c.0) else { return Err(say!("What an edge lets through is a number from 0 on without a unit, and not {c}", c)) };
            let Some(k) = parts(p).and_then(|p| edge(&g, p.0, p.1)) else { continue };
            if all[k].as_ref().is_some_and(|o| *o != c) { return Err("An edge that is named twice has two different capacities".into()) }
            all[k] = Some(c);
        }
        g.cap = all.into_iter().map(|c| c.unwrap_or(Rat::zero())).collect();
    }
    // Places in the order in which the vertices were written, which is not the order in which they are kept
    let mut written: Vec<Expr> = vec![];
    for v in more.iter().chain(list.iter().filter_map(parts).flat_map(|p| [p.0, p.1])) {
        if !written.contains(v) { written.push(v.clone()) }
    }
    for (n, v) in rules.iter().map(|r| (r.0, r.1.clone())).filter(|r| !matches!(r.0, "EdgeWeight" | "EdgeCapacity" | "DirectedEdges")) {
        let v = if n == "VertexCoordinates" && v.is_list() && !v.args().iter().any(|r| r.args_of("Rule").is_some()) {
            if v.len() != written.len() { return Err(say!("VertexCoordinates needs a place {x, y} for each of the {n} vertices", n = written.len())) }
            Expr::list(written.iter().zip(v.args()).map(|(v, p)| Expr::call("Rule", vec![v.clone(), p.clone()])).collect())
        } else { v };
        g.look.push(rule(n, v));
    }
    for n in ["VertexLabels", "EdgeLabels", "VertexStyle", "EdgeStyle"] {
        let mine: Vec<Expr> = own.iter().filter(|o| o.0 == n).map(|o| o.1.clone()).collect();
        if mine.is_empty() { continue }
        if g.look.iter().any(|r| r.args()[0].is_sym(n)) { return Err(say!("{n} is given twice, as an option and around a vertex or an edge", n)) }
        g.look.push(rule(n, Expr::list(mine)));
    }
    Look::of(&g, &[])?;
    Ok(g)
}
type Parts<'e> = (&'e Expr, &'e Expr, Option<&'e Expr>, bool);
/// Are these the same edge? `{1, 2}` names an arrow as well, and 1 <-> 2 is 2 <-> 1.
fn same(p: &Parts, q: &Parts) -> bool {
    (p.0, p.1) == (q.0, q.1) || !p.3 && (p.0, p.1) == (q.1, q.0)
}
pub fn edge(g: &Net, a: &Expr, b: &Expr) -> Option<usize> {
    let at = |x: &Expr| g.v.iter().position(|v| v == x);
    let (a, b) = (at(a)?, at(b)?);
    g.e.iter().position(|e| *e == (a, b) || !g.arrows && *e == (b, a))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shape { Circle, Square, Diamond, Triangle }
#[derive(Clone, Copy)]
pub struct Line { pub colour: &'static str, pub width: f64, pub dashed: bool }
/// How the vertices are placed: the way, the vertex on top, and the side where that one stands.
pub struct Way { pub how: &'static str, pub root: Option<usize>, pub side: &'static str }
pub struct Look {
    /// The names of all vertices, `None` for the way that the picture has by itself.
    pub names: Option<Vec<Option<String>>>,
    pub edges: Option<Vec<Option<String>>>,
    pub fill: Vec<Option<&'static str>>,
    pub lines: Vec<Option<Line>>,
    /// A share of the shortest way between two vertices, or so many times the usual size if it is below 0.
    pub size: Vec<Option<f64>>,
    pub shape: Vec<Option<Shape>>,
    pub way: Way,
    pub at: Option<Vec<[f64; 2]>>,
    pub bold: Vec<Option<&'static str>>,
    pub wide: Vec<Option<&'static str>>,
    pub title: String,
}
fn each<T: Clone>(name: &'static str, n: usize, v: &Expr, at: &dyn Fn(&Expr) -> Option<usize>, read: &dyn Fn(&Expr) -> Text<Option<T>>) -> Text<Vec<Option<T>>> {
    let one = v.args_of("Rule").is_some_and(|r| r.len() == 2 && at(&r[0]).is_some());
    let list = if one { std::slice::from_ref(v) } else if v.is_list() && v.args().iter().any(|r| r.args_of("Rule").is_some()) { v.args() } else { return Ok(vec![read(v)?; n]) };
    let mut all = vec![None; n];
    for r in list {
        let Some([k, x]) = r.args_of("Rule") else { return Err(say!("{name} is one value for all or a list of rules, {a -> value}, and not both", name)) };
        let Some(k) = at(k) else { return Err(say!("{name} speaks about {k}, which this graph does not have", name, k)) };
        all[k] = read(x)?;
    }
    Ok(all)
}
/// What a label says. A name in quotes stands without them.
fn text(e: &Expr) -> Text<Option<String>> {
    match e.head_name() {
        _ if e.is_sym("None") => Ok(None),
        Some("Style" | "Placed" | "Framed" | "Tooltip" | "Graphics" | "Graph" | "Function") => Err(say!("A label of a graph is a text, a number or a formula here, and not {e}", e)),
        _ => Ok(Some(e.as_str().map_or_else(|| e.to_string(), str::to_string))),
    }
}
fn styles(e: &Expr) -> &[Expr] {
    if e.is_list() || e.head_name() == Some("Directive") { e.args() } else { std::slice::from_ref(e) }
}
fn colour(e: &Expr) -> Text<&'static str> {
    match layout::look(std::slice::from_ref(e)) { Ok(l) if !l.colour.is_empty() => Ok(l.colour), _ => Err(say!("{e} is no colour that a graph can have here. These are: Red, Green, Blue, Orange, Yellow, Purple, Pink, Cyan, Black, Gray and LightGray", e)) }
}
fn line(e: &Expr) -> Text<Option<Line>> {
    let mut l = Line { colour: "", width: 0.0, dashed: false };
    for s in styles(e) {
        let n = s.as_sym().map_or("", |s| s.name());
        match (n, s.head_name(), s.args()) {
            ("Thick", ..) => l.width = 3.0,
            ("Thin", ..) => l.width = 0.6,
            ("Dashed", ..) => l.dashed = true,
            (_, Some("AbsoluteThickness"), [w]) if draw::num(w).is_some_and(|w| w > 0.0 && w <= 20.0) => l.width = draw::num(w).unwrap_or(1.0),
            (_, Some("Thickness"), [w]) if draw::num(w).is_some_and(|w| w > 0.0 && w <= 0.05) => l.width = draw::num(w).unwrap_or(0.0) * 400.0,
            (_, Some("Opacity" | "Dashing" | "Thickness" | "AbsoluteThickness" | "Arrowheads"), _) => return Err(say!("{s} is not supported for an edge. What works is a colour, Thick, Thin, Dashed and AbsoluteThickness[2]", s)),
            _ => l.colour = colour(s)?,
        }
    }
    Ok(Some(l))
}
fn paint(e: &Expr) -> Text<Option<&'static str>> {
    match styles(e) { [c] => Ok(Some(colour(c)?)), _ => Err(say!("The style of a vertex is one colour, and not {e}", e)) }
}
fn big(e: &Expr) -> Text<Option<f64>> {
    let named = e.as_sym().and_then(|s| Some(match s.name() { "Tiny" => -0.4, "Small" => -0.65, "Medium" => -1.0, "Large" => -1.6, _ => return None }));
    match named.or(draw::num(e).filter(|x| *x > 0.0 && *x <= 1.0)) { Some(x) => Ok(Some(x)), None => Err(say!("The size of a vertex is Tiny, Small, Medium, Large or a number up to 1, a share of the way to its nearest neighbour, and not {e}", e)) }
}
fn shape(e: &Expr) -> Text<Option<Shape>> {
    match e.as_str() { Some("Circle" | "Point") => Ok(Some(Shape::Circle)), Some("Square" | "Rectangle") => Ok(Some(Shape::Square)), Some("Diamond") => Ok(Some(Shape::Diamond)), Some("Triangle") => Ok(Some(Shape::Triangle)), _ => Err(say!("The shape of a vertex is \"Circle\", \"Square\", \"Diamond\" or \"Triangle\", and not {e}", e)) }
}
/// The names of the Wolfram Language and the shorter ones that were here before.
const WAYS: &[(&str, &str)] = &[("Automatic", "Automatic"), ("Circle", "Circle"), ("Tree", "Tree"), ("Spring", "Spring"), ("Sides", "Sides"), ("CircularEmbedding", "Circle"), ("SpringEmbedding", "Spring"), ("SpringElectricalEmbedding", "Spring"), ("BipartiteEmbedding", "Sides"), ("LayeredEmbedding", "Tree"), ("TreeEmbedding", "Tree"), ("LayeredDigraphEmbedding", "Layers"), ("Layers", "Layers"), ("RadialEmbedding", "Rings"), ("Rings", "Rings"), ("StarEmbedding", "Star"), ("Star", "Star"), ("GridEmbedding", "Grid"), ("Grid", "Grid")];
pub fn way(e: &Expr, g: &Net) -> Text<Way> {
    let (first, more) = match e.args() { [f, r @ ..] if e.is_list() => (f, r), _ => (e, &[][..]) };
    let name = first.as_str().or(first.as_sym().map(|s| s.name())).unwrap_or("");
    let Some(how) = WAYS.iter().find(|w| w.0 == name).map(|w| w.1) else { return Err(say!("GraphLayout can be \"Automatic\", \"CircularEmbedding\", \"SpringEmbedding\", \"LayeredEmbedding\", \"LayeredDigraphEmbedding\", \"RadialEmbedding\", \"BipartiteEmbedding\", \"StarEmbedding\" or \"GridEmbedding\", and not {e}", e)) };
    let mut w = Way { how, root: None, side: "Top" };
    for r in more {
        match r.args_of("Rule").map(|r| (r[0].as_str().or(r[0].as_sym().map(|s| s.name())).unwrap_or(""), &r[1])) {
            Some(("RootVertex", v)) if matches!(how, "Tree" | "Rings" | "Star") => w.root = match g.v.iter().position(|x| x == v) { Some(k) => Some(k), None => return Err(say!("The graph has no vertex {v} that could stand on top", v)) },
            Some(("Orientation", v)) if matches!(how, "Tree" | "Layers") => w.side = match v.as_sym().map(|s| s.name()) { Some("Top") => "Top", Some("Bottom") => "Bottom", Some("Left") => "Left", Some("Right") => "Right", _ => return Err(say!("The root stands on the Top, Bottom, Left or Right, and not {v}", v)) },
            _ => return Err(say!("{r} does not belong to this way of placing. A tree has \"RootVertex\" -> a and \"Orientation\" -> Left", r)),
        }
    }
    Ok(w)
}
impl Look {
    /// What the graph says about itself, and what was said later goes before it.
    pub fn of(g: &Net, later: &[(&str, Expr)]) -> Text<Look> {
        let (n, m) = (g.v.len(), g.e.len());
        let mut l = Look { names: None, edges: None, fill: vec![None; n], lines: vec![None; m], size: vec![None; n], shape: vec![None; n], way: Way { how: "Automatic", root: None, side: "Top" }, at: None, bold: vec![None; n], wide: vec![None; m], title: String::new() };
        let own = g.look.iter().filter_map(|r| Some((r.args()[0].as_sym()?.name(), r.args()[1].clone()))).filter(|r| !later.iter().any(|x| x.0 == r.0));
        let vertex = |x: &Expr| g.v.iter().position(|v| v == x);
        let edge = |x: &Expr| parts(x).and_then(|p| edge(g, p.0, p.1));
        for (name, v) in own.collect::<Vec<_>>().into_iter().chain(later.iter().cloned()) {
            let named = v.as_str().or(v.as_sym().map(|s| s.name())).unwrap_or("");
            match name {
                "VertexLabels" => l.names = match named {
                    "Automatic" => None,
                    "Name" | "All" => Some(g.v.iter().map(text).collect::<Text<_>>()?),
                    "Index" => Some((1..=n).map(|k| Some(k.to_string())).collect()),
                    "None" => Some(vec![None; n]),
                    "VertexWeight" | "Tooltip" => return Err(say!("VertexLabels cannot be {v} here. What works is \"Name\", \"Index\", None and rules, {a -> \"start\"}", v)),
                    _ => Some(each("VertexLabels", n, &v, &vertex, &text)?),
                },
                "EdgeLabels" => {
                    let numbers = |w: &[Rat]| w.iter().map(|w| Some(Expr::rat(w.clone()).to_string())).collect::<Vec<_>>();
                    l.edges = match named {
                        "Automatic" => None,
                        "None" => Some(vec![None; m]),
                        "Name" | "All" => Some((0..m).map(|k| { let p = |x: usize| g.v[x].as_str().map_or_else(|| g.v[x].to_string(), str::to_string); Some(format!("{}{}{}", p(g.e[k].0), if g.arrows { "→" } else { "–" }, p(g.e[k].1))) }).collect()),
                        "Index" => Some((1..=m).map(|k| Some(k.to_string())).collect()),
                        "EdgeWeight" if g.w.is_empty() => return Err("These edges have no numbers that could be written beside them".into()),
                        "EdgeWeight" => Some(numbers(&g.w)),
                        "EdgeCapacity" if g.cap.is_empty() => return Err("These edges have no capacities that could be written beside them".into()),
                        "EdgeCapacity" => Some(numbers(&g.cap)),
                        _ => Some(each("EdgeLabels", m, &v, &edge, &text)?),
                    }
                }
                "VertexStyle" => l.fill = each("VertexStyle", n, &v, &vertex, &paint)?,
                "EdgeStyle" => l.lines = each("EdgeStyle", m, &v, &edge, &line)?,
                "VertexSize" => l.size = each("VertexSize", n, &v, &vertex, &big)?,
                "VertexShapeFunction" => l.shape = each("VertexShapeFunction", n, &v, &vertex, &shape)?,
                "GraphLayout" => l.way = way(&v, g)?,
                "VertexCoordinates" => {
                    let p = each("VertexCoordinates", n, &v, &vertex, &|p| match draw::point(p) { Some(p) => Ok(Some(p)), None => Err(say!("The place of a vertex is {x, y} with two numbers, and not {p}", p)) })?;
                    if p.iter().any(Option::is_none) { return Err("VertexCoordinates needs a place for every vertex".into()) }
                    l.at = Some(p.into_iter().flatten().collect());
                }
                "GraphHighlight" => shine(g, &v, "series2", &mut l)?,
                "PlotLabel" => l.title = text(&v)?.unwrap_or_default(),
                _ => return Err(say!("A graph has no option {n}. Its options are {all}", n = name, all = NAMES.join(", "))),
            }
        }
        Ok(l)
    }
}
/// Vertices, edges, whole graphs, lists of them, and `Style[..., Red]` around any.
fn shine(g: &Net, x: &Expr, colour_now: &'static str, l: &mut Look) -> Text<()> {
    let edge = parts(x).and_then(|p| edge(g, p.0, p.1));
    if let Some(k) = g.v.iter().position(|v| v == x) {
        l.bold[k] = Some(colour_now);
    } else if let Some(k) = edge.filter(|_| !x.is_list() || !x.args().iter().all(|v| g.v.contains(v))) {
        l.wide[k] = Some(colour_now);
    } else if let Some(h) = x.as_leaf::<Net>() {
        for v in &h.v { shine(g, v, colour_now, l)? }
        for &(a, b) in &h.e { shine(g, &Expr::call(if h.arrows { "Rule" } else { "TwoWayRule" }, vec![h.v[a].clone(), h.v[b].clone()]), colour_now, l)? }
    } else if let Some([y, s]) = x.args_of("Style") {
        shine(g, y, colour(s)?, l)?;
    } else if x.is_list() {
        for y in x.args() { shine(g, y, colour_now, l)? }
    } else {
        return Err(say!("{x} is neither a vertex nor an edge of this graph", x));
    }
    Ok(())
}
