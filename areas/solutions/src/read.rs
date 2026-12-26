//! What people type: 10 g of H2, 0.1 M HCl, 50 ml of 0.2 M NaOH, H2 + O2.
use crate::balance::{find_arrow, split_side};
use crate::formula::{parse_formula, Formula};
use crate::names;
use crate::tool::*;
use quod_area::unit::{self, quantity, typed};
use quod_area::{fold, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn formula(cx: &Cx, e: &Expr) -> R<Formula> {
    match parse_formula(text(e)) { Ok(f) => Ok(f), Err(_) => match names::compound(text(e)) { Some(f) => Ok(f), None => cx.refuse(No::Input, "This needs a compound by its formula or its name, such as NaCl or sodium chloride") } }
}
pub fn read_compound(t: &str) -> Option<Expr> {
    names::compound(t).or_else(|| names::ion(t)).map(|f| Expr::str(f.text))
}
pub fn is_compound(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| parse_formula(t).is_ok() || names::compound(t).is_some())
}
/// The number that begins a text, and what follows: "1e-3 M", "10^-4", "3.2 x 10^-5 mol/l", ".5 g".
pub fn leading(t: &str) -> Option<(Rat, &str)> {
    let t = t.trim();
    let b = t.as_bytes();
    let digits = |mut k: usize| { while k < b.len() && (b[k].is_ascii_digit() || b[k] == b'.' || b[k] == b',' && b.get(k + 1).is_some_and(u8::is_ascii_digit)) { k += 1; } k };
    let mut k = digits(0);
    if k == 0 {
        return None;
    }
    let power = |k: usize| -> Option<(i64, usize)> {
        let s = k + usize::from(matches!(b.get(k), Some(b'-' | b'+')));
        let e = digits(s);
        (e > s).then(|| t[k..e].trim_start_matches('+').parse().ok().map(|n| (n, e))).flatten().filter(|n: &(i64, usize)| n.0.abs() < 30)
    };
    let ten = |n: i64| if n < 0 { Rat::from(10).pow(-n).recip() } else { Rat::from(10).pow(n) };
    if matches!(b.get(k), Some(b'e' | b'E')) {
        if let Some((n, e)) = power(k + 1) {
            return Some((&typed(&t[..k])?.as_rat()? * &ten(n), &t[e..]));
        }
    }
    let base = typed(&t[..k])?.as_rat()?;
    if t[k..].starts_with('^') && base == int(10) {
        let (n, e) = power(k + 1)?;
        return Some((ten(n), &t[e..]));
    }
    let rest = t[k..].trim_start();
    for x in ["x 10^", "x10^", "* 10^", "*10^", "×10^", "× 10^", "·10^", "· 10^", "*10**"] {
        if let Some(r) = rest.strip_prefix(x) {
            k = t.len() - r.len();
            let (n, e) = power(k)?;
            return Some((&base * &ten(n), &t[e..]));
        }
    }
    Some((base, rest))
}

// ---------- amounts ----------

/// "10 g h2", "0.5 mol of NaCl", "2 moles oxygen", "excess O2": {how much, what}.
fn amount(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Some(r) = t.strip_prefix("excess ").or_else(|| t.strip_prefix("an excess of ")).or_else(|| t.strip_prefix("plenty of ")).or_else(|| t.strip_prefix("enough ")) {
        return Some(list(vec![Expr::str("excess"), Expr::str(names::compound(r)?.text)]));
    }
    let (n, rest) = leading(t)?;
    let end = rest.find(' ')?;
    let (u, what) = (&rest[..end], rest[end..].trim().trim_start_matches("of "));
    let u = match u { "gr" | "gram" | "grams" | "gm" | "gms" => "g", "mole" | "moles" | "mols" => "mol", "millimoles" | "millimole" => "mmol", "kilograms" | "kilogram" | "kilos" | "kilo" | "kgs" => "kg", "milligrams" | "milligram" => "mg", "tons" | "ton" | "tonnes" | "tonne" => "t", "pounds" | "pound" | "lbs" => "lb", "ounces" | "ounce" => "oz", u => u };
    let q = quantity(Expr::rat(n), u);
    (is(&q, "g") || is(&q, "mol")).then_some(())?;
    Some(list(vec![q, Expr::str(names::compound(what)?.text)]))
}
pub fn is_amount(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| v.len() == 2 && (is(&v[0], "g") || is(&v[0], "mol") || v[0].as_str() == Some("excess")) && is_compound(&v[1]))
}
pub fn read_amount(t: &str) -> Option<Expr> {
    amount(t)
}
/// The parts between and, with, +, commas. A part may itself hold none of them.
fn parts(t: &str) -> Vec<String> {
    let mut t = format!(" {} ", t.trim());
    for w in [" and with ", " reacts with ", " react with ", " reacting with ", " is mixed with ", " are mixed with ", " mixed with ", " combined with ", " is added to ", " added to ", " plus ", " with ", " and ", " + ", ", ", " & ", "; ", " in "] {
        t = t.replace(w, "\u{1}");
    }
    t.split('\u{1}').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}
