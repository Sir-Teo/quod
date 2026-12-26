//! Sums over samples: the discrete Fourier transform and its relatives, windows, spectra, wavelets, correlation, peaks.
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C(pub f64, pub f64);
impl C {
    pub fn turn(a: f64) -> C { C(a.cos(), a.sin()) }
    pub fn abs(self) -> f64 { self.0.hypot(self.1) }
    pub fn inv(self) -> C { let d = self.0 * self.0 + self.1 * self.1; C(self.0 / d, -self.1 / d) }
    pub fn root(self) -> C { let r = self.abs(); let a = (0.5 * (r + self.0)).max(0.0).sqrt(); let b = (0.5 * (r - self.0)).max(0.0).sqrt(); C(a, if self.1 < 0.0 { -b } else { b }) }
}
impl std::ops::Add for C { type Output = C; fn add(self, o: C) -> C { C(self.0 + o.0, self.1 + o.1) } }
impl std::ops::Sub for C { type Output = C; fn sub(self, o: C) -> C { C(self.0 - o.0, self.1 - o.1) } }
impl std::ops::Mul for C { type Output = C; fn mul(self, o: C) -> C { C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0) } }
impl std::ops::Mul<f64> for C { type Output = C; fn mul(self, o: f64) -> C { C(self.0 * o, self.1 * o) } }

