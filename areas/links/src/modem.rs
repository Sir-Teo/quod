//! Modulation: the points that stand for bits, how often noise turns one into another, and the same tried with random noise.
use crate::level::{db, fig, findings, grid, neat, num, places, quantity, ratio, row, rule, s, size, text, HERTZ, RATES};
use quod_area::{draw::{self, Picture}, fold, say, tails, unit, Cx, No, Out, R};
use quod_expr::Expr;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq)]
pub enum Modem { Psk(u32), Qam(u32), Pam(u32), Ook, Fsk, FskSquare, Dpsk }
use Modem::*;
impl Modem {
    pub fn of(e: &Expr) -> Option<Modem> {
        let t = e.as_str()?;
        Some(match t {
            "BPSK" => Psk(2), "QPSK" => Psk(4), "OOK" => Ook, "BFSK" => Fsk, "noncoherent BFSK" => FskSquare, "DPSK" => Dpsk,
            _ => {
                let (m, kind) = t.split_once('-')?;
                let m: u32 = m.parse().ok().filter(|m: &u32| m.is_power_of_two())?;
                match kind { "PSK" if (8..=64).contains(&m) => Psk(m), "QAM" if (8..=4096).contains(&m) => Qam(m), "PAM" if (4..=64).contains(&m) => Pam(m), _ => return None }
            }
        })
    }
    pub fn name(&self) -> String {
        match self { Psk(2) => "BPSK".into(), Psk(4) => "QPSK".into(), Psk(m) => format!("{m}-PSK"), Qam(m) => format!("{m}-QAM"), Pam(m) => format!("{m}-PAM"), Ook => "OOK".into(), Fsk => "BFSK".into(), FskSquare => "noncoherent BFSK".into(), Dpsk => "DPSK".into() }
    }
    pub fn bits(&self) -> u32 {
        match self { Psk(m) | Qam(m) | Pam(m) => m.ilog2(), _ => 1 }
    }
    /// 8, 32 and 128 points have no square, and several shapes are in use.
    fn shapeless(&self) -> bool {
        matches!(self, Qam(m) if m.ilog2() % 2 == 1)
    }
}
/// "16 QAM", "qpsk", "8-PSK", "64qam", "on-off keying", "non-coherent fsk"
pub fn read(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(['-', '\u{2013}'], " ").replace(" ary", "");
    let t = t.trim_start_matches("a ").trim_end_matches(" modulation").trim_end_matches(" signal").trim();
    let word = match t {
        "bpsk" | "binary phase shift keying" | "2 psk" | "2psk" => "BPSK",
        "qpsk" | "4 qam" | "4qam" | "4 psk" | "4psk" | "quadrature phase shift keying" => "QPSK",
        "ook" | "on off keying" | "ask" | "bask" => "OOK",
        "bfsk" | "fsk" | "2 fsk" | "2fsk" | "coherent fsk" | "coherent bfsk" | "binary fsk" => "BFSK",
        "non coherent fsk" | "noncoherent fsk" | "non coherent bfsk" | "noncoherent bfsk" | "noncoherent binary fsk" => "noncoherent BFSK",
        "dpsk" | "dbpsk" | "differential psk" | "differential bpsk" => "DPSK",
        _ => {
            let n = t.find(|c: char| !c.is_ascii_digit()).filter(|n| *n > 0)?;
            let e = s(format!("{}-{}", &t[..n], t[n..].trim().to_uppercase()));
            return Modem::of(&e).map(|_| e);
        }
    };
    Some(s(word))
}
pub fn is(e: &Expr) -> bool {
    Modem::of(e).is_some()
}
fn modem(cx: &Cx, e: &Expr) -> R<Modem> {
    match Modem::of(e) { Some(m) => Ok(m), None => cx.refuse(No::Input, "Known are BPSK, QPSK, 8-PSK to 64-PSK, 16-QAM to 4096-QAM, 4-PAM to 64-PAM, OOK, BFSK, noncoherent BFSK and DPSK") }
}

