//! Decimals beyond the quick ways: integrals over several variables and regions, more digits than a machine number has,
//! slowly converging sums, and zeros anywhere in the complex plane.
use crate::tool::*;
use quod_expr::{sym, Expr, Sym};
use quod_kernel::{Basis, Cx, Found, Kind, Stop};
use quod_numeric::quad;

type R<T> = Result<T, Stop>;
type F = R<Found>;

/// `v` with the digits that an error of `e` leaves, and a word about them.
pub fn rounded(cx: &mut Cx, name: &str, v: f64, e: f64) -> f64 {
    let known = if v == 0.0 { 15 } else { ((v.abs().log10().floor() - (e.max(v.abs() * 1e-15)).log10().floor()) as i64).clamp(1, 15) as usize };
    cx.because(Sym::new(name), quod_kernel::Grade::Checked, format!("Two rules of different accuracy agree in about {known} digits"));
    if v == 0.0 { 0.0 } else { format!("{:.*e}", known.max(6) - 1, v).parse().unwrap_or(v) }
}
/// Options that only steer a search: they are read and have no say here.
pub fn without_hints(a: &[Expr]) -> Vec<Expr> {
    a.iter().filter(|e| !e.args_if(sym::RULE).is_some_and(|r| ["Method", "AccuracyGoal", "PrecisionGoal", "MaxRecursion", "MinRecursion", "MaxIterations", "MaxSteps", "GenerateConditions", "StepMonitor", "EvaluationMonitor", "VerifyConvergence", "NSumTerms"].iter().any(|n| r[0].is_sym(n)))).cloned().collect()
}
/// How many digits `WorkingPrecision -> n` asks for, and the call without it.
pub fn precision(cx: &mut Cx, a: &[Expr]) -> R<(Vec<Expr>, Option<u32>)> {
    let mut n = None;
    let mut left = vec![];
    for e in a {
        match e.args_if(sym::RULE) {
            Some([o, v]) if o.is_sym("WorkingPrecision") => n = match cx.value(v)? { v if v.is_sym("MachinePrecision") => None, v => match v.as_rat() { Some(v) if v.to_f64() >= 1.0 && v.to_f64() <= 300.0 => Some(v.to_f64() as u32), _ => return cx.refuse(Kind::Input, "WorkingPrecision has to be a number of digits from 1 to 300") } },
            _ => left.push(e.clone()),
        }
    }
    Ok((left, n.filter(|n| *n > 15)))
}
/// The solutions or eigenvalues that a search gave as machine numbers, with as many digits as are asked for: as roots of a
/// polynomial with the same place, or else by a search of more digits that begins there.
pub fn more_digits(cx: &mut Cx, a: &[Expr]) -> F {
    let call = &a[0];
    let plain = |cx: &mut Cx, c: &Expr| Ok(Found::Again(cx.value(c)?));
    let Some(digits) = cx.value(&a[1])?.as_i64().filter(|d| (16..=300).contains(d)) else { return plain(cx, call) };
    let machine = |e: &Expr| e.any(&mut |t| t.as_real().is_some());
    // What is shown in the end comes from the numbers worked out here, so the first ones are only looked at.
    let Some(v) = cx.quietly(call, 2_000_000_000)?.filter(|v| machine(v) && !machine(call)) else { return plain(cx, call) };
    let x = Expr::sym("\u{1}x");
    let (f, values) = match (call.head_name(), call.args(), v.args_if(sym::LIST)) {
        (Some("Eigenvalues"), [m], _) => {
            // Each number is compared with the eigenvalue that is known already.
            let (Some(p), Some(l)) = (cx.glance(&put("CharacteristicPolynomial[mm, xx]", &[("mm", m), ("xx", &x)]), 300_000_000)?, crate::decimals::elements(&v)) else { return plain(cx, call) };
            (p, l)
        }
        (Some("Solve" | "NSolve" | "Roots"), [q, y, ..], Some(l)) => {
            let y = y.args_if(sym::LIST).filter(|y| y.len() == 1).map_or(y.clone(), |y| y[0].clone());
            let one = |s: &Expr| match s.args() { [r] => r.args_if(sym::RULE).filter(|r| r[0] == y).map(|r| r[1].clone()), _ => None };
            let q = cx.value(q)?;
            let (Some(l), Some([p, q])) = (l.iter().map(one).collect::<Option<Vec<_>>>(), q.args_if(sym::EQUAL)) else { return plain(cx, call) };
            (at(&minus(p, q), &y, &x), l)
        }
        _ => return plain(cx, call),
    };
    let point = |cx: &mut Cx, e: &Expr| -> R<Option<quod_num::C64>> {
        let p = cx.compile(std::slice::from_ref(e), &[]).ok().and_then(|p| p.run::<quod_num::C64>(&[])).map(|v| v[0]);
        Ok(p.filter(|z| z.re.is_finite() && z.im.is_finite()))
    };
    // A polynomial knows its roots by their numbers, and those have as many digits as one likes.
    let mut roots = vec![];
    if let Some(p) = cx.glance(&put("Expand[Numerator[Together[ff]]]", &[("ff", &f)]), 300_000_000)? {
        let l = found(cx, "If[PolynomialQ[pp, xx], CoefficientList[pp, xx], {}]", &[("pp", &p), ("xx", &x)])?.and_then(|l| crate::decimals::elements(&l)).unwrap_or_default();
        if l.len() > 1 && l.len() < 200 && l.iter().all(|c| c.as_rat().is_some()) {
            let p = p.subst_raw(&x, &Expr::call("Slot", vec![Expr::from(1)]));
            for k in 1..l.len() {
                let r = cx.value(&put("Root[pp &, kk]", &[("pp", &p), ("kk", &Expr::from(k as i64))]))?;
                let n = cx.value(&Expr::fn1(sym::N, r.clone()))?;
                let Some(z) = point(cx, &n)? else { continue };
                roots.push((r, z));
            }
        }
    }
    let size = |z: quod_num::C64| z.re.hypot(z.im);
    let mut out = vec![];
    for w in &values {
        if !machine(w) {
            out.push(w.clone());
            continue;
        }
        let Some(z) = point(cx, w)? else { return plain(cx, call) };
        let near = roots.iter().filter(|r| size(r.1 - z) <= 1e-6 * (1e-6 + size(z))).collect::<Vec<_>>();
        let better = match near[..] {
            [r] => cx.value(&Expr::fn2(sym::N, r.0.clone(), digits.into()))?,
            [] => match crate::sharp::zero(cx, &f, &x, z, digits as u32)?.filter(|b| b.any(&mut |t| matches!(t.node(), quod_expr::Node::Dec(..)))) { Some(b) => b, None => return plain(cx, call) },
            _ => match near.iter().min_by(|r, s| size(r.1 - z).total_cmp(&size(s.1 - z))) { Some(r) => cx.value(&Expr::fn2(sym::N, r.0.clone(), digits.into()))?, None => return plain(cx, call) },
        };
        match point(cx, &better)? { Some(b) if size(b - z) <= 1e-6 * (1e-6 + size(z)) => out.push(better), _ => return plain(cx, call) }
    }
    let names: Vec<Expr> = if call.head_name() == Some("Eigenvalues") { out } else { out.into_iter().zip(v.args()).map(|(w, s)| Expr::list(vec![rule(&s.args()[0].args()[0], &w)])).collect() };
    cx.because(Sym::new("N"), quod_kernel::Grade::Checked, format!("Each value was worked out again to {digits} digits, beginning at the one that the search had found"));
    Ok(Found::Weak(Expr::list(names), Basis::Machine))
}
/// An integral with many digits: by its formula if it has one, otherwise by the double exponential rule.
pub fn sharp(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr, digits: u32) -> F {
    let n = Expr::from(digits as i64);
    let machine = cx.glance(&put("NIntegrate[ff, {xx, aa, bb}]", &[("ff", f), ("xx", x), ("aa", lo), ("bb", hi)]), 600_000_000)?.as_ref().and_then(quod_engine::numeric::real);
    if let Some(v) = cx.glance(&put("Integrate[ff, {xx, aa, bb}]", &[("ff", f), ("xx", x), ("aa", lo), ("bb", hi)]), 600_000_000)?.filter(|v| !unfinished(v) && v.flags() & quod_expr::flag::INEXACT == 0 && letters(v).is_empty()) {
        let w = cx.value(&put("N[vv, nn]", &[("vv", &v), ("nn", &n)]))?;
        if let (Some(a), Some(b)) = (quod_engine::numeric::real(&w), machine) {
            if (a - b).abs() <= 1e-7 * (1e-3 + b.abs()) {
                cx.note(format!("From the formula for this integral, {}", v.text(200).0));
                return Ok(Found::Weak(w, Basis::Certified));
            }
        }
    }
    match crate::sharp::quadrature(cx, f, x, lo, hi, digits)? {
        Some(v) if machine.is_none_or(|m| quod_engine::numeric::real(&v).is_some_and(|v| (v - m).abs() <= 1e-6 * (1e-3 + m.abs()))) => Ok(Found::Weak(v, Basis::Machine)),
        _ => cx.refuse(Kind::Unsupported, format!("{digits} digits of this integral were not reached: it has no formula here, and the quadrature did not settle")),
    }
}
/// A sum to infinity: the first terms, and the rest by Euler and Maclaurin; a sum whose signs take turns by the weights of
/// Cohen, Rodriguez Villegas and Zagier.
pub fn series(cx: &mut Cx, f: &Expr, k: &Expr, from: i64) -> R<Option<Found>> {
    let sign = put("(-1)^kk", &[("kk", k)]);
    let Some(f) = cx.glance(f, 10_000_000)? else { return Ok(None) };
    if f.contains(&sign) || f.any(&mut |t| t.args_if(sym::POWER).is_some_and(|p| p[0].is_int(-1) && p[1].contains(k))) {
        let Some(g) = found(cx, "Simplify[ff ss]", &[("ff", &f), ("ss", &sign)])? else { return Ok(None) };
        let g = at(&g, &put("(-1)^(2 kk)", &[("kk", k)]), &Expr::from(1));
        if g.any(&mut |t| t.args_if(sym::POWER).is_some_and(|p| p[0].is_int(-1))) { return Ok(None); }
        let Ok(p) = cx.compile(std::slice::from_ref(&g), std::slice::from_ref(k)) else { return Ok(None) };
        let at = |n: i64| p.run(&[n as f64]).map(|v: Vec<f64>| v[0]).filter(|v| v.is_finite());
        let speed = |from: i64, n: i32| -> Option<f64> {
            let d = (3.0 + 8f64.sqrt()).powi(n);
            let d = (d + 1.0 / d) / 2.0;
            let (mut b, mut c, mut s) = (-1.0, -d, 0.0);
            for k in 0..n as i64 { c = b - c; s += c * at(from + k)?; b *= (k as f64 + n as f64) * (k as f64 - n as f64) / ((k as f64 + 0.5) * (k as f64 + 1.0)); }
            Some(s / d)
        };
        let full = |skip: i64| -> Option<f64> { let mut s = 0.0; for k in 0..skip { s += at(from + k)? * if k % 2 == 0 { 1.0 } else { -1.0 }; } Some(s + speed(from + skip, 22)? * if skip % 2 == 0 { 1.0 } else { -1.0 }) };
        let (Some(a), Some(b)) = (full(10), full(25)) else { return Ok(None) };
        if (a - b).abs() > 1e-9 * (1e-3 + b.abs()) { return Ok(None); }
        let e = (a - b).abs();
        let b = if from % 2 == 0 { b } else { -b };
        cx.note("The signs take turns: summed up with the weights of Cohen, Rodriguez Villegas and Zagier.");
        return Ok(Some(Found::Weak(Expr::real(rounded(cx, "NSum", b, e.max(1e-14 * b.abs()))), Basis::Machine)));
    }
    let mut slopes = vec![f.clone()];
    for j in 1..=7 { let Some(d) = cx.glance(&put("D[ff, kk]", &[("ff", &slopes[j - 1]), ("kk", k)]), 20_000_000)? else { return Ok(None) }; slopes.push(d); }
    let Ok(p) = cx.compile(&slopes, std::slice::from_ref(k)) else { return Ok(None) };
    let at = |x: f64| p.run(&[x]).map(|v: Vec<f64>| v);
    let g = |x: f64| at(x).map_or(f64::NAN, |v| v[0]);
    // B_2j/(2j)!
    let w = [1.0 / 12.0, -1.0 / 720.0, 1.0 / 30240.0, -1.0 / 1_209_600.0];
    // A tail such as 1/(k Log[k]^2) goes to 0 so slowly that it has to be seen on the scale of the logarithm
    let u = Expr::sym("\u{1}u");
    let slow = found(cx, "Simplify[PowerExpand[(ff /. kk -> E^uu) E^uu]]", &[("ff", &f), ("kk", k), ("uu", &u)])?.and_then(|g| cx.compile(std::slice::from_ref(&g), std::slice::from_ref(&u)).ok());
    let full = |n: i64| -> Option<f64> {
        let mut s = 0.0;
        for j in from..n { s += at(j as f64)?[0]; }
        let v = at(n as f64)?;
        let fine = |r: &quad::Integral| r.error <= 1e-9 * (1e-3 + r.value.abs());
        let scaled = slow.as_ref().and_then(|p| quad::integrate(&|x: f64| p.run(&[x]).map_or(if x > 40.0 { 0.0 } else { f64::NAN }, |v: Vec<f64>| v[0]), (n as f64).ln(), f64::INFINITY, 1e-13, 1e-16).ok().filter(fine));
        let tail = match scaled {
            Some(r) => r,
            None => quad::integrate(&g, n as f64, f64::INFINITY, 1e-13, 1e-16).ok().filter(fine)?,
        };
        Some(s + tail.value + v[0] / 2.0 - (0..4).map(|j| w[j] * v[2 * j + 1]).sum::<f64>())
    };
    cx.spend(3_000_000)?;
    let (Some(a), Some(b)) = (full(from + 20), full(from + 45)) else { return Ok(None) };
    if (a - b).abs() > 1e-9 * (1e-6 + b.abs()) { return Ok(None); }
    cx.note("The first terms one by one, and the rest as an integral with the corrections of Euler and Maclaurin. Two places for the change from one to the other agree.");
    Ok(Some(Found::Weak(Expr::real(rounded(cx, "NSum", b, (a - b).abs().max(1e-14 * b.abs()))), Basis::Machine)))
}
/// A zero with a start in the complex plane, in a bracket, or with more digits.
pub fn zero(cx: &mut Cx, x: &Expr, f: &Expr, start: &[Expr], digits: Option<u32>) -> F {
    let none = |cx: &Cx| cx.refuse(Kind::Undefined, "The search did not end at a zero. Another starting point may lead to one");
    let give = |v: Expr| Expr::list(vec![rule(x, &v)]);
    let num = |cx: &mut Cx, e: &Expr| value_of(cx, e);
    let (at, span) = match start {
        [s] => (s.clone(), None),
        [s, t] => { let (Some(_), Some(_)) = (num(cx, s)?, num(cx, t)?) else { return none(cx) }; (s.clone(), None) }
        [s, l, h] => { let (Some(l), Some(h)) = (num(cx, l)?, num(cx, h)?) else { return none(cx) }; (s.clone(), Some((l.min(h), l.max(h)))) }
        _ => return cx.refuse(Kind::Input, "FindRoot takes {x, start}, {x, start, other start} or {x, start, least, greatest}"),
    };
    if let (Some((l, h)), None) = (span, digits) {
        let Ok(p) = cx.compile(std::slice::from_ref(f), std::slice::from_ref(x)) else { return none(cx) };
        let g = |x: f64| { quod_num::work::spend(50); p.run(&[x]).map_or(f64::NAN, |v: Vec<f64>| v[0]) };
        // The change of sign that is next to the start
        let s = num(cx, &at)?.unwrap_or((l + h) / 2.0);
        let grid: Vec<f64> = (0..=200).map(|k| l + (h - l) * k as f64 / 200.0).collect();
        let mut v: Vec<(f64, f64)> = grid.windows(2).filter(|w| g(w[0]) * g(w[1]) <= 0.0).map(|w| (w[0], w[1])).collect();
        v.sort_by(|a, b| ((a.0 + a.1) / 2.0 - s).abs().total_cmp(&((b.0 + b.1) / 2.0 - s).abs()));
        for (a, b) in v {
            if let Ok(r) = quod_numeric::roots::bracketed(&g, a, b) {
                // A pole changes its sign too
                if g(r.x[0]).abs() <= 1e-6 * (1.0 + g(a).abs().min(g(b).abs())) { cx.note("The function changes its sign there."); return Ok(Found::Weak(give(Expr::real(r.x[0])), Basis::Machine)); }
            }
        }
        cx.note(format!("No zero was found between {l} and {h}"));
        return none(cx);
    }
    let z = match num(cx, &at)? { Some(v) => quod_num::c64(v, 0.0), None => match cx.glance(&put("{N[Re[zz]], N[Im[zz]]}", &[("zz", &at)]), 4_000_000)?.and_then(|l| crate::decimals::elements(&l)).map(|l| l.iter().map(quod_engine::numeric::real).collect::<Option<Vec<f64>>>()) { Some(Some(v)) => quod_num::c64(v[0], v[1]), _ => return cx.refuse(Kind::Input, format!("The search needs a number to start from instead of {}", at.text(60).0)) } };
    let Some(v) = crate::sharp::zero(cx, f, x, z, digits.unwrap_or(16))? else { return none(cx) };
    if let Some((l, h)) = span { if !num(cx, &v)?.is_some_and(|v| v >= l && v <= h) { return none(cx); } }
    cx.note(format!("By Muller's method, and then with {} digits until nothing changed any more.", digits.unwrap_or(16)));
    Ok(Found::Weak(give(v), Basis::Machine))
}
/// NSum: the formula in decimals if there is one, and otherwise the sum itself.
pub fn sum(cx: &mut Cx, a: &[Expr]) -> F {
    let (a, digits) = precision(cx, &without_hints(a))?;
    let s = Expr::of(sym::SUM, a.clone());
    let n = match digits { Some(n) => Expr::fn2(sym::N, s, Expr::from(n as i64)), None => Expr::fn1(sym::N, s) };
    if let (None, 2, Some([k, lo, hi])) = (digits, a.len(), a.get(1).and_then(|r| r.args_if(sym::LIST))) {
        let (lo, hi) = (cx.value(lo)?, cx.value(hi)?);
        if let (Some(from), true, Some(_)) = (lo.as_i64(), hi.is(sym::INFINITY), k.as_sym()) {
            if let Some(v) = series(cx, &a[0], k, from)? { return Ok(v); }
        }
    }
    Ok(Found::Again(n))
}
