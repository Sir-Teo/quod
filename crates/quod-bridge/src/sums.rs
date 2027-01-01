//! Recurrences, transforms and convergence: the functions of `quod-sums`, and tests of what they answer.
use crate::calculus::unknown;
use crate::claims;
use quod_check as check;
use quod_engine::numeric;
use quod_expr::{sym, Expr};
use quod_kernel::{attr::*, Basis, Cx, Found, Function, Kind, Stop};
use quod_sums::{Outcome, Status};

pub type F = Result<Found, Stop>;

/// What the crate says to `name[a]`. A refusal leaves the call as it is and is told beside it.
pub fn ask(cx: &mut Cx, name: &str, a: &[Expr]) -> Result<Option<Outcome>, Stop> {
    let r = quod_sums::call(&Expr::call(name, a.to_vec()));
    // The meter of the kernel may have run out inside.
    cx.spend(200)?;
    Ok(match r {
        Some(o) if o.status == Status::Refused || o.value.is_none() => {
            if !o.reason.is_empty() {
                cx.note(sentence(&o.reason));
            }
            None
        }
        o => o,
    })
}
/// The crates give reasons as clauses.
pub fn sentence(s: &str) -> String {
    let mut c = s.chars();
    let s: String = c.next().map(|f| f.to_uppercase().collect::<String>()).unwrap_or_default() + c.as_str();
    if s.ends_with(['.', '!', '?', ')']) { s } else { s + "." }
}
/// The value with its conditions. `test` says how well it stood an independent test.
fn give(cx: &mut Cx, o: Outcome, test: impl FnOnce(&mut Cx, &Expr) -> Result<Basis, Stop>) -> F {
    let v = o.value.expect("not refused");
    if v.is_sym("Indeterminate") {
        return cx.refuse(quod_kernel::Kind::Undefined, "It diverges, so it has no value: what is added up does not come closer to any number");
    }
    for c in o.conditions {
        cx.covers(c)?;
    }
    let b = match o.status {
        Status::Exact => test(cx, &v)?,
        Status::Enclosed => Basis::Certified,
        _ => Basis::Unchecked,
    };
    if o.status == Status::Estimate {
        cx.note(sentence(&o.reason));
    }
    Ok(Found::Weak(v, b))
}
/// Numbers for the parameters of a formula, apart from `but`. They satisfy most conditions, being positive and no fractions
/// that a formula would treat in a special way.
fn chosen(e: &[&Expr], but: &[&Expr]) -> Vec<(Expr, Expr)> {
    let mut names: Vec<Expr> = e.iter().flat_map(|e| e.variables()).filter(|v| !but.contains(&v)).collect();
    names.sort_by_key(|n| n.to_string());
    names.dedup();
    names.into_iter().zip([(23, 17), (31, 19), (41, 29), (53, 31), (61, 53)].iter().cycle()).map(|(v, (p, q))| (v, Expr::frac(*p, *q))).collect()
}
fn put(e: &Expr, with: &[(Expr, Expr)]) -> Expr {
    with.iter().fold(e.clone(), |e, (x, v)| e.subst_raw(x, v))
}
fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * (1.0 + a.abs().max(b.abs()))
}
/// The integral of f(t) E^(-s t) from 0 on, or the sum of f(n) z^-n, worked out as a number at a few places.
fn transformed(cx: &mut Cx, f: &Expr, t: &Expr, s: &Expr, v: &Expr, sum: bool) -> Result<Basis, Stop> {
    let with = chosen(&[f, v], &[t, s]);
    let (f, v) = (put(f, &with), put(v, &with));
    let mut good = 0;
    for at in [9, 14] {
        let at = Expr::from(at);
        let Some(want) = numeric::real(&v.subst_raw(s, &at)) else { continue };
        let have = if sum {
            cx.spend(80 * f.size() * 8)?;
            let z = numeric::real(&at).unwrap();
            (0..80).map(|n| numeric::real(&f.subst_raw(t, &Expr::from(n))).map(|r| r * z.powi(-(n as i32)))).sum::<Option<f64>>()
        } else {
            let g = Expr::fn2(sym::TIMES, f.clone(), Expr::fn1(sym::EXP, Expr::of(sym::TIMES, vec![Expr::from(-1), at, t.clone()])));
            quod_numeric::ask::integrate(&g, t, &Expr::from(0), &Expr::symbol(sym::INFINITY)).ok().map(|r| r.value)
        };
        match have {
            Some(h) if h.is_finite() && !near(h, want, 1e-7) => return Ok(Basis::Unchecked),
            Some(h) if h.is_finite() => good += 1,
            _ => {}
        }
    }
    cx.spend(200)?;
    Ok(if good == 2 { Basis::Sampled } else { Basis::Unchecked })
}
/// Transformed back, is it the question again?
fn back(cx: &mut Cx, name: &str, v: &Expr, x: &Expr, y: &Expr, want: &Expr) -> Result<Basis, Stop> {
    let r = quod_sums::call(&Expr::call(name, vec![v.clone(), x.clone(), y.clone()]));
    cx.spend(200)?;
    let same = r.filter(|o| o.status == Status::Exact).and_then(|o| o.value).is_some_and(|w| check::equal(&w, want).is_some());
    Ok(if same { Basis::Certified } else { Basis::Unchecked })
}
fn names(cx: &Cx, xs: &[Expr]) -> Result<(), Stop> {
    xs.iter().try_for_each(|x| if x.as_sym().is_some() { unknown(cx, x) } else { cx.refuse(Kind::Input, format!("{} is not a variable", x.text(60).0)) })
}
/// A transform of a list or of a sum by its parts, where the whole is not known.
fn spread(name: &str, a: &[Expr]) -> Option<Found> {
    let l = a[0].args_if(sym::LIST)?;
    Some(Found::Again(Expr::list(l.iter().map(|f| Expr::call(name, [vec![f.clone()], a[1..].to_vec()].concat())).collect())))
}
fn forward(cx: &mut Cx, a: &[Expr], name: &str) -> F {
    if let Some(r) = spread(name, a) {
        return Ok(r);
    }
    unknown(cx, &a[1])?;
    let Some(o) = ask(cx, name, a)? else { return Ok(Found::Nothing) };
    let (f, t, s) = (a[0].clone(), a[1].clone(), a[2].clone());
    if s.as_sym().is_none() {
        return give(cx, o, |_, _| Ok(Basis::Unchecked));
    }
    give(cx, o, |cx, v| transformed(cx, &f, &t, &s, v, name == "ZTransform"))
}
fn inverse(cx: &mut Cx, a: &[Expr], name: &str, other: &str) -> F {
    if let Some(r) = spread(name, a) {
        return Ok(r);
    }
    names(cx, &a[1..3])?;
    let Some(o) = ask(cx, name, a)? else { return Ok(Found::Nothing) };
    give(cx, o, |cx, v| back(cx, other, v, &a[2], &a[1], &a[0]))
}
fn fourier(cx: &mut Cx, a: &[Expr], name: &str, other: &str) -> F {
    if let Some(r) = spread(name, a) {
        return Ok(r);
    }
    names(cx, &a[1..3])?;
    let Some(o) = ask(cx, name, a)? else { return Ok(Found::Nothing) };
    let plain = a.len() == 3;
    give(cx, o, |cx, v| if plain { back(cx, other, v, &a[2], &a[1], &a[0]) } else { Ok(Basis::Unchecked) })
}
/// GeneratingFunction[f, n, x] sums f x^n from n = 0 on: the Z transform at 1/x.
fn generating(cx: &mut Cx, a: &[Expr]) -> F {
    names(cx, &a[1..2])?;
    let z = Expr::sym("\u{1}z");
    let Some(mut o) = ask(cx, "ZTransform", &[a[0].clone(), a[1].clone(), z.clone()])? else { return Ok(Found::Nothing) };
    let over = Expr::fn2(sym::POWER, a[2].clone(), Expr::from(-1));
    // The kernel would ask for x to be different from 0, where the series has its first term and the formula too.
    let v = o.value.as_ref().unwrap().subst_raw(&z, &over);
    let v = crate::old::ask(cx, "Together", &[v.clone()])?.map_or(v, |r| r.0);
    for c in std::mem::take(&mut o.conditions) {
        match c.args_if(sym::GREATER) {
            // Abs[z] > r for z = 1/x
            Some([l, r]) if *l == Expr::fn1(sym::ABS, z.clone()) && !r.contains(&z) => {
                if !r.is_int(0) {
                    cx.covers(Expr::fn2(sym::LESS, Expr::fn1(sym::ABS, a[2].clone()), Expr::fn2(sym::POWER, r.clone(), Expr::from(-1))))?;
                }
            }
            _ => cx.covers(c.subst_raw(&z, &over))?,
        }
    }
    o.value = Some(v);
    let (f, n, x) = (a[0].clone(), a[1].clone(), a[2].clone());
    if x.as_sym().is_none() {
        return give(cx, o, |_, _| Ok(Basis::Unchecked));
    }
    give(cx, o, |cx, v| transformed(cx, &f, &n, &z, &v.subst_raw(&x, &Expr::fn2(sym::POWER, z.clone(), Expr::from(-1))), true))
}
/// The equations of a recurrence with the formula put in for the unknown sequence.
fn recurrence(cx: &mut Cx, a: &[Expr], name: &str) -> F {
    names(cx, &a[2..3])?;
    if name == "RSolve" && a[1].is_list() && !a[1].is_empty() {
        return match a[1].args() { [f] => recurrence(cx, &[a[0].clone(), f.clone(), a[2].clone()], name), _ => crate::forms::sequences(cx, a) };
    }
    if let Some(v) = if name == "RSolve" { crate::calculus::elsewhere(cx, name, a)? } else { None } { return Ok(v); }
    let (f, n) = (a[1].head().clone(), a[2].clone());
    let f = if a[1].is_atom() { a[1].clone() } else { f };
    if let Some(v) = crate::forms::curved(cx, &a[0], &f, &n)? {
        let v = if name == "RSolve" {
            let v = if a[1].is_atom() { Expr::fn2(sym::FUNCTION, Expr::list(vec![n.clone()]), v) } else { v.subst_raw(&n, a[1].args().first().unwrap_or(&n)) };
            Expr::list(vec![Expr::list(vec![Expr::fn2(sym::RULE, a[1].clone(), v)])])
        } else { v };
        return Ok(Found::Weak(v, Basis::Certified));
    }
    let Some(mut o) = ask(cx, name, a)? else { return Ok(Found::Nothing) };
    // A rule, as other equations are answered with.
    if let Some(v) = o.value.take() {
        o.value = Some(if name == "RSolve" && !v.is_list() {
            let v = if a[1].is_atom() { Expr::fn2(sym::FUNCTION, Expr::list(vec![n.clone()]), v) } else { v };
            Expr::list(vec![Expr::list(vec![Expr::fn2(sym::RULE, a[1].clone(), v)])])
        } else {
            v
        });
    }
    let eqs = a[0].args_if(sym::LIST).or(a[0].args_if(sym::AND)).map_or(vec![a[0].clone()], |v| v.to_vec());
    give(cx, o, |_, v| {
        // {{a[n] -> formula}} or the formula alone.
        let mut g = v.clone();
        while g.is_list() && !g.is_empty() {
            g = g.args()[0].clone();
        }
        if let Some([_, r]) = g.args_if(sym::RULE) {
            g = if let Some(b) = r.args_if(sym::FUNCTION).filter(|b| b.len() == 2) { b[1].clone() } else { r.clone() };
        }
        let fill = |e: &Expr, at: Option<i64>| {
            let e = e.rebuild_with(&|_| None, &mut |t| if *t.head() == f && t.len() == 1 && !t.is_atom() { g.subst_raw(&n, &t.args()[0]) } else { t });
            at.map_or(e.clone(), |k| e.subst_raw(&n, &Expr::from(k)))
        };
        let sides: Option<Vec<(Expr, Expr)>> = eqs.iter().map(|q| q.args_if(sym::EQUAL).filter(|q| q.len() == 2).map(|q| (q[0].clone(), q[1].clone()))).collect();
        let Some(sides) = sides else { return Ok(Basis::Unchecked) };
        if sides.iter().all(|(l, r)| check::equal(&fill(l, None), &fill(r, None)).is_some()) {
            return Ok(Basis::Certified);
        }
        for (l, r) in &sides {
            for k in 3..9 {
                let set = |e: &Expr| e.rebuild_with(&|_| None, &mut |t| if t.head_name() == Some("C") { Expr::frac(17, 11) } else { t });
                let (l, r) = (set(&fill(l, Some(k))), set(&fill(r, Some(k))));
                let at = chosen(&[&l, &r], &[]);
                let (Some(x), Some(y)) = (numeric::real(&put(&l, &at)), numeric::real(&put(&r, &at))) else { return Ok(Basis::Unchecked) };
                if (x - y).abs() > 1e-9 * (1.0 + x.abs() + y.abs()) {
                    return Ok(Basis::Unchecked);
                }
            }
        }
        Ok(Basis::Sampled)
    })
}
fn plain(cx: &mut Cx, name: &str, a: &[Expr]) -> F {
    let Some(o) = ask(cx, name, a)? else { return Ok(Found::Nothing) };
    cx.note(sentence(&o.reason));
    give(cx, o, |_, _| Ok(Basis::Unchecked))
}
/// `FourierSeries[f, t, n]` is about the period from -Pi to Pi.
fn periodic(cx: &mut Cx, a: &[Expr]) -> F {
    let pi = Expr::symbol(sym::PI);
    let r = match a[1].args_if(sym::LIST) {
        Some([_, _, _]) => a[1].clone(),
        Some(_) => return cx.refuse(Kind::Input, "FourierSeries needs the letter and both ends of one period, such as {t, 0, 2}"),
        None => Expr::list(vec![a[1].clone(), Expr::fn2(sym::TIMES, Expr::from(-1), pi.clone()), pi]),
    };
    let many = a[2].as_i64();
    let k = if many.is_some() { Expr::sym("\u{1}k") } else { a[2].clone() };
    names(cx, &[r.args()[0].clone(), k.clone()])?;
    let Some(o) = ask(cx, "FourierSeries", &[a[0].clone(), r.clone(), k.clone()])? else { return Ok(Found::Nothing) };
    match many {
        None => {
            cx.note(sentence(&o.reason));
            give(cx, o, |_, _| Ok(Basis::Unchecked))
        }
        Some(m) if (0..=1000).contains(&m) => {
            // The sum over k with its first terms worked out.
            let v = o.value.clone().unwrap();
            let v = v.rebuild_with(&|_| None, &mut |t| match t.args_if(sym::SUM) {
                Some([f, r]) if r.args_if(sym::LIST).is_some_and(|r| r.len() == 3 && r[0] == k) => Expr::fn2(sym::SUM, f.clone(), Expr::list(vec![k.clone(), r.args()[1].clone(), Expr::from(m)])),
                _ => t,
            });
            if v.contains(&k) && !v.any(&mut |t| t.head_sym() == Some(sym::SUM)) {
                return Ok(Found::Nothing);
            }
            for c in o.conditions.iter().filter(|c| !c.contains(&k)) {
                cx.covers(c.clone())?;
            }
            let v = cx.value(&v)?;
            waves_up_to(cx, &a[0], r.args(), m, v)
        }
        Some(_) => cx.refuse(Kind::Input, "The number of terms of a Fourier series is from 0 to 1000 here"),
    }
}
/// A finite Fourier series without the waves of a higher order than `m`, which a formula may have beside its sum, as that of
/// `Sin[3 x]` has. Each coefficient is compared with the integral it stands for.
fn waves_up_to(cx: &mut Cx, f: &Expr, range: &[Expr], m: i64, v: Expr) -> F {
    let [x, lo, hi] = range else { return Ok(Found::Nothing) };
    let all = cx.value(&Expr::fn1(sym::EXPAND, v.clone()))?;
    // Sin[w x] goes round once in the period for w = 2 Pi/(hi - lo).
    let unit = Expr::fn2(sym::TIMES, Expr::fn2(sym::PLUS, hi.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), lo.clone())), Expr::fn2(sym::POWER, Expr::fn2(sym::TIMES, Expr::from(2), Expr::symbol(sym::PI)), Expr::from(-1)));
    let (mut kept, mut high) = (vec![], false);
    for t in all.args_if(sym::PLUS).map_or(vec![all.clone()], |v| v.to_vec()) {
        let mut top = 0;
        for w in t.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(&t)).iter().filter(|w| w.contains(x)) {
            let (Some(sym::SIN | sym::COS), [u]) = (w.head_sym(), w.args()) else { return Ok(Found::Weak(v, Basis::Unchecked)) };
            let k = cx.value(&Expr::call("Simplify", vec![Expr::of(sym::TIMES, vec![Expr::fn2(sym::D, u.clone(), x.clone()), unit.clone()])]))?;
            let Some(k) = k.as_rat().filter(|k| k.is_int()).and_then(|k| k.abs().to_i64()) else { return Ok(Found::Weak(v, Basis::Unchecked)) };
            top += k;
        }
        if top > m { high = true } else { kept.push(t) }
    }
    let v = if high { cx.value(&Expr::of(sym::PLUS, kept))? } else { v };
    // The waves are at right angles to each other, so the integral of f times one of them is that of the series times it.
    let mut same = f.variables().iter().all(|y| y == x);
    for k in 0..=m.min(5) {
        for h in if k == 0 { &["Cos"][..] } else { &["Cos", "Sin"] } {
            if !same { break; }
            let w = Expr::call(h, vec![Expr::of(sym::TIMES, vec![Expr::from(k), x.clone(), Expr::fn2(sym::POWER, unit.clone(), Expr::from(-1))])]);
            let mut part = |g: &Expr| cx.glance(&Expr::call("NIntegrate", vec![Expr::fn2(sym::TIMES, g.clone(), w.clone()), Expr::list(range.to_vec())]), 100_000_000).map(|v| v.as_ref().and_then(numeric::real));
            let (Some(a), Some(b)) = (part(f)?, part(&v)?) else { same = false; break };
            if (a - b).abs() > 1e-7 * (1.0 + a.abs()) {
                cx.note("A test with numbers disagreed with the formula for the coefficients, so it is not shown.");
                return Ok(Found::Nothing);
            }
        }
    }
    Ok(Found::Weak(v, if same { Basis::Sampled } else { Basis::Unchecked }))
}
/// An infinite sum, added up as far as it takes at two places where its conditions hold.
fn endless(cx: &mut Cx, f: &Expr, k: &Expr, lo: &Expr, v: &Expr, needs: &[Expr]) -> Result<Basis, Stop> {
    let names: Vec<Expr> = chosen(&[f, v], &[k]).into_iter().map(|n| n.0).collect();
    let mut needs = needs.to_vec();
    if !names.is_empty() {
        // The ratio test says where it converges: the sum of x^k is 1/(1 - x) for |x| < 1 only.
        let next = quod_engine::simplify::simplify(&quod_engine::arith::div(&f.subst_raw(k, &quod_engine::arith::add(k, &Expr::from(1))), f));
        // Asked without relying on it: one condition more can only narrow what is said, and the samples are taken inside it.
        let to = Expr::fn2(sym::RULE, k.clone(), Expr::symbol(sym::INFINITY));
        let r = crate::old::ask(cx, "Limit", &[next, to])?.map_or(Expr::null(), |r| r.0);
        if r.variables().iter().all(|n| names.contains(n)) && !r.variables().is_empty() && !r.any(&mut |t| t.head_name() == Some("Limit")) {
            let c = Expr::fn2(sym::LESS, Expr::fn1(sym::ABS, r), Expr::from(1));
            cx.covers(c.clone())?;
            needs.push(c);
        }
    }
    let Some(lo) = lo.as_i64() else { return Ok(Basis::Unchecked) };
    let tries = [[3, 10], [-2, 7], [5, 4], [7, 3], [-9, 4]];
    let mut good = 0;
    for (j, _) in tries.iter().enumerate() {
        let with: Vec<(Expr, Expr)> = names.iter().enumerate().map(|(i, n)| (n.clone(), { let [p, q] = tries[(i + j) % tries.len()]; Expr::frac(p, q) })).collect();
        let at: Vec<_> = with.iter().filter_map(|(n, v)| Some((n.clone(), numeric::c(numeric::real(v)?, 0.0)))).collect();
        if !needs.iter().all(|c| numeric::truth(c, &at) == Some(true)) {
            continue;
        }
        // Where it does not converge the formula is no answer, and nothing said so.
        let Ok(q) = numeric::sum_infinite(&put(f, &with), k, lo) else { return Ok(Basis::Unchecked) };
        cx.spend(200)?;
        let w = put(v, &with);
        let w = match numeric::eval(&w, &[]) {
            Some(w) => w,
            // Zeta and its like are known to the kernel alone.
            None => match cx.value(&Expr::call("N", vec![w]))?.as_real() {
                Some(w) => numeric::c(w, 0.0),
                None => continue,
            },
        };
        if w.add(q.val.scale(-1.0)).abs() > 10.0 * q.err + 1e-8 * q.mass {
            return cx.refuse(Kind::Unsupported, "Adding the terms numerically gives a different value than the formula that was found, so it is not shown");
        }
        good += 1;
        if good == 2 || names.is_empty() {
            cx.because(sym::SUM, quod_kernel::Grade::Checked, "Adding the terms numerically, with an estimate of the tail, gives the same value");
            return Ok(Basis::Sampled);
        }
    }
    Ok(Basis::Unchecked)
}
/// A sum that the older formulas had nothing to say about.
pub fn sum(cx: &mut Cx, f: &Expr, r: &Expr) -> Result<Option<Found>, Stop> {
    let Some(o) = ask(cx, "Sum", &[f.clone(), r.clone()])? else { return Ok(None) };
    let v = o.value.clone().unwrap();
    if v.flags() & quod_expr::flag::INFINITE != 0 || v.is_sym("Indeterminate") {
        cx.because(sym::SUM, quod_kernel::Grade::Unverified, sentence(&o.reason).trim_end_matches('.').to_string());
    }
    if v.any(&mut |t| t.head_sym() == Some(sym::SUM)) {
        return Ok(None);
    }
    let (r, f, needs) = (r.args(), f.clone(), o.conditions.clone());
    let (k, lo, hi) = (r[0].clone(), r[1].clone(), r[2].clone());
    give(cx, o, |cx, v| {
        // Added up for a few upper ends.
        if hi.is(sym::INFINITY) && !v.is_sym("Indeterminate") && v.flags() & quod_expr::flag::INFINITE == 0 {
            return endless(cx, &f, &k, &lo, v, &needs);
        }
        // The upper end is a name, or a formula in one, as in the sum of Binomial[2 n, k] up to 2 n.
        let [n] = &hi.variables()[..] else { return Ok(Basis::Unchecked) };
        let with = chosen(&[&f, v, &lo], &[&k, n]);
        let (f, v, lo) = (put(&f, &with), put(v, &with), put(&lo, &with));
        let Some(lo) = lo.as_i64() else { return Ok(Basis::Unchecked) };
        let mut tries = vec![];
        for at in (0..60).map(Expr::from) {
            if let Some(m) = cx.value(&hi.subst_raw(n, &at))?.as_i64().filter(|m| (lo + 2..lo + 200).contains(m)) {
                tries.push((at, m));
            }
        }
        if tries.len() < 9 {
            return Ok(Basis::Unchecked);
        }
        for (at, m) in [tries.swap_remove(1), tries.swap_remove(6)] {
            let added: Option<f64> = (lo..=m).map(|j| numeric::real(&f.subst_raw(&k, &Expr::from(j)).subst_raw(n, &at))).sum();
            if !added.zip(numeric::real(&v.subst_raw(n, &at))).is_some_and(|(a, b)| near(a, b, 1e-9)) {
                return Ok(Basis::Unchecked);
            }
        }
        cx.spend(200)?;
        Ok(Basis::Sampled)
    }).map(Some)
}

