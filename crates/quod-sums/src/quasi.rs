//! Sums of c t^p e^(l t) with complex c and l: the functions on which Laplace transforms,
//! Fourier transforms and Fourier series act by simple rules. Sines, cosines and hyperbolic
//! functions are pairs of these.
use crate::rf::{Ctx, RF};
use crate::util;
use quod_expr::{Expr, Node};
use quod_num::Rat;

/// re + i im with real rational functions of the parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct Cx {
    pub re: RF,
    pub im: RF,
}
impl Cx {
    pub fn real(r: RF) -> Cx {
        Cx { re: r, im: RF::from(0) }
    }
    pub fn int(k: i64) -> Cx {
        Cx::real(k.into())
    }
    pub fn i() -> Cx {
        Cx { re: RF::from(0), im: RF::from(1) }
    }
    pub fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }
    pub fn add(&self, o: &Cx) -> Cx {
        Cx { re: self.re.add(&o.re), im: self.im.add(&o.im) }
    }
    pub fn neg(&self) -> Cx {
        Cx { re: self.re.neg(), im: self.im.neg() }
    }
    pub fn sub(&self, o: &Cx) -> Cx {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &Cx) -> Cx {
        if self.im.is_zero() && o.im.is_zero() {
            return Cx::real(self.re.mul(&o.re));
        }
        Cx { re: self.re.mul(&o.re).sub(&self.im.mul(&o.im)), im: self.re.mul(&o.im).add(&self.im.mul(&o.re)) }
    }
    pub fn inv(&self) -> Option<Cx> {
        if self.im.is_zero() {
            return Some(Cx::real(self.re.inv()?));
        }
        let d = self.re.mul(&self.re).add(&self.im.mul(&self.im)).inv()?;
        Some(Cx { re: self.re.mul(&d), im: self.im.neg().mul(&d) })
    }
    pub fn powi(&self, k: i64) -> Option<Cx> {
        let b = if k < 0 { self.inv()? } else { self.clone() };
        Some((0..k.abs()).fold(Cx::int(1), |s, _| s.mul(&b)))
    }
}
#[derive(Clone, Debug)]
pub struct ExpTerm {
    pub c: Cx,
    pub p: RF,
    pub l: Cx,
}
pub type Quasi = Vec<ExpTerm>;
pub fn combine(q: Quasi) -> Quasi {
    let mut out: Quasi = vec![];
    for t in q {
        match out.iter_mut().find(|x| x.p == t.p && x.l == t.l) {
            Some(x) => x.c = x.c.add(&t.c),
            None => out.push(t),
        }
    }
    out.retain(|t| !t.c.is_zero());
    out
}
fn product(a: &Quasi, b: &Quasi) -> Option<Quasi> {
    if a.len() * b.len() > 200 {
        return None;
    }
    Some(combine(a.iter().flat_map(|x| b.iter().map(|y| ExpTerm { c: x.c.mul(&y.c), p: x.p.add(&y.p), l: x.l.add(&y.l) })).collect()))
}
/// A constant that may contain I in a rational way.
pub fn constant(ctx: &mut Ctx, e: &Expr) -> Option<Cx> {
    if e.is_sym("I") {
        return Some(Cx::i());
    }
    if !e.contains(&util::sym("I")) {
        return Some(Cx::real(ctx.read(e, &[])?));
    }
    match (e.head_name()?, e.args()) {
        ("Plus", a) => a.iter().try_fold(Cx::int(0), |s, x| Some(s.add(&constant(ctx, x)?))),
        ("Times", a) => a.iter().try_fold(Cx::int(1), |s, x| Some(s.mul(&constant(ctx, x)?))),
        ("Power", [b, k]) => constant(ctx, b)?.powi(k.as_i64().filter(|k| k.abs() < 60)?),
        _ => None,
    }
}
/// a t + b with constant a, b
fn linear(ctx: &mut Ctx, e: &Expr, t: &Expr) -> Option<(Cx, Expr)> {
    let e = util::expand(e);
    let (mut a, mut b) = (vec![], vec![]);
    for x in e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec()) {
        if !x.contains(t) {
            b.push(x);
            continue;
        }
        let r = util::div(&x, t);
        if r.contains(t) {
            return None;
        }
        a.push(r);
    }
    Some((constant(ctx, &util::sum(a))?, util::sum(b)))
}
pub fn quasi(ctx: &mut Ctx, e: &Expr, t: &Expr) -> Option<Quasi> {
    let term = |c: Cx, l: Cx| ExpTerm { c, p: RF::from(0), l };
    if e == t {
        return Some(vec![ExpTerm { c: Cx::int(1), p: RF::from(1), l: Cx::int(0) }]);
    }
    if !e.contains(t) {
        return Some(vec![term(constant(ctx, e)?, Cx::int(0))]);
    }
    let Node::Fn(h, a) = e.node() else { return None };
    match (h.as_sym()?.name(), &a[..]) {
        ("Plus", _) => {
            let mut out = vec![];
            for x in a {
                out.extend(quasi(ctx, x, t)?);
            }
            Some(combine(out))
        }
        ("Times", _) => a.iter().try_fold(vec![term(Cx::int(1), Cx::int(0))], |s, x| product(&s, &quasi(ctx, x, t)?)),
        ("Power", [b, x]) => {
            if b == t && !x.contains(t) {
                let p = ctx.read(x, &[])?;
                return Some(vec![ExpTerm { c: Cx::int(1), p, l: Cx::int(0) }]);
            }
            if !b.contains(t) {
                let (l, k) = linear(ctx, x, t)?;
                let l = match b.as_rat() {
                    _ if b.is_sym("E") => l,
                    // principal value: Log[-r] = Log[r] + I Pi
                    Some(r) if r.is_neg() => {
                        let re = ctx.read(&util::call("Log", &[&Expr::rat(-r)]), &[])?;
                        l.mul(&Cx { re, im: ctx.read(&util::sym("Pi"), &[])? })
                    }
                    _ => l.mul(&constant(ctx, &util::call("Log", &[b]))?),
                };
                let c = constant(ctx, &util::pow(b, &k))?;
                return Some(vec![term(c, l)]);
            }
            let k = x.as_i64().filter(|k| (0..=12).contains(k))?;
            let b = quasi(ctx, b, t)?;
            (0..k).try_fold(vec![term(Cx::int(1), Cx::int(0))], |s, _| product(&s, &b))
        }
        (f @ ("Sin" | "Cos" | "Sinh" | "Cosh"), [x]) => {
            let (l, k) = linear(ctx, x, t)?;
            let trig = matches!(f, "Sin" | "Cos");
            let l = if trig { l.mul(&Cx::i()) } else { l };
            // f(u + k) = f(u) g(k) + ...
            let (s, c) = if trig { ("Sin", "Cos") } else { ("Sinh", "Cosh") };
            let (sk, ck) = (constant(ctx, &util::call(s, &[&k]))?, constant(ctx, &util::call(c, &[&k]))?);
            let half = Cx::real(Rat::frac(1, 2).into());
            // cos u = (e+ + e-)/2, sin u = (e+ - e-)/(2 i or 2)
            let hs = if trig { half.mul(&Cx::i().neg()) } else { half.clone() };
            let (p, m) = match f {
                "Sin" | "Sinh" => (hs.mul(&ck).add(&half.mul(&sk)), hs.mul(&ck).neg().add(&half.mul(&sk))),
                "Cos" => (half.mul(&ck).sub(&hs.mul(&sk)), half.mul(&ck).add(&hs.mul(&sk))),
                _ => (half.mul(&ck).add(&hs.mul(&sk)), half.mul(&ck).sub(&hs.mul(&sk))),
            };
            Some(combine(vec![term(p, l.clone()), term(m, l.neg())]))
        }
        _ => None,
    }
}
/// Read a rational function whose coefficients may involve I.
pub fn cx_expr(ctx: &Ctx, c: &Cx) -> Expr {
    let join = |c: &Cx| util::add(&ctx.expr(&c.re), &util::mul(&util::sym("I"), &ctx.expr(&c.im)));
    if !c.re.is_zero() && !c.im.is_zero() && !c.re.d.as_constant().is_some() {
        // 1/(1 - I w) reads better than its real and imaginary parts
        if let Some(i) = c.inv().filter(|i| i.re.d.as_constant().is_some() && i.im.d.as_constant().is_some()) {
            return util::powi(&join(&i), -1);
        }
    }
    join(c)
}
/// p!  for a whole power, as a rational function constant
pub fn factorial(p: &RF) -> Option<i64> {
    p.constant()?.to_i64().filter(|p| (0..=40).contains(p))
}
/// Real combination e^(a t) (x cos(b t) + y sin(b t)) t^p from the exponential form.
pub fn expr(ctx: &Ctx, q: &Quasi, t: &Expr) -> Expr {
    let mut out = vec![];
    let mut left = q.clone();
    while let Some(x) = left.pop() {
        let tp = util::pow(t, &ctx.expr(&x.p));
        let ex = util::exp(&util::mul(&ctx.expr(&x.l.re), t));
        if x.l.im.is_zero() {
            out.push(util::product(vec![cx_expr(ctx, &x.c), tp, ex]));
            continue;
        }
        let conj = Cx { re: x.l.re.clone(), im: x.l.im.neg() };
        let y = left.iter().position(|y| y.p == x.p && y.l == conj).map(|i| left.remove(i).c).unwrap_or(Cx::int(0));
        // c1 e^{ibt} + c2 e^{-ibt} = (c1 + c2) cos + i (c1 - c2) sin
        let bt = util::mul(&ctx.expr(&x.l.im), t);
        let (cc, cs) = (x.c.add(&y), Cx::i().mul(&x.c.sub(&y)));
        let base = util::mul(&tp, &ex);
        out.push(util::product(vec![cx_expr(ctx, &cc), base.clone(), util::call("Cos", &[&bt])]));
        out.push(util::product(vec![cx_expr(ctx, &cs), base, util::call("Sin", &[&bt])]));
    }
    util::sum(out)
}
/// Polynomial (v - z0) helper: v as a complex rational function.
pub fn var(v: usize) -> Cx {
    Cx::real(RF::var(v))
}
