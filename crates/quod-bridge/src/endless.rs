//! Integrals over the whole line of a rational function times sines and cosines, by residues, and products without an end of
//! rational functions, by values of Gamma. Every value found is compared with one that is added up.
use crate::pieces::coefficients;
use quod_engine::numeric::real;
use quod_expr::{sym, Expr};
use quod_kernel::{Basis, Cx, Found, Stop};
use quod_num::{Int, Rat};

pub fn n(k: i64) -> Expr {
    Expr::from(k)
}
pub fn times(v: Vec<Expr>) -> Expr {
    Expr::of(sym::TIMES, v)
}
pub fn plus(v: Vec<Expr>) -> Expr {
    Expr::of(sym::PLUS, v)
}
pub fn minus(e: &Expr) -> Expr {
    times(vec![n(-1), e.clone()])
}
pub fn pow(b: &Expr, k: i64) -> Expr {
    Expr::fn2(sym::POWER, b.clone(), n(k))
}
fn half(e: &Expr) -> Expr {
    times(vec![Expr::frac(1, 2), e.clone()])
}
pub fn short(cx: &mut Cx, e: Expr) -> Result<Expr, Stop> {
    let v = cx.value(&e)?;
    if v.is_atom() || v.is_number() { Ok(v) } else { cx.value(&Expr::fn1(sym::SIMPLIFY, v)) }
}
pub fn factors(e: &Expr) -> &[Expr] {
    e.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(e))
}
/// Bases and whole exponents of the factors.
fn powers(e: &Expr) -> Option<Vec<(Expr, i64)>> {
    factors(e).iter().map(|f| match f.args_if(sym::POWER) {
        Some([b, k]) if !f.is_number() => k.as_i64().map(|k| (b.clone(), k)),
        _ => Some((f.clone(), 1)),
    }).collect()
}

// ---------- numbers u + v I with formulas for u and v ----------
type Z = (Expr, Expr);
fn mul(cx: &mut Cx, a: &Z, b: &Z) -> Result<Z, Stop> {
    let two = |p: &Expr, q: &Expr, r: &Expr, s: &Expr, k: i64| plus(vec![times(vec![p.clone(), q.clone()]), times(vec![n(k), r.clone(), s.clone()])]);
    Ok((short(cx, two(&a.0, &b.0, &a.1, &b.1, -1))?, short(cx, two(&a.0, &b.1, &a.1, &b.0, 1))?))
}
fn add(cx: &mut Cx, a: &Z, b: &Z) -> Result<Z, Stop> {
    Ok((short(cx, plus(vec![a.0.clone(), b.0.clone()]))?, short(cx, plus(vec![a.1.clone(), b.1.clone()]))?))
}
fn inverse(cx: &mut Cx, a: &Z) -> Result<Z, Stop> {
    let d = pow(&plus(vec![pow(&a.0, 2), pow(&a.1, 2)]), -1);
    Ok((short(cx, times(vec![a.0.clone(), d.clone()]))?, short(cx, times(vec![n(-1), a.1.clone(), d]))?))
}
/// The first `m` coefficients of a polynomial around `z`, by dividing by `x - z` again and again.
fn around(cx: &mut Cx, c: &[Expr], z: &Z, m: usize) -> Result<Vec<Z>, Stop> {
    let mut c: Vec<Z> = c.iter().map(|c| (c.clone(), n(0))).collect();
    let mut out = vec![];
    while out.len() < m {
        if c.is_empty() {
            out.push((n(0), n(0)));
            continue;
        }
        for i in (0..c.len() - 1).rev() {
            let t = mul(cx, &c[i + 1].clone(), z)?;
            c[i] = add(cx, &c[i].clone(), &t)?;
        }
        out.push(c.remove(0));
    }
    Ok(out)
}

