//! Polynomials and quotients of them: expanding, factoring, common denominators, partial fractions, division.
//!
//! Everything that is no sum, product or whole power counts as a variable. Fractional powers do too, but the finest one is
//! taken, so that `x` is the square of `Sqrt[x]` here, `E^(2 x)` that of `E^x`, and `I` a root of -1.
use super::arith::{self, plus, power, split, times};
use super::digits::nameless;
use super::number::{C, N};
use crate::registry::Out;
use crate::{Cx, Kind, Stop};
use quod_expr::{flag, sym, Expr, Sym};
use quod_num::{work, Int, Rat};
use quod_poly::convert::{self, Gens, DEEPEST};
use quod_poly::{factor_full, Poly};

type R = Result<Out, Stop>;
type P<T> = Result<Option<T>, Stop>;

const RELATIONS: [Sym; 9] = [sym::LIST, sym::EQUAL, sym::UNEQUAL, sym::LESS, sym::GREATER, sym::LESS_EQUAL, sym::GREATER_EQUAL, sym::AND, sym::OR];
/// The same for both sides of an equation, and for the elements of a list.
pub(crate) fn each(cx: &mut Cx, e: &Expr, f: &dyn Fn(&mut Cx, &Expr) -> Result<Expr, Stop>) -> Result<Expr, Stop> {
    if e.depth() < 50 && e.head_sym().is_some_and(|h| RELATIONS.contains(&h) || matches!(h.name(), "Rule" | "Not")) {
        let v = (0..e.len()).map(|k| each(cx, &e.at(k).unwrap(), f)).collect::<Result<Vec<_>, _>>()?;
        return Ok(e.with_args(v));
    }
    f(cx, e)
}

// ---------- reading and writing ----------
/// Variables as powers `b^(r/L)`: the base, `r`, and `L`.
#[derive(Default)]
pub(super) struct Kernels {
    of: Vec<(Expr, Expr, Int)>,
}
/// A rational number in front of a formula.
fn scale_of(e: &Expr) -> (Rat, Expr) {
    let (k, r) = split(e);
    match k.as_rat() {
        Some(q) => (q.clone(), r),
        None => (Rat::one(), e.clone()),
    }
}
impl Kernels {
    /// The variable for `b^(q r)`, and the exponent it gets. `see` makes the variable fine enough.
    fn find(&mut self, b: &Expr, r: &Expr, q: &Rat, see: bool) -> (usize, Rat) {
        work::spend(4 * self.of.len() as u64);
        let k = self.of.iter().position(|k| k.0 == *b && k.1 == *r).unwrap_or_else(|| {
            self.of.push((b.clone(), r.clone(), Int::ONE));
            self.of.len() - 1
        });
        if see {
            self.of[k].2 = self.of[k].2.lcm(q.den());
        }
        (k, q * &Rat::from(self.of[k].2.clone()))
    }
    /// The factors of a power that stands for a variable, or several: `x^(1/2)`, `E^(x + 2 y)`.
    fn each(&mut self, b: &Expr, x: &Expr, see: bool) -> Vec<(usize, Rat)> {
        let terms = x.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(x));
        terms.iter().map(|t| {
            let (q, r) = scale_of(t);
            self.find(b, &r, &q, see)
        }).collect()
    }
    pub(super) fn see(&mut self, cx: &Cx, e: &Expr) -> Result<bool, Stop> {
        cx.spend(8)?;
        if e.depth() > DEEPEST || e.flags() & (flag::INEXACT | flag::INFINITE | flag::OBJ) != 0 || e.is_list() || e.as_str().is_some() {
            return Ok(false);
        }
        if e.as_rat().is_some() {
            return Ok(true);
        }
        match (e.head_sym(), e.args()) {
            (Some(sym::PLUS | sym::TIMES), a) => {
                for x in a {
                    if !self.see(cx, x)? {
                        return Ok(false);
                    }
                }
            }
            (Some(sym::POWER), [b, n]) if n.as_i64().is_some_and(|n| n.unsigned_abs() <= 10_000) => return self.see(cx, b),
            (Some(sym::POWER), [b, x]) => drop(self.each(b, x, true)),
            _ if e.is(sym::I) => drop(self.find(&Expr::from(-1), &Expr::from(1), &Rat::frac(1, 2), true)),
            _ => drop(self.find(e, &Expr::from(1), &Rat::one(), true)),
        }
        Ok(true)
    }
    fn var(&mut self, v: Vec<(usize, Rat)>) -> Option<(Poly, Poly)> {
        let (mut n, mut d) = (Poly::one(), Poly::one());
        for (k, q) in v {
            let e = q.to_i64().filter(|e| q.is_int() && e.unsigned_abs() < 100_000)?;
            let p = Poly::var_pow(k, e.unsigned_abs() as u32);
            if e >= 0 { n = n.mul(&p) } else { d = d.mul(&p) }
        }
        Some((n, d))
    }
    pub(super) fn fraction(&mut self, e: &Expr) -> Option<(Poly, Poly)> {
        if !work::spend(20) {
            return None;
        }
        if let Some(r) = e.as_rat() {
            return Some((Poly::constant(r), Poly::one()));
        }
        match (e.head_sym(), e.args()) {
            (Some(sym::TIMES), a) => a.iter().try_fold((Poly::one(), Poly::one()), |(n, d), x| {
                let (p, q) = self.fraction(x)?;
                Some((n.try_mul(&p)?, d.try_mul(&q)?))
            }),
            (Some(sym::PLUS), a) => {
                // Terms with the same denominator together first, then over the least common one.
                let mut by: Vec<(Poly, Poly)> = vec![];
                for x in a {
                    let (p, q) = self.fraction(x)?;
                    match by.iter_mut().find(|b| b.0 == q) {
                        Some(b) => b.1 = std::mem::take(&mut b.1).plus(p),
                        None => by.push((q, p)),
                    }
                }
                let mut r = (Poly::zero(), Poly::one());
                for (q, p) in by {
                    let g = r.1.try_gcd(&q)?;
                    let (a, b) = (r.1.try_div(&g)?, q.try_div(&g)?);
                    r = (r.0.try_mul(&b)?.plus(p.try_mul(&a)?), r.1.try_mul(&b)?);
                }
                Some(r)
            }
            (Some(sym::POWER), [b, k]) if k.as_i64().is_some_and(|n| n.unsigned_abs() <= 10_000) => {
                let (p, q) = self.fraction(b)?;
                let k = k.as_i64()?;
                let n = k.unsigned_abs() as u32;
                let (p, q) = (convert::pow(&p, n)?, convert::pow(&q, n)?);
                Some(if k < 0 { (q, p) } else { (p, q) })
            }
            (Some(sym::POWER), [b, x]) => {
                let v = self.each(b, x, false);
                self.var(v)
            }
            _ if e.is(sym::I) => {
                let v = vec![self.find(&Expr::from(-1), &Expr::from(1), &Rat::frac(1, 2), false)];
                self.var(v)
            }
            _ => {
                let v = vec![self.find(e, &Expr::from(1), &Rat::one(), false)];
                self.var(v)
            }
        }
    }
    /// Roots of numbers have powers that are numbers.
    fn reduce(&self, p: Poly) -> Option<Poly> {
        let mut p = p;
        for (k, (b, r, l)) in self.of.iter().enumerate() {
            let (Some(b), true, Some(l)) = (b.as_rat(), r.is_int(1), l.to_i64()) else { continue };
            let l = l as u32;
            if p.degree(k) < l {
                continue;
            }
            let mut q = Poly::zero();
            for (m, c) in p.terms() {
                let e = m.get(k).copied().unwrap_or(0);
                let mut m = m.clone();
                if e >= l {
                    m[k] = e % l;
                }
                q = q.plus(Poly::term(m, c.try_mul(&b.try_pow((e / l) as i64)?)?));
            }
            p = q;
        }
        Some(p)
    }
    pub(super) fn write(&self, cx: &mut Cx, p: &Poly) -> Result<Expr, Stop> {
        let mut out = Vec::with_capacity(p.len());
        for (m, c) in p.terms() {
            cx.spend(8)?;
            let mut f = if c.is_one() { vec![] } else { vec![Expr::rat(c.clone())] };
            for (e, (b, r, l)) in m.iter().zip(&self.of).filter(|x| *x.0 > 0) {
                let q = Rat::new(Int::from(*e as i64), l.clone());
                let x = if r.is_int(1) { Expr::rat(q) } else { times(cx, &[Expr::rat(q), r.clone()])? };
                f.push(raise(cx, b, &x)?);
            }
            out.push(if f.len() == 1 { f.remove(0) } else { times(cx, &f)? });
        }
        plus(cx, &out)
    }
    fn index(&self, x: &Expr) -> Option<usize> {
        self.of.iter().position(|k| k.0 == *x && k.1.is_int(1))
    }
    /// The variable for `x`, if it is one, and no other formula hides it.
    fn only(&self, x: &Expr) -> Option<usize> {
        let k = self.index(x)?;
        (self.of[k].2.is_one() && self.of.iter().enumerate().all(|(j, g)| j == k || !g.0.contains(x) && !g.1.contains(x))).then_some(k)
    }
}
pub(super) fn raise(cx: &mut Cx, b: &Expr, x: &Expr) -> Result<Expr, Stop> {
    if x.is_int(1) || x.is_int(0) {
        // The power 0 stands for no factor here, not for 0^0.
        return Ok(if x.is_int(1) { b.clone() } else { Expr::from(1) });
    }
    Ok(power(cx, b, x)?.unwrap_or_else(|| Expr::fn2(sym::POWER, b.clone(), x.clone())))
}
/// Numerator and denominator of `e` without common factors.
pub(super) fn lowest(cx: &mut Cx, e: &Expr) -> P<(Kernels, Poly, Poly)> {
    let mut k = Kernels::default();
    if !k.see(cx, e)? {
        return Ok(None);
    }
    let r = (|| {
        let (n, d) = k.fraction(e)?;
        let (n, d) = (k.reduce(n)?, k.reduce(d)?);
        let g = n.try_gcd(&d)?;
        Some((n.try_div(&g)?, d.try_div(&g)?))
    })();
    cx.spend(0)?;
    let Some((n, d)) = r else { return Ok(None) };
    if d.is_zero() {
        return Ok(None);
    }
    // The denominator has whole coefficients without a common factor, and a positive leading one.
    let (c, d) = d.primitive();
    Ok(Some((k, n.scale(&c.recip()), d)))
}
/// If none of `ds` is 0, is `b` certainly not 0? It is so if all its factors are in them.
pub(crate) fn divides(b: &Expr, ds: &[&Expr]) -> bool {
    if b.leaves() > 200 || ds.iter().any(|d| d.leaves() > 200) {
        return false;
    }
    let (mut k, cx) = (Kernels::default(), Cx::bare());
    if !ds.iter().chain([&b]).all(|e| k.see(&cx, e).unwrap_or(false)) {
        return false;
    }
    let mut polys = ds.iter().chain([&b]).map(|e| k.fraction(e).and_then(|f| k.reduce(f.0))).collect::<Vec<_>>();
    let Some(Some(mut p)) = polys.pop() else { return false };
    for d in polys.into_iter().flatten() {
        while p.as_constant().is_none() {
            let Some(g) = p.try_gcd(&d).filter(|g| g.as_constant().is_none()) else { break };
            let Some(q) = p.try_div(&g) else { return false };
            p = q;
        }
    }
    p.as_constant().is_some_and(|c| !c.is_zero())
}

