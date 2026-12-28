//! Turns and mirrors of space that leave one point where it is: the groups that they make, how each is named, and the
//! group of a thing that is given by its points.
use std::f64::consts::{PI, TAU};

pub type V = [f64; 3];
pub type M = [V; 3];
pub const ONE: M = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const PHI: f64 = 1.618_033_988_749_895;

pub fn dot(a: &V, b: &V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: &V, b: &V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn unit(a: &V) -> V {
    let l = dot(a, a).sqrt().max(1e-300);
    a.map(|x| x / l)
}
pub fn on(m: &M, v: &V) -> V {
    [dot(&m[0], v), dot(&m[1], v), dot(&m[2], v)]
}
pub fn turn(m: &M) -> M {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i]))
}
pub fn mul(a: &M, b: &M) -> M {
    let t = turn(b);
    a.map(|r| [dot(&r, &t[0]), dot(&r, &t[1]), dot(&r, &t[2])])
}
pub fn det(m: &M) -> f64 {
    dot(&m[0], &cross(&m[1], &m[2]))
}
pub fn trace(m: &M) -> f64 {
    m[0][0] + m[1][1] + m[2][2]
}
fn times(m: &M, s: f64) -> M {
    m.map(|r| r.map(|x| x * s))
}
fn same(a: &M, b: &M) -> bool {
    a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-3)
}
/// A turn by the angle w about an axis.
pub fn about(axis: &V, w: f64) -> M {
    let ([x, y, z], (s, c)) = (unit(axis), w.sin_cos());
    let d = 1.0 - c;
    [[c + x * x * d, x * y * d - z * s, x * z * d + y * s], [y * x * d + z * s, c + y * y * d, y * z * d - x * s], [z * x * d - y * s, z * y * d + x * s, c + z * z * d]]
}
/// The mirror whose plane is upright on n.
pub fn mirror(n: &V) -> M {
    times(&about(n, PI), -1.0)
}
pub fn made(gens: &[M]) -> Vec<M> {
    let mut all = vec![ONE];
    let mut k = 0;
    while k < all.len() && all.len() <= 200 {
        for g in gens {
            let x = mul(&all[k], g);
            if !all.iter().any(|y| same(y, &x)) { all.push(x) }
        }
        k += 1;
    }
    all
}
/// The signs of Schoenflies up to twelvefold axes. z is the main axis; x is an axis of half a turn or lies in a mirror.
pub fn named(name: &str) -> Option<Vec<M>> {
    let (x, z, c3) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], about(&[1.0, 1.0, 1.0], TAU / 3.0));
    let back = times(&ONE, -1.0);
    let c = |n: usize| about(&z, TAU / n as f64);
    let flat = mirror(&z);
    Some(made(&match name {
        "C1" => vec![], "Cs" => vec![flat], "Ci" => vec![back],
        "T" => vec![c(2), c3], "Th" => vec![c(2), c3, back], "Td" => vec![mul(&c(4), &flat), c3], "O" => vec![c(4), c3], "Oh" => vec![c(4), c3, back],
        "I" => vec![c(2), c3, about(&[0.0, 1.0, PHI], TAU / 5.0)], "Ih" => vec![c(2), c3, about(&[0.0, 1.0, PHI], TAU / 5.0), back],
        _ => {
            let digits: String = name.chars().skip(1).take_while(char::is_ascii_digit).collect();
            let n: usize = digits.parse().ok()?;
            let half = about(&x, PI);
            match (name.chars().next()?, &name[1 + digits.len()..]) {
                ('C', "") if (2..=12).contains(&n) => vec![c(n)],
                ('C', "v") if (2..=12).contains(&n) => vec![c(n), mirror(&[0.0, 1.0, 0.0])],
                ('C', "h") if (2..=12).contains(&n) => vec![c(n), flat],
                ('D', "") if (2..=12).contains(&n) => vec![c(n), half],
                ('D', "h") if (2..=12).contains(&n) => vec![c(n), half, flat],
                ('D', "d") if (2..=12).contains(&n) => vec![mul(&c(2 * n), &flat), half],
                ('S', "") if n % 2 == 0 && (4..=24).contains(&n) => vec![mul(&c(n), &flat)],
                _ => return None,
            }
        }
    }))
}

