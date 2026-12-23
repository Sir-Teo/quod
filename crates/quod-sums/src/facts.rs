//! Where an answer holds: conditions read as facts, missing ones found from denominators,
//! and conditions carried across an outer sum.
use crate::hyper::{Term, K};
use crate::num;
use crate::prove::pieces;
use crate::rf::{Ctx, RF};
use crate::util::{self, n as int, neg, sub};
use quod_expr::{Expr, Node};
use quod_num::Rat;
use quod_poly::{factor, Poly};

/// Conditions as linear facts. Everything that is not a symbol counts as an opaque quantity.
#[derive(Default)]
pub struct Facts {
    ctx: Ctx,
    whole: Vec<Expr>,
    /// (g, strict): g > 0 or g >= 0
    ge: Vec<(Poly, bool)>,
    ne: Vec<Poly>,
    /// not whole
    broken: Vec<Poly>,
    /// at least one of each list holds
    either: Vec<Vec<Expr>>,
    all: Vec<Expr>,
}
fn linear(p: &Poly) -> bool {
    p.terms().all(|(m, _)| m.iter().sum::<u32>() <= 1)
}
fn rat(p: &Poly) -> Rat {
    p.as_constant().unwrap_or(Rat::zero())
}
impl Facts {
    pub fn new(conds: &[Expr]) -> Facts {
        let mut f = Facts::default();
        conds.iter().for_each(|c| f.learn(c));
        f
    }
    fn poly(&mut self, e: &Expr) -> Option<Poly> {
        Some(self.ctx.read(&util::tidy(e), &[])?.n)
    }
    fn gap(&mut self, a: &Expr, b: &Expr, strict: bool) {
        // a > b with |a| or |b| inside gives two facts
        if let Some([x]) = b.args_of("Abs") {
            self.gap(a, x, strict);
            return self.gap(a, &neg(x), strict);
        }
        // c |x| < a with numbers a and c > 0
        let fs = b.args_of("Times").unwrap_or(&[]);
        if let Some(x) = fs.iter().find(|x| x.args_of("Abs").is_some()) {
            let c = util::product(fs.iter().filter(|y| *y != x).cloned().collect());
            let bound = num::eval(a, &[]).zip(num::eval(&c, &[])).filter(|(a, c)| a.1 == 0.0 && c.1 == 0.0 && c.0 > 0.0);
            if let Some(r) = bound.and_then(|(a, c)| Rat::from_f64(a.0 / c.0)) {
                return self.gap(&Expr::rat(r), x, strict);
            }
        }
        if let Some(r) = self.ctx.read(&util::tidy(&sub(a, b)), &[]).and_then(|r| r.poly().cloned()) {
            self.ge.push((r, strict));
        }
    }
    pub fn learn(&mut self, c: &Expr) {
        let a = c.args();
        self.all.push(c.clone());
        match (c.head_name(), a) {
            (Some("Or"), _) => self.either.push(a.to_vec()),
            (Some("NotElement"), [x, s]) if s.is_sym("Integers") => {
                if let Some(p) = self.poly(x) {
                    self.broken.push(p);
                }
            }
            (Some("And"), _) => a.iter().for_each(|x| self.learn(x)),
            (Some("Element"), [x, s]) if s.is_sym("Integers") => {
                let (c, y) = util::coeff(x);
                self.whole.push(if c.abs().is_one() { y } else { x.clone() });
            }
            (Some(h @ ("Less" | "LessEqual" | "Greater" | "GreaterEqual")), _) => a.windows(2).for_each(|w| {
                let (big, small) = if h.starts_with('L') { (&w[1], &w[0]) } else { (&w[0], &w[1]) };
                self.gap(big, small, !h.ends_with('l'));
            }),
            (Some("Unequal"), [x, y]) => {
                if let Some(p) = self.poly(&sub(x, y)) {
                    self.ne.push(p.primitive().1);
                }
            }
            _ => {}
        }
    }
    fn is_whole(&self, v: usize) -> bool {
        self.whole.contains(&self.ctx.vars[v])
    }
    /// All variables whole with whole coefficients (the constant aside).
    fn whole_steps(&self, p: &Poly) -> bool {
        linear(p) && p.terms().all(|(m, c)| m.iter().position(|e| *e > 0).is_none_or(|v| self.is_whole(v) && c.is_int()))
    }
    fn constant(p: &Poly) -> Rat {
        p.terms().find(|t| t.0.iter().all(|e| *e == 0)).map_or(Rat::zero(), |t| t.1.clone())
    }
    /// Is q > 0 (or q >= 0) a consequence, by adding multiples of known inequalities?
    fn positive(&self, q: &Poly, strict: bool, depth: usize) -> bool {
        if let Some(c) = q.as_constant() {
            return c > Rat::zero() || !strict && c.is_zero();
        }
        if depth == 0 || !linear(q) {
            return false;
        }
        let (m, c) = q.terms().find(|t| t.0.iter().any(|e| *e > 0)).map(|(m, c)| (m.clone(), c.clone())).unwrap();
        self.ge.iter().any(|(g, s)| {
            linear(g) && g.terms().find(|t| *t.0 == m).is_some_and(|t| {
                let l = &c / t.1;
                l > Rat::zero() && self.positive(&q.sub(&g.scale(&l)), strict && !s, depth - 1)
            })
        })
    }
    fn above(&self, a: &Poly, b: &Poly, strict: bool) -> bool {
        self.positive(&a.sub(b), strict, 4)
    }
    /// Is p! finite: p > -1, or p never a whole number?
    fn finite_factorial(&self, p: &Poly) -> bool {
        let low = Poly::one().neg();
        let whole = |q: &Poly| self.whole_steps(q) && Facts::constant(q).is_int();
        if self.above(p, &low, true) || self.whole_steps(p) && !Facts::constant(p).is_int() || self.broken.iter().any(|b| whole(&p.sub(b)) || whole(&p.add(b))) {
            return true;
        }
        let q = self.expr(p);
        self.either.iter().any(|alt| {
            alt.iter().all(|a| {
                let mut f = Facts::new(&self.all.iter().filter(|c| c.head_name() != Some("Or")).chain([a]).cloned().collect::<Vec<_>>());
                f.poly(&q).is_some_and(|q| f.finite_factorial(&q))
            })
        })
    }
    /// Can q never be zero under these facts (for real parameters)?
    fn nonzero(&self, q: &Poly) -> bool {
        self.never_zero(q, true)
    }
    fn never_zero(&self, q: &Poly, deep: bool) -> bool {
        if let Some(c) = q.as_constant() {
            return !c.is_zero();
        }
        let p = q.primitive().1;
        if self.ne.iter().any(|x| *x == p || *x == p.neg()) || self.positive(&p, true, 4) || self.positive(&p.neg(), true, 4) {
            return true;
        }
        let apart = |g: &Poly| {
            // p = m g + whole multiple of m
            let Some((m, c)) = g.lead() else { return false };
            p.terms().find(|t| t.0 == m).is_some_and(|t| {
                let l = t.1 / c;
                p.sub(&g.scale(&l)).as_constant().is_some_and(|r| (&r / &l).is_int())
            })
        };
        if self.broken.iter().any(apart) {
            return true;
        }
        if deep && !self.either.is_empty() {
            let q = self.expr(&p);
            if self.either.iter().any(|alt| {
                alt.iter().all(|a| {
                    let mut f = Facts::new(&self.all.iter().filter(|c| c.head_name() != Some("Or")).chain([a]).cloned().collect::<Vec<_>>());
                    f.poly(&q).is_some_and(|q| f.never_zero(&q, false))
                })
            }) {
                return true;
            }
        }
        if linear(&p) {
            return self.whole_steps(&p) && {
                let c = Facts::constant(&p);
                let g = p.terms().filter(|t| t.0.iter().any(|e| *e > 0)).fold(quod_num::Int::ZERO, |g, t| g.gcd(t.1.num()));
                !(&c / &Rat::from(g)).is_int()
            };
        }
        let vs: Vec<usize> = (0..p.nvars()).filter(|v| p.has_var(*v)).collect();
        if let [v] = vs[..] {
            // irreducible of degree 2 or more: no rational zeros
            if self.is_whole(v) {
                return true;
            }
            let c: Vec<f64> = p.coeffs(v).iter().map(|c| rat(c).to_f64()).collect();
            return num::roots(&c).iter().filter(|z| z.1.abs() < 1e-7).all(|z| {
                let near = |d: f64| Rat::from_f64(z.0 + d).map(Poly::constant);
                let x = Poly::var(v);
                near(-1e-9).is_some_and(|r| self.above(&x, &r, true)) || near(1e-9).is_some_and(|r| self.above(&r, &x, true))
            });
        }
        // 1 - 2 r Cos[x] + r^2 = |1 - r E^(I x)|^2 with |r| < 1
        if let [a, b] = vs[..] {
            let (r, c) = if self.ctx.vars[a].head_name() == Some("Cos") { (b, a) } else { (a, b) };
            let (x, y) = (Poly::var(r), Poly::var(c));
            let whole = x.mul(&x).add(&Poly::one()).sub(&x.mul(&y).scale(&Rat::from(2)));
            if self.ctx.vars[c].head_name() == Some("Cos") && (p == whole || p == whole.neg()) && self.above(&Poly::one(), &x, true) && self.above(&x, &Poly::one().neg(), true) {
                return true;
            }
        }
        // a sum of even powers and a positive constant
        let sg = p.terms().next().is_some_and(|t| t.1.is_neg());
        p.terms().all(|(m, c)| c.is_neg() == sg && m.iter().all(|e| e % 2 == 0)) && !Facts::constant(&p).is_zero()
    }
    fn expr(&self, p: &Poly) -> Expr {
        self.ctx.poly_expr(p)
    }
    /// q != 0, written as x != value where possible.
    fn unequal(&self, q: &Poly) -> Expr {
        let q = q.primitive().1;
        if q.len() <= 2 && linear(&q) {
            let v = (0..q.nvars()).find(|v| q.has_var(*v)).unwrap();
            let c = q.coeffs(v);
            return Expr::call("Unequal", vec![self.ctx.vars[v].clone(), self.ctx.expr(&RF::new(c[0].neg(), c[1].clone()))]);
        }
        Expr::call("Unequal", vec![self.expr(&q), int(0)])
    }
    /// Conditions that keep `b` away from 0, beyond what is known.
    fn keep_nonzero(&mut self, b: &Expr, out: &mut Vec<Expr>) {
        let raw = |b: &Expr| Expr::call("Unequal", vec![b.clone(), int(0)]);
        let Some(p) = self.poly(b) else {
            // complex numbers inside
            let c = raw(b);
            if !b.is_sym("I") && !out.contains(&c) {
                out.push(c);
            }
            return;
        };
        for v in self.ctx.vars.clone() {
            // a square root is never negative
            if v.args_of("Power").is_some_and(|a| a[1].as_rat() == Some(Rat::frac(1, 2))) {
                self.gap(&v, &int(0), false);
            }
        }
        for (q, _) in factor(&p).1 {
            if self.nonzero(&q) {
                continue;
            }
            // powers are zero only with their base
            if let Some(v) = (0..q.nvars()).find(|v| q == Poly::var(*v)) {
                let x = self.ctx.vars[v].clone();
                if let Some([b, e]) = x.args_of("Power") {
                    if b.as_rat().is_none_or(|r| r.is_zero()) && !b.is_sym("E") && !b.variables().is_empty() && e.as_rat().is_none_or(|e| !e.is_neg()) {
                        self.keep_nonzero(&b.clone(), out);
                    }
                    continue;
                }
                if x.variables().is_empty() || matches!(x.head_name(), Some("Gamma" | "Factorial" | "Abs" | "Binomial" | "Pochhammer" | "Cosh")) {
                    continue;
                }
            }
            let c = self.unequal(&q);
            self.learn(&c);
            out.push(c);
        }
    }
}
/// Bases of negative powers. Named functions and unevaluated objects are left alone.
fn denominators(e: &Expr, out: &mut Vec<Expr>) {
    if matches!(e.head_name(), Some("Function" | "DifferenceRoot" | "RootSum" | "HypergeometricPFQ" | "Piecewise" | "List")) {
        return;
    }
    if let Some([b, x]) = e.args_of("Power") {
        if util::coeff(x).0.is_neg() && !b.variables().is_empty() && !out.contains(b) {
            out.push(b.clone());
        }
    }
    e.args().iter().for_each(|x| denominators(x, out));
}
/// Conditions of the form "this denominator is not 0" that `value` needs beyond `known`.
/// Denominators containing one of `skip` are left out.
pub fn missing(value: &Expr, known: &[Expr], skip: &[&Expr]) -> Vec<Expr> {
    let mut ds = vec![];
    denominators(value, &mut ds);
    let (mut f, mut out) = (Facts::new(known), vec![]);
    for b in ds.iter().filter(|b| !skip.iter().any(|s| b.contains(s))) {
        f.keep_nonzero(b, &mut out);
    }
    out
}
/// Conditions under which the factorials and the Gamma, digamma and zeta functions in the
/// numerators of `value` are finite. One in a denominator only makes its term 0.
pub fn factorials(value: &Expr, known: &[Expr]) -> Vec<Expr> {
    fn collect(e: &Expr, out: &mut Vec<Expr>) {
        match (e.head_name(), e.args()) {
            (Some("Plus" | "Times"), a) => a.iter().for_each(|x| collect(x, out)),
            (Some("Power"), [b, x]) if x.as_rat().is_some_and(|x| !x.is_neg()) => collect(b, out),
            (Some("Factorial"), [u]) if !out.contains(u) => out.push(u.clone()),
            (Some("HarmonicNumber"), [u, ..]) if !out.contains(u) => out.push(u.clone()),
            (Some("Gamma"), [u]) | (Some("PolyGamma" | "Zeta"), [_, u]) => {
                let u = util::tidy(&sub(u, &int(1)));
                if !out.contains(&u) {
                    out.push(u);
                }
            }
            _ => {}
        }
    }
    let (mut us, mut out) = (vec![], vec![]);
    collect(value, &mut us);
    let mut f = Facts::new(known);
    for u in us.iter().filter(|u| !u.variables().is_empty()) {
        // quotients of parameters are left to the conditions on the terms
        let Some(p) = f.ctx.read(u, &[]).and_then(|r| r.poly().cloned()) else { continue };
        if f.finite_factorial(&p) {
            continue;
        }
        let low = match p.terms().find(|t| t.0.iter().any(|e| *e > 0)) {
            // x <= 3 rather than 3 - x >= 0
            Some((m, c)) if linear(&p) && c.abs().is_one() && p.len() == 1 + !Facts::constant(&p).is_zero() as usize => {
                let at = -(&Facts::constant(&p) / c);
                util::call(if c.is_neg() { "LessEqual" } else { "GreaterEqual" }, &[&f.ctx.vars[m.iter().position(|e| *e > 0).unwrap()], &Expr::rat(at)])
            }
            _ => util::call("GreaterEqual", &[u, &int(0)]),
        };
        let c = if f.whole_steps(&p) { low } else {
            let whole = p.terms().filter(|(m, c)| c.is_int() && m.iter().position(|e| *e > 0).is_none_or(|v| f.is_whole(v))).fold(Poly::zero(), |s, (m, c)| s.add(&m.iter().enumerate().fold(Poly::constant(c.clone()), |t, (v, e)| t.mul(&Poly::var_pow(v, *e)))));
            let rest = p.sub(&whole);
            let rest = if rest.lead().is_some_and(|t| t.1.is_neg()) { rest.neg() } else { rest };
            Expr::call("Or", vec![low, Expr::call("NotElement", vec![f.expr(&rest), util::sym("Integers")])])
        };
        f.learn(&c);
        out.push(c);
    }
    out
}
/// Conditions under which every term of a sum over whole k from lo to hi is finite.
/// `Err` names a term that is infinite.
pub fn terms_exist(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, known: &[Expr]) -> Result<Vec<Expr>, String> {
    let mut ctx = Ctx::new(&[&util::sym("$n"), k]);
    let Ok(ts) = pieces(&mut ctx, f) else { return Ok(vec![]) };
    let endless = hi.is_sym("Infinity");
    let (mut facts, mut out) = (Facts::new(known), vec![]);
    let l = facts.poly(lo);
    let h = if endless { None } else { facts.poly(hi) };
    for q in ts.iter().flat_map(|t: &Term| t.rat.f.iter().filter(|x| x.1 < 0 && x.0.has_var(K)).map(|x| x.0.clone())) {
        let c = q.coeffs(K);
        let root = match &c[..] {
            [b, a] => ctx.expr(&RF::new(b.neg(), a.clone())),
            // c0 + c2 k^2 is zero at Sqrt[-c0/c2]
            [b, m, a] if m.is_zero() => {
                let r = RF::new(b.neg(), a.clone());
                let neg_def = r.n.terms().all(|(m, c)| c.is_neg() && m.iter().all(|e| e % 2 == 0)) && r.d.as_constant().is_some();
                if neg_def || r.constant().is_some() {
                    continue;
                }
                let e = util::sqrt(&ctx.expr(&r));
                let c = Expr::call("NotElement", vec![e, util::sym("Integers")]);
                if !out.contains(&c) {
                    out.push(c);
                }
                continue;
            }
            _ => continue,
        };
        if root.as_rat().is_some_and(|r| !r.is_int()) {
            continue;
        }
        let Some(r) = facts.ctx.read(&root, &[]) else { continue };
        if r.poly().is_none() {
            // a quotient of parameters: stated as it is
            let mut alt = vec![util::call("Less", &[&root, lo]), Expr::call("NotElement", vec![root.clone(), util::sym("Integers")])];
            if !endless {
                alt.insert(1, util::call("Greater", &[&root, hi]));
            }
            let c = Expr::call("Or", alt);
            if !out.contains(&c) {
                out.push(c);
            }
            continue;
        }
        if let (Some(r), Some(l)) = (r.poly(), &l) {
            if facts.above(l, r, true) || h.as_ref().is_some_and(|h| facts.above(r, h, true)) {
                continue;
            }
            let steps = facts.whole_steps(r);
            let c = Facts::constant(r);
            if steps && !c.is_int() {
                continue;
            }
            let inside = facts.above(r, l, false) && h.as_ref().map_or(endless, |h| facts.above(h, r, false));
            if steps && inside {
                return Err(format!("the term at {k} = {root} is infinite: its denominator is 0 there"));
            }
            let mut alt = vec![];
            if !inside {
                // written for the parameter itself: a > 0 rather than -a < 0
                let lone = r.len() <= 2 && linear(r);
                let var = r.terms().find(|t| t.0.iter().any(|e| *e > 0)).map(|(m, c)| (m.iter().position(|e| *e > 0).unwrap(), c.clone()));
                let side = |a: &Poly, b: &Poly| match &var {
                    // a > b
                    Some((v, c)) if lone && c.abs().is_one() => {
                        let x = Poly::var(*v);
                        let rest = r.sub(&x.scale(c));
                        let other = |e: &Poly| e.sub(&rest).scale(c);
                        if a == r { (x, other(b), !c.is_neg()) } else { (x, other(a), c.is_neg()) }
                    }
                    _ => (a.clone(), b.clone(), true),
                };
                let mut push = |a: &Poly, b: &Poly| {
                    let (x, y, up) = side(a, b);
                    alt.push(Expr::call(if up { "Greater" } else { "Less" }, vec![facts.expr(&x), facts.expr(&y)]));
                };
                push(l, r);
                if let Some(h) = &h {
                    push(r, h);
                }
            }
            if !steps {
                // whole constants and signs do not matter for being whole
                let free = r.sub(&Poly::constant(if c.is_int() { c } else { Rat::zero() }));
                let free = if free.lead().is_some_and(|t| t.1.is_neg()) { free.neg() } else { free };
                alt.push(Expr::call("NotElement", vec![facts.expr(&free), util::sym("Integers")]));
            }
            let c = if alt.len() == 1 { alt.pop().unwrap() } else { Expr::call("Or", alt) };
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    Ok(out)
}
/// Rewrite conditions on an inner sum so that they no longer mention the outer index j, which
/// takes whole values from lo to hi. `None` if one of them fails or cannot be settled.
pub fn discharge(conds: &[Expr], j: &Expr, lo: &Expr, hi: &Expr) -> Option<Vec<Expr>> {
    let endless = hi.is_sym("Infinity");
    let mut range = vec![Expr::call("Element", vec![j.clone(), util::sym("Integers")]), Expr::call("GreaterEqual", vec![j.clone(), lo.clone()])];
    if !endless {
        range.push(Expr::call("LessEqual", vec![j.clone(), hi.clone()]));
    }
    let mut out: Vec<Expr> = vec![];
    let mut todo: Vec<Expr> = conds.iter().rev().cloned().collect();
    while let Some(c) = todo.pop() {
        if !c.contains(j) {
            if !out.contains(&c) {
                out.push(c);
            }
            continue;
        }
        let a = c.args().to_vec();
        match (c.head_name()?, &a[..]) {
            ("And", _) => todo.extend(a),
            ("Element", [x, s]) if s.is_sym("Integers") => {
                // whole multiples of j drop out
                let rest = util::expand(&util::subst(x, j, &int(0)));
                let slope = util::expand(&sub(&util::subst(x, j, &int(1)), &rest));
                let twice = util::expand(&sub(&util::subst(x, j, &int(2)), &rest));
                if slope.as_i64().is_none() || twice.as_i64() != slope.as_i64().map(|s| 2 * s) {
                    return None;
                }
                let f = Facts::new(&range);
                match rest.as_rat() {
                    Some(r) if r.is_int() => {}
                    Some(_) => return None,
                    None => {
                        let mut f = f;
                        let p = f.poly(&rest)?;
                        let c0 = Facts::constant(&p);
                        let p = if c0.is_int() { p.sub(&Poly::constant(c0)) } else { p };
                        let p = if p.lead().is_some_and(|t| t.1.is_neg()) { p.neg() } else { p };
                        let e = Expr::call("Element", vec![f.expr(&p), s.clone()]);
                        if !out.contains(&e) {
                            out.push(e);
                        }
                    }
                }
            }
            (h @ ("Less" | "LessEqual" | "Greater" | "GreaterEqual"), _) => {
                for w in a.windows(2) {
                    let (big, small) = if h.starts_with('L') { (&w[1], &w[0]) } else { (&w[0], &w[1]) };
                    let mut f = Facts::new(&range);
                    let mut g = f.ctx.read(&util::tidy(&sub(big, small)), &[])?.poly()?.clone();
                    if !linear(&g) {
                        return None;
                    }
                    let v = f.ctx.index(j);
                    let slope = rat(&g.coeffs(v).get(1).cloned().unwrap_or(Poly::zero()));
                    let strict = !h.ends_with('l');
                    if !slope.is_zero() {
                        // the worst case is at one end
                        let end = if slope.is_neg() { if endless { return None } else { hi } } else { lo };
                        let e = f.ctx.read(end, &[])?.poly()?.clone();
                        g = g.subst(v, &e);
                    }
                    if f.positive(&g, strict, 4) {
                        continue;
                    }
                    g.as_constant().is_none().then_some(())?;
                    let c0 = Facts::constant(&g);
                    let e = Expr::call(if strict { "Greater" } else { "GreaterEqual" }, vec![f.expr(&g.sub(&Poly::constant(c0.clone()))), Expr::rat(-c0)]);
                    if !out.contains(&e) {
                        out.push(e);
                    }
                }
            }
            ("Unequal", [x, y]) => {
                let mut f = Facts::new(&range);
                let p = f.poly(&sub(x, y))?;
                if !f.nonzero(&p) {
                    return None;
                }
            }
            ("Or", _) => {
                // enough that one of them always holds
                let ok = a.iter().any(|x| discharge(std::slice::from_ref(x), j, lo, hi).is_some_and(|v| v.is_empty()));
                ok.then_some(())?;
            }
            _ => return None,
        }
    }
    Some(out)
}
/// Is a condition with no unknowns left true? `None` if it still depends on something.
pub fn settled(c: &Expr) -> Option<bool> {
    if c.is_sym("True") || c.is_sym("False") {
        return Some(c.is_sym("True"));
    }
    let a = c.args();
    match (c.head_name()?, a) {
        ("And", _) => a.iter().map(settled).try_fold(true, |s, x| Some(s && x?)),
        ("Or", _) => a.iter().map(settled).try_fold(false, |s, x| Some(s || x?)),
        ("Not", [x]) => Some(!settled(x)?),
        ("Element", [x, s]) if s.is_sym("Integers") => Some(x.as_rat()?.is_int()),
        ("NotElement", [x, s]) if s.is_sym("Integers") => Some(!x.as_rat()?.is_int()),
        ("Inequality", _) => {
            let mut ok = true;
            for w in a.windows(3).step_by(2) {
                ok &= settled(&Expr::apply(w[1].clone(), vec![w[0].clone(), w[2].clone()]))?;
            }
            Some(ok)
        }
        (h @ ("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" | "Unequal"), _) => {
            let v = a.iter().map(|x| util::tidy(x).as_rat()).collect::<Option<Vec<_>>>()?;
            Some(v.windows(2).all(|w| match h {
                "Less" => w[0] < w[1],
                "LessEqual" => w[0] <= w[1],
                "Greater" => w[0] > w[1],
                "GreaterEqual" => w[0] >= w[1],
                "Equal" => w[0] == w[1],
                _ => w[0] != w[1],
            }))
        }
        _ => None,
    }
}
/// Whole-number functions and cases at known values: Mod, Floor, Boole, If, Piecewise, ...
/// `None` if a case cannot be decided.
pub fn evaluate(e: &Expr) -> Option<Expr> {
    let Node::Fn(h, a) = e.node() else { return Some(e.clone()) };
    let name = h.as_sym().map_or("", |s| s.name());
    match (name, &a[..]) {
        ("Boole", [c]) => return Some(int(settled(&inside(c)?)? as i64)),
        ("If", [c, x, y]) => return evaluate(if settled(&inside(c)?)? { x } else { y }),
        ("Piecewise", [l, d @ ..]) => {
            for q in l.args_of("List")? {
                let [v, c] = q.args() else { return None };
                if settled(&inside(c)?)? {
                    return evaluate(v);
                }
            }
            return d.first().map_or(Some(int(0)), evaluate);
        }
        _ => {}
    }
    let v: Vec<Expr> = a.iter().map(evaluate).collect::<Option<_>>()?;
    let r: Option<Vec<Rat>> = v.iter().map(|x| x.as_rat()).collect();
    if let Some(r) = r {
        let whole = r.iter().all(|x| x.is_int());
        let out = match (name, &r[..]) {
            ("Floor", [x]) => Some(Rat::from(x.floor())),
            ("Ceiling", [x]) => Some(-Rat::from((-x).floor())),
            ("Mod", [x, m]) if !m.is_zero() => Some(x - &(m * &Rat::from((x / m).floor()))),
            ("Quotient", [x, m]) if !m.is_zero() => Some(Rat::from((x / m).floor())),
            ("Max", [_, ..]) => r.iter().max().cloned(),
            ("Min", [_, ..]) => r.iter().min().cloned(),
            ("Abs", [x]) => Some(x.abs()),
            ("Sign", [x]) => Some(Rat::from(if x.is_zero() { 0 } else if x.is_neg() { -1 } else { 1 })),
            ("UnitStep", [x]) => Some(Rat::from(!x.is_neg() as i64)),
            ("KroneckerDelta" | "DiscreteDelta", [x]) => Some(Rat::from(x.is_zero() as i64)),
            ("KroneckerDelta", [x, y]) => Some(Rat::from((x == y) as i64)),
            ("GCD", [_, ..]) if whole => Some(Rat::from(r.iter().fold(quod_num::Int::ZERO, |g, x| g.gcd(x.num())))),
            ("Fibonacci" | "LucasL", [x]) if whole => {
                let n = x.to_i64().filter(|n| n.abs() <= 20_000)?;
                let (mut a, mut b) = if name == "LucasL" { (quod_num::Int::from(2), quod_num::Int::ONE) } else { (quod_num::Int::ZERO, quod_num::Int::ONE) };
                for _ in 0..n.abs() {
                    (a, b) = (b.clone(), &a + &b);
                }
                let odd = n < 0 && (n % 2 == 0) == (name == "Fibonacci");
                Some(Rat::from(if odd { -a } else { a }))
            }
            _ => None,
        };
        if let Some(x) = out {
            return Some(Expr::rat(x));
        }
    }
    Some(util::tidy(&Expr::apply(h.clone(), v)))
}
/// A condition with its sides evaluated.
fn inside(c: &Expr) -> Option<Expr> {
    match (c.head_name(), c.args()) {
        (Some("EvenQ" | "OddQ"), [x]) => {
            let x = evaluate(x)?.as_rat()?;
            Some(Expr::bool(x.is_int() && (x.num().is_even() == (c.head_name() == Some("EvenQ")))))
        }
        (Some(h), a) if !a.is_empty() => Some(Expr::call(h, a.iter().map(|x| if x.args().is_empty() { Some(x.clone()) } else { inside(x) }).collect::<Option<_>>()?)).map(|e| if is_test(h) { e } else { util::tidy(&evaluate(&e).unwrap_or(e.clone())) }),
        _ => Some(c.clone()),
    }
}
fn is_test(h: &str) -> bool {
    matches!(h, "And" | "Or" | "Not" | "Element" | "NotElement" | "Inequality" | "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" | "Unequal")
}
/// Does the formula contain cases or whole-number functions that [`evaluate`] settles?
pub fn has_cases(e: &Expr) -> bool {
    e.any(&mut |x| {
        matches!(
            x.head_name(),
            Some("Boole" | "If" | "Piecewise" | "Floor" | "Ceiling" | "Mod" | "Quotient" | "Max" | "Min" | "Abs" | "Sign" | "UnitStep" | "KroneckerDelta" | "DiscreteDelta" | "GCD" | "Fibonacci" | "LucasL")
        )
    })
}
/// Unevaluated choices left over.
pub fn has_choices(e: &Expr) -> bool {
    e.any(&mut |x| matches!(x.head_name(), Some("Boole" | "If" | "Piecewise" | "KroneckerDelta" | "DiscreteDelta" | "Mod" | "Quotient")))
}
/// Drop conditions that repeat another one or give a weaker bound.
pub fn simplest(v: Vec<Expr>) -> Vec<Expr> {
    // n - 1 >= -1 reads n >= 0
    let v: Vec<Expr> = v
        .into_iter()
        .map(|c| match (c.head_name(), c.args()) {
            (Some(h @ ("Less" | "LessEqual" | "Greater" | "GreaterEqual")), [x, m]) => match (x.args_of("Plus"), m.as_rat()) {
                (Some([a, y]), Some(m)) if a.as_rat().is_some() && y.as_sym().is_some() => Expr::call(h, vec![y.clone(), Expr::rat(m - a.as_rat().unwrap())]),
                _ => c,
            },
            _ => c,
        })
        .collect();
    let bound = |c: &Expr| match (c.head_name(), c.args()) {
        (Some(h @ ("Greater" | "GreaterEqual")), [x, m]) => m.as_rat().map(|m| (x.clone(), m, h == "Greater")),
        _ => None,
    };
    let weaker = |c: &Expr, d: &Expr| match (bound(c), bound(d)) {
        (Some((x, m, s)), Some((y, l, t))) => x == y && (l > m || l == m && t && !s),
        _ => false,
    };
    // a choice follows from another one if each case of that one gives a case of this one
    let plain: Vec<Expr> = v.iter().filter(|c| c.head_name() != Some("Or")).cloned().collect();
    let gives = |a: &Expr, c: &Expr| a == c || matches!(c.head_name(), Some("Greater" | "GreaterEqual" | "Less" | "LessEqual")) && {
        let mut f = Facts::new(&plain.iter().chain([a]).cloned().collect::<Vec<_>>());
        let (x, y) = (&c.args()[0], &c.args()[1]);
        let (big, small) = if c.head_name().unwrap().starts_with('G') { (x, y) } else { (y, x) };
        c.args().len() == 2 && f.poly(&sub(big, small)).is_some_and(|d| f.positive(&d, !c.head_name().unwrap().ends_with('l'), 4))
    };
    let follows = |c: &Expr, d: &Expr| match (c.args_of("Or"), d.args_of("Or")) {
        (Some(c), Some(d)) => d.iter().all(|a| c.iter().any(|e| gives(a, e))),
        _ => false,
    };
    let mut out: Vec<Expr> = vec![];
    for (i, c) in v.iter().enumerate() {
        if c.args_of("Or").is_some_and(|c| c.iter().any(|e| gives(&Expr::bool(true), e))) {
            continue;
        }
        let again = v.iter().enumerate().any(|(j, d)| i != j && follows(c, d) && (j < i || !follows(d, c)));
        if !out.contains(c) && !again && !v.iter().any(|d| weaker(c, d)) {
            out.push(c.clone());
        }
    }
    out
}
