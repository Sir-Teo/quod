//! Prices, electricity, fuel and the way: what something costs, and how long it takes.
use crate::read::*;
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}
fn int(n: i64) -> Rat {
    Rat::from(n)
}
/// To so many places behind the point, halves away from 0.
pub fn round(r: &Rat, places: u32) -> Rat {
    let ten = int(10i64.pow(places));
    let half = &(r * &ten) + &Rat::frac(1, 2);
    &half.floor_rat() * &ten.recip()
}
pub trait Whole {
    fn floor_rat(&self) -> Rat;
    fn ceil_rat(&self) -> Rat;
}
impl Whole for Rat {
    fn floor_rat(&self) -> Rat {
        Rat::from(self.floor())
    }
    fn ceil_rat(&self) -> Rat {
        -&Rat::from((-self).floor())
    }
}
/// An amount of money in whole cents, in this currency or in none, and what is less than a cent a little finer. The
/// page says that it was rounded.
pub fn money(cx: &mut Cx, r: &Rat, coin: &str) -> Expr {
    if *r < Rat::frac(1, 100) && !r.is_zero() {
        cx.note("Less than a cent, rounded to hundredths of a cent");
        return quantity(Expr::rat(round(r, 4)), coin);
    }
    let c = round(r, 2);
    if c != *r {
        cx.note("Money is rounded to whole cents");
    }
    quantity(Expr::rat(c), coin)
}
/// A price for one of something: how much for one `to`, and in which currency.
pub fn price(cx: &Cx, e: &Expr, to: &str) -> R<(Rat, String)> {
    let coin = unit_of(e).split_once('/').map_or("1", |x| x.0).to_string();
    let r = number(cx, e, &format!("{coin}/{to}"))?;
    Ok((r, if coin == "1" { String::new() } else { coin }))
}

// ---------- offers ----------

