//! Fourier transforms and Fourier series.
//!
//! Convention: F(w) = 1/Sqrt[2 Pi] * integral of f(t) E^(I w t) over the real line, and
//! f(t) = 1/Sqrt[2 Pi] * integral of F(w) E^(-I w t). `fourier_with` gives the family
//! Sqrt[|b|/(2 Pi)^(1-a)] * integral of f(t) E^(I b w t); (0, 1) is the default and
//! (0, -2 Pi) is the one common in signal processing.
use crate::apart::{apart, split, Piece};
use crate::num::{self, C};
use crate::outcome::Outcome;
use crate::pieces::{cut, samples, Segment};
use crate::quasi::{cx_expr, factorial, quasi, Cx, ExpTerm};
use crate::rf::{with_budget, Ctx, RF};
use crate::util::{self, add, call, div, exp, mul, n as int, neg, pow, powi, sqrt, sub, sym};
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};
use std::f64::consts::PI;

/// norm * amp * c * E^(I phase)
struct Wave {
    norm: Expr,
    amp: Expr,
    c: Cx,
    phase: RF,
}
struct Work {
    ctx: Ctx,
    waves: Vec<Wave>,
    /// Finished parts: impulses and table entries.
    extra: Vec<Expr>,
    conds: Vec<Expr>,
    /// Real poles of single terms, with their order.
    poles: Vec<(Expr, i64)>,
}
fn factors(e: &Expr) -> Vec<Expr> {
    e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec())
}
fn terms(e: &Expr) -> Vec<Expr> {
    let e = util::expand(e);
    e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec())
}
fn root2pi() -> Expr {
    pow(&mul(&int(2), &sym("Pi")), &Expr::frac(-1, 2))
}
fn half_pi() -> Expr {
    sqrt(&div(&sym("Pi"), &int(2)))
}
/// Sign of a real parameter expression at positive parameters; 0 only if it is zero.
fn sign(e: &Expr) -> Option<i32> {
    if e.is_int(0) {
        return Some(0);
    }
    let v = num::eval(e, &samples(e, &[]))?;
    (v.1 == 0.0 && v.0 != 0.0).then(|| v.0.signum() as i32)
}
fn positive(e: &Expr) -> Option<Expr> {
    (!e.variables().is_empty()).then(|| call("Greater", &[e, &int(0)]))
}
/// d^k/dw^k DiracDelta[w + a]
fn impulse(arg: &Expr, k: i64) -> Expr {
    let d = sym("DiracDelta");
    let h = if k == 0 { d } else { Expr::apply(Expr::call("Derivative", vec![int(k)]), vec![d]) };
    // DiracDelta is even; keep w with a plus sign
    Expr::apply(h, vec![arg.clone()])
}
/// Antiderivative of t^p e^(m t), without the exponential, at t = b.
fn primitive(p: i64, m: &Cx, b: &RF) -> Option<Cx> {
    if m.is_zero() {
        return Some(Cx::real(b.powi(p + 1)?.mul(&Rat::frac(1, p + 1).into())));
    }
    let mi = m.inv()?;
    let (mut s, mut c, mut k) = (Cx::int(0), Rat::one(), mi.clone());
    for i in 0..=p {
        s = s.add(&k.mul(&Cx::real(b.powi(p - i)?.mul(&c.clone().into()))));
        c = c * Rat::from(-(p - i));
        k = k.mul(&mi);
    }
    Some(s)
}
impl Work {
    fn read(&mut self, e: &Expr) -> Result<RF, String> {
        self.ctx.read(e, &[]).ok_or(format!("{e} is not supported here"))
    }
    /// Integral of c t^p e^(l t) e^(i w t) over one segment; w is variable 0.
    fn segment(&mut self, s: &Segment, x: &ExpTerm) -> Result<(), String> {
        let m = Cx { re: x.l.re.clone(), im: x.l.im.add(&RF::var(0)) };
        let lr = self.ctx.expr(&x.l.re);
        let p = match factorial(&x.p) {
            Some(p) => p,
            None => return self.gamma(s, x),
        };
        for (end, side) in [(&s.hi, 1), (&s.lo, -1)] {
            match end {
                Some(b) => {
                    let b = self.read(b)?;
                    let v = primitive(p, &m, &b).ok_or("division by zero")?.mul(&x.c);
                    let amp = exp(&mul(&lr, &self.ctx.expr(&b)));
                    self.push(root2pi(), amp, if side > 0 { v } else { v.neg() }, m.im.mul(&b));
                }
                None => {
                    let g = sign(&lr).ok_or(format!("the sign of {lr} is not known"))? * side;
                    if g > 0 {
                        return Err("the function grows exponentially, so it has no Fourier transform".into());
                    }
                    if g < 0 {
                        self.conds.extend(positive(&if side > 0 { neg(&lr) } else { lr.clone() }));
                        continue;
                    }
                    // Pi (-i)^p delta^(p)(w + b) from the end at infinity
                    let k = x.c.mul(&Cx::i().neg().powi(p).unwrap());
                    let arg = add(&self.ctx.vars[0], &self.ctx.expr(&x.l.im));
                    self.extra.push(util::product(vec![half_pi(), cx_expr(&self.ctx, &k), impulse(&arg, p)]));
                }
            }
        }
        Ok(())
    }
    /// t^p e^(l t) on t > 0 with a power that is not a whole number.
    fn gamma(&mut self, s: &Segment, x: &ExpTerm) -> Result<(), String> {
        let (p, l) = (self.ctx.expr(&x.p), self.ctx.expr(&x.l.re));
        if s.hi.is_some() || !s.lo.as_ref().is_some_and(|b| b.is_int(0)) || sign(&l) != Some(-1) || x.p.constant().is_some_and(|p| p <= Rat::from(-1)) {
            return Err(format!("no rule for the power t^({p}) here"));
        }
        self.conds.extend(positive(&neg(&l)));
        let p1 = add(&p, &int(1));
        self.conds.extend(positive(&p1));
        let m = sub(&neg(&l), &mul(&sym("I"), &add(&self.ctx.vars[0], &self.ctx.expr(&x.l.im))));
        self.extra.push(util::product(vec![root2pi(), cx_expr(&self.ctx, &x.c), call("Gamma", &[&p1]), pow(&m, &neg(&p1))]));
        Ok(())
    }
    fn push(&mut self, norm: Expr, amp: Expr, c: Cx, phase: RF) {
        if c.is_zero() || amp.is_int(0) {
            return;
        }
        match self.waves.iter_mut().find(|w| w.norm == norm && w.amp == amp && w.phase == phase) {
            Some(w) => w.c = w.c.add(&c),
            None => self.waves.push(Wave { norm, amp, c, phase }),
        }
    }
    /// t^p e^(-a t^2 + l t + c0) over the whole line.
    fn gauss(&mut self, a: &RF, x: &ExpTerm, c0: &Expr) -> Result<(), String> {
        let ae = self.ctx.expr(a);
        if sign(&ae) != Some(1) {
            return Err("the function grows too fast to have a Fourier transform".into());
        }
        self.conds.extend(positive(&ae));
        let p = factorial(&x.p).ok_or("no rule for this power times a Gaussian")?;
        // d/dm of e^(m^2/(4a)) brings down m/(2a)
        let m = Cx { re: x.l.re.clone(), im: x.l.im.add(&RF::var(0)) };
        let h = a.mul(&RF::from(2)).inv().unwrap();
        // polynomial in m, lowest first
        let mut q = vec![RF::from(1)];
        for _ in 0..p {
            let mut r = vec![RF::from(0); q.len() + 1];
            for (i, c) in q.iter().enumerate() {
                if i > 0 {
                    r[i - 1] = r[i - 1].add(&c.mul(&RF::from(i as i64)));
                }
                r[i + 1] = r[i + 1].add(&c.mul(&h));
            }
            q = r;
        }
        let v = q.iter().rev().fold(Cx::int(0), |s, c| s.mul(&m).add(&Cx::real(c.clone())));
        let h2 = h.mul(&Rat::frac(1, 2).into());
        let re = m.re.mul(&m.re).sub(&m.im.mul(&m.im)).mul(&h2);
        let w = self.ctx.clone();
        let spread = |r: &RF| util::expand(&Expr::call("Plus", vec![w.expr(r), int(0)]));
        let amp = exp(&add(c0, &if m.re.is_zero() { w.expr(&re) } else { spread(&re) }));
        self.push(pow(&mul(&int(2), &ae), &Expr::frac(-1, 2)), amp, v.mul(&x.c), m.re.mul(&m.im).mul(&h));
        Ok(())
    }
    /// c e^(i b t) R(t) for rational R; t is variable `tv`.
    fn rational(&mut self, r: &RF, x: &ExpTerm, tv: usize) -> Result<(), String> {
        if !x.p.is_zero() || !x.l.re.is_zero() {
            return Err("no rule for this product".into());
        }
        let (quo, ps) = apart(r, tv).ok_or("partial fractions failed")?;
        let ps: Vec<Piece> = ps.into_iter().flat_map(|p| split(&mut self.ctx, p, tv)).collect();
        let whole = Segment { lo: None, hi: None, f: int(0) };
        for (i, c) in quo.iter().enumerate().filter(|c| !c.1.is_zero()) {
            self.segment(&whole, &ExpTerm { c: x.c.mul(&Cx::real(c.clone())), p: RF::from(i as i64), l: x.l.clone() })?;
        }
        let w = RF::var(0).add(&x.l.im);
        let we = self.ctx.expr(&w);
        for q in &ps {
            let m = q.power as i64;
            if let Some((a, c)) = q.linear(tv) {
                // principal value: integral of e^(i w t)/(t+a)^m = i Pi Sign[w] (i w)^(m-1)/(m-1)! e^(-i a w)
                let k = Cx::i().powi(m).unwrap().mul(&Cx::real(w.powi(m - 1).unwrap().mul(&c).mul(&Rat::from(Int::factorial(m as u64 - 1)).recip().into())));
                self.push(half_pi(), call("Sign", &[&we]), k.mul(&x.c), a.neg().mul(&w));
                self.poles.push((self.ctx.expr(&a.neg()), m));
                continue;
            }
            if q.q.degree(tv) != 2 {
                return Err("the denominator has a factor of degree above 2 that does not split over the rationals".into());
            }
            let co = q.q.coeffs(tv);
            let l: RF = co[2].clone().into();
            let u = RF::from(co[1].clone()).div(&l).unwrap().mul(&Rat::frac(-1, 2).into());
            let v2 = RF::from(co[0].clone()).div(&l).unwrap().sub(&u.mul(&u));
            // square roots inside can make it a plain number
            let ve = util::tidy(&util::expand(&self.ctx.expr(&v2)));
            match sign(&ve) {
                Some(1) => {}
                _ => return Err("the denominator has irrational real zeros".into()),
            }
            let root = crate::sums::root_of(&ve).0;
            self.conds.extend(if root.args_of("Power").is_some() { positive(&ve) } else { positive(&root) });
            // I_m = Pi e^(-v x) P_m(v, x) with x = |w|; I_(m+1) = -1/(2 m v) dI_m/dv
            let (vi, xi) = (self.ctx.vars.len() + 1, self.ctx.vars.len() + 2);
            let (vv, xx) = (RF::var(vi), RF::var(xi));
            let mut p = vv.inv().unwrap();
            for j in 1..m {
                p = p.derivative(vi).sub(&xx.mul(&p)).div(&vv.mul(&RF::from(-2 * j))).unwrap();
            }
            let odd = p.derivative(xi).sub(&vv.mul(&p));
            let (rv, rx) = (self.read(&root)?, self.read(&call("Abs", &[&we]))?);
            let back = |f: &RF| f.subst_rf(xi, &rx).and_then(|f| f.subst_rf(vi, &rv)).ok_or("division by zero".to_string());
            let lm = l.powi(m).unwrap();
            let n1 = q.num.get(1).cloned().unwrap_or(RF::from(0)).div(&lm).unwrap();
            let n0 = q.num[0].div(&lm).unwrap().add(&n1.mul(&u));
            let amp = exp(&neg(&mul(&root, &call("Abs", &[&we]))));
            let phase = u.mul(&w);
            self.push(half_pi(), amp.clone(), x.c.mul(&Cx::real(back(&p)?.mul(&n0))), phase.clone());
            // integral of (t-u) ... = -i d/dw
            let c = Cx::i().neg().mul(&Cx::real(back(&odd)?.mul(&n1))).mul(&x.c);
            self.push(half_pi(), mul(&call("Sign", &[&we]), &amp), c, phase);
        }
        Ok(())
    }
    /// Known pairs f(a t) with a > 0.
    fn table(&mut self, x: &Expr, t: &Expr) -> Option<Expr> {
        let (c, g): (Vec<Expr>, Vec<Expr>) = factors(x).into_iter().partition(|f| !f.contains(t));
        let [g] = &g[..] else { return None };
        let w = self.ctx.vars[0].clone();
        let a = div(g.args().last()?, t);
        let abs = call("Abs", &[t]);
        let v = match (g.head_name()?, g.args()) {
            ("Sinc", _) if !a.contains(t) && sign(&a) == Some(1) => {
                let k = util::product(vec![half_pi(), Expr::frac(1, 2), powi(&a, -1)]);
                self.conds.extend(positive(&a));
                mul(&k, &sub(&call("Sign", &[&add(&w, &a)]), &call("Sign", &[&sub(&w, &a)])))
            }
            ("Sech", _) if !a.contains(t) && sign(&a) == Some(1) => {
                self.conds.extend(positive(&a));
                util::product(vec![half_pi(), powi(&a, -1), call("Sech", &[&util::product(vec![Expr::frac(1, 2), sym("Pi"), w, powi(&a, -1)])])])
            }
            ("Power", [b, p]) if *b == abs && p.as_rat().is_some_and(|p| p > Rat::from(-1) && p.is_neg()) => {
                // integral of |t|^p e^(i w t) = -2 Sin[p Pi/2] Gamma[p+1] |w|^(-p-1)
                let p1 = add(p, &int(1));
                util::product(vec![int(-2), root2pi(), call("Sin", &[&util::product(vec![Expr::frac(1, 2), sym("Pi"), p.clone()])]), call("Gamma", &[&p1]), pow(&call("Abs", &[&w]), &neg(&p1))])
            }
            _ => return None,
        };
        Some(mul(&util::product(c), &v))
    }
    fn whole_line(&mut self, x: &Expr, t: &Expr) -> Result<(), String> {
        let fs = factors(x);
        if let Some(i) = fs.iter().position(|f| f.head_name() == Some("DiracDelta")) {
            let c = crate::laplace::step_at(&fs[i].args()[0], t).ok_or("the impulse must have the form DiracDelta[t - c]")?;
            let mut g = fs.clone();
            g.remove(i);
            let c1 = self.read(&c)?;
            let v = util::subst(&util::product(g), t, &c);
            let v = crate::quasi::constant(&mut self.ctx, &v).ok_or("no rule for the factor of the impulse")?;
            self.push(root2pi(), int(1), v, c1.mul(&RF::var(0)));
            return Ok(());
        }
        // Gaussian factors
        let (mut a, mut lin, mut c0, mut rest) = (int(0), vec![], int(0), vec![]);
        for f in &fs {
            if let Some([b, e]) = f.args_of("Power") {
                if b.is_sym("E") {
                    let e = util::expand(e);
                    let q = util::tidy(&quod_check::diff(&quod_check::diff(&e, t).ok_or("no derivative rule")?, t).ok_or("no derivative rule")?);
                    let q = util::tidy(&util::expand(&q));
                    if !q.is_int(0) {
                        if q.contains(t) {
                            return Err(format!("no rule transforms {f}"));
                        }
                        a = sub(&a, &mul(&q, &Expr::frac(1, 2)));
                        let l = util::expand(&sub(&e, &util::product(vec![Expr::frac(1, 2), q, powi(t, 2)])));
                        c0 = add(&c0, &util::subst(&l, t, &int(0)));
                        lin.push(sub(&l, &util::subst(&l, t, &int(0))));
                        continue;
                    }
                }
            }
            rest.push(f.clone());
        }
        if !a.is_int(0) {
            let q = quasi(&mut self.ctx, &mul(&util::product(rest), &exp(&util::sum(lin))), t).ok_or(format!("no rule transforms {x}"))?;
            let a = self.read(&a)?;
            return q.iter().try_for_each(|y| self.gauss(&a, y, &c0));
        }
        // rational factor times waves
        let tv = self.ctx.index(t);
        let (mut r, mut o) = (Cx::int(1), vec![]);
        for f in &fs {
            match self.ctx.read(f, &[t]).map(Cx::real).or_else(|| complex(&mut self.ctx, f, t)) {
                Some(q) => r = r.mul(&q),
                None => o.push(f.clone()),
            }
        }
        if r.re.d.has_var(tv) || r.im.d.has_var(tv) {
            let q = quasi(&mut self.ctx, &util::product(o), t).ok_or(format!("no rule transforms {x}"))?;
            for y in &q {
                for (r, i) in [(&r.re, Cx::int(1)), (&r.im, Cx::i())].into_iter().filter(|r| !r.0.is_zero()) {
                    self.rational(r, &ExpTerm { c: y.c.mul(&i), ..y.clone() }, tv)?;
                }
            }
            return Ok(());
        }
        if let Some(v) = self.table(x, t) {
            self.extra.push(v);
            return Ok(());
        }
        let q = quasi(&mut self.ctx, x, t).ok_or(format!("no rule transforms {x}"))?;
        let whole = Segment { lo: None, hi: None, f: int(0) };
        q.iter().try_for_each(|y| self.segment(&whole, y))
    }
    fn run(&mut self, f: &Expr, t: &Expr) -> Result<(), String> {
        let tidy = util::tidy(&crate::laplace::standard(f, t));
        // terms without cuts keep the whole line, so that impulses and tables apply
        for x in terms(&tidy) {
            let special = x.any(&mut |y| y.args_of("Power").is_some_and(|p| p[0] == call("Abs", &[t]) && !p[1].contains(t)));
            if special || !crate::pieces::jumpy(&x, t) {
                self.whole_line(&x, t)?;
                continue;
            }
            let c = cut(&x, t, None, None)?;
            self.conds.extend(c.conditions);
            for s in &c.parts {
                if s.f.is_int(0) {
                    continue;
                }
                let q = quasi(&mut self.ctx, &util::tidy(&util::expand(&s.f)), t).ok_or(format!("no rule transforms {} on part of the line", s.f))?;
                q.iter().try_for_each(|y| self.segment(s, y))?;
            }
        }
        Ok(())
    }
    fn expr(&mut self) -> Expr {
        let mut out = std::mem::take(&mut self.extra);
        let mut w = std::mem::take(&mut self.waves);
        w.retain(|x| !x.c.is_zero());
        while !w.is_empty() {
            let x = w.remove(0);
            // 2/Sqrt[2 Pi] is written Sqrt[2/Pi]
            let place = |c: &Cx, trig: Expr, ctx: &Ctx| {
                let two = |r: &RF| r.n.terms().all(|t| t.1.is_int() && t.1.num().div_floor(&Int::from(2)).1.is_zero());
                let (c, norm) = if x.norm == root2pi() && two(&c.re) && two(&c.im) {
                    (c.mul(&Cx::real(Rat::frac(1, 2).into())), sqrt(&div(&int(2), &sym("Pi"))))
                } else {
                    (c.clone(), x.norm.clone())
                };
                util::product(vec![norm, x.amp.clone(), cx_expr(ctx, &c), trig])
            };
            if x.phase.is_zero() {
                out.push(place(&x.c, int(1), &self.ctx));
                continue;
            }
            let th = self.ctx.expr(&x.phase);
            match w.iter().position(|y| y.norm == x.norm && y.amp == x.amp && y.phase == x.phase.neg()) {
                Some(i) => {
                    let y = w.remove(i);
                    let (cc, cs) = (x.c.add(&y.c), Cx::i().mul(&x.c.sub(&y.c)));
                    let trig = |f: &str| call(f, &[&util::expand(&th)]);
                    if !cc.is_zero() {
                        out.push(place(&cc, trig("Cos"), &self.ctx));
                    }
                    if !cs.is_zero() {
                        out.push(place(&cs, trig("Sin"), &self.ctx));
                    }
                }
                None => out.push(place(&x.c, exp(&mul(&sym("I"), &th)), &self.ctx)),
            }
        }
        neat(&util::sum(out))
    }
}
/// A rational function of t with I in it, as real and imaginary parts.
fn complex(ctx: &mut Ctx, f: &Expr, t: &Expr) -> Option<Cx> {
    let plain = !f.any(&mut |x| x.contains(t) && x != t && !matches!(x.head_name(), Some("Plus" | "Times" | "Power")));
    if plain { crate::quasi::constant(ctx, f) } else { None }
}
/// Gather square roots of 2 and Pi in one of the usual forms, such as Sqrt[2/Pi].
fn neat(x: &Expr) -> Expr {
    if x.args_of("Plus").is_some() {
        return util::sum(x.args().iter().map(neat).collect());
    }
    // the square of the constant factor is q Pi^p
    let (mut q, mut p, mut negative, mut roots, mut rest) = (Rat::one(), 0i64, false, false, vec![]);
    for f in factors(x) {
        let (b, e) = f.base_exp();
        let e = e.as_rat().map(|e| e * Rat::from(2)).filter(|e| e.is_int()).and_then(|e| e.to_i64()).filter(|e| e.abs() < 20);
        let (c, t) = util::coeff(&b);
        let k = if t.is_int(1) { Some(0) } else if t.is_sym("Pi") { Some(1) } else if t.base_exp() == (sym("Pi"), int(-1)) { Some(-1) } else { None };
        match (e, k) {
            (Some(e), Some(k)) if !c.is_zero() && (e % 2 == 0 || !c.is_neg()) => {
                q = q * c.pow(e);
                p += k * e;
                negative ^= c.is_neg() && e % 4 != 0;
                roots |= e % 2 != 0;
            }
            _ => rest.push(f),
        }
    }
    if !roots {
        return x.clone();
    }
    let pi = sym("Pi");
    let root = |r: Rat| {
        let s = sqrt(&Expr::rat(r));
        s.as_rat()
    };
    let odd = p.rem_euclid(2) != 0;
    // (rational inside the root, power of Pi inside the root)
    let forms: &[(i64, i64, i64)] = if odd { &[(1, 1, 1), (2, 1, -1), (1, 1, -1), (1, 2, 1), (2, 1, 1), (1, 2, -1)] } else { &[(1, 1, 0), (2, 1, 0)] };
    let mut best: Option<(i64, Expr)> = None;
    for (a, b, k) in forms {
        let Some(c) = root(&q / &Rat::frac(*a, *b)) else { continue };
        let m = (p - k) / 2;
        let size = c.num().bits() as i64 + c.den().bits() as i64 + 3 * m.abs();
        if best.as_ref().is_none_or(|b| size < b.0) {
            let r = if *a == 1 && *k == -1 { pow(&mul(&int(*b), &pi), &Expr::frac(-1, 2)) } else { sqrt(&mul(&Expr::frac(*a, *b), &powi(&pi, *k))) };
            best = Some((size, util::product(vec![Expr::rat(if negative { -c } else { c }), powi(&pi, m), r])));
        }
    }
    let Some((_, c)) = best else { return x.clone() };
    rest.insert(0, c);
    util::product(rest)
}
fn has_impulse(e: &Expr) -> bool {
    e.any(&mut |x| x.is_sym("DiracDelta"))
}
/// Integral over the line by half-periods, with repeated averaging of the partial sums.
/// `off` moves the path off the real axis; the mean over +off and -off is the principal value.
fn numeric(f: &Expr, t: &Expr, w0: f64, env: &[(Expr, C)], off: f64) -> Option<C> {
    let parts = cut(f, t, None, None).ok()?.parts;
    let cuts: Vec<f64> = parts.iter().filter_map(|p| p.hi.as_ref().and_then(|h| num::eval(h, env)).map(|c| c.0)).collect();
    if off != 0.0 && !cuts.is_empty() {
        return None;
    }
    let g = |x: f64| {
        let mut e = env.to_vec();
        e.push((t.clone(), C(x, off)));
        let i = cuts.iter().filter(|c| **c < x).count();
        Some(num::eval(&parts[i].f, &e)? * C(-w0 * off, w0 * x).exp())
    };
    let step = PI / w0.abs();
    let mut total = C::re(0.0);
    for side in [1.0, -1.0] {
        let mut s = C::re(0.0);
        let mut v = vec![];
        for i in 0..34 {
            let (a, b) = (i as f64 * step, (i + 1) as f64 * step);
            let mut p: Vec<f64> = cuts.iter().map(|c| c * side).filter(|c| *c > a && *c < b).collect();
            p.extend([a, (a + b) / 2.0, b]);
            p.sort_by(f64::total_cmp);
            for q in p.windows(2) {
                s = s + num::integral(&|x| g(side * x), q[0], q[1])?;
            }
            v.push(s);
        }
        let avg = |mut v: Vec<C>| {
            while v.len() > 1 {
                v = v.windows(2).map(|w| (w[0] + w[1]).scale(0.5)).collect();
            }
            v[0]
        };
        let (x, y) = (avg(v[8..33].to_vec()), avg(v[9..].to_vec()));
        if !num::close(x, y, 1e-7) {
            return None;
        }
        total = total + y;
    }
    Some(total.scale(1.0 / (2.0 * PI).sqrt()))
}
fn check(f: &Expr, v: &Expr, t: &Expr, w: &Expr, conds: &[Expr], principal: bool) -> Option<bool> {
    if has_impulse(f) || f.variables().len() > 4 {
        return None;
    }
    // impulses in the result sit at isolated points
    let v = util::tidy(&strip(v));
    let mut env = samples(f, &[t]);
    if conds.iter().any(|c| num::truth(c, &env) == Some(false)) {
        return None;
    }
    let mut seen = false;
    for w0 in [1.17, -0.69] {
        // another complex pole closer than the shift would spoil one of the two paths
        let shifts: &[f64] = if principal { &[0.3, 0.1] } else { &[0.0] };
        let got: Vec<C> = shifts.iter().filter_map(|h| numeric(f, t, w0, &env, *h).zip(numeric(f, t, w0, &env, -h)).map(|(a, b)| (a + b).scale(0.5))).collect();
        if got.is_empty() {
            continue;
        }
        env.push((w.clone(), C::re(w0)));
        let want = num::eval(&v, &env)?;
        env.pop();
        if !got.iter().any(|g| num::close(*g, want, 1e-5)) {
            return Some(false);
        }
        seen = true;
    }
    seen.then_some(true)
}
fn strip(e: &Expr) -> Expr {
    match e.node() {
        Node::Fn(h, _) if h.is_sym("DiracDelta") || h.args() == [sym("DiracDelta")] => int(0),
        Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(strip).collect()),
        _ => e.clone(),
    }
}
fn ready(t: &Expr, w: &Expr, f: &Expr) -> Result<(), String> {
    if t.as_sym().is_none() || w.as_sym().is_none() || t == w || f.contains(w) {
        return Err("the two variables must be different symbols, and the function may not contain the new one".into());
    }
    Ok(())
}
/// FourierTransform[f, t, w] in the convention at the top of this file.
pub fn fourier(f: &Expr, t: &Expr, w: &Expr) -> Outcome {
    let read = format!("Fourier transform of {f}: 1/Sqrt[2 Pi] times the integral of ({f}) E^(I*{w}*{t}) for {t} from -Infinity to Infinity");
    if let Err(e) = ready(t, w, f) {
        return Outcome::refused(e).read(read);
    }
    let r = with_budget(20_000_000, || {
        let mut k = Work { ctx: Ctx::new(&[w]), waves: vec![], extra: vec![], conds: vec![], poles: vec![] };
        k.run(f, t).map(|_| {
            let e = k.expr();
            (e, k.conds, k.poles)
        })
    });
    let (v, conds, poles) = match r {
        None => return Outcome::refused("this transform needs more work than the budget allows").read(read),
        Some(Err(e)) => return Outcome::refused(e).read(read),
        Some(Ok(x)) => x,
    };
    // does the function die out at both ends?
    let env = samples(f, &[t]);
    let size = |x: f64| num::eval(f, &[&env[..], &[(t.clone(), C::re(x))]].concat()).map(|v| v.abs());
    let decays = [1.1e4, -1.1e4].iter().all(|x| size(*x).is_some_and(|v| v < 0.05));
    let spread = has_impulse(&v) || !decays && size(1.1e4).is_some() && size(-1.1e4).is_some();
    let mut o = Outcome::exact(v.clone(), "each piece was integrated by an exact rule").note("convention: f = 1/Sqrt[2 Pi] times the integral of F E^(-I w t) recovers the function");
    if spread {
        o.reason = "each piece was integrated by an exact rule, in the sense of distributions where the function does not decay".into();
    }
    // poles of single terms may cancel in the whole function
    let real = |p: &Expr| {
        let at = |h: f64| {
            let x = num::eval(p, &env)?.0 + h;
            num::eval(f, &[&env[..], &[(t.clone(), C::re(x))]].concat()).map(|v| v.abs())
        };
        !at(1e-3).zip(at(1e-4)).is_some_and(|(a, b)| b < 2.0 * a + 1.0)
    };
    let hit: Vec<i64> = poles.iter().filter(|p| real(&p.0)).map(|p| p.1).collect();
    let principal = !hit.is_empty();
    match check(f, &v, t, w, &conds, principal) {
        Some(true) if spread => o = o.note("cross-check: this integral does not converge by itself; numerical integration with the ends averaged out agrees away from any impulses"),
        Some(true) if principal => o = o.note("cross-check: numerical integration along paths just above and below the pole, averaged, gives the same value"),
        Some(true) => o = o.note("cross-check: integrating numerically gives the same value"),
        Some(false) => return Outcome::refused("internal check failed: numerical integration disagrees with the rule-based result").read(read),
        None => {}
    }
    let mut seen: Vec<Expr> = vec![];
    conds.into_iter().for_each(|c| if !seen.contains(&c) { seen.push(c) });
    if hit.iter().any(|m| *m > 1) {
        o = o.note("the function has a multiple pole on the real line, where its integral is infinite; the answer is the finite part, a distribution");
    } else if principal {
        o = o.note("the function has a pole on the real line; the integral is taken as a principal value there");
    }
    o.when(seen).read(read)
}
/// InverseFourierTransform[F, w, t]: the forward transform at -t.
pub fn inverse_fourier(f: &Expr, w: &Expr, t: &Expr) -> Outcome {
    let mut o = fourier(f, w, t).read(format!("inverse Fourier transform of {f}: 1/Sqrt[2 Pi] times the integral of ({f}) E^(-I*{w}*{t}) for {w} from -Infinity to Infinity"));
    o.value = o.value.map(|v| even_impulses(&util::subst(&v, t, &neg(t))));
    if o.value.is_some() {
        o.reason = "the inverse transform is the forward transform with t replaced by -t, integrated by exact rules".into();
        o.notes.retain(|n| !n.starts_with("convention"));
    }
    o
}
/// FourierTransform with FourierParameters -> {a, b}.
pub fn fourier_with(f: &Expr, t: &Expr, w: &Expr, a: &Expr, b: &Expr) -> Outcome {
    let sg = match sign(b) {
        Some(s) if s != 0 && b.variables().is_empty() => s,
        _ => return Outcome::refused("the second Fourier parameter must be a nonzero real number"),
    };
    let mut o = fourier(f, t, w);
    let size = if sg < 0 { neg(b) } else { b.clone() };
    let two = mul(&int(2), &sym("Pi"));
    // sqrt(2 Pi) Sqrt[|b|/(2 Pi)^(1-a)] = Sqrt[|b|] (2 Pi)^(a/2)
    let k = mul(&sqrt(&size), &pow(&two, &mul(a, &Expr::frac(1, 2))));
    o.value = o.value.map(|v| neat(&even_impulses(&util::tidy(&util::expand(&mul(&k, &util::subst(&v, w, &mul(b, w))))))));
    o.notes.retain(|n| !n.starts_with("convention"));
    o.note(format!("convention: Sqrt[Abs[b]/(2 Pi)^(1-a)] times the integral of f E^(I b w t) with a = {a}, b = {b}"))
}
/// DiracDelta[-w - a] = DiracDelta[w + a]; DiracDelta[c w] = DiracDelta[w]/|c|.
fn even_impulses(e: &Expr) -> Expr {
    fn go(e: &Expr) -> Expr {
        let Node::Fn(h, a) = e.node() else { return e.clone() };
        let order = if h.is_sym("DiracDelta") { Some(0) } else if h.args() == [sym("DiracDelta")] { h_order(h) } else { None };
        if let (Some(k), [x]) = (order, &a[..]) {
            let ts = terms(x);
            // scale so that the first term with a variable has coefficient 1
            let lead = ts.iter().find(|t| !t.variables().is_empty()).cloned().unwrap_or(int(1));
            let (c, _) = numeric_factor(&lead);
            if let Some(s) = sign(&c).filter(|s| *s != 0) {
                let size = if s < 0 { neg(&c) } else { c.clone() };
                let arg = util::sum(ts.iter().map(|t| div(t, &c)).collect());
                // delta^(k)(c u) = delta^(k)(u)/(|c| c^k)
                return util::product(vec![powi(&size, -1), powi(&c, -k), impulse(&arg, k)]);
            }
        }
        Expr::apply(h.clone(), a.iter().map(go).collect())
    }
    util::tidy(&go(e))
}
fn h_order(h: &Expr) -> Option<i64> {
    let Node::Fn(d, _) = h.node() else { return None };
    d.args_of("Derivative")?.first()?.as_i64()
}
fn numeric_factor(e: &Expr) -> (Expr, Expr) {
    let (a, b): (Vec<Expr>, Vec<Expr>) = factors(e).into_iter().partition(|x| x.variables().is_empty());
    (util::product(a), util::product(b))
}

