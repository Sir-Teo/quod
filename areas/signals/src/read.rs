//! What people type for a signal: samples, a rate, and the wish for a filter in one line.
use quod_area::series::{Clock, Series};
use quod_area::{fold, say, unit, Cx, No, R};
use quod_expr::Expr;

pub fn num(e: &Expr) -> Option<f64> {
    quod_area::draw::num(e)
}
pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![s(k), v])
}
pub fn real(x: f64) -> Expr {
    if x.fract() == 0.0 && x.abs() < 1e15 { Expr::from(x as i64) } else { Expr::real(x) }
}
/// Without the rounding behind the last sure place of the largest number.
pub fn clean(v: &mut [f64]) {
    let most = v.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
    quod_area::forms::clean(v, most);
}
pub fn hertz(x: f64) -> Expr {
    Expr::call("Quantity", vec![real(x), s("Hz")])
}
/// 1200 Hz is 1.2 kHz.
pub fn said_hertz(x: f64) -> String {
    let f = quod_area::forms::figure;
    match x.abs() { a if a >= 1e9 => format!("{} GHz", f(x / 1e9)), a if a >= 1e6 => format!("{} MHz", f(x / 1e6)), a if a >= 1e3 => format!("{} kHz", f(x / 1e3)), a if a >= 1.0 || a == 0.0 => format!("{} Hz", f(x)), _ => format!("{} mHz", f(x * 1e3)) }
}
/// In Hz of a quantity, or a plain number.
pub fn per_second(e: &Expr) -> Option<f64> {
    num(e).or_else(|| { let u = unit::of(e).filter(|u| Some(u.dim) == unit::unit("Hz").map(|h| h.dim) && u.pi == 0)?; Some(num(e.args().first()?)? * u.factor.to_f64()) })
}
/// 1, 2, 3, 4; 1 2 3 4; {1, 2, 3, 4}; [1, 2, 3, 4]
pub fn samples(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('−', "-");
    let t = t.trim().trim_start_matches("the ").trim_start_matches("list ").trim_start_matches("signal ").trim_start_matches("samples ").trim();
    let t = t.strip_prefix("c(").map_or(t, |_| &t[1..]);
    let t = match t.as_bytes() { [b'(', .., b')'] | [b'[', .., b']'] | [b'{', .., b'}'] => &t[1..t.len() - 1], _ => t };
    let t = t.replace(", and ", ", ").replace(" and ", ", ");
    let v: Vec<Expr> = if t.contains([',', ';']) { t.split([',', ';']).map(|p| unit::exact(p.trim())).collect::<Option<_>>()? } else { t.split_whitespace().map(unit::exact).collect::<Option<_>>()? };
    Some(Expr::list(v)).filter(is_samples)
}
pub fn is_samples(e: &Expr) -> bool {
    e.head_name() == Some("TimeSeries") || e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| num(&x).is_some()))
}
pub fn said_samples(e: &Expr) -> String {
    if !e.is_list() { return e.to_string() }
    let v: Vec<String> = (0..e.len().min(9)).filter_map(|k| e.at(k)).map(|x| num(&x).map_or(x.to_string(), |v| v.to_string())).collect();
    if e.len() > 9 { format!("{}, ... ({} values)", v.join(", "), e.len()) } else { v.join(", ") }
}
/// 1, 2, 3 and 4, 5, 6; {1, 2}, {3, 4}
pub fn two(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let cut = [" and ", " with ", " by ", " * ", ";"].iter().find_map(|w| t.split_once(w)).or_else(|| { let k = t.find([']', '}', ')'])?; t[k + 1..].trim_start().strip_prefix(',').map(|r| (&t[..=k], r)) })?;
    let one = |t: &str| samples(t).or_else(|| unit::exact(t.trim().trim_matches(['{', '}', '[', ']', '(', ')'])).map(|x| Expr::list(vec![x])));
    Some(Expr::list(vec![one(cut.0)?, one(cut.1)?])).filter(is_two)
}
pub fn is_two(e: &Expr) -> bool {
    let ok = |k: usize| e.at(k).is_some_and(|l| l.head_name() == Some("TimeSeries") || l.is_list() && !l.is_empty() && (0..l.len()).all(|k| l.at(k).is_some_and(|x| num(&x).is_some())));
    e.is_list() && e.len() == 2 && ok(0) && ok(1)
}
/// The numbers of a signal, and how many there are in a second or in one step, if it says so itself.
pub fn open(cx: &mut Cx, e: &Expr) -> R<(Vec<f64>, Option<f64>)> {
    cx.spend(30 * e.len() as u64)?;
    if e.is_list() { return Ok(((0..e.len()).filter_map(|k| num(&e.at(k)?)).collect(), None)) }
    let Some(t) = Series::of(e) else { return cx.refuse(No::Input, "This series has values that are no numbers") };
    if t.values.iter().any(|v| v.is_nan()) { return cx.refuse(No::Input, "This series has gaps. A spectrum or a filter needs a value at every step") }
    let Some(step) = t.step else { return cx.refuse(No::Input, "The times of this series are not evenly spaced, and a spectrum or a filter needs that") };
    let second = match &t.clock { Clock::Date => Some(86400.0), Clock::Number(u) if u.is_empty() => None, Clock::Number(u) => unit::unit(u).map(|u| u.factor.to_f64()) };
    Ok((t.values, second.map(|u| 1.0 / (step * u))))
}
/// The rate of a call: the one that was given, or that of the series. 0 stands for none.
pub fn rate(cx: &mut Cx, given: Option<&Expr>, own: Option<f64>) -> R<Option<f64>> {
    let r = given.and_then(per_second).filter(|r| *r != 0.0);
    if r.is_some_and(|r| r < 0.0) { return cx.refuse(No::Input, "The sampling rate is above 0: so many values in a second") }
    match (r, own) {
        (Some(a), Some(b)) if (a - b).abs() > 1e-6 * b => cx.refuse(No::Input, say!("The series itself has {own} values per second, and not {given}", own = quod_area::forms::figure(b), given = quod_area::forms::figure(a))),
        (a, b) => Ok(a.or(b)),
    }
}
pub fn same(e: &Expr, v: Vec<f64>) -> Expr {
    if e.is_list() { Expr::reals(v) } else { let u = e.args().get(2).and_then(|a| quod_area::forms::said(a, "unit")).and_then(Expr::as_str).unwrap_or("").to_string(); Series::with(e, v, &u) }
}

