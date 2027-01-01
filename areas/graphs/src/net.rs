//! The value `Graph`: its forms, how it is typed, and what can be read off it.
use quod_area::{say, unit, Basis, Cx, No, Out, Say, Stored, R};
use crate::options;
use quod_expr::{Expr, Leaf};
use quod_num::Rat;

/// Vertices in canonical order, edges as places in that order. Without arrows the smaller place stands first.
pub struct Net {
    pub v: Vec<Expr>,
    pub e: Vec<(usize, usize)>,
    /// A length for each edge, or none at all, and the unit of all of them.
    pub w: Vec<Rat>,
    pub unit: String,
    /// How much each edge lets through, or nothing if that is what its number says.
    pub cap: Vec<Rat>,
    pub arrows: bool,
    /// How it is to be drawn: `VertexLabels -> "Name"` and its like, which picture.rs reads.
    pub look: Vec<Expr>,
}
impl Leaf for Net {
    fn to_expr(&self) -> Expr {
        let e = (0..self.e.len()).map(|k| self.edge(k)).collect();
        let cap = (!self.cap.is_empty()).then(|| rule("EdgeCapacity", Expr::list(self.cap.iter().cloned().map(Expr::rat).collect())));
        Expr::call("Graph", [Expr::list(self.v.clone()), Expr::list(e)].into_iter().chain(cap).chain(self.look.iter().cloned()).collect())
    }
}
impl Stored for Net {
    fn from_expr(e: &Expr) -> Option<Net> {
        match e.args() { [v, e, more @ ..] if v.is_list() && e.is_list() => options::dressed(v.args(), e.args(), more).ok(), _ => None }
    }
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::sym(name), v])
}
/// Two vertices with a sign between them: `a -> b` goes one way, `a <-> b` both. The names are those of Mathematica.
pub fn sign(e: &Expr) -> Option<(&Expr, &Expr, bool)> {
    match (e.head_name()?, e.args()) { ("Rule" | "DirectedEdge", [a, b]) => Some((a, b, true)), ("TwoWayRule" | "UndirectedEdge", [a, b]) => Some((a, b, false)), _ => None }
}
/// An edge as it is written: `{a, b}`, `a -> b`, `{a, b, 5}` or `{a -> b, 5}`: start, end, length, and whether it has an arrow.
pub fn parts(e: &Expr) -> Option<(&Expr, &Expr, Option<&Expr>, bool)> {
    if let Some((a, b, arrow)) = sign(e) {
        return Some((a, b, None, arrow));
    }
    match e.args() {
        [r, w] if e.is_list() && sign(r).is_some() => { let (a, b, arrow) = sign(r)?; Some((a, b, Some(w), arrow)) }
        [a, b] if e.is_list() => Some((a, b, None, false)),
        [a, b, w] if e.is_list() => Some((a, b, Some(w), false)),
        _ => None,
    }
}
pub fn length(w: &Expr) -> Option<(Rat, &str)> {
    let (n, u) = match w.args_of("Quantity") { Some([n, u]) => (n, u.as_str()?), _ => (w, "") };
    Some((n.as_rat().or_else(|| n.as_real().and_then(Rat::from_f64))?, u))
}
impl Net {
    pub fn of(more: &[Expr], pairs: &[Expr]) -> Result<Net, Say> {
        let mut v = more.to_vec();
        let mut all = vec![];
        for p in pairs {
            let Some(t) = parts(p) else { return Err(say!("{p} is not an edge. An edge is a list of its two vertices, {a, b}, with its length as the third if it has one, or an arrow, a -> b", p)) };
            v.extend([t.0.clone(), t.1.clone()]);
            all.push(t);
        }
        if all.iter().any(|t| t.3 != all[0].3) {
            return Err("Some edges have an arrow and some have none. Write an edge without an arrow as two arrows, there and back".into());
        }
        if all.iter().any(|t| t.2.is_some() != all[0].2.is_some()) {
            return Err("Some edges have a length and some have none. Give all of them one".into());
        }
        v.sort_by(quod_expr::cmp);
        v.dedup();
        let at = |x: &Expr| v.binary_search_by(|y| quod_expr::cmp(y, x)).unwrap_or(0);
        let arrows = all.first().is_some_and(|t| t.3);
        let mut unit: Option<&str> = None;
        let mut list = vec![];
        for (a, b, w, _) in &all {
            let (a, b) = (at(a), at(b));
            let w = match w {
                None => Rat::zero(),
                Some(w) => {
                    let Some((n, u)) = length(w) else { return Err(say!("The length of an edge has to be a number, and {w} is none", w = *w)) };
                    if *unit.get_or_insert(u) != u {
                        return Err("Give all lengths in the same unit".into());
                    }
                    n
                }
            };
            list.push(if arrows || a < b { (a, b, w) } else { (b, a, w) });
        }
        list.sort();
        list.dedup();
        if let Some(t) = list.windows(2).find(|t| (t[0].0, t[0].1) == (t[1].0, t[1].1)) {
            return Err(say!("The edge from {a} to {b} has two different lengths. For two ways between the same places put a point on one of them", a = v[t[0].0], b = v[t[0].1]));
        }
        let w = if unit.is_some() { list.iter().map(|t| t.2.clone()).collect() } else { vec![] };
        Ok(Net { e: list.iter().map(|t| (t.0, t.1)).collect(), w, unit: unit.unwrap_or("").into(), cap: vec![], arrows, look: vec![], v })
    }
    /// The same vertices with these edges of the old ones.
    pub fn keep(&self, edges: &[usize]) -> Net {
        Net { v: self.v.clone(), e: edges.iter().map(|k| self.e[*k]).collect(), w: if self.w.is_empty() { vec![] } else { edges.iter().map(|k| self.w[*k].clone()).collect() }, unit: self.unit.clone(), cap: if self.cap.is_empty() { vec![] } else { edges.iter().map(|k| self.cap[*k].clone()).collect() }, arrows: self.arrows, look: vec![] }
    }
    pub fn plain(v: Vec<Expr>, mut e: Vec<(usize, usize)>) -> Net {
        e.iter_mut().for_each(|p| *p = (p.0.min(p.1), p.0.max(p.1)));
        e.sort();
        e.dedup();
        Net { v, e, w: vec![], unit: String::new(), cap: vec![], arrows: false, look: vec![] }
    }
    pub fn edge(&self, k: usize) -> Expr {
        let (a, b) = (self.v[self.e[k].0].clone(), self.v[self.e[k].1].clone());
        match (self.arrows, self.w.get(k)) {
            (false, None) => Expr::list(vec![a, b]),
            (true, None) => Expr::call("Rule", vec![a, b]),
            (false, Some(w)) => Expr::list(vec![a, b, self.sized(w)]),
            (true, Some(w)) => Expr::list(vec![Expr::call("Rule", vec![a, b]), self.sized(w)]),
        }
    }
    pub fn sized(&self, w: &Rat) -> Expr {
        let n = Expr::rat(w.clone());
        if self.unit.is_empty() { n } else { unit::quantity(n, &self.unit) }
    }
    pub fn long(&self, k: usize) -> Rat {
        self.w.get(k).cloned().unwrap_or(Rat::one())
    }
    /// How much an edge lets through: its capacity, or its number if it has no other.
    pub fn lets(&self, k: usize) -> Rat {
        self.cap.get(k).cloned().unwrap_or_else(|| self.long(k))
    }
    /// Where one can go from each vertex, and along which edge. `both`: also against the arrows.
    pub fn next(&self, both: bool) -> Vec<Vec<(usize, usize)>> {
        let mut n = vec![vec![]; self.v.len()];
        for (k, &(a, b)) in self.e.iter().enumerate() {
            n[a].push((b, k));
            if (both || !self.arrows) && a != b {
                n[b].push((a, k));
            }
        }
        n.iter_mut().for_each(|l| l.sort());
        n
    }
    pub fn cost(&self) -> u64 {
        10 * (1 + self.v.len() + self.e.len()) as u64
    }
    /// The number of steps from `s` to every vertex.
    pub fn steps(next: &[Vec<(usize, usize)>], s: usize) -> Vec<Option<usize>> {
        let mut d = vec![None; next.len()];
        d[s] = Some(0);
        let mut todo = std::collections::VecDeque::from([s]);
        while let Some(x) = todo.pop_front() {
            for &(y, _) in &next[x] {
                if d[y].is_none() {
                    d[y] = d[x].map(|n: usize| n + 1);
                    todo.push_back(y);
                }
            }
        }
        d
    }
    /// The parts that hang together, arrows taken as lines: for each vertex the number of its part.
    pub fn pieces(&self) -> (Vec<usize>, usize) {
        let next = self.next(true);
        let (mut of, mut n) = (vec![usize::MAX; self.v.len()], 0);
        for s in 0..of.len() {
            if of[s] == usize::MAX {
                Net::steps(&next, s).iter().enumerate().filter(|x| x.1.is_some()).for_each(|x| of[x.0] = n);
                n += 1;
            }
        }
        (of, n)
    }
    pub fn names(&self, of: impl IntoIterator<Item = usize>) -> Expr {
        Expr::list(of.into_iter().map(|k| self.v[k].clone()).collect())
    }
    pub fn edges(&self, of: impl IntoIterator<Item = usize>) -> Expr {
        Expr::list(of.into_iter().map(|k| self.edge(k)).collect())
    }
}
pub fn done(e: impl Into<Expr>) -> R {
    Ok(Out::Done(e.into()))
}
pub fn made(n: Net) -> R {
    Ok(Out::Done(Expr::leaf(n)))
}
pub fn truth(b: bool) -> R {
    Ok(Out::Done(Expr::bool(b)))
}
pub fn whole(n: usize) -> Expr {
    Expr::from(n as i64)
}
pub fn net<'e>(cx: &Cx, a: &'e [Expr]) -> R<&'e Net> {
    let g: &Net = cx.stored(&a[0])?;
    cx.spend(g.cost())?;
    Ok(g)
}
/// For what makes sense only without arrows.
pub fn lines<'e>(cx: &Cx, a: &'e [Expr], what: &'static str) -> R<&'e Net> {
    let g = net(cx, a)?;
    if g.arrows { cx.refuse(No::Unsupported, say!("{what} is worked out here for graphs without arrows only. UndirectedGraph takes the arrows away", what)) } else { Ok(g) }
}
/// Most answers about lengths are for lengths that are not negative.
pub fn positive(cx: &Cx, g: &Net) -> R<()> {
    if g.w.iter().any(Rat::is_neg) { cx.refuse(No::Unsupported, "An edge has a negative length, and this way of finding the shortest needs lengths from 0 on") } else { Ok(()) }
}
pub fn find(cx: &Cx, g: &Net, v: &Expr) -> R<usize> {
    if let Some(k) = g.v.iter().position(|x| x == v) {
        return Ok(k);
    }
    // a for A, when that is the only one that can be meant
    let low = |e: &Expr| e.to_string().trim_matches('"').to_lowercase();
    let mut like = (0..g.v.len()).filter(|k| low(&g.v[*k]) == low(v));
    match (like.next(), like.next()) {
        (Some(k), None) => Ok(k),
        _ => cx.refuse(No::Input, say!("The graph has no vertex {v}", v)),
    }
}

