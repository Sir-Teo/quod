//! Generalized power series at 0+, and limits by Gruntz's algorithm.
use crate::arith::*;
use crate::diff::d;
use crate::numeric;
use crate::simplify::{is_zero, simplify, together};
use quod_expr::Expr;
use quod_num::Rat;
use std::collections::BTreeMap;

/// Sum of c t^r plus O(t^order); `None` means the sum is exact.
#[derive(Clone, Debug)]
pub struct Ser {
    pub t: BTreeMap<Rat, Expr>,
    pub order: Option<Rat>,
}
fn min_o(a: Option<Rat>, b: Option<Rat>) -> Option<Rat> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, None) => x,
        (None, y) => y,
    }
}
fn tidy(c: &Expr) -> Expr {
    if c.is_number() { c.clone() } else { let t = together(c); if is_zero(&t) { i(0) } else { t } }
}
impl Ser {
    fn constant(c: Expr) -> Ser {
        let mut t = BTreeMap::new();
        if !c.is_int(0) {
            t.insert(Rat::zero(), c);
        }
        Ser { t, order: None }
    }
    fn trunc(mut self, n: &Rat) -> Ser {
        if self.t.keys().next_back().is_some_and(|k| k >= n) {
            self.t.retain(|k, _| k < n);
            self.order = min_o(self.order, Some(n.clone()));
        }
        if let Some(o) = &self.order {
            let o = o.clone();
            self.t.retain(|k, _| *k < o);
        }
        self
    }
    fn add(&self, o: &Ser) -> Ser {
        let mut t = self.t.clone();
        for (k, c) in &o.t {
            let v = match t.get(k) {
                Some(p) => tidy(&add(p, c)),
                None => c.clone(),
            };
            if v.is_int(0) { t.remove(k); } else { t.insert(k.clone(), v); }
        }
        Ser { t, order: min_o(self.order.clone(), o.order.clone()) }
    }
    fn scale(&self, c: &Expr) -> Ser {
        if c.is_int(0) {
            return Ser::constant(i(0));
        }
        Ser { t: self.t.iter().map(|(k, v)| (k.clone(), mul(v, c))).collect(), order: self.order.clone() }
    }
    fn shift(&self, r: &Rat) -> Ser {
        Ser { t: self.t.iter().map(|(k, v)| (k + r, v.clone())).collect(), order: self.order.as_ref().map(|o| o + r) }
    }
    fn low(&self) -> Option<Rat> {
        self.t.keys().next().cloned().or_else(|| self.order.clone())
    }
    fn mul(&self, o: &Ser, n: &Rat) -> Ser {
        let mut t: BTreeMap<Rat, Vec<Expr>> = BTreeMap::new();
        let ord = min_o(
            self.order.as_ref().and_then(|a| o.low().map(|b| a + &b)),
            o.order.as_ref().and_then(|a| self.low().map(|b| a + &b)),
        );
        let mut cut = false;
        for (j, a) in &self.t {
            for (k, b) in &o.t {
                let e = j + k;
                if e >= *n {
                    cut = true;
                    continue;
                }
                t.entry(e).or_default().push(mul(a, b));
            }
        }
        let t = t.into_iter().map(|(k, v)| (k, if v.len() == 1 { v[0].clone() } else { tidy(&plus(v)) })).filter(|(_, v)| !v.is_int(0)).collect();
        Ser { t, order: if cut { min_o(ord, Some(n.clone())) } else { ord } }.trunc(n)
    }
    /// Sum of c_k u^k for a series u with only positive exponents.
    fn compose(u: &Ser, n: &Rat, mut c: impl FnMut(i64) -> Option<Expr>) -> Option<Ser> {
        let mut out = Ser::constant(c(0)?);
        let mut p = Ser::constant(i(1));
        let low = match u.low() {
            None => return Some(out),
            Some(l) => l,
        };
        if low <= Rat::zero() {
            return None;
        }
        let mut k = 1i64;
        while &low * &Rat::from(k) < *n {
            if k > 60 {
                return None;
            }
            p = p.mul(u, n);
            out = out.add(&p.scale(&c(k)?));
            k += 1;
        }
        out.order = min_o(min_o(out.order, u.order.clone()), Some(n.clone()));
        Some(out.trunc(n))
    }
}
fn split_lead(v: &Ser) -> Option<(Rat, Expr, Ser)> {
    let (k, c) = v.t.iter().next()?;
    let u = v.shift(&-k).scale(&powi(c, -1));
    let mut u = u;
    u.t.remove(&Rat::zero());
    Some((k.clone(), c.clone(), u))
}
/// Expansion of e as t -> 0+, with working order n.
pub fn series(e: &Expr, t: &Expr, n: &Rat, depth: u32) -> Option<Ser> {
    if depth > 40 {
        return None;
    }
    if !e.contains(t) {
        return Some(Ser::constant(e.clone()));
    }
    if e == t {
        let mut m = BTreeMap::new();
        m.insert(Rat::one(), i(1));
        return Some(Ser { t: m, order: None });
    }
    let a = e.args();
    let sub_ser = |x: &Expr| series(x, t, n, depth + 1);
    match (e.head_name()?, a.len()) {
        ("Plus", _) => a.iter().try_fold(Ser::constant(i(0)), |s, x| Some(s.add(&sub_ser(x)?))),
        ("Times", _) => {
            // Factors with poles need the others expanded further.
            let fs: Vec<Ser> = a.iter().map(sub_ser).collect::<Option<_>>()?;
            let big = fs.iter().fold(n.clone(), |m, f| match f.low() {
                Some(l) if l.is_neg() => m - l,
                _ => m,
            });
            let fs = if big > *n { a.iter().map(|x| series(x, t, &big, depth + 1)).collect::<Option<_>>()? } else { fs };
            Some(fs.iter().fold(Ser::constant(i(1)), |p, f| p.mul(f, &big)))
        }
        ("Power", 2) => {
            let (b, x) = (&a[0], &a[1]);
            if b.is_sym("E") {
                let v = sub_ser(x)?;
                if v.t.keys().next().is_some_and(|k| k.is_neg()) {
                    return None;
                }
                let mut u = v.clone();
                let c0 = u.t.remove(&Rat::zero()).unwrap_or(i(0));
                let mut fact = i(1);
                let r = Ser::compose(&u, n, |k| {
                    if k > 0 {
                        fact = div(&fact, &i(k));
                    }
                    Some(fact.clone())
                })?;
                return Some(r.scale(&exp(&c0)));
            }
            if let (Some(r), false) = (x.as_rat(), x.contains(t)) {
                let mut v = sub_ser(b)?;
                let mut m = n.clone();
                for _ in 0..4 {
                    // Find a nonzero leading term, working to higher order if necessary.
                    if !v.t.is_empty() || v.order.is_none() {
                        break;
                    }
                    m = m + Rat::from(4);
                    v = series(b, t, &m, depth + 1)?;
                }
                let (k, _, _) = split_lead(&v)?;
                let need = n + &k.abs() * &(r.abs() + Rat::one());
                let v = if v.order.is_some() && need > m { series(b, t, &need, depth + 1)? } else { v };
                let (k, c, u) = split_lead(&v)?;
                let mut bin = i(1);
                let un = Ser::compose(&u, &(n - &(&k * &r)).max(Rat::one()), |j| {
                    if j > 0 {
                        bin = times(vec![bin.clone(), Expr::rat(&r - &Rat::from(j - 1)), q(1, j)]);
                    }
                    Some(bin.clone())
                })?;
                return Some(un.scale(&power(&c, x)).shift(&(&k * &r)));
            }
            sub_ser(&Expr::call("Power", vec![s("E"), mul(x, &log(b))]))
        }
        ("Log", 1) => {
            let mut v = sub_ser(&a[0])?;
            if v.t.is_empty() {
                v = series(&a[0], t, &(n + &Rat::from(6)), depth + 1)?;
            }
            let (k, c, u) = split_lead(&v)?;
            let un = Ser::compose(&u, n, |j| Some(if j == 0 { i(0) } else { q(if j % 2 == 1 { 1 } else { -1 }, j) }))?;
            let mut lead = log(&c);
            if !k.is_zero() {
                lead = add(&lead, &mul(&Expr::rat(k), &log(t)));
            }
            Some(Ser::constant(lead).add(&un))
        }
        ("Abs", 1) => {
            let v = sub_ser(&a[0])?;
            let (_, c, _) = split_lead(&v)?;
            Some(if numeric::sign(&c)? < 0 { v.scale(&i(-1)) } else { v })
        }
        ("Tan" | "Cot" | "Sec" | "Csc", 1) => sub_ser(&crate::simplify::to_sincos(e)),
        ("Sinh" | "Cosh" | "Tanh", 1) => {
            let v = sub_ser(&a[0])?;
            if v.t.keys().next().is_some_and(|k| k.is_neg()) {
                return None;
            }
            taylor_compose(e.head_name()?, v, n)
        }
        ("ArcTan", 1) => {
            let v = sub_ser(&a[0])?;
            if let Some((k, c, _)) = split_lead(&v) {
                if k.is_neg() {
                    let half = mul(&q(numeric::sign(&c)? as i64, 2), &s("Pi"));
                    let inner = sub_ser(&Expr::call("ArcTan", vec![powi(&a[0], -1)]))?;
                    return Some(Ser::constant(half).add(&inner.scale(&i(-1))));
                }
            }
            taylor_compose("ArcTan", v, n)
        }
        (h, 1) => taylor_compose(h, sub_ser(&a[0])?, n),
        _ => None,
    }
}
/// f(c0 + u) by Taylor's formula at the constant term.
fn taylor_compose(h: &str, v: Ser, n: &Rat) -> Option<Ser> {
    if v.t.keys().next().is_some_and(|k| k.is_neg()) {
        return None;
    }
    let mut u = v;
    let c0 = u.t.remove(&Rat::zero()).unwrap_or(i(0));
    let z = s("\u{1}z");
    crate::diff::outer(h, &z)?;
    let mut g = Expr::call(h, vec![z.clone()]);
    let mut fact = i(1);
    Ser::compose(&u, n, |k| {
        if k > 0 {
            g = d(&g, &z);
            fact = mul(&fact, &i(k));
        }
        let v = div(&subst(&g, &z, &c0), &fact);
        if v.contains(&s("ComplexInfinity")) || v.contains(&s("Indeterminate")) || v.contains(&s("Infinity")) { None } else { Some(v) }
    })
}
/// Series of e about x = a, accurate to (x-a)^n.
pub fn expand_at(e: &Expr, x: &Expr, a: &Expr, n: i64) -> Option<Ser> {
    let t = s("\u{1}t");
    let e = subst(e, x, &if is_infinite(a) { powi(&t, -1) } else { add(a, &t) });
    let target = Rat::from(n + 1);
    let mut work = target.clone();
    for _ in 0..5 {
        let r = series(&e, &t, &work, 0)?;
        if r.order.as_ref().is_none_or(|o| *o >= target) {
            let mut r = r;
            let had = r.t.len();
            r.t.retain(|k, _| *k < target);
            if r.t.len() < had || r.order.is_some() {
                r.order = Some(target);
            }
            if r.t.values().any(|c| c.contains(&t)) {
                return None;
            }
            return Some(r);
        }
        work = work + Rat::from(4);
    }
    None
}

