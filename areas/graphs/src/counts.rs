//! Questions that numbers alone answer: which degrees a graph can have, how many vertices, edges, faces, trees or colourings
//! there are, and how long tasks take that wait for each other.
use crate::net::*;
use quod_area::{say, unit, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

// ---------- degrees ----------
pub fn is_degrees(e: &Expr) -> bool {
    e.is_list() && (1..=200).contains(&e.len()) && e.args().iter().all(|x| x.as_i64().is_some_and(|n| (0..=1000).contains(&n)))
}
/// "3 3 2 2 2", "3, 3, 1 and 1", "(3,2,1)"
pub fn degree_list(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['(', ')', '{', '}', '[', ']']).replace(" and ", " ").replace([',', ';'], " ");
    let v: Option<Vec<i64>> = t.split_whitespace().map(|w| w.bytes().all(|b| b.is_ascii_digit()).then(|| w.parse().ok())?).collect();
    v.filter(|v| v.len() > 1).map(Expr::ints).filter(is_degrees)
}
/// By Havel and Hakimi: the vertex that wants most is joined with those that want most after it. `Err` says why it fails.
fn realized(d: &[i64]) -> Result<Vec<(usize, usize)>, quod_area::Say> {
    let all: i64 = d.iter().sum();
    if all % 2 == 1 {
        return Err(say!("The degrees add up to {all}. Every edge has two ends, so their sum has to be even", all));
    }
    let mut left: Vec<(i64, usize)> = d.iter().copied().zip(0..).collect();
    let mut e = vec![];
    loop {
        left.sort_by_key(|x| (-x.0, x.1));
        let (n, v) = left[0];
        if n == 0 {
            return Ok(e);
        }
        if n as usize >= left.len() {
            return Err(say!("A vertex with {n} edges needs {n} other vertices, and there are only {k}", n, k = left.len() - 1));
        }
        left[0].0 = 0;
        for x in &mut left[1..=n as usize] {
            if x.0 == 0 {
                return Err("The sum is even, but the vertices with many edges do not find enough others that still have one to give, by the test of Havel and Hakimi".into());
            }
            x.0 -= 1;
            e.push((v, x.1));
        }
    }
}
fn degrees_of(a: &[Expr]) -> Vec<i64> {
    a[0].args().iter().filter_map(Expr::as_i64).collect()
}
pub fn graphic(cx: &mut Cx, a: &[Expr]) -> R {
    let d = degrees_of(a);
    cx.spend(20 * (d.len() * d.len()) as u64)?;
    cx.note("Meant are graphs without an edge from a vertex to itself and without two edges between the same vertices");
    match realized(&d) {
        Ok(e) => { cx.note(say!("There may be several. All of them have {n} edges, half of the sum", n = e.len())); truth(true) }
        Err(why) => { cx.note(why); truth(false) }
    }
}
pub fn with_degrees(cx: &mut Cx, a: &[Expr]) -> R {
    let d = degrees_of(a);
    cx.spend(20 * (d.len() * d.len()) as u64)?;
    match realized(&d) {
        Ok(e) => { cx.note("One of the graphs with these degrees; there may be others"); numbered(cx, d.len(), e) }
        Err(why) => cx.refuse(No::Undefined, why),
    }
}
pub fn is_degree(e: &Expr) -> bool {
    e.as_int().is_some()
}
/// `3`, `3-regular`, `cubic`
pub fn degree(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t == "cubic" { return Some(Expr::from(3)) }
    quod_num::Rat::parse(t.strip_suffix("-regular").or(t.strip_suffix(" regular")).unwrap_or(t).trim()).map(Expr::rat).filter(is_degree)
}
/// n d = 2 e: every edge is counted at both of its ends.
pub fn regular_edges(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, d) = (count(cx, &a[0], 1, 1_000_000)? as i64, count(cx, &a[1], 0, 1_000_000)? as i64);
    if n * d % 2 == 1 {
        return cx.refuse(No::Undefined, say!("There is no such graph: {n} times {d} is odd, and every edge is counted at both of its ends", n, d));
    }
    if d >= n {
        return cx.refuse(No::Undefined, say!("There is no such graph: with {n} vertices each has at most {most} others to be joined with", n, most = n - 1));
    }
    cx.note("Vertices times degree counts every edge twice, once at each end");
    done(n * d / 2)
}
pub fn regular_vertices(cx: &mut Cx, a: &[Expr]) -> R {
    let (e, d) = (count(cx, &a[0], 1, 1_000_000)? as i64, count(cx, &a[1], 1, 1_000_000)? as i64);
    if 2 * e % d != 0 {
        return cx.refuse(No::Undefined, say!("There is no such graph: the degrees add up to twice the number of edges, {all}, and that is no multiple of {d}", all = 2 * e, d));
    }
    let n = 2 * e / d;
    if n <= d {
        return cx.refuse(No::Undefined, say!("There is no such graph: it would have {n} vertices, and then a vertex has at most {most} others to be joined with", n, most = n - 1));
    }
    cx.note("The degrees add up to twice the number of edges");
    done(n)
}
/// Euler: v - e + f = 2.
pub fn faces(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, e) = (count(cx, &a[0], 1, 1_000_000_000)? as i64, count(cx, &a[1], 0, 1_000_000_000)? as i64);
    if e < v - 1 {
        return cx.refuse(No::Undefined, say!("{v} vertices in one piece need at least {least} edges", v, least = v - 1));
    }
    if v > 2 && e > 3 * v - 6 || v <= 2 && e > v - 1 {
        return cx.refuse(No::Undefined, say!("No graph with {v} vertices and {e} edges can be drawn without crossings, unless two edges join the same vertices", v, e));
    }
    cx.note("By Euler's formula: vertices - edges + faces = 2, for a graph in one piece that is drawn without crossings. The region outside counts as a face. For a solid with flat sides and no hole it is the same");
    done(e - v + 2)
}
pub fn koenigsberg(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Euler showed it in 1736. The four parts of the town had 5, 3, 3 and 3 bridges. Who passes through a part uses its bridges in pairs, so at most two parts, the start and the end, may have an odd number, and here all four have");
    truth(false)
}

