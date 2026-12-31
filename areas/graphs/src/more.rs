//! More graphs by a rule, changes to one, and what can be counted or measured in it.
use crate::{net::*, options, paths, sets};
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

// ---------- made by a rule ----------
/// Every vertex with those that `f` gives for it, `n` times over.
pub fn nested(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(cx, &a[2], 0, 100)?;
    let mut last: Vec<Expr> = if a[1].is_list() { a[1].args().to_vec() } else { vec![a[1].clone()] };
    let (mut all, mut e) = (last.clone(), vec![]);
    for _ in 0..n {
        let mut new = vec![];
        for x in &last {
            let y = cx.value(&Expr::apply(a[0].clone(), vec![x.clone()]))?;
            for y in if y.is_list() { y.args().to_vec() } else { vec![y] } {
                e.push(Expr::call("Rule", vec![x.clone(), y.clone()]));
                if !all.contains(&y) { all.push(y.clone()); new.push(y) }
                if all.len() > 2000 { return cx.refuse(No::Unsupported, "This graph has more than 2000 vertices") }
            }
        }
        if new.is_empty() { break }
        last = new;
    }
    match Net::of(&all, &e) { Ok(g) => made(g), Err(m) => cx.refuse(No::Input, m) }
}
/// An arrow from one to another where `f` is true for the two; lines if it is always true both ways.
pub fn related(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[1].args();
    if v.len() > 100 { return cx.refuse(No::Unsupported, "A graph from a relation is made for up to 100 vertices") }
    let mut yes = vec![vec![false; v.len()]; v.len()];
    for i in 0..v.len() {
        for j in 0..v.len() {
            let r = cx.value(&Expr::apply(a[0].clone(), vec![v[i].clone(), v[j].clone()]))?;
            yes[i][j] = match (r.is_sym("True"), r.is_sym("False")) { (true, _) => true, (_, true) => false, _ => return cx.refuse(No::Input, say!("The relation has to be True or False for every two of these, and for {a} and {b} it is {r}", a = v[i], b = v[j], r)) };
        }
    }
    let both = (0..v.len()).all(|i| (0..i).all(|j| yes[i][j] == yes[j][i]));
    let e: Vec<Expr> = (0..v.len()).flat_map(|i| (0..v.len()).map(move |j| (i, j))).filter(|&(i, j)| yes[i][j] && (!both || i <= j)).map(|(i, j)| Expr::call(if both { "TwoWayRule" } else { "Rule" }, vec![v[i].clone(), v[j].clone()])).collect();
    match Net::of(v, &e) { Ok(g) => made(g), Err(m) => cx.refuse(No::Input, m) }
}
fn sizes(cx: &Cx, e: &Expr, most: i64) -> R<Vec<usize>> {
    if e.is_empty() { return cx.refuse(No::Input, "Write the sizes in braces, such as {3, 4}") }
    e.args().iter().map(|k| count(cx, k, 1, most)).collect()
}
/// Groups, with every two vertices of different groups joined.
fn groups(cx: &Cx, s: &[usize]) -> R {
    let n: usize = s.iter().sum();
    if n > 600 { return cx.refuse(No::Unsupported, "A complete graph of groups is made for up to 600 vertices") }
    if s.len() == 1 { return numbered(cx, n, (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).collect()) }
    let of: Vec<usize> = s.iter().enumerate().flat_map(|(k, m)| std::iter::repeat_n(k, *m)).collect();
    numbered(cx, n, (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).filter(|p| of[p.0] != of[p.1]).collect())
}
pub fn many_halves(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sizes(cx, &a[0], 600)?;
    groups(cx, &s)
}
pub fn turan(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(cx, &a[0], 1, 600)?;
    let k = count(cx, &a[1], 1, n as i64)?;
    if k == 1 { return numbered(cx, n, vec![]) }
    groups(cx, &(0..k).map(|i| n / k + (i < n % k) as usize).collect::<Vec<_>>())
}
pub fn grids(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sizes(cx, &a[0], 3000)?;
    let n = s.iter().try_fold(1usize, |p, x| p.checked_mul(*x)).filter(|n| *n <= 3000);
    let Some(n) = n else { return cx.refuse(No::Unsupported, "A grid is made for up to 3000 vertices") };
    let mut e = vec![];
    let mut step = 1;
    // The last number runs fastest, as in GridGraph[rows, columns]
    for m in s.iter().rev() {
        e.extend((0..n).filter(|k| k / step % m + 1 < *m).map(|k| (k, k + step)));
        step *= m;
    }
    numbered(cx, n, e)
}
pub fn circulant(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(cx, &a[0], 1, 1000)?;
    let j = if a[1].is_list() { sizes(cx, &a[1], 1000)? } else { vec![count(cx, &a[1], 1, 1000)?] };
    numbered(cx, n, (0..n).flat_map(|k| j.iter().map(move |j| (k, (k + j) % n))).filter(|p| p.0 != p.1).collect())
}
pub fn branching(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (count(cx, &a[0], 1, 2000)?, count(cx, &a[1], 1, 2000)?);
    numbered(cx, n, (1..n).map(|x| ((x - 1) / k, x)).collect())
}
pub fn full_tree(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, k) = (count(cx, &a[0], 1, 2000)?, count(cx, &a[1], 1, 2000)?);
    let mut n = 0usize;
    for _ in 0..l { n = n.saturating_mul(k).saturating_add(1) }
    if n > 2000 { return cx.refuse(No::Unsupported, "A tree is made for up to 2000 vertices") }
    numbered(cx, n, (1..n).map(|x| ((x - 1) / k, x)).collect())
}
pub fn knight(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, n) = (count(cx, &a[0], 1, 40)?, count(cx, &a[1], 1, 40)?);
    cx.note("The fields are numbered row by row, and two are joined if a knight jumps from one to the other");
    numbered(cx, m * n, (0..m * n).flat_map(|k| [(1i64, 2i64), (1, -2), (2, 1), (2, -1)].map(|d| (k, (k / n) as i64 + d.0, (k % n) as i64 + d.1))).filter(|p| p.1 < m as i64 && (0..n as i64).contains(&p.2)).map(|p| (p.0, p.1 as usize * n + p.2 as usize)).collect())
}

