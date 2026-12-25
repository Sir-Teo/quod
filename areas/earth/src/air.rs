//! Climate of towns, carbon dioxide and warming, what the air is made of, gravity, and the compass.
use crate::ground::*;
use quod_area::draw::num;
use quod_area::unit::{exact, quantity};
use quod_area::{pack, say, Cx, No, Out, Pack, R};
use quod_expr::Expr;

pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
static CLIMATE: Pack = pack!("climate.txt");
static CO2: Pack = pack!("co2.txt");
static WARMING: Pack = pack!("warming.txt");

// ---------- where ----------

struct Spot { name: String, lat: f64, lon: f64, exact: bool }
/// Position and name of a place, by the area `maps`. A country has many climates, so one is not taken for its capital.
fn spot(cx: &mut Cx, e: &Expr, what: &str) -> R<Spot> {
    if let Some(t) = e.as_str() {
        let v = cx.value(&Expr::call("CountryPosition", vec![Expr::str(t)]))?;
        if let [name, _, _, capital, ..] = v.args() {
            if name.as_str().map(plain) != capital.as_str().map(plain) { return cx.refuse(No::Input, say!("{what} differs from place to place in {name}. Ask for a town, such as {capital}", what, name, capital)) }
        }
    }
    // A town first, because most such questions are about one, and then what else has a name
    if e.as_str().is_some() {
        if let Some([n, _, a, b, ..]) = cx.attempt(&Expr::call("CityPosition", vec![e.clone()]), 5_000_000)?.as_ref().ok().map(Expr::args) {
            return Ok(Spot { name: n.as_str().unwrap_or("").into(), lat: num(a).unwrap_or(0.0), lon: num(b).unwrap_or(0.0), exact: false });
        }
    }
    let v = cx.value(&Expr::call("GeoCoordinates", vec![e.clone()]))?;
    match v.args().first().map(Expr::args) {
        Some([a, b]) => Ok(Spot { name: e.as_str().map_or_else(|| "this position".into(), str::to_string), lat: num(a).unwrap_or(0.0), lon: num(b).unwrap_or(0.0), exact: e.as_str().is_none() }),
        _ => cx.refuse(No::Input, say!("Where {e} lies is not known here", e)),
    }
}
/// Numbers as `tools/climate.py` writes them: five bits a letter, the lowest first, the sign last.
fn numbers(t: &str) -> Vec<i32> {
    let (mut out, mut v, mut shift) = (vec![], 0i32, 0);
    for b in t.bytes() {
        let b = i32::from(b) - 63;
        v |= (b & 31) << shift;
        shift += 5;
        if b < 32 { out.push(if v & 1 == 1 { !(v >> 1) } else { v >> 1 }); (v, shift) = (0, 0) }
    }
    out
}
struct Climate { height: f64, mean: [f64; 12], high: [f64; 12], low: [f64; 12], rain: [f64; 12], station: Option<&'static str> }
/// The row of a town: the same place, or for degrees the nearest one, with its distance in km.
fn row(s: &Spot) -> Option<(Climate, f64)> {
    let mut best: Option<(f64, &'static str)> = None;
    for l in CLIMATE.text().lines().filter(|l| !l.starts_with('#')) {
        // Two numbers of at most four letters each stand in front, the latitude and the longitude
        let v = numbers(l.get(..8)?);
        let (dy, dx) = (f64::from(v[0]) / 100.0 - s.lat, (f64::from(v[1]) / 100.0 - s.lon) * s.lat.to_radians().cos());
        let d = 111.2 * dy.hypot(dx);
        if best.is_none_or(|b| d < b.0) { best = Some((d, l)) }
    }
    let (d, l) = best?;
    let (code, station) = l.split_once('\t').map_or((l, None), |(a, b)| (a, Some(b)));
    let v = numbers(code);
    if v.len() < 51 { return None }
    let twelve = |k: usize, by: f64| { let mut at = 0; std::array::from_fn(|m| { at += v[3 + 12 * k + m]; f64::from(at) / by }) };
    let (mean, up, down, rain): ([f64; 12], [f64; 12], [f64; 12], [f64; 12]) = (twelve(0, 10.0), twelve(1, 2.0), twelve(2, 2.0), twelve(3, 1.0));
    Some((Climate { height: f64::from(v[2]), mean, high: std::array::from_fn(|m| mean[m] + up[m]), low: std::array::from_fn(|m| mean[m] - down[m]), rain, station }, d))
}
fn climate(cx: &mut Cx, e: &Expr, what: &str) -> R<(Climate, String)> {
    let s = spot(cx, e, what)?;
    let Some((c, d)) = row(&s).filter(|x| x.1 < if s.exact { 40.0 } else { 6.0 }) else {
        return cx.refuse(No::Unsupported, say!("There is no climate of {name} here. The table has towns with 50,000 people and more, and capitals. Give latitude and longitude for the nearest one", name = s.name.clone()))
    };
    match c.station {
        Some(n) => { source(cx, "NOAA NCEI", "U.S. Climate Normals 1991-2020", "public domain"); cx.note(say!("Measured at the station {n}, means of 1991 to 2020", n = nice(n))) }
        None => { source(cx, "CHELSA V2.1", "climatologies 1981-2010 at 1 km, Karger et al. 2017, doi 10.16904/envidat.228", "CC0 1.0"); cx.note("Means of 1981 to 2010, worked out for a square of 1 km from weather models and heights. At stations in the United States it was within 1.6 °C in nine months of ten, and the rain of a year mostly within a quarter. The middle of a large city is often 1 to 2 °C warmer than this, and so are recent years; near mountains and coasts the rain can be off by half") }
    }
    if s.exact { cx.note(say!("At the nearest town of the table, {d} km away, {h} m above the sea", d = rounded(d, 0), h = rounded(c.height, 0))) }
    Ok((c, s.name))
}
/// "SEATTLE SAND POINT WEATHER FO, WA" as the source has it, in small letters.
fn nice(t: &str) -> String {
    t.split(' ').map(|w| if w.len() < 3 { w.to_string() } else { let mut c = w.chars(); c.next().map(|x| x.to_string() + &c.as_str().to_lowercase()).unwrap_or_default() }).collect::<Vec<_>>().join(" ")
}
fn degrees(x: f64) -> Expr {
    quantity(rounded(x, 1), "degC")
}
fn mm(x: f64) -> Expr {
    quantity(rounded(x, 0), "mm")
}
fn month(e: &Expr) -> usize {
    e.as_i64().map_or(0, |m| (m.clamp(1, 12) - 1) as usize)
}
const DAYS: [f64; 12] = [31.0, 28.25, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];
fn year_mean(m: &[f64; 12]) -> f64 {
    m.iter().zip(DAYS).map(|(a, d)| a * d).sum::<f64>() / 365.25
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The climate")?;
    let (code, words) = koeppen(&c);
    cx.note(say!("Mean temperature of the day and night, the mean highest of a day, the mean lowest of a night, and rain with melted snow. Climate {code} by Köppen: {words}", code, words));
    cx.note(say!("In a year {t} and {r}", t = degrees(year_mean(&c.mean)), r = mm(c.rain.iter().sum())));
    columns(vec![("month", MONTHS.map(Expr::str).to_vec()), ("mean \u{b0}C", tenths(&c.mean)), ("highest \u{b0}C", tenths(&c.high)), ("lowest \u{b0}C", tenths(&c.low)), ("rain mm", c.rain.iter().map(|x| rounded(*x, 0)).collect())]).map(Out::Eval)
}
fn tenths(v: &[f64; 12]) -> Vec<Expr> {
    v.iter().map(|x| rounded(*x, 1)).collect()
}
fn columns(v: Vec<(&str, Vec<Expr>)>) -> R<Expr> {
    Ok(Expr::call("Tabular", vec![Expr::list(v.into_iter().map(|(n, x)| rule(n, Expr::list(x))).collect())]))
}
pub fn chart(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The climate")?;
    let thrice = |f: &dyn Fn(usize) -> Expr| (0..36).map(f).collect::<Vec<_>>();
    let all = [&c.high, &c.mean, &c.low];
    let table = columns(vec![("month", thrice(&|k| Expr::from(k as i64 % 12 + 1))), ("\u{b0}C", thrice(&|k| rounded(all[k / 12][k % 12], 1))), ("temperature", thrice(&|k| Expr::str(["highest of a day", "mean", "lowest of a night"][k / 12])))])?;
    let roles = Expr::list(vec![rule("x", Expr::str("month")), rule("y", Expr::str("\u{b0}C")), rule("colour", Expr::str("temperature"))]);
    Ok(Out::Eval(Expr::call("Chart", vec![table, roles, Expr::list(vec![Expr::str("line")]), Expr::list(vec![])])))
}
pub fn rain_chart(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The rain")?;
    let table = columns(vec![("month", MONTHS.iter().map(|m| Expr::str(&m[..3])).collect()), ("mm", c.rain.iter().map(|x| rounded(*x, 0)).collect())])?;
    Ok(Out::Eval(Expr::call("Chart", vec![table, Expr::list(vec![rule("x", Expr::str("month")), rule("y", Expr::str("mm"))]), Expr::list(vec![Expr::str("bars")]), Expr::list(vec![])])))
}
pub fn warm(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The temperature")?;
    let m = month(&a[1]);
    cx.note(say!("Of day and night in {month}. On an average day it rises to {h}, and falls to {l} at night", month = MONTHS[m], h = degrees(c.high[m]), l = degrees(c.low[m])));
    done(degrees(c.mean[m]))
}
pub fn warm_year(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The temperature")?;
    let (top, low) = (most(&c.mean), least(&c.mean));
    cx.note(say!("Over the whole year, day and night. From {a} in {m} to {b} in {n}", a = degrees(c.mean[low]), m = MONTHS[low], b = degrees(c.mean[top]), n = MONTHS[top]));
    done(degrees(year_mean(&c.mean)))
}
/// The month with the largest or the smallest figure.
fn most(v: &[f64; 12]) -> usize {
    (0..12).max_by(|a, b| v[*a].total_cmp(&v[*b])).unwrap_or(0)
}
fn least(v: &[f64; 12]) -> usize {
    (0..12).min_by(|a, b| v[*a].total_cmp(&v[*b])).unwrap_or(0)
}
pub fn high(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The temperature")?;
    done(degrees(c.high[month(&a[1])]))
}
pub fn low(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The temperature")?;
    done(degrees(c.low[month(&a[1])]))
}
pub fn rain(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The rain")?;
    let (top, low) = (most(&c.rain), least(&c.rain));
    cx.note(say!("Rain and melted snow in a year. Most in {m} with {a}, least in {n} with {b}", m = MONTHS[top], a = mm(c.rain[top]), n = MONTHS[low], b = mm(c.rain[low])));
    done(mm(c.rain.iter().sum()))
}
pub fn rain_month(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The rain")?;
    cx.note(say!("Rain and melted snow in {month}", month = MONTHS[month(&a[1])]));
    done(mm(c.rain[month(&a[1])]))
}
/// The warmest, coldest, wettest or driest month.
pub fn extreme(cx: &mut Cx, a: &[Expr]) -> R {
    let what = a[1].as_str().unwrap_or("");
    let (c, _) = climate(cx, &a[0], "The climate")?;
    let wet = matches!(what, "wettest" | "driest");
    let v = if wet { &c.rain } else { &c.mean };
    let m = if matches!(what, "coldest" | "driest") { least(v) } else { most(v) };
    done(Expr::list(vec![rule(MONTHS[m], if wet { mm(v[m]) } else { degrees(v[m]) })]))
}
pub fn read_extreme(t: &str) -> Option<Expr> {
    let w = match plain(t).as_str() { "warmest" | "hottest" => "warmest", "coldest" | "coolest" => "coldest", "wettest" | "rainiest" => "wettest", "driest" => "driest", _ => return None };
    Some(Expr::str(w))
}
pub fn is_extreme(e: &Expr) -> bool {
    matches!(e.as_str(), Some("warmest" | "coldest" | "wettest" | "driest"))
}
/// The classes of Köppen and Geiger with the limits of Beck et al., Scientific Data 5 (2018), table 2.
fn koeppen(c: &Climate) -> (String, String) {
    let (t, p) = (&c.mean, &c.rain);
    let (hot, cold) = (t.iter().copied().fold(f64::MIN, f64::max), t.iter().copied().fold(f64::MAX, f64::min));
    let (mat, map) = (t.iter().sum::<f64>() / 12.0, p.iter().sum::<f64>());
    let (a, b): (Vec<usize>, Vec<usize>) = ((3..9).collect(), vec![9, 10, 11, 0, 1, 2]);
    let sum = |v: &[usize], x: &[f64; 12]| v.iter().map(|m| x[*m]).sum::<f64>();
    let (summer, winter) = if sum(&a, t) >= sum(&b, t) { (a, b) } else { (b, a) };
    let limit = 10.0 * if sum(&winter, p) > 0.7 * map { 2.0 * mat } else if sum(&summer, p) > 0.7 * map { 2.0 * mat + 28.0 } else { 2.0 * mat + 14.0 };
    let warm = t.iter().filter(|x| **x >= 10.0).count();
    let lowest = |v: &[usize]| v.iter().map(|m| p[*m]).fold(f64::MAX, f64::min);
    let highest = |v: &[usize]| v.iter().map(|m| p[*m]).fold(0.0, f64::max);
    let dry = p.iter().copied().fold(f64::MAX, f64::min);
    if hot < 10.0 { return if hot > 0.0 { ("ET".into(), "tundra".into()) } else { ("EF".into(), "frost all year".into()) } }
    if map < limit {
        let (x, y) = if map < 0.5 * limit { ("W", "desert") } else { ("S", "steppe") };
        let (z, w) = if mat >= 18.0 { ("h", "hot") } else { ("k", "cold") };
        return (format!("B{x}{z}"), format!("{w} {y}"));
    }
    if cold >= 18.0 {
        let (x, y) = if dry >= 60.0 { ("f", "tropical, rain all year") } else if dry >= 100.0 - map / 25.0 { ("m", "tropical monsoon") } else { ("w", "tropical savanna with a dry season") };
        return (format!("A{x}"), y.into());
    }
    let (s, w) = (lowest(&summer) < 40.0 && lowest(&summer) < highest(&winter) / 3.0, lowest(&winter) < highest(&summer) / 10.0);
    // Where both hold, the half of the year with less rain decides
    let (s, w) = if s && w { (sum(&summer, p) < sum(&winter, p), sum(&summer, p) >= sum(&winter, p)) } else { (s, w) };
    let (x, y) = if s { ("s", "dry summers") } else if w { ("w", "dry winters") } else { ("f", "no dry season") };
    let (z, u) = if hot >= 22.0 { ("a", "hot summers") } else if warm >= 4 { ("b", "warm summers") } else if cold < -38.0 { ("d", "very cold winters") } else { ("c", "cool summers") };
    let y = if y == "dry summers" && z != "c" { format!("{}, dry summers", u.trim_end_matches(" summers")) } else { format!("{u}, {y}") };
    if cold > 0.0 { (format!("C{x}{z}"), format!("mild winters, {y}")) } else { (format!("D{x}{z}"), format!("cold winters, {y}")) }
}
pub fn class(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, _) = climate(cx, &a[0], "The climate")?;
    let (code, words) = koeppen(&c);
    cx.note("By Köppen and Geiger, with the limits of Beck et al. 2018");
    done(Expr::list(vec![rule(code, Expr::str(words))]))
}

// ---------- the air ----------

fn gml(cx: &mut Cx) {
    source(cx, "NOAA Global Monitoring Laboratory", "Trends in CO2, annual means, Lan, Tans and Thoning, doi 10.15138/9N0H-ZH07", "CC0 1.0");
}
fn a_year(e: &Expr) -> i64 {
    e.as_i64().or_else(|| e.args_of("DateObject").and_then(|a| a.first()).and_then(|x| x.as_i64().or_else(|| x.args().first().and_then(Expr::as_i64)))).unwrap_or(0)
}
/// The year that is asked for. For the running one there is no mean yet, so the last one stands for it, and is named.
fn newest(cx: &mut Cx, e: &Expr, last: i64) -> R<i64> {
    let e = cx.value(e)?;
    let y = a_year(&e);
    if y != last + 1 && e.as_i64().is_some() { return Ok(y) }
    if y > last { cx.note(say!("The mean of {y} is not in the table here yet, so this is {last}", y, last)); return Ok(last) }
    Ok(y)
}
pub fn co2(cx: &mut Cx, a: &[Expr]) -> R {
    let all: Vec<_> = rows(CO2.text(), 5).collect();
    let (first, last): (i64, i64) = (all.first().map_or(0, |r| r[0].parse().unwrap_or(0)), all.last().map_or(0, |r| r[0].parse().unwrap_or(0)));
    let y = newest(cx, &a[0], last)?;
    gml(cx);
    let Some(r) = all.iter().find(|r| r[0].parse() == Ok(y)) else { return cx.refuse(No::Unsupported, say!("The measurements here go from {first} to {last}. Before industry there were about 280 ppm", first, last)) };
    cx.note(say!("Mean of {y} at Mauna Loa in Hawaii, ± {d} ppm: so many molecules of a million in dry air", y, d = r[2]));
    if !r[3].is_empty() { cx.note(say!("The mean over all seas was {g} ppm", g = r[3])) }
    done(rule_free(r[1]))
}
/// Parts of a million, as the unit that is written so.
fn rule_free(t: &str) -> Expr {
    exact(t).map_or(Expr::null(), |v| quantity(v, "ppm"))
}
pub fn co2_chart(cx: &mut Cx, _: &[Expr]) -> R {
    gml(cx);
    line(rows(CO2.text(), 5).filter_map(|r| Some(Expr::list(vec![exact(r[0])?, exact(r[1])?]))).collect(), "ppm")
}
fn line(points: Vec<Expr>, y: &str) -> R {
    done(Expr::call("ListLinePlot", vec![Expr::list(points), Expr::call("Rule", vec![Expr::sym("AxesLabel"), Expr::list(vec![Expr::str("year"), Expr::str(y)])])]))
}
fn giss(cx: &mut Cx) {
    source(cx, "NASA GISS", "Surface Temperature Analysis, GISTEMP v4", "public domain");
}
pub fn warming(cx: &mut Cx, a: &[Expr]) -> R {
    let all: Vec<_> = rows(WARMING.text(), 2).collect();
    let last = all.last().and_then(|r| r[0].parse().ok()).unwrap_or(0);
    let y = newest(cx, &a[0], last)?;
    giss(cx);
    let Some(x) = all.iter().find(|r| r[0].parse() == Ok(y)).and_then(|r| r[1].parse::<f64>().ok()) else { return cx.refuse(No::Unsupported, "The table goes from 1880 to 2025") };
    let old: Vec<f64> = all.iter().filter(|r| r[0] < "1901").filter_map(|r| r[1].parse().ok()).collect();
    let old = old.iter().sum::<f64>() / old.len().max(1) as f64;
    cx.note(say!("The mean of land and sea in {y} against the mean of 1951 to 1980", y));
    cx.note(say!("Against 1880 to 1900, before most of the warming, it is {d} °C. Other offices differ by about 0.1", d = rounded(x - old, 2)));
    done(quantity(rounded(x, 2), "K"))
}
pub fn warming_chart(cx: &mut Cx, _: &[Expr]) -> R {
    giss(cx);
    cx.note("Against the mean of 1951 to 1980");
    line(rows(WARMING.text(), 2).filter_map(|r| Some(Expr::list(vec![exact(r[0])?, exact(r[1])?]))).collect(), "\u{b0}C")
}
pub fn made_of(cx: &mut Cx, _: &[Expr]) -> R {
    let now = rows(CO2.text(), 5).last();
    let co2 = now.as_ref().and_then(|r| r[3].parse::<f64>().ok()).unwrap_or(0.0);
    gml(cx);
    cx.note("Parts of the volume, which is of the molecules, in dry air near the ground. There is also 0 to 4 % of water vapour");
    cx.note(say!("Carbon dioxide is the mean of the world in {y}; it rises every year, and the other parts hardly change", y = now.map_or("", |r| r[0])));
    let part = |n: &'static str, x: f64, p| rule(n, quantity(rounded(x, p), "%"));
    done(Expr::list(vec![part("nitrogen", 78.084, 3), part("oxygen", 20.946, 3), part("argon", 0.934, 3), part("carbon dioxide", co2 / 1e4, 4), part("neon", 0.001818, 6), part("helium", 0.000524, 6)]))
}
/// Lower and upper edge in km, name, and what happens there.
const AIR: [(&str, &str, &str); 5] = [
    ("troposphere", "from the ground to about 11 km, 8 at the poles and 17 at the equator", "weather and clouds; it gets colder with height"),
    ("stratosphere", "11 to about 50 km", "the ozone layer; it gets warmer with height"),
    ("mesosphere", "50 to about 85 km", "meteors burn up; the coldest place is at its top"),
    ("thermosphere", "85 to about 600 km", "auroras and the International Space Station"),
    ("exosphere", "above about 600 km", "atoms escape into space"),
];
pub fn air_layers(_: &mut Cx, _: &[Expr]) -> R {
    done(Expr::list(AIR.iter().map(|l| rule(l.0, Expr::str(format!("{}: {}", l.1, l.2)))).collect()))
}
/// Depths by the reference model of the Earth, PREM.
const INSIDE: [(&str, &str); 4] = [
    ("crust", "down to about 35 km under land and 7 km under the sea: solid rock"),
    ("mantle", "down to 2891 km: rock that flows very slowly"),
    ("outer core", "2891 to 5150 km: liquid iron, where the magnetic field is made"),
    ("inner core", "5150 to 6371 km: solid iron, about 5000 to 6000 °C hot"),
];
pub fn earth_layers(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Depths below the surface, by the Preliminary Reference Earth Model");
    done(Expr::list(INSIDE.iter().map(|l| rule(l.0, Expr::str(l.1))).collect()))
}
pub fn oldness(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("4.54 billion years, ± 0.05 billion, from lead in meteorites and in rock of the Earth");
    cx.note("The oldest grains of the Solar System are 4.567 billion years old");
    done(quantity(Expr::from(4_540_000_000i64), "yr"))
}

// ---------- gravity ----------

/// On the ellipsoid WGS84 by Somigliana, above it by the series of second order.
fn pull(lat: f64, h: f64) -> f64 {
    let s2 = lat.to_radians().sin().powi(2);
    let g = 9.780_325_335_9 * (1.0 + 0.001_931_852_652_41 * s2) / (1.0 - 0.006_694_379_990_14 * s2).sqrt();
    let (a, f, m) = (6_378_137.0, 1.0 / 298.257_223_563, 0.003_449_786_506_84);
    g * (1.0 - 2.0 / a * (1.0 + f + m - 2.0 * f * s2) * h + 3.0 * h * h / (a * a))
}
pub fn gravity(cx: &mut Cx, a: &[Expr]) -> R {
    let s = spot(cx, &a[0], "Gravity")?;
    let height = if s.exact { None } else {
        match row(&s).filter(|x| x.1 < 6.0) {
            Some(r) => Some(r.0.height),
            None => cx.attempt(&Expr::call("MountainHeight", vec![a[0].clone()]), 100_000)?.ok().and_then(|v| v.args_of("Quantity").and_then(|a| num(&a[0]))),
        }
    };
    cx.note(match height {
        Some(h) => say!("At {name}, latitude {lat}°, {h} m above the sea", name = s.name, lat = rounded(s.lat, 2), h = rounded(h, 0)),
        None => say!("At the level of the sea at latitude {lat}°. Every 1000 m of height take 0.003 m/s² away", lat = rounded(s.lat, 2)),
    });
    cx.note("By the formula of WGS84. The rock below changes the last digit by one or two");
    done(quantity(rounded(pull(s.lat, height.unwrap_or(0.0)), 3), "m/s^2"))
}
pub fn gravity_at(cx: &mut Cx, a: &[Expr]) -> R {
    let lat = num(&a[0]).unwrap_or(0.0);
    let h = a[1].args_of("Quantity").and_then(|v| Some(num(&v[0])? * quod_area::unit::of(&a[1])?.factor.to_f64())).or_else(|| num(&a[1])).unwrap_or(0.0);
    if !(-500.0..=100_000.0).contains(&h) { return cx.refuse(No::Unsupported, "The formula holds up to 100 km above the sea. Farther out it is G M / r^2") }
    cx.note("By the formula of WGS84, 9.7803 at the equator and 9.8322 at the poles. The rock below changes the last digits");
    done(quantity(rounded(pull(lat, h), 4), "m/s^2"))
}

// ---------- the compass ----------

fn decimal_year(e: &Expr) -> Option<f64> {
    if let Some(y) = e.as_i64() { return Some(y as f64 + 0.5) }
    let v: Vec<f64> = { let a = e.args_of("DateObject")?; if a.first().is_some_and(Expr::is_list) { a[0].args().iter().filter_map(num).collect() } else { a.iter().filter_map(num).collect() } };
    let (y, m, d) = (*v.first()?, v.get(1).copied().unwrap_or(7.0), v.get(2).copied().unwrap_or(1.0));
    Some(y + (DAYS[..(m as usize).clamp(1, 12) - 1].iter().sum::<f64>() + d - 1.0) / 365.25)
}
pub fn compass(cx: &mut Cx, a: &[Expr]) -> R {
    let when = cx.value(&a[1])?;
    let Some(y) = decimal_year(&when) else { return cx.refuse(No::Input, "Say the year, such as 2027") };
    if !(2025.0..=2030.0).contains(&y) { return cx.refuse(No::Unsupported, say!("The World Magnetic Model here holds from 2025 to the end of 2029, and {y} is outside. The field wanders, so nothing is guessed", y = y as i64)) }
    let s = spot(cx, &a[0], "The direction of the compass")?;
    let [n, e, z] = crate::magnet::field(s.lat, s.lon, 0.0, y);
    let h = n.hypot(e);
    source(cx, "NOAA NCEI and British Geological Survey", "World Magnetic Model WMM2025, valid 2025 to 2030", "public domain");
    let d = e.atan2(n).to_degrees();
    let year = { let [n, e, _] = crate::magnet::field(s.lat, s.lon, 0.0, y + 1.0); e.atan2(n).to_degrees() - d };
    cx.note(say!("The needle points {d}° {side} of true north at {name} in {y}, and moves by {c}° a year towards the {to}", d = rounded(d.abs(), 1), side = if d < 0.0 { "west" } else { "east" }, name = s.name, y = rounded(y, 1), c = rounded(year.abs(), 2), to = if year < 0.0 { "west" } else { "east" }));
    cx.note(say!("It dips by {i}° below the horizon; the field has a strength of {f} microtesla", i = rounded(z.atan2(h).to_degrees(), 1), f = rounded(h.hypot(z) / 1000.0, 1)));
    // By the map of the model, blackout zones are where the level part is below 2000 nT
    if h < 6000.0 { cx.note("So near to a magnetic pole a compass hardly works") } else { cx.note("Iron, magnets and cables near the compass can turn it by more than this model is off, which is half a degree or so") }
    done(quantity(rounded(d, 1), "deg"))
}