// ---------- expanding ----------
fn is_sum(e: &Expr) -> bool {
    e.head_sym() == Some(sym::PLUS)
}
/// Is there a product or a whole power of a sum?
fn has_products(e: &Expr) -> bool {
    match (e.head_sym(), e.args()) {
        (Some(sym::PLUS), a) => a.iter().any(has_products),
        (Some(sym::TIMES), a) => a.iter().any(|x| is_sum(x) || has_products(x)),
        (Some(sym::POWER), [b, n]) => n.as_int().is_some_and(|n| *n > Int::ONE) && (is_sum(b) || has_products(b)),
        _ => false,
    }
}
/// The most terms that are written down.
const MOST_TERMS: f64 = 200_000.0;
fn whole(n: &Expr) -> f64 {
    n.as_i64().filter(|n| *n > 1).map_or(1.0, |n| n as f64)
}
/// At most so many terms come out when the products are multiplied out: a sum of t terms to the power n has no more than
/// Binomial[n + t - 1, t - 1].
fn size(e: &Expr) -> f64 {
    match (e.head_sym(), e.args()) {
        (Some(sym::PLUS), a) => a.iter().map(size).sum(),
        (Some(sym::TIMES), a) => a.iter().map(size).product(),
        (Some(sym::POWER), [b, n]) if whole(n) > 1.0 => {
            let (t, n) = (size(b), whole(n));
            let (all, m) = (n + t - 1.0, n.min(t - 1.0).min(1e4));
            (1..=m as i64).fold(1.0, |c, k| c * (all - m + k as f64) / k as f64)
        }
        _ => 1.0,
    }
}
/// No power of x above this one comes out. What is no polynomial in x counts as endless.
fn degree(e: &Expr, x: &Expr) -> f64 {
    match (e.head_sym(), e.args()) {
        _ if !e.contains(x) => 0.0,
        _ if e == x => 1.0,
        (Some(sym::PLUS), a) => a.iter().map(|t| degree(t, x)).fold(0.0, f64::max),
        (Some(sym::TIMES), a) => a.iter().map(|t| degree(t, x)).sum(),
        (Some(sym::POWER), [b, n]) if n.as_i64().is_some_and(|n| n > 0) => degree(b, x) * whole(n),
        _ => f64::INFINITY,
    }
}
/// All products of sums multiplied out. Arguments of functions stay as they are.
pub(crate) fn expand(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    if e.depth() > DEEPEST || !has_products(e) {
        return Ok(e.clone());
    }
    // Each root adds its own factors: Sqrt[2], Sqrt[3] and Sqrt[6] beside 1.
    let mut roots: Vec<Expr> = vec![];
    e.visit(&mut |t| {
        let root = t.args_if(sym::POWER).is_some_and(|a| a[0].variables().is_empty() && a[1].as_int().is_none());
        if root && roots.len() < 64 && !roots.contains(t) {
            roots.push(t.clone());
        }
        !root
    });
    let orders = roots.iter().fold(1.0, |n, r| n * r.args()[1].as_rat().map_or(f64::INFINITY, |q| q.den().to_f64()));
    let many = e.variables().iter().fold(orders, |n, x| n * (degree(e, x) + 1.0)).min(size(e));
    if many > MOST_TERMS {
        return cx.refuse(Kind::Budget, format!("Multiplied out, this would have up to about {many:.1e} terms, more than the {MOST_TERMS} that are written down here"));
    }
    let mut g = Gens::default();
    if e.flags() & (flag::INEXACT | flag::INFINITE) == 0 {
        let p = convert::to_poly(e, &mut g);
        cx.spend(0)?;
        if let Some(p) = p {
            let _room = cx.reserve(200 * p.len() as u64)?;
            if g.all().iter().all(|x| x.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s))) {
                return monomials(cx, &p, g.all());
            }
            let mut out = Vec::with_capacity(p.len());
            for (m, c) in p.terms() {
                cx.spend(16)?;
                let mut f = vec![Expr::rat(c.clone())];
                for (n, x) in m.iter().zip(g.all()).filter(|x| *x.0 > 0) {
                    f.push(if *n == 1 { x.clone() } else { raise(cx, x, &Expr::from(*n as i64))? });
                }
                out.push(times(cx, &f)?);
            }
            let v = plus(cx, &out)?;
            // I^2 or Sqrt[1 + x]^2 may have made new sums.
            return if has_products(&v) && v.leaves() < e.leaves() * 100 && v != *e { expand(cx, &v) } else { Ok(v) };
        }
    }
    let v = spread(cx, e)?;
    plus(cx, &v)
}
/// A polynomial in names, written down. No two of its terms are alike and none has a rule, so nothing is left to work out.
fn monomials(cx: &mut Cx, p: &Poly, names: &[Expr]) -> Result<Expr, Stop> {
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by(|i, j| quod_expr::cmp(&names[*i], &names[*j]));
    // The powers of each name, which the terms share.
    let mut powers: Vec<Vec<Expr>> = names.iter().map(|x| vec![x.clone()]).collect();
    let (mut number, mut out) = (None, Vec::with_capacity(p.len()));
    for (m, c) in p.terms() {
        cx.spend(400 + 100 * names.len() as u64)?;
        let mut f = vec![];
        for &k in &order {
            let n = m.get(k).copied().unwrap_or(0) as usize;
            if n == 0 {
                continue;
            }
            let known = &mut powers[k];
            for j in known.len()..n.min(1000) {
                known.push(Expr::fn2(sym::POWER, names[k].clone(), Expr::from(j as i64 + 1)));
            }
            f.push(known.get(n - 1).cloned().unwrap_or_else(|| Expr::fn2(sym::POWER, names[k].clone(), Expr::from(n as i64))));
        }
        match f.len() {
            0 => number = Some(Expr::rat(c.clone())),
            1 => out.push((c, f.remove(0))),
            _ => out.push((c, Expr::of(sym::TIMES, f))),
        }
    }
    out.sort_by(|a, b| quod_expr::cmp(&a.1, &b.1));
    let mut v: Vec<Expr> = number.into_iter().chain(out.into_iter().map(|(c, e)| arith::times_number(C::real(N::Exact(c.clone())), e))).collect();
    Ok(match v.len() {
        0 => Expr::from(0),
        1 => v.remove(0),
        _ => Expr::of(sym::PLUS, v),
    })
}
/// The terms of the product, one by one, for numbers that are not exact.
fn spread(cx: &mut Cx, e: &Expr) -> Result<Vec<Expr>, Stop> {
    let join = |cx: &mut Cx, a: Vec<Expr>, b: Vec<Expr>| {
        let mut out = vec![];
        for x in &a {
            cx.spend(16 * b.len() as u64)?;
            for y in &b {
                out.push(times(cx, &[x.clone(), y.clone()])?);
            }
        }
        let s = plus(cx, &out)?;
        Ok::<_, Stop>(s.args_if(sym::PLUS).map_or_else(|| vec![s.clone()], |v| v.to_vec()))
    };
    match (e.head_sym(), e.args()) {
        (Some(sym::PLUS), a) => {
            let mut v = vec![];
            for x in a {
                v.extend(spread(cx, x)?);
            }
            Ok(v)
        }
        (Some(sym::TIMES), a) => {
            let mut v = vec![Expr::from(1)];
            for x in a {
                let t = spread(cx, x)?;
                v = join(cx, v, t)?;
            }
            Ok(v)
        }
        (Some(sym::POWER), [b, n]) if (is_sum(b) || has_products(b)) && n.as_i64().is_some_and(|n| (2..10_000).contains(&n)) => {
            let b = spread(cx, b)?;
            let mut v = vec![Expr::from(1)];
            for _ in 0..n.as_i64().unwrap() {
                v = join(cx, v, b.clone())?;
            }
            Ok(v)
        }
        _ => Ok(vec![e.clone()]),
    }
}
pub(super) fn expand_all(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    if e.depth() > 500 || e.is_atom() || e.is_list() {
        return expand(cx, e);
    }
    let v = e.args().iter().map(|x| expand_all(cx, x)).collect::<Result<Vec<_>, _>>()?;
    let e = match (e.head_sym(), &v[..]) {
        (Some(sym::PLUS), _) => plus(cx, &v)?,
        (Some(sym::TIMES), _) => times(cx, &v)?,
        (Some(sym::POWER), [b, n]) if n.as_int().is_some_and(|n| n.is_neg()) => {
            let m = times(cx, &[Expr::from(-1), n.clone()])?;
            let d = raise(cx, b, &m)?;
            let d = expand(cx, &d)?;
            return raise(cx, &d, &Expr::from(-1));
        }
        (Some(sym::POWER), [b, n]) => raise(cx, b, n)?,
        _ => cx.value(&e.with_args(v))?,
    };
    expand(cx, &e)
}

