//! Roots of polynomials by their number: the real ones first, from the least to the greatest, then the others by their real
//! parts, of two conjugates the one below the axis first.
//!
//! The roots are found as discs that hold one root each: around a point `z` with distance `n |f(z)/f'(z)|` there is always a
//! root, and `n` such discs that do not touch have all of them. So their order is certain, and so is every digit.
use super::digits::Constant;
use crate::registry::Out;
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr, Sym};
use quod_num::work::{self, with_prec};
use quod_num::{ComplexBall, Rat, RealBall};
use quod_poly::convert::{to_poly, Gens};
use quod_poly::Poly;

type R = Result<Out, Stop>;
/// Polynomials of a higher degree have no numbered roots here.
const MOST: usize = 100;

fn name() -> Expr {
    Expr::sym("$root")
}
/// The coefficients of a function such as `#^3 - 2 &`, from the constant on, if they are rational numbers.
pub(super) fn coefficients(f: &Expr) -> Option<Vec<Rat>> {
    let (body, x) = match f.args_if(sym::FUNCTION)? {
        [b] => (b, Expr::fn1(sym::SLOT, Expr::from(1))),
        [x, b] if x.as_sym().is_some() => (b, x.clone()),
        _ => return None,
    };
    if body.any(&mut |t| t.head_sym() == Some(sym::FUNCTION)) {
        return None;
    }
    let e = body.rebuild_with(&|t| (*t == x).then(name), &mut |e| e);
    let mut g = Gens::default();
    let p = to_poly(&e, &mut g)?;
    if g.all().len() != 1 || g.all()[0] != name() {
        return None;
    }
    p.univariate(0).filter(|c| c.len() > 1 && c.len() <= MOST + 1)
}
fn written(cx: &mut Cx, c: &[Rat], x: &Expr) -> Result<Expr, Stop> {
    cx.value(&Expr::of(sym::PLUS, c.iter().enumerate().map(|(k, c)| if k == 0 { Expr::rat(c.clone()) } else { Expr::fn2(sym::TIMES, Expr::rat(c.clone()), Expr::fn2(sym::POWER, x.clone(), Expr::from(k as i64))) }).collect()))
}

