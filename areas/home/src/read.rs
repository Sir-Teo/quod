//! What people type about a home: 4 x 5 m, 0.30 per kWh, 7 l/100km, 750 g for 3.20.
use quod_area::unit::{self, exact, quantity, typed};
use quod_area::{fold, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

fn dim(u: &str) -> Option<unit::Dim> {
    unit::unit(u).map(|u| u.dim)
}
/// A quantity above 0 of the same kind as `like`.
pub fn is(e: &Expr, like: &str) -> bool {
    unit::is(e) && unit::of(e).map(|u| u.dim) == dim(like) && positive(&e.args()[0])
}
fn positive(e: &Expr) -> bool {
    unit_number(e).is_some_and(|x| x > 0.0)
}
fn unit_number(e: &Expr) -> Option<f64> {
    quod_area::draw::num(e)
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn rat(n: Rat, u: &str) -> Expr {
    quantity(Expr::rat(n), u)
}
/// The number of a quantity in another unit.
pub fn number(cx: &Cx, e: &Expr, to: &str) -> R<Rat> {
    let of = || {
        let (v, u, t) = (e.args_of("Quantity")?[0].clone(), unit::of(e)?, unit::unit(to)?);
        let v = v.as_rat().or_else(|| v.as_real().and_then(Rat::from_f64))?;
        (u.dim == t.dim && u.pi == t.pi && u.zero.is_zero()).then(|| &(&v * &u.factor) * &t.factor.recip())
    };
    match of() { Some(r) => Ok(r), None => cx.refuse(No::Input, "This needs a number written out, with its unit") }
}
/// The unit of a quantity as it was given.
pub fn unit_of(e: &Expr) -> &str {
    e.args_of("Quantity").and_then(|a| a[1].as_str()).unwrap_or("")
}
/// Is this one measured in feet, inches or yards?
pub fn imperial(e: &Expr) -> bool {
    let u = unit_of(e).to_lowercase().replace(' ', "");
    if ["feet", "foot", "yard", "inch", "sqft", "sqyd", "sqin", "cuft", "cuyd", "acre"].iter().any(|n| u.contains(n)) {
        return true;
    }
    ["ft", "foot", "feet", "in", "yd", "yard", "mi", "sq", "gal"].iter().any(|n| u == *n || u.starts_with(&format!("{n}^")) || u.starts_with(n) && n.len() > 2)
}

// ---------- sizes ----------

/// `4 x 5 m`, `4 m by 5 m`, `12' x 14'`: a unit that stands only at the end counts for all.
fn sides(t: &str, n: usize) -> Option<Vec<Expr>> {
    let low = t.trim().to_lowercase().replace(['×', '*'], " x ");
    let mut low = low.replace(" by ", " x ");
    // 30x40 cm
    let b: Vec<char> = low.chars().collect();
    let cut = |k: usize| b[k] == 'x' && k > 0 && (b[k - 1].is_ascii_digit() || matches!(b[k - 1], ' ' | '\'' | '"') || b[..k].iter().collect::<String>().ends_with(['m', 't', 'n', 'd', 'h', 's'])) && b.get(k + 1).is_some_and(|c| c.is_ascii_digit() || matches!(c, ' ' | '.'));
    low = (0..b.len()).map(|k| if cut(k) { " \u{1} ".to_string() } else { b[k].to_string() }).collect();
    let parts: Vec<&str> = low.split('\u{1}').map(str::trim).collect();
    if parts.len() != n {
        return None;
    }
    let feet = |p: &str| p.replace('\u{2032}', "'").replace('\u{2033}', "\"").strip_suffix('\'').map(|x| format!("{x} ft")).or_else(|| p.strip_suffix('"').filter(|p| !p.contains('\'')).map(|x| format!("{x} in"))).unwrap_or(p.into());
    let read = |p: &str| unit::read(&feet(p)).filter(|e| is(e, "m"));
    let last = read(parts[n - 1])?;
    // A bare number has the unit of the next one that has any: 3 x 1.2 m x 20 cm is 3 m, 1.2 m, 20 cm
    let mut v = vec![last];
    for p in parts[..n - 1].iter().rev() {
        let end = unit_of(&v[0]).to_string();
        v.insert(0, read(p).or_else(|| Some(quantity(typed(p).filter(positive)?, &end)))?);
    }
    Some(v)
}
fn lengths(e: &Expr, n: usize) -> bool {
    e.args_of("List").is_some_and(|v| v.len() == n && v.iter().all(|x| is(x, "m")))
}
pub fn is_flat(e: &Expr) -> bool {
    lengths(e, 2)
}
pub fn read_flat(t: &str) -> Option<Expr> {
    sides(t, 2).map(list)
}
/// `12 m2`, `4 x 5 m`, and `square metre` for one of them
pub fn read_ground(t: &str) -> Option<Expr> {
    let one = match t.trim() { "m2" | "m^2" | "m²" | "sqm" | "square metre" | "square meter" => Some("m^2"), "square foot" | "sq ft" | "ft2" | "ft^2" => Some("ft^2"), _ => None };
    read_flat(t).or_else(|| unit::read(t)).or_else(|| Some(rat(Rat::from(1), one?))).filter(is_ground)
}
pub fn is_ground(e: &Expr) -> bool {
    is(e, "m^2") || is_flat(e)
}
/// Three lengths, or an area and a depth.
pub fn is_box(e: &Expr) -> bool {
    lengths(e, 3) || matches!(e.args_of("List"), Some([a, d]) if is(a, "m^2") && is(d, "m"))
}
/// `4 m x 3 m x 10 cm`, `10 x 10 ft patio 4 inches thick`, `20 m2 10 cm deep`
pub fn read_box(t: &str) -> Option<Expr> {
    if let Some(v) = sides(t, 3) {
        return Some(list(v));
    }
    let low = t.trim().to_lowercase();
    let low = ["deep", "thick", "high", "in depth"].iter().fold(low.as_str(), |s, w| s.trim_end_matches(w).trim());
    // The depth starts at the last number that has a unit
    let v: Vec<&str> = low.split_whitespace().collect();
    (1..=2).filter(|k| *k < v.len()).find_map(|k| {
        let d = unit::read(&v[v.len() - k..].join(" ")).filter(|d| is(d, "m"))?;
        let mut rest = v[..v.len() - k].join(" ");
        for w in [",", " and", " with", " at", " to a depth of", " by", " x"] { rest = rest.trim_end_matches(w).trim().into() }
        for w in ["slab", "patio", "path", "driveway", "base", "floor", "raised bed", "garden bed", "bed", "area", "sandpit", "planter", "foundation", "footing", "room", "garden"] { rest = rest.trim_end_matches(w).trim().into() }
        let ground = read_flat(&rest).map(|f| f.args().to_vec()).or_else(|| Some(vec![unit::read(&rest).filter(|e| is(e, "m^2"))?]))?;
        Some(list(ground.into_iter().chain([d]).collect()))
    }).filter(is_box)
}
/// `30x30 cm`, `20 cm` for a square one, `60x60`, which people say of tiles in centimetres
pub fn read_tile(t: &str) -> Option<Expr> {
    let cm = |t: &str| { let v: Vec<Expr> = t.split(['x', '×']).map(|p| exact(p.trim())).collect::<Option<_>>()?; (v.len() == 2 && v.iter().all(|x| unit_number(x).is_some_and(|x| (5.0..=300.0).contains(&x)))).then(|| list(v.into_iter().map(|x| quantity(x, "cm")).collect())) };
    read_flat(t).or_else(|| cm(t.trim())).or_else(|| unit::read(t).filter(|e| is(e, "m")).map(|e| list(vec![e.clone(), e]))).filter(is_flat)
}
pub fn said_sides(e: &Expr) -> String {
    e.args().iter().map(said).collect::<Vec<_>>().join(" x ")
}
/// `4 m`, `3.2 kg`
pub fn said(e: &Expr) -> String {
    match e.args_of("Quantity") {
        Some([n, u]) => {
            let (n, u) = (plain(n), u.as_str().unwrap_or(""));
            match u { "$" | "EUR" | "GBP" => format!("{}{n}", match u { "EUR" => "€", "GBP" => "£", u => u }), u => format!("{n} {u}") }
        }
        _ => e.as_str().map_or_else(|| plain(e), String::from),
    }
}
/// At most six digits, without zeros at the end.
pub fn plain(e: &Expr) -> String {
    let Some(x) = unit_number(e) else { return e.to_string() };
    let places = (5 - x.abs().max(1e-9).log10().floor() as i32).clamp(0, 9) as usize;
    let t = format!("{x:.places$}");
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').into() } else { t }
}

// ---------- money ----------

/// `3.20`, `$3.20`, `3.20 euros`, `30 cents`, `30p`. A price without a currency stays a plain number: it is in whatever the
/// person pays with.
pub fn read_money(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let low = low.strip_prefix("only ").unwrap_or(&low);
    if low.starts_with(['$', '€', '£']) {
        return unit::read(low).filter(is_money);
    }
    let k = low.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(low.len());
    let (n, u) = (typed(&low[..k])?.as_rat()?, low[k..].trim());
    let cent = Rat::frac(1, 100);
    Some(match u {
        "" => Expr::rat(n),
        "euro" | "euros" | "eur" | "€" => rat(n, "EUR"),
        "dollar" | "dollars" | "$" | "bucks" => rat(n, "$"),
        "pound" | "pounds" | "gbp" | "£" => rat(n, "GBP"),
        "cent" | "cents" | "ct" | "c" => Expr::rat(&n * &cent),
        "p" | "pence" => rat(&n * &cent, "GBP"),
        u => { let u = u.to_uppercase(); if unit::table::COINS.split(' ').any(|c| c == u) { rat(n, &u) } else { return None } }
    }).filter(is_money)
}
/// An amount of money above 0, or a number that stands for one.
pub fn is_money(e: &Expr) -> bool {
    if e.is_number() { positive(e) } else { is(e, "$") }
}
/// `0.30 per kWh`, `30 cents/kWh`, `$3.50 a gallon`: money for one of something, `Quantity[3/10, "1/kWh"]` where no currency
/// is named.
fn per(t: &str, like: &[&str]) -> Option<Expr> {
    let low = t.trim().replace('/', " per ");
    let cut = [" per ", " a ", " an ", " each ", " for a ", " for one ", " for 1 "].iter().filter_map(|w| Some((low.find(w)?, w.len()))).min()?;
    let (price, u) = (read_money(&low[..cut.0])?, low[cut.0 + cut.1..].trim());
    let u = u.strip_prefix("1 ").unwrap_or(u);
    let u = match u.to_lowercase().as_str() { "kwh" | "kw h" | "kilowatt hour" | "kilowatt-hour" | "unit" => "kWh".to_string(), "sq m" | "square meter" | "square metre" | "m2" | "m²" | "sqm" => "m^2".into(), "sq ft" | "square foot" | "sqft" | "ft2" => "ft^2".into(), "liter" | "litre" | "l" => "L".into(), "gallon" | "gal" => "gal".into(), "uk gallon" | "imperial gallon" => "ukgallon".into(), "kilo" => "kg".into(), _ => u.to_string() };
    let d = dim(&u)?;
    like.iter().any(|l| dim(l) == Some(d)).then(|| match price.args_of("Quantity") {
        Some([n, c]) => quantity(n.clone(), &format!("{}/{u}", c.as_str().unwrap_or("$"))),
        _ => quantity(price, &format!("1/{u}")),
    })
}
/// Money for one of `like`, with or without a currency.
fn is_per(e: &Expr, like: &str) -> bool {
    is(e, &format!("$/{like}")) || is(e, &format!("1/{like}"))
}
pub fn is_energy_price(e: &Expr) -> bool {
    is_per(e, "kWh")
}
pub fn read_energy_price(t: &str) -> Option<Expr> {
    // "at 0.30" beside watts and hours can only be the price of a kilowatt hour, and the page says so
    // and 3 kWh are an amount and no price
    per(t, &["kWh"]).or_else(|| Some(t.trim()).filter(|t| !t.to_lowercase().ends_with('h')).and_then(|t| per(&format!("{t} per kWh"), &["kWh"])))
}
pub fn is_fuel_price(e: &Expr) -> bool {
    is_per(e, "L")
}
pub fn read_fuel_price(t: &str) -> Option<Expr> {
    per(t, &["L"])
}
pub fn is_area_price(e: &Expr) -> bool {
    is_per(e, "m^2")
}
pub fn read_area_price(t: &str) -> Option<Expr> {
    per(t, &["m^2"])
}
/// `0.3 per kWh`
pub fn said_price(e: &Expr) -> String {
    let Some([n, u]) = e.args_of("Quantity") else { return e.to_string() };
    let (c, of) = u.as_str().and_then(|u| u.split_once('/')).unwrap_or(("1", ""));
    let of = if of == "ukgallon" { "UK gallon" } else { of };
    match c { "1" => format!("{} per {of}", plain(n)), c => format!("{} per {of}", said(&quantity(n.clone(), c))) }
}

/// `60 W`, `100w`, `2kw`: people write the W small.
pub fn read_power(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase().replace('-', " ");
    let n = low.strip_suffix("kw").map(|n| (n, "kW")).or_else(|| low.strip_suffix('w').map(|n| (n, "W")));
    n.and_then(|(n, u)| Some(quantity(typed(n.trim())?, u))).or_else(|| unit::read(&low)).or_else(|| unit::read(t)).filter(is_power)
}
/// `60 kWh`, `75 Wh`, `5000 mAh`: what a battery holds.
pub fn is_battery(e: &Expr) -> bool {
    is(e, "J") || is(e, "Ah")
}
pub fn read_battery(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    ["kwh", "wh", "mah", "ah"].iter().zip(["kWh", "Wh", "mAh", "Ah"]).find_map(|(w, u)| low.strip_suffix(w).and_then(|n| typed(n.trim())).map(|n| quantity(n, u))).filter(is_battery)
}
/// `1.1 kwh`: the kilowatt hour in small letters too, as people type it
pub fn read_wash(t: &str) -> Option<Expr> {
    read_battery(t).filter(is_wash)
}
pub fn is_wash(e: &Expr) -> bool {
    is(e, "J")
}
/// `20 to 80 %`, `from 20% to 80%`: two parts of a battery, the second one larger
pub fn read_charge(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace("percent", "%");
    let low = low.strip_prefix("from ").unwrap_or(&low);
    let (a, b) = low.split_once(" to ").or_else(|| low.split_once('-'))?;
    b.trim().ends_with('%').then_some(())?;
    let part = |t: &str| exact(t.trim().trim_end_matches('%').trim()).and_then(|e| e.as_rat()).map(|r| Expr::rat(&r / &Rat::from(100)));
    Some(Expr::list(vec![part(a)?, part(b)?])).filter(is_charge)
}
pub fn is_charge(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([a, b]) if [a, b].iter().all(|x| x.as_rat().is_some_and(|r| r >= Rat::from(0) && r <= Rat::from(1))))
}
/// `15 degrees`, `15 c`, `60 f`: water out of the tap, in Celsius unless something else is said
pub fn read_warmth(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace('\u{b0}', " deg ");
    let k = low.find(|c: char| !(c.is_ascii_digit() || ".,".contains(c)))?;
    let unit = match low[k..].split_whitespace().collect::<Vec<_>>().join(" ").as_str() {
        "degrees" | "degree" | "deg" | "c" | "degc" | "deg c" | "celsius" | "degrees c" | "degrees celsius" => "degC",
        "f" | "degf" | "deg f" | "fahrenheit" | "degrees f" | "degrees fahrenheit" => "degF",
        _ => return None,
    };
    Some(quantity(exact(&low[..k])?, unit))
}
pub fn is_warmth(e: &Expr) -> bool {
    is(e, "K")
}
/// `w32`, `w32 l34`, `32/34`: inches round the waist and along the leg
pub fn read_jeans(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace('/', " l");
    let v: Vec<(char, i64)> = low.split_whitespace().map(|w| { let c = w.chars().next()?; let n = if c.is_ascii_digit() { w } else { &w[c.len_utf8()..] }; Some((c, n.parse().ok()?)) }).collect::<Option<_>>()?;
    let fits = |n: i64| (20..=60).contains(&n);
    match v[..] {
        [('w', a)] if fits(a) => Some(Expr::list(vec![a.into()])),
        [(c, a), ('l', b)] if (c == 'w' || c.is_ascii_digit()) && fits(a) && fits(b) => Some(Expr::list(vec![a.into(), b.into()])),
        _ => None,
    }
}
pub fn is_jeans(e: &Expr) -> bool {
    e.is_list() && (1..=2).contains(&e.args().len()) && e.args().iter().all(|x| x.as_i64().is_some_and(|n| (20..=60).contains(&n)))
}
/// `3 times a week`, `every day`: how often in a week
pub fn read_often(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let low = low.replace("per ", "a ").replace("every ", "a ").replace("each ", "a ");
    let (n, each) = match low.as_str() { "daily" | "a day" => (Rat::from(1), 7), "weekly" | "a week" => (Rat::from(1), 1), t => {
        let (n, each) = t.strip_suffix(" a day").map(|n| (n, 7)).or_else(|| t.strip_suffix(" a week").map(|n| (n, 1)))?;
        (match n { "once" => Rat::from(1), "twice" => Rat::from(2), n => exact(n.strip_suffix(" times").or_else(|| n.strip_suffix("x"))?.trim())?.as_rat()? }, each)
    } };
    Some(Expr::rat(&n * &Rat::from(each))).filter(positive)
}
pub fn is_power(e: &Expr) -> bool {
    is(e, "W")
}

// ---------- fuel ----------

/// `7 l/100km`, `7 litres per 100 km`, `25 mpg`, `25 uk mpg`, `15 km/l`
pub fn read_use(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace(" per ", "/").replace(" / ", "/").replace("litres", "l").replace("liters", "l").replace("litre", "l").replace("liter", "l").replace("miles/gallon", "mpg").replace("mi/gal", "mpg").replace("kilometers", "km").replace("kilometres", "km");
    let k = low.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
    let (n, u) = (exact(&low[..k])?.as_rat()?, low[k..].trim());
    Some(match u.replace(' ', "").as_str() {
        "l/100km" | "l/100" | "lon100km" | "lfor100km" => rat(&n * &Rat::frac(1, 100), "L/km"),
        "km/l" | "kmpl" | "kml" => rat(n, "km/L"),
        "mpg" | "usmpg" | "mpgus" | "mpg(us)" => rat(n, "mi/gal"),
        "ukmpg" | "mpguk" | "mpg(uk)" | "imperialmpg" | "mpgimperial" => rat(n, "mi/ukgallon"),
        _ => return None,
    }).filter(is_use)
}
pub fn is_use(e: &Expr) -> bool {
    is(e, "L/km") || is(e, "km/L")
}
pub fn said_use(e: &Expr) -> String {
    let Some([n, u]) = e.args_of("Quantity") else { return e.to_string() };
    match (n.as_rat(), u.as_str()) {
        (Some(r), Some("L/km")) => format!("{} L per 100 km", plain(&Expr::rat(&r * &Rat::from(100)))),
        (_, Some("mi/gal")) => format!("{} miles per gallon", plain(n)),
        (_, Some("mi/ukgallon")) => format!("{} miles per UK gallon", plain(n)),
        _ => said(e),
    }
}

// ---------- offers ----------

const COUNT: &[&str] = &["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
/// `750 g`, `6 x 330 ml`, `6`, `12 eggs`: an amount, or a number of pieces.
fn amount(t: &str) -> Option<Expr> {
    let t = t.trim();
    let low = t.to_lowercase();
    if let Some((a, b)) = low.split_once(" x ").or_else(|| low.split_once('x').filter(|(a, b)| a.trim().parse::<u32>().is_ok() && b.starts_with(|c: char| c.is_ascii_digit() || c == ' '))) {
        let (n, one) = (exact(a.trim())?.as_rat()?, amount(b)?);
        let [v, u] = one.args_of("Quantity")? else { return None };
        return Some(rat(&n * &v.as_rat()?, u.as_str()?));
    }
    if let Some(q) = unit::read(t).filter(|q| ["g", "L", "m", "m^2"].iter().any(|u| is(q, u))) {
        return Some(q);
    }
    let (n, thing) = low.split_once(' ').unwrap_or((&low, ""));
    let n = exact(n).or_else(|| COUNT.iter().position(|c| *c == n).map(|k| Expr::from(k as i64 + 1))).filter(positive)?;
    // A word after the number is a thing that is counted, and not a unit that was misspelt
    let word = thing.len() > 2 && !thing.starts_with("which") && !thing.starts_with("what") && unit::unit(thing.split(' ').next()?).is_none() && thing.chars().all(|c| c.is_alphabetic() || c == ' ') && thing.split(' ').count() < 3;
    (thing.is_empty() || word).then_some(n)
}
/// `750 g for 3.20`, `3.20 for 750 g`, `6 at 2.50`, `750 g 3.20`: `{amount, price}`
pub fn read_offer(t: &str) -> Option<Expr> {
    let low = t.trim().trim_start_matches("a ").trim_start_matches("the ");
    let low = low.strip_prefix("pack of ").unwrap_or(low);
    // $1.80 each
    if let Some(p) = [" each", " a piece", " apiece"].iter().find_map(|w| low.strip_suffix(w)) {
        return Some(list(vec![Expr::from(1), read_money(p)?])).filter(is_offer);
    }
    let pair = |a: &str, p: &str| {
        let a = a.trim().trim_end_matches(',').trim_end_matches(" costs").trim_end_matches(" pack").trim_end_matches(" bottle").trim_end_matches(" bag").trim_end_matches(" box");
        let n = amount(a)?;
        // Six eggs stay eggs in the answer
        let thing = a.split_once(' ').filter(|_| n.is_number()).map(|x| Expr::str(x.1.trim()));
        Some(list([n, read_money(p)?].into_iter().chain(thing).collect()))
    };
    [" for ", " at ", " costs ", " cost ", " is ", " = ", " @ "].iter().find_map(|w| {
        let (a, b) = low.split_once(w)?;
        pair(a, b).or_else(|| if *w == " for " { pair(b, a) } else { None })
    }).or_else(|| {
        let (a, p) = low.rsplit_once(' ')?;
        if a.trim_end_matches(',').ends_with(|c: char| c.is_ascii_digit()) { None } else { pair(a, p) }
    }).filter(is_offer)
}
pub fn is_offer(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([a, p, thing @ ..]) if (thing.is_empty() || a.is_number() && matches!(thing, [t] if t.as_str().is_some())) && (a.is_number() && positive(a) || ["g", "L", "m", "m^2"].iter().any(|u| is(a, u))) && is_money(p))
}
pub fn said_offer(e: &Expr) -> String {
    let Some([a, p, thing @ ..]) = e.args_of("List") else { return e.to_string() };
    // A price has two places or none
    let price = match said(p) { t if t.rsplit_once('.').is_some_and(|x| x.1.len() == 1) => t + "0", t => t };
    format!("{}{} for {price}", said(a), thing.first().and_then(Expr::as_str).map_or(String::new(), |t| format!(" {t}")))
}
/// `kg`, `100 g`, `litre`: what a price is for.
pub fn read_measure(t: &str) -> Option<Expr> {
    unit::read(t).or_else(|| Some(quantity(Expr::from(1), match t.trim() { "kilo" => "kg", "litre" | "liter" => "L", u => u }))).filter(is_measure)
}
pub fn is_measure(e: &Expr) -> bool {
    e.as_str().is_some() || ["g", "L", "m", "m^2"].iter().any(|u| is(e, u))
}
/// Two to eight of them, between commas, "or", "and" or "vs"
pub fn read_offers(t: &str) -> Option<Expr> {
    let mut t = t.trim().to_string();
    for w in [" or ", " vs ", " vs. ", " versus ", " and ", " than ", ";", ", "] {
        t = t.replace(w, "\u{1}");
    }
    let v: Vec<Expr> = t.split('\u{1}').map(str::trim).filter(|p| !p.is_empty()).map(read_offer).collect::<Option<_>>()?;
    Some(list(v)).filter(is_offers)
}
pub fn is_offers(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| (2..=8).contains(&v.len()) && v.iter().all(is_offer))
}
pub fn said_offers(e: &Expr) -> String {
    e.args().iter().map(said_offer).collect::<Vec<_>>().join(", ")
}

