//! Numbers as people read them: exact rationals, guaranteed enclosures, and careful rounding.
use quod_num::{Ball, Int, Rat};

pub fn r(n: i64) -> Rat {
    Rat::from(n)
}
pub fn fr(a: i64, b: i64) -> Rat {
    Rat::frac(a, b)
}
pub fn ceil(x: &Rat) -> Int {
    -(-x).floor()
}
/// Rounds to `places` decimals, halves away from zero (the rule taught at school and used on bills).
pub fn round_to(x: &Rat, places: i64) -> Rat {
    let u = r(10).pow(places);
    let v = Rat::from((x.abs() * &u + fr(1, 2)).floor()) / u;
    if x.is_neg() { -v } else { v }
}
/// Digits grouped in threes: 1234567 becomes 1,234,567.
pub fn group(digits: &str) -> String {
    let (sign, d) = digits.strip_prefix('-').map_or(("", digits), |d| ("-", d));
    let (a, b) = d.split_once('.').map_or((d, None), |(a, b)| (a, Some(b)));
    let mut s = String::from(sign);
    for (i, c) in a.chars().enumerate() {
        if i > 0 && (a.len() - i) % 3 == 0 {
            s.push(',');
        }
        s.push(c);
    }
    if let Some(b) = b {
        s.push('.');
        s += b;
    }
    s
}
/// Exactly `places` decimals.
pub fn fixed(x: &Rat, places: usize) -> String {
    let v = round_to(x, places as i64) * r(10).pow(places as i64);
    let d = format!("{:0>w$}", v.num().abs().to_string(), w = places + 1);
    let (a, b) = d.split_at(d.len() - places);
    format!("{}{a}{}{b}", if v.is_neg() { "-" } else { "" }, if places > 0 { "." } else { "" })
}
/// The power of ten of the leading digit. `x` must not be zero.
fn exponent(x: &Rat) -> i64 {
    let v = x.abs();
    let mut e = ((v.num().bits() as f64 - v.den().bits() as f64) * std::f64::consts::LOG10_2).floor() as i64 - 1;
    while v >= r(10).pow(e + 1) {
        e += 1;
    }
    e
}
/// Rounds to `d` significant digits; very large and very small values use a power of ten.
pub fn sig(x: &Rat, d: usize) -> String {
    if x.is_zero() {
        return "0".into();
    }
    let v = round_to(x, d as i64 - 1 - exponent(x));
    let e = exponent(&v);
    let trim = |s: String| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if (-6..16).contains(&e) {
        trim(fixed(&v, (d as i64 - 1 - e).max(0) as usize))
    } else {
        format!("{} × 10^{e}", trim(fixed(&(v / r(10).pow(e)), d - 1)))
    }
}
/// The whole decimal expansion, when it ends within `max` places.
pub fn terminating(x: &Rat, max: usize) -> Option<String> {
    (0..=max).find(|&k| (x * r(10).pow(k as i64)).is_int()).map(|k| fixed(x, k))
}
/// A plain reading of an exact number: the full decimal when it is short, otherwise a fraction.
pub fn show(x: &Rat) -> String {
    terminating(x, 8).unwrap_or_else(|| x.to_string())
}
/// Steps and tables: the full decimal when short, otherwise rounded and marked with ≈.
pub fn near(x: &Rat) -> String {
    terminating(x, 6).unwrap_or_else(|| format!("≈ {}", sig(x, 7)))
}
/// `= 1.5` or `≈ 0.3333333`, for the end of a line of working.
pub fn eq(x: &Rat) -> String {
    terminating(x, 6).map_or_else(|| format!("≈ {}", sig(x, 7)), |t| format!("= {t}"))
}
pub fn pct(x: &Rat) -> String {
    let v = x * r(100);
    // 99.99999999% must not turn into 100%
    if v < r(100) && round_to(&v, 4) == r(100) {
        return match (5..60).find(|&p| round_to(&v, p) != r(100)) { Some(p) => format!("{}%", fixed(&v, p as usize)), None => "just under 100%".into() };
    }
    format!("{}%", terminating(&v, 4).unwrap_or_else(|| if v.abs() >= fr(1, 100) { fixed(&v, 4) } else { sig(&v, 4) }))
}
pub fn money(x: &Rat, cur: Option<char>) -> String {
    let places = if cur == Some('¥') { 0 } else { 2 };
    let s = group(&fixed(x, places));
    let c = cur.map(String::from).unwrap_or_default();
    match s.strip_prefix('-') {
        Some(t) => format!("-{c}{t}"),
        None => format!("{c}{s}"),
    }
}
pub fn plural(n: &Rat, unit: &str) -> String {
    format!("{} {unit}{}", group(&show(n)), if n.is_one() { "" } else { "s" })
}
pub fn count(n: i64, unit: &str) -> String {
    plural(&r(n), unit)
}
/// `a, b and c`
pub fn join(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [a] => a.clone(),
        [a @ .., z] => format!("{} and {z}", a.join(", ")),
    }
}