// ---------- signal against noise ----------
/// How strong the signal is: {"Eb/N0", 7} for each bit, {"Es/N0", 10} for each symbol, {"SNR", 10} in the bandwidth.
pub fn read_noise(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("eb/no", "eb/n0").replace("ebn0", "eb/n0").replace("ebno", "eb/n0").replace("es/no", "es/n0").replace("esn0", "es/n0").replace("signal to noise ratio", "snr").replace("signal-to-noise ratio", "snr");
    let t = t.trim_start_matches("an ").trim_start_matches("a ");
    let t = &t.strip_prefix("s/n").map_or_else(|| t.to_string(), |r| format!("snr{r}"));
    for (name, w) in [("Eb/N0", "eb/n0"), ("Es/N0", "es/n0"), ("SNR", "snr")] {
        let r = t.strip_prefix(w).map(|r| r.trim_start_matches([' ', '=', ':']).trim_start_matches("of ")).or_else(|| t.strip_suffix(w));
        if let Some(r) = r { return Some(Expr::list(vec![s(name), crate::level::read_db(r)?])) }
    }
    crate::level::read_db(t).map(|x| Expr::list(vec![s("Eb/N0"), x]))
}
/// "QPSK at 7 dB", and nothing else
pub fn alone(t: &str) -> Option<Expr> {
    let (m, n) = [" at ", " with ", ", "].iter().find_map(|w| t.split_once(w))?;
    Some(Expr::call("BitErrorRate", vec![read(m)?, read_noise(n)?]))
}
pub fn is_noise(e: &Expr) -> bool {
    e.is_list() && matches!(e.args(), [n, x] if matches!(n.as_str(), Some("Eb/N0" | "Es/N0" | "SNR")) && draw::num(x).is_some_and(|x| x.abs() <= 200.0))
}
pub fn said_noise(e: &Expr) -> String {
    match e.args() { [n, x] => format!("{} of {}", n.as_str().unwrap_or(""), crate::level::said_db(x)), _ => e.to_string() }
}
/// Energy of a symbol against the noise, as a ratio.
fn symbol_ratio(cx: &mut Cx, e: &Expr, m: &Modem) -> R<f64> {
    if !is_noise(e) { return cx.refuse(No::Input, "Say how strong the signal is: {\"Eb/N0\", 7} for each bit, {\"Es/N0\", 10} for each symbol, in dB up to 200") }
    let x = draw::num(&e.args()[1]).unwrap_or(0.0);
    Ok(ratio(x) * if e.args()[0].as_str() == Some("Eb/N0") { m.bits() as f64 } else { 1.0 })
}

