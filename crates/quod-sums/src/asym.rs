//! How fast a term grows, and from that whether its series converges.
//!
//! A term is written as (sign)^k * oscillation * exp(E) * S, where E and S are series in
//! descending powers of k whose coefficients may contain Log[k]. Such functions are
//! eventually monotone (Hardy 1910), which is what the alternating tests need.
use crate::hyper::{slopes, Term};
use crate::num;
use crate::rf::{con, Ctx, RF};
use crate::util::{self, n as int};
use quod_expr::{Expr, Node};
use quod_num::{prime, Int, Rat};
use quod_poly::Poly;
use std::collections::BTreeMap;

const TERMS: i64 = 6;
/// Sum of c_e t^e with t = 1/k; terms from `end` on are unknown. Variable 0 is Log[k].
#[derive(Clone, Debug)]
struct Ser {
    t: BTreeMap<Rat, RF>,
    end: Option<Rat>,
}
impl Ser {
    fn new(e: Rat, c: RF) -> Ser {
        Ser { t: if c.is_zero() { BTreeMap::new() } else { [(e, c)].into() }, end: None }
    }
    fn con(c: RF) -> Ser {
        Ser::new(Rat::zero(), c)
    }
    fn lead(&self) -> Option<(&Rat, &RF)> {
        self.t.iter().next()
    }
    fn cut(mut self) -> Ser {
        if let Some((e, _)) = self.lead() {
            let lim = e + &Rat::from(TERMS);
            if self.end.as_ref().is_some_and(|x| *x > lim) || self.t.keys().any(|x| *x >= lim) {
                self.end = Some(lim);
            }
        }
        if let Some(e) = self.end.clone() {
            self.t.retain(|x, _| *x < e);
        }
        self
    }
    fn add(&self, o: &Ser) -> Ser {
        let mut t = self.t.clone();
        for (e, c) in &o.t {
            let s = t.get(e).map_or(c.clone(), |x| x.add(c));
            if s.is_zero() {
                t.remove(e);
            } else {
                t.insert(e.clone(), s);
            }
        }
        let end = match (&self.end, &o.end) {
            (Some(a), Some(b)) => Some(a.min(b).clone()),
            (a, b) => a.clone().or(b.clone()),
        };
        Ser { t, end }.cut()
    }
    fn scale(&self, k: &RF) -> Ser {
        if k.is_zero() {
            return Ser::con(RF::from(0));
        }
        Ser { t: self.t.iter().map(|(e, c)| (e.clone(), c.mul(k))).collect(), end: self.end.clone() }
    }
    fn mul(&self, o: &Ser) -> Ser {
        let low = |s: &Ser| s.lead().map(|x| x.0.clone()).or(s.end.clone()).unwrap_or(Rat::zero());
        let mut t: BTreeMap<Rat, RF> = BTreeMap::new();
        for (e, c) in &self.t {
            for (f, d) in &o.t {
                let x = c.mul(d);
                let g = e + f;
                let s = t.get(&g).map_or(x.clone(), |y| y.add(&x));
                t.insert(g, s);
            }
        }
        t.retain(|_, c| !c.is_zero());
        let ends = [self.end.as_ref().map(|e| e + &low(o)), o.end.as_ref().map(|e| e + &low(self))];
        Ser { t, end: ends.into_iter().flatten().min() }.cut()
    }
    /// (lead exponent, lead coefficient, rest relative to the lead)
    fn split(&self) -> Option<(Rat, RF, Ser)> {
        let (e, c) = self.lead()?;
        let k = Ser { t: self.t.iter().map(|(f, d)| (f - e, d.div(c).unwrap())).collect(), end: self.end.as_ref().map(|x| x - e) };
        Some((e.clone(), c.clone(), k.add(&Ser::con(RF::from(-1)))))
    }
    /// sum c_i u^i for small u
    fn compose(u: &Ser, c: &dyn Fn(i64) -> Rat) -> Option<Ser> {
        let low = match u.lead() {
            None => return Some(Ser { t: Ser::con(c(0).into()).t, end: u.end.clone() }),
            Some((e, _)) if *e > Rat::zero() => e.clone(),
            _ => return None,
        };
        let n = (Rat::from(TERMS) / &low).floor().to_i64()?.min(40) + 1;
        let (mut p, mut s) = (Ser::con(RF::from(1)), Ser::con(RF::from(0)));
        for i in 0..=n {
            s = s.add(&p.scale(&c(i).into()));
            p = p.mul(u);
        }
        s.end = Some(s.end.clone().map_or(&low * &Rat::from(n + 1), |e| e.min(&low * &Rat::from(n + 1))));
        Some(s.cut())
    }
}
struct Reader<'a> {
    k: &'a Expr,
    ctx: Ctx,
}
fn fact(n: i64) -> Rat {
    Rat::from(Int::factorial(n as u64))
}
impl Reader<'_> {
    fn new(k: &Expr) -> Reader<'_> {
        Reader { k, ctx: Ctx::new(&[&util::call("Log", &[k])]) }
    }
    fn constant(&mut self, e: &Expr) -> Option<RF> {
        let r = self.ctx.read(&util::tidy(e), &[])?;
        // symbols other than k are allowed only as opaque constants
        Some(r)
    }
    /// log of a positive constant, over logs of primes
    fn log_rat(&mut self, r: &Rat) -> Option<RF> {
        if r.is_neg() || r.is_zero() {
            return None;
        }
        let mut s = RF::from(0);
        for (part, sg) in [(r.num(), 1), (r.den(), -1)] {
            let (fs, ok) = prime::factor(part);
            if !ok {
                return None;
            }
            for (p, e) in fs.iter().filter(|x| !x.0.is_one()) {
                let l = RF::var(self.ctx.index(&Expr::call("Log", vec![Expr::int(p.clone())])));
                s = s.add(&l.mul(&RF::from(sg * *e as i64)));
            }
        }
        Some(s)
    }
    fn log_const(&mut self, c: &RF) -> Option<RF> {
        if let Some(r) = c.constant() {
            return self.log_rat(&r);
        }
        if c.has_var(0) {
            return None;
        }
        let e = self.ctx.expr(c);
        if e.is_sym("E") {
            return Some(RF::from(1));
        }
        if let (Some(b), Some(x)) = (e.args_of("Power").and_then(|v| v[0].as_rat()), e.args_of("Power").and_then(|v| v[1].as_rat())) {
            return Some(self.log_rat(&b)?.mul(&x.into()));
        }
        if num::eval(&e, &[])?.0 <= 0.0 {
            return None;
        }
        Some(RF::var(self.ctx.index(&Expr::call("Log", vec![e]))))
    }
    /// Series of a constant-coefficient rational function of k held in another context.
    fn rational(&mut self, r: &RF, from: &Ctx, kv: usize) -> Option<Ser> {
        let mut conv = |p: &Poly| -> Option<Ser> {
            let mut s = Ser::con(RF::from(0));
            for (i, c) in p.coeffs(kv).iter().enumerate() {
                let c = self.constant(&from.poly_expr(c))?;
                s = s.add(&Ser::new(Rat::from(-(i as i64)), c));
            }
            Some(s)
        };
        let (n, d) = (conv(&r.n)?, conv(&r.d)?);
        Some(n.mul(&power(&d, &Rat::from(-1))?))
    }
    fn ser(&mut self, e: &Expr) -> Option<Ser> {
        if e == self.k {
            return Some(Ser::new(Rat::from(-1), RF::from(1)));
        }
        if !e.contains(self.k) {
            return Some(Ser::con(self.constant(e)?));
        }
        let Node::Fn(h, a) = e.node() else { return None };
        let f = |i: i64| fact(i).recip();
        let alt = |i: i64| Rat::from(if (i / 2) % 2 == 0 { 1 } else { -1 });
        match (h.as_sym()?.name(), &a[..]) {
            ("Plus", _) => a.iter().try_fold(Ser::con(RF::from(0)), |s, x| Some(s.add(&self.ser(x)?))),
            ("Times", _) => a.iter().try_fold(Ser::con(RF::from(1)), |s, x| Some(s.mul(&self.ser(x)?))),
            ("Power", [b, x]) => {
                if let Some(q) = x.as_rat() {
                    return power_c(&self.ser(b)?, &q, &mut |c| {
                        if q.is_int() { c.powi(q.to_i64()?) } else {
                            // fractional power of a positive constant
                            let e = self.ctx.expr(c);
                            if c.has_var(0) || num::eval(&e, &[])?.0 <= 0.0 { None } else { self.ctx.read(&util::pow(&e, &x.clone()), &[]) }
                        }
                    });
                }
                let u = self.exponent(b, x)?;
                self.exp(&u)
            }
            ("HarmonicNumber", [x]) if x == self.k => {
                // log k + gamma + 1/(2k) - sum B_2j/(2j k^2j)
                let g = self.constant(&util::sym("EulerGamma"))?;
                let mut s = Ser::con(RF::var(0).add(&g));
                for (e, c) in [(1, Rat::frac(1, 2)), (2, Rat::frac(-1, 12)), (4, Rat::frac(1, 120))] {
                    s = s.add(&Ser::new(Rat::from(e), c.into()));
                }
                s.end = Some(Rat::from(6));
                Some(s)
            }
            ("Log", [x]) => {
                let s = self.ser(x)?;
                self.log(&s)
            }
            ("Sin", [x]) => Ser::compose(&self.ser(x)?, &|i| if i % 2 == 1 { f(i) * alt(i) } else { Rat::zero() }),
            ("Cos", [x]) => Ser::compose(&self.ser(x)?, &|i| if i % 2 == 0 { f(i) * alt(i) } else { Rat::zero() }),
            ("Tan", [x]) => {
                let (s, c) = (self.ser(&util::call("Sin", &[x]))?, self.ser(&util::call("Cos", &[x]))?);
                Some(s.mul(&power(&c, &Rat::from(-1))?))
            }
            ("Sinh", [x]) => Ser::compose(&self.ser(x)?, &|i| if i % 2 == 1 { f(i) } else { Rat::zero() }),
            ("Cosh", [x]) => Ser::compose(&self.ser(x)?, &|i| if i % 2 == 0 { f(i) } else { Rat::zero() }),
            ("Tanh", [x]) => {
                let (s, c) = (self.ser(&util::call("Sinh", &[x]))?, self.ser(&util::call("Cosh", &[x]))?);
                Some(s.mul(&power(&c, &Rat::from(-1))?))
            }
            ("Erf", [x]) => {
                let s = Ser::compose(&self.ser(x)?, &|i| if i % 2 == 1 { alt(i) * f((i - 1) / 2) / Rat::from(i) } else { Rat::zero() })?;
                let c = self.constant(&util::div(&int(2), &util::sqrt(&util::sym("Pi"))))?;
                Some(s.scale(&c))
            }
            ("ArcTanh", [x]) => Ser::compose(&self.ser(x)?, &|i| if i % 2 == 1 { Rat::from(i).recip() } else { Rat::zero() }),
            ("ArcSin", [x]) => Ser::compose(&self.ser(x)?, &|i| {
                // (2j)!/(4^j j!^2 (2j+1)) with i = 2j + 1
                let j = i / 2;
                if i % 2 == 1 { fact(2 * j) * f(j) * f(j) * Rat::from(4).pow(-j) / Rat::from(i) } else { Rat::zero() }
            }),
            ("ArcTan", [x]) => {
                let s = self.ser(x)?;
                let odd = |i: i64| if i % 2 == 1 { alt(i) / Rat::from(i) } else { Rat::zero() };
                match s.lead()?.0.cmp(&Rat::zero()) {
                    std::cmp::Ordering::Greater => Ser::compose(&s, &odd),
                    std::cmp::Ordering::Less => {
                        let c = self.ctx.expr(s.lead()?.1);
                        let sg = num::eval(&c, &[(util::call("Log", &[self.k]), num::C::re(1e9))])?.0.signum() as i64;
                        let half = self.constant(&util::mul(&Expr::frac(sg, 2), &util::sym("Pi")))?;
                        let r = Ser::compose(&power(&s, &Rat::from(-1))?, &odd)?;
                        Some(Ser::con(half).add(&r.scale(&RF::from(-1))))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
    fn log(&mut self, s: &Ser) -> Option<Ser> {
        let (e, c, u) = s.split()?;
        // log(c k^-e (1 + u)) = log c - e log k + log(1 + u)
        let l = self.log_const(&c)?.add(&RF::var(0).mul(&(-e).into()));
        let r = Ser::compose(&u, &|i| if i == 0 { Rat::zero() } else { Rat::from(if i % 2 == 1 { 1 } else { -1 }) / Rat::from(i) })?;
        Some(Ser::con(l).add(&r))
    }
    fn exponent(&mut self, b: &Expr, x: &Expr) -> Option<Ser> {
        let x = self.ser(x)?;
        if b.is_sym("E") {
            return Some(x);
        }
        let b = self.ser(b)?;
        Some(self.log(&b)?.mul(&x))
    }
    /// exp of a series without growing terms
    fn exp(&mut self, u: &Ser) -> Option<Ser> {
        let mut u = u.clone();
        let c = u.t.remove(&Rat::zero()).unwrap_or(RF::from(0));
        if c.has_var(0) || u.lead().is_some_and(|x| x.0.is_neg()) {
            return None;
        }
        let k = self.ctx.read(&util::exp(&self.ctx.expr(&c)), &[])?;
        Some(Ser::compose(&u, &|i| fact(i).recip())?.scale(&k))
    }
}
fn power(s: &Ser, q: &Rat) -> Option<Ser> {
    power_c(s, q, &mut |c| if q.is_int() { c.powi(q.to_i64()?) } else { None })
}
fn power_c(s: &Ser, q: &Rat, cp: &mut dyn FnMut(&RF) -> Option<RF>) -> Option<Ser> {
    let (e, c, u) = s.split()?;
    let k = cp(&c)?;
    let r = Ser::compose(&u, &|i| (0..i).fold(Rat::one(), |p, j| p * (q - &Rat::from(j)) / Rat::from(j + 1)))?;
    Some(r.mul(&Ser::new(e * q, k)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Absolute,
    Conditional,
    Diverges,
    /// The method could not decide.
    Unknown,
    /// Depends on a symbolic exponent; see `condition`.
    Depends,
}
#[derive(Clone, Debug)]
pub struct Convergence {
    pub kind: Kind,
    /// Name of the test used.
    pub test: String,
    pub reason: String,
    /// For `Depends`: exactly when the series converges.
    pub condition: Option<Expr>,
    /// Without these a constant factor vanishes or the series ends, and then it converges
    /// whatever the verdict says.
    pub needs: Vec<Expr>,
}
/// exp(E) * S * sign^k * oscillation
struct Shape {
    alternating: bool,
    osc: bool,
    exp: Ser,
    ser: Ser,
    /// Symbolic power of Log[k].
    lg: Expr,
}
impl Reader<'_> {
    fn shape(&mut self, e: &Expr) -> Option<Shape> {
        let mut out = Shape { alternating: false, osc: false, exp: Ser::con(RF::from(0)), ser: Ser::con(RF::from(1)), lg: int(0) };
        let fs = e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec());
        for f in fs {
            self.factor(&f, 1, &mut out)?;
        }
        Some(out)
    }
    fn factor(&mut self, f: &Expr, sg: i64, out: &mut Shape) -> Option<()> {
        // reciprocal or whole power of a product
        if let Some([b, x]) = f.args_of("Power") {
            if let (Some(q), true) = (x.as_i64(), b.head_name() != Some("Plus") && b != self.k) {
                if q.abs() <= 12 && (b.args_of("Times").is_some() || b.args_of("Factorial").is_some() || b.args_of("Power").is_some()|| b.args_of("Gamma").is_some() || b.args_of("Binomial").is_some()) {
                    for g in b.args_of("Times").map_or(vec![b.clone()], |v| v.to_vec()) {
                        for _ in 0..q.abs() {
                            self.factor(&g, sg * q.signum() as i64, out)?;
                        }
                    }
                    return Some(());
                }
            }
        }
        if let Some([b, x]) = f.args_of("Power") {
            if b == &util::call("Log", &[self.k]) && !x.contains(self.k) && !x.variables().is_empty() {
                out.lg = util::add(&out.lg, &util::mul(&int(sg), x));
                return Some(());
            }
        }
        // equal to a pure exponential up to an exponentially small relative error
        if let (Some(h @ ("Fibonacci" | "LucasL" | "Sinh" | "Cosh" | "Tanh" | "Coth")), [x]) = (f.head_name(), f.args()) {
            let far = self.ser(x)?.lead().map(|(e, c)| (e.is_neg(), c.clone()));
            if let Some((true, c)) = far {
                let up = self.number(&RF::new(c.n.lc(0), c.d.clone()))? > 0.0;
                let half = Expr::frac(1, 2);
                let e = |x: &Expr| util::mul(&half, &util::exp(x));
                let g = match h {
                    "Fibonacci" | "LucasL" if up => {
                        let root = util::sqrt(&int(5));
                        let p = util::pow(&util::mul(&half, &util::add(&int(1), &root)), x);
                        if h == "Fibonacci" { util::div(&p, &root) } else { p }
                    }
                    "Sinh" if up => e(x),
                    "Sinh" => util::neg(&e(&util::neg(x))),
                    "Cosh" => e(&if up { x.clone() } else { util::neg(x) }),
                    "Tanh" | "Coth" => int(if up { 1 } else { -1 }),
                    _ => return None,
                };
                return g.args_of("Times").map_or(vec![g.clone()], |v| v.to_vec()).iter().try_for_each(|g| self.factor(g, sg, out));
            }
        }
        if let Some(s) = self.ser(f) {
            out.ser = out.ser.mul(&if sg > 0 { s } else { power(&s, &Rat::from(-1))? });
            return Some(());
        }
        let mut c = Ctx::new(&[&util::sym("$n"), self.k]);
        if let Ok(t) = Term::read(&mut c, f) {
            let t = t.powi(sg);
            let r = self.rational(&t.rat.rf(), &c, 1)?;
            out.ser = out.ser.mul(&r);
            for (b, x) in &t.pows {
                let (_, s, _) = slopes(x)?;
                if b == &con(-1) {
                    out.alternating ^= s % 2 != 0;
                    continue;
                }
                let b = self.constant(&c.poly_expr(b))?;
                let l = self.log_const(&b)?;
                out.exp = out.exp.add(&Ser::new(Rat::from(-1), l.mul(&RF::from(s))));
            }
            for (u, e) in &t.gam {
                // log Gamma(a k + b) = a k log k + a (log a - 1) k + (b - 1/2) log k + const + o(1)
                let (_, a, b) = slopes(u)?;
                if a < 0 {
                    return None;
                }
                if a == 0 {
                    continue;
                }
                let b = self.constant(&c.poly_expr(&b))?;
                let ra = RF::from(a * e);
                let la = self.log_rat(&Rat::from(a))?;
                let lk = RF::var(0);
                out.exp = out.exp.add(&Ser::new(Rat::from(-1), ra.mul(&lk.add(&la).add(&RF::from(-1)))));
                out.exp = out.exp.add(&Ser::con(b.sub(&Rat::frac(1, 2).into()).mul(&lk).mul(&RF::from(*e))));
            }
            return Some(());
        }
        match (f.head_name()?, f.args()) {
            ("Power", [b, x]) => {
                let u = self.exponent(b, x)?;
                out.exp = out.exp.add(&u.scale(&RF::from(sg)));
                Some(())
            }
            ("Sin" | "Cos", [x]) if sg > 0 => {
                // a k + b with a = r Pi, or a a nonzero rational
                let mut c = Ctx::new(&[self.k]);
                let p = c.read(x, &[self.k])?;
                let cs = p.poly()?.coeffs(0);
                if cs.len() != 2 {
                    return None;
                }
                let (a, b) = (c.poly_expr(&cs[1]), c.poly_expr(&cs[0]));
                let (r, u) = util::coeff(&a);
                if u.is_sym("Pi") && f.head_name() == Some("Cos") && b.is_int(0) && r.is_int() {
                    out.alternating ^= !r.num().is_even();
                } else if (u.is_int(1) || u.is_sym("Pi") && !r.is_int()) && !out.osc {
                    out.osc = true;
                } else {
                    return None;
                }
                Some(())
            }
            _ => None,
        }
    }
    fn number(&self, c: &RF) -> Option<f64> {
        let v = num::eval(&self.ctx.expr(c), &[])?;
        if v.1 != 0.0 || v.0.abs() < 1e-9 { None } else { Some(v.0) }
    }
}
fn verdict(kind: Kind, test: &str, reason: impl Into<String>) -> Convergence {
    Convergence { kind, test: test.into(), reason: reason.into(), condition: None, needs: vec![] }
}
/// e > c (or >=), written with positive symbols: p < -1 rather than -p > 1.
pub fn above(e: &Expr, c: i64, or_equal: bool) -> Expr {
    let ts = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
    let (k, rest): (Vec<Expr>, Vec<Expr>) = ts.into_iter().partition(|t| t.is_number());
    let (rest, c) = (util::sum(rest), util::sub(&int(c), &util::sum(k)));
    let flip = rest.args_of("Plus").map_or(vec![rest.clone()], |v| v.to_vec()).iter().all(|t| util::coeff(t).0.is_neg());
    let h = match (flip, or_equal) {
        (false, false) => "Greater",
        (false, true) => "GreaterEqual",
        (true, false) => "Less",
        (true, true) => "LessEqual",
    };
    if flip { util::call(h, &[&util::expand(&util::neg(&rest)), &util::neg(&c)]) } else { util::call(h, &[&rest, &c]) }
}
/// Parameter values that turn the series into a finite sum: Pochhammer[a, k] ends when a is
/// 0, -1, -2, ... and Binomial[a, k] when a is 0, 1, 2, ...
fn endings(f: &Expr, k: &Expr, out: &mut Vec<Expr>) {
    if let (Some(h @ ("Pochhammer" | "Binomial")), [a, m]) = (f.head_name(), f.args()) {
        if !a.contains(k) && m.contains(k) && !a.variables().is_empty() {
            let up = if h == "Binomial" { util::neg(a) } else { a.clone() };
            let bare = if util::coeff(&up).0.is_neg() { util::neg(&up) } else { up.clone() };
            let c = Expr::call("Or", vec![above(&up, 0, false), Expr::call("NotElement", vec![bare, util::sym("Integers")])]);
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    f.args().iter().for_each(|x| endings(x, k, out));
}
/// Does the series of f(k) over large k converge? Says which test decided and why.
pub fn convergence(f: &Expr, k: &Expr) -> Convergence {
    let f = util::falling(&util::tidy(f), k);
    let c = crate::rf::with_budget(8_000_000, || decide(&f, k)).flatten().map(|mut c| {
        if matches!(c.kind, Kind::Diverges | Kind::Depends) {
            endings(&f, k, &mut c.needs);
        }
        c
    });
    c.unwrap_or_else(|| verdict(Kind::Unknown, "none", "none of the built-in tests applies to this term"))
}
fn decide(f: &Expr, k: &Expr) -> Option<Convergence> {
    if f.is_int(0) {
        return Some(verdict(Kind::Absolute, "zero terms", "every term is zero"));
    }
    if !f.contains(k) && !f.variables().is_empty() {
        let mut c = verdict(Kind::Depends, "term test", format!("every term equals {f}, so the series converges only if that is 0"));
        c.condition = Some(util::eq(f, &util::n(0)));
        return Some(c);
    }
    // Sin[m Pi k] is 0 and Cos[m Pi k] is (-1)^(m k) at whole k
    if let Some(x) = f.args_of("Sin").or(f.args_of("Times").and_then(|v| v.iter().find_map(|x| x.args_of("Sin")))) {
        let (c, u) = util::coeff(&x[0]);
        if c.is_int() && u == util::mul(&util::sym("Pi"), k) {
            return Some(verdict(Kind::Absolute, "zero terms", format!("{} is 0 at every whole {k}", util::call("Sin", &[&x[0]]))));
        }
    }
    let mut r = Reader::new(k);
    let Some(s) = r.shape(f) else {
        // a bounded wobble times something summable
        if let Some(a) = f.args_of("Times") {
            let bounded = |g: &Expr| matches!(g.base_exp().0.head_name(), Some("Sin" | "Cos")) && g.base_exp().1.as_i64().is_some_and(|x| x > 0);
            let (w, rest): (Vec<Expr>, Vec<Expr>) = a.iter().cloned().partition(bounded);
            if !w.is_empty() && !rest.is_empty() {
                let c = decide(&util::product(rest), k)?;
                if c.kind == Kind::Absolute {
                    return Some(verdict(Kind::Absolute, "comparison test", format!("the sine and cosine factors stay between -1 and 1, and the rest converges absolutely ({})", c.test)));
                }
            }
        }
        // Sin[a k] g(k) with a free real a: bounded partial sums away from multiples of 2 Pi,
        // where every term is 0
        if let Some(a) = f.args_of("Times") {
            let (w, rest): (Vec<Expr>, Vec<Expr>) = a.iter().cloned().partition(|g| {
                g.args_of("Sin").is_some_and(|x| {
                    let u = util::div(&util::expand(&x[0]), k);
                    !u.contains(k) && !u.variables().is_empty()
                })
            });
            if let ([w], true) = (&w[..], rest.iter().any(|g| g.contains(k))) {
                let g = util::product(rest);
                let c = decide(&util::product(vec![util::pow(&int(-1), k), g.clone()]), k)?;
                let plain = decide(&g, k)?;
                if c.kind == Kind::Conditional && plain.kind == Kind::Diverges {
                    return Some(verdict(Kind::Conditional, "Dirichlet test", format!("for every real value of the symbols the partial sums of {w} stay bounded, or every term is 0, and {g} eventually decreases to 0")));
                }
            }
        }
        let a = crate::parts::linear_trig(f, k).unwrap_or_else(|| util::expand(f));
        let a = a.args_of("Plus")?;
        let v: Vec<Convergence> = a.iter().map(|t| decide(t, k)).collect::<Option<_>>()?;
        let count = |w: Kind| v.iter().filter(|c| c.kind == w).count();
        return if count(Kind::Diverges) == 1 && count(Kind::Unknown) + count(Kind::Depends) == 0 {
            let d = v.iter().find(|c| c.kind == Kind::Diverges)?;
            let mut o = verdict(Kind::Diverges, &d.test, format!("one part diverges and the others converge: {}", d.reason));
            o.needs = d.needs.clone();
            Some(o)
        } else if count(Kind::Absolute) == v.len() {
            Some(verdict(Kind::Absolute, "sum of convergent series", "each part converges absolutely"))
        } else if count(Kind::Conditional) == 1 && count(Kind::Absolute) + 1 == v.len() {
            let d = v.iter().find(|c| c.kind == Kind::Conditional)?;
            Some(verdict(Kind::Conditional, &d.test, format!("one part converges conditionally and the others absolutely: {}", d.reason)))
        } else {
            None
        };
    };
    let needs = s.ser.lead().map_or(vec![], |l| vanishing(&r, l.1));
    let mut o = by_growth(&r, s, k)?;
    if matches!(o.kind, Kind::Diverges | Kind::Depends) {
        o.needs = needs;
    }
    Some(o)
}
/// Conditions that keep a symbolic leading coefficient away from 0.
fn vanishing(r: &Reader, c: &RF) -> Vec<Expr> {
    let top = r.ctx.expr(&RF::from(c.n.lc(0)));
    if top.variables().is_empty() { vec![] } else { crate::facts::missing(&util::powi(&top, -1), &[], &[]) }
}
fn by_growth(r: &Reader, s: Shape, k: &Expr) -> Option<Convergence> {
    // Growth from the exponent.
    let mut e = s.exp.clone();
    if let Some((x, c)) = e.lead().map(|(x, c)| (x.clone(), c.clone())).filter(|x| x.0.is_neg()) {
        // coefficient is a polynomial in Log[k]; its top part decides
        let d = c.n.degree(0);
        let top = RF::new(c.n.lc(0), c.d.clone());
        let v = r.number(&top)?;
        let (fast, how) = match (d, x == Rat::from(-1)) {
            (0, true) => {
                let l = util::tidy(&util::exp(&exp_expand(&r.ctx.expr(&c))));
                (v < 0.0, format!("the ratio of neighbouring terms tends to {l} in size, which is {} than 1", if v < 0.0 { "less" } else { "more" }))
            }
            (_, true) => (v < 0.0, format!("the ratio of neighbouring terms tends to {}", if v < 0.0 { "0" } else { "infinity" })),
            _ => (v < 0.0, format!("the terms {} than any power of {k}", if v < 0.0 { "shrink faster" } else { "grow faster" })),
        };
        let test = if x == Rat::from(-1) { "ratio test" } else { "comparison test" };
        return Some(verdict(if fast { Kind::Absolute } else { Kind::Diverges }, test, how));
    }
    let c0 = e.t.remove(&Rat::zero()).unwrap_or(RF::from(0));
    let mut theta = RF::from(0);
    if c0.has_var(0) {
        let d = c0.n.degree(0);
        let top = RF::new(c0.n.lc(0), c0.d.clone());
        if d >= 2 {
            let fast = r.number(&top)? < 0.0;
            return Some(verdict(if fast { Kind::Absolute } else { Kind::Diverges }, "comparison test", if fast { "the terms shrink faster than any power" } else { "the terms grow faster than any power" }));
        }
        theta = top;
    }
    let (v, c) = s.ser.lead()?;
    // guard against a hidden cancellation of constants
    if num::eval(&r.ctx.expr(c), &[(util::call("Log", &[k]), num::C::re(1234.5))]).is_some_and(|x| x.abs() < 1e-9) {
        return None;
    }
    let beta = c.n.degree(0) as i64 - c.d.degree(0) as i64;
    let theta = theta.add(&(-v).into());
    let size = |t: &Expr| {
        let p = util::pow(k, t);
        util::mul(&p, &util::powi(&util::call("Log", &[k]), beta))
    };
    let te = r.ctx.expr(&theta);
    if !s.lg.is_int(0) {
        // k^theta Log[k]^b with a symbolic b
        let th = theta.constant().filter(|_| !s.osc)?;
        let b = util::add(&s.lg, &int(beta));
        let size = util::mul(&util::pow(k, &te), &util::pow(&util::call("Log", &[k]), &b));
        let m1 = Rat::from(-1);
        if th != m1 && !(s.alternating && th >= m1) {
            let ok = th < m1;
            return Some(verdict(if ok { Kind::Absolute } else { Kind::Diverges }, "comparison with a p-series", format!("the terms behave like {size}, and no power of Log[{k}] outweighs a power of {k}")));
        }
        if th != m1 || s.alternating {
            return None;
        }
        let cond = above(&util::neg(&b), 1, false);
        let mut o = verdict(Kind::Depends, "integral test", format!("the terms behave like {size}, whose integral is finite exactly when {cond}"));
        o.condition = Some(cond);
        return Some(o);
    }
    let Some(th) = theta.constant() else {
        // symbolic exponent
        if s.osc || beta != 0 && s.alternating {
            return None;
        }
        if te.variables().is_empty() {
            let x = num::eval(&te, &[])?.0;
            if beta != 0 || (x + 1.0).abs() < 1e-9 || s.alternating && x >= -1.0 {
                return None;
            }
            let ok = x < -1.0;
            return Some(verdict(if ok { Kind::Absolute } else { Kind::Diverges }, "comparison with a p-series", format!("the terms behave like {}, and the exponent is {} -1", size(&te), if ok { "below" } else { "above" })));
        }
        // a power of Log[k] decides only at the border
        let cond = above(&util::neg(&te), !s.alternating as i64, beta < -1 && !s.alternating);
        let mut o = if s.alternating {
            verdict(Kind::Depends, "alternating series test", format!("the signs alternate and the sizes behave like {}, so the series converges exactly when {cond}", size(&te)))
        } else {
            verdict(Kind::Depends, "comparison with a p-series", format!("the terms behave like {}, which is summable exactly when {cond}", size(&te)))
        };
        o.condition = Some(cond);
        return Some(o);
    };
    let m1 = Rat::from(-1);
    let absolute = th < m1 || th == m1 && beta < -1;
    let to_zero = th.is_neg() || th.is_zero() && beta < 0;
    let size = size(&Expr::rat(th.clone()));
    if absolute {
        let test = if th < m1 { "comparison with a p-series" } else { "integral test" };
        return Some(verdict(Kind::Absolute, test, format!("the terms behave like {size}, and the sum of those is finite")));
    }
    if s.alternating && s.osc {
        return None;
    }
    if !to_zero {
        return Some(verdict(Kind::Diverges, "term test", format!("the terms behave like {size}{}, so they do not tend to 0", if s.alternating || s.osc { " in size" } else { "" })));
    }
    if s.alternating {
        return Some(verdict(Kind::Conditional, "alternating series test", format!("the signs alternate and the sizes, which behave like {size}, eventually decrease to 0; without the signs the series diverges")));
    }
    if s.osc {
        return Some(verdict(Kind::Conditional, "Dirichlet test", format!("partial sums of the oscillating factor stay bounded and the other factor, which behaves like {size}, eventually decreases to 0; the absolute values are not summable")));
    }
    let test = if th == m1 { "integral test" } else { "comparison with a p-series" };
    Some(verdict(Kind::Diverges, test, format!("the terms keep one sign and behave like {size}, and the sum of those is infinite")))
}
/// a Log[p] + ... written so that Exp gives a product of powers
fn exp_expand(e: &Expr) -> Expr {
    let mut v: Vec<Expr> = vec![];
    for t in e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec()) {
        v.push(util::exp(&t));
    }
    let p = util::product(v);
    util::call("Log", &[&p])
}
/// Interval of convergence of sum_k f(k) as a power series in x.
#[derive(Clone, Debug)]
pub struct PowerSeries {
    pub center: Expr,
    /// `Infinity` allowed.
    pub radius: Expr,
    /// The set of real x with convergence, as an inequality in x.
    pub interval: Expr,
    pub left: Option<Convergence>,
    pub right: Option<Convergence>,
    pub reason: String,
    /// For other parameter values the series converges in more places.
    pub needs: Vec<Expr>,
}
pub fn power_series(f: &Expr, k: &Expr, x: &Expr) -> Result<PowerSeries, String> {
    crate::rf::with_budget(10_000_000, || series_inner(&util::falling(&util::tidy(f), k), k, x)).unwrap_or(Err("this series needs more work than the budget allows".into()))
}
fn series_inner(f: &Expr, k: &Expr, x: &Expr) -> Result<PowerSeries, String> {
    // split into coefficient(k) * (p x + q)^(m k + b)
    let fs = f.args_of("Times").map_or(vec![f.clone()], |v| v.to_vec());
    let (mut coef, mut slope, mut lin) = (vec![], Rat::zero(), None::<(RF, RF)>);
    for g in fs {
        if !g.contains(x) {
            coef.push(g);
            continue;
        }
        let (b, e) = g.base_exp();
        let mut c = Ctx::new(&[x, k]);
        let bad = || format!("{g} is not a power of a linear function of {x}, so this is not a power series");
        let r = c.read(&b, &[x, k]).ok_or_else(bad)?;
        let p = r.poly().filter(|p| p.degree(0) == 1 && !p.has_var(1)).ok_or_else(bad)?.coeffs(0);
        let (a1, a0): (RF, RF) = (p[1].clone().into(), p[0].clone().into());
        let center = a0.neg().div(&a1).unwrap();
        if lin.as_ref().is_some_and(|l| l.0 != center) {
            return Err("the powers have different centres, so this is not one power series".into());
        }
        let ex = c.read(&e, &[x, k]).ok_or_else(bad)?;
        let q = ex.poly().filter(|p| p.degree(1) <= 1 && !p.has_var(0)).ok_or_else(bad)?.coeffs(1);
        if let Some(m) = q.get(1) {
            slope = slope + m.as_constant().ok_or_else(bad)?;
        }
        // (a1 (x - c))^e contributes a1^e to the coefficient
        coef.push(util::pow(&c.expr(&a1), &e));
        lin = Some((center, RF::from(0)));
    }
    let (center, _) = lin.ok_or(format!("{x} does not appear in the series"))?;
    let m = slope.to_i64().filter(|m| *m > 0).ok_or(format!("the exponent of {x} must grow by a positive whole number with {k}"))?;
    let cc = Ctx::new(&[x, k]);
    let c0 = cc.expr(&center);
    if !c0.variables().is_empty() {
        return Err("the centre must be a number".into());
    }
    let g = util::product(coef);
    let mut r = Reader::new(k);
    let s = r.shape(&g).ok_or("the growth of the coefficients could not be determined")?;
    let inf = util::sym("Infinity");
    let mut needs = s.ser.lead().map_or(vec![], |l| vanishing(&r, l.1));
    endings(&g, k, &mut needs);
    let all = |radius: Expr, interval: Expr, reason: &str| Ok(PowerSeries { center: c0.clone(), radius, interval, left: None, right: None, reason: reason.into(), needs: needs.clone() });
    let lead = s.exp.lead().filter(|l| l.0.is_neg()).map(|l| (l.0.clone(), l.1.clone()));
    let mut rate = RF::from(0);
    if let Some((e, c)) = lead {
        let d = c.n.degree(0);
        let top = RF::new(c.n.lc(0), c.d.clone());
        let v = r.number(&top).ok_or("the growth of the coefficients could not be determined")?;
        if d > 0 || e < Rat::from(-1) {
            return if v < 0.0 {
                all(inf, util::sym("True"), "the coefficients shrink faster than any geometric sequence, so the ratio test gives convergence everywhere")
            } else {
                all(int(0), util::eq(x, &c0), "the coefficients grow faster than any geometric sequence, so the series converges only at its centre")
            };
        }
        if e == Rat::from(-1) {
            rate = c;
        }
    }
    let l = exp_expand(&r.ctx.expr(&rate));
    // radius = exp(-rate/m)
    let grown = util::exp(&l);
    let radius = util::pow(&grown, &Expr::frac(-1, m));
    let radius = util::tidy(&radius);
    let (lo, hi) = (util::expand(&util::sub(&c0, &radius)), util::expand(&util::add(&c0, &radius)));
    // At an end the power is (+-radius)^(m k + b); its size cancels the geometric part.
    let at = |sg: i64| {
        let y = util::powi(&int(sg), m);
        let geo = util::pow(&grown, &util::neg(k));
        let t = util::product(vec![g.clone(), geo, util::pow(&y, k)]);
        if !t.contains(k) {
            // a constant that `needs` keeps away from 0
            return verdict(Kind::Diverges, "term test", format!("every term equals {t}"));
        }
        convergence(&t, k)
    };
    let (left, right) = (at(-1), at(1));
    let holds = |c: &Convergence| match c.kind {
        Kind::Absolute | Kind::Conditional => Some(true),
        Kind::Diverges => Some(false),
        _ => None,
    };
    let (Some(a), Some(b)) = (holds(&left), holds(&right)) else {
        return Err(format!("the radius of convergence is {radius}, but the behaviour at an endpoint could not be decided"));
    };
    let op = |c: bool| Expr::sym(if c { "LessEqual" } else { "Less" });
    let interval = if a == b {
        Expr::call(if a { "LessEqual" } else { "Less" }, vec![lo.clone(), x.clone(), hi.clone()])
    } else {
        Expr::call("And", vec![Expr::apply(op(a), vec![lo.clone(), x.clone()]), Expr::apply(op(b), vec![x.clone(), hi.clone()])])
    };
    let word = |c: &Convergence| match c.kind {
        Kind::Absolute => "converges absolutely",
        Kind::Conditional => "converges conditionally",
        _ => "diverges",
    };
    let reason = format!("the ratio test gives radius {radius}; at {x} = {lo} the series {} ({}), at {x} = {hi} it {} ({})", word(&left), left.test, word(&right), right.test);
    Ok(PowerSeries { center: c0, radius, interval, left: Some(left), right: Some(right), reason, needs })
}
#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;
    #[test]
    fn verdicts() {
        use Kind::*;
        let k = util::sym("k");
        for (s, want) in [
            ("1/k", Diverges),
            ("1/k^2", Absolute),
            ("(-1)^k/k", Conditional),
            ("(-1)^k/Sqrt[k]", Conditional),
            ("(-1)^k k/(k+1)", Diverges),
            ("1/(k Log[k])", Diverges),
            ("1/(k Log[k]^2)", Absolute),
            ("(-1)^k Log[k]/k", Conditional),
            ("Log[k]/k^2", Absolute),
            ("2^k/k!", Absolute),
            ("k!/k^k", Absolute),
            ("k^k/(k! E^k)", Diverges),
            ("k^k/(k! 3^k)", Absolute),
            ("k^k/(k! 2^k)", Diverges),
            ("Sin[1/k]", Diverges),
            ("Sin[1/k]^2", Absolute),
            ("1-Cos[1/k]", Absolute),
            ("1/k-Sin[1/k]", Absolute),
            ("Sin[k]/k", Conditional),
            ("Sin[k]/k^2", Absolute),
            ("Cos[Pi k]/k", Conditional),
            ("Exp[-Sqrt[k]]", Absolute),
            ("(1-1/k)^(k^2)", Absolute),
            ("(1+1/k)^k", Diverges),
            ("Binomial[2k,k]/4^k", Diverges),
            ("(-1)^k Binomial[2k,k]/4^k", Conditional),
            ("Binomial[2k,k]/(k 4^k)", Absolute),
            ("Binomial[2k,k]/5^k", Absolute),
            ("Sqrt[k+1]-Sqrt[k]", Diverges),
            ("(Sqrt[k+1]-Sqrt[k])/k", Absolute),
            ("k^(1/k)-1", Diverges),
            ("(k^(1/k)-1)^2", Absolute),
            ("Log[1+1/k^2]", Absolute),
            ("ArcTan[k]/k^2", Absolute),
            ("ArcTan[k]/k", Diverges),
            ("1/Log[k]^k", Unknown),
            ("k^2/2^k", Absolute),
            ("(3k^2+1)/(k^4-k)", Absolute),
            ("1/k + (-1)^k/k", Diverges),
            ("Tan[k]", Unknown),
            ("1/(k Log[k] Log[Log[k]])", Unknown),
            ("1/k^p", Depends),
            ("1/k^(1+1/k)", Diverges),
        ] {
            let c = convergence(&parse(s).unwrap(), &k);
            assert_eq!(c.kind, want, "{s}: {c:?}");
        }
    }
    #[test]
    fn intervals() {
        let (k, x) = (util::sym("k"), util::sym("x"));
        for (s, r, i) in [
            ("x^k", "1", "-1 < x < 1"),
            ("x^k/k", "1", "-1 <= x && x < 1"),
            ("x^k/k^2", "1", "-1 <= x <= 1"),
            ("x^k/k!", "Infinity", "True"),
            ("k! x^k", "0", "x == 0"),
            ("(x-2)^k/(k 3^k)", "3", "-1 <= x && x < 5"),
            ("Binomial[2k,k] x^k", "1/4", "-1/4 <= x && x < 1/4"),
            ("x^(2k)/4^k", "2", "-2 < x < 2"),
            ("(-1)^k x^(2k+1)/(2k+1)", "1", "-1 <= x <= 1"),
            ("k^k x^k/k!", "1/E", "-1/E <= x && x < 1/E"),
            ("(2x+1)^k/k", "1/2", "-1 <= x && x < 0"),
        ] {
            let p = power_series(&parse(s).unwrap(), &k, &x).unwrap_or_else(|e| panic!("{s}: {e}"));
            assert_eq!(p.radius.to_string(), r, "{s}");
            assert_eq!(p.interval.to_string(), i, "{s}: {}", p.reason);
        }
        assert!(power_series(&parse("Sin[x]^k").unwrap(), &k, &x).is_err());
    }
}
