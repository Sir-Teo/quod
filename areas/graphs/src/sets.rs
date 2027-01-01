//! Colours, groups in which all or none are joined, pairs, flows, drawing without crossings, and who is in the middle.
use crate::net::*;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// How many places a search may look at before it says that it does not know.
const TRIES: u32 = 300_000;
/// Neighbours of each vertex without repetition, and without itself.
pub fn near(g: &Net) -> Vec<Vec<usize>> {
    g.next(true).into_iter().enumerate().map(|(x, l)| { let mut l: Vec<usize> = l.into_iter().map(|y| y.0).filter(|y| *y != x).collect(); l.dedup(); l }).collect()
}
fn looped(g: &Net) -> Option<usize> {
    g.e.iter().find(|e| e.0 == e.1).map(|e| e.0)
}

// ---------- two colours ----------
/// A side for each vertex, or a ring with an odd number of edges.
pub fn sides(g: &Net) -> Result<Vec<usize>, Vec<usize>> {
    let near = near(g);
    let (mut side, mut from) = (vec![usize::MAX; g.v.len()], vec![usize::MAX; g.v.len()]);
    if let Some(x) = looped(g) {
        return Err(vec![x, x]);
    }
    for s in 0..side.len() {
        if side[s] != usize::MAX {
            continue;
        }
        side[s] = 0;
        let mut todo = std::collections::VecDeque::from([s]);
        while let Some(x) = todo.pop_front() {
            for &y in &near[x] {
                if side[y] == usize::MAX {
                    (side[y], from[y]) = (1 - side[x], x);
                    todo.push_back(y);
                } else if side[y] == side[x] {
                    // Both ways back to where they part
                    let back = |mut v: usize| { let mut l = vec![v]; while from[v] != usize::MAX { v = from[v]; l.push(v) } l };
                    let (mut p, mut q) = (back(x), back(y));
                    while p.len() > 1 && q.len() > 1 && p[p.len() - 2] == q[q.len() - 2] {
                        p.pop();
                        q.pop();
                    }
                    q.pop();
                    // From the place where they part along p to x, over to y and back
                    p.reverse();
                    p.extend(q);
                    p.push(p[0]);
                    return Err(p);
                }
            }
        }
    }
    Ok(side)
}
pub fn bipartite(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    match sides(g) {
        Ok(s) => {
            let of = |k: usize| g.names((0..s.len()).filter(|x| s[*x] == k));
            cx.note(say!("The two sides are {p} and {q}", p = of(0), q = of(1)));
            truth(true)
        }
        Err(r) => { cx.note(say!("This ring has an odd number of edges, so its vertices cannot change sides at every step: {r}", r = g.names(r))); truth(false) }
    }
}