// ---------- one operation ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sort {
    Nothing,
    Turn,
    Mirror,
    Middle,
    Both,
}
/// A turn by k / n of the full circle about an axis, with a mirror upright on it or without.
#[derive(Clone, Debug)]
pub struct Op {
    pub sort: Sort,
    pub n: usize,
    pub k: usize,
    pub axis: V,
}
fn proper(m: &M) -> (f64, V) {
    let w = ((trace(m) - 1.0) / 2.0).clamp(-1.0, 1.0).acos();
    if w < 1e-3 { return (0.0, [0.0, 0.0, 1.0]) }
    let axis = if (PI - w).abs() < 1e-3 {
        // m + 1 = 2 a a^T
        let c = [0, 1, 2].map(|j| [m[0][j] + ONE[0][j], m[1][j] + ONE[1][j], m[2][j] + ONE[2][j]]);
        c.into_iter().max_by(|a, b| dot(a, a).total_cmp(&dot(b, b))).unwrap_or([0.0, 0.0, 1.0])
    } else { [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]] };
    let a = unit(&axis);
    // One of the two directions, always the same
    let up = if a[2].abs() > 1e-3 { a[2] } else if a[1].abs() > 1e-3 { a[1] } else { a[0] } > 0.0;
    if up { (w, a) } else { (TAU - w, a.map(|x| -x)) }
}
fn part(w: f64) -> (usize, usize) {
    for n in 1..=48 {
        let k = w / TAU * n as f64;
        if (k - k.round()).abs() < 2e-3 { return (n, k.round() as usize % n) }
    }
    (48, (w / TAU * 48.0).round() as usize)
}
pub fn op(m: &M) -> Op {
    if det(m) > 0.0 {
        let (w, axis) = proper(m);
        let (n, k) = part(w);
        return Op { sort: if n == 1 { Sort::Nothing } else { Sort::Turn }, n, k, axis };
    }
    // m = -r, and -1 is half a turn with a mirror
    let (w, axis) = proper(&times(m, -1.0));
    let (n, k) = part((w + PI).rem_euclid(TAU));
    match n { 1 => Op { sort: Sort::Mirror, n: 1, k: 0, axis }, 2 => Op { sort: Sort::Middle, n: 2, k: 1, axis }, _ => Op { sort: Sort::Both, n, k: if k % 2 == 0 { k + n } else { k }, axis } }
}
fn raised(k: usize) -> String {
    if k == 1 { return String::new() }
    k.to_string().chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - 48]).collect()
}
pub fn low(n: usize) -> String {
    n.to_string().chars().map(|c| ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'][c as usize - 48]).collect()
}
// ---------- the group of points ----------
pub enum Found {
    Finite(Vec<M>),
    /// All on one line, with the same two halves or not.
    Line(bool, V),
    /// One point, or a ball.
    Ball,
}
/// Every way to lay the points on points of the same sort.
pub fn group(p: &[(u8, V)]) -> Found {
    let n = p.len() as f64;
    let c = p.iter().fold([0.0; 3], |c, q| [c[0] + q.1[0] / n, c[1] + q.1[1] / n, c[2] + q.1[2] / n]);
    let p: Vec<(u8, V)> = p.iter().map(|q| (q.0, [q.1[0] - c[0], q.1[1] - c[1], q.1[2] - c[2]])).collect();
    let long = |v: &V| dot(v, v).sqrt();
    let near = |a: &V, b: &V| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-3);
    let Some(a) = p.iter().max_by(|a, b| long(&a.1).total_cmp(&long(&b.1))).filter(|a| long(&a.1) > 1e-3) else { return Found::Ball };
    let holds = |m: &M| p.iter().all(|q| { let x = on(m, &q.1); p.iter().any(|r| r.0 == q.0 && near(&r.1, &x)) });
    let Some(b) = p.iter().filter(|b| long(&cross(&a.1, &b.1)) > 1e-2 * long(&a.1)).min_by(|x, y| {
        // The sort with the fewest members leaves the fewest ways to try
        let many = |b: &(u8, V)| p.iter().filter(|q| q.0 == b.0 && (long(&q.1) - long(&b.1)).abs() < 1e-3).count();
        many(x).cmp(&many(y))
    }) else { return Found::Line(holds(&times(&ONE, -1.0)), unit(&a.1)) };
    let frame = |a: &V, b: &V| { let (x, z) = (unit(a), unit(&cross(a, b))); [x, cross(&z, &x), z] };
    let from = frame(&a.1, &b.1);
    let mut all: Vec<M> = vec![];
    let like = |x: &(u8, V), y: &(u8, V)| x.0 == y.0 && (long(&x.1) - long(&y.1)).abs() < 1e-3;
    for d in p.iter().filter(|d| like(d, a)) {
        for e in p.iter().filter(|e| like(e, b) && (dot(&d.1, &e.1) - dot(&a.1, &b.1)).abs() < 3e-3 * long(&a.1)) {
            let to = frame(&d.1, &e.1);
            for s in [1.0, -1.0] {
                let m = mul(&turn(&[to[0], to[1], to[2].map(|x| x * s)]), &from);
                if holds(&m) && !all.iter().any(|x| same(x, &m)) { all.push(m) }
            }
        }
    }
    let first = all.iter().position(|m| same(m, &ONE)).unwrap_or(0);
    all.swap(0, first);
    Found::Finite(all)
}
/// Schoenflies' sign of a finite group.
pub fn name(g: &[M]) -> String {
    let ops: Vec<Op> = g.iter().map(op).collect();
    let has = |s: Sort| ops.iter().any(|o| o.sort == s);
    let (mirrors, middle, all) = (has(Sort::Mirror), has(Sort::Middle), g.len());
    let n = ops.iter().filter(|o| o.sort == Sort::Turn).map(|o| o.n).max().unwrap_or(1);
    let steep = ops.iter().filter(|o| o.sort == Sort::Turn && o.n > 2).fold(Vec::<V>::new(), |mut v, o| { if !v.iter().any(|a| dot(a, &o.axis).abs() > 0.99) { v.push(o.axis) } v });
    if steep.len() > 1 {
        return match (all, middle, mirrors) { (12, ..) => "T", (24, true, _) => "Th", (24, _, true) => "Td", (24, ..) => "O", (48, ..) => "Oh", (60, ..) => "I", _ => "Ih" }.into();
    }
    if n == 1 { return if mirrors { "Cs" } else if middle { "Ci" } else { "C1" }.into() }
    let turns = 1 + ops.iter().filter(|o| o.sort == Sort::Turn).count();
    if turns == n {
        // One axis only
        let axis = ops.iter().find(|o| o.sort == Sort::Turn).map_or([0.0, 0.0, 1.0], |o| o.axis);
        if turns == all { return format!("C{n}") }
        if ops.iter().any(|o| o.sort == Sort::Mirror && dot(&o.axis, &axis).abs() < 0.01) { return format!("C{n}v") }
        return if ops.iter().any(|o| o.sort == Sort::Mirror) { format!("C{n}h") } else { format!("S{}", 2 * n) };
    }
    if turns == all { return format!("D{n}") }
    // A mirror across the main axis; with D2 any of the three axes may be the main one
    let flat = ops.iter().any(|o| o.sort == Sort::Mirror && ops.iter().any(|a| a.sort == Sort::Turn && a.n == n && dot(&a.axis, &o.axis).abs() > 0.99) && (n > 2 || middle));
    format!("D{n}{}", if flat { "h" } else { "d" })
}
/// Turns a thing so that its group stands as `named` has it; `better` says which of several ways is wanted.
pub fn placed(g: &[M], better: impl Fn(&M) -> f64) -> M {
    let Some(want) = named(&name(g)) else { return ONE };
    let mut ways: Vec<V> = g.iter().map(op).filter(|o| !matches!(o.sort, Sort::Nothing | Sort::Middle)).map(|o| o.axis).collect();
    ways.extend(ONE);
    let mut best: Option<(f64, M)> = None;
    let mut seen: Vec<M> = vec![];
    for z in &ways {
        for d in &ways {
            for x in [cross(z, d), cross(&cross(z, d), z)] {
                if dot(&x, &x) < 1e-6 { continue }
                let x = unit(&x);
                let q = [x, cross(z, &x), *z];
                if seen.iter().any(|s| same(s, &q)) { continue }
                seen.push(q);
                let t = turn(&q);
                if g.iter().all(|m| { let x = mul(&mul(&q, m), &t); want.iter().any(|w| same(w, &x)) }) {
                    let s = better(&q);
                    if best.as_ref().is_none_or(|b| s > b.0 + 1e-6) { best = Some((s, q)) }
                    if g.len() > 40 { return q }
                }
            }
        }
    }
    best.map_or(ONE, |b| b.1)
}

