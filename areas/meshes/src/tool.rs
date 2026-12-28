//! What the files of this area share: numbers with units in and out, words cut out of a question, and the picture of a field.
use crate::mesh::{Mesh, P};
use quod_area::draw::Picture;
use quod_area::pixels::{base64, Pixels};
use quod_area::unit::{self, quantity};
use quod_area::{Out, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn text(t: &str) -> Expr {
    Expr::str(t)
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![text(name), v])
}
pub fn of(n: Rat, u: &str) -> Expr {
    if u.is_empty() { Expr::rat(n) } else { quantity(Expr::rat(n), u) }
}
/// A machine number to so many figures.
pub fn near(x: f64, n: i32) -> Rat {
    let Some(r) = Rat::from_f64(x).filter(|r| !r.is_zero()) else { return Rat::zero() };
    let ten = Rat::from(10).pow((n - 1 - x.abs().log10().floor() as i32) as i64);
    let v = &Rat::from((&(&r.abs() * &ten) + &Rat::frac(1, 2)).floor()) * &ten.recip();
    if r.is_neg() { -&v } else { v }
}
/// With as many figures as an error of this size leaves, and one more; at most six.
pub fn sure(x: f64, off: f64) -> Rat {
    if x.abs() <= off * 0.1 { return Rat::zero() }
    near(x, (x.abs().log10().floor() - off.max(1e-300).log10().floor() + 2.0).clamp(1.0, 6.0) as i32)
}
/// How much of a unit in base units; a temperature is counted from its own zero, so only its step is here.
pub fn factor(u: &str) -> f64 {
    unit::unit(u).map_or(1.0, |u| u.factor.to_f64())
}
/// A quantity in base units. Not for temperatures.
pub fn si(e: &Expr) -> Option<f64> {
    let u = unit::of(e).filter(|u| u.zero.is_zero())?;
    let v = &e.args_of("Quantity")?[0];
    Some(v.as_rat().map(|r| r.to_f64()).or_else(|| v.as_real())? * u.factor.to_f64())
}
pub fn is(e: &Expr, like: &str) -> bool {
    si(e).is_some() && unit::of(e).map(|u| u.dim) == unit::unit(like).map(|u| u.dim)
}
pub fn over(e: &Expr, like: &str) -> bool {
    is(e, like) && si(e).is_some_and(|x| x > 0.0)
}
pub fn number(e: &Expr) -> Option<f64> {
    e.as_rat().map(|r| r.to_f64()).or_else(|| e.as_real()).filter(|x| x.is_finite())
}
pub const DEGREES: &[&str] = &["degC", "degF", "K"];
/// The number and the unit of a temperature.
pub fn warmth(e: &Expr) -> Option<(f64, &'static str)> {
    let [v, u] = e.args_of("Quantity")? else { return None };
    Some((number(v)?, DEGREES.iter().find(|d| Some(**d) == u.as_str())?))
}
pub fn show(e: &Expr) -> String {
    match e.args_of("Quantity") {
        Some([v, u]) => format!("{} {}", show(v), u.as_str().unwrap_or("").replace("deg", "\u{b0}").replace("^2", "\u{b2}").replace("^4", "\u{2074}").replace('*', " ")),
        _ => number(e).map_or_else(|| e.as_str().map_or_else(|| e.to_string(), String::from), short),
    }
}
/// Six figures at most, without zeros at the end.
pub fn short(x: f64) -> String {
    if x == 0.0 { return "0".into() }
    let t = format!("{:.*}", (5 - x.abs().log10().floor() as i32).clamp(0, 12) as usize, x);
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').into() } else { t }
}

// ---------- words ----------