// ---------- groups ----------
/// A largest set in which all are joined, by Bron and Kerbosch. `false`: the search was cut short.
fn clique(cx: &Cx, near: &[Vec<usize>]) -> R<(Vec<usize>, bool)> {
    struct Search<'a> { near: &'a [Vec<usize>], best: Vec<usize>, left: u32 }
    impl Search<'_> {
        fn go(&mut self, r: &mut Vec<usize>, mut p: Vec<usize>, mut x: Vec<usize>) {
            if self.left == 0 {
                return;
            }
            self.left -= 1;
            if p.is_empty() && x.is_empty() && r.len() > self.best.len() {
                self.best = r.clone();
            }
            if r.len() + p.len() <= self.best.len() {
                return;
            }
            let hits = |u: usize| p.iter().filter(|v| self.near[u].binary_search(v).is_ok()).count();
            let Some(u) = p.iter().chain(&x).copied().max_by_key(|u| (hits(*u), std::cmp::Reverse(*u))) else { return };
            for v in p.clone().into_iter().filter(|v| self.near[u].binary_search(v).is_err()) {
                let of = |l: &[usize]| l.iter().copied().filter(|w| self.near[v].binary_search(w).is_ok()).collect::<Vec<_>>();
                let (q, y) = (of(&p), of(&x));
                r.push(v);
                self.go(r, q, y);
                r.pop();
                p.retain(|w| *w != v);
                x.push(v);
            }
        }
    }
    if near.len() > 300 {
        return cx.refuse(No::Unsupported, "Such a group is looked for in graphs with up to 300 vertices");
    }
    let mut s = Search { near, best: vec![], left: TRIES };
    s.go(&mut vec![], (0..near.len()).collect(), vec![]);
    cx.spend(10 * (TRIES - s.left) as u64 * (1 + near.len() as u64 / 10))?;
    s.best.sort();
    Ok((s.best, s.left > 0))
}
fn against(near: &[Vec<usize>]) -> Vec<Vec<usize>> {
    (0..near.len()).map(|x| (0..near.len()).filter(|y| *y != x && near[x].binary_search(y).is_err()).collect()).collect()
}
fn group(cx: &mut Cx, a: &[Expr], joined: bool) -> R<Vec<usize>> {
    let g = lines(cx, a, "Such a group")?;
    cx.spend(10 * (g.v.len() * g.v.len()) as u64)?;
    let near = near(g);
    let (v, sure) = clique(cx, &if joined { near } else { against(&near) })?;
    if !sure {
        return cx.refuse(No::Unsupported, say!("A group of {n} was found, and perhaps there is a larger one: the search was stopped because it takes too long", n = v.len()));
    }
    Ok(v)
}
pub fn all_joined(cx: &mut Cx, a: &[Expr]) -> R {
    let v = group(cx, a, true)?;
    cx.note(say!("There is no larger group than one of {n}, but there may be others as large", n = v.len()));
    done(net(cx, a)?.names(v))
}
pub fn none_joined(cx: &mut Cx, a: &[Expr]) -> R {
    let v = group(cx, a, false)?;
    let g = net(cx, a)?;
    if looped(g).is_some() {
        return cx.refuse(No::Unsupported, "A vertex is joined with itself, so it can be in no such group");
    }
    cx.note(say!("There is no larger group than one of {n}, but there may be others as large", n = v.len()));
    done(g.names(v))
}
/// What is left without a largest set in which none are joined touches every edge.
pub fn cover(cx: &mut Cx, a: &[Expr]) -> R {
    let v = group(cx, a, false)?;
    let g = net(cx, a)?;
    if looped(g).is_some() {
        return cx.refuse(No::Unsupported, "A vertex is joined with itself, which this function does not take");
    }
    cx.note("No smaller group touches every edge, but there may be others as small");
    done(g.names((0..g.v.len()).filter(|k| !v.contains(k))))
}