// ---------- how long something runs ----------

/// `3 hours`, `3 hours a day`, `3 hours a day for 30 days`, `all night`, `24/7`: a time; `{time of a day, time in all}`; or
/// the words that need an assumption.
pub fn read_running(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let time = |t: &str| unit::read(t).filter(|e| is(e, "s"));
    let once = |t: &str| match t { "a day" | "one day" | "1 day" | "all day" | "all day long" => time("24 h"), "a week" | "one week" => time("7 d"), "a month" | "one month" => time("30 d"), "a year" | "one year" => time("365 d"), "an hour" | "one hour" => time("1 h"), "half an hour" => time("30 min"), t => time(t) };
    match low.as_str() {
        "all night" | "overnight" | "a night" | "one night" | "the whole night" => return Some(Expr::str("all night")),
        "24/7" | "24 7" | "nonstop" | "all the time" | "continuously" | "around the clock" => return Some(list(vec![time("24 h")?, time("365 d")?])),
        _ => {}
    }
    for w in [" a day", " per day", " daily", " every day", " each day", "/day", " a night", " per night", " every night"] {
        if let Some((a, rest)) = low.split_once(w) {
            let rest = rest.trim();
            let all = if rest.is_empty() { time("1 d")? } else { once(rest.strip_prefix("for ").or(rest.strip_prefix("over ")).unwrap_or(rest))? };
            return Some(list(vec![once(a)?, all])).filter(is_running);
        }
    }
    once(&low).filter(is_running)
}
pub fn is_running(e: &Expr) -> bool {
    e.as_str() == Some("all night") || is(e, "s") || matches!(e.args_of("List"), Some([a, b]) if is(a, "s") && is(b, "s"))
}
pub fn said_running(e: &Expr) -> String {
    match e.args_of("List") { Some([a, b]) => format!("{} a day for {}", said(a), said(b)), _ => e.as_str().map_or_else(|| said(e), String::from) }
}