// ---------- quotients ----------
/// `factor_full`, which a search for a short form asks for the same polynomials again and again.
fn factors(cx: &mut Cx, p: &Poly) -> (Rat, Vec<(Poly, u32)>, bool) {
    const KEPT: usize = 64;
    let known = &mut cx.st_mut().polys;
    if let Some((_, (c, fs))) = known.iter().find(|q| q.0 == *p) {
        return (c.clone(), fs.clone(), true);
    }
    let (c, fs, full) = factor_full(p);
    // Unless the search stopped before its end
    if full && (2..=200).contains(&p.len()) && !work::stopped() {
        if known.len() == KEPT {
            known.pop_front();
        }
        known.push_back((p.clone(), (c.clone(), fs.clone())));
    }
    (c, fs, full)
}
fn factored(cx: &mut Cx, k: &Kernels, p: &Poly) -> Result<Vec<Expr>, Stop> {
    let (c, fs, full) = factors(cx, p);
    cx.spend(0)?;
    if !full {
        cx.note("Some of the factors may split further");
    }
    let mut v = vec![Expr::rat(c)];
    for (f, n) in fs {
        let f = k.write(cx, &f)?;
        v.push(raise(cx, &f, &Expr::from(n as i64))?);
    }
    Ok(v)
}
/// Numerator, over the factors of the denominator.
pub(super) fn together(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    if e.flags() & flag::INEXACT != 0 {
        return Ok(e.clone());
    }
    let Some((k, n, d)) = lowest(cx, e)? else { return Ok(e.clone()) };
    let mut v = if d.as_constant().is_some() { vec![] } else { factored(cx, &k, &d)? };
    for x in &mut v {
        *x = raise(cx, x, &Expr::from(-1))?;
    }
    v.push(k.write(cx, &n)?);
    let v = times(cx, &v)?;
    if v == *e {
        return Ok(v);
    }
    cx.needs(e, std::slice::from_ref(&v))?;
    Ok(v)
}
/// Common factors go; sums of quotients stay sums.
pub(super) fn cancel(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    if let Some(v) = e.args_if(sym::PLUS) {
        let v = v.iter().map(|t| cancel(cx, t)).collect::<Result<Vec<_>, _>>()?;
        return plus(cx, &v);
    }
    let Some((k, n, d)) = lowest(cx, e)? else { return Ok(e.clone()) };
    if d.as_constant().is_some() && n.len() > 200 {
        return Ok(e.clone());
    }
    let (p, q) = (k.write(cx, &n)?, k.write(cx, &d)?);
    let q = raise(cx, &q, &Expr::from(-1))?;
    let v = times(cx, &[p, q])?;
    // Without a common factor it stays as it was written.
    let mut k = k;
    let (a, b) = (k.fraction(e), (&n, &d));
    if a.is_some_and(|a| a.1.primitive().1.len() == b.1.len() && a.1.primitive().1 == *b.1) {
        return Ok(e.clone());
    }
    cx.needs(e, std::slice::from_ref(&v))?;
    Ok(v)
}
pub(super) fn factor(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    if e.is_atom() || e.flags() & flag::INEXACT != 0 {
        return Ok(e.clone());
    }
    let Some((k, n, d)) = lowest(cx, e)? else { return Ok(e.clone()) };
    if n.is_zero() {
        cx.needs(e, std::slice::from_ref(&Expr::from(0)))?;
        return Ok(Expr::from(0));
    }
    let mut v = factored(cx, &k, &n)?;
    if d.as_constant().is_none() {
        for x in factored(cx, &k, &d)? {
            v.push(raise(cx, &x, &Expr::from(-1))?);
        }
    }
    let v = times(cx, &v)?;
    cx.needs(e, std::slice::from_ref(&v))?;
    Ok(v)
}
/// The number in front: `FactorTerms[2 x + 4]` is `2 (2 + x)`.
pub(super) fn factor_terms(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    let mut g = Gens::default();
    let Some(p) = convert::to_poly(e, &mut g).filter(|p| !p.is_zero()) else { return Ok(e.clone()) };
    let c = p.content();
    let q = p.scale(&c.recip());
    let mut k = Kernels::default();
    k.of = g.all().iter().map(|x| (x.clone(), Expr::from(1), Int::ONE)).collect();
    let v = k.write(cx, &q)?;
    times(cx, &[Expr::rat(c), v])
}
/// The parts of a product with a positive and with a negative exponent.
pub(super) fn sides(cx: &mut Cx, e: &Expr) -> Result<(Expr, Expr), Stop> {
    let v = e.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(e));
    let (mut n, mut d) = (vec![], vec![]);
    for t in v {
        if let Some(r) = t.as_rat() {
            n.push(Expr::int(r.num().clone()));
            d.push(Expr::int(r.den().clone()));
            continue;
        }
        if let Some(c) = C::of(t).filter(|c| c.is_exact()) {
            let l = c.re.exact().unwrap().den().lcm(c.im.exact().unwrap().den());
            let l = Expr::int(l);
            n.push(times(cx, &[t.clone(), l.clone()])?);
            d.push(l);
            continue;
        }
        match t.args_if(sym::POWER) {
            Some([b, x]) if split(x).0.re.is_neg() || x.args_if(sym::PLUS).is_some_and(|v| v.iter().all(|t| split(t).0.re.is_neg())) => {
                let y = times(cx, &[Expr::from(-1), x.clone()])?;
                d.push(raise(cx, b, &y)?);
            }
            _ => n.push(t.clone()),
        }
    }
    Ok((times(cx, &n)?, times(cx, &d)?))
}
/// Partial fractions in `x`.
pub(super) fn apart(cx: &mut Cx, e: &Expr, x: Option<&Expr>) -> Result<Expr, Stop> {
    if e.flags() & flag::INEXACT != 0 {
        return Ok(e.clone());
    }
    let Some((k, n, d)) = lowest(cx, e)? else { return Ok(e.clone()) };
    let x = match x {
        Some(x) => k.index(x),
        // The first name in the denominator.
        None => {
            let mut v: Vec<usize> = (0..d.nvars()).filter(|v| d.has_var(*v)).collect();
            v.sort_by(|a, b| quod_expr::cmp(&k.of[*a].0, &k.of[*b].0));
            v.first().copied()
        }
    };
    let whole = |cx: &mut Cx| together(cx, e);
    let Some(x) = x.filter(|x| d.has_var(*x)) else { return whole(cx) };
    let (c, fs, _) = factors(cx, &d);
    let (with, without): (Vec<_>, Vec<_>) = fs.into_iter().partition(|f| f.0.has_var(x));
    let below = without.iter().fold(Poly::constant(c), |a, (p, k)| a.mul(&p.pow(*k)));
    let (top, deg) = (n.degree(x) as usize, with.iter().map(|(p, k)| p.degree(x) as usize * *k as usize).sum::<usize>());
    let size = deg.max(top + 1);
    if size > 200 {
        return cx.refuse(Kind::Unsupported, "The denominator has too high a degree for partial fractions");
    }
    // Unknown coefficients: those of the polynomial part, then those over every power of every factor.
    let all = with.iter().fold(Poly::one(), |a, (p, k)| a.mul(&p.pow(*k)));
    let mut columns: Vec<(Poly, Option<(usize, u32)>, u32)> = (0..size - deg).map(|j| (all.mul(&Poly::var_pow(x, j as u32)), None, j as u32)).collect();
    for (i, (p, m)) in with.iter().enumerate() {
        for j in 1..=*m {
            let Some(q) = all.try_div(&p.pow(j)) else { return whole(cx) };
            columns.extend((0..p.degree(x)).map(|t| (q.mul(&Poly::var_pow(x, t)), Some((i, j)), t)));
        }
    }
    let row = |p: &Poly| {
        let mut v = p.coeffs(x);
        v.resize(size, Poly::zero());
        v
    };
    let cols: Vec<Vec<Poly>> = columns.iter().map(|c| row(&c.0)).chain([row(&n)]).collect();
    let m: Vec<Vec<Poly>> = (0..size).map(|i| cols.iter().map(|c| c[i].clone()).collect()).collect();
    let Some((s, det)) = solve(m) else {
        cx.spend(0)?;
        return whole(cx);
    };
    if k.write(cx, &det)?.is_int(0) {
        return cx.refuse(Kind::Unsupported, "Some numbers in the denominator are equal though they are written differently. Simplify it first");
    }
    let below = below.mul(&det);
    let mut out = vec![];
    let mut at = 0;
    while at < size {
        let of = columns[at].1;
        let mut p = Poly::zero();
        while at < size && columns[at].1 == of {
            p = p.plus(s[at].mul(&Poly::var_pow(x, columns[at].2)));
            at += 1;
        }
        if p.is_zero() {
            continue;
        }
        let g = p.gcd(&below);
        let (p, q) = (p.div_exact(&g).unwrap(), below.div_exact(&g).unwrap());
        let (c, q) = q.primitive();
        let p = p.scale(&c.recip());
        // A polynomial part is a sum of its own.
        let mut f = vec![k.write(cx, &p)?];
        for y in factored(cx, &k, &q)? {
            f.push(raise(cx, &y, &Expr::from(-1))?);
        }
        if let Some((i, j)) = of {
            let b = k.write(cx, &with[i].0)?;
            f.push(raise(cx, &b, &Expr::from(-(j as i64)))?);
        }
        out.push(times(cx, &f)?);
    }
    let v = plus(cx, &out)?;
    cx.needs(e, std::slice::from_ref(&v))?;
    Ok(v)
}
/// Solutions of a square system in the last column, over the common denominator that comes with them.
fn solve(mut m: Vec<Vec<Poly>>) -> Option<(Vec<Poly>, Poly)> {
    let n = m.len();
    if m.iter().flatten().all(|p| p.as_constant().is_some()) {
        // Numbers only: modulo primes
        let rows: Vec<Vec<quod_num::Int>> = m.iter().map(|r| {
            let r: Vec<Rat> = r.iter().filter_map(Poly::as_constant).collect();
            let l = r.iter().fold(quod_num::Int::ONE, |l, x| l.lcm(x.den()));
            r.iter().map(|x| x.num() * &(&l / x.den())).collect()
        }).collect();
        let r = quod_poly::linear::reduced_whole(&rows)?;
        let p = |x: &quod_num::Int| Poly::constant(x.clone().into());
        return r.leads.iter().copied().eq(0..n).then(|| (r.rows.iter().map(|r| p(&r[n])).collect(), p(&r.over)));
    }
    let mut last = Poly::one();
    for k in 0..n {
        let r = (k..n).find(|r| !m[*r][k].is_zero())?;
        m.swap(k, r);
        let row = m[k].clone();
        for (i, line) in m.iter_mut().enumerate().filter(|x| x.0 != k) {
            // Most of the numbers are short, and then this is the greater part of the work.
            if !work::spend(200 * n as u64) {
                return None;
            }
            let f = line[k].clone();
            for j in 0..=n {
                if j == k || j < k && j != i {
                    continue;
                }
                let v = row[k].try_mul(&line[j])?.sub(&f.try_mul(&row[j])?);
                line[j] = v.try_div(&last)?;
            }
            line[k] = Poly::zero();
        }
        last = row[k].clone();
    }
    Some((m.into_iter().map(|mut r| r.pop().unwrap()).collect(), last))
}