// ---------- colours ----------
/// Colours 0, 1, ... with as few as there can be; `false`: fewer were not ruled out.
fn coloured(cx: &Cx, g: &Net) -> R<(Vec<usize>, bool)> {
    let near = near(g);
    let n = near.len();
    // The most hemmed in vertex first, by Brélaz
    let greedy = {
        let mut c = vec![usize::MAX; n];
        for _ in 0..n {
            let used = |x: usize| { let mut u: Vec<usize> = near[x].iter().map(|y| c[*y]).filter(|c| *c < n).collect(); u.sort(); u.dedup(); u };
            let Some(x) = (0..n).filter(|x| c[*x] == usize::MAX).max_by_key(|x| (used(*x).len(), near[*x].len(), std::cmp::Reverse(*x))) else { break };
            let u = used(x);
            c[x] = (0..n).find(|k| !u.contains(k)).unwrap_or(0);
        }
        c
    };
    cx.spend(20 * (n * n) as u64 + g.cost() * n as u64)?;
    let many = |c: &[usize]| c.iter().max().map_or(0, |m| m + 1);
    let (least, sure) = clique(cx, &near)?;
    let mut best = greedy;
    let mut left = TRIES;
    // One colour less each time, until that is shown to be impossible
    while many(&best) > least.len().max(1) || !sure {
        let k = many(&best) - 1;
        if k == 0 {
            break;
        }
        match with(&near, k, &mut left) {
            Some(Some(c)) => best = c,
            Some(None) => { cx.spend(10 * (TRIES - left) as u64)?; return Ok((best, true)) }
            None => return Ok((best, false)),
        }
    }
    cx.spend(10 * (TRIES - left) as u64)?;
    Ok((best, true))
}
/// A colouring with k colours: `Some(None)` if there is none, `None` if the search was given up.
fn with(near: &[Vec<usize>], k: usize, left: &mut u32) -> Option<Option<Vec<usize>>> {
    let n = near.len();
    let mut c = vec![usize::MAX; n];
    // The vertices that have a colour, in order, with the number of colours before each
    let mut walk: Vec<(usize, usize, usize)> = vec![];
    let pick = |c: &[usize]| (0..n).filter(|x| c[*x] == usize::MAX).max_by_key(|x| { let mut u: Vec<usize> = near[*x].iter().map(|y| c[*y]).filter(|c| *c < n).collect(); u.sort(); u.dedup(); (u.len(), near[*x].len(), std::cmp::Reverse(*x)) });
    let Some(first) = pick(&c) else { return Some(Some(c)) };
    walk.push((first, 0, 0));
    while let Some((x, from, used)) = walk.pop() {
        *left = left.checked_sub(1).filter(|l| *l > 0)?;
        c[x] = usize::MAX;
        // A colour that nobody has yet is tried once, because all new ones are alike
        let Some(q) = (from..k.min(used + 1)).find(|q| near[x].iter().all(|y| c[*y] != *q)) else { continue };
        c[x] = q;
        walk.push((x, q + 1, used));
        match pick(&c) { None => return Some(Some(c)), Some(y) => walk.push((y, 0, used.max(q + 1))) }
    }
    Some(None)
}
/// One number for each vertex, 1 to k.
pub fn colouring(cx: &Cx, g: &Net) -> R<Vec<usize>> {
    if let Some(x) = looped(g) {
        return cx.refuse(No::Undefined, say!("{x} is joined with itself, so no colouring is possible", x = g.v[x]));
    }
    let (c, sure) = coloured(cx, g)?;
    let k = c.iter().max().map_or(0, |m| m + 1);
    if sure { Ok(c) } else { cx.refuse(No::Unsupported, say!("{k} colours are enough, and fewer were not ruled out: the search was stopped because it takes too long", k)) }
}
pub fn colours(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let c = colouring(cx, g)?;
    cx.note(say!("One way to do it: {c}", c = by_vertex(g, c.iter().map(|k| whole(k + 1)))));
    done(whole(c.iter().max().map_or(0, |m| m + 1)))
}
pub fn colour_list(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let c = colouring(cx, g)?;
    cx.note("The colours are numbered. With fewer it cannot be done");
    done(by_vertex(g, c.iter().map(|k| whole(k + 1))))
}

