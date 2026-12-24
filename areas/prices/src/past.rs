//! What money was worth: exchange rates of past months, consumer prices, and the prices of a few goods.
use crate::ask::{by, said_sum, sum, sum_of, time, Time};
use crate::data::{by_code, cite_rates, cite_series, rates, series, Coin, Good, Series, GOODS};
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn int(n: i64) -> Rat {
    Rat::from(n)
}
/// To so many places behind the point, halves away from 0.
pub fn round(r: &Rat, places: i64) -> Rat {
    let ten = int(10).pow(places);
    let up = Rat::from((&(&if r.is_neg() { -r } else { r.clone() } * &ten) + &Rat::frac(1, 2)).floor());
    let v = &up * &ten.recip();
    if r.is_neg() { -&v } else { v }
}
/// Whole cents, and four figures of what is less than 1: one yen is 0.0073 euros and not 0.01.
fn coins(r: &Rat) -> Rat {
    let x = r.to_f64().abs();
    round(r, if x >= 1.0 || x == 0.0 { 2 } else { 3 - x.log10().floor() as i64 })
}
/// To so many figures, for a rate.
fn figures(r: &Rat, n: i64) -> Rat {
    let x = r.to_f64().abs();
    if x == 0.0 { r.clone() } else { round(r, n - 1 - x.log10().floor() as i64) }
}
fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
fn percent(r: &Rat) -> Expr {
    quantity(Expr::rat(round(&(r * &int(100)), 1)), "%")
}
/// `June 2015`, `2015`: as a gap of a sentence.
fn when(t: Time) -> Expr {
    Expr::str(by([t[0], t[1], 0]))
}
fn month_of(k: i64) -> Expr {
    when([k / 12, k % 12 + 1, 0])
}

// ---------- exchange ----------

