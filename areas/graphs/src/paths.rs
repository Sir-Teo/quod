//! Ways: shortest ones, distances, trees, rounds through every edge or every vertex, and an order that follows the arrows.
use crate::net::*;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Length of the shortest way from `s` to every vertex, and the edge and vertex before it.
type Ways = Vec<Option<(Rat, usize)>>;
/// By Dijkstra. Every edge counts 1 if none has a length; then this finds the fewest edges.
pub fn far(cx: &Cx, g: &Net, next: &[Vec<(usize, usize)>], s: usize) -> R<Ways> {
    cx.spend(g.cost())?;
    let mut d: Ways = vec![None; next.len()];
    let mut todo = std::collections::BTreeSet::from([(Rat::zero(), s)]);
    d[s] = Some((Rat::zero(), s));
    while let Some((n, x)) = todo.pop_first() {
        for &(y, k) in &next[x] {
            let m = &n + &g.long(k);
            if d[y].as_ref().is_none_or(|o| m < o.0) {
                if let Some(o) = d[y].take() {
                    todo.remove(&(o.0, y));
                }
                todo.insert((m.clone(), y));
                d[y] = Some((m, x));
            }
        }
    }
    Ok(d)
}
fn way(d: &Ways, s: usize, t: usize) -> Vec<usize> {
    let mut v = vec![];
    let mut at = t;
    while let Some((_, p)) = &d[at] {
        v.push(at);
        if at == s {
            break;
        }
        at = *p;
    }
    v.reverse();
    v
}
/// By Bellman and Ford, for arrows of which some have a negative length. `to` is where the way ends, `None` for all vertices.
fn far_below(cx: &Cx, g: &Net, s: usize, to: Option<usize>) -> R<Ways> {
    let n = g.v.len();
    cx.spend(g.cost() * n as u64)?;
    let mut d: Ways = vec![None; n];
    d[s] = Some((Rat::zero(), s));
    // Without a ring that makes ways shorter nothing changes any more after as many rounds as there are vertices
    let mut still = None;
    for _ in 0..=n {
        still = None;
        for (k, &(x, y)) in g.e.iter().enumerate() {
            let Some(m) = d[x].as_ref().map(|o| &o.0 + &g.long(k)) else { continue };
            if d[y].as_ref().is_none_or(|o| m < o.0) {
                d[y] = Some((m, x));
                still = Some(y);
            }
        }
        if still.is_none() { return Ok(d) }
    }
    let next = g.next(false);
    if still.is_some_and(|x| to.is_none_or(|t| Net::steps(&next, x)[t].is_some())) {
        return cx.refuse(No::Undefined, "There is no shortest way: the arrows go round in a ring whose lengths add up to less than 0, so every further round makes the way shorter");
    }
    Ok(d)
}
/// The shortest ways from one vertex, whatever the lengths are.
fn ways(cx: &Cx, g: &Net, s: usize, to: Option<usize>) -> R<Ways> {
    if g.w.iter().any(Rat::is_neg) {
        if !g.arrows {
            return cx.refuse(No::Undefined, "An edge without an arrow has a negative length. One could go there and back on it for ever, and the way would become shorter each time");
        }
        return far_below(cx, g, s, to);
    }
    far(cx, g, &g.next(false), s)
}
fn between(cx: &Cx, a: &[Expr]) -> R<(Vec<usize>, Option<Rat>, Ways)> {
    let g = net(cx, a)?;
    let (s, t) = (find(cx, g, &a[1])?, find(cx, g, &a[2])?);
    let d = ways(cx, g, s, Some(t))?;
    Ok((way(&d, s, t), d[t].as_ref().map(|x| x.0.clone()), d))
}
/// All shortest ways that end in t, up to `most`, by going back along edges on which the distance fits.
fn all_ways(g: &Net, d: &Ways, s: usize, t: usize, most: usize) -> Vec<Vec<usize>> {
    let (mut out, mut todo) = (vec![], vec![vec![t]]);
    while let Some(w) = todo.pop() {
        let at = w[w.len() - 1];
        if at == s {
            out.push(w.into_iter().rev().collect());
            if out.len() == most { break }
            continue;
        }
        let fits = |x: usize, k: usize| d[x].as_ref().zip(d[at].as_ref()).is_some_and(|(a, b)| &a.0 + &g.long(k) == b.0);
        for (k, &(x, y)) in g.e.iter().enumerate() {
            for (p, q) in [(x, y), (y, x)] {
                if q == at && p != q && (!g.arrows || p == x) && fits(p, k) { todo.push(w.iter().copied().chain([p]).collect()) }
            }
        }
    }
    out.sort();
    out
}
pub fn path(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, long, d) = between(cx, a)?;
    let g = net(cx, a)?;
    match long {
        None => cx.note(if g.arrows { "There is no way that follows the arrows" } else { "There is no way between them" }),
        Some(l) if g.w.is_empty() => cx.note(say!("Its length is {n} edges", n = l.to_i64().unwrap_or(0))),
        Some(l) => cx.note(say!("Its length is {n}", n = g.sized(&l))),
    }
    // With lengths of 0 or less one could go round without end, so there the others are not looked for
    if w.len() > 1 && !g.w.iter().any(|l| l.is_neg() || l.is_zero()) {
        const MOST: usize = 7;
        cx.spend(g.cost() * (MOST * w.len()) as u64)?;
        let mut all = all_ways(g, &d, w[0], w[w.len() - 1], MOST);
        let n = all.len();
        all.retain(|v| *v != w);
        cx.note(match n { 1 => say!("No other way is as short"), MOST => say!("There are {n} ways or more that are as short", n), _ => say!("As short as this: {more}", more = Expr::list(all.into_iter().map(|v| g.names(v)).collect())) });
    } else if w.len() > 1 {
        cx.note("There may be others as short");
    }
    done(g.names(w))
}
/// How far every vertex is from one of them.
pub fn from_one(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let d = ways(cx, g, find(cx, g, &a[1])?, None)?;
    if d.iter().any(Option::is_none) {
        cx.note("Infinity stands where no way leads");
    }
    done(by_vertex(g, d.iter().map(|d| d.as_ref().map_or(Expr::sym("Infinity"), |d| g.sized(&d.0)))))
}
pub fn distance(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, long, _) = between(cx, a)?;
    let g = net(cx, a)?;
    match long { None => { cx.note("There is no way between them"); done(Expr::sym("Infinity")) } Some(l) => done(g.sized(&l)) }
}
pub fn connected(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    // From one vertex to all, and from all to this one
    let all = |next: &[Vec<(usize, usize)>]| g.v.is_empty() || Net::steps(next, 0).iter().all(Option::is_some);
    let mut back = vec![vec![]; g.v.len()];
    g.e.iter().enumerate().for_each(|(k, e)| back[e.1].push((e.0, k)));
    truth(all(&g.next(false)) && (!g.arrows || all(&back)))
}
/// The longest shortest way from each vertex, `None` where one of them cannot be reached.
fn reach(cx: &mut Cx, a: &[Expr]) -> R<Vec<Option<Rat>>> {
    let g = net(cx, a)?;
    positive(cx, g)?;
    if g.v.is_empty() {
        return cx.refuse(No::Undefined, "A graph without vertices has no distances");
    }
    let next = g.next(false);
    cx.spend(g.cost() * g.v.len() as u64)?;
    (0..g.v.len()).map(|s| Ok(far(cx, g, &next, s)?.into_iter().map(|x| x.map(|x| x.0)).collect::<Option<Vec<_>>>().and_then(|v| v.into_iter().max()))).collect()
}
pub fn diameter(cx: &mut Cx, a: &[Expr]) -> R {
    let r = reach(cx, a)?;
    let g = net(cx, a)?;
    match r.into_iter().collect::<Option<Vec<_>>>().and_then(|v| v.into_iter().max()) { Some(m) => done(g.sized(&m)), None => done(Expr::sym("Infinity")) }
}
pub fn radius(cx: &mut Cx, a: &[Expr]) -> R {
    let r = reach(cx, a)?;
    let g = net(cx, a)?;
    match r.into_iter().flatten().min() { Some(m) => done(g.sized(&m)), None => done(Expr::sym("Infinity")) }
}
pub fn center(cx: &mut Cx, a: &[Expr]) -> R {
    let r = reach(cx, a)?;
    let g = net(cx, a)?;
    let Some(m) = r.iter().flatten().min() else { return cx.refuse(No::Undefined, "No vertex of this graph reaches all others, so none is in the middle") };
    cx.note(say!("From there every vertex is at most {m} away", m = g.sized(m)));
    done(g.names((0..r.len()).filter(|k| r[*k].as_ref() == Some(m))))
}
pub fn distances(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    positive(cx, g)?;
    if g.v.len() > 100 {
        return cx.refuse(No::Unsupported, "The table of distances is shown for up to 100 vertices");
    }
    let next = g.next(false);
    let mut m = vec![];
    for s in 0..g.v.len() {
        m.push(Expr::list(far(cx, g, &next, s)?.into_iter().map(|d| d.map_or(Expr::sym("Infinity"), |d| g.sized(&d.0))).collect()));
    }
    cx.note(say!("Rows and columns stand for {v}, in this order", v = Expr::list(g.v.clone())));
    done(Expr::list(m))
}
/// By Tarjan where there are arrows: parts in which one can go from every vertex to every other.
pub fn component_count(cx: &mut Cx, a: &[Expr]) -> R {
    match components(cx, a)? { quod_area::Out::Done(e) => done(Expr::from(e.args().len() as i64)), o => Ok(o) }
}
pub fn components(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let of = if g.arrows { strong(g) } else { g.pieces().0 };
    let mut v: Vec<Vec<usize>> = vec![vec![]; of.iter().max().map_or(0, |m| m + 1)];
    of.iter().enumerate().for_each(|(k, p)| v[*p].push(k));
    v.sort_by_key(|p| (std::cmp::Reverse(p.len()), p.first().copied()));
    if g.arrows {
        cx.note("Inside of a part one can go from every vertex to every other along the arrows");
    }
    done(Expr::list(v.into_iter().map(|p| g.names(p)).collect()))
}
fn strong(g: &Net) -> Vec<usize> {
    let n = g.v.len();
    let next = g.next(false);
    let (mut low, mut seen, mut of) = (vec![0; n], vec![0; n], vec![usize::MAX; n]);
    let (mut stack, mut time, mut parts) = (vec![], 0, 0);
    for s in 0..n {
        if seen[s] > 0 {
            continue;
        }
        let mut walk = vec![(s, 0)];
        while let Some(&mut (x, ref mut k)) = walk.last_mut() {
            if *k == 0 {
                time += 1;
                (seen[x], low[x]) = (time, time);
                stack.push(x);
            }
            if let Some(&(y, _)) = next[x].get(*k) {
                *k += 1;
                if seen[y] == 0 { walk.push((y, 0)) } else if of[y] == usize::MAX { low[x] = low[x].min(seen[y]) }
                continue;
            }
            // A vertex without a way out comes here with k = 0 only once, because it is taken off now
            walk.pop();
            if let Some(&(p, _)) = walk.last() {
                low[p] = low[p].min(low[x]);
            }
            if low[x] == seen[x] {
                while let Some(y) = stack.pop() {
                    of[y] = parts;
                    if y == x {
                        break;
                    }
                }
                parts += 1;
            }
        }
    }
    of
}
/// Vertices, or edges, without which the graph falls apart into more pieces: each is taken away in turn.
fn weak(cx: &mut Cx, a: &[Expr], edges: bool) -> R {
    let g = lines(cx, a, "What holds a graph together")?;
    let n = if edges { g.e.len() } else { g.v.len() };
    cx.spend(g.cost() * n as u64)?;
    let before = g.pieces().1;
    let falls = |k: usize| {
        if edges {
            return g.keep(&(0..g.e.len()).filter(|j| *j != k).collect::<Vec<_>>()).pieces().1 > before;
        }
        // The vertex stays as a piece of its own
        let h = g.keep(&(0..g.e.len()).filter(|j| g.e[*j].0 != k && g.e[*j].1 != k).collect::<Vec<_>>());
        h.pieces().1 - 1 > before
    };
    let v: Vec<usize> = (0..n).filter(|k| falls(*k)).collect();
    done(if edges { g.edges(v) } else { g.names(v) })
}
pub fn cuts(cx: &mut Cx, a: &[Expr]) -> R {
    weak(cx, a, false)
}
pub fn bridges(cx: &mut Cx, a: &[Expr]) -> R {
    weak(cx, a, true)
}

