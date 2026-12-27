//! Finite sets with names, formulas such as A ∪ (B \ C), how many are in each part, and the picture of Venn.
use crate::stmt::{self, S};
use crate::work::{done, findings, items, rule, text};
use quod_area::{draw::Picture, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

/// A formula in the names of these sets, and for each name its place in the formula.
fn formula(cx: &mut Cx, e: &Expr) -> R<(S, Vec<String>)> {
    let t = e.as_str().unwrap_or("");
    match stmt::sets(t, &mut |_| None) {
        Some(r) if r.names.len() <= 6 => Ok((r.is, r.names)),
        _ => cx.refuse(No::Input, say!("{t} is no formula of sets such as \"A ∪ (B ∩ C)\", with ∪, ∩, \\, Δ and ' behind what is left out", t)),
    }
}
pub fn is_formula(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| stmt::sets(t, &mut |_| None).is_some())
}
/// `A ∪ B`, `complement of A`, but no single name.
pub fn read_formula(t: &str) -> Option<Expr> {
    let r = stmt::sets(t, &mut |_| None)?;
    let capital = |n: &String| n.starts_with(|c: char| c.is_uppercase());
    (!matches!(r.is, S::Var(_) | S::Is(_)) && !r.names.is_empty() && r.names.iter().all(capital)).then(|| text(r.is.text(&r.names, true)))
}
/// `{"A" -> {1, 2}}`
type Named = Vec<(String, Vec<Expr>)>;
fn named(cx: &mut Cx, e: &Expr) -> R<Named> {
    let v = items(e).iter().map(|r| { let r = r.args_of("Rule")?; Some((r[0].as_str().map(String::from).or(r[0].as_sym().map(|s| s.name().into()))?, r[1].is_list().then(|| items(&r[1]))?)) }).collect::<Option<Named>>();
    match v {
        Some(v) => { cx.spend(v.iter().map(|s| 20 * s.1.len() as u64).sum())?; Ok(v) }
        None => cx.refuse(No::Input, "Sets are given with their names: {\"A\" -> {1, 2}, \"B\" -> {2, 3}}"),
    }
}
/// The elements in order, each once.
fn sorted(cx: &mut Cx, v: Vec<Expr>) -> R<Vec<Expr>> {
    let e = cx.value(&Expr::call("Union", vec![Expr::list(v)]))?;
    Ok(items(&e))
}
struct World {
    s: S,
    names: Vec<String>,
    sets: Named,
    all: Vec<Expr>,
    /// Was a set of everything given?
    whole: bool,
}
impl World {
    /// Which of the sets of the formula has this element, a bit for each.
    fn place(&self, x: &Expr) -> usize {
        self.names.iter().enumerate().filter(|(_, n)| self.sets.iter().any(|s| s.0 == **n && s.1.contains(x))).fold(0, |m, (k, _)| m | 1 << k)
    }
}
fn holds(s: &S, place: usize) -> bool {
    s.at(&|k| place >> k & 1 == 1)
}
fn world(cx: &mut Cx, a: &[Expr]) -> R<World> {
    let ((s, names), sets) = (formula(cx, &a[0])?, named(cx, &a[1])?);
    if let Some(n) = names.iter().find(|n| !sets.iter().any(|s| s.0 == **n)) { return cx.refuse(No::Input, say!("The set {n} is in the formula, and nothing says what is in it", n)) }
    let own: Vec<Expr> = sets.iter().filter(|s| names.contains(&s.0)).flat_map(|s| s.1.clone()).collect();
    let (whole, given) = (!a[2].is_empty(), items(&a[2]));
    if whole { if let Some(x) = own.iter().find(|x| !given.contains(x)) { return cx.refuse(No::Input, say!("{x} is in one of the sets and not in the set of everything", x)) } }
    // What is in no set belongs to the answer: without a set of everything nobody can name it
    if !whole && holds(&s, 0) { return cx.refuse(No::Input, "This asks for what is left out, so it has to be said of what: U = {1, 2, 3, 4, 5}") }
    let all = sorted(cx, if whole { given } else { own })?;
    cx.spend((all.len() * sets.iter().map(|s| s.1.len()).sum::<usize>()) as u64)?;
    Ok(World { s, names, sets, all, whole })
}
pub fn combine(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, a)?;
    let v: Vec<Expr> = w.all.iter().filter(|x| holds(&w.s, w.place(x))).cloned().collect();
    if v.is_empty() { cx.note("Nothing belongs to it: it is the empty set") }
    done(Expr::list(v))
}
pub fn overview(cx: &mut Cx, a: &[Expr]) -> R {
    let sets = named(cx, &a[0])?;
    let [(p, x), (q, y)] = &sets[..] else { return cx.refuse(No::Input, "This compares two sets") };
    let (x, y) = (sorted(cx, x.clone())?, sorted(cx, y.clone())?);
    cx.spend((x.len() * y.len()) as u64)?;
    let both: Vec<Expr> = x.iter().filter(|e| y.contains(e)).cloned().collect();
    let only = |u: &[Expr], v: &[Expr]| u.iter().filter(|e| !v.contains(e)).cloned().collect::<Vec<_>>();
    let (l, r) = (only(&x, &y), only(&y, &x));
    let union = sorted(cx, x.iter().chain(&y).cloned().collect())?;
    let says = match (l.is_empty(), r.is_empty(), both.is_empty()) {
        (true, true, _) => format!("{p} and {q} are equal"),
        (true, ..) => format!("{p} is a subset of {q}"),
        (_, true, _) => format!("{q} is a subset of {p}"),
        (_, _, true) => format!("{p} and {q} have nothing in common"),
        _ => format!("{p} and {q} overlap, and neither is a subset of the other"),
    };
    let set = |v: Vec<Expr>| text(write(&v));
    let names = [format!("{p} ∪ {q}"), format!("{p} ∩ {q}"), format!("{p} \\ {q}"), format!("{q} \\ {p}")];
    let v = [union, both, l, r];
    let rest = names.iter().map(String::as_str).zip(v.into_iter().map(set)).collect();
    findings("CompareSets", a, says, rest)
}
pub fn write(v: &[Expr]) -> String {
    if v.is_empty() { "∅".into() } else { format!("{{{}}}", v.iter().map(short).collect::<Vec<_>>().join(", ")) }
}
fn short(e: &Expr) -> String {
    if e.is_list() { write(&items(e)) } else { e.as_str().map_or_else(|| e.to_string(), String::from) }
}