pub fn read_amounts(t: &str) -> Option<Expr> {
    let v: Vec<Expr> = parts(t).iter().map(|p| amount(p)).collect::<Option<_>>()?;
    (1..5).contains(&v.len()).then(|| list(v))
}
pub fn is_amounts(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| (1..5).contains(&v.len()) && v.iter().all(is_amount))
}
pub fn said_amount(e: &Expr) -> String {
    let a = e.args();
    format!("{} {}", said_quantity(&a[0]), text(&a[1]))
}
pub fn said_quantity(e: &Expr) -> String {
    match e.args_of("Quantity") {
        Some(v) if v.len() == 2 => format!("{} {}", v[0].as_rat().map_or_else(|| v[0].to_string(), |r| plain(&r)), if unit_of(e) == "mol/L" { "M" } else { unit_of(e) }),
        _ => text(e).to_string(),
    }
}
pub fn plain(r: &Rat) -> String {
    let x = r.to_f64();
    if x != 0.0 && !(1e-4..1e9).contains(&x.abs()) { format!("{x:e}") } else { format!("{x}") }
}
fn joined(e: &Expr, one: fn(&Expr) -> String) -> String {
    e.args().iter().map(one).collect::<Vec<_>>().join(" and ")
}
pub fn said_amounts(e: &Expr) -> String {
    joined(e, said_amount)
}

// ---------- reactions ----------

/// "H2 + O2 -> H2O", "H2 + O2", "burning methane", "vinegar and baking soda": as it was typed, in one form.
pub fn read_reaction(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Some((k, n)) = find_arrow(t) {
        let side = |s: &str| split_side(s).iter().all(|p| names::compound(crate::balance::split_coefficient(p).1.trim()).is_some());
        return (side(&t[..k]) && side(&t[n..])).then(|| Expr::str(t));
    }
    let low = fold(t);
    let low = low.trim().trim_start_matches("the ").to_string();
    for w in ["burning ", "burning of ", "combustion of ", "complete combustion of ", "burn "] {
        if let Some(f) = low.strip_prefix(w).map(|r| r.trim_start_matches("of ").trim_start_matches("some ").trim()).and_then(names::compound) {
            return Some(Expr::str(format!("burning {}", f.text)));
        }
    }
    let v: Vec<String> = parts(t).iter().map(|p| names::compound(p).or_else(|| names::compound(&fold(p))).map(|f| f.text)).collect::<Option<_>>()?;
    (v.len() == 2).then(|| Expr::str(v.join(" + ")))
}
pub fn is_reaction(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == "usual" || read_reaction(t).is_some())
}

// ---------- solutions ----------