/// Whether a text has a number or "insulated", and one of these pieces, which the kinds name as their signs.
pub fn signed(t: &str, any: &[&str]) -> bool {
    let t = quod_area::fold(t);
    t.contains(|c: char| c.is_ascii_digit()) && any.iter().any(|w| t.contains(w)) || t.contains("insul") && any.contains(&"insul")
}
#[derive(Clone, Debug, PartialEq)]
pub enum T { Num(Rat), Of(Expr), Word(String), Pt(Rat, Rat) }
const UNITS: &[(&str, &str)] = &[
    ("c", "degC"), ("\u{b0}c", "degC"), ("degc", "degC"), ("celsius", "degC"), ("degrees", "degC"), ("\u{b0}", "degC"), ("f", "degF"), ("\u{b0}f", "degF"), ("degf", "degF"), ("fahrenheit", "degF"), ("k", "K"), ("kelvin", "K"),
    ("mm", "mm"), ("cm", "cm"), ("m", "m"), ("metre", "m"), ("metres", "m"), ("meter", "m"), ("meters", "m"), ("in", "in"), ("inch", "in"), ("inches", "in"), ("ft", "ft"), ("foot", "ft"), ("feet", "ft"),
    ("n", "N"), ("kn", "kN"), ("mn", "MN"), ("newton", "N"), ("newtons", "N"), ("lbf", "lbf"), ("lb", "lbf"), ("mpa", "MPa"), ("gpa", "GPa"), ("kpa", "kPa"), ("psi", "psi"), ("n/mm2", "MPa"), ("n/mm^2", "MPa"),
    ("s", "s"), ("sec", "s"), ("seconds", "s"), ("min", "min"), ("minutes", "min"), ("h", "h"), ("hour", "h"), ("hours", "h"), ("days", "d"), ("day", "d"), ("mm2/s", "mm^2/s"), ("mm^2/s", "mm^2/s"), ("m2/s", "m^2/s"), ("m^2/s", "m^2/s"),
];
pub fn tokens(t: &str) -> Option<Vec<T>> {
    let t = quod_area::fold(&t.replace('×', " x ").replace('²', "^2").replace('−', "-")).replace("degrees celsius", "c").replace("degrees fahrenheit", "f").replace("degrees c", "c").replace("degrees f", "f").replace("deg c", "c").replace("deg f", "f");
    let c: Vec<char> = t.chars().collect();
    let gap = |c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '=' | '?');
    let digit = |k: usize| c.get(k).is_some_and(char::is_ascii_digit);
    let (mut out, mut k) = (vec![], 0);
    while k < c.len() {
        if gap(c[k]) { k += 1; continue }
        if c[k] == '(' {
            let end = c[k..].iter().position(|c| *c == ')')? + k;
            let inside: String = c[k + 1..end].iter().collect();
            let v: Vec<Rat> = inside.split([',', ';']).map(|x| Rat::parse(x.trim())).collect::<Option<_>>()?;
            let [x, y] = <[Rat; 2]>::try_from(v).ok()?;
            out.push(T::Pt(x, y));
            k = end + 1;
            continue;
        }
        if digit(k) || matches!(c[k], '.' | '-') && digit(k + 1) {
            let from = k;
            k += 1;
            while digit(k) || matches!(c.get(k), Some('.' | '/')) && digit(k + 1) { k += 1 }
            let n = Rat::parse(&c[from..k].iter().collect::<String>())?;
            let mut s = k;
            while c.get(s).is_some_and(|c| *c == ' ' || *c == '-') { s += 1 }
            let mut e = s;
            while e < c.len() && !gap(c[e]) && !matches!(c[e], '-' | '(') { e += 1 }
            let word: String = c[s..e].iter().collect::<String>().trim_end_matches('.').into();
            let next: String = c[e..].iter().collect::<String>().trim_start().into();
            match UNITS.iter().find(|u| u.0 == word).filter(|_| !(word == "in" && ["the ", "a ", "summer", "winter"].iter().any(|w| next.starts_with(w)))) { Some(u) => { k = e; out.push(T::Of(of(n, u.1))) } None => out.push(T::Num(n)) }
            if c.get(k) == Some(&'x') && (digit(k + 1) || c.get(k + 1) == Some(&' ')) { out.push(T::Word("x".into())); k += 1 }
            continue;
        }
        let from = k;
        while k < c.len() && !gap(c[k]) && c[k] != '(' { k += 1 }
        let w: String = c[from..k].iter().collect::<String>().trim_end_matches('.').into();
        out.extend(w.split('-').filter(|w| !w.is_empty()).map(|w| T::Word(w.into())));
    }
    Some(out)
}
pub fn word(t: Option<&T>) -> &str {
    match t { Some(T::Word(w)) => w, _ => "" }
}

// ---------- pictures ----------