/// The unit in which people compare: kilograms, litres, metres; for pounds and gallons their own.
fn fair(a: &Expr) -> &str {
    if a.is_number() {
        return "";
    }
    match unit_of(a) {
        u @ ("lb" | "oz" | "gal" | "ft" | "yd") => u,
        "lbs" | "pound" | "pounds" | "ounce" | "ounces" => "lb",
        "floz" | "fl oz" | "fluid ounces" => "floz",
        _ => ["kg", "L", "m", "m^2"].into_iter().find(|u| is(a, u)).unwrap_or(""),
    }
}
/// For one of the unit: the number, and the currency.
fn each(cx: &Cx, offer: &Expr, per: &str) -> R<(Rat, String)> {
    let [a, p, ..] = offer.args() else { return cx.refuse(No::Input, "An offer is an amount and its price: {Quantity[750, \"g\"], 16/5}") };
    let n = match a.as_rat() { Some(n) => n, None => number(cx, a, per)? };
    let (v, coin) = match p.args_of("Quantity") { Some([v, c]) => (v.as_rat(), c.as_str().unwrap_or("")), _ => (p.as_rat(), "") };
    match v { Some(v) => Ok((&v / &n, coin.into())), None => cx.refuse(No::Input, "The price has to be a number") }
}
/// `4.27 per kg`, `$0.42 each`
fn one(r: &Rat, coin: &str, per: &str) -> Expr {
    let x = r.to_f64();
    let n = if x < 0.1 { format!("{x:.4}") } else if x < 1.0 { format!("{x:.3}") } else { format!("{x:.2}") };
    let n = match coin { "" => n, "$" => format!("${n}"), "EUR" => format!("\u{20ac}{n}"), "GBP" => format!("\u{a3}{n}"), c => format!("{n} {c}") };
    Expr::str(if per.is_empty() { format!("{n} each") } else { format!("{n} per {per}") })
}
pub fn unit_price(cx: &mut Cx, a: &[Expr]) -> R {
    let x = &a[0].args()[0];
    let own = fair(x).to_string();
    // For a kilogram, or for 100 g
    let (n, per, said) = match (&a[1], a[1].args_of("Quantity")) {
        (_, Some([n, u])) => { let u = u.as_str().unwrap_or("").to_string(); (n.as_rat().unwrap_or_else(|| int(1)), u.clone(), if n.as_i64() == Some(1) { u } else { said(&a[1]) }) }
        (e, _) => { let u = e.as_str().filter(|t| *t != "the usual unit").unwrap_or(&own).to_string(); (int(1), u.clone(), u) }
    };
    if x.is_number() != per.is_empty() || !per.is_empty() && !is(x, &per) {
        return cx.refuse(No::Input, "The amount and the unit do not fit: a weight has a price per kg, a volume one per litre, and a number of pieces one for each");
    }
    let (r, coin) = each(cx, &a[0], &per)?;
    cx.note("Rounded");
    done(one(&(&r * &n), &coin, &said))
}
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args();
    let (first, mut all) = (fair(&v[0].args()[0]), vec![]);
    for o in v {
        let x = &o.args()[0];
        if x.is_number() != first.is_empty() || !first.is_empty() && !is(x, first) {
            return cx.refuse(No::Input, "These cannot be compared: one is a weight, a volume or a number of pieces, and another is something else");
        }
        all.push(each(cx, o, first)?);
    }
    if all.iter().any(|x| x.1 != all[0].1) {
        return cx.refuse(No::Input, "These prices are in different currencies. Write them in one, because there is no rate of exchange here");
    }
    let least = all.iter().map(|x| &x.0).min().cloned().unwrap_or_else(Rat::zero);
    let most = all.iter().map(|x| &x.0).max().cloned().unwrap_or_else(Rat::zero);
    let best: Vec<String> = v.iter().zip(&all).filter(|x| x.1 .0 == least).map(|x| said_offer(x.0)).collect();
    let mut out = vec![rule("cheaper", Expr::str(if best.len() == all.len() { "the same price".to_string() } else { best.join(" and ") }))];
    out.extend(v.iter().zip(&all).map(|(o, (r, c))| rule(said_offer(o), one(r, c, first))));
    if most > least {
        let part = &(&most - &least) * &(&int(100) / &most);
        cx.note(say!("For the same amount the cheapest costs {p} % less than the dearest", p = Expr::rat(round(&part, 1))));
    }
    cx.note(if first.is_empty() { "Compared by the price of one piece, rounded".into() } else { say!("Compared by the price for one {u}, rounded. Whether you use up the larger pack is not in the figures", u = first) });
    done(list(out))
}

pub fn compare_two(cx: &mut Cx, a: &[Expr]) -> R {
    compare(cx, &[list(a.to_vec())])
}

// ---------- electricity ----------

pub fn running_cost(cx: &mut Cx, a: &[Expr]) -> R {
    let w = number(cx, &a[0], "kW")?;
    let night = || rat(int(8), "h");
    // Hours of a day, and days in all
    let (h, days) = match a[1].args_of("List") {
        Some([h, all]) => (number(cx, h, "h")?, Some(number(cx, all, "d")?)),
        _ if a[1].as_str().is_some() => { cx.note(say!("A night is taken as {n}. Write the time if it is another", n = night())); (int(8), None) }
        _ => (number(cx, &a[1], "h")?, None),
    };
    if days.is_some() && h > int(24) {
        return cx.refuse(No::Input, "A day has 24 hours");
    }
    let used = |d: &Rat| &(&w * &h) * d;
    let (p, coin) = price(cx, &a[2], "kWh")?;
    let mut out = vec![];
    match days {
        None => {
            let c = money(cx, &(&used(&int(1)) * &p), &coin);
            out.extend([rule("cost", c), rule("electricity", rat(used(&int(1)), "kWh"))]);
        }
        Some(d) if d > int(1) => {
            let c = money(cx, &(&used(&d) * &p), &coin);
            out.extend([rule("cost", c), rule("electricity", rat(used(&d), "kWh")), rule("cost of a day", money(cx, &(&used(&int(1)) * &p), &coin))]);
        }
        _ => for (n, d) in [("a day", 1), ("30 days", 30), ("a year", 365)] {
            out.push(rule(format!("cost of {n}"), money(cx, &(&used(&int(d)) * &p), &coin)));
        },
    }
    cx.note("Power times time times price, as if the device drew this power the whole time. Fridges, heaters and washing machines switch on and off, so they use less than the figure on their plate says");
    done(list(out))
}
/// The hours that something is on, over all the days that were named.
fn hours(cx: &mut Cx, e: &Expr) -> R<Rat> {
    Ok(match e.args_of("List") {
        Some([h, all]) => { let (h, d) = (number(cx, h, "h")?, number(cx, all, "d")?); if h > int(24) { return cx.refuse(No::Input, "A day has 24 hours") } &h * &d }
        _ if e.as_str().is_some() => { cx.note("A night is taken as 8 h. Write the time if it is another"); int(8) }
        _ => number(cx, e, "h")?,
    })
}
pub fn energy_used(cx: &mut Cx, a: &[Expr]) -> R {
    let w = number(cx, &a[0], "kW")?;
    let t = hours(cx, &a[1])?;
    cx.note("Power times time, as if the device drew this power the whole time. Add a price, such as at 0.30 per kWh, for the cost");
    done(rat(&w * &t, "kWh"))
}

