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
/// An amount of money in whole cents, in this currency or in none. The page says that it was rounded.
pub fn money(cx: &mut Cx, r: &Rat, coin: &str) -> Expr {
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
pub fn energy_used(cx: &mut Cx, a: &[Expr]) -> R {
    let w = number(cx, &a[0], "kW")?;
    let t = match a[1].args_of("List") {
        Some([h, all]) => { let (h, d) = (number(cx, h, "h")?, number(cx, all, "d")?); if h > int(24) { return cx.refuse(No::Input, "A day has 24 hours") } &h * &d }
        _ if a[1].as_str().is_some() => { cx.note("A night is taken as 8 h. Write the time if it is another"); int(8) }
        _ => number(cx, &a[1], "h")?,
    };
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
const CAR: &str = "The use of a car changes with speed, load, cold and traffic, and is often higher than its papers say";
pub fn fuel_needed(cx: &mut Cx, a: &[Expr]) -> R {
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
    let (way, use_) = (number(cx, &a[0], "km")?, per_km(cx, &a[1])?);
    let (p, coin) = price(cx, &a[2], "L")?;
    let Some(n) = a[3].as_i64().filter(|n| (1..=100).contains(n)) else { return cx.refuse(No::Input, "The number of people who share is a whole number from 1 to 100") };
    let litres = &way * &use_;
    let u = tank(&a[1]);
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
    if n < 60 { format!("{n} s") } else { clock(n) }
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
    cx.note("Energy times price. Charging loses some of it: a car takes about a tenth more from the socket than its battery stores");
    let e = money(cx, &(&number(cx, &a[0], "kWh")? * &p), &coin);
    done(e)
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