// ---------- making one ----------
pub fn graph(cx: &mut Cx, a: &[Expr]) -> R {
    // Lists and arrows are edges, also wrong ones, about which there is something to say
    let edges = |e: &Expr| e.args().iter().any(|p| p.is_list() || sign(p).is_some() || options::dressed_edge(p));
    let (more, pairs) = if a[1].is_empty() && edges(&a[0]) { (&a[1], &a[0]) } else { (&a[0], &a[1]) };
    cx.spend(100 * (more.len() + pairs.len()) as u64)?;
    let given: Vec<Expr> = options::NAMES.iter().zip(&a[2..]).filter(|(_, v)| !options::unset(v)).map(|(n, v)| rule(n, v.clone())).collect();
    if pairs.args().iter().chain(given.iter().take_while(|r| r.args()[0].is_sym("EdgeWeight") || r.args()[0].is_sym("EdgeCapacity"))).any(|p| p.any(&mut |t| t.as_real().is_some())) {
        cx.rests_on(Basis::Machine);
    }
    let g = match options::dressed(more.args(), pairs.args(), &given) { Ok(g) => g, Err(m) => return cx.refuse(No::Input, m) };
    if g.e.len() < pairs.len() {
        cx.note("An edge that is named twice counts once");
    }
    made(g)
}
pub fn undirected(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let list: Vec<Expr> = (0..g.e.len()).map(|k| { let mut l = vec![g.v[g.e[k].0].clone(), g.v[g.e[k].1].clone()]; l.extend(g.w.get(k).map(|w| g.sized(w))); Expr::list(l) }).collect();
    match Net::of(&g.v, &list) { Ok(h) => made(Net { look: g.look.clone(), ..h }), Err(m) => cx.refuse(No::Input, m) }
}
pub fn matrix(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let n = g.v.len();
    cx.spend(10 * (n * n) as u64)?;
    if n > 200 {
        return cx.refuse(No::Unsupported, "The matrix of a graph is shown for up to 200 vertices");
    }
    let mut m = vec![vec![0i64; n]; n];
    for &(x, y) in &g.e {
        m[x][y] = 1;
        if !g.arrows { m[y][x] = 1 }
    }
    cx.note(say!("Rows and columns stand for {v}, in this order", v = Expr::list(g.v.clone())));
    done(Expr::list(m.into_iter().map(|r| Expr::list(r.into_iter().map(Expr::from).collect())).collect()))
}
pub fn from_matrix(cx: &mut Cx, a: &[Expr]) -> R {
    let rows = a[0].args();
    let n = rows.len();
    cx.spend(100 * (n * n) as u64)?;
    let bit = |i: usize, j: usize| rows[i].at(j).and_then(|x| x.as_i64()).filter(|x| matches!(x, 0 | 1));
    if n == 0 || rows.iter().any(|r| !r.is_list() || r.len() != n) || (0..n).any(|i| (0..n).any(|j| bit(i, j).is_none())) {
        return cx.refuse(No::Input, "The matrix of a graph has as many rows as columns, and a 1 or a 0 for every pair of vertices");
    }
    let arrows = (0..n).any(|i| (0..n).any(|j| bit(i, j) != bit(j, i)));
    let e = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).filter(|&(i, j)| bit(i, j) == Some(1) && (arrows || i <= j)).collect();
    if arrows {
        cx.note("The matrix is not the same on both sides of its diagonal, so the edges have arrows, from the row to the column");
    }
    made(Net { v: (1..=n).map(whole).collect(), e, w: vec![], unit: String::new(), cap: vec![], arrows, look: vec![] })
}
/// `CycleGraph` and its like: vertices 1 to n.
pub fn numbered(cx: &Cx, n: usize, e: Vec<(usize, usize)>) -> R {
    cx.spend(100 * (n + e.len()) as u64)?;
    made(Net::plain((1..=n).map(whole).collect(), e))
}
pub fn count(cx: &Cx, e: &Expr, least: i64, most: i64) -> R<usize> {
    match e.as_i64().filter(|n| (least..=most).contains(n)) {
        Some(n) => Ok(n as usize),
        None => cx.refuse(No::Input, say!("This number has to be from {least} to {most}", least, most)),
    }
}
pub fn cycle(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(cx, &a[0], 3, 2000)?;
    numbered(cx, n, (0..n).map(|k| (k, (k + 1) % n)).collect())
}
pub fn star(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(cx, &a[0], 2, 2000)?;
    numbered(cx, n, (1..n).map(|k| (0, k)).collect())
}
pub fn wheel(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(cx, &a[0], 4, 2000)?;
    cx.note(say!("{n} vertices together with the one in the middle. Some books write W with the number on the ring alone, {ring} here", n, ring = n - 1));
    numbered(cx, n, (1..n).flat_map(|k| [(0, k), (k, if k + 1 == n { 1 } else { k + 1 })]).collect())
}
pub fn halves(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, n) = (count(cx, &a[0], 1, 300)?, count(cx, &a[1], 1, 300)?);
    numbered(cx, m + n, (0..m).flat_map(|i| (0..n).map(move |j| (i, m + j))).collect())
}
pub fn grid(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, n) = (count(cx, &a[0], 1, 100)?, count(cx, &a[1], 1, 100)?);
    let right = (0..m * n).filter(|k| k % n + 1 < n).map(|k| (k, k + 1));
    numbered(cx, m * n, right.chain((0..(m - 1) * n).map(|k| (k, k + n))).collect())
}
pub fn hypercube(cx: &mut Cx, a: &[Expr]) -> R {
    let d = count(cx, &a[0], 1, 10)?;
    numbered(cx, 1 << d, (0..1usize << d).flat_map(|k| (0..d).map(move |b| (k, k ^ (1 << b)))).collect())
}
/// n corners on a ring outside, n inside, each joined with the one `k` further, and n spokes.
pub fn petersen(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(cx, &a[0], 3, 500)?;
    let k = count(cx, &a[1], 1, (n as i64 - 1) / 2)?;
    numbered(cx, 2 * n, (0..n).flat_map(|j| [(j, (j + 1) % n), (j, n + j), (n + j, n + (j + k) % n)]).collect())
}
pub fn random(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(cx, &a[0], 1, 1000)?;
    let all = n * (n - 1) / 2;
    let m = count(cx, &a[1], 0, all as i64)?;
    cx.spend(50 * all as u64)?;
    let mut r = cx.random("RandomGraph")?;
    let mut e: Vec<_> = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).collect();
    // The first m of a shuffled list
    for k in 0..m {
        let j = k + r.below((all - k) as u64) as usize;
        e.swap(k, j);
    }
    e.truncate(m);
    numbered(cx, n, e)
}
pub fn complement(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "The complement")?;
    let n = g.v.len();
    cx.spend(20 * (n * n) as u64)?;
    if n > 1000 {
        return cx.refuse(No::Unsupported, "The complement is made for up to 1000 vertices");
    }
    let has: std::collections::HashSet<_> = g.e.iter().copied().collect();
    made(Net::plain(g.v.clone(), (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).filter(|p| !has.contains(p)).collect()))
}
pub fn line_graph(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "The line graph")?;
    let m = g.e.len();
    cx.spend(10 * (m * m) as u64)?;
    if m > 1000 {
        return cx.refuse(No::Unsupported, "The line graph is made for up to 1000 edges");
    }
    let meet = |i: usize, j: usize| { let (p, q) = (g.e[i], g.e[j]); p.0 == q.0 || p.0 == q.1 || p.1 == q.0 || p.1 == q.1 };
    cx.note(say!("Its vertices 1 to {m} are the edges {e}, in this order", m, e = g.edges(0..m)));
    numbered(cx, m, (0..m).flat_map(|i| (i + 1..m).map(move |j| (i, j))).filter(|&(i, j)| meet(i, j)).collect())
}
pub fn part(g: &Net, stay: &[bool]) -> Net {
    let place: Vec<usize> = stay.iter().scan(0, |n, s| { let k = *n; *n += *s as usize; Some(k) }).collect();
    let mut h = g.keep(&(0..g.e.len()).filter(|k| stay[g.e[*k].0] && stay[g.e[*k].1]).collect::<Vec<_>>());
    h.v = (0..g.v.len()).filter(|k| stay[*k]).map(|k| g.v[k].clone()).collect();
    h.e.iter_mut().for_each(|e| *e = (place[e.0], place[e.1]));
    h
}
pub fn subgraph(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let mut stay = vec![false; g.v.len()];
    for v in a[1].args() {
        stay[find(cx, g, v)?] = true;
    }
    made(part(g, &stay))
}
pub fn without(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let mut stay = vec![true; g.v.len()];
    stay[find(cx, g, &a[1])?] = false;
    made(part(g, &stay))
}
pub fn product(cx: &mut Cx, a: &[Expr]) -> R {
    let (g, h) = (lines(cx, a, "The product")?, lines(cx, &a[1..], "The product")?);
    let (m, n) = (g.v.len(), h.v.len());
    if m * n > 3000 {
        return cx.refuse(No::Unsupported, "The product is made for up to 3000 vertices");
    }
    let one = g.e.iter().flat_map(|&(x, y)| (0..n).map(move |j| (x * n + j, y * n + j)));
    let two = h.e.iter().flat_map(|&(x, y)| (0..m).map(move |i| (i * n + x, i * n + y)));
    cx.note("The vertices are numbered: all pairs with the first vertex of the first graph, then with the second, and so on");
    numbered(cx, m * n, one.chain(two).collect())
}