// ---------- coefficients ----------
/// The terms of `e` by the power of `x` in them.
fn by_power(cx: &mut Cx, e: &Expr, x: &Expr) -> Result<Vec<(Expr, Expr)>, Stop> {
    let e = expand(cx, e)?;
    let mut by: Vec<(Expr, Vec<Expr>)> = vec![];
    for t in e.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(&e)) {
        cx.spend(8 + by.len() as u64)?;
        let f = t.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(t));
        let mut k = Expr::from(0);
        let mut rest = vec![];
        for y in f {
            let (b, n) = y.base_exp();
            if *y == *x { k = Expr::from(1) } else if b == *x { k = n } else { rest.push(y.clone()) }
        }
        let r = if rest.len() == 1 { rest.remove(0) } else { times(cx, &rest)? };
        match by.iter_mut().find(|b| b.0 == k) {
            Some(b) => b.1.push(r),
            None => by.push((k, vec![r])),
        }
    }
    let mut out = vec![];
    for (k, v) in by {
        out.push((k, plus(cx, &v)?));
    }
    Ok(out)
}
pub(super) fn collect(cx: &mut Cx, e: &Expr, xs: &[Expr], f: Option<&Expr>) -> Result<Expr, Stop> {
    let Some((x, more)) = xs.split_first() else {
        return match f {
            Some(f) => cx.value(&Expr::apply(f.clone(), vec![e.clone()])),
            None => Ok(e.clone()),
        };
    };
    let mut v = vec![];
    for (k, c) in by_power(cx, e, x)? {
        let c = collect(cx, &c, more, f)?;
        let p = raise(cx, x, &k)?;
        v.push(if k.is_int(0) { c } else { times(cx, &[c, p])? });
    }
    plus(cx, &v)
}
/// `Coefficient[e, form]` and `Coefficient[e, x, n]`.
pub(super) fn coefficient(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut e, form) = (a[0].clone(), &a[1]);
    let n = a.get(2).cloned().unwrap_or_else(|| Expr::from(1));
    let parts: Vec<(Expr, Expr)> = form.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(form)).iter().map(|t| t.base_exp()).collect();
    if parts.iter().any(|p| C::of(&p.0).is_some()) {
        return cx.refuse(Kind::Input, format!("{form} has a number in it, so it is not clear what its coefficient is"));
    }
    for (b, k) in parts {
        let k = times(cx, &[k, n.clone()])?;
        let by = by_power(cx, &e, &b)?;
        e = by.into_iter().find(|p| p.0 == k).map_or_else(|| Expr::from(0), |p| p.1);
    }
    Ok(Out::Done(e))
}
/// Is one of these not 0? Where nobody knows, the answer that rests on it says so.
fn stays(cx: &mut Cx, cs: &[&Expr]) -> Result<bool, Stop> {
    let known = |c: &Expr| C::of(c).map(|c| !c.is_zero());
    if cs.iter().any(|c| known(c) == Some(true)) {
        return Ok(true);
    }
    let mut v: Vec<Expr> = cs.iter().filter(|c| known(c).is_none()).map(|c| Expr::fn2(sym::UNEQUAL, (*c).clone(), Expr::from(0))).collect();
    let all = match v.len() {
        0 => return Ok(false),
        1 => v.remove(0),
        _ => Expr::of(sym::OR, v),
    };
    match cx.decide(&all) {
        Some(yes) => Ok(yes),
        None => cx.need(all).map(|_| true),
    }
}
/// `CoefficientList[e, {x, ...}]`. How long the lists are says what the degrees are.
pub(super) fn coefficient_list(cx: &mut Cx, e: &Expr, xs: &[Expr]) -> Result<Expr, Stop> {
    let v = coefficients(cx, e, xs)?;
    // The coefficients at the end of the lists for each variable must not all be 0.
    let mut ends: Vec<Vec<Expr>> = vec![vec![]; xs.len()];
    let mut todo = vec![(v.clone(), vec![])];
    while let Some((e, last)) = todo.pop() {
        cx.spend(4)?;
        if last.len() < xs.len() {
            let n = e.len();
            todo.extend((0..n).map(|k| (e.at(k).unwrap(), last.iter().copied().chain([k + 1 == n]).collect::<Vec<bool>>())));
            continue;
        }
        ends.iter_mut().zip(last).filter(|x| x.1).for_each(|(v, _)| v.push(e.clone()));
    }
    for c in ends.iter().filter(|c| !c.is_empty()) {
        if !stays(cx, &c.iter().collect::<Vec<_>>())? {
            return cx.refuse(Kind::Unsupported, "A coefficient at the end is 0, though it is not written as 0. Simplify the polynomial first");
        }
    }
    Ok(v)
}
fn coefficients(cx: &mut Cx, e: &Expr, xs: &[Expr]) -> Result<Expr, Stop> {
    let Some((x, more)) = xs.split_first() else { return Ok(e.clone()) };
    let by = polynomial(cx, e, x)?;
    // For several variables all lists are as long as the longest.
    let mut out = vec![];
    for c in by {
        out.push(coefficients(cx, &c, more)?);
    }
    if !more.is_empty() {
        let depth = more.len();
        out = pad(out, depth);
    }
    Ok(Expr::list(out))
}
fn pad(v: Vec<Expr>, depth: usize) -> Vec<Expr> {
    let fill = |d: usize, n: usize| (0..n).map(|_| (1..d).fold(Expr::from(0), |e, _| Expr::list(vec![e]))).collect::<Vec<_>>();
    let n = v.iter().map(|x| x.len()).max().unwrap_or(0);
    v.into_iter().map(|x| {
        let mut y: Vec<Expr> = (0..x.len()).filter_map(|k| x.at(k)).collect();
        y.extend(fill(depth, n - y.len()));
        Expr::list(if depth > 1 { pad(y, depth - 1) } else { y })
    }).collect()
}
/// The coefficients of a polynomial in `x`, from that of `x^0` on.
pub(super) fn polynomial(cx: &mut Cx, e: &Expr, x: &Expr) -> Result<Vec<Expr>, Stop> {
    let mut v: Vec<Expr> = vec![];
    if e.is_int(0) {
        return Ok(v);
    }
    for (k, c) in by_power(cx, e, x)? {
        let Some(k) = k.as_i64().filter(|k| (0..1_000_000).contains(k) && !c.contains(x)) else {
            return cx.refuse(Kind::Input, format!("{} is not a polynomial in {x}", e.text(60).0));
        };
        cx.spend(k as u64)?;
        v.resize(v.len().max(k as usize + 1), Expr::from(0));
        v[k as usize] = c;
    }
    Ok(v)
}
pub(super) fn exponent(cx: &mut Cx, a: &[Expr]) -> R {
    let (e, x) = (&a[0], &a[1]);
    let mut by = by_power(cx, e, x)?;
    let h = a.get(2).cloned().unwrap_or_else(|| Expr::symbol(sym::MAX));
    // Of numbers only the greatest or the least matters, and with it that this power is there.
    let up = h.is(sym::MAX);
    if (up || h.is(sym::MIN)) && by.iter().all(|p| p.0.as_rat().is_some()) {
        by.sort_by(|p, q| p.0.as_rat().cmp(&q.0.as_rat()));
        if up {
            by.reverse();
        }
        for (k, c) in &by {
            if stays(cx, &[c])? {
                return Ok(Out::Done(k.clone()));
            }
        }
        by.clear();
    }
    let mut v = vec![];
    for (k, c) in by {
        if stays(cx, &[&c])? {
            v.push(k);
        }
    }
    if v.is_empty() {
        return Ok(Out::Done(Expr::fn2(sym::TIMES, Expr::from(-1), Expr::symbol(sym::INFINITY))));
    }
    Ok(Out::Eval(Expr::apply(h, v)))
}
pub(super) fn is_polynomial(cx: &mut Cx, e: &Expr, xs: &[Expr]) -> Result<bool, Stop> {
    cx.spend(4)?;
    if !xs.iter().any(|x| e.contains(x)) || xs.contains(e) {
        return Ok(true);
    }
    Ok(match (e.head_sym(), e.args()) {
        (Some(sym::PLUS | sym::TIMES), a) if e.depth() < DEEPEST => {
            for x in a {
                if !is_polynomial(cx, x, xs)? {
                    return Ok(false);
                }
            }
            true
        }
        (Some(sym::POWER), [b, n]) => n.as_int().is_some_and(|n| !n.is_neg()) && is_polynomial(cx, b, xs)?,
        _ => false,
    })
}
/// What a formula is a quotient of polynomials in.
pub(super) fn variables(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    let mut v: Vec<Expr> = vec![];
    let mut todo = vec![e.clone()];
    while let Some(e) = todo.pop() {
        cx.spend(4 + v.len() as u64)?;
        match (e.head_sym(), e.args()) {
            (Some(sym::PLUS | sym::TIMES | sym::LIST), _) => todo.extend((0..e.len()).filter_map(|k| e.at(k))),
            (Some(sym::POWER), [b, n]) if n.as_rat().is_some() => todo.push(b.clone()),
            _ if C::of(&e).is_none() && !e.as_sym().is_some_and(quod_expr::is_constant_sym) && !v.contains(&e) => v.push(e),
            _ => {}
        }
    }
    v.sort_by(quod_expr::cmp);
    Ok(Expr::list(v))
}

