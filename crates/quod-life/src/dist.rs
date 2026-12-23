//! Probability distributions. Rational answers are exact; everything else is a guaranteed
//! enclosure built from [`crate::special`]. Test statistics enter squared, so a t or z computed
//! from data stays an exact rational all the way to the p-value.
use crate::num::{fr, r, sqrt, Num};
use crate::special::*;
use quod_num::{Ball, Int, Rat};

type Res<T> = Result<T, String>;

#[derive(Clone, Debug, PartialEq)]
pub enum Dist {
    /// Stored by variance, which is rational more often than the standard deviation
    Normal { mean: Rat, var: Rat },
    Binomial { n: i64, p: Rat },
    Poisson { rate: Rat },
    /// Number of trials up to and including the first success: 1, 2, 3, ...
    Geometric { p: Rat },
    /// Successes among `draws` items taken without replacement from `total`, of which `good` count
    Hypergeometric { total: i64, good: i64, draws: i64 },
    Uniform { a: Rat, b: Rat },
    /// Whole numbers from a to b, equally likely
    DiscreteUniform { a: i64, b: i64 },
    Exponential { rate: Rat },
    StudentT { df: Rat },
    ChiSquare { df: Rat },
    F { d1: Rat, d2: Rat },
}
use Dist::*;

/// One end of a range: the value, and whether it is included.
pub type End = Option<(Rat, bool)>;

