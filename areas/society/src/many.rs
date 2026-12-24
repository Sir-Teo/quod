//! Countries counted and compared by people and land, whose figures `quod-facts` keeps, and money of other years.
use crate::life::is_age;
use quod_area::{fold, unit, Cx, No, Out, Say, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Enough for reading one table.
const WORK: u64 = 5_000_000;
/// Name, continent, number, year; the world has no continent.
struct Row(String, String, Rat, i64);
fn table(cx: &mut Cx, key: &str) -> R<Vec<Row>> {
    let Ok(t) = cx.attempt(&Expr::call("CountryTable", vec![Expr::str(key)]), WORK)? else { return cx.refuse(No::Unsupported, "The table of countries is not here") };
    Ok(t.args().iter().filter_map(|r| { let [n, c, x, y] = r.args() else { return None }; Some(Row(n.as_str()?.into(), c.as_str()?.into(), x.as_rat()?, y.as_i64()?)) }).collect())
}
fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name.into()), v])
}
fn at<'r>(cx: &mut Cx, rows: &'r [Row], e: &Expr) -> R<&'r Row> {
    let want = fold(e.as_str().unwrap_or(""));
    match rows.iter().find(|r| fold(&r.0) == want) {
        Some(r) => Ok(r),
        None => cx.refuse(No::Unsupported, Say::raw(format!("There is no figure for {} in the table of states", e.as_str().unwrap_or("this")))),
    }
}
fn digits(x: &Rat, n: i32) -> Rat {
    let v = x.to_f64();
    if v == 0.0 { return Rat::from(0) }
    let p = n - 1 - v.abs().log10().floor() as i32;
    let ten = |k: i32| (0..k).fold(Rat::from(1), |r, _| &r * &Rat::from(10));
    let up = if p >= 0 { x * &ten(p) } else { x / &ten(-p) };
    let r = Rat::from((up.to_f64()).round() as i64);
    if p >= 0 { &r / &ten(p) } else { &r * &ten(-p) }
}
const COUNTED: &str = "Counted: the 193 members of the United Nations, its observers Vatican City and Palestine, Kosovo and Taiwan";

