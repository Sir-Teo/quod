//! What a cell can hold: an exact number or a rounded one, a text, true or false, a fault, or nothing. A date is a number of
//! days that is shown as a date.
use quod_expr::Expr;
use quod_num::{Int, Rat};

#[derive(Clone, Debug)]
pub enum N {
    Exact(Rat),
    About(f64),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    Plain,
    Date,
    /// A part of a day that is shown as hours and minutes; more than 24 hours stay hours.
    Time,
    Percent,
    Money(char),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    Div,
    Missing,
    Name,
    Value,
    Place,
    Number,
    Circle,
}
#[derive(Clone, Debug)]
pub enum V {
    Empty,
    Num(N, Look),
    Text(String),
    Bool(bool),
    Fault(Fault),
}
/// A fraction with more binary digits than this is rounded, so that a long column stays quick.
const LONG: usize = 512;

impl N {
    pub fn int(n: i64) -> N {
        N::Exact(Rat::from(n))
    }
    pub fn f(&self) -> f64 {
        match self { N::Exact(r) => r.to_f64(), N::About(x) => *x }
    }
    /// A rounded number as the decimal of 15 digits that a sheet shows for it.
    pub fn rat(&self) -> Rat {
        match self {
            N::Exact(r) => r.clone(),
            N::About(x) => {
                let t = format!("{x:.14e}");
                let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
                let (m, e) = (Rat::parse(m).unwrap_or_else(Rat::zero), e.parse::<i64>().unwrap_or(0));
                &m * &Rat::from(10).pow(e)
            }
        }
    }
    fn short(self) -> N {
        match self {
            N::Exact(r) if r.num().bits() > LONG || r.den().bits() > LONG => N::About(r.to_f64()),
            n => n,
        }
    }
    fn both(&self, o: &N, exact: fn(&Rat, &Rat) -> Rat, about: fn(f64, f64) -> f64) -> N {
        match (self, o) { (N::Exact(a), N::Exact(b)) => N::Exact(exact(a, b)).short(), _ => N::About(about(self.f(), o.f())) }
    }
    pub fn add(&self, o: &N) -> N {
        self.both(o, |a, b| a + b, |a, b| a + b)
    }
    pub fn sub(&self, o: &N) -> N {
        self.both(o, |a, b| a - b, |a, b| a - b)
    }
    pub fn mul(&self, o: &N) -> N {
        self.both(o, |a, b| a * b, |a, b| a * b)
    }
    pub fn div(&self, o: &N) -> Option<N> {
        if o.zero() { None } else { Some(self.both(o, |a, b| a / b, |a, b| a / b)) }
    }
    pub fn neg(&self) -> N {
        N::int(0).sub(self)
    }
    pub fn zero(&self) -> bool {
        match self { N::Exact(r) => r.is_zero(), N::About(x) => *x == 0.0 }
    }
    pub fn below(&self) -> bool {
        match self { N::Exact(r) => r.is_neg(), N::About(x) => *x < 0.0 }
    }
    pub fn cmp(&self, o: &N) -> std::cmp::Ordering {
        match (self, o) { (N::Exact(a), N::Exact(b)) => a.cmp(b), _ => self.rat().cmp(&o.rat()) }
    }
    /// The square root, exact where there is one.
    pub fn root(&self) -> Option<N> {
        if self.below() { return None }
        if let N::Exact(r) = self {
            let (a, b) = (r.num().root(2), r.den().root(2));
            if &a * &a == *r.num() && &b * &b == *r.den() { return Some(N::Exact(Rat::new(a, b))) }
        }
        Some(N::About(self.f().sqrt()))
    }
    pub fn pow(&self, e: &N) -> Option<N> {
        if self.zero() { return if e.zero() || e.below() { None } else { Some(N::int(0)) } }
        if let (N::Exact(a), N::Exact(b)) = (self, e) {
            if let Some(k) = b.to_i64().filter(|k| b.is_int() && (k.unsigned_abs() as usize).saturating_mul(a.num().bits().max(a.den().bits())) < 1 << 14) { return Some(N::Exact(a.pow(k)).short()) }
            if *b == Rat::frac(1, 2) { return self.root() }
        }
        Some(self.f().powf(e.f())).filter(|x| x.is_finite()).map(N::About)
    }
}
impl PartialEq for N {
    fn eq(&self, o: &N) -> bool {
        self.cmp(o).is_eq()
    }
}