// ---------- pairs ----------
/// A largest set of edges without common ends, by Edmonds: rings with an odd number of edges are shrunk.
pub fn matching(near: &[Vec<usize>]) -> Vec<usize> {
    const NO: usize = usize::MAX;
    let n = near.len();
    let mut mate = vec![NO; n];
    for root in 0..n {
        if mate[root] != NO {
            continue;
        }
        let (mut used, mut from, mut base) = (vec![false; n], vec![NO; n], (0..n).collect::<Vec<_>>());
        used[root] = true;
        let mut todo = std::collections::VecDeque::from([root]);
        let mut end = NO;
        'look: while let Some(v) = todo.pop_front() {
            for &to in &near[v] {
                if base[v] == base[to] || mate[v] == to {
                    continue;
                }
                if to == root || mate[to] != NO && from[mate[to]] != NO {
                    // Where the ways of the two back to the root meet
                    let mut seen = vec![false; n];
                    let mut x = v;
                    loop {
                        x = base[x];
                        seen[x] = true;
                        if mate[x] == NO { break }
                        x = from[mate[x]];
                    }
                    let mut top = base[to];
                    while !seen[top] {
                        top = base[from[mate[top]]];
                    }
                    let mut shrunk = vec![false; n];
                    for (mut x, mut child) in [(v, to), (to, v)] {
                        while base[x] != top {
                            shrunk[base[x]] = true;
                            shrunk[base[mate[x]]] = true;
                            from[x] = child;
                            child = mate[x];
                            x = from[mate[x]];
                        }
                    }
                    for k in 0..n {
                        if shrunk[base[k]] {
                            base[k] = top;
                            if !used[k] {
                                used[k] = true;
                                todo.push_back(k);
                            }
                        }
                    }
                } else if from[to] == NO {
                    from[to] = v;
                    if mate[to] == NO {
                        end = to;
                        break 'look;
                    }
                    used[mate[to]] = true;
                    todo.push_back(mate[to]);
                }
            }
        }
        while end != NO {
            let (p, next) = (from[end], mate[from[end]]);
            (mate[end], mate[p]) = (p, end);
            end = next;
        }
    }
    mate
}
pub fn pairs(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    if g.v.len() > 1000 {
        return cx.refuse(No::Unsupported, "Pairs are looked for in graphs with up to 1000 vertices");
    }
    cx.spend(g.cost() * g.v.len() as u64)?;
    let m = matching(&near(g));
    let e: Vec<Expr> = (0..m.len()).filter(|k| m[*k] != usize::MAX && *k < m[*k]).map(|k| g.names([k, m[k]])).collect();
    let alone = g.names((0..m.len()).filter(|k| m[*k] == usize::MAX));
    if !alone.is_empty() {
        cx.note(say!("These are left over: {alone}", alone));
    }
    cx.note("More pairs at the same time are not possible. The lengths of the edges, if there are any, do not count");
    done(Expr::list(e))
}

// ---------- flows ----------
/// The largest flow from s to t, and the vertices that can still be reached from s, by Edmonds and Karp.
pub fn flow(cx: &Cx, g: &Net, s: usize, t: usize) -> R<(Rat, Vec<bool>)> {
    let n = g.v.len();
    let mut room: Vec<std::collections::BTreeMap<usize, Rat>> = vec![Default::default(); n];
    for (k, &(x, y)) in g.e.iter().enumerate().filter(|e| e.1.0 != e.1.1) {
        let mut add = |x: usize, y: usize, w: Rat| { let r = room[x].entry(y).or_insert(Rat::zero()); *r = &*r + &w };
        add(x, y, g.lets(k));
        add(y, x, if g.arrows { Rat::zero() } else { g.lets(k) });
    }
    let mut all = Rat::zero();
    loop {
        cx.spend(g.cost())?;
        let mut from = vec![usize::MAX; n];
        from[s] = s;
        let mut todo = std::collections::VecDeque::from([s]);
        while let Some(x) = todo.pop_front() {
            for (&y, r) in &room[x] {
                if from[y] == usize::MAX && !r.is_zero() {
                    from[y] = x;
                    todo.push_back(y);
                }
            }
        }
        if from[t] == usize::MAX {
            return Ok((all, from.iter().map(|f| *f != usize::MAX).collect()));
        }
        let mut path = vec![];
        let mut at = t;
        while at != s {
            path.push((from[at], at));
            at = from[at];
        }
        let Some(least) = path.iter().map(|(x, y)| room[*x][y].clone()).min() else { return Ok((all, vec![])) };
        for (x, y) in path {
            for (x, y, w) in [(x, y, -least.clone()), (y, x, least.clone())] {
                if let Some(r) = room[x].get_mut(&y) {
                    *r = &*r + &w;
                }
            }
        }
        all = &all + &least;
    }
}
pub fn most(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    positive(cx, g)?;
    let (s, t) = (find(cx, g, &a[1])?, find(cx, g, &a[2])?);
    if s == t {
        return cx.refuse(No::Input, "The flow has to go from one vertex to another one");
    }
    let (f, side) = flow(cx, g, s, t)?;
    let cut: Vec<usize> = (0..g.e.len()).filter(|k| { let e = g.e[*k]; if g.arrows { side[e.0] && !side[e.1] } else { side[e.0] != side[e.1] } }).collect();
    cx.note(say!("More is not possible, because everything has to pass these edges: {cut}", cut = g.edges(cut)));
    if g.w.is_empty() && g.cap.is_empty() {
        cx.note("No edge has a number, so each lets 1 through. This is how many ways there are that share no edge");
    }
    done(if g.cap.is_empty() { g.sized(&f) } else { Expr::rat(f) })
}
/// How many edges have to go so that the graph falls apart.
pub fn edge_cut(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "This number")?;
    if g.v.len() < 2 {
        return done(0);
    }
    cx.spend(g.cost() * g.v.len() as u64)?;
    let h = Net::plain(g.v.clone(), g.e.clone());
    let mut best: Option<(Rat, Vec<bool>)> = None;
    for t in 1..h.v.len() {
        let f = flow(cx, &h, 0, t)?;
        if best.as_ref().is_none_or(|b| f.0 < b.0) {
            best = Some(f);
        }
    }
    let Some((f, side)) = best else { return done(0) };
    if !f.is_zero() {
        cx.note(say!("It falls apart without these edges: {cut}", cut = h.edges((0..h.e.len()).filter(|k| side[h.e[*k].0] != side[h.e[*k].1]))));
    }
    done(Expr::rat(f))
}

