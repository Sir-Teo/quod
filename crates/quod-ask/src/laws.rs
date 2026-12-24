//! School physics with units, and radioactive decay with measured half-lives.
use crate::adapt::credit;
use crate::found::*;
use crate::page::*;
use crate::words::*;
use quod_engine::arith::subst;
use quod_engine::{solve, units};
use quod_expr::Expr;
use quod_num::Rat;

/// Quantities: symbol, names, unit of the answer. A symbol may appear in several laws; its meaning is the same in all.
const Q: &[(&str, &str, &str)] = &[
    ("F", "force|net force", "N"), ("m", "mass", "kg"), ("a", "acceleration", "m/s^2"), ("G", "weight", "N"), ("Ek", "kinetic energy", "J"), ("Ep", "potential energy|gravitational potential energy", "J"),
    ("h", "height", "m"), ("p", "momentum", "kg*m/s"), ("W", "work|work done", "J"), ("d", "distance|displacement", "m"), ("t", "time", "s"), ("P", "power|electrical power|electric power", "W"), ("U", "voltage|potential difference", "V"),
    ("i", "current|electric current", "A"), ("R", "resistance", "ohm"), ("rho", "density", "kg/m^3"), ("V", "volume", "m^3"), ("pr", "pressure", "Pa"), ("A", "area", "m^2"), ("v", "velocity|speed|final velocity|final speed", "m/s"),
    ("u", "initial velocity|initial speed", "m/s"), ("En", "energy|rest energy", "J"), ("f", "frequency", "Hz"), ("l", "wavelength", "m"), ("T", "period", "s"), ("k", "spring constant", "N/m"), ("x", "extension|stretch|compression", "m"), ("Es", "elastic potential energy|spring energy", "J"),
    ("r", "radius", "m"), ("L", "length", "m"), ("Fc", "centripetal force", "N"), ("ac", "centripetal acceleration", "m/s^2"), ("n", "amount of substance|moles|amount", "mol"), ("Te", "temperature", "K"), ("C", "charge", "C"),
    ("Qh", "heat|heat energy", "J"), ("cs", "specific heat|specific heat capacity|heat capacity", "J/(kg*K)"), ("dT", "temperature change|change in temperature|temperature difference", "K"),
    ("B", "body mass index|bmi", "kg/m^2"), ("m1", "first mass", "kg"), ("m2", "second mass", "kg"), ("Fg", "gravitational force|gravitational attraction", "N"), ("ve", "escape velocity", "m/s"),
];
/// Name, equation, and the phrases that single the law out when the wanted quantity has several
const LAWS: &[(&str, &str, &str, &str)] = &[
    ("Newton's second law", "F", "m a", ""), ("Weight", "G", "m g", ""), ("Kinetic energy", "Ek", "m v^2/2", ""), ("Potential energy near the ground", "Ep", "m g h", ""), ("Momentum", "p", "m v", ""), ("Work", "W", "F d", ""),
    ("Power", "P", "W/t", ""), ("Electrical power", "P", "U i", ""), ("Ohm's law", "U", "i R", "ohm's law|ohms law"), ("Power in a resistor", "P", "i^2 R", ""), ("Power in a resistor", "P", "U^2/R", ""), ("Density", "rho", "m/V", ""), ("Pressure", "pr", "F/A", ""), ("Speed", "v", "d/t", ""),
    ("Steady acceleration", "v", "u + a t", ""), ("Steady acceleration", "d", "u t + a t^2/2", ""), ("Steady acceleration", "v^2", "u^2 + 2 a d", ""), ("Steady acceleration from rest", "d", "a t^2/2", ""), ("Mass and energy", "En", "m c^2", ""), ("Energy of a photon", "En", "hP f", "photon"), ("Energy of a photon", "En", "hP c/l", "photon"),
    ("Frequency and period", "f", "1/T", ""), ("Waves", "v", "f l", ""), ("Light waves", "c", "f l", "light"), ("Hooke's law", "F", "k x", "hooke's law|spring"), ("Energy of a spring", "Es", "k x^2/2", ""), ("Motion in a circle", "ac", "v^2/r", ""), ("Motion in a circle", "Fc", "m v^2/r", ""),
    ("Period of a pendulum", "T", "2 Pi Sqrt[L/g]", "pendulum"), ("Ideal gas law", "pr V", "n Rg Te", "ideal gas"), ("Charge", "C", "i t", ""), ("Heating", "Qh", "m cs dT", ""), ("Law of gravitation", "Fg", "Gn m1 m2/d^2", ""), ("Body mass index", "B", "m/h^2", "bmi|body mass index"), ("Escape velocity", "ve", "Sqrt[2 Gn m/r]", ""), ("Free fall from rest", "d", "g t^2/2", "fall|falls|falling|drop|dropped"), ("Free fall from rest", "v", "Sqrt[2 g h]", "fall|falls|falling|drop|dropped"),
];
/// Constants that a law brings with it: symbol, SI value, how it is shown
const FIXED: &[(&str, &str, &str)] = &[
    ("g", "9.80665", "Standard gravity, 9.80665 m/s^2, is used"),
    ("c", "299792458", "The speed of light is exactly 299792458 m/s"),
    ("hP", "6.62607015e-34", "The Planck constant is exactly 6.62607015 × 10^-34 J s"),
    ("Rg", "8.31446261815324", "The gas constant is exactly 8.31446261815324 J/(mol K)"),
    ("Gn", "6.67430e-11", "The gravitational constant is measured: 6.67430(15) × 10^-11 m^3/(kg s^2)"),
];
/// Value in SI units and its dimension, as the units module writes it
fn measure(t: &str) -> Option<(Rat, String)> {
    let t = t.trim().trim_end_matches([',', '.', '?']);
    let t = t.strip_prefix("a ").unwrap_or(t);
    if !t.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '(')) {
        return None;
    }
    let c = units::calculate(&t.replace("ohms", "ohm").replace("Ω", "ohm"))?.ok()?;
    Some((c.si.0, c.si.1))
}
fn dimension(u: &str) -> String {
    units::calculate(&format!("1 {u}")).and_then(Result::ok).map_or(String::new(), |c| c.si.1)
}
fn quantity(t: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("a ").trim_start_matches("an ").to_lowercase();
    Q.iter().find(|q| q.1.split('|').any(|n| n == t))
}
/// "mass 5 kg and acceleration 3 m/s^2", "5 kg at 3 m/s", "m = 5 kg, a = 3 m/s^2"
#[allow(clippy::type_complexity)]
fn givens(t: &str) -> Option<Vec<(Option<&'static str>, Rat, String, String)>> {
    const SKIP: &[&str] = &["of", "with", "a", "an", "the", "and", "at", "is", "for", "if", "in", "to", "that", "moving", "travelling", "traveling", "object", "ball", "car", "body", "block", "has", "having", "by", "on", "from", "over", "when", "raised", "held", "speed-of", "accelerating", "accelerated", "under", "through", "across", "flowing", "resistor", "stretched", "=", "given", "box", "stone", "person", "acting", "done", "applied", "pendulum", "spring", "height-of", "off", "ground", "above", "gas", "ideal", "moved", "pushed", "moves", "going", "weighing", "running", "wire", "circuit", "area-of", "dropped", "after", "falling", "falls", "photon", "light", "circle", "wave", "constant", "rest"];
    let mut u = String::new();
    for c in t.chars() {
        if matches!(c, ',' | '=' | ';') { u += &format!(" {c} ") } else { u.push(c) }
    }
    let w: Vec<&str> = u.split_whitespace().filter(|w| *w != "," && *w != ";").collect();
    let mut out: Vec<(Option<&'static str>, Rat, String, String)> = vec![];
    let mut name: Option<&'static str> = None;
    let mut k = 0;
    'next: while k < w.len() {
        for n in (1..=(w.len() - k).min(5)).rev() {
            let s = w[k..k + n].join(" ");
            // "12 V 4 ohm" is two measures, not a product
            if (1..n).any(|j| w[k + j].starts_with(|c: char| c.is_ascii_digit()) && !w[k + j - 1].ends_with(['*', '/', '^'])) {
                continue;
            }
            if let Some((v, d)) = measure(&s) {
                // "2 kg at" does not end in a unit
                if SKIP.contains(&w[k + n - 1]) && n > 1 && !matches!(w[k + n - 1], "a") {
                    continue;
                }
                if d.is_empty() {
                    continue;
                }
                out.push((name.take(), v, d, s));
                k += n;
                continue 'next;
            }
        }
        for n in (1..=(w.len() - k).min(3)).rev() {
            let s = w[k..k + n].join(" ");
            if let Some(q) = quantity(&s) {
                name = Some(q.0);
                k += n;
                continue 'next;
            }
            // m = 5 kg
            if n == 1 && w.get(k + 1) == Some(&"=") {
                if let Some(q) = Q.iter().find(|q| q.0 == s) {
                    name = Some(q.0);
                    k += 2;
                    continue 'next;
                }
            }
        }
        if !SKIP.contains(&w[k].to_lowercase().as_str()) {
            return None;
        }
        k += 1;
    }
    (!out.is_empty()).then_some(out)
}
/// 0 kg in 0 litres have every density, and nobody is 70 m tall.
fn impossible(want: &str, g: &[(Option<&'static str>, Rat, String, String)]) -> Option<String> {
    let of = |unit: &str| g.iter().find(|x| x.2 == unit).map(|x| &x.1);
    if matches!(want, "rho" | "v" | "a" | "P" | "pr") && g.len() == 2 && g.iter().all(|x| x.1.is_zero()) {
        return Some("Nothing divided by nothing is not defined".into());
    }
    let (m, kg) = (of("m")?, of("kg")?);
    (want == "B" && !(*m >= Rat::frac(3, 10) && *m <= Rat::from(3) && *kg >= Rat::frac(1, 2) && *kg <= Rat::from(700))).then(|| format!("Nobody is {} m tall and weighs {} kg. Are the two numbers or their units swapped?", crate::numbers::plain(&crate::numbers::round_to(m, 2)), crate::numbers::plain(&crate::numbers::round_to(kg, 1))))
}
fn formula(t: &str) -> Expr {
    quod_expr::parse(t).unwrap_or_else(|_| Expr::null())
}
fn law(t: &str) -> Option<Result<Found, String>> {
    // F = m a with m = 5 kg ...: the law is what the letters say
    let body = t.trim_start_matches("what is ").trim_start_matches("calculate ").trim_start_matches("find ").trim_start_matches("the ");
    let (body, unit) = match fits(body, "* in *").into_iter().find(|c| units::calculate(&format!("1 {}", c[1])).is_some_and(|r| r.is_ok()) && !c[1].starts_with(|c: char| c.is_ascii_digit()) && quantity(c[0].split(" of ").next().unwrap_or("")).or(quantity(c[0].split(" with ").next().unwrap_or(""))).is_some()) {
        Some(c) => (c[0], Some(c[1])),
        None => (body, None),
    };
    let lo = t.to_lowercase();
    let mut wants: Vec<(&(&str, &str, &str), String, Option<&(&str, &str, &str, &str)>)> = vec![];
    for (p, n) in [("* of|with|for|if|when|given|on|needed|required|done|at|stored *", 0), ("how much * (does|is|has) *", 0), ("* *", 0)] {
        for c in fits(body, p) {
            if let Some(q) = quantity(c[n]) {
                wants.push((q, c[1].into(), None));
            }
        }
    }
    // period of a pendulum of length 1 m; ohm's law 12 V 4 ohm
    for l in LAWS.iter().filter(|l| !l.3.is_empty()) {
        for p in l.3.split('|') {
            if let Some(r) = lo.strip_prefix(p) {
                let k = body.len().saturating_sub(r.len());
                if let Some(q) = Q.iter().find(|q| q.0 == l.1.split(['^', ' ']).next().unwrap_or("")) {
                    wants.push((q, body.get(k..).unwrap_or("").to_string(), Some(l)));
                }
            }
        }
    }
    // F = m a, m = 5 kg, a = 3 m/s^2: the formula is given too
    let first = body.char_indices().find(|(k, c)| c.is_ascii_digit() && body[..*k].trim_end().ends_with('='));
    if let Some(k) = first.map(|f| body[..f.0].trim_end().trim_end_matches('=').trim_end()).and_then(|b| b.rfind([' ', ',']).map(|k| (k, b))) {
        let (head, rest) = (body[..k.0].trim_end_matches([',', ' ']), &body[k.0..]);
        let head = head.strip_suffix(" with").or(head.strip_suffix(" where")).or(head.strip_suffix(" if")).or(head.strip_suffix(" for")).unwrap_or(head);
        let bare = |t: &str| t.chars().filter(|c| !matches!(c, ' ' | '*' | '·' | ',')).collect::<String>();
        for l in LAWS.iter().filter(|l| bare(&format!("{}={}", l.1, l.2)) == bare(head)) {
            if let Some(q) = Q.iter().find(|q| q.0 == l.1) {
                wants.push((q, rest.trim_start_matches([',', ' ']).to_string(), Some(l)));
            }
        }
    }
    for (q, rest, force) in wants {
        let Some(g) = givens(&rest) else { continue };
        // What a number cannot be, whatever formula it goes into
        if let Some(x) = impossible(q.0, &g) {
            return Some(Err(x));
        }
        // The law whose other letters are exactly what is given
        let mut best: Option<(&(&str, &str, &str, &str), Vec<(String, Rat, String)>, &str)> = None;
        for l in LAWS.iter().filter(|l| force.is_none_or(|f| *f == **l)) {
            let e = equals(&formula(l.1), &formula(l.2));
            let vars: Vec<String> = e.variables().iter().map(|v| v.to_string()).filter(|v| !FIXED.iter().any(|f| f.0 == v)).collect();
            if vars.len() != g.len() + 1 {
                continue;
            }
            // Asked by a law's own name, the unknown is whatever is missing
            let named = force.is_some() || l.3.split('|').any(|p| !p.is_empty() && lo.contains(p));
            let mut free: Vec<&String> = vars.iter().collect();
            let mut put = vec![];
            let fits = g.iter().all(|(n, v, d, s)| {
                let hit = free.iter().position(|x| n.map_or(true, |n| n == x.as_str() || same_kind(n, x)) && Q.iter().any(|q| q.0 == x.as_str() && dimension(q.2) == *d));
                hit.map(|k| put.push((free.remove(k).clone(), v.clone(), s.clone()))).is_some()
            });
            let [left] = &free[..] else { continue };
            if !fits || !(left.as_str() == q.0 || same_kind(q.0, left) || force.is_some()) {
                continue;
            }
            // A law picked out by a phrase wins; one that needs a phrase does not come without it
            if !l.3.is_empty() && !named && l.0 != "Ohm's law" && l.0 != "Hooke's law" {
                continue;
            }
            let want = Q.iter().find(|x| x.0 == left.as_str()).map(|x| x.0)?;
            if best.is_none() || named {
                best = Some((l, put, want));
            }
        }
        let Some((l, put, want)) = best else { continue };
        let target = Q.iter().find(|x| x.0 == want)?;
        let e = equals(&formula(l.1), &formula(l.2));
        let mut now = put.iter().fold(e.clone(), |e, (n, v, _)| subst(&e, &Expr::sym(n), &Expr::rat(v.clone())));
        let mut said = vec![];
        for (n, v, w) in FIXED {
            if now.contains(&Expr::sym(n)) {
                let v = quod_expr::parse(&v.replace('e', "*10^")).ok()?;
                now = subst(&now, &Expr::sym(n), &undecimal(&v));
                said.push(*w);
            }
        }
        let x = Expr::sym(want);
        let v = if now.args()[0] == x { neat(&now.args()[1]) } else { solve::solve(&now, &x)?.roots.iter().map(neat).find(is_positive)? };
        // In the unit asked for, exactly
        let (shown, unit) = match unit {
            Some(u) => {
                let c = units::convert(&Rat::one(), target.2, u)?.ok()?;
                (neat(&quod_engine::arith::mul(&v, &Expr::rat(c.value))), c.to)
            }
            None => travel(&put, want).and_then(|u| Some((neat(&quod_engine::arith::mul(&v, &Expr::rat(units::convert(&Rat::one(), target.2, &u)?.ok()?.value))), u))).unwrap_or((v.clone(), target.2.replace("ohm", "Ω"))),
        };
        let measured = said.iter().any(|s| s.contains("measured"));
        let line = short(&shown, if measured { 5 } else { 10 });
        let name = target.1.split('|').next().unwrap_or("");
        let given = put.iter().map(|(n, _, s)| format!("{} {s}", Q.iter().find(|q| q.0 == n).map_or("", |q| q.1.split('|').next().unwrap_or("")))).collect::<Vec<_>>().join(" and ");
        let mut p = Found::new("physics", format!("{name} from {given}")).answer(&capital(name), vec![format!("{line} {}", unit.replace("m/s^2", "m/s²").replace('*', " ")).into()], if measured { Grade::DERIVED } else { Grade::EXACT }, if measured { "Worked out from the formula shown and a measured constant" } else if shown.as_rat().is_some_and(|r| all_digits(&r, 10)) { "Exact arithmetic with the formula shown and the definitions of the units" } else { "Exact arithmetic with the formula shown and the definitions of the units, rounded to 10 digits at the end" });
        let a = p.answer.as_mut().unwrap();
        a.value = Some(shown.clone());
        let letters = e.variables().iter().filter_map(|v| Q.iter().find(|q| v.is_sym(q.0)).map(|q| format!("{} is the {}", q.0, q.1.split('|').next().unwrap_or("")))).collect::<Vec<_>>().join(", ");
        p = p.steps(vec![Step { math: Some(Piece::from(&e)), ..Step::new(l.0, "") }, Step::words(letters), Step::new("Put the numbers in, in SI units", Piece::from(&now)), Step::new("Work it out", format!("{want} = {} {}", short(&v, 10), target.2))]);
        for s in said {
            p = p.as_usual(s);
        }
        if measured {
            if let Some(Ok(f)) = quod_facts::ask("gravitational constant") {
                if let Some(r) = f.receipts.first() {
                    p = p.card("sources", "Sources", Body::Sources(vec![credit(&r.claim, &r.value, &r.valid, &r.source)]));
                }
            }
        }
        return Some(Ok(p));
    }
    None
}
/// 120 km in 2 hours is a speed in km/h, 60 mph for 3 hours a distance in miles
fn travel(put: &[(String, Rat, String)], want: &str) -> Option<String> {
    let [a, b] = put else { return None };
    let unit = |n: &str| [a, b].into_iter().find(|p| p.0 == n).map(|p| p.2.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ' ' | ',' | '-')));
    let short = |u: &str| match u {
        "hours" | "hour" | "hr" | "hrs" => "h".to_string(),
        "seconds" | "second" | "sec" => "s".into(),
        "minutes" | "minute" | "mins" => "min".into(),
        "miles" | "mile" => "mi".into(),
        "meters" | "metres" | "meter" | "metre" => "m".into(),
        "kilometers" | "kilometres" => "km".into(),
        u => u.into(),
    };
    let speed = |u: &str| match u {
        "mph" => Some(("mi".to_string(), "h".to_string())),
        "kph" => Some(("km".into(), "h".into())),
        u => u.split_once('/').map(|(d, t)| (short(d), short(t))),
    };
    match want {
        "v" => Some(format!("{}/{}", short(unit("d")?), short(unit("t")?))).map(|u| if u == "mi/h" { "mph".into() } else { u }),
        "d" => speed(unit("v")?).map(|s| s.0).filter(|_| unit("t").is_some()),
        "t" => speed(unit("v")?).map(|s| s.1).filter(|_| unit("d").is_some()),
        _ => None,
    }
}
/// Words that mean the same measure in different laws
fn same_kind(a: &str, b: &str) -> bool {
    const SAME: &[&[&str]] = &[&["d", "h", "x", "L", "l", "r"], &["F", "G", "Fc"], &["En", "Ek", "Ep", "Es", "W", "Qh"], &["m", "m1", "m2"], &["a", "ac"], &["v", "u"], &["T", "t"]];
    // Only lengths and masses may stand in for one another as given values
    (a, b) == ("G", "m") || SAME[0].contains(&a) && SAME[0].contains(&b) && matches!((a, b), ("d", "h") | ("h", "d") | ("d", "x") | ("L", "l") | ("d", "r") | ("L", "r")) || SAME[3].contains(&a) && SAME[3].contains(&b) || SAME[5].contains(&a) && SAME[5].contains(&b) && a == "v" && b == "u"
}