// ---------- trees ----------
pub fn is_tree(g: &Net) -> bool {
    !g.v.is_empty() && g.e.len() + 1 == g.v.len() && g.pieces().1 == 1
}
pub fn tree(cx: &mut Cx, a: &[Expr]) -> R {
    truth(is_tree(net(cx, a)?))
}
pub fn acyclic(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    truth(if g.arrows { ordered(g).len() == g.v.len() } else { g.e.len() + g.pieces().1 == g.v.len() })
}
/// By Kruskal: the shortest edges first, unless they close a ring.
pub fn spanning(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "A spanning tree")?;
    let mut order: Vec<usize> = (0..g.e.len()).collect();
    order.sort_by_key(|k| g.long(*k));
    let mut of: Vec<usize> = (0..g.v.len()).collect();
    fn top(of: &mut [usize], mut x: usize) -> usize { while of[x] != x { of[x] = of[of[x]]; x = of[x] } x }
    let mut keep = vec![];
    for k in order {
        let (x, y) = (top(&mut of, g.e[k].0), top(&mut of, g.e[k].1));
        if x != y {
            of[x] = y;
            keep.push(k);
        }
    }
    if keep.len() + 1 < g.v.len() {
        return cx.refuse(No::Undefined, "This graph is not in one piece, so no tree joins all of its vertices");
    }
    keep.sort();
    let all = keep.iter().fold(Rat::zero(), |s, k| &s + &g.long(*k));
    if g.w.is_empty() {
        cx.note("The edges have no lengths, so every tree through all vertices is as short as this one");
    } else {
        cx.note(say!("All together it is {all} long, and no tree through all vertices is shorter", all = g.sized(&all)));
    }
    made(g.keep(&keep))
}
/// By the theorem of Kirchhoff: a determinant, worked out in fractions.
pub fn trees(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "The number of spanning trees")?;
    let n = g.v.len();
    if n > 60 {
        return cx.refuse(No::Unsupported, "Spanning trees are counted for up to 60 vertices");
    }
    if n < 2 {
        return done(n as i64);
    }
    cx.spend(100 * (n * n * n) as u64)?;
    let mut m = vec![vec![Rat::zero(); n]; n];
    for &(x, y) in g.e.iter().filter(|e| e.0 != e.1) {
        for (i, j, s) in [(x, x, 1), (y, y, 1), (x, y, -1), (y, x, -1)] {
            m[i][j] = &m[i][j] + &Rat::from(s);
        }
    }
    let mut det = Rat::one();
    for k in 0..n - 1 {
        let Some(p) = (k..n - 1).find(|i| !m[*i][k].is_zero()) else { return done(0) };
        if p != k {
            m.swap(p, k);
            det = -det;
        }
        det = &det * &m[k][k];
        for i in k + 1..n - 1 {
            let f = &m[i][k] / &m[k][k];
            for j in k..n - 1 {
                m[i][j] = &m[i][j] - &(&f * &m[k][j]);
            }
        }
    }
    done(Expr::rat(det))
}