/// "0.1 M", "12 m", "2 molar", "5 mmol/L", "0.5 mol per liter": mol/L.
pub fn strength(t: &str) -> Option<Expr> {
    let (n, u) = leading(t)?;
    let u = u.trim();
    let small = u.to_lowercase();
    let k = match u {
        "mM" => Rat::frac(1, 1000),
        "uM" | "µM" | "μM" => Rat::frac(1, 1_000_000),
        "nM" => Rat::frac(1, 1_000_000_000),
        _ => match small.replace(" per ", "/").replace("litre", "l").replace("liter", "l").replace("moles", "mol").replace("mole", "mol").replace(' ', "").as_str() {
            "m" | "molar" | "mol/l" | "mol/dm^3" | "mol/dm3" | "moldm-3" | "moldm^-3" | "mol*l^-1" | "moll-1" => int(1),
            "mmol/l" | "millimolar" => Rat::frac(1, 1000),
            "umol/l" | "µmol/l" | "μmol/l" | "micromolar" => Rat::frac(1, 1_000_000),
            _ => return None,
        },
    };
    Some(quantity(Expr::rat(&n * &k), "mol/L")).filter(is_strength)
}
pub fn is_strength(e: &Expr) -> bool {
    is(e, "mol/L")
}
/// Also a bare number, where the question itself says that it is a concentration of ions.
pub fn ion_strength(t: &str) -> Option<Expr> {
    strength(t).or_else(|| { let (n, r) = leading(t)?; r.trim().is_empty().then(|| quantity(Expr::rat(n), "mol/L")).filter(is_strength) })
}
/// "0.1 M HCl", "hcl 0.1 m", "0.1 m solution of hcl", "50 ml of 0.1 M NaOH": {volume, strength, what}, the volume if it is said.
pub fn solution(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("of ");
    let t = &t.replace(" solution of ", " ").replace(" aqueous ", " ").replace(" solution", "");
    // 0.2 mol acetic acid in a litre of water
    if let Some((q, f, v)) = [" dissolved in ", " in ", " per "].iter().find_map(|w| t.split_once(w)).and_then(|(a, v)| {
        let a = amount(a)?;
        Some((a.args().first()?.clone(), a.args().get(1)?.clone(), one_of(v)?))
    }) {
        let l = size_in(&v, "L")?;
        let per = |n: Rat, u: &str| list(vec![quantity(Expr::rat(&n / &l), u), f.clone()]);
        return if is(&q, "mol") { Some(per(size_in(&q, "mol")?, "mol/L")) } else { Some(per(size_in(&q, "g")?, "g/L")) };
    }
    let words: Vec<&str> = t.split_whitespace().collect();
    if words.len() > 9 {
        return None;
    }
    if let Some((n, rest)) = leading(t) {
        // a volume first
        for k in 1..3usize {
            let Some((u, more)) = nth_word(rest, k) else { continue };
            let v = quantity(Expr::rat(n.clone()), u);
            if unit::unit(u).is_some() && is(&v, "L") {
                let s = solution(more.trim().trim_start_matches("of "))?;
                return (s.args().len() == 2).then(|| list([vec![v], s.args().to_vec()].concat()));
            }
        }
        for k in (1..4usize).rev() {
            let Some((u, more)) = nth_word(rest, k) else { continue };
            let typed = &t[..t.len() - more.len()];
            if let (Some(s), Some(f)) = (read_grams_or_moles(typed).filter(|_| !u.is_empty()), names::compound(more.trim().trim_start_matches("of "))) {
                return Some(list(vec![s, Expr::str(f.text)]));
            }
        }
        return None;
    }
    // the compound first
    let at = (1..words.len()).find(|k| words[*k].starts_with(|c: char| c.is_ascii_digit() || c == '.'))?;
    let f = names::compound(words[..at].join(" ").trim_end_matches(" of").trim_end_matches(" at"))?;
    Some(list(vec![strength(&words[at..].join(" "))?, Expr::str(f.text)]))
}
/// "500 ml of water", "a litre", "liter".
fn one_of(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(" of water").trim_end_matches(" water");
    let t = t.strip_prefix("each ").or_else(|| t.strip_prefix("a ")).or_else(|| t.strip_prefix("one ")).unwrap_or(t);
    let t = if t.starts_with(|c: char| c.is_ascii_digit() || c == '.') { t.to_string() } else { format!("1 {t}") };
    unit::read(&t).filter(|v| is(v, "L"))
}
/// The first k words, and the rest.
fn nth_word(t: &str, k: usize) -> Option<(&str, &str)> {
    let mut at = 0;
    for _ in 0..k {
        at += t[at..].len() - t[at..].trim_start().len();
        at += t[at..].find(' ').unwrap_or(t.len() - at);
    }
    (at > 0).then(|| (t[..at].trim(), &t[at..])).filter(|x| !x.1.is_empty())
}
pub fn is_solution(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| match v { [s, f] => is_grams_or_moles(s) && is_compound(f), [v, s, f] => is(v, "L") && is_grams_or_moles(s) && is_compound(f), _ => false })
}
pub fn said_solution(e: &Expr) -> String {
    match e.args() { [v, s, f] => format!("{} of {} {}", said_quantity(v), said_quantity(s), text(f)), [s, f] => format!("{} {}", said_quantity(s), text(f)), _ => e.to_string() }
}
pub fn solutions(t: &str) -> Option<Expr> {
    if let Some(s) = solution(t) { return Some(list(vec![s])); }
    // 0.1 M acetic acid 0.2 M sodium acetate: no word between them, so the second number begins the second one
    let at = t.char_indices().filter(|(k, c)| *c == ' ' && t[k + 1..].starts_with(|c: char| c.is_ascii_digit())).map(|x| x.0);
    if let Some(v) = at.filter_map(|k| Some(vec![solution(&t[..k])?, solution(&t[k..])?])).find(|v| v[0].args().len() == v[1].args().len()) { return Some(list(v)); }
    let v: Vec<Expr> = parts(t).iter().map(|p| solution(p)).collect::<Option<_>>()?;
    let n = v.iter().filter(|s| s.args().len() == 3).count();
    ((1..5).contains(&v.len()) && (n == 0 || n == v.len())).then(|| list(v))
}
pub fn is_solutions(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| (1..5).contains(&v.len()) && v.iter().all(is_solution) && v.iter().all(|s| s.args().len() == v[0].args().len()))
}
pub fn said_solutions(e: &Expr) -> String {
    joined(e, said_solution)
}
/// A share: "10 %", "10 percent", "0.1".
pub fn percent(t: &str) -> Option<Expr> {
    let (n, u) = leading(t)?;
    let p = match u.trim() { "%" | "percent" | "per cent" | "% abv" | "%abv" | "% vol" => n, _ => return None };
    Some(quantity(Expr::rat(p), "%")).filter(is_percent)
}
pub fn is_percent(e: &Expr) -> bool {
    unit_of(e) == "%" && f64_of(&e.args()[0]).is_some_and(|x| x > 0.0 && x <= 100.0)
}
pub fn share(e: &Expr) -> f64 {
    e.args().first().and_then(f64_of).unwrap_or(0.0) / 100.0
}
/// A pH, plain or as "ph 5".
pub fn read_ph(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("ph").trim_start_matches("pH").trim().trim_start_matches(['=', ' ']);
    let (neg, t) = t.strip_prefix('-').map_or((false, t), |t| (true, t));
    let (n, r) = leading(t)?;
    r.trim().is_empty().then(|| Expr::rat(if neg { -&n } else { n })).filter(is_ph)
}
pub fn is_ph(e: &Expr) -> bool {
    f64_of(e).is_some_and(|x| (-2.0..=16.0).contains(&x))
}
/// "40% C, 6.7% H, 53.3% O", "C 40, H 6.7, O 53.3", "4 g C and 32 g O": {{"C", 40}, ...}
pub fn composition(t: &str) -> Option<Expr> {
    let t = t.trim().replace('%', " ").replace(':', " ");
    let mut v = vec![];
    let words: Vec<&str> = t.split([' ', ',', ';', '&']).filter(|w| !w.is_empty() && !matches!(*w, "and" | "g" | "of" | "grams" | "percent" | "is")).collect();
    let mut k = 0;
    while k + 1 < words.len() {
        let (n, e) = match (leading(words[k]).filter(|x| x.1.is_empty()), leading(words[k + 1]).filter(|x| x.1.is_empty())) { (Some(n), None) => (n.0, words[k + 1]), (None, Some(n)) => (n.0, words[k]), _ => return None };
        let f = crate::atom::atom(e).filter(|f| f.charge == 0)?;
        v.push(list(vec![Expr::str(f.text), Expr::rat(n)]));
        k += 2;
    }
    let r = list(v);
    (k == words.len()).then_some(r).filter(is_composition)
}
pub fn is_composition(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| (2..9).contains(&v.len()) && v.iter().all(|p| p.args_of("List").is_some_and(|p| p.len() == 2 && crate::atom::is_atom(&p[0]) && f64_of(&p[1]).is_some_and(|x| x > 0.0))))
}
pub fn said_composition(e: &Expr) -> String {
    e.args().iter().map(|p| format!("{} {}", text(&p.args()[0]), p.args()[1].as_rat().map_or(String::new(), |r| plain(&r)))).collect::<Vec<_>>().join(", ")
}
/// So much water or solution, by weight or by volume.
pub fn read_portion(t: &str) -> Option<Expr> {
    unit::read(t.trim().trim_end_matches(" of water").trim_end_matches(" water").trim_end_matches(" of solution")).filter(is_portion).or_else(|| one_of(t)).or_else(|| matches!(t.trim().trim_end_matches(" of water").trim_end_matches(" water"), "kg" | "a kg" | "one kg" | "kilogram" | "a kilogram" | "one kilogram" | "kilo" | "a kilo").then(|| quantity(Expr::from(1), "kg")))
}
pub fn is_portion(e: &Expr) -> bool {
    is(e, "kg") || is(e, "L")
}
pub fn read_grams_or_moles(t: &str) -> Option<Expr> {
    strength(t).or_else(|| unit::read(t).filter(is_grams_or_moles))
}
pub fn is_grams_or_moles(e: &Expr) -> bool {
    is(e, "g/L") || is_strength(e)
}
/// What has a charge: an ion, or an element that makes one.
pub fn read_ion(t: &str) -> Option<Expr> {
    names::ion(t).or_else(|| crate::atom::atom(t)).map(|f| Expr::str(f.text))
}

