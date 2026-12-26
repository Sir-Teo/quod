//! Digital filters by the bilinear way: the poles of a model filter are moved to the wanted edge and carried over from
//! smooth time to samples. The result is a row of small filters of the second order, which stay exact where one long
//! formula would lose its figures.
use crate::fourier::C;
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use std::f64::consts::PI;

type Section = [f64; 6];
const ONE: C = C(1.0, 0.0);

/// Poles with their zero, for the edge 1: those above the axis for a pair, and for an odd order the single real one.
fn model(kind: &str, n: usize, ripple: f64, down: f64) -> Vec<(C, Option<f64>)> {
    let grow = |db: f64| (10f64.powf(0.1 * db) - 1.0).sqrt();
    (0..n.div_ceil(2)).map(|k| {
        let m = (n - 1 - 2 * k) as f64;
        let a = PI * m / (2 * n) as f64;
        // The middle pole lies on the axis itself
        let on = |c: C| if m == 0.0 { C(c.0, 0.0) } else { c };
        match kind {
            "chebyshev" => { let mu = (1.0 / grow(ripple)).asinh() / n as f64; (on(C(-mu.sinh() * a.cos(), mu.cosh() * a.sin())), None) }
            "chebyshev 2" => { let mu = grow(down).asinh() / n as f64; let p = on(C(-mu.sinh() * a.cos(), -mu.cosh() * a.sin())).inv(); (p, (m != 0.0).then(|| 1.0 / a.sin())) }
            _ => (on(C(-a.cos(), a.sin())), None),
        }
    }).collect()
}
/// A quadratic s^2 + b s + c or a line s + c, carried over by s = (z - 1)/(z + 1), in powers of 1/z.
fn carry(q: [f64; 3]) -> [f64; 3] {
    let [a, b, c] = q;
    if a == 0.0 { [b + c, c - b, 0.0] } else { [a + b + c, 2.0 * (c - a), a - b + c] }
}
fn sections(ty: &str, kind: &str, n: usize, edge: [f64; 2], ripple: f64, down: f64) -> Vec<Section> {
    let (w, bw) = ((edge[0] * edge[1]).sqrt(), edge[1] - edge[0]);
    let mut out: Vec<([f64; 3], [f64; 3])> = vec![];
    let pair = |r: C| [1.0, -2.0 * r.0, r.0 * r.0 + r.1 * r.1];
    for (p, z) in model(kind, n, ripple, down) {
        let single = p.1 == 0.0;
        match ty {
            "low pass" | "high pass" => {
                let low = ty == "low pass";
                let r = if low { p * edge[0] } else { p.inv() * edge[0] };
                let under = if single { [0.0, 1.0, -r.0] } else { pair(r) };
                let over = match z { Some(z) => [1.0, 0.0, if low { edge[0] * z } else { edge[0] / z }.powi(2)], None if low => [0.0, 0.0, 1.0], None if single => [0.0, 1.0, 0.0], None => [1.0, 0.0, 0.0] };
                // A pair of poles whose zeros lie at infinity: 1/(s^2 + ..), which `carry` must take as a quadratic
                let over = if single || over[0] != 0.0 { carry(over) } else { [1.0, 2.0, 1.0] };
                out.push((over, carry(under)));
            }
            _ => {
                let stop = ty == "band stop";
                let b = if stop { p.inv() * bw } else { p * bw };
                if single {
                    out.push((if stop { carry([1.0, 0.0, w * w]) } else { [1.0, 0.0, -1.0] }, carry([1.0, -b.0, w * w])));
                    continue;
                }
                // s^2 - b s + w^2 = 0 has two answers, each with its mirror image among those of the other pole
                let d = (b * b - C(4.0 * w * w, 0.0)).root();
                let r = [(b + d) * 0.5, (b - d) * 0.5];
                let zeros = z.map(|z| { let g = if stop { -bw / z } else { bw * z }; let h = (g * g + 4.0 * w * w).sqrt(); [0.5 * (g + h), 0.5 * (h - g)] });
                // Each zero belongs to one of them: the faster to the faster pole
                let first = r[0].1.abs() >= r[1].1.abs();
                for (k, r) in r.into_iter().enumerate() {
                    let over = match zeros { Some(z) => { let z = z[usize::from((k == 0) != first)]; carry([1.0, 0.0, z * z]) } None if stop => carry([1.0, 0.0, w * w]), None => [1.0, 0.0, -1.0] };
                    out.push((over, carry(pair(r))));
                }
            }
        }
    }
    // Each part passes the reference unchanged: standstill, the fastest wave, or the middle of the band
    let at = match ty { "high pass" => C(-1.0, 0.0), "band pass" => { let a = -2.0 * w.atan(); C::turn(a) } _ => ONE };
    let total = if kind == "chebyshev" && n % 2 == 0 { 10f64.powf(-ripple / 20.0) } else { 1.0 };
    let value = |q: &[f64; 3]| (C(q[0], 0.0) + at * q[1] + at * at * q[2]).abs();
    let mut out: Vec<Section> = out.iter().map(|(b, a)| { let g = value(a) / value(b) / a[0]; [b[0] * g, b[1] * g, b[2] * g, 1.0, a[1] / a[0], a[2] / a[0]] }).collect();
    // The part with the sharpest peak comes last, where the others have taken the most away
    out.sort_by(|a, b| a[5].abs().total_cmp(&b[5].abs()));
    if let Some(f) = out.first_mut() { for b in &mut f[..3] { *b *= total } }
    out
}
fn answer(s: &[Section], turn: f64) -> C {
    let z = C::turn(-turn);
    s.iter().fold(ONE, |h, q| h * (C(q[0], 0.0) + z * q[1] + z * z * q[2]) * (C(q[3], 0.0) + z * q[4] + z * z * q[5]).inv())
}
fn decibel(x: f64) -> f64 {
    20.0 * x.max(1e-300).log10()
}
fn name(kind: &str) -> &'static str {
    match kind { "chebyshev" => "Chebyshev", "chebyshev 2" => "Chebyshev II", _ => "Butterworth" }
}
fn system(ty: &str, kind: &str, n: usize, edge: &Expr, rate: f64, s: &[Section]) -> Expr {
    let says = format!("A digital {} {ty} filter of order {n} {} {} for {} values per second", name(kind), if edge.is_list() { "from" } else { "at" }, said_edges(edge), figure(rate));
    let parts = Expr::list(s.iter().map(|q| Expr::list(q.iter().map(|x| real(*x)).collect())).collect());
    Expr::call("LinearSystem", vec![Expr::list(vec![crate::read::s("sections"), parts]), Expr::list(vec![rule("variable", crate::read::s("z")), rule("rate", real(rate)), rule("Says", crate::read::s(says))])])
}
fn options(cx: &mut Cx, a: &[Expr]) -> R<(f64, f64)> {
    let (r, d) = (num(&a[0]).unwrap_or(0.0), num(&a[1]).unwrap_or(0.0));
    if !(r > 0.0 && r <= 20.0) { return cx.refuse(No::Input, "The ripple is a loss of more than 0 and up to 20 dB, often 0.5, 1 or 3") }
    if !(d > r && d <= 200.0) { return cx.refuse(No::Input, "The attenuation is the loss in the part that is blocked, in dB: more than the ripple, up to 200, often 40 or 60") }
    Ok((r, d))
}
fn sampled(cx: &mut Cx, e: &Expr) -> R<f64> {
    match per_second(e).filter(|r| *r != 0.0) {
        Some(r) if r > 0.0 => Ok(r),
        Some(_) => cx.refuse(No::Input, "The sampling rate is above 0: so many values in a second"),
        None => cx.refuse(No::Input, "A digital filter depends on how many values there are in a second. Say it as well, such as: low pass filter 1 kHz sampled at 8 kHz"),
    }
}
fn fits(cx: &mut Cx, f: f64, rate: f64) -> R<f64> {
    if f < 0.5 * rate { Ok((PI * f / rate).tan()) } else { cx.refuse(No::Undefined, say!("{f} is not below {h}, half the sampling rate. Values taken {rate} times in a second cannot show waves that fast", f = said_hertz(f), h = said_hertz(0.5 * rate), rate = figure(rate))) }
}
const HOW: &str = "Made by the bilinear way, with the edges moved so that they are right after it. The parts follow each other: y(n) = b0 x(n) + b1 x(n-1) + b2 x(n-2) - a1 y(n-1) - a2 y(n-2)";
/// Builds the filter and tries it: at its edges it must have the loss that its kind promises.
fn build(cx: &mut Cx, ty: &str, kind: &str, n: usize, hz: &[f64], rate: f64, (ripple, down): (f64, f64)) -> R<Vec<Section>> {
    let mut e = vec![];
    for f in hz { e.push(fits(cx, *f, rate)?) }
    cx.spend(3000 * n as u64)?;
    let s = sections(ty, kind, n, [e[0], *e.last().unwrap_or(&e[0])], ripple, down);
    let loss = match kind { "chebyshev" => ripple, "chebyshev 2" => down, _ => 10.0 * 2f64.log10() };
    let good = s.iter().flatten().all(|x| x.is_finite()) && s.iter().all(|q| q[5].abs() < 1.0 && q[4].abs() < 1.0 + q[5]) && hz.iter().all(|f| (decibel(answer(&s, 2.0 * PI * f / rate).abs()) + loss).abs() < 1e-3);
    if !good { return cx.refuse(No::Unsupported, "This filter is too narrow or of too high an order for machine numbers: the edges did not come out right. A lower order or a lower sampling rate helps") }
    cx.rests_on(Basis::Machine);
    cx.note(HOW);
    Ok(s)
}
pub fn design(cx: &mut Cx, a: &[Expr]) -> R {
    let (ty, kind) = (a[0].as_str().unwrap_or(""), a[4].as_str().unwrap_or("butterworth"));
    let rate = sampled(cx, &a[2])?;
    let band = ty.starts_with("band");
    let hz: Vec<f64> = if a[1].is_list() { a[1].args().iter().filter_map(per_second).collect() } else { per_second(&a[1]).into_iter().collect() };
    let mut edge = a[1].clone();
    // One frequency that shall go: a narrow band about it
    let hz = if ty == "band stop" && hz.len() == 1 {
        let (f, q) = (hz[0], 30.0f64);
        let lo = f * ((1.0 + 0.25 / (q * q)).sqrt() - 0.5 / q);
        cx.note(say!("Only one frequency was given, so a band of a thirtieth of it is taken out around it"));
        edge = Expr::list(vec![hertz(lo), hertz(lo + f / q)]);
        vec![lo, lo + f / q]
    } else { hz };
    if band != (hz.len() == 2) { return if band { cx.refuse(No::Input, say!("A {ty} filter has two edges, such as 300 Hz to 3 kHz", ty = ty.to_string())) } else { cx.refuse(No::Input, say!("A {ty} filter has one edge. Two make a band pass or a band stop filter", ty = ty.to_string())) } }
    let Some(n) = a[3].as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| (1..=20).contains(n)) else { return cx.refuse(No::Input, "The order is a whole number from 1 to 20. Usual are 2 to 8") };
    let o = options(cx, &a[5..7])?;
    let s = build(cx, ty, kind, n, &hz, rate, o)?;
    match kind {
        "chebyshev" => cx.note(say!("The part that passes goes up and down by up to {r} dB; at the edge the loss is {r} dB", r = figure(o.0))),
        "chebyshev 2" => cx.note(say!("The edge is where the loss has reached {d} dB; from there on it stays at least so large", d = figure(o.1))),
        _ => cx.note("At the edge the loss is 3 dB, which leaves 70.7% of the height"),
    }
    if band { cx.note(say!("Order {n} counts for each side, so the filter has {m} poles", n = n as i64, m = 2 * n as i64)) }
    Ok(Out::Done(system(ty, kind, n, &edge, rate, &s)))
}
/// The smallest order that keeps the one part and blocks the other.
pub fn demand(cx: &mut Cx, a: &[Expr]) -> R {
    let (ty, kind) = (a[0].as_str().unwrap_or(""), a[4].as_str().unwrap_or("butterworth"));
    if ty.starts_with("band") { return cx.refuse(No::Unsupported, "The smallest order is found for low pass and high pass filters. For a band give the order to FilterDesign") }
    let rate = sampled(cx, &a[3])?;
    let (Some(p), Some(q)) = (per_second(&a[1]), per_second(&a[2])) else { return cx.refuse(No::Input, "A low pass or high pass filter has one edge for what passes and one for what is blocked, such as 1 kHz and 2 kHz") };
    let low = ty == "low pass";
    if p <= 0.0 || q <= 0.0 || (p < q) != low || p == q { return cx.refuse(No::Input, if low { "A low pass filter keeps what is slower, so the edge of what passes is below the edge of what is blocked" } else { "A high pass filter keeps what is faster, so the edge of what passes is above the edge of what is blocked" }) }
    let (r, d) = options(cx, &a[5..7])?;
    let (wp, wq) = (fits(cx, p, rate)?, fits(cx, q, rate)?);
    let k = if low { wq / wp } else { wp / wq };
    let g = |db: f64| (10f64.powf(0.1 * db) - 1.0).sqrt();
    let exact = if kind == "butterworth" { (g(d) / g(r)).ln() / k.ln() } else { (g(d) / g(r)).acosh() / k.acosh() };
    let n = (exact - 1e-9).ceil().max(1.0);
    if n > 20.0 { return cx.refuse(No::Unsupported, say!("This needs order {n}, and at most 20 is made here. More room between the two edges, or less attenuation, lowers it", n = n as i64)) }
    let n = n as usize;
    // Butterworth gets the loss of the ripple exactly at the edge of what passes; the rest is a reserve for the other part
    let edge = match kind { "chebyshev" => p, "chebyshev 2" => q, _ => { let m = g(r).powf(1.0 / n as f64); (if low { wp / m } else { wp * m }).atan() * rate / PI } };
    let s = build(cx, ty, kind, n, &[edge], rate, (r, d))?;
    let at = |f: f64| -decibel(answer(&s, 2.0 * PI * f / rate).abs());
    let (lp, lq) = (at(p), at(q));
    // Seen at many places, not only at the edges
    cx.spend(200_000)?;
    let ok = (0..=2000).map(|j| 0.5 * rate * j as f64 / 2000.0).chain([p, q]).all(|f| { let keep = if low { f <= p } else { f >= p }; let block = if low { f >= q } else { f <= q }; let l = at(f); (!keep || l <= r + 1e-6) && (!block || l >= d - 1e-6) });
    if !ok { return cx.refuse(No::Unsupported, "The filter that was made does not keep to the demand everywhere, so it is not shown") }
    cx.note(say!("Order {n} is the smallest of this kind that loses at most {r} dB up to {p} and at least {d} dB from {q} on. It loses {lp} dB and {lq} dB there; this was tried at 2,000 frequencies", n = n as i64, r = figure(r), d = figure(d), p = said_hertz(p), q = said_hertz(q), lp = figure(lp), lq = figure(lq)));
    Ok(Out::Done(system(ty, kind, n, &hertz(edge), rate, &s)))
}

