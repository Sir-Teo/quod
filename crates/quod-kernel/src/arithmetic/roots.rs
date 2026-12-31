//! Roots of polynomials by their number: the real ones first, from the least to the greatest, then the others by their real
//! parts, of two conjugates the one below the axis first.
use super::digits::Constant;
use super::poly;
use crate::registry::Out;
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr, Sym};
use quod_num::{ComplexBall, Rat};
use quod_poly::Poly;

type R = Result<Out, Stop>;

fn name() -> Expr {
    Expr::sym("$root")
}
/// The coefficients, from the constant on, if they are rational numbers.
fn coefficients(cx: &mut Cx, f: &Expr) -> Result<Option<Vec<Rat>>, Stop> {
    let e = cx.value(&Expr::apply(f.clone(), vec![name()]))?;
    if !e.contains(&name()) {
        return Ok(None);
    }
    let v = match poly::polynomial(cx, &e, &name()) {
        Ok(v) => v,
        Err(Stop::Refuse(..)) => return Ok(None),
        Err(s) => return Err(s),
    };
    Ok(v.iter().map(Expr::as_rat).collect())
}
fn written(cx: &mut Cx, c: &[Rat], x: &Expr) -> Result<Expr, Stop> {
    cx.value(&Expr::of(sym::PLUS, c.iter().enumerate().map(|(k, c)| Expr::fn2(sym::TIMES, Expr::rat(c.clone()), Expr::fn2(sym::POWER, x.clone(), Expr::from(k as i64)))).collect()))
}
/// All roots in radicals and in this order, if they are different and can be written so.
fn all(cx: &mut Cx, c: &[Rat]) -> Result<Option<Vec<Expr>>, Stop> {
    let p = Poly::from_univariate(c, 0);
    if p.try_gcd(&p.derivative(0)).is_none_or(|g| g.as_constant().is_none()) {
        return Ok(None);
    }
    let n = c.len() - 1;
    let r = |k: i64| Expr::rat(c[k as usize].clone());
    let v: Vec<Expr> = match n {
        1 => vec![cx.value(&Expr::rat(-&(&c[0] / &c[1])))?],
        2 => {
            let d = Expr::rat(&(&c[1] * &c[1]) - &(&(&Rat::from(4) * &c[0]) * &c[2]));
            let one = |s: i64| Expr::of(sym::TIMES, vec![Expr::fn2(sym::PLUS, Expr::fn2(sym::TIMES, Expr::from(-1), r(1)), Expr::fn2(sym::TIMES, Expr::from(s), Expr::fn1(Sym::new("Sqrt"), d.clone()))), Expr::fn2(sym::POWER, Expr::fn2(sym::TIMES, Expr::from(2), r(2)), Expr::from(-1))]);
            let two = Expr::list(vec![one(-1), one(1)]);
            let two = cx.value(&Expr::fn1(Sym::new("Expand"), two))?;
            two.args().to_vec()
        }
        _ => {
            let eq = Expr::fn2(sym::EQUAL, written(cx, c, &name())?, Expr::from(0));
            let s = cx.value(&Expr::call("Solve", vec![eq, name()]))?;
            let one = |r: &Expr| match r.args_if(sym::LIST)? { [r] => r.args_if(sym::RULE).filter(|r| r[0] == name()).map(|r| r[1].clone()), _ => None };
            let Some(v) = s.args_if(sym::LIST).and_then(|v| v.iter().map(one).collect::<Option<Vec<_>>>()) else { return Ok(None) };
            v
        }
    };
    if v.len() != n || v.iter().any(|x| x.bloom() != 0 && x.contains(&name()) || x.flags() & quod_expr::flag::INEXACT != 0) {
        return Ok(None);
    }
    for bits in [80, 200, 500] {
        cx.spend(1000 * n as u64)?;
        let Some(z) = v.iter().map(|x| Constant::new(cx, x)?.enclose(bits)).collect::<Option<Vec<ComplexBall>>>() else { continue };
        let apart = |a: &ComplexBall, b: &ComplexBall| !(a - b).contains_zero();
        if (0..n).any(|i| (0..i).any(|j| !apart(&z[i], &z[j]))) {
            continue;
        }
        // The conjugate of a root is a root: where only the ball itself touches its conjugate, the root is real
        let turned: Vec<ComplexBall> = z.iter().map(|z| ComplexBall { re: z.re.clone(), im: -&z.im }).collect();
        let real: Vec<bool> = (0..n).map(|i| (0..n).all(|j| (i == j) != apart(&turned[i], &z[j]))).collect();
        if (0..n).any(|i| !real[i] && z[i].im.sign().is_none_or(|s| s == 0)) {
            continue;
        }
        let less = |a: &quod_num::RealBall, b: &quod_num::RealBall| (a - b).sign().filter(|s| *s != 0).map(|s| s < 0);
        let mut at: Vec<usize> = (0..n).collect();
        let mut sure = true;
        at.sort_by(|i, j| {
            use std::cmp::Ordering::*;
            if i == j {
                return Equal;
            }
            if real[*i] != real[*j] {
                return if real[*i] { Less } else { Greater };
            }
            let by = |l: Option<bool>| l.map(|l| if l { Less } else { Greater });
            let conjugate = !apart(&turned[*i], &z[*j]);
            if conjugate {
                return by(z[*i].im.sign().map(|s| s < 0)).expect("it is not real");
            }
            match by(less(&z[*i].re, &z[*j].re)) {
                Some(o) => o,
                None => {
                    // Beside each other as far as can be seen: that is not decided here
                    sure = false;
                    Equal
                }
            }
        });
        if sure {
            return Ok(Some(at.into_iter().map(|k| v[k].clone()).collect()));
        }
    }
    Ok(None)
}
pub(super) fn root(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[1].as_i64() else { return Ok(Out::Same) };
    if a[0].head_sym() != Some(sym::FUNCTION) {
        return if a[0].bloom() != 0 && a[0].is_atom() { Ok(Out::Same) } else { cx.refuse(Kind::Input, "Root needs a polynomial as a function, such as Root[#^3 - 2 &, 1]") };
    }
    let Some(c) = coefficients(cx, &a[0])? else { return cx.refuse(Kind::Unsupported, "Root takes polynomials with rational coefficients here") };
    if k < 1 || k as usize >= c.len() {
        return cx.refuse(Kind::Input, format!("This polynomial has the roots from 1 to {}", c.len() - 1));
    }
    if c.len() > 3 {
        return Ok(Out::Same);
    }
    Ok(all(cx, &c)?.map_or(Out::Same, |v| Out::Done(v[k as usize - 1].clone())))
}
pub(super) fn to_radicals(cx: &mut Cx, a: &[Expr]) -> R {
    let mut seen: Vec<(Expr, Expr)> = vec![];
    let mut todo: Vec<Expr> = vec![];
    a[0].visit(&mut |t| {
        if t.head_name() == Some("Root") && t.len() == 2 && t.args()[1].as_i64().is_some() && !todo.contains(t) {
            todo.push(t.clone());
        }
        true
    });
    for t in todo {
        let (f, k) = (t.args()[0].clone(), t.args()[1].as_i64().expect("a number"));
        let Some(c) = coefficients(cx, &f)? else { continue };
        match all(cx, &c)? {
            Some(v) if k >= 1 && k as usize <= v.len() => seen.push((t.clone(), v[k as usize - 1].clone())),
            _ => {
                cx.note(format!("{} was not found in radicals here", t.text(80).0));
            }
        }
    }
    if seen.is_empty() {
        return Ok(Out::Done(a[0].clone()));
    }
    Ok(Out::Eval(a[0].rebuild_with(&|t| seen.iter().find(|s| s.0 == *t).map(|s| s.1.clone()), &mut |t| t)))
}
pub(super) fn reduced(cx: &mut Cx, a: &[Expr]) -> R {
    let e = &a[0];
    if e.as_rat().is_some() || cx.is_open(e) || e.bloom() != 0 && !e.any(&mut |t| t.head_name() == Some("Root")) {
        return Ok(if e.as_rat().is_some() { Out::Done(e.clone()) } else { Out::Same });
    }
    // Two numbers are equal exactly if they are the same root of the same smallest polynomial
    let plain = cx.value(&Expr::call("ToRadicals", vec![e.clone()]))?;
    let p = cx.value(&Expr::call("MinimalPolynomial", vec![plain.clone(), name()]))?;
    if p.head_name() == Some("MinimalPolynomial") || !p.contains(&name()) {
        return cx.refuse(Kind::Unsupported, format!("The smallest polynomial of {} was not found here", e.text(60).0));
    }
    let slot = Expr::fn1(sym::SLOT, Expr::from(1));
    let f = Expr::fn1(sym::FUNCTION, p.rebuild_with(&|t| (*t == name()).then(|| slot.clone()), &mut |t| t));
    let Some(c) = coefficients(cx, &f)? else { return cx.refuse(Kind::Unsupported, format!("The smallest polynomial of {} was not found here", e.text(60).0)) };
    if c.len() == 2 {
        return Ok(Out::Done(Expr::rat(-&(&c[0] / &c[1]))));
    }
    let Some(v) = all(cx, &c)? else {
        let p = written(cx, &c, &Expr::sym("x"))?;
        return cx.refuse(Kind::Unsupported, format!("{} is a root of {p} == 0, but which one of them was not found here", e.text(60).0));
    };
    for bits in [80, 200, 500] {
        let Some(z) = Constant::new(cx, &plain).and_then(|x| x.enclose(bits)) else { continue };
        let near: Vec<usize> = (0..v.len()).filter(|k| Constant::new(cx, &v[*k]).and_then(|x| x.enclose(bits)).is_none_or(|r| (&r - &z).contains_zero())).collect();
        if let [k] = near[..] {
            return Ok(Out::Done(if c.len() == 3 { v[k].clone() } else { Expr::call("Root", vec![f, Expr::from(k as i64 + 1)]) }));
        }
    }
    cx.refuse(Kind::Budget, format!("Which root of its polynomial {} is could not be decided", e.text(60).0))
}