// ---------- all roots, each in a disc of its own ----------
fn apart(a: &ComplexBall, b: &ComplexBall) -> bool {
    !(a - b).contains_zero()
}
/// `f(z)` and `f'(z)`.
fn at(c: &[ComplexBall], z: &ComplexBall) -> (ComplexBall, ComplexBall) {
    let (mut f, mut d) = (ComplexBall::zero(), ComplexBall::zero());
    for c in c.iter().rev() {
        d = &(&d * z) + &f;
        f = &(&f * z) + c;
    }
    (f, d)
}
/// Points somewhere near the roots, from a circle of radius `r` on: each step moves all of them.
fn machine(c: &[f64], r: f64) -> Vec<(f64, f64)> {
    let n = c.len() - 1;
    let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let inv = |a: (f64, f64)| {
        let m = a.0 * a.0 + a.1 * a.1;
        (a.0 / m, -a.1 / m)
    };
    let first = |k: usize| {
        let t = 0.4 + std::f64::consts::TAU * k as f64 / n as f64;
        let r = r * (0.5 + 0.5 * k as f64 / n as f64);
        (r * t.cos(), r * t.sin())
    };
    let mut z: Vec<(f64, f64)> = (0..n).map(first).collect();
    for _ in 0..200 {
        let mut far = 0f64;
        for i in 0..n {
            let (mut f, mut d) = ((0.0, 0.0), (0.0, 0.0));
            for c in c.iter().rev() {
                d = mul(d, z[i]);
                d = (d.0 + f.0, d.1 + f.1);
                f = mul(f, z[i]);
                f.0 += c;
            }
            let o = (0..n).filter(|j| *j != i).map(|j| inv((z[i].0 - z[j].0, z[i].1 - z[j].1))).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
            let q = mul(f, o);
            let w = mul(f, inv((d.0 - q.0, d.1 - q.1)));
            if w.0.is_finite() && w.1.is_finite() {
                z[i] = (z[i].0 - w.0, z[i].1 - w.1);
                far = far.max(w.0.abs().max(w.1.abs()) / (z[i].0.abs() + z[i].1.abs() + 1e-300));
            }
        }
        if far < 1e-13 {
            break;
        }
    }
    z
}
/// Points close to the roots, all of them improved together.
fn near(c: &[Rat]) -> Option<Vec<ComplexBall>> {
    let n = c.len() - 1;
    let size = |r: &Rat| RealBall::rat(r).abs_up().log2();
    // No root is further out than twice the largest of these
    let far = (0..n).filter(|k| !c[*k].is_zero()).map(|k| (size(&c[k]) - size(&c[n])) / (n - k) as f64).fold(f64::NEG_INFINITY, f64::max);
    if !far.is_finite() {
        // x^n alone
        return None;
    }
    // First with machine numbers for x/2^s, all coefficients divided by the largest
    let s = far.trunc() as i64;
    let c: Vec<RealBall> = c.iter().map(RealBall::rat).collect();
    let top = (0..=n).filter(|k| !c[*k].is_zero()).map(|k| c[k].abs_up().top() + s * k as i64).max()?;
    let start = machine(&(0..=n).map(|k| c[k].mul_2k(s * k as i64 - top).to_f64()).collect::<Vec<_>>(), 2f64.powf(far.fract()));
    let mut z: Vec<ComplexBall> = start.into_iter().map(|(x, y)| ComplexBall::new(RealBall::f64(x).mul_2k(s), RealBall::f64(y).mul_2k(s))).collect();
    let c: Vec<ComplexBall> = c.into_iter().map(ComplexBall::real).collect();
    let small = work::prec() as i64 / 2;
    for _ in 0..200 {
        if !work::spend((n * n) as u64 * 64) {
            return None;
        }
        let mut still = false;
        for i in 0..n {
            let (f, d) = at(&c, &z[i]);
            if f.is_zero() {
                continue;
            }
            let others = (0..n).filter(|j| *j != i).fold(ComplexBall::zero(), |s, j| &s + &(&z[i] - &z[j]).mid().inv());
            let w = &f * &(&d - &(&f * &others)).mid().inv();
            if !w.is_finite() {
                return None;
            }
            z[i] = (&z[i] - &w).mid();
            still |= w.abs_up().top() > z[i].abs_up().top().max(far.trunc() as i64 - small) - small;
        }
        if !still {
            break;
        }
    }
    Some(z)
}
/// All roots in their order, with `bits` of precision. `None` if two roots are equal, or if the order cannot be told, as for
/// two pairs with the same real part.
pub(super) fn all(c: &[Rat], bits: usize) -> Option<Vec<ComplexBall>> {
    let p = Poly::from_univariate(c, 0);
    p.try_gcd(&p.derivative(0))?.as_constant()?;
    let mut z = with_prec(96, || near(c)).or_else(|| with_prec(400, || near(c))).or_else(|| (c.len() == 2).then(|| vec![ComplexBall::zero()]))?;
    let mut q = 96;
    for _ in 0..12 {
        q = (2 * q).min(bits + 64).max(q + 64);
        let v = with_prec(q as u32, || {
            let c: Vec<ComplexBall> = c.iter().map(|c| ComplexBall::real(RealBall::rat(c))).collect();
            for z in &mut z {
                let (f, d) = at(&c, z);
                let w = &f * &d.mid().inv();
                if w.is_finite() {
                    *z = (&*z - &w).mid();
                }
            }
            if q >= bits + 64 { ordered(&c, &z, bits) } else { None }
        });
        if v.is_some() {
            return v;
        }
        if !work::spend((c.len() * c.len()) as u64 * 64) {
            return None;
        }
    }
    None
}
fn ordered(c: &[ComplexBall], z: &[ComplexBall], bits: usize) -> Option<Vec<ComplexBall>> {
    let n = z.len();
    let mut v: Vec<ComplexBall> = vec![];
    for z in z {
        let (f, d) = at(c, z);
        let r = (&f * &d.inv()).mul_i(n as i64).abs_up();
        if r.is_inf() || r.top() > z.abs_up().top().max(-(bits as i64)) - bits as i64 {
            return None;
        }
        v.push(z.plus_error(r));
    }
    if (0..n).any(|i| (0..i).any(|j| !apart(&v[i], &v[j]))) {
        return None;
    }
    // The mirror image of a root is a root. It is the root itself if no other disc is there
    let itself = |m: &dyn Fn(&ComplexBall) -> ComplexBall, i: usize| {
        let w = m(&v[i]);
        (0..n).all(|j| i == j || apart(&w, &v[j]))
    };
    let real: Vec<bool> = (0..n).map(|i| itself(&|z| z.conj(), i)).collect();
    if (0..n).any(|i| !real[i] && v[i].im.contains_zero()) {
        return None;
    }
    // f(-x) is f(x) or -f(x): then the roots lie the same on both sides of the other axis
    let even = (0..c.len()).all(|k| (n - k) % 2 == 0 || c[k].is_zero());
    let on_axis: Vec<bool> = (0..n).map(|i| even && !real[i] && itself(&|z| ComplexBall::new(-&z.re, z.im.clone()), i)).collect();
    for i in 0..n {
        if real[i] {
            v[i].im = RealBall::zero();
        }
        if on_axis[i] {
            v[i].re = RealBall::zero();
        }
    }
    let mut at: Vec<usize> = (0..n).collect();
    let mut sure = true;
    at.sort_by(|i, j| {
        use std::cmp::Ordering::*;
        let less = |a: &RealBall, b: &RealBall| (a - b).sign().filter(|s| *s != 0).map(|s| if s < 0 { Less } else { Greater });
        if i == j {
            return Equal;
        }
        if real[*i] != real[*j] {
            return if real[*i] { Less } else { Greater };
        }
        let o = if !real[*i] && !apart(&v[*i].conj(), &v[*j]) {
            less(&v[*i].im, &v[*j].im)
        } else {
            less(&v[*i].re, &v[*j].re).or_else(|| if on_axis[*i] && on_axis[*j] { less(&v[*i].im.abs(), &v[*j].im.abs()) } else { None })
        };
        o.unwrap_or_else(|| {
            sure = false;
            Equal
        })
    });
    sure.then(|| at.into_iter().map(|k| v[k].clone()).collect())
}
/// `Root[f, k]` with this precision.
pub(super) fn value(e: &Expr, bits: usize) -> Option<ComplexBall> {
    let [f, k] = e.args_of("Root")? else { return None };
    let k = usize::try_from(k.as_i64()?).ok()?.checked_sub(1)?;
    all(&coefficients(f)?, bits)?.into_iter().nth(k)
}
/// Is it `Root[f, k]` with a polynomial that has a root number k?
pub(super) fn is_root(e: &Expr) -> bool {
    let Some([f, k]) = e.args_of("Root") else { return false };
    k.as_i64().is_some_and(|k| k >= 1) && coefficients(f).is_some_and(|c| k.as_i64().unwrap() < c.len() as i64)
}