// ---------- without crossings ----------
/// By Demoucron, Malgrange and Pertuiset: every part that hangs together is built up from a ring, and each further piece is
/// laid into a face that touches all its ends, first the piece that has only one such face.
pub fn flat(g: &Net) -> bool {
    let near = near(g);
    blocks(&near).into_iter().all(|b| flat_block(&b))
}
/// The edges in groups that no single vertex holds together.
fn blocks(near: &[Vec<usize>]) -> Vec<Vec<(usize, usize)>> {
    let n = near.len();
    let (mut seen, mut low, mut time) = (vec![0; n], vec![0; n], 0);
    let (mut stack, mut out): (Vec<(usize, usize)>, Vec<_>) = (vec![], vec![]);
    for s in 0..n {
        if seen[s] > 0 {
            continue;
        }
        time += 1;
        (seen[s], low[s]) = (time, time);
        let mut walk = vec![(s, usize::MAX, 0)];
        while let Some(&mut (x, p, ref mut k)) = walk.last_mut() {
            if let Some(&y) = near[x].get(*k) {
                *k += 1;
                if y == p {
                    continue;
                }
                if seen[y] == 0 {
                    time += 1;
                    (seen[y], low[y]) = (time, time);
                    stack.push((x, y));
                    walk.push((y, x, 0));
                } else if seen[y] < seen[x] {
                    stack.push((x, y));
                    low[x] = low[x].min(seen[y]);
                }
                continue;
            }
            walk.pop();
            if p != usize::MAX {
                low[p] = low[p].min(low[x]);
                if low[x] >= seen[p] {
                    let k = stack.iter().rposition(|e| *e == (p, x)).unwrap_or(0);
                    out.push(stack.split_off(k));
                }
            }
        }
    }
    out
}
fn flat_block(edges: &[(usize, usize)]) -> bool {
    use std::collections::{BTreeMap, BTreeSet};
    if edges.len() < 9 {
        return true;
    }
    let mut near: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for &(x, y) in edges {
        near.entry(x).or_default().insert(y);
        near.entry(y).or_default().insert(x);
    }
    if edges.len() > 3 * near.len() - 6 {
        return false;
    }
    /// A way from s to one of the ends whose inner vertices are not laid yet.
    fn way(near: &BTreeMap<usize, BTreeSet<usize>>, s: usize, first: usize, ends: &dyn Fn(usize) -> bool) -> Vec<usize> {
        let mut from = BTreeMap::from([(s, s), (first, s)]);
        let mut todo = std::collections::VecDeque::from([first]);
        while let Some(x) = todo.pop_front() {
            if x != s && ends(x) {
                let mut v = vec![x];
                let mut at = x;
                while at != s { at = from[&at]; v.push(at) }
                v.reverse();
                return v;
            }
            for &y in &near[&x] {
                if y != s && !from.contains_key(&y) {
                    from.insert(y, x);
                    todo.push_back(y);
                }
            }
        }
        vec![]
    }
    let (s, first) = edges[0];
    // A ring through the first edge: a way from its one end back to the other that does not use it
    let ring = {
        let mut without = near.clone();
        without.entry(s).or_default().remove(&first);
        without.entry(first).or_default().remove(&s);
        let Some(&next) = without[&first].iter().next() else { return true };
        way(&without, first, next, &|x| x == s)
    };
    let mut laid: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut on: BTreeSet<usize> = ring.iter().copied().collect();
    let pair = |x: usize, y: usize| (x.min(y), x.max(y));
    (0..ring.len()).for_each(|k| { laid.insert(pair(ring[k], ring[(k + 1) % ring.len()])); });
    let mut faces = vec![ring.clone(), ring];
    while laid.len() < edges.len() {
        // The pieces that are not laid: single edges between laid vertices, and parts outside with their ends
        let mut pieces: Vec<(BTreeSet<usize>, usize, usize)> = edges.iter().filter(|e| on.contains(&e.0) && on.contains(&e.1) && !laid.contains(&pair(e.0, e.1))).map(|e| (BTreeSet::from([e.0, e.1]), e.0, e.1)).collect();
        let mut seen: BTreeSet<usize> = BTreeSet::new();
        for &o in near.keys().filter(|k| !on.contains(k)) {
            if !seen.insert(o) {
                continue;
            }
            let (mut ends, mut todo, mut enter) = (BTreeSet::new(), vec![o], (0, 0));
            while let Some(x) = todo.pop() {
                for &y in &near[&x] {
                    if on.contains(&y) { ends.insert(y); enter = (y, x); } else if seen.insert(y) { todo.push(y) }
                }
            }
            pieces.push((ends, enter.0, enter.1));
        }
        let mut best: Option<(usize, usize, usize)> = None;
        for (k, p) in pieces.iter().enumerate() {
            let fit: Vec<usize> = (0..faces.len()).filter(|f| p.0.iter().all(|e| faces[*f].contains(e))).collect();
            let Some(&f) = fit.first() else { return false };
            if best.is_none_or(|b| fit.len() < b.0) {
                best = Some((fit.len(), k, f));
            }
        }
        let Some((_, k, f)) = best else { return true };
        let (s, first) = (pieces[k].1, pieces[k].2);
        let path = way(&near, s, first, &|x| on.contains(&x));
        if path.len() < 2 {
            return true;
        }
        path.windows(2).for_each(|w| { laid.insert(pair(w[0], w[1])); });
        on.extend(path.iter().copied());
        // The way cuts the face in two
        let mut face = faces.swap_remove(f);
        let i = face.iter().position(|x| *x == path[0]).unwrap_or(0);
        face.rotate_left(i);
        let j = face.iter().position(|x| path.last() == Some(x)).unwrap_or(0);
        let inner = &path[1..path.len() - 1];
        faces.push(face[..=j].iter().copied().chain(inner.iter().rev().copied()).collect());
        faces.push(face[j..].iter().copied().chain([path[0]]).chain(inner.iter().copied()).collect());
    }
    true
}
pub fn planar(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    if g.v.len() > 300 {
        return cx.refuse(No::Unsupported, "This is settled for up to 300 vertices");
    }
    cx.spend(g.cost() * g.e.len() as u64)?;
    let p = flat(g);
    let (n, m) = (g.v.len(), near(g).iter().map(Vec::len).sum::<usize>() / 2);
    if p {
        cx.note("It can be drawn on paper so that no two edges cross. The picture here may have crossings all the same");
    } else if n > 2 && m > 3 * n - 6 {
        cx.note(say!("{n} vertices can have at most {most} edges without a crossing, and here are {m}", n, most = 3 * n - 6, m));
    }
    truth(p)
}

