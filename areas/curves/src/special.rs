//! Special functions that the kernel does not have, zeros of those it has, and where functions of a complex number jump.
use crate::tool::*;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};
use std::f64::consts::PI;

// ---------- zeros ----------
/// first, second, 3rd, 21st
pub fn nth(t: &str) -> Option<Expr> {
    const WORDS: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    let t = plain(t);
    if let Some(k) = WORDS.iter().position(|w| *w == t) { return Some(Expr::from(k as i64 + 1)) }
    let n = ["st", "nd", "rd", "th"].iter().find_map(|w| t.strip_suffix(w))?;
    n.parse().ok().filter(|k| *k > 0).map(|k: i64| Expr::from(k))
}
pub fn said_nth(e: &Expr) -> String {
    let k = e.as_i64().unwrap_or(0);
    format!("{k}{}", match (k % 10, k % 100 / 10) { (1, t) if t != 1 => "st", (2, t) if t != 1 => "nd", (3, t) if t != 1 => "rd", _ => "th" })
}
pub fn is_order(e: &Expr) -> bool {
    quod_area::draw::num(e).is_some_and(|x| x >= 0.0)
}
/// j0, J_1(x), order 5/2, 3
pub fn read_order(t: &str, letter: char) -> Option<Expr> {
    let t = plain(t);
    let t = t.trim_end_matches("(x)").trim_start_matches("of ").trim_start_matches("the ").trim();
    let t = t.strip_prefix("order ").unwrap_or_else(|| t.strip_prefix(letter).unwrap_or(t).trim_start_matches([' ', '_']).trim_start_matches("of ").trim_start_matches("order "));
    quod_area::unit::exact(t.trim()).filter(is_order)
}
/// The k-th place after `from` where a formula in x changes its sign, looked for in steps that are smaller than the distance
/// of two zeros.
fn crossing(cx: &mut Cx, f: &str, with_: &[(&str, &Expr)], from: f64, step: f64, k: i64) -> R {
    let f = with(&read(f), with_);
    let p = cx.compile(std::slice::from_ref(&f), &[Expr::sym("x")]).ok();
    let at = |cx: &mut Cx, x: f64| -> R<f64> {
        if let Some(v) = p.as_ref().and_then(|p| p.run(&[x])).map(|v| v[0]).filter(|v| v.is_finite()) { return Ok(v) }
        let v = cx.value(&call("N", vec![with(&f, &[("x", &Expr::real(x))])]))?;
        float(cx, &v)
    };
    let (mut x, mut a) = (from, at(cx, from)?);
    let mut left = k;
    loop {
        let (y, b) = (x + step, at(cx, x + step)?);
        cx.spend(20_000)?;
        if a * b < 0.0 {
            left -= 1;
            if left == 0 {
                let (mut l, mut h) = (x.min(y), x.max(y));
                let up = at(cx, l)? < 0.0;
                for _ in 0..70 {
                    let m = (l + h) / 2.0;
                    if m <= l || m >= h { break }
                    if (at(cx, m)? < 0.0) == up { l = m } else { h = m }
                }
                return done(Expr::real((l + h) / 2.0));
            }
        }
        (x, a) = (y, b);
    }
}
fn count(cx: &mut Cx, e: &Expr, most: i64) -> R<i64> {
    match e.as_i64() { Some(k) if (1..=most).contains(&k) => Ok(k), _ => cx.refuse(No::Input, say!("The number of the zero is a whole number from 1 to {most}", most)) }
}
fn order(cx: &mut Cx, e: &Expr) -> R<f64> {
    let n = float(cx, e)?;
    if (0.0..=60.0).contains(&n) { Ok(n) } else { cx.refuse(No::Unsupported, "The order may be from 0 to 60 here") }
}
pub fn bessel_j(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (order(cx, &a[0])?, count(cx, &a[1], 200)?);
    cx.note("Zeros are counted from the first one above 0. A drum sounds at tones that go with these numbers");
    // The first zero of J_n lies above n, and two zeros are always more than 2 apart
    crossing(cx, "BesselJ[n, x]", &[("n", &a[0])], n.max(0.5), 0.5, k)
}
pub fn bessel_js(cx: &mut Cx, a: &[Expr]) -> R {
    let n = order(cx, &a[0])?;
    let Some(most) = a[1].as_i64().filter(|k| (1..=50).contains(k)) else { return cx.refuse(No::Input, "This gives from 1 to 50 zeros at once") };
    cx.note("There is no last one: these are the first above 0. A drum sounds at tones that go with these numbers");
    let mut v = vec![];
    for k in 1..=most { match crossing(cx, "BesselJ[n, x]", &[("n", &a[0])], n.max(0.5), 0.5, k)? { Out::Done(x) => v.push(x), other => return Ok(other) } }
    done(list(v))
}
pub fn bessel_y(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (order(cx, &a[0])?, count(cx, &a[1], 200)?);
    crossing(cx, "BesselY[n, x]", &[("n", &a[0])], n.max(0.3), 0.5, k)
}
pub fn airy(cx: &mut Cx, a: &[Expr]) -> R {
    let k = count(cx, &a[0], 60)?;
    cx.note("All zeros of Ai lie below 0; they are counted from the one nearest to 0");
    crossing(cx, "AiryAi[x]", &[], 0.0, -0.25, k)
}
type C = [f64; 2];
fn mul(a: C, b: C) -> C {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
/// Zeta on the line with real part 1/2, turned so that it is real: by the alternating series with the weights of Borwein.
fn turned_zeta(t: f64, weights: &[f64]) -> f64 {
    let n = weights.len() - 1;
    let mut s: C = [0.0, 0.0];
    for (k, w) in weights[..n].iter().enumerate() {
        let (l, r) = (((k + 1) as f64).ln(), (w - weights[n]) / ((k + 1) as f64).sqrt() * if k % 2 == 0 { 1.0 } else { -1.0 });
        s = [s[0] + r * (t * l).cos(), s[1] - r * (t * l).sin()];
    }
    s = s.map(|x| -x / weights[n]);
    // Divided by 1 - 2^(1 - s)
    let (l, r) = (2f64.ln(), 2f64.sqrt());
    let d = [1.0 - r * (t * l).cos(), r * (t * l).sin()];
    let q = d[0] * d[0] + d[1] * d[1];
    let z = [(s[0] * d[0] + s[1] * d[1]) / q, (s[1] * d[0] - s[0] * d[1]) / q];
    // The angle: Im log Gamma(1/4 + i t/2) - t/2 log Pi, after eight steps up by Stirling's row
    let (mut re, im) = (0.25, t / 2.0);
    let mut angle = -t / 2.0 * PI.ln();
    for _ in 0..8 { angle -= im.atan2(re); re += 1.0 }
    let (lr, la) = (re.hypot(im).ln(), im.atan2(re));
    angle += (re - 0.5) * la + im * lr - im;
    let inv = { let q = re * re + im * im; [re / q, -im / q] };
    let i2 = mul(inv, inv);
    let mut p = inv;
    for c in [1.0 / 12.0, -1.0 / 360.0, 1.0 / 1260.0, -1.0 / 1680.0] { angle += c * p[1]; p = mul(p, i2) }
    z[0] * angle.cos() - z[1] * angle.sin()
}
pub fn zeta_zero(cx: &mut Cx, a: &[Expr]) -> R {
    let k = count(cx, &a[0], 100)?;
    cx.spend(20_000_000)?;
    // The weights are d_j = n sum (n + i - 1)! 4^i/((n - i)! (2 i)!) for i up to j; they are divided by the last one
    let n = 260usize;
    let mut w = Vec::with_capacity(n + 1);
    let (mut term, mut sum) = (1e-190f64, 0.0);
    for i in 0..=n {
        sum += term;
        w.push(sum);
        term *= 4.0 * (n + i) as f64 * (n - i) as f64 / ((2 * i + 1) as f64 * (2 * i + 2) as f64);
    }
    let last = w[n];
    w.iter_mut().for_each(|x| *x /= last);
    let (mut t, mut left) = (10.0, k);
    let mut old = turned_zeta(t, &w);
    let v = loop {
        let new = turned_zeta(t + 0.05, &w);
        if old * new < 0.0 { left -= 1; if left == 0 { break t } }
        (t, old) = (t + 0.05, new);
    };
    let (mut l, mut h) = (v, v + 0.05);
    let up = turned_zeta(l, &w) < 0.0;
    for _ in 0..50 { let m = (l + h) / 2.0; if (turned_zeta(m, &w) < 0.0) == up { l = m } else { h = m } }
    cx.note("The zero is 1/2 + i t with this t. Riemann supposed that all zeros but those at -2, -4, -6, ... have the real part 1/2, and nobody has proved it yet");
    // Twelve digits stand in the test against mpmath
    done(Expr::real((l + h) / 2.0))
}

// ---------- functions that are formulas ----------
fn whole(cx: &mut Cx, e: &Expr, low: i64, high: i64, what: &str) -> R<i64> {
    match e.as_i64() { Some(n) if (low..=high).contains(&n) => Ok(n), _ => cx.refuse(No::Input, say!("The {what} has to be a whole number from {low} to {high}", what, low, high)) }
}
/// f(n + 1) = (2 n + 1)/x f(n) - f(n - 1), with the coefficients of the sine and the cosine as polynomials in 1/x.
fn spherical(cx: &mut Cx, a: &[Expr], second: bool) -> R {
    let n = whole(cx, &a[0], 0, 60, "order")? as usize;
    if a[1].as_i64() == Some(0) { return if second { cx.refuse(No::Undefined, "It has no value at 0") } else { done(Expr::from(i64::from(n == 0))) } }
    let step = |b: &[Rat], a: &[Rat], n: usize| -> Vec<Rat> { let k = Rat::from(2 * n as i64 + 1); (0..=b.len()).map(|j| { let x = if j > 0 { &b[j - 1] * &k } else { Rat::zero() }; match a.get(j) { Some(y) => &x - y, None => x } }).collect() };
    let (o, z) = (|k: i64| Rat::from(k), Rat::zero());
    // j0 = sin x/x, j1 = sin x/x^2 - cos x/x; y0 = -cos x/x, y1 = -cos x/x^2 - sin x/x
    let (mut s0, mut c0, mut s1, mut c1) = if second { (vec![z.clone()], vec![z.clone(), o(-1)], vec![z.clone(), o(-1)], vec![z.clone(), z.clone(), o(-1)]) } else { (vec![z.clone(), o(1)], vec![z.clone()], vec![z.clone(), z.clone(), o(1)], vec![z.clone(), o(-1)]) };
    for k in 1..=n { let (s, c) = (step(&s1, &s0, k), step(&c1, &c0, k)); (s0, c0, s1, c1) = (s1, c1, s, c) }
    let sum = |v: &[Rat]| call("Plus", v.iter().enumerate().filter(|x| !x.1.is_zero()).map(|(j, c)| call("Times", vec![Expr::rat(c.clone()), call("Power", vec![Expr::sym("x"), Expr::from(-(j as i64))])])).collect());
    // Near 0 the two parts nearly cancel, so with machine numbers the short row is taken there
    if let Some(x) = quod_area::draw::num(&a[1]).filter(|x| a[1].as_rat().is_none() && !second && x.abs() < n as f64 + 1.0) {
        let mut t = (1..=n).fold(1.0, |p, k| p * x / (2 * k + 1) as f64);
        let mut v = 0.0;
        for k in 1..200 { v += t; t *= -x * x / 2.0 / (k as f64 * (2 * (n + k) + 1) as f64) }
        return done(Expr::real(v));
    }
    let f = call("Plus", vec![call("Times", vec![call("Sin", vec![Expr::sym("x")]), sum(&s0)]), call("Times", vec![call("Cos", vec![Expr::sym("x")]), sum(&c0)])]);
    done(cx.value(&with(&f, &[("x", &a[1])]))?)
}
pub fn spherical_j(cx: &mut Cx, a: &[Expr]) -> R {
    spherical(cx, a, false)
}
pub fn spherical_y(cx: &mut Cx, a: &[Expr]) -> R {
    spherical(cx, a, true)
}
fn choose(n: i64, k: i64) -> Rat {
    (1..=k).fold(Rat::from(1), |p, j| &(&p * &Rat::from(n - k + j)) / &Rat::from(j))
}
fn factorial(n: i64) -> Rat {
    Rat::from((2..=n).fold(Int::from(1), |p, k| p * Int::from(k)))
}
pub fn bernstein(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 200, "degree")?;
    let k = whole(cx, &a[1], 0, n, "number of the polynomial")?;
    let power = |b: Expr, k: i64| if k == 0 { Expr::from(1) } else { call("Power", vec![b, Expr::from(k)]) };
    done(cx.value(&call("Times", vec![Expr::rat(choose(n, k)), power(a[2].clone(), k), power(call("Plus", vec![Expr::from(1), call("Times", vec![Expr::from(-1), a[2].clone()])]), n - k)]))?)
}
pub fn zernike(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 60, "degree")?;
    let m = whole(cx, &a[1], -n, n, "second number")?.abs();
    if (n - m) % 2 == 1 { return done(Expr::from(0)) }
    let t = (0..=(n - m) / 2).map(|k| {
        let c = &(&factorial(n - k) / &(&factorial(k) * &factorial((n + m) / 2 - k))) / &factorial((n - m) / 2 - k);
        let p = n - 2 * k;
        call("Times", vec![Expr::rat(if k % 2 == 0 { c } else { -c }), if p == 0 { Expr::from(1) } else { call("Power", vec![a[2].clone(), Expr::from(p)]) }])
    }).collect();
    done(cx.value(&call("Plus", t))?)
}
/// With the sign (-1)^m that physics uses: Y = Sqrt[(2 l + 1)/(4 Pi) (l - m)!/(l + m)!] P(l, m, cos th) e^(i m ph).
pub fn harmonic(cx: &mut Cx, a: &[Expr]) -> R {
    let l = whole(cx, &a[0], 0, 30, "degree l")?;
    let m = whole(cx, &a[1], -l, l, "order m")?;
    let k = m.abs();
    // The k-th derivative of the Legendre polynomial, power by power
    let t: Vec<Expr> = (0..=l / 2).filter(|j| l - 2 * j >= k).map(|j| {
        let c = &(&choose(l, j) * &choose(2 * l - 2 * j, l)) / &Rat::from(1i64 << l);
        let p = l - 2 * j;
        let c = &c * &(&factorial(p) / &factorial(p - k));
        call("Times", vec![Expr::rat(if j % 2 == 0 { c } else { -c }), if p == k { Expr::from(1) } else { call("Power", vec![call("Cos", vec![a[2].clone()]), Expr::from(p - k)]) }])
    }).collect();
    // For m below 0 the two signs cancel: Y(l, -m) = (-1)^m times the conjugate of Y(l, m)
    let sign = if m > 0 && m % 2 != 0 { -1 } else { 1 };
    let square = &(&Rat::from(2 * l + 1) * &factorial(l - k)) / &(&Rat::from(4) * &factorial(l + k));
    let mut v = vec![Expr::from(sign), call("Sqrt", vec![call("Times", vec![Expr::rat(square), call("Power", vec![Expr::sym("Pi"), Expr::from(-1)])])]), call("Plus", t)];
    if k > 0 { v.push(call("Power", vec![call("Sin", vec![a[2].clone()]), Expr::from(k)])) }
    if m != 0 { v.push(call("Exp", vec![call("Times", vec![Expr::sym("I"), Expr::from(m), a[3].clone()])])) }
    cx.note("The first angle is counted from the pole and the second around the axis; the sign (-1)^m is that of physics");
    done(cx.value(&call("Times", v))?)
}

