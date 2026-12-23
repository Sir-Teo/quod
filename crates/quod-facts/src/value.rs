//! Numbers with a range, as exact fractions. Nothing here uses floating point.

use quod_num::{Int, Rat};

/// A number and the range it is quoted with. What the range means is said next to it
/// in every answer: it can be a published uncertainty, the rounding of the printed
/// figure, or the spread between sources.
#[derive(Clone, Debug, PartialEq)]
pub struct Value {
    /// the figure to show
    pub mid: Rat,
    pub lo: Rat,
    pub hi: Rat,
    /// "" for a pure number; otherwise like "kg", "m^3/(kg*s^2)", "US$", "people"
    pub unit: String,
}

/// How a printed figure states its uncertainty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// nothing stated
    Plain,
    /// 1.23(4) or 1.23+-0.04
    PlusMinus,
    /// 1.234... : exact, digits cut off
    Cut,
    /// [1.2,1.3]
    Interval,
}

pub(crate) fn pow10(e: i32) -> Rat {
    let p = Int::from(10i64).pow(e.unsigned_abs() as u64);
    if e >= 0 { Rat::from(p) } else { Rat::new(Int::from(1i64), p) }
}

/// "-12.50e3" to (value, one unit of its last digit)
pub(crate) fn decimal(s: &str) -> Option<(Rat, Rat)> {
    let (m, e) = match s.split_once('e') {
        Some((m, e)) => (m, e.parse::<i32>().ok()?),
        None => (s, 0),
    };
    let digits = m.trim_start_matches('-');
    if e.abs() > 400 || digits.is_empty() || digits.len() > 60 || !digits.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let places = m.split_once('.').map_or(0, |(_, f)| f.len() as i32);
    Some((&Rat::parse(m)? * &pow10(e), pow10(e - places)))
}

impl Value {
    pub fn exact(v: Rat, unit: &str) -> Value {
        Value { mid: v.clone(), lo: v.clone(), hi: v, unit: unit.into() }
    }

    /// Reads a printed figure. A plain figure gets half a unit of its last digit as its range.
    pub(crate) fn printed(s: &str, unit: &str) -> Option<(Value, Form)> {
        let new = |mid: Rat, lo: Rat, hi: Rat| Value { mid, lo, hi, unit: unit.into() };
        if let Some(i) = s.strip_prefix('[') {
            let (a, b) = i.strip_suffix(']')?.split_once(',')?;
            let (a, b) = (decimal(a)?.0, decimal(b)?.0);
            return Some((new(&(&a + &b) / &Rat::from(2), a, b), Form::Interval));
        }
        let (m, e) = s.split_once('e').unwrap_or((s, "0"));
        let e10 = pow10(e.parse().ok().filter(|e: &i32| e.abs() <= 400)?);
        let around = |v: Rat, u: Rat, f| {
            let (v, u) = (&v * &e10, &u * &e10);
            Some((new(v.clone(), &v - &u, &v + &u), f))
        };
        if let Some((v, u)) = m.split_once("+-") {
            return around(decimal(v)?.0, decimal(u)?.0, Form::PlusMinus);
        }
        if let Some((v, u)) = m.split_once('(') {
            let (v, ulp) = decimal(v)?;
            let u = &Rat::parse(u.strip_suffix(')')?)? * &ulp;
            return around(v, u, Form::PlusMinus);
        }
        if let Some(v) = m.strip_suffix("...") {
            let (v, ulp) = decimal(v)?;
            let (a, b) = (&v * &e10, &(if v.is_neg() { &v - &ulp } else { &v + &ulp }) * &e10);
            return Some((if v.is_neg() { new(a.clone(), b, a) } else { new(a.clone(), a, b) }, Form::Cut));
        }
        let (v, ulp) = decimal(m)?;
        around(v, &ulp / &Rat::from(2), Form::Plain)
    }

    pub(crate) fn is_exact(&self) -> bool {
        self.lo == self.hi
    }

    pub(crate) fn overlaps(&self, o: &Value) -> bool {
        self.lo <= o.hi && o.lo <= self.hi
    }