// ---------- fuel ----------

/// Litres for a kilometre, whichever way round it was given.
fn per_km(cx: &Cx, e: &Expr) -> R<Rat> {
    if is(e, "L/km") { number(cx, e, "L/km") } else { Ok(number(cx, e, "km/L")?.recip()) }
}
/// Gallons for people who gave gallons, else litres.
fn tank(e: &Expr) -> &'static str {
    match unit_of(e) { u if u.contains("ukgal") => "ukgallon", u if u.contains("gal") => "gal", _ => "L" }
}
const GALLON: &str = "Miles per gallon are taken for the US gallon of 3.785 L. For the British one of 4.546 L write uk mpg, and the same car then uses a sixth less";
/// Which gallon was taken, where nobody said it.
fn gallon(cx: &mut Cx, e: &Expr) {
    if unit_of(e) == "mi/gal" { cx.note(GALLON) }
}
const CAR: &str = "The use of a car changes with speed, load, cold and traffic, and is often higher than its papers say";
pub fn fuel_needed(cx: &mut Cx, a: &[Expr]) -> R {
    gallon(cx, &a[1]);
    let v = &number(cx, &a[0], "km")? * &per_km(cx, &a[1])?;
    let u = tank(&a[1]);
    let v = number(cx, &rat(v, "L"), u)?;
    let r = round(&v, 2);
    if r != v {
        cx.note("Rounded to hundredths");
    }
    cx.note(CAR);
    done(rat(r, u))
}
pub fn fuel_cost(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, coin) = price(cx, &a[2], "L")?;
    // Who pays for fuel in pounds means the British gallon
    let british = coin == "GBP" && unit_of(&a[1]) == "mi/gal";
    let drinks = if british { quantity(a[1].args()[0].clone(), "mi/ukgallon") } else { a[1].clone() };
    if british { cx.note("Miles per gallon are taken for the British gallon of 4.546 L, because the price is in pounds") } else { gallon(cx, &a[1]) }
    let (way, use_) = (number(cx, &a[0], "km")?, per_km(cx, &drinks)?);
    let Some(n) = a[3].as_i64().filter(|n| (1..=100).contains(n)) else { return cx.refuse(No::Input, "The number of people who share is a whole number from 1 to 100") };
    let litres = &way * &use_;
    let u = tank(&drinks);
    let all = &litres * &p;
    let mut out = vec![rule("cost", money(cx, &all, &coin))];
    if n > 1 {
        out.push(rule("for each person", money(cx, &(&all / &int(n)), &coin)));
    }
    let v = round(&number(cx, &rat(litres, "L"), u)?, 2);
    out.push(rule("fuel", rat(v, u)));
    let far = if imperial(&a[0]) || unit_of(&a[0]).starts_with("mi") { ("mile", Rat::frac(1609344, 1000000)) } else { ("km", int(1)) };
    out.push(rule(format!("for one {}", far.0), quantity(Expr::rat(round(&(&(&all / &way) * &far.1), 3)), &coin)));
    cx.note(say!("Only the fuel, for one way of {s}. Wear, insurance and tolls are not in it. {car}", s = said(&a[0]), car = CAR));
    done(list(out))
}
pub fn fuel_range(cx: &mut Cx, a: &[Expr]) -> R {
    let km = &number(cx, &a[0], "L")? / &per_km(cx, &a[1])?;
    let u = if unit_of(&a[1]).starts_with("mi") { "mi" } else { "km" };
    let r = number(cx, &rat(km, "km"), u)?;
    gallon(cx, &a[1]);
    cx.note("Until the tank is empty, rounded to whole ones");
    cx.note(CAR);
    done(rat(round(&r, 0), u))
}
pub fn fuel_use(cx: &mut Cx, a: &[Expr]) -> R {
    let u = &number(cx, &a[1], "L")? / &number(cx, &a[0], "km")?;
    let us = number(cx, &rat(u.recip(), "km/L"), "mi/gal")?;
    let uk = number(cx, &rat(u.recip(), "km/L"), "mi/ukgallon")?;
    let v = [("litres per 100 km", round(&(&u * &int(100)), 2)), ("miles per US gallon", round(&us, 1)), ("miles per UK gallon", round(&uk, 1)), ("km per litre", round(&u.recip(), 2))];
    let mut v: Vec<Expr> = v.into_iter().map(|(n, x)| rule(n, Expr::rat(x))).collect();
    // First what fits the units of the question
    match unit_of(&a[1]) { u if u.contains("ukgal") => v.swap(0, 2), u if u.contains("gal") => v.swap(0, 1), _ => {} }
    cx.note("Rounded. The US gallon has 3.785 L, the UK gallon 4.546 L");
    done(list(v))
}
pub fn fuel_carbon(cx: &mut Cx, a: &[Expr]) -> R {
    // Greenhouse Gas Emissions from a Typical Passenger Vehicle: grams of carbon dioxide from one US gallon
    let (name, g) = match quod_area::fold(a[1].as_str().unwrap_or("")).as_str() {
        "petrol" | "gasoline" | "gas" | "benzin" | "unleaded" => ("petrol", 8887),
        "diesel" => ("diesel", 10180),
        _ => return cx.refuse(No::Input, "The fuel is \"petrol\" or \"diesel\""),
    };
    let kg = &number(cx, &a[0], "gal")? * &Rat::frac(g, 1000);
    cx.note(say!("Only what comes out of the exhaust, with {g} g of carbon dioxide from a US gallon of {name}. Making the fuel adds to it, and biofuel mixed in takes some off", g, name));
    done(rat(round(&kg, 1), "kg"))
}