// ---------- how often it goes wrong ----------
/// The neighbours of a Gray code differ in one bit.
fn gray(k: u32) -> u32 {
    k ^ (k >> 1)
}
/// Errors of the bits and of the symbols of `m` levels in a row, whose half distance is `d` widths of the noise.
fn row_of_levels(m: u32, d: f64) -> (f64, f64) {
    let q = |k: u32| tails::normal((2 * k - 1) as f64 * d);
    let mut bits = 0.0;
    for i in 0..m {
        for j in 0..m {
            if i == j { continue }
            let away = i.abs_diff(j);
            // The outermost level takes everything beyond it
            let p = if j == 0 || j == m - 1 { q(away) } else { q(away) - q(away + 1) };
            bits += p * (gray(i) ^ gray(j)).count_ones() as f64;
        }
    }
    (bits / (m as f64 * m.ilog2() as f64), 2.0 * (1.0 - 1.0 / m as f64) * q(1))
}
/// Phases on a circle: the chance that noise turns one by more than `t`, on one side (Craig's integral).
fn beyond(t: f64, g: f64) -> f64 {
    let (far, n) = (PI - t, 2000);
    let f = |x: f64| { let c = t.sin() / x.sin(); (-g * c * c).exp() };
    let h = far / n as f64;
    let inner: f64 = (1..n).map(|k| if k % 2 == 1 { 4.0 } else { 2.0 } * f(k as f64 * h)).sum();
    (inner + f(far)) * h / 3.0 / TAU
}
/// Bit and symbol error rate at the ratio `g` of the energy of a symbol to the noise.
fn rates(m: &Modem, g: f64) -> (f64, f64) {
    let one = |p: f64| (p, p);
    match *m {
        Psk(2) => one(tails::normal((2.0 * g).sqrt())),
        Psk(4) => { let p = tails::normal(g.sqrt()); (p, p * (2.0 - p)) }
        Psk(m) => {
            let edge = |k: u32| beyond((2 * k - 1) as f64 * PI / m as f64, g);
            let bits: f64 = (1..=m / 2).map(|k| {
                let p = if k == m / 2 { 2.0 * edge(k) } else { 2.0 * (edge(k) - edge(k + 1)) };
                p * (0..m).map(|i| (gray(i) ^ gray((i + k) % m)).count_ones()).sum::<u32>() as f64 / m as f64
            }).sum();
            (bits / m.ilog2() as f64, 2.0 * edge(1))
        }
        Pam(m) => row_of_levels(m, (6.0 * g / (m as f64 * m as f64 - 1.0)).sqrt()),
        Qam(m) => { let (b, p) = row_of_levels(1 << (m.ilog2() / 2), (3.0 * g / (m as f64 - 1.0)).sqrt()); (b, p * (2.0 - p)) }
        Ook | Fsk => one(tails::normal(g.sqrt())),
        FskSquare => one(0.5 * (-g / 2.0).exp()),
        Dpsk => one(0.5 * (-g).exp()),
    }
}
/// The smallest result that a machine number still tells from 0.
fn small(p: f64) -> String {
    if p < 1e-300 { "below 1 in 10^300".into() } else if p < 0.001 { quod_expr::powers(&format!("{p:.3e}").replacen('e', "*^", 1)) } else { fig(p) }
}
fn square(cx: &Cx, m: &Modem) -> R<()> {
    if m.shapeless() { cx.refuse(No::Unsupported, say!("{m} has no square of points, and several shapes are in use whose error rates differ. 16-, 64-, 256- and 1024-QAM can be worked out", m = m.name())) } else { Ok(()) }
}
const TAKEN: &str = "Even (white, Gaussian) noise, no echoes, a receiver that knows the phase where the method needs it, and neighbours that differ in one bit (Gray code)";
pub fn error_rate(cx: &mut Cx, a: &[Expr]) -> R {
    let m = modem(cx, &a[0])?;
    square(cx, &m)?;
    cx.spend(200_000)?;
    let g = symbol_ratio(cx, &a[1], &m)?;
    let (b, p) = rates(&m, g);
    let k = m.bits() as f64;
    let (eb, es) = (db(g / k), db(g));
    match a[1].args()[0].as_str() {
        Some("SNR") => cx.note("The SNR is taken as the energy of a symbol to the noise, which it is when the bandwidth is as large as the symbol rate"),
        _ if k > 1.0 => cx.note(say!("Eb/N0 counts the energy for each bit. For a whole symbol of {k} bits it is {es} dB; if that was meant, ask with Es/N0", k = m.bits() as i64, es = places(es))),
        _ => {}
    }
    cx.note(TAKEN);
    let one_in = |x: f64| quod_expr::powers(&counted(1.0 / x));
    let often = if b < 1e-300 { "practically no bit is wrong".to_string() } else if b > 0.1 { format!("a bit error rate of {}", small(b)) } else { format!("a bit error rate of {}, one wrong bit in {}", small(b), one_in(b)) + &if k > 1.0 { format!(" and one wrong symbol in {}", one_in(p)) } else { String::new() } };
    findings("BitErrorRate", a, format!("{} at an Eb/N0 of {} dB: {often}", m.name(), places(eb)), vec![row("Bit error rate", small(b)), row("Symbol error rate", small(p)), row("Eb/N0 (for each bit)", format!("{} dB", places(eb))), row("Es/N0 (for each symbol)", format!("{} dB", places(es))), rule("Bits in a symbol", Expr::from(m.bits() as i64))])
}
/// 1300, 25,000, 2.6 10^5: two or three digits that count
fn counted(x: f64) -> String {
    if x < 1e6 { let k = 10f64.powi(x.log10().floor() as i32 - 2).max(1.0); let n = ((x / k).round() * k) as u64; let t = n.to_string(); if n < 10_000 { t } else { format!("{},{}", &t[..t.len() - 3], &t[t.len() - 3..]) } } else { format!("{x:.2e}").replacen('e', "*^", 1) }
}
pub fn needed(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, p) = (modem(cx, &a[0])?, num(cx, &a[1])?);
    square(cx, &m)?;
    cx.spend(3_000_000)?;
    if !(1e-100..0.5).contains(&p) { return cx.refuse(No::Input, "A bit error rate lies between 0 and 0.5: at 0.5 one might as well guess. Here from 10^-100") }
    let k = m.bits() as f64;
    let at = |x: f64| rates(&m, k * ratio(x)).0;
    let (mut lo, mut hi) = (-60.0, 60.0);
    if at(lo) < p { return cx.refuse(No::Undefined, "Even with next to no signal there are not that many errors") }
    for _ in 0..70 { let x = 0.5 * (lo + hi); if at(x) > p { lo = x } else { hi = x } }
    cx.note(TAKEN);
    findings("NoiseRatioFor", a, format!("{} needs an Eb/N0 of {} dB", m.name(), places(hi)), vec![row("Eb/N0 (for each bit)", format!("{} dB", places(hi))), row("Es/N0 (for each symbol)", format!("{} dB", places(hi + db(k)))), row("Bit error rate", small(p))])
}