    pub(crate) fn scale(&self, k: &Rat, unit: &str) -> Value {
        let (a, b) = (&self.lo * k, &self.hi * k);
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        Value { mid: &self.mid * k, lo, hi, unit: unit.into() }
    }

    pub(crate) fn add(&self, o: &Value) -> Value {
        Value { mid: &self.mid + &o.mid, lo: &self.lo + &o.lo, hi: &self.hi + &o.hi, unit: self.unit.clone() }
    }

    pub(crate) fn mul(&self, o: &Value, unit: &str) -> Value {
        let c = [&self.lo * &o.lo, &self.lo * &o.hi, &self.hi * &o.lo, &self.hi * &o.hi];
        Value { mid: &self.mid * &o.mid, lo: c.iter().min().unwrap().clone(), hi: c.iter().max().unwrap().clone(), unit: unit.into() }
    }

    /// None when the divisor's range touches zero.
    pub(crate) fn div(&self, o: &Value, unit: &str) -> Option<Value> {
        if !(o.lo > Rat::zero() || o.hi < Rat::zero()) {
            return None;
        }
        let inv = Value { mid: o.mid.recip(), lo: o.hi.recip(), hi: o.lo.recip(), unit: String::new() };
        Some(self.mul(&inv, unit))
    }

    /// Smallest range holding both.
    pub(crate) fn hull(&self, o: &Value) -> Value {
        Value { mid: self.mid.clone(), lo: self.lo.clone().min(o.lo.clone()), hi: self.hi.clone().max(o.hi.clone()), unit: self.unit.clone() }
    }

    /// Digits after the point so that the last one is about as big as the range.
    pub(crate) fn places(&self) -> i32 {
        let w = &self.hi - &self.lo;
        if w.is_zero() { 12 } else { -magnitude(&w) }
    }

    /// The figure, rounded to what the range supports, with its unit.
    pub fn show(&self) -> String {
        let m = if self.is_exact() { plain(&self.mid, 12) } else { number(&self.mid, sig_for(&self.mid, self.places())) };
        with_unit(&m, &self.unit)
    }

    /// "lo to hi unit". The low end is rounded down and the high end up, so the printed
    /// range always holds the real one.
    pub fn show_range(&self) -> String {
        if self.is_exact() {
            return "exact".into();
        }
        let q = pow10(self.places() + 2);
        let whole = |x: Rat| &x / &q;
        let lo = whole(Rat::from((&self.lo * &q).floor()));
        let hi = whole(Rat::from(-(-&(&self.hi * &q)).floor()));
        let show = |x: &Rat| number(x, sig_for(x, self.places() + 2));
        with_unit(&format!("{} to {}", show(&lo), show(&hi)), &self.unit)
    }
}

pub(crate) fn with_unit(n: &str, unit: &str) -> String {
    match unit {
        "" => n.into(),
        "%" => format!("{n}%"),
        u => format!("{n} {u}"),
    }
}

fn sig_for(mid: &Rat, places: i32) -> usize {
    if mid.is_zero() { 2 } else { (magnitude(mid) + places + 1).clamp(1, 40) as usize }
}

/// floor(log10 |x|), exactly
pub(crate) fn magnitude(x: &Rat) -> i32 {
    if x.is_zero() {
        return 0;
    }
    let x = x.abs();
    let digits = |i: &Int| i.to_string().len() as i32;
    let mut e = digits(x.num()) - digits(x.den());
    while pow10(e) > x {
        e -= 1;
    }
    while pow10(e + 1) <= x {
        e += 1;
    }
    e
}

/// Rounds half away from zero to a whole number.
fn round(x: &Rat) -> Int {
    let h = &x.abs() + &Rat::frac(1, 2);
    let r = h.floor();
    if x.is_neg() { -r } else { r }
}

fn group(s: &str) -> String {
    let (neg, s) = s.strip_prefix('-').map_or(("", s), |r| ("-", r));
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 && s.len() > 4 {
            out.push(',');
        }
        out.push(c);
    }
    format!("{neg}{out}")
}