// ---------- classes ----------
pub struct Class {
    pub name: String,
    pub of: Vec<usize>,
}
impl Class {
    /// 2C₃, 3σᵥ
    pub fn sign(&self) -> String {
        if self.of.len() == 1 { self.name.clone() } else { format!("{}{}", self.of.len(), self.name) }
    }
}
pub fn find(g: &[M], x: &M) -> usize {
    g.iter().position(|y| same(x, y)).unwrap_or(0)
}
/// The operations that become each other when the thing is turned; g stands as `named` gives it.
pub fn classes(g: &[M], group: &str) -> Vec<Class> {
    let ops: Vec<Op> = g.iter().map(op).collect();
    let mut seen = vec![false; g.len()];
    let mut all: Vec<((usize, usize, usize, usize, usize), Class)> = vec![];
    let cubic = group.starts_with(['T', 'O', 'I']);
    let two = ["C2v", "D2", "D2h"].contains(&group);
    for k in 0..g.len() {
        if seen[k] { continue }
        let mut c: Vec<usize> = g.iter().map(|h| find(g, &mul(&mul(h, &g[k]), &turn(h)))).collect();
        c.sort_unstable();
        c.dedup();
        c.iter().for_each(|x| seen[*x] = true);
        let o = c.iter().map(|x| &ops[*x]).min_by_key(|o| (o.k.min(2 * o.n), o.k)).unwrap_or(&ops[k]);
        let least = c.iter().map(|x| ops[*x].k).min().unwrap_or(1);
        let has = |v: V| c.iter().any(|x| dot(&ops[*x].axis, &v).abs() > 0.999);
        let (x, y, z) = (has(ONE[0]), has(ONE[1]), has(ONE[2]));
        let even = ops.iter().filter(|o| o.sort == Sort::Turn && o.axis[2] > 0.999).map(|o| o.n).max().unwrap_or(1) % 2 == 0;
        // How many half turns across the main axis lie at an angle to x says whether there is a second sort of them
        let second = ops.iter().filter(|o| o.sort == Sort::Turn && o.axis[2].abs() < 1e-3).count() > c.len();
        let (rank, name) = match o.sort {
            Sort::Nothing => (0, "E".to_string()),
            Sort::Turn if two => (if z { 3 } else if y { 4 } else { 5 }, format!("C₂{}", if group == "C2v" { "" } else if z { "(z)" } else if y { "(y)" } else { "(x)" })),
            Sort::Turn if cubic => (1, if o.n == 2 && !z { "C₂'".into() } else { format!("C{}{}", low(o.n), raised(least)) }),
            Sort::Turn if z => (1, format!("C{}{}", low(o.n), raised(least))),
            Sort::Turn => if !second && (!even || group.ends_with('d') && !group.starts_with("D2")) { (4, if even { "C₂'".into() } else { "C₂".into() }) } else if x { (4, "C₂'".into()) } else { (5, "C₂''".into()) },
            Sort::Middle => (6, "i".into()),
            Sort::Both => (7, format!("S{}{}", low(o.n), raised(least))),
            Sort::Mirror if two => (if z { 8 } else if y { 9 } else { 10 }, format!("σ{}", if z { "(xy)" } else if y { "(xz)" } else { "(yz)" })),
            Sort::Mirror if cubic => if group.starts_with('I') { (8, "σ".into()) } else if z { (8, "σₕ".into()) } else { (10, "σd".into()) },
            Sort::Mirror if z => (8, "σₕ".into()),
            // y is upright on the plane that holds x
            Sort::Mirror => if group.ends_with('d') { (10, "σd".into()) } else if y || !even { (9, "σᵥ".into()) } else { (10, "σd".into()) },
        };
        let axial = if o.sort == Sort::Turn && z && !cubic { 0 } else { 1 };
        all.push(((rank, axial, usize::MAX - o.n, least, if cubic && o.sort == Sort::Turn && !z { 1 } else { 0 }), Class { name, of: c }));
    }
    all.sort_by(|a, b| a.0.cmp(&b.0));
    // In T and Th a turn and the one back are of two classes, though their axes are the same
    for k in 1..all.len() { if all[k].1.name == all[k - 1].1.name { let n = ops[all[k].1.of[0]].n; all[k].1.name += &raised(n - 1) } }
    all.into_iter().map(|c| c.1).collect()
}

