//! Units as Mathematica writes them, `"Kilonewtons"/"Meters"` and `"MetersPerSecondSquared"`, in the short symbols of
//! the table of units: `kN/m` and `m/s^2`.
use quod_area::unit::table::{PREFIXES, UNITS};
use quod_area::unit::unit;
use quod_expr::{sym, Expr};
use quod_num::Rat;

/// The symbol for a name in small letters, `kN` for `kilonewtons`. Days, weeks and years are better read as words.
fn symbol(name: &str) -> Option<String> {
    let find = |n: &str| UNITS.iter().find(|u| u.1.split(' ').any(|x| x == n));
    let find = |n: &str| find(n).or_else(|| find(n.strip_suffix('s')?)).or_else(|| find(&format!("{}y", n.strip_suffix("ies")?)));
    let short = |u: &(&str, &str, &str, &str, &str), long: &str| Some(u.0.split(' ').next().unwrap()).filter(|s| !s.is_empty() && !matches!(*s, "d" | "wk" | "yr")).map_or(long.to_string(), String::from);
    if let Some(u) = find(name) {
        return Some(short(u, name));
    }
    PREFIXES.iter().find_map(|(s, n, _)| {
        let u = find(name.strip_prefix(n)?).filter(|u| u.4.split(' ').any(|q| q == *s) && !u.0.is_empty())?;
        Some(format!("{s}{}", u.0.split(' ').next().unwrap()))
    })
}
/// One word: `Kilometers`, `NauticalMiles`, `SquareMeters`, `MetersPerSecondSquared`. `None` for what is no such name.
fn word(w: &str) -> Option<String> {
    if w.len() < 3 || !w.starts_with(|c: char| c.is_ascii_uppercase()) || !w.bytes().all(|c| c.is_ascii_alphabetic()) || UNITS.iter().any(|u| u.0.split(' ').any(|s| s == w)) {
        return None;
    }
    // By the name a mass over an area, and everybody means the pressure.
    if matches!(w, "PoundsPerSquareInch" | "PoundPerSquareInch" | "PoundsForcePerSquareInch" | "PoundForcePerSquareInch") {
        return Some("psi".into());
    }
    let (mut parts, mut from) = (vec![], 0);
    for (k, _) in w.char_indices().skip(1).filter(|(_, c)| c.is_ascii_uppercase()) {
        parts.push(w[from..k].to_lowercase());
        from = k;
    }
    parts.push(w[from..].to_lowercase());
    let mut out: Vec<String> = vec![];
    for side in parts.split(|p| p == "per") {
        let (mut power, mut name) = (1, String::new());
        for p in side {
            match p.as_str() {
                "square" | "squared" => power = 2,
                "cubic" | "cubed" => power = 3,
                "degrees" | "degree" if side.len() > 1 => {}
                // PoundsForce
                "pounds" if side.len() > 1 => name += "pound",
                p => name += p,
            }
        }
        let s = symbol(&name)?;
        out.push(if power == 1 { s } else { format!("{s}^{power}") });
    }
    Some(out.join("/"))
}
/// The unit as a text, if it is written in another way here.
pub fn unit_of(u: &Expr) -> Option<String> {
    let text = match u.as_str() {
        Some(t) => {
            if !t.contains(|c: char| c.is_ascii_uppercase()) {
                return None;
            }
            let (mut out, mut now) = (String::new(), String::new());
            let end = |now: &mut String, out: &mut String| {
                *out += &word(now).unwrap_or(now.clone());
                now.clear();
            };
            for c in t.chars() {
                if c.is_ascii_alphabetic() {
                    now.push(c);
                } else {
                    end(&mut now, &mut out);
                    out.push(c);
                }
            }
            end(&mut now, &mut out);
            if out == t {
                return None;
            }
            out
        }
        None => {
            let mut parts = vec![];
            collect(u, &Rat::one(), &mut parts)?;
            let (up, down): (Vec<_>, Vec<_>) = parts.into_iter().partition(|p| !p.1.is_neg());
            let one = |(s, p): (String, Rat)| match p.abs() {
                p if p.is_one() => s,
                p if p.is_int() => format!("{s}^{p}"),
                p => format!("{s}^({p})"),
            };
            let top = up.into_iter().map(one).collect::<Vec<_>>().join("*");
            down.into_iter().map(one).fold(if top.is_empty() { "1".into() } else { top }, |t, d| format!("{t}/{d}"))
        }
    };
    unit(&text).map(|_| text)
}
fn collect(u: &Expr, power: &Rat, out: &mut Vec<(String, Rat)>) -> Option<()> {
    if let Some(t) = u.as_str() {
        let t = unit_of(u).unwrap_or(t.into());
        // A text with several units in it keeps them together only where nothing is done to them
        if !power.is_one() && t.contains(['*', '/', '^', ' ']) {
            return None;
        }
        out.push((t, power.clone()));
        return Some(());
    }
    match u.args_if(sym::TIMES) {
        Some(v) => v.iter().try_for_each(|x| if x.is_int(1) { Some(()) } else { collect(x, power, out) }),
        None => {
            let [b, k] = u.args_if(sym::POWER)? else { return None };
            collect(b, &(power * &k.as_rat()?), out)
        }
    }
}