// ---------- integrals ----------
/// A zero `z` of the denominator above the real line or on it, and how often it is one.
struct Pole {
    z: Z,
    times: usize,
}
/// The zeros of `d` with an imaginary part that is not negative, and the conditions for it. `None`: some are not known.
fn poles(cx: &mut Cx, d: &Expr, x: &Expr, needs: &mut Vec<Expr>) -> Result<Option<Vec<Pole>>, Stop> {
    let d = cx.value(&Expr::call("Factor", vec![d.clone()]))?;
    let Some(v) = powers(&d) else { return Ok(None) };
    let mut out = vec![];
    for (f, k) in v {
        if !f.contains(x) {
            continue;
        }
        let Some(c) = coefficients(cx, &f, x)?.filter(|_| k > 0) else { return Ok(None) };
        let per = |c: &Expr, a: &Expr| times(vec![c.clone(), pow(a, -1)]);
        let mut quadratics = vec![];
        match &c[..] {
            [b, a] => {
                let c = Expr::fn2(sym::UNEQUAL, a.clone(), n(0));
                if cx.decide(&c) != Some(true) {
                    needs.push(c);
                }
                out.push(Pole { z: (short(cx, minus(&per(b, a)))?, n(0)), times: k as usize });
            }
            [c, b, a] => quadratics.push((short(cx, per(b, a))?, short(cx, per(c, a))?)),
            // x^4 + p x^2 + q is a product of two quadratics: (x^2 + r)^2 - s^2 x^2 with r^2 = q and s^2 = 2 r - p, where both
            // roots are real.
            [c, b, p, d, a] if b.is_int(0) && d.is_int(0) => {
                let (p, q) = (short(cx, per(p, a))?, short(cx, per(c, a))?);
                let r = short(cx, Expr::fn1(sym::SQRT, q.clone()))?;
                let s2 = short(cx, plus(vec![times(vec![n(2), r.clone()]), minus(&p)]))?;
                let yes = |cx: &mut Cx, e: &Expr| cx.decide(&Expr::fn2(sym::GREATER, e.clone(), n(0))) == Some(true);
                if yes(cx, &q) && yes(cx, &s2) {
                    let s = short(cx, Expr::fn1(sym::SQRT, s2))?;
                    quadratics.extend([(s.clone(), r.clone()), (short(cx, minus(&s))?, r)]);
                } else {
                    // Otherwise x^2 itself is one of two real numbers.
                    let root = Expr::fn1(sym::SQRT, plus(vec![pow(&half(&p), 2), minus(&q)]));
                    for t in [root.clone(), minus(&root)] {
                        let c = short(cx, plus(vec![half(&p), t]))?;
                        if !yes(cx, &c) {
                            return Ok(None);
                        }
                        quadratics.push((n(0), c));
                    }
                }
            }
            _ => return Ok(None),
        }
        for (b, c) in quadratics {
            let square = short(cx, plus(vec![c, minus(&pow(&half(&b), 2))]))?;
            let above = match square.args_if(sym::POWER) {
                Some([u, k]) if k.is_int(2) => Expr::fn2(sym::UNEQUAL, u.clone(), n(0)),
                _ => Expr::fn2(sym::GREATER, square.clone(), n(0)),
            };
            match cx.decide(&above) {
                Some(true) => {}
                Some(false) => return Ok(None),
                None => needs.push(cx.value(&above)?),
            }
            out.push(Pole { z: (short(cx, minus(&half(&b)))?, short(cx, Expr::fn1(sym::SQRT, square))?), times: k as usize });
        }
    }
    Ok(Some(out))
}
/// `p(x) cos(b x)` or `p(x) sin(b x)`, with `p` a polynomial over the common denominator.
struct Wave {
    p: Vec<Expr>,
    b: Expr,
    sine: bool,
}
/// The numerator as a sum of waves.
fn waves(cx: &mut Cx, e: &Expr, x: &Expr) -> Result<Option<Vec<Wave>>, Stop> {
    let e = cx.value(&Expr::call("TrigReduce", vec![Expr::fn1(sym::EXPAND, e.clone())]))?;
    let e = cx.value(&Expr::fn1(sym::EXPAND, e))?;
    let mut out: Vec<Wave> = vec![];
    for t in e.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(&e)) {
        let (trig, rest): (Vec<&Expr>, Vec<&Expr>) = factors(t).iter().partition(|f| matches!(f.head_sym(), Some(sym::SIN | sym::COS)) && f.contains(x));
        let Some(p) = coefficients(cx, &times(rest.into_iter().cloned().collect()), x)? else { return Ok(None) };
        let (b, c, sine) = match trig[..] {
            [] => (n(0), n(0), false),
            [f] => match coefficients(cx, &f.args()[0], x)? {
                Some(u) if u.len() == 2 => (u[1].clone(), u[0].clone(), f.head_sym() == Some(sym::SIN)),
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        // sin(b x + c) = cos(c) sin(b x) + sin(c) cos(b x), and cos(b x + c) = cos(c) cos(b x) - sin(c) sin(b x)
        let (own, other) = (Expr::fn1(sym::COS, c.clone()), times(vec![n(if sine { 1 } else { -1 }), Expr::fn1(sym::SIN, c.clone())]));
        for (k, sine) in [(own, sine), (other, !sine)] {
            if c.is_int(0) && sine != (trig.first().is_some_and(|f| f.head_sym() == Some(sym::SIN))) || sine && b.is_int(0) {
                continue;
            }
            let p = p.iter().map(|q| cx.value(&times(vec![k.clone(), q.clone()]))).collect::<Result<Vec<_>, _>>()?;
            match out.iter_mut().find(|w| w.b == b && w.sine == sine) {
                Some(w) => {
                    w.p.resize(w.p.len().max(p.len()), n(0));
                    for (a, q) in w.p.iter_mut().zip(p) {
                        *a = cx.value(&plus(vec![a.clone(), q]))?;
                    }
                }
                None => out.push(Wave { p, b: b.clone(), sine }),
            }
        }
    }
    out.iter_mut().for_each(|w| while w.p.last().is_some_and(|c| c.is_int(0)) { w.p.pop(); });
    out.retain(|w| !w.p.is_empty());
    Ok(Some(out))
}
/// The integral of a rational function times sines and cosines over the whole line, or over half of it where the function is
/// even. Closing the way above the poles gives 2 Pi I times the sum of the residues of p/q E^(I b x) for b > 0, and half of
/// that for poles on the line, which are allowed where the sines cancel them.
pub fn over_line(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> Result<Option<Found>, Stop> {
    let below = lo.args_if(sym::TIMES).is_some_and(|t| t.len() == 2 && t[0].is_int(-1) && t[1].is(sym::INFINITY));
    let above = hi.is(sym::INFINITY);
    let sides = match (below, above) {
        (true, true) => 1,
        (true, false) if hi.is_int(0) => 2,
        (false, true) if lo.is_int(0) => 2,
        _ => return Ok(None),
    };
    if !f.any(&mut |t| matches!(t.head_sym(), Some(sym::SIN | sym::COS)) && t.contains(x)) {
        return Ok(None);
    }
    // The poles are looked at one by one below: until then no denominator is 0.
    let mut given = vec![Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS))];
    f.visit(&mut |t| {
        if let Some([b, k]) = t.args_if(sym::POWER) {
            if t.contains(x) && k.as_rat().is_some_and(|k| k.is_neg()) {
                given.push(Expr::fn2(sym::UNEQUAL, b.clone(), n(0)));
            }
        }
        true
    });
    if sides == 2 {
        let turned = cx.case(&Expr::fn1(sym::SIMPLIFY, plus(vec![f.subst_raw(x, &minus(x)), minus(f)])), &given)?;
        if !turned.is_int(0) {
            return Ok(None);
        }
    }
    let whole = cx.case(&Expr::call("Together", vec![f.clone()]), &given)?;
    let (up, down) = (cx.value(&Expr::call("Numerator", vec![whole.clone()]))?, cx.value(&Expr::call("Denominator", vec![whole]))?);
    let Some(q) = coefficients(cx, &down, x)?.filter(|q| q.len() > 1) else { return Ok(None) };
    let Some(w) = waves(cx, &up, x)? else { return Ok(None) };
    if w.is_empty() || w.iter().all(|w| w.b.is_int(0)) {
        return Ok(None);
    }
    let mut needs = vec![];
    let Some(poles) = poles(cx, &down, x, &mut needs)? else { return Ok(None) };
    // Far out a wave may fall like 1/x, and what does not swing has to fall like 1/x^2.
    let mut sum = vec![];
    // The parts that would go to infinity at poles on the line, by pole and power.
    let mut bad: Vec<Vec<Expr>> = poles.iter().map(|p| vec![n(0); p.times]).collect();
    for w in &w {
        let fall = q.len() as i64 - w.p.len() as i64;
        let (size, sign) = match (cx.decide(&Expr::fn2(sym::GREATER, w.b.clone(), n(0))), cx.decide(&Expr::fn2(sym::LESS, w.b.clone(), n(0)))) {
            _ if w.b.is_int(0) => (n(0), n(1)),
            (Some(true), _) => (w.b.clone(), n(1)),
            (_, Some(true)) => (cx.value(&minus(&w.b))?, n(-1)),
            _ => {
                if fall < 2 {
                    needs.push(Expr::fn2(sym::UNEQUAL, w.b.clone(), n(0)));
                }
                (Expr::fn1(sym::ABS, w.b.clone()), Expr::fn1(sym::SIGN, w.b.clone()))
            }
        };
        if fall < 1 || fall < 2 && w.b.is_int(0) {
            return Ok(None);
        }
        for (k, pole) in poles.iter().enumerate() {
            let m = pole.times;
            // p/q around the pole: q = (x - z)^m (d_0 + d_1 (x - z) + ...)
            let a = around(cx, &w.p, &pole.z, m)?;
            let d = around(cx, &q, &pole.z, 2 * m)?[m..].to_vec();
            let first = inverse(cx, &d[0])?;
            let mut c: Vec<Z> = vec![];
            for i in 0..m {
                let mut s = a[i].clone();
                for j in 0..i {
                    let t = mul(cx, &c[j].clone(), &d[i - j])?;
                    s = add(cx, &s, &(minus(&t.0), minus(&t.1)))?;
                }
                c.push(mul(cx, &s, &first)?);
            }
            // E^(I b x) around the pole: E^(I b z) times the sum of (I b)^j/j! (x - z)^j.
            let turn = |s: &Expr| {
                let a = times(vec![s.clone(), pole.z.0.clone()]);
                let fall = Expr::fn1(sym::EXP, times(vec![n(-1), s.clone(), pole.z.1.clone()]));
                (times(vec![fall.clone(), Expr::fn1(sym::COS, a.clone())]), times(vec![fall, Expr::fn1(sym::SIN, a)]))
            };
            let part = |j: usize, s: &Expr| -> Z {
                let v = times(vec![pow(s, j as i64), Expr::rat(Rat::new(1.into(), Int::factorial(j as u64)))]);
                let v = if j == 0 { n(1) } else { v };
                match j % 4 { 0 => (v, n(0)), 1 => (n(0), v), 2 => (minus(&v), n(0)), _ => (n(0), minus(&v)) }
            };
            let on = pole.z.1.is_int(0);
            let e = turn(&size);
            // c[i] belongs to (x - z)^(i - m), and the residue takes the power that is left over from the wave.
            let mut r = (n(0), n(0));
            for (i, c) in c.iter().enumerate() {
                let t = mul(cx, c, &part(m - 1 - i, &size))?;
                r = add(cx, &r, &t)?;
            }
            let r = mul(cx, &r, &e)?;
            // The real part of 2 Pi I r is the integral with the cosine, and the imaginary part that with the sine.
            let v = if w.sine { times(vec![sign.clone(), r.0]) } else { minus(&r.1) };
            sum.push(times(vec![n(if on { 1 } else { 2 }), Expr::symbol(sym::PI), v]));
            if on {
                let e = turn(&w.b);
                for back in 1..=m {
                    for (i, c) in c.iter().enumerate().take(m - back + 1) {
                        let t = mul(cx, c, &part(m - back - i, &w.b))?;
                        let t = mul(cx, &t, &e)?;
                        bad[k][back - 1] = plus(vec![bad[k][back - 1].clone(), if w.sine { t.1 } else { t.0 }]);
                    }
                }
            }
        }
    }
    for b in bad.into_iter().flatten() {
        if !short(cx, b)?.is_int(0) {
            return Ok(None);
        }
    }
    let v = short(cx, times(vec![Expr::frac(1, sides), plus(sum)]))?;
    let mut all: Vec<Expr> = vec![];
    needs.into_iter().for_each(|c| if !all.contains(&c) && !c.is(sym::TRUE) { all.push(c) });
    let still: Vec<Expr> = w.iter().filter(|w| w.b.is_int(0)).flat_map(|w| w.p.iter().enumerate().map(|(k, c)| times(vec![c.clone(), pow(x, k as i64)]))).collect();
    let flat = if still.is_empty() { n(0) } else { times(vec![plus(still), pow(&down, -1)]) };
    let agreed = same(cx, f, &flat, x, &w, &poles, &v, &all, sides)?;
    if agreed == Some(false) {
        return Ok(None);
    }
    let mut said = vec![];
    for c in all.iter().flat_map(quod_engine::conditions::tidy_condition) {
        if !said.contains(&c) {
            cx.covers(c.clone())?;
            said.push(c);
        }
    }
    Ok(Some(Found::Weak(v, if agreed.is_some() { Basis::Sampled } else { Basis::Unchecked })))
}
/// Values for names, one row at a time.
const TRIES: [[(i64, i64); 4]; 4] = [[(3, 2), (5, 3), (7, 4), (9, 5)], [(5, 4), (2, 3), (9, 4), (6, 5)], [(-3, 2), (5, 3), (-9, 4), (2, 5)], [(-7, 3), (-9, 4), (-5, 2), (-4, 3)]];
fn put(e: &Expr, names: &[Expr], row: &[(i64, i64); 4]) -> Expr {
    names.iter().zip(row.iter().cycle()).fold(e.clone(), |e, (y, (p, q))| e.subst_raw(y, &Expr::frac(*p, *q)))
}
fn names(es: &[&Expr], x: &Expr) -> Vec<Expr> {
    let mut v: Vec<Expr> = es.iter().flat_map(|e| e.variables()).filter(|y| y != x).collect();
    v.sort_by_key(|n| n.to_string());
    v.dedup();
    v
}
/// Is `v` what adding up gives, for some values of the names? A smooth window cuts the waves off far out, where they cancel;
/// the part `flat` without waves is added there. `None`: nothing could be compared.
fn same(cx: &mut Cx, f: &Expr, flat: &Expr, x: &Expr, w: &[Wave], poles: &[Pole], v: &Expr, needs: &[Expr], sides: i64) -> Result<Option<bool>, Stop> {
    let names = names(&[f, v], x);
    let mut good = None;
    for row in TRIES.iter().take(if names.is_empty() { 1 } else { 4 }) {
        let put = |e: &Expr| put(e, &names, row);
        let mut holds = true;
        for c in needs {
            holds &= cx.value(&put(c))?.is(sym::TRUE);
        }
        let num = |e: &Expr| real(&put(e));
        let Some(want) = num(v).filter(|_| holds) else { continue };
        let swing: Vec<f64> = w.iter().filter(|w| !w.b.is_int(0)).filter_map(|w| num(&w.b)).map(f64::abs).collect();
        let near = poles.iter().filter(|p| !p.z.1.is_int(0)).filter_map(|p| num(&p.z.1)).fold(1.0f64, f64::min);
        let far = poles.iter().filter_map(|p| num(&p.z.0)).fold(1.0f64, |m, p| m.max(p.abs()));
        let (slow, fast) = swing.iter().fold((f64::INFINITY, 0.0f64), |m, b| (m.0.min(*b), m.1.max(*b)));
        let (size, h) = (120.0 / slow + 20.0 * far, (near / 5.0).min(0.3 / fast));
        if !(size / h < 400_000.0) {
            continue;
        }
        cx.spend(((size / h) as u64 + 1) * 2000)?;
        let Ok(p) = cx.compile(&[put(f), put(flat)], std::slice::from_ref(x)) else { continue };
        let window = |t: f64| 0.5 * quod_special::fast("Erfc", &[(t.abs() - size / 2.0) / (size / 14.0)]).map_or(f64::NAN, |v| v.value);
        let mut s = 0.0;
        let steps = (size / h) as i64 + 1;
        for k in -steps..=steps {
            let t = (k as f64 + 0.3183) * h;
            let u = window(t);
            let Some(y) = p.run(&[t]) else { s = f64::NAN; break };
            s += h * (y[0] * u + y[1] * (1.0 - u));
        }
        // What does not swing goes on to infinity, seen from there: t = 1/u.
        let ends = 1.0 / ((steps as f64 + 0.5) * h);
        for k in 0..200 {
            let u = (k as f64 + 0.5) / 200.0 * ends;
            for t in [1.0 / u, -1.0 / u] {
                s += p.run(&[t]).map_or(f64::NAN, |y| y[1]) / (u * u) * ends / 200.0;
            }
        }
        let have = s / sides as f64;
        if !have.is_finite() {
            continue;
        }
        if (want - have).abs() > 1e-6 * (1.0 + want.abs()) {
            return Ok(Some(false));
        }
        good = Some(true);
    }
    Ok(good)
}