// ---------- the same graph ----------
pub fn alike(cx: &mut Cx, a: &[Expr]) -> R {
    let (g, h) = (net(cx, a)?, net(cx, &a[1..])?);
    if !g.w.is_empty() || !h.w.is_empty() {
        cx.note("Only which vertices are joined counts here, and not the lengths of the edges");
    }
    let sorted = |g: &Net| { let mut d = degrees(g); d.sort(); d };
    if g.arrows != h.arrows || g.v.len() != h.v.len() || g.e.len() != h.e.len() || sorted(g) != sorted(h) {
        cx.note("They differ in the number of vertices or edges, or in how many edges end at each vertex");
        return truth(false);
    }
    let has = |g: &Net| g.e.iter().flat_map(|&(x, y)| if g.arrows { vec![(x, y)] } else { vec![(x, y), (y, x)] }).collect::<std::collections::HashSet<_>>();
    let (p, q) = (has(g), has(h));
    let (d, e) = (degrees(g), degrees(h));
    let n = g.v.len();
    // Neighbours of those that have a partner come first
    let near = near(g);
    let mut order: Vec<usize> = vec![];
    while order.len() < n {
        let Some(x) = (0..n).filter(|x| !order.contains(x)).max_by_key(|x| (near[*x].iter().filter(|y| order.contains(y)).count(), d[*x])) else { break };
        order.push(x);
    }
    let mut left = TRIES;
    let mut to: Vec<usize> = vec![];
    let mut from = 0;
    while to.len() < n {
        left -= 1;
        if left == 0 {
            return cx.refuse(No::Unsupported, "No match was found in 300,000 tries, and not everything was tried");
        }
        let x = order[to.len()];
        let fits = |y: usize| d[x] == e[y] && !to.contains(&y) && p.contains(&(x, x)) == q.contains(&(y, y)) && to.iter().enumerate().all(|(k, z)| p.contains(&(x, order[k])) == q.contains(&(y, *z)) && p.contains(&(order[k], x)) == q.contains(&(*z, y)));
        match (from..n).find(|y| fits(*y)) {
            Some(y) => { to.push(y); from = 0 }
            None => match to.pop() { Some(y) => from = y + 1, None => { cx.spend(10 * (TRIES - left) as u64)?; return truth(false) } },
        }
    }
    cx.spend(10 * (TRIES - left) as u64)?;
    let mut pairs: Vec<(usize, usize)> = order.into_iter().zip(to).collect();
    pairs.sort();
    cx.note(say!("Each vertex of the first graph with its partner in the second: {pairs}", pairs = by_vertex(g, pairs.iter().map(|x| h.v[x.1].clone()))));
    truth(true)
}

