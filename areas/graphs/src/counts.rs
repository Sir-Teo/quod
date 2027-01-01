//! Questions that numbers alone answer: which degrees a graph can have, how many vertices, edges, faces, trees or colourings
//! there are.
use crate::net::*;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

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
/// The holes of a closed surface from Euler's number.
pub fn genus(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(v), Some(e), Some(f)) = (a[0].as_i64(), a[1].as_i64(), a[2].as_i64()) else { return cx.refuse(No::Input, "Corners, edges and faces are whole numbers") };
    if [v, e, f].iter().any(|x| !(1..1_000_000_000).contains(x)) { return cx.refuse(No::Input, "Corners, edges and faces are at least one each") }
    let x = v - e + f;
    if x > 2 { return cx.refuse(No::Input, say!("V - E + F = {x}, and one closed surface has at most 2. This is more than one piece, or something is counted wrong", x = x)) }
    if x % 2 != 0 { return cx.refuse(No::Input, say!("V - E + F = {x} is odd, which a closed surface with two sides never has. With one side, as the projective plane, it would have {k} crosscaps", x = x, k = 2 - x)) }
    cx.note(say!("Euler's characteristic is V - E + F = {v} - {e} + {f} = {x}, and 2 - 2 g = {x}", v = v, e = e, f = f, x = x));
    cx.note("This holds for one closed surface that has an inside and an outside");
    Ok(quod_area::Out::Done(Expr::from((2 - x) / 2)))
}