// ---------- the way ----------

fn clock(s: i64) -> String {
    let (h, m) = (s / 3600, s % 3600 / 60);
    match (h, m) { (0, m) => format!("{m} min"), (h, 0) => format!("{h} h"), (h, m) => format!("{h} h {m} min") }
}
pub fn way_time(cx: &mut Cx, a: &[Expr]) -> R {
    let km = number(cx, &a[0], "km")?;
    // What people walk and ride on level ground without hurry: from slow to quick
    let (what, slow, quick) = match quod_area::fold(a[1].as_str().unwrap_or("")).as_str() {
        "walk" | "walking" | "on foot" | "foot" | "hike" | "hiking" => ("walking", 4, 6),
        "cycle" | "cycling" | "bike" | "biking" | "bicycle" | "ride a bike" => ("cycling", 15, 25),
        "run" | "running" | "jog" | "jogging" => ("running", 8, 12),
        _ => return cx.refuse(No::Input, "Say \"walking\", \"running\" or \"cycling\", or give a speed: 12 km at 5 km/h"),
    };
    let t = |v: i64| (&(&km / &int(v)) * &int(60)).to_f64().round() as i64 * 60;
    cx.note(say!("This supposes {what} at {slow} to {quick} km/h on level ground without a break. Hills, wind and traffic lights take longer; give your own speed for a closer figure: at 5 km/h", what, slow, quick));
    done(list(vec![rule("from", Expr::str(clock(t(quick)))), rule("to", Expr::str(clock(t(slow))))]))
}
/// `3 h 12 min`, `45 s`; from a minute on without the seconds
fn duration(s: &Rat) -> String {
    let n = round(s, 0).to_i64().unwrap_or(i64::MAX);
    // To the nearest minute, as 2 min 50 s are rather 3
    if n < 60 { format!("{n} s") } else { clock((n.saturating_add(30)) / 60 * 60) }
}
pub fn travel_time(cx: &mut Cx, a: &[Expr]) -> R {
    let h = &(&number(cx, &a[0], "km")? / &number(cx, &a[1], "km/h")?) + &number(cx, &a[2], "h")?;
    if h > int(10_000_000) {
        return cx.refuse(No::Undefined, "This takes longer than a thousand years. Look at the units again");
    }
    cx.note("If the speed is the mean over the whole way. On roads the mean is well below the limit: towns, queues and lights count too");
    done(Expr::str(duration(&(&h * &int(3600)))))
}
/// What electricity costs, as for charging a car.
pub fn energy_cost(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, coin) = price(cx, &a[1], "kWh")?;
    cx.note("Energy times price");
    let e = money(cx, &(&number(cx, &a[0], "kWh")? * &p), &coin);
    done(e)
}
pub fn charging_cost(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Charging loses some of the electricity: a car takes about a tenth more from the socket than its battery stores");
    energy_cost(cx, a)
}
pub fn race_time(cx: &mut Cx, a: &[Expr]) -> R {
    let s = round(&(&number(cx, &a[0], "km")? * &number(cx, &a[1], "s/km")?), 0).to_i64().unwrap_or(0);
    cx.note("At the same pace the whole way, rounded to seconds");
    done(Expr::str(if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }))
}
pub fn pace(cx: &mut Cx, a: &[Expr]) -> R {
    let km = number(cx, &a[0], "km")?;
    let s = match a[1].as_str().and_then(|t| t.split_once(':')) {
        // 1:45 is hours and minutes for a half marathon, and minutes and seconds for a mile
        Some((h, m)) => {
            let n = int(60 * h.parse::<i64>().unwrap_or(0) + m.parse::<i64>().unwrap_or(0));
            let hours = &n / &km < int(120);
            cx.note(say!("{t} is read as {u}", t = &a[1], u = if hours { "hours and minutes" } else { "minutes and seconds" }));
            if hours { &n * &int(60) } else { n }
        }
        None => number(cx, &a[1], "s")?,
    };
    let at = |x: &Rat| { let n = round(x, 0).to_i64().unwrap_or(0); format!("{}:{:02} min", n / 60, n % 60) };
    let mile = &s / &number(cx, &a[0], "mi")?;
    let v = &km / &(&s / &int(3600));
    cx.note("The mean over the whole way, rounded to seconds");
    done(list(vec![rule("for one km", Expr::str(at(&(&s / &km)))), rule("for one mile", Expr::str(at(&mile))), rule("speed", rat(round(&v, 2), "km/h"))]))
}