// ---------- how many ----------
/// Row by row over fractions: is `want` a sum of multiples of the rows, and what is then its value?
#[derive(Clone)]
struct Rows(Vec<(Vec<Rat>, Rat)>);
impl Rows {
    fn reduce(&self, mut r: Vec<Rat>, mut v: Rat) -> (Vec<Rat>, Rat) {
        for (row, value) in &self.0 {
            let Some(k) = row.iter().position(|x| !x.is_zero()) else { continue };
            let t = r[k].clone();
            if t.is_zero() { continue }
            for (x, y) in r.iter_mut().zip(row) { *x = &*x - &(&t * y) }
            v = &v - &(&t * value);
        }
        (r, v)
    }
    /// `false` if it goes against what is known.
    fn add(&mut self, r: Vec<Rat>, v: Rat) -> bool {
        let (r, v) = self.reduce(r, v);
        let Some(k) = r.iter().position(|x| !x.is_zero()) else { return v.is_zero() };
        let by = r[k].recip();
        let (r, v): (Vec<Rat>, Rat) = (r.iter().map(|x| x * &by).collect(), &v * &by);
        for (row, value) in &mut self.0 {
            let t = row[k].clone();
            if t.is_zero() { continue }
            for (x, y) in row.iter_mut().zip(&r) { *x = &*x - &(&t * y) }
            *value = &*value - &(&t * &v);
        }
        self.0.push((r, v));
        true
    }
    fn value(&self, r: Vec<Rat>) -> Option<Rat> {
        let (r, v) = self.reduce(r, Rat::zero());
        r.iter().all(Rat::is_zero).then(|| -&v)
    }
}
fn mask(s: &S, n: usize) -> Vec<Rat> {
    (0..1usize << n).map(|p| Rat::from(holds(s, p) as i64)).collect()
}
struct Counts {
    names: Vec<String>,
    rows: Rows,
    /// Which parts are in one of the numbers that are given. The others can be of any size.
    seen: Vec<bool>,
    /// What the names stand for, if somebody said it.
    called: Vec<(String, String)>,
}
fn counts(cx: &mut Cx, given: &Expr, called: &Expr) -> R<Counts> {
    let how = "Numbers are given for formulas of sets: {\"A\" -> 20, \"B\" -> 15, \"A ∩ B\" -> 5}, and \"U\" for all";
    let mut v = vec![];
    for r in items(given) {
        let Some([f, n]) = r.args_of("Rule") else { return cx.refuse(No::Input, how) };
        let Some(n) = n.as_rat().filter(|n| n.is_int() && !n.is_neg()) else { return cx.refuse(No::Undefined, "How many there are is a whole number from 0 on") };
        // "U" by itself is everything
        v.push((formula(cx, f)?, n));
    }
    let mut names: Vec<String> = v.iter().flat_map(|x| x.0 .1.clone()).collect();
    names.sort();
    names.dedup();
    if names.is_empty() || names.len() > 3 { return cx.refuse(No::Input, "This works for one, two or three sets") }
    let mut rows = Rows(vec![]);
    let mut seen = vec![false; 1 << names.len()];
    for ((s, own), n) in v {
        let m = mask(&rename(&s, &own, &names), names.len());
        seen.iter_mut().zip(&m).for_each(|(s, x)| *s |= !x.is_zero());
        if !rows.add(m, n) { return cx.refuse(No::Undefined, "These numbers go against each other: there are no such sets") }
    }
    let called = items(called).iter().filter_map(|r| { let r = r.args_of("Rule")?; Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string())) }).collect();
    cx.spend(5000)?;
    let c = Counts { names, rows, seen, called };
    for p in 0..1usize << c.names.len() {
        if let Some(n) = c.part(p) { if n.is_neg() { return cx.refuse(No::Undefined, say!("With these numbers {n} would be in the part {part}, which cannot be", n = Expr::rat(n), part = c.name(p))) } }
    }
    if c.corners().is_empty() { return cx.refuse(No::Undefined, "These numbers go against each other: there are no such sets") }
    Ok(c)
}
fn rename(s: &S, from: &[String], to: &[String]) -> S {
    let one = |x: &S| rename(x, from, to);
    match s {
        S::Is(b) => S::Is(*b),
        S::Var(k) => S::Var(to.iter().position(|n| *n == from[*k]).unwrap_or(0)),
        S::Not(a) => S::Not(Box::new(one(a))),
        S::And(a) => S::And(a.iter().map(one).collect()),
        S::Or(a) => S::Or(a.iter().map(one).collect()),
        S::Xor(a) => S::Xor(a.iter().map(one).collect()),
        S::Same(a) => S::Same(a.iter().map(one).collect()),
        S::Then(a, b) => S::Then(Box::new(one(a)), Box::new(one(b))),
    }
}
impl Counts {
    fn part(&self, p: usize) -> Option<Rat> {
        self.rows.value((0..1usize << self.names.len()).map(|k| Rat::from((k == p) as i64)).collect())
    }
    /// The ways to fill the parts, none with less than 0, in which as many parts as possible are empty. Whatever is allowed lies
    /// between these, so there is none if the numbers cannot be, and a sum is smallest and largest at one of them.
    fn corners(&self) -> Vec<Vec<Rat>> {
        let n = self.seen.len();
        let free = n - self.rows.0.len();
        (0..1usize << n).filter(|m| m.count_ones() as usize == free).filter_map(|m| {
            let mut rows = self.rows.clone();
            let unit = |p: usize| (0..n).map(|k| Rat::from((k == p) as i64)).collect::<Vec<_>>();
            if !(0..n).filter(|p| m >> p & 1 == 1).all(|p| rows.add(unit(p), Rat::zero())) { return None }
            (0..n).map(|p| rows.value(unit(p)).filter(|v| !v.is_neg())).collect()
        }).collect()
    }
    /// The least and the most that can be in these parts, where there is a most. Where a corner has half a person in it, whole
    /// numbers may not get as far, and nothing is said.
    fn between(&self, parts: &[Rat]) -> Option<(Rat, Rat)> {
        if parts.iter().zip(&self.seen).any(|(x, seen)| !x.is_zero() && !seen) { return None }
        let corners = self.corners();
        if !corners.iter().flatten().all(Rat::is_int) { return None }
        let v: Vec<Rat> = corners.iter().map(|c| c.iter().zip(parts).fold(Rat::zero(), |s, (x, y)| &s + &(x * y))).collect();
        Some((v.iter().min()?.clone(), v.iter().max()?.clone()))
    }
    fn word(&self, k: usize) -> &str {
        self.called.iter().find(|c| c.0 == self.names[k]).map_or(&self.names[k], |c| &c.1)
    }
    fn name(&self, p: usize) -> String {
        let n = self.names.len();
        let v: Vec<&str> = (0..n).filter(|k| p >> k & 1 == 1).map(|k| self.word(k)).collect();
        match v.len() { 0 => "none of them".into(), l if l == n && n > 1 => if n == 2 { "both".into() } else { "all of them".into() }, _ => format!("only {}", v.join(" and ")) }
    }
}
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let c = counts(cx, &a[0], &a[2])?;
    let (s, own) = formula(cx, &a[1])?;
    if let Some(n) = own.iter().find(|n| !c.names.contains(n)) { return cx.refuse(No::Input, say!("Nothing is said about the set {n}", n)) }
    let parts = mask(&rename(&s, &own, &c.names), c.names.len());
    match c.rows.value(parts.clone()) {
        Some(n) if !n.is_neg() => done(Expr::rat(n)),
        Some(_) => cx.refuse(No::Undefined, "These numbers go against each other: there are no such sets"),
        None => match c.between(&parts) {
            // No part can have less than none, and that alone may settle it
            Some((a, b)) if a == b => done(Expr::rat(a)),
            Some((a, b)) => cx.refuse(No::Undefined, say!("What is given does not settle this number. It is at least {a} and at most {b}. To know it, one more number is needed, such as how many are in both sets or in none", a = Expr::rat(a), b = Expr::rat(b))),
            None => cx.refuse(No::Input, "What is given does not settle this number. One more is needed, such as how many are in both sets, or how many there are altogether"),
        },
    }
}
pub fn parts(cx: &mut Cx, a: &[Expr]) -> R {
    let c = counts(cx, &a[0], &a[1])?;
    let n = c.names.len();
    let mut rest: Vec<(String, Expr)> = (0..1usize << n).rev().filter_map(|p| Some((c.name(p), Expr::rat(c.part(p)?)))).collect();
    let any = c.rows.value(mask(&S::Or((0..n).map(S::Var).collect()), n));
    if let Some(v) = any { rest.push(("at least one of them".into(), Expr::rat(v))) }
    if rest.is_empty() { return cx.refuse(No::Input, "What is given does not settle how many are in any part. One more number is needed, such as how many are in both sets") }
    let says = format!("{} of the {} parts are settled", rest.iter().filter(|r| r.0 != "at least one of them").count(), 1 << n);
    findings("SetParts", a, says, rest.iter().map(|r| (r.0.as_str(), r.1.clone())).collect())
}

