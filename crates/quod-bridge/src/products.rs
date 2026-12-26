//! Products of `f` for whole numbers `k` from `lo` to a name: constants, powers whose exponents add up, and rational functions
//! with factors of the first degree, as factorials, quotients of values of Gamma, or a few factors that are left at both ends.
use crate::endless::{factors, minus, n, plus, pow, short, times};
use crate::pieces::coefficients;
use quod_expr::{sym, Expr};
use quod_kernel::{Cx, Stop};
use quod_num::Rat;

/// Neighbours that cancel are looked for this far apart.
const APART: i64 = 40;

fn to(b: Expr, e: Expr) -> Expr {
    Expr::fn2(sym::POWER, b, e)
}
fn factorial(e: Expr) -> Expr {
    Expr::call("Factorial", vec![e])
}
/// The formula, or `None`. Whoever asks compares it with factors that are multiplied.
pub fn formula(cx: &mut Cx, f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Result<Option<Expr>, Stop> {
    let count = plus(vec![hi.clone(), minus(lo), n(1)]);
    let whole = cx.value(&Expr::call("Factor", vec![Expr::call("Together", vec![f.clone()])]))?;
    // What is raised to the number of factors, as far as it is a number.
    if whole.is_int(0) {
        return Ok(Some(whole));
    }
    let (mut out, mut base) = (vec![], Rat::one());
    // k + s with its exponent. Those with k - s are counted from the other end.
    let mut line: Vec<(Expr, i64)> = vec![];
    for p in factors(&whole) {
        if !p.contains(k) {
            match p.as_rat() {
                Some(r) => base = base * r,
                None => out.push(to(p.clone(), count.clone())),
            }
            continue;
        }
        let (b, e) = p.args_if(sym::POWER).map_or((p, n(1)), |a| (&a[0], a[1].clone()));
        if !b.contains(k) {
            let s = cx.value(&Expr::call("Sum", vec![e, Expr::list(vec![k.clone(), lo.clone(), hi.clone()])]))?;
            if s.any(&mut |t| t.head_sym() == Some(sym::SUM)) {
                return Ok(None);
            }
            out.push(to(b.clone(), s));
            continue;
        }
        let (Some(e), Some(c)) = (e.as_i64(), coefficients(cx, b, k)?) else { return Ok(None) };
        let [b, a] = &c[..] else { return Ok(None) };
        let down = factors(a).first().and_then(|a| a.as_rat()).is_some_and(|a| a.is_neg());
        let a = if down { short(cx, minus(a))? } else { a.clone() };
        let s = short(cx, times(vec![b.clone(), pow(&a, -1)]))?;
        // s - k for k from lo to hi is j + s for j from -hi to -lo, and that is k + (s - hi - lo) again.
        let s = if down { short(cx, plus(vec![s, minus(hi), minus(lo)]))? } else { s };
        match a.as_rat().filter(|_| e.abs() < 1000) {
            Some(r) => base = base * r.pow(e),
            None => out.push(to(a, times(vec![n(e), count.clone()]))),
        }
        match line.iter_mut().find(|t| t.0 == s) {
            Some(t) => t.1 += e,
            None => line.push((s, e)),
        }
    }
    // (k + s + d)/(k + s): all but d factors at each end cancel.
    for i in 0..line.len() {
        for j in 0..line.len() {
            let (p, q) = (line[i].1, line[j].1);
            if p <= 0 || q >= 0 {
                continue;
            }
            let d = short(cx, plus(vec![line[i].0.clone(), minus(&line[j].0)]))?;
            let Some(d) = d.as_i64().filter(|d| d.abs() <= APART) else { continue };
            let e = p.min(-q);
            let s = line[if d > 0 { j } else { i }].0.clone();
            for t in 0..d.abs() {
                out.push(pow(&plus(vec![hi.clone(), s.clone(), n(t + 1)]), e * d.signum()));
                out.push(pow(&plus(vec![lo.clone(), s.clone(), n(t)]), -e * d.signum()));
            }
            line[i].1 -= e;
            line[j].1 += e;
        }
    }
    for (s, e) in line.into_iter().filter(|t| t.1 != 0) {
        let first = cx.value(&plus(vec![lo.clone(), s.clone()]))?;
        let last = cx.value(&plus(vec![hi.clone(), s]))?;
        let v = match first.as_rat() {
            Some(a) if a.is_int() && !a.is_neg() && !a.is_zero() => times(vec![factorial(last), pow(&factorial(cx.value(&plus(vec![first, n(-1)]))?), -1)]),
            Some(a) if a.is_zero() && e > 0 => return Ok(Some(n(0))),
            // One factor is 0 or has no value, but only where the range is long enough.
            Some(a) if a.is_int() => return Ok(None),
            // 1/2 (3/2) ... (m - 1/2) is (2 m)!/(4^m m!), with m = last + 1/2, and the powers of 4 count the factors too.
            Some(a) if (&a * &Rat::from(2)).is_int() && !a.is_neg() => {
                base = base * Rat::from(4).pow(-e);
                let mut up_to = |x: Expr| {
                    let m = cx.value(&plus(vec![x, Expr::frac(1, 2)]))?;
                    let twice = cx.value(&Expr::fn1(sym::EXPAND, times(vec![n(2), m.clone()])))?;
                    Ok(times(vec![factorial(twice), pow(&factorial(m), -1)]))
                };
                let (all, before) = (up_to(last)?, up_to(Expr::rat(&a - &Rat::one()))?);
                times(vec![all, pow(&before, -1)])
            }
            _ => times(vec![Expr::call("Gamma", vec![plus(vec![last, n(1)])]), pow(&Expr::call("Gamma", vec![first]), -1)]),
        };
        out.push(pow(&v, e));
    }
    out.push(to(Expr::rat(base), count));
    cx.value(&times(out)).map(Some)
}