// ---------- who is in the middle ----------
/// How far all vertices are from one, by the lengths if there are some. An edge of length 0 would make endless ways.
fn away(cx: &Cx, g: &Net, next: &[Vec<(usize, usize)>], s: usize) -> R<Vec<Option<Rat>>> {
    if g.w.iter().any(Rat::is_zero) {
        return cx.refuse(No::Unsupported, "An edge has the length 0, so the number of shortest ways is not settled");
    }
    Ok(crate::paths::far(cx, g, next, s)?.into_iter().map(|d| d.map(|d| d.0)).collect())
}
/// How many of the shortest ways between two others lead through each vertex, by Brandes. In fractions.
pub fn betweenness(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let n = g.v.len();
    cx.spend(20 * g.cost() * n as u64)?;
    if n > 200 {
        return cx.refuse(No::Unsupported, "This is worked out for up to 200 vertices");
    }
    let next = g.next(false);
    let mut all = vec![Rat::zero(); n];
    for s in 0..n {
        let d = away(cx, &g, &next, s)?;
        let mut order: Vec<usize> = (0..n).filter(|k| d[*k].is_some()).collect();
        order.sort_by(|a, b| d[*a].cmp(&d[*b]));
        let on = |x: usize, y: usize, e: usize| d[y] == d[x].as_ref().map(|k| k + &g.long(e));
        let mut ways = vec![Rat::zero(); n];
        ways[s] = Rat::one();
        for &x in &order {
            for &(y, e) in &next[x] {
                if on(x, y, e) {
                    ways[y] = &ways[y] + &ways[x];
                }
            }
        }
        let mut share = vec![Rat::zero(); n];
        for &x in order.iter().rev() {
            for &(y, e) in &next[x] {
                if on(x, y, e) {
                    share[x] = &share[x] + &(&(&ways[x] / &ways[y]) * &(&Rat::one() + &share[y]));
                }
            }
            if x != s {
                all[x] = &all[x] + &share[x];
            }
        }
    }
    let half = if g.arrows { Rat::one() } else { Rat::frac(1, 2) };
    cx.note("Counted are the shortest ways between all pairs of others. If a pair has several, each counts for its part");
    done(by_vertex(g, all.iter().map(|x| Expr::rat(x * &half))))
}
pub fn closeness(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    cx.spend(g.cost() * g.v.len() as u64)?;
    let next = g.next(false);
    let mut v = vec![];
    for s in 0..g.v.len() {
        let d: Vec<Rat> = away(cx, &g, &next, s)?.into_iter().flatten().filter(|d| !d.is_zero()).collect();
        let all = d.iter().fold(Rat::zero(), |a, b| &a + b);
        v.push(Expr::rat(if d.is_empty() { all } else { &Rat::from(d.len() as i64) / &all }));
    }
    cx.note("1 divided by the average way to all others that can be reached");
    done(by_vertex(g, v.into_iter()))
}
pub fn pagerank(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let n = g.v.len();
    let Some(d) = quod_area::draw::num(&a[1]).filter(|d| (0.0..1.0).contains(d)) else { return cx.refuse(No::Input, "The chance to follow an edge has to be from 0 to below 1") };
    if n == 0 {
        return done(Expr::list(vec![]));
    }
    let next = g.next(false);
    let mut p = vec![1.0 / n as f64; n];
    for _ in 0..2000 {
        cx.spend(g.cost())?;
        let lost: f64 = (0..n).filter(|k| next[*k].is_empty()).map(|k| p[k]).sum();
        let mut q = vec![(1.0 - d + d * lost) / n as f64; n];
        (0..n).for_each(|x| next[x].iter().for_each(|y| q[y.0] += d * p[x] / next[x].len() as f64));
        let off: f64 = p.iter().zip(&q).map(|(a, b)| (a - b).abs()).sum();
        p = q;
        if off < 1e-15 {
            break;
        }
    }
    cx.rests_on(Basis::Machine);
    cx.note("How often somebody comes by who follows a random edge, and now and then starts again anywhere");
    // The last digits depend on the order of the sums
    Ok(Out::Done(by_vertex(g, p.into_iter().map(|x| Expr::real((x * 1e10).round() / 1e10)))))
}
/// How many of the pairs of friends of a vertex are friends themselves.
pub fn friends(near: &[Vec<usize>], x: usize) -> (i64, i64) {
    let l = &near[x];
    let k = l.len() as i64;
    let joined = l.iter().enumerate().map(|(i, y)| l[i + 1..].iter().filter(|z| near[*y].binary_search(z).is_ok()).count() as i64).sum();
    (joined, k * (k - 1) / 2)
}
pub fn clustering(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "This share")?;
    cx.spend(g.cost() * degrees(g).into_iter().max().unwrap_or(0) as u64)?;
    let near = near(g);
    let (j, all) = (0..g.v.len()).map(|x| friends(&near, x)).fold((0, 0), |s, x| (s.0 + x.0, s.1 + x.1));
    if all == 0 { cx.refuse(No::Undefined, "No vertex of this graph has two neighbours") } else { done(Expr::frac(j, all)) }
}