// ---------- division ----------
fn several(cx: &mut Cx, a: &[Expr]) -> P<(Kernels, Vec<Poly>)> {
    let mut k = Kernels::default();
    for e in a {
        if !k.see(cx, e)? {
            return Ok(None);
        }
    }
    let mut v = vec![];
    for e in a {
        match k.fraction(e) {
            Some((n, d)) if d.as_constant().is_some() => v.push(n.scale(&d.as_constant().unwrap().recip())),
            _ => {
                cx.spend(0)?;
                return cx.refuse(Kind::Input, format!("{} is not a polynomial", e.text(60).0));
            }
        }
    }
    Ok(Some((k, v)))
}
/// The greatest common divisor of polynomials in all their names is that of polynomials in `x` as long as no value of a
/// name that only one of them has, a parameter, gives them another root in common. Roots and logarithms of numbers count as
/// names there, and they do have one value: `false` if with it there is more in common.
fn generic(cx: &mut Cx, k: &Kernels, p: &Poly, q: &Poly, g: &Poly) -> Result<bool, Stop> {
    if p.is_zero() || q.is_zero() {
        return Ok(true);
    }
    let number = |x: usize| nameless(&k.of[x].0) && nameless(&k.of[x].1);
    if (0..k.of.len()).all(|x| (p.degree(x) > 0) == (q.degree(x) > 0) && !(number(x) && p.degree(x) > 0)) {
        return Ok(true);
    }
    let (p, q) = (cx.afford(p.try_div(g))?, cx.afford(q.try_div(g))?);
    for x in (0..k.of.len()).filter(|x| p.degree(*x) > 0 && q.degree(*x) > 0 && !number(*x)) {
        let name = k.of[x].0.clone();
        if k.only(&name) != Some(x) {
            continue;
        }
        let (a, b) = (k.write(cx, &p)?, k.write(cx, &q)?);
        // A large one is only named.
        let small = p.degree(x) + q.degree(x) <= 12 && p.len() * q.len() <= 64;
        let r = if small { resultant(cx, &a, &b, &name)? } else { None };
        if r.as_ref().is_some_and(|r| r.is_int(0)) {
            return Ok(false);
        }
        cx.need(Expr::fn2(sym::UNEQUAL, r.unwrap_or_else(|| Expr::call("Resultant", vec![a, b, name])), Expr::from(0)))?;
    }
    Ok(true)
}
/// The greatest common divisor of polynomials in `x` whose coefficients are numbers, by dividing with a remainder again and
/// again. Sums that are 0 are known to be, or the division asks for it.
fn euclid(cx: &mut Cx, p: &Expr, q: &Expr, x: &Expr) -> Result<Expr, Stop> {
    let (mut p, mut q) = (p.clone(), q.clone());
    while q.contains(x) {
        let r = divide(cx, &p, &q, x)?.1;
        (p, q) = (q, r);
    }
    if !q.is_int(0) {
        return Ok(Expr::from(1));
    }
    let lead = polynomial(cx, &p, x)?.pop().expect("p has x in it");
    Ok(divide(cx, &p, &lead, x)?.0)
}
pub(super) fn gcd(cx: &mut Cx, a: &[Expr], lcm: bool) -> R {
    let Some((k, v)) = several(cx, a)? else { return Ok(Out::Same) };
    let mut r: Option<Poly> = None;
    for p in v {
        // Whole numbers count here: the greatest common divisor of 4 x and 6 x is 2 x.
        let c = p.content();
        r = Some(match r {
            None => p,
            Some(q) => {
                let g = cx.afford(q.try_gcd(&p))?;
                if !generic(cx, &k, &q, &p, &g)? {
                    let [x] = &Expr::list(a.to_vec()).variables()[..] else {
                        return cx.refuse(Kind::Unsupported, "Some numbers here are equal though they are written differently. Simplify the polynomials first");
                    };
                    let mut g = a[0].clone();
                    for e in &a[1..] {
                        g = euclid(cx, &g, e, x)?;
                    }
                    if !lcm {
                        return Ok(Out::Done(g));
                    }
                    let [p, q] = a else { return cx.refuse(Kind::Unsupported, "Take the polynomials two at a time here") };
                    let rest = divide(cx, p, &g, x)?.0;
                    return Ok(Out::Done(times(cx, &[rest, q.clone()])?));
                }
                let d = q.content();
                let (n, m) = (Rat::new(c.num().gcd(d.num()), c.den().lcm(d.den())), Rat::new(c.num().lcm(d.num()), c.den().gcd(d.den())));
                if !lcm {
                    g.scale(&n)
                } else if q.is_zero() || p.is_zero() {
                    Poly::zero()
                } else {
                    let l = cx.afford(cx.afford(q.try_div(&g))?.try_mul(&p))?;
                    let e = l.content();
                    l.scale(&(&m / &e))
                }
            }
        });
    }
    let Some(p) = r else { return Ok(Out::Done(Expr::from(lcm as i64))) };
    if a.len() == 1 {
        return Ok(Out::Done(a[0].clone()));
    }
    if lcm {
        let v = factored(cx, &k, &p)?;
        return Ok(Out::Done(times(cx, &v)?));
    }
    Ok(Out::Done(k.write(cx, &p)?))
}
/// Quotient and remainder of polynomials in `x`; the coefficients may be any formulas without `x`.
pub(super) fn divide(cx: &mut Cx, p: &Expr, q: &Expr, x: &Expr) -> Result<(Expr, Expr), Stop> {
    let (mut r, d) = (polynomial(cx, p, x)?, polynomial(cx, q, x)?);
    if d.last().is_none_or(|c| c.is_int(0)) {
        return cx.refuse(Kind::Undefined, "There is no division by 0");
    }
    let lead = d.last().unwrap();
    if C::of(lead).is_none() {
        cx.need(Expr::fn2(sym::UNEQUAL, lead.clone(), Expr::from(0)))?;
    }
    let inv = raise(cx, lead, &Expr::from(-1))?;
    let mut out = vec![];
    while r.len() >= d.len() {
        let c = times(cx, &[r.pop().unwrap(), inv.clone()])?;
        let c = if c.is_atom() { c } else { together(cx, &c)? };
        let at = r.len() + 1 - d.len();
        for (j, y) in d[..d.len() - 1].iter().enumerate() {
            let t = times(cx, &[Expr::from(-1), c.clone(), y.clone()])?;
            let s = plus(cx, &[r[at + j].clone(), t])?;
            r[at + j] = if s.is_atom() { s } else { together(cx, &s)? };
        }
        out.push(c);
    }
    out.reverse();
    let write = |cx: &mut Cx, v: Vec<Expr>| {
        let mut s = vec![];
        for (k, c) in v.into_iter().enumerate() {
            let p = raise(cx, x, &Expr::from(k as i64))?;
            s.push(if k == 0 { c } else { times(cx, &[c, p])? });
        }
        plus(cx, &s)
    };
    Ok((write(cx, out)?, write(cx, r)?))
}
/// Coefficients reduced by a whole number, or the remainder by a polynomial.
pub(super) fn reduce(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(m) = a[1].as_int().filter(|m| !m.is_zero()) {
        let mut g = Gens::default();
        let Some(p) = convert::to_poly(&a[0], &mut g) else { return Ok(Out::Same) };
        let mut k = Kernels::default();
        k.of = g.all().iter().map(|x| (x.clone(), Expr::from(1), Int::ONE)).collect();
        let m = m.abs();
        let mut q = Poly::zero();
        for (t, c) in p.terms() {
            let d = c.den().div_floor(&m).1;
            let (g, inv, _) = d.xgcd(&m);
            if !g.is_one() {
                return cx.refuse(Kind::Undefined, format!("{} has no inverse modulo {m}", c.den()));
            }
            q = q.plus(Poly::term(t.clone(), Rat::from((c.num() * &inv).div_floor(&m).1)));
        }
        return Ok(Out::Done(k.write(cx, &q)?));
    }
    let v = variables(cx, &a[1])?;
    let Some(x) = v.args().first().filter(|_| v.len() == 1) else { return Ok(Out::Same) };
    Ok(Out::Done(divide(cx, &a[0], &a[1], x)?.1))
}
/// The resultant in `x`, by the determinant of Sylvester's matrix.
pub(super) fn resultant(cx: &mut Cx, p: &Expr, q: &Expr, x: &Expr) -> P<Expr> {
    let Some((k, v)) = several(cx, &[p.clone(), q.clone(), x.clone()])? else { return Ok(None) };
    let Some(i) = k.only(x) else { return cx.refuse(Kind::Input, format!("These are not polynomials in {x}")) };
    let (a, b) = (v[0].coeffs(i), v[1].coeffs(i));
    let (m, n) = (a.len() - 1, b.len() - 1);
    if v[0].is_zero() || v[1].is_zero() {
        return Ok(Some(Expr::from(0)));
    }
    if m + n > 60 {
        return cx.refuse(Kind::Budget, "The degrees are too high for this resultant");
    }
    let mut rows: Vec<Vec<Poly>> = vec![];
    for (c, d, times) in [(&a, m, n), (&b, n, m)] {
        for s in 0..times {
            let mut r = vec![Poly::zero(); m + n];
            for j in 0..=d {
                r[s + j] = c[d - j].clone();
            }
            rows.push(r);
        }
    }
    let r = determinant(rows);
    cx.spend(0)?;
    match r {
        Some(d) => Ok(Some(k.write(cx, &d)?)),
        None => Ok(None),
    }
}
fn determinant(mut m: Vec<Vec<Poly>>) -> Option<Poly> {
    let n = m.len();
    let (mut last, mut minus) = (Poly::one(), false);
    for k in 0..n {
        let Some(r) = (k..n).find(|r| !m[*r][k].is_zero()) else { return Some(Poly::zero()) };
        if r != k {
            m.swap(k, r);
            minus = !minus;
        }
        let row = m[k].clone();
        for line in m.iter_mut().skip(k + 1) {
            for j in k + 1..n {
                let v = row[k].try_mul(&line[j])?.sub(&line[k].try_mul(&row[j])?);
                line[j] = v.try_div(&last)?;
            }
        }
        last = row[k].clone();
    }
    Some(if minus { last.neg() } else { last })
}
pub(super) fn discriminant(cx: &mut Cx, p: &Expr, x: &Expr) -> P<Expr> {
    let c = polynomial(cx, p, x)?;
    let n = c.len() as i64 - 1;
    if n < 1 {
        return cx.refuse(Kind::Input, format!("{} does not have a degree of 1 or more in {x}", p.text(60).0));
    }
    let mut d = vec![];
    for (k, c) in c.iter().enumerate().skip(1) {
        let x = raise(cx, x, &Expr::from(k as i64 - 1))?;
        d.push(times(cx, &[Expr::from(k as i64), c.clone(), x])?);
    }
    let d = plus(cx, &d)?;
    if n == 1 {
        return Ok(Some(Expr::from(1)));
    }
    let Some(r) = resultant(cx, p, &d, x)? else { return Ok(None) };
    // (-1)^(n (n - 1)/2) Res(p, p')/lead
    let inv = raise(cx, c.last().unwrap(), &Expr::from(-1))?;
    let v = times(cx, &[Expr::from(if n * (n - 1) / 2 % 2 == 0 { 1 } else { -1 }), r, inv])?;
    let mut bare = Cx::bare();
    let v = cancel(&mut bare, &v)?;
    Ok(Some(expand(cx, &v)?))
}

