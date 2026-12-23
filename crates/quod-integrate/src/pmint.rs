//! The parallel Risch (Risch-Norman) ansatz: a rational part over a Hermite-style
//! denominator, plus logarithms and arctangents of the factors that can occur, plus special
//! functions. Bronstein, "Parallel integration", ISSAC 2005 ("pmint"); extension to radicals
//! after Davenport and Blake (arXiv 2609.25616). A conic y^2 = a v^2 + b v + c, and equally
//! sin^2 + cos^2 = 1, is parametrised once to find the logands and the answer is then sought
//! in the original generators.
use crate::linear::*;
use crate::num;
use crate::ops::*;
use crate::tower::*;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{Mono, Poly};

pub struct Found {
    pub f: Expr,
    /// Quantities that must not vanish.
    pub conditions: Vec<Expr>,
}
/// p(v) evaluated at an element, coefficients staying put.
pub fn at(t: &Tower, p: &Poly, v: usize, w: &Elem) -> R<Elem> {
    let mut r = Elem::int(0);
    for c in p.coeffs(v).iter().rev() {
        r = t.add(&t.mul(&r, w)?, &t.make(c.clone(), Poly::one())?)?;
    }
    Ok(r)
}
/// The same as an expression in `we`, without expanding.
fn at_expr(t: &Tower, p: &Poly, v: usize, we: &Expr) -> Expr {
    plus(p.coeffs(v).iter().enumerate().map(|(k, c)| mul(&t.poly_expr(c), &powi(we, k as i64))).collect())
}
fn fac(t: &Tower, p: &Poly) -> Vec<(Poly, u32)> {
    if p.is_zero() { vec![] } else { t.factor(p).1 }
}
/// Numeric value of a constant element at the first sample point.
fn cval(t: &Tower, e: &Elem) -> Option<f64> {
    let ex = t.expr(e);
    let empty = vec![];
    t.samples.iter().chain(std::iter::once(&empty)).find_map(|p| num::real(&ex, p))
}
fn sqrt_of(t: &mut Tower, k: &Elem) -> R<(Elem, Vec<usize>)> {
    let r = t.pow_rat(k, &Rat::frac(1, 2))?;
    let own = (0..t.g.len()).filter(|&i| t.g[i].cst && t.is_alg(i) && r.has(i)).collect();
    Ok((r, own))
}
/// Sign of the function that a square root generator stands for, relative to the positive
/// root of its polynomial, at the first sample point.
pub fn root_sign(t: &Tower, y: usize) -> i64 {
    let mut sg = 0;
    for p in t.samples.iter() {
        if let Some(v) = num::real(&t.g[y].expr, p).filter(|v| *v != 0.0) {
            let w = if v > 0.0 { 1 } else { -1 };
            if sg == 0 {
                sg = w; // the check decides on which side this holds
            }
        }
    }
    if sg == 0 { 1 } else { sg }
}
struct Gather {
    c: Vec<Cand>,
}
impl Gather {
    fn push(&mut self, expr: Expr, dk: Dk, own: &[usize], special: bool) {
        if !self.c.iter().any(|c| c.expr == expr) {
            self.c.push(Cand { expr, dk, own: own.to_vec(), special });
        }
    }
    fn log(&mut self, t: &Tower, u: &Elem, own: &[usize]) {
        // Only the numerator matters: factors of the denominator are candidates themselves.
        let n = Elem::poly(u.n.primitive().1);
        if !t.is_const(&n) {
            self.push(log(&t.factored(&n)), Dk::L(n), own, false);
        }
    }
    /// (1/2 sqrt k) log((w - sqrt k)/(w + sqrt k)) or its arctangent form; derivative w'/(w^2-k).
    fn quad(&mut self, t: &Tower, w: &Elem, we: &Expr, k: &Elem, own: &[usize]) {
        let flip = crate::pretty::negative(we);
        let (w, we) = if flip { (&w.neg(), &crate::pretty::negate(we)) } else { (w, we) };
        let ke = t.expr(k);
        let e = if cval(t, k).is_some_and(|v| v > 0.0) {
            let r = sqrt(&ke);
            times(vec![q(1, 2), powi(&r, -1), sub(&log(&sub(we, &r)), &log(&add(we, &r)))])
        } else {
            let r = sqrt(&neg(&ke));
            times(vec![powi(&r, -1), f("ArcTan", &div(we, &r))])
        };
        self.push(e, Dk::Q(w.clone(), k.clone()), own, false);
    }
    /// Logands for an irreducible p(v), with v standing for the element w (printed as we).
    fn split(&mut self, t: &mut Tower, p: &Poly, v: usize, w: &Elem, we: &Expr) -> R<()> {
        let dg = p.degree(v);
        let u = at(t, p, v, w)?;
        self.log(t, &u, &[]);
        let cs = p.coeffs(v);
        if dg == 2 {
            let disc = cs[1].mul(&cs[1]).sub(&cs[2].mul(&cs[0]).scale(&Rat::from(4)));
            if disc.is_zero() || disc.len() > 60 {
                return Ok(());
            }
            let (c, fs) = t.factor(&disc);
            let (mut k, mut h) = (Poly::constant(c), Poly::one());
            for (p, e) in fs {
                if e % 2 == 1 {
                    k = k.mul(&p);
                }
                h = h.mul(&p.pow(e / 2));
            }
            if !t.is_const_poly(&k) {
                return Ok(());
            }
            let z = cs[2].scale(&Rat::from(2)).mul(&Poly::var(v)).add(&cs[1]);
            let he = t.make(h.clone(), Poly::one())?;
            let ze = t.div(&at(t, &z, v, w)?, &he)?;
            let k = t.make(k, Poly::one())?;
            // spread integer content so that 2x/2 prints as x
            let (zz, hh) = (z.content(), h.content());
            let ex = div(&at_expr(t, &z.scale(&zz.recip()), v, we), &t.poly_expr(&h.scale(&hh.recip())));
            let r = &hh / &zz;
            self.quad(t, &t.mul(&ze, &Elem::rat(r.clone()))?, &ex, &k.scale(&(&r * &r)), &[]);
        }
        if dg == 4 {
            let _ = self.quartic(t, p, v, w, we);
        }
        Ok(())
    }
    /// Split a rational quartic over a real quadratic field, then its quadratics.
    fn quartic(&mut self, t: &mut Tower, p: &Poly, v: usize, w: &Elem, we: &Expr) -> R<()> {
        let Some(c) = p.univariate(v) else { return Ok(()) };
        let l = c[4].recip();
        let sh = &(&c[3] * &l) * &Rat::frac(1, 4);
        // depressed quartic in z = v + sh
        let zz = Poly::var(v).sub(&Poly::constant(sh.clone()));
        let dp = p.scale(&l).subst(v, &zz).univariate(v).ok_or(Stop::Unsupported)?;
        let (r, qq, pp) = (dp[0].clone(), dp[1].clone(), dp[2].clone());
        let w = t.add(w, &Elem::rat(sh.clone()))?;
        let we = add(we, &Expr::rat(sh));
        let (four, half) = (Rat::from(4), Rat::frac(1, 2));
        let mut quads: Vec<(Elem, Elem)> = vec![]; // z^2 + a z + b
        if qq.is_zero() {
            let disc = &pp * &pp - &r * &four;
            if !disc.is_neg() {
                let (s, _) = sqrt_of(t, &Elem::rat(disc))?;
                for sg in [1, -1] {
                    let b = t.add(&Elem::rat(pp.clone()), &s.scale(&Rat::from(sg)))?.scale(&half);
                    quads.push((Elem::int(0), b));
                }
            } else {
                let (b, _) = sqrt_of(t, &Elem::rat(r))?;
                let a2 = t.sub(&b.scale(&Rat::from(2)), &Elem::rat(pp))?;
                let (a, _) = sqrt_of(t, &a2)?;
                quads.push((a.clone(), b.clone()));
                quads.push((a.neg(), b));
            }
        } else {
            // resolvent z^3 + 2p z^2 + (p^2 - 4r) z - q^2
            let res = Poly::from_univariate(&[-(&qq * &qq), &pp * &pp - &r * &four, &pp * &Rat::from(2), Rat::one()], 0);
            let root = fac(t, &res).into_iter().filter(|f| f.0.degree(0) == 1).find_map(|(g, _)| {
                let u = g.univariate(0)?;
                let z = -(&u[0] / &u[1]);
                if z.is_neg() || z.is_zero() { None } else { Some(z) }
            });
            let Some(z) = root else { return Ok(()) };
            let (a, _) = sqrt_of(t, &Elem::rat(z.clone()))?;
            let qa = t.div(&Elem::rat(qq), &a)?;
            let s = Elem::rat(&pp + &z);
            quads.push((a.clone(), t.sub(&s, &qa)?.scale(&half)));
            quads.push((a.neg(), t.add(&s, &qa)?.scale(&half)));
        }
        for (a, b) in quads {
            let own: Vec<usize> = (0..t.g.len()).filter(|&i| t.g[i].cst && t.is_alg(i) && (a.has(i) || b.has(i))).collect();
            let u = t.add(&t.mul(&t.add(&w, &a)?, &w)?, &b)?;
            let ue = plus(vec![powi(&we, 2), mul(&t.expr(&a), &we), t.expr(&b)]);
            if u.d.as_constant().is_some() || own.is_empty() {
                self.push(log(&ue), Dk::L(u), &own, false);
            } else {
                let n = Elem::poly(u.n.clone());
                self.push(log(&t.poly_expr(&u.n)), Dk::L(n), &own, false);
            }
            let k = t.sub(&t.mul(&a, &a)?.scale(&Rat::frac(1, 4)), &b)?;
            if !k.is_zero() {
                self.quad(t, &t.add(&w, &a.scale(&half))?, &add(&we, &t.expr(&a.scale(&half))), &k, &own);
            }
        }
        Ok(())
    }
}
/// A conic y^2 = a v^2 + b v + c with constant coefficients.
struct Conic {
    y: usize,
    v: usize,
    p: Poly,
    a: Elem,
    b: Elem,
    c: Elem,
}
fn conics(t: &Tower, on: &[bool]) -> Vec<Conic> {
    let mut out = vec![];
    for y in t.radicals() {
        if !on[y] {
            continue;
        }
        let Kind::Root(2, r) = &t.g[y].kind else { continue };
        if r.d.as_constant().is_none() {
            continue;
        }
        let vs: Vec<usize> = (0..t.g.len()).filter(|&i| !t.g[i].cst && r.n.has_var(i)).collect();
        if let [v] = vs[..] {
            let k = r.d.as_constant().unwrap().recip();
            let cs = r.n.coeffs(v);
            if cs.len() == 3 && !t.is_alg(v) {
                let e = |p: &Poly| Elem::poly(p.scale(&k));
                out.push(Conic { y, v, p: r.n.scale(&k), a: e(&cs[2]), b: e(&cs[1]), c: e(&cs[0]) });
            }
        }
    }
    out
}
fn conic_units(t: &mut Tower, g: &mut Gather, k: &Conic, facs: &[Poly]) -> R<()> {
    let (ve, ye) = (t.g[k.v].expr.clone(), t.g[k.y].expr.clone());
    let (a, b, c) = (t.expr(&k.a), t.expr(&k.b), t.expr(&k.c));
    let y = Elem::var(k.y);
    let yi = t.inv(&y)?;
    let dv = t.g[k.v].d.clone();
    let disc = t.sub(&t.mul(&k.b, &k.b)?, &t.mul(&k.a, &k.c)?.scale(&Rat::from(4)))?;
    let (sa, sd) = (cval(t, &k.a).unwrap_or(1.0), cval(t, &disc).unwrap_or(-1.0));
    let sy = root_sign(t, k.y);
    let lin = add(&times(vec![i(2), a.clone(), ve.clone()]), &b);
    // with parameters the forms without division by a parameter can be proved
    let free = [&a, &b, &c].iter().any(|e| !e.variables().is_empty());
    let u = if sa < 0.0 && free {
        let r = sqrt(&neg(&a));
        let arg = if k.b.is_zero() { div(&mul(&r, &ve), &ye) } else { div(&neg(&lin), &times(vec![i(2), r.clone(), ye.clone()])) };
        mul(&powi(&r, -1), &f("ArcTan", &arg))
    } else if sa < 0.0 {
        let r = sqrt(&neg(&a));
        let arg = if k.b.is_zero() { mul(&sqrt(&div(&neg(&a), &c)), &ve) } else { div(&neg(&lin), &sqrt(&t.expr(&disc))) };
        times(vec![i(sy), powi(&r, -1), f("ArcSin", &arg)])
    } else {
        let r = sqrt(&a);
        let inner = if sd < 0.0 && !free {
            let arg = if k.b.is_zero() { mul(&sqrt(&div(&a, &c)), &ve) } else { div(&lin, &sqrt(&neg(&t.expr(&disc)))) };
            mul(&i(sy), &f("ArcSinh", &arg))
        } else {
            // (2 a v + b)/(2 sqrt a) + y, scaled to look simple
            let l = if k.b.is_zero() { mul(&r, &ve) } else { div(&lin, &mul(&i(2), &r)) };
            log(&add(&l, &ye))
        };
        mul(&powi(&r, -1), &inner)
    };
    g.push(u, Dk::E(t.mul(&dv, &yi)?), &[], false);
    // Poles away from the branch points.
    for p in facs {
        let vs: Vec<usize> = (0..t.g.len()).filter(|&i| !t.g[i].cst && p.has_var(i)).collect();
        if vs != [k.v] {
            continue;
        }
        let cs: Vec<Elem> = p.coeffs(k.v).iter().map(|c| t.make(c.clone(), Poly::one())).collect::<R<_>>()?;
        let pe = Elem::poly(p.clone());
        let d1 = t.mul(&t.mul(&dv, &yi)?, &t.inv(&pe)?)?;
        if cs.len() == 2 {
            let r = t.div(&cs[0], &cs[1])?.neg();
            let kk = at(t, &k.p, k.v, &r)?;
            if kk.is_zero() {
                continue;
            }
            let dp = at(t, &k.p.derivative(k.v), k.v, &r)?;
            let vr = sub(&ve, &t.expr(&r));
            let (ke, num0) = (t.expr(&kk), add(&mul(&i(2), &t.expr(&kk)), &mul(&t.expr(&dp), &vr)));
            // int dv/((v-r) y)
            let e = if cval(t, &kk).is_some_and(|v| v < 0.0) {
                let s = sqrt(&neg(&ke));
                times(vec![powi(&s, -1), f("ArcTan", &div(&num0, &times(vec![i(2), s.clone(), ye.clone()])))])
            } else {
                let s = sqrt(&ke);
                times(vec![i(-1), powi(&s, -1), sub(&log(&add(&num0, &times(vec![i(2), s.clone(), ye.clone()]))), &log(&vr))])
            };
            let d = t.mul(&d1, &cs[1])?;
            g.push(e, Dk::E(d), &[], false);
        } else if cs.len() == 3 && cs[1].is_zero() && k.b.is_zero() {
            // p = a2 (v^2 + m), y^2 = a v^2 + c
            let m = t.div(&cs[0], &cs[2])?;
            let e1 = t.sub(&k.c, &t.mul(&k.a, &m)?)?; // c - a m
            if e1.is_zero() || m.is_zero() {
                continue;
            }
            let scale = t.expr(&cs[2]);
            // z = v/y: dz/(m + (c - a m) z^2)
            let mm = t.mul(&m, &e1)?;
            let z = div(&ve, &ye);
            let e = if cval(t, &mm).is_some_and(|v| v < 0.0) {
                let s = sqrt(&neg(&t.expr(&mm)));
                let w = mul(&t.expr(&e1), &z);
                times(vec![q(1, 2), powi(&s, -1), sub(&log(&sub(&w, &s)), &log(&add(&w, &s)))])
            } else {
                let s = sqrt(&t.expr(&mm));
                times(vec![powi(&s, -1), f("ArcTan", &div(&mul(&t.expr(&e1), &z), &s))])
            };
            g.push(div(&e, &scale), Dk::E(d1.clone()), &[], false);
            // v dv/(p y) = (1/a2) dy/(y^2 - e1)
            let e = if cval(t, &e1).is_some_and(|v| v < 0.0) {
                let s = sqrt(&neg(&t.expr(&e1)));
                times(vec![powi(&s, -1), f("ArcTan", &div(&ye, &s))])
            } else {
                let s = sqrt(&t.expr(&e1));
                times(vec![q(1, 2), powi(&s, -1), sub(&log(&sub(&ye, &s)), &log(&add(&ye, &s)))])
            };
            g.push(div(&e, &scale), Dk::E(t.mul(&d1, &Elem::var(k.v))?), &[], false);
        }
    }
    Ok(())
}
/// Lift factors through a rational parametrisation of the conic.
fn conic_lift(t: &mut Tower, g: &mut Gather, k: &Conic, facs: &[Poly]) -> R<()> {
    let tmp = t.g.len() + 8;
    let wv = Poly::var(tmp);
    let (ve, ye) = (t.g[k.v].expr.clone(), t.g[k.y].expr.clone());
    let (y, v) = (Elem::var(k.y), Elem::var(k.v));
    // a rational point (v0, y0) with y0 >= 0
    let mut pt: Option<(Rat, Rat)> = None;
    let sq = |r: &Rat| -> Option<Rat> {
        if r.is_neg() {
            return None;
        }
        let (a, b) = (r.num().root(2), r.den().root(2));
        let s = Rat::new(a, b);
        if &s * &s == *r { Some(s) } else { None }
    };
    let cs: Option<Vec<Rat>> = [&k.c, &k.b, &k.a].iter().map(|e| e.as_rat()).collect();
    let mut w = None;
    if let Some(cs) = &cs {
        if let Some(sa) = sq(&cs[2]) {
            // w = y + sqrt(a) v; v = (w^2 - c)/(2 sqrt a w + b)
            let we = add(&ye, &mul(&Expr::rat(sa.clone()), &ve));
            let el = t.add(&y, &v.scale(&sa))?;
            let vn = wv.mul(&wv).sub(&Poly::constant(cs[0].clone()));
            let vd = wv.scale(&(&sa * &Rat::from(2))).add(&Poly::constant(cs[1].clone()));
            w = Some((el, we, vn, vd));
        } else {
            for r in [0i64, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5].iter().map(|&n| Rat::from(n)).chain([(1, 2), (-1, 2), (1, 3), (-1, 3)].iter().map(|&(a, b)| Rat::frac(a, b))) {
                let val = &(&(&cs[2] * &r) + &cs[1]) * &r + &cs[0];
                if let Some(s) = sq(&val) {
                    pt = Some((r, s));
                    break;
                }
            }
        }
    }
    if w.is_none() {
        let (v0, y0, own_ok) = match pt {
            Some((a, b)) => (Elem::rat(a), Elem::rat(b), true),
            None => {
                // over Q(sqrt a) or Q(sqrt c)
                if cval(t, &k.a).is_some_and(|x| x > 0.0) {
                    let (sa, _) = sqrt_of(t, &k.a)?;
                    if !sa.d.is_one() {
                        return Ok(());
                    }
                    let we = add(&ye, &mul(&t.expr(&sa), &ve));
                    let el = t.add(&y, &t.mul(&v, &sa)?)?;
                    let vn = wv.mul(&wv).sub(&k.c.n);
                    let vd = wv.mul(&sa.n).scale(&Rat::from(2)).add(&k.b.n);
                    w = Some((el, we, vn, vd));
                    (Elem::int(0), Elem::int(0), false)
                } else {
                    let (sc, _) = sqrt_of(t, &k.c)?;
                    if !sc.d.is_one() {
                        return Ok(());
                    }
                    (Elem::int(0), sc, true)
                }
            }
        };
        if own_ok {
            // w = (y - y0)/(v - v0), v = v0 + (2 w y0 - p'(v0))/(a - w^2)
            let dv = t.sub(&v, &v0)?;
            let el = t.div(&t.sub(&y, &y0)?, &dv)?;
            let we = div(&sub(&ye, &t.expr(&y0)), &sub(&ve, &t.expr(&v0)));
            let dp = at(t, &k.p.derivative(k.v), k.v, &v0)?;
            let vd = k.a.n.sub(&wv.mul(&wv));
            let num = wv.mul(&y0.n).scale(&(Rat::from(2) / y0.d.as_constant().unwrap_or(Rat::one()))).sub(&dp.n.scale(&dp.d.as_constant().unwrap_or(Rat::one()).recip()));
            let vn = vd.mul(&v0.n.scale(&v0.d.as_constant().unwrap_or(Rat::one()).recip())).add(&num);
            w = Some((el, we, vn, vd));
        }
    }
    let Some((el, we, vn, vd)) = w else { return Ok(()) };
    let mut todo: Vec<Poly> = vec![vd.clone(), wv.clone()];
    for p in facs {
        if p.has_var(k.v) && p.degree(k.v) <= 4 {
            let d = p.degree(k.v);
            let mut r = Poly::zero();
            for (j, c) in p.coeffs(k.v).iter().enumerate() {
                r = r.add(&c.mul(&vn.pow(j as u32)).mul(&vd.pow(d - j as u32)));
            }
            if r.len() < 80 {
                todo.push(r);
            }
        }
    }
    for p in todo {
        t.fuel.spend(200 + 50 * p.len())?;
        for (q, _) in fac(t, &p) {
            if q.has_var(tmp) {
                let _ = g.split(t, &q, tmp, &el, &we);
            }
        }
    }
    Ok(())
}
/// tan(u/2) plays the conic parameter for a sine/cosine pair.
fn pair_lift(t: &mut Tower, g: &mut Gather, sn: usize, facs: &[Poly]) -> R<()> {
    let hyp = matches!(t.g[sn].kind, Kind::Sinh(_));
    let ang = t.g[sn].expr.args()[0].clone();
    let we = f(if hyp { "Tanh" } else { "Tan" }, &mul(&q(1, 2), &ang));
    let el = t.div(&Elem::var(sn), &t.add(&Elem::int(1), &Elem::var(sn + 1))?)?;
    let tmp = t.g.len() + 8;
    let w = Poly::var(tmp);
    let two = Rat::from(2);
    let (vn, vd) = (w.scale(&two), if hyp { Poly::one().sub(&w.mul(&w)) } else { Poly::one().add(&w.mul(&w)) });
    let mut todo = vec![vd.clone(), w.clone(), w.sub(&Poly::one()), w.add(&Poly::one())];
    for p in facs {
        if p.has_var(sn) && p.degree(sn) <= 4 {
            let d = p.degree(sn);
            let r = p.coeffs(sn).iter().enumerate().fold(Poly::zero(), |r, (j, c)| r.add(&c.mul(&vn.pow(j as u32)).mul(&vd.pow(d - j as u32))));
            if r.len() < 80 {
                todo.push(r);
            }
        }
    }
    for p in todo {
        t.fuel.spend(200 + 50 * p.len())?;
        for (q, _) in fac(t, &p) {
            if q.has_var(tmp) {
                let _ = g.split(t, &q, tmp, &el, &we);
            }
        }
    }
    Ok(())
}
/// Fundamental unit of y^2 = p(v), deg p even, square leading coefficient, from the continued
/// fraction of sqrt(p) (Pell's equation for polynomials; Abel, Chebyshev).
fn pell_units(t: &mut Tower, g: &mut Gather, on: &[bool], facs: &[Poly]) -> R<()> {
    for y in t.radicals() {
        if !on[y] {
            continue;
        }
        let Kind::Root(2, r) = t.g[y].kind.clone() else { continue };
        let vs: Vec<usize> = (0..t.g.len()).filter(|&i| r.n.has_var(i)).collect();
        let [v] = vs[..] else { continue };
        let Some(p) = r.n.univariate(v).filter(|_| r.d.is_one()) else { continue };
        let n = p.len() - 1;
        if !(3..=12).contains(&n) {
            continue;
        }
        let ve = Elem::var(v);
        // Units at infinity, and with a rational point (r, s) sent to infinity.
        let mut models: Vec<(Vec<Rat>, Option<Rat>)> = vec![(p.clone(), None)];
        let mut pts = vec![];
        for f in facs {
            if f.degree(v) == 1 {
                if let Some(c) = f.univariate(v) {
                    pts.push(-(&c[0] / &c[1]));
                }
            }
        }
        for r0 in pts {
            // p(r + 1/z) z^(2m)
            let m2 = n + n % 2;
            let sh = r.n.subst(v, &Poly::var(v).add(&Poly::constant(r0.clone())));
            let mut c = sh.univariate(v).unwrap_or_default();
            c.resize(m2 + 1, Rat::zero());
            c.reverse();
            while c.last().is_some_and(|x| x.is_zero()) {
                c.pop();
            }
            models.push((c, Some(r0)));
        }
        for (p, shift) in models {
            t.fuel.spend(3000)?;
            let lead = p.last().unwrap().clone();
            if p.len() % 2 == 0 || lead.is_neg() {
                continue;
            }
            let (rt, own) = sqrt_of(t, &Elem::rat(lead.clone()))?;
            if own.len() > 1 {
                continue;
            }
            // Work with p/lead, y/sqrt(lead); then a^2 - p b^2 = const with a multiplied by sqrt(lead).
            let monic: Vec<Rat> = p.iter().map(|c| c / &lead).collect();
            let Some((a, b)) = pell(&monic, 10) else { continue };
            // unit = sqrt(lead) a(z) + b(z) Y, Y = y z^m where z = 1/(v - r) or v
            let z = match &shift {
                None => ve.clone(),
                Some(r0) => t.inv(&t.sub(&ve, &Elem::rat(r0.clone()))?)?,
            };
            let ev = |t: &Tower, c: &[Rat]| -> R<Elem> {
                let mut r = Elem::int(0);
                for k in c.iter().rev() {
                    r = t.add(&t.mul(&r, &z)?, &Elem::rat(k.clone()))?;
                }
                Ok(r)
            };
            let half = (n + n % 2) as i64 / 2;
            let yy = match shift {
                None => Elem::var(y),
                Some(_) => t.mul(&Elem::var(y), &t.powi(&z, half)?)?,
            };
            let u = t.add(&t.mul(&ev(t, &a)?, &rt)?, &t.mul(&ev(t, &b)?, &yy)?)?;
            let n = Elem::poly(u.n.clone());
            g.push(log(&t.poly_expr(&n.n)), Dk::L(n), &own, false);
        }
    }
    Ok(())
}
/// Functions A + B s y, s^2 rational, whose only zeros lie over a quadratic q(v) on one
/// chosen sheet: A^2 - s^2 B^2 p = c q^n. They exist exactly when the difference of the two
/// sheets is torsion (Abel; Davenport 1981), and are found by linear algebra modulo q^n.
fn place_units(t: &mut Tower, g: &mut Gather, on: &[bool], facs: &[Poly]) -> R<()> {
    for y in t.radicals() {
        if !on[y] {
            continue;
        }
        let Kind::Root(2, r) = t.g[y].kind.clone() else { continue };
        let vs: Vec<usize> = (0..t.g.len()).filter(|&i| r.n.has_var(i)).collect();
        let [v] = vs[..] else { continue };
        if !r.d.is_one() || t.is_alg(v) || t.g[v].cst || !(2..=8).contains(&r.n.degree(v)) {
            continue;
        }
        let p = &r.n;
        let m = p.degree(v).div_ceil(2) as usize;
        let uni: Vec<&Poly> = facs.iter().filter(|f| f.univariate(v).is_some() && p.div_exact(f).is_none()).collect();
        // p - c q = k h^2 for a denominator factor q makes h + y/sqrt k a function whose norm
        // is q up to a constant
        for q in uni.iter().filter(|q| q.degree(v) == p.degree(v) && m > 1) {
            let lead = |a: &Poly| a.coeffs(v).last().and_then(|c| c.as_constant());
            let (Some(lp), Some(lq)) = (lead(p), lead(q)) else { continue };
            let d = p.sub(&q.scale(&(&lp / &lq)));
            if d.is_zero() {
                continue;
            }
            let (mut k, fs) = t.factor(&d);
            if fs.iter().any(|f| f.1 % 2 == 1) {
                continue;
            }
            let mut h = fs.iter().fold(Poly::one(), |a, f| a.mul(&f.0.pow(f.1 / 2)));
            // move the square part of k into h
            let r = Rat::new(k.num().abs().root(2), k.den().root(2));
            if &r * &r == k.abs() {
                (h, k) = (h.scale(&r), Rat::from(if k.is_neg() { -1 } else { 1 }));
            }
            let w = t.div(&Elem::poly(h.clone()), &Elem::var(y))?;
            let we = div(&t.expr(&Elem::poly(h)), &t.g[y].expr);
            g.quad(t, &w, &we, &Elem::rat(k.recip()), &[]);
        }
        let mut qs: Vec<Poly> = uni.iter().filter(|f| f.degree(v) == 2).map(|f| (*f).clone()).collect();
        let lin: Vec<&&Poly> = uni.iter().filter(|f| f.degree(v) == 1).collect();
        if m > 1 {
            for a in 0..lin.len() {
                for b in 0..a {
                    qs.push(lin[a].mul(lin[b]));
                }
            }
            // a single rational point, when its class has finite order
            qs.extend(lin.iter().map(|l| (**l).clone()));
        }
        for q in qs.iter().take(8) {
            let dq = q.degree(v) as usize;
            t.fuel.spend(2000)?;
            let rem = |a: &Poly, q: &Poly| a.divrem_uni(q, v).1;
            let mut c = q.univariate(v).unwrap();
            c.resize(3, Rat::zero());
            let half = Rat::frac(1, 2);
            // sd = 2 c2 v + c1 is a square root of the discriminant modulo q
            let d = &c[1] * &c[1] - &(&c[0] * &c[2]) * &Rat::from(4);
            let sd = Poly::from_univariate(&[c[1].clone(), &c[2] * &Rat::from(2)], v);
            let pq = rem(p, q).univariate(v).unwrap_or_default();
            let get = |k: usize| pq.get(k).cloned().unwrap_or(Rat::zero());
            let be = if dq == 1 { Rat::zero() } else { get(1) / (&c[2] * &Rat::from(2)) };
            let al = get(0) - &be * &c[1];
            let nn = &al * &al - &d * &(&be * &be);
            // candidates (sigma, rho) with sigma p = rho^2 mod q
            let mut sr: Vec<(Elem, Elem)> = vec![];
            let mut own = vec![];
            if be.is_zero() {
                sr.push((Elem::rat(al.clone()), Elem::rat(al.clone())));
                if dq == 2 {
                    sr.push((Elem::rat(&al * &d), Elem::poly(sd.scale(&al))));
                }
            } else {
                let (s, o) = sqrt_of(t, &Elem::rat(nn))?;
                own = o;
                if m > 1 && s.as_rat().is_none() {
                    continue;
                }
                for sg in [1, -1] {
                    let si = t.add(&Elem::rat(al.clone()), &s.scale(&Rat::from(sg)))?.scale(&Rat::from(2));
                    let rho = t.add(&si.scale(&half), &Elem::poly(sd.scale(&be)))?;
                    sr.push((si, rho));
                }
            }
            for (si, rho) in sr {
                if si.is_zero() {
                    continue;
                }
                let ab = if m == 1 {
                    Some((rho.neg(), Elem::int(1)))
                } else {
                    let (Some(s0), Some(_)) = (si.as_rat(), rho.d.as_constant()) else { continue };
                    let sp = p.scale(&s0);
                    let mut found = None;
                    t.fuel.spend(20_000)?;
                    let uni = |a: &Poly| a.univariate(v).unwrap_or_default();
                    // almost always there is no such function, and a prime shows it quickly
                    let nmax = if dq == 2 { 6 + m / 2 } else { 10 + m };
                    let rho0 = uni(&rho.n.scale(&rho.d.as_constant().unwrap().recip()));
                    let Some(first) = place_order(&uni(&sp), &uni(q), &rho0, nmax) else { continue };
                    let dp = p.degree(v) as usize;
                    let range = first..=first;
                    for n in range {
                        t.fuel.spend(300 * n * n)?;
                        let (all, top) = (dq * n, (dq * n - dp) / 2);
                        let qn = q.pow(n as u32);
                        // Hensel: rho^2 = s0 p mod q^n
                        let mut r = rho.n.scale(&rho.d.as_constant().unwrap().recip());
                        let mut ok = true;
                        for _ in 0..5 {
                            let e = rem(&r.mul(&r).sub(&sp), &qn);
                            if e.is_zero() {
                                break;
                            }
                            let Some((_, iv)) = qn.bezout_uni(&r.scale(&Rat::from(2)), v) else { ok = false; break };
                            r = rem(&r.sub(&e.mul(&iv)), &qn);
                        }
                        if !ok || !rem(&r.mul(&r).sub(&sp), &qn).is_zero() {
                            break;
                        }
                        // 2 deg B + deg p <= deg q^n with deg(B rho mod q^n) <= half of that
                        let cols: Vec<Vec<Rat>> = (0..=top)
                            .map(|k| {
                                let mut c = rem(&Poly::var_pow(v, k as u32).mul(&r), &qn).univariate(v).unwrap_or_default();
                                c.resize(all, Rat::zero());
                                c
                            })
                            .collect();
                        let rows: Vec<Vec<Rat>> = (all / 2 + 1..all).map(|i| cols.iter().map(|c| c[i].clone()).collect()).collect();
                        if let Some(b) = kernel(rows, top + 1) {
                            let b = Poly::from_univariate(&b, v);
                            let a = rem(&b.mul(&r), &qn).neg();
                            found = Some((Elem::poly(a), Elem::poly(b)));
                            break;
                        }
                    }
                    found
                };
                let Some((a, b)) = ab else { continue };
                if a.is_zero() || b.is_zero() {
                    continue;
                }
                // y rarely vanishes, so A/(B y) is the form without needless jumps
                let w = t.div(&a, &t.mul(&b, &Elem::var(y))?)?;
                let we = div(&t.expr(&a), &mul(&t.expr(&b), &t.g[y].expr));
                g.quad(t, &w, &we, &si, &own);
            }
        }
    }
    Ok(())
}
/// Smallest n for which place_units has a solution modulo a prime; None is a proof that there
/// is none up to nmax (a solution over Q would reduce to one).
fn place_order(sp: &[Rat], q: &[Rat], rho: &[Rat], nmax: usize) -> Option<usize> {
    let f = crate::fp::Fp::new((1 << 61) - 1);
    let up = |c: &[Rat]| c.iter().map(|r| f.rat(r)).collect::<Option<Vec<u64>>>();
    // unlucky denominators: let the exact computation decide
    let (Some(sp), Some(mut q), Some(mut rho)) = (up(sp), up(q), up(rho)) else { return Some(sp.len() - 1) };
    let li = f.inv(*q.last()?);
    q.iter_mut().for_each(|c| *c = f.mul(*c, li));
    let mul = |a: &[u64], b: &[u64]| {
        let mut r = vec![0; (a.len() + b.len()).saturating_sub(1)];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                r[i + j] = f.add(r[i + j], f.mul(*x, *y));
            }
        }
        r
    };
    // remainder by a monic polynomial, padded to its degree
    let rem = |mut a: Vec<u64>, m: &[u64]| {
        let d = m.len() - 1;
        while a.len() > d {
            let c = a.pop().unwrap();
            let k = a.len() - d;
            for j in 0..d {
                a[k + j] = f.sub(a[k + j], f.mul(c, m[j]));
            }
        }
        a.resize(d, 0);
        a
    };
    let dq = q.len() - 1;
    rho = rem(rho, &q);
    // 1/rho modulo q
    let j0 = if dq == 1 {
        vec![f.inv(rho[0])]
    } else {
        let (c0, c1) = (rho[0], rho[1]);
        let n = f.add(f.sub(f.mul(c0, c0), f.mul(f.mul(c0, c1), q[1])), f.mul(f.mul(c1, c1), q[0]));
        let ni = f.inv(n);
        vec![f.mul(f.sub(c0, f.mul(c1, q[1])), ni), f.mul(f.neg(c1), ni)]
    };
    let mut pows = vec![vec![f.one]];
    for k in 0..nmax {
        pows.push(mul(&pows[k], &q));
    }
    let top = &pows[nmax];
    let (three, half) = (f.from(3), f.inv(f.from(2)));
    let mut j = j0;
    for _ in 0..5 {
        // j <- j (3 - s j^2)/2 doubles the precision of j = s^(-1/2)
        let mut e = rem(mul(&rem(mul(&j, &j), top), &sp), top);
        e.iter_mut().for_each(|c| *c = f.neg(*c));
        e[0] = f.add(e[0], three);
        e.iter_mut().for_each(|c| *c = f.mul(*c, half));
        j = rem(mul(&j, &e), top);
    }
    let r = rem(mul(&j, &sp), top);
    let dp = sp.len() - 1;
    for n in dp.div_ceil(dq)..=nmax {
        let (all, b) = (dq * n, (dq * n - dp) / 2);
        let qn = &pows[n];
        let mut col = rem(r.clone(), qn);
        let mut cols = vec![];
        for _ in 0..=b {
            cols.push(col[all / 2 + 1..].to_vec());
            col.insert(0, 0);
            col = rem(col, qn);
        }
        // rank of the columns
        let mut rank = 0;
        for i in 0..all - all / 2 - 1 {
            let Some(k) = (rank..cols.len()).find(|&k| cols[k][i] != 0) else { continue };
            cols.swap(rank, k);
            let inv = f.inv(cols[rank][i]);
            let lead = cols[rank].clone();
            for c in cols.iter_mut().skip(rank + 1) {
                let w = f.mul(c[i], inv);
                if w != 0 {
                    c.iter_mut().zip(&lead).for_each(|(a, b)| *a = f.sub(*a, f.mul(w, *b)));
                }
            }
            rank += 1;
        }
        if rank < cols.len() {
            return Some(n);
        }
    }
    None
}
/// A nonzero vector in the null space of a small rational matrix.
fn kernel(mut a: Vec<Vec<Rat>>, n: usize) -> Option<Vec<Rat>> {
    let mut piv: Vec<(usize, usize)> = vec![];
    let mut r = 0;
    let mut free = None;
    for c in 0..n {
        match (r..a.len()).find(|&i| !a[i][c].is_zero()) {
            Some(i) => {
                a.swap(r, i);
                let iv = a[r][c].recip();
                a[r].iter_mut().for_each(|x| *x = &*x * &iv);
                for i in 0..a.len() {
                    if i != r && !a[i][c].is_zero() {
                        let f = a[i][c].clone();
                        for j in 0..n {
                            a[i][j] = &a[i][j] - &(&f * &a[r][j]);
                        }
                    }
                }
                piv.push((r, c));
                r += 1;
            }
            None => free = free.or(Some(c)),
        }
    }
    let f = free?;
    let mut out = vec![Rat::zero(); n];
    out[f] = Rat::one();
    for (r, c) in piv {
        out[c] = -&a[r][f];
    }
    Some(out)
}
/// Smallest (a, b), b != 0, with a^2 - p b^2 constant, p monic of even degree.
fn pell(p: &[Rat], steps: usize) -> Option<(Vec<Rat>, Vec<Rat>)> {
    let v = |c: &[Rat]| Poly::from_univariate(c, 0);
    let pp = v(p);
    let m = (p.len() - 1) / 2;
    // polynomial part of sqrt(p)
    let mut s = Poly::var_pow(0, m as u32);
    for k in (0..m).rev() {
        let r = pp.sub(&s.mul(&s));
        let c = r.univariate(0)?.get(m + k).cloned().unwrap_or(Rat::zero()) * Rat::frac(1, 2);
        s = s.add(&Poly::var_pow(0, k as u32).scale(&c));
    }
    if pp.sub(&s.mul(&s)).is_zero() {
        return None;
    }
    let (mut big_p, mut big_q) = (Poly::zero(), Poly::one());
    let (mut a0, mut a1) = (Poly::one(), s.clone());
    let (mut b0, mut b1) = (Poly::zero(), Poly::one());
    let mut a = s.clone();
    for _ in 0..steps {
        big_p = a.mul(&big_q).sub(&big_p);
        big_q = pp.sub(&big_p.mul(&big_p)).div_exact(&big_q)?;
        if big_q.is_zero() {
            return None;
        }
        if big_q.as_constant().is_some() {
            return Some((a1.univariate(0)?, b1.univariate(0)?));
        }
        a = s.add(&big_p).divrem_uni(&big_q, 0).0;
        let (a2, b2) = (a.mul(&a1).add(&a0), a.mul(&b1).add(&b0));
        if a2.content().num().bits() + a2.content().den().bits() > 400 {
            return None;
        }
        (a0, a1, b0, b1) = (a1, a2, b1, b2);
    }
    None
}
pub struct Options {
    pub excess: u32,
    /// raise every denominator exponent by this much
    pub extra_den: u32,
    pub specials: bool,
}
/// The ansatz pieces for f: denominator, monomials.
pub fn ansatz(t: &Tower, f: &Elem, on: &[bool], o: &Options) -> R<(Poly, Vec<Mono>, Vec<Poly>)> {
    let n = t.g.len();
    let qf: Vec<(Poly, u32)> = fac(t, &f.d).into_iter().filter(|p| !t.is_const_poly(&p.0)).collect();
    let mut ram: Vec<Poly> = vec![];
    for i in 0..n {
        if on[i] && !t.g[i].cst && matches!(t.g[i].kind, Kind::Root(..) | Kind::Cos | Kind::Cosh) {
            let r = t.relation(i).unwrap().1;
            ram.extend(fac(t, &r.n).into_iter().map(|p| p.0));
            ram.extend(fac(t, &r.d).into_iter().map(|p| p.0));
        }
    }
    let mut den = Poly::one();
    // Two radicands sharing a factor p: y1 y2/p is still finite over p.
    for (k, p) in ram.iter().enumerate() {
        if ram[..k].contains(p) && !ram[..k - ram[..k].iter().rev().position(|r| r == p).unwrap()].iter().rev().skip(1).any(|r| r == p) && !t.is_const_poly(p) {
            den = t.pmul(&den, p)?;
        }
    }
    for (p, e) in &qf {
        let dp = t.dpoly(p)?;
        let special = dp.n.div_exact(p).is_some();
        let k = if special || ram.contains(p) { *e } else { e - 1 } + if special { 0 } else { o.extra_den };
        den = t.pmul(&den, &p.pow(k))?;
    }
    // logand sources: the integrand's poles and those of the derivation
    let mut facs: Vec<Poly> = qf.into_iter().map(|p| p.0).collect();
    for i in 0..n {
        if on[i] && !t.g[i].cst {
            let mut src = fac(t, &t.g[i].d.d);
            if let Kind::Log(a) = &t.g[i].kind {
                src.extend(fac(t, &a.n));
                src.extend(fac(t, &a.d));
            }
            for (p, _) in src {
                if !facs.contains(&p) && !t.is_const_poly(&p) {
                    facs.push(p);
                }
            }
        }
    }
    // Degrees at infinity, a root y^m = r counting deg(r)/m.
    let mut wt: Vec<Vec<f64>> = vec![];
    for i in 0..n {
        let w = match &t.g[i].kind {
            Kind::Root(m, r) if !t.g[i].cst => (0..n)
                .map(|j| {
                    let d = |p: &Poly| p.terms().map(|(e, _)| (0..i.min(e.len())).map(|k| e[k] as f64 * if k == j { 1.0 } else { wt[k][j] }).sum::<f64>()).fold(0.0, f64::max);
                    (d(&r.n) - d(&r.d)) / *m as f64
                })
                .collect(),
            _ => vec![0.0; n],
        };
        wt.push(w);
    }
    let wdeg = |m: &Mono, j: usize| (0..m.len()).map(|k| m[k] as f64 * if k == j { 1.0 } else { wt[k][j] }).sum::<f64>();
    let bound = |j: usize| {
        let under = wt.iter().any(|w| w[j] != 0.0);
        let d = f.n.terms().map(|(m, _)| wdeg(m, j)).fold(0.0, f64::max) - f.d.degree(j) as f64;
        (if under { d.max(0.0) } else { d }) + den.degree(j) as f64
    };
    let deg = |g: usize| bound(g).floor() as i64;
    let mut out: Vec<Mono> = vec![vec![0; n]];
    let mut exc = vec![0u32];
    // exponent patterns of exponentials that occur, when they only occur as monomials
    let exps: Vec<usize> = (0..n).filter(|&i| on[i] && !t.g[i].cst && matches!(t.g[i].kind, Kind::Exp(..))).collect();
    let clean = exps.iter().all(|&i| fac(t, &f.d).iter().all(|(p, _)| !p.has_var(i) || *p == Poly::var(i)));
    for i in 0..n {
        if !on[i] || t.g[i].cst {
            continue;
        }
        let d = deg(i).max(0) as u32;
        let (hi, free) = match &t.g[i].kind {
            Kind::Exp(..) => (d, d),
            Kind::Root(m, _) => (m - 1, m - 1),
            Kind::Sin(_) | Kind::Sinh(_) => {
                let tot = |p: &Poly| p.terms().map(|(m, _)| m.get(i).unwrap_or(&0) + m.get(i + 1).unwrap_or(&0)).max().unwrap_or(0) as i64;
                let d = (tot(&f.n) - tot(&f.d) + tot(&den)).max(0) as u32 + o.extra_den.min(1);
                (d, d)
            }
            Kind::Cos | Kind::Cosh => (1, 1),
            _ => (d + o.excess, d),
        };
        let (mut next, mut ne) = (vec![], vec![]);
        for (m, x) in out.iter().zip(&exc) {
            for e in 0..=hi {
                let y = x + e.saturating_sub(free);
                if y > o.excess {
                    break;
                }
                let mut m = m.clone();
                m[i] = e;
                if matches!(t.g[i].kind, Kind::Cos | Kind::Cosh) && e == 1 {
                    let tot = |p: &Poly| p.terms().map(|(m, _)| m.get(i - 1).unwrap_or(&0) + m.get(i).unwrap_or(&0)).max().unwrap_or(0) as i64;
                    let d = (tot(&f.n) - tot(&f.d) + tot(&den)).max(0) as u32 + o.extra_den.min(1);
                    if m[i - 1] + 1 > d {
                        continue;
                    }
                }
                next.push(m);
                ne.push(y);
            }
        }
        if next.len() > 4000 {
            return Err(Stop::Budget);
        }
        (out, exc) = (next, ne);
    }
    let caps: Vec<(usize, f64)> = (0..n).filter(|&j| on[j] && !t.g[j].cst && wt.iter().any(|w| w[j] != 0.0)).map(|j| (j, bound(j).max(0.0) + o.excess as f64 + 1e-9)).collect();
    out.retain(|m| caps.iter().all(|&(j, b)| wdeg(m, j) <= b));
    if clean && !exps.is_empty() {
        let pat = |m: &Mono| exps.iter().map(|&i| *m.get(i).unwrap_or(&0)).collect::<Vec<_>>();
        let seen: Vec<Vec<u32>> = f.n.terms().map(|(m, _)| pat(m)).collect();
        out.retain(|m| seen.contains(&pat(m)));
    }
    out.sort_by_key(|m| (m.iter().sum::<u32>(), m.clone()));
    Ok((den, out, facs))
}
/// One attempt at integrating f. `t` may gain algebraic constants.
pub fn attempt(t: &mut Tower, f: &Elem, o: &Options, none: &mut bool) -> R<Option<Found>> {
    let base_on = t.support(&[f]);
    let (den, monos, facs) = ansatz(t, f, &base_on, o)?;
    let k0: Vec<usize> = (0..t.g.len()).filter(|&i| base_on[i] && t.g[i].cst && t.is_alg(i)).collect();
    let mut g = Gather { c: vec![] };
    for h in t.logands.clone() {
        if (0..h.n.nvars()).any(|i| h.n.has_var(i) && !t.g[i].cst && matches!(t.g[i].kind, Kind::Sin(_) | Kind::Cos | Kind::Sinh(_) | Kind::Cosh | Kind::Root(..))) {
            g.log(t, &h, &[]);
        }
    }
    for i in 0..base_on.len() {
        // log cos u rather than log(sin u - 1) + log(sin u + 1)
        if base_on[i] && !t.g[i].cst && matches!(t.g[i].kind, Kind::Cos | Kind::Cosh) {
            let r = t.relation(i).unwrap().1.n;
            if facs.iter().any(|p| r.div_exact(p).is_some()) {
                g.log(t, &Elem::var(i), &[]);
            }
        }
    }
    for p in &facs {
        t.fuel.spend(100)?;
        // choose the variable that makes splitting possible
        let vs: Vec<usize> = (0..t.g.len()).filter(|&i| !t.g[i].cst && p.has_var(i)).collect();
        let v = vs.iter().copied().filter(|&v| p.degree(v) == 2 || p.degree(v) == 4).min_by_key(|&v| p.degree(v)).unwrap_or(vs[0]);
        let ve = t.g[v].expr.clone();
        g.split(t, p, v, &Elem::var(v), &ve)?;
    }
    for k in conics(t, &base_on) {
        conic_units(t, &mut g, &k, &facs)?;
        let _ = conic_lift(t, &mut g, &k, &facs);
    }
    for i in 0..base_on.len() {
        if base_on[i] && !t.g[i].cst && matches!(t.g[i].kind, Kind::Sin(_) | Kind::Sinh(_)) {
            if facs.iter().any(|p| p.has_var(i)) {
                pair_lift(t, &mut g, i, &facs)?;
            }
        }
    }
    let _ = pell_units(t, &mut g, &base_on, &facs);
    let _ = place_units(t, &mut g, &base_on, &facs);
    if o.specials {
        crate::special::candidates(t, f, &base_on, &facs, &mut |c| {
            if !g.c.iter().any(|d| d.expr == c.expr) {
                g.c.push(c)
            }
        })?;
    }
    solve_with(t, f, &den, &monos, &k0, g.c, &base_on, none)
}
#[allow(clippy::too_many_arguments)]
pub fn solve_with(t: &Tower, f: &Elem, den: &Poly, monos: &[Mono], k0: &[usize], cands: Vec<Cand>, base_on: &[bool], none: &mut bool) -> R<Option<Found>> {
    let n = t.g.len();
    let pad = |m: &Mono| {
        let mut m = m.clone();
        m.resize(n, 0);
        m
    };
    // Constants that candidates bring in, dropping candidates once the field gets too large.
    let mut on = base_on.to_vec();
    on.resize(n, false);
    let mut size: usize = k0.iter().map(|&i| t.relation(i).map_or(1, |r| r.0 as usize)).product();
    let mut keep = vec![];
    for c in cands {
        let mut need: Vec<Elem> = match &c.dk {
            Dk::E(e) | Dk::L(e) | Dk::D(e) => vec![e.clone()],
            Dk::Q(a, b) => vec![a.clone(), b.clone()],
        };
        need.extend(c.own.iter().map(|&i| Elem::var(i)));
        let s = t.support(&need.iter().collect::<Vec<_>>());
        let grow: usize = (0..n).filter(|&i| s[i] && !on[i] && t.g[i].cst && t.is_alg(i)).map(|i| t.relation(i).unwrap().0 as usize).product();
        if size * grow > 64 {
            continue;
        }
        size *= grow;
        for i in 0..n {
            on[i] |= s[i];
        }
        keep.push(c);
    }
    // Special functions written with i need i in the rational part as well.
    let mut km = k0.to_vec();
    if let Some(j) = t.imag_at() {
        if !km.contains(&j) && keep.iter().any(|c| c.special && c.own.contains(&j)) {
            km.push(j);
        }
    }
    let kb = alg_basis(t, &km);
    if kb.len() * monos.len() > 1100 {
        return Err(Stop::Budget);
    }
    let mut cols = vec![];
    for m in monos {
        for a in &kb {
            cols.push(Col { base: Base::Mono(pad(m)), alg: pad(a) });
        }
    }
    for special in [false, true] {
        for (k, c) in keep.iter().enumerate().filter(|c| c.1.special == special) {
            let mut gs = k0.to_vec();
            gs.extend(c.own.iter().filter(|i| !k0.contains(i)));
            for a in alg_basis(t, &gs) {
                cols.push(Col { base: Base::Cand(k), alg: a });
            }
        }
    }
    if cols.len() > 1200 {
        return Err(Stop::Budget);
    }
    let pb = Problem { t, f, den, cands: &keep, cols, on };
    let Some(sol) = pb.solve(none)? else { return Ok(None) };
    // Assemble.
    let mut p = Elem::int(0);
    let mut parts: Vec<(usize, Elem)> = vec![];
    let mut conditions = vec![];
    for (j, c) in sol {
        if !c.d.is_one() && c.d.as_constant().is_none() {
            conditions.push(c.d.clone());
        }
        let c = t.mul(&c, &t.make(Poly::term(pb.cols[j].alg.clone(), Rat::one()), Poly::one())?)?;
        match &pb.cols[j].base {
            Base::Mono(m) => p = t.add(&p, &t.mul(&c, &t.make(Poly::term(m.clone(), Rat::one()), Poly::one())?)?)?,
            Base::Cand(k) => match parts.iter_mut().find(|x| x.0 == *k) {
                Some(x) => x.1 = t.add(&x.1, &c)?,
                None => parts.push((*k, c)),
            },
        }
    }
    let r = t.make(p.n, t.pmul(&p.d, den)?)?;
    let mut out = vec![crate::pretty::rational(t, &r)];
    for (k, c) in parts {
        out.push(cand_expr(&keep[k], &t.factored(&c)));
    }
    let mut cs: Vec<Expr> = vec![];
    for d in conditions {
        for (p, _) in fac(t, &d) {
            let e = Expr::call("Unequal", vec![t.poly_expr(&p), i(0)]);
            if !cs.contains(&e) {
                cs.push(e);
            }
        }
    }
    Ok(Some(Found { f: plus(out), conditions: cs }))
}