/// Ten digits at most, as a cell of a usual width shows it.
pub fn short(n: &N) -> String {
    digits(n, 10)
}
/// `k` digits that count, without zeros at the end.
pub fn digits(n: &N, k: i32) -> String {
    let r = n.rat();
    if r.is_int() && r.num().bits() < 53 { return r.num().to_string() }
    let x = r.to_f64();
    if x == 0.0 || !x.is_finite() { return if x == 0.0 { "0".into() } else { "#NUM!".into() } }
    let e = x.abs().log10().floor() as i32;
    if !(-6..k.max(15)).contains(&e) {
        let t = format!("{:.*e}", k as usize - 1, x);
        let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
        return format!("{}E{}{e}", m.trim_end_matches('0').trim_end_matches('.'), if e.starts_with('-') { "" } else { "+" });
    }
    let places = (k - 1 - e).max(0);
    let t = fixed(&r, places as i64);
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
}
/// Half goes away from 0, as in every sheet.
pub fn round(r: &Rat, places: i64) -> Rat {
    let p = Rat::from(10).pow(places);
    let x = &(&r.abs() * &p) + &Rat::frac(1, 2);
    let x = &Rat::from(x.floor()) / &p;
    if r.is_neg() { -&x } else { x }
}
pub fn fixed(r: &Rat, places: i64) -> String {
    let n = (&round(r, places).abs() * &Rat::from(10).pow(places)).floor().to_string();
    let k = places.max(0) as usize;
    let n = format!("{n:0>w$}", w = k + 1);
    let sign = if r.is_neg() && n.contains(|c: char| c != '0') { "-" } else { "" };
    if k == 0 { format!("{sign}{n}") } else { format!("{sign}{}.{}", &n[..n.len() - k], &n[n.len() - k..]) }
}
pub fn thousands(t: &str) -> String {
    let (sign, t) = t.strip_prefix('-').map_or(("", t), |t| ("-", t));
    let (n, rest) = t.split_at(t.find('.').unwrap_or(t.len()));
    let g: String = n.chars().enumerate().flat_map(|(k, c)| (k > 0 && (n.len() - k).is_multiple_of(3)).then_some(',').into_iter().chain([c])).collect();
    format!("{sign}{g}{rest}")
}

// ---------- days ----------
/// Day 25569 is 1 January 1970. Sheets count from 1900 and give that year a 29 February that it never had, so the days before
/// 1 March 1900, number 61, are left out.
pub const FIRST: i64 = 61;
const LAST: i64 = 2_958_465;
pub fn serial(y: i64, m: i64, d: i64) -> i64 {
    let (y, m) = (y + (m - 1).div_euclid(12), (m - 1).rem_euclid(12) + 1);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468 + 25_569
}
pub fn civil(n: i64) -> Option<(i64, i64, i64)> {
    if !(FIRST..=LAST).contains(&n) { return None }
    let z = n - 25_569 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    Some((yoe + era * 400 + i64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1))
}
pub fn month_days(y: i64, m: i64) -> i64 {
    serial(y, m + 1, 1) - serial(y, m, 1)
}
fn day(y: &str, m: &str, d: &str) -> Option<i64> {
    let (y, m, d) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    ((1900..10_000).contains(&y) && (1..=12).contains(&m) && d >= 1 && d <= month_days(y, m)).then(|| serial(y, m, d)).filter(|n| *n >= FIRST)
}