// ---------- mixing ----------

/// `1:10`, `1 to 10`, `1 part to 10 parts`
pub fn read_ratio(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace("parts", "").replace("part", "");
    let v: Vec<Expr> = if low.contains(':') { low.split(':').map(|p| exact(p.trim())).collect::<Option<_>>()? } else { low.split(" to ").map(|p| exact(p.trim())).collect::<Option<_>>()? };
    Some(list(v)).filter(is_ratio)
}
pub fn is_ratio(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| (2..=5).contains(&v.len()) && v.iter().all(|x| x.is_number() && positive(x)))
}
pub fn said_ratio(e: &Expr) -> String {
    e.args().iter().map(plain).collect::<Vec<_>>().join(":")
}
/// `2 l of 40%`, `2 l at 40 %`: `{amount, share}`
pub fn read_part(t: &str) -> Option<Expr> {
    let low = t.trim();
    if let Some(a) = low.strip_suffix("water").map(|a| a.trim().trim_end_matches(" of")) {
        return Some(list(vec![unit::read(a)?, Expr::from(0)])).filter(is_part);
    }
    // 2 l of 40%, 2 l 40% alcohol
    let bare = || low.split_once('%').and_then(|(a, _)| a.trim().rsplit_once(' ')).map(|(a, _)| (a, &low[a.len()..]));
    let (a, s) = [" of ", " at ", " with "].iter().find_map(|w| low.split_once(w)).or_else(bare)?;
    // A word may stand behind the first strength: 2 l of 40% alcohol
    let s = s.trim();
    let k = s.find('%').map(|k| k + 1).or_else(|| s.find("percent").map(|k| k + 7))?;
    if !s[k..].trim().chars().all(|c| c.is_alphabetic() || c == ' ') || s[k..].split_whitespace().count() > 2 {
        return None;
    }
    let n = exact(s[..k].trim_end_matches('%').trim_end_matches("percent").trim())?.as_rat()?;
    Some(list(vec![unit::read(a)?, Expr::rat(&n * &Rat::frac(1, 100))])).filter(is_part)
}
pub fn is_part(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([a, s]) if (is(a, "L") || is(a, "kg")) && s.is_number() && unit_number(s).is_some_and(|x| (0.0..=1.0).contains(&x)))
}
pub fn said_part(e: &Expr) -> String {
    match e.args_of("List") { Some([a, s]) => format!("{} of {}", said(a), percent(s)), _ => e.to_string() }
}
pub fn percent(s: &Expr) -> String {
    format!("{} %", plain(&s.as_rat().map_or(s.clone(), |r| Expr::rat(&r * &Rat::from(100)))))
}