// ---------- as formulas ----------
/// The root with this number in square roots and the like, if one is found.
fn radical(cx: &mut Cx, c: &[Rat], k: usize) -> Result<Option<Expr>, Stop> {
    let rat = |k: usize| Expr::rat(c[k].clone());
    let v: Vec<Expr> = match c.len() - 1 {
        1 => return Ok(Some(Expr::rat(-&(&c[0] / &c[1])))),
        2 => {
            let d = Expr::rat(&(&c[1] * &c[1]) - &(&(&Rat::from(4) * &c[0]) * &c[2]));
            let one = |s: i64| Expr::of(sym::TIMES, vec![Expr::fn2(sym::PLUS, Expr::fn2(sym::TIMES, Expr::from(-1), rat(1)), Expr::fn2(sym::TIMES, Expr::from(s), Expr::fn1(Sym::new("Sqrt"), d.clone()))), Expr::fn2(sym::POWER, Expr::fn2(sym::TIMES, Expr::from(2), rat(2)), Expr::from(-1))]);
            let two = cx.value(&Expr::fn1(Sym::new("Expand"), Expr::list(vec![one(-1), one(1)])))?;
            two.args().to_vec()
        }
        n => {
            let eq = Expr::fn2(sym::EQUAL, written(cx, c, &name())?, Expr::from(0));
            let Some(s) = cx.quietly(&Expr::call("Solve", vec![eq, name()]), 50_000_000)? else { return Ok(None) };
            let one = |r: &Expr| match r.args_if(sym::LIST)? { [r] => r.args_if(sym::RULE).filter(|r| r[0] == name()).map(|r| r[1].clone()), _ => None };
            match s.args_if(sym::LIST).and_then(|v| v.iter().map(one).collect::<Option<Vec<_>>>()) {
                Some(v) if v.len() == n => v,
                _ => return Ok(None),
            }
        }
    };
    if v.iter().any(|x| x.contains(&name()) || x.flags() & quod_expr::flag::INEXACT != 0) {
        return Ok(None);
    }
    for bits in [80, 200, 500] {
        cx.spend(1000)?;
        let Some(all) = all(c, bits) else { continue };
        let here: Option<Vec<bool>> = v.iter().map(|x| Some(!apart(&Constant::new(cx, x)?.enclose(bits)?, &all[k]))).collect();
        let Some(here) = here else { continue };
        if here.iter().filter(|h| **h).count() == 1 {
            return Ok(here.iter().position(|h| *h).map(|i| v[i].clone()));
        }
    }
    Ok(None)
}
pub(super) fn root(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[1].as_i64() else { return Ok(Out::Same) };
    if a[0].head_sym() != Some(sym::FUNCTION) {
        return if a[0].is_atom() && a[0].as_sym().is_some() { Ok(Out::Same) } else { cx.refuse(Kind::Input, "Root needs a polynomial as a function, such as Root[#^3 - 2 &, 1]") };
    }
    let Some(c) = coefficients(&a[0]) else {
        cx.spend(0)?;
        // A name in it may have a value
        let e = cx.value(&Expr::apply(a[0].clone(), vec![name()]))?;
        let slot = Expr::fn1(sym::SLOT, Expr::from(1));
        let f = Expr::fn1(sym::FUNCTION, e.rebuild_with(&|t| (*t == name()).then(|| slot.clone()), &mut |e| e));
        if f != a[0] && coefficients(&f).is_some() {
            return Ok(Out::Eval(Expr::call("Root", vec![f, a[1].clone()])));
        }
        cx.spend(0)?;
        return cx.refuse(Kind::Unsupported, format!("Root takes polynomials with rational coefficients here, up to degree {MOST}"));
    };
    if k < 1 || k as usize >= c.len() {
        return cx.refuse(Kind::Input, format!("This polynomial has the roots from 1 to {}", c.len() - 1));
    }
    if c.len() > 3 {
        return Ok(Out::Same);
    }
    if c.len() == 3 && (&(&c[1] * &c[1]) - &(&(&Rat::from(4) * &c[0]) * &c[2])).is_zero() {
        return Ok(Out::Done(Expr::rat(-&(&c[1] / &(&Rat::from(2) * &c[2])))));
    }
    Ok(radical(cx, &c, k as usize - 1)?.map_or(Out::Same, Out::Done))
}
pub(super) fn to_radicals(cx: &mut Cx, a: &[Expr]) -> R {
    let mut todo: Vec<Expr> = vec![];
    a[0].visit(&mut |t| {
        if is_root(t) && !todo.contains(t) {
            todo.push(t.clone());
        }
        true
    });
    let mut seen: Vec<(Expr, Expr)> = vec![];
    for t in todo {
        let (c, k) = (coefficients(&t.args()[0]).expect("it is a root"), t.args()[1].as_i64().expect("a number") as usize - 1);
        match radical(cx, &c, k)? {
            Some(v) => seen.push((t, v)),
            None => cx.note(format!("{} was not found in radicals here", t.text(80).0)),
        }
    }
    if seen.is_empty() {
        return Ok(Out::Done(a[0].clone()));
    }
    Ok(Out::Eval(a[0].rebuild_with(&|t| seen.iter().find(|s| s.0 == *t).map(|s| s.1.clone()), &mut |t| t)))
}
/// Two numbers are equal exactly if they are the same root of the same smallest polynomial.
pub(super) fn reduced(cx: &mut Cx, a: &[Expr]) -> R {
    let e = &a[0];
    if e.as_rat().is_some() {
        return Ok(Out::Done(e.clone()));
    }
    let Some(number) = Constant::new(cx, e).filter(|_| e.flags() & quod_expr::flag::INEXACT == 0) else { return Ok(Out::Same) };
    let unknown = |cx: &mut Cx| { cx.spend(0)?; cx.refuse(Kind::Unsupported, format!("The smallest polynomial of {} was not found here", e.text(60).0)) };
    // The polynomials of which it can be a root
    let many: Vec<Vec<Rat>> = if is_root(e) {
        let c = coefficients(&e.args()[0]).expect("it is a root");
        let (_, fs, full) = quod_poly::factor_full(&Poly::from_univariate(&c, 0));
        cx.spend(0)?;
        if !full {
            return unknown(cx);
        }
        fs.iter().filter_map(|f| f.0.univariate(0)).collect()
    } else {
        let plain = cx.quietly(&Expr::call("ToRadicals", vec![e.clone()]), 50_000_000)?.unwrap_or_else(|| e.clone());
        let Some(p) = cx.quietly(&Expr::call("MinimalPolynomial", vec![plain, name()]), 100_000_000)? else { return unknown(cx) };
        if p.head_name() == Some("MinimalPolynomial") || !p.contains(&name()) {
            return unknown(cx);
        }
        let Some(c) = coefficients(&Expr::fn2(sym::FUNCTION, name(), p)) else { return unknown(cx) };
        vec![c]
    };
    for bits in [80, 200, 500, 1000] {
        cx.spend(1000)?;
        let Some(z) = number.enclose(bits) else { continue };
        let Some(v) = many.iter().map(|c| all(c, bits)).collect::<Option<Vec<_>>>() else { continue };
        let near: Vec<(usize, usize)> = (0..v.len()).flat_map(|i| (0..v[i].len()).map(move |k| (i, k))).filter(|(i, k)| !apart(&v[*i][*k], &z)).collect();
        let [(i, k)] = near[..] else { continue };
        let slot = Expr::fn1(sym::SLOT, Expr::from(1));
        let f = Expr::fn1(sym::FUNCTION, written(cx, &many[i], &name())?.rebuild_with(&|t| (*t == name()).then(|| slot.clone()), &mut |e| e));
        let r = Expr::call("Root", vec![f, Expr::from(k as i64 + 1)]);
        return Ok(if many[i].len() > 3 { Out::Done(r) } else { Out::Eval(r) });
    }
    cx.refuse(Kind::Budget, format!("Which root of its polynomial {} is could not be decided", e.text(60).0))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn roots(c: &[i64], bits: usize) -> Option<Vec<(f64, f64)>> {
        Some(all(&c.iter().map(|c| Rat::from(*c)).collect::<Vec<_>>(), bits)?.iter().map(|z| z.to_f64()).collect())
    }
    #[test]
    fn all_of_them() {
        assert_eq!(roots(&[4, 0, 5, 0, 1], 80).unwrap(), [(0.0, -1.0), (0.0, 1.0), (0.0, -2.0), (0.0, 2.0)]);
        // Of (x - 1)(x - 2)...(x - 20)
        let mut p = vec![Rat::one()];
        for k in 1..=20 {
            let mut q = vec![Rat::zero(); p.len() + 1];
            for (i, c) in p.iter().enumerate() {
                q[i + 1] = &q[i + 1] + c;
                q[i] = &q[i] - &(c * &Rat::from(k));
            }
            p = q;
        }
        let v = all(&p, 100).unwrap();
        assert!((0..20).all(|k| v[k].is_real() && v[k].re.contains(&Rat::from(k as i64 + 1))));
        assert!(roots(&[1, -2, 1], 80).is_none());
    }
}