/// The sum of v(j) e^(-2πi j k/n), without a factor. Any length: others than powers of two go through one that is.
pub fn fft(v: &[C]) -> Vec<C> {
    let n = v.len();
    if n < 2 { return v.to_vec() }
    if n.is_power_of_two() {
        let mut a = v.to_vec();
        let bits = n.trailing_zeros();
        for k in 0..n { let j = k.reverse_bits() >> (usize::BITS - bits); if j > k { a.swap(k, j) } }
        let turns: Vec<C> = (0..n / 2).map(|k| C::turn(-2.0 * PI * k as f64 / n as f64)).collect();
        let mut half = 1;
        while half < n {
            for part in a.chunks_mut(2 * half) {
                let (l, r) = part.split_at_mut(half);
                for k in 0..half { let t = r[k] * turns[k * (n / (2 * half))]; r[k] = l[k] - t; l[k] = l[k] + t; }
            }
            half *= 2;
        }
        return a;
    }
    // Bluestein: j k = (j^2 + k^2 - (k - j)^2)/2; the square is taken modulo 2n so that the angle stays small
    let m = (2 * n - 1).next_power_of_two();
    let w: Vec<C> = (0..n).map(|k| C::turn(-PI * ((k as u64 * k as u64) % (2 * n as u64)) as f64 / n as f64)).collect();
    let conj = |c: C| C(c.0, -c.1);
    let (mut a, mut b) = (vec![C(0.0, 0.0); m], vec![C(0.0, 0.0); m]);
    for k in 0..n { a[k] = v[k] * w[k]; b[k] = conj(w[k]); if k > 0 { b[m - k] = conj(w[k]); } }
    let (a, b) = (fft(&a), fft(&b));
    let p: Vec<C> = a.iter().zip(&b).map(|(a, b)| conj(*a * *b)).collect();
    fft(&p)[..n].iter().zip(&w).map(|(p, w)| conj(*p) * (1.0 / m as f64) * *w).collect()
}
pub fn real_fft(v: &[f64]) -> Vec<C> {
    fft(&v.iter().map(|x| C(*x, 0.0)).collect::<Vec<_>>())
}
fn work(cx: &mut Cx, n: usize) -> R<()> {
    cx.spend(400 * n as u64 * u64::from(n.max(2).ilog2() + 1))
}
/// Complex numbers without the rounding behind the last sure place.
fn tidy(z: &mut [C]) {
    let mut v: Vec<f64> = z.iter().flat_map(|z| [z.0, z.1]).collect();
    clean(&mut v);
    for (z, p) in z.iter_mut().zip(v.chunks(2)) { *z = C(p[0], p[1]) }
}
fn number(z: C) -> Expr {
    if z.1 == 0.0 { Expr::real(z.0) } else { Expr::call("Complex", vec![Expr::real(z.0), Expr::real(z.1)]) }
}
/// Exactly where every turn is a quarter or a half, as for 1, 2 and 4 values, and with roots for a few more; else by machine.
pub fn dft(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].len();
    let whole = a[0].is_list() && (0..n).all(|k| a[0].at(k).is_some_and(|x| x.as_rat().is_some()));
    cx.note("X(k) is the sum of x(j) e^(-2πi j k/n) over j from 0 to n - 1, with k from 0 on and no factor in front, as MATLAB, NumPy and Excel have it. Fourier has the plus sign and divides by √n");
    if whole && matches!(n, 1..=4 | 6 | 8 | 12) {
        cx.spend(4000 * (n * n) as u64)?;
        let mut out = vec![];
        for k in 0..n {
            let terms = (0..n).filter_map(|j| { let r = 2 * (j * k % n) as i64; let q = Expr::frac(-r, n as i64); let half = |f: &str| Expr::call(f, vec![Expr::call("Times", vec![q.clone(), Expr::sym("Pi")])]); Some(Expr::call("Times", vec![a[0].at(j)?, Expr::call("Plus", vec![half("Cos"), Expr::call("Times", vec![Expr::sym("I"), half("Sin")])])])) }).collect();
            out.push(cx.value(&Expr::call("Expand", vec![Expr::call("Plus", terms)]))?);
        }
        return Ok(Out::Done(Expr::list(out)));
    }
    let (v, _) = open(cx, &a[0])?;
    work(cx, v.len())?;
    cx.rests_on(Basis::Machine);
    let mut z = real_fft(&v);
    tidy(&mut z);
    Ok(Out::Done(Expr::list(z.into_iter().map(number).collect())))
}
pub fn inverse_dft(cx: &mut Cx, a: &[Expr]) -> R {
    // 2, 3 I, 2 + 3 I, however it is kept
    fn part(e: &Expr) -> Option<C> {
        if let Some([r, i]) = e.args_of("Complex") { return Some(C(num(r)?, num(i)?)) }
        if e.is_sym("I") { return Some(C(0.0, 1.0)) }
        match e.head_name() { Some("Plus") => e.args().iter().map(part).try_fold(C(0.0, 0.0), |s, x| Some(s + x?)), Some("Times") => e.args().iter().map(part).try_fold(C(1.0, 0.0), |s, x| Some(s * x?)), _ => num(e).map(|x| C(x, 0.0)) }
    }
    let v: Vec<Expr> = (0..a[0].len()).filter_map(|k| a[0].at(k)).collect();
    let mut z = vec![];
    for x in &v {
        let x = if part(x).is_some() { x.clone() } else { cx.value(&Expr::call("N", vec![x.clone()]))? };
        match part(&x) { Some(c) => z.push(c), None => return cx.refuse(No::Input, "InverseFFT needs a list of numbers, such as {10, -2 + 2 I, -2, -2 - 2 I}") }
    }
    if z.is_empty() { return cx.refuse(No::Input, "InverseFFT needs a list that is not empty") }
    work(cx, z.len())?;
    let n = z.len() as f64;
    let mut r: Vec<C> = fft(&z.iter().map(|c| C(c.0, -c.1)).collect::<Vec<_>>()).into_iter().map(|c| C(c.0 / n, -c.1 / n)).collect();
    tidy(&mut r);
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::list(r.into_iter().map(number).collect())))
}
/// The four kinds of cosine and sine transform with the factors of the Wolfram Language, by their sums.
pub fn waves(cx: &mut Cx, a: &[Expr], sine: bool) -> R {
    let (v, _) = open(cx, &a[0])?;
    let (n, m) = (v.len(), a[1].as_i64().unwrap_or(2));
    if !(1..=4).contains(&m) { return cx.refuse(No::Input, "There are four kinds of this transform, 1 to 4") }
    if n > 8192 { return cx.refuse(No::Unsupported, "This transform is worked out by its sum, for up to 8,192 values") }
    cx.spend(8 * (n * n) as u64)?;
    let f = n as f64;
    // Angles are whole multiples of a small one, so they are taken from a table without a loss
    let (parts, scale) = match (m, sine) { (1, false) => (2.0 * (f - 1.0), (2.0 / (f - 1.0)).sqrt()), (1, true) => (2.0 * (f + 1.0), (2.0 / (f + 1.0)).sqrt()), (2, _) => (4.0 * f, 1.0 / f.sqrt()), (3, _) => (4.0 * f, 1.0 / f.sqrt()), _ => (8.0 * f, (2.0 / f).sqrt()) };
    let turn = |k: usize| { let a = 2.0 * PI * (k as f64 % parts) / parts; if sine { a.sin() } else { a.cos() } };
    let mut out: Vec<f64> = (0..n).map(|s| scale * v.iter().enumerate().map(|(r, u)| u * match (m, sine) {
        (1, false) => (if r == 0 || r == n - 1 { 0.5 } else { 1.0 }) * turn(r * s),
        (1, true) => turn((r + 1) * (s + 1)),
        (2, false) => turn((2 * r + 1) * s),
        (2, true) => turn((2 * r + 1) * (s + 1)),
        (3, false) => (if r == 0 { 1.0 } else { 2.0 }) * turn(r * (2 * s + 1)),
        (3, true) => (if r == n - 1 { 1.0 } else { 2.0 }) * turn((r + 1) * (2 * s + 1)),
        _ => turn((2 * r + 1) * (2 * s + 1)),
    }).sum::<f64>()).collect();
    clean(&mut out);
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::reals(out)))
}