/// A place about which there is something to see: an axis, a plane or the middle.
#[derive(Clone)]
pub struct Element {
    pub sign: String,
    pub sort: Sort,
    pub n: usize,
    pub axis: V,
}
/// Every axis, plane and middle once, with the largest turn about it.
pub fn elements(g: &[M], group: &str) -> Vec<Element> {
    let ops: Vec<Op> = g.iter().map(op).collect();
    let mut v: Vec<Element> = vec![];
    for c in classes(g, group) {
        for o in c.of.iter().map(|k| &ops[*k]).filter(|o| o.sort != Sort::Nothing) {
            let known = v.iter_mut().find(|e| e.sort == o.sort && (o.sort == Sort::Middle || dot(&e.axis, &o.axis).abs() > 0.999));
            let sign = if matches!(o.sort, Sort::Turn | Sort::Both) { let s = c.name.trim_end_matches(['²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹', '¹', '⁰']); s.to_string() } else { c.name.clone() };
            match known {
                Some(e) => if o.n > e.n { (e.n, e.sign) = (o.n, sign) },
                None => v.push(Element { sign, sort: o.sort, n: o.n, axis: o.axis }),
            }
        }
    }
    v
}

// ---------- characters ----------
pub struct Irrep {
    pub name: String,
    pub dim: usize,
    /// For every operation of the group.
    pub chars: Vec<f64>,
    /// Two one-dimensional ones that are complex conjugates of each other, written as one.
    pub pair: bool,
}
pub fn inner(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>() / a.len() as f64
}
/// All irreducible representations; g stands as `named` gives it.
pub fn irreps(g: &[M], group: &str) -> Vec<Irrep> {
    let middle = g.iter().any(|m| op(m).sort == Sort::Middle);
    let flat = !middle && g.iter().any(|m| { let o = op(m); o.sort == Sort::Mirror && o.axis[2].abs() > 0.999 });
    let mut all: Vec<(Vec<f64>, bool, char, usize)> = vec![];
    let put = |c: Vec<f64>, pair: bool, letter: char, index: usize, all: &mut Vec<(Vec<f64>, bool, char, usize)>| if !all.iter().any(|a| a.0.iter().zip(&c).all(|(x, y)| (x - y).abs() < 1e-3)) { all.push((c, pair, letter, index)) };
    if group.starts_with(['T', 'O', 'I']) {
        // Everything is known from the turns; a middle doubles it
        let r: Vec<M> = g.iter().map(|m| times(m, det(m).signum())).collect();
        let d: Vec<f64> = g.iter().map(|m| det(m).signum()).collect();
        let one = vec![1.0; g.len()];
        let t: Vec<f64> = r.iter().map(trace).collect();
        let mut v: Vec<(Vec<f64>, bool, char, usize)> = vec![(one, false, 'A', 1)];
        if group.starts_with('I') {
            let t2: Vec<f64> = t.iter().map(|x| if (x - x.round()).abs() > 0.1 { 1.0 - x } else { *x }).collect();
            let h: Vec<f64> = t.iter().map(|x| x * x - x - 1.0).collect();
            let f = t.iter().zip(&t2).zip(&h).map(|((a, b), h)| a * b - h).collect();
            v[0].3 = 0;
            v.extend([(t, false, 'T', 1), (t2, false, 'T', 2), (f, false, 'G', 0), (h, false, 'H', 0)]);
        } else {
            let bare = |m: &M| m.map(|r| r.map(f64::abs));
            let e = r.iter().map(|m| trace(&bare(m)) - 1.0).collect();
            let full = group.starts_with('O') || group == "Td";
            if full {
                let a2: Vec<f64> = r.iter().map(|m| det(&bare(m))).collect();
                let t2 = t.iter().zip(&a2).map(|(a, b)| a * b).collect();
                v.extend([(a2, false, 'A', 2), (e, false, 'E', 0), (t, false, 'T', 1), (t2, false, 'T', 2)]);
            } else {
                v[0].3 = 0;
                v.extend([(e, true, 'E', 0), (t, false, 'T', 0)]);
            }
        }
        for (c, p, l, i) in v {
            put(c.clone(), p, l, i, &mut all);
            if middle { put(c.iter().zip(&d).map(|(a, b)| a * b).collect(), p, l, i, &mut all) }
        }
    } else {
        // What an operation does to the plane across the main axis, and to the axis itself. With a
        // middle the group is its turns twice over, so the turn in each operation counts, and what
        // the middle does comes from the determinant: D5d has the names of D5 with g and u
        let det3: Vec<f64> = g.iter().map(|m| det(m).signum()).collect();
        let r: Vec<M> = g.iter().map(|m| if middle { times(m, det(m).signum()) } else { *m }).collect();
        let plane: Vec<(f64, bool)> = r.iter().map(|m| { let r = m[0][0] * m[1][1] - m[0][1] * m[1][0] > 0.0; (m[1][0].atan2(m[0][0]), r) }).collect();
        let up: Vec<f64> = r.iter().map(|m| m[2][2].signum()).collect();
        let n = plane.iter().filter(|p| p.1).map(|p| part(p.0.rem_euclid(TAU)).0).max().unwrap_or(1);
        let step = |w: f64| (w / TAU * n as f64).round() as i64;
        let det2: Vec<f64> = plane.iter().map(|p| if p.1 { 1.0 } else { -1.0 }).collect();
        // For a mirror of the plane the angle is twice that of its line
        let b: Vec<f64> = plane.iter().map(|p| if step(p.0).rem_euclid(2) == 0 { 1.0 } else { -1.0 }).collect();
        let cross = plane.iter().any(|p| !p.1);
        let of = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).collect::<Vec<f64>>();
        let one = vec![1.0; g.len()];
        let mut ones = vec![one.clone(), det2.clone()];
        if n % 2 == 0 { ones.extend([b.clone(), of(&b, &det2)]) }
        // The operation whose sign tells A from B, and the one that tells 1 from 2
        let main = plane.iter().zip(&det3).enumerate().filter(|(_, (p, _))| p.1 && part(p.0.rem_euclid(TAU)) == (n, 1 % n)).max_by(|a, b| (a.1 .1).total_cmp(b.1 .1)).map_or(0, |x| x.0);
        let main = if n == 1 { 0 } else { main };
        let side = plane.iter().zip(&det3).enumerate().filter(|(_, (p, _))| !p.1 && p.0.abs() < 1e-3).max_by(|a, b| (a.1 .1).total_cmp(b.1 .1)).map(|x| x.0);
        let turned = ["D2", "D2h"].contains(&group);
        let half = |axis: usize| g.iter().position(|m| { let o = op(m); o.sort == Sort::Turn && dot(&o.axis, &ONE[axis]).abs() > 0.999 }).unwrap_or(0);
        for c in &ones {
            for e in [&one, if middle { &det3 } else { &up }] {
                let c = of(c, e);
                if (inner(&c, &c) - 1.0).abs() > 1e-6 { continue }
                let (letter, index) = if turned {
                    match (c[half(2)] > 0.0, c[half(1)] > 0.0) { (true, true) => ('A', 0), (true, false) => ('B', 1), (false, true) => ('B', 2), _ => ('B', 3) }
                } else { (if c[main] > 0.0 { 'A' } else { 'B' }, if !cross { 0 } else { side.map_or(0, |s| if c[s] > 0.0 { 1 } else { 2 }) }) };
                put(c, false, letter, index, &mut all);
            }
        }
        let real: Vec<Vec<f64>> = all.iter().map(|a| a.0.clone()).collect();
        for m in 1..=n / 2 {
            for e in [&one, if middle { &det3 } else { &up }] {
                let c: Vec<f64> = plane.iter().zip(e).map(|(p, e)| if p.1 { 2.0 * (m as f64 * p.0).cos() * e } else { 0.0 }).collect();
                if real.iter().any(|r| inner(r, &c).abs() > 1e-6) { continue }
                let pair = inner(&c, &c) > 1.5;
                let index = ((c[main] / 2.0).clamp(-1.0, 1.0).acos() / TAU * n as f64).round() as usize;
                put(c, pair, 'E', index, &mut all);
            }
        }
    }
    // g and u by the middle, one or two strokes by the mirror across the axis
    let mark = |c: &[f64]| {
        let sign = |s: Sort| g.iter().position(|m| { let o = op(m); o.sort == s && (s == Sort::Middle || o.axis[2].abs() > 0.999) }).is_none_or(|k| c[k] > 0.0);
        if middle { if sign(Sort::Middle) { "g" } else { "u" } } else if flat { if sign(Sort::Mirror) { "'" } else { "''" } } else { "" }
    };
    let mut v: Vec<(String, char, usize, Irrep)> = all.iter().map(|(c, pair, l, i)| {
        let s = mark(c);
        let alone = *l == 'E' && all.iter().filter(|a| a.2 == 'E' && mark(&a.0) == s).count() == 1;
        let index = if *i == 0 || alone { String::new() } else { low(*i) };
        let tail = match s { "g" => "g", "u" => "u", s => s };
        (s.to_string(), *l, *i, Irrep { name: format!("{l}{index}{tail}"), dim: c[0].round() as usize, chars: c.clone(), pair: *pair })
    }).collect();
    v.sort_by(|a, b| (&a.0, a.1, a.2).cmp(&(&b.0, b.1, b.2)));
    v.into_iter().map(|v| v.3).collect()
}
/// How often each is in a representation.
pub fn parts(rep: &[f64], all: &[Irrep]) -> Vec<f64> {
    all.iter().map(|i| inner(rep, &i.chars) / if i.pair { 2.0 } else { 1.0 }).collect()
}
/// 2A₁ + B₂
pub fn sum(n: &[f64], all: &[Irrep]) -> String {
    let v: Vec<String> = n.iter().zip(all).filter(|x| x.0.round() > 0.0).map(|(n, i)| if n.round() == 1.0 { i.name.clone() } else { format!("{}{}", n.round(), i.name) }).collect();
    if v.is_empty() { "0".into() } else { v.join(" + ") }
}
/// The linear functions, the turns and the squares that change as each representation does.
pub fn functions(g: &[M], all: &[Irrep]) -> Vec<(Vec<String>, Vec<String>)> {
    type F = (&'static str, bool, [f64; 6]);
    // x y z as a vector, Rx Ry Rz as an axial one, xx yy zz xy xz yz as a square
    const S: [F; 7] = [("x²+y²+z²", true, [1.0, 1.0, 1.0, 0.0, 0.0, 0.0]), ("x²+y²", true, [1.0, 1.0, 0.0, 0.0, 0.0, 0.0]), ("z²", true, [0.0, 0.0, 1.0, 0.0, 0.0, 0.0]), ("2z²−x²−y²", true, [-1.0, -1.0, 2.0, 0.0, 0.0, 0.0]), ("x²−y²", true, [1.0, -1.0, 0.0, 0.0, 0.0, 0.0]), ("xy", true, [0.0, 0.0, 0.0, 1.0, 0.0, 0.0]), ("xz", true, [0.0, 0.0, 0.0, 0.0, 1.0, 0.0])];
    let full = |q: &[f64; 6]| [[q[0], q[3] / 2.0, q[4] / 2.0], [q[3] / 2.0, q[1], q[5] / 2.0], [q[4] / 2.0, q[5] / 2.0, q[2]]];
    let mut squares: Vec<(&str, M)> = S.iter().map(|s| (s.0, full(&s.2))).collect();
    squares.push(("yz", full(&[0.0, 0.0, 0.0, 0.0, 0.0, 1.0])));
    let same_v = |a: &V, b: &V| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6);
    let mut used = [false; 8];
    all.iter().map(|i| {
        let f = i.dim as f64 / if i.pair { 2.0 } else { 1.0 } / g.len() as f64;
        let mut lin = vec![];
        for (axial, names) in [(false, ["x", "y", "z"]), (true, ["Rx", "Ry", "Rz"])] {
            let hit: Vec<&str> = (0..3).filter(|k| {
                let mut s = [0.0; 3];
                for (m, c) in g.iter().zip(&i.chars) { let v = on(m, &ONE[*k]); let d = if axial { det(m).signum() } else { 1.0 }; (0..3).for_each(|j| s[j] += f * c * d * v[j]) }
                same_v(&s, &ONE[*k])
            }).map(|k| names[k]).collect();
            if hit.len() > 1 { lin.push(format!("({})", hit.join(", "))) } else { lin.extend(hit.into_iter().map(String::from)) }
        }
        let hit: Vec<usize> = (0..8).filter(|k| {
            let q = &squares[*k].1;
            let mut s = [[0.0; 3]; 3];
            for (m, c) in g.iter().zip(&i.chars) { let x = mul(&mul(m, q), &turn(m)); (0..3).for_each(|a| (0..3).for_each(|b| s[a][b] += f * c * x[a][b])) }
            (0..3).all(|a| (0..3).all(|b| (s[a][b] - q[a][b]).abs() < 1e-6))
        }).collect();
        // The sum of all three only where it does not fall apart; 2z² - x² - y² only together with x² - y²
        let apart = hit.contains(&2);
        let mut sq: Vec<&str> = vec![];
        for k in hit.iter().copied() {
            let skip = used[k] || k == 0 && apart || k == 3 && (apart || !hit.contains(&4)) || k == 1 && hit.contains(&4) && apart;
            if !skip { used[k] = true; sq.push(squares[k].0) }
        }
        let sq: Vec<String> = if i.dim > 1 && sq.len() > 1 {
            if sq.len() == 4 { vec!["(x²−y², xy)".into(), "(xz, yz)".into()] } else { vec![format!("({})", sq.join(", "))] }
        } else if apart && hit.contains(&4) { let mut v = vec!["x²".to_string(), "y²".into(), "z²".into()]; v.extend(hit.iter().filter(|k| **k > 4).map(|k| squares[*k].0.to_string())); v } else { sq.into_iter().map(String::from).collect() };
        (lin, sq)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const NAMES: [&str; 47] = ["C1", "Cs", "Ci", "C2", "C3", "C4", "C5", "C6", "C2v", "C3v", "C4v", "C5v", "C6v", "C2h", "C3h", "C4h", "C5h", "C6h", "D2", "D3", "D4", "D5", "D6", "D2h", "D3h", "D4h", "D5h", "D6h", "D8h", "D2d", "D3d", "D4d", "D5d", "D6d", "S4", "S6", "S8", "S10", "T", "Td", "Th", "O", "Oh", "I", "Ih", "D7h", "D12h"];
    #[test]
    fn groups_are_named_as_they_were_made() {
        for n in NAMES {
            let g = named(n).unwrap();
            assert_eq!(name(&g), n, "{} operations", g.len());
            // A thing that lies in space in any way is put upright again
            let q = mul(&about(&[1.0, 2.0, 0.5], 1.1), &about(&[0.3, -1.0, 2.0], 0.7));
            let h: Vec<M> = g.iter().map(|m| mul(&mul(&q, m), &turn(&q))).collect();
            let p = placed(&h, |_| 0.0);
            assert!(h.iter().all(|m| g.iter().any(|w| same(w, &mul(&mul(&p, m), &turn(&p))))), "{n}");
        }
    }
    /// The names over i, C2′ and σd: Wikipedia, List of character tables for chemically important
    /// 3D point groups, read on 28 December 2026
    #[test]
    fn groups_with_an_odd_axis_and_a_middle() {
        let line = |n: &str| irreps(&named(n).unwrap(), n).iter().map(|i| i.name.clone()).collect::<Vec<_>>().join(" ");
        assert_eq!(line("D3d"), "A₁g A₂g Eg A₁u A₂u Eu");
        assert_eq!(line("D5d"), "A₁g A₂g E₁g E₂g A₁u A₂u E₁u E₂u");
        assert_eq!(line("S6"), "Ag Eg Au Eu");
        let g = named("D5d").unwrap();
        let all = irreps(&g, "D5d");
        let f = functions(&g, &all);
        let place = |n: &str| all.iter().position(|i| i.name == n).unwrap();
        assert_eq!((f[place("A₂u")].0.join(""), f[place("E₁u")].0.join("")), ("z".to_string(), "(x, y)".to_string()));
    }
    #[test]
    fn characters_are_orthogonal_and_complete() {
        for n in NAMES {
            let g = named(n).unwrap();
            let (r, c) = (irreps(&g, n), classes(&g, n));
            let squares: usize = r.iter().map(|i| if i.pair { 2 } else { i.dim * i.dim }).sum();
            assert_eq!(squares, g.len(), "{n}: {:?}", r.iter().map(|i| &i.name).collect::<Vec<_>>());
            assert_eq!(r.iter().map(|i| if i.pair { 2 } else { 1 }).sum::<usize>(), c.len(), "{n}");
            for (a, i) in r.iter().enumerate() {
                for (b, j) in r.iter().enumerate() {
                    let want = if a != b { 0.0 } else if i.pair { 2.0 } else { 1.0 };
                    assert!((inner(&i.chars, &j.chars) - want).abs() < 1e-9, "{n} {} {}", i.name, j.name);
                    assert!(a == b || i.name != j.name, "{n}: {} twice", i.name);
                }
                assert!(c.iter().all(|c| c.of.iter().all(|k| (i.chars[*k] - i.chars[c.of[0]]).abs() < 1e-9)), "{n}");
            }
            let mut names: Vec<&str> = c.iter().map(|c| &c.name[..]).collect();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), c.len(), "{n}: {:?}", c.iter().map(Class::sign).collect::<Vec<_>>());
        }
    }
}