// ---------- order ----------
/// As many vertices as can stand in a row so that all arrows point forwards, the smallest first where there is a choice.
fn ordered(g: &Net) -> Vec<usize> {
    let next = g.next(false);
    let mut open = vec![0; g.v.len()];
    g.e.iter().for_each(|e| open[e.1] += 1);
    let mut free: std::collections::BTreeSet<usize> = (0..open.len()).filter(|k| open[*k] == 0).collect();
    let mut out = vec![];
    while let Some(x) = free.pop_first() {
        out.push(x);
        for &(y, _) in &next[x] {
            open[y] -= 1;
            if open[y] == 0 {
                free.insert(y);
            }
        }
    }
    out
}
pub fn order(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    if !g.arrows && !g.e.is_empty() {
        return cx.refuse(No::Input, "An order needs arrows that say what comes first: a->b, b->c");
    }
    let v = ordered(g);
    if v.len() < g.v.len() {
        let mut ring = ring(g).unwrap_or_default();
        ring.extend(ring.first().copied());
        return cx.refuse(No::Undefined, say!("There is no such order, because the arrows go round in a ring: {ring}", ring = g.names(ring)));
    }
    cx.note("There may be other orders that fit");
    done(g.names(v))
}
/// A ring with as few edges as there can be. For every edge: the shortest way back from its end to its start without it.
fn ring(g: &Net) -> Option<Vec<usize>> {
    let next = g.next(false);
    let mut best: Option<Vec<usize>> = None;
    for (k, &(x, y)) in g.e.iter().enumerate() {
        let mut from = vec![usize::MAX; next.len()];
        from[y] = y;
        let mut todo = std::collections::VecDeque::from([y]);
        while let Some(p) = todo.pop_front() {
            for &(q, j) in &next[p] {
                if j != k && from[q] == usize::MAX {
                    from[q] = p;
                    todo.push_back(q);
                }
            }
        }
        if from[x] != usize::MAX {
            let (mut v, mut at) = (vec![x], x);
            while at != y {
                at = from[at];
                v.push(at);
            }
            v.reverse();
            if best.as_ref().is_none_or(|b| v.len() < b.len()) {
                best = Some(v);
            }
        }
    }
    best
}
pub fn girth(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    cx.spend(g.cost() * g.e.len() as u64)?;
    match ring(g) { Some(r) => done(whole(r.len())), None => { cx.note("There is no ring in it"); done(Expr::sym("Infinity")) } }
}
pub fn cycle(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    cx.spend(g.cost() * g.e.len() as u64)?;
    match ring(g) {
        Some(mut r) => { r.push(r[0]); cx.note("No ring in it has fewer edges"); done(g.names(r)) }
        None => { cx.note("There is no ring in it"); done(Expr::list(vec![])) }
    }
}