// ---------- the picture ----------
/// Circles for one, two or three sets, all of one size.
fn circles(n: usize) -> (Vec<[f64; 2]>, f64) {
    match n { 1 => (vec![[0.0, 0.0]], 2.2), 2 => (vec![[-1.3, 0.0], [1.3, 0.0]], 2.2), _ => (vec![[-1.3, 0.75], [1.3, 0.75], [0.0, -1.5]], 2.2) }
}
struct Plan {
    at: Vec<[f64; 2]>,
    r: f64,
    x: [f64; 2],
    y: [f64; 2],
}
impl Plan {
    fn new(n: usize) -> Plan {
        let (at, r) = circles(n);
        let (lo, hi) = (|k: usize| at.iter().map(|p| p[k] - r).fold(f64::MAX, f64::min), |k: usize| at.iter().map(|p| p[k] + r).fold(f64::MIN, f64::max));
        let (x, y) = ([lo(0) - 0.9, hi(0) + 0.9], [lo(1) - 0.7, hi(1) + 1.0]);
        Plan { at, r, x, y }
    }
    fn place(&self, p: [f64; 2]) -> usize {
        self.at.iter().enumerate().fold(0, |m, (k, c)| m | ((p[0] - c[0]).hypot(p[1] - c[1]) < self.r) as usize * (1 << k))
    }
    /// The place in this part that is farthest from every line, and how far.
    fn middle(&self, part: usize) -> ([f64; 2], f64) {
        let mut best = ([0.0, 0.0], 0.0);
        for i in 1..60 { for j in 1..60 {
            let p = [self.x[0] + (self.x[1] - self.x[0]) * i as f64 / 60.0, self.y[0] + (self.y[1] - self.y[0]) * j as f64 / 60.0];
            if self.place(p) != part { continue }
            let edge = (p[0] - self.x[0]).min(self.x[1] - p[0]).min(p[1] - self.y[0]).min(self.y[1] - 0.6 - p[1]);
            let d = self.at.iter().map(|c| ((p[0] - c[0]).hypot(p[1] - c[1]) - self.r).abs()).fold(edge, f64::min);
            if d > best.1 + 1e-9 { best = (p, d) }
        } }
        best
    }
    /// The parts where the formula holds, as areas between the heights at which lines begin, end or cross.
    fn shade(&self, mut p: Picture, on: &dyn Fn(usize) -> bool) -> Picture {
        let mut turns = vec![self.y[0], self.y[1]];
        for (k, a) in self.at.iter().enumerate() {
            turns.extend([a[1] - self.r, a[1] + self.r]);
            for b in &self.at[..k] {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let d = dx.hypot(dy);
                let h = (self.r * self.r - d * d / 4.0).max(0.0).sqrt();
                turns.extend([(a[1] + b[1]) / 2.0 + dx / d * h, (a[1] + b[1]) / 2.0 - dx / d * h]);
            }
        }
        turns.sort_by(f64::total_cmp);
        // Line k at this height: the borders, then the left and the right half of every circle
        let border = |k: usize, y: f64| match k {
            0 => self.x[0],
            1 => self.x[1],
            k => { let c = self.at[(k - 2) / 2]; let h = (self.r * self.r - (y - c[1]).powi(2)).max(0.0).sqrt(); if k % 2 == 0 { c[0] - h } else { c[0] + h } }
        };
        for w in turns.windows(2).filter(|w| w[1] - w[0] > 1e-9) {
            let mid = (w[0] + w[1]) / 2.0;
            let mut lines: Vec<usize> = [0, 1].into_iter().chain((0..self.at.len()).filter(|k| (mid - self.at[*k][1]).abs() < self.r).flat_map(|k| [2 * k + 2, 2 * k + 3])).collect();
            lines.sort_by(|a, b| border(*a, mid).total_cmp(&border(*b, mid)));
            let mut k = 0;
            while k + 1 < lines.len() {
                let inside = |k: usize| on(self.place([(border(lines[k], mid) + border(lines[k + 1], mid)) / 2.0, mid]));
                if !inside(k) { k += 1; continue }
                let from = k;
                while k + 1 < lines.len() && inside(k) { k += 1 }
                let steps = |line: usize| (0..=16).map(move |t| { let y = w[0] + (w[1] - w[0]) * (0.5 - 0.5 * (std::f64::consts::PI * t as f64 / 16.0).cos()); [border(line, y), y] });
                p = p.area(steps(lines[from]).chain(steps(lines[k]).rev()), "tint1");
            }
        }
        p
    }
}
fn frame(names: &[String], on: Option<&dyn Fn(usize) -> bool>, u: bool) -> (Plan, Picture) {
    let plan = Plan::new(names.len());
    let mut p = Picture::new([plan.x[0] - 0.1, plan.x[1] + 0.1], [plan.y[0] - 0.1, plan.y[1] + 0.1]);
    if let Some(on) = on { p = plan.shade(p, on) }
    let (x, y) = (plan.x, plan.y);
    p = p.line([[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]], [x[0], y[0]]], "dim", 1.0);
    if u { p = p.text([x[0] + 0.35, y[1] - 0.4], "U", "ink", 0) }
    for (k, c) in plan.at.iter().enumerate() {
        p = p.circle(*c, plan.r, ["series1", "series2", "series3"][k], 2.0);
        let at = match (names.len(), k) { (3, 2) => [c[0] + 1.75, c[1] - 1.75], (1, _) | (_, 1) => [c[0] + 1.6, c[1] + 1.95], _ => [c[0] - 1.6, c[1] + 1.95] };
        p = p.text(at, names[k].clone(), ["series1", "series2", "series3"][k], 0);
    }
    (plan, p)
}
pub fn venn(cx: &mut Cx, a: &[Expr]) -> R {
    let given = !a[1].is_empty();
    let (s, names) = formula(cx, &a[0])?;
    if names.is_empty() || names.len() > 3 { return cx.refuse(No::Unsupported, say!("A picture with circles is drawn for up to three sets, and this formula has {n}", n = names.len())) }
    cx.spend(100_000)?;
    let whole = !a[2].is_empty();
    let (plan, mut p) = frame(&names, Some(&|m| holds(&s, m)), true);
    if given {
        let w = world(cx, a).or_else(|e| if whole { Err(e) } else { world_open(cx, a) })?;
        let mut parts: Vec<Vec<String>> = vec![vec![]; 1 << names.len()];
        for x in &w.all { parts[w.place(x)].push(short(x)) }
        for (m, v) in parts.iter().enumerate().filter(|x| !x.1.is_empty() && (x.0 > 0 || w.whole)) { p = fill(p, &plan, m, v) }
    }
    let t = s.text(&names, true);
    done(p.say(say!("A Venn diagram of {names} in which {t} is coloured", names = names.join(", "), t)).done())
}
/// The sets without a set of everything, for a picture: what is outside stays empty.
fn world_open(cx: &mut Cx, a: &[Expr]) -> R<World> {
    let ((s, names), sets) = (formula(cx, &a[0])?, named(cx, &a[1])?);
    if let Some(n) = names.iter().find(|n| !sets.iter().any(|s| s.0 == **n)) { return cx.refuse(No::Input, say!("The set {n} is in the formula, and nothing says what is in it", n)) }
    let own = sets.iter().filter(|s| names.contains(&s.0)).flat_map(|s| s.1.clone()).collect();
    let all = sorted(cx, own)?;
    Ok(World { s, names, sets, all, whole: false })
}
/// What is in a part, in lines that fit; what does not is counted.
fn fill(mut p: Picture, plan: &Plan, part: usize, v: &[String]) -> Picture {
    let (at, room) = plan.middle(part);
    // About so many letters go into a line and so many lines into the part
    let (wide, high) = ((room * 9.0).max(3.0) as usize, (room * 2.6).max(1.0) as usize);
    let mut lines: Vec<String> = vec![];
    for (k, x) in v.iter().enumerate() {
        let x: String = if x.chars().count() > 12 { x.chars().take(11).chain(['…']).collect() } else { x.clone() };
        let full = lines.len() == high;
        match lines.last_mut() {
            Some(l) if l.chars().count() + x.chars().count() + 2 <= wide => *l = format!("{l}, {x}"),
            Some(l) if full => { *l = format!("{l} +{}", v.len() - k); break }
            _ => lines.push(x),
        }
    }
    let n = lines.len();
    for (k, l) in lines.into_iter().enumerate() { p = p.text([at[0], at[1] + 0.42 * ((n as f64 - 1.0) / 2.0 - k as f64)], l, "ink", 0) }
    p
}
pub fn venn_counts(cx: &mut Cx, a: &[Expr]) -> R {
    let c = counts(cx, &a[0], &a[1])?;
    cx.spend(100_000)?;
    let names: Vec<String> = (0..c.names.len()).map(|k| c.word(k).to_string()).collect();
    let (plan, mut p) = frame(&names, None, false);
    let mut said = vec![];
    for m in 0..1usize << names.len() {
        let n = c.part(m).map(|n| n.to_string());
        if let Some(n) = &n { said.push(format!("{}: {n}", c.name(m))) }
        if m > 0 || n.is_some() { p = fill(p, &plan, m, &[n.unwrap_or("?".into())]) }
    }
    done(p.say(say!("A Venn diagram with how many are in each part: {said}", said = said.join(", "))).done())
}