// ---------- as text and from text ----------
impl Fault {
    pub fn sign(self) -> &'static str {
        match self { Fault::Div => "#DIV/0!", Fault::Missing => "#N/A", Fault::Name => "#NAME?", Fault::Value => "#VALUE!", Fault::Place => "#REF!", Fault::Number => "#NUM!", Fault::Circle => "#CIRCLE!" }
    }
}
pub const FAULTS: [Fault; 7] = [Fault::Div, Fault::Missing, Fault::Name, Fault::Value, Fault::Place, Fault::Number, Fault::Circle];
impl V {
    pub fn int(n: i64) -> V {
        V::Num(N::int(n), Look::Plain)
    }
    pub fn n(n: N) -> V {
        V::Num(n, Look::Plain)
    }
    pub fn date(n: i64) -> V {
        V::Num(N::int(n), Look::Date)
    }
    /// As it is joined to other text: all digits, and a date as its number, because that is what it is there.
    pub fn text(&self) -> String {
        match self { V::Empty => String::new(), V::Num(n, _) => digits(n, 15), V::Text(t) => t.clone(), V::Bool(b) => if *b { "TRUE" } else { "FALSE" }.into(), V::Fault(f) => f.sign().into() }
    }
    /// As it stands in its cell.
    pub fn shown(&self) -> String {
        match self {
            V::Num(n, Look::Date) => match n.rat().floor().to_i64().and_then(civil) { Some((y, m, d)) => format!("{y}-{m:02}-{d:02}"), None => short(n) },
            V::Num(n, Look::Time) => clock(n),
            V::Num(n, Look::Percent) => format!("{}%", short(&n.mul(&N::int(100)))),
            V::Num(n, Look::Money(c)) => { let t = thousands(&fixed(&n.rat().abs(), 2)); format!("{}{c}{t}", if n.below() { "-" } else { "" }) }
            V::Num(n, _) => short(n),
            v => v.text(),
        }
    }
    /// As it is written into a file, so that it is read back as the same.
    pub fn typed(&self) -> String {
        match self { V::Num(n, Look::Plain) => digits(n, 15), V::Num(n, Look::Percent) => format!("{}%", digits(&n.mul(&N::int(100)), 15)), V::Num(n, Look::Time) if !(&n.rat() * &Rat::from(86_400)).is_int() => digits(n, 15), v => v.shown() }
    }
    pub fn expr(&self) -> Expr {
        let plain = |n: &N| match n { N::Exact(r) => Expr::rat(r.clone()), N::About(x) => Expr::real(*x) };
        match self {
            V::Empty => Expr::str(""),
            V::Num(n, Look::Date) => match n.rat().floor().to_i64().and_then(civil) { Some((y, m, d)) => Expr::call("DateObject", vec![Expr::list(vec![y.into(), m.into(), d.into()])]), None => plain(n) },
            V::Num(n, Look::Time) => Expr::call("Quantity", vec![plain(&n.mul(&N::int(24))), Expr::str("h")]),
            V::Num(n, Look::Percent) => Expr::call("Quantity", vec![plain(&n.mul(&N::int(100))), Expr::str("%")]),
            V::Num(n, Look::Money(c)) => Expr::call("Quantity", vec![plain(n), Expr::str(match c { '$' => "$", '\u{a3}' => "GBP", _ => "EUR" })]),
            V::Num(n, _) => plain(n),
            V::Text(t) => Expr::str(t.as_str()),
            V::Bool(b) => Expr::bool(*b),
            V::Fault(f) => Expr::str(f.sign()),
        }
    }
    pub fn of(e: &Expr) -> Option<V> {
        let num = |e: &Expr| e.as_rat().map(N::Exact).or_else(|| e.as_real().filter(|x| x.is_finite()).map(N::About));
        Some(match e.head_name() {
            _ if e.is_sym("True") => V::Bool(true),
            _ if e.is_sym("False") => V::Bool(false),
            _ if e.is_sym("Null") => V::Empty,
            _ if e.as_str() == Some("") => V::Empty,
            _ if e.as_str().is_some() => { let t = e.as_str()?; FAULTS.into_iter().find(|f| f.sign() == t).map_or_else(|| V::Text(t.into()), V::Fault) }
            Some("Quantity") => {
                let (n, u) = (num(e.args().first()?)?, e.args().get(1)?.as_str()?);
                match u { "h" => V::Num(n.div(&N::int(24))?, Look::Time), "%" => V::Num(n.div(&N::int(100))?, Look::Percent), "$" => V::Num(n, Look::Money('$')), "EUR" => V::Num(n, Look::Money('\u{20ac}')), "GBP" => V::Num(n, Look::Money('\u{a3}')), _ => return None }
            }
            Some("DateObject") => match e.args().first()?.args_of("List")? { [y, m, d, ..] => { let (y, m, d) = (y.as_i64()?, m.as_i64()?, d.as_i64()?); V::date(Some(serial(y, m, d)).filter(|n| civil(*n) == Some((y, m, d)))?) } _ => return None },
            _ => V::n(num(e)?),
        })
    }
}
/// `1,234.50`, `$5`, `12 %`, `2026-12-25`, `25/12/2026`: what a cell makes of what is typed. A date that could be two days stays
/// a text, and the check of a sheet says so.
pub fn typed(t: &str) -> V {
    let t = t.trim();
    if t.is_empty() { return V::Empty }
    if let Some(t) = t.strip_prefix('\'') { return V::Text(t.into()) }
    if let Some(f) = FAULTS.into_iter().find(|f| f.sign() == t) { return V::Fault(f) }
    match t { "TRUE" | "True" | "true" => return V::Bool(true), "FALSE" | "False" | "false" => return V::Bool(false), _ => {} }
    number(t).or_else(|| dated(t).map(V::date)).unwrap_or_else(|| V::Text(t.into()))
}
pub fn number(t: &str) -> Option<V> {
    let (sign, u) = t.strip_prefix('-').map_or((1, t), |u| (-1, u));
    if let Some(n) = timed(u) { return Some(V::Num(N::Exact(if sign < 0 { -&n } else { n }), Look::Time)) }
    let (look, u) = match u.chars().next()? { c @ ('$' | '\u{20ac}' | '\u{a3}') => (Look::Money(c), u[c.len_utf8()..].trim_start()), _ => match u.strip_suffix('%') { Some(u) => (Look::Percent, u.trim_end()), None => match u.strip_suffix(['\u{20ac}', '\u{a3}']) { Some(w) => (Look::Money(u.chars().last()?), w.trim_end()), None => (Look::Plain, u) } } };
    let n = plain(u)?;
    let n = if sign < 0 { -&n } else { n };
    Some(V::Num(N::Exact(if look == Look::Percent { &n / &Rat::from(100) } else { n }), look))
}
/// `8:30` or `17:05:30` as a part of a day.
fn timed(t: &str) -> Option<Rat> {
    let v: Vec<&str> = t.split(':').collect();
    let n = |t: &str, most: usize| Some(t).filter(|t| (1..=most).contains(&t.len()) && t.bytes().all(|c| c.is_ascii_digit())).and_then(|t| t.parse::<i64>().ok());
    let (h, m, s) = match v[..] { [h, m] => (n(h, 4)?, m, "00"), [h, m, s] => (n(h, 4)?, m, s), _ => return None };
    if m.len() != 2 || s.len() != 2 { return None }
    let (m, s) = (n(m, 2)?, n(s, 2)?);
    if m > 59 || s > 59 { None } else { Some(Rat::frac(3600 * h + 60 * m + s, 86_400)) }
}
/// The nearest second of a part of a day, from its beginning.
pub fn seconds(n: &N) -> Option<i64> {
    round(&(&n.rat() * &Rat::from(86_400)), 0).to_i64()
}
fn clock(n: &N) -> String {
    let Some(s) = seconds(n) else { return short(n) };
    let a = s.unsigned_abs();
    format!("{}{}:{:02}{}", if s < 0 { "-" } else { "" }, a / 3600, a / 60 % 60, if a % 60 == 0 { String::new() } else { format!(":{:02}", a % 60) })
}
fn plain(u: &str) -> Option<Rat> {
    let (u, e) = match u.split_once(['e', 'E']) { Some((u, e)) => (u, e.parse::<i64>().ok().filter(|e| e.abs() < 300)?), None => (u, 0) };
    let (a, b) = u.split_once('.').unwrap_or((u, ""));
    let digits = |t: &str| t.bytes().all(|c| c.is_ascii_digit());
    let a = if a.contains(',') {
        let mut g = a.split(',');
        let first = g.next()?;
        if !(1..4).contains(&first.len()) || !g.all(|x| x.len() == 3) { return None }
        a.replace(',', "")
    } else { a.to_string() };
    if !digits(&a) || !digits(b) || a.is_empty() && b.is_empty() || a.len() + b.len() > 300 { return None }
    let n = Rat::new(Int::parse(&format!("0{a}{b}"))?, Int::from(10).pow(b.len() as u64));
    Some(if e == 0 { n } else { &n * &Rat::from(10).pow(e) })
}
const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
pub fn month(m: i64) -> &'static str {
    MONTHS[(m - 1).rem_euclid(12) as usize]
}
pub fn dated(t: &str) -> Option<i64> {
    let v: Vec<&str> = t.split(['-', '/', '.']).collect();
    if let [a, b, c] = v[..] {
        if a.len() == 4 { return day(a, b, c) }
        if c.len() == 4 {
            // 25/12/2026 can only be one day, 3/4/2026 could be two; with points the day comes first
            return match (day(c, b, a), day(c, a, b)) { (Some(d), None) => Some(d), (None, Some(d)) => Some(d), (Some(x), Some(y)) if x == y || t.contains('.') => Some(x), _ => None };
        }
        return None;
    }
    // 25 December 2026, 25 Dec 2026, December 25, 2026
    let w: Vec<String> = t.split([' ', ',']).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let [a, b, c] = &w[..] else { return None };
    let named = |m: &str| MONTHS.iter().position(|n| m.len() > 2 && n.starts_with(m)).map(|k| (k + 1).to_string());
    if let Some(m) = named(b) { day(c, &m, a) } else { day(c, &named(a)?, b) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn days_and_numbers() {
        // Numbers of days as published for this way of counting: 1 January 1970, 1 January 2000, 29 February 2024
        assert_eq!([serial(1970, 1, 1), serial(2000, 1, 1), serial(2024, 2, 29)], [25569, 36526, 45351]);
        assert!((61..200_000).step_by(37).all(|n| civil(n).is_some_and(|(y, m, d)| serial(y, m, d) == n)));
        assert_eq!(civil(60), None);
        let show = |t: &str| typed(t).shown();
        assert_eq!(["1,234.5", "12%", "$1234.5", "2026-12-25", "25/12/2026", "3/4/2026", "0.1", "1e3", "-$5", "12,34", "007"].map(show), ["1234.5", "12%", "$1,234.50", "2026-12-25", "2026-12-25", "3/4/2026", "0.1", "1000", "-$5.00", "12,34", "7"]);
        assert_eq!([short(&N::Exact(Rat::frac(2, 3))), short(&N::About(0.1 + 0.2)), short(&N::About(1e20)), fixed(&Rat::frac(-1, 1000), 2)], ["0.6666666667", "0.3", "1E+20", "0.00"]);
        assert_eq!(round(&Rat::frac(-5, 2), 0), Rat::from(-3));
        assert_eq!(N::About(0.1 + 0.2).rat(), Rat::frac(3, 10));
    }
}