// ---------- changed ----------
fn again(cx: &Cx, v: &[Expr], e: &[Expr]) -> R {
    match Net::of(v, e) { Ok(g) => made(g), Err(m) => cx.refuse(No::Input, m) }
}
/// One edge or a list of edges.
fn listed(e: &Expr) -> Vec<Expr> {
    if e.is_list() && !e.args().iter().any(|x| x.is_atom()) && !(e.len() == 2 && sign(&e.args()[0]).is_some() && e.args()[1].is_number()) { e.args().to_vec() } else { vec![e.clone()] }
}
pub fn edge_add(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let mut all = g.edges(0..g.e.len()).args().to_vec();
    for e in listed(&a[1]) {
        let Some(p) = parts(&e) else { return cx.refuse(No::Input, say!("{e} is not an edge. Write 1 <-> 2, or 1 -> 2 with an arrow", e)) };
        // {1, 2} goes with the arrows if there are some
        all.push(if g.arrows && e.is_list() && !p.3 { let r = Expr::call("Rule", vec![p.0.clone(), p.1.clone()]); p.2.map_or(r.clone(), |w| Expr::list(vec![r, w.clone()])) } else { e.clone() });
    }
    again(cx, &g.v, &all)
}
pub fn edge_delete(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let mut stay = vec![true; g.e.len()];
    for e in listed(&a[1]) {
        match parts(&e).and_then(|p| options::edge(g, p.0, p.1)) { Some(k) => stay[k] = false, None => return cx.refuse(No::Input, say!("The graph has no edge {e}", e)) }
    }
    made(g.keep(&(0..stay.len()).filter(|k| stay[*k]).collect::<Vec<_>>()))
}
pub fn vertex_add(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let new = if a[1].is_list() { a[1].args() } else { &a[1..2] };
    again(cx, &g.v.iter().chain(new).cloned().collect::<Vec<_>>(), g.edges(0..g.e.len()).args())
}
pub fn neighbourhood(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let k = count(cx, &a[2], 0, 5000)?;
    let d = Net::steps(&g.next(true), find(cx, g, &a[1])?);
    made(part(g, &d.iter().map(|d| d.is_some_and(|d| d <= k)).collect::<Vec<_>>()))
}
pub fn reversed(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    if !g.arrows { cx.note("A graph without arrows is the same the other way round") }
    let e: Vec<Expr> = (0..g.e.len()).map(|k| { let r = Expr::call(if g.arrows { "Rule" } else { "TwoWayRule" }, vec![g.v[g.e[k].1].clone(), g.v[g.e[k].0].clone()]); g.w.get(k).map_or(r.clone(), |w| Expr::list(vec![r, g.sized(w)])) }).collect();
    again(cx, &g.v, &e)
}
/// Edges of two graphs with the names of their vertices.
fn both<'e>(cx: &Cx, a: &'e [Expr]) -> R<(&'e Net, &'e Net, Vec<Expr>, Vec<Expr>)> {
    let (g, h) = (net(cx, a)?, net(cx, &a[1..])?);
    if g.arrows != h.arrows && !g.e.is_empty() && !h.e.is_empty() { return cx.refuse(No::Input, "One of these graphs has arrows and the other has none") }
    let of = |g: &Net| (0..g.e.len()).map(|k| Expr::call(if g.arrows { "Rule" } else { "TwoWayRule" }, vec![g.v[g.e[k].0].clone(), g.v[g.e[k].1].clone()])).collect::<Vec<_>>();
    if !g.w.is_empty() || !h.w.is_empty() { return cx.refuse(No::Unsupported, "Edges with numbers are not put together, because nobody can say which number the new one has") }
    let all = (of(g), of(h));
    Ok((g, h, all.0, all.1))
}
pub fn union(cx: &mut Cx, a: &[Expr]) -> R {
    let (g, h, e, f) = both(cx, a)?;
    again(cx, &[g.v.clone(), h.v.clone()].concat(), &[e, f].concat())
}
pub fn shared(cx: &mut Cx, a: &[Expr]) -> R {
    let (g, h, e, f) = both(cx, a)?;
    again(cx, &[g.v.clone(), h.v.clone()].concat(), &e.into_iter().filter(|x| f.contains(x)).collect::<Vec<_>>())
}
pub fn less(cx: &mut Cx, a: &[Expr]) -> R {
    let (g, h, e, f) = both(cx, a)?;
    again(cx, &[g.v.clone(), h.v.clone()].concat(), &e.into_iter().filter(|x| !f.contains(x)).collect::<Vec<_>>())
}
pub fn apart(cx: &mut Cx, a: &[Expr]) -> R {
    let (g, h, ..) = both(cx, a)?;
    let n = g.v.len();
    cx.note(say!("The vertices are numbered, first those of the first graph and from {k} on those of the second", k = n + 1));
    let e = g.e.iter().copied().chain(h.e.iter().map(|e| (e.0 + n, e.1 + n))).collect::<Vec<_>>();
    if g.arrows || h.arrows { return made(Net { v: (1..=n + h.v.len()).map(whole).collect(), e, w: vec![], unit: String::new(), cap: vec![], arrows: true, look: vec![] }) }
    numbered(cx, n + h.v.len(), e)
}
/// Joined if there is a way with at most `k` edges.
pub fn power(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let k = count(cx, &a[1], 1, 5000)?;
    joined(cx, g, |d| d <= k)
}
pub fn closure(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    joined(cx, g, |_| true)
}
fn joined(cx: &Cx, g: &Net, is: impl Fn(usize) -> bool) -> R {
    let n = g.v.len();
    if n > 500 { return cx.refuse(No::Unsupported, "This graph is made for up to 500 vertices") }
    cx.spend(g.cost() * n as u64)?;
    let next = g.next(false);
    let mut e: Vec<(usize, usize)> = (0..n).flat_map(|s| Net::steps(&next, s).into_iter().enumerate().filter(|(t, d)| *t != s && (g.arrows || *t > s) && d.is_some_and(&is)).map(move |(t, _)| (s, t)).collect::<Vec<_>>()).collect();
    e.sort();
    made(Net { v: g.v.clone(), e, w: vec![], unit: String::new(), cap: vec![], arrows: g.arrows, look: vec![] })
}

