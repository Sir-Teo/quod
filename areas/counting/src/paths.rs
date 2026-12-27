//! Ways through a grid, up a staircase, over a board with dominoes, and through a list of tasks.
use crate::ways::{choose, done, int, numbers, text, told, whole, wholes};
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Int;
use std::collections::BTreeMap;

pub fn is_points(e: &Expr) -> bool {
    e.is_list() && e.len() <= 200 && (0..e.len()).all(|k| e.at(k).and_then(|p| wholes(&p)).is_some_and(|p| p.len() == 2))
}
/// How many ways lead to each crossing: from the left and from below, added.
pub fn grid(w: usize, h: usize, shut: &[[i64; 2]]) -> Vec<Vec<Int>> {
    let mut v = vec![vec![Int::ZERO; w + 1]; h + 1];
    for y in 0..=h {
        for x in 0..=w {
            if shut.contains(&[x as i64, y as i64]) { continue }
            v[y][x] = if x == 0 && y == 0 { Int::ONE } else { &(if x > 0 { v[y][x - 1].clone() } else { Int::ZERO }) + &(if y > 0 { v[y - 1][x].clone() } else { Int::ZERO }) };
        }
    }
    v
}
fn shut(cx: &mut Cx, e: &Expr, w: i64, h: i64) -> R<Vec<[i64; 2]>> {
    let v: Vec<[i64; 2]> = (0..e.len()).filter_map(|k| wholes(&e.at(k)?)?.try_into().ok()).collect();
    if let Some(p) = v.iter().find(|p| !(0..=w).contains(&p[0]) || !(0..=h).contains(&p[1])) { return cx.refuse(No::Input, say!("The point ({x}, {y}) is not in this grid, which goes from (0, 0) to ({w}, {h})", x = p[0], y = p[1], w, h)) }
    if v.iter().any(|p| *p == [0, 0] || *p == [w, h]) { return cx.refuse(No::Input, "The start and the end cannot be closed") }
    Ok(v)
}
pub fn grid_paths(cx: &mut Cx, a: &[Expr]) -> R {
    let closed = !a[2].is_empty();
    let most = if closed { 1000 } else { 100_000 };
    let (w, h) = (whole(cx, &a[0], 0, most, "How many steps go to the right")?, whole(cx, &a[1], 0, most, "How many steps go up")?);
    let v = if closed {
        let shut = shut(cx, &a[2], w, h)?;
        cx.spend((w * h) as u64 * (20 + shut.len() as u64))?;
        let mut v = grid(w as usize, h as usize, &shut);
        cx.note("At every crossing the ways from the left and from below are added. A closed one has 0");
        v.pop().and_then(|mut r| r.pop()).unwrap_or(Int::ZERO)
    } else {
        if w.min(h) > 5000 { return cx.refuse(No::Unsupported, "This number has too many digits to be written down here") }
        cx.spend(w.min(h) as u64 * 200)?;
        let v = choose(w + h, w);
        cx.step("ChooseTheSteps", text(format!("C({w} + {h}, {w}) = C({}, {w})", w + h)), Expr::int(v.clone()));
        v
    };
    cx.note(say!("{w} steps to the right and {h} up, along the lines and never back", w, h));
    told(cx, v)
}
/// "5 by 3 grid" does not say whether one walks on the lines or from field to field.
pub fn grid_either(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, h) = (whole(cx, &a[0], 1, 5000, "How many squares there are across")?, whole(cx, &a[1], 1, 5000, "How many squares there are upwards")?);
    cx.spend((w + h) as u64 * 200)?;
    cx.note("From one corner to the opposite one by the shortest way, without going back");
    done(Expr::list(vec![crate::ways::rule("along the lines, around the squares", Expr::int(choose(w + h, w))), crate::ways::rule("from square to square", Expr::int(choose(w + h - 2, w - 1)))]))
}
pub fn grid_through(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, h) = (whole(cx, &a[0], 0, 5000, "How many steps go to the right")?, whole(cx, &a[1], 0, 5000, "How many steps go up")?);
    let Some([x, y]) = wholes(&a[2]).and_then(|v| <[i64; 2]>::try_from(v).ok()).filter(|p| (0..=w).contains(&p[0]) && (0..=h).contains(&p[1])) else { return cx.refuse(No::Input, "The point on the way has to lie in the grid, as {2, 1}") };
    cx.spend((w + h) as u64 * 400)?;
    let (one, two) = (choose(x + y, x), choose(w - x + h - y, w - x));
    cx.step("EachPart", text(format!("to ({x}, {y}): C({}, {x})", x + y)), Expr::int(one.clone()));
    cx.step("EachPart", text(format!("from there on: C({}, {})", w - x + h - y, w - x)), Expr::int(two.clone()));
    let v = &one * &two;
    cx.step("MultiplyChoices", text(format!("{one} × {two}")), Expr::int(v.clone()));
    told(cx, v)
}
/// Every crossing with its number; the far corner can be pulled.
pub fn grid_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, h) = (whole(cx, &a[0], 1, 12, "How many steps go to the right")?, whole(cx, &a[1], 1, 12, "How many steps go up")?);
    // While the corner is pulled a closed point can come to lie outside
    let all: Vec<Expr> = (0..a[2].len()).filter_map(|k| a[2].at(k)).filter(|p| wholes(p).is_some_and(|p| p[0] <= w && p[1] <= h && p != [w, h])).collect();
    let shut = shut(cx, &Expr::list(all), w, h)?;
    let v = grid(w as usize, h as usize, &shut);
    let mut p = Picture::new([-0.6, 12.8], [-0.6, h.max(4) as f64 + 0.8]);
    for x in 0..=w { p = p.line([[x as f64, 0.0], [x as f64, h as f64]], "faint", 1.0) }
    for y in 0..=h { p = p.line([[0.0, y as f64], [w as f64, y as f64]], "faint", 1.0) }
    // One way of all: each corner on it is reached by at least one way that is open
    let (mut x, mut y, mut way) = (w as usize, h as usize, vec![[w as f64, h as f64]]);
    while !v[y][x].is_zero() && (x, y) != (0, 0) {
        if x > 0 && !v[y][x - 1].is_zero() && (y == 0 || (x + y) % 2 == 0 || v[y - 1][x].is_zero()) { x -= 1 } else { y -= 1 }
        way.push([x as f64, y as f64]);
    }
    if way.len() > 1 { p = p.line(way, "series1", 3.0) }
    for (y, row) in v.iter().enumerate() {
        for (x, n) in row.iter().enumerate() {
            let at = [x as f64, y as f64];
            p = if shut.contains(&[x as i64, y as i64]) { let d = 0.16; p.line([[at[0] - d, at[1] - d], [at[0] + d, at[1] + d]], "bad", 2.5).line([[at[0] - d, at[1] + d], [at[0] + d, at[1] - d]], "bad", 2.5) } else { p.text([at[0] + 0.08, at[1] + 0.22], n.to_string(), "ink", 1) };
        }
    }
    let e = Expr::call("Hold", vec![Expr::call("GridPathsPicture", vec![Expr::sym("x"), Expr::sym("y"), a[2].clone()])]);
    let p = p.handle([w as f64, h as f64], quod_area::draw::Way::Plane([[1.0, 12.0], [1.0, 12.0]]), &["x", "y"], &[("call", e)]).grip("the far corner", Some([1, 1]));
    done(p.say(say!("A grid with {w} steps to the right and {h} up. At every crossing stands how many ways lead there; at the far corner {n}. One of them is drawn", w, h, n = Expr::int(v[h as usize][w as usize].clone()))).done())
}
/// Never above the diagonal.
pub fn below_diagonal(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 5000, "How many steps go each way")?;
    cx.spend(n as u64 * 200)?;
    let v = &choose(2 * n, n) / &int(n + 1);
    cx.step("ChooseTheSteps", text(format!("all ways: C({}, {n})", 2 * n)), Expr::int(choose(2 * n, n)));
    cx.step("OnePartOf", text(format!("one in {n} + 1 stays on its side")), Expr::int(v.clone()));
    cx.note("The way may touch the diagonal and does not cross it. These are the Catalan numbers");
    told(cx, v)
}
pub fn is_steps(e: &Expr) -> bool {
    wholes(e).is_some_and(|v| (1..=20).contains(&v.len()) && v.iter().all(|n| (1..=1000).contains(n)) && (1..v.len()).all(|k| !v[..k].contains(&v[k])))
}
pub fn stairs(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 5000, "How many stairs there are")?;
    let steps = wholes(&a[1]).unwrap_or_default();
    cx.spend(n as u64 * 40 * steps.len() as u64)?;
    let mut v = vec![Int::ONE];
    for k in 1..=n { v.push(steps.iter().filter(|s| **s <= k).fold(Int::ZERO, |t, s| &t + &v[(k - s) as usize])) }
    let first: Vec<String> = v.iter().skip(1).take(8).map(|x| x.to_string()).collect();
    if n > 1 { cx.step("LastStep", text(format!("add the ways for {}", numbers(&steps.iter().filter(|s| **s <= n).map(|s| n - s).collect::<Vec<_>>()))), Expr::int(v[n as usize].clone())) }
    cx.note(say!("The order of the steps counts. For 1, 2, 3 stairs and so on: {f}{d}", f = first.join(", "), d = if n > 8 { " ..." } else { "" }));
    told(cx, v.pop().unwrap_or(Int::ONE))
}
/// Dominoes on a board, one field after the other. Known is which of the next fields are taken already.
pub fn domino(m: usize, n: usize) -> Int {
    let (m, n) = (m.min(n), m.max(n));
    let mut now: BTreeMap<u32, Int> = [(0, Int::ONE)].into();
    for k in 0..m * n {
        let mut next: BTreeMap<u32, Int> = BTreeMap::new();
        for (s, w) in &now {
            let mut put = |t: u32| { let e = next.entry(t).or_insert(Int::ZERO); *e = &*e + w };
            if s & 1 == 1 { put(s >> 1); continue }
            if (k + 1) % m != 0 && s & 2 == 0 { put((s | 2) >> 1) }
            if k + m < m * n { put((s | 1 << m) >> 1) }
        }
        now = next;
    }
    now.remove(&0).unwrap_or(Int::ZERO)
}
pub fn dominoes(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, n) = (whole(cx, &a[0], 1, 1000, "How many squares there are one way")?, whole(cx, &a[1], 1, 1000, "How many squares there are the other way")?);
    let small = m.min(n);
    if small > 14 { return cx.refuse(No::Unsupported, "One side may have at most 14 squares here") }
    cx.spend((m * n) as u64 * (1 << small) * 10)?;
    cx.note(if m * n % 2 == 1 { "The number of squares is odd, and every domino covers two" } else { "Every domino covers two squares side by side. Ways that can be turned into each other are counted each" });
    told(cx, domino(m as usize, n as usize))
}

