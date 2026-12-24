//! School marks: averages with weights, grade points, what the final has to bring.
use quod_area::{fold, unit, Cx, No, Out, Say, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Grade points for a unit, as the registrar of the University of California, Berkeley, lists them.
const POINTS: &[(&str, i64)] = &[("A+", 40), ("A", 40), ("A-", 37), ("B+", 33), ("B", 30), ("B-", 27), ("C+", 23), ("C", 20), ("C-", 17), ("D+", 13), ("D", 10), ("D-", 7), ("F", 0)];
fn letter(t: &str) -> Option<(&'static str, i64)> {
    let t = t.trim().to_uppercase().replace('\u{2212}', "-");
    POINTS.iter().find(|p| p.0 == t).copied()
}
fn number(t: &str) -> Option<Rat> {
    let t = t.trim();
    if !t.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == '-') { return None }
    if let Some((a, b)) = t.split_once('/') {
        let (a, b) = (number(a)?, number(b)?);
        return (!b.is_zero()).then(|| &a / &b);
    }
    unit::exact(t)?.as_rat()
}
/// "2 (x2)", "90 (30%)", "90 at 30%", "B+ 4", "3x A": the mark and how much it counts.
fn weighed<T>(t: &str, mark: &dyn Fn(&str) -> Option<T>) -> Option<(T, Rat)> {
    let t = t.trim();
    if let Some(m) = mark(t.trim_end_matches('%')) { return Some((m, Rat::from(1))) }
    if let Some((n, m)) = t.split_once(['x', '\u{d7}', '*']) {
        if let (Some(n), Some(m)) = (number(n), mark(m)) { return Some((m, n)) }
    }
    let clean = t.replace(['(', ')', ':', '=', '*', '\u{d7}'], " ");
    let w: Vec<&str> = clean.split_whitespace().filter(|w| !["at", "worth", "weight", "weighted", "counts", "credits", "credit", "x", "times", "hours", "units", "with"].contains(w)).collect();
    let [m, n] = w[..] else { return None };
    Some((mark(m.trim_end_matches('%'))?, number(n.trim_start_matches('x').trim_end_matches('%').trim_end_matches('x'))?))
}
fn list<T>(t: &str, mark: &dyn Fn(&str) -> Option<T>) -> Option<Vec<(T, Rat)>> {
    let t = fold(t).replace(" and ", ",").replace([';', '\n'], ",");
    let v: Vec<&str> = t.split(',').map(str::trim).filter(|x| !x.is_empty()).collect();
    let v: Vec<&str> = if v.len() == 1 && v[0].split(' ').all(|x| mark(x).is_some()) { v[0].split(' ').collect() } else { v };
    let v: Vec<_> = v.into_iter().map(|x| weighed(x, mark)).collect::<Option<_>>()?;
    let zero = Rat::from(0);
    (!v.is_empty() && v.iter().all(|m| m.1 >= zero) && v.iter().any(|m| m.1 > zero)).then_some(v)
}
pub fn read_marks(t: &str) -> Option<Expr> {
    list(t, &number).filter(|v| v.len() > 1).map(|_| Expr::str(t.trim()))
}
pub fn is_marks(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| list(t, &number).is_some())
}
pub fn read_letters(t: &str) -> Option<Expr> {
    list(t, &letter).map(|_| Expr::str(t.trim()))
}
pub fn is_letters(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| list(t, &letter).is_some())
}
pub fn read_letter(t: &str) -> Option<Expr> {
    letter(t).map(|l| Expr::str(l.0))
}
pub fn is_letter(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| letter(t).is_some())
}
/// 87%, 87, 18/25, 18 out of 25: always as so many of a hundred.
pub fn read_score(t: &str) -> Option<Expr> {
    let t = fold(t);
    let t = t.trim().trim_end_matches("percent").trim();
    let (a, b) = match t.split_once(" out of ").or_else(|| t.split_once('/')) {
        Some((a, b)) => (number(a)?, number(b)?),
        None => (number(t.trim_end_matches('%'))?, Rat::from(100)),
    };
    let zero = Rat::from(0);
    (b > zero && a >= zero && a <= &b * &Rat::from(3)).then(|| Expr::rat(&(&a * &Rat::from(100)) / &b))
}
pub fn is_score(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r >= Rat::from(0))
}
fn mean(v: &[(Rat, Rat)]) -> (Rat, Rat) {
    let (sum, all) = v.iter().fold((Rat::from(0), Rat::from(0)), |(s, n), (m, w)| (&s + &(m * w), &n + w));
    (&sum / &all, all)
}
fn weights_said(cx: &mut Cx, v: &[Rat], t: &str) {
    let one = Rat::from(1);
    if v.iter().all(|w| *w == one) { return }
    let all = v.iter().fold(Rat::from(0), |s, w| &s + w);
    if t.contains('(') && t.contains('%') && all != Rat::from(100) {
        cx.note(Say::raw(format!("The shares add up to {} %, not to 100; the average is of what is there", show(&all))));
    }
}
fn show(r: &Rat) -> String {
    let x = (r.to_f64() * 1000.0).round() / 1000.0;
    format!("{x}")
}
pub fn average(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let Some(v) = list(t, &number) else { return cx.refuse(No::Input, "Write marks with commas between them, and a weight in brackets: 2 (x2), 3") };
    weights_said(cx, &v.iter().map(|m| m.1.clone()).collect::<Vec<_>>(), t);
    let (m, n) = mean(&v);
    cx.note(Say::raw(format!("The marks times their weights, divided by {}. How a school rounds this is its own rule", show(&n))));
    Ok(Out::Done(Expr::rat(m)))
}
pub fn gpa(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = a[0].as_str().and_then(|t| list(t, &letter)) else { return cx.refuse(No::Input, "Write letter grades from A+ to F with commas between them, and credits in brackets: A (3), B+ (4)") };
    let (m, n) = mean(&v.iter().map(|((_, p), w)| (Rat::frac(*p, 10), w.clone())).collect::<Vec<_>>());
    cx.note("Unweighted 4.0 scale: A+ and A 4.0, A- 3.7, B+ 3.3, B 3.0, B- 2.7, C+ 2.3, C 2.0, C- 1.7, D+ 1.3, D 1.0, D- 0.7, F 0. Some schools count A+ as 4.3, or give more for honors classes");
    if v.iter().any(|x| x.1 != Rat::from(1)) { cx.note(Say::raw(format!("Divided by {} credits", show(&n)))) }
    Ok(Out::Done(Expr::rat(m)))
}
pub fn to_letter(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(p) = a[0].as_rat() else { return cx.refuse(No::Input, "Give the percentage as a number") };
    cx.note("A from 90 %, B from 80, C from 70, D from 65, below that F: the scale of the College Board. Many schools begin D at 60, and countries outside the United States have other marks");
    let from = |n: i64| p >= Rat::from(n);
    Ok(Out::Done(Expr::str(if from(90) { "A" } else if from(80) { "B" } else if from(70) { "C" } else if from(65) { "D" } else { "F" })))
}
pub fn to_points(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((_, p)) = a[0].as_str().and_then(letter) else { return cx.refuse(No::Input, "Give a letter from A+ to F") };
    cx.note("On the 4.0 scale without weights; some schools count A+ as 4.3");
    Ok(Out::Done(Expr::frac(p, 10)))
}
pub fn finals(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(now), Some(goal), Some(w)) = (a[0].as_rat(), a[1].as_rat(), a[2].as_rat()) else { return cx.refuse(No::Input, "Give three percentages") };
    let hundred = Rat::from(100);
    if w <= Rat::from(0) || w > hundred { return cx.refuse(No::Input, "The final counts for more than 0 % and at most 100 %") }
    let x = &(&(&goal * &hundred) - &(&now * &(&hundred - &w))) / &w;
    if x > hundred { cx.note("That is more than 100 %: it cannot be reached without extra points") }
    if x <= Rat::from(0) { cx.note("The goal is reached whatever the final brings"); return Ok(Out::Done(unit::quantity(Expr::from(0), "%"))) }
    cx.note(Say::raw(format!("What you have counts for {} %, the final for {} %", show(&(&hundred - &w)), show(&w))));
    Ok(Out::Done(unit::quantity(Expr::rat(x), "%")))
}
pub fn next(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(v), Some(goal), Some(k)) = (a[0].as_str().and_then(|t| list(t, &number)), a[1].as_rat(), a[2].as_i64().filter(|k| (1..=100).contains(k))) else {
        return cx.refuse(No::Input, "Give your marks, the average you want, and for how many more marks");
    };
    let (m, n) = mean(&v);
    let k = Rat::from(k);
    let x = &(&(&goal * &(&n + &k)) - &(&m * &n)) / &k;
    cx.note(Say::raw(format!("The average is {} now. The next mark counts as much as a plain one of these; whether there is such a mark, your school's scale says", show(&m))));
    Ok(Out::Done(Expr::rat(x)))
}
/// The formula that German universities use for marks from elsewhere: the best mark becomes 1, the last that passes 4.
const GERMAN: (i64, i64) = (1, 3);
fn hundredths(r: &Rat) -> Rat {
    Rat::frac((r.to_f64() * 100.0).round() as i64, 100)
}
pub fn to_german(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(g), Some(best)) = (a[0].as_rat(), a[1].as_rat()) else { return cx.refuse(No::Input, "Give the grade point average as a number, as in 3.5") };
    let passes: Vec<Rat> = a[2].as_rat().map_or_else(|| vec![Rat::from(1), Rat::from(2)], |p| vec![p]);
    if g > best || passes.iter().any(|p| *p >= best) { return cx.refuse(No::Input, Say::raw(format!("The best grade is taken as {}, so the average lies between the last one that passes and that. Give another best grade behind it", show(&best)))) }
    let out: Vec<Expr> = passes.iter().filter(|p| g >= **p).map(|p| Expr::call("Rule", vec![Expr::str(format!("German mark if {} just passes", show(p))), Expr::rat(hundredths(&(&Rat::from(GERMAN.0) + &(&(&Rat::from(GERMAN.1) * &(&best - &g)) / &(&best - p)))))])).collect();
    if out.is_empty() { return cx.refuse(No::Input, "This average does not pass, and no German mark belongs to it") }
    cx.note("1 + 3 (best - yours)/(best - lowest that passes), the modified Bavarian formula. Universities keep one decimal, some by cutting and some by rounding. In Germany 1.0 is best and 4.0 just passes");
    if out.len() > 1 { cx.note("Which grade just passes differs between American schools, D (1.0) or C (2.0), and each German university decides that and may convert in another way") }
    Ok(Out::Done(Expr::list(out)))
}
pub fn from_german(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = a[0].as_rat().filter(|m| (Rat::from(1)..=Rat::from(4)).contains(m)) else { return cx.refuse(No::Input, "German marks that pass go from 1.0, the best, to 4.0") };
    let at = |p: i64| { let v = &Rat::from(4) - &(&(&(&m - &Rat::from(1)) * &Rat::from(4 - p)) / &Rat::from(3)); Expr::call("Rule", vec![Expr::str(format!("grade point average if {p}.0 just passes")), Expr::rat(hundredths(&v))]) };
    cx.note("The modified Bavarian formula turned round, for a scale whose best grade is 4.0. American offices often read a German transcript mark by mark, and give more for a 2");
    Ok(Out::Done(Expr::list(vec![at(1), at(2)])))
}