// ---------- running and riding ----------

/// `5:30 per km`, `9 min per mile`: time for one of a length
pub fn read_pace(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace(" per ", "/").replace(" a ", "/").replace(" / ", "/");
    let (a, u) = low.split_once('/')?;
    let u = match u.trim() { "km" | "k" | "kilometer" | "kilometre" => "km", "mile" | "mi" | "m" => "mi", _ => return None };
    let a = a.trim().trim_end_matches(" min").trim_end_matches("min").trim_end_matches(" minutes");
    let s = match a.split_once(':') {
        Some((m, s)) => { let (m, s) = (m.parse::<i64>().ok()?, s.parse::<i64>().ok().filter(|x| *x < 60 && s.len() == 2)?); Rat::from(60 * m + s) }
        None => &exact(a)?.as_rat()? * &Rat::from(60),
    };
    Some(rat(s, &format!("s/{u}"))).filter(is_pace)
}
pub fn is_pace(e: &Expr) -> bool {
    is(e, "s/km")
}
pub fn said_pace(e: &Expr) -> String {
    let Some([n, u]) = e.args_of("Quantity") else { return e.to_string() };
    let s = unit_number(n).unwrap_or(0.0).round() as i64;
    if matches!(u.as_str(), Some("s/km" | "s/mi")) { format!("{}:{:02} per {}", s / 60, s % 60, if u.as_str() == Some("s/mi") { "mile" } else { "km" }) } else { said(e) }
}
/// `5 km`, `marathon`, `10k`
pub fn read_race(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    match low.as_str() {
        "a mile" | "mile" | "one mile" => Some(rat(Rat::from(1), "mi")),
        "a kilometer" | "a kilometre" | "a km" => Some(rat(Rat::from(1), "km")),
        "marathon" | "a marathon" | "full marathon" => Some(rat(Rat::frac(42195, 1000), "km")),
        "half marathon" | "a half marathon" | "half" => Some(rat(Rat::frac(210975, 10000), "km")),
        t => t.strip_suffix('k').and_then(exact).map(|n| quantity(n, "km")).or_else(|| unit::read(t)).filter(|e| is(e, "m")),
    }
}
/// `25 min`, `3:59:30`; of `1:45` the length decides whether these are hours, so it stays as it is.
pub fn read_finish(t: &str) -> Option<Expr> {
    let v: Vec<&str> = t.trim().split(':').collect();
    let n = |k: usize| v[k].parse::<i64>().ok().filter(|x| *x < 60 && (k == 0 || v[k].len() == 2));
    match v.len() {
        1 => unit::read(t),
        2 => Some(Expr::str(format!("{}:{:02}", n(0)?, n(1)?))),
        3 => Some(quantity(Expr::from(3600 * n(0)? + 60 * n(1)? + n(2)?), "s")),
        _ => None,
    }.filter(is_finish)
}
pub fn is_finish(e: &Expr) -> bool {
    is(e, "s") || e.as_str().and_then(|t| t.split_once(':')).is_some_and(|(a, b)| [a, b].iter().all(|x| x.parse::<u32>().is_ok()) && a.len() < 3 && b.len() == 2)
}
/// `6000 x 4000`, `1920x1080 pixels`
pub fn read_pixels(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let low = low.trim_end_matches(" pixels").trim_end_matches(" pixel").trim_end_matches(" px").trim_end_matches("px").replace(['×', '*'], "x").replace(" by ", "x");
    let v: Vec<Expr> = low.split('x').map(|p| p.trim().parse::<i64>().ok().map(Expr::from)).collect::<Option<_>>()?;
    Some(list(v)).filter(is_pixels)
}
pub fn is_pixels(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([a, b]) if [a, b].iter().all(|x| x.as_i64().is_some_and(|n| (1..=1_000_000).contains(&n))))
}
pub fn said_pixels(e: &Expr) -> String {
    e.args().iter().map(plain).collect::<Vec<_>>().join(" x ")
}
