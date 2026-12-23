//! Correctly rounded decimal strings.
use crate::expr::enclose;
use crate::{eval_with_budget, with_prec, Arg, Enclosure, Real, Why, DEFAULT_BUDGET};
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// Decimal text in which every digit is certain and the last one is correctly rounded.
#[derive(Clone, Debug, PartialEq)]
pub struct Decimal {
    pub re: String,
    /// The coefficient of i, unless the value is exactly real.
    pub im: Option<String>,
    /// Digits shown: one or two more than asked for when the value is a rounding tie, fewer when
    /// the input does not determine them all. A part that cannot be told apart from zero is shown
    /// as `0e-k`, meaning its size is at most 10^-k.
    pub digits: usize,
}
impl Decimal {
    /// The rounded number as an expression with `Dec` atoms, and 0 for a part shown as `0e-k`. None for exponents beyond 100000,
    /// where only the text is practical.
    pub fn to_expr(&self) -> Option<Expr> {
        let atom = |s: &str| {
            let (m, e) = s.split_once('e').unwrap_or((s, "0"));
            let e = e.parse::<i64>().ok().filter(|e| e.abs() <= 100_000)?;
            let (neg, m) = m.strip_prefix('-').map_or((false, m), |m| (true, m));
            let v = Rat::parse(m)? * Rat::from(10).pow(e);
            Some(if v.is_zero() { Expr::from(0) } else { Expr::dec(if neg { -v } else { v }, self.digits as u32) })
        };
        let re = atom(&self.re)?;
        let Some(im) = &self.im else { return Some(re) };
        let im = Expr::call("Times", vec![atom(im)?, Expr::sym("I")]);
        Some(if re.is_int(0) { im } else { Expr::call("Plus", vec![re, im]) })
    }
}
impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.im {
            None => f.write_str(&self.re),
            Some(i) if self.re == "0" => write!(f, "{i} i"),
            Some(i) => match i.strip_prefix('-') {
                Some(j) => write!(f, "{} - {j} i", self.re),
                None => write!(f, "{} + {i} i", self.re),
            },
        }
    }
}
/// The digits of x rounded to `n` places, if the whole ball rounds the same way.
/// Plain notation for moderate sizes, otherwise like `1.25e-40`.
pub fn format(x: &Real, n: usize) -> Option<String> {
    if x.is_zero() {
        return Some("0".into());
    }
    if n == 0 || x.contains_zero() {
        return None;
    }
    let p = (n as f64 * 3.33) as usize + 96;
    with_prec(p, || {
        let a = x.abs();
        let ten = Real::from(10);
        let lim = ten.powi(n as i64);
        let mut e10 = (x.log2_f64() * std::f64::consts::LOG10_2).floor() as i64;
        for _ in 0..12 {
            // a * 10^k with n digits before the point
            let v = &a * &ten.powi(n as i64 - 1 - e10);
            if !(&v - &lim).is_neg() {
                e10 += 1.max(((v.log2_f64() - lim.log2_f64()) * 0.30103) as i64);
                continue;
            }
            if (&v.mul_i(10) - &lim).is_neg() {
                e10 -= 1.max(((lim.log2_f64() - v.log2_f64()) * 0.30103) as i64 - 1);
                continue;
            }
            let w = &v + &Real::frac(1, 2);
            let (k, r) = (w.mid_floor()?, w.radius());
            // The whole ball must stay inside [k, k + 1).
            let d = &w.mid() - &Real::int(&k);
            if d.abs_low() < r || (&Real::one() - &d).abs_low() <= r {
                return None;
            }
            let (mut s, mut e) = (k.to_string(), e10);
            if k == Int::from(10).pow(n as u64) {
                s.pop();
                e += 1;
            }
            return Some(place(&s, e, x.is_neg()));
        }
        None
    })
}
fn place(s: &str, e: i64, neg: bool) -> String {
    let sign = if neg { "-" } else { "" };
    let n = s.len() as i64;
    let body = if e + 1 == n {
        s.to_string()
    } else if (0..n).contains(&e) {
        format!("{}.{}", &s[..e as usize + 1], &s[e as usize + 1..])
    } else if (-6..0).contains(&e) {
        format!("0.{}{s}", "0".repeat((-e - 1) as usize))
    } else if n == 1 {
        format!("{s}e{e}")
    } else {
        format!("{}.{}e{e}", &s[..1], &s[1..])
    };
    format!("{sign}{body}")
}
fn round_all(digits: usize, get: impl Fn(usize) -> Result<Enclosure, Why>) -> Result<Decimal, Why> {
    let mut last = None;
    for guard in [2, 12, 60] {
        let v = get(digits + guard)?;
        // A part that is tiny next to the other, or a narrow input, may not allow all digits.
        if v.digits < digits + guard || v.small_part {
            return shrink(&v, digits).ok_or(Why::TooWide);
        }
        if let Some(d) = both(&v, digits) {
            return Ok(d);
        }
        last = Some(v);
    }
    // A tie such as 2.5 to one digit: one more digit settles it.
    last.and_then(|v| (digits + 1..digits + 4).find_map(|n| both(&v, n))).ok_or(Why::TooWide)
}
fn both(v: &Enclosure, n: usize) -> Option<Decimal> {
    let im = if v.im.is_zero() { None } else { Some(format(&v.im, n)?) };
    Some(Decimal { re: format(&v.re, n)?, im, digits: n })
}
/// As many digits as the enclosure supports.
fn shrink(v: &Enclosure, digits: usize) -> Option<Decimal> {
    if v.small_part {
        // Show the uncertain part as a bound.
        let part = |x: &Real| match x.contains_zero() {
            true => Some((format!("0e{}", (x.abs_up().log2() * std::f64::consts::LOG10_2).ceil() as i64), digits)),
            false => (1..=digits).rev().find_map(|n| Some((format(x, n)?, n))),
        };
        let ((re, m), (im, n)) = (part(&v.re)?, part(&v.im)?);
        return Some(Decimal { re, im: Some(im), digits: m.min(n) });
    }
    (1..=digits.min(v.digits + 2)).rev().find_map(|n| both(v, n))
}
/// A special function to `digits` correctly rounded significant digits.
pub fn decimal(name: &str, args: &[Arg], digits: usize) -> Result<Decimal, Why> {
    round_all(digits, |n| eval_with_budget(name, args, n, DEFAULT_BUDGET))
}
/// A constant expression to `digits` correctly rounded significant digits.
pub fn decimal_expr(e: &Expr, digits: usize) -> Result<Decimal, Why> {
    round_all(digits, |n| enclose(e, n, DEFAULT_BUDGET))
}