/// Units of a currency for one euro in one month, or on average over a year.
fn per_euro(cx: &Cx, c: &'static Coin, t: Time) -> R<Rat> {
    let (monthly, month) = (t[1] > 0, t[0] * 12 + (t[1] - 1).max(0));
    if c.code == "EUR" { return Ok(int(1)) }
    if let Some(f) = c.fixed.filter(|f| month >= f.1 * 12) { return fixed(cx, f.0) }
    if month < 1999 * 12 {
        return cx.refuse(No::Unsupported, "Quod has exchange rates since January 1999, when the euro began, and none from before");
    }
    if !monthly && month / 12 * 12 + 11 > rates(cx, c.code, true)?.last() {
        let last = rates(cx, c.code, true)?.last();
        return cx.refuse(No::Unsupported, say!("The table for {c} ends in {m}, so there is no average for all of {y}. Ask for a month", c = Expr::str(c.name), m = month_of(last), y = Expr::from(t[0])));
    }
    let s = rates(cx, c.code, monthly)?;
    match s.at(if monthly { month } else { t[0] }) {
        Some(v) => Ok(v.0),
        None if monthly && month > s.last() => cx.refuse(No::Unsupported, say!("The last month with a rate for {c} is {m}", c = Expr::str(c.name), m = month_of(s.last()))),
        None => cx.refuse(No::Unsupported, say!("The European Central Bank has no rate for {c} in {t}. Its table for them begins in {m}", c = Expr::str(c.name), t = when(t), m = if monthly { month_of(s.first()) } else { Expr::from(s.first()) })),
    }
}
fn fixed(cx: &Cx, r: &str) -> R<Rat> {
    match quod_area::unit::number(r) { Some(r) => Ok(r), None => cx.refuse(No::Unsupported, "This rate cannot be read") }
}
/// How much of `b` one `a` was, in a month or on average over a year.
fn rate(cx: &Cx, a: &'static Coin, b: &'static Coin, t: Time) -> R<Rat> {
    Ok(&per_euro(cx, b, t)? * &per_euro(cx, a, t)?.recip())
}
/// The last month that both have a rate for.
fn last(cx: &Cx, a: &'static Coin, b: &'static Coin) -> R<i64> {
    let mut m = rates(cx, "USD", true)?.last();
    for c in [a, b] {
        if c.code != "EUR" && c.fixed.is_none() { m = m.min(rates(cx, c.code, true)?.last()) }
    }
    Ok(m)
}
/// One currency and the other, or a sentence.
fn pair(cx: &Cx, a: &Expr, b: &Expr) -> R<(&'static Coin, &'static Coin)> {
    match (a.as_str().and_then(by_code), b.as_str().and_then(by_code)) { (Some(a), Some(b)) => Ok((a, b)), _ => cx.refuse(No::Input, "Currencies are written with their three letters: \"EUR\", \"USD\"") }
}
pub fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, from)) = sum(&a[0]) else { return cx.refuse(No::Input, "This needs an amount in a currency, such as Quantity[100, \"USD\"]") };
    let (_, to) = pair(cx, &a[1], &a[1])?;
    if from.code == to.code { return Ok(Out::Done(sum_of(x, to))) }
    let ever = |c: &Coin| c.code == "EUR" || c.fixed.is_some();
    let t = time(&a[2]);
    // Rates that were fixed for good need no date
    if ever(from) && ever(to) && t.is_none_or(|t| [from, to].iter().all(|c| c.fixed.is_none_or(|f| t[0] >= f.1))) {
        let of = |c: &'static Coin| c.fixed.map_or(Ok(int(1)), |f| fixed(cx, f.0));
        let v = &(&x * &of(to)?) * &of(from)?.recip();
        for c in [from, to] {
            if let Some((r, y)) = c.fixed { cx.note(say!("One euro is {r} {c}, fixed for good when the euro took their place in {y}", r = Expr::str(r), c = Expr::str(c.name), y = Expr::from(y))) }
        }
        cx.note("What the money could buy then is another question: prices have risen since");
        return Ok(Out::Done(sum_of(coins(&v), to)));
    }
    let Some(t) = t else {
        let m = last(cx, from, to)?;
        cite_rates(cx);
        let r = figures(&rate(cx, from, to, [m / 12, m % 12 + 1, 0])?, 4);
        return cx.refuse(No::Unsupported, say!("Quod knows no rate of today, because it has no live data. It has averages of past months: in {m}, the last one, {a} was {b}. Ask with a month or a year, such as \"100 {from} in {to} in {m}\"", m = month_of(m), a = Expr::str(said_sum(&sum_of(int(1), from))), b = Expr::str(said_sum(&sum_of(r, to))), from = Expr::str(from.code), to = Expr::str(to.code)));
    };
    let r = rate(cx, from, to, t)?;
    cite_rates(cx);
    if t[2] > 0 {
        cx.note(say!("This is the average of {m}, and not the rate of that day", m = when(t)));
    }
    cx.note(say!("{a} was {r} {b} on average in {t}. Banks and cards charge something on top", a = Expr::str(said_sum(&sum_of(int(1), from))), r = Expr::rat(figures(&r, 5)), b = Expr::str(to.name), t = when(t)));
    let v = &x * &r;
    Ok(Out::Done(sum_of(if x == int(1) { figures(&v, 5) } else { coins(&v) }, to)))
}
pub fn exchange_history(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, to) = pair(cx, &a[0], &a[1])?;
    if from.code == to.code { return cx.refuse(No::Input, "These are the same currency") }
    let (mut x, mut y) = (vec![], vec![]);
    for m in 1999 * 12..=last(cx, from, to)? {
        // Some tables begin later, and one of them has a gap
        let of = |c: &'static Coin| match c.fixed.filter(|f| m >= f.1 * 12) { Some(f) => quod_area::unit::number(f.0), None if c.code == "EUR" => Some(int(1)), None => rates(cx, c.code, true).ok()?.at(m).map(|v| v.0) };
        if let (Some(a), Some(b)) = (of(from), of(to)) {
            x.push(m);
            y.push(figures(&(&b * &a.recip()), 5));
        }
    }
    cite_rates(cx);
    chart(x.iter().map(|m| Expr::real(*m as f64 / 12.0)).collect(), y, &format!("{} for one {}", to.name, from.words.split('|').next().unwrap_or(from.code)), "Averages of the months")
}
/// A line over the years.
fn chart(x: Vec<Expr>, y: Vec<Rat>, name: &str, title: &str) -> R {
    let y = Expr::list(y.into_iter().map(|v| Expr::real(v.to_f64())).collect());
    let role = |a: &str, b: &str| rule(a, Expr::str(b));
    Ok(Out::Eval(Expr::call("Chart", vec![Expr::call("Tabular", vec![Expr::list(vec![rule("year", Expr::list(x)), rule(name, y)])]), Expr::list(vec![role("x", "year"), role("y", name)]), Expr::list(vec![Expr::str("line")]), Expr::list(vec![role("title", title)])])))
}

