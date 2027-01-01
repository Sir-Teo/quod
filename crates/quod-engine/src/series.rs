//! Generalized power series at 0+, and limits by Gruntz's algorithm.
use crate::arith::*;
use crate::cases;
use crate::diff::d;
use crate::numeric;
use crate::simplify::{is_zero, simplify, together};
use quod_expr::Expr;
use quod_num::{work, Rat};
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
        let order = min_o(self.order.clone(), o.order.clone());
        if let Some(n) = &order {
            // A term beyond the order of the sum would look like the first one: x + x^2 + O(x) is not x^2.
            t.retain(|k, _| k < n);
        }
        Ser { t, order }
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
    fn compose(u: &Ser, n: &Rat, most: i64, mut c: impl FnMut(i64) -> Option<Expr>) -> Option<Ser> {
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
            // The derivatives of some functions grow with each step; those with simple ones need not stop early.
            if k > most || quod_num::work::stopped() {
                return None;
            }
            quod_num::work::spend(50 * p.t.len() as u64 * u.t.len() as u64);
            p = p.mul(u, n);
            out = out.add(&p.scale(&c(k)?));
            k += 1;
        }
        out.order = min_o(min_o(out.order, u.order.clone()), Some(n.clone()));
        Some(out.trunc(n))
    }
}
/// (1 + u)^r, or E^u without an `r`, for a series with rational coefficients and whole exponents: each coefficient follows from
/// those before it by the differential equation of the power, w' (1 + u) = r u' w.
fn recurred(u: &Ser, n: &Rat, r: Option<&Rat>) -> Option<Ser> {
    let order = min_o(u.order.clone(), Some(n.clone()))?;
    let end = (-(Rat::zero() - &order).floor()).to_i64().filter(|m| (1..=MOST).contains(m))?;
    if u.t.is_empty() {
        return None;
    }
    let u: Vec<(i64, Rat)> = u.t.iter().map(|(k, c)| Some((k.to_i64().filter(|k| *k > 0)?, c.as_rat()?))).collect::<Option<_>>()?;
    let mut w = vec![Rat::one()];
    for m in 1..end {
        let mut sum = Rat::zero();
        for (k, c) in u.iter().take_while(|t| t.0 <= m) {
            let by = match r {
                Some(r) => r * &Rat::from(*k) - Rat::from(m - k),
                None => Rat::from(*k),
            };
            sum = sum + &(&by * c) * &w[(m - k) as usize];
        }
        w.push(sum / Rat::from(m));
    }
    Some(Ser { t: w.into_iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(k, c)| (Rat::from(k as i64), Expr::rat(c))).collect(), order: Some(order) })
}
/// The highest order of a series.
pub(crate) const MOST: i64 = 400;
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
                let r = if let Some(r) = recurred(&u, n, None) { r } else { Ser::compose(&u, n, MOST, |k| {
                    if k > 0 {
                        fact = div(&fact, &i(k));
                    }
                    Some(fact.clone())
                })? };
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
                let far = (n - &(&k * &r)).max(Rat::one());
                let un = if let Some(r) = recurred(&u, &far, Some(&r)) { r } else { Ser::compose(&u, &far, MOST, |j| {
                    if j > 0 {
                        bin = times(vec![bin.clone(), Expr::rat(&r - &Rat::from(j - 1)), q(1, j)]);
                    }
                    Some(bin.clone())
                })? };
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
            let un = Ser::compose(&u, n, MOST, |j| Some(if j == 0 { i(0) } else { q(if j % 2 == 1 { 1 } else { -1 }, j) }))?;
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
    Ser::compose(&u, n, if matches!(h, "Sin" | "Cos" | "Sinh" | "Cosh") { MOST } else { 60 }, |k| {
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
    // `series` goes by t > 0, but a function with cases, or a root such as Sqrt[x^2], may have another expansion for t < 0.
    let rooted = |t: &Expr| t.args_of("Power").is_some_and(|p| p[0].contains(x) && p[1].as_rat().is_some_and(|r| !r.is_int()));
    let split = cases::has(e, x) || e.any(&mut |t| rooted(t));
    // In terms of 1/t the point is far away, and there the cases can be decided.
    let side = |by: Expr| {
        let e = subst(e, x, &by);
        let e = if cases::has(&e, x) { cases::resolve(&e, &cases::Far(x), 0)? } else { e };
        one_sided(&subst(&e, x, &powi(&t, -1)), &t, n)
    };
    let whole = |r: &Ser| r.t.keys().all(|k| k.is_int());
    let sign = |k: &Rat| i(if k.num().is_even() { 1 } else { -1 });
    if is_infinite(a) {
        let r = side(x.clone())?;
        if !split || !is_neg_infinity(a) {
            return Some(r);
        }
        let l = side(neg(x)).filter(whole)?;
        return Some(Ser { t: l.t.iter().map(|(k, c)| (k.clone(), mul(&sign(k), c))).collect(), order: l.order });
    }
    if !split {
        return one_sided(&subst(e, x, &add(a, &t)), &t, n);
    }
    let (r, l) = (side(add(a, &powi(x, -1)))?, side(sub(a, &powi(x, -1))));
    // Powers such as x^(1/2) say themselves what they are on the left.
    if !whole(&r) {
        return Some(r).filter(|_| !cases::has(e, x));
    }
    let l = l?;
    let at = |s: &Ser, k: &Rat| s.t.get(k).cloned().unwrap_or(i(0));
    r.t.keys().chain(l.t.keys()).all(|k| is_zero(&sub(&at(&r, k), &mul(&sign(k), &at(&l, k))))).then_some(r)
}
fn one_sided(e: &Expr, t: &Expr, n: i64) -> Option<Ser> {
    let target = Rat::from(n + 1);
    let mut work = target.clone();
    for _ in 0..5 {
        let r = series(e, t, &work, 0)?;
        if r.order.as_ref().is_none_or(|o| *o >= target) {
            let mut r = r;
            let had = r.t.len();
            r.t.retain(|k, _| *k < target);
            if r.t.len() < had || r.order.is_some() {
                r.order = Some(target);
            }
            if r.t.values().any(|c| c.contains(t)) {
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
        // Canonical form writes e^(p log b) as b^p, so any base may hide an exponential.
        ("Power", 2) if a[0].is_sym("E") || a[1].contains(x) => {
            let u = open_logs(&ln_of(e), x);
            let l = lim_inf(&u, x, dp + 1)?;
            let inner = mrv(&u, x, dp)?;
            if is_infinite(&l) { max_set(vec![e.clone()], inner, x, dp) } else { Some(inner) }
        }
        _ => a.iter().try_fold(vec![], |s, t| max_set(s, mrv(t, x, dp)?, x, dp)),
    }
}
fn ln_of(e: &Expr) -> Expr {
    match e.args_of("Power") {
        Some([b, p]) if b.is_sym("E") => p.clone(),
        Some([b, p]) => mul(p, &log(b)),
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
    // An exponential beats x itself, unless its exponent is only logarithmic.
    let only_log = |t: &Set| ln_of(&t[0]).any(&mut |u| u.head_name() == Some("Log") && u.contains(x));
    if a.contains(x) && !only_log(&b) {
        return Some(b);
    }
    if b.contains(x) && !only_log(&a) {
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
        if (b.is_sym("E") || sign_inf(b, x, dp + 1)? == 1) && !e.contains(&s("I")) {
            return Some(1);
        }
    }
    let (c, _) = lead(e, x, dp + 1)?;
    sign_inf(&c, x, dp + 1)
}
/// Leading coefficient and exponent of e in the most rapidly varying scale.
fn lead(e: &Expr, x: &Expr, dp: u32) -> Option<(Expr, Rat)> {
    let mut apart = true;
    lead_by(e, x, dp, &mut apart).or_else(|| if apart { None } else { lead_by(e, x, dp, &mut apart) })
}
/// With `apart`, factors e^rest that move with the fastest scale are kept out of the series, which is right where they are
/// factors of the leading coefficient too; if they are not, it becomes false, and then they are expanded with the others.
fn lead_by(e: &Expr, x: &Expr, dp: u32, apart: &mut bool) -> Option<(Expr, Rat)> {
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
    let mut held = vec![]; // slower factors e^rest
    for t in &om {
        let ln = open_logs(&ln_of(t), x);
        let c = lim_inf(&div(&ln, &lw), x, dp + 1)?;
        let c = c.as_rat()?;
        let rest = simplify(&sub(&ln, &mul(&Expr::rat(c.clone()), &lw)));
        let mut er = exp(&rest);
        if rest.contains(x) {
            // Canonical form would merge e^rest with the fast pieces that cancelled in it. If some are left, as in
            // e^x log(1 + x e^-x) - x, the series in w would not see how fast e^rest is.
            let tied = om.iter().any(|m| crate::integrate::replace_power(&rest, m, &w) != rest);
            if *apart || !tied {
                let r = s(&format!("\u{1}r{dp}_{}", held.len()));
                held.push((r.clone(), rest, tied));
                er = r;
            }
        }
        let r = mul(&power(&w, &Expr::rat(c)), &er);
        e = crate::integrate::replace_power(&e, t, &r);
    }
    let mut n = Rat::one();
    for _ in 0..6 {
        let v = series(&e, &w, &n, 0)?;
        for (k, c) in &v.t {
            // e^(a log w) comes back as w^a
            let c = crate::simplify::map(c, &|t| t.args_of("Power").filter(|a| a[0] == w && a[1].contains(x)).map(|a| exp(&mul(&a[1], &lw))));
            let c = subst(&c, &log(&w), &lw);
            if c.contains(&w) {
                return None;
            }
            let c = open_logs(&c, x);
            if !is_zero(&c) {
                let mut c = c;
                for (r, rest, tied) in &held {
                    // As a factor, e^rest may be replaced by its limit; in a sum that could cancel.
                    let fs = c.args_of("Times").map_or(vec![c.clone()], |v| v.to_vec());
                    let factor = fs.iter().all(|t| !t.contains(r) || t == r || t.args_of("Power").is_some_and(|a| a[0] == *r && a[1].is_number()));
                    if *tied && !factor {
                        *apart = false;
                        return None;
                    }
                    let l = if c.contains(r) && factor { lim_inf(rest, x, dp + 1).filter(|l| !is_infinite(l)) } else { None };
                    c = subst(&c, r, &exp(&l.unwrap_or_else(|| rest.clone())));
                }
                // A coefficient as fast as w itself says nothing about which term leads.
                if !*apart && !mrv(&c, x, dp + 1)?.first().map_or(Some(true), |t| Some(lim_inf(&div(&ln_of(t), &lw), x, dp + 1)?.is_int(0)))? {
                    return None;
                }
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
    // Infinity here is the one of the real line. I x has a limit in another direction, and E^(I x) none.
    let v = lim_real(e, x, dp)?;
    if is_infinite(&v) && e.contains(&s("I")) { None } else { Some(v) }
}
fn lim_real(e: &Expr, x: &Expr, dp: u32) -> Option<Expr> {
    if !e.contains(x) {
        return Some(e.clone());
    }
    if dp > DEEP {
        return None;
    }
    if e == x {
        return Some(infinity());
    }
    // A product of exponentials and constants: the limit of its logarithm decides.
    let fs = e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec());
    let (moving, fixed): (Vec<Expr>, Vec<Expr>) = fs.into_iter().partition(|t| t.contains(x));
    if moving.iter().all(|t| t.args_of("Power").is_some_and(|a| a[1].contains(x))) {
        let l = lim_inf(&open_logs(&crate::simplify::expand(&plus(moving.iter().map(ln_of).collect())), x), x, dp + 1)?;
        let k = times(fixed);
        return Some(match numeric::sign(&k) {
            _ if is_neg_infinity(&l) => i(0),
            _ if !is_infinite(&l) => mul(&k, &exp(&l)),
            Some(1) => l,
            Some(-1) => neg(&l),
            _ => return None,
        });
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
/// The sign of e for all large x.
pub(crate) fn sign_far(e: &Expr, x: &Expr) -> Option<i32> {
    sign_inf(&simplify(e), x, 0)
}
/// Functions whose behaviour this module knows; about any other f, nothing can be said.
fn familiar(e: &Expr, x: &Expr) -> bool {
    !e.any(&mut |t| {
        let plain = |h| numeric::supported(h) || matches!(h, "Plus" | "Times" | "Power" | "Gamma" | "Factorial" | "Binomial" | "List" | "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" | "Unequal" | "And" | "Or" | "Not");
        matches!(t.node(), quod_expr::Node::Fn(..)) && t.contains(x) && !t.head_name().is_some_and(plain) && !cases::is_case(t)
    })
}
/// With i present, substitution may land on the wrong side of a branch cut: look at values.
fn approached(e: &Expr, x: &Expr, v: &Expr) -> bool {
    if !e.contains(&s("I")) || is_infinite(v) {
        return true;
    }
    let at = |t: f64| numeric::eval(e, &[(x.clone(), numeric::c(t, 0.0))]);
    match (numeric::eval(v, &[]), at(1e9), at(3.7e9)) {
        (Some(v), Some(a), Some(b)) => [a, b].iter().all(|w| w.add(v.scale(-1.0)).abs() <= 1e-3 * (1.0 + v.abs())),
        _ => e.variables().len() > 1,
    }
}
/// The sines and cosines in e whose argument has no finite limit.
fn oscillating(e: &Expr, x: &Expr) -> Vec<Expr> {
    let mut v = vec![];
    e.any(&mut |t| {
        if matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc")) && t.contains(x) {
            let l = at_infinity(&t.args()[0], x);
            if l.is_none_or(|l| is_infinite(&l) || l.is_sym("Indeterminate")) {
                let u = &t.args()[0];
                for h in match t.head_name() { Some("Sin") => &["Sin"][..], Some("Cos") => &["Cos"], _ => &["Sin", "Cos"] } {
                    if !v.contains(&f(h, u)) {
                        v.push(f(h, u));
                    }
                }
            }
        }
        false
    });
    v
}
/// Limit of an expression containing terms z known only to lie in [-1, 1]. As polynomials in
/// the z, the denominator must stay away from zero and the numerator must settle.
fn bounded(e: &Expr, x: &Expr, osc: Vec<Expr>) -> Option<Expr> {
    // The bound needs real arguments; x itself is positive by now.
    let positive = Expr::call("Power", vec![s("E"), s("\u{1}y")]);
    if osc.iter().any(|t| crate::funcs::bounds(&subst(&t.args()[0], x, &positive)).is_none()) {
        return None;
    }
    let has = |t: &Expr| osc.iter().any(|o| t.contains(o));
    let e = crate::simplify::map(e, &|t| match t.head_name() {
        Some("Tan" | "Cot" | "Sec" | "Csc") if has(&crate::simplify::to_sincos(t)) => Some(crate::simplify::to_sincos(t)),
        _ => None,
    });
    let zs: Vec<Expr> = (0..osc.len()).map(|k| s(&format!("\u{1}osc{k}"))).collect();
    let g = osc.iter().zip(&zs).fold(e, |g, (t, z)| g.subst_raw(t, z));
    if oscillating(&g, x).len() + osc.iter().filter(|t| g.contains(t)).count() > 0 {
        return None;
    }
    // Coefficients of the monomials in z; the first is the constant one.
    let split = |g: &Expr| -> Option<Vec<Expr>> {
        let mut v = vec![canon(g)];
        for z in &zs {
            let mut rest = vec![];
            for (k, c) in v.iter().map(|c| crate::simplify::coeffs(c, z)).enumerate() {
                let mut c = c?.into_iter();
                let first = c.next().unwrap_or(i(0));
                if k == 0 { rest.insert(0, first) } else { rest.push(first) }
                rest.extend(c.filter(|t| !t.is_int(0)));
            }
            v = rest;
        }
        Some(v)
    };
    let lim = |c: &Expr| at_infinity(c, x);
    let abs1 = |l: &Expr| numeric::real(l).map(f64::abs);
    let (n, d) = if split(&g).is_none() { crate::simplify::numden(&g) } else { (g.clone(), i(1)) };
    let d = split(&d)?;
    // Denominator = d0 (1 + r) with |r| <= shake < 1 eventually
    let shake: f64 = d[1..].iter().map(|c| abs1(&lim(&div(c, &d[0]))?)).sum::<Option<f64>>()?;
    if d[0].is_int(0) || shake > 0.999 {
        return None;
    }
    let n: Vec<Expr> = split(&n)?.iter().map(|c| div(c, &d[0])).collect();
    let moving: Vec<&Expr> = n[1..].iter().filter(|c| !c.is_int(0)).collect();
    let ls: Vec<Expr> = moving.iter().map(|c| lim(c)).collect::<Option<_>>()?;
    let l0 = lim(&n[0])?;
    if ls.iter().all(|l| l.is_int(0)) {
        return if shake == 0.0 || l0.is_int(0) || is_infinite(&l0) { Some(l0) } else { None };
    }
    // The steady part outgrows the rest: x (2 + sin x)
    if is_infinite(&l0) {
        let part = moving.iter().map(|c| abs1(&lim(&div(c, &n[0]))?)).sum::<Option<f64>>();
        if part.is_some_and(|p| p < 0.999) {
            return Some(l0);
        }
    }
    // One sine sweeping [-1, 1] again and again through a polynomial that is not constant
    let single = osc.len() == 1 && shake == 0.0 && lim(&osc[0].args()[0]).is_some_and(|l| is_infinite(&l));
    let finite = |l: &Expr| abs1(l).is_some_and(f64::is_finite);
    if single && finite(&l0) && ls.iter().all(finite) {
        return Some(s("Indeterminate"));
    }
    if single && moving.len() == 1 && is_infinite(&ls[0]) && abs1(&lim(&div(&n[0], moving[0]))?)? < 0.999 {
        return Some(s("Indeterminate"));
    }
    let gone = spread(&osc.iter().zip(&zs).fold(g, |g, (t, z)| subst(&g, z, t)), x);
    if gone { Some(s("Indeterminate")) } else { None }
}
/// Do sampled values keep spreading over a range that does not shrink, however far out?
fn spread(e: &Expr, x: &Expr) -> bool {
    let width = |k: i32| {
        let v: Option<Vec<f64>> = (0..64).map(|j| numeric::at(e, x, 2f64.powi(k) * (1.0 + (j as f64 * 0.618_033_988_749_894_9).fract()))).collect();
        v.map(|v| v.iter().cloned().fold(f64::MIN, f64::max) - v.iter().cloned().fold(f64::MAX, f64::min))
    };
    let w: Option<Vec<f64>> = [8, 12, 16, 20].into_iter().map(width).collect();
    w.is_some_and(|w| w[0] > 1e-3 && w.windows(2).all(|p| p[1] > 0.7 * p[0]))
}
/// Gamma, factorials and binomial coefficients of something that moves with x.
fn has_gamma(e: &Expr, x: &Expr) -> bool {
    e.any(&mut |t| t.contains(x) && matches!(t.head_name(), Some("Gamma" | "Factorial" | "Binomial")))
}
/// e with every Gamma[u] written in functions whose growth is known. What is left out is a name \u{1}th, which stands for
/// something that stays bounded: a limit in which none is left does not depend on it. For u to infinity this is Stirling's
/// series, whose remainder is smaller than the first term left out; for u to a number c it is Taylor's formula.
fn without_gamma(e: &Expr, x: &Expr, terms: usize) -> Option<Expr> {
    let gamma = |u: Expr| Expr::call("Gamma", vec![u]);
    let next = |u: &Expr| canon(&add(u, &i(1)));
    let e = crate::simplify::map(e, &|t| {
        if !t.contains(x) {
            return None;
        }
        match (t.head_name()?, t.args()) {
            ("Factorial", [u]) => Some(gamma(next(u))),
            ("Binomial", [n, k]) => Some(match k.as_i64() {
                Some(k @ 0..=60) => div(&times((0..k).map(|j| sub(n, &i(j))).collect()), &Expr::int((1..=k).fold(quod_num::Int::ONE, |p, j| p * quod_num::Int::from(j)))),
                _ => div(&gamma(next(n)), &mul(&gamma(next(k)), &gamma(next(&canon(&sub(n, k)))))),
            }),
            _ => None,
        }
    });
    let mut us: Vec<Expr> = vec![];
    e.any(&mut |t| {
        us.extend(t.args_of("Gamma").filter(|a| a.len() == 1 && a[0].contains(x) && !us.contains(&a[0])).map(|a| a[0].clone()));
        false
    });
    let mut out = e;
    let mut bases: Vec<Expr> = vec![];
    for (n, u) in us.iter().enumerate() {
        if has_gamma(u, x) {
            return None;
        }
        let th = s(&format!("\u{1}th{n}"));
        let l = at_infinity(u, x)?;
        let new = if l.is_sym("Infinity") {
            // Gamma[v + k] = v (v + 1) ... (v + k - 1) Gamma[v], so that what differs by a whole number cancels exactly
            let whole = |d: Expr| crate::simplify::expand(&d).as_i64().filter(|k| k.abs() <= 60);
            let (v, k) = match bases.iter().find_map(|b| Some((b.clone(), whole(sub(u, b))?))) {
                Some(p) => p,
                None => {
                    let k = subst(u, x, &i(0)).as_rat().and_then(|c| c.floor().to_i64()).filter(|k| (0..=60).contains(k)).unwrap_or(0);
                    let v = canon(&sub(u, &i(k)));
                    bases.push(v.clone());
                    (v, k)
                }
            };
            // The name of the remainder goes with v
            let th = s(&format!("\u{1}th_{}", bases.iter().position(|b| *b == v)?));
            let steps = if k >= 0 { times((0..k).map(|j| add(&v, &i(j))).collect()) } else { powi(&times((k..0).map(|j| add(&v, &i(j))).collect()), -1) };
            let known = [q(1, 12), q(-1, 360), q(1, 1260), q(-1, 1680)];
            let mut r = vec![mul(&sub(&v, &q(1, 2)), &log(&v)), neg(&v), mul(&q(1, 2), &log(&mul(&i(2), &s("Pi"))))];
            r.extend((0..terms).map(|j| mul(&known[j], &powi(&v, -(2 * j as i64 + 1)))));
            r.push(mul(&th, &powi(&v, -(2 * terms as i64 + 1))));
            mul(&steps, &exp(&plus(r)))
        } else {
            let c = l.as_rat()?;
            let near = |u: &Expr, c: &Expr, slope: Option<Expr>| {
                let d = sub(u, c);
                let g = crate::funcs::apply("Gamma", vec![c.clone()]);
                match slope {
                    Some(m) => plus(vec![g, mul(&m, &d), mul(&th, &powi(&d, 2))]),
                    None => add(&g, &mul(&th, &d)),
                }
            };
            if c.is_int() && (&c - &Rat::from(2)).is_neg() {
                let m = c.num().to_i64().filter(|m| *m >= -60)?;
                // Down to 1, where the slope is -EulerGamma
                let v = add(u, &i(1 - m));
                div(&near(&v, &i(1), Some(neg(&s("EulerGamma")))), &times((0..1 - m).map(|j| add(u, &i(j))).collect()))
            } else {
                near(u, &l, None)
            }
        };
        out = out.subst_raw(&gamma(u.clone()), &new);
    }
    let out = canon(&out);
    // What stands below a fraction or in a logarithm must not hang on the bounded rest: where the terms before it cancel, nobody
    // knows whether the rest is 0
    let mut below: Vec<Expr> = vec![];
    out.any(&mut |t| {
        match (t.head_name(), t.args()) {
            (Some("Power"), [b, k]) if !b.is_sym("E") && !k.as_i64().is_some_and(|k| k >= 0) => below.push(b.clone()),
            (Some("Log"), [b]) => below.push(b.clone()),
            _ => {}
        }
        false
    });
    let firm = |b: &Expr| !has_rest(b) || sign_inf(&open_logs(&to_exp(b, x), x), x, 0).is_some_and(|s| s != 0);
    below.iter().all(firm).then_some(out)
}
/// Is there something in it of which only is known that it stays bounded?
fn has_rest(e: &Expr) -> bool {
    e.any(&mut |t| t.as_sym().is_some_and(|n| n.name().starts_with("\u{1}th")))
}
/// Limit as x -> +infinity.
pub fn at_infinity(e: &Expr, x: &Expr) -> Option<Expr> {
    let e = canon(e);
    // One limit may ask for many others inside.
    if !work::spend(200 + 4 * e.size()) || !familiar(&e, x) {
        return None;
    }
    if has_gamma(&e, x) {
        return [0, 1, 4].into_iter().find_map(|k| at_infinity(&without_gamma(&e, x, k)?, x).filter(|l| !has_rest(l)));
    }
    // Cases settle to one of them, and steps to one side of the jump
    if cases::has(&e, x) {
        let g = cases::resolve(&e, &cases::Far(x), 0)?;
        if cases::has(&g, x) {
            return None;
        }
        let l = at_infinity(&g, x)?;
        // Several steps may move together, which what stands for them does not show: the values have to.
        let several = l.is_sym("Indeterminate") && oscillating(&g, x).len() != 1;
        return if several && !spread(&e, x) { None } else { Some(l) };
    }
    // Sine and cosine of a growing argument never settle; only bounds are usable.
    let osc = oscillating(&e, x);
    if !osc.is_empty() {
        let short = simplify(&e);
        if short.leaves() < e.leaves() && oscillating(&short, x).is_empty() {
            return at_infinity(&short, x);
        }
        return bounded(&e, x, osc);
    }
    // Extended-real arithmetic settles easy cases; it answers Indeterminate when unsure.
    let v = subst(&e, x, &infinity());
    let clean = !["Infinity", "ComplexInfinity", "Indeterminate"].iter().any(|n| v.contains(&s(n)));
    // 0^a is 0 only for a > 0, which nobody promised.
    let open = v.any(&mut |t| t.args_of("Power").is_some_and(|a| a[0].is_int(0)));
    // 1^(Infinity y) and (Infinity y)^0 are written as 1, and say nothing about (1 + 1/x)^(x y).
    let at = |t: &Expr| subst(t, x, &infinity());
    let far = |l: &Expr| ["Infinity", "ComplexInfinity", "Indeterminate"].iter().any(|n| l.contains(&s(n)));
    let undecided = e.any(&mut |t| t.args_of("Power").is_some_and(|a| a[1].contains(x) && a[0].contains(x) && {
        let (b, p) = (at(&a[0]), at(&a[1]));
        far(&p) && !far(&b) && (b.is_int(1) || !b.variables().is_empty()) || p.is_int(0) && far(&b)
    }));
    if undecided {
        // Growth rates settle it below
    } else if is_infinite(&v) && e.contains(&s("I")) {
        return None;
    } else if clean || v.is_sym("Infinity") || is_neg_infinity(&v) {
        return if open || !approached(&e, x, &v) { None } else { Some(simplify(&v)) };
    }
    let r = lim_inf(&open_logs(&to_exp(&e, x), x), x, 0)?;
    Some(simplify(&r))
}
#[derive(Clone, Copy, PartialEq)]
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

// ---------- numerical evidence ----------
/// What the values of a function near a point say about a claimed limit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Evidence {
    /// On `shells` nested shells around the point, interval arithmetic encloses every value,
    /// not only sampled ones, and the enclosures close in on the claim. `within` is the
    /// distance on the innermost shell. Strong, but not a proof: the gaps are not covered.
    Enclosed { shells: usize, within: f64 },
    /// Samples, including the worst point a local search could find on each shell, close in.
    Sampled { points: usize, within: f64 },
    /// Values at about this distance (infinite next to poles) persist on every shell.
    Against(f64),
    Unclear,
}
/// Compare f near x = p with a claimed limit, which may be infinite. For an infinite limit,
/// distance means 1/|f| on the right side of zero.
pub fn limit_evidence(f0: &Expr, x: &Expr, p: &Expr, side: Side, claim: &Expr) -> Evidence {
    use Evidence::*;
    if f0.variables().iter().any(|v| v != x) || !claim.variables().is_empty() || !p.variables().is_empty() || claim.is_sym("Indeterminate") || claim.is_sym("ComplexInfinity") {
        return Unclear;
    }
    let one = |sg: i32| shells(f0, x, p, sg, claim, false);
    if is_infinite(p) {
        return one(1);
    }
    match side {
        Side::Right => one(1),
        Side::Left => one(-1),
        Side::Both => match (one(1), one(-1)) {
            (Against(d), Against(e)) => Against(d.max(e)),
            (Against(d), _) | (_, Against(d)) => Against(d),
            (Unclear, _) | (_, Unclear) => Unclear,
            (Enclosed { shells, within }, Enclosed { shells: s, within: w }) => Enclosed { shells: shells.min(s), within: within.max(w) },
            (Enclosed { within, .. }, Sampled { points, within: w }) | (Sampled { points, within: w }, Enclosed { within, .. }) => Sampled { points, within: within.max(w) },
            (Sampled { points, within }, Sampled { points: q, within: w }) => Sampled { points: points + q, within: within.max(w) },
        },
    }
}
/// Numbers in the place of the other letters: what holds for every value holds for these.
pub fn tried(e: &Expr, x: &Expr) -> Expr {
    e.variables().iter().filter(|v| *v != x).fold(e.clone(), |e, v| {
        // By the name, so that a letter has the same number in the question and in the answer
        let n = v.to_string().bytes().fold(0u64, |h, b| h.wrapping_mul(31) + b as u64) % 23;
        subst(&e, v, &Expr::rat(Rat::frac(12 + n as i64, 17)))
    })
}
/// A quick look: do values stay away from the claim on some side? Finds no evidence in favour.
pub fn refuted(f0: &Expr, x: &Expr, p: &Expr, side: Side, claim: &Expr) -> bool {
    let (f0, p, claim) = (&tried(f0, x), &tried(p, x), &tried(claim, x));
    let fixed = f0.variables().iter().all(|v| v == x) && claim.variables().is_empty() && p.variables().is_empty();
    let sides: &[i32] = if is_infinite(p) || side == Side::Right { &[1] } else if side == Side::Left { &[-1] } else { &[1, -1] };
    fixed && !claim.is_sym("Indeterminate") && !claim.is_sym("ComplexInfinity") && sides.iter().any(|sg| matches!(shells(f0, x, p, *sg, claim, true), Evidence::Against(_)))
}
fn shells(f0: &Expr, x: &Expr, p: &Expr, sg: i32, claim: &Expr, quick: bool) -> Evidence {
    use quod_num::Ball;
    use Evidence::*;
    let far = is_infinite(p);
    let sg = if is_neg_infinity(p) { -1 } else { sg };
    let target = if claim.is_sym("Infinity") { 1.0 } else if is_neg_infinity(claim) { -1.0 } else { 0.0 };
    let goal = numeric::eval(claim, &[]);
    // The point at distance h = u/2^j from p (or at 2^j u), with u in [1, 2]
    let place = |j: usize, u: &Ball, bits: usize| -> Option<Ball> {
        let two = |k: usize| Rat::from(quod_num::Int::ONE.shl(k));
        let h = u.mul(&Ball::rat(&if far { two(j) } else { two(j).recip() }, bits));
        let h = if sg < 0 { h.neg() } else { h };
        if far { Some(h) } else { Some(numeric::ball_const(p, bits)?.add(&h)) }
    };
    // Enough to survive cancellation of a few powers of the distance
    let bits = |j: usize| 192 + 6 * j.min(200) + 3 * j;
    let gap = |v: Ball| -> Option<f64> {
        // Largest distance from the claim over the ball
        let q = v.p;
        let top = |b: &Ball| Rat::new(b.mid.abs() + &b.rad, quod_num::Int::ONE.shl(q)).to_f64();
        if target == 0.0 {
            return Some(top(&v.sub(&numeric::ball_const(claim, q)?)));
        }
        if v.sign() == Some(target as i32) { Some(top(&v.inv()?)) } else { None }
    };
    let whole = |j: usize| -> Option<f64> {
        let b = bits(j);
        (0..16).try_fold(0f64, |m, k| {
            let u = Ball::interval(&Rat::frac(16 + k, 16), &Rat::frac(17 + k, 16), b);
            Some(m.max(gap(numeric::cover(f0, x, &place(j, &u, b)?)?)?))
        })
    };
    let dist = |j: usize, u: &Rat| -> Option<f64> {
        let b = bits(j);
        let at = place(j, &Ball::rat(u, b), b)?;
        if let Some(v) = numeric::ball(f0, &[(x.clone(), at.clone())], b) {
            if v.rad.bits() + 20 < v.mid.bits().max(b / 2) {
                return Some(gap(v).unwrap_or(f64::INFINITY));
            }
        }
        if j > 20 {
            return None; // machine arithmetic would show only rounding noise
        }
        let t = at.to_f64();
        // Gamma overflows early, and 1/Infinity would look like a value.
        let steep = has_gamma(f0, x);
        let w = if steep { numeric::c(f64::NAN, 0.0) } else { numeric::eval(f0, &[(x.clone(), numeric::c(t, 0.0))])? };
        if w.finite() {
            return Some(if target == 0.0 { w.add(goal?.scale(-1.0)).abs() } else if w.re * target > 0.0 { 1.0 / w.abs() } else { f64::INFINITY });
        }
        let (m, k) = numeric::scaled(f0, x, t)?;
        let size = |k: f64| m.abs() * 2f64.powf(k);
        if steep && target == 0.0 {
            // What rounding does to a logarithm of Gamma is not a distance.
            let noise = if far { 1e-13 * t.abs() } else { 0.0 } * goal?.abs();
            return Some((((if k < 1000.0 { m * 2f64.powf(k) } else { f64::INFINITY }) - goal?.re).abs() - noise).max(0.0));
        }
        Some(if target == 0.0 { size(k) } else if m * target > 0.0 { 1.0 / size(k) } else { f64::INFINITY })
    };
    let js: &[usize] = if quick { &[12, 27, 40] } else if far { &[3, 5, 8, 12, 18, 27, 40, 60, 90, 140] } else { &[3, 5, 8, 12, 18, 27, 40, 60, 90] };
    // Do the distances vanish? Either fast, or at least like 1/log.
    let vanish = |d: &[(usize, f64)]| {
        let [.., a, b, c] = d else { return false };
        let tiny = c.1 <= 1e-9 && b.1 <= 1e-6 && c.1 <= b.1.max(1e-300);
        let slow = |p: &(usize, f64), q: &(usize, f64)| q.1 * q.0 as f64 <= 1.02 * p.1 * p.0 as f64;
        tiny || c.1 < 0.3 && slow(a, b) && slow(b, c)
    };
    // Innermost shell first: if that cannot be enclosed, the rest is not worth the time.
    let last = js.last().copied().filter(|_| !quick).and_then(|j| whole(j));
    if let Some(l) = last.filter(|l| *l < 0.3) {
        let mut closed: Vec<(usize, f64)> = js[..js.len() - 1].iter().filter_map(|j| Some((*j, whole(*j)?))).collect();
        closed.push((js[js.len() - 1], l));
        if closed.len() + 3 >= js.len() && vanish(&closed) {
            return Enclosed { shells: closed.len(), within: l };
        }
    }
    // Elementary functions without a growing sine or cosine end up monotone, with no more poles.
    let g = if far { mul(&i(sg as i64), x) } else { add(p, &mul(&i(sg as i64), &powi(x, -1))) };
    let g = subst(f0, x, &g);
    let wild = !oscillating(&g, x).is_empty() || g.any(&mut |t| t.contains(x) && matches!(t.head_name(), Some("Gamma" | "Factorial" | "Binomial" | "Floor" | "Ceiling" | "Round" | "Mod" | "Quotient" | "If")));
    let us = |k: usize| 1.0 + (0.37 + k as f64 * 0.618_033_988_749_894_9).fract();
    // Largest distance among n samples on a shell, after a climb from the worst of them
    let shell = |j: usize, n: usize, climb: bool| -> Option<f64> {
        let vs: Vec<f64> = (0..n).map(|k| dist(j, &Rat::from_f64(us(k))?)).collect::<Option<_>>()?;
        let (k, first) = vs.iter().enumerate().fold((0, -1.0), |m, t| if *t.1 > m.1 { (t.0, *t.1) } else { m });
        if !climb || !wild {
            return Some(first);
        }
        // Oscillations here can be as short as 2^-j of the shell, and poles thinner still.
        let (mut u, mut top, mut step) = (Rat::from_f64(us(k))?, first, Rat::frac(1, 2 * n as i64));
        let (small, mut stale) = (Rat::new(quod_num::Int::ONE, quod_num::Int::ONE.shl(j + 8)), 0);
        for _ in 0..4 * j + 80 {
            let tries = [&u - &step, &u + &step].into_iter().filter(|t| *t >= Rat::one() && *t <= Rat::from(2));
            let best = tries.filter_map(|t| Some((dist(j, &t)?, t))).fold((top, None), |m, t| if t.0 > m.0 { (t.0, Some(t.1)) } else { m });
            // Near a pole every halving of the step pays; near a mere peak nothing does.
            stale = if best.0 > 1.01 * top { 0 } else { stale + 1 };
            if stale > 25 && step < small {
                break;
            }
            match best {
                (v, Some(t)) => (top, u) = (v, t),
                _ => step = &step * &Rat::frac(1, 2),
            }
            if top > 1e3 && top > 1e6 * first {
                return Some(f64::INFINITY);
            }
        }
        Some(top)
    };
    let (mut worst, mut points) = (vec![], 0);
    for &j in js {
        let (n, climb) = if quick { (6, false) } else if wild && j < 50 { (40, true) } else { (12, true) };
        if let Some(top) = shell(j, n, climb) {
            worst.push((j, top));
            points += n;
        }
    }
    if worst.len() >= 5 && vanish(&worst) {
        return Sampled { points, within: worst.last().unwrap().1 };
    }
    // Machine arithmetic only: stop at the noise.
    if (4..=6).contains(&worst.len()) && worst.last().unwrap().1 < 1e-4 && worst.windows(2).all(|w| w[1].1 <= 0.5 * w[0].1 || w[1].1 < 1e-7) {
        return Sampled { points, within: worst.last().unwrap().1 };
    }
    if let [.., a, b, c] = &worst[..] {
        if c.1 > 1e-6 && c.1 >= 0.999 * b.1 && b.1 >= 0.999 * a.1 {
            // Log[x]^100/x grows up to 10^43 and falls only after 10^280: look much further in.
            let deep = || Some((shell(1200, 6, false)?, shell(2200, 6, false)?));
            let poles = target == 0.0 && c.1.is_infinite();
            if poles || deep().is_some_and(|(d, e)| d.min(e) >= 0.3 * c.1) {
                return Against(c.1);
            }
        }
    }
    Unclear
}
#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;

    fn read(t: &str) -> Expr {
        canon(&parse(t).unwrap_or_else(|e| panic!("{t}: {}", e.msg)))
    }
    fn far(t: &str) -> Option<String> {
        at_infinity(&read(t), &s("x")).map(|v| v.to_string())
    }
    #[test]
    fn growth() {
        for (t, want) in [
            ("(1+1/x)^(x^2)/E^x", "1/Sqrt[E]"),
            // What cancels in the exponent leaves a logarithm as fast as the x it is compared with.
            ("(1+Log[x]/x)^x/x", "1"),
            ("(1+2Log[x]/x)^x/x^2", "1"),
            ("(1-Log[x]/x)^x x", "1"),
            ("(1+Log[x]/Sqrt[x])^Sqrt[x]/x", "1"),
            ("(1+1/(x Log[x]))^(x Log[x]^2)/x", "1"),
            ("x^2(E^(1/x)-1-1/x)", "1/2"),
            ("x(x^(1/x)-1)/Log[x]", "1"),
            ("2^x/3^x", "0"),
            ("(E^x+x)^(1/x)", "E"),
            ("x((1+1/x)^x-E)", "-E/2"),
            ("Log[x]^Log[x]/x", "Infinity"),
            ("E^(x+E^(-x))-E^x", "1"),
            ("Log[x]^100/x", "0"),
        ] {
            assert_eq!(far(t).as_deref(), Some(want), "{t}");
        }
    }
    #[test]
    fn oscillation() {
        for t in ["Tan[x]/x", "1/(x Sin[x])", "E^(-x)/Sin[x]", "Sin[x]/(x Cos[x])", "x/(1+Sin[x])", "f[x]/x", "Sin[x]^2+Cos[x]"] {
            assert!(far(t).is_none_or(|v| v == "Indeterminate"), "{t}: {:?}", far(t));
        }
        for (t, want) in [
            ("Sin[x]^2+Cos[x]^2", "1"),
            ("x(2+Sin[x])", "Infinity"),
            ("1/(x(2+Sin[x]))", "0"),
            ("(x+Sin[x])/(x+Cos[x])", "1"),
            ("Sin[x]", "Indeterminate"),
            ("x Sin[x]", "Indeterminate"),
            ("Sin[1/x]", "0"),
        ] {
            assert_eq!(far(t).as_deref(), Some(want), "{t}");
        }
    }
    #[test]
    fn evidence() {
        let look = |t: &str, p: &str, v: &str| limit_evidence(&read(t), &s("x"), &read(p), Side::Both, &read(v));
        assert!(matches!(look("Sin[x]/x", "0", "1"), Evidence::Enclosed { .. } | Evidence::Sampled { .. }));
        assert!(matches!(look("x^2", "3", "9"), Evidence::Enclosed { .. }));
        assert!(matches!(look("Log[x]/x", "Infinity", "0"), Evidence::Enclosed { .. } | Evidence::Sampled { .. }));
        assert!(matches!(look("1/x^2", "0", "Infinity"), Evidence::Enclosed { .. } | Evidence::Sampled { .. }));
        for (t, p, v) in [("Tan[x]/x", "Infinity", "0"), ("x/Sin[1/x]", "0", "0"), ("Sin[x]", "Infinity", "0"), ("x^2", "3", "8"), ("1/x", "0", "Infinity")] {
            assert!(matches!(look(t, p, v), Evidence::Against(_)), "{t}: {:?}", look(t, p, v));
        }
        assert!(!refuted(&read("Log[x]^100/x"), &s("x"), &s("Infinity"), Side::Both, &i(0)));
    }
}