// ---------- windows ----------
/// Name, other names, the coefficients of cosines, the width of its peak in steps of rate/n, how far below the peak the
/// highest neighbour is in dB, and what it is for.
type Window = (&'static str, &'static str, &'static [f64], &'static str);
pub const WINDOWS: &[Window] = &[
    ("rectangular", "rectangle|boxcar|dirichlet|none|no", &[1.0], "nothing is changed; tells close frequencies apart best, and leaks most"),
    ("hann", "hanning|von hann|raised cosine", &[0.5, 0.5], "a good first choice for most signals"),
    ("hamming", "", &[0.54, 0.46], "lower first neighbours than Hann, higher ones far away"),
    ("blackman", "", &[0.42, 0.5, 0.08], "little leaks, but peaks are wider"),
    ("blackman harris", "blackmanharris|blackman-harris", &[0.35875, 0.48829, 0.14128, 0.01168], "very little leaks: a faint tone beside a loud one"),
    ("flat top", "flattop|flat-top", &[0.21557895, 0.41663158, 0.277263158, 0.083578947, 0.006947368], "for reading the height of a peak"),
    ("bartlett", "triangular|triangle", &[], "a triangle"),
];
pub fn window(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim());
    let t = t.trim_start_matches("a ").trim_start_matches("the ").trim_end_matches(" window");
    WINDOWS.iter().find(|w| w.0 == t || w.1.split('|').any(|x| x == t && !x.is_empty())).map(|w| s(w.0))
}
pub fn is_window(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| WINDOWS.iter().any(|w| w.0 == t))
}
/// `n` values; `round` leaves the last one out that would be the first again, as a spectrum wants it.
pub fn shape(name: &str, n: usize, round: bool) -> Vec<f64> {
    let c = WINDOWS.iter().find(|w| w.0 == name).map_or(&[1.0][..], |w| w.2);
    if n == 1 { return vec![1.0] }
    let m = if round { n } else { n - 1 } as f64;
    (0..n).map(|k| {
        let x = k as f64 / m;
        if c.is_empty() { return 1.0 - (2.0 * x - 1.0).abs() }
        c.iter().enumerate().map(|(j, c)| (if j % 2 == 1 { -c } else { *c }) * (2.0 * PI * j as f64 * x).cos()).sum()
    }).collect()
}
pub fn window_values(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[1].as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| (1..=1_000_000).contains(n));
    let Some(n) = n else { return cx.refuse(No::Input, "A window has 1 to 1,000,000 values") };
    cx.spend(100 * n as u64)?;
    let _room = cx.room(8 * n as u64)?;
    cx.note("Symmetric: the last value is like the first, as filters want it. For a spectrum take one value more and leave out the last");
    cx.rests_on(Basis::Machine);
    let v = shape(a[0].as_str().unwrap_or(""), n, false);
    Ok(Out::Done(Expr::reals(v.into_iter().map(|x| (x * 1e15).round() / 1e15 + 0.0).collect())))
}
pub fn window_table(_: &mut Cx, _: &[Expr]) -> R {
    let row = |v: [String; 2]| Expr::list(v.map(Expr::str).to_vec());
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list([row(["window".into(), "for".into()])].into_iter().chain(WINDOWS.iter().map(|w| row([w.0.into(), w.3.into()]))).collect())])))
}
pub fn window_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    let n = cx.fine(200) + 1;
    cx.spend(100 * n as u64)?;
    let v = shape(name, n, false);
    let p = Picture::new([0.0, 1.0], [-0.12, 1.1]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)).line(v.iter().enumerate().map(|(k, y)| [k as f64 / (n - 1) as f64, *y]), "series1", 2.0);
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(p.say(say!("The {name} window from its first value to its last: every sample is multiplied by the height above its place", name = name.to_string())).done()))
}

