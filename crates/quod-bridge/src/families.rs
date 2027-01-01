//! Definite integrals whose antiderivatives have no short formula but whose values do. Each family is reduced to a known
//! integral: logarithms and powers beside 1 - x^n to the zeta function of Hurwitz, E^(-a x) to those, powers of sine and
//! cosine and of 1 + c x^q to Euler's Beta function and its derivatives, and an integral to half of itself and its mirror
//! image. What comes out is compared with a quadrature before it is told.
use crate::tool::*;
use quod_expr::{sym, Expr};
use quod_kernel::{Cx, Stop};
use quod_num::Rat;

type R<T> = Result<T, Stop>;

pub struct Closed {
    pub value: Expr,
    pub how: String,
    pub needs: Vec<Expr>,
}
fn int(n: i64) -> Expr {
    Expr::from(n)
}
fn rat(r: &Rat) -> Expr {
    Expr::rat(r.clone())
}
fn times(v: Vec<Expr>) -> Expr {
    Expr::of(sym::TIMES, v)
}
fn plus(v: Vec<Expr>) -> Expr {
    Expr::of(sym::PLUS, v)
}
fn power(b: Expr, k: Expr) -> Expr {
    Expr::fn2(sym::POWER, b, k)
}
pub fn factors(e: &Expr) -> Vec<Expr> {
    e.args_if(sym::TIMES).map_or(vec![e.clone()], |v| v.to_vec())
}
pub fn terms(e: &Expr) -> Vec<Expr> {
    e.args_if(sym::PLUS).map_or(vec![e.clone()], |v| v.to_vec())
}
fn factorial(n: i64) -> Rat {
    (1..=n).fold(Rat::from(1), |a, k| &a * &Rat::from(k))
}

// ---------- the polygamma function at fractions ----------
/// `PolyGamma[m, a]` for a fraction a > 0, in known constants as far as there are any.
pub fn psi(cx: &mut Cx, m: i64, a: &Rat) -> R<Expr> {
    let one = Rat::from(1);
    if *a > one {
        // psi_m(a) = psi_m(a-1) + (-1)^m m!/(a-1)^(m+1)
        if *a > Rat::from(60) { return Ok(Expr::call("PolyGamma", vec![int(m), rat(a)])); }
        let b = a - &one;
        let extra = &(&factorial(m) / &b.pow(m as i64 + 1)) * &Rat::from(if m % 2 == 0 { 1 } else { -1 });
        return Ok(plus(vec![psi(cx, m, &b)?, rat(&extra)]));
    }
    let (p, q) = (a.num().to_i64().unwrap_or(0), a.den().to_i64().unwrap_or(0));
    let letter = Expr::call("PolyGamma", vec![int(m), rat(a)]);
    if m == 0 {
        if q == 1 { return Ok(put("-EulerGamma", &[])); }
        if q > 12 { return Ok(letter); }
        // Gauss
        let mut s = vec![put("-EulerGamma - Log[2 qq] - Pi/2 Cot[Pi pp/qq]", &[("pp", &int(p)), ("qq", &int(q))])];
        for k in 1..=(q - 1) / 2 { s.push(put("2 Cos[2 Pi kk pp/qq] Log[Sin[Pi kk/qq]]", &[("pp", &int(p)), ("qq", &int(q)), ("kk", &int(k))])); }
        return Ok(cx.quietly(&plus(s), 20_000_000)?.unwrap_or(letter));
    }
    let sign = Rat::from(if m % 2 == 0 { -1 } else { 1 });
    let zeta = |f: Rat| times(vec![rat(&(&(&f * &sign) * &factorial(m))), Expr::call("Zeta", vec![int(m + 1)])]);
    let pow = |b: i64| Rat::from(b).pow(m as i64 + 1);
    if q == 1 { return Ok(zeta(one)); }
    if q == 2 { return Ok(zeta(&pow(2) - &one)); }
    let z = Expr::sym("\u{1}z");
    let turn = |cx: &mut Cx, a: &Rat| cx.quietly(&put("Pi D[Cot[Pi zz], {zz, mm}] /. zz -> aa", &[("zz", &z), ("mm", &int(m)), ("aa", &rat(a))]), 20_000_000);
    if p * 2 > q {
        // psi_m(1-a) = (-1)^m (psi_m(a) + Pi D^m cot(Pi a))
        let b = &one - a;
        let (v, Some(c)) = (psi(cx, m, &b)?, turn(cx, &b)?) else { return Ok(letter) };
        return Ok(times(vec![int(if m % 2 == 0 { 1 } else { -1 }), plus(vec![v, c])]));
    }
    if m % 2 == 0 && matches!(q, 3 | 4 | 6) {
        let Some(c) = turn(cx, a)? else { return Ok(letter) };
        let all = match q { 3 => &pow(3) - &one, 4 => &pow(4) - &pow(2), _ => &(&(&pow(6) - &pow(3)) - &pow(2)) + &one };
        return Ok(times(vec![Expr::frac(1, 2), plus(vec![zeta(all), times(vec![int(-1), c])])]));
    }
    if m == 1 && q == 4 { return Ok(put("Pi^2 + 8 Catalan", &[])); }
    if q == 6 {
        let (a, b) = (psi(cx, m, &Rat::frac(1, 3))?, psi(cx, m, &Rat::frac(2, 3))?);
        return Ok(plus(vec![times(vec![rat(&pow(2)), a]), times(vec![int(-1), b])]));
    }
    Ok(letter)
}
/// The sum of 1/(j + a)^p for j = 0, 1, ...; for p = 1 what is left when the infinite parts of several cancel.
fn hurwitz(cx: &mut Cx, p: &Expr, a: &Rat) -> R<Expr> {
    if let Some(n) = p.as_i64() {
        if n >= 1 && n < 40 {
            let f = Rat::from(if n % 2 == 0 { 1 } else { -1 });
            return Ok(times(vec![rat(&(&f / &factorial(n - 1))), psi(cx, n - 1, a)?]));
        }
    }
    let one = Rat::from(1);
    if *a > one && *a < Rat::from(60) {
        let b = a - &one;
        return Ok(plus(vec![hurwitz(cx, p, &b)?, times(vec![int(-1), power(rat(&b), times(vec![int(-1), p.clone()]))])]));
    }
    let z = Expr::call("Zeta", vec![p.clone()]);
    Ok(if *a == one { z } else if *a == Rat::frac(1, 2) { times(vec![put("2^pp - 1", &[("pp", p)]), z]) } else { Expr::call("Zeta", vec![p.clone(), rat(a)]) })
}