// ---------- a bill, a kettle, a battery ----------

/// The tip, the sum, and what each one pays.
pub fn split_bill(cx: &mut Cx, a: &[Expr]) -> R {
    let (bill, coin) = match a[0].args_of("Quantity") { Some([n, c]) => (n.as_rat(), c.as_str().unwrap_or("").to_string()), _ => (a[0].as_rat(), String::new()) };
    let (Some(bill), Some(tip)) = (bill, a[2].as_rat()) else { return cx.refuse(No::Input, "The bill and the tip have to be numbers") };
    let Some(n) = a[1].as_i64().filter(|n| (1..=1000).contains(n)) else { return cx.refuse(No::Input, "The bill is shared by a whole number of people, at least one") };
    let more = &bill * &tip;
    let all = &bill + &more;
    let each = &all / &int(n);
    let mut out = vec![];
    if n > 1 { out.push(rule("for each person", money(cx, &each, &coin))) }
    if n == 1 || !tip.is_zero() { out.extend([rule("tip", money(cx, &more, &coin)), rule("in all", money(cx, &all, &coin))]) }
    // Whole cents for each do not always make the bill, so some pay a cent more
    if let Some(c) = (&all * &int(100)).to_i64().filter(|c| n > 1 && c % n != 0) {
        let say = |k: i64, c: i64| {
            let m = format!("{}.{:02}", c / 100, c % 100);
            let m = match coin.as_str() { "" => m, "$" | "\u{a3}" | "\u{20ac}" => format!("{coin}{m}"), _ => format!("{m} {coin}") };
            format!("{k} pay{} {m}", if k == 1 { "s" } else { "" })
        };
        out.push(rule("to the cent", Expr::str(format!("{} and {}", say(c % n, c / n + 1), say(n - c % n, c / n)))));
    }
    done(list(out))
}
/// How large a tip was, as a part of the bill.
pub fn tip_share(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Option<Rat>> = a.iter().map(|e| e.args_of("Quantity").map_or(e.as_rat(), |q| q[0].as_rat())).collect();
    let [Some(tip), Some(bill)] = &v[..] else { return cx.refuse(No::Input, "The tip and the bill have to be numbers") };
    if a[0].is_number() == a[1].is_number() && unit_of(&a[0]) != unit_of(&a[1]) { return cx.refuse(No::Input, "Write both in one currency") }
    cx.note(say!("The tip as a part of the bill of {b} without it, rounded to a tenth", b = &a[1]));
    done(rat(round(&(&(tip / bill) * &int(100)), 1), "%"))
}
/// Joules for one gram and one degree of water; between 15 and 100 degrees it moves by less than one in a hundred.
const WATER: (i64, i64) = (4186, 1000);
/// Heating water to boiling: the energy and the time.
pub fn boil(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("For the cost add a price, as in cost to boil a kettle at 0.30 per kWh");
    boiled(cx, a, None)
}
pub fn boil_cost(cx: &mut Cx, a: &[Expr]) -> R {
    let p = price(cx, &a[1], "kWh")?;
    boiled(cx, &[a[0].clone(), rat(int(2), "kW"), rat(int(15), "degC")], Some(p))
}
fn boiled(cx: &mut Cx, a: &[Expr], price: Option<(Rat, String)>) -> R {
    let litres = number(cx, &a[0], "L")?;
    let Some(from) = quod_area::unit::of(&a[2]).and_then(|u| { let v = a[2].args()[0].as_rat()?; Some(&(&(&v * &u.factor) + &u.zero) - &Rat::frac(27315, 100)) }).filter(|t| *t >= int(0) && *t < int(100)) else {
        return cx.refuse(No::Input, "The water is liquid at first: between 0 and 100 degrees Celsius");
    };
    let kwh = &(&(&litres * &Rat::frac(WATER.0, WATER.1)) * &(&int(100) - &from)) / &int(3600);
    let kw = number(cx, &a[1], "kW")?;
    let minutes = &(&kwh / &kw) * &int(60);
    let mut out = vec![rule("time", Expr::str(duration(&(&minutes * &int(60)))))];
    out.push(rule("electricity", rat(round(&kwh, 3), "kWh")));
    if let Some((p, coin)) = price {
        out.insert(0, rule("cost", money(cx, &(&kwh * &p), &coin)));
    }
    cx.note(say!("{l} of water from {t} \u{b0}C to 100 \u{b0}C with {p}, 4.186 kJ for each kilogram and degree. A price, an amount and a power that you give take the place of these", l = &a[0], t = Expr::rat(round(&from, 1)), p = &a[1]));
    cx.note("Without what is lost: a real kettle also heats itself and the air and needs a tenth to a fifth more, a pot on a stove much more");
    done(list(out))
}
/// What a battery needs from one part of it to another.
pub fn charge(cx: &mut Cx, a: &[Expr]) -> R {
    let [Some(from), Some(to)] = [0, 1].map(|k| a[2].args().get(k).and_then(|e| e.as_rat())) else { return cx.refuse(No::Input, "The charge goes from one part to another, such as 20 % to 80 %") };
    if from >= to { return cx.refuse(No::Input, "The charge at the end has to be more than at the beginning") }
    let kwh = if is(&a[0], "J") { number(cx, &a[0], "kWh")? } else {
        cx.note("A battery that is sold by its ampere hours is taken as one cell of 3.85 V, as in phones");
        &number(cx, &a[0], "Ah")? * &Rat::frac(385, 100_000)
    };
    let hours = &(&kwh * &(&to - &from)) / &number(cx, &a[1], "kW")?;
    let used = round(&(&kwh * &(&to - &from)), 4);
    cx.note(say!("From {f} to {t} at this power the whole time. Really it takes longer: a tenth or more is lost on the way, and the last fifth is always charged slowly", f = percent(&a[2].args()[0]), t = percent(&a[2].args()[1])));
    let mut out = vec![rule("time", Expr::str(duration(&(&hours * &int(3600)))))];
    if hours >= int(1) { out.push(rule("in hours", rat(round(&hours, 3), "h"))) }
    out.push(rule("into the battery", if used < Rat::frac(1, 2) { rat(&used * &int(1000), "Wh") } else { rat(round(&used, 2), "kWh") }));
    done(list(out))
}
/// What a saving lamp saves against an old one.
pub fn lamp_saving(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Add a price, such as at 0.30 per kWh, for the money");
    lamps(cx, a, None)
}
pub fn lamp_money(cx: &mut Cx, a: &[Expr]) -> R {
    let p = price(cx, &a[2], "kWh")?;
    lamps(cx, &[a[0].clone(), a[1].clone(), a[3].clone()], Some(p))
}
fn lamps(cx: &mut Cx, a: &[Expr], price: Option<(Rat, String)>) -> R {
    let (new, old) = (number(cx, &a[0], "kW")?, number(cx, &a[1], "kW")?);
    if new >= old { return cx.refuse(No::Input, "The new device uses as much as the old one or more, so nothing is saved") }
    let h = number(cx, &a[2], "h")?;
    if h > int(24) { return cx.refuse(No::Input, "A day has 24 hours") }
    let year = &(&(&old - &new) * &h) * &int(365);
    let mut out = vec![rule("electricity saved in a year", rat(round(&year, 1), "kWh"))];
    if let Some((p, coin)) = price { out.push(rule("money saved in a year", money(cx, &(&year * &p), &coin))) }
    cx.note(say!("On for {h} on every day of the year; write another time if it is another, such as 5 hours a day", h = &a[2]));
    done(list(out))
}
/// Something that uses so much each time, several times in a week.
pub fn often(cx: &mut Cx, a: &[Expr]) -> R {
    let (kwh, Some(n)) = (number(cx, &a[0], "kWh")?, a[1].as_rat().filter(|n| *n > int(0) && *n <= int(1000))) else { return cx.refuse(No::Input, "How often is a number of times in a week") };
    let (p, coin) = price(cx, &a[2], "kWh")?;
    let mut out = vec![];
    for (name, times) in [("each time", int(1)), ("a week", n.clone()), ("a year", &n * &Rat::frac(365, 7))] { out.push(rule(format!("cost {name}"), money(cx, &(&(&kwh * &times) * &p), &coin))) }
    out.push(rule("electricity in a year", rat(round(&(&(&kwh * &n) * &Rat::frac(365, 7)), 0), "kWh")));
    cx.note("A year has 52 weeks and a day");
    done(list(out))
}
/// Neither the power nor the price was said: what can be told is the electricity for each 1000 W.
pub fn run_unknown(cx: &mut Cx, a: &[Expr]) -> R {
    let t = hours(cx, &a[0])?;
    cx.note("The cost depends on the power of the device and on the price: say both, as in cost of running a 2000 W heater for 5 hours at 0.30 per kWh");
    done(list(vec![rule("electricity for each 1000 W", rat(t, "kWh"))]))
}
/// Something that is switched on the whole year.
pub fn all_year(cx: &mut Cx, a: &[Expr]) -> R {
    let year = &number(cx, &a[0], "kW")? * &int(8760);
    cx.note("As if it drew this power in each of the 8,760 hours of a year. A fridge or a freezer runs for a third to a half of the time, and its label says what it uses in a year");
    done(rat(round(&year, 1), "kWh"))
}