// ---------- curves ----------
pub fn read_modems(t: &str) -> Option<Expr> {
    let v = t.replace(" and ", ",").replace(" vs ", ",").replace(" versus ", ",").split(',').filter(|x| !x.trim().is_empty()).map(read).collect::<Option<Vec<_>>>()?;
    (!v.is_empty()).then(|| Expr::list(v))
}
pub fn are(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(is)
}
pub fn curves(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].is_empty() || a[0].len() > 6 { return cx.refuse(No::Input, "One to six methods fit into the picture") }
    let mut v = vec![];
    for e in a[0].args() { let m = modem(cx, e)?; square(cx, &m)?; v.push(m) }
    let n = cx.fine(80);
    cx.spend((v.len() * n) as u64 * 100_000)?;
    let last = v.iter().map(|m| (0..=60).map(f64::from).find(|x| rates(m, m.bits() as f64 * ratio(*x)).0 < 1e-7).unwrap_or(60.0)).fold(8.0, f64::max);
    let mut p = Picture::new([-0.11 * last, 1.05 * last], [-8.0, 0.35]).option("stretch", Expr::bool(true));
    for k in 0..=7usize { let y = -(k as f64); p = p.line([[0.0, y], [last, y]], "faint", 0.7).text([-0.015 * last, y], if k == 0 { "1".to_string() } else { format!("10\u{207b}{}", ['\u{b9}', '\u{b2}', '\u{b3}', '\u{2074}', '\u{2075}', '\u{2076}', '\u{2077}'][k - 1]) }, "dim", -1) }
    let step = if last > 16.0 { 4 } else { 2 };
    for x in (0..=last as i64).step_by(step) { p = p.line([[x as f64, -7.0], [x as f64, 0.0]], "faint", 0.7).text([x as f64, -7.32], x.to_string(), "dim", 0) }
    p = p.text([last, -7.75], "Eb/N0 in dB", "dim", -1).text([0.01 * last, 0.2], "bit error rate", "dim", 1);
    // BPSK and QPSK have the same curve, which is drawn once and named after both
    let same = |x: &Modem, y: &Modem| [2.0, 6.0].iter().all(|d| { let at = |m: &Modem| rates(m, m.bits() as f64 * ratio(*d)).0; (at(x) - at(y)).abs() < 1e-9 * at(x) });
    for (k, m) in v.iter().enumerate() {
        if v[..k].iter().any(|x| same(x, m)) { continue }
        let name = v[k..].iter().filter(|x| same(x, m)).map(Modem::name).collect::<Vec<_>>().join(", ");
        let colour = format!("series{}", k + 1);
        let line: Vec<[f64; 2]> = (0..=n).map(|k| last * k as f64 / n as f64).map(|x| [x, rates(m, m.bits() as f64 * ratio(x)).0.max(1e-300).log10()]).take_while(|q| q[1] >= -7.0).collect();
        // Below the curves on the left is room for all the names
        p = p.line(line, &colour, 2.5).text([0.02 * last, -6.75 + 0.5 * (v.len() - 1 - k) as f64], name, &colour, 1);
    }
    let names = v.iter().map(Modem::name).collect::<Vec<_>>().join(", ");
    cx.note(TAKEN);
    Ok(Out::Done(p.say(say!("How often a bit is wrong with {names}, against the energy for each bit. The further to the left a line falls, the less power the method needs", names)).done()))
}