/// "200 million", "1.5 billion", "50,000"
pub fn read_many(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let (n, by) = [("million", 1_000_000), ("mio", 1_000_000), ("m", 1_000_000), ("billion", 1_000_000_000), ("bn", 1_000_000_000), ("thousand", 1000), ("k", 1000)].iter().find_map(|(w, k)| low.strip_suffix(w).map(|n| (n.trim(), *k))).unwrap_or((&low, 1));
    let n = match n { "a" | "one" => Rat::from(1), "half a" => Rat::frac(1, 2), n => unit::exact(&n.replace(',', ""))?.as_rat()? };
    let v = &n * &Rat::from(by);
    (v > Rat::from(0) && v.is_int()).then(|| Expr::rat(v))
}
pub fn is_many(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r > Rat::from(0) && r.is_int())
}
fn beyond(cx: &mut Cx, a: &[Expr], more: bool) -> R {
    let Some(limit) = a[0].as_rat() else { return cx.refuse(No::Input, "Give the number of people") };
    let part = a[1].as_str().filter(|p| *p != "the world").unwrap_or("");
    let mut v: Vec<Row> = table(cx, "population")?.into_iter().filter(|r| !r.1.is_empty() && (part.is_empty() || r.1 == part) && if more { r.2 > limit } else { r.2 < limit }).collect();
    v.sort_by(|a, b| if more { b.2.cmp(&a.2) } else { a.2.cmp(&b.2) });
    cx.note(Say::raw(format!("{} {}, each with its latest year", v.len(), if v.len() == 1 { "country" } else { "countries" })));
    cx.note(COUNTED);
    if v.is_empty() { cx.note("No country fits") }
    Ok(Out::Done(Expr::list(v.into_iter().map(|r| rule(format!("{}, {}", r.0, r.3), Expr::rat(r.2))).collect())))
}
pub fn above(cx: &mut Cx, a: &[Expr]) -> R {
    beyond(cx, a, true)
}
pub fn below(cx: &mut Cx, a: &[Expr]) -> R {
    beyond(cx, a, false)
}
/// Members of the United Nations by the regions of its own statistics (M49). The Americas are cut at the border of Colombia.
const MEMBERS: &[(&str, i64)] = &[("the world", 193), ("Africa", 54), ("Asia", 47), ("Europe", 43), ("North America", 23), ("South America", 12), ("Oceania", 14)];
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let p = a[0].as_str().unwrap_or("");
    let Some(&(name, n)) = MEMBERS.iter().find(|m| m.0 == p) else { return cx.refuse(No::Input, "Name a continent, or the world") };
    cx.note(match name {
        "the world" => "The members of the United Nations. With its two observers, Vatican City and Palestine, there are 195; Kosovo and Taiwan are states that not all others recognise",
        "Asia" | "Europe" => "The members of the United Nations, by the regions of its statistics: Russia is in Europe; Turkey, Cyprus, Georgia, Armenia, Azerbaijan and Kazakhstan are in Asia. Other lists draw this border differently",
        "Africa" => "The members of the United Nations. The African Union has 55 members, because Western Sahara is one of them",
        "North America" => "The members of the United Nations, with Central America and the Caribbean",
        _ => "The members of the United Nations, without territories of other countries",
    });
    Ok(Out::Done(Expr::from(n)))
}
/// People or land of one country as a part of all.
pub fn share(cx: &mut Cx, a: &[Expr]) -> R {
    let rows = table(cx, "population")?;
    let (all, one) = (at(cx, &rows, &Expr::str("World"))?, at(cx, &rows, &a[0])?);
    let p = &(&one.2 * &Rat::from(100)) / &all.2;
    cx.note(Say::raw(format!("{} people of {} in {}, {} in the world in {}", grouped(&one.2), one.0, one.3, grouped(&all.2), all.3)));
    Ok(Out::Done(unit::quantity(Expr::rat(digits(&p, 3)), "%")))
}
fn grouped(x: &Rat) -> String {
    let t = format!("{:.0}", x.to_f64());
    let n = t.len();
    t.chars().enumerate().flat_map(|(i, c)| (i > 0 && (n - i).is_multiple_of(3)).then_some(',').into_iter().chain([c])).collect()
}
pub fn ratio(cx: &mut Cx, a: &[Expr]) -> R {
    let key = a[0].as_str().unwrap_or("");
    let (what, of) = if key == "area" { ("area", "km\u{b2}") } else { ("population", "people") };
    let rows = table(cx, what)?;
    let (x, y) = (at(cx, &rows, &a[1])?, at(cx, &rows, &a[2])?);
    cx.note(Say::raw(format!("{} has {} {of}, {} has {} {of}{}", x.0, grouped(&x.2), y.0, grouped(&y.2), if key == "area" { ". Read as size by area; ask for the population for people" } else { "" })));
    let r = &x.2 / &y.2;
    let part = &(&r - &Rat::from(1)) * &Rat::from(100);
    cx.note(Say::raw(if part >= Rat::from(0) { format!("That is {} % more", grouped(&part)) } else { format!("That is {} % less", grouped(&-&part)) }));
    Ok(Out::Done(Expr::list(vec![rule(format!("times the {} of {}", if key == "area" { "area" } else { "people" }, y.0), Expr::rat(digits(&r, 3)))])))
}
pub fn density(cx: &mut Cx, a: &[Expr]) -> R {
    let rows = table(cx, "popdensity")?;
    let r = at(cx, &rows, &a[0])?;
    let mile = a[1].as_str() == Some("mile");
    cx.note(Say::raw(format!("People in the middle of {} over land without inland water", r.3)));
    let v = if mile { &r.2 * &(&Rat::frac(1_609_344, 1_000_000) * &Rat::frac(1_609_344, 1_000_000)) } else { r.2.clone() };
    Ok(Out::Done(Expr::list(vec![rule(format!("people per square {} in {}, {}", if mile { "mile" } else { "kilometre" }, r.0, r.3), Expr::rat(digits(&v, 3)))])))
}

// ---------- money of other years ----------

const COINS: &[(&str, &str)] = &[("$", "United States"), ("GBP", "United Kingdom"), ("JPY", "Japan"), ("CHF", "Switzerland"), ("SEK", "Sweden"), ("CAD", "Canada"), ("AUD", "Australia"), ("INR", "India")];
/// By the prices of a country: what bought as much later as a sum did before.
pub fn worth(cx: &mut Cx, a: &[Expr]) -> R {
    valued(cx, a, None)
}
pub fn worth_in(cx: &mut Cx, a: &[Expr]) -> R {
    valued(cx, &a[1..], a[0].as_str())
}
fn valued(cx: &mut Cx, a: &[Expr], country: Option<&str>) -> R {
    let (sum, coin) = match a[0].args_of("Quantity") { Some([n, c]) => (n.as_rat(), c.as_str().unwrap_or("")), _ => (a[0].as_rat(), "") };
    let country = country.or_else(|| COINS.iter().find(|c| c.0 == coin).map(|c| c.1));
    let Some(country) = country else { return cx.refuse(No::Input, "Prices rose differently in each country: name it, as in 100 EUR in 2000 worth today in Germany") };
    let (Some(sum), Some(from)) = (sum, a[1].as_i64()) else { return cx.refuse(No::Input, "Give a sum and a year") };
    let Ok(t) = cx.attempt(&Expr::call("CountryTable", vec![Expr::str("inflation"), Expr::str(country)]), WORK)? else { return cx.refuse(No::Unsupported, Say::raw(format!("There are no yearly figures of prices for {country}"))) };
    let years: Vec<(i64, f64)> = t.args().iter().filter_map(|r| Some((r.args()[0].as_i64()?, r.args()[1].as_rat()?.to_f64()))).collect();
    let (Some(first), Some(last)) = (years.first().map(|y| y.0 - 1), years.last().map(|y| y.0)) else { return cx.refuse(No::Unsupported, "There are no yearly figures of prices for this country") };
    let to = a[2].as_i64().filter(|y| *y != 0).unwrap_or(last);
    if from < first || to > last || from == to || from > last || to < first { return cx.refuse(No::Unsupported, Say::raw(format!("The prices of {country} are known here from {first} to {last}. Name two different years in between"))) }
    let (low, high) = (from.min(to), from.max(to));
    let inside: Vec<f64> = years.iter().filter(|y| y.0 > low && y.0 <= high).map(|y| y.1).collect();
    if inside.len() as i64 != high - low { return cx.refuse(No::Unsupported, "Some years between these two are missing") }
    let grown: f64 = inside.iter().map(|p| 1.0 + p / 100.0).product();
    let by = if to > from { grown } else { 1.0 / grown };
    let Some(v) = Rat::from_f64(sum.to_f64() * by).map(|v| digits(&v, 3)) else { return cx.refuse(No::Unsupported, "This sum is too large") };
    cx.note(Say::raw(format!("By consumer prices in {country}, which became {:.2} times as high from {low} to {high}{}. Single things rose more or less than that", grown, if a[2].as_i64() == Some(0) { ", the last full year in the table" } else { "" })));
    cx.note("Rounded to three digits: the yearly rates are kept to two");
    Ok(Out::Done(Expr::list(vec![rule(format!("the same buying power in {to}"), if coin.is_empty() { Expr::rat(v) } else { unit::quantity(Expr::rat(v), coin) })])))
}

