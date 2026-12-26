//! What people type about heat and weather: 25 c, by 30 degrees, 60%, 2 l of water at 80 c, 20 to 100 C, mount everest.
use crate::matter::{material, Material};
use quod_area::unit::{self, quantity, typed};
use quod_area::{fold, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
/// A quantity in base units, a temperature in kelvin.
fn base(e: &Expr) -> Option<f64> {
    let [v, _] = e.args_of("Quantity")? else { return None };
    let u = unit::of(e)?;
    Some(quod_area::draw::num(v)? * u.factor.to_f64() * std::f64::consts::PI.powi(u.pi) + u.zero.to_f64())
}
pub fn si(cx: &Cx, e: &Expr) -> R<f64> {
    match base(e).filter(|x| x.is_finite()) { Some(x) => Ok(x), None => cx.refuse(No::Input, "This needs a number written out, with its unit") }
}
pub fn unit_of(e: &Expr) -> &str {
    e.args_of("Quantity").and_then(|a| a[1].as_str()).unwrap_or("")
}
pub fn is(e: &Expr, like: &str) -> bool {
    unit::is(e) && base(e).is_some_and(|x| x.is_finite()) && unit::of(e).map(|u| u.dim) == unit::unit(like).map(|u| u.dim)
}
pub fn fahrenheit(e: &Expr) -> bool {
    unit::of(e).is_some_and(|u| u.zero.to_f64() > 200.0 && u.factor != Rat::one())
}
/// Lengths in feet and inches are answered in inches.
pub fn imperial(e: &Expr) -> bool {
    let u = unit_of(e);
    ["ft", "foot", "feet", "in", "inch", "inches", "yd", "yard", "yards", "mi", "mile", "miles", "lb", "lbs", "pound", "pounds", "mph"].contains(&u) || u.starts_with("ft^") || u.starts_with("in^")
}

// ---------- temperatures ----------

/// `25 C`, `95 f`, `300 K`, `-5 degrees`: without a letter they are degrees Celsius.
pub fn temperature(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches('?').trim().to_lowercase().replace("minus ", "-").replace('\u{2212}', "-");
    let named = match t.as_str() { "boiling" => "100 degc", "freezing" => "0 degc", _ => t.as_str() };
    let k = named.char_indices().find(|(_, c)| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '/'))).map_or(named.len(), |p| p.0);
    let v = typed(&named[..k])?;
    let u = match named[k..].trim() {
        "c" | "\u{b0}c" | "\u{b0}" | "degc" | "deg c" | "degrees" | "degree" | "deg" | "degrees c" | "degree c" | "degrees celsius" | "degree celsius" | "celsius" | "centigrade" | "degrees centigrade" | "\u{b0} c" => "degC",
        "f" | "\u{b0}f" | "degf" | "deg f" | "degrees f" | "degree f" | "degrees fahrenheit" | "degree fahrenheit" | "fahrenheit" | "\u{b0} f" => "degF",
        "k" | "kelvin" | "kelvins" => "K",
        _ => return None,
    };
    Some(quantity(v, u)).filter(is_temperature)
}
pub fn is_temperature(e: &Expr) -> bool {
    is(e, "K") && base(e).is_some_and(|t| t >= 0.0)
}
/// `20 to 100 C`, `20 C to 100 C`, `20 and 100 degrees`: from and to.
pub fn span(t: &str) -> Option<Expr> {
    // A tyre: 20 c, what pressure at 0 c; a wall: 21 c inside and -3 c outside
    let t = t.to_lowercase().replace(" inside, ", " and ").replace([',', '?'], "").replace(" inside", "").replace(" outside", "").replace(" indoors", "").replace(" outdoors", "");
    let (a, b) = [" down to ", " up to ", " to ", " and ", " what pressure at ", " what is the pressure at ", " what will it be at ", " how much at ", " pressure at "].iter().find_map(|w| t.split_once(w))?;
    let end = temperature(b)?;
    let bare = |a: &str| typed(a.trim()).map(|v| quantity(v, unit_of(&end))).filter(is_temperature);
    Some(list(vec![bare(a).or_else(|| temperature(a))?, end]))
}
/// The same, also `20 to 60` without a letter where the thing is water: both between 0 and 100 are degrees Celsius.
pub fn water_span(t: &str) -> Option<Expr> {
    span(t).or_else(|| bare_span(t))
}
pub fn bare_span(t: &str) -> Option<Expr> {
    let (a, b) = t.split_once(" to ").or_else(|| t.split_once(" and "))?;
    let one = |s: &str| typed(s.trim()).map(|v| quantity(v, "degC")).filter(|e| base(e).is_some_and(|k| (273.15..=373.15).contains(&k)));
    Some(list(vec![one(a)?, one(b)?]))
}
pub fn is_span(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| v.len() == 2 && v.iter().all(is_temperature))
}
/// `30 c`, `50 f`, `80 K`, `10 degrees`: so many degrees more or less, always as kelvin.
pub fn step(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(" warmer").trim_end_matches(" hotter").trim_end_matches(" colder").trim_end_matches(" cooler");
    let e = temperature(t).filter(|e| base_number(e).is_some_and(|x| x > 0.0))?;
    let v = e.args()[0].as_rat()?;
    Some(quantity(Expr::rat(if fahrenheit(&e) { &v * &Rat::frac(5, 9) } else { v }), "K"))
}
fn base_number(e: &Expr) -> Option<f64> {
    quod_area::draw::num(&e.args()[0])
}
pub fn is_step(e: &Expr) -> bool {
    is(e, "K") && unit::of(e).is_some_and(|u| u.zero.is_zero()) && base(e).is_some_and(|x| x > 0.0)
}

