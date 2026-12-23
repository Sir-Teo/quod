//! The classical orthogonal polynomials for whole orders, and lists of the terms of a polynomial.
use super::counting::index;
use super::number::N;
use super::R;
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr};
use quod_num::{Int, Rat};

const HERE: u32 = LISTABLE | NUMERIC;
pub(super) const FUNCTIONS: &[Function] = &[
    f("LegendreP", "LegendreP[n, x] is the Legendre polynomial of order n").attrs(HERE).args(2, 2).derivative(&["None", "#1 (#2 LegendreP[#1,#2]-LegendreP[#1-1,#2])/(#2^2-1)&"]).run(Exact, |cx, a| {
        // The polynomials of the orders n and -n - 1 are the same.
        let n = a[0].as_i64().map_or(a[0].clone(), |n| if n < 0 { (-1 - n).into() } else { n.into() });
        let Some(n) = index(cx, &n, "LegendreP")? else { return Ok(Out::Same) };
        let c = by_two(cx, n, Rat::one(), &|k| (Rat::frac(2 * k - 1, k), Rat::zero(), Rat::frac(k - 1, k)), Rat::one())?;
        at(cx, &c, &a[1])
    }).examples(&[("LegendreP[3,x]", "-3x/2+5x^3/2"), ("LegendreP[2,1/2]", "-1/8")]),
    f("ChebyshevT", "ChebyshevT[n, x] is the Chebyshev polynomial with T(Cos[t]) = Cos[n t]").attrs(HERE).args(2, 2).derivative(&["None", "#1 ChebyshevU[#1-1,#2]&"]).run(Exact, |cx, a| {
        let n = a[0].as_i64().map_or(a[0].clone(), |n| n.abs().into());
        let Some(n) = index(cx, &n, "ChebyshevT")? else { return Ok(Out::Same) };
        let c = by_two(cx, n, Rat::one(), &|_| (Rat::from(2), Rat::zero(), Rat::one()), Rat::one())?;
        at(cx, &c, &a[1])
    }).examples(&[("ChebyshevT[3,x]", "-3x+4x^3"), ("ChebyshevT[5,1]", "1")]),
    f("ChebyshevU", "ChebyshevU[n, x] is the Chebyshev polynomial with U(Cos[t]) Sin[t] = Sin[(n + 1) t]").attrs(HERE).args(2, 2).derivative(&["None", "((#1+1) ChebyshevT[#1+1,#2]-#2 ChebyshevU[#1,#2])/(#2^2-1)&"]).run(Exact, |cx, a| {
        if let Some(n) = a[0].as_i64().filter(|n| *n < 0) {
            return Ok(if n == -1 { Out::Done(0.into()) } else { Out::Eval(Expr::fn2(sym::TIMES, (-1).into(), Expr::call("ChebyshevU", vec![(-n - 2).into(), a[1].clone()]))) });
        }
        let Some(n) = index(cx, &a[0], "ChebyshevU")? else { return Ok(Out::Same) };
        let c = by_two(cx, n, Rat::from(2), &|_| (Rat::from(2), Rat::zero(), Rat::one()), Rat::one())?;
        at(cx, &c, &a[1])
    }).examples(&[("ChebyshevU[3,x]", "-4x+8x^3")]),
    f("HermiteH", "HermiteH[n, x] is the Hermite polynomial that belongs to Exp[-x^2]").attrs(HERE).args(2, 2).derivative(&["None", "2 #1 HermiteH[#1-1,#2]&"]).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "HermiteH")? else { return Ok(Out::Same) };
        let c = by_two(cx, n, Rat::from(2), &|k| (Rat::from(2), Rat::zero(), Rat::from(2 * (k - 1))), Rat::one())?;
        at(cx, &c, &a[1])
    }).examples(&[("HermiteH[3,x]", "-12x+8x^3")]),
    f("LaguerreL", "LaguerreL[n, x] is the Laguerre polynomial of order n, and LaguerreL[n, a, x] the generalized one").attrs(HERE).args(2, 3).derivative(&["None", "-LaguerreL[#1-1,1,#2]&"]).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "LaguerreL")? else { return Ok(Out::Same) };
        let (b, x) = if let [_, b, x] = a { (b.clone(), x) } else { (0.into(), &a[1]) };
        if let Some(b) = exact(&b) {
            let c = by_two(cx, n, Rat::from(-1), &|k| (Rat::frac(-1, k), &(&b + &Rat::from(2 * k - 1)) / &Rat::from(k), &(&b + &Rat::from(k - 1)) / &Rat::from(k)), Rat::one())?;
            return at(cx, &c, x);
        }
        // Binomial[n + b, n - k] (-x)^k/k!
        series(cx, n, |k| vec![rising(&b, k as i64 + 1, n - k), power(&times(-1, x), k), over(factorials(&[n - k, k]))])
    }).examples(&[("LaguerreL[2,x]", "1-2x+x^2/2"), ("LaguerreL[1,a,x]", "1+a-x")]),
    f("GegenbauerC", "GegenbauerC[n, a, x] is the Gegenbauer polynomial for the weight (1 - x^2)^(a - 1/2)").attrs(HERE).args(2, 3).derivative(&["None", "None", "2 #2 GegenbauerC[#1-1,#2+1,#3]&"]).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "GegenbauerC")? else { return Ok(Out::Same) };
        let [_, b, x] = a else {
            // The limit of GegenbauerC[n, a, x]/a for a to 0.
            return Ok(if n == 0 { Out::Done(Expr::symbol(sym::COMPLEX_INFINITY)) } else { Out::Eval(Expr::fn2(sym::TIMES, Expr::frac(2, n as i64), Expr::call("ChebyshevT", a.to_vec()))) });
        };
        if let Some(b) = exact(b) {
            let two = Rat::from(2);
            let c = by_two(cx, n, &two * &b, &|k| {
                let k1 = Rat::from(k - 1);
                (&(&(&k1 + &b) * &two) / &Rat::from(k), Rat::zero(), &(&k1 - &(&Rat::one() - &(&two * &b))) / &Rat::from(k))
            }, Rat::one())?;
            return at(cx, &c, x);
        }
        series(cx, n / 2, |k| vec![if k % 2 == 1 { (-1).into() } else { 1.into() }, rising(b, 0, n - k), power(&times(2, x), n - 2 * k), over(factorials(&[k, n - 2 * k]))])
    }).examples(&[("GegenbauerC[2,a,x]", "-a+2a x^2+2a^2 x^2"), ("GegenbauerC[2,1,x]", "-1+4x^2")]),
    f("JacobiP", "JacobiP[n, a, b, x] is the Jacobi polynomial for the weight (1 - x)^a (1 + x)^b").attrs(HERE).args(4, 4).derivative(&["None", "None", "None", "(#1+#2+#3+1)/2 JacobiP[#1-1,#2+1,#3+1,#4]&"]).run(Exact, |cx, a| {
        let Some(n) = index(cx, &a[0], "JacobiP")? else { return Ok(Out::Same) };
        let (p, q, x) = (&a[1], &a[2], &a[3]);
        let sum = Expr::fn2(sym::PLUS, p.clone(), q.clone());
        if let (Some(p), Some(q)) = (exact(p), exact(q)) {
            // In powers of (x - 1)/2, and from there in powers of x.
            let up = |r: &Rat, from: i64, k: usize| (0..k as i64).try_fold(Rat::one(), |s, j| {
                cx.spend(work_on(&s))?;
                Ok::<_, Stop>(&s * &(r + &Rat::from(from + j)))
            });
            let s = &p + &q;
            let mut c: Vec<Rat> = vec![];
            for k in 0..=n {
                cx.spend(16 * n as u64)?;
                c.push(&(&up(&p, k as i64 + 1, n - k)? * &up(&s, n as i64 + 1, k)?) / &Rat::from(factorials(&[n - k, k])));
            }
            let mut r: Vec<Rat> = vec![];
            for t in c.iter().rev() {
                // r (x - 1)/2 + t
                let half = Rat::frac(1, 2);
                let mut next = vec![Rat::zero(); r.len() + 1];
                for (k, v) in r.iter().enumerate() {
                    cx.spend(work_on(v))?;
                    let v = v * &half;
                    next[k + 1] = &next[k + 1] + &v;
                    next[k] = &next[k] - &v;
                }
                next[0] = &next[0] + t;
                r = next;
            }
            return at(cx, &r[..=n], x);
        }
        let u = Expr::fn2(sym::TIMES, Expr::frac(1, 2), Expr::fn2(sym::PLUS, x.clone(), (-1).into()));
        series(cx, n, |k| vec![rising(p, k as i64 + 1, n - k), rising(&sum, n as i64 + 1, k), power(&u, k), over(factorials(&[n - k, k]))])
    }).examples(&[("JacobiP[1,a,b,x]", "Expand[(a+1)+(a+b+2)(x-1)/2]"), ("JacobiP[2,0,0,x]", "-1/2+3x^2/2")]),
    f("MonomialList", "MonomialList[p, {x, y}] lists the terms of a polynomial, the highest powers of x first").args(1, 2).run(Exact, |cx, a| Ok(match terms(cx, a)? {
        None => Out::Same,
        Some((xs, t)) => Out::Eval(Expr::list(t.into_iter().map(|(e, c)| Expr::of(sym::TIMES, [c].into_iter().chain(xs.iter().zip(e).map(|(x, n)| power(x, n as usize))).collect())).collect())),
    })).examples(&[("MonomialList[(x+y)^2,{x,y}]", "{x^2,2x y,y^2}")]),
    f("CoefficientRules", "CoefficientRules[p, {x, y}] lists the powers of x and y in each term, and what they are multiplied with").args(1, 2).run(Exact, |cx, a| Ok(match terms(cx, a)? {
        None => Out::Same,
        Some((_, t)) => Out::Done(Expr::list(t.into_iter().map(|(e, c)| Expr::fn2(sym::RULE, Expr::ints(e), c)).collect())),
    })).examples(&[("CoefficientRules[(x+y)^2,{x,y}]", "{{2,0}->1,{1,1}->2,{0,2}->1}")]),
];