// ---------- counting ----------
/// Rounds through all vertices, by sets: how many ways lead from the first vertex through a set to each of its members.
pub fn rounds(cx: &mut Cx, a: &[Expr]) -> R {
    let g = net(cx, a)?;
    let n = g.v.len();
    if n > 15 {
        return cx.refuse(No::Unsupported, "Such rounds are counted for up to 15 vertices");
    }
    if n < 3 {
        return done(0);
    }
    cx.spend((n * n) as u64 * (1 << (n - 1)) * 2)?;
    let mut to = vec![0usize; n];
    g.e.iter().filter(|e| e.0 != e.1).for_each(|e| { to[e.0] |= 1 << e.1; if !g.arrows { to[e.1] |= 1 << e.0 } });
    let m = n - 1;
    let mut ways = vec![0u64; m << m];
    (0..m).filter(|k| to[0] >> (k + 1) & 1 == 1).for_each(|k| ways[(1 << k) * m + k] = 1);
    for set in 1..1usize << m {
        for k in (0..m).filter(|k| set >> k & 1 == 1) {
            let w = ways[set * m + k];
            if w > 0 {
                (0..m).filter(|j| set >> j & 1 == 0 && to[k + 1] >> (j + 1) & 1 == 1).for_each(|j| ways[(set | 1 << j) * m + j] += w);
            }
        }
    }
    let all: u64 = (0..m).filter(|k| to[k + 1] & 1 == 1).map(|k| ways[((1 << m) - 1) * m + k]).sum();
    cx.note(if g.arrows { "Rounds that differ only in where they begin count once" } else { "Rounds that differ only in where they begin, or in the direction, count once" });
    done((if g.arrows { all } else { all / 2 }) as i64)
}
/// In how many ways the vertices fall into k groups without an edge inside; each such way has x (x - 1) ... (x - k + 1) colourings.
pub fn colourings(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lines(cx, a, "The chromatic polynomial")?;
    let n = g.v.len();
    if n > 12 {
        return cx.refuse(No::Unsupported, "The chromatic polynomial is worked out for up to 12 vertices");
    }
    if let Some(e) = g.e.iter().find(|e| e.0 == e.1) {
        cx.note(say!("{x} is joined with itself, so no colouring is possible", x = g.v[e.0]));
        return done(0);
    }
    cx.spend(10 * 3u64.pow(n as u32))?;
    let mut near = vec![0usize; n];
    g.e.iter().for_each(|e| { near[e.0] |= 1 << e.1; near[e.1] |= 1 << e.0 });
    let free: Vec<bool> = (0..1usize << n).map(|s| (0..n).all(|k| s >> k & 1 == 0 || near[k] & s == 0)).collect();
    // The group of the lowest vertex is chosen first, so that no way is counted twice
    let mut ways = vec![vec![0i64; n + 1]; 1 << n];
    ways[0][0] = 1;
    for s in 1..1usize << n {
        let low = s & s.wrapping_neg();
        let rest = s ^ low;
        let mut t = rest;
        loop {
            if free[t | low] {
                for k in 0..n { let w = ways[rest ^ t][k]; ways[s][k + 1] += w }
            }
            if t == 0 { break }
            t = (t - 1) & rest;
        }
    }
    let x = &a[1];
    let mut all = vec![];
    let mut falling: Vec<Expr> = vec![];
    for (k, w) in ways[(1 << n) - 1].iter().enumerate() {
        if *w > 0 { all.push(Expr::call("Times", [Expr::from(*w)].into_iter().chain(falling.iter().cloned()).collect())) }
        falling.push(Expr::call("Plus", vec![x.clone(), Expr::from(-(k as i64))]));
    }
    cx.note(say!("With {x} colours it says in how many ways the vertices can be coloured so that no edge joins two of the same", x = x.clone()));
    let p = cx.value(&Expr::call("Factor", vec![Expr::call("Plus", all)]))?;
    done(p)
}