// ---------- every edge once ----------
/// By Hierholzer. `Err` says why there is none.
fn trail(g: &Net) -> Result<Vec<usize>, quod_area::Say> {
    let n = g.v.len();
    let (mut out, mut into) = (vec![0i64; n], vec![0i64; n]);
    g.e.iter().for_each(|e| { out[e.0] += 1; into[e.1] += 1 });
    let all: Vec<i64> = (0..n).map(|k| out[k] + into[k]).collect();
    let start = if g.arrows {
        let off: Vec<usize> = (0..n).filter(|k| out[*k] != into[*k]).collect();
        let first = off.iter().find(|k| out[**k] == into[**k] + 1);
        match (off.len(), first) { (0, _) => None, (2, Some(s)) if off.iter().any(|k| into[*k] == out[*k] + 1) => Some(*s), _ => return Err(say!("At {v} the numbers of arrows out and in differ. At most two vertices may differ, by one, the start and the end", v = g.names(off))) }
    } else {
        let odd: Vec<usize> = (0..n).filter(|k| all[*k] % 2 == 1).collect();
        if odd.len() > 2 {
            return Err(say!("{k} vertices have an odd number of edges: {v}. More than two are too many, because every vertex that is passed uses its edges in pairs", k = odd.len(), v = g.names(odd.iter().copied())));
        }
        odd.first().copied()
    };
    let Some(s) = start.or_else(|| (0..n).find(|k| all[*k] > 0)) else { return Err("There are no edges".into()) };
    let next = g.next(false);
    let (mut used, mut at) = (vec![false; g.e.len()], vec![0; n]);
    let (mut walk, mut v) = (vec![s], vec![]);
    while let Some(&x) = walk.last() {
        match next[x].get(at[x]) {
            Some(&(y, k)) => { at[x] += 1; if !std::mem::replace(&mut used[k], true) { walk.push(y) } }
            None => v.extend(walk.pop()),
        }
    }
    v.reverse();
    if v.len() == g.e.len() + 1 { Ok(v) } else { Err("The edges are not all in one piece".into()) }
}
pub fn euler(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    match trail(g) {
        Ok(v) => { cx.note(if v.first() == v.last() { "It ends where it began" } else { "It ends at another vertex than it began" }); done(g.names(v)) }
        Err(why) => { cx.note(why); done(Expr::list(vec![])) }
    }
}
pub fn traceable(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let t = trail(g);
    match &t { Ok(v) => cx.note(say!("One way: {v}", v = g.names(v.iter().copied()))), Err(why) => cx.note(why.clone()) }
    truth(t.is_ok())
}
pub fn eulerian(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    match trail(g) {
        Err(why) => { cx.note(why); truth(false) }
        Ok(v) if v.first() != v.last() => { cx.note("One can go along every edge once, but does not come back to the start"); truth(false) }
        Ok(v) => { cx.note(say!("One round: {v}", v = g.names(v))); truth(true) }
    }
}