// ---------- tasks ----------
/// `{"a" -> "b"}`: a before b.
pub fn is_before(e: &Expr) -> bool {
    e.is_list() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r.len() == 2 && r[0] != r[1]))
}
pub fn task_orders(cx: &mut Cx, a: &[Expr]) -> R {
    let all: Vec<Expr> = (0..a[0].len()).filter_map(|k| a[0].at(k)).collect();
    let n = all.len();
    if n > 18 || n == 0 { return cx.refuse(No::Unsupported, "From 1 to 18 tasks are possible here") }
    let mut before = vec![0u32; n];
    for r in a[1].args() {
        let [p, q] = r.args() else { continue };
        let (Some(p), Some(q)) = (all.iter().position(|x| x == p), all.iter().position(|x| x == q)) else { return cx.refuse(No::Input, say!("The rule {r} names something that is not among the tasks", r)) };
        before[q] |= 1 << p;
    }
    cx.spend((n as u64) << (n + 3))?;
    // How many orders there are for each set of tasks that are done already
    let mut ways = vec![Int::ZERO; 1 << n];
    ways[0] = Int::ONE;
    for s in 0..1usize << n {
        if ways[s].is_zero() { continue }
        for k in 0..n { if s >> k & 1 == 0 && before[k] as usize & !s == 0 { ways[s | 1 << k] = &ways[s | 1 << k] + &ways[s] } }
    }
    let v = ways.pop().unwrap_or(Int::ZERO);
    cx.note(if v.is_zero() { say!("The rules go round in a circle, so no order fits them all") } else { say!("Without a rule there are {n}! = {f}", n, f = Expr::int(crate::ways::factorial(n as i64))) });
    done(Expr::int(v))
}
/// "a before b, c before d": the names as they were typed, numbers as numbers.
pub fn read_before(t: &str) -> Option<Expr> {
    let name = |t: &str| Some(t.trim()).filter(|t| !t.is_empty() && !t.contains(' ')).map(|t| crate::read::number(t).filter(|_| t.starts_with(|c: char| c.is_ascii_digit())).map_or_else(|| Expr::str(t), Expr::from));
    t.replace(" and ", ",").split(',').map(|p| { let (a, b) = p.split_once(" before ")?; Some(Expr::call("Rule", vec![name(a)?, name(b)?])) }).collect::<Option<Vec<_>>>().map(Expr::list)
}
pub fn said_before(e: &Expr) -> String {
    let name = |e: &Expr| e.as_str().map_or_else(|| e.to_string(), String::from);
    e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} before {}", name(&r[0]), name(&r[1]))).collect::<Vec<_>>().join(", ")
}