pub fn choose(n: i64, k: i64) -> Int {
    if k < 0 || k > n {
        return Int::ZERO;
    }
    let k = k.min(n - k);
    (1..=k).fold(Int::ONE, |c, i| c * Int::from(n - k + i) / Int::from(i))
}
fn too_big() -> String {
    "These numbers are too large for me to work out within my budget, so I would rather not guess".into()
}
fn half(b: &Ball) -> Ball {
    Ball { mid: b.mid.shr(1), rad: b.rad.shr(1) + Int::from(1), p: b.p }
}
fn one(p: usize) -> Ball {
    Ball::from_i64(1, p)
}
/// Φ((x - mean)/sd), given z² and the sign of z. Past 42 deviations only a bound is used.
fn phi(z2: &Rat, neg: bool, p: usize) -> Option<Ball> {
    let q = if z2 > &r(1764) { Ball { mid: Int::ZERO, rad: Int::ONE.shl(p.saturating_sub(1270)), p } } else { normal_tail(z2, p)? };
    Some(if neg { q } else { one(p).sub(&q) })
}
/// P(|T| > t) from t².
pub fn t_two_tail(t2: &Rat, df: &Rat, p: usize) -> Option<Ball> {
    Some(beta_inc(&(df / r(2)), &fr(1, 2), &(df / (df + t2)), p)?.0)
}
/// P(|Z| > z) from z².
pub fn z_two_tail(z2: &Rat, p: usize) -> Option<Ball> {
    let q = phi(z2, true, p)?;
    Some(q.add(&q))
}
fn clamp(mut v: Num) -> Num {
    v.lo = v.lo.max(r(0));
    v.hi = v.hi.min(r(1));
    v
}
fn prob(form: &str, f: &dyn Fn(usize) -> Option<Ball>) -> Res<Num> {
    Num::real(form, f).map(clamp)
}
/// Probability of `a..=b` successes in n independent trials.
fn binomial_range(n: i64, p: &Rat, a: i64, b: i64) -> Res<Num> {
    let (a, b) = (a.max(0), b.min(n));
    if a > b {
        return Ok(Num::exact(r(0)));
    }
    if a == 0 && b == n {
        return Ok(Num::exact(r(1)));
    }
    if p.is_zero() || p.is_one() {
        let k = if p.is_zero() { 0 } else { n };
        return Ok(Num::exact(r((a <= k && k <= b) as i64)));
    }
    if n <= 3000 && n as usize * p.den().bits() <= 24_000 {
        // Add whichever side has fewer terms, as whole numbers over den^n
        let inside = b - a < n / 2;
        let (s, d) = (p.num().clone(), p.den().clone());
        let f = &d - &s;
        let sum = |a: i64, b: i64| {
            if a > b {
                return Int::ZERO;
            }
            // Horner form keeps the powers small: sum of C(n,k) s^k f^(n-k)
            let mut c = choose(n, a);
            let mut spow = Int::ONE;
            let mut terms = vec![];
            for k in a..=b {
                terms.push(&c * &spow);
                spow = &spow * &s;
                c = c * Int::from(n - k) / Int::from(k + 1);
            }
            let mut acc = Int::ZERO;
            for t in terms {
                acc = acc * &f + t;
            }
            acc * s.pow(a as u64) * f.pow((n - b) as u64)
        };
        let v = if inside { Rat::new(sum(a, b), d.pow(n as u64)) } else { r(1) - Rat::new(sum(0, a - 1) + sum(b + 1, n), d.pow(n as u64)) };
        return Ok(Num::exact(v));
    }
    let q = r(1) - p;
    if a == b {
        let k = a;
        return prob("", &|w| {
            let w2 = w + 64;
            let g = |x: i64| lngamma(&r(x + 1), w2);
            let l = g(n)?.sub(&g(k)?).sub(&g(n - k)?);
            let l = l.add(&Ball::from_i64(k, w2).mul(&Ball::rat(p, w2).ln()?)).add(&Ball::from_i64(n - k, w2).mul(&Ball::rat(&q, w2).ln()?));
            Some(reprec(&l.exp()?, w))
        });
    }
    // P(X >= k) = I_p(k, n-k+1)
    let at_least = |k: i64, w: usize| if k <= 0 { Some(one(w)) } else if k > n { Some(Ball::from_i64(0, w)) } else { Some(beta_inc(&r(k), &r(n - k + 1), p, w)?.0) };
    prob("", &|w| Some(at_least(a, w)?.sub(&at_least(b + 1, w)?)))
}
fn poisson_range(l: &Rat, a: i64, b: Option<i64>) -> Res<Num> {
    let a = a.max(0);
    if b.is_some_and(|b| b < a) {
        return Ok(Num::exact(r(0)));
    }
    if b.is_none() && a == 0 {
        return Ok(Num::exact(r(1)));
    }
    let e = |c: &Rat| if c.is_one() { format!("E^(-{l})") } else { format!("{c}*E^(-{l})") };
    let small = l.num().bits() + l.den().bits() < 64;
    let sum = |a: i64, b: i64| {
        let mut t = l.pow(a) / Rat::from(Int::factorial(a as u64));
        let mut s = r(0);
        for k in a..=b {
            s = s + &t;
            t = t * l / r(k + 1);
        }
        s
    };
    if let Some(b) = b.filter(|&b| small && b <= 60) {
        let c = sum(a, b);
        return prob(&e(&c), &|p| Some(Ball::rat(&c, p).mul(&Ball::rat(&-l, p).exp()?)));
    }
    if b.is_none() && small && a <= 60 {
        let c = sum(0, a - 1);
        return prob(&format!("1 - {}", e(&c)), &|p| Some(one(p).sub(&Ball::rat(&c, p).mul(&Ball::rat(&-l, p).exp()?))));
    }
    if b == Some(a) {
        return prob("", &|p| {
            let w = p + 64;
            Some(reprec(&r_ball(a, w).mul(&Ball::rat(l, w).ln()?).sub(&Ball::rat(l, w)).sub(&lngamma(&r(a + 1), w)?).exp()?, p))
        });
    }
    // P(X >= k) = P(k, l)
    let at_least = |k: i64, p: usize| if k <= 0 { Some(one(p)) } else { Some(gamma_pq(&r(k), l, p)?.0) };
    prob("", &|p| match b {
        None => at_least(a, p),
        Some(b) => Some(at_least(a, p)?.sub(&at_least(b + 1, p)?)),
    })
}
fn r_ball(n: i64, p: usize) -> Ball {
    Ball::from_i64(n, p)
}
/// The whole numbers inside a range.
fn whole(lo: &End, hi: &End) -> Res<(i64, Option<i64>)> {
    let big = |v: Int| v.to_i64().filter(|v| v.abs() < 1 << 50).ok_or_else(too_big);
    let a = match lo {
        None => -(1 << 50),
        Some((x, true)) => big(crate::num::ceil(x))?,
        Some((x, false)) => big(x.floor())? + 1,
    };
    let b = match hi {
        None => None,
        Some((x, true)) => Some(big(x.floor())?),
        Some((x, false)) => Some(big(crate::num::ceil(x))? - 1),
    };
    Ok((a, b))
}
impl Dist {
    /// Explains, in one sentence, a parameter that cannot be right.
    pub fn check(&self) -> Res<()> {
        let e = |s: &str| Err(s.to_string());
        let bad_p = |p: &Rat| p.is_neg() || p > &r(1);
        match self {
            Normal { var, .. } if var <= &r(0) => e("A standard deviation must be greater than 0"),
            Binomial { n, .. } if *n < 0 => e("The number of trials cannot be negative"),
            Binomial { p, .. } | Geometric { p } if bad_p(p) => e("A probability must lie between 0 and 1"),
            Geometric { p } if p.is_zero() => e("With a success probability of 0 the first success never comes"),
            Poisson { rate } | Exponential { rate } if rate <= &r(0) => e("The average rate must be greater than 0"),
            Hypergeometric { total, good, draws } if *good < 0 || *draws < 0 || good > total || draws > total => e("There must be at least as many items as successes and as draws"),
            Uniform { a, b } if a >= b => e("The lower end of a uniform distribution must be below the upper end"),
            DiscreteUniform { a, b } if a > b => e("The lower end of a uniform distribution must not be above the upper end"),
            StudentT { df } | ChiSquare { df } if df <= &r(0) => e("Degrees of freedom must be greater than 0"),
            F { d1, d2 } if d1 <= &r(0) || d2 <= &r(0) => e("Degrees of freedom must be greater than 0"),
            _ => Ok(()),
        }
    }
    pub fn is_discrete(&self) -> bool {
        matches!(self, Binomial { .. } | Poisson { .. } | Geometric { .. } | Hypergeometric { .. } | DiscreteUniform { .. })
    }
    pub fn name(&self) -> String {
        use crate::num::{count, show};
        match self {
            Normal { mean, var } if mean.is_zero() && var.is_one() => "the standard normal distribution".into(),
            Normal { mean, var } => format!("a normal distribution with mean {} and standard deviation {}", show(mean), crate::num::pretty(&sqrt(var).form)),
            Binomial { n, p } => format!("a binomial distribution with {} and success probability {}", count(*n, "trial"), show(p)),
            Poisson { rate } => format!("a Poisson distribution with mean {}", show(rate)),
            Geometric { p } => format!("a geometric distribution (trials until the first success) with success probability {}", show(p)),
            Hypergeometric { total, good, draws } => format!("a hypergeometric distribution: {} from {total} items of which {good} count as successes", count(*draws, "draw")),
            Uniform { a, b } => format!("a uniform distribution from {} to {}", show(a), show(b)),
            DiscreteUniform { a, b } => format!("a whole number from {a} to {b}, all equally likely"),
            Exponential { rate } => format!("an exponential distribution with rate {}", show(rate)),
            StudentT { df } => format!("a t distribution with {} degrees of freedom", show(df)),
            ChiSquare { df } => format!("a chi-square distribution with {} degrees of freedom", show(df)),
            F { d1, d2 } => format!("an F distribution with {} and {} degrees of freedom", show(d1), show(d2)),
        }
    }
    /// P(X in the range). An end of None means "no limit on this side".
    pub fn between(&self, lo: End, hi: End) -> Res<Num> {
        self.check()?;
        if let (Some((a, ia)), Some((b, ib))) = (&lo, &hi) {
            if a > b || (a == b && !(*ia && *ib)) || (a == b && !self.is_discrete()) {
                return Ok(Num::exact(r(0)));
            }
        }
        if self.is_discrete() {
            let (a, b) = whole(&lo, &hi)?;
            return self.whole_range(a, b);
        }
        let (lo, hi) = (lo.map(|e| e.0), hi.map(|e| e.0));
        match self {
            Uniform { a, b } => {
                let at = |x: &Rat| ((x - a) / (b - a)).max(r(0)).min(r(1));
                Ok(Num::exact(hi.map_or(r(1), |x| at(&x)) - lo.map_or(r(0), |x| at(&x))))
            }
            Exponential { rate } => {
                let sf = |x: &Option<Rat>, none: i64| x.as_ref().map_or(Err(r(none)), |x| if x <= &r(0) { Err(r(1)) } else { Ok(rate * x) });
                let e = |k: &Rat| if k.is_one() { "E^(-1)".to_string() } else { format!("E^(-{k})") };
                match (sf(&lo, 1), sf(&hi, 0)) {
                    (Err(u), Err(v)) => Ok(Num::exact(u - v)),
                    (Ok(k), Err(v)) => prob(&if v.is_zero() { e(&k) } else { format!("{} - 1", e(&k)) }, &|p| Some(Ball::rat(&-&k, p).exp()?.sub(&Ball::rat(&v, p)))),
                    (Err(u), Ok(k)) => prob(&format!("{u} - {}", e(&k)), &|p| Some(Ball::rat(&u, p).sub(&Ball::rat(&-&k, p).exp()?))),
                    (Ok(j), Ok(k)) => prob(&format!("{} - {}", e(&j), e(&k)), &|p| Some(Ball::rat(&-&j, p).exp()?.sub(&Ball::rat(&-&k, p).exp()?))),
                }
            }
            _ => {
                // Symmetric distributions give 1/2 exactly at the centre
                if let Normal { mean: c, .. } = self {
                    if let (Some(x), None) | (None, Some(x)) = (&lo, &hi) {
                        if x == c {
                            return Ok(Num::exact(fr(1, 2)));
                        }
                    }
                }
                if matches!(self, StudentT { .. }) {
                    if let (Some(x), None) | (None, Some(x)) = (&lo, &hi) {
                        if x.is_zero() {
                            return Ok(Num::exact(fr(1, 2)));
                        }
                    }
                }
                if lo.is_none() && hi.is_none() {
                    return Ok(Num::exact(r(1)));
                }
                prob(&self.form(&lo, &hi), &|p| {
                    let a = lo.as_ref().map_or(Some(Ball::from_i64(0, p)), |x| self.cdf_ball(x, p))?;
                    let b = hi.as_ref().map_or(Some(one(p)), |x| self.cdf_ball(x, p))?;
                    Some(b.sub(&a))
                })
            }
        }
    }
    fn whole_range(&self, a: i64, b: Option<i64>) -> Res<Num> {
        match self {
            Binomial { n, p } => binomial_range(*n, p, a, b.unwrap_or(*n)),
            Poisson { rate } => poisson_range(rate, a, b),
            Geometric { p } => {
                let (a, q) = (a.max(1), r(1) - p);
                if b.is_some_and(|b| b < a) {
                    return Ok(Num::exact(r(0)));
                }
                // P(X >= a) - P(X >= b+1) = q^(a-1) - q^b
                let top = b.unwrap_or(a - 1).max(a - 1);
                if top.saturating_mul(p.den().bits() as i64) < 60_000 {
                    return Ok(Num::exact(q.pow(a - 1) - b.map_or(r(0), |b| q.pow(b))));
                }
                let pw = |k: i64, w: usize| if k == 0 { Some(one(w)) } else { Some(reprec(&Ball::from_i64(k, w + 64).mul(&Ball::rat(&q, w + 64).ln()?).exp()?, w)) };
                prob("", &|w| Some(pw(a - 1, w)?.sub(&b.map_or(Some(Ball::from_i64(0, w)), |b| pw(b, w))?)))
            }
            Hypergeometric { total, good, draws } => {
                let (lo, hi) = ((draws + good - total).max(0), *draws.min(good));
                let (a, b) = (a.max(lo), b.unwrap_or(hi).min(hi));
                if a > b {
                    return Ok(Num::exact(r(0)));
                }
                if draws.min(&(total - draws)) > &2000 || *total > 1 << 40 || b - a > 2000 || b > 5000 {
                    return Err(too_big());
                }
                let mut s = Int::ZERO;
                let (mut u, mut v) = (choose(*good, a), choose(total - good, draws - a));
                for k in a..=b {
                    s = s + &u * &v;
                    u = u * Int::from(good - k) / Int::from(k + 1);
                    v = v * Int::from(draws - k) / Int::from((total - good - draws + k + 1).max(1));
                }
                Ok(Num::exact(Rat::new(s, choose(*total, *draws))))
            }
            DiscreteUniform { a: l, b: h } => {
                let (a, b) = (a.max(*l), b.unwrap_or(*h).min(*h));
                Ok(Num::exact(if a > b { r(0) } else { fr(b - a + 1, h - l + 1) }))
            }
            _ => unreachable!("continuous"),
        }
    }
    fn form(&self, lo: &Option<Rat>, hi: &Option<Rat>) -> String {
        let Normal { mean, var } = self else { return String::new() };
        let Some(sd) = sqrt(var).as_rat().cloned() else { return String::new() };
        let e = |x: &Rat| format!("Erf[({})/Sqrt[2]]", (x - mean) / &sd);
        match (lo, hi) {
            (None, Some(b)) => format!("(1 + {})/2", e(b)),
            (Some(a), None) => format!("(1 - {})/2", e(a)),
            (Some(a), Some(b)) => format!("({} - {})/2", e(b), e(a)),
            _ => String::new(),
        }
    }
    /// P(X <= x) for the non-elementary continuous distributions.
    fn cdf_ball(&self, x: &Rat, p: usize) -> Option<Ball> {
        let zero = Some(Ball::from_i64(0, p));
        match self {
            Normal { mean, var } => {
                let d = x - mean;
                phi(&(&d * &d / var), d.is_neg(), p)
            }
            StudentT { df } => {
                let q = half(&t_two_tail(&(x * x), df, p)?);
                Some(if x.is_neg() { q } else { one(p).sub(&q) })
            }
            ChiSquare { df } => if x <= &r(0) { zero } else { Some(gamma_pq(&(df / r(2)), &(x / r(2)), p)?.0) },
            F { d1, d2 } => {
                if x <= &r(0) {
                    return zero;
                }
                let u = d1 * x;
                Some(beta_inc(&(d1 / r(2)), &(d2 / r(2)), &(&u / &(&u + d2)), p)?.0)
            }
            _ => None,
        }
    }
    /// Height of the density curve, or the probability of exactly `x` for whole-number distributions.
    pub fn density(&self, x: &Rat) -> Res<Num> {
        self.check()?;
        if self.is_discrete() {
            return self.between(Some((x.clone(), true)), Some((x.clone(), true)));
        }
        let two = r(2);
        match self {
            Uniform { a, b } => Ok(Num::exact(if x < a || x > b { r(0) } else { (b - a).recip() })),
            Exponential { rate } if x.is_neg() => Ok(Num::exact(rate * r(0))),
            Exponential { rate } => {
                let k = rate * x;
                Num::real(&format!("{rate}*E^(-{k})"), &|p| Some(Ball::rat(rate, p).mul(&Ball::rat(&-&k, p).exp()?)))
            }
            Normal { mean, var } => {
                let d = x - mean;
                let k = &d * &d / var / &two;
                let form = match sqrt(var).as_rat() {
                    Some(sd) if sd.is_one() => format!("E^(-{k})/Sqrt[2*Pi]"),
                    Some(sd) => format!("E^(-{k})/({sd}*Sqrt[2*Pi])"),
                    None => String::new(),
                };
                Num::real(&form, &|p| Ball::rat(&-&k, p).exp()?.div(&Ball::pi(p).mul(&Ball::rat(&(var * &two), p)).sqrt()?))
            }
            StudentT { df } => Num::real("", &|p| {
                let h = (df + r(1)) / &two;
                let l = lngamma(&h, p)?.sub(&lngamma(&(df / &two), p)?).sub(&Ball::rat(&h, p).mul(&Ball::rat(&(r(1) + x * x / df), p).ln()?));
                l.exp()?.div(&Ball::pi(p).mul(&Ball::rat(df, p)).sqrt()?)
            }),
            ChiSquare { .. } | F { .. } if x <= &r(0) => {
                if x.is_zero() { Err("At 0 the density depends on the degrees of freedom and may be infinite; ask for a positive value".into()) } else { Ok(Num::exact(r(0))) }
            }
            ChiSquare { df } => Num::real("", &|p| {
                let h = df / &two;
                let ln = |v: &Rat| Ball::rat(v, p).ln();
                Ball::rat(&(&h - r(1)), p).mul(&ln(x)?).sub(&Ball::rat(&(x / &two), p)).sub(&Ball::rat(&h, p).mul(&ln(&two)?)).sub(&lngamma(&h, p)?).exp()
            }),
            F { d1, d2 } => Num::real("", &|p| {
                let (a, b) = (d1 / &two, d2 / &two);
                let ln = |v: &Rat| Ball::rat(v, p).ln();
                let u = d1 * x;
                let s = &u + d2;
                let l = Ball::rat(&a, p).mul(&ln(&(&u / &s))?).add(&Ball::rat(&b, p).mul(&ln(&(d2 / &s))?));
                l.add(&lngamma(&(&a + &b), p)?).sub(&lngamma(&a, p)?).sub(&lngamma(&b, p)?).sub(&ln(x)?).exp()
            }),
            _ => unreachable!("discrete handled above"),
        }
    }
    /// The value with probability `q` at or below it; for whole-number distributions the smallest such value.
    pub fn quantile(&self, q: &Rat) -> Res<Num> {
        self.check()?;
        if q <= &r(0) || q >= &r(1) {
            return Err("A quantile needs a probability strictly between 0 and 1".into());
        }
        if self.is_discrete() {
            return self.whole_quantile(q);
        }
        let e = too_big;
        let sym = q > &fr(1, 2);
        let tail = if sym { q.clone() } else { r(1) - q };
        let flip = |(a, b): (Rat, Rat)| if sym { (a, b) } else { (-b, -a) };
        let (lo, hi) = match self {
            Uniform { a, b } => return Ok(Num::exact(a + (b - a) * q)),
            Exponential { rate } => {
                let c = (r(1) - q).recip();
                return Num::real(&format!("Log[{c}]/({rate})"), &|p| Ball::rat(&c, p).ln()?.div(&Ball::rat(rate, p)));
            }
            Normal { mean, .. } if q == &fr(1, 2) => return Ok(Num::exact(mean.clone())),
            StudentT { .. } if q == &fr(1, 2) => return Ok(Num::exact(r(0))),
            Normal { mean, var } => {
                // The upper tail at z is below exp(-z^2/2)
                let far = (-2.0 * (r(1) - &tail).to_f64().max(1e-300).ln()).sqrt() + 0.01;
                let hi = Rat::from_f64(far).ok_or_else(e)?;
                let (a, b) = flip(invert(&tail, r(0), hi, &normal_cdf).ok_or_else(e)?);
                if mean.is_zero() && var.is_one() {
                    (a, b)
                } else {
                    let v = Ball::interval(&a, &b, 200).mul(&Ball::rat(var, 200).sqrt().ok_or_else(e)?).add(&Ball::rat(mean, 200));
                    return Ok(Num::from_ball("", &v));
                }
            }
            StudentT { .. } | ChiSquare { .. } | F { .. } => {
                let sym_t = matches!(self, StudentT { .. });
                let goal = if sym_t { &tail } else { q };
                let f = |x: &Rat, p: usize| self.cdf_ball(x, p);
                // Double (or halve) until the target is fenced in
                let above = |x: &Rat| -> Res<bool> { f(x, 128).and_then(|b| b.sub(&Ball::rat(goal, 128)).sign()).map(|s| s > 0).ok_or_else(e) };
                let (mut lo, mut hi) = (r(0), r(1) + fr(1, 1024));
                let mut n = 0;
                while !above(&hi)? {
                    lo = hi.clone();
                    hi = hi * r(4);
                    n += 1;
                    if n > 60 {
                        return Err(e());
                    }
                }
                if lo.is_zero() && !sym_t {
                    lo = &hi / r(4);
                    while above(&lo)? {
                        hi = lo.clone();
                        lo = lo / r(16);
                        n += 1;
                        if n > 100 {
                            return Err(e());
                        }
                    }
                }
                let v = invert(goal, lo, hi, &f).ok_or_else(e)?;
                if sym_t { flip(v) } else { v }
            }
            _ => unreachable!("discrete handled above"),
        };
        Ok(Num { lo, hi, form: String::new() })
    }
    fn whole_quantile(&self, q: &Rat) -> Res<Num> {
        let reach = |k: i64| -> Res<bool> {
            let v = self.whole_range(-1, Some(k))?;
            if &v.lo >= q {
                Ok(true)
            } else if &v.hi < q {
                Ok(false)
            } else {
                Err("The probability is too close to the boundary for me to be sure which value is right".into())
            }
        };
        let (mut lo, mut hi) = match self {
            Binomial { n, .. } => (-1, *n),
            Hypergeometric { draws, .. } => (-1, *draws),
            DiscreteUniform { a, b } => (a - 1, *b),
            _ => {
                let mut h = 1;
                while !reach(h)? {
                    h *= 2;
                    if h > 1 << 40 {
                        return Err(too_big());
                    }
                }
                (if h == 1 { -1 } else { h / 2 }, h)
            }
        };
        while hi - lo > 1 {
            let m = lo + (hi - lo) / 2;
            if reach(m)? { hi = m } else { lo = m }
        }
        Ok(Num::exact(r(hi)))
    }
    pub fn mean(&self) -> Option<Rat> {
        Some(match self {
            Normal { mean, .. } => mean.clone(),
            Binomial { n, p } => r(*n) * p,
            Poisson { rate } => rate.clone(),
            Geometric { p } | Exponential { rate: p } => p.recip(),
            Hypergeometric { total, good, draws } => if *total == 0 { r(0) } else { r(*draws) * fr(*good, *total) },
            Uniform { a, b } => (a + b) / r(2),
            DiscreteUniform { a, b } => fr(a + b, 2),
            StudentT { df } => if df > &r(1) { r(0) } else { return None },
            ChiSquare { df } => df.clone(),
            F { d2, .. } => if d2 > &r(2) { d2 / (d2 - r(2)) } else { return None },
        })
    }
    pub fn variance(&self) -> Option<Rat> {
        Some(match self {
            Normal { var, .. } => var.clone(),
            Binomial { n, p } => r(*n) * p * (r(1) - p),
            Poisson { rate } => rate.clone(),
            Geometric { p } => (r(1) - p) / (p * p),
            Exponential { rate } => (rate * rate).recip(),
            Hypergeometric { total, good, draws } => if *total < 2 { r(0) } else { r(*draws) * fr(*good, *total) * fr(total - good, *total) * fr(total - draws, total - 1) },
            Uniform { a, b } => (b - a) * (b - a) / r(12),
            DiscreteUniform { a, b } => (r(b - a + 1).pow(2) - r(1)) / r(12),
            StudentT { df } => if df > &r(2) { df / (df - r(2)) } else { return None },
            ChiSquare { df } => df * r(2),
            F { d1, d2 } => {
                if d2 <= &r(4) {
                    return None;
                }
                let m = d2 - r(2);
                r(2) * d2 * d2 * (d1 + &m) / (d1 * &m * &m * (d2 - r(4)))
            }
        })
    }
}
