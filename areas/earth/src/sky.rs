//! Wind and its two scales, the air higher up, and how fast the plates move.
use crate::ground::*;
use quod_area::unit::{self, quantity};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

/// First km/h, tenths of m/s, knots and mph of each force. The km/h are the first whole number at or above 3.6 * 0.836 (B - 1/2)^(3/2),
/// the formula of the scale in the NOAA handbook; only force 1 begins at 1, because calm ends there. The steps are rounded in each unit by itself, so the unit of the question decides.
const WIND: [[i64; 4]; 13] = [[0, 0, 0, 0], [1, 3, 1, 1], [6, 16, 4, 4], [12, 34, 7, 8], [20, 55, 11, 13], [29, 80, 17, 19], [39, 108, 22, 25], [50, 139, 28, 32], [62, 172, 34, 39], [75, 208, 41, 47], [89, 245, 48, 55], [103, 285, 56, 64], [118, 327, 64, 73]];
const NAMES: [(&str, &str); 13] = [
    ("calm", "smoke rises straight up"), ("light air", "smoke shows the direction, wind vanes do not move"), ("light breeze", "felt on the face; leaves rustle"), ("gentle breeze", "leaves and small twigs move all the time; a light flag stands out"),
    ("moderate breeze", "dust and loose paper fly; small branches move"), ("fresh breeze", "small trees with leaves begin to sway"), ("strong breeze", "large branches move; umbrellas are hard to hold"), ("near gale", "whole trees move; it is hard to walk against the wind"),
    ("gale", "twigs break off trees; walking is very hard"), ("severe gale", "slight damage to houses, such as chimney pots and tiles"), ("storm", "trees are uprooted, much damage to houses; seldom inland"), ("violent storm", "widespread damage; very rare"), ("hurricane force", "the categories of hurricanes begin here"),
];
/// First km/h, knots and mph of each category, and the word for its damage.
const HURRICANES: [([i64; 4], &str); 5] = [([119, 0, 64, 74], "some"), ([154, 0, 83, 96], "extensive"), ([178, 0, 96, 111], "devastating"), ([209, 0, 113, 130], "catastrophic"), ([252, 0, 137, 157], "catastrophic")];