// ---------- reading it off ----------
pub fn vertices(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    done(Expr::list(g.v.clone()))
}
pub fn vertex_count(cx: &mut Cx, a: &[Expr]) -> R {
    done(whole(net(cx, a)?.v.len()))
}
pub fn edge_count(cx: &mut Cx, a: &[Expr]) -> R {
    done(whole(net(cx, a)?.e.len()))
}
pub fn average(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    if g.v.is_empty() { return cx.refuse(No::Undefined, "A graph without vertices has no average degree") }
    done(Expr::frac(2 * g.e.len() as i64, g.v.len() as i64))
}
pub fn density(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let n = g.v.len() as i64;
    if n < 2 { return cx.refuse(No::Undefined, "A graph needs two vertices or more to have a density: with fewer there is no pair that could be joined") }
    done(Expr::frac(if g.arrows { 1 } else { 2 } * g.e.len() as i64, n * (n - 1)))
}
/// In which order a list without names is meant, where nobody can know it.
pub fn in_order(cx: &mut Cx, g: &Net) {
    if g.v.iter().enumerate().any(|(k, v)| *v != whole(k + 1)) && g.v.len() <= 40 {
        cx.note(say!("In the order of the vertices {v}", v = Expr::list(g.v.clone())));
    }
}
pub fn all_degrees(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    if g.arrows {
        cx.note("Arrows count at both ends, where they begin and where they end");
    }
    in_order(cx, g);
    done(Expr::list(degrees(g).into_iter().map(whole).collect()))
}
pub fn edge_list(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    done(g.edges(0..g.e.len()))
}
pub fn degree(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let k = find(cx, g, &a[1])?;
    if g.arrows {
        let (out, into) = (g.e.iter().filter(|e| e.0 == k).count(), g.e.iter().filter(|e| e.1 == k).count());
        cx.note(say!("{out} arrows begin at {v} and {into} end there", out, v = g.v[k], into));
    }
    done(whole(g.e.iter().map(|e| (e.0 == k) as usize + (e.1 == k) as usize).sum()))
}
pub fn degrees(g: &Net) -> Vec<usize> {
    let mut d = vec![0; g.v.len()];
    g.e.iter().for_each(|e| { d[e.0] += 1; d[e.1] += 1 });
    d
}
pub fn sequence(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    if g.arrows {
        cx.note("Arrows count at both ends, where they begin and where they end");
    }
    let mut d = degrees(g);
    d.sort_by(|a, b| b.cmp(a));
    done(Expr::list(d.into_iter().map(whole).collect()))
}
/// A whole list of the vertices, each with a value.
pub fn by_vertex(g: &Net, of: impl IntoIterator<Item = Expr>) -> Expr {
    Expr::list(g.v.iter().zip(of).map(|(v, x)| Expr::call("Rule", vec![v.clone(), x])).collect())
}
pub fn neighbours(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let k = find(cx, g, &a[1])?;
    if g.arrows {
        cx.note("Those at the other end of an arrow, whichever way it points");
    }
    let mut l: Vec<usize> = g.next(true)[k].iter().map(|x| x.0).collect();
    l.dedup();
    done(g.names(l))
}