// ---------- consumer prices ----------

pub fn place_name(p: &str) -> &'static str {
    match p { "US" => "the United States", "UK" => "the United Kingdom", _ => "the euro area" }
}
fn table(cx: &Cx, name: &str, monthly: bool) -> R<&'static Series> {
    match series(name, monthly) { Some(s) => Ok(s), None => cx.refuse(No::Unsupported, "Quod has no table for this") }
}
/// The index of a year or a month, and what it is called: today is the last month of the table.
fn index(cx: &mut Cx, place: &str, t: Option<Time>) -> R<(Rat, Time)> {
    let months = table(cx, place, true)?;
    let Some(t) = t else {
        let m = months.last();
        let at = [m / 12, m % 12 + 1, 0];
        cx.note(say!("Today stands for {m}, the last month in the table", m = when(at)));
        return index(cx, place, Some(at));
    };
    let years = if place == "UK" { series(place, false) } else { None };
    let first = years.map_or((months.first() + 11) / 12, Series::first);
    let last = months.last();
    if t[0] < first || t[0] * 12 + (t[1] - 1).max(0) > last {
        return cx.refuse(No::Unsupported, say!("The prices for {p} reach from {a} to {b}", p = Expr::str(place_name(place)), a = Expr::from(first), b = month_of(last)));
    }
    if t[1] > 0 {
        let m = t[0] * 12 + t[1] - 1;
        return match months.at(m) {
            Some(v) => Ok((v.0, [t[0], t[1], 0])),
            None => cx.refuse(No::Unsupported, say!("The table has no price index for {m}. Ask for another month, or for the year", m = month_of(m))),
        };
    }
    if let Some(v) = years.and_then(|s| s.at(t[0])) { return Ok((v.0, t)) }
    let v: Vec<Rat> = (0..12).filter_map(|m| months.at(t[0] * 12 + m)).map(|v| v.0).collect();
    if v.len() < 12 {
        cx.note(say!("For {y} the table has {n} months, and this is their average", y = Expr::from(t[0]), n = Expr::from(v.len() as i64)));
    }
    let mean = &v.iter().fold(int(0), |s, x| &s + x) * &Rat::frac(1, v.len().max(1) as i64);
    // With as many decimals as the BLS prints it, so that the same comes out as in its own tables
    Ok((if place == "US" { round(&mean, if t[0] < 2007 { 1 } else { 3 }) } else { mean }, t))
}
/// Years from the middle of one time to the middle of the other.
fn between(a: Time, b: Time) -> f64 {
    let at = |t: Time| t[0] as f64 + if t[1] > 0 { (t[1] as f64 - 0.5) / 12.0 } else { 0.5 };
    at(b) - at(a)
}
fn home(c: &Coin) -> Option<&'static str> {
    match c.code { "USD" => Some("US"), "GBP" => Some("UK"), "EUR" => Some("EA"), _ => None }
}
fn yearly(times: &Rat, years: f64) -> Expr {
    quantity(Expr::rat(round(&Rat::from_f64((times.to_f64().powf(1.0 / years) - 1.0) * 100.0).unwrap_or(int(0)), 1)), "%")
}
pub fn adjust(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, c)) = sum(&a[0]) else { return cx.refuse(No::Input, "This needs an amount in dollars, pounds or euros, such as Quantity[100, \"USD\"]") };
    let Some(p) = home(c) else { return cx.refuse(No::Unsupported, "Quod has consumer prices for US dollars, British pounds and euros only") };
    let (i, from) = index(cx, p, time(&a[1]))?;
    let (j, to) = index(cx, p, time(&a[2]))?;
    cite_series(cx, p);
    let times = &j * &i.recip();
    let n = between(from, to);
    if n > 1.5 {
        cx.note(say!("In {p} prices of {b} were {k} times those of {a}: {r} more every year, on average", p = Expr::str(place_name(p)), a = when(from), b = when(to), k = Expr::rat(figures(&times, 4)), r = yearly(&times, n)));
    }
    if from[1] == 0 || to[1] == 0 { cx.note("A year stands for the average of its months") }
    if p == "UK" && from[0] < 1947 { cx.note("Figures from before 1947 were put together by historians out of few prices") }
    cx.note("It is about the prices of what households buy together. Wages, houses and single things have changed in other ways");
    Ok(Out::Done(sum_of(coins(&(&x * &times)), c)))
}
fn which(cx: &Cx, e: &Expr) -> R<&'static str> {
    match e.as_str() { Some("US") => Ok("US"), Some("UK") => Ok("UK"), Some("EA") => Ok("EA"), _ => cx.refuse(No::Unsupported, "Quod has consumer prices of the \"US\", the \"UK\" and the euro area, \"EA\"") }
}
pub fn risen(cx: &mut Cx, a: &[Expr]) -> R {
    let p = which(cx, &a[2])?;
    let (i, from) = index(cx, p, time(&a[0]))?;
    let (j, to) = index(cx, p, time(&a[1]))?;
    cite_series(cx, p);
    let n = between(from, to);
    if n <= 0.0 { return cx.refuse(No::Input, "The first time has to be the earlier one") }
    let times = &j * &i.recip();
    cx.note(say!("Consumer prices in {p}. What cost 100 in {a} cost {x} in {b}", p = Expr::str(place_name(p)), a = when(from), b = when(to), x = Expr::rat(round(&(&times * &int(100)), 2))));
    let mut v = vec![rule("prices rose by", percent(&(&times - &int(1))))];
    if n > 1.5 { v.push(rule("on average every year", yearly(&times, n))) }
    Ok(Out::Done(Expr::list(v)))
}
pub fn lost(cx: &mut Cx, a: &[Expr]) -> R {
    let up = a[0].args().first().and_then(|r| r.args_of("Rule")).filter(|r| r[0].as_str() == Some("prices rose by")).and_then(|r| r[1].args_of("Quantity")?[0].as_rat());
    let Some(up) = up.filter(|p| *p > int(-100)) else { return cx.refuse(No::Input, "This takes the result of InflationBetween") };
    let p = &up * &(&int(100) + &up).recip();
    Ok(Out::Done(percent(&p)))
}
/// Prices against those of a year before: a year with a year, a month with the same month.
fn change(cx: &mut Cx, p: &str, t: Option<Time>) -> R<(Rat, Time)> {
    let (j, t) = index(cx, p, t)?;
    let (i, _) = index(cx, p, Some([t[0] - 1, t[1], 0]))?;
    Ok((&(&j * &i.recip()) - &int(1), t))
}
pub fn rate_of(cx: &mut Cx, a: &[Expr]) -> R {
    let t = time(&a[0]);
    let all = a[1].as_str() == Some("all");
    let places = if all { vec!["US", "UK", "EA"] } else { vec![which(cx, &a[1])?] };
    let mut v = vec![];
    for p in places {
        // The table of the euro begins late; the other two still answer
        if all && p == "EA" && t.is_some_and(|t| t[0] < 1997) { continue }
        let (r, at) = change(cx, p, t)?;
        cite_series(cx, p);
        v.push(rule(format!("{}, {}", place_name(p).trim_start_matches("the "), by(at)), percent(&r)));
    }
    cx.note(if t.is_some_and(|t| t[1] == 0) { "How much higher consumer prices were than in the year before, averages of both years" } else { "How much higher consumer prices were than in the same month of the year before" });
    if all { return Ok(Out::Done(Expr::list(v))) }
    Ok(Out::Done(v[0].args()[1].clone()))
}
pub fn inflation_history(cx: &mut Cx, a: &[Expr]) -> R {
    let p = which(cx, &a[0])?;
    let s = table(cx, p, p != "UK")?;
    let (first, last) = if s.monthly { ((s.first() + 11) / 12 + 1, (s.last() + 1) / 12 - 1) } else { (s.first() + 1, s.last()) };
    let from = a[1].as_i64().unwrap_or(first).max(first);
    if from >= last { return cx.refuse(No::Input, say!("The years of this table reach from {a} to {b}", a = Expr::from(first), b = Expr::from(last))) }
    let mut y = vec![];
    for k in from..=last { y.push(round(&(&change(cx, p, Some([k, 0, 0]))?.0 * &int(100)), 1)) }
    cite_series(cx, p);
    chart((from..=last).map(Expr::from).collect(), y, "inflation in %", &format!("Inflation in {}", place_name(p)))
}
/// What the same things cost in each year up to the last.
pub fn worth_history(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, c)) = sum(&a[0]) else { return cx.refuse(No::Input, "This needs an amount in dollars, pounds or euros") };
    let Some(p) = home(c) else { return cx.refuse(No::Unsupported, "Quod has consumer prices for US dollars, British pounds and euros only") };
    let last = table(cx, p, true)?.last();
    let from = time(&a[1]).map_or(last / 12, |t| t[0]);
    let to = time(&a[2]).map_or((last + 1) / 12 - 1, |t| t[0]);
    let (from, to) = (from.min(to), from.max(to));
    if to - from < 3 { return cx.refuse(No::Unsupported, "These years are too close together for a picture") }
    let (i, _) = index(cx, p, time(&a[1]))?;
    let mut y = vec![];
    for k in from..=to { y.push(coins(&(&(&x * &index(cx, p, Some([k, 0, 0]))?.0) * &i.recip()))) }
    cite_series(cx, p);
    chart((from..=to).map(Expr::from).collect(), y, c.name, &format!("What {} of {} bought cost later", said_sum(&a[0]), by(time(&a[1]).unwrap_or([last / 12, 0, 0]))))
}