// ---------- air ----------

/// `60%`, `60 % humidity`, `60 percent rh`.
pub fn humidity(t: &str) -> Option<Expr> {
    let mut t = t.trim().to_lowercase();
    for w in [" relative humidity", " humidity", " rh", " r.h.", " humid"] {
        t = t.trim_end_matches(w).to_string();
    }
    let n = ["%", " percent", " per cent"].iter().find_map(|p| t.trim().strip_suffix(p))?;
    Some(Expr::rat(&typed(n.trim())?.as_rat()? * &Rat::frac(1, 100))).filter(is_humidity)
}
pub fn is_humidity(e: &Expr) -> bool {
    e.as_rat().is_some_and(|h| h > Rat::zero() && h <= Rat::one())
}
pub fn percent(e: &Expr) -> String {
    e.as_rat().map_or(String::new(), |r| format!("{} %", quod_expr::Expr::rat(&r * &Rat::from(100))))
}
/// Heights above the sea that people know by name, in metres.
const PLACES: &[(&str, i64, i64)] = &[
    ("mount everest|everest|mt everest|the top of everest|the top of mount everest|the summit of everest|the summit of mount everest", 8849, 1), ("mont blanc|the top of mont blanc|the summit of mont blanc", 4806, 1), ("kilimanjaro|mount kilimanjaro|the top of kilimanjaro", 5895, 1),
    ("denali|mount mckinley", 6190, 1), ("mount fuji|fuji", 3776, 1), ("the matterhorn|matterhorn", 4478, 1), ("denver", 16093, 10), ("mexico city", 2240, 1), ("la paz", 3640, 1), ("quito", 2850, 1), ("the zugspitze|zugspitze", 2962, 1), ("base camp|everest base camp", 5364, 1), ("aconcagua", 6961, 1), ("sea level|the sea", 0, 1), ("the dead sea|dead sea", -430, 1), ("cruising altitude|a plane|an airliner|the cruising altitude of a plane", 10000, 1),
];
pub fn height(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches('?').trim();
    let t = [" above sea level", " above the sea", " altitude", " elevation", " high", " of altitude", " height", " up", " asl"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t);
    let low = fold(t);
    let of = |n: i64, d: i64| quantity(Expr::frac(n, d), "m");
    if let Some(p) = PLACES.iter().find(|p| p.0.split('|').any(|n| n == low)) {
        return Some(of(p.1, p.2));
    }
    // the zugspitze at 2962 m; 3000m and 35,000 ft; 0 m is the sea
    unit::read(t.split_once(" at ").map_or(t, |p| p.1)).filter(is_height)
}
pub fn is_height(e: &Expr) -> bool {
    is(e, "m")
}

// ---------- things that are warmed ----------