// ---------- every vertex once ----------
/// A round through all vertices, with a limit for the search: `Err` if it is used up.
fn round(cx: &Cx, g: &Net) -> R<Result<Option<Vec<usize>>, ()>> {
    let n = g.v.len();
    if n < 3 {
        return Ok(Ok(None));
    }
    let next = g.next(false);
    if next.iter().any(|l| l.iter().filter(|x| x.0 < n).count() < if g.arrows { 1 } else { 2 }) || g.pieces().1 > 1 {
        return Ok(Ok(None));
    }
    let mut left = 200_000u32;
    let (mut path, mut at, mut on) = (vec![0], vec![0], vec![false; n]);
    on[0] = true;
    while let Some(&x) = path.last() {
        cx.spend(10)?;
        left -= 1;
        if left == 0 {
            return Ok(Err(()));
        }
        let k = at.len() - 1;
        if path.len() == n && next[x].iter().any(|y| y.0 == 0) {
            path.push(0);
            return Ok(Ok(Some(path)));
        }
        // Where the fewest ways lead on comes first
        let open = |y: usize| next[y].iter().filter(|z| !on[z.0]).count();
        let mut go: Vec<usize> = next[x].iter().map(|y| y.0).filter(|y| !on[*y]).collect();
        go.dedup();
        go.sort_by_key(|y| (open(*y), *y));
        match go.get(at[k]) {
            Some(&y) => { at[k] += 1; path.push(y); at.push(0); on[y] = true }
            None => { on[x] = false; path.pop(); at.pop(); }
        }
    }
    Ok(Ok(None))
}
pub fn hamilton(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    match round(cx, g)? {
        Ok(Some(v)) => done(g.names(v)),
        Ok(None) => { cx.note("There is no such round: all ways were tried, or a vertex has too few edges"); done(Expr::list(vec![])) }
        Err(()) => cx.refuse(No::Unsupported, "No round was found in 200,000 steps, and not everything was tried. This question becomes hard quickly as a graph grows"),
    }
}
pub fn hamiltonian(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    match round(cx, g)? {
        Ok(Some(v)) => { cx.note(say!("One round: {v}", v = g.names(v))); truth(true) }
        Ok(None) => truth(false),
        Err(()) => cx.refuse(No::Unsupported, "No round was found in 200,000 steps, and not everything was tried. This question becomes hard quickly as a graph grows"),
    }
}
/// The shortest round trip by Held and Karp: the best way through each set of places that ends at each of them. The answer is
/// its length and the vertices in their order, as for places in the plane.
pub fn tour(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    positive(cx, g)?;
    let n = g.v.len();
    if !(2..=PLACES).contains(&n) {
        return cx.refuse(No::Unsupported, say!("The shortest round trip is worked out for 2 to {most} places. With more there are too many orders to be sure of the best", most = PLACES));
    }
    let next = g.next(false);
    let all: Vec<Ways> = (0..n).map(|s| far(cx, g, &next, s)).collect::<R<_>>()?;
    if all.iter().flatten().any(Option::is_none) {
        return cx.refuse(No::Undefined, "There is no round trip: not every place can be reached from every other");
    }
    // As whole numbers of the smallest part, so that the comparison is exact
    let part = all.iter().flatten().flatten().fold(quod_num::Int::from(1), |l, d| l.lcm(d.0.den()));
    let whole: Option<Vec<i64>> = all.iter().flatten().flatten().map(|d| (&d.0 * &Rat::from(part.clone())).to_i64().filter(|x| *x < 1 << 57)).collect();
    let Some(whole) = whole else { return cx.refuse(No::Unsupported, "These lengths have too many digits to compare all round trips exactly") };
    cx.spend((3 * n * n) as u64 * (1 << (n - 1)))?;
    let _room = cx.room((24 * n as u64) << (n - 1))?;
    let Some((l, stops)) = best(n, &|x, y| whole[x * n + y], None) else { return cx.refuse(No::Unsupported, "No round trip was found") };
    let l = &Rat::from(quod_num::Int::from(l)) / &Rat::from(part);
    // Between two stops the way may lead through other places
    let mut v = vec![0];
    for w in stops.windows(2) {
        v.extend(way(&all[w[0]], w[0], w[1]).into_iter().skip(1));
    }
    let twice = v.len() > n + 1;
    cx.note(say!("It is {l} long, and no round trip through all places is shorter", l = g.sized(&l)));
    if twice {
        cx.note("Some places are passed more than once, because that is shorter or there is no other way");
    }
    done(Expr::list(vec![g.sized(&l), g.names(v)]))
}