// ---------- in some of the names, and in symmetric ones ----------
/// Multiplies out what has `x` in it and leaves the rest as it is.
pub(super) fn expand_in(cx: &mut Cx, e: &Expr, x: &Expr) -> Result<Expr, Stop> {
    let has = |t: &Expr| list_of(x).iter().any(|x| t.contains(x));
    // Each part without x stands as one name while the rest is multiplied out
    let mut kept: Vec<Expr> = vec![];
    fn hide(e: &Expr, has: &dyn Fn(&Expr) -> bool, kept: &mut Vec<Expr>) -> Expr {
        if e.is_atom() || !has(e) && !matches!(e.head_sym(), Some(sym::PLUS | sym::TIMES | sym::POWER)) {
            return e.clone();
        }
        if !has(e) {
            let k = kept.iter().position(|k| k == e).unwrap_or_else(|| {
                kept.push(e.clone());
                kept.len() - 1
            });
            return Expr::call("Kept$", vec![Expr::from(k as i64)]);
        }
        match e.head_sym() {
            Some(sym::PLUS | sym::TIMES | sym::POWER) => {
                let v = e.args().to_vec();
                // Factors without x belong together, and so do terms
                let (with, free): (Vec<Expr>, Vec<Expr>) = if e.head_sym() == Some(sym::POWER) { (v, vec![]) } else { v.into_iter().partition(|t| has(t)) };
                let mut out: Vec<Expr> = with.iter().map(|t| hide(t, has, kept)).collect();
                if e.head_sym() == Some(sym::TIMES) {
                    out.extend(free.iter().map(|t| hide(t, &|_| false, kept)));
                } else {
                    out.extend(free);
                }
                e.with_args(out)
            }
            _ => e.clone(),
        }
    }
    cx.spend(8 * e.size())?;
    let h = hide(e, &has, &mut kept);
    let v = expand(cx, &h)?;
    let back = |t: &Expr| kept.get(usize::try_from(t.args_of("Kept$")?.first()?.as_i64()?).ok()?).cloned();
    cx.value(&v.rebuild_with(&back, &mut |e| e))
}
fn list_of(e: &Expr) -> &[Expr] {
    e.args_if(sym::LIST).unwrap_or(std::slice::from_ref(e))
}
/// Gauss: the leading term of a symmetric polynomial, in the order of the names, has falling exponents, and one product of the
/// elementary ones has the same.
pub(super) fn symmetric(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(names) = a[1].args_if(sym::LIST).filter(|v| !v.is_empty()) else { return Ok(Out::Same) };
    let n = names.len();
    if (0..n).any(|k| names[k].as_sym().is_none() || names[..k].contains(&names[k])) {
        return cx.refuse(Kind::Input, "SymmetricReduction needs a list of different names");
    }
    let to: Vec<Expr> = match a.get(2) {
        None => (1..=n).map(|k| cx.value(&Expr::call("SymmetricPolynomial", vec![Expr::from(k as i64), a[1].clone()]))).collect::<Result<_, _>>()?,
        Some(v) => v.args_if(sym::LIST).unwrap_or(&[]).to_vec(),
    };
    if to.len() != n {
        return cx.refuse(Kind::Input, format!("There are {n} elementary symmetric polynomials of {n} names, and {} were named", to.len()));
    }
    let Some((mut k, v)) = several(cx, &[names, std::slice::from_ref(&a[0])].concat())? else { return Ok(Out::Same) };
    let _ = &mut k;
    // The names are the first variables, because they were seen first
    let mut f = v[n].clone();
    let elementary: Vec<Poly> = (1..=n).map(|k| {
        let mut p = Poly::zero();
        for m in 0u32..1 << n.min(16) {
            if m.count_ones() as usize == k {
                p = p.plus(Poly::term((0..n).map(|i| m >> i & 1).collect(), Rat::one()));
            }
        }
        p
    }).collect();
    if n > 12 {
        return cx.refuse(Kind::Budget, "SymmetricReduction takes up to 12 names here");
    }
    let (mut out, mut rest) = (vec![], Poly::zero());
    while let Some((m, c)) = f.lead().map(|(m, c)| (m.clone(), c.clone())) {
        cx.spend(16 * f.len() as u64 + 16)?;
        let e = |i: usize| m.get(i).copied().unwrap_or(0);
        let free = Poly::term((0..m.len()).map(|i| if i < n { 0 } else { m[i] }).collect(), c.clone());
        if (1..n).all(|i| e(i) <= e(i - 1)) {
            let mut p = free.clone();
            let mut t = vec![k.write(cx, &free)?];
            for i in 0..n {
                let d = e(i) - if i + 1 < n { e(i + 1) } else { 0 };
                p = cx.afford(p.try_mul(&cx.afford(convert::pow(&elementary[i], d))?))?;
                t.push(raise(cx, &to[i], &Expr::from(d as i64))?);
            }
            f = f.sub(&p);
            out.push(times(cx, &t)?);
        } else {
            let t = Poly::term(m, c);
            f = f.sub(&t);
            rest = rest.plus(t);
        }
    }
    let r = k.write(cx, &rest)?;
    Ok(Out::Done(Expr::list(vec![plus(cx, &out)?, r])))
}
/// The factors with the same exponent together.
pub(super) fn square_free(cx: &mut Cx, e: &Expr, list: bool) -> R {
    let Some((k, v)) = several(cx, std::slice::from_ref(e))? else { return Ok(Out::Same) };
    if v[0].is_zero() {
        return Ok(Out::Done(if list { Expr::list(vec![Expr::list(vec![0.into(), 1.into()])]) } else { 0.into() }));
    }
    let (c, fs, full) = factors(cx, &v[0]);
    cx.spend(0)?;
    if !full {
        cx.note("Some of the factors may have squares in them that were not found");
    }
    let mut by: std::collections::BTreeMap<u32, Poly> = Default::default();
    for (f, n) in fs {
        let p = by.remove(&n).unwrap_or_else(Poly::one);
        by.insert(n, cx.afford(p.try_mul(&f))?);
    }
    let mut out = vec![(Expr::rat(c), 1)];
    for (n, p) in by {
        out.push((k.write(cx, &p)?, n as i64));
    }
    if list {
        return Ok(Out::Done(Expr::list(out.into_iter().map(|(p, n)| Expr::list(vec![p, n.into()])).collect())));
    }
    let v = out.into_iter().map(|(p, n)| raise(cx, &p, &n.into())).collect::<Result<Vec<_>, _>>()?;
    Ok(Out::Done(times(cx, &v)?))
}
/// Euclid's algorithm with both factors: `s p + t q == g`, and `g` begins with 1.
pub(super) fn extended(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q, x] = a else { return Ok(Out::Same) };
    let (p, q) = (expand(cx, p)?, expand(cx, q)?);
    if p.is_int(0) && q.is_int(0) {
        return Ok(Out::Done(Expr::list(vec![0.into(), Expr::list(vec![0.into(), 0.into()])])));
    }
    let (mut r, mut s, mut t) = ([p, q], [Expr::from(1), Expr::from(0)], [Expr::from(0), Expr::from(1)]);
    while !r[1].is_int(0) {
        let (d, m) = divide(cx, &r[0], &r[1], x)?;
        let next = |cx: &mut Cx, v: &[Expr; 2]| {
            let e = times(cx, &[Expr::from(-1), d.clone(), v[1].clone()])?;
            let e = plus(cx, &[v[0].clone(), e])?;
            expand_together(cx, &e)
        };
        let (s2, t2) = (next(cx, &s)?, next(cx, &t)?);
        // The remainder may be 0 without showing it
        let m = expand_together(cx, &m)?;
        s = [s[1].clone(), s2];
        t = [t[1].clone(), t2];
        r = [r[1].clone(), m];
    }
    let lead = polynomial(cx, &r[0], x)?.pop().unwrap_or_else(|| r[0].clone());
    let inv = raise(cx, &lead, &Expr::from(-1))?;
    let unit = |cx: &mut Cx, e: &Expr| {
        let e = times(cx, &[inv.clone(), e.clone()])?;
        expand_together(cx, &e)
    };
    Ok(Out::Done(Expr::list(vec![unit(cx, &r[0])?, Expr::list(vec![unit(cx, &s[0])?, unit(cx, &t[0])?])])))
}
fn expand_together(cx: &mut Cx, e: &Expr) -> Result<Expr, Stop> {
    let e = together(cx, e)?;
    expand(cx, &e)
}