// ---------- what a filter does ----------
fn open_filter(e: &Expr) -> Option<(Vec<Section>, f64)> {
    let [f, about] = e.args_of("LinearSystem")? else { return None };
    if f.at(0)?.as_str() != Some("sections") { return None }
    let rows = f.at(1)?;
    let s: Option<Vec<Section>> = (0..rows.len()).map(|k| { let r = rows.at(k)?; let v: Vec<f64> = (0..r.len()).filter_map(|j| num(&r.at(j)?)).collect(); v.try_into().ok() }).collect();
    let s = s.filter(|s| !s.is_empty() && s.iter().all(|q: &Section| q[3] != 0.0))?;
    Some((s, quod_area::forms::said(about, "rate").and_then(num).filter(|r| *r > 0.0)?))
}
fn wanted(cx: &mut Cx, e: &Expr) -> R<(Vec<Section>, f64)> {
    match open_filter(e) { Some(f) => Ok(f), None => cx.refuse(No::Input, "This is no digital filter made of sections, as FilterDesign gives it") }
}
/// The values one after the other through every part, from rest.
fn run(s: &[Section], v: &mut [f64]) {
    for q in s {
        let (mut p, mut r) = (0.0, 0.0);
        for x in v.iter_mut() { let u = *x; let y = (q[0] * u + p) / q[3]; p = q[1] * u - q[4] * y + r; r = q[2] * u - q[5] * y; *x = y; }
    }
}
pub fn apply(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut v, own) = open(cx, &a[0])?;
    let (s, rate) = wanted(cx, &a[1])?;
    if own.is_some_and(|o| (o - rate).abs() > 1e-6 * rate) { return cx.refuse(No::Input, say!("The filter was made for {rate} values per second, and this series has {own}", rate = figure(rate), own = figure(own.unwrap_or(0.0)))) }
    cx.spend((20 * v.len() * s.len()) as u64)?;
    run(&s, &mut v);
    clean(&mut v);
    cx.rests_on(Basis::Machine);
    cx.note("The filter starts from rest, as if all values before the first one were 0. So the beginning is not to be trusted, and what comes out is a little late");
    Ok(Out::Done(same(&a[0], v)))
}
pub fn response(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, rate) = wanted(cx, &a[0])?;
    let Some(f) = per_second(&a[1]).filter(|f| *f >= 0.0) else { return cx.refuse(No::Input, "Give a frequency, such as 50 Hz") };
    if f > 0.5 * rate { return cx.refuse(No::Undefined, say!("{f} is above {h}, half the sampling rate", f = said_hertz(f), h = said_hertz(0.5 * rate))) }
    let h = answer(&s, 2.0 * PI * f / rate);
    let (m, db) = (h.abs(), decibel(h.abs()));
    cx.rests_on(Basis::Machine);
    let says = if m < 1e-12 { format!("Nothing of {} comes through", said_hertz(f)) } else { format!("{} comes through with {}% of its height, {} dB", said_hertz(f), figure(100.0 * m), figure(db)) };
    let rows = vec![rule("Says", crate::read::s(says)), rule("height that is left", real(m)), rule("in dB", if m < 1e-12 { Expr::call("DirectedInfinity", vec![Expr::from(-1)]) } else { real(db) }), rule("shift in degrees", real(h.1.atan2(h.0).to_degrees()))];
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call("FilterResponse", a.to_vec())]), Expr::list(rows)])))
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, _) = wanted(cx, &a[0])?;
    let head = Expr::list(["b0", "b1", "b2", "a0", "a1", "a2"].map(Expr::str).to_vec());
    cx.note(HOW);
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list([head].into_iter().chain(s.iter().map(|q| Expr::list(q.iter().map(|x| Expr::str(if x.fract() == 0.0 { x.to_string() } else if x.abs() < 1e-3 { format!("{x:.9e}") } else { format!("{x:.12}") })).collect()))).collect())])))
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, rate) = wanted(cx, &a[0])?;
    let n = cx.fine(600);
    cx.spend((60 * n * s.len()) as u64)?;
    let h = 0.5 * rate;
    // kHz on the axis where Hz would need many figures
    let (unit, scale) = if h >= 5000.0 { ("kHz", 1e-3) } else { ("Hz", 1.0) };
    let at = |f: f64| decibel(answer(&s, 2.0 * PI * f / rate).abs()).max(-100.0);
    let v: Vec<[f64; 2]> = (0..=n).map(|k| h * k as f64 / n as f64).map(|f| [f * scale, at(f)]).collect();
    let p = Picture::new([0.0, h * scale], [-100.0, 6.0]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)).line([[0.0, -3.0103], [h * scale, -3.0103]], "faint", 1.0).line(v, "series1", 2.0);
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(p.say(say!("How much of each frequency comes through, in dB, from 0 to {h}. The axis is in {unit}. 0 dB is unchanged, -20 dB a tenth of the height; the faint line is at -3 dB", h = said_hertz(h), unit)).done()))
}
/// b(1) x(n) + b(2) x(n-1) + ... - a(2) y(n-1) - ..., all divided by a(1); fractions stay fractions.
pub fn recurrence(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (a[0].at(0), a[0].at(1));
    let (Some(under), Some(over)) = (p, q) else { return Ok(Out::Same) };
    let n = a[1].len();
    let get = |l: &Expr| (0..l.len()).filter_map(|k| l.at(k)).collect::<Vec<_>>();
    let (u, o) = (get(&under), get(&over));
    if num(&u[0]) == Some(0.0) { return cx.refuse(No::Undefined, "The first number of the first list divides everything, so it must not be 0") }
    if !a[1].is_list() { return cx.refuse(No::Input, "Give the values as a list") }
    let x = get(&a[1]);
    cx.spend((60 * n * (u.len() + o.len())) as u64)?;
    let rats = |v: &[Expr]| v.iter().map(Expr::as_rat).collect::<Option<Vec<_>>>();
    // Fractions grow with every step, so a long list goes by machine numbers
    if let (Some(u), Some(o), Some(x), true) = (rats(&u), rats(&o), rats(&x), n <= 200) {
        let mut y: Vec<quod_num::Rat> = vec![];
        for k in 0..n {
            let mut s = quod_num::Rat::zero();
            for (j, b) in o.iter().enumerate().take(k + 1) { s = &s + &(b * &x[k - j]) }
            for (j, a) in u.iter().enumerate().take(k + 1).skip(1) { s = &s - &(a * &y[k - j]) }
            y.push(&s / &u[0]);
        }
        return Ok(Out::Done(Expr::list(y.into_iter().map(Expr::rat).collect())));
    }
    let f = |v: &[Expr]| v.iter().map(|x| num(x).unwrap_or(0.0)).collect::<Vec<f64>>();
    let (u, o, x) = (f(&u), f(&o), f(&x));
    let mut y: Vec<f64> = vec![];
    for k in 0..n {
        let s: f64 = o.iter().enumerate().take(k + 1).map(|(j, b)| b * x[k - j]).sum();
        let t: f64 = u.iter().enumerate().take(k + 1).skip(1).map(|(j, a)| a * y[k - j]).sum();
        y.push((s - t) / u[0]);
    }
    clean(&mut y);
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::reals(y)))
}

