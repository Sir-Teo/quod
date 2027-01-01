//! The picture of a graph. Every vertex can be pulled; the same graph is always drawn in the same way.
use crate::{net::*, options::{self, Look, Shape}, paths, sets};
use quod_area::draw::{Picture, Way};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

type P = [f64; 2];
fn ring(n: usize) -> Vec<P> {
    (0..n).map(|k| std::f64::consts::TAU * k as f64 / n as f64).map(|t| [t.sin(), t.cos()]).collect()
}
/// From the root downwards; a vertex stands over the middle of those below it.
fn tree(g: &Net, root: Option<usize>) -> Vec<P> {
    let next = g.next(true);
    let steps = |s: usize| Net::steps(&next, s).into_iter().flatten().max().unwrap_or(0);
    let into = |k: usize| g.e.iter().any(|e| e.1 == k);
    let root = root.or_else(|| if g.arrows { (0..g.v.len()).find(|k| !into(*k)) } else { None }).or_else(|| (0..g.v.len()).min_by_key(|k| steps(*k))).unwrap_or(0);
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
/// Layers from top to bottom, so that every arrow goes down: a vertex stands one layer below the lowest of those that lead to
/// it. Arrows that close a ring go up. In each layer the order is the one with few crossings, and a long edge bends in the
/// layers between, so that it does not run through a vertex. The second list has these bends.
fn layers(cx: &Cx, g: &Net) -> R<(Vec<P>, Vec<Vec<P>>)> {
    let n = g.v.len();
    cx.spend(200 * g.cost())?;
    let next = g.next(!g.arrows);
    // Which edges go against the order in which a search leaves the vertices
    let (mut state, mut turned) = (vec![0u8; n], vec![false; g.e.len()]);
    let mut starts: Vec<usize> = (0..n).filter(|k| !g.e.iter().any(|e| e.1 == *k && e.0 != *k)).chain(0..n).collect();
    starts.dedup();
    let mut order = vec![];
    for s in starts {
        if state[s] != 0 { continue }
        state[s] = 1;
        let mut walk = vec![(s, 0)];
        while let Some((x, k)) = walk.pop() {
            let Some(&(y, e)) = next[x].get(k) else { state[x] = 2; order.push(x); continue };
            walk.push((x, k + 1));
            if g.arrows && state[y] == 1 { turned[e] = true }
            if state[y] == 0 { state[y] = 1; walk.push((y, 0)) }
        }
    }
    order.reverse();
    let mut place = vec![0; n];
    order.iter().enumerate().for_each(|(k, x)| place[*x] = k);
    let down = |k: usize| { let (a, b) = g.e[k]; if turned[k] || !g.arrows && place[a] > place[b] { (b, a) } else { (a, b) } };
    let mut deep = vec![0usize; n];
    for &x in &order {
        for k in (0..g.e.len()).filter(|k| down(*k).0 == x && g.e[*k].0 != g.e[*k].1) { let y = down(k).1; deep[y] = deep[y].max(deep[x] + 1) }
    }
    // Points of long edges stand in the layers as vertices do
    let mut level = deep.clone();
    let mut links: Vec<(usize, usize)> = vec![];
    let mut bends: Vec<Vec<usize>> = vec![vec![]; g.e.len()];
    for k in 0..g.e.len() {
        let (a, b) = down(k);
        if a == b { continue }
        let mut last = a;
        for d in deep[a] + 1..deep[b] {
            if level.len() > 2000 { return cx.refuse(No::Unsupported, "This graph has too many long edges for a picture in layers") }
            level.push(d);
            bends[k].push(level.len() - 1);
            links.push((last, level.len() - 1));
            last = level.len() - 1;
        }
        links.push((last, b));
        if turned[k] { bends[k].reverse() }
    }
    let high = level.iter().max().map_or(0, |d| d + 1);
    let mut rows: Vec<Vec<usize>> = (0..high).map(|d| (0..level.len()).filter(|x| level[*x] == d).collect()).collect();
    cx.spend((60 * (links.len() + level.len())) as u64 * 20)?;
    let mut at = vec![0.0; level.len()];
    let set = |rows: &[Vec<usize>], at: &mut Vec<f64>| rows.iter().for_each(|r| r.iter().enumerate().for_each(|(k, x)| at[*x] = k as f64 - (r.len() as f64 - 1.0) / 2.0));
    set(&rows, &mut at);
    let mean = |x: usize, at: &[f64], up: Option<bool>| { let l: Vec<f64> = links.iter().filter_map(|&(a, b)| if b == x && up != Some(false) { Some(at[a]) } else if a == x && up != Some(true) { Some(at[b]) } else { None }).collect(); if l.is_empty() { at[x] } else { l.iter().sum::<f64>() / l.len() as f64 } };
    let crossings = |at: &[f64]| links.iter().enumerate().map(|(k, p)| links[..k].iter().filter(|q| level[p.0] == level[q.0] && (at[p.0] - at[q.0]) * (at[p.1] - at[q.1]) < 0.0).count()).sum::<usize>();
    let small = links.len() <= 400;
    let mut best = (if small { crossings(&at) } else { 0 }, rows.clone());
    for round in 0..12 {
        for d in 0..high {
            let d = if round % 2 == 0 { d } else { high - 1 - d };
            let to: Vec<f64> = rows[d].iter().map(|x| mean(*x, &at, Some(round % 2 == 0))).collect();
            let mut o: Vec<usize> = (0..to.len()).collect();
            o.sort_by(|a, b| to[*a].total_cmp(&to[*b]));
            rows[d] = o.into_iter().map(|k| rows[d][k]).collect();
            let r = &rows[d];
            r.iter().enumerate().for_each(|(k, x)| at[*x] = k as f64 - (r.len() as f64 - 1.0) / 2.0);
        }
        let c = if small { crossings(&at) } else { 0 };
        if c < best.0 || !small { best = (c, rows.clone()) }
    }
    rows = best.1;
    set(&rows, &mut at);
    // Towards the middle of the neighbours, with one step between two at least
    for _ in 0..30 {
        for r in &rows {
            let to: Vec<f64> = r.iter().map(|x| 0.5 * at[*x] + 0.5 * mean(*x, &at, None)).collect();
            let (mut left, mut right) = (to.clone(), to.clone());
            for k in 1..r.len() { left[k] = left[k].max(left[k - 1] + 1.0) }
            for k in (1..r.len()).rev() { right[k - 1] = right[k - 1].min(right[k] - 1.0) }
            r.iter().enumerate().for_each(|(k, x)| at[*x] = (left[k] + right[k]) / 2.0);
        }
    }
    let p = |x: usize| [at[x], -(level[x] as f64)];
    Ok(((0..n).map(p).collect(), bends.into_iter().map(|b| b.into_iter().map(p).collect()).collect()))
}
type Placed = (Vec<P>, Vec<Vec<P>>);
fn placed(cx: &Cx, g: &Net, way: &options::Way) -> R<Placed> {
    let n = g.v.len();
    let sides = sets::sides(g).ok();
    let full = g.e.len() == n * n.saturating_sub(1) / 2;
    let split = sides.as_ref().is_some_and(|s| { let one = s.iter().filter(|x| **x == 0).count(); one > 1 && n - one > 1 && g.e.len() == one * (n - one) && n > 4 });
    if way.how == "Layers" { return layers(cx, g) }
    Ok((match (way.how, sides) {
        ("Circle", _) => ring(n),
        ("Tree" | "Rings", _) if !paths::is_tree(g) => return cx.refuse(No::Input, "This graph is no tree: a tree is in one piece and has no ring"),
        ("Tree", _) => tree(g, way.root),
        ("Rings", _) => {
            // Every step from the root is a ring further outside, and those below a vertex stay on its side
            let p = tree(g, way.root);
            let wide = p.iter().map(|p| p[0]).fold(0.0, f64::max) + 1.0;
            p.into_iter().map(|p| { let t = std::f64::consts::TAU * p[0] / wide; [-p[1] * t.sin(), -p[1] * t.cos()] }).collect()
        }
        ("Star", _) => {
            let c = way.root.unwrap_or_else(|| { let d = degrees(g); (0..n).max_by_key(|k| (d[*k], n - k)).unwrap_or(0) });
            let r = ring(n.saturating_sub(1).max(1));
            (0..n).map(|k| if k == c { [0.0, 0.0] } else { r[k - (k > c) as usize] }).collect()
        }
        ("Grid", _) => { 
            // As many in a row as make the most edges join neighbours; among equals the nearest to a square
            let even = (1..=n).find(|w| w * w >= n).unwrap_or(1);
            let near = |w: usize| g.e.iter().filter(|e| { let (a, b) = (e.0.min(e.1), e.0.max(e.1)); b == a + w || b == a + 1 && b % w != 0 }).count();
            let w = (1..=n).max_by_key(|w| (near(*w), std::cmp::Reverse(w.abs_diff(even)))).unwrap_or(even);
            (0..n).map(|k| [(k % w) as f64, -((k / w) as f64)]).collect() }
        ("Sides", Some(s)) => columns(&s),
        ("Sides", None) => return cx.refuse(No::Input, "This graph has a ring with an odd number of edges, so it does not have two sides"),
        ("Automatic", _) if full || n > 200 => ring(n),
        ("Automatic", Some(s)) if split => columns(&s),
        ("Automatic", _) if paths::is_tree(g) && n > 3 => tree(g, None),
        _ if n > 200 => return cx.refuse(No::Unsupported, "This way of placing is for up to 200 vertices"),
        _ => spring(cx, g)?,
    }, vec![]))
}
/// Into the middle of the picture, `r` to each side; the bends of the edges come along.
fn fitted((mut p, mut b): Placed, r: f64) -> Placed {
    let ends = |k: usize| p.iter().chain(b.iter().flatten()).fold((f64::MAX, f64::MIN), |e, p| (e.0.min(p[k]), e.1.max(p[k])));
    let e = [ends(0), ends(1)];
    let long = (e[0].1 - e[0].0).max(e[1].1 - e[1].0).max(1e-9);
    p.iter_mut().chain(b.iter_mut().flatten()).for_each(|p| (0..2).for_each(|k| p[k] = (p[k] - (e[k].0 + e[k].1) / 2.0) * 2.0 * r / long));
    (p, b)
}
fn away(p: P, q: P) -> f64 {
    (p[0] - q[0]).hypot(p[1] - q[1])
}
/// How far `c` is from the line between `p` and `q`.
fn off(p: P, q: P, c: P) -> f64 {
    let d = [q[0] - p[0], q[1] - p[1]];
    let t = (((c[0] - p[0]) * d[0] + (c[1] - p[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-12)).clamp(0.0, 1.0);
    away(c, [p[0] + t * d[0], p[1] + t * d[1]])
}
/// The options of `GraphPlot` behind the graph, in the order of its signature.
const OWN: &[&str] = &["Radius", "GraphLayout", "VertexCoordinates", "Highlight", "VertexColors", "VertexLabels", "EdgeLabels", "VertexStyle", "EdgeStyle", "VertexSize", "VertexShapeFunction", "PlotLabel"];
/// The same for edges in a list, as in `GraphPlot[{1 -> 2, 2 -> 3}]`.
pub fn listed(cx: &mut Cx, a: &[Expr]) -> R {
    let edges = |e: &Expr| e.args().iter().all(|p| sign(p).is_some() || options::dressed_edge(p) || p.is_list() && matches!(p.len(), 2 | 3));
    if a[0].is_empty() || !edges(&a[0]) { return cx.refuse(No::Input, "A graph is a list of edges such as {1 -> 2, 2 -> 3} or {1 <-> 2, 2 <-> 3}") }
    match options::dressed(&[], a[0].args(), &[]) {
        Ok(g) => { let mut b = a.to_vec(); b[0] = Expr::leaf(g); plot(cx, &b) }
        Err(m) => cx.refuse(No::Input, m),
    }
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
    let own = &a[3];
    let later: Vec<(&str, Expr)> = [2, 6, 7, 8, 9, 10, 11, 12].iter().filter(|k| !options::unset(&a[**k])).filter(|k| **k != 2 || a[2].as_str() != Some("Automatic")).map(|k| (OWN[k - 1], a[*k].clone())).collect();
    let mut look = match Look::of(g, &later) { Ok(l) => l, Err(m) => return cx.refuse(No::Input, m) };
    // A place that somebody gave goes before a way of placing
    let (p, bend): Placed = if !own.is_empty() {
        match quod_area::draw::points(own).filter(|l| l.len() == n) {
            Some(l) => (l.into_iter().map(|p| p.map(|x| x.clamp(-100.0, 100.0))).collect(), vec![]),
            None => return cx.refuse(No::Input, say!("VertexCoordinates needs a place {x, y} for each of the {n} vertices, with numbers from -100 to 100", n)),
        }
    } else if let Some(l) = look.at.take().filter(|_| !later.iter().any(|x| x.0 == "GraphLayout")) {
        fitted((l, vec![]), r)
    } else {
        let (p, b) = fitted(placed(cx, g, &look.way)?, r);
        let turn = |p: P| match look.way.side { "Bottom" => [p[0], -p[1]], "Left" => [-p[1], -p[0]], "Right" => [p[1], -p[0]], _ => p };
        (p.into_iter().map(turn).collect(), b.into_iter().map(|b| b.into_iter().map(turn).collect()).collect())
    };
    // What is to stand out: vertices, of which neighbours in the list are taken as a way, or edges
    let mut before = None;
    for x in a[4].args() {
        if let Some(k) = g.v.iter().position(|v| v == x) {
            if let Some(j) = before {
                (0..g.e.len()).filter(|e| g.e[*e] == (j, k) || !g.arrows && g.e[*e] == (k, j)).for_each(|e| look.wide[e] = Some("series2"));
            }
            look.bold[k] = Some("series2");
            before = Some(k);
        } else {
            match parts(x).and_then(|p| options::edge(g, p.0, p.1)) {
                Some(e) => look.wide[e] = Some("series2"),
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
    let usual: Vec<String> = g.v.iter().map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string)).collect();
    let label: Vec<Option<String>> = look.names.unwrap_or_else(|| usual.into_iter().map(|t| Some(t).filter(|_| n <= 60)).collect());
    // Short names stand in their vertex, long ones beside it
    let inside = n <= 60 && label.iter().flatten().all(|t| t.chars().count() < 4) && label.iter().any(Option::is_some);
    let size = if !inside { 3.0 } else if n <= 20 { 9.0 } else { 6.0 };
    let near = |k: usize| (0..n).filter(|j| *j != k).map(|j| away(p[j], p[k])).fold(100.0, f64::min);
    let size: Vec<f64> = (0..n).map(|k| match look.size[k] { None => size, Some(s) if s < 0.0 => -s * 9.0, Some(s) => (s * near(k) / 2.0).clamp(1.0, 40.0) }).collect();
    let mut s = Picture::new([-112.0, 112.0], [-112.0, 112.0]);
    if !look.title.is_empty() { s = s.option("title", Expr::str(&look.title)) }
    let numbers = if g.w.is_empty() { &g.cap } else { &g.w };
    let beside: Vec<Option<String>> = look.edges.unwrap_or_else(|| (0..g.e.len()).map(|k| numbers.get(k).filter(|_| g.e.len() <= 60).map(|w| Expr::rat(w.clone()).to_string())).collect());
    for order in [false, true] {
        for (k, &(x, y)) in g.e.iter().enumerate().filter(|e| look.wide[e.0].is_some() == order) {
            let own = look.lines[k];
            let colour = look.wide[k].or(own.map(|l| l.colour).filter(|c| !c.is_empty()));
            let width = if order { 3.5 } else { own.map_or(0.0, |l| l.width) };
            let (tip, colour, width) = (colour.unwrap_or("ink"), colour.unwrap_or("dim"), if width > 0.0 { width } else { 1.0 });
            if x == y {
                let c = [p[x][0], p[x][1] + size[x] + 4.0];
                s = s.circle(c, 6.0, colour, width);
                if let Some(t) = &beside[k] { s = s.text([c[0] + 8.0, c[1]], t.clone(), "ink", 1) }
                continue;
            }
            let way: Vec<P> = [p[x]].into_iter().chain(bend.get(k).into_iter().flatten().copied()).chain([p[y]]).collect();
            if own.is_some_and(|l| l.dashed) {
                for w in way.windows(2) {
                    let l = away(w[0], w[1]);
                    let at = |t: f64| [w[0][0] + (w[1][0] - w[0][0]) * (t / l).min(1.0), w[0][1] + (w[1][1] - w[0][1]) * (t / l).min(1.0)];
                    let mut t = 0.0;
                    while t < l { s = s.line([at(t), at(t + 4.0)], colour, width); t += 7.0 }
                }
            } else {
                s = s.line(way.iter().copied(), colour, width);
            }
            // The last piece has the arrow, and the longest one the label
            let from = way[way.len() - 2];
            let dir = |a: P, b: P| { let l = away(a, b).max(1e-9); [(b[0] - a[0]) / l, (b[1] - a[1]) / l] };
            if g.arrows {
                // The tip touches the vertex
                let u = dir(from, p[y]);
                let at = |back: f64, side: f64| [p[y][0] - u[0] * back - u[1] * side, p[y][1] - u[1] * back + u[0] * side];
                s = s.area([at(size[y], 0.0), at(size[y] + 7.0, 3.0), at(size[y] + 7.0, -3.0)], tip);
            }
            if let Some(t) = &beside[k] {
                let Some(w) = way.windows(2).max_by(|v, w| away(v[0], v[1]).total_cmp(&away(w[0], w[1]))) else { continue };
                let u = dir(w[0], w[1]);
                let half = 2.3 * t.chars().count() as f64;
                // Beside the edge as it goes to the right, a little off its middle where arrows go there and back. Where a
                // vertex or another edge is in the way it goes to the other side or along the edge
                let up = if u[0] < 0.0 { [u[1], -u[0]] } else { [-u[1], u[0]] };
                let gap = 6.0 + (half - 3.0).max(0.0) * u[1].abs();
                let mut best = (f64::MIN, [0.0; 2]);
                for (rank, part) in [if g.arrows { 0.42 } else { 0.5 }, 0.5, 0.35, 0.65, 0.27, 0.73].into_iter().enumerate() {
                    for (turn, side) in [1.0, -1.0].into_iter().enumerate() {
                        let c = [w[0][0] + (w[1][0] - w[0][0]) * part + gap * side * up[0], w[0][1] + (w[1][1] - w[0][1]) * part + gap * side * up[1]];
                        let ends = [[c[0] - half, c[1]], c, [c[0] + half, c[1]]];
                        let free = |q: P| (0..n).map(|j| away(q, p[j]) - size[j]).fold(6.0, f64::min).min(g.e.iter().enumerate().filter(|e| e.0 != k && e.1.0 != e.1.1 && g.e.len() <= 60).map(|(_, e)| off(p[e.0], p[e.1], q)).fold(4.0, f64::min));
                        let score = ends.into_iter().map(free).fold(f64::MAX, f64::min) - 0.3 * rank as f64 - 0.5 * turn as f64;
                        if score > best.0 { best = (score, c) }
                    }
                }
                s = s.text([best.1[0], best.1[1] - 2.5], t.clone(), "ink", 0);
            }
        }
    }
    for k in 0..n {
        let fill = match tint[k] { Some(c @ 1..=4) => ["tint1", "tint2", "tint3", "tint4"][c - 1], _ => look.fill[k].unwrap_or("ground") };
        let edge = match tint[k] { Some(c @ 5..=8) => ["series5", "series6", "series7", "series8"][c - 5], _ => look.bold[k].unwrap_or("ink") };
        let width = if look.bold[k].is_some() || tint[k].is_some_and(|c| c > 4) { 3.0 } else { 1.0 };
        let fill = if inside || tint[k].is_some() || look.fill[k].is_some() { fill } else { look.bold[k].unwrap_or("ink") };
        let r = size[k];
        s = match look.shape[k].unwrap_or(Shape::Circle) {
            Shape::Circle => s.disc(p[k], r, fill).circle(p[k], r, edge, width),
            other => {
                let c: &[P] = match other { Shape::Square => &[[-0.9, -0.9], [0.9, -0.9], [0.9, 0.9], [-0.9, 0.9]], Shape::Diamond => &[[0.0, -1.25], [1.25, 0.0], [0.0, 1.25], [-1.25, 0.0]], _ => &[[-1.3, -0.8], [1.3, -0.8], [0.0, 1.45]] };
                let c: Vec<P> = c.iter().map(|q| [p[k][0] + r * q[0], p[k][1] + r * q[1]]).collect();
                s.area(c.iter().copied(), fill).line(c.iter().chain(&c[..1]).copied(), edge, width)
            }
        };
        let Some(t) = label[k].as_ref() else { continue };
        if inside {
            // Letters on a strong colour have the colour of the ground
            let ink = if tint[k].is_none() && look.fill[k].is_some_and(|c| !matches!(c, "ground" | "faint" | "series4")) { "ground" } else { "ink" };
            s = s.text([p[k][0], p[k][1] - 2.5], t.clone(), ink, 0);
        } else {
            // Over the vertex, or on the side where no edge, no vertex and no other name is
            let half = 2.4 * t.chars().count() as f64;
            let mut best = (f64::MIN, [0.0; 2]);
            for (rank, c) in [[0.0, r + 5.5], [0.0, -r - 5.5], [r + 3.5 + half, 0.0], [-r - 3.5 - half, 0.0]].into_iter().enumerate() {
                let c = [p[k][0] + c[0], p[k][1] + c[1]];
                let free = |q: P| (0..n).filter(|j| *j != k).map(|j| away(q, p[j]) - size[j]).fold(8.0, f64::min).min(g.e.iter().filter(|e| e.0 != e.1 && g.e.len() <= 200).map(|e| off(p[e.0], p[e.1], q)).fold(4.0, f64::min));
                let score = (-12..=12).map(|f| free([c[0] + f as f64 / 12.0 * half, c[1]])).fold(f64::MAX, f64::min) - 0.6 * rank as f64 - (c[0].abs() + half - 110.0).max(0.0);
                if score > best.0 { best = (score, c) }
            }
            s = s.text([best.1[0].clamp(half.min(110.0) - 110.0, (110.0 - half).max(0.0)), best.1[1] - 2.5], t.clone(), "ink", 0);
        }
    }
    if n <= 24 {
        let list = Expr::list(p.iter().map(|p| Expr::list(p.map(|x| Expr::from(x.round() as i64)).to_vec())).collect());
        for k in 0..n {
            let moved = Expr::list(list.args().iter().enumerate().map(|(j, q)| if j == k { Expr::list(vec![Expr::sym("x"), Expr::sym("y")]) } else { q.clone() }).collect());
            let rest = (1..a.len()).filter(|j| *j != 1 && *j != 3).map(|j| (OWN[j - 1], a[j].clone()));
            let all: Vec<(&str, Expr)> = [("#", a[0].clone()), ("VertexCoordinates", moved)].into_iter().chain(rest).collect();
            s = s.handle(p[k], Way::Plane([[-100.0, 100.0]; 2]), &["x", "y"], &all).bare(say!("Vertex {v}", v = g.v[k]), Some([5, 1]));
        }
    }
    let unit = if g.unit.is_empty() { String::new() } else { format!(". The numbers are {}", g.unit) };
    Ok(Out::Done(s.say(say!("A graph with {v} vertices and {e} edges{unit}", v = n, e = g.e.len(), unit)).done()))
}
/// `TreePlot[g, Left, root]` and pictures in layers are ways of placing.
fn by_way(g: &Expr, how: &str, root: &Expr, side: &Expr) -> R {
    let mut l = vec![Expr::str(how)];
    if !options::unset(root) { l.push(Expr::call("Rule", vec![Expr::str("RootVertex"), root.clone()])) }
    if !side.is_sym("Center") { l.push(Expr::call("Rule", vec![Expr::str("Orientation"), side.clone()])) }
    Ok(Out::Eval(Expr::call("GraphPlot", vec![g.clone(), rule("GraphLayout", Expr::list(l))])))
}
pub fn as_tree(cx: &mut Cx, a: &[Expr]) -> R {
    let (g, side, root) = (&a[0], &a[1], &a[2]);
    if !["Top", "Bottom", "Left", "Right", "Center"].iter().any(|s| side.is_sym(s)) { return cx.refuse(No::Input, say!("The root of a tree stands on the Top, Bottom, Left, Right or in the Center, and not {side}", side)) }
    by_way(g, if side.is_sym("Center") { "RadialEmbedding" } else { "LayeredEmbedding" }, root, side)
}
pub fn in_layers(cx: &mut Cx, a: &[Expr]) -> R {
    if !["Top", "Bottom", "Left", "Right"].iter().any(|s| a[1].is_sym(s)) { return cx.refuse(No::Input, say!("The first layer stands on the Top, Bottom, Left or Right, and not {side}", side = a[1])) }
    by_way(&a[0], "LayeredDigraphEmbedding", &Expr::sym("Automatic"), &a[1])
}
pub fn highlight(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let old = g.look.iter().find(|r| r.args()[0].is_sym("GraphHighlight")).map(|r| r.args()[1].clone());
    let all = Expr::list(old.into_iter().chain([a[1].clone()]).collect());
    let look: Vec<Expr> = g.look.iter().filter(|r| !r.args()[0].is_sym("GraphHighlight")).cloned().chain([rule("GraphHighlight", all)]).collect();
    let mut h = g.keep(&(0..g.e.len()).collect::<Vec<_>>());
    h.look = look;
    match Look::of(&h, &[]) { Ok(_) => made(h), Err(m) => cx.refuse(No::Input, m) }
}
