//! The picture of a graph. Every vertex can be pulled; the same graph is always drawn in the same way.
use crate::{net::*, paths, sets};
use quod_area::draw::{Picture, Way};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

type P = [f64; 2];
pub fn is_layout(t: &str) -> bool {
    ["Automatic", "Circle", "Tree", "Spring", "Sides"].contains(&t)
}
fn ring(n: usize) -> Vec<P> {
    (0..n).map(|k| std::f64::consts::TAU * k as f64 / n as f64).map(|t| [t.sin(), t.cos()]).collect()
}
/// From the root downwards; a vertex stands over the middle of those below it.
fn tree(g: &Net) -> Vec<P> {
    let next = g.next(true);
    let steps = |s: usize| Net::steps(&next, s).into_iter().flatten().max().unwrap_or(0);
    let into = |k: usize| g.e.iter().any(|e| e.1 == k);
    let root = if g.arrows { (0..g.v.len()).find(|k| !into(*k)) } else { None }.or_else(|| (0..g.v.len()).min_by_key(|k| steps(*k))).unwrap_or(0);
    let depth = Net::steps(&next, root);
    let mut p = vec![[0.0, 0.0]; g.v.len()];
    // Each vertex first on the way down, and once more when all below it are placed
    let (mut todo, mut leaves) = (vec![(root, false)], 0.0);
    while let Some((x, after)) = todo.pop() {
        let below: Vec<usize> = next[x].iter().map(|y| y.0).filter(|y| depth[*y] > depth[x]).collect();
        let d = depth[x].unwrap_or(0) as f64;
        if below.is_empty() {
            p[x] = [leaves, -d];
            leaves += 1.0;
        } else if after {
            p[x] = [below.iter().map(|y| p[*y][0]).sum::<f64>() / below.len() as f64, -d];
        } else {
            todo.push((x, true));
            todo.extend(below.iter().rev().map(|y| (*y, false)));
        }
    }
    p
}
/// As far apart as the number of steps between them, as well as that can be: each vertex moves to where its distances to
/// all others say on average.
fn spring(cx: &Cx, g: &Net) -> R<Vec<P>> {
    let n = g.v.len();
    let next = g.next(true);
    cx.spend(g.cost() * n as u64)?;
    let d: Vec<Vec<f64>> = (0..n).map(|s| Net::steps(&next, s).into_iter().map(|d| d.map_or(1.0 + (n as f64).sqrt(), |d| d as f64)).collect()).collect();
    let mut p: Vec<P> = ring(n).into_iter().map(|p| p.map(|x| x * (n as f64).sqrt())).collect();
    let rounds = cx.fine(200);
    cx.spend((n * n * rounds / 4) as u64)?;
    for _ in 0..rounds {
        for i in 0..n {
            let (mut to, mut all) = ([0.0, 0.0], 0.0);
            for j in (0..n).filter(|j| *j != i) {
                let off = [p[i][0] - p[j][0], p[i][1] - p[j][1]];
                let (l, w) = (off[0].hypot(off[1]).max(1e-6), 1.0 / (d[i][j] * d[i][j]));
                (0..2).for_each(|k| to[k] += w * (p[j][k] + d[i][j] * off[k] / l));
                all += w;
            }
            if all > 0.0 {
                p[i] = to.map(|x| x / all);
            }
        }
    }
    Ok(p)
}
fn columns(side: &[usize]) -> Vec<P> {
    let many = [0, 1].map(|s| side.iter().filter(|x| **x == s).count() as f64);
    let mut at = [0.0, 0.0];
    side.iter().map(|&s| { let y = (many[s] - 1.0) / 2.0 - at[s]; at[s] += 1.0; [s as f64 * many[0].max(many[1]).max(2.0) * 0.7, y] }).collect()
}
fn placed(cx: &Cx, g: &Net, how: &str) -> R<Vec<P>> {
    let n = g.v.len();
    let sides = sets::sides(g).ok();
    let full = g.e.len() == n * n.saturating_sub(1) / 2;
    let split = sides.as_ref().is_some_and(|s| { let one = s.iter().filter(|x| **x == 0).count(); one > 1 && n - one > 1 && g.e.len() == one * (n - one) && n > 4 });
    Ok(match (how, sides) {
        ("Circle", _) => ring(n),
        ("Tree", _) if paths::is_tree(g) => tree(g),
        ("Tree", _) => return cx.refuse(No::Input, "This graph is no tree: a tree is in one piece and has no ring"),
        ("Sides", Some(s)) => columns(&s),
        ("Sides", None) => return cx.refuse(No::Input, "This graph has a ring with an odd number of edges, so it does not have two sides"),
        ("Automatic", _) if full || n > 200 => ring(n),
        ("Automatic", Some(s)) if split => columns(&s),
        ("Automatic", _) if paths::is_tree(g) && n > 3 => tree(g),
        _ if n > 200 => return cx.refuse(No::Unsupported, "This way of placing is for up to 200 vertices"),
        _ => spring(cx, g)?,
    })
}
/// Into the middle of the picture, `r` to each side.
fn fitted(mut p: Vec<P>, r: f64) -> Vec<P> {
    let ends = |k: usize| p.iter().fold((f64::MAX, f64::MIN), |e, p| (e.0.min(p[k]), e.1.max(p[k])));
    let e = [ends(0), ends(1)];
    let long = (e[0].1 - e[0].0).max(e[1].1 - e[1].0).max(1e-9);
    p.iter_mut().for_each(|p| (0..2).for_each(|k| p[k] = (p[k] - (e[k].0 + e[k].1) / 2.0) * 2.0 * r / long));
    p
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let n = g.v.len();
    if n == 0 {
        return cx.refuse(No::Input, "This graph has no vertices, so there is nothing to draw");
    }
    if n > 500 || g.e.len() > 3000 {
        return cx.refuse(No::Unsupported, "A picture is made of up to 500 vertices and 3000 edges");
    }
    cx.spend(100 * g.cost())?;
    let Some(r) = a[1].as_rat().map(|r| r.to_f64()).filter(|r| (1.0..=100.0).contains(r)) else { return cx.refuse(No::Input, "The radius of the picture has to be between 1 and 100") };
    let how = a[2].as_str().or(a[2].as_sym().map(|s| s.name())).filter(|t| is_layout(t));
    let Some(how) = how else { return cx.refuse(No::Input, "GraphLayout can be \"Automatic\", \"Circle\", \"Tree\", \"Spring\" or \"Sides\"") };
    let own = &a[3];
    let p: Vec<P> = if own.is_empty() {
        fitted(placed(cx, g, how)?, r)
    } else {
        match quod_area::draw::points(own).filter(|l| l.len() == n) {
            Some(l) => l.into_iter().map(|p| p.map(|x| x.clamp(-100.0, 100.0))).collect(),
            None => return cx.refuse(No::Input, say!("VertexCoordinates needs a place {x, y} for each of the {n} vertices, with numbers from -100 to 100", n)),
        }
    };
    // What is to stand out: vertices, of which neighbours in the list are taken as a way, or edges
    let (mut bold, mut wide) = (vec![false; n], vec![false; g.e.len()]);
    let mut before = None;
    for x in a[4].args() {
        if let Some(k) = g.v.iter().position(|v| v == x) {
            if let Some(j) = before {
                (0..wide.len()).filter(|e| g.e[*e] == (j, k) || !g.arrows && g.e[*e] == (k, j)).for_each(|e| wide[e] = true);
            }
            bold[k] = true;
            before = Some(k);
        } else {
            let ends = x.args_of("Rule").map(|r| (&r[0], &r[1])).or_else(|| Some((x.args().first()?, x.args().get(1)?))).map(|(p, q)| if let Some([p, q]) = p.args_of("Rule") { (p, q) } else { (p, q) });
            let at = |x: &Expr| g.v.iter().position(|v| v == x);
            match ends.and_then(|(p, q)| Some((at(p)?, at(q)?))).and_then(|(p, q)| (0..wide.len()).find(|e| g.e[*e] == (p, q) || !g.arrows && g.e[*e] == (q, p))) {
                Some(e) => wide[e] = true,
                None => return cx.refuse(No::Input, say!("{x} is neither a vertex nor an edge of this graph", x)),
            }
        }
    }
    let mut tint = vec![None; n];
    for x in a[5].args() {
        match x.args_of("Rule").and_then(|r| Some((g.v.iter().position(|v| *v == r[0])?, r[1].as_i64().filter(|k| (1..=99).contains(k))?))) {
            Some((k, c)) => tint[k] = Some(c as usize),
            None => return cx.refuse(No::Input, "VertexColors needs a number from 1 on for a vertex, as in {a -> 1, b -> 2}"),
        }
    }
    let label: Vec<String> = g.v.iter().map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string)).collect();
    // Short names stand in their vertex, long ones over it
    let inside = n <= 60 && label.iter().all(|t| t.chars().count() < 4);
    let size = if !inside { 3.0 } else if n <= 20 { 9.0 } else { 6.0 };
    let mut s = Picture::new([-112.0, 112.0], [-112.0, 112.0]);
    for order in [false, true] {
        for (k, &(x, y)) in g.e.iter().enumerate().filter(|e| wide[e.0] == order) {
            let (colour, width) = if order { ("series2", 3.5) } else { ("dim", 1.0) };
            if x == y {
                s = s.circle([p[x][0], p[x][1] + size + 4.0], 6.0, colour, width);
                continue;
            }
            s = s.line([p[x], p[y]], colour, width);
            let (d, l) = { let d = [p[y][0] - p[x][0], p[y][1] - p[x][1]]; (d, d[0].hypot(d[1]).max(1e-9)) };
            let u = [d[0] / l, d[1] / l];
            if g.arrows {
                // The tip touches the vertex
                let at = |back: f64, side: f64| [p[y][0] - u[0] * back - u[1] * side, p[y][1] - u[1] * back + u[0] * side];
                s = s.area([at(size, 0.0), at(size + 7.0, 3.0), at(size + 7.0, -3.0)], if order { "series2" } else { "ink" });
            }
            if let Some(w) = g.w.get(k).filter(|_| g.e.len() <= 60) {
                // On the left hand of the edge as it goes to the right, a little off its middle where arrows go there and back
                let up = if u[0] < 0.0 { [u[1], -u[0]] } else { [-u[1], u[0]] };
                let part = if g.arrows { 0.42 } else { 0.5 };
                s = s.text([p[x][0] + d[0] * part + 6.0 * up[0], p[x][1] + d[1] * part + 6.0 * up[1] - 2.5], Expr::rat(w.clone()).to_string(), "ink", 0);
            }
        }
    }
    for k in 0..n {
        let fill = match tint[k] { Some(c @ 1..=4) => ["tint1", "tint2", "tint3", "tint4"][c - 1], _ => "ground" };
        let edge = match tint[k] { Some(c @ 5..=8) => ["series5", "series6", "series7", "series8"][c - 5], _ if bold[k] => "series2", _ => "ink" };
        let width = if bold[k] || tint[k].is_some_and(|c| c > 4) { 3.0 } else { 1.0 };
        s = s.disc(p[k], size, if inside || tint[k].is_some() { fill } else { "ink" }).circle(p[k], size, edge, width);
        s = if inside { s.text([p[k][0], p[k][1] - 2.5], &*label[k], "ink", 0) } else if n <= 60 { s.text([p[k][0], p[k][1] + 5.5], &*label[k], "ink", if p[k][0] > 70.0 { -1 } else if p[k][0] < -70.0 { 1 } else { 0 }) } else { s };
    }
    if n <= 24 {
        let list = Expr::list(p.iter().map(|p| Expr::list(p.map(|x| Expr::from(x.round() as i64)).to_vec())).collect());
        for k in 0..n {
            let moved = Expr::list(list.args().iter().enumerate().map(|(j, q)| if j == k { Expr::list(vec![Expr::sym("x"), Expr::sym("y")]) } else { q.clone() }).collect());
            let rest = [("GraphLayout", &a[2]), ("Highlight", &a[4]), ("VertexColors", &a[5])].map(|(n, e)| (n, e.clone()));
            let all: Vec<(&str, Expr)> = [("#", a[0].clone()), ("VertexCoordinates", moved)].into_iter().chain(rest).collect();
            s = s.handle(p[k], Way::Plane([[-100.0, 100.0]; 2]), &["x", "y"], &all).bare(say!("Vertex {v}", v = g.v[k]), Some([5, 1]));
        }
    }
    let unit = if g.unit.is_empty() { String::new() } else { format!(". The numbers are {}", g.unit) };
    Ok(Out::Done(s.say(say!("A graph with {v} vertices and {e} edges{unit}", v = n, e = g.e.len(), unit)).done()))
}