// ---------- sampling ----------
fn above(cx: &mut Cx, e: &Expr, what: &str) -> R<f64> {
    match per_second(e).filter(|f| *f > 0.0 && f.is_finite()) { Some(f) => Ok(f), None => cx.refuse(No::Input, say!("{what} is a frequency above 0, such as 1 kHz", what = what.to_string())) }
}
/// How far apart the frequencies of an FFT lie.
pub fn resolution(cx: &mut Cx, a: &[Expr]) -> R {
    above(cx, &a[0], "The sampling rate")?;
    let Some(n) = a[1].as_i64().filter(|n| *n > 0) else { return cx.refuse(No::Input, "An FFT has a whole number of points, such as 1024") };
    let rate = if a[0].args_of("Quantity").is_some() { a[0].clone() } else { Expr::call("Quantity", vec![a[0].clone(), s("Hz")]) };
    let v = cx.value(&Expr::call("UnitConvert", vec![Expr::call("Times", vec![Expr::frac(1, n), rate]), s("Hz")]))?;
    cx.note("This is the sampling rate divided by the number of values. Zeros added at the end draw the curve more finely and tell no closer frequencies apart, and a window widens every peak");
    Ok(Out::Done(v))
}
/// The power of a full sine is (2^n q)^2/8 and that of an even rounding error q^2/12, so their quotient is 1.5 4^n.
pub fn converter(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| (1..=64).contains(n)) else { return cx.refuse(No::Input, "A converter has 1 to 64 bits here") };
    let step = 20.0 * 2f64.log10() * n as f64;
    let sine = step + 10.0 * 1.5f64.log10();
    cx.rests_on(Basis::Machine);
    cx.note("Data sheets round this to 6.02 n + 1.76 dB. A real converter has more noise than its rounding alone; its effective number of bits says how much");
    let says = format!("{n} bits give {} steps. The largest value is {} dB above one step, and a full sine {} dB above the noise of the rounding", 1u128 << n, figure(step), figure(sine));
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call("ConverterRange", a.to_vec())]), Expr::list(vec![rule("Says", s(says)), rule("largest value to one step in dB", real(step)), rule("full sine to noise in dB", real(sine))])])))
}
/// In the unit of the rate itself, so that 44.1 kHz gives 22.05 kHz.
pub fn nyquist(cx: &mut Cx, a: &[Expr]) -> R {
    above(cx, &a[0], "The sampling rate")?;
    let (v, u) = match a[0].args_of("Quantity") { Some([v, u]) => (v.clone(), u.clone()), _ => (a[0].clone(), s("Hz")) };
    let v = cx.value(&Expr::call("Times", vec![Expr::frac(1, 2), v]))?;
    cx.note("Waves at this frequency or above it are not seen at their right place. They have to be filtered out before the values are taken");
    Ok(Out::Done(Expr::call("Quantity", vec![v, u])))
}
pub fn alias(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, r) = (above(cx, &a[0], "The tone")?, above(cx, &a[1], "The sampling rate")?);
    let k = (f / r).round();
    let seen = (f - k * r).abs();
    let seen = if seen < 1e-9 * r { 0.0 } else { seen };
    cx.note("The seen frequency is the distance to the nearest whole multiple of the sampling rate");
    let says = if seen == 0.0 { format!("Sampled at {}, a wave of {} looks like a constant value, because every sample hits the same place of the wave", said_hertz(r), said_hertz(f)) }
        else if (seen - f).abs() < 1e-9 * f { if (f - 0.5 * r).abs() < 1e-9 * r { format!("{} is exactly half the sampling rate: it is seen at its place, but its height cannot be trusted", said_hertz(f)) } else { format!("{} is seen at its right place, since it is below half of {}", said_hertz(f), said_hertz(r)) } }
        else { format!("Sampled at {}, a wave of {} looks like one of {}", said_hertz(r), said_hertz(f), said_hertz(seen)) };
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call("AliasFrequency", a.to_vec())]), Expr::list(vec![rule("Says", s(says)), rule("Seen", hertz(seen)), rule("half the sampling rate", hertz(0.5 * r)), rule("needed rate, more than", hertz(2.0 * f))])])))
}
pub fn alias_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, r) = (above(cx, &a[0], "The tone")?, above(cx, &a[1], "The sampling rate")?);
    let seen = f - (f / r).round() * r;
    let slow = seen.abs().max(f.min(r) / 12.0);
    let end = (2.0 / slow).min(40.0 / f.max(r)).max(4.0 / r);
    if f * end > 400.0 { return cx.refuse(No::Unsupported, "The wave is so much faster than the samples that a picture would show only a grey area") }
    let n = cx.fine(2400);
    cx.spend(100 * n as u64)?;
    let wave = |g: f64| move |k: usize| { let t = end * k as f64 / n as f64; [t, (2.0 * PI * g * t).cos()] };
    let mut p = Picture::new([0.0, end], [-1.15, 1.15]).option("stretch", Expr::bool(true)).line([[0.0, 0.0], [end, 0.0]], "faint", 1.0).line((0..=n).map(wave(f)), "series1", 1.2).line((0..=n).map(wave(seen)), "series2", 2.4);
    for k in 0..=(end * r + 1e-9) as usize { let t = k as f64 / r; p = p.disc([t, (2.0 * PI * f * t).cos()], 0.007 * end, "ink"); }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(p.say(say!("A wave of {f} as a thin line, and the slower one of {seen} that goes through the same samples as a thick line. The samples alone cannot tell them apart", f = said_hertz(f), seen = said_hertz(seen.abs()))).done()))
}
/// Every n-th value, or n - 1 zeros between two values.
pub fn thin(cx: &mut Cx, a: &[Expr], wide: bool) -> R {
    let Some(k) = a[1].as_i64().and_then(|k| usize::try_from(k).ok()).filter(|k| (1..=100_000).contains(k)) else { return cx.refuse(No::Input, "Give a whole number from 1 on") };
    if !a[0].is_list() { return cx.refuse(No::Input, "Give the values as a list") }
    let n = a[0].len();
    let size = if wide { n.checked_mul(k).filter(|s| *s <= 5_000_000) } else { Some(n) };
    let Some(size) = size else { return cx.refuse(No::Unsupported, "The result would have more than 5,000,000 values") };
    cx.spend(10 * size as u64)?;
    let _room = cx.room(16 * size as u64)?;
    let get = |j: usize| a[0].at(j).unwrap_or(Expr::from(0));
    if !wide && k > 1 { cx.note("Waves faster than half the new rate turn up at wrong places. A low pass filter before this keeps them out") }
    Ok(Out::Done(Expr::list(if wide { (0..size).map(|j| if j % k == 0 { get(j / k) } else { Expr::from(0) }).collect() } else { (0..n).step_by(k).map(get).collect() })))
}
#[cfg(test)]
mod tests {
    use super::*;
    /// SciPy 1.18.1, sosfreqz of butter, cheby1 and cheby2 with 1 dB, 40 dB and 8000 values per second: dB and degrees at
    /// 900, 1100, 1500 and 2500 Hz.
    const SCIPY: &[(&str, &str, usize, [f64; 2], [f64; 4], [f64; 4])] = &[
        ("low pass", "butterworth", 4, [1000.0, 1000.0], [-1.44875, -5.25601, -16.70716, -44.63080], [-155.96795, 157.72553, 99.35876, 41.89901]),
        ("high pass", "butterworth", 3, [1000.0, 1000.0], [-4.77606, -1.83596, -0.23974, -0.00195], [151.37845, 119.83485, 76.99051, 32.15537]),
        ("band pass", "butterworth", 4, [300.0, 3400.0], [-0.00005, -0.00000, -0.00000, -0.00021], [36.08314, 22.57906, 2.57657, -43.70574]),
        ("band pass", "butterworth", 3, [900.0, 1200.0], [-3.01030, -0.01281, -26.38273, -59.34213], [135.00000, -44.60273, 132.69705, 101.77300]),
        ("band stop", "butterworth", 2, [900.0, 1200.0], [-3.01030, -16.95277, -0.07513, -0.00048], [-90.00000, 147.97743, 30.63589, 8.33897]),
        ("low pass", "chebyshev", 5, [1000.0, 1000.0], [-0.53262, -9.19908, -34.03569, -73.14581], [117.65704, -4.13960, -50.51182, -74.71749]),
        ("high pass", "chebyshev", 4, [1000.0, 1000.0], [-6.44321, -0.06673, -0.81503, -0.20693], [-86.44895, -174.46273, 120.12636, 47.45021]),
        ("band pass", "chebyshev", 4, [900.0, 1200.0], [-1.00000, -0.00032, -46.14846, -91.22466], [-130.30656, -69.10755, 20.91813, 5.62085]),
        ("band stop", "chebyshev", 3, [900.0, 1200.0], [-1.00000, -30.48435, -0.82407, -0.10227], [-154.37468, -112.91823, 48.10282, 14.67368]),
        ("low pass", "chebyshev 2", 5, [1000.0, 1000.0], [-24.66469, -43.80367, -53.96973, -40.12410], [59.75063, -154.20926, 167.87696, -55.79181]),
        ("high pass", "chebyshev 2", 4, [1000.0, 1000.0], [-50.11659, -29.46378, -9.76476, -0.02727], [108.98801, -90.53470, -142.29444, 77.65207]),
        ("band pass", "chebyshev 2", 3, [900.0, 1200.0], [-40.00000, -5.20857, -40.93129, -50.36056], [-129.38764, -150.85125, -75.92111, -86.03534]),
        ("band stop", "chebyshev 2", 4, [900.0, 1200.0], [-40.00000, -75.46168, -0.26471, -0.00001], [80.44079, -29.47613, 108.93123, 27.05398]),
    ];
    #[test]
    fn filters_answer_like_those_of_scipy() {
        for (ty, kind, n, edge, db, deg) in SCIPY {
            let s = sections(ty, kind, *n, edge.map(|f| (PI * f / 8000.0).tan()), 1.0, 40.0);
            for (k, f) in [900.0, 1100.0, 1500.0, 2500.0].into_iter().enumerate() {
                let h = answer(&s, 2.0 * PI * f / 8000.0);
                let turn = (h.1.atan2(h.0).to_degrees() - deg[k] + 540.0).rem_euclid(360.0) - 180.0;
                assert!((decibel(h.abs()) - db[k]).abs() < 2e-5 && turn.abs() < 2e-5, "{ty} {kind} {n} at {f}: {} dB, {turn} degrees off", decibel(h.abs()));
            }
        }
    }
}