// ---------- places ----------
/// The best order in which to come to `n` places, by Held and Karp. With `ends` it is a way from the one to the other, without
/// it a round from the first place that ends there again.
pub fn best<T: Copy + PartialOrd + std::ops::Add<Output = T>>(n: usize, d: &dyn Fn(usize, usize) -> T, ends: Option<(usize, usize)>) -> Option<(T, Vec<usize>)> {
    let (s, t) = ends.unwrap_or((0, 0));
    // The places between, which can come in any order
    let mid: Vec<usize> = (0..n).filter(|k| *k != s && *k != t).collect();
    let m = mid.len();
    if m == 0 { return Some(if s == t { (d(s, s), vec![s, s]) } else { (d(s, t), vec![s, t]) }) }
    let mut best: Vec<Option<(T, u8)>> = vec![None; m << m];
    (0..m).for_each(|k| best[(1 << k) * m + k] = Some((d(s, mid[k]), k as u8)));
    for set in 1..1usize << m {
        for k in (0..m).filter(|k| set >> k & 1 == 1) {
            let Some((so, _)) = best[set * m + k] else { continue };
            for j in (0..m).filter(|j| set >> j & 1 == 0) {
                let l = so + d(mid[k], mid[j]);
                let to = &mut best[(set | 1 << j) * m + j];
                if to.is_none_or(|o| l < o.0) { *to = Some((l, k as u8)) }
            }
        }
    }
    let full = (1 << m) - 1;
    let mut end: Option<(T, usize)> = None;
    for k in 0..m {
        let Some((l, _)) = best[full * m + k] else { continue };
        let l = l + d(mid[k], t);
        if end.is_none_or(|e| l < e.0) { end = Some((l, k)) }
    }
    let (l, mut k) = end?;
    let (mut set, mut v) = (full, vec![t]);
    loop {
        v.push(mid[k]);
        let before = best[set * m + k]?.1 as usize;
        set ^= 1 << k;
        if set == 0 { break }
        k = before;
    }
    v.push(s);
    v.reverse();
    Some((l, v))
}
/// How many places a tour can have: the work doubles with each.
const PLACES: usize = 16;
/// `FindShortestTour[{{0, 0}, {1, 2}, ...}]`: how long the best round is and the numbers of the places in its order.
pub fn tour_of_places(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, how) = (a[0].args(), &a[1]);
    around(cx, p, how, None)
}
pub fn way_of_places(cx: &mut Cx, a: &[Expr]) -> R {
    let p = a[0].args();
    let at = |e: &Expr| e.as_i64().filter(|k| (1..=p.len() as i64).contains(k)).map(|k| k as usize - 1);
    let (Some(s), Some(t)) = (at(&a[1]), at(&a[2])) else { return cx.refuse(No::Input, say!("Start and end are numbers of places in the list, from 1 to {n}", n = p.len())) };
    around(cx, p, &a[3], if s == t { None } else { Some((s, t)) })
}
fn around(cx: &mut Cx, p: &[Expr], how: &Expr, ends: Option<(usize, usize)>) -> R {
    let n = p.len();
    if !(2..=PLACES).contains(&n) {
        return cx.refuse(No::Unsupported, say!("The shortest round trip is worked out for 2 to {most} places. With more there are too many orders to be sure of the best", most = PLACES));
    }
    let towns = how.is_sym("GeoDistance");
    let own = how.is_sym("Automatic") || how.is_sym("EuclideanDistance");
    let size = |e: &Expr| if e.is_list() { e.len() } else { 0 };
    let number = |e: &Expr| !e.is_list() && e.as_str().is_none();
    if own && !p.iter().all(|e| size(e) == size(&p[0]) && if e.is_list() { !e.is_empty() && e.args().iter().all(number) } else { number(e) }) {
        return cx.refuse(No::Input, "The places are points with as many numbers each, such as {{0, 0}, {3, 4}}. For towns ask for the shortest round trip through Vienna, Rome and Paris, and for a map with distances give a graph");
    }
    if own && p.iter().any(|e| e.any(&mut |x| x.as_real().is_some())) { cx.rests_on(quod_area::Basis::Machine) }
    // The length of every way as an expression, and as a number to compare
    let mut long: Vec<Expr> = vec![];
    for i in 0..n {
        for j in 0..n {
            let e = if i == j { Expr::from(0) } else if towns && j < i { long[j * n + i].clone() } else if !own { Expr::apply(how.clone(), vec![p[i].clone(), p[j].clone()]) } else if j < i { long[j * n + i].clone() } else {
                let pairs: Vec<(Expr, Expr)> = if p[i].is_list() { p[i].args().iter().cloned().zip(p[j].args().iter().cloned()).collect() } else { vec![(p[i].clone(), p[j].clone())] };
                let less = |a: Expr, b: Expr| Expr::call("Plus", vec![a, Expr::call("Times", vec![Expr::from(-1), b])]);
                Expr::call("Sqrt", vec![Expr::call("Plus", pairs.into_iter().map(|(a, b)| Expr::call("Power", vec![less(a, b), Expr::from(2)])).collect())])
            };
            // Each way between two towns has a remark of its own, and one for all of them is enough
            let e = if i == j || (own || towns) && j < i { e } else if towns { match cx.quietly(&e, 10_000_000)? { Some(v) => v, None => cx.value(&e)? } } else { cx.value(&e)? };
            long.push(e);
        }
    }
    let mut unit: Option<String> = None;
    let mut near = vec![];
    for (k, e) in long.iter().enumerate() {
        let (x, u) = match e.args_of("Quantity") { Some([x, u]) => (x.clone(), u.as_str().unwrap_or("").to_string()), _ => (e.clone(), String::new()) };
        if k / n != k % n && *unit.get_or_insert(u.clone()) != u { return cx.refuse(No::Input, "The distances have different units") }
        let v = if x.as_real().is_some() || x.as_rat().is_some() { x } else { cx.value(&Expr::call("N", vec![x]))? };
        match quod_area::draw::num(&v).filter(|x| *x >= 0.0) { Some(x) => near.push(x), None => return cx.refuse(No::Input, say!("A distance has to be a number from 0 on, and this one is {e}", e)) }
    }
    cx.spend((3 * n * n) as u64 * (1 << (n - 1)))?;
    let _room = cx.room((24 * n as u64) << (n - 1))?;
    let Some((_, mut v)) = best(n, &|i, j| near[i * n + j], ends) else { return cx.refuse(No::Unsupported, "No round trip was found") };
    // Of the two directions the one that comes to the place with the smaller number first
    let back: f64 = v.windows(2).map(|w| near[w[1] * n + w[0]]).sum();
    let there: f64 = v.windows(2).map(|w| near[w[0] * n + w[1]]).sum();
    if ends.is_none() && n > 2 && v[1] > v[n - 1] && (back - there).abs() <= 1e-12 * there { v.reverse() }
    let sum = cx.value(&Expr::call("Plus", v.windows(2).map(|w| long[w[0] * n + w[1]].clone()).collect()))?;
    cx.note(if ends.is_some() { "The length first, then the numbers of the places in the order of the way" } else if towns { "The length first, then the towns in the order of the round" } else { "The length first, then the numbers of the places in the order of the round" });
    cx.note("All orders were compared by their lengths to 15 digits, and none is shorter");
    done(Expr::list(vec![sum, Expr::list(v.into_iter().map(|k| whole(k + 1)).collect())]))
}
/// A round through towns, along the great circles between them.
pub fn towns(cx: &mut Cx, a: &[Expr]) -> R {
    let mut p: Vec<Expr> = vec![];
    for t in a[0].args() {
        if p.contains(t) { return cx.refuse(No::Input, say!("{t} is named twice", t)) }
        p.push(t.clone());
    }
    if p.len() < 3 { return cx.refuse(No::Input, "A round trip needs three places or more. For two it is the way there and back") }
    let found = around(cx, &p, &Expr::sym("GeoDistance"), None)?;
    let quod_area::Out::Done(r) = &found else { return Ok(found) };
    let [l, order] = r.args() else { return Ok(found) };
    cx.note("As the crow flies. Roads are longer, and with them another order can be the best");
    let names = order.args().iter().filter_map(|k| p.get(k.as_i64()? as usize - 1).cloned()).collect();
    done(Expr::list(vec![l.clone(), Expr::list(names)]))
}
pub fn spanning_length(cx: &mut Cx, a: &[Expr]) -> R {
    let quod_area::Out::Done(t) = spanning(cx, a)? else { return cx.refuse(No::Unsupported, "No tree was found") };
    let (g, t) = (net(cx, a)?, cx.stored::<Net>(&t)?);
    let all = (0..t.e.len()).fold(Rat::zero(), |s, k| &s + &t.long(k));
    cx.note(say!("With the edges {e}", e = t.edges(0..t.e.len())));
    done(g.sized(&all))
}
#[cfg(test)]
mod tests {
    use super::best;
    /// All orders of the places between, one after the other.
    fn least(n: usize, d: &[i64], ends: (usize, usize)) -> i64 {
        fn go(at: usize, left: u32, n: usize, d: &[i64], t: usize) -> i64 {
            if left == 0 { return d[at * n + t] }
            (0..n).filter(|k| left >> k & 1 == 1).map(|k| d[at * n + k] + go(k, left & !(1 << k), n, d, t)).min().unwrap_or(i64::MAX)
        }
        let mid = (0..n).filter(|k| *k != ends.0 && *k != ends.1).fold(0, |m, k| m | 1 << k);
        go(ends.0, mid, n, d, ends.1)
    }
    #[test]
    fn tours_against_all_orders() {
        let mut x = 12345u64;
        let mut dice = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % 97) as i64 + 1 };
        for n in 2..=9 { for _ in 0..if n > 7 { 6 } else { 40 } {
            // Also lengths that differ there and back, as in a graph with arrows
            let d: Vec<i64> = (0..n * n).map(|k| if k % (n + 1) == 0 { 0 } else { dice() }).collect();
            for ends in [None, Some((0, n - 1))] {
                let (l, v) = best(n, &|a, b| d[a * n + b], ends).expect("there is a way");
                assert_eq!(l, least(n, &d, ends.unwrap_or((0, 0))), "{n} {ends:?} {d:?}");
                assert_eq!(l, v.windows(2).map(|w| d[w[0] * n + w[1]]).sum::<i64>());
                let mut all = v[..v.len() - usize::from(ends.is_none())].to_vec();
                all.sort_unstable();
                assert_eq!(all, (0..n).collect::<Vec<_>>());
            }
        } }
    }
}