/// `2 kw`, `2000 w`, `1.5 kW`: on a kettle small letters mean nothing else.
pub fn power(t: &str) -> Option<Expr> {
    let t = t.trim();
    let k = t.find(|c: char| c.is_ascii_alphabetic())?;
    let u = match &*t[k..].to_lowercase() { "kw" | "kilowatt" | "kilowatts" => "kW", "w" | "watt" | "watts" => "W", _ => return None };
    Some(quantity(typed(t[..k].trim())?, u)).filter(is_power)
}
pub fn is_power(e: &Expr) -> bool {
    is(e, "W") && base(e).is_some_and(|x| x > 0.0)
}

/// `0.24`, `1.1 W/(m^2 K)`, `0.24 w/m2k`.
pub fn u_value(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(',');
    let k = t.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '/'))).unwrap_or(t.len());
    let u = t[k..].to_lowercase().replace([' ', '(', ')', '*', '^', '/'], "").replace('\u{b2}', "2");
    if !matches!(&*u, "" | "wm2k") { return None }
    Some(quantity(typed(t[..k].trim())?, "W/(m^2*K)")).filter(is_u)
}
pub fn is_u(e: &Expr) -> bool {
    is(e, "W/(m^2*K)") && base(e).is_some_and(|x| x > 0.0)
}

/// `0.035`, `0.6 W/mK`: how well a material conducts.
pub fn k_value(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(',');
    let k = t.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '/'))).unwrap_or(t.len());
    if !matches!(&*t[k..].to_lowercase().replace([' ', '(', ')', '*', '/'], ""), "" | "wmk") { return None }
    Some(quantity(typed(t[..k].trim())?, "W/(m*K)")).filter(is_k)
}
pub fn is_k(e: &Expr) -> bool {
    is(e, "W/(m*K)") && base(e).is_some_and(|x| x > 0.0)
}
/// `10 cm brick 0.77 and 10 cm insulation 0.035`, `12 cm wood`: thickness and conductivity, or thickness and a known material.
pub fn layers(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches('?').to_lowercase().replace(" and ", ",").replace(" plus ", ",").replace('+', ",");
    let one = |p: &str| {
        let w: Vec<&str> = p.split_whitespace().collect();
        // 10 cm or 10cm at the front
        let n = (1..3).filter(|n| *n <= w.len()).rev().find(|n| unit::read(&w[..*n].join(" ")).is_some_and(|e| is_height(&e)))?;
        let d = unit::read(&w[..n].join(" "))?;
        let rest: Vec<&str> = w[n..].iter().filter(|x| !matches!(**x, "of" | "with" | "k" | "lambda" | "conductivity" | "=" | "a")).copied().collect();
        let k = rest.iter().position(|x| x.starts_with(|c: char| c.is_ascii_digit()));
        Some(list(vec![d, match k { Some(k) => k_value(&rest[k..].join(" "))?, None => substance(&rest.join(" "))? }]))
    };
    let v: Vec<Expr> = t.split(',').map(str::trim).filter(|p| !p.is_empty()).map(one).collect::<Option<_>>()?;
    Some(list(v)).filter(is_layers)
}
pub fn is_layers(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| (1..12).contains(&v.len()) && v.iter().all(|l| matches!(l.args_of("List"), Some([d, k]) if is_height(d) && (is_k(k) || k.as_str().is_some()))))
}