// ---------- products ----------
/// Sin[Pi (s + from)], with a whole or half number in `s` taken out.
fn sine(cx: &mut Cx, s: &Expr, from: i64) -> Result<Expr, Stop> {
    let c: Rat = s.args_if(sym::PLUS).unwrap_or(&[]).iter().filter_map(|t| t.as_rat()).fold(Rat::zero(), |a, b| &a + &b);
    let twice = &c * &Rat::from(2);
    let (h, c, k) = match twice.to_i64() {
        Some(t) if t % 2 == 0 => ("Sin", c, t / 2),
        Some(t) => ("Cos", c, (t - 1).div_euclid(2)),
        None => ("Sin", Rat::zero(), 0),
    };
    let a = cx.value(&Expr::fn1(sym::EXPAND, times(vec![Expr::symbol(sym::PI), plus(vec![s.clone(), Expr::rat(-c)])])))?;
    Ok(times(vec![n(if (k + from).rem_euclid(2) == 0 { 1 } else { -1 }), Expr::call(h, vec![a])]))
}
/// Products in which each factor is a quotient of neighbours: Cos[u] = Sin[2 u]/(2 Sin[u]) where u is halved each time, and
/// 1 + u = (1 - u^2)/(1 - u) where u is squared each time.
fn telescope(cx: &mut Cx, f: &Expr, k: &Expr, lo: &Expr) -> Result<Option<Expr>, Stop> {
    let next = |cx: &mut Cx, u: &Expr, w: Expr| -> Result<bool, Stop> { Ok(cx.case(&Expr::fn1(sym::SIMPLIFY, plus(vec![u.subst_raw(k, &plus(vec![k.clone(), n(1)])), minus(&w)])), &[Expr::fn2(sym::ELEMENT, k.clone(), Expr::symbol(sym::INTEGERS))])?.is_int(0)) };
    if let (Some(h @ ("Cos" | "Cosh")), [u]) = (f.head_name(), f.args()) {
        if next(cx, u, half(u))? {
            let u = short(cx, times(vec![n(2), u.subst_raw(k, lo)]))?;
            cx.covers(Expr::fn2(sym::UNEQUAL, u.clone(), n(0)))?;
            return Ok(Some(times(vec![Expr::call(if h == "Cos" { "Sin" } else { "Sinh" }, vec![u.clone()]), pow(&u, -1)])));
        }
    }
    let Some([p, q]) = f.args_if(sym::PLUS) else { return Ok(None) };
    let u = if p.is_int(1) { q.clone() } else if q.is_int(1) { p.clone() } else { return Ok(None) };
    let Some([b, _]) = u.args_if(sym::POWER) else { return Ok(None) };
    if b.contains(k) || !next(cx, &u, pow(&u, 2))? {
        return Ok(None);
    }
    let u = cx.value(&u.subst_raw(k, lo))?;
    cx.covers(Expr::fn2(sym::LESS, Expr::fn1(sym::ABS, u.clone()), n(1)))?;
    Ok(Some(pow(&plus(vec![n(1), minus(&u)]), -1)))
}
/// The product of a rational function from `lo` on: a quotient of values of Gamma, where the factors tend to 1 fast enough.
pub fn product(cx: &mut Cx, f: &Expr, k: &Expr, lo: &Expr) -> Result<Option<Found>, Stop> {
    let Some(from) = lo.as_i64() else { return Ok(None) };
    // b^g is multiplied by adding up g.
    if let Some([b, g]) = f.args_if(sym::POWER).filter(|p| !p[0].contains(k) && p[1].contains(k)) {
        if b.is(sym::E) || cx.decide(&Expr::fn2(sym::GREATER, b.clone(), n(0))) == Some(true) {
            let s = cx.value(&Expr::call("Sum", vec![g.clone(), Expr::list(vec![k.clone(), lo.clone(), Expr::symbol(sym::INFINITY)])]))?;
            return Ok(if s.any(&mut |t| matches!(t.head_name(), Some("Sum")) || t.is(sym::INFINITY)) { None } else { Some(Found::Again(Expr::fn2(sym::POWER, b.clone(), s))) });
        }
    }
    if let Some(v) = telescope(cx, f, k, lo)? {
        return multiplied(cx, f, k, from, v);
    }
    let whole = cx.value(&Expr::call("Factor", vec![Expr::call("Together", vec![f.clone()])]))?;
    let Some(v) = powers(&whole) else { return Ok(None) };
    let (mut lead, mut out, mut shift, mut ends, mut degree, mut above) = (vec![], vec![], vec![], vec![], 0, true);
    for (p, e) in v {
        if !p.contains(k) {
            lead.push(pow(&p, e));
            continue;
        }
        let Some(c) = coefficients(cx, &p, k)? else { return Ok(None) };
        let a = c.last().unwrap().clone();
        lead.push(pow(&a, e));
        let per = |c: &Expr| times(vec![c.clone(), pow(&a, -1)]);
        degree += e * (c.len() as i64 - 1);
        match &c[..] {
            [b, _] => {
                let s = short(cx, per(b))?;
                above &= real(&s).is_some_and(|s| s + from as f64 > 0.0);
                shift.push(times(vec![n(e), s.clone()]));
                // Gamma[z] Gamma[m - z] is Pi/Sin[Pi z] times a few factors.
                if let Some(at) = ends.iter().position(|(t, d): &(Expr, i64)| *d == e && !t.as_rat().is_some_and(|t| t.is_int())) {
                    let sum = cx.value(&plus(vec![ends[at].0.clone(), s.clone()]))?;
                    if let Some(m) = sum.as_i64().map(|m| m + 2 * from).filter(|m| m.abs() < 200) {
                        let z = ends.remove(at).0;
                        out.push(pow(&times(vec![sine(cx, &z, from)?, pow(&Expr::symbol(sym::PI), -1)]), e));
                        let z = plus(vec![n(from), z]);
                        out.extend((m.min(1)..m.max(1)).map(|j| pow(&plus(vec![n(j), minus(&z)]), -e * (m - 1).signum())));
                        continue;
                    }
                }
                if s.as_i64().is_some_and(|s| from + s <= 0) {
                    // One factor is 0, or has no value.
                    return if e > 0 { Ok(Some(Found::Again(n(0)))) } else { cx.refuse(quod_kernel::Kind::Undefined, "One factor of this product has no value") };
                }
                ends.push((s, e));
            }
            [c, b, _] => {
                let (b, c) = (short(cx, per(b))?, short(cx, per(c))?);
                shift.push(times(vec![n(e), b.clone()]));
                // (k + b/2)^2 + d: Gamma[z + I r] Gamma[z - I r] with r^2 = d, which reflection turns into a sine.
                let d = short(cx, plus(vec![c, minus(&pow(&half(&b), 2))]))?;
                let Some(z) = half(&b).as_rat().or_else(|| b.as_rat().map(|b| &b / &Rat::from(2))).map(|h| &h + &Rat::from(from)) else { return Ok(None) };
                let base = if z.is_int() { Rat::one() } else if (&z * &Rat::from(2)).is_int() { Rat::frac(1, 2) } else { return Ok(None) };
                above &= cx.decide(&Expr::fn2(sym::GREATER, d.clone(), n(0))) == Some(true);
                let down = cx.decide(&Expr::fn2(sym::LESS, d.clone(), n(0))) == Some(true) || factors(&d).first().and_then(|c| c.as_rat()).is_some_and(|c| c.is_neg());
                let r = Expr::fn1(sym::SQRT, if down { minus(&d) } else { d.clone() });
                let a = times(vec![Expr::symbol(sym::PI), r]);
                let (odd, even) = if down { ("Sin", "Cos") } else { ("Sinh", "Cosh") };
                out.push(pow(&if base.is_one() { times(vec![Expr::call(odd, vec![a.clone()]), pow(&a, -1)]) } else { times(vec![Expr::call(even, vec![a]), pow(&Expr::symbol(sym::PI), -1)]) }, e));
                let steps = (&z - &base).to_f64() as i64;
                if steps.abs() > 200 {
                    return Ok(None);
                }
                for j in 0..steps.abs() {
                    let at = &base + &Rat::from(if steps > 0 { j } else { -j - 1 });
                    out.push(pow(&plus(vec![Expr::rat(&at * &at), d.clone()]), -e * steps.signum()));
                }
            }
            _ => return Ok(None),
        }
    }
    let lead = short(cx, times(lead))?;
    if degree != 0 || !lead.is_int(1) {
        // The factors tend to 0, to a number or to infinity. `above`: with the leading number taken out, all are positive.
        let size = real(&lead);
        let v = match degree {
            ..0 => n(0),
            0 if size.is_some_and(|l| l.abs() < 1.0) => n(0),
            0 if above && size.is_some_and(|l| l > 1.0) => Expr::symbol(sym::INFINITY),
            1.. if above && size.is_some_and(|l| l > 0.0) => Expr::symbol(sym::INFINITY),
            _ => return Ok(None),
        };
        let why = if v.is_int(0) { "From some factor on all are smaller than a number below 1, so the product tends to 0" } else { "All factors are positive and from some factor on greater than a number above 1, so the product grows without bound" };
        cx.because(quod_expr::Sym::new("Product"), quod_kernel::Grade::Certified, why);
        return Ok(Some(Found::Weak(v, Basis::Certified)));
    }
    let grows = short(cx, plus(shift))?;
    if !grows.is_int(0) {
        // The logarithm of the product goes like this number times that of its length.
        return if real(&grows).is_some_and(|g| g != 0.0) { cx.refuse(quod_kernel::Kind::Undefined, "This product diverges: its factors tend to 1 too slowly") } else { Ok(None) };
    }
    out.extend(ends.into_iter().map(|(s, e)| pow(&Expr::call("Gamma", vec![plus(vec![n(from), s])]), -e)));
    let v = short(cx, times(out))?;
    let Some(found) = multiplied(cx, f, k, from, v.clone())? else { return Ok(None) };
    // Where the formula divides by 0 the product may still have a value.
    let mut below = vec![];
    v.visit(&mut |t| {
        if let Some([b, _]) = t.args_if(sym::POWER).filter(|p| p[1].as_rat().is_some_and(|r| r.is_neg())) {
            // Gamma is never 0.
            below.extend((b.head_name() != Some("Gamma")).then(|| b.clone()));
        }
        true
    });
    for b in below {
        for c in quod_engine::conditions::tidy_condition(&Expr::fn2(sym::UNEQUAL, b, n(0))) {
            cx.covers(c)?;
        }
    }
    Ok(Some(found))
}
/// `v`, if multiplying many factors gives the same. The error after N factors falls like 1/N, or faster, and that of
/// 2 P(2N) - P(N) like 1/N^2.
fn multiplied(cx: &mut Cx, f: &Expr, k: &Expr, from: i64, v: Expr) -> Result<Option<Found>, Stop> {
    let names = names(&[f, &v], k);
    let mut good = false;
    for row in TRIES.iter().flat_map(|r| [*r, r.map(|(p, q)| (q, p))]).take(if names.is_empty() { 1 } else { 8 }) {
        let Some(want) = real(&put(&v, &names, &row)) else { continue };
        let Ok(p) = cx.compile(&[put(f, &names, &row)], std::slice::from_ref(k)) else { continue };
        cx.spend(4_000_000)?;
        let (mut s, mut first, mut last) = (1.0, 1.0, 0.0f64);
        for j in 0..20_000 {
            if j == 10_000 {
                first = s;
            }
            // Where a power is too small for a machine number, factors that got closer to 1 all the time are 1.
            match p.run(&[(from + j) as f64]) {
                Some(v) => (s, last) = (s * v[0], v[0]),
                None if (last - 1.0).abs() < 1e-9 => {
                    first = s;
                    break;
                }
                None => s = f64::NAN,
            }
        }
        let have = 2.0 * s - first;
        if !have.is_finite() {
            continue;
        }
        if (have - want).abs() > 1e-5 * (1.0 + want.abs()) {
            return Ok(None);
        }
        good = true;
    }
    if !good {
        return Ok(None);
    }
    cx.note("The formula was compared with the product of many factors.");
    Ok(Some(Found::Weak(v, Basis::Sampled)))
}