/// "2 moles of gas", or an amount of something with a name.
pub fn gas_portion(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    if let Some(q) = [" of gas", " of a gas", " of any gas", " of an ideal gas", " gas"].iter().find_map(|w| low.strip_suffix(w)) {
        if let Some((n, _)) = leading(q).filter(|(_, u)| matches!(u.trim(), "mol" | "mole" | "moles")) {
            return Some(Expr::call("Quantity", vec![Expr::rat(n), Expr::str("mol")]));
        }
    }
    read_amount(t)
}
pub fn is_gas_portion(e: &Expr) -> bool {
    is(e, "mol") || is_amount(e)
}
pub fn said_gas(e: &Expr) -> String {
    if is(e, "mol") { format!("{} of gas", said_quantity(e)) } else { said_amount(e) }
}
const STATES: [&str; 3] = ["STP", "1 atm", "25"];
pub fn gas_state(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace("standard temperature and pressure", "stp").replace(" conditions", "");
    let k = match t.as_str() {
        "stp" | "standard" | "s.t.p." | "s.t.p" | "0 degrees" | "0 c" | "0 °c" | "1 bar" => 0,
        "1 atm" | "ntp" | "old stp" | "stp 1 atm" | "stp and 1 atm" | "0 c and 1 atm" | "0 °c and 1 atm" => 1,
        "rtp" | "satp" | "room temperature" | "25 c" | "25 °c" | "25 degrees" | "room temperature and pressure" => 2,
        _ => return None,
    };
    Some(Expr::str(STATES[k]))
}
pub fn is_gas_state(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| STATES.contains(&t))
}
pub const FAMILIES: [&str; 8] = ["noble gas", "halogen", "alkali metal", "alkaline earth metal", "transition metal", "lanthanide", "actinide", "metalloid"];
/// For the index: a text without one of these is none of this kind.
pub fn family_names(f: &mut dyn FnMut(&str)) {
    FAMILIES.into_iter().chain(["inert gas", "rare gas", "semimetal", "semi-metal"]).for_each(f)
}
pub fn family(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace("gases", "gas").replace("inert gas", "noble gas").replace("rare gas", "noble gas").replace("semimetal", "metalloid").replace("semi-metal", "metalloid");
    let t = t.strip_suffix(" elements").unwrap_or(&t);
    FAMILIES.iter().find(|f| t == **f || t.strip_suffix('s') == Some(f)).map(|f| Expr::str(*f))
}
pub fn is_family(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| FAMILIES.contains(&t))
}