// ---------- spectra ----------
/// The amplitude of every frequency, from 0 to half the rate.
fn amplitudes(v: &[f64], name: &str) -> Vec<f64> {
    let n = v.len();
    let w = shape(name, n, true);
    let sum: f64 = w.iter().sum();
    let z = real_fft(&v.iter().zip(&w).map(|(v, w)| v * w).collect::<Vec<_>>());
    (0..=n / 2).map(|k| z[k].abs() / sum * if k == 0 || 2 * k == n { 1.0 } else { 2.0 }).collect()
}
fn heard(cx: &mut Cx, a: &[Expr]) -> R<(Vec<f64>, Option<f64>)> {
    let (v, own) = open(cx, &a[0])?;
    let r = rate(cx, a.get(1), own)?;
    work(cx, v.len())?;
    let _room = cx.room(80 * v.len() as u64)?;
    if r.is_none() { cx.note("Without a sampling rate the frequency is counted in cycles for each value: 0.25 is one wave in four values") }
    Ok((v, r))
}
pub fn spectrum(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, r) = heard(cx, a)?;
    let name = a[2].as_str().unwrap_or("rectangular");
    let m = amplitudes(&v, name);
    let n = v.len() as f64;
    cx.note("The amplitude is half the way from the lowest to the highest point of a pure wave. That of frequency 0 is the average");
    cx.rests_on(Basis::Machine);
    let f = Column::floats("frequency", if r.is_some() { "Hz" } else { "" }, (0..m.len()).map(|k| k as f64 * r.unwrap_or(1.0) / n).collect());
    Table::new(vec![f, Column::floats("amplitude", "", m)]).expr(cx).map(Out::Done)
}
pub fn spectrum_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, r) = heard(cx, a)?;
    let name = a[2].as_str().unwrap_or("rectangular");
    let m = amplitudes(&v, name);
    let step = r.unwrap_or(1.0) / v.len() as f64;
    let (far, top) = (step * (m.len() - 1) as f64, m.iter().copied().fold(0.0, f64::max));
    if top == 0.0 { return cx.refuse(No::Undefined, "This signal is 0 everywhere, so it has no frequencies") }
    let mut p = Picture::new([-0.02 * far, 1.02 * far], [0.0, 1.1 * top]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true));
    if m.len() <= 200 { for (k, y) in m.iter().enumerate() { let x = k as f64 * step; p = p.line([[x, 0.0], [x, *y]], "series1", if m.len() < 60 { 3.0 } else { 1.5 }); } }
    else {
        // The highest of its neighbours stands for many values, so that no peak is lost
        let every = m.len().div_ceil(1000);
        p = p.line(m.chunks(every).enumerate().map(|(j, c)| { let (k, y) = c.iter().enumerate().fold((0, 0.0), |b, (k, y)| if *y > b.1 { (k, *y) } else { b }); [(j * every + k) as f64 * step, y] }), "series1", 1.5);
    }
    cx.rests_on(Basis::Machine);
    let end = if r.is_some() { said_hertz(far) } else { "half a cycle for each value".into() };
    Ok(Out::Done(p.say(say!("How strong each frequency is, from 0 to {end}. The highest line has the amplitude {top}", end, top = figure(top))).done()))
}
/// The highest peak of a spectrum with a Hann window. Between the steps it is found by a parabola through three logarithms.
pub fn strongest(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, r) = heard(cx, a)?;
    let n = v.len();
    if n < 8 { return cx.refuse(No::Input, "At least 8 values are needed to look for a frequency") }
    let mean = v.iter().sum::<f64>() / n as f64;
    let v: Vec<f64> = v.iter().map(|x| x - mean).collect();
    let most = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if most <= 1e-13 * mean.abs() || most == 0.0 { return cx.refuse(No::Undefined, "This signal does not change, so it has no frequency") }
    let m = amplitudes(&v, "hann");
    let k = (1..m.len()).max_by(|a, b| m[*a].total_cmp(&m[*b])).unwrap_or(1);
    let mut at = k as f64;
    if k > 1 && k + 1 < m.len() && m[k - 1] > 0.0 && m[k + 1] > 0.0 {
        let (l, c, h) = (m[k - 1].ln(), m[k].ln(), m[k + 1].ln());
        if 2.0 * c > l + h { at += 0.5 * (h - l) / (2.0 * c - l - h) }
    }
    let f = at * r.unwrap_or(1.0) / n as f64;
    let step = r.unwrap_or(1.0) / n as f64;
    let (one, wide) = if r.is_some() { (said_hertz(f), said_hertz(step)) } else { (format!("{} cycles for each value: one wave in {} values", figure(f), figure(1.0 / f)), format!("{} cycles for each value", figure(step))) };
    cx.rests_on(Basis::Machine);
    cx.note(say!("{n} values tell frequencies apart that lie at least {wide} from each other. The place of a single clean peak is known better than that, but not exactly", n, wide = wide.clone()));
    if k < 3 { cx.note("There are only one or two waves in these values, so the frequency is known badly") }
    if let Some(r) = r { cx.note(say!("A wave faster than {half} would show up at a wrong place below it, which is called aliasing", half = said_hertz(0.5 * r))) }
    let q = |x: f64| if r.is_some() { hertz(x) } else { real(x) };
    let says = if r.is_some() { format!("The strongest frequency is {one}") } else { format!("The strongest wave has {one}") };
    let rows = vec![rule("Says", s(says)), rule("Frequency", q(f)), rule("Period", if r.is_some() { Expr::call("Quantity", vec![real(1.0 / f), s("s")]) } else { real(1.0 / f) }), rule("smallest difference", q(step)), rule("values", Expr::from(n as i64))];
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call("StrongestFrequency", a.to_vec())]), Expr::list(rows)])))
}
/// A table of loudness over time and frequency, as a picture.
pub fn spectrogram(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, r) = heard(cx, a)?;
    let n = v.len();
    let size = if a[2].as_i64() == Some(0) { ((n as f64).sqrt() * 2.0).round().max(8.0) as usize } else { a[2].as_i64().and_then(|n| usize::try_from(n).ok()).unwrap_or(0) }.next_multiple_of(2);
    if size < 4 || size > n { return cx.refuse(No::Input, say!("The parts of a spectrogram have 4 values or more, and no more than the {n} that there are", n)) }
    let steps = (n - size).div_ceil((size / 2).max((n - size) / 160).max(1)) + 1;
    let hop = if steps > 1 { (n - size) as f64 / (steps - 1) as f64 } else { 0.0 };
    cx.spend((steps * size * 400 * (size.ilog2() as usize + 1)) as u64)?;
    let all: Vec<Vec<f64>> = (0..steps).map(|k| { let at = (k as f64 * hop) as usize; amplitudes(&v[at..at + size], "hann") }).collect();
    let top = all.iter().flatten().copied().fold(0.0, f64::max);
    if top == 0.0 { return cx.refuse(No::Undefined, "This signal is 0 everywhere, so it has no frequencies") }
    let bins = all[0].len();
    let every = bins.div_ceil(80);
    let rows: Vec<Expr> = (0..bins.div_ceil(every)).rev().map(|j| Expr::reals(all.iter().map(|c| { let x = c[j * every..((j + 1) * every).min(bins)].iter().copied().fold(0.0, f64::max); (20.0 * (x / top).max(1e-3).log10() + 60.0) / 60.0 }).collect())).collect();
    let (time, far) = (r.map_or(format!("{n} values"), |r| format!("{} s", figure(n as f64 / r))), r.map_or("0.5 cycles for each value".into(), |r| said_hertz(0.5 * r)));
    cx.note(say!("From left to right {time}, from bottom to top 0 to {far}. Dark is loud; each shade is a part of 60 dB. Parts of {size} values with a Hann window", time, far, size));
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::call("ArrayPlot", vec![Expr::list(rows)])))
}

