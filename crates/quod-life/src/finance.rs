//! Loans, savings and interest. Rates are fractions (6% is 3/50). Whole numbers of periods are
//! exact while the fractions stay manageable; otherwise the result is a guaranteed enclosure.
use crate::num::{r, round_to, Num};
use crate::special::reprec;
use quod_num::{Ball, Rat};

type Res<T> = Result<T, String>;

/// (1 + i)^n, exactly when n is whole and the result is of reasonable size.
pub fn growth(i: &Rat, n: &Rat) -> Res<Num> {
    let b = r(1) + i;
    if b <= r(0) {
        return Err("A loss of 100% or more leaves nothing to grow".into());
    }
    if b.is_one() {
        return Ok(Num::exact(b));
    }
    if let Some(k) = n.to_i64() {
        if usize::try_from(k.unsigned_abs()).unwrap_or(usize::MAX).saturating_mul(b.num().bits() + b.den().bits()) < 24_000 {
            return Ok(Num::exact(b.pow(k)));
        }
    }
    Num::real("", &|p| Some(reprec(&Ball::rat(n, p + 64).mul(&Ball::rat(&b, p + 64).ln()?).exp()?, p)))
}
/// How often interest is added.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Compounding {
    /// Times a year
    Times(i64),
    Continuous,
}
impl Compounding {
    pub fn name(self) -> String {
        match self {
            Compounding::Times(1) => "yearly".into(),
            Compounding::Times(2) => "twice a year".into(),
            Compounding::Times(4) => "quarterly".into(),
            Compounding::Times(12) => "monthly".into(),
            Compounding::Times(26) => "every two weeks".into(),
            Compounding::Times(52) => "weekly".into(),
            Compounding::Times(365) => "daily".into(),
            Compounding::Times(n) => format!("{n} times a year"),
            Compounding::Continuous => "continuously".into(),
        }
    }
    /// Growth over a number of years at a nominal yearly rate.
    pub fn over(self, rate: &Rat, years: &Rat) -> Res<Num> {
        match self {
            Compounding::Times(m) => growth(&(rate / r(m)), &(years * r(m))),
            Compounding::Continuous => {
                let k = rate * years;
                if k.is_zero() {
                    return Ok(Num::exact(r(1)));
                }
                Num::real(&format!("E^({k})"), &|p| Ball::rat(&k, p).exp())
            }
        }
    }
}
/// Combines enclosures through exact interval arithmetic for a function increasing in `g`.
fn map(g: &Num, f: impl Fn(&Rat) -> Rat) -> Num {
    if let Some(x) = g.as_rat() {
        return Num::exact(f(x));
    }
    let (a, b) = (f(&g.lo), f(&g.hi));
    Num { lo: a.clone().min(b.clone()), hi: a.max(b), form: String::new() }
}
/// Level payment that repays `principal` in `n` payments at rate `i` per period.
pub fn payment(principal: &Rat, i: &Rat, n: i64) -> Res<Num> {
    if n <= 0 {
        return Err("A loan needs at least one payment".into());
    }
    if i.is_zero() {
        return Ok(Num::exact(principal / r(n)));
    }
    let g = growth(i, &r(n))?;
    // P i g/(g-1), monotone in g
    Ok(map(&g, |g| principal * i * g / (g - r(1))))
}
/// Largest loan a level payment can repay.
pub fn loan_for_payment(pay: &Rat, i: &Rat, n: i64) -> Res<Num> {
    if i.is_zero() {
        return Ok(Num::exact(pay * r(n)));
    }
    Ok(map(&growth(i, &r(n))?, |g| pay * (g - r(1)) / (i * g)))
}
/// Value after `n` periods of a starting amount plus a deposit each period.
pub fn savings(start: &Rat, deposit: &Rat, i: &Rat, n: &Rat, at_beginning: bool) -> Res<Num> {
    if i.is_zero() {
        return Ok(Num::exact(start + deposit * n));
    }
    let k = if at_beginning { r(1) + i } else { r(1) };
    Ok(map(&growth(i, n)?, |g| start * g + deposit * &k * (g - r(1)) / i))
}
/// Deposit per period needed to reach a goal.
pub fn deposit_for_goal(goal: &Rat, start: &Rat, i: &Rat, n: i64) -> Res<Num> {
    if n <= 0 {
        return Err("Saving needs at least one period".into());
    }
    if i.is_zero() {
        return Ok(Num::exact((goal - start) / r(n)));
    }
    // Each end is a separate exact evaluation; the function is monotone in g on g > 1
    Ok(map(&growth(i, &r(n))?, |g| (goal - start * g) * i / (g - r(1))))
}
#[derive(Clone, Debug)]
pub struct Line {
    pub number: i64,
    pub paid: Rat,
    pub interest: Rat,
    pub balance: Rat,
}
/// What a lender actually does: interest and payments in whole cents, and a last payment that
/// clears the balance. None when the payment never clears it within `limit` payments.
pub fn schedule(principal: &Rat, i: &Rat, pay: &Rat, limit: i64) -> Option<Vec<Line>> {
    let mut b = round_to(principal, 2);
    let mut v = vec![];
    while b > r(0) {
        if v.len() as i64 >= limit {
            return None;
        }
        let interest = round_to(&(&b * i), 2);
        let due = &b + &interest;
        // The final planned payment also absorbs what cent rounding left over
        let last = v.len() as i64 + 1 == limit && &due - pay < pay / r(2);
        let paid = if &due <= pay || last { due.clone() } else { pay.clone() };
        if paid <= interest && due > *pay {
            return None;
        }
        b = due - &paid;
        v.push(Line { number: v.len() as i64 + 1, paid, interest, balance: b.clone() });
    }
    Some(v)
}
/// Yearly rate that a nominal rate really amounts to.
pub fn effective(rate: &Rat, c: Compounding) -> Res<Num> {
    Ok(map(&c.over(rate, &r(1))?, |g| g - r(1)))
}
/// x^(1/n) - 1
pub fn yearly_growth(ratio: &Rat, years: &Rat) -> Res<Num> {
    if ratio <= &r(0) || years <= &r(0) {
        return Err("Growth rates need positive values and a positive length of time".into());
    }
    if let Some(n) = years.to_i64().filter(|n| *n < 1000) {
        let (a, b) = (ratio.num().root(n as u64), ratio.den().root(n as u64));
        if &a.pow(n as u64) == ratio.num() && &b.pow(n as u64) == ratio.den() {
            return Ok(Num::exact(Rat::new(a, b) - r(1)));
        }
    }
    let form = format!("({ratio})^({}) - 1", years.recip());
    Num::real(&form, &|p| Some(reprec(&Ball::rat(ratio, p + 64).ln()?.div(&Ball::rat(years, p + 64))?.exp()?, p).sub(&Ball::from_i64(1, p))))
}
/// Years until money grows by `factor` when interest is added once a year.
pub fn years_to_grow(factor: &Rat, rate: &Rat) -> Res<Num> {
    if rate <= &r(0) || factor <= &r(1) {
        return Err("Money only grows to a larger amount at a rate above 0%".into());
    }
    let g = r(1) + rate;
    Num::real(&format!("Log[{factor}]/Log[{g}]"), &|p| Ball::rat(factor, p).ln()?.div(&Ball::rat(&g, p).ln()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::{fixed, fr};
    #[test]
    fn mortgage() {
        // 300000 at 6% over 30 years: 1798.6515754582... (mpmath)
        let p = payment(&r(300_000), &fr(1, 200), 360).unwrap();
        assert!(p.is_exact());
        assert_eq!(fixed(&p.lo, 10), "1798.6515754583");
        assert_eq!(loan_for_payment(&p.lo, &fr(1, 200), 360).unwrap().lo, r(300_000));
        let s = schedule(&r(300_000), &fr(1, 200), &round_to(&p.lo, 2), 360).unwrap();
        assert_eq!(s.len(), 360);
        assert!(s[359].balance.is_zero() && (&s[359].paid - &s[0].paid).abs() < r(5));
        let paid = s.iter().fold(r(0), |a, l| a + &l.paid);
        let interest = s.iter().fold(r(0), |a, l| a + &l.interest);
        assert_eq!(paid - interest, r(300_000));
        assert!(schedule(&r(1000), &fr(1, 10), &r(100), 100_000).is_none());
    }
    #[test]
    fn growing() {
        assert_eq!(fixed(&(r(1000) * Compounding::Times(12).over(&fr(1, 20), &r(10)).unwrap().lo), 6), "1647.009498");
        assert_eq!(Compounding::Continuous.over(&fr(1, 20), &r(10)).unwrap().dec(12), "1.6487212707");
        assert_eq!(effective(&fr(1, 20), Compounding::Times(365)).unwrap().dec(10), "0.05126749647");
        assert_eq!(yearly_growth(&r(2), &r(5)).unwrap().dec(10), "0.148698355");
        assert_eq!(yearly_growth(&r(32), &r(5)).unwrap().lo, r(1));
        assert_eq!(years_to_grow(&r(2), &fr(7, 100)).unwrap().dec(10), "10.24476835");
        assert_eq!(fixed(&savings(&r(0), &r(500), &fr(1, 240), &r(120), false).unwrap().lo, 4), "77641.1397");
        let d = deposit_for_goal(&r(10_000), &r(1000), &fr(1, 300), 36).unwrap();
        assert_eq!(savings(&r(1000), &d.lo, &fr(1, 300), &r(36), false).unwrap().lo, r(10_000));
        assert!(growth(&r(-1), &r(3)).is_err());
    }
}