// ---------- the points themselves ----------
/// The points with their bits, the first bit in front, at a mean energy of 1.
fn points(m: &Modem) -> Option<Vec<([f64; 2], u32)>> {
    let axis = |m: u32| (0..m).map(move |k| (2.0 * k as f64 - (m - 1) as f64, gray(k)));
    Some(match *m {
        Psk(4) => { let r = 0.5f64.sqrt(); (0..4).map(|b: u32| ([if b & 2 == 0 { r } else { -r }, if b & 1 == 0 { r } else { -r }], b)).collect() }
        Psk(m) => (0..m).map(|k| { let t = TAU * k as f64 / m as f64; ([t.cos(), t.sin()], gray(k)) }).collect(),
        Pam(m) => { let r = (3.0 / (m as f64 * m as f64 - 1.0)).sqrt(); axis(m).map(|(x, b)| ([x * r, 0.0], b)).collect() }
        Qam(m) if m.ilog2() % 2 == 0 => {
            let (n, k) = (1 << (m.ilog2() / 2), m.ilog2() / 2);
            let r = (1.5 / (m as f64 - 1.0)).sqrt();
            axis(n).flat_map(|(x, a)| axis(n).map(move |(y, b)| ([x * r, y * r], a << k | b))).collect()
        }
        Ook => vec![([0.0, 0.0], 0), ([2f64.sqrt(), 0.0], 1)],
        _ => return None,
    })
}
fn normal(r: &mut quod_area::Random) -> f64 {
    (-2.0 * (1.0 - r.unit()).ln()).sqrt() * (TAU * r.unit()).cos()
}
pub fn constellation(cx: &mut Cx, a: &[Expr]) -> R {
    let m = modem(cx, &a[0])?;
    square(cx, &m)?;
    let Some(v) = points(&m) else { return cx.refuse(No::Undefined, say!("{m} is told apart by its frequency or by the change from one symbol to the next, and has no fixed points in the plane", m = m.name())) };
    let far = v.iter().map(|q| q.0[0].abs().max(q.0[1].abs())).fold(0.0, f64::max) * 1.3 + 0.1;
    cx.spend(2000 + 40 * v.len() as u64)?;
    let noisy = !a[1].is_sym("None");
    let g = if noisy { symbol_ratio(cx, &a[1], &m)? } else { 1.0 };
    let far = if noisy { (far + 2.0 * (0.5 / g).sqrt()).min(2.0 * far) } else { far };
    let mut p = Picture::new([-far, far], [-far, far]).line([[-far, 0.0], [far, 0.0]], "faint", 1.0).line([[0.0, -far], [0.0, far]], "faint", 1.0);
    if noisy {
        let n = cx.fine(600);
        cx.spend(200 * n as u64)?;
        cx.rests_on(quod_area::Basis::Sampled);
        let mut r = cx.random("constellation")?;
        let wide = (0.5 / g).sqrt();
        for _ in 0..n {
            let q = v[r.below(v.len() as u64) as usize].0;
            let q = [q[0] + wide * normal(&mut r), q[1] + wide * normal(&mut r)];
            if q[0].abs() < far && q[1].abs() < far { p = p.disc(q, 0.008 * far, "series1") }
        }
    }
    let k = m.bits() as usize;
    for (q, b) in &v {
        p = p.disc(*q, if v.len() > 64 { 0.012 } else { 0.02 } * far, if noisy { "bad" } else { "series1" });
        if v.len() <= 16 { p = p.text([q[0], q[1] + 0.07 * far], format!("{b:0k$b}"), "ink", 0) }
    }
    // The first half of the bits is that of the column, the second that of the row
    if m == Qam(64) { for (q, b) in v.iter().filter(|x| x.0[0] == x.0[1]) { p = p.text([q[0], -0.95 * far], format!("{:03b}", b >> 3), "dim", 0).text([-0.98 * far, q[1]], format!("{:03b}", b & 7), "dim", 1) } }
    p = p.text([far, 0.05 * far], "I", "dim", -1).text([0.03 * far, far * 0.95], "Q", "dim", 1);
    cx.note("The bits are laid out so that neighbours differ in one of them (Gray code). Standards differ in which point has which bits");
    let says = if noisy { say!("The {n} points of {m}, and what arrives of them with the noise of {x}", n = v.len(), m = m.name(), x = said_noise(&a[1])) } else { say!("The {n} points of {m}. Each stands for {k} bits", n = v.len(), m = m.name(), k) };
    Ok(Out::Done(p.say(says).done()))
}