/// Fixed number of decimals, thousands separated.
pub(crate) fn fixed(x: &Rat, places: i32) -> String {
    let p = places.max(0);
    let n = round(&(x * &pow10(places)));
    let n = if places < 0 { &n * &Int::from(10i64).pow(-places as u64) } else { n };
    let s = n.abs().to_string();
    let s = format!("{:0>w$}", s, w = p as usize + 1);
    let (i, f) = s.split_at(s.len() - p as usize);
    let sign = if n.is_neg() { "-" } else { "" };
    if f.is_empty() { format!("{sign}{}", group(i)) } else { format!("{sign}{}.{f}", group(i)) }
}

/// Rounded to `sig` significant digits; powers of ten outside 10^-4 .. 10^15.
pub(crate) fn number(x: &Rat, sig: usize) -> String {
    if x.is_zero() {
        return "0".into();
    }
    let mut e = magnitude(x);
    // 9.996 to three digits is 10.0
    let r = Rat::from(round(&(x * &pow10(sig as i32 - 1 - e))));
    if magnitude(&r) >= sig as i32 {
        e += 1;
    }
    if (-4..15).contains(&e) {
        return fixed(x, sig as i32 - 1 - e);
    }
    format!("{} × 10^{e}", fixed(&(x * &pow10(-e)), sig as i32 - 1))
}

/// Up to `sig` significant digits, without padding zeros.
pub(crate) fn plain(x: &Rat, sig: usize) -> String {
    let s = if x.is_int() && magnitude(x) < 15 { fixed(x, 0) } else { number(x, sig) };
    let (m, e) = s.split_once(" × ").map_or((s.as_str(), None), |(a, b)| (a, Some(b)));
    let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m };
    e.map_or(m.to_string(), |e| format!("{m} × {e}"))
}

/// Million, billion, trillion for sizes people read aloud.
pub(crate) fn words(x: &Rat) -> Option<String> {
    let e = magnitude(x);
    let (w, k) = match e {
        6..=8 => ("million", 6),
        9..=11 => ("billion", 9),
        12..=14 => ("trillion", 12),
        _ => return None,
    };
    Some(format!("{} {w}", plain(&(x * &pow10(-k)), 4)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_printed_figures() {
        let v = |s: &str| Value::printed(s, "").unwrap().0;
        assert_eq!(v("6.67430(15)e-11").lo, decimal("6.67415e-11").unwrap().0);
        assert_eq!(v("6.67430(15)e-11").hi, decimal("6.67445e-11").unwrap().0);
        assert_eq!(v("4.13566...e-15").hi, decimal("4.13567e-15").unwrap().0);
        assert_eq!(v("7.874").lo, decimal("7.8735").unwrap().0);
        assert_eq!(v("5.97217+-0.00028e24").hi, decimal("5.97245e24").unwrap().0);
        assert_eq!(v("[1.00784,1.00811]").hi, decimal("1.00811").unwrap().0);
        for bad in ["", "abc", "1.2(", "[1,2", "1e9999", "1.2.3", "--2", "(3)", "1(x)"] {
            assert!(Value::printed(bad, "").is_none(), "{bad}");
        }
    }

    #[test]
    fn writes_numbers() {
        let r = |s: &str| decimal(s).unwrap().0;
        assert_eq!(number(&r("9.996"), 3), "10.0");
        assert_eq!(number(&r("6.6743e-11"), 5), "6.6743 × 10^-11");
        assert_eq!(number(&r("9.99996e20"), 3), "1.00 × 10^21");
        assert_eq!(fixed(&r("-1234567.891"), 1), "-1,234,567.9");
        assert_eq!(fixed(&r("0.05"), 1), "0.1");
        assert_eq!(fixed(&r("1234567"), -3), "1,235,000");
        assert_eq!(plain(&r("2.50"), 6), "2.5");
        assert_eq!(plain(&r("1500"), 6), "1500");
        assert_eq!(words(&r("3.1621e12")).unwrap(), "3.162 trillion");
        assert_eq!(magnitude(&r("1000")), 3);
        assert_eq!(magnitude(&r("0.000999")), -4);
    }

    #[test]
    fn division_refuses_a_range_around_zero() {
        let z = Value { mid: Rat::from(0), lo: Rat::from(-1), hi: Rat::from(1), unit: String::new() };
        assert!(Value::exact(Rat::from(1), "").div(&z, "").is_none());
    }
}