// ---------- names ----------
pub const TYPES: &[(&str, &str)] = &[("low pass", "low pass|lowpass|high cut|highcut|treble cut"), ("high pass", "high pass|highpass|low cut|lowcut|rumble"), ("band pass", "band pass|bandpass"), ("band stop", "band stop|bandstop|band reject|bandreject|notch|hum")];
pub const KINDS: &[(&str, &str)] = &[("butterworth", "butterworth|butter|maximally flat"), ("chebyshev 2", "chebyshev 2|chebyshev ii|chebyshev type 2|chebyshev type ii|inverse chebyshev|cheby2|chebyshev2"), ("chebyshev", "chebyshev 1|chebyshev i|chebyshev type 1|chebyshev type i|chebyshev|chebychev|tschebyscheff|cheby1|chebyshev1")];
fn pick(t: &str, of: &'static [(&'static str, &'static str)]) -> Option<Expr> {
    let t = fold(t.trim()).replace('-', " ");
    let t = t.trim_start_matches("a ").trim_end_matches(" filter");
    of.iter().find(|n| n.1.split('|').any(|w| w == t)).map(|n| s(n.0))
}
pub fn type_of(t: &str) -> Option<Expr> { pick(t, TYPES) }
pub fn kind_of(t: &str) -> Option<Expr> { pick(t, KINDS) }
pub fn is_type(e: &Expr) -> bool { e.as_str().is_some_and(|t| TYPES.iter().any(|n| n.0 == t)) }
pub fn is_kind(e: &Expr) -> bool { e.as_str().is_some_and(|t| KINDS.iter().any(|n| n.0 == t)) }
/// A number is one in hertz, as the rate is.
fn is_hertz(e: &Expr) -> bool { per_second(e).is_some_and(|f| f > 0.0) }
pub fn is_edges(e: &Expr) -> bool {
    is_hertz(e) || e.is_list() && e.len() == 2 && e.args().iter().all(is_hertz) && per_second(&e.args()[0]) < per_second(&e.args()[1])
}
pub fn edges(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    if let Some((a, b)) = [" to ", " and ", "-", "–"].iter().find_map(|w| t.split_once(w)) {
        let b1 = unit::read(b.trim())?;
        // 300 to 3400 Hz
        let a1 = unit::read(a.trim()).or_else(|| Some(Expr::call("Quantity", vec![unit::exact(a.trim())?, b1.args().get(1)?.clone()])))?;
        return Some(Expr::list(vec![a1, b1])).filter(is_edges);
    }
    unit::read(&t).filter(is_hertz)
}
pub fn said_edges(e: &Expr) -> String {
    if e.is_list() { e.args().iter().filter_map(per_second).map(said_hertz).collect::<Vec<_>>().join(" to ") } else { per_second(e).map_or(String::new(), said_hertz) }
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    TYPES.iter().for_each(|n| n.1.split('|').for_each(&mut *f));
    ["hum", "noise", "mains"].into_iter().for_each(f)
}
/// "butterworth low pass filter of order 4, 1 kHz, sampled at 8 kHz": the call that it stands for. A word without a meaning
/// here makes it another question.
pub fn wish(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace([',', ':', '='], " ").replace('–', "-").replace("cut-off", "cutoff").replace("cut off", "cutoff").replace("-pole", " pole").replace("-order", " order");
    let t = t.trim_start_matches("design ").trim_start_matches("make ").trim_start_matches("i need ").trim_start_matches("coefficients of ").trim_start_matches("coefficients for ");
    // "remove 50 Hz hum" is a notch
    let hum = ["remove ", "get rid of ", "filter out "].iter().find_map(|w| t.strip_prefix(w)).filter(|r| [" hum", " noise", " mains"].iter().any(|w| r.contains(w)));
    let hum = hum.map(|r| format!("notch filter {}", r.split_whitespace().filter(|w| !["the", "a", "hum", "noise", "mains", "from", "signal"].contains(w)).collect::<Vec<_>>().join(" ")));
    let t = hum.as_deref().unwrap_or(t);
    // "49-51 Hz" is a band, and "-100 Hz" is no frequency
    if t.char_indices().any(|(k, c)| c == '-' && (k == 0 || t[..k].ends_with(' ')) && t[k + 1..].starts_with(|c: char| c.is_ascii_digit())) { return None }
    let mut t = format!(" {} ", t.replace('-', " ").split_whitespace().collect::<Vec<_>>().join(" "));
    let mut take = |of: &'static [(&'static str, &'static str)]| {
        let (n, w) = of.iter().flat_map(|n| n.1.split('|').map(move |w| (n.0, w))).filter(|w| t.contains(&format!(" {} ", w.1))).max_by_key(|w| w.1.len())?;
        t = t.replacen(&format!(" {w} "), " ", 1);
        Some(n)
    };
    let kind = take(KINDS);
    let ty = take(TYPES)?;
    let w: Vec<&str> = t.split_whitespace().collect();
    let (mut order, mut edges, mut rate, mut db, mut pass, mut stop) = (None, vec![], None, vec![], None, None);
    let (mut near, mut k) = ("", 0);
    let hz = |n: &str, u: &str| Some(Expr::call("Quantity", vec![unit::exact(n)?, s(match u { "hz" => "Hz", "khz" => "kHz", "mhz" => "MHz", _ => return None })]));
    const ORDERS: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    while k < w.len() {
        let x = w[k];
        if let Some(n) = ORDERS.iter().position(|o| *o == x).filter(|_| w.get(k + 1) == Some(&"order")) { order = Some(Expr::from(n as i64 + 1)); k += 2; continue }
        let next = w.get(k + 1).copied().unwrap_or("");
        let digits = x.len() - x.trim_end_matches(|c: char| c.is_alphabetic()).len();
        let (n, tail) = x.split_at(x.len() - digits);
        let mut f = None;
        if unit::exact(n).is_some() {
            if tail.is_empty() {
                match next {
                    "hz" | "khz" | "mhz" => { f = hz(x, next); k += 1; }
                    "db" => { db.push(unit::exact(x)?); k += 1; }
                    "order" | "pole" | "poles" => { order = unit::exact(x); k += 1; }
                    // 300 to 3400 Hz
                    "to" | "and" if ["hz", "khz", "mhz"].contains(w.get(k + 3)?) => f = hz(x, w[k + 3]),
                    _ if near == "order" => { order = unit::exact(x); }
                    // 44100 as a rate, with no unit behind it
                    _ if near == "rate" => rate = Some(Expr::call("Quantity", vec![unit::exact(x)?, s("Hz")])),
                    _ => return None,
                }
            } else {
                match tail { "hz" | "khz" | "mhz" => f = hz(n, tail), "db" => db.push(unit::exact(n)?), "st" | "nd" | "rd" | "th" if next == "order" => { order = unit::exact(n); k += 1; } _ => return None }
            }
            if let Some(f) = f {
                match near { "rate" => rate = Some(f), "pass" if pass.is_none() && stop.is_none() || near == "pass" && pass.is_none() => pass = Some(f), "stop" => stop = Some(f), _ => edges.push((f, near == "at")) }
                near = "";
            }
        } else {
            match x {
                "order" => near = "order",
                "fs" | "sampling" | "sample" | "sampled" | "samples" | "rate" | "samplerate" => near = "rate",
                "pass" | "passes" | "passband" | "keep" => near = "pass",
                "stop" | "stops" | "stopband" | "block" => near = "stop",
                "at" | "for" => if near.is_empty() { near = "at" },
                "a" | "an" | "the" | "of" | "with" | "to" | "and" | "from" | "up" | "digital" | "iir" | "filter" | "filters" | "cutoff" | "corner" | "frequency" | "is" | "edge" | "ripple" | "attenuation" | "down" | "above" | "below" | "that" | "which" | "signal" | "audio" | "coefficients" => {}
                _ => return None,
            }
        }
        k += 1;
    }
    // 1 kHz at 8 kHz: what stands behind the last "at" is the rate
    if rate.is_none() && edges.len() + usize::from(pass.is_some()) + usize::from(stop.is_some()) > 1 && edges.last().is_some_and(|e| e.1) { rate = edges.pop().map(|e| e.0) }
    let mut edges: Vec<Expr> = edges.into_iter().map(|e| e.0).collect();
    let rate = rate.unwrap_or_else(|| Expr::from(0));
    let mut a = vec![s(ty)];
    if let (Some(p), Some(q)) = (pass, stop) {
        if !edges.is_empty() || order.is_some() || db.len() > 2 { return None }
        a.extend([p, q, rate]);
        if let Some(k) = kind { a.push(s(k)) }
        let small = |a: &&Expr| num(a).unwrap_or(0.0) <= 5.0;
        if let Some(r) = db.iter().find(small) { a.push(Expr::call("Rule", vec![Expr::sym("Ripple"), r.clone()])) }
        if let Some(r) = db.iter().find(|x| !small(x)) { a.push(Expr::call("Rule", vec![Expr::sym("Attenuation"), r.clone()])) }
        return Some(Expr::call("FilterFor", a));
    }
    if let [a, b] = &mut edges[..] { if per_second(a) > per_second(b) { std::mem::swap(a, b) } }
    let edge = match &edges[..] { [f] => f.clone(), [_, _] => Expr::list(edges.clone()), _ => return None };
    if !is_edges(&edge) || db.len() > 1 { return None }
    a.extend([edge, rate, order.unwrap_or_else(|| Expr::from(4)), s(kind.unwrap_or("butterworth"))]);
    if let Some(r) = db.first() { a.push(Expr::call("Rule", vec![Expr::sym(if kind == Some("chebyshev 2") { "Attenuation" } else { "Ripple" }), r.clone()])) }
    Some(Expr::call("FilterDesign", a))
}
pub fn said_wish(e: &Expr) -> String {
    let a = e.args();
    let word = |k: usize| a.get(k).and_then(Expr::as_str).unwrap_or("").to_string();
    let rate = |k: usize| a.get(k).and_then(per_second).filter(|r| *r > 0.0).map_or(", without a sampling rate".into(), |r| format!(", sampled at {}", said_hertz(r)));
    match e.head_name() {
        Some("FilterDesign") if a.len() > 4 => format!("a {} {} filter of order {}, {}{}", word(4), word(0), a[3], said_edges(&a[1]), rate(2)),
        Some("FilterFor") if a.len() > 3 => format!("the smallest {} filter that passes {} and stops {}{}", word(0), said_edges(&a[1]), said_edges(&a[2]), rate(3)),
        _ => a.get(1).and_then(|r| quod_area::forms::said(r, "Says")).and_then(Expr::as_str).map_or_else(|| e.to_string(), String::from),
    }
}