/// `1 l`, `500 g`, `a litre`: by volume or by weight.
pub fn amount(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(" of");
    let one = [("half a ", "0.5"), ("half an ", "0.5"), ("a quarter of a ", "0.25"), ("a ", "1"), ("one ", "1")].iter().find_map(|(w, n)| Some(format!("{n} {}", t.strip_prefix(w)?)));
    unit::read(one.as_deref().unwrap_or(t)).filter(is_amount)
}
pub fn is_amount(e: &Expr) -> bool {
    (is(e, "kg") || is(e, "m^3")) && base(e).is_some_and(|x| x > 0.0)
}
pub fn substance(t: &str) -> Option<Expr> {
    material(t).map(|m| Expr::str(m.name()))
}
/// Those with a density in the table. Mercury is a planet and an element too, and air has its density by temperature.
pub fn weighed(t: &str) -> Option<Expr> {
    material(t).filter(|m| m.density > 0.0 && !matches!(m.name(), "mercury" | "air")).map(|m| Expr::str(m.name()))
}
pub fn is_weighed(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| weighed(t).is_some())
}
pub fn is_substance(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.trim().is_empty())
}
/// Kilograms of a material, also from its volume.
pub fn mass(cx: &mut Cx, a: &Expr, m: &Material) -> R<f64> {
    let v = si(cx, a)?;
    if !is(a, "m^3") {
        return Ok(v);
    }
    if m.density == 0.0 {
        return cx.refuse(No::Input, "This needs the weight, such as 2 kg: the density of this material is not in the table here");
    }
    cx.note(match m.name() { "water" => "One litre of water weighs 1 kg. Hot water is a little lighter, 4 % at the boiling point", "ice" => "One litre of ice weighs 0.917 kg", "air" => "One cubic metre of air weighs 1.2 kg, near the ground at 20 \u{b0}C", _ => "The volume is turned into a weight with the density at 20 \u{b0}C" });
    Ok(v * m.density)
}
/// `2 l of water at 80 c`, `500 g iron at 200 C`, `1 l of boiling water`, `100 g ice`, `3 l at 20 c`.
pub fn part(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches([',', '?']).to_lowercase();
    let t = t.strip_prefix("a ").filter(|r| !r.starts_with("quarter") && !r.starts_with("half")).map(|r| if r.starts_with(|c: char| c.is_ascii_digit()) { r.to_string() } else { format!("1 {r}") }).unwrap_or(t);
    let (head, tail) = match [" at ", " of temperature ", " that is ", " @ ", " from "].iter().find_map(|w| t.rsplit_once(w)) { Some((a, b)) => (a.to_string(), Some(temperature(b)?)), None => (t.clone(), None) };
    // The longest beginning that is an amount
    let cut = head.char_indices().filter(|p| p.1 == ' ').map(|p| p.0).chain([head.len()]).rev().find(|k| amount(&head[..*k]).is_some())?;
    let a = amount(&head[..cut])?;
    let mut rest = head[cut..].trim().trim_start_matches("of ").trim().to_string();
    let mut hot = tail;
    if let Some(r) = rest.strip_prefix("boiling ") {
        hot = hot.or_else(|| temperature("100 c"));
        rest = r.to_string();
    }
    // 80 c water
    if hot.is_none() && rest.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
        let (d, r) = rest.rsplit_once(' ')?;
        hot = Some(temperature(d)?);
        rest = r.to_string();
    }
    let rest = [" block", " piece", " bar", " cube", " cubes", " ball", " rod", " pan", " ring", " sphere", " cylinder", " spoon"].iter().find_map(|w| rest.strip_suffix(w)).unwrap_or(&rest);
    let rest = rest.trim_start_matches("piece of ").trim_start_matches("block of ").trim_start_matches("hot ").trim_start_matches("cold ").trim_start_matches("warm ");
    let name = if rest.is_empty() { "water".into() } else { material(rest)?.name() };
    if name == "ice" {
        hot = hot.or_else(|| temperature("0 c"));
    }
    Some(list(vec![a, Expr::str(name), hot?]))
}
pub fn is_part(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([a, m, t]) if is_amount(a) && is_substance(m) && is_temperature(t))
}
fn shown(e: &Expr) -> String {
    let Some([v, u]) = e.args_of("Quantity") else { return e.to_string() };
    let u = match u.as_str().unwrap_or("") { "degC" => "\u{b0}C", "degF" => "\u{b0}F", u => u };
    format!("{v} {u}")
}
pub fn said_part(e: &Expr) -> String {
    match e.args() { [a, m, t] => format!("{} of {} at {}", shown(a), m.as_str().unwrap_or(""), shown(t)), _ => e.to_string() }
}
pub fn said_span(e: &Expr) -> String {
    match e.args() { [a, b] => format!("{} to {}", shown(a), shown(b)), _ => e.to_string() }
}
/// `2 mol`, `2 moles`, and `2` behind the letter n.
pub fn moles(t: &str) -> Option<Expr> {
    let t = t.trim();
    unit::read(t).or_else(|| typed(["moles", "mole", "mols"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t).trim()).map(|v| quantity(v, "mol"))).filter(is_moles)
}
pub fn is_moles(e: &Expr) -> bool {
    is(e, "mol") && base(e).is_some_and(|x| x > 0.0)
}
pub fn gas(t: &str) -> Option<Expr> {
    crate::matter::gas(t).map(|g| Expr::str(g.0.split('|').next().unwrap_or("")))
}