// ----- Fourier series -----

/// f(t) = a0/2 + sum over n >= 1 of a(n) Cos[n w t] + b(n) Sin[n w t].
#[derive(Clone, Debug)]
pub struct FourierSeries {
    pub t: Expr,
    pub n: Expr,
    /// 2 Pi / period
    pub omega: Expr,
    pub a0: Expr,
    pub a: Expr,
    pub b: Expr,
    /// (n, a_n, b_n) where the general formula divides by zero.
    pub special: Vec<(i64, Expr, Expr)>,
    /// Points in the period where f jumps, with the average the series converges to there.
    pub jumps: Vec<(Expr, Expr)>,
    pub conditions: Vec<Expr>,
}
impl FourierSeries {
    fn coefficient(&self, k: i64) -> (Expr, Expr) {
        if let Some(s) = self.special.iter().find(|s| s.0 == k) {
            return (s.1.clone(), s.2.clone());
        }
        let at = |e: &Expr| util::tidy(&util::expand(&util::subst(e, &self.n, &int(k))));
        (at(&self.a), at(&self.b))
    }
    fn wave(&self, k: &Expr, a: &Expr, b: &Expr) -> Expr {
        let x = util::product(vec![k.clone(), self.omega.clone(), self.t.clone()]);
        add(&mul(a, &call("Cos", &[&x])), &mul(b, &call("Sin", &[&x])))
    }
    /// The partial sum up to n = top.
    pub fn partial(&self, top: i64) -> Expr {
        let mut v = vec![mul(&self.a0, &Expr::frac(1, 2))];
        for k in 1..=top {
            let (a, b) = self.coefficient(k);
            v.push(self.wave(&int(k), &a, &b));
        }
        util::sum(v)
    }
    /// The whole series, with exceptional terms written out first.
    pub fn expr(&self) -> Expr {
        let top = self.special.iter().map(|s| s.0).max().unwrap_or(0);
        let g = self.wave(&self.n, &self.a, &self.b);
        let head = self.partial(top);
        if g.is_int(0) {
            return head;
        }
        add(&head, &call("Sum", &[&g, &Expr::list(vec![self.n.clone(), int(top + 1), sym("Infinity")])]))
    }
}
/// Cos[Pi (a n + b)] and Sin for whole n.
fn trig_at(ctx: &Ctx, th: &RF, n: &Expr) -> (Expr, Expr) {
    let c = th.n.coeffs(0);
    let pi = ctx.vars[1].clone();
    let den: RF = th.d.clone().into();
    let part = |i: usize| c.get(i).map_or(RF::from(0), |p| RF::from(p.clone()).div(&den).unwrap());
    let (al, be) = (ctx.expr(&part(1)), ctx.expr(&part(0)));
    let turns = util::tidy(&div(&al, &pi));
    if let Some(k) = turns.as_i64() {
        // e^(i Pi k n) = (-1)^n or 1
        let s = if k % 2 == 0 { int(1) } else { pow(&int(-1), n) };
        return (mul(&s, &call("Cos", &[&be])), mul(&s, &call("Sin", &[&be])));
    }
    let x = add(&mul(&al, n), &be);
    (call("Cos", &[&x]), call("Sin", &[&x]))
}
/// sum of c_i e_i, with a shared factor taken out.
fn gather(v: Vec<(Expr, RF)>, ctx: &Ctx) -> Expr {
    let v: Vec<(Expr, RF)> = v.into_iter().filter(|x| !x.1.is_zero()).collect();
    let Some(c) = v.first().map(|x| x.1.clone()) else { return int(0) };
    let r: Option<Vec<Rat>> = v.iter().map(|x| x.1.div(&c)?.constant()).collect();
    match r {
        Some(r) if v.len() > 1 => mul(&ctx.expr(&c), &util::sum(v.iter().zip(r).map(|(x, r)| mul(&Expr::rat(r), &x.0)).collect())),
        _ => util::sum(v.into_iter().map(|(e, c)| mul(&ctx.expr(&c), &e)).collect()),
    }
}
/// Fourier series of f on lo < t < hi, continued periodically.
pub fn fourier_series(f: &Expr, t: &Expr, lo: &Expr, hi: &Expr, n: &Expr) -> Result<FourierSeries, String> {
    if t.as_sym().is_none() || n.as_sym().is_none() || t == n || f.contains(n) {
        return Err("the variable and the index must be different symbols".into());
    }
    if [lo, hi].iter().any(|e| e.contains(t) || e.contains(n) || e.any(&mut |x| x.is_sym("Infinity") || x.is_sym("I"))) {
        return Err("the ends of the period must be finite real constants".into());
    }
    if f.any(&mut |x| x.is_sym("I")) {
        return Err("only real functions are supported here".into());
    }
    with_budget(20_000_000, || series(f, t, &util::tidy(lo), &util::tidy(hi), n)).unwrap_or(Err("this series needs more work than the budget allows".into()))
}
fn series(f: &Expr, t: &Expr, lo: &Expr, hi: &Expr, n: &Expr) -> Result<FourierSeries, String> {
    let pi = sym("Pi");
    let mut ctx = Ctx::new(&[n, &pi]);
    let c = cut(&util::tidy(f), t, Some(lo), Some(hi))?;
    let period = sub(hi, lo);
    let omega = div(&mul(&int(2), &pi), &period);
    let bad = || "a constant in this function is not supported".to_string();
    let om = ctx.read(&omega, &[]).ok_or_else(bad)?;
    let scale = Rat::from(2);
    let k = ctx.read(&period, &[]).ok_or_else(bad)?.inv().ok_or("the period is zero")?.mul(&scale.into());
    let mut parts = vec![];
    for s in &c.parts {
        let q = quasi(&mut ctx, &util::tidy(&util::expand(&s.f)), t).ok_or(format!("no exact rule integrates {} against sines and cosines", s.f))?;
        let (a, b) = (ctx.read(s.lo.as_ref().unwrap(), &[]).ok_or_else(bad)?, ctx.read(s.hi.as_ref().unwrap(), &[]).ok_or_else(bad)?);
        for x in q {
            let p = factorial(&x.p).ok_or(format!("no exact rule for the power in {}", s.f))?;
            parts.push((a.clone(), b.clone(), x, p));
        }
    }
    // k * integral of f e^(i nu w t), nu symbolic or a whole number
    let coefficient = |nu: &RF, ctx: &Ctx| -> Option<(Expr, Expr)> {
        let mut groups: Vec<(Expr, RF, Cx)> = vec![];
        for (a, b, x, p) in &parts {
            let m = Cx { re: x.l.re.clone(), im: x.l.im.add(&nu.mul(&om)) };
            for (e, side) in [(b, 1), (a, -1)] {
                let v = primitive(*p, &m, e)?.mul(&x.c).mul(&Cx::real(k.mul(&RF::from(side))));
                let amp = exp(&mul(&ctx.expr(&x.l.re), &ctx.expr(e)));
                let th = m.im.mul(e);
                match groups.iter_mut().find(|g| g.0 == amp && g.1 == th) {
                    Some(g) => g.2 = g.2.add(&v),
                    None => groups.push((amp, th, v)),
                }
            }
        }
        // real and imaginary parts; collect equal trigonometric factors
        let (mut re, mut im): (Vec<(Expr, RF)>, Vec<(Expr, RF)>) = (vec![], vec![]);
        let push = |v: &mut Vec<(Expr, RF)>, e: Expr, c: RF| {
            let (r, e) = util::coeff(&e);
            let c = c.mul(&r.into());
            match v.iter_mut().find(|x| x.0 == e) {
                Some(x) => x.1 = x.1.add(&c),
                None => v.push((e, c)),
            }
        };
        for (amp, th, v) in groups {
            let (c, s) = trig_at(ctx, &th, n);
            let (c, s) = (util::tidy(&c), util::tidy(&s));
            let (c, s) = (mul(&amp, &c), mul(&amp, &s));
            push(&mut re, c.clone(), v.re.clone());
            push(&mut re, s.clone(), v.im.neg());
            push(&mut im, c, v.im);
            push(&mut im, s, v.re);
        }
        Some((gather(re, ctx), gather(im, ctx)))
    };
    // whole n where some exponent vanishes
    let mut odd: Vec<i64> = vec![];
    let mut conditions = c.conditions.clone();
    for (_, _, x, _) in &parts {
        if x.l.re.is_zero() {
            if let Some(q) = x.l.im.div(&om) {
                match q.constant() {
                    Some(q) if q.is_int() && !q.is_zero() => {
                        let q = q.to_i64().ok_or("the frequency is too large")?.abs();
                        if q > 50 {
                            return Err("the frequency in the function is too large to separate".into());
                        }
                        if !odd.contains(&q) {
                            odd.push(q);
                        }
                    }
                    None => {
                        let e = ctx.expr(&if q.n.lead().is_some_and(|t| t.1.is_neg()) { q.neg() } else { q });
                        let c = Expr::call("NotElement", vec![e.clone(), sym("Integers")]);
                        if !e.variables().is_empty() && !conditions.contains(&c) {
                            conditions.push(c);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    odd.sort();
    let whole = |v: Option<(Expr, Expr)>| v.ok_or("division by zero in a coefficient".to_string());
    let (a, b) = whole(coefficient(&RF::var(0), &ctx))?;
    let a0 = whole(coefficient(&RF::from(0), &ctx))?.0;
    let special = odd.iter().map(|q| whole(coefficient(&RF::from(*q), &ctx)).map(|(a, b)| (*q, a, b))).collect::<Result<Vec<_>, _>>()?;
    // jumps, the ends of the period included
    let mut jumps = vec![];
    let m = c.parts.len();
    for i in 0..m {
        let (l, r) = (&c.parts[(i + m - 1) % m], &c.parts[i]);
        let (x, y) = (util::subst(&l.f, t, l.hi.as_ref().unwrap()), util::subst(&r.f, t, r.lo.as_ref().unwrap()));
        let d = util::tidy(&util::expand(&sub(&x, &y)));
        if !d.is_int(0) && !quod_check::prove_zero(&d) {
            jumps.push((r.lo.clone().unwrap(), util::tidy(&util::expand(&mul(&add(&x, &y), &Expr::frac(1, 2))))));
        }
    }
    let s = FourierSeries { t: t.clone(), n: n.clone(), omega, a0, a, b, special, jumps, conditions };
    // numerical check of the first coefficients
    let env = samples(&Expr::list(vec![f.clone(), lo.clone(), hi.clone()]), &[t]);
    let v = |e: &Expr| num::eval(e, &env).ok_or("a coefficient could not be evaluated".to_string());
    let (kk, om) = (2.0 / v(&period)?.0, v(&s.omega)?.0);
    for j in 0..=4i64 {
        let mut sum = C::re(0.0);
        for p in &c.parts {
            let g = |x: f64| {
                let mut e = env.clone();
                e.push((t.clone(), C::re(x)));
                Some(num::eval(&p.f, &e)? * C(0.0, j as f64 * om * x).exp())
            };
            sum = sum + num::integral(&g, v(p.lo.as_ref().unwrap())?.0, v(p.hi.as_ref().unwrap())?.0).ok_or("the function has a singularity in the period")?;
        }
        let (a, b) = if j == 0 { (s.a0.clone(), int(0)) } else { s.coefficient(j) };
        if !num::close(sum.scale(kk), C(v(&a)?.0, v(&b)?.0), 1e-8) {
            return Err("internal check failed: a coefficient disagrees with numerical integration".into());
        }
    }
    Ok(s)
}
/// FourierSeries as a single result with its convergence statement.
pub fn fourier_series_outcome(f: &Expr, t: &Expr, lo: &Expr, hi: &Expr, n: &Expr) -> Outcome {
    let read = format!("Fourier series of {f} on {lo} < {t} < {hi}, continued with period {}", util::tidy(&sub(hi, lo)));
    match fourier_series(f, t, lo, hi, n) {
        Err(e) => Outcome::refused(e),
        Ok(s) => {
            let mut o = Outcome::exact(s.expr(), "the coefficients were integrated exactly, and the function is smooth between finitely many points, so its series converges (Dirichlet)")
                .note(format!("a_0 = {}, a_{n} = {}, b_{n} = {}{}", s.a0, s.a, s.b, match &s.special[..] {
                    [] => String::new(),
                    v => format!(" except {}", v.iter().map(|(k, a, b)| format!("a_{k} = {a}, b_{k} = {b}")).collect::<Vec<_>>().join(", ")),
                }))
                .note("cross-check: the first coefficients agree with numerical integration");
            if s.jumps.is_empty() {
                o = o.note("the periodic function has no jumps, so the series equals it everywhere");
            }
            for (x, v) in &s.jumps {
                o = o.note(format!("at the jump {t} = {x} the series converges to the average {v}"));
            }
            o.when(s.conditions)
        }
    }
    .read(read)
}
