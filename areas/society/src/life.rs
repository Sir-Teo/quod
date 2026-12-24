//! Chances to live, from the life tables of the United States for 2024.
use quod_area::draw::Picture;
use quod_area::{unit, Cx, No, Out, Say, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

const TABLE: &[&str] = &["table 1", "table 2", "table 3"];
const SEX: &[&str] = &["everyone", "men", "women"];
const WORDS: &[(&str, usize)] = &[("everyone people person someone somebody anyone both all total", 0), ("man men male males boy boys guy", 1), ("woman women female females girl girls lady", 2)];
/// Of 100,000 newborn: how many reach the age, and the years that are left to them on average.
fn row(age: usize, sex: usize) -> Option<(i64, &'static str)> {
    let mut w = include_str!("life.txt").lines().nth(age)?.split(' ').skip(1 + 2 * sex);
    Some((w.next()?.parse().ok()?, w.next()?))
}
fn sex(t: &str) -> Option<usize> {
    let t = t.trim().to_lowercase();
    WORDS.iter().find(|w| w.0.split(' ').any(|x| x == t)).map(|w| w.1)
}
pub fn read_sex(t: &str) -> Option<Expr> {
    sex(t).map(|s| Expr::str(SEX[s]))
}
pub fn is_sex(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| sex(t).is_some())
}
/// 65, "65 years", "65-year-old", "age 65".
pub fn read_age(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace("-y", " y");
    let t = t.strip_prefix("an ").or_else(|| t.strip_prefix("a ")).unwrap_or(&t);
    let t = t.strip_prefix("age ").or_else(|| t.strip_prefix("aged ")).unwrap_or(t);
    let t = ["years old", "year olds", "year old", "years of age", "years", "yrs", "yr old", "yo"].iter().find_map(|s| t.strip_suffix(s)).unwrap_or(t);
    t.trim().parse::<i64>().ok().filter(|n| (0..=150).contains(n)).map(Expr::from)
}
pub fn is_age(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| n >= 0)
}
fn age(cx: &mut Cx, e: &Expr) -> R<usize> {
    match e.as_i64() {
        Some(n) if (0..=100).contains(&n) => Ok(n as usize),
        _ => cx.refuse(No::Unsupported, "The table goes from age 0 to age 100, in whole years"),
    }
}
fn cite(cx: &mut Cx, s: usize, table: &str) {
    let mut c = Source::new("National Center for Health Statistics, National Vital Statistics Reports 75-5, August 2026", format!("United States Life Tables, 2024, {table}"));
    c.licence = "public domain, a work of the US government".into();
    c.retrieved = "2026-12-24".into();
    cx.source(Arc::new(c));
    cx.note(Say::raw(format!("{} in the United States, if the death rates of 2024 stayed as they were. This is about a large group; it says little about one person", ["All people", "Men", "Women"][s])));
}
pub fn chance(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, to) = (age(cx, &a[0])?, age(cx, &a[1])?);
    if to < from { return cx.refuse(No::Input, "The second age has to be the higher one") }
    let s = a[2].as_str().and_then(sex).unwrap_or(0);
    let (Some(x), Some(y)) = (row(from, s), row(to, s)) else { return cx.refuse(No::Unsupported, "The table goes from age 0 to age 100") };
    cite(cx, s, TABLE[s]);
    let of = |n: i64| format!("{},{:03}", n / 1000, n % 1000);
    cx.note(Say::raw(format!("Of 100,000 newborn {} reach {from} and {} reach {to}: {} / {}", of(x.0), of(y.0), y.0, x.0)));
    let tenths = (2000 * y.0 + x.0) / (2 * x.0);
    Ok(Out::Done(unit::quantity(Expr::frac(tenths, 10), "%")))
}
pub fn left(cx: &mut Cx, a: &[Expr]) -> R {
    let n = age(cx, &a[0])?;
    let s = a[1].as_str().and_then(sex).unwrap_or(0);
    let Some((_, e)) = row(n, s) else { return cx.refuse(No::Unsupported, "The table goes from age 0 to age 100") };
    cite(cx, s, TABLE[s]);
    let years = unit::exact(e).unwrap_or(Expr::sym("Undefined"));
    cx.note(Say::raw(format!("On average: to an age of {:.1}. Those who have reached {n} live longer than a newborn does on average", n as f64 + e.parse::<f64>().unwrap_or(0.0))));
    Ok(Out::Done(unit::quantity(years, "yr")))
}
pub fn curve(cx: &mut Cx, _: &[Expr]) -> R {
    cite(cx, 0, "tables 2 and 3");
    let mut p = Picture::new([-9.0, 104.0], [-12.0, 124.0]).option("stretch", Expr::sym("True"));
    for t in [0, 25, 50, 75, 100] {
        let t = f64::from(t);
        p = p.line([[0.0, t], [100.0, t]], "faint", 1.0).text([-1.0, t], format!("{t} %"), "dim", -1).text([t, -7.0], format!("{t}"), "dim", 0);
    }
    for (s, at) in [(1, 0.0), (2, 30.0)] {
        let c = format!("series{s}");
        let v: Vec<[f64; 2]> = (0..=100).filter_map(|n| Some([n as f64, row(n, s)?.0 as f64 / 1000.0])).collect();
        p = p.line(v, &c, 2.5).line([[at, 115.0], [at + 5.0, 115.0]], &c, 3.0).text([at + 7.0, 115.0], SEX[s], "ink", 1);
    }
    let half = |s: usize| (0..=100).rfind(|n| row(*n, s).is_some_and(|r| r.0 >= 50000)).unwrap_or(0);
    Ok(Out::Done(p.say(Say::raw(format!("Share of newborn who reach each age. Half of the men reach {}, half of the women {}", half(1), half(2)))).done()))
}
