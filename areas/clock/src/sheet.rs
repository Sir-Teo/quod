//! Pictures: the sheet of a month and of a year, and the face of a clock.
use crate::day::{clock, days, number, plain, said, week, weekday, year, MONTHS, WEEKDAYS};
use quod_area::draw::Picture;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

/// The first day of the week, 0 for Monday or 6 for Sunday.
fn first(cx: &mut Cx, e: &Expr) -> R<i64> {
    match fold(e.as_str().unwrap_or("")).as_str() { "monday" => Ok(0), "sunday" => Ok(6), _ => cx.refuse(No::Input, "Weeks begin on \"Monday\" or on \"Sunday\"") }
}
/// One month with its upper left corner at `at`. A day is one wide and `high` high.
fn sheet(mut p: Picture, at: [f64; 2], high: f64, y: i64, m: i64, first: i64, weeks: bool) -> Picture {
    let [x, top] = at;
    let place = |c: i64, r: i64| [x + c as f64 + 0.5, top - (2.6 + r as f64) * high];
    p = p.text([x + 3.5, top - 0.7 * high], if weeks { format!("{} {y}", MONTHS[m as usize - 1]) } else { MONTHS[m as usize - 1].into() }, "ink", 0);
    for c in 0..7 {
        p = p.text([place(c, 0)[0], top - 1.6 * high], &WEEKDAYS[((c + first) % 7) as usize][..2], "dim", 0);
    }
    let begin = number(y, m, 1);
    let skip = (weekday(begin) - first).rem_euclid(7);
    for d in 0..days(y, m) {
        let (c, r) = ((skip + d) % 7, (skip + d) / 7);
        p = p.text(place(c, r), (d + 1).to_string(), if weekday(begin + d) > 4 { "bad" } else { "ink" }, 0);
        // Weeks have numbers only where they begin on Monday
        if weeks && first == 0 && (d == 0 || c == 0) {
            p = p.text([x - 0.7, place(0, r)[1]], week(begin + d)[1].to_string(), "dim", 0);
        }
    }
    p
}
pub fn month(cx: &mut Cx, a: &[Expr]) -> R {
    let (y, f) = (year(cx, &a[0])?, first(cx, &a[2])?);
    let Some(m) = a[1].as_i64().filter(|m| (1..=12).contains(m)) else { return cx.refuse(No::Input, "A month is a number from 1 to 12") };
    cx.spend(5000)?;
    let p = sheet(Picture::new([-1.4, 7.2], [-8.4, 0.2]), [0.0, 0.0], 1.0, y, m, f, true);
    Ok(Out::Done(p.say(say!("{m} {y} begins on a {w} and has {n} days", m = MONTHS[m as usize - 1], y, w = WEEKDAYS[weekday(number(y, m, 1)) as usize], n = days(y, m))).done()))
}
pub fn year_sheet(cx: &mut Cx, a: &[Expr]) -> R {
    let (y, f) = (year(cx, &a[0])?, first(cx, &a[1])?);
    cx.spend(50_000)?;
    let mut p = Picture::new([-0.3, 15.3], [-42.0, 1.4]).text([7.5, 0.5], y.to_string(), "ink", 0);
    for m in 0..12 {
        p = sheet(p, [8.0 * (m % 2) as f64, -7.0 * (m / 2) as f64], 0.75, y, m + 1, f, false);
    }
    Ok(Out::Done(p.say(say!("The calendar of {y}, which begins on a {w} and has {n} days", y, w = WEEKDAYS[weekday(number(y, 1, 1)) as usize], n = number(y, 12, 31) - number(y, 1, 1) + 1)).done()))
}
pub fn face(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5000)?;
    let s = clock(&a[0]);
    // A direction as on a clock: 0 is up, and it goes round to the right
    let at = |turn: f64, r: f64| { let t = turn * std::f64::consts::TAU; [r * t.sin(), r * t.cos()] };
    let mut p = Picture::new([-1.1, 1.1], [-1.1, 1.1]).disc([0.0, 0.0], 1.0, "faint").circle([0.0, 0.0], 1.0, "ink", 2.0);
    for k in 0..60 {
        p = p.line([at(k as f64 / 60.0, if k % 5 == 0 { 0.9 } else { 0.95 }), at(k as f64 / 60.0, 1.0)], "dim", if k % 5 == 0 { 2.0 } else { 1.0 });
    }
    for h in 1..=12 {
        let [x, y] = at(h as f64 / 12.0, 0.77);
        p = p.text([x, y - 0.05], h.to_string(), "ink", 0);
    }
    let (h, m) = ((s % 43200) as f64 / 43200.0, (s % 3600) as f64 / 3600.0);
    p = p.line([[0.0, 0.0], at(h, 0.5)], "series1", 5.0).line([[0.0, 0.0], at(m, 0.85)], "series2", 3.0).disc([0.0, 0.0], 0.04, "ink");
    if s % 60 > 0 {
        p = p.line([[0.0, 0.0], at((s % 60) as f64 / 60.0, 0.9)], "bad", 1.0);
    }
    Ok(Out::Done(p.say(say!("A clock that shows {t}, which is {u}", t = said(s), u = plain(s))).done()))
}