// ---------- half-lives ----------
const TABLE: &str = include_str!("../data/half-lives.tsv");
struct Isotope {
    name: &'static str,
    half: Rat,
    error: Rat,
    unit: &'static str,
}
fn isotope(t: &str) -> Option<Isotope> {
    let t = t.trim().trim_start_matches("the ").to_lowercase();
    let t = match t.as_str() {
        "tritium" => "h-3".to_string(),
        "radiocarbon" => "c-14".into(),
        t => t.replace(' ', "-"),
    };
    let find = |sym: &str, a: &str| TABLE.lines().find(|l| l.split('\t').next().is_some_and(|n| n.eq_ignore_ascii_case(&format!("{sym}-{a}"))));
    let (l, r) = match t.rsplit_once('-') {
        Some((l, r)) => (l.to_string(), r.to_string()),
        // c14 and 14c
        None => {
            let k = t.find(|c: char| c.is_ascii_digit())?;
            if k == 0 { let k = t.find(|c: char| c.is_alphabetic())?; (t[k..].into(), t[..k].into()) } else { (t[..k].into(), t[k..].into()) }
        }
    };
    let sym = quod_facts::element(&l).map_or(l.clone(), |e| e.symbol.to_string());
    let c: Vec<&'static str> = find(&sym, &r)?.split('\t').collect();
    Some(Isotope { name: c[0], half: Rat::parse(c[3])?, error: Rat::parse(c[4])?, unit: c[5] })
}
const TIMES: &[(&str, &str, &str)] = &[
    ("ns", "nanoseconds", "0.000000001"), ("us", "microseconds", "0.000001"), ("ms", "milliseconds", "0.001"), ("s", "seconds", "1"), ("m", "minutes", "60"), ("h", "hours", "3600"), ("d", "days", "86400"),
    ("y", "years", "31557600"), ("ky", "thousand years", "31557600000"), ("My", "million years", "31557600000000"), ("Gy", "billion years", "31557600000000000"), ("Py", "× 10^15 years", "31557600000000000000000"), ("Ey", "× 10^18 years", "31557600000000000000000000"), ("Yy", "× 10^24 years", "31557600000000000000000000000000"),
];
impl Isotope {
    fn seconds(&self) -> Option<Rat> {
        Some(&self.half * &Rat::parse(TIMES.iter().find(|t| t.0 == self.unit)?.2)?)
    }
    fn text(&self) -> String {
        let k = if self.unit == "ky" { Rat::from(1000) } else { Rat::one() };
        let word = if self.unit == "ky" { "years" } else { TIMES.iter().find(|t| t.0 == self.unit).map_or("", |t| t.1) };
        let p = |r: &Rat| crate::numbers::plain(&(r * &k));
        let half = if self.unit == "ky" { p(&self.half) } else { TABLE.lines().find(|l| l.starts_with(&format!("{}\t", self.name))).and_then(|l| l.split('\t').nth(3)).unwrap_or("").to_string() };
        format!("{half} ± {} {word}", p(&self.error))
    }
    fn credit(&self) -> Body {
        Body::Sources(vec![Credit {
            claim: format!("half-life of {}", self.name),
            value: self.text(),
            valid: "NUBASE2020".into(),
            source: "Kondev, Wang, Huang, Naimi, Audi: The NUBASE2020 evaluation of nuclear physics properties, Chinese Physics C 45 (2021) 030001".into(),
            licence: "CC BY 3.0".into(),
            url: "https://www-nds.iaea.org/amdc/".into(),
            retrieved: "2026-12-23".into(),
        }])
    }
}
fn decay(t: &str) -> Option<Result<Found, String>> {
    let t = &t.replace("half-life", "half life").replace("Half-life", "half life");
    // How old something is, from what is left
    if let Some(r) = try_fit(t, &["(a|the) (sample) (with) (a|the) half life (of|is|=) * (and|with) (if|when) * (is) left|remaining|remains (,) (how|what) (is) (old|long|much|the) (time|age) (is|has) (passed|it|the) (sample|passed)", "(a|the) half life (of|is|=) * time|years|days|hours until|for (only) * (is) left|remaining|remains", "carbon|radiocarbon|c-14|carbon-14 dating (,) (with|for|if|when) * (is) left|remaining|remains (,) (how) (old) (is) (it)"], |c| {
        let (half, left) = if c.len() == 2 { (c[0].trim_end_matches(','), c[1]) } else { ("", c[0]) };
        let p = Rat::parse(left.split_once('%').filter(|(_, r)| matches!(r.trim(), "" | "of the carbon-14" | "of the c-14" | "of the carbon" | "carbon-14" | "of it"))?.0.trim())?;
        if p <= Rat::zero() || p > Rat::from(100) {
            return Some(Err("What is left has to be between 0% and 100%".into()));
        }
        let k = (100.0 / p.to_f64()).log2();
        let carbon = isotope("c-14").filter(|_| half.is_empty());
        let (n, unit) = match &carbon {
            Some(_) => (Rat::from(5700), "years"),
            None => { let (n, u) = half.split_once(' ')?; let n = Rat::parse(n)?; if dimension(u) != dimension("s") { return None } (n, u) }
        };
        let age = n.to_f64() * k;
        let shown = if (k - k.round()).abs() < 1e-12 { crate::numbers::plain(&(&n * &Rat::from(k.round() as i64))) } else { crate::depth::tidy_float(&format!("{age:.4e}")) };
        let why = if carbon.is_some() { "Worked out from the measured half-life with the law of radioactive decay" } else { "Worked out from the half-life given with the law of radioactive decay" };
        let mut f = Found::new("physics", format!("the time until {}% is left, with a half-life of {} {unit}", crate::numbers::plain(&p), crate::numbers::plain(&n))).answer("Time passed", vec![format!("{}{shown} {unit}", if (k - k.round()).abs() < 1e-12 { "" } else { "≈ " }).into()], Grade::DERIVED, why);
        if let Some(c) = &carbon {
            f = f.as_usual(format!("The half-life of carbon-14 is {}", c.text())).note("Laboratories correct such an age for the carbon-14 in the air of that time, so a real date can differ.").card("sources", "Sources", c.credit());
        }
        Some(Ok(f.steps(vec![Step::new("Number of half-lives", format!("log2(100/{}) = {}", crate::numbers::plain(&p), crate::depth::tidy_float(&format!("{k:.4e}")))), Step::new("Times the half-life", format!("{} {unit}", crate::numbers::plain(&n)))])))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what) (is) (the) half life of *", "* half life"], |c| {
        let Some(s) = isotope(c[0]) else {
            let w = c[0].trim();
            return Some(Err(if w.chars().any(|c| c.is_ascii_digit()) { format!("There is no half-life for {w} in the table used here: it may be stable, or too short-lived to be listed") } else { format!("Which isotope of {w}? Give its mass number, as in carbon-14") }));
        };
        let steady = s.seconds()?;
        let mut p = Found::new("physics", format!("half-life of {}", s.name)).answer("Half-life", vec![s.text().into()], Grade::SOURCED, "Measured, with the uncertainty of the evaluation it is taken from");
        p.answer.as_mut().unwrap().value = Some(Expr::rat(steady.clone()));
        let (_, word, _) = TIMES.iter().find(|t| t.0 == s.unit)?;
        let ln2 = std::f64::consts::LN_2;
        let rows: Vec<Vec<String>> = (1..=5).map(|n| vec![format!("{} {word}", crate::numbers::plain(&(&s.half * &Rat::from(n)))), format!("{}%", crate::numbers::plain(&(Rat::from(100) / Rat::from(1 << n))))]).collect();
        Some(Ok(p.rows("properties", "Also", vec![Row::new("Mean lifetime", format!("{:.4} {word}", s.half.to_f64() / ln2), Grade::DERIVED), Row::new("Decay constant", format!("{} per second", format!("{:.4e}", ln2 / steady.to_f64()).replace('e', " × 10^")), Grade::DERIVED)]).table("What is left", &["after", "left"], rows).card("sources", "Sources", s.credit())))
    }) {
        return Some(r);
    }
    try_fit(t, &["how much (of) * (of) * is|will|remains|are (be) (left|remaining|remain) after *", "(how) (much) (of) * (of) * after * of decay"], |c| {
        let s = isotope(c[1])?;
        let (n, _) = measure(c[2])?;
        let k = &n / &s.seconds()?;
        let start = c[0].trim().trim_start_matches("a ");
        let start = start.strip_suffix(" sample").unwrap_or(start).trim_end_matches(" of").to_string();
        let cut = start.find(|c: char| !c.is_ascii_digit() && c != '.')?;
        let v = Rat::parse(&start[..cut])?;
        let left = v.to_f64() * 0.5f64.powf(k.to_f64());
        let u = start[cut..].trim();
        let mut p = Found::new("physics", format!("{start} of {} after {}", s.name, c[2])).answer("Left over", vec![format!("about {} {u}", crate::depth::tidy_float(&format!("{left:.3e}"))).trim_end().to_string().into()], Grade::DERIVED, "Worked out from the measured half-life with the law of radioactive decay");
        p = p.steps(vec![Step::new("The half-life", s.text()), Step::new("Number of half-lives", format!("{:.5}", k.to_f64())), Step::new("Halve that many times", format!("{} * (1/2)^{:.5}", crate::numbers::plain(&v), k.to_f64()))]).card("sources", "Sources", s.credit());
        Some(Ok(p))
    })
}
/// What a scale would show elsewhere, from the table of the planets.
fn elsewhere(t: &str) -> Option<Result<Found, String>> {
    try_fit(t, &["(what|find) (is|would) (be) (the|my) weight (of) * on (the) (planet) *", "(what|find) (is) (the) weight on (the) (planet) * of (a|an) *", "(how) (much) (would|does|will) (a|an) * (person|object) weigh on (the) (planet) *", "(what) (would|does|will) (a|an) * (person|object) weigh on (the) (planet) *"], |c| {
        let (what, body) = if measure(c[0].trim_end_matches(" person").trim_end_matches(" object")).is_some() { (c[0], c[1]) } else { (c[1], c[0]) };
        let what = what.trim_end_matches(" person").trim_end_matches(" object");
        let (m, d) = measure(what)?;
        if d != "kg" {
            return None;
        }
        let a = quod_facts::ask(&format!("surface gravity of {body}"))?.ok()?;
        let g = a.value.as_ref().filter(|v| v.unit == "m/s^2")?.mid.clone();
        let f = &m * &g;
        let feels = &f / &Rat::parse("9.80665")?;
        let n = |r: &Rat| short(&Expr::rat(r.clone()), 4);
        let place = a.reading.trim_start_matches("surface gravity of ").to_string();
        let mut p = crate::adapt::from_facts(a);
        p.reading.text = format!("weight of {what} on {place}");
        p = p.answer("Weight", vec![format!("{} N, what {} kg weigh on Earth", n(&f), n(&feels)).into()], Grade::DERIVED, "Worked out from the measured gravity at the surface");
        p.answer.as_mut().unwrap().value = Some(Expr::rat(f));
        p.reading.conventions.push("Weight is mass times gravity; Earth stands for the standard gravity, 9.80665 m/s^2".into());
        Some(Ok(p.steps(vec![Step::new(format!("Mass times the gravity of {place}"), format!("{} * {} = {}", n(&m), n(&g), n(&(&m * &g))))])))
    })
}
/// pH of strong acids and bases, which give away all their hydrogen
fn acidity(t: &str) -> Option<Found> {
    try_fit(t, &["(what|find) (is) (the) ph of (a) * m|mol/l|mol/L|molar (solution) (of) hcl|hno3|hbr|hi|hclo4|naoh|koh|lioh"], |c| {
        let v = undecimal(&constant(c[0])?);
        let name = t.trim_end_matches('?').rsplit(' ').next()?.to_string();
        let base = name.to_lowercase().ends_with("oh");
        // Water itself adds to weaker solutions, and strong ones do not follow the simple formula
        if !quod_engine::numeric::real(&v).is_some_and(|v| (1e-6..=1.0).contains(&v)) {
            return None;
        }
        let p = neat(&quod_engine::arith::neg(&Expr::call("Log", vec![Expr::from(10i64), v.clone()])));
        let ph = if base { neat(&quod_engine::arith::sub(&Expr::from(14i64), &p)) } else { p.clone() };
        let d = quod_engine::numeric::real(&ph)?;
        let mut f = Found::new("chemistry", format!("pH of a solution of {} mol/L {name}", c[0])).answer("pH", vec![format!("{:.2}", d).into()], Grade::DERIVED, "The definition of pH, for an acid or base that is completely split up").value(&ph);
        f = f.as_usual(format!("{name} is a strong {}, so it is taken to be completely split up", if base { "base" } else { "acid" })).as_usual("The solution is at 25 °C and ideal");
        Some(f.steps(vec![if base { Step::new("pOH is minus the logarithm of the concentration, and pH + pOH = 14", format!("14 - {p} = {ph}")) } else { Step::new("Minus the logarithm of the concentration", format!("-log10({}) = {ph}", c[0])) }]))
    })
}
pub fn read(t: &str) -> Reply {
    if let Some(r) = elsewhere(t) {
        return Some(r);
    }
    if let Some(f) = acidity(t) {
        return Some(Ok(f));
    }
    if t.to_lowercase().contains("half") || t.contains("left after") || t.contains("remain") || t.contains(" dating") {
        if let Some(r) = decay(t) {
            return Some(r);
        }
    }
    law(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t) {
            Some(Ok(f)) => f.answer.unwrap().lines[0].text.clone(),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn physics() {
        for (q, a) in [
            ("force with mass 5 kg and acceleration 3 m/s^2", "15 N"),
            ("kinetic energy of a 2 kg ball at 3 m/s", "9 J"),
            ("kinetic energy of 1000 kg car moving at 72 km/h", "200000 J"),
            ("potential energy of 2 kg at 10 m", "196.133 J"),
            ("weight of 10 kg", "98.0665 N"),
            ("momentum of 3 kg at 4 m/s", "12 kg m/s"),
            ("ohm's law 12 V 4 ohm", "3 A"),
            ("F = ma m=5 kg a=3 m/s^2", "15 N"),
            ("body mass index 70 kg 1.75 m", "22.85714286 kg/m^2"),
            ("speed if 120 km in 2 hours", "60 km/h"),
            ("weight of 70 kg on Mars", "259.7 N, what 26.48 kg weigh on Earth"),
            ("current with voltage 12 V and resistance 4 ohm", "3 A"),
            ("pressure of 100 N on 2 m^2", "50 Pa"),
            ("density of 10 kg with volume 2 m^3", "5 kg/m^3"),
            ("period of a pendulum of length 1 m", "2.006409293 s"),
            ("energy of mass 1 kg", "89875517873681764 J"),
            ("half life of carbon-14", "5700 ± 30 years"),
            ("half-life of uranium 238", "4.463 ± 0.003 billion years"),
            ("half life of iodine", "! Which isotope of iodine? Give its mass number, as in carbon-14"),
            ("how much of 100 g of iodine-131 is left after 8 days", "about 50.11 g"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
}