// ---------- wavelets ----------
fn halves(cx: &mut Cx, n: usize) -> R<()> {
    if n.is_power_of_two() && n > 1 { Ok(()) } else { cx.refuse(No::Input, say!("This transform halves the list again and again, so it needs 2, 4, 8, 16, ... values, and here are {n}", n)) }
}
/// Averages and differences of neighbours, again and again: first the average part, then the differences from coarse to fine.
pub fn haar(cx: &mut Cx, a: &[Expr], back: bool) -> R {
    let (mut v, _) = open(cx, &a[0])?;
    let n = v.len();
    halves(cx, n)?;
    cx.spend(20 * n as u64)?;
    let r = std::f64::consts::FRAC_1_SQRT_2;
    let mut size = if back { 2 } else { n };
    while (2..=n).contains(&size) {
        let h = size / 2;
        let old = v[..size].to_vec();
        for k in 0..h {
            if back { v[2 * k] = r * (old[k] + old[h + k]); v[2 * k + 1] = r * (old[k] - old[h + k]); } else { v[k] = r * (old[2 * k] + old[2 * k + 1]); v[h + k] = r * (old[2 * k] - old[2 * k + 1]); }
        }
        if back { size *= 2 } else { size = h }
    }
    clean(&mut v);
    cx.note("With the factor 1/√2 at each step, so that the sum of the squares stays the same");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::reals(v)))
}