/// A round step so that between five and ten of them fit.
pub fn steps(lo: f64, hi: f64) -> Vec<f64> {
    let raw = (hi - lo) / 7.0;
    let ten = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * ten).find(|s| *s >= raw * 0.999).unwrap_or(raw);
    let from = (lo / step).ceil() as i64;
    (from..=(hi / step + 1e-9).floor() as i64).map(|k| k as f64 * step).filter(|x| *x > lo + 0.02 * (hi - lo) && *x < hi - 0.02 * (hi - lo)).collect()
}
/// From nearly clear to deep orange, so that words in the colour of the page stay readable on it, by day and by night.
fn shade(t: f64) -> [u8; 4] {
    let t = t.clamp(0.0, 1.0);
    let c = if t < 0.5 { [96.0 + t * 280.0, 150.0 - t * 20.0, 235.0 - t * 280.0] } else { [236.0, 140.0 - (t - 0.5) * 90.0, 95.0 - (t - 0.5) * 120.0] };
    [c[0] as u8, c[1] as u8, c[2] as u8, (60.0 + 105.0 * (2.0 * t - 1.0).abs()) as u8]
}
fn image(at: [P; 2], w: usize, h: usize, dots: Vec<u8>) -> Expr {
    let corners = list(at.iter().map(|c| list(c.map(Expr::real).to_vec())).collect());
    list(vec![text("image"), corners, text(&base64(&Pixels::new(w, h, 4, dots).png()))])
}
/// The colours of a field, with lines of equal value and their numbers on them, the border, and a scale beside it. Whoever does
/// not see the colours reads the lines.
pub fn paint(m: &Mesh, v: &[f64], unit: &str, wide: usize, more: &dyn Fn(Picture, &dyn Fn(P) -> P, f64) -> Picture) -> Expr {
    let end = |k: usize, f: fn(f64, f64) -> f64| m.p.iter().map(|p| p[k]).reduce(f).unwrap_or(0.0);
    let (lo, hi) = ([end(0, f64::min), end(1, f64::min)], [end(0, f64::max), end(1, f64::max)]);
    let big = (hi[0] - lo[0]).max((hi[1] - lo[1]) * 1.4);
    let to = |p: P| [(p[0] - lo[0]) / big, (p[1] - lo[1]) / big];
    let (w, h) = ((hi[0] - lo[0]) / big, (hi[1] - lo[1]) / big);
    let (least, most) = v.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
    let span = (most - least).max(1e-300);
    // Each triangle as four flat ones
    let flat: Vec<[u32; 3]> = m.t.iter().flat_map(|t| [[t[0], t[3], t[5]], [t[3], t[1], t[4]], [t[5], t[4], t[2]], [t[3], t[4], t[5]]]).collect();
    let (nx, ny) = (((wide as f64) * w).ceil().max(2.0) as usize, ((wide as f64) * h).ceil().max(2.0) as usize);
    let mut dots = vec![0u8; nx * ny * 4];
    for t in &flat {
        let q = t.map(|k| { let p = to(m.p[k as usize]); [p[0] / w * nx as f64, (1.0 - p[1] / h) * ny as f64] });
        let d = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
        if d == 0.0 { continue }
        let range = |k: usize, n: usize| { let a = q.iter().map(|p| p[k]).fold(f64::MAX, f64::min); let b = q.iter().map(|p| p[k]).fold(f64::MIN, f64::max); (a - 0.5).ceil().max(0.0) as usize..((b + 0.5).ceil().max(0.0) as usize).min(n) };
        for y in range(1, ny) { for x in range(0, nx) {
            let p = [x as f64 + 0.5 - q[0][0], y as f64 + 0.5 - q[0][1]];
            let b = (p[0] * (q[2][1] - q[0][1]) - p[1] * (q[2][0] - q[0][0])) / d;
            let c = (p[1] * (q[1][0] - q[0][0]) - p[0] * (q[1][1] - q[0][1])) / d;
            if b < -1e-6 || c < -1e-6 || b + c > 1.0 + 1e-6 { continue }
            let z = (1.0 - b - c) * v[t[0] as usize] + b * v[t[1] as usize] + c * v[t[2] as usize];
            dots[4 * (y * nx + x)..][..4].copy_from_slice(&shade((z - least) / span));
        } }
    }
    let (x, tall) = (w + 0.05, h.min(0.6));
    let mut d = Picture::new([-0.06, w + 0.32], [-0.08, (h + 0.1).max(tall + 0.12)]);
    let mut rim: Vec<([u32; 3], usize)> = m.rim.clone();
    let mut put: Vec<P> = vec![];
    let levels = if most - least > 1e-9 * most.abs().max(least.abs()).max(1e-300) { steps(least, most) } else { vec![] };
    for z in &levels {
        for run in level(m, &flat, v, *z) {
            let thin: Vec<P> = run.iter().step_by((run.len() / 60).max(1)).chain(run.last()).map(|p| to(*p)).collect();
            let long: f64 = thin.windows(2).map(|w| (w[0][0] - w[1][0]).hypot(w[0][1] - w[1][1])).sum();
            d = d.line(thin.iter().copied(), "dim", 1.0);
            if long < 0.12 { continue }
            // The number where no other one is near
            if let Some(q) = (1..6).map(|k| thin[thin.len() * [3, 2, 4, 1, 5][k - 1] / 6]).find(|q| q[0] > 0.03 && q[0] < w - 0.03 && put.iter().all(|p| (p[0] - q[0]).abs() > 0.09 || (p[1] - q[1]).abs() > 0.045)) { put.push(q); d = d.text(q, short(*z), "ink", 0) }
        }
    }
    // The border as lines from side to side
    while let Some(first) = rim.pop() {
        let mut line = vec![first.0[2], first.0[1], first.0[0]];
        while let Some(k) = rim.iter().position(|e| e.0[2] == line[line.len() - 1]) { let e = rim.swap_remove(k); line.extend([e.0[1], e.0[0]]) }
        d = d.line(line.iter().map(|k| to(m.p[*k as usize])), "ink", 1.6);
    }
    let scale: Vec<u8> = (0..64).flat_map(|k| { let c = shade(1.0 - k as f64 / 63.0); c.into_iter().chain(c) }).collect();
    d = d.line([[x, 0.0], [x + 0.035, 0.0], [x + 0.035, tall], [x, tall], [x, 0.0]], "dim", 1.0);
    for z in [least].iter().chain(&levels).chain([&most]) { let y = tall * (z - least) / span; let near_end = *z != least && *z != most && (y < 0.07 || y > tall - 0.07); if !near_end { d = d.line([[x + 0.035, y], [x + 0.045, y]], "dim", 1.0).text([x + 0.055, y], show(&Expr::rat(near(*z, 4))), "ink", 1) } }
    d = d.text([x, tall + 0.07], unit.replace("deg", "\u{b0}"), "ink", 1);
    d = more(d, &to, big);
    let e = d.done();
    let [s, o, g] = e.args() else { return e };
    let first = [image([[0.0, 0.0], [w, h]], nx, ny, dots), image([[x, 0.0], [x + 0.035, tall]], 2, 64, scale)];
    Expr::call("Drawing", vec![list(first.into_iter().chain(s.args().iter().cloned()).collect()), o.clone(), g.clone()])
}
/// The line on which the field has this value, in runs.
fn level(m: &Mesh, flat: &[[u32; 3]], v: &[f64], z: f64) -> Vec<Vec<P>> {
    // Each end lies on the side of a triangle, and the pair of its points is its name
    let mut next: std::collections::BTreeMap<(u32, u32), Vec<(u32, u32)>> = Default::default();
    let above = |k: u32| v[k as usize] > z;
    for t in flat {
        let cut: Vec<(u32, u32)> = [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])].into_iter().filter(|(a, b)| above(*a) != above(*b)).map(|(a, b)| (a.min(b), a.max(b))).collect();
        if let [a, b] = cut[..] { next.entry(a).or_default().push(b); next.entry(b).or_default().push(a) }
    }
    let place = |(a, b): (u32, u32)| { let t = (z - v[a as usize]) / (v[b as usize] - v[a as usize]); let (p, q) = (m.p[a as usize], m.p[b as usize]); [p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])] };
    let mut out = vec![];
    while let Some(start) = next.iter().find(|e| e.1.len() == 1).or(next.iter().next()).map(|e| *e.0) {
        let (mut at, mut run) = (start, vec![place(start)]);
        while let Some(to) = next.get_mut(&at).and_then(Vec::pop) {
            if next.get(&at).is_some_and(Vec::is_empty) { next.remove(&at); }
            if let Some(back) = next.get_mut(&to) { if let Some(k) = back.iter().position(|x| *x == at) { back.swap_remove(k); } if back.is_empty() { next.remove(&to); } }
            run.push(place(to));
            at = to;
        }
        next.remove(&start);
        if run.len() > 1 { out.push(run) }
    }
    out
}