// ---------- Gruntz ----------
type Set = Vec<Expr>;
const DEEP: u32 = 24;

/// Logarithms of exponentials and powers open up when everything is eventually positive.
fn open_logs(e: &Expr, x: &Expr) -> Expr {
    crate::simplify::map(e, &|t| {
        let [u] = t.args_of("Log")? else { return None };
        if !u.contains(x) {
            return None;
        }
        if let Some([b, p]) = u.args_of("Power") {
            return Some(mul(p, &open_logs(&log(b), x)));
        }
        let a = u.args_of("Times")?;
        let (p, o): (Vec<&Expr>, Vec<&Expr>) = a.iter().partition(|y| y.args_of("Power").is_some() || *y == x);
        if p.is_empty() {
            return None;
        }
        let mut v: Vec<Expr> = p.into_iter().map(|y| open_logs(&log(y), x)).collect();
        if !o.is_empty() {
            v.push(log(&times(o.into_iter().cloned().collect())));
        }
        Some(plus(v))
    })
}
/// Write x-dependent powers as exponentials.
fn to_exp(e: &Expr, x: &Expr) -> Expr {
    crate::simplify::map(e, &|t| {
        let [b, p] = t.args_of("Power")? else { return None };
        if p.contains(x) && !b.is_sym("E") {
            return Some(Expr::call("Power", vec![s("E"), mul(p, &open_logs(&log(b), x))]));
        }
        None
    })
}
fn mrv(e: &Expr, x: &Expr, dp: u32) -> Option<Set> {
    if !e.contains(x) {
        return Some(vec![]);
    }
    if e == x {
        return Some(vec![x.clone()]);
    }
    let a = e.args();
    match (e.head_name()?, a.len()) {
        ("Power", 2) if a[0].is_sym("E") => {
            let l = lim_inf(&a[1], x, dp + 1)?;
            let inner = mrv(&a[1], x, dp)?;
            if is_infinite(&l) { max_set(vec![e.clone()], inner, x, dp) } else { Some(inner) }
        }
        _ => a.iter().try_fold(vec![], |s, t| max_set(s, mrv(t, x, dp)?, x, dp)),
    }
}
fn ln_of(e: &Expr) -> Expr {
    match e.args_of("Power") {
        Some([b, p]) if b.is_sym("E") => p.clone(),
        _ => log(e),
    }
}
fn max_set(a: Set, b: Set, x: &Expr, dp: u32) -> Option<Set> {
    if a.is_empty() {
        return Some(b);
    }
    if b.is_empty() || a == b {
        return Some(a);
    }
    if b.iter().all(|t| a.contains(t)) {
        return Some(a);
    }
    let union = |a: Set, b: Set| {
        let mut a = a;
        for t in b {
            if !a.contains(&t) {
                a.push(t);
            }
        }
        a
    };
    if a.contains(x) && b.contains(x) {
        return Some(union(a, b));
    }
    if a.contains(x) {
        return Some(b);
    }
    if b.contains(x) {
        return Some(a);
    }
    let c = lim_inf(&div(&ln_of(&a[0]), &ln_of(&b[0])), x, dp + 1)?;
    Some(if c.is_int(0) { b } else if is_infinite(&c) { a } else { union(a, b) })
}
/// Sign of e for all large x.
fn sign_inf(e: &Expr, x: &Expr, dp: u32) -> Option<i32> {
    if !e.contains(x) {
        return if is_zero(e) { Some(0) } else { numeric::sign(e) };
    }
    if e == x {
        return Some(1);
    }
    if let Some(a) = e.args_of("Times") {
        return a.iter().try_fold(1, |s, t| Some(s * sign_inf(t, x, dp)?));
    }
    if let Some([b, _]) = e.args_of("Power") {
        if b.is_sym("E") || sign_inf(b, x, dp + 1)? == 1 {
            return Some(1);
        }
    }
    let (c, _) = lead(e, x, dp + 1)?;
    sign_inf(&c, x, dp + 1)
}
/// Leading coefficient and exponent of e in the most rapidly varying scale.
fn lead(e: &Expr, x: &Expr, dp: u32) -> Option<(Expr, Rat)> {
    if dp > DEEP {
        return None;
    }
    let mut e = e.clone();
    let mut om = mrv(&e, x, dp)?;
    if om.is_empty() {
        return Some((e, Rat::zero()));
    }
    for _ in 0..6 {
        if !om.contains(x) {
            break;
        }
        // Move up one level: x -> e^x keeps every limit at infinity.
        let ex = Expr::call("Power", vec![s("E"), x.clone()]);
        let up = |t: &Expr| open_logs(&canon(&t.subst_raw(x, &ex)), x);
        e = up(&e);
        om = mrv(&e, x, dp)?;
    }
    om.sort_by_key(|t| std::cmp::Reverse(t.leaves()));
    let g = om.last()?.clone(); // simplest member
    let lg = ln_of(&g);
    let sg = sign_inf(&lg, x, dp + 1)?;
    let w = s(&format!("\u{1}w{dp}"));
    // w = g^-+1 -> 0+, log w = -|log g|
    let lw = if sg > 0 { neg(&lg) } else { lg.clone() };
    for t in &om {
        let c = lim_inf(&div(&ln_of(t), &lw), x, dp + 1)?;
        let c = c.as_rat()?;
        let rest = simplify(&sub(&ln_of(t), &mul(&Expr::rat(c.clone()), &lw)));
        let r = mul(&power(&w, &Expr::rat(c)), &exp(&rest));
        e = crate::integrate::replace_power(&e, t, &r);
    }
    let mut n = Rat::one();
    for _ in 0..6 {
        let v = series(&e, &w, &n, 0)?;
        for (k, c) in &v.t {
            let c = subst(c, &log(&w), &lw);
            if c.contains(&w) {
                return None;
            }
            let c = open_logs(&c, x);
            if !is_zero(&c) {
                return Some((c, k.clone()));
            }
        }
        if v.order.is_none() {
            return Some((i(0), Rat::zero()));
        }
        n = n * Rat::from(2) + Rat::one();
    }
    None
}
fn lim_inf(e: &Expr, x: &Expr, dp: u32) -> Option<Expr> {
    if !e.contains(x) {
        return Some(e.clone());
    }
    if dp > DEEP {
        return None;
    }
    if e == x {
        return Some(infinity());
    }
    let (c, k) = lead(&to_exp(&together(e), x), x, dp)?;
    if k.is_zero() {
        return if c == *e { None } else { lim_inf(&c, x, dp + 1) };
    }
    if !k.is_neg() {
        return Some(i(0));
    }
    Some(match sign_inf(&c, x, dp + 1)? {
        1 => infinity(),
        -1 => neg(&infinity()),
        _ => return None,
    })
}
/// Limit as x -> +infinity.
pub fn at_infinity(e: &Expr, x: &Expr) -> Option<Expr> {
    let e = canon(e);
    // Step functions: decide which side of the jump the argument approaches from.
    let mut step = None;
    e.any(&mut |t| {
        if step.is_none() && t.contains(x) && matches!(t.head_name(), Some("Floor" | "Ceiling" | "Round" | "Mod" | "Quotient")) {
            step = Some(t.clone());
        }
        step.is_some()
    });
    if let Some(t) = step {
        let up = match t.head_name() {
            Some("Floor") => false,
            Some("Ceiling") => true,
            _ => return None,
        };
        let u = t.args()[0].clone();
        let l = at_infinity(&u, x)?;
        if numeric::real(&l).is_none() || is_infinite(&l) {
            return None;
        }
        let base = f("Floor", &l);
        let v = if base == l {
            match (sign_inf(&sub(&u, &l), x, 0)?, up) {
                (1, true) => add(&l, &i(1)),
                (-1, false) => sub(&l, &i(1)),
                _ => l,
            }
        } else if up {
            add(&base, &i(1))
        } else {
            base
        };
        return at_infinity(&e.subst_raw(&t, &v), x);
    }
    // Extended-real arithmetic settles easy cases; it answers Indeterminate when unsure.
    let v = subst(&e, x, &infinity());
    let clean = !["Infinity", "ComplexInfinity", "Indeterminate"].iter().any(|n| v.contains(&s(n)));
    if clean || v.is_sym("Infinity") || is_neg_infinity(&v) {
        return Some(simplify(&v));
    }
    // Bounded oscillation: sin and cos lie in [-1, 1], so a vanishing envelope forces 0.
    let mut osc = None;
    e.any(&mut |t| {
        if osc.is_none() && matches!(t.head_name(), Some("Sin" | "Cos")) && t.contains(x) {
            if let Some(l) = at_infinity(&t.args()[0], x) {
                if is_infinite(&l) {
                    osc = Some(t.clone());
                }
            }
        }
        osc.is_some()
    });
    if let Some(t) = osc {
        let z = s("\u{1}osc");
        let g = e.subst_raw(&t, &z);
        let c = crate::simplify::coeffs(&canon(&g), &z)?;
        let tail: Option<Vec<Expr>> = c[1..].iter().map(|k| at_infinity(k, x)).collect();
        return if tail?.iter().all(|l| l.is_int(0)) { at_infinity(&c[0], x) } else { Some(s("Indeterminate")) };
    }
    // |u| and sign(u) settle to one branch for large x.
    let abs = |t: &Expr| t.args_of("Abs").or(t.args_of("Sign")).filter(|a| a[0].contains(x)).map(|a| a[0].clone());
    if let Some(u) = { let mut u = None; e.any(&mut |t| { u = u.take().or(abs(t)); u.is_some() }); u } {
        let sg = sign_inf(&u, x, 0)?;
        if sg == 0 {
            return None;
        }
        let g = e.subst_raw(&f("Abs", &u), &mul(&i(sg as i64), &u)).subst_raw(&f("Sign", &u), &i(sg as i64));
        return at_infinity(&g, x);
    }
    let r = lim_inf(&open_logs(&to_exp(&e, x), x), x, 0)?;
    Some(simplify(&r))
}
pub enum Side {
    Both,
    Left,
    Right,
}
/// Limit as x -> a. For two-sided limits that disagree, returns Err((left, right)).
pub fn limit(e: &Expr, x: &Expr, a: &Expr, side: Side) -> Option<Result<Expr, (Expr, Expr)>> {
    if a.is_sym("Infinity") {
        return at_infinity(e, x).map(Ok);
    }
    if is_neg_infinity(a) {
        return at_infinity(&subst(e, x, &neg(x)), x).map(Ok);
    }
    let go = |sg: i64| {
        let y = add(a, &mul(&i(sg), &powi(x, -1)));
        at_infinity(&subst(e, x, &y), x)
    };
    match side {
        Side::Right => go(1).map(Ok),
        Side::Left => go(-1).map(Ok),
        Side::Both => {
            let (r, l) = (go(1)?, go(-1)?);
            if l == r || is_zero(&sub(&l, &r)) { Some(Ok(r)) } else { Some(Err((l, r))) }
        }
    }
}