// ---------- likeness ----------
fn centred(v: &[f64]) -> Vec<f64> {
    let m = v.iter().sum::<f64>() / v.len() as f64;
    v.iter().map(|x| x - m).collect()
}
/// Sums of products with a shift, from the transform; `out[k]` is the sum of u(j + k) v(j).
fn shifted(u: &[f64], v: &[f64]) -> (Vec<f64>, usize) {
    let m = (u.len() + v.len()).next_power_of_two();
    let pad = |v: &[f64]| { let mut z: Vec<C> = v.iter().map(|x| C(*x, 0.0)).collect(); z.resize(m, C(0.0, 0.0)); fft(&z) };
    let p: Vec<C> = pad(u).into_iter().zip(pad(v)).map(|(a, b)| { let c = a * C(b.0, -b.1); C(c.0, -c.1) }).collect();
    (fft(&p).into_iter().map(|c| c.0 / m as f64).collect(), m)
}
pub fn own_likeness(cx: &mut Cx, v: &[f64]) -> R<Vec<f64>> {
    work(cx, 2 * v.len())?;
    let c = centred(v);
    let all: f64 = c.iter().map(|x| x * x).sum();
    if all <= 1e-26 * v.iter().map(|x| x * x).sum::<f64>() || all == 0.0 { return cx.refuse(No::Undefined, "All values are equal, so there is nothing to compare") }
    Ok(shifted(&c, &c).0[..v.len()].iter().map(|x| x / all).collect())
}
pub fn auto(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, _) = open(cx, &a[0])?;
    let n = v.len() as i64;
    let Some(k) = a[1].as_i64().filter(|k| k.abs() < n) else { return cx.refuse(No::Input, say!("The shift is a whole number below {n}, the number of values", n)) };
    cx.spend(20 * n as u64)?;
    let c = centred(&v);
    let all: f64 = c.iter().map(|x| x * x).sum();
    if all <= 1e-26 * v.iter().map(|x| x * x).sum::<f64>() || all == 0.0 { return cx.refuse(No::Undefined, "All values are equal, so there is nothing to compare") }
    let k = k.unsigned_abs() as usize;
    cx.note("The sum of products is divided by the sum of all squares, also where the shifted list is shorter, as most programs do it");
    cx.rests_on(Basis::Machine);
    cx.note(say!("This is for a shift by {k}, and with the average taken away first", k = k as i64));
    if v.len() <= 12 {
        // The other thing that goes by this name
        let mut plain: Vec<f64> = (0..v.len()).map(|k| v[k..].iter().zip(&v).map(|(a, b)| a * b).sum()).collect();
        clean(&mut plain);
        cx.note(say!("In signal processing the plain sums of products often go by the same name: {l} for the shifts 0, 1, 2, ...", l = Expr::list(plain.into_iter().map(real).collect())));
    }
    let mut r = [c[k..].iter().zip(&c).map(|(a, b)| a * b).sum::<f64>() / all, 1.0];
    clean(&mut r);
    Ok(Out::Done(Expr::real(r[0])))
}
pub fn auto_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, _) = open(cx, &a[0])?;
    let r = own_likeness(cx, &v)?;
    let n = v.len();
    let m = n.min(((10.0 * (n as f64).log10()) as usize).max(n / 4).clamp(3, 200)).min(n - 1);
    let edge = 1.96 / (n as f64).sqrt();
    let mut p = Picture::new([-0.5, m as f64 + 0.5], [-1.05, 1.1]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)).area([[-0.5, -edge], [m as f64 + 0.5, -edge], [m as f64 + 0.5, edge], [-0.5, edge]], "tint1");
    for (k, y) in r[..=m].iter().enumerate() { p = p.line([[k as f64, 0.0], [k as f64, *y]], "series1", 2.5).mark(&format!("s{k}"), say!("shift {k}: {y}", k, y = figure(*y)), None) }
    cx.note("Lines inside of the band could be chance alone, if the values had nothing to do with each other (95%, for one line)");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(p.say("How much the values are like themselves some steps later. A high line at 12 means that they repeat after 12 steps").done()))
}
/// By how much the second signal comes later.
pub fn delay(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(p), Some(q)) = (a[0].at(0), a[0].at(1)) else { return Ok(Out::Same) };
    let ((u, ru), (v, rv)) = (open(cx, &p)?, open(cx, &q)?);
    if ru != rv { return cx.refuse(No::Input, "The two signals have different sampling rates") }
    let r = rate(cx, a.get(1), ru)?;
    let (u, v) = (centred(&u), centred(&v));
    let size = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>();
    let all = (size(&u) * size(&v)).sqrt();
    if all == 0.0 || u.len().min(v.len()) < 3 { return cx.refuse(No::Undefined, "Each signal needs at least three values that are not all equal") }
    work(cx, u.len() + v.len())?;
    let (c, m) = shifted(&v, &u);
    let (nu, nv) = (u.len() as i64, v.len() as i64);
    let at = |k: i64| c[k.rem_euclid(m as i64) as usize];
    let best = (1 - nu..nv).max_by(|a, b| at(*a).total_cmp(&at(*b)).then(b.abs().cmp(&a.abs()))).unwrap_or(0);
    let like = at(best) / all;
    let time = r.map(|r| best as f64 / r);
    let much = |k: i64| { let n = k.abs(); format!("{n} step{}{}", if n == 1 { "" } else { "s" }, time.map_or(String::new(), |t| format!(" ({} s)", figure(t.abs())))) };
    let says = match best.signum() { 0 => "The two signals match best without a shift".into(), 1 => format!("The second signal comes {} later than the first", much(best)), _ => format!("The second signal comes {} earlier than the first", much(best)) };
    cx.note("Found where the sum of the products of both, each less its average, is largest. For signals that repeat, a whole period more or less fits nearly as well");
    if like < 0.5 { cx.note(say!("Even there they are not much alike: {like}, where 1 would be the same shape", like = figure(like))) }
    cx.rests_on(Basis::Machine);
    let mut rows = vec![rule("Says", s(says)), rule("Shift", Expr::from(best))];
    if let Some(t) = time { rows.push(rule("Time", Expr::call("Quantity", vec![real(t), s("s")]))) }
    rows.push(rule("Likeness", real(like)));
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call("SignalDelay", a.to_vec())]), Expr::list(rows)])))
}