// ---------- what it is ----------
pub fn is_graph(_: &mut Cx, a: &[Expr]) -> R {
    truth(a[0].as_leaf::<Net>().is_some())
}
pub fn has_arrows(cx: &mut Cx, a: &[Expr]) -> R {
    truth(net(cx, a)?.arrows)
}
pub fn has_numbers(cx: &mut Cx, a: &[Expr]) -> R {
    truth(!net(cx, a)?.w.is_empty())
}
pub fn no_loop(cx: &mut Cx, a: &[Expr]) -> R {
    truth(net(cx, a)?.e.iter().all(|e| e.0 != e.1))
}
pub fn no_edge(cx: &mut Cx, a: &[Expr]) -> R {
    truth(net(cx, a)?.e.is_empty())
}
pub fn is_full(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let n = g.v.len();
    truth(n > 0 && g.e.iter().all(|e| e.0 != e.1) && g.e.len() == n * (n - 1) / if g.arrows { 1 } else { 2 })
}
pub fn is_row(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let ends = |f: &dyn Fn(&(usize, usize)) -> usize| { let mut d = vec![0; g.v.len()]; g.e.iter().for_each(|e| d[f(e)] += 1); d.into_iter().max().unwrap_or(0) };
    let d = degrees(g);
    truth(paths::is_tree(g) && d.iter().all(|d| *d <= 2) && (!g.arrows || ends(&|e| e.0) <= 1 && ends(&|e| e.1) <= 1))
}
pub fn is_regular(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let d = degrees(g);
    if let Some(k) = d.first() {
        if d.iter().all(|x| x == k) { cx.note(say!("Every vertex has {k} edges", k = *k)) } else { cx.note(say!("The vertices have from {a} to {b} edges", a = *d.iter().min().unwrap_or(k), b = *d.iter().max().unwrap_or(k))) }
    }
    truth(d.windows(2).all(|w| w[0] == w[1]))
}
pub fn loosely(cx: &mut Cx, a: &[Expr]) -> R {
    truth(net(cx, a)?.pieces().1 <= 1)
}
pub fn has_vertex(cx: &mut Cx, a: &[Expr]) -> R {
    truth(net(cx, a)?.v.contains(&a[1]))
}
pub fn has_edge(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    match parts(&a[1]) { Some(p) => truth(options::edge(g, p.0, p.1).is_some() && (g.arrows || !p.3)), None => cx.refuse(No::Input, say!("{e} is not an edge. Write 1 <-> 2, or 1 -> 2 with an arrow", e = a[1])) }
}

