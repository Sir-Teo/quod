//! Days and times of day as people type them. Only what can be read in one way is read here: 03/04/2026 is two days.
use quod_expr::Expr;

const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
fn days(year: i64, month: i64) -> i64 {
    match month { 2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29, 2 => 28, 4 | 6 | 9 | 11 => 30, _ => 31 }
}
fn numbers(e: &Expr) -> Option<Vec<i64>> {
    let [v] = e.args() else { return None };
    if v.is_list() { (0..v.len()).map(|k| v.at(k)?.as_i64()).collect() } else { None }
}
/// By the calendar in force today, as far back as it is carried.
pub fn is_day(e: &Expr) -> bool {
    match numbers(e).as_deref() {
        Some([y, m, d]) => (1..=12).contains(m) && (1..=days(*y, *m)).contains(d),
        Some([y, m, d, h, min, s]) => (1..=12).contains(m) && (1..=days(*y, *m)).contains(d) && (0..24).contains(h) && (0..60).contains(min) && (0..60).contains(s),
        _ => false,
    }
}
pub fn is_time(e: &Expr) -> bool {
    matches!(numbers(e).as_deref(), Some([h, m, s]) if (0..24).contains(h) && (0..60).contains(m) && (0..60).contains(s))
}
fn made(head: &str, v: Vec<i64>, is: fn(&Expr) -> bool) -> Option<Expr> {
    Some(Expr::call(head, vec![Expr::ints(v)])).filter(is)
}
pub fn read_day(t: &str) -> Option<Expr> {
    let t = t.to_lowercase().replace(',', " ");
    let iso: Vec<&str> = t.trim().split('-').collect();
    let n = |t: &str| t.parse::<i64>().ok().filter(|_| t.bytes().all(|b| b.is_ascii_digit()));
    if let [y, m, d] = iso[..] {
        return made("DateObject", vec![n(y).filter(|_| y.len() == 4)?, n(m)?, n(d)?], is_day);
    }
    let v: Vec<&str> = t.split_whitespace().filter(|w| *w != "of" && *w != "the").collect();
    let [a, b, y] = v[..] else { return None };
    let month = |t: &str| MONTHS.iter().position(|m| *m == t || t.len() == 3 && m.starts_with(t)).map(|k| k as i64 + 1);
    let day = |t: &str| n(["st", "nd", "rd", "th"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t));
    let (m, d) = month(a).zip(day(b)).or(month(b).zip(day(a)))?;
    made("DateObject", vec![n(y).filter(|_| y.len() == 4)?, m, d], is_day)
}
pub fn read_time(t: &str) -> Option<Expr> {
    let t = t.to_lowercase().replace("a.m.", "am").replace("p.m.", "pm").replace(' ', "");
    let (body, half) = match (t.strip_suffix("am"), t.strip_suffix("pm")) { (Some(b), _) => (b, Some(0)), (_, Some(b)) => (b, Some(12)), _ => (&t[..], None) };
    let v = body.split(':').map(|p| p.parse::<i64>().ok().filter(|_| p.len() <= 2 && p.bytes().all(|b| b.is_ascii_digit()))).collect::<Option<Vec<_>>>()?;
    let (h, m, s) = match v[..] { [h] if half.is_some() => (h, 0, 0), [h, m] => (h, m, 0), [h, m, s] => (h, m, s), _ => return None };
    // 12 am is midnight and 12 pm is noon
    let h = match half { Some(p) if (1..=12).contains(&h) => h % 12 + p, Some(_) => return None, None => h };
    made("TimeObject", vec![h, m, s], is_time)
}