// ---------- peaks and smoothing ----------
/// Places that are higher than both neighbours; of a flat top the middle, or the one before it.
fn tops(v: &[f64]) -> Vec<usize> {
    let (mut out, mut k) = (vec![], 1);
    while k + 1 < v.len() {
        let mut e = k;
        while e + 1 < v.len() && v[e + 1] == v[k] { e += 1 }
        if v[k] > v[k - 1] && e + 1 < v.len() && v[e + 1] < v[k] { out.push((k + e) / 2) }
        k = e + 1;
    }
    out
}
pub fn peaks(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, _) = open(cx, &a[0])?;
    let least = num(&a[1]).unwrap_or(0.0);
    // How far a peak stands above the higher of the two valleys that part it from something higher
    let rise = |k: usize| { let side = |it: &mut dyn Iterator<Item = usize>| { let mut low = v[k]; for j in it { if v[j] > v[k] { break } low = low.min(v[j]) } low }; v[k] - side(&mut (0..k).rev()).max(side(&mut (k + 1..v.len()))) };
    let t = tops(&v);
    cx.spend((t.len() * v.len()) as u64)?;
    cx.note("Places are counted from 1. The first and the last value have only one neighbour and are never peaks");
    let height = |k: usize| if a[0].is_list() { a[0].at(k) } else { a[0].args()[1].at(k) };
    if v.iter().any(|x| x.fract() != 0.0) && (0..a[0].len()).any(|k| height(k).is_some_and(|x| x.as_real().is_some())) { cx.rests_on(Basis::Machine) }
    let peaks: Vec<Expr> = t.into_iter().filter(|k| least <= 0.0 || rise(*k) >= least).filter_map(|k| Some(Expr::list(vec![Expr::from(k as i64 + 1), height(k)?]))).collect();
    let n = peaks.len();
    cx.note(say!("Peaks found: {n}. Each stands with its place and its height", n));
    Ok(Out::Done(Expr::list(peaks)))
}
pub fn peak_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, _) = open(cx, &a[0])?;
    let p = cx.value(&Expr::call("FindPeaks", a.to_vec()))?;
    let (n, w) = (v.len() as f64, 0.009 * v.len() as f64);
    let (lo, hi) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
    let h = if hi > lo { hi - lo } else { 1.0 };
    let every = v.len().div_ceil(4000);
    let mut d = Picture::new([0.5, n + 0.5], [lo - 0.08 * h, hi + 0.12 * h]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)).line(v.iter().enumerate().step_by(every).map(|(k, y)| [k as f64 + 1.0, *y]), "series1", 1.5);
    let all = quod_area::draw::points(&p).unwrap_or_default();
    for q in all.iter().take(500) { d = d.disc(*q, w, "series2") }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(d.say(say!("The values with their {n} peaks marked", n = all.len())).done()))
}
fn width(cx: &mut Cx, e: &Expr, n: usize) -> R<usize> {
    match e.as_i64().and_then(|k| usize::try_from(k).ok()).filter(|k| (1..=n).contains(k)) { Some(k) => Ok(k), None => cx.refuse(No::Input, say!("The window is a whole number from 1 to {n}, the number of values", n)) }
}
/// The median of each value with its neighbours; fewer neighbours at the ends.
pub fn moving_median(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].len();
    let k = width(cx, &a[1], n)?;
    cx.spend((n * k * 12) as u64)?;
    if !a[0].is_list() { return cx.refuse(No::Input, "Give the values as a list") }
    let v: Vec<Expr> = (0..n).filter_map(|k| a[0].at(k)).collect();
    let mut out = vec![];
    for w in v.windows(k) {
        let mut w = w.to_vec();
        w.sort_by(|a, b| num(a).unwrap_or(0.0).total_cmp(&num(b).unwrap_or(0.0)));
        out.push(if k % 2 == 1 { w[k / 2].clone() } else { cx.value(&Expr::call("Times", vec![Expr::frac(1, 2), Expr::call("Plus", vec![w[k / 2 - 1].clone(), w[k / 2].clone()])]))? });
    }
    if out.iter().any(|x| x.as_real().is_some()) { cx.rests_on(Basis::Machine) }
    Ok(Out::Done(Expr::list(out)))
}
pub fn exponential_average(cx: &mut Cx, a: &[Expr]) -> R {
    if num(&a[1]).is_none_or(|x| !(0.0..=1.0).contains(&x)) { return cx.refuse(No::Input, "The weight of the newest value is between 0 and 1") }
    let n = a[0].len();
    let _ = open(cx, &a[0])?;
    cx.spend(400 * n as u64)?;
    if !a[0].is_list() { return cx.refuse(No::Input, "Give the values as a list") }
    let mut out: Vec<Expr> = vec![];
    // Fractions grow with every step, so a long list goes by machine numbers
    let long = n > 40;
    for k in 0..n {
        let x = a[0].at(k).unwrap();
        let x = if long { Expr::real(num(&x).unwrap_or(0.0)) } else { x };
        out.push(match out.last() { None => x, Some(y) => { let y = y.clone(); let d = Expr::call("Plus", vec![x, Expr::call("Times", vec![Expr::from(-1), y.clone()])]); cx.value(&Expr::call("Plus", vec![y, Expr::call("Times", vec![a[1].clone(), d])]))? } });
    }
    if out.iter().any(|x| x.as_real().is_some()) { cx.rests_on(Basis::Machine) }
    Ok(Out::Done(Expr::list(out)))
}
/// The same with the ends joined to a ring as long as the longer list: what the product of two FFTs belongs to.
pub fn ring(cx: &mut Cx, a: &[Expr]) -> R {
    let n = (0..2).filter_map(|k| a[0].at(k)).map(|l| l.len()).max().unwrap_or(0);
    let v = cx.value(&Expr::call("ConvolveLists", vec![a[0].clone()]))?;
    let mut out: Vec<Expr> = vec![];
    for k in 0..n {
        let turn = (k..v.len()).step_by(n).filter_map(|j| v.at(j)).collect();
        out.push(cx.value(&Expr::call("Plus", turn))?);
    }
    cx.note(say!("The lists are taken as rings of {n} values, the shorter one filled with zeros. This is what comes back from the product of their FFTs", n));
    Ok(Out::Done(Expr::list(out)))
}
/// All sums of products, as long as both lists together less one: the coefficients of the product of two polynomials.
pub fn convolve(cx: &mut Cx, a: &[Expr]) -> R {
    let list = |k: usize| a[0].at(k).filter(|l| l.is_list());
    let (Some(u), Some(v)) = (list(0), list(1)) else { return cx.refuse(No::Input, "Give two lists of numbers, such as {{1, 2, 3}, {4, 5}}") };
    let get = |l: &Expr| (0..l.len()).filter_map(|k| l.at(k)).collect::<Vec<_>>();
    let (u, v) = (get(&u), get(&v));
    let (n, m) = (u.len(), v.len());
    if n * m > 4_000_000 { return cx.refuse(No::Unsupported, "These lists are too long for all their products") }
    cx.spend((60 * n * m) as u64)?;
    let rats = |v: &[Expr]| v.iter().map(Expr::as_rat).collect::<Option<Vec<_>>>();
    let out = if let (Some(u), Some(v)) = (rats(&u), rats(&v)) {
        (0..n + m - 1).map(|k| Expr::rat((k.saturating_sub(m - 1)..=k.min(n - 1)).fold(quod_num::Rat::zero(), |s, j| &s + &(&u[j] * &v[k - j])))).collect()
    } else {
        let f = |v: &[Expr]| v.iter().map(|x| num(x).unwrap_or(0.0)).collect::<Vec<f64>>();
        let (u, v) = (f(&u), f(&v));
        cx.rests_on(Basis::Machine);
        let mut w: Vec<f64> = (0..n + m - 1).map(|k| (k.saturating_sub(m - 1)..=k.min(n - 1)).map(|j| u[j] * v[k - j]).sum()).collect();
        clean(&mut w);
        w.into_iter().map(Expr::real).collect()
    };
    cx.note("Every overlap counts, also at the ends, so the result has as many values as both lists together less one. They are also the coefficients of the product of two polynomials");
    Ok(Out::Done(Expr::list(out)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_and_transforms_are_those_of_scipy() {
        let near = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-10);
        for (w, v) in [("hann", [0.0, 0.345491502813, 0.904508497187]), ("hamming", [0.08, 0.397852182588, 0.912147817412]), ("blackman", [0.0, 0.2007701432625, 0.8492298567375]), ("blackman harris", [6e-5, 0.1030114893457, 0.7938335106543]), ("flat top", [-4.21051e-4, -0.06771425207621, 0.6068721525762]), ("bartlett", [0.0, 0.4, 0.8])] {
            assert!(near(&shape(w, 6, false)[..3], &v), "{w}");
        }
        // Seven values go the long way round, and there and back is the same for any length
        assert!(near(&real_fft(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]).iter().map(|c| c.1).collect::<Vec<_>>(), &[0.0, 7.267824888003, 2.791156861088, 0.798852160366, -0.798852160366, -2.791156861088, -7.267824888003]));
        for n in [1, 2, 3, 16, 60, 97] {
            let v: Vec<f64> = (0..n).map(|k| (k * k % 7) as f64).collect();
            let back = fft(&real_fft(&v).iter().map(|c| C(c.0, -c.1)).collect::<Vec<_>>());
            assert!(near(&back.iter().map(|c| c.0 / n as f64).collect::<Vec<_>>(), &v), "{n}");
        }
    }
}