// ---------- typed ----------
/// `1-2, 2-3`, `a-b-c-a`, `a->b, b->c`, `London-Paris 340 km, Paris-Lyon 390 km`, `K5`, `K3,3`, `AB BC CA`
pub fn typed(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']);
    // Their number or their list is asked for, not the graph
    if t.starts_with("edges of ") {
        return None;
    }
    let (t, behind) = match t.strip_suffix(" graph") { Some(r) => (r, true), None => (t, false) };
    // Words that say that it is a graph; without them one edge alone is none that somebody would type: x-3 is a difference,
    // and iodine-131 a substance
    let mut rest = t;
    let mut told = behind;
    while let Some(w) = ["the ", "a ", "an ", "directed ", "undirected ", "weighted ", "graph ", "network ", "digraph ", "road map ", "map ", "tree ", "complete ", "bipartite ", "cycle ", "ring ", "path ", "hypercube ", "cube ", "graph: ", "with ", "of ", "edges ", "edges: ", "edge ", "lines ", "roads ", "roads: ", "links ", "connections ", "connections: ", "whose ", "are "].iter().find(|w| rest.get(..w.len()).is_some_and(|r| r.eq_ignore_ascii_case(w))) {
        told |= !matches!(*w, "the " | "a " | "an " | "with " | "of " | "whose " | "are ");
        rest = rest[w.len()..].trim_start();
    }
    // One vertex alone, and "4-cube", which is no edge between 4 and a cube
    if told && ["one vertex", "1 vertex", "single vertex", "only one vertex"].contains(&rest) {
        return typed("K1");
    }
    if let Some(d) = rest.strip_suffix("-cube").and_then(|n| n.parse::<i64>().ok()).filter(|n| (1..9).contains(n)) {
        return typed(&format!("graph Q{d}"));
    }
    if let Some(g) = lettered(rest, told).or_else(|| pairs(rest, told)) {
        return Some(g);
    }
    // "1-2 2-3 3-1": edges with only a space between them
    let spaced = rest.split_whitespace().count() > if told { 1 } else { 2 } && rest.split_whitespace().all(|w| w.replace("->", "-").split('-').filter(|x| !x.is_empty()).count() == 2);
    let commas = rest.split_whitespace().collect::<Vec<_>>().join(",");
    let rest = if spaced { commas.as_str() } else { rest };
    if !told && !rest.contains([',', ';', '\n']) {
        return None;
    }
    let mut rest = rest;
    // "with vertices a, b, c and edges a-b, b-c": also one without an edge counts
    let mut more = vec![];
    if let Some((v, e)) = ["vertices ", "nodes ", "points "].iter().find_map(|w| rest.strip_prefix(w)).and_then(|r| r.split_once("edges ").or_else(|| r.split_once("lines "))) {
        more = v.trim().trim_end_matches("and").trim_end_matches(',').split([',', ' ']).filter(|v| !v.is_empty() && *v != "and").map(name).collect::<Option<_>>()?;
        (rest, told) = (e, true);
    }
    let mut all = vec![];
    for p in rest.trim_matches(['{', '}', '(', ')']).split([',', ';', '\n']).flat_map(|p| p.split(" and ")).filter(|p| !p.trim().is_empty()) {
        chain(p.trim().trim_start_matches("and ").trim(), &mut all)?;
    }
    (all.len() > 1 || told && !all.is_empty()).then(|| Expr::call("Graph", if more.is_empty() { vec![Expr::list(all)] } else { vec![Expr::list(more), Expr::list(all)] }))
}
/// `K5`, all with all; `K3,3`, side by side; `C5`, a ring; and where a word says that a graph is meant `P4`, a row, and `Q3`, the
/// corners and edges of a cube.
fn lettered(t: &str, told: bool) -> Option<Expr> {
    let first = t.chars().next().filter(char::is_ascii_alphabetic)?;
    let n = t[1..].trim_start_matches('_').trim_matches(['{', '}']);
    let number = |t: &str| t.trim().parse::<i64>().ok().filter(|n| (1..=40).contains(n));
    let (a, n) = match n.split_once(',') { Some((a, b)) => (number(a)?, number(b)?), None => (0, number(n)?) };
    let all = a + n;
    let row = (1..all).map(|k| (k, k + 1));
    let (v, e): (Vec<i64>, Vec<(i64, i64)>) = match first {
        'K' | 'k' => ((1..=all).collect(), (1..=all).flat_map(|i| (i + 1..=all).map(move |j| (i, j))).filter(|(i, j)| a == 0 || *i <= a && *j > a).collect()),
        _ if a > 0 => return None,
        'C' if n > 2 && (told || n < 10) => ((1..=n).collect(), row.chain([(1, n)]).collect()),
        'P' if told => ((1..=n).collect(), row.collect()),
        'Q' if told && n < 9 => ((0..1 << n).collect(), (0..1 << n).flat_map(|i| (0..n).map(move |b| (i, i | 1 << b))).filter(|(i, j)| i < j).collect()),
        _ => return None,
    };
    Some(Expr::call("Graph", vec![Expr::list(v.into_iter().map(Expr::from).collect()), Expr::list(e.into_iter().map(|(i, j)| Expr::list(vec![Expr::from(i), Expr::from(j)])).collect())]))
}
/// `AB BC CA`, `AB3 BC4 AC5`, `AB 3, BC 4`: two capitals are an edge. Without a word for it they have to be three or more, over
/// the first letters of the alphabet, as in every exercise: TX CA AZ are states.
fn pairs(t: &str, told: bool) -> Option<Expr> {
    let t = t.replace([',', ';', ':', '='], " ");
    let mut v: Vec<Vec<Expr>> = vec![];
    let mut used = std::collections::BTreeSet::new();
    for w in t.split_whitespace().filter(|w| *w != "and") {
        let cut = w.bytes().take_while(u8::is_ascii_uppercase).count();
        if cut == 0 && v.last().is_some_and(|e| e.len() == 2) {
            v.last_mut()?.push(unit::exact(w)?);
            continue;
        }
        if cut != 2 || w[..1] == w[1..2] {
            return None;
        }
        used.extend(w.bytes().take(2));
        let mut e = vec![Expr::sym(&w[..1]), Expr::sym(&w[1..2])];
        if w.len() > 2 {
            e.push(unit::exact(&w[2..])?);
        }
        v.push(e);
    }
    let first = used.iter().copied().eq((b'A'..=b'Z').take(used.len()));
    (told && !v.is_empty() || v.len() > 2 && first).then(|| Expr::call("Graph", vec![Expr::list(v.into_iter().map(Expr::list).collect())]))
}
fn chain(p: &str, out: &mut Vec<Expr>) -> Option<()> {
    let p = p.replace("<->", "-").replace('↔', "-").replace("-->", "->").replace("=>", "->").replace('→', "->").replace(['–', '—'], "-");
    let arrow = p.contains("->");
    // "a-b -3": the last minus is a sign
    let (p, minus) = match p.rsplit_once(" -") { Some((q, w)) if !arrow && q.contains('-') && w.starts_with(|c: char| c.is_ascii_digit()) => (format!("{q} {w}"), true), _ => (p, false) };
    let ends: Vec<&str> = if arrow { p.split("->").collect() } else { p.split('-').collect() };
    let (last, front) = ends.split_last()?;
    if front.is_empty() {
        return None;
    }
    let (last, w) = ended(last)?;
    let w = if minus { w.and_then(|w| length(&w).map(|(n, u)| (-n, u.to_string()))).map(|(n, u)| if u.is_empty() { Expr::rat(n) } else { unit::quantity(Expr::rat(n), &u) }) } else { w };
    // A chain has one length only if it is one edge. 2020-12-25 is a date
    if front.len() > 1 && (w.is_some() || !arrow && last.as_i64().is_some()) {
        return None;
    }
    let mut v = front.iter().map(|t| name(t.trim())).collect::<Option<Vec<_>>>()?;
    v.push(last);
    // "a 3-regular graph" is no edge from 3 to a vertex called regular
    if v.iter().any(|x| x.as_i64().is_some()) && v.iter().any(|x| x.to_string().bytes().filter(u8::is_ascii_lowercase).count() > 3) {
        return None;
    }
    for q in v.windows(2) {
        let pair = if arrow { Expr::call("Rule", q.to_vec()) } else { Expr::list(q.to_vec()) };
        out.push(match (&w, arrow) { (None, _) => pair, (Some(w), true) => Expr::list(vec![pair, w.clone()]), (Some(w), false) => Expr::list(vec![q[0].clone(), q[1].clone(), w.clone()]) });
    }
    Some(())
}
/// The last name of an edge and what stands behind it: `b`, `b 5`, `b: 5 km`, `New York (300 km)`
fn ended(t: &str) -> Option<(Expr, Option<Expr>)> {
    let t = t.replace([':', '=', '(', ')'], " ");
    let mut w: Vec<&str> = t.split_whitespace().collect();
    // "A-B takes 3"
    if let Some(k) = (1..w.len().saturating_sub(1)).find(|k| matches!(w[*k], "takes" | "take" | "is" | "are" | "costs" | "cost") && w[*k + 1].starts_with(|c: char| c.is_ascii_digit())) {
        w.remove(k);
    }
    let cut = (1..w.len()).find(|k| w[*k].strip_prefix('-').unwrap_or(w[*k]).starts_with(|c: char| c.is_ascii_digit())).unwrap_or(w.len());
    let behind = w[cut..].join(" ");
    let long = if behind.is_empty() { None } else { Some(unit::exact(&behind).or_else(|| unit::read(&behind))?) };
    Some((name(&w[..cut].join(" "))?, long))
}
/// A vertex: a number, a word, or up to three words, which become a text.
pub fn name(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.contains(' ') {
        let ok = t.split(' ').count() < 4 && t.starts_with(char::is_uppercase) && t.chars().all(|c| c.is_alphabetic() || c == ' ');
        return ok.then(|| Expr::str(t));
    }
    let ok = !t.is_empty() && t.chars().all(char::is_alphanumeric) && (t.chars().all(|c| c.is_ascii_digit()) || t.starts_with(char::is_alphabetic));
    if !ok { None } else if t.starts_with(|c: char| c.is_ascii_digit()) { quod_expr::parse(t).ok() } else { Some(Expr::sym(t)) }
}
pub fn short(e: &Expr) -> String {
    match e.args() { [v, e] => format!("a graph with {} vertices and {} edges", v.len(), e.len()), _ => "a graph".into() }
}