// ---------- (-log u)^s R(u) from 0 to 1 ----------
/// The coefficients of a polynomial in `x`.
fn coefficients(cx: &mut Cx, e: &Expr, x: &Expr) -> R<Option<Vec<Expr>>> {
    Ok(found(cx, "CoefficientList[ee, xx]", &[("ee", e), ("xx", x)])?.and_then(|l| crate::decimals::elements(&l)).filter(|l| l.iter().all(|c| !c.contains(x))))
}
fn logs(cx: &mut Cx, s: &Expr, r: &Expr, u: &Expr) -> R<Option<Expr>> {
    let Some(t) = found(cx, "Together[rr]", &[("rr", r)])? else { return Ok(None) };
    let (Some(p), Some(q)) = (found(cx, "Expand[Numerator[tt]]", &[("tt", &t)])?, found(cx, "Expand[Denominator[tt]]", &[("tt", &t)])?) else { return Ok(None) };
    let (Some(p), Some(q)) = (coefficients(cx, &p, u)?, coefficients(cx, &q, u)?) else { return Ok(None) };
    let low = q.iter().position(|c| !c.is_int(0)).unwrap_or(0);
    let Some(q) = q[low..].iter().map(|c| c.as_rat()).collect::<Option<Vec<Rat>>>() else { return Ok(None) };
    let deg = q.len() - 1;
    if deg > 40 || p.len() > 200 { return Ok(None); }
    // q divides (1 - u^n)^r
    let mut way = None;
    if deg == 0 { way = Some((1i64, 0i64, vec![&Rat::from(1) / &q[0]])); }
    for r in 1..=4i64 {
        for n in 1..=60i64 {
            if way.is_some() { break; }
            if (n * r) < deg as i64 { continue; }
            cx.spend((n * r) as u64 * deg as u64)?;
            let mut b = vec![Rat::from(0); (n * r) as usize + 1];
            let mut c = Rat::from(1);
            for k in 0..=r { b[(n * k) as usize] = c.clone(); c = &(&c * &Rat::from(-(r - k))) / &Rat::from(k + 1); }
            let mut out = vec![Rat::from(0); b.len() - deg];
            for k in (0..out.len()).rev() {
                let f = &b[k + deg] / &q[deg];
                for (i, c) in q.iter().enumerate() { b[k + i] = &b[k + i] - &(&f * c); }
                out[k] = f;
            }
            if b.iter().all(|c| c.is_zero()) { way = Some((n, r, out)); }
        }
    }
    let Some((n, r, m)) = way else { return Ok(None) };
    // The numerator over (1 - u^n)^r
    let mut top: Vec<Vec<Expr>> = vec![vec![]; p.len() + m.len()];
    for (i, a) in p.iter().enumerate().filter(|a| !a.1.is_int(0)) { for (j, b) in m.iter().enumerate().filter(|b| !b.1.is_zero()) { top[i + j].push(times(vec![a.clone(), rat(b)])); } }
    let mut sk: Vec<(Rat, Expr)> = vec![];
    for (k, v) in top.into_iter().enumerate().filter(|v| !v.1.is_empty()) {
        let c = cx.value(&Expr::call("Expand", vec![plus(v)]))?;
        if !c.is_int(0) { sk.push((Rat::from(k as i64 - low as i64 + 1), c)); }
    }
    if sk.iter().any(|(k, _)| *k <= Rat::from(0)) { return Ok(None); }
    let gamma = put("Gamma[ss + 1]", &[("ss", s)]);
    if r == 0 {
        return Ok(Some(times(vec![gamma, plus(sk.iter().map(|(k, c)| times(vec![c.clone(), power(rat(k), put("-ss - 1", &[("ss", s)]))])).collect())])));
    }
    let si = s.as_i64();
    let mut sum = vec![];
    let mut flat: Vec<Expr> = vec![];
    for (k, c) in &sk {
        let a = k / &Rat::from(n);
        // Binomial(j + r - 1, r - 1) in powers of j + a
        let mut t = vec![&Rat::from(1) / &factorial(r - 1)];
        for l in 1..r {
            let d = &Rat::from(l) - &a;
            let mut w = vec![Rat::from(0); t.len() + 1];
            for (i, c) in t.iter().enumerate() { w[i] = &w[i] + &(c * &d); w[i + 1] = &w[i + 1] + c; }
            t = w;
        }
        for (i, t) in t.iter().enumerate().filter(|t| !t.1.is_zero()) {
            let p = cx.value(&put("ss + 1 - ii", &[("ss", s), ("ii", &int(i as i64))]))?;
            match p.as_i64() {
                Some(1) => flat.push(times(vec![c.clone(), rat(t)])),
                // Parts that do not fade away have to cancel: the quadrature says whether they do
                Some(n) if n < 1 => continue,
                _ => {}
            }
            sum.push(times(vec![c.clone(), rat(t), hurwitz(cx, &p, &a)?]));
        }
    }
    if si.is_some() && !flat.is_empty() && !cx.value(&Expr::call("Expand", vec![plus(flat)]))?.is_int(0) { return Ok(None); }
    Ok(Some(times(vec![gamma, power(int(n), put("-ss - 1", &[("ss", s)])), plus(sum)])))
}
/// f(x) from 0 to 1, where f is made of powers of x, 1 - x^n and its factors, and Log[x].
fn beside_logs(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Option<Expr>> {
    let (u, l) = (Expr::sym("\u{1}u"), Expr::sym("\u{1}l"));
    // Roots of x: x = u^d
    let mut d = 1i64;
    f.visit(&mut |t| { if let Some([b, k]) = t.args_if(sym::POWER) { if b == x { if let Some(k) = k.as_rat() { d = d / gcd(d, k.den().to_i64().unwrap_or(1)) * k.den().to_i64().unwrap_or(1); } } } true });
    if d > 12 { return Ok(None); }
    let lx = Expr::call("Log", vec![x.clone()]);
    let g = f.rebuild_with(&|t| if *t == lx { Some(l.clone()) } else if let Some([b, k]) = t.args_if(sym::POWER) { (b == x).then(|| k.as_rat()).flatten().map(|k| power(u.clone(), rat(&(&k * &Rat::from(d))))) } else if t == x { Some(power(u.clone(), int(d))) } else { None }, &mut |t| t);
    if g.contains(x) { return Ok(None); }
    let Some(c) = found(cx, "CoefficientList[Collect[gg, ll], ll]", &[("gg", &g), ("ll", &l)])?.and_then(|l| crate::decimals::elements(&l)) else { return Ok(None) };
    if c.len() > 12 || c.iter().any(|c| c.contains(&l) || c.any(&mut |t| t.contains(&u) && !t.is_atom() && !matches!(t.head_sym(), Some(sym::PLUS | sym::TIMES | sym::POWER)))) { return Ok(None); }
    let mut sum = vec![];
    for (m, c) in c.iter().enumerate().filter(|c| !c.1.is_int(0)) {
        let Some(v) = logs(cx, &int(m as i64), &times(vec![c.clone(), power(u.clone(), int(d - 1))]), &u)? else { return Ok(None) };
        sum.push(times(vec![int(if m % 2 == 0 { 1 } else { -1 }), rat(&Rat::from(d).pow(m as i64 + 1)), v]));
    }
    Ok(Some(plus(sum)))
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}
/// x^s times a rational function of E^(-a x), from 0 to infinity.
fn beside_exponentials(cx: &mut Cx, f: &Expr, x: &Expr, needs: &mut Vec<Expr>) -> R<Option<Expr>> {
    if !f.any(&mut |t| t.contains(x) && (matches!(t.head_name(), Some("Sinh" | "Cosh" | "Tanh" | "Coth" | "Sech" | "Csch")) || t.args_if(sym::POWER).is_some_and(|p| p[1].contains(x)))) { return Ok(None); }
    let Some(g) = found(cx, "TrigToExp[ff]", &[("ff", f)])? else { return Ok(None) };
    // All rates as multiples of one
    let mut rates: Vec<Expr> = vec![];
    let mut fine = true;
    g.visit(&mut |t| match t.args_if(sym::POWER) {
        Some([b, k]) if k.contains(x) && !b.contains(x) => { let k = if b.is(sym::E) { k.clone() } else { times(vec![Expr::call("Log", vec![b.clone()]), k.clone()]) }; if !rates.contains(&k) { rates.push(k); } false }
        Some([_, k]) if k.contains(x) => { fine = false; false }
        _ => true,
    });
    if !fine || rates.is_empty() || rates.len() > 12 { return Ok(None); }
    let mut of: Vec<(Expr, Expr)> = vec![];
    for k in &rates {
        // k = c x + d
        let Some(c) = found(cx, "Simplify[D[kk, xx]]", &[("kk", k), ("xx", x)])?.filter(|c| !c.contains(x)) else { return Ok(None) };
        let Some(d) = found(cx, "Simplify[kk - cc xx]", &[("kk", k), ("cc", &c), ("xx", x)])?.filter(|c| !c.contains(x)) else { return Ok(None) };
        of.push((c, d));
    }
    let first = of[0].0.clone();
    let mut parts: Vec<Rat> = vec![];
    for (c, _) in &of { let Some(r) = found(cx, "Simplify[cc/dd]", &[("cc", c), ("dd", &first)])?.and_then(|r| r.as_rat()) else { return Ok(None) }; parts.push(r); }
    let den = parts.iter().fold(1i64, |d, r| { let q = r.den().to_i64().unwrap_or(1); d / gcd(d, q) * q });
    let num = parts.iter().fold(0i64, |g, r| gcd(g, (r.num().to_i64().unwrap_or(1)) * (den / r.den().to_i64().unwrap_or(1)).max(1)));
    if num == 0 || den > 60 { return Ok(None); }
    // Which sign the rate has is known for numbers; a letter is taken as positive, and that is told
    let mut a = times(vec![first.clone(), rat(&Rat::frac(num, den))]);
    let mut up = 1;
    match value_of(cx, &a)? {
        Some(v) if v < 0.0 => { a = times(vec![int(-1), a]); up = -1; }
        Some(v) if v > 0.0 => {}
        Some(_) => return Ok(None),
        None => {
            if factors(&cx.value(&a)?).iter().any(|f| f.as_rat().is_some_and(|f| f.is_neg())) { a = times(vec![int(-1), a]); up = -1; }
            let v = cx.value(&a)?;
            needs.push(Expr::fn2(sym::GREATER, v, int(0)));
        }
    }
    let a = cx.value(&a)?;
    let u = Expr::sym("\u{1}u");
    let g = g.rebuild_with(&|t| {
        let [b, k] = t.args_if(sym::POWER)? else { return None };
        if !k.contains(x) || b.contains(x) { return None; }
        let k = if b.is(sym::E) { k.clone() } else { times(vec![Expr::call("Log", vec![b.clone()]), k.clone()]) };
        let i = rates.iter().position(|r| *r == k)?;
        let e = &parts[i] * &Rat::frac(den, num);
        Some(times(vec![power(u.clone(), rat(&(&e * &Rat::from(-up)))), power(Expr::symbol(sym::E), of[i].1.clone())]))
    }, &mut |t| t);
    // Parts x^s R(u)
    let Some(g) = found(cx, "Together[gg]", &[("gg", &g)])? else { return Ok(None) };
    let (Some(top), Some(low)) = (found(cx, "Expand[Numerator[gg]]", &[("gg", &g)])?, found(cx, "Factor[Denominator[gg]]", &[("gg", &g)])?) else { return Ok(None) };
    let (lx, lu): (Vec<Expr>, Vec<Expr>) = factors(&low).into_iter().partition(|t| t.contains(x));
    if lx.iter().any(|t| t.contains(&u)) { return Ok(None); }
    let mut by: Vec<(Expr, Vec<Expr>)> = vec![];
    for t in terms(&top) {
        let (px, pu): (Vec<Expr>, Vec<Expr>) = factors(&t).into_iter().partition(|t| t.contains(x));
        if px.iter().any(|t| t.contains(&u)) { return Ok(None); }
        let Some(s) = found(cx, "Simplify[xx D[pp, xx]/pp]", &[("pp", &Expr::call("Divide", vec![times(px), times(lx.clone())])), ("xx", x)])?.filter(|s| !s.contains(x)) else { return Ok(None) };
        match by.iter_mut().find(|b| b.0 == s) { Some(b) => b.1.push(times(pu)), None => by.push((s, vec![times(pu)])) }
    }
    // Together the parts may have a value although each has none: they are only taken one by one
    let mut sum = vec![];
    for (s, p) in by {
        match value_of(cx, &s)? { Some(v) if v <= -1.0 => return Ok(None), Some(_) => {} None => needs.push(Expr::fn2(sym::GREATER, s.clone(), int(-1))) }
        let r = Expr::call("Divide", vec![plus(p), times([lu.clone(), vec![u.clone()]].concat())]);
        let Some(v) = logs(cx, &s, &r, &u)? else { return Ok(None) };
        if s.as_rat().is_none() {
            // Zeta[s + 1] stands for a sum only above 1
            if v.any(&mut |t| t.head_name() == Some("Zeta")) { needs.pop(); needs.push(Expr::fn2(sym::GREATER, s.clone(), int(0))); }
        }
        sum.push(times(vec![power(a.clone(), put("-ss - 1", &[("ss", &s)])), v]));
    }
    Ok(Some(plus(sum)))
}

// ---------- the Beta function ----------
/// x^p Log[x]^m (c + d x^q)^(-r) from 0 to infinity.
fn beside_binomial(cx: &mut Cx, f: &Expr, x: &Expr, needs: &mut Vec<Expr>) -> R<Option<Expr>> {
    let (mut p, mut m, mut bin, mut front) = (vec![], 0i64, None, vec![]);
    for t in factors(f) {
        if !t.contains(x) { front.push(t); continue; }
        let (b, k) = t.args_if(sym::POWER).map_or((t.clone(), int(1)), |v| (v[0].clone(), v[1].clone()));
        if k.contains(x) { return Ok(None); }
        if b == *x { p.push(k); }
        else if b.args_if(sym::PLUS).is_some() && bin.is_none() { bin = Some((b, k)); }
        else if b.head_name() == Some("Log") && b.args()[0] == *x { let Some(k) = k.as_i64().filter(|k| *k > 0 && *k < 7) else { return Ok(None) }; m += k; }
        else { return Ok(None); }
    }
    let Some((b, k)) = bin else { return Ok(None) };
    let Some([c, d]) = b.args_if(sym::PLUS) else { return Ok(None) };
    let (c, d) = if c.contains(x) { (d.clone(), c.clone()) } else { (c.clone(), d.clone()) };
    if c.contains(x) { return Ok(None); }
    let Some(q) = found(cx, "Simplify[xx D[dd, xx]/dd]", &[("dd", &d), ("xx", x)])?.filter(|q| !q.contains(x)) else { return Ok(None) };
    let Some(d) = found(cx, "Simplify[dd/xx^qq]", &[("dd", &d), ("xx", x), ("qq", &q)])?.filter(|q| !q.contains(x)) else { return Ok(None) };
    let Some(r) = found(cx, "-kk", &[("kk", &k)])? else { return Ok(None) };
    let p = cx.value(&plus([p, vec![int(1)]].concat()))?;
    for (e, name) in [(&c, 0), (&d, 1), (&q, 2)] {
        match value_of(cx, e)? { Some(v) if v > 0.0 => {} Some(_) => return Ok(None), None => { let _ = name; needs.push(Expr::fn2(sym::GREATER, e.clone(), int(0))) } }
    }
    // 0 < p/q < r
    let room = cx.value(&put("rr qq - pp", &[("rr", &r), ("qq", &q), ("pp", &p)]))?;
    for e in [&p, &room] { match value_of(cx, e)? { Some(v) if v > 0.0 => {} Some(_) => return Ok(None), None => needs.push(Expr::fn2(sym::GREATER, e.clone(), int(0))) } }
    let s = Expr::sym("\u{1}s");
    let form = match r.as_i64() {
        // By the reflection formula
        Some(n) if (1..=20).contains(&n) => {
            let run = times((1..n).map(|k| put("(kk - ss/qq)", &[("kk", &int(k)), ("ss", &s), ("qq", &q)])).collect());
            put("cc^(ss/qq - rr) dd^(-ss/qq) Pi/(qq Sin[Pi ss/qq]) ww/vv", &[("cc", &c), ("dd", &d), ("ss", &s), ("qq", &q), ("rr", &r), ("ww", &if n == 1 { int(1) } else { run }), ("vv", &rat(&factorial(n - 1)))])
        }
        _ => put("cc^(ss/qq - rr) dd^(-ss/qq) Gamma[ss/qq] Gamma[rr - ss/qq]/(qq Gamma[rr])", &[("cc", &c), ("dd", &d), ("ss", &s), ("qq", &q), ("rr", &r)]),
    };
    let v = if m == 0 { at(&form, &s, &p) } else { let Some(v) = found(cx, "D[ff, {ss, mm}] /. ss -> pp", &[("ff", &form), ("ss", &s), ("mm", &int(m)), ("pp", &p)])? else { return Ok(None) }; v };
    Ok(Some(times([front, vec![v]].concat())))
}
/// x^p Log[x]^m (1 - x^q)^r Log[1 - x^q]^n from 0 to 1.
fn to_one(cx: &mut Cx, f: &Expr, x: &Expr, needs: &mut Vec<Expr>) -> R<Option<Expr>> {
    let (mut p, mut m, mut r, mut n, mut q, mut front) = (vec![int(1)], 0i64, vec![int(1)], 0i64, None, vec![]);
    for t in factors(f) {
        if !t.contains(x) { front.push(t); continue; }
        let (b, k) = t.args_if(sym::POWER).map_or((t.clone(), int(1)), |v| (v[0].clone(), v[1].clone()));
        if k.contains(x) { return Ok(None); }
        let log = b.head_name() == Some("Log");
        let inside = if log { b.args()[0].clone() } else { b.clone() };
        if log && k.as_i64().is_none_or(|k| !(1..7).contains(&k)) { return Ok(None); }
        if inside == *x { if log { m += k.as_i64().unwrap_or(0) } else { p.push(k) } continue; }
        let Some([a, c]) = inside.args_if(sym::PLUS) else { return Ok(None) };
        let (a, c) = if a.contains(x) { (c, a) } else { (a, c) };
        if !a.is_int(1) { return Ok(None); }
        let Some(w) = found(cx, "Simplify[xx D[cc, xx]/cc]", &[("cc", c), ("xx", x)])?.filter(|q| !q.contains(x)) else { return Ok(None) };
        if !found(cx, "Simplify[cc + xx^qq]", &[("cc", c), ("xx", x), ("qq", &w)])?.is_some_and(|z| z.is_int(0)) || q.as_ref().is_some_and(|q| *q != w) { return Ok(None); }
        q = Some(w);
        if log { n += k.as_i64().unwrap_or(0) } else { r.push(k) }
    }
    let Some(q) = q else { return Ok(None) };
    let (p, r) = (cx.value(&plus(p))?, cx.value(&plus(r))?);
    for e in [&p, &r, &q] { match value_of(cx, e)? { Some(v) if v > 0.0 => {} Some(_) => return Ok(None), None => needs.push(Expr::fn2(sym::GREATER, e.clone(), int(0))) } }
    let (s, t) = (Expr::sym("\u{1}s"), Expr::sym("\u{1}t"));
    let form = put("Gamma[ss/qq] Gamma[tt]/(qq Gamma[ss/qq + tt])", &[("ss", &s), ("tt", &t), ("qq", &q)]);
    let Some(v) = moved(cx, &form, (&s, m, &p), (&t, n, &r))? else { return Ok(None) };
    Ok(Some(times([front, vec![v]].concat())))
}
fn moved(cx: &mut Cx, form: &Expr, (s, m, p): (&Expr, i64, &Expr), (t, n, r): (&Expr, i64, &Expr)) -> R<Option<Expr>> {
    let Some(v) = found(cx, "D[D[ff, {ss, mm}], {tt, nn}] /. {ss -> pp, tt -> rr}", &[("ff", form), ("ss", s), ("mm", &int(m)), ("tt", t), ("nn", &int(n)), ("pp", p), ("rr", r)])? else { return Ok(None) };
    known(cx, &v).map(Some)
}
/// PolyGamma at fractions in known constants.
pub fn known(cx: &mut Cx, v: &Expr) -> R<Expr> {
    let mut seen: Vec<Expr> = vec![];
    v.visit(&mut |t| { if t.head_name() == Some("PolyGamma") && t.len() == 2 && !seen.contains(t) { seen.push(t.clone()); } true });
    let mut v = v.clone();
    for t in seen {
        if let (Some(m), Some(a)) = (t.args()[0].as_i64().filter(|m| (0..30).contains(m)), t.args()[1].as_rat().filter(|a| *a > Rat::from(0))) { let w = psi(cx, m, &a)?; v = at(&v, &t, &w); }
    }
    Ok(v)
}
/// Sin[x]^a Cos[x]^b times whole powers of their logarithms, from 0 to Pi/2.
fn quarter(cx: &mut Cx, f: &Expr, x: &Expr, needs: &mut Vec<Expr>) -> R<Option<Expr>> {
    let (s, c, ls, lc) = (Expr::sym("\u{1}s"), Expr::sym("\u{1}c"), Expr::sym("\u{1}ls"), Expr::sym("\u{1}lc"));
    let base = |n: &str| -> Option<(i64, i64)> { Some(match n { "Sin" => (1, 0), "Cos" => (0, 1), "Tan" => (1, -1), "Cot" => (-1, 1), "Sec" => (0, -1), "Csc" => (-1, 0), _ => return None }) };
    let of = |t: &Expr| base(t.head_name()?).filter(|_| t.args()[0] == *x).map(|(a, b)| times(vec![power(s.clone(), int(a)), power(c.clone(), int(b))]));
    // Log[c u v^k] = Log[c] + Log[u] + k Log[v]
    let log = |t: &Expr| -> Option<Expr> {
        let [u] = t.args_of("Log")? else { return None };
        let mut out = vec![];
        for u in factors(u) {
            let (b, k) = u.args_if(sym::POWER).map_or((u.clone(), int(1)), |v| (v[0].clone(), v[1].clone()));
            if !u.contains(x) { out.push(Expr::call("Log", vec![u])); continue; }
            let (a, d) = base(b.head_name()?).filter(|_| b.args()[0] == *x)?;
            if k.contains(x) { return None; }
            out.push(times(vec![k, plus(vec![times(vec![int(a), ls.clone()]), times(vec![int(d), lc.clone()])])]));
        }
        Some(plus(out))
    };
    let g = f.rebuild_with(&|t| if t.head_name() == Some("Log") { log(t) } else { of(t) }, &mut |t| t);
    if g.contains(x) { return Ok(None); }
    let g = g.rebuild_with(&|_| None, &mut |t| match t.args_if(sym::POWER) {
        // (s^a c^b)^k on the quarter where both are positive
        Some([b, k]) if b.args_if(sym::TIMES).is_some() && (b.contains(&s) || b.contains(&c)) => times(factors(b).into_iter().map(|f| match f.args_if(sym::POWER) { Some([b, j]) => power(b.clone(), times(vec![j.clone(), k.clone()])), _ => power(f, k.clone()) }).collect()),
        Some([b, k]) if b.args_if(sym::POWER).is_some() => power(b.args()[0].clone(), times(vec![b.args()[1].clone(), k.clone()])),
        _ => t,
    });
    let Some(g) = found(cx, "Expand[gg]", &[("gg", &g)])? else { return Ok(None) };
    let (p, q) = (Expr::sym("\u{1}p"), Expr::sym("\u{1}q"));
    let form = put("Gamma[(pp + 1)/2] Gamma[(qq + 1)/2]/(2 Gamma[(pp + qq)/2 + 1])", &[("pp", &p), ("qq", &q)]);
    let mut sum = vec![];
    if terms(&g).len() > 24 { return Ok(None); }
    for t in terms(&g) {
        let (mut a, mut b, mut m, mut n, mut front) = (vec![int(0)], vec![int(0)], 0, 0, vec![]);
        for u in factors(&t) {
            let (v, k) = u.args_if(sym::POWER).map_or((u.clone(), int(1)), |v| (v[0].clone(), v[1].clone()));
            if v == s { a.push(k) } else if v == c { b.push(k) }
            else if v == ls || v == lc { let Some(k) = k.as_i64().filter(|k| (1..7).contains(k)) else { return Ok(None) }; if v == ls { m += k } else { n += k } }
            else if [&s, &c, &ls, &lc].iter().any(|z| u.contains(z)) { return Ok(None) } else { front.push(u) }
        }
        let (a, b) = (cx.value(&plus(a))?, cx.value(&plus(b))?);
        for e in [&a, &b] { match value_of(cx, e)? { Some(v) if v > -1.0 => {} Some(_) => return Ok(None), None => { let c = Expr::fn2(sym::GREATER, e.clone(), int(-1)); if !needs.contains(&c) { needs.push(c) } } } }
        let Some(v) = moved(cx, &form, (&p, m, &a), (&q, n, &b))? else { return Ok(None) };
        sum.push(times([front, vec![v]].concat()));
    }
    Ok(Some(plus(sum)))
}

// ---------- by parts, by mirrors ----------
/// g(x) Log[Q(x)] from 0 to 1, where g is made of powers of x and of Log[x]: by parts.
fn by_parts(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Option<Expr>> {
    let Some(f) = found(cx, "Expand[ff]", &[("ff", f)])? else { return Ok(None) };
    let mut sum = vec![];
    for t in terms(&f) {
        let (logs, rest): (Vec<Expr>, Vec<Expr>) = factors(&t).into_iter().partition(|t| t.args_of("Log").is_some_and(|u| u[0].contains(x) && u[0] != *x));
        if logs.is_empty() { let Some(v) = beside_logs(cx, &t, x)? else { return Ok(None) }; sum.push(v); continue; }
        let [l] = &logs[..] else { return Ok(None) };
        let g = times(rest);
        if g.any(&mut |t| t.args_if(sym::PLUS).is_some() && t.contains(x)) { return Ok(None); }
        let Some(big) = found(cx, "Integrate[gg, xx]", &[("gg", &g), ("xx", x)])? else { return Ok(None) };
        let Some(big) = found(cx, "GG - (GG /. xx -> 1)", &[("GG", &big), ("xx", x)])? else { return Ok(None) };
        let edge = times(vec![big.clone(), l.clone()]);
        for (to, side) in [(0, "FromAbove"), (1, "FromBelow")] {
            if !found(cx, "Limit[ee, xx -> tt, Direction -> dd]", &[("ee", &edge), ("xx", x), ("tt", &int(to)), ("dd", &Expr::str(side))])?.is_some_and(|v| v.is_int(0)) { return Ok(None); }
        }
        let Some(h) = found(cx, "Expand[-GG Together[D[ll, xx]]]", &[("GG", &big), ("ll", l), ("xx", x)])? else { return Ok(None) };
        let Some(v) = beside_logs(cx, &h, x)? else { return Ok(None) };
        sum.push(v);
    }
    Ok(Some(plus(sum)))
}
/// One of the families as it stands.
/// Sums of `c x^p Cos[b x]` and `c x^p Sin[b x]` from 0 on, after `u = x^k` in a wave of `x^k`: the Mellin transform of a wave.
fn waves(cx: &mut Cx, f: &Expr, x: &Expr, needs: &mut Vec<Expr>) -> R<Option<Expr>> {
    let mut out = vec![];
    let Some(f) = found(cx, "Expand[ff]", &[("ff", f)])? else { return Ok(None) };
    for t in terms(&f) {
        let (mut rest, mut p, mut wave) = (vec![], Rat::zero(), None);
        for g in factors(&t) {
            if !g.contains(x) { rest.push(g); continue; }
            let (b, k) = g.args_if(sym::POWER).map_or((&g, Some(Rat::from(1))), |q| (&q[0], q[1].as_rat().map(|r| r.clone())));
            if b == x { let Some(k) = k else { return Ok(None) }; p = &p + &k; continue; }
            let (Some(h @ ("Sin" | "Cos")), [u], None) = (g.head_name(), g.args(), &wave) else { return Ok(None) };
            // b x^k
            let (mut by, mut k) = (vec![], None);
            for w in factors(u) {
                if !w.contains(x) { by.push(w); continue; }
                let (v, e) = w.args_if(sym::POWER).map_or((&w, Some(Rat::from(1))), |q| (&q[0], q[1].as_rat().map(|r| r.clone())));
                if v != x || k.is_some() { return Ok(None); }
                k = e;
            }
            wave = Some((h == "Sin", times(by), k));
        }
        let Some((sine, b, Some(k))) = wave else { return Ok(None) };
        let zero = Rat::zero();
        if k <= zero { return Ok(None); }
        let s = &(&p + &Rat::from(1)) / &k;
        if s >= Rat::from(1) || s <= if sine { Rat::from(-1) } else { zero.clone() } { return Ok(None); }
        if b.as_rat().is_none_or(|b| b <= zero) { needs.push(Expr::fn2(sym::GREATER, b.clone(), int(0))); }
        let with = [("cc", &times(rest)), ("bb", &b), ("ss", &rat(&s)), ("kk", &rat(&k))];
        out.push(if s.is_zero() { put("cc Pi/(2 kk)", &with) } else { put(if sine { "cc Gamma[ss] Sin[Pi ss/2] bb^(-ss)/kk" } else { "cc Gamma[ss] Cos[Pi ss/2] bb^(-ss)/kk" }, &with) });
    }
    Ok((!out.is_empty()).then(|| plus(out)))
}
/// With `u` for the power of `x` in the waves, whose areas between the zeros can then be added up.
fn stretched(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Expr> {
    let mut k = None;
    f.visit(&mut |t| { if let (Some("Sin" | "Cos"), [u]) = (t.head_name(), t.args()) { u.visit(&mut |p| { if let Some([b, e]) = p.args_if(sym::POWER) { if b == x && k.is_none() { k = e.as_rat().map(|r| r.clone()); } } true }); } true });
    let Some(k) = k.filter(|k| *k > Rat::zero()) else { return Ok(f.clone()) };
    Ok(found(cx, "PowerExpand[(ff /. xx -> xx^(1/kk)) xx^(1/kk - 1)/kk]", &[("ff", f), ("xx", x), ("kk", &rat(&k))])?.unwrap_or(f.clone()))
}
fn plain(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr, needs: &mut Vec<Expr>) -> R<Option<Expr>> {
    let half = put("Pi/2", &[]);
    let half = cx.value(&half)?;
    let up = hi.is(sym::INFINITY);
    let turned = |f: &Expr| times(vec![at(f, x, &power(x.clone(), int(-1))), power(x.clone(), int(-2))]).rebuild_with(&|_| None, &mut |t| match t.args_of("Log") { Some([u]) if u.args_if(sym::POWER).is_some_and(|p| p[0] == *x) => times(vec![u.args()[1].clone(), Expr::call("Log", vec![x.clone()])]), _ => t });
    let one = |cx: &mut Cx, f: &Expr, needs: &mut Vec<Expr>| -> R<Option<Expr>> {
        for k in 0..3 {
            let mut more = vec![];
            let v = match k { 0 => to_one(cx, f, x, &mut more)?, 1 => beside_logs(cx, f, x)?, _ => by_parts(cx, f, x)? };
            if v.is_some() { needs.extend(more); return Ok(v); }
        }
        Ok(None)
    };
    if lo.is_int(0) && up {
        for k in 0..2 {
            let mut more = vec![];
            let v = if k == 0 { beside_binomial(cx, f, x, &mut more)? } else { beside_exponentials(cx, f, x, &mut more)? };
            if v.is_some() { needs.extend(more); return Ok(v); }
        }
        let g = plus(vec![f.clone(), turned(f)]);
        if let Some(v) = one(cx, &g, needs)? { return Ok(Some(v)); }
        // x = tan t
        if f.any(&mut |t| t.args_if(sym::PLUS).is_some_and(|p| p.len() == 2 && p[0].is_int(1) && p[1] == power(x.clone(), int(2)))) {
            let (s, c) = (Expr::call("Sin", vec![x.clone()]), Expr::call("Cos", vec![x.clone()]));
            let sq = plus(vec![int(1), power(x.clone(), int(2))]);
            let g = times(vec![f.rebuild_with(&|t| if *t == sq { Some(power(c.clone(), int(-2))) } else if t == x { Some(times(vec![s.clone(), power(c.clone(), int(-1))])) } else { None }, &mut |t| t), power(c.clone(), int(-2))]);
            return quarter(cx, &g, x, needs);
        }
        return Ok(None);
    }
    if lo.is_int(1) && up { return one(cx, &turned(f), needs); }
    if lo.is_int(0) && hi.is_int(1) {
        if let Some(v) = one(cx, f, needs)? { return Ok(Some(v)); }
        // Log[1 + x^2]/(1 + x^2) with x = tan t
        let sq = plus(vec![int(1), power(x.clone(), int(2))]);
        let Some(g) = found(cx, "Simplify[ff qq]", &[("ff", f), ("qq", &sq)])?.filter(|g| g.any(&mut |t| *t == sq)) else { return Ok(None) };
        let g = at(&at(&g, &Expr::call("Log", vec![sq]), &put("-2 Log[Cos[xx]]", &[("xx", x)])), &Expr::call("Log", vec![x.clone()]), &put("Log[Tan[xx]]", &[("xx", x)]));
        return eighths(cx, &g, x);
    }
    if lo.is_int(0) && *hi == half { return quarter(cx, f, x, needs); }
    if lo.is_int(0) && hi.is(sym::PI) {
        // The second half mirrored: Sin stays, Cos changes its sign
        let c = Expr::call("Cos", vec![x.clone()]);
        let back = f.rebuild_with(&|t| matches!(t.head_name(), Some("Cos" | "Tan" | "Cot" | "Sec")).then(|| times(vec![int(-1), t.clone()])), &mut |t| t);
        let tidy = |e: &Expr| e.rebuild_with(&|_| None, &mut |t| match t.args_of("Abs") { Some([u]) if *u == c || *u == times(vec![int(-1), c.clone()]) => c.clone(), _ => t });
        let (Some(g), Some(h)) = (found(cx, "ff", &[("ff", &tidy(f))])?, found(cx, "ff", &[("ff", &tidy(&back))])?) else { return Ok(None) };
        let (Some(a), Some(b)) = (quarter(cx, &g, x, needs)?, quarter(cx, &h, x, needs)?) else { return Ok(None) };
        return Ok(Some(plus(vec![a, b])));
    }
    Ok(None)
}
const KNOWN: &str = "By a known integral: the Beta function or the zeta function of Hurwitz, or derivatives of them. A quadrature gives the same number.";
/// How often `x` stands in `e`.
fn often(e: &Expr, x: &Expr) -> usize {
    let mut n = 0;
    e.visit(&mut |t| { n += (t == x) as usize; true });
    n
}
/// A family after at most `deep` steps: by parts with an inverse function, a logarithm or a power of x, and with the
/// tangent for the variable.
fn steps(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr, deep: usize, needs: &mut Vec<Expr>) -> R<Option<Expr>> {
    let mut more = vec![];
    if let Some(v) = plain(cx, f, x, lo, hi, &mut more)? { needs.extend(more); return Ok(Some(v)); }
    let eighth = cx.value(&put("Pi/4", &[]))?;
    if *hi == eighth && lo.is_int(0) {
        if let Some(v) = eighths(cx, f, x)? { return Ok(Some(v)); }
    }
    if deep < 2 {
        if let Some((v, _)) = mirrored(cx, f, x, lo, hi)? { return Ok(Some(v)); }
    }
    if deep == 0 || !f.any(&mut |t| matches!(t.head_name(), Some("ArcTan" | "ArcSin" | "ArcCos" | "ArcTanh" | "Log" | "Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc" | "Sinh" | "Cosh" | "Tanh")) && t.contains(x)) { return Ok(None); }
    let side = |to: &Expr, low: bool| put("Limit[ee, xx -> tt, Direction -> dd]", &[("xx", x), ("tt", to), ("dd", &Expr::str(if to.is(sym::INFINITY) { "FromBelow" } else if low { "FromAbove" } else { "FromBelow" }))]);
    let fs = factors(f);
    for (i, h) in fs.iter().enumerate() {
        let (b, k) = h.args_if(sym::POWER).map_or((h.clone(), int(1)), |v| (v[0].clone(), v[1].clone()));
        let fits = k.as_i64().is_some_and(|k| (1..5).contains(&k)) && (b == *x && fs.len() > 1 || matches!(b.head_name(), Some("ArcTan" | "ArcSin" | "ArcCos" | "ArcTanh" | "Log")) && b.contains(x));
        if !fits { continue; }
        let g = times(fs.iter().enumerate().filter(|f| f.0 != i).map(|f| f.1.clone()).collect());
        let Some(big) = found(cx, "Integrate[gg, xx]", &[("gg", &g), ("xx", x)])? else { continue };
        let Some(slope) = found(cx, "D[hh, xx]", &[("hh", h), ("xx", x)])? else { continue };
        // The constant that makes the ends finite
        let mut ways = vec![big.clone()];
        for (to, low) in [(hi, false), (lo, true)] { if let Some(c) = found(cx, "ll", &[("ll", &at(&side(to, low), &Expr::sym("ee"), &big))])?.filter(|c| !c.is_int(0)) { ways.push(minus(&big, &c)); } }
        for big in ways {
            let edge = times(vec![h.clone(), big.clone()]);
            let Some(top) = found(cx, "ll", &[("ll", &at(&side(hi, false), &Expr::sym("ee"), &edge))])? else { continue };
            let Some(low) = found(cx, "ll", &[("ll", &at(&side(lo, true), &Expr::sym("ee"), &edge))])? else { continue };
            let Some(rest) = found(cx, "Simplify[-gg hh]", &[("gg", &big), ("hh", &slope)])? else { continue };
            let mut more = vec![];
            let mut v = steps(cx, &rest, x, lo, hi, deep - 1, &mut more)?;
            if v.is_none() { v = found(cx, "Integrate[rr, xx]", &[("rr", &rest), ("xx", x)])?.filter(|_| false); }
            if v.is_none() {
                // Part by part
                let Some(e) = found(cx, "Expand[rr]", &[("rr", &rest)])? else { continue };
                if terms(&e).len() > 1 && terms(&e).len() < 7 {
                    let mut sum = vec![];
                    for t in terms(&e) { match steps(cx, &t, x, lo, hi, deep - 1, &mut more)? { Some(v) => sum.push(v), None => { sum.clear(); break } } }
                    if !sum.is_empty() { v = Some(plus(sum)); }
                }
            }
            if let Some(v) = v { needs.extend(more); return Ok(Some(plus(vec![top, times(vec![int(-1), low]), v]))); }
        }
    }
    // u = tan(x/2), and then the sines are rational
    let half = cx.value(&put("Pi/2", &[]))?;
    if lo.is_int(0) && (*hi == half || hi.is(sym::PI) || *hi == eighth) && !f.any(&mut |t| matches!(t.head_name(), Some("ArcTan" | "ArcSin" | "ArcCos"))) {
        let (to, whole) = if *hi == half { (int(1), false) } else if hi.is(sym::PI) { (Expr::symbol(sym::INFINITY), false) } else { (int(1), true) };
        let u = x.clone();
        let sq = put("1 + xx^2", &[("xx", x)]);
        let (arg, s, c, w) = if whole { (x.clone(), put("xx/Sqrt[1 + xx^2]", &[("xx", x)]), put("1/Sqrt[1 + xx^2]", &[("xx", x)]), 1) } else { (cx.value(&put("xx/2", &[("xx", x)]))?, put("2 xx/(1 + xx^2)", &[("xx", x)]), put("(1 - xx^2)/(1 + xx^2)", &[("xx", x)]), 2) };
        let g = f.rebuild_with(&|t| {
            let n = t.head_name()?;
            let of = t.args().first()?;
            let (a, b) = if *of == *x { (s.clone(), c.clone()) } else if *of == arg && !whole { (put("xx/Sqrt[1 + xx^2]", &[("xx", x)]), put("1/Sqrt[1 + xx^2]", &[("xx", x)])) } else { return None };
            Some(match n { "Sin" => a, "Cos" => b, "Tan" => Expr::call("Divide", vec![a, b]), "Cot" => Expr::call("Divide", vec![b, a]), "Sec" => power(b, int(-1)), "Csc" => power(a, int(-1)), _ => return None })
        }, &mut |t| t);
        let left = f.rebuild_with(&|t| (matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc")) && t.args().first().is_some_and(|a| a == x || *a == arg)).then(|| int(1)), &mut |t| t);
        if !left.contains(x) {
            if let Some(g) = found(cx, "Simplify[gg ww/qq] //. Log[zz_] :> PowerExpand[Log[Factor[Together[zz]]]]", &[("gg", &g), ("ww", &int(w)), ("qq", &sq)])? {
                return steps(cx, &g, &u, &int(0), &to, deep - 1, needs);
            }
        }
    }
    Ok(None)
}
/// Numbers and multiples of Log[Sin[x]] and Log[Cos[x]] from 0 to Pi/4.
fn eighths(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Option<Expr>> {
    let (s, c) = (put("Log[Sin[xx]]", &[("xx", x)]), put("Log[Cos[xx]]", &[("xx", x)]));
    let t = put("Log[Tan[xx]]", &[("xx", x)]);
    let (u, v) = (Expr::sym("\u{1}s"), Expr::sym("\u{1}c"));
    let g = at(&at(&at(f, &t, &minus(&u, &v)), &s, &u), &c, &v);
    if g.contains(x) || !(g.contains(&u) || g.contains(&v)) { return Ok(None); }
    let Some(l) = found(cx, "{gg /. {uu -> 0, vv -> 0}, D[gg, uu], D[gg, vv]}", &[("gg", &g), ("uu", &u), ("vv", &v)])?.and_then(|l| crate::decimals::elements(&l)) else { return Ok(None) };
    if l.iter().any(|l| l.contains(&u) || l.contains(&v)) { return Ok(None); }
    Ok(Some(put("aa Pi/4 - bb (Pi Log[2]/4 + Catalan/2) + cc (Catalan/2 - Pi Log[2]/4)", &[("aa", &l[0]), ("bb", &l[1]), ("cc", &l[2])])))
}
/// The integral of `f` over `x` from `lo` to `hi`, if it belongs to one of the families.
pub fn closed(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> R<Option<Closed>> {
    if f.leaves() > 200 || [lo, hi].iter().any(|e| e.contains(x)) || !f.contains(x) { return Ok(None); }
    let all = hi.is(sym::INFINITY) && *lo == cx.value(&put("-Infinity", &[]))?;
    let mut needs = vec![];
    // What both sides of 0 have in common may have a value where neither side has one, so the function itself is tested
    let (whole, from) = (f.clone(), lo.clone());
    let (f, lo) = if all {
        let Some(g) = found(cx, "Simplify[ff + (ff /. xx -> -xx)]", &[("ff", f), ("xx", x)])? else { return Ok(None) };
        (g, int(0))
    } else { (f.clone(), lo.clone()) };
    if all {
        let mut more = vec![];
        if let Some(v) = bell(cx, &whole, x, &mut more)? {
            if let Some(value) = tested(cx, &whole, x, &from, hi, &v, &more)? { return Ok(Some(Closed { value, how: "The integral of Exp[-a x^2 + b x] is Sqrt[Pi/a] Exp[b^2/(4 a)], with powers of x as derivatives by b and with Cos and Sin as parts of an exponential of an imaginary number.".into(), needs: more })); }
        }
    }
    let mut more = vec![];
    if lo.is_int(0) && hi.is(sym::INFINITY) && has_head(&f, "Sin") | has_head(&f, "Cos") {
        if let Some(v) = waves(cx, &f, x, &mut more)? {
            let g = stretched(cx, &f, x)?;
            if let Some(value) = tested(cx, &g, x, &lo, hi, &v, &more)? { return Ok(Some(Closed { value, how: KNOWN.into(), needs: more })); }
        }
        more.clear();
    }
    if let Some(v) = plain(cx, &f, x, &lo, hi, &mut more)? {
        if let Some(value) = tested(cx, &whole, x, &from, hi, &v, &more)? { return Ok(Some(Closed { value, how: KNOWN.into(), needs: more })); }
    }
    if let Some((v, how)) = mirrored(cx, &f, x, &lo, hi)? {
        if let Some(value) = tested(cx, &whole, x, &from, hi, &v, &[])? { return Ok(Some(Closed { value, how, needs: vec![] })); }
    }
    if let Some(v) = steps(cx, &f, x, &lo, hi, 2, &mut needs)? {
        if let Some(value) = tested(cx, &whole, x, &from, hi, &v, &needs)? { return Ok(Some(Closed { value, how: format!("By parts, or with the tangent in the place of {x}. {KNOWN}"), needs })); }
    }
    Ok(None)
}
/// f = g/x from 0 on: the integral of the Laplace transform of g over the other letter, as for (Exp[-a x] - Exp[-b x])/x.
pub fn divided(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> R<Option<Closed>> {
    if lo.is_int(0) && hi.is(sym::INFINITY) && f.contains(x) && f.leaves() <= 200 {
        let p = Expr::sym("\u{1}s");
        let Some(g) = found(cx, "Expand[Simplify[ff xx]]", &[("ff", f), ("xx", x)])? else { return Ok(None) };
        // It is there only where all exponential functions fall
        let mut needs = vec![];
        let (mut rates, mut odd, mut turning) = (vec![], false, vec![]);
        for t in g.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(&g)) {
            let mut up = vec![];
            for t in factors(t) {
                if !t.contains(x) { continue; }
                match (t.head_name(), t.args()) {
                    (Some("Power"), [b, u]) if !b.contains(x) => up.push(if b.is(sym::E) { u.clone() } else { times(vec![u.clone(), Expr::fn1(sym::LOG, b.clone())]) }),
                    (Some("Cos" | "Sin"), [_]) => turning.extend(letters(&t).into_iter().filter(|l| l != x)),
                    _ if letters(&t).iter().all(|l| l == x) => {}
                    _ => odd = true,
                }
            }
            let up = plus(up);
            if letters(&up).iter().any(|l| l != x) { rates.push(up); }
        }
        if odd { return Ok(None); }
        for u in rates {
            let Some(k) = found(cx, "Simplify[-D[uu, xx]]", &[("uu", &u), ("xx", x)])?.filter(|k| !k.contains(x)) else { return Ok(None) };
            needs.push(Expr::fn2(sym::GREATER, k, int(0)));
        }
        let Some(t) = found(cx, "LaplaceTransform[gg, xx, ss]", &[("gg", &g), ("xx", x), ("ss", &p)])?.filter(|t| !has_head(t, "LaplaceTransform")) else { return Ok(None) };
        let Some(w) = found(cx, "Simplify[Integrate[tt, ss]]", &[("tt", &t), ("ss", &p)])? else { return Ok(None) };
        let mut ends = vec![];
        for to in [Expr::symbol(sym::INFINITY), int(0)] { ends.push(cx.glance(&put("Limit[ww, ss -> aa]", &[("ww", &w), ("ss", &p), ("aa", &to)]), 300_000_000)?); }
        if let [Some(a), Some(b)] = &ends[..] {
            let mut value = tested(cx, f, x, lo, hi, &minus(a, b), &needs)?;
            if value.is_none() && !turning.is_empty() {
                for l in turning { let c = Expr::fn2(sym::GREATER, l, int(0)); if !needs.contains(&c) { needs.push(c); } }
                value = tested(cx, f, x, lo, hi, &minus(a, b), &needs)?;
            }
            if let Some(value) = value { return Ok(Some(Closed { value, how: format!("What is divided by {x} has a Laplace transform, and its integral from 0 on is this one. {KNOWN}"), needs })); }
        }
    }
    Ok(None)
}
/// c x^n Exp[-a x^2 + b x + d] with Cos[k x + e] or Sin[k x + e], over all numbers.
fn bell(cx: &mut Cx, f: &Expr, x: &Expr, needs: &mut Vec<Expr>) -> R<Option<Expr>> {
    let (mut front, mut up, mut wave, mut n) = (vec![], vec![], None, 0);
    for g in factors(f) {
        if !g.contains(x) { front.push(g); continue; }
        match (g.head_name(), g.args()) {
            (Some("Power"), [b, p]) if !b.contains(x) => up.push(if b.is(sym::E) { p.clone() } else { times(vec![p.clone(), Expr::fn1(sym::LOG, b.clone())]) }),
            (Some("Power"), [b, p]) if b == x => match p.as_i64() { Some(p) if (1..=12).contains(&p) => n += p, _ => return Ok(None) },
            (Some("Cos" | "Sin"), [u]) if wave.is_none() => wave = Some((g.head_name() == Some("Cos"), u.clone())),
            _ if g == *x => n += 1,
            _ => return Ok(None),
        }
    }
    let Some((cos, u)) = wave else { return Ok(None) };
    if up.is_empty() { return Ok(None); }
    let Some(cs) = found(cx, "{CoefficientList[Expand[pp], xx], CoefficientList[Expand[uu], xx]}", &[("pp", &plus(up)), ("uu", &u), ("xx", x)])?.and_then(|c| crate::decimals::elements(&c)) else { return Ok(None) };
    let (Some(p), Some(u)) = (crate::decimals::elements(&cs[0]), crate::decimals::elements(&cs[1])) else { return Ok(None) };
    let ([d, b, m], [e, k]) = (&p[..], &u[..]) else { return Ok(None) };
    let Some(a) = found(cx, "-mm", &[("mm", m)])? else { return Ok(None) };
    needs.push(Expr::fn2(sym::GREATER, a.clone(), int(0)));
    let t = Expr::sym("\u{1}t");
    let w = put("Simplify[ComplexExpand[part[Simplify[D[Exp[tt^2/(4 aa)], {tt, nn}] /. tt -> bb + I kk] (Cos[ee] + I Sin[ee])]]]", &[("tt", &t), ("aa", &a), ("nn", &int(n)), ("bb", b), ("kk", k), ("ee", e)]);
    let w = at(&w, &Expr::sym("part"), &Expr::sym(if cos { "Re" } else { "Im" }));
    let Some(w) = found(cx, "ww", &[("ww", &w)])? else { return Ok(None) };
    Ok(Some(times(vec![times(front), put("Sqrt[Pi/aa] Exp[dd]", &[("aa", &a), ("dd", d)]), w])))
}
/// Half the sum of the function and its mirror image has the same integral.
fn mirrored(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> R<Option<(Expr, String)>> {
    let (mirror, by, slope) = if hi.is(sym::INFINITY) {
        if !lo.is_int(0) { return Ok(None); }
        (power(x.clone(), int(-1)), format!("1/{x}"), power(x.clone(), int(-2)))
    } else if lo.is_int(0) && hi.is_int(1) && f.any(&mut |t| t.args_if(sym::PLUS).is_some_and(|p| p.len() == 2 && p[0].is_int(1) && (p[1] == *x || p[1] == power(x.clone(), int(2))))) {
        (put("(1 - xx)/(1 + xx)", &[("xx", x)]), format!("(1 - {x})/(1 + {x})"), put("2/(1 + xx)^2", &[("xx", x)]))
    } else { (put("aa + bb - xx", &[("aa", lo), ("bb", hi), ("xx", x)]), format!("{} - {x}", cx.value(&plus(vec![lo.clone(), hi.clone()]))?), int(1)) };
    let g = times(vec![at(f, x, &mirror), slope]);
    // Logarithms of products fall apart where all is positive, as it is in between
    let quarter_turn = value_of(cx, hi)?.is_some_and(|h| h <= 1.5708) && value_of(cx, lo)?.is_some_and(|l| l >= 0.0);
    let how = if quarter_turn && f.any(&mut |t| t.head_name() == Some("Tan")) { "Simplify[PowerExpand[Log[Factor[Together[TrigExpand[uu]]]]]]" } else { "PowerExpand[Log[Factor[Together[TrigExpand[uu]]]]]" };
    let mut inside: Vec<Expr> = vec![];
    for h in [f, &g] { h.visit(&mut |t| { if let Some([u]) = t.args_of("Log") { if u.contains(x) && !inside.contains(u) { inside.push(u.clone()); } } true }); }
    let mut both = plus(vec![f.clone(), g]);
    if !inside.is_empty() && !hi.is(sym::INFINITY) && !quarter_turn && !hi.is_int(1) { inside.clear(); }
    for u in inside { if let Some(l) = found(cx, how, &[("uu", &u)])? { both = at(&both, &Expr::call("Log", vec![u]), &l); } }
    let Some(s) = found(cx, "Simplify[ff]", &[("ff", &both)])? else { return Ok(None) };
    if s.leaves() + 4 > both.leaves() && s.contains(x) || s.leaves() > f.leaves() + 4 && often(&s, x) >= often(f, x) { return Ok(None); }
    if s.contains(x) && s.leaves() >= f.leaves() && often(&s, x) >= often(f, x) && s.any(&mut |t| t.head_name() == Some("Log") && t.contains(x)) { return Ok(None); }
    let Some(v) = found(cx, "Integrate[ss, {xx, aa, bb}]/2", &[("ss", &s), ("xx", x), ("aa", lo), ("bb", hi)])? else { return Ok(None) };
    if v.flags() & quod_expr::flag::INEXACT != 0 { return Ok(None); }
    Ok(Some((v, format!("With {by} in the place of {x} the integral is the same one, so it is half the integral of the sum of both, {}.", s.text(200).0))))
}
/// Shorter, if it is the number that a quadrature gives, for letters at two places.
fn tested(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr, v: &Expr, needs: &[Expr]) -> R<Option<Expr>> {
    let Some(mut v) = found(cx, "vv", &[("vv", v)])? else { return Ok(None) };
    for how in ["Simplify[Expand[vv]]", "Simplify[vv]", "Expand[vv]", "Simplify[FullSimplify[vv]]"] {
        if let Some(w) = found(cx, how, &[("vv", &v)])? { if w.leaves() < v.leaves() { v = w; } }
    }
    let names: Vec<Expr> = letters(&Expr::list(vec![f.clone(), v.clone(), lo.clone(), hi.clone()])).into_iter().filter(|l| l != x).collect();
    let mut seen = 0;
    for places in [[7, 13, 9, 11, 5], [12, 5, 15, 8, 17], [3, 8, 6, 4, 9], [31, 24, 18, 27, 22], [7, -13, 9, -11, 5], [-12, 25, -15, 8, -17], [-31, -24, -18, -27, -22]] {
        // What is said of all numbers holds for negative ones as well. These can only speak against it
        let below = places.iter().any(|p| *p < 0);
        if below && names.is_empty() { break; }
        if !below && seen >= 2 { continue; }
        let set = |e: &Expr| names.iter().enumerate().fold(e.clone(), |e, (i, n)| at(&e, n, &Expr::frac(places[i % 5], 10)));
        let mut fits = true;
        for c in needs { fits &= cx.glance(&set(c), 2_000_000)?.is_some_and(|c| c.is(sym::TRUE)); }
        if !fits { continue; }
        let Some(w) = value_of(cx, &set(&v))? else { if below { continue; } return Ok(None) };
        // Each half by itself: the two halves of 1/x or of Sin[x] cancel, but neither has a value
        let middle = if hi.is(sym::INFINITY) && lo.any(&mut |t| t.is(sym::INFINITY)) { int(0) } else if hi.is(sym::INFINITY) { plus(vec![set(lo), int(1)]) } else { times(vec![Expr::frac(1, 2), plus(vec![set(lo), set(hi)])]) };
        let mut n = Some(0.0);
        for (a, b) in [(lo, &middle), (&middle, hi)] {
            let half = cx.glance(&Expr::call("NIntegrate", vec![set(f), Expr::list(vec![x.clone(), a.clone(), b.clone()])]), 400_000_000)?.as_ref().and_then(quod_engine::numeric::real);
            n = n.zip(half).map(|(n, h)| n + h);
        }
        let Some(n) = n else { continue };
        if (w - n).abs() > 1e-6 * (1e-3 + n.abs()) { return Ok(None); }
        seen += !below as i32;
        if names.is_empty() { return Ok(Some(v)); }
    }
    Ok((seen > 0).then_some(v))
}

// ---------- the principal value ----------
/// Where the integral has no value because the function grows beyond all bounds inside the range, the limit of what is left
/// when the same piece is taken away on both sides of each such place.
pub fn principal(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> R<Option<Expr>> {
    let Some(f) = found(cx, "ff", &[("ff", f)])? else { return Ok(None) };
    let (Some(low), Some(big)) = (found(cx, "Denominator[Together[ff]]", &[("ff", &f)])?, found(cx, "Integrate[ff, xx]", &[("ff", &f), ("xx", x)])?) else { return Ok(None) };
    let minus_inf = cx.value(&put("-Infinity", &[]))?;
    let ends = |cx: &mut Cx, e: &Expr| -> R<Option<f64>> { Ok(if e.is(sym::INFINITY) { Some(f64::INFINITY) } else if *e == minus_inf { Some(f64::NEG_INFINITY) } else { value_of(cx, e)? }) };
    let (Some(a), Some(b)) = (ends(cx, lo)?, ends(cx, hi)?) else { cx.note("The principal value is worked out here between two numbers"); return Ok(None) };
    if a >= b { return Ok(None); }
    let mut poles: Vec<(f64, Expr)> = vec![];
    if low.contains(x) {
        let Some(s) = found(cx, "Solve[dd == 0, xx, Reals]", &[("dd", &low), ("xx", x)])? else { return Ok(None) };
        for s in s.args() {
            let Some(v) = s.args().first().and_then(|r| r.args_if(sym::RULE)).map(|r| r[1].clone()) else { return Ok(None) };
            let Some(p) = value_of(cx, &v)? else { return Ok(None) };
            if p == a || p == b { return cx.refuse(quod_kernel::Kind::Undefined, "The function grows beyond all bounds at an end of the range, where there is no other side that could balance it"); }
            if p > a && p < b { poles.push((p, v)); }
        }
    }
    // Log[x - c] and Log[c - x] differ by a constant only, so the real one is good on both sides
    let big = big.rebuild_with(&|_| None, &mut |t| match t.args_of("Log") { Some([u]) if u.contains(x) => put("Log[uu^2]/2", &[("uu", u)]), _ => t });
    let big = big.rebuild_with(&|_| None, &mut |t| match t.args_of("ArcTanh").or(t.args_of("ArcCoth")) { Some([u]) if u.contains(x) => put("(Log[(1+uu)^2]-Log[(1-uu)^2])/4", &[("uu", u)]), _ => t });
    let e = Expr::sym("\u{1}e");
    let mut sum = vec![];
    for (_, c) in &poles {
        // Log[e^2 w] is Log[w] + 2 Log[e], and what is left and right of the pole has the same Log[e]
        let le = Expr::sym("\u{1}l");
        let mut sides = vec![];
        for to in ["cc - ee", "cc + ee"] {
            let side = at(&big, x, &put(to, &[("cc", c), ("ee", &e)]));
            let mut failed = None;
            let side = side.rebuild_with(&|_| None, &mut |t| {
                let Some([w]) = t.args_of("Log") else { return t };
                if !w.contains(&e) { return t; }
                match found(cx, "Simplify[ww /. ee -> 0]", &[("ww", w), ("ee", &e)]) {
                    Ok(Some(v)) if v.is_int(0) => match found(cx, "Simplify[ww/ee^2]", &[("ww", w), ("ee", &e)]) {
                        Ok(Some(w)) => put("Log[ww] + 2 ll", &[("ww", &w), ("ll", &le)]),
                        Ok(None) => t,
                        Err(s) => { failed = Some(s); t }
                    },
                    Ok(_) => t,
                    Err(s) => { failed = Some(s); t }
                }
            });
            if let Some(s) = failed { return Err(s); }
            sides.push(side);
        }
        let Some(d) = found(cx, "Expand[dd]", &[("dd", &minus(&sides[0], &sides[1]))])? else { return Ok(None) };
        let d = if d.contains(&le) { found(cx, "Collect[Simplify[dd], ll]", &[("dd", &d), ("ll", &le)])?.unwrap_or(d) } else { d };
        if d.contains(&le) { return Ok(None); }
        let Some(l) = cx.glance(&put("Limit[dd, ee -> 0, Direction -> \"FromAbove\"]", &[("dd", &d), ("ee", &e)]), 100_000_000)? else { return Ok(None) };
        if l.any(&mut |t| t.is(sym::INFINITY)) { return cx.refuse(quod_kernel::Kind::Undefined, format!("At {} the parts on both sides do not balance each other, so there is no principal value", c.text(60).0)); }
        if unfinished(&l) { return Ok(None); }
        sum.push(l);
    }
    let ends = if a.is_infinite() && b.is_infinite() {
        found(cx, "Limit[Simplify[(FF /. xx -> ee) - (FF /. xx -> -ee)], ee -> Infinity]", &[("FF", &big), ("xx", x), ("ee", &e)])?
    } else {
        let one = |cx: &mut Cx, to: &Expr, side: &str| found(cx, "Limit[FF, xx -> tt, Direction -> dd]", &[("FF", &big), ("xx", x), ("tt", to), ("dd", &Expr::str(side))]);
        match (one(cx, hi, "FromBelow")?, one(cx, lo, "FromAbove")?) { (Some(h), Some(l)) => Some(minus(&h, &l)), _ => None }
    };
    let Some(ends) = ends else { return Ok(None) };
    sum.push(ends);
    let Some(v) = found(cx, "Simplify[ss]", &[("ss", &plus(sum))])? else { return Ok(None) };
    let Some(want) = value_of(cx, &v)? else { return Ok(None) };
    // The same by quadrature: what is left and right of a pole is added before it is summed up
    poles.sort_by(|p, q| p.0.total_cmp(&q.0));
    let mut cuts = vec![a];
    poles.iter().for_each(|p| cuts.push(p.0));
    cuts.push(b);
    let room = cuts.windows(2).map(|w| w[1] - w[0]).fold(2.0, f64::min) / 2.0;
    let Ok(p) = cx.compile(std::slice::from_ref(&f), std::slice::from_ref(x)) else { return Ok(None) };
    let g = |x: f64| p.run(&[x]).map_or(f64::NAN, |v: Vec<f64>| v[0]);
    let mut total = 0.0;
    for (k, w) in cuts.windows(2).enumerate() {
        let (l, r) = (if k == 0 { w[0] } else { w[0] + room }, if k + 2 == cuts.len() { w[1] } else { w[1] - room });
        if r > l { let Ok(q) = quod_numeric::quad::integrate(&g, l, r, 1e-9, 1e-11) else { return Ok(None) }; total += q.value; }
    }
    for (c, _) in &poles { let Ok(q) = quod_numeric::quad::integrate(&|t| g(c + t) + g(c - t), room * 1e-6, room, 1e-7, 1e-9) else { return Ok(None) }; total += q.value; }
    if (total - want).abs() > 1e-4 * (1.0 + want.abs()) { return Ok(None); }
    cx.note(format!("The Cauchy principal value: {}.", match poles.len() { 0 => "the function has no poles in the range, so it is the integral itself".into(), _ => format!("the same small piece is left out on both sides of {} = {}", x, poles.iter().map(|p| p.1.text(40).0).collect::<Vec<_>>().join(", ")) }));
    Ok(Some(v))
}