// ---------- goods ----------

fn thing(cx: &Cx, e: &Expr) -> R<&'static Good> {
    match GOODS.iter().find(|g| Some(g.name) == e.as_str()) { Some(g) => Ok(g), None => cx.refuse(No::Unsupported, "Quod has past prices of \"gold\", \"silver\", \"copper\", \"oil\" and \"gasoline\"") }
}
/// The price in dollars, the time it is for, and whether it is an estimate.
fn price_at(cx: &mut Cx, g: &Good, t: Time) -> R<(Rat, Time, bool)> {
    let scale = if g.name == "copper" { Rat::frac(1, 100) } else { int(1) };
    let (years, months) = (series(g.name, false), series(g.name, true));
    if t[1] > 0 {
        if let Some(v) = months.and_then(|s| s.at(t[0] * 12 + t[1] - 1)) { return Ok((&v.0 * &scale, [t[0], t[1], 0], v.1)) }
        if months.is_none() { cx.note("The table has averages of whole years, and none of months or days") }
    }
    if let Some(v) = years.and_then(|s| s.at(t[0])).filter(|_| t[1] == 0 || months.is_none()) { return Ok((&v.0 * &scale, [t[0], 0, 0], v.1)) }
    if let Some(s) = months.filter(|_| t[1] == 0) {
        let v: Vec<Rat> = (0..12).filter_map(|m| s.at(t[0] * 12 + m)).map(|v| v.0).collect();
        // Two months missing in spring would make a year look cheaper or dearer than it was
        if v.len() == 12 { return Ok((&v.iter().fold(int(0), |s, x| &s + x) * &Rat::frac(1, 12), t, false)) }
        if !v.is_empty() { return cx.refuse(No::Unsupported, say!("The table does not have all months of {y}. Ask for one month", y = Expr::from(t[0]))) }
    }
    let (first, last) = (years.map(|s| when([s.first(), 0, 0])).or(months.map(|s| month_of(s.first()))), months.map(|s| month_of(s.last())).or(years.map(|s| when([s.last(), 0, 0]))));
    cx.refuse(No::Unsupported, say!("The prices of {g} in the table reach from {a} to {b}, and this one is not in it", g = Expr::str(g.name), a = first.unwrap_or(Expr::from(0)), b = last.unwrap_or(Expr::from(0))))
}
pub fn good_price(cx: &mut Cx, a: &[Expr]) -> R {
    let g = thing(cx, &a[0])?;
    let one = g.unit.split(" per ").nth(1).unwrap_or("");
    let Some(t) = time(&a[1]) else {
        let at = match series(g.name, true) { Some(s) => [s.last() / 12, s.last() % 12 + 1, 0], None => [series(g.name, false).map_or(2025, Series::last), 0, 0] };
        let (v, at, guess) = price_at(cx, g, at)?;
        return cx.refuse(No::Unsupported, say!("Quod has no live prices. The last one in its table is {v} US dollars for a {u} of {g} in {t}{e}. Ask with a year, such as \"price of {g} in 1995\"", v = Expr::rat(round(&v, 2)), u = Expr::str(one), g = Expr::str(g.name), t = when(at), e = Expr::str(if guess { ", an estimate" } else { "" })));
    };
    let (v, at, guess) = price_at(cx, g, t)?;
    cite_series(cx, g.name);
    cx.note(say!("For {t} this is {w}, in the dollars of that time", t = when(at), w = Expr::str(g.what)));
    if guess { cx.note("An estimate that was made before the year was over") }
    // The same in money of today, and in the measures of other countries
    let mut out = vec![rule(format!("a {one} of {}, {}", g.name, by(at)), quantity(Expr::rat(round(&v, 2)), "$"))];
    let (other, k) = match g.name { "gold" | "silver" => ("a gram", Rat::frac(10_000_000, 311_034_768)), "copper" => ("a kilogram", Rat::frac(100_000_000, 45_359_237)), "gasoline" => ("a litre", Rat::frac(1_000_000_000, 3_785_411_784)), _ => ("", int(0)) };
    if !other.is_empty() { out.push(rule(other, quantity(Expr::rat(coins(&(&v * &k))), "$"))) }
    if at[0] >= 1913 {
        let (i, _) = index(cx, "US", Some([at[0], at[1], 0]))?;
        let last = table(cx, "US", true)?.last();
        let (j, _) = index(cx, "US", Some([last / 12, last % 12 + 1, 0]))?;
        cite_series(cx, "US");
        out.push(rule(format!("that {one} in the dollars of {}", by([last / 12, last % 12 + 1, 0])), quantity(Expr::rat(coins(&(&(&v * &j) * &i.recip()))), "$")));
    }
    Ok(Out::Done(Expr::list(out)))
}
pub fn good_history(cx: &mut Cx, a: &[Expr]) -> R {
    let g = thing(cx, &a[0])?;
    let years = series(g.name, false);
    let s = match years { Some(s) => s, None => table(cx, g.name, true)? };
    let k = if s.monthly { 12 } else { 1 };
    let scale = if g.name == "copper" { Rat::frac(1, 100) } else { int(1) };
    let year = |e: &Expr, last: i64| e.as_i64().map(|y| y.clamp(0, 9999) * k + last);
    let (from, to) = (year(&a[1], 0).unwrap_or(s.first()), year(&a[2], k - 1).unwrap_or(s.last()));
    let (from, to) = (from.max(s.first()), to.min(s.last()));
    if from >= to { return cx.refuse(No::Input, say!("The prices of {g} in the table reach from {a} to {b}", g = Expr::str(g.name), a = Expr::from(s.first() / k), b = Expr::from(s.last() / k))) }
    let (x, y): (Vec<Expr>, Vec<Rat>) = (from..=to).filter_map(|m| Some((if k == 1 { Expr::from(m) } else { Expr::real(m as f64 / 12.0) }, &s.at(m)?.0 * &scale))).unzip();
    cite_series(cx, g.name);
    cx.note(say!("In the dollars of each time: {w}", w = Expr::str(g.what)));
    chart(x, y, &g.unit.replace("cents", "dollars"), &format!("Price of {}", g.name))
}