// ---------- relations ----------
/// What holds for a relation, given as pairs, on a set.
/// What can be asked of a relation, and how it is said.
pub const PROPERTIES: &[(&str, &str)] = &[("reflexive", "reflexive"), ("symmetric", "symmetric"), ("antisymmetric", "antisymmetric"), ("transitive", "transitive"), ("equivalence", "an equivalence relation"), ("order", "a partial order"), ("function", "a function")];
pub fn relation(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(pairs) = items(&a[0]).iter().map(|p| { let v = items(p); <[Expr; 2]>::try_from(v).ok().filter(|_| p.is_list()) }).collect::<Option<Vec<_>>>() else { return cx.refuse(No::Input, "A relation is a list of pairs: {{1, 1}, {1, 2}}") };
    let on = if a[1].is_empty() { pairs.iter().flatten().cloned().collect() } else { items(&a[1]) };
    let set = sorted(cx, on)?;
    if let Some(x) = pairs.iter().flatten().find(|x| !set.contains(x)) { return cx.refuse(No::Input, say!("{x} is in a pair and not in the set", x)) }
    let n = set.len();
    if n > 60 || pairs.len() > 3600 { return cx.refuse(No::Unsupported, "Relations on up to 60 elements can be looked at") }
    cx.spend((n * n * n + 60 * pairs.len()) as u64)?;
    let mut m = vec![vec![false; n]; n];
    let place = |x: &Expr| set.iter().position(|y| y == x).unwrap_or(0);
    for [x, y] in &pairs { m[place(x)][place(y)] = true }
    let s = |k: usize| short(&set[k]);
    let square = || (0..n).flat_map(|i| (0..n).map(move |j| (i, j)));
    let reflexive = (0..n).find(|k| !m[*k][*k]).map(|k| format!("({0}, {0}) is missing", s(k)));
    let symmetric = square().find(|(i, j)| m[*i][*j] && !m[*j][*i]).map(|(i, j)| format!("({}, {}) is there and ({}, {}) is not", s(i), s(j), s(j), s(i)));
    let one_way = square().find(|(i, j)| i < j && m[*i][*j] && m[*j][*i]).map(|(i, j)| format!("({}, {}) and ({}, {}) are both there", s(i), s(j), s(j), s(i)));
    let transitive = square().filter(|(i, j)| m[*i][*j]).find_map(|(i, j)| (0..n).find(|k| m[j][*k] && !m[i][*k]).map(|k| format!("({}, {}) and ({}, {}) are there and ({}, {}) is not", s(i), s(j), s(j), s(k), s(i), s(k))));
    let equivalence = reflexive.is_none() && symmetric.is_none() && transitive.is_none();
    let order = reflexive.is_none() && one_way.is_none() && transitive.is_none();
    let function = (0..n).all(|i| m[i].iter().filter(|b| **b).count() <= 1);
    let word = |no: Option<String>| text(no.map_or("yes".into(), |w| format!("no: {w}")));
    let yes = |b: bool| text(if b { "yes" } else { "no" });
    let says = match (equivalence, order) { (true, true) => "It is an equivalence relation and a partial order at once: every element only with itself", (true, _) => "It is an equivalence relation", (_, true) => "It is a partial order", _ => "It is neither an equivalence relation nor a partial order" };
    // One thing that is asked is answered first
    let missing = [("reflexive", &reflexive), ("symmetric", &symmetric), ("antisymmetric", &one_way), ("transitive", &transitive)];
    let says = match a[2].as_str() {
        Some("equivalence" | "order") => {
            let (what, need) = if a[2].as_str() == Some("order") { ("a partial order", "antisymmetric") } else { ("an equivalence relation", "symmetric") };
            match missing.iter().filter(|m| m.0 == need || matches!(m.0, "reflexive" | "transitive")).find_map(|m| m.1.as_ref().map(|w| (m.0, w))) { None => format!("Yes: it is {what}"), Some((no, w)) => format!("No, it is not {what}, because it is not {no}: {w}") }
        }
        Some("function") => if function { "Yes: every element has at most one partner, as in a function" } else { "No: an element has more than one partner" }.into(),
        Some(p) => match missing.iter().find(|m| m.0 == p) { Some((p, None)) => format!("Yes, it is {p}"), Some((p, Some(w))) => format!("No, it is not {p}: {w}"), None => says.to_string() },
        None => says.to_string(),
    };
    let mut rest = vec![("Reflexive", word(reflexive)), ("Symmetric", word(symmetric)), ("Antisymmetric", word(one_way)), ("Transitive", word(transitive)), ("At most one partner for each, as in a function", yes(function))];
    if equivalence {
        let mut seen = vec![false; n];
        let mut classes = vec![];
        for i in 0..n { if !seen[i] { let c: Vec<Expr> = (0..n).filter(|j| m[i][*j]).map(|j| { seen[j] = true; set[j].clone() }).collect(); classes.push(write(&c)) } }
        rest.push(("Classes", text(classes.join(", "))));
    }
    findings("RelationProperties", a, says, rest)
}
/// For the reader: `{"A" -> {1, 2}}`.
/// `{"A" -> {1, 2}}`, and with `counts` `{"A" -> 20, "A ∩ B" -> 5}`
pub fn are_named(e: &Expr, counts: bool) -> bool {
    e.is_list() && !(counts && e.is_empty()) && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|a| a.len() == 2 && a[0].as_str().is_some() && if counts { a[1].as_rat().is_some() } else { a[1].is_list() }))
}
pub fn are_labels(e: &Expr) -> bool {
    e.is_list() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|a| a.len() == 2 && a.iter().all(|x| x.as_str().is_some())))
}
pub fn given(v: &[(String, Expr)]) -> Expr {
    Expr::list(v.iter().map(|(k, e)| rule(k, e.clone())).collect())
}