const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
pub(crate) fn second(a: &[Expr]) -> Vec<Expr> {
    a.get(1).map(|x| x.args_if(sym::LIST).and_then(|l| l.first()).unwrap_or(x).clone()).into_iter().collect()
}
pub const FUNCTIONS: &[Function] = &[
    f("LaplaceTransform", "LaplaceTransform[f, t, s] is the integral of f E^(-s t) over t from 0 to Infinity", 3, 3).binds(second).nearly().search(|cx, a| forward(cx, a, "LaplaceTransform"), claims::never).examples(&[("LaplaceTransform[t^2,t,s]", "2/s^3"), ("LaplaceTransform[Sin[t],t,s]", "1/(s^2+1)")]),
    f("InverseLaplaceTransform", "InverseLaplaceTransform[F, s, t] is the function of t with this Laplace transform", 3, 3).binds(second).search(|cx, a| inverse(cx, a, "InverseLaplaceTransform", "LaplaceTransform"), claims::never).examples(&[("InverseLaplaceTransform[1/(s+1),s,t]", "Exp[-t]")]),
    f("FourierTransform", "FourierTransform[f, t, w] is the integral of f E^(I w t) over all t, divided by Sqrt[2 Pi]", 3, 4).binds(second).nearly().search(|cx, a| fourier(cx, a, "FourierTransform", "InverseFourierTransform"), claims::never).examples(&[("FourierTransform[Exp[-t^2/2],t,w]", "Exp[-w^2/2]")]),
    f("InverseFourierTransform", "InverseFourierTransform[F, w, t] is the function of t with this Fourier transform", 3, 3).binds(second).search(|cx, a| fourier(cx, a, "InverseFourierTransform", "FourierTransform"), claims::never).examples(&[("InverseFourierTransform[Exp[-w^2],w,t]", "E^(-t^2/4)/Sqrt[2]")]),
    f("FourierSeries", "FourierSeries[f, {t, a, b}, n] is the Fourier series of the function that repeats f from a to b; with a number n, its first terms", 3, 3).binds(second).nearly().search(periodic, claims::never).examples(&[("FourierSeries[t,{t,-Pi,Pi},3]", "2 Sin[t]-Sin[2t]+2 Sin[3t]/3")]),
    f("ZTransform", "ZTransform[f, n, z] is the sum of f z^(-n) over n from 0 to Infinity", 3, 3).binds(second).search(|cx, a| forward(cx, a, "ZTransform"), claims::never).examples(&[("ZTransform[1,n,z]", "z/(z-1)")]),
    f("InverseZTransform", "InverseZTransform[F, z, n] is the sequence with this Z transform", 3, 3).binds(second).search(|cx, a| inverse(cx, a, "InverseZTransform", "ZTransform"), claims::never).examples(&[("InverseZTransform[z/(z-2),z,n]", "2^n")]),
    f("GeneratingFunction", "GeneratingFunction[f, n, x] is the sum of f x^n over n from 0 to Infinity", 3, 3).binds(second).search(generating, claims::never).examples(&[("Together[GeneratingFunction[1,n,x]-1/(1-x)]", "0")]),
    f("RSolve", "RSolve[{equation, starting values}, a[n], n] solves a recurrence", 3, 3).attrs(HOLD_FIRST).search(|cx, a| recurrence(cx, a, "RSolve"), claims::never).examples(&[("RSolve[{a[n+1]==2a[n],a[0]==3},a[n],n]", "{{a[n]->3 2^n}}")]),
    f("RSolveValue", "RSolveValue[{equation, starting values}, a[n], n] is the formula for a[n]", 3, 3).attrs(HOLD_FIRST).search(|cx, a| recurrence(cx, a, "RSolveValue"), claims::never).examples(&[("RSolveValue[{a[n+1]==2a[n],a[0]==3},a[n],n]", "3 2^n")]),
    f("NSum", "NSum[f, {n, a, b}] is a sum in decimals", 2, usize::MAX).attrs(HOLD_ALL).binds(second).search(crate::numbers::sum, claims::never).examples(&[("NSum[1/n^2,{n,1,Infinity}]", "N[Pi^2/6]")]),
    f("SumConvergence", "SumConvergence[f, n] says whether the sum of f over n to Infinity converges", 2, 2).binds(second).nearly().search(|cx, a| plain(cx, "SumConvergence", a), claims::never).examples(&[("SumConvergence[1/n^2,n]", "True")]),
    f("FindSequenceFunction", "FindSequenceFunction[{a1, a2, ...}, n] guesses a formula for a sequence from its first terms", 2, 2).search(|cx, a| plain(cx, "FindSequenceFunction", a), claims::never).examples(&[("FindSequenceFunction[{1,4,9,16,25,36,49},n]", "n^2")]),
    f("FindLinearRecurrence", "FindLinearRecurrence[{a1, a2, ...}] guesses the numbers c with a(n) = c1 a(n-1) + c2 a(n-2) + ...", 1, 1).search(|cx, a| plain(cx, "FindLinearRecurrence", a), claims::never).examples(&[("FindLinearRecurrence[{1,1,2,3,5,8,13,21}]", "{1,1}")]),
];