/// So many of a unit, exactly.
fn many(e: &Expr, unit: &str) -> Option<Rat> {
    let (v, u, t) = (e.args_of("Quantity")?.first()?.as_rat()?, unit::of(e)?, unit::unit(unit)?);
    (u.dim == t.dim).then(|| &(&(&v * &u.factor) + &u.zero) * &t.factor.recip())
}
/// The speed in the unit of the question, as the column of the tables: km/h for any other unit, and tenths of m/s.
fn speed(cx: &Cx, e: &Expr, metres: bool) -> R<(usize, f64)> {
    let unit = e.args_of("Quantity").and_then(|q| q.get(1)).and_then(Expr::as_str).unwrap_or("");
    let (k, u, by) = match unit { "m/s" if metres => (1, "m/s", 10.0), "kn" | "knot" | "knots" => (2, "kn", 1.0), "mph" | "mi/h" => (3, "mph", 1.0), _ => (0, "km/h", 1.0) };
    match many(e, u) { Some(v) if v >= Rat::zero() => Ok((k, v.to_f64() * by)), _ => cx.refuse(No::Input, "A wind has a speed of 0 or more, as in 50 km/h") }
}
/// The last row that begins at or below the speed. Rounded first, as the tables are: 49.7 km/h is 50.
fn step(rows: impl Iterator<Item = i64>, v: f64) -> usize {
    rows.take_while(|r| *r as f64 <= v.round()).count()
}
fn from_to(low: [i64; 4], next: Option<[i64; 4]>, metres: bool) -> Vec<Expr> {
    let mut v = vec![rule("from", quantity(Expr::from(low[0]), "km/h"))];
    v.extend(next.map(|n| rule("to", quantity(Expr::from(n[0] - 1), "km/h"))));
    let other = |k: usize, u: &str| match next { Some(n) if n[k] - 1 == low[k] => format!("{} {u}", low[k]), Some(n) => format!("{} to {} {u}", low[k], n[k] - 1), None => format!("{} {u} and more", low[k]) };
    let mut t = format!("{}, {}", other(3, "mph"), other(2, "knots"));
    if metres { t += &match next { Some(n) => format!(", {}.{} to {}.{} m/s", low[1] / 10, low[1] % 10, (n[1] - 1) / 10, (n[1] - 1) % 10), None => format!(", {}.{} m/s and more", low[1] / 10, low[1] % 10) } }
    v.push(rule("in other units", Expr::str(t)));
    v
}
pub fn force(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, v) = speed(cx, &a[0], true)?;
    let f = step(WIND.iter().map(|r| r[k]), v).max(1) - 1;
    cx.note("The scale means the mean of ten minutes at 10 m above open ground. Gusts are often half as fast again");
    done(Expr::list(vec![rule("beaufort", Expr::from(f as i64)), rule("called", Expr::str(NAMES[f].0)), rule("on land", Expr::str(NAMES[f].1))]))
}
pub fn wind(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(f) = a[0].as_i64().filter(|f| (0..=12).contains(f)) else { return cx.refuse(No::Undefined, "The scale of Beaufort begins at 0 and ends at 12, which is hurricane force. Above it, hurricanes have categories from 1 to 5") };
    let f = f as usize;
    let mut v = vec![rule("called", Expr::str(NAMES[f].0))];
    v.extend(from_to(WIND[f], WIND.get(f + 1).copied(), true));
    v.push(rule("on land", Expr::str(NAMES[f].1)));
    done(Expr::list(v))
}
pub fn scale(_: &mut Cx, _: &[Expr]) -> R {
    let column = |name: &str, v: Vec<Expr>| rule(name, Expr::list(v));
    let from = |k: usize| WIND.iter().map(|r| Expr::from(r[k])).collect();
    done(Expr::call("Tabular", vec![Expr::list(vec![column("Beaufort", (0..13).map(Expr::from).collect()), column("called", NAMES.iter().map(|n| Expr::str(n.0)).collect()), column("from km/h", from(0)), column("from mph", from(3)), column("from knots", from(2)), column("on land", NAMES.iter().map(|n| Expr::str(n.1)).collect())])]))
}
const MINUTE: &str = "The scale means the highest mean of one minute, and says nothing about rain and flood, which often do more harm";
pub fn hurricane(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = a[0].as_i64().filter(|c| (1..=5).contains(c)) else { return cx.refuse(No::Undefined, "There are five categories of hurricanes, from 1 to 5. The fifth has no upper end") };
    let c = c as usize - 1;
    cx.note(MINUTE);
    let mut v = from_to(HURRICANES[c].0, HURRICANES.get(c + 1).map(|h| h.0), false);
    v.push(rule("damage", Expr::str(HURRICANES[c].1)));
    done(Expr::list(v))
}
pub fn category(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, v) = speed(cx, &a[0], false)?;
    cx.note(MINUTE);
    done(match step(HURRICANES.iter().map(|h| h.0[k]), v) { 0 => Expr::str("no hurricane: the wind is too slow for category 1"), c => Expr::from(c as i64) })
}
/// 6.5 degrees less for each kilometre.
pub fn higher(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(h), Some(t)) = (many(&a[0], "km"), many(&a[1], "K")) else { return cx.refuse(No::Input, "Give a height and the temperature below, as in: 3000 m, 15 °C") };
    if h < Rat::zero() || h > Rat::from(11) { return cx.refuse(No::Unsupported, "This rule holds from sea level up to 11 km. Above that the air stops getting colder for a while") }
    cx.note("The rule of the standard atmosphere: 6.5 °C less for each kilometre up from the lower place. On a real day it is between 4 and 10 °C, and on clear winter nights a valley can be colder than the mountain");
    done(quantity(Expr::rat(&(&t - &(&h * &Rat::frac(13, 2))) - &Rat::frac(5463, 20)), "degC"))
}
pub fn plates(cx: &mut Cx, _: &[Expr]) -> R {
    source(cx, "U.S. Geological Survey", "This Dynamic Earth: Understanding plate motions", "public domain");
    cx.note(say!("So over {n} years the slow ones move apart by less than 25 km, and the fast ones by more than 150 km", n = "1 million"));
    done(Expr::list(vec![rule("slowest, the Arctic Ridge", Expr::str("less than 2.5 cm a year")), rule("fastest, the East Pacific Rise near Easter Island", Expr::str("more than 15 cm a year"))]))
}