// ---------- tried out ----------
pub fn simulate(cx: &mut Cx, a: &[Expr]) -> R {
    let m = modem(cx, &a[0])?;
    square(cx, &m)?;
    let g = symbol_ratio(cx, &a[1], &m)?;
    let Some(n) = a[2].as_i64().filter(|n| (100..=1_000_000).contains(n)) else { return cx.refuse(No::Input, "Between 100 and 1,000,000 bits can be sent here") };
    let k = m.bits() as usize;
    let symbols = (n as usize).div_ceil(k);
    let v = points(&m);
    cx.spend(symbols as u64 * (100 + 4 * v.as_ref().map_or(0, Vec::len) as u64))?;
    let mut r = cx.random("bits sent")?;
    let wide = (0.5 / g).sqrt();
    let mut wrong = 0u64;
    for _ in 0..symbols {
        match (&v, m) {
            (Some(v), _) => {
                let sent = &v[r.below(v.len() as u64) as usize];
                let q = [sent.0[0] + wide * normal(&mut r), sent.0[1] + wide * normal(&mut r)];
                let far = |p: &[f64; 2]| (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2);
                let got = v.iter().min_by(|x, y| far(&x.0).total_cmp(&far(&y.0))).map_or(0, |x| x.1);
                wrong += (got ^ sent.1).count_ones() as u64;
            }
            // The change of the phase is sent; the noise of the symbol before counts as well
            (_, Dpsk) => {
                let turn = r.below(2) == 1;
                let sign = if turn { -1.0 } else { 1.0 };
                let last = [1.0 + wide * normal(&mut r), wide * normal(&mut r)];
                let now = [sign + wide * normal(&mut r), wide * normal(&mut r)];
                wrong += ((last[0] * now[0] + last[1] * now[1] < 0.0) != turn) as u64;
            }
            // Two tones, and two receivers that each hear one of them
            _ => {
                let tone = |on: f64, r: &mut quod_area::Random| [on + wide * normal(r), wide * normal(r)];
                let (x, y) = (tone(1.0, &mut r), tone(0.0, &mut r));
                wrong += if m == Fsk { x[0] < y[0] } else { x[0].hypot(x[1]) < y[0].hypot(y[1]) } as u64;
            }
        }
    }
    let n = (symbols * k) as f64;
    let (seen, p) = (wrong as f64 / n, rates(&m, g).0);
    let spread = (p * (1.0 - p) * k as f64 / n).sqrt();
    let (lo, hi) = ((n * (p - 3.0 * spread)).max(0.0).floor(), (n * (p + 3.0 * spread)).ceil());
    let fits = (lo..=hi).contains(&(wrong as f64));
    if n * p < 10.0 { cx.note("So few errors are expected that this run says little. Send more bits, or take a weaker signal") }
    cx.note("Random bits and random noise from a fixed seed, so the same question gives the same errors. Chance alone moves the count about within the range that is given, three standard deviations to each side");
    findings("SimulateErrors", a, format!("{wrong} of {} bits arrived wrong; the formula expects {}", symbols * k, fig(n * p)), vec![rule("Wrong bits", Expr::from(wrong as i64)), row("Counted rate", small(seen)), row("Rate by the formula", small(p)), row("Chance allows", format!("{lo} to {hi} wrong bits")), rule("They agree", Expr::bool(fits))])
}