// ---------- counted ----------
fn arrows_at(cx: &mut Cx, a: &[Expr], out: bool) -> R<Vec<usize>> {
    let g = net(cx, a)?;
    if !g.arrows { cx.note("This graph has no arrows, so its edges count both ways"); return Ok(degrees(g)) }
    let mut d = vec![0; g.v.len()];
    g.e.iter().for_each(|e| d[if out { e.0 } else { e.1 }] += 1);
    Ok(d)
}
fn told(cx: &mut Cx, a: &[Expr], out: bool) -> R {
    let d = arrows_at(cx, a, out)?;
    let g = net(cx, a)?;
    if a.len() > 1 { return done(whole(d[find(cx, g, &a[1])?])) }
    in_order(cx, g);
    done(Expr::list(d.into_iter().map(whole).collect()))
}
pub fn into(cx: &mut Cx, a: &[Expr]) -> R { told(cx, a, false) }
pub fn out(cx: &mut Cx, a: &[Expr]) -> R { told(cx, a, true) }
pub fn index(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    done(whole(find(cx, g, &a[1])? + 1))
}
/// Rows stand for the vertices and columns for the edges; an arrow is -1 where it begins and 1 where it ends.
pub fn incidence(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let (n, m) = (g.v.len(), g.e.len());
    if n * m > 40_000 { return cx.refuse(No::Unsupported, "This table would have more than 40,000 numbers") }
    let mut t = vec![vec![0i64; m]; n];
    for (k, &(x, y)) in g.e.iter().enumerate() {
        if x == y { t[x][k] = if g.arrows { 0 } else { 2 } } else { (t[x][k], t[y][k]) = (if g.arrows { -1 } else { 1 }, 1) }
    }
    cx.note(say!("Rows stand for {v} and columns for {e}, in this order", v = Expr::list(g.v.clone()), e = g.edges(0..m)));
    table(t)
}
fn table(t: Vec<Vec<i64>>) -> R {
    done(Expr::list(t.into_iter().map(|r| Expr::list(r.into_iter().map(Expr::from).collect())).collect()))
}
pub fn kirchhoff(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "This matrix")?;
    let n = g.v.len();
    if n > 200 { return cx.refuse(No::Unsupported, "The matrix of a graph is shown for up to 200 vertices") }
    let mut t = vec![vec![0i64; n]; n];
    for &(x, y) in g.e.iter().filter(|e| e.0 != e.1) { t[x][x] += 1; t[y][y] += 1; t[x][y] -= 1; t[y][x] -= 1 }
    cx.note(say!("Rows and columns stand for {v}, in this order", v = Expr::list(g.v.clone())));
    table(t)
}
pub fn weighted(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let n = g.v.len();
    if n > 200 { return cx.refuse(No::Unsupported, "The matrix of a graph is shown for up to 200 vertices") }
    let mut t = vec![vec![Expr::from(0); n]; n];
    for (k, &(x, y)) in g.e.iter().enumerate() {
        t[x][y] = g.sized(&g.long(k));
        if !g.arrows { t[y][x] = t[x][y].clone() }
    }
    if g.w.is_empty() { cx.note("The edges have no numbers, so each counts 1") }
    cx.note(say!("Rows and columns stand for {v}, in this order", v = Expr::list(g.v.clone())));
    done(Expr::list(t.into_iter().map(Expr::list).collect()))
}
/// A table with the number of each edge, and Infinity where there is none.
pub fn from_weights(cx: &mut Cx, a: &[Expr]) -> R {
    let rows = a[0].args();
    let n = rows.len();
    if n == 0 || rows.iter().any(|r| !r.is_list() || r.len() != n) { return cx.refuse(No::Input, "The matrix of a graph has as many rows as columns, with a number for an edge and Infinity where there is none") }
    let at = |i: usize, j: usize| rows[i].at(j).unwrap_or(Expr::sym("Infinity"));
    let both = (0..n).all(|i| (0..i).all(|j| at(i, j) == at(j, i)));
    let e: Vec<Expr> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).filter(|&(i, j)| (!both || i <= j) && !at(i, j).is_sym("Infinity")).map(|(i, j)| Expr::list(vec![Expr::call(if both { "TwoWayRule" } else { "Rule" }, vec![whole(i + 1), whole(j + 1)]), at(i, j)])).collect();
    if e.iter().any(|e| e.args()[1].as_real().is_some()) { cx.rests_on(Basis::Machine) }
    again(cx, &(1..=n).map(whole).collect::<Vec<_>>(), &e)
}