fn exact(e: &Expr) -> Option<Rat> {
    N::of(e)?.exact().cloned()
}
fn times(k: i64, x: &Expr) -> Expr {
    Expr::fn2(sym::TIMES, k.into(), x.clone())
}
/// A polynomial has a constant term and no `x^0`, which would want `x` to be different from 0.
fn power(x: &Expr, k: usize) -> Expr {
    if k == 0 { 1.into() } else { Expr::fn2(sym::POWER, x.clone(), (k as i64).into()) }
}
fn over(n: Int) -> Expr {
    Expr::rat(Rat::new(1.into(), n))
}
fn factorials(n: &[usize]) -> Int {
    n.iter().fold(Int::ONE, |r, n| &r * &Int::factorial(*n as u64))
}
/// (b + from) (b + from + 1) ..., `k` factors.
fn rising(b: &Expr, from: i64, k: usize) -> Expr {
    Expr::of(sym::TIMES, [1.into()].into_iter().chain((0..k as i64).map(|j| Expr::fn2(sym::PLUS, b.clone(), (from + j).into()))).collect())
}
fn series(cx: &Cx, n: usize, term: impl Fn(usize) -> Vec<Expr>) -> R {
    if n > 200 {
        return cx.refuse(Kind::Budget, "With names as parameters this polynomial would be too long");
    }
    cx.spend(64 * (n as u64 + 1) * (n as u64 + 1))?;
    Ok(Out::Eval(Expr::fn1(sym::EXPAND, Expr::of(sym::PLUS, (0..=n).map(|k| Expr::of(sym::TIMES, term(k))).collect()))))
}
/// The coefficients of the polynomial `n` of a family in which p(k) = (a x + b) p(k - 1) - c p(k - 2) with `(a, b, c) = next(k)`, and
/// p(0) = `one`. `first` is the coefficient of x in p(1); its constant is the `b` for 1.
fn by_two(cx: &Cx, n: usize, first: Rat, next: &dyn Fn(i64) -> (Rat, Rat, Rat), one: Rat) -> Result<Vec<Rat>, Stop> {
    let _room = cx.reserve(64 * n as u64)?;
    let (mut p, mut q) = (vec![one], vec![Rat::zero(), first]);
    if n == 0 {
        return Ok(p);
    }
    q[0] = next(1).1;
    for k in 2..=n {
        let (a, b, c) = next(k as i64);
        let mut r = vec![Rat::zero(); k + 1];
        for (j, v) in q.iter().enumerate() {
            cx.spend(work_on(v))?;
            if v.is_zero() {
                continue;
            }
            r[j + 1] = &r[j + 1] + &(&a * v);
            if !b.is_zero() {
                r[j] = &r[j] + &(&b * v);
            }
        }
        for (j, v) in p.iter().enumerate().filter(|v| !v.1.is_zero()) {
            cx.spend(work_on(v))?;
            r[j] = &r[j] - &(&c * v);
        }
        (p, q) = (q, r);
    }
    Ok(q)
}
/// The value of a polynomial at `x`. A machine number is taken as the fraction it is, so that nothing cancels on the way.
pub(super) fn at(cx: &mut Cx, c: &[Rat], x: &Expr) -> R {
    let value = |cx: &Cx, x: &Rat| -> Result<Rat, Stop> {
        let mut s = Rat::zero();
        for c in c.iter().rev() {
            cx.spend(work_on(&s))?;
            s = cx.afford(s.try_mul(x).and_then(|s| s.try_add(c)))?;
        }
        Ok(s)
    };
    if let Some(x) = exact(x) {
        return Ok(Out::Done(Expr::rat(value(cx, &x)?)));
    }
    if let Some(x) = x.as_real() {
        let Some(r) = Rat::from_f64(x) else { return Ok(Out::Same) };
        let v = value(cx, &r)?;
        cx.machine();
        return match v.to_f64() {
            f if f.is_finite() && (f != 0.0 || v.is_zero()) => Ok(Out::Done(Expr::real(f))),
            _ => Ok(Out::Done(super::number::N::Dec(super::number::round_to(&v, 27), super::number::MACHINE).expr())),
        };
    }
    cx.spend(16 * c.len() as u64)?;
    let t = c.iter().enumerate().filter(|c| !c.1.is_zero()).map(|(k, c)| Expr::fn2(sym::TIMES, Expr::rat(c.clone()), power(x, k))).collect();
    Ok(Out::Eval(Expr::of(sym::PLUS, t)))
}
/// For some additions and products with a long fraction, each of which is brought to lowest terms.
fn work_on(v: &Rat) -> u64 {
    let w = (v.num().bits() + v.den().bits()) as u64 / 64;
    32 + 32 * w + 4 * w * w
}
type Terms = Vec<(Vec<i64>, Expr)>;
/// The names, and for every term their exponents and its coefficient, the highest first.
fn terms(cx: &mut Cx, a: &[Expr]) -> Result<Option<(Vec<Expr>, Terms)>, Stop> {
    if a.iter().any(|x| x.as_sym().is_none() && cx.is_open(x)) {
        return Ok(None);
    }
    let e = super::poly::expand(cx, &a[0])?;
    let xs = match a.get(1) {
        None => super::poly::variables(cx, &e)?.args().to_vec(),
        Some(v) => super::list(v).to_vec(),
    };
    if !super::poly::is_polynomial(cx, &e, &xs)? {
        return cx.refuse(Kind::Input, format!("{} is no polynomial in these names", a[0].text(60).0));
    }
    let mut out: Terms = vec![(vec![], e)];
    for x in &xs {
        let mut next = vec![];
        for (k, c) in out {
            let l = super::poly::polynomial(cx, &c, x)?;
            cx.spend(4 * l.len() as u64)?;
            next.extend(l.into_iter().enumerate().filter(|(_, c)| !c.is_int(0)).map(|(n, c)| ([k.clone(), vec![n as i64]].concat(), c)));
        }
        out = next;
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(Some((xs, out)))
}