/// A real number: exact when `lo == hi`, otherwise certainly inside `[lo, hi]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Num {
    pub lo: Rat,
    pub hi: Rat,
    /// Closed form in Wolfram-style notation, such as `9/2*E^(-3)`; empty when there is none.
    pub form: String,
}
/// Guaranteed significant digits aimed for by [`Num::real`].
const DIGITS: i64 = 18;
impl Num {
    pub fn exact(x: Rat) -> Num {
        Num { form: x.to_string(), lo: x.clone(), hi: x }
    }
    pub fn is_exact(&self) -> bool {
        self.lo == self.hi
    }
    pub fn as_rat(&self) -> Option<&Rat> {
        self.is_exact().then_some(&self.lo)
    }
    pub fn from_ball(form: &str, b: &Ball) -> Num {
        let d = Int::ONE.shl(b.p);
        Num { lo: Rat::new(b.lo(), d.clone()), hi: Rat::new(b.hi(), d), form: form.into() }
    }
    /// Raises the working precision until the enclosure is tight relative to the value.
    /// `f` returns None when the work would exceed its budget.
    pub fn real(form: &str, f: &dyn Fn(usize) -> Option<Ball>) -> Result<Num, String> {
        let mut p = 160;
        let mut last = None;
        while p <= 5120 {
            let Some(b) = f(p) else { break };
            if !b.contains_zero() && &b.rad * &Int::from(10).pow(DIGITS as u64) < b.mid.abs() {
                return Ok(Num::from_ball(form, &b));
            }
            // Below 10^-350 a bound says enough
            let tiny = p >= 1280 && b.contains_zero();
            last = Some(b);
            if tiny {
                break;
            }
            p *= 2;
        }
        last.map(|b| Num::from_ball(form, &b)).ok_or_else(|| "These numbers are too extreme for me to compute with guaranteed digits, so I would rather not guess".into())
    }
    pub fn ball(&self, p: usize) -> Ball {
        Ball::interval(&self.lo, &self.hi, p)
    }
    pub fn mid(&self) -> Rat {
        (&self.lo + &self.hi) * fr(1, 2)
    }
    /// Up to `d` significant digits, all of them right: both ends of the enclosure round to this.
    pub fn dec(&self, d: usize) -> String {
        if self.is_exact() {
            return sig(&self.lo, d);
        }
        if self.lo.is_neg() != self.hi.is_neg() {
            let e = self.lo.abs().max(self.hi.abs());
            return format!("0 (to within {})", sig(&e, 1));
        }
        (1..=d).rev().map(|k| (sig(&self.lo, k), sig(&self.hi, k))).find(|(a, b)| a == b).map_or_else(|| format!("between {} and {}", sig(&self.lo, 3), sig(&self.hi, 3)), |p| p.0)
    }
    /// A probability in words: never shows 0 or 1 for something merely close to it.
    pub fn prob(&self, d: usize) -> String {
        if !self.is_exact() || !self.lo.is_one() {
            let c = Num { lo: r(1) - &self.hi, hi: r(1) - &self.lo, form: String::new() };
            if self.lo > fr(999_999, 1_000_000) && self.dec(d) == "1" {
                return if c.lo > r(0) { format!("1 - {}", c.dec(3)) } else { format!("within {} of 1", sig(&c.hi, 1)) };
            }
        }
        self.dec(d)
    }
    pub fn scale(&self, k: &Rat, form: &str) -> Num {
        let (a, b) = (&self.lo * k, &self.hi * k);
        Num { lo: a.clone().min(b.clone()), hi: a.max(b), form: form.into() }
    }
    pub fn minus(&self, o: &Num) -> Num {
        if let (Some(a), Some(b)) = (self.as_rat(), o.as_rat()) {
            return Num::exact(a - b);
        }
        Num { lo: &self.lo - &o.hi, hi: &self.hi - &o.lo, form: String::new() }
    }
    pub fn one_minus(&self, form: &str) -> Num {
        Num { lo: r(1) - &self.hi, hi: r(1) - &self.lo, form: form.into() }
    }
}
/// The square root of a non-negative rational, exact when it is rational, with its largest square pulled out:
/// `Sqrt[5/2]` is written `Sqrt[10]/2`.
pub fn sqrt(x: &Rat) -> Num {
    let (n, d) = (x.num(), x.den());
    let (a, b) = (n.root(2), d.root(2));
    if &(&a * &a) == n && &(&b * &b) == d {
        return Num::exact(Rat::new(a, b));
    }
    // sqrt(n/d) = sqrt(n d)/d; pull out squares of small primes only, which is always correct.
    let (mut m, mut out) = (n * d, Int::ONE);
    let mut k = 2i64;
    while k < 2000 && m.bits() > 1 {
        let k2 = Int::from(k * k);
        loop {
            let (q, rem) = m.divrem(&k2);
            if !rem.is_zero() {
                break;
            }
            m = q;
            out = out * Int::from(k);
        }
        k += 1;
    }
    let s = m.root(2);
    let c = if &s * &s == m { m = Int::ONE; Rat::new(out * s, d.clone()) } else { Rat::new(out, d.clone()) };
    let mut form = format!("Sqrt[{m}]");
    if !c.num().is_one() {
        form = format!("{}*{form}", c.num());
    }
    if !c.is_int() {
        form = format!("{form}/{}", c.den());
    }
    Num::real(&form, &|p| Ball::rat(x, p).sqrt()).expect("square roots are cheap")
}
/// `Sqrt[10]/2` as a person writes it: `√10/2`.
pub fn pretty(form: &str) -> String {
    let mut s = String::new();
    let mut rest = form;
    while let Some(k) = rest.find("Sqrt[") {
        s += &rest[..k];
        let (inner, tail) = rest[k + 5..].split_once(']').unwrap_or((&rest[k + 5..], ""));
        s += &if inner.bytes().all(|c| c.is_ascii_digit()) { format!("√{inner}") } else { format!("√({inner})") };
        rest = tail;
    }
    s += rest;
    s.replace("E^", "e^").replace('*', "·").replace("Pi", "π")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn writing() {
        assert_eq!(group("1234567.125"), "1,234,567.125");
        assert_eq!(group("-999"), "-999");
        assert_eq!(fixed(&fr(-1, 200), 2), "-0.01");
        assert_eq!(fixed(&fr(1, 300), 2), "0.00");
        assert_eq!(fixed(&fr(-1, 300), 2), "0.00");
        assert_eq!(money(&fr(-123456, 100), Some('$')), "-$1,234.56");
        assert_eq!(sig(&fr(2, 3), 5), "0.66667");
        assert_eq!(sig(&fr(99999, 100), 3), "1000");
        assert_eq!(sig(&fr(1, 30_000_000), 3), "3.33 × 10^-8");
        assert_eq!(sig(&r(123456), 3), "123000");
        assert_eq!(pct(&fr(1, 3)), "33.3333%");
        assert_eq!(terminating(&fr(1, 8), 4).unwrap(), "0.125");
        assert!(terminating(&fr(1, 3), 9).is_none());
    }
    #[test]
    fn roots() {
        assert_eq!(sqrt(&fr(9, 4)).as_rat(), Some(&fr(3, 2)));
        assert_eq!(sqrt(&fr(5, 2)).form, "Sqrt[10]/2");
        assert_eq!(sqrt(&r(8)).form, "2*Sqrt[2]");
        assert_eq!(pretty("3*Sqrt[10]/2"), "3·√10/2");
        assert_eq!(sqrt(&r(2)).dec(12), "1.41421356237");
        assert_eq!(ceil(&fr(-5, 2)), Int::from(-2));
    }
}