// ---------- measured ----------
fn farthest(cx: &Cx, g: &Net, s: usize) -> R<Option<Rat>> {
    positive(cx, g)?;
    Ok(paths::far(cx, g, &g.next(false), s)?.into_iter().map(|d| d.map(|d| d.0)).collect::<Option<Vec<_>>>().and_then(|v| v.into_iter().max()))
}
pub fn eccentricity(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let k = find(cx, g, &a[1])?;
    done(farthest(cx, g, k)?.map_or(Expr::sym("Infinity"), |d| g.sized(&d)))
}
pub fn periphery(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let d = (0..g.v.len()).map(|k| farthest(cx, g, k)).collect::<R<Vec<_>>>()?;
    if d.iter().any(Option::is_none) { return cx.refuse(No::Undefined, "Not every vertex of this graph can be reached from every other, so none is the farthest from the middle") }
    let m = d.iter().max().cloned().flatten();
    done(g.names((0..d.len()).filter(|k| d[*k] == m)))
}
pub fn mean_distance(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    positive(cx, g)?;
    let n = g.v.len();
    if n < 2 { return cx.refuse(No::Undefined, "Distances need two vertices or more") }
    let next = g.next(false);
    let mut all = Rat::zero();
    for s in 0..n {
        for d in paths::far(cx, g, &next, s)? {
            let Some(d) = d else { return done(Expr::sym("Infinity")) };
            all = &all + &d.0;
        }
    }
    done(g.sized(&(&all / &Rat::from((n * (n - 1)) as i64))))
}
pub fn local_clustering(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "This share")?;
    cx.spend(g.cost() * degrees(g).into_iter().max().unwrap_or(0) as u64)?;
    in_order(cx, g);
    cx.note("A vertex with fewer than two neighbours counts 0");
    let near = sets::near(g);
    done(Expr::list((0..near.len()).map(|x| sets::friends(&near, x)).map(|(j, all)| if all == 0 { Expr::from(0) } else { Expr::frac(j, all) }).collect()))
}
pub fn mean_clustering(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "This share")?;
    if g.v.is_empty() { return cx.refuse(No::Undefined, "A graph without vertices has no such mean") }
    cx.spend(g.cost() * degrees(g).into_iter().max().unwrap_or(0) as u64)?;
    cx.note("A vertex with fewer than two neighbours counts 0");
    let near = sets::near(g);
    let all = (0..near.len()).map(|x| sets::friends(&near, x)).filter(|x| x.1 > 0).fold(Rat::zero(), |s, x| &s + &(&Rat::from(x.0) / &Rat::from(x.1)));
    done(Expr::rat(&all / &Rat::from(near.len() as i64)))
}
/// What is left when vertices with fewer than k neighbours go, again and again.
pub fn core(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "The core")?;
    let k = count(cx, &a[1], 0, 5000)?;
    cx.spend(g.cost() * 4)?;
    let near = sets::near(g);
    let mut d: Vec<usize> = near.iter().map(Vec::len).collect();
    let mut stay = vec![true; near.len()];
    let mut todo: Vec<usize> = (0..near.len()).filter(|x| d[*x] < k).collect();
    while let Some(x) = todo.pop() {
        if !std::mem::replace(&mut stay[x], false) { continue }
        for &y in &near[x] { d[y] -= 1; if stay[y] && d[y] < k { todo.push(y) } }
    }
    let h = part(g, &stay);
    let (of, n) = h.pieces();
    let mut all: Vec<Vec<usize>> = vec![vec![]; n];
    of.iter().enumerate().for_each(|(x, p)| all[*p].push(x));
    all.sort_by_key(|p| (std::cmp::Reverse(p.len()), p.first().copied()));
    done(Expr::list(all.into_iter().map(|p| h.names(p)).collect()))
}
pub fn loose_parts(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let (of, n) = g.pieces();
    let mut all: Vec<Vec<usize>> = vec![vec![]; n];
    of.iter().enumerate().for_each(|(x, p)| all[*p].push(x));
    all.sort_by_key(|p| (std::cmp::Reverse(p.len()), p.first().copied()));
    done(Expr::list(all.into_iter().map(|p| g.names(p)).collect()))
}
/// How often one comes to a vertex on long walks: the eigenvector of the largest eigenvalue, with the sum 1.
pub fn eigen(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "This number")?;
    if g.v.is_empty() || g.e.is_empty() || g.pieces().1 > 1 { return cx.refuse(No::Undefined, "This number needs a graph in one piece with an edge at least; otherwise it is not settled") }
    let n = g.v.len();
    let next = g.next(false);
    let mut x = vec![1.0 / n as f64; n];
    // One more at each vertex, so that the walk does not swing between two sides
    for _ in 0..100_000 {
        cx.spend(g.cost())?;
        let y: Vec<f64> = (0..n).map(|k| x[k] + next[k].iter().map(|y| x[y.0]).sum::<f64>()).collect();
        let s: f64 = y.iter().sum();
        let y: Vec<f64> = y.into_iter().map(|v| v / s).collect();
        let far = x.iter().zip(&y).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        x = y;
        if far < 1e-15 {
            cx.rests_on(Basis::Machine);
            in_order(cx, g);
            return done(Expr::list(x.into_iter().map(|v| Expr::real((v * 1e10).round() / 1e10)).collect()));
        }
    }
    cx.refuse(No::Unsupported, "The numbers did not settle")
}
/// How many vertices have to go until the graph falls apart, by the theorem of Menger: every two that are not joined have so
/// many ways between them that share no vertex.
pub fn vertex_cut(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let n = g.v.len();
    if n < 2 { return done(0) }
    let near: std::collections::HashSet<(usize, usize)> = g.e.iter().flat_map(|&(x, y)| if g.arrows { vec![(x, y)] } else { vec![(x, y), (y, x)] }).collect();
    // Each vertex is an arrow that lets 1 through, from its way in to its way out
    let mut e: Vec<(usize, usize, i64)> = (0..n).map(|k| (2 * k, 2 * k + 1, 1)).chain(near.iter().filter(|p| p.0 != p.1).map(|p| (2 * p.0 + 1, 2 * p.1, n as i64))).collect();
    e.sort();
    let h = Net { v: (0..2 * n).map(whole).collect(), e: e.iter().map(|e| (e.0, e.1)).collect(), w: e.iter().map(|e| Rat::from(e.2)).collect(), unit: String::new(), cap: vec![], arrows: true, look: vec![] };
    let mut best: Option<(Rat, Vec<usize>)> = None;
    for s in 0..n {
        // One of the first k + 1 vertices is not in a smallest cut of k
        if best.as_ref().is_some_and(|b| Rat::from(s as i64) > b.0) { break }
        for t in (0..n).filter(|t| *t != s && (g.arrows || *t > s)) {
            for (s, t) in if g.arrows { vec![(s, t), (t, s)] } else { vec![(s, t)] } {
                if near.contains(&(s, t)) { continue }
                let (f, side) = sets::flow(cx, &h, 2 * s + 1, 2 * t)?;
                if best.as_ref().is_none_or(|b| f < b.0) { best = Some((f, (0..n).filter(|k| side[2 * k] && !side[2 * k + 1]).collect())) }
            }
        }
    }
    match best {
        None => { cx.note("Every vertex is joined with every other, so it never falls apart; by agreement the number is one less than that of the vertices"); done(whole(n - 1)) }
        Some((f, cut)) => { if !cut.is_empty() { cx.note(say!("It falls apart without these vertices: {cut}", cut = g.names(cut))) } done(Expr::rat(f)) }
    }
}
/// The least that has to be cut so that the graph is in two parts, and the parts.
pub fn cut(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "The smallest cut")?;
    positive(cx, g)?;
    if g.v.len() < 2 { return cx.refuse(No::Undefined, "A graph needs two vertices to be cut in two") }
    let mut best: Option<(Rat, Vec<bool>)> = None;
    for t in 1..g.v.len() {
        let f = sets::flow(cx, g, 0, t)?;
        if best.as_ref().is_none_or(|b| f.0 < b.0) { best = Some(f) }
    }
    let Some((f, side)) = best else { return cx.refuse(No::Undefined, "There is no cut") };
    cx.note("What the cut edges let through together, then the two parts");
    let mut p = [false, true].map(|s| (0..side.len()).filter(|k| side[*k] == s).collect::<Vec<_>>());
    p.sort_by_key(|p| (p.len(), p.first().copied()));
    done(Expr::list(vec![Expr::rat(f), Expr::list(p.into_iter().map(|p| g.names(p)).collect())]))
}
/// As few edges as can be so that every vertex has one: a largest matching, and one more for each vertex that is left.
pub fn edge_cover(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "An edge cover")?;
    let near = sets::near(g);
    if let Some(k) = near.iter().position(Vec::is_empty) { return cx.refuse(No::Undefined, say!("No edge ends at {v}, so no edges cover every vertex", v = g.v[k])) }
    cx.spend(g.cost() * g.v.len() as u64)?;
    let m = sets::matching(&near);
    let mut e: Vec<(usize, usize)> = (0..m.len()).filter(|k| m[*k] != usize::MAX && *k < m[*k]).map(|k| (k, m[k])).chain((0..m.len()).filter(|k| m[*k] == usize::MAX).map(|k| (k.min(near[k][0]), k.max(near[k][0])))).collect();
    e.sort();
    done(Expr::list(e.into_iter().map(|p| g.names([p.0, p.1])).collect()))
}
/// Ways that come to no vertex twice, the short ones first.
pub fn ways(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let (s, t) = (find(cx, g, &a[1])?, find(cx, g, &a[2])?);
    let long = if a[3].is_sym("Infinity") { g.v.len() } else { count(cx, &a[3], 1, 5000)? };
    let many = if a[4].is_sym("All") { usize::MAX } else { count(cx, &a[4], 1, 10_000)? };
    if s == t { return cx.refuse(No::Input, "A way goes from one vertex to another one") }
    let next = g.next(false);
    // A step is worth a try only where the end can still be reached in time
    let mut back = vec![vec![]; g.v.len()];
    next.iter().enumerate().for_each(|(x, l)| l.iter().for_each(|y| back[y.0].push((x, y.1))));
    let left = Net::steps(&back, t);
    let mut all: Vec<Vec<usize>> = vec![];
    for most in left[s].unwrap_or(usize::MAX)..=long.min(g.v.len()) {
        let mut path = vec![s];
        let mut at = vec![0];
        while let Some(&x) = path.last() {
            cx.spend(5)?;
            let k = at.len() - 1;
            if x == t && path.len() == most + 1 { all.push(path.clone()); if all.len() >= many { break } }
            let step = if x == t || path.len() > most { None } else { next[x].get(at[k]) };
            match step {
                Some(&(y, _)) => { at[k] += 1; if !path.contains(&y) && left[y].is_some_and(|d| path.len() + d <= most) { path.push(y); at.push(0) } }
                None => { path.pop(); at.pop(); }
            }
        }
        if all.len() >= many { break }
        if all.len() > 10_000 { return cx.refuse(No::Unsupported, "There are more than 10,000 such ways") }
    }
    if many != usize::MAX && all.len() == many { cx.note("There may be more; FindPath[g, a, b, Infinity, All] finds every one") }
    done(Expr::list(all.into_iter().map(|p| g.names(p)).collect()))
}