// ---------- tasks that wait for each other ----------
/// `{A, 3, {}}, {B, 2, {A}}`: a name, how long it takes, and what has to be done before.
pub fn is_tasks(e: &Expr) -> bool {
    e.is_list() && (1..=200).contains(&e.len()) && e.args().iter().all(|t| matches!(t.args(), [n, w, b] if t.is_list() && n.is_atom() && length(w).is_some_and(|w| !w.0.is_neg()) && b.is_list() && b.args().iter().all(Expr::is_atom)))
}
/// "A 3, B 2 after A, C 4 days after A, D 1 after B and C"
pub fn tasks(t: &str) -> Option<Expr> {
    let mut v: Vec<Expr> = vec![];
    // "after B, C" goes on behind the comma: a piece without a number belongs to the one before
    let mut pieces: Vec<String> = vec![];
    for p in t.trim().trim_end_matches(['?', '.']).split([',', ';', '\n']).map(str::trim).filter(|p| !p.is_empty()) {
        match pieces.last_mut() { Some(l) if !p.contains(|c: char| c.is_ascii_digit()) => *l = format!("{l} and {p}"), _ => pieces.push(p.trim_start_matches("and ").into()) }
    }
    for p in &pieces {
        let (own, before) = [" after ", " needs ", " depends on ", " follows "].iter().find_map(|w| p.split_once(w)).unwrap_or((p, ""));
        let own = own.replace([':', '=', '(', ')'], " ");
        let (n, long) = own.trim().split_once(' ')?;
        let long = long.trim();
        let long = long.strip_prefix("takes ").unwrap_or(long);
        let before = before.split(" and ").map(str::trim).filter(|b| !b.is_empty() && !matches!(*b, "nothing" | "none" | "-")).map(name).collect::<Option<Vec<_>>>()?;
        v.push(Expr::list(vec![name(n)?, unit::exact(long).or_else(|| unit::read(long))?, Expr::list(before)]));
    }
    (v.len() > 1).then(|| Expr::list(v)).filter(is_tasks)
}
pub fn critical(cx: &mut Cx, a: &[Expr]) -> R {
    let t: Vec<&[Expr]> = a[0].args().iter().map(Expr::args).collect();
    let n = t.len();
    cx.spend(100 * (n * n) as u64)?;
    let mut names: Vec<&Expr> = t.iter().map(|t| &t[0]).collect();
    names.sort_by(|a, b| quod_expr::cmp(a, b));
    if names.windows(2).any(|w| w[0] == w[1]) {
        return cx.refuse(No::Input, "Two tasks have the same name");
    }
    let (mut before, mut long, mut in_unit) = (vec![], vec![], None);
    for x in &t {
        let Some((mut w, u)) = length(&x[1]) else { return cx.refuse(No::Input, "Say how long each task takes, as in A 3, B 2 after A") };
        let first = *in_unit.get_or_insert(u);
        if first != u {
            // "1 day" beside "2 days", or hours beside days
            match (unit::unit(first), unit::unit(u)) { (Some(a), Some(b)) if a.dim == b.dim && a.pi == b.pi && a.root == b.root => w = &(&w * &b.factor) / &a.factor, _ => return cx.refuse(No::Input, "Give a time for each task, or a plain number for each") }
        }
        long.push(w);
        let mut b = vec![];
        for p in x[2].args() {
            match t.iter().position(|y| y[0] == *p) { Some(k) => b.push(k), None => return cx.refuse(No::Input, say!("{x} waits for {p}, and there is no task {p}", x = x[0].clone(), p)) }
        }
        before.push(b);
    }
    // The end of each task, once those before it are known
    let mut end: Vec<Option<Rat>> = vec![None; n];
    let mut order = vec![];
    while order.len() < n {
        let Some(k) = (0..n).find(|k| end[*k].is_none() && before[*k].iter().all(|b| end[*b].is_some())) else { return cx.refuse(No::Undefined, "Some tasks wait for each other in a ring, so none of them can begin") };
        let from = before[k].iter().filter_map(|b| end[*b].clone()).max().unwrap_or(Rat::zero());
        end[k] = Some(&from + &long[k]);
        order.push(k);
    }
    let end: Vec<Rat> = end.into_iter().flatten().collect();
    let all = end.iter().max().cloned().unwrap_or(Rat::zero());
    // How late each may end without making the whole later
    let mut late = vec![all.clone(); n];
    for k in order.iter().rev() {
        for b in &before[*k] { let l = &late[*k] - &long[*k]; if l < late[*b] { late[*b] = l } }
    }
    let mut at = (0..n).find(|k| end[*k] == all).unwrap_or(0);
    let mut path = vec![at];
    while let Some(b) = before[at].iter().copied().find(|b| end[*b] == &end[at] - &long[at]) { path.push(b); at = b }
    path.reverse();
    let sized = |w: &Rat| match in_unit { Some(u) if !u.is_empty() => unit::quantity(Expr::rat(w.clone()), u), _ => Expr::rat(w.clone()) };
    let slack: Vec<Expr> = (0..n).filter(|k| late[*k] != end[*k]).map(|k| Expr::call("Rule", vec![t[k][0].clone(), sized(&(&late[k] - &end[k]))])).collect();
    if (0..n).any(|k| late[k] == end[k] && !path.contains(&k)) { cx.note("Other tasks may not be late either: there is more than one way as long as this one") }
    cx.note("Tasks that do not wait for each other are done at the same time. If a task of this way is late, the whole is late");
    if !slack.is_empty() { cx.note(say!("So much later may the others be: {slack}", slack = Expr::list(slack))) }
    let rule = |w: &str, v: Expr| Expr::call("Rule", vec![Expr::str(w), v]);
    done(Expr::list(vec![rule("time", sized(&all)), rule("critical path", Expr::list(path.into_iter().map(|k| t[k][0].clone()).collect()))]))
}