// ---------- growth, incomes, and years left elsewhere ----------

/// Years until something that grows by the same part each year reaches a goal.
pub fn grown_in(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(from), Some(rate), Some(goal)) = (a[0].as_rat(), a[1].as_rat(), a[2].as_rat()) else { return cx.refuse(No::Input, "Give the number now, the growth in a year, and the goal") };
    let (from, rate, goal) = (from.to_f64(), rate.to_f64(), goal.to_f64());
    let t = (goal / from).ln() / rate.ln_1p();
    if !t.is_finite() || t < 0.0 { return cx.refuse(No::Input, "With this growth the goal is never reached") }
    if t > 1e5 { return cx.refuse(No::Input, "That takes more than 100,000 years") }
    cx.note("ln(goal/now)/ln(1 + rate), with the same growth in every year");
    Ok(Out::Done(unit::quantity(Expr::rat(digits(&Rat::from_f64(t).unwrap_or_else(|| Rat::from(0)), 3)), "yr")))
}
/// Half the mean difference between all pairs, as a part of the mean.
pub fn gini(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Option<Vec<Rat>> = a[0].args().iter().map(|e| e.as_rat().filter(|r| *r >= Rat::from(0))).collect();
    let Some(mut v) = v.filter(|v| a[0].is_list() && v.len() > 1 && v.len() <= 10_000) else { return cx.refuse(No::Input, "Write two or more incomes, none below 0") };
    v.sort();
    let all = v.iter().fold(Rat::from(0), |s, x| &s + x);
    if all.is_zero() { return cx.refuse(No::Input, "Nobody has anything, so there is no share") }
    let n = v.len() as i64;
    let weighed = v.iter().zip(1i64..).fold(Rat::from(0), |s, (x, i)| &s + &(x * &Rat::from(2 * i - n - 1)));
    let g = &weighed / &(&all * &Rat::from(n));
    if n < 30 { cx.note(Say::raw(format!("With {n} incomes this cannot be more than {}/{n}. As an estimate for many people from this few it is multiplied by {n}/{}: {:.3}", n - 1, n - 1, g.to_f64() * n as f64 / (n - 1) as f64))) }
    cx.note("0 when all have the same, near 1 when one has everything; published figures are often times 100");
    Ok(Out::Done(Expr::rat(g)))
}
/// Numbers with spaces, commas or "and" between them.
pub fn read_incomes(t: &str) -> Option<Expr> {
    let v: Vec<Expr> = t.replace([',', ';'], " ").split_whitespace().filter(|w| *w != "and").map(unit::exact).collect::<Option<_>>()?;
    (v.len() > 1).then(|| Expr::list(v))
}
pub fn is_incomes(e: &Expr) -> bool {
    e.is_list() && !e.args().is_empty() && e.args().iter().all(|x| x.as_rat().is_some())
}
/// Life tables by age are here for one country only, and its figures are not those of another.
pub fn left_in(cx: &mut Cx, a: &[Expr]) -> R {
    if !is_age(&a[0]) { return cx.refuse(No::Input, "Give an age in whole years") }
    if a[1].as_str() == Some("United States") {
        return match cx.attempt(&Expr::call("YearsLeft", vec![a[0].clone(), a[2].clone()]), WORK)? { Ok(v) => Ok(Out::Done(v)), Err(_) => cx.refuse(No::Unsupported, "The table goes from age 0 to age 100, in whole years") };
    }
    let c = a[1].as_str().unwrap_or("this country");
    cx.refuse(No::Unsupported, Say::raw(format!("The table by age is for the United States only, and {c} differs. What is here for {c} is the life expectancy at birth: ask for the life expectancy in {c}")))
}