// ---------- functions with machine numbers ----------
/// Carlson's symmetric integrals, by halving until the three numbers agree.
fn rf(mut x: f64, mut y: f64, mut z: f64) -> f64 {
    loop {
        let a = (x + y + z) / 3.0;
        let (u, v, w) = (1.0 - x / a, 1.0 - y / a, 1.0 - z / a);
        if u.abs().max(v.abs()).max(w.abs()) < 1e-3 {
            let (e, f) = (u * v - w * w, u * v * w);
            return (1.0 - e / 10.0 + f / 14.0 + e * e / 24.0 - 3.0 * e * f / 44.0) / a.sqrt();
        }
        let l = (x * y).sqrt() + (x * z).sqrt() + (y * z).sqrt();
        (x, y, z) = ((x + l) / 4.0, (y + l) / 4.0, (z + l) / 4.0);
    }
}
fn rj(mut x: f64, mut y: f64, mut z: f64, mut p: f64) -> f64 {
    let (mut sum, mut fac) = (0.0, 1.0);
    loop {
        let a = (x + y + z + 2.0 * p) / 5.0;
        let (u, v, w, q) = (1.0 - x / a, 1.0 - y / a, 1.0 - z / a, 1.0 - p / a);
        if u.abs().max(v.abs()).max(w.abs()).max(q.abs()) < 1e-3 {
            let e2 = u * v + u * w + v * w - 3.0 * q * q;
            let e3 = u * v * w + 2.0 * e2 * q + 4.0 * q * q * q;
            let e4 = (2.0 * u * v * w + e2 * q + 3.0 * q * q * q) * q;
            let e5 = u * v * w * q * q;
            return 3.0 * sum + fac * (1.0 - 3.0 * e2 / 14.0 + e3 / 6.0 + 9.0 * e2 * e2 / 88.0 - 3.0 * e4 / 22.0 - 9.0 * e2 * e3 / 52.0 + 3.0 * e5 / 26.0) / (a * a.sqrt());
        }
        let (rx, ry, rz, rp) = (x.sqrt(), y.sqrt(), z.sqrt(), p.sqrt());
        let l = rx * ry + rx * rz + ry * rz;
        let d = (rp + rx) * (rp + ry) * (rp + rz);
        let e = (p - x) * (p - y) * (p - z) / (d * d);
        sum += fac / d * rf(1.0, 1.0 + e, 1.0 + e) * 2.0;
        fac /= 4.0;
        (x, y, z, p) = ((x + l) / 4.0, (y + l) / 4.0, (z + l) / 4.0, (p + l) / 4.0);
    }
}
fn integral(cx: &mut Cx, n: Option<f64>, ph: f64, m: f64) -> R {
    cx.rests_on(Basis::Machine);
    let turns = (ph / PI).round();
    let part = |ph: f64| { let (s, c) = ph.sin_cos(); let (c2, q) = (c * c, 1.0 - m * s * s); s * rf(c2, q, 1.0) + n.map_or(0.0, |n| n / 3.0 * s * s * s * rj(c2, q, 1.0, 1.0 - n * s * s)) };
    if turns != 0.0 && (m >= 1.0 || n.is_some_and(|n| n >= 1.0)) || m * ph.sin().powi(2) >= 1.0 || n.is_some_and(|n| n * ph.sin().powi(2) >= 1.0) { return cx.refuse(No::Undefined, "The integral meets a place where the function has no finite value") }
    let v = part(ph - turns * PI) + if turns == 0.0 { 0.0 } else { 2.0 * turns * part(PI / 2.0) };
    cx.note("The last number is the parameter m, the square of the modulus k. Many books write k");
    if v.is_finite() { done(Expr::real(v)) } else { cx.refuse(No::Undefined, "This has no finite value") }
}
pub fn elliptic_f(cx: &mut Cx, a: &[Expr]) -> R {
    let v = [float(cx, &a[0])?, float(cx, &a[1])?];
    integral(cx, None, v[0], v[1])
}
pub fn elliptic_pi(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, x) = (float(cx, &a[0])?, float(cx, &a[1])?);
    // With two numbers the second one is m, as in the complete integrals K and E
    let (ph, m) = if a[2].is_sym("Automatic") { (PI / 2.0, x) } else { (x, float(cx, &a[2])?) };
    integral(cx, Some(n), ph, m)
}
/// sn, cn, dn by the arithmetic-geometric mean, for 0 <= m <= 1.
fn jacobi(cx: &mut Cx, a: &[Expr], which: usize) -> R {
    let (u, m) = (float(cx, &a[0])?, float(cx, &a[1])?);
    if !(0.0..=1.0).contains(&m) { return cx.refuse(No::Unsupported, "The parameter m, the square of the modulus k, may be from 0 to 1 here") }
    cx.rests_on(Basis::Machine);
    cx.note("The second number is the parameter m, the square of the modulus k. Many books write k");
    let v = if m == 1.0 { [u.tanh(), 1.0 / u.cosh(), 1.0 / u.cosh()] } else {
        let (mut x, mut y, mut c, mut row) = (1.0, (1.0 - m).sqrt(), m.sqrt(), vec![]);
        while c.abs() > 1e-16 && row.len() < 40 { let z = (x + y) / 2.0; let d = (x - y) / 2.0; y = (x * y).sqrt(); x = z; c = d; row.push([x, c]) }
        let mut ph = 2f64.powi(row.len() as i32) * x * u;
        for r in row.iter().rev() { ph = (ph + (r[1] / r[0] * ph.sin()).clamp(-1.0, 1.0).asin()) / 2.0 }
        [ph.sin(), ph.cos(), (1.0 - m * ph.sin().powi(2)).sqrt()]
    };
    done(Expr::real(v[which]))
}
pub fn sn(cx: &mut Cx, a: &[Expr]) -> R {
    jacobi(cx, a, 0)
}
pub fn cn(cx: &mut Cx, a: &[Expr]) -> R {
    jacobi(cx, a, 1)
}
pub fn dn(cx: &mut Cx, a: &[Expr]) -> R {
    jacobi(cx, a, 2)
}