// ---------- rates ----------
pub fn bits_of(cx: &mut Cx, a: &[Expr]) -> R {
    let m = modem(cx, &a[0])?;
    Ok(Out::Done(Expr::from(m.bits() as i64)))
}
/// "1 Msym/s", "250 kBd", "2 megabaud": symbols in a second, kept in hertz.
pub fn read_symbols(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let k = t.find(|c: char| c.is_alphabetic())?;
    let (n, u) = (unit::exact(t[..k].trim())?.as_rat()?, t[k..].trim());
    let u = u.replace("megabaud", "mbaud").replace("kilobaud", "kbaud").replace("gigabaud", "gbaud").replace("symbols per second", "sym/s").replace("symbols/s", "sym/s").replace("symbol/s", "sym/s").replace("sps", "sym/s").replace("baud", "bd");
    let u = match u.trim() { "sym/s" | "bd" => "Hz", "ksym/s" | "kbd" => "kHz", "msym/s" | "mbd" => "MHz", "gsym/s" | "gbd" => "GHz", _ => return None };
    (n > quod_num::Rat::zero()).then(|| unit::quantity(Expr::rat(n), u))
}
pub fn is_symbols(e: &Expr) -> bool {
    unit::is(e) && unit::of(e).map(|u| u.dim) == unit::unit("Hz").map(|u| u.dim)
}
pub fn said_symbols(e: &Expr) -> String {
    match e.args_of("Quantity") { Some([n, u]) => format!("{} {}", draw::num(n).map_or_else(|| n.to_string(), fig), u.as_str().unwrap_or("").replace("Hz", "Bd")), _ => e.to_string() }
}
fn code_rate(cx: &mut Cx, e: &Expr) -> R<f64> {
    let r = num(cx, e)?;
    if r > 0.0 && r <= 1.0 { Ok(r) } else { cx.refuse(No::Input, "The code rate is the part of the bits that is data, above 0 and up to 1, such as 3/4") }
}
pub fn bit_rate(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, f, c) = (modem(cx, &a[0])?, size(cx, &a[1], "Hz")?, code_rate(cx, &a[2])?);
    cx.note(say!("{k} bits in each symbol{c}", k = m.bits() as i64, c = if c < 1.0 { format!(", of which the part {} is data", fig(c)) } else { String::new() }));
    Ok(Out::Done(quantity(f * m.bits() as f64 * c, &RATES)))
}
pub fn symbol_rate(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, f, c) = (modem(cx, &a[0])?, size(cx, &a[1], "bit/s")?, code_rate(cx, &a[2])?);
    let (v, u) = crate::level::best(f / (m.bits() as f64 * c), &HERTZ);
    cx.note(say!("{k} bits in each symbol. A baud, Bd, is one symbol per second", k = m.bits() as i64));
    text(format!("{} {}", fig(v), u.replace("Hz", "Bd")))
}
pub fn occupied(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, r) = (size(cx, &a[0], "Hz")?, num(cx, &a[1])?);
    if !(0.0..=1.0).contains(&r) { return cx.refuse(No::Input, "The roll-off lies from 0 to 1") }
    cx.note("Symbol rate times (1 + roll-off), for pulses in the form of a raised cosine around a carrier. No spectrum has edges as sharp as at a roll-off of 0");
    Ok(Out::Done(quantity(f * (1.0 + r), &HERTZ)))
}
pub fn efficiency(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(2_000_000)?;
    let mut rows = vec![["method", "bits in a symbol", "Eb/N0 for 1 error in 100,000 bits"].map(String::from).to_vec()];
    for m in [Psk(2), Psk(4), Psk(8), Qam(16), Qam(64), Qam(256), Qam(1024)] {
        let (mut lo, mut hi) = (0.0, 60.0);
        for _ in 0..40 { let x = 0.5 * (lo + hi); if rates(&m, m.bits() as f64 * ratio(x)).0 > 1e-5 { lo = x } else { hi = x } }
        rows.push(vec![m.name(), m.bits().to_string(), format!("{} dB", places(hi))]);
    }
    cx.note(TAKEN);
    grid(rows)
}

// ---------- pulses ----------
fn cosine(t: f64, r: f64) -> f64 {
    let sinc = if t.abs() < 1e-9 { 1.0 } else { (PI * t).sin() / (PI * t) };
    let d = 1.0 - (2.0 * r * t).powi(2);
    if d.abs() < 1e-7 { let x = 1.0 / (2.0 * r); return PI / 4.0 * (PI * x).sin() / (PI * x) }
    sinc * (PI * r * t).cos() / d
}
pub fn pulse(cx: &mut Cx, a: &[Expr]) -> R {
    let r = num(cx, &a[0])?;
    if !(0.0..=1.0).contains(&r) { return cx.refuse(No::Input, "The roll-off lies from 0 to 1") }
    let n = cx.fine(400);
    cx.spend(100 * n as u64)?;
    let mut p = Picture::new([-4.3, 4.3], [-0.45, 1.25]).option("axes", Expr::bool(true)).option("stretch", Expr::bool(true));
    for shift in [-1.0, 1.0, 0.0] {
        let line: Vec<[f64; 2]> = (0..=n).map(|k| -4.0 + 8.0 * k as f64 / n as f64).map(|t| [t, cosine(t - shift, r)]).collect();
        p = p.line(line, if shift == 0.0 { "series1" } else { "tint1" }, if shift == 0.0 { 2.5 } else { 1.5 });
    }
    for k in -3..=3 { p = p.disc([k as f64, if k == 0 { 1.0 } else { 0.0 }], 0.05, "bad") }
    let p = p.slider("roll-off", r, [0.0, 1.0], &[("#", Expr::sym("v"))]);
    Ok(Out::Done(p.say(say!("Pulses of a raised cosine with the roll-off {r}, one symbol apart. At the middle of each the others are 0, so they do not disturb each other", r = neat(r))).done()))
}