// ---------- where they jump ----------
struct Fun {
    head: &'static str,
    also: &'static str,
    /// What it is, as a formula or in words.
    is: &'static str,
    /// Where the value jumps, in words. Each was tested with mpmath by the two values on both sides.
    cut: &'static str,
    say: &'static str,
}
macro_rules! fun {
    ($h:literal, $also:literal, $is:literal, $cut:literal, $say:literal) => { Fun { head: $h, also: $also, is: $is, cut: $cut, say: $say } };
}
const LEFT: &str = "from minus infinity to 0 on the real line";
const RIGHT: &str = "from 1 to infinity on the real line";
const FUNS: &[Fun] = &[
    fun!("Gamma", "gamma function|gamma", "Integrate[t^(x - 1) Exp[-t], {t, 0, Infinity}]", "", "It continues the factorials: Gamma[n + 1] = n!. It has no jump, but no value at 0, -1, -2 and so on"),
    fun!("LogGamma", "log gamma|log gamma function", "Log[Gamma[x]]", "L", "For numbers below 0 it is not simply the logarithm of Gamma, which would jump more often"),
    fun!("Beta", "beta function|euler beta function", "Gamma[a] Gamma[b]/Gamma[a + b]", "", "It has no value where a or b is 0 or a whole number below 0"),
    fun!("Zeta", "zeta function|riemann zeta function|riemann zeta", "Sum[1/n^x, {n, 1, Infinity}]", "", "The sum holds for x above 1, and the function goes on for all numbers but 1. It has no jump"),
    fun!("Erf", "error function", "2/Sqrt[Pi] Integrate[Exp[-t^2], {t, 0, x}]", "", "It has a value for every complex number and no jump"),
    fun!("Log", "logarithm|natural logarithm|complex logarithm|ln|log", "Integrate[1/t, {t, 1, x}]", "L", "On the cut itself the value is that from above: Log[-1] = I Pi. Across it the value jumps by 2 Pi I"),
    fun!("Sqrt", "square root|complex square root|root", "x^(1/2)", "L", "On the cut itself the value is that from above: Sqrt[-1] = I"),
    fun!("ArcSin", "inverse sine|arcsine|asin", "Integrate[1/Sqrt[1 - t^2], {t, 0, x}]", "from minus infinity to -1 and from 1 to infinity on the real line", "Between the two cuts it is the usual one"),
    fun!("ArcCos", "inverse cosine|arccosine|acos", "Pi/2 - ArcSin[x]", "from minus infinity to -1 and from 1 to infinity on the real line", "Between the two cuts it is the usual one"),
    fun!("ArcTan", "inverse tangent|arctangent|atan", "Integrate[1/(1 + t^2), {t, 0, x}]", "from I upwards and from -I downwards on the imaginary line", "On the real line it has no jump, and at I and -I no value"),
    fun!("ArcSinh", "inverse hyperbolic sine|arsinh|asinh", "Log[x + Sqrt[x^2 + 1]]", "from I upwards and from -I downwards on the imaginary line", "On the real line it has no jump"),
    fun!("ArcCosh", "inverse hyperbolic cosine|arcosh|acosh", "Log[x + Sqrt[x - 1] Sqrt[x + 1]]", "from minus infinity to 1 on the real line", "It is real only from 1 on"),
    fun!("ArcTanh", "inverse hyperbolic tangent|artanh|atanh", "(Log[1 + x] - Log[1 - x])/2", "from minus infinity to -1 and from 1 to infinity on the real line", "At -1 and 1 it has no value"),
    fun!("ProductLog", "lambert w|lambert w function|product log|w function|lambertw", "x == ProductLog[x] Exp[ProductLog[x]]", "from minus infinity to -1/e on the real line", "This is the main branch. Between -1/e and 0 there is a second real one below it"),
    fun!("PolyLog", "polylogarithm|dilogarithm", "Sum[x^k/k^n, {k, 1, Infinity}]", "R", "The sum holds inside the circle with radius 1"),
    fun!("EllipticK", "complete elliptic integral of the first kind", "Integrate[1/Sqrt[1 - m Sin[t]^2], {t, 0, Pi/2}]", "R", "The letter is the parameter m, the square of the modulus k"),
    fun!("EllipticE", "complete elliptic integral of the second kind", "Integrate[Sqrt[1 - m Sin[t]^2], {t, 0, Pi/2}]", "R", "The letter is the parameter m, the square of the modulus k"),
    fun!("BesselJ", "bessel function|bessel function of the first kind", "x^2 y''[x] + x y'[x] + (x^2 - n^2) y[x] == 0", "L", "For a whole number as order there is no jump. It is the solution that stays finite at 0"),
    fun!("BesselY", "bessel function of the second kind|neumann function", "x^2 y''[x] + x y'[x] + (x^2 - n^2) y[x] == 0", "L", "It goes to minus infinity at 0"),
    fun!("BesselK", "modified bessel function of the second kind|macdonald function", "x^2 y''[x] + x y'[x] - (x^2 + n^2) y[x] == 0", "L", "It falls like Exp[-x] for large x"),
    fun!("AiryAi", "airy function", "y''[x] == x y[x]", "", "It has a value for every complex number and no jump. It swings below 0 and falls quickly above"),
    fun!("ExpIntegralEi", "exponential integral", "Integrate[Exp[t]/t, {t, -Infinity, x}]", "L", "On the real line it is real on both sides of 0, where it has no value"),
    fun!("CosIntegral", "cosine integral", "-Integrate[Cos[t]/t, {t, x, Infinity}]", "L", "At 0 it goes to minus infinity"),
    fun!("SinIntegral", "sine integral", "Integrate[Sin[t]/t, {t, 0, x}]", "", "It has a value for every complex number and no jump"),
    fun!("LogIntegral", "logarithmic integral", "Integrate[1/Log[t], {t, 0, x}]", "from minus infinity to 1 on the real line", "It is close to the number of primes up to x. At 1 it has no value"),
    fun!("Hypergeometric2F1", "hypergeometric function|gauss hypergeometric function", "1 + a b/c x + a (a + 1) b (b + 1)/(c (c + 1)) x^2/2 + rest", "R", "Without a jump if a or b is 0 or a whole number below 0, for then it is a polynomial"),
];
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| FUNS.iter().any(|f| f.head == t))
}
pub fn read_name(t: &str) -> Option<Expr> {
    let t = plain(t);
    FUNS.iter().find(|f| f.head.to_lowercase() == t || f.also.split('|').any(|x| x == t)).map(|f| s(f.head))
}
fn of(e: &Expr) -> &'static Fun {
    FUNS.iter().find(|f| e.as_str() == Some(f.head)).unwrap_or(&FUNS[0])
}
fn cut(f: &Fun) -> &'static str {
    match f.cut { "L" => LEFT, "R" => RIGHT, "" => "none", c => c }
}
pub fn cuts(cx: &mut Cx, a: &[Expr]) -> R {
    let f = of(&a[0]);
    cx.note(f.say);
    done(s(cut(f)))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let f = of(&a[0]);
    cx.note(f.say);
    let what = if f.is.ends_with("+ rest") { s("1 + a b/c x + a (a + 1) b (b + 1)/(c (c + 1)) x^2/2 + ...") } else { call("HoldForm", vec![read(f.is)]) };
    done(list(vec![rule("name", s(f.head)), rule(if f.is.contains("==") { "equation" } else { "definition" }, what), rule("branch cut", s(cut(f)))]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formulas_can_be_read() {
        for f in FUNS { read(f.is); assert_eq!(read_name(f.head), Some(s(f.head))); }
    }
}
