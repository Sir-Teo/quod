//! Exact arithmetic done over again, straight from the definitions. Only the integer and
//! rational types are shared with the engine.
use quod_expr::Expr;
use quod_num::{Int, Rat};

const MAX_BITS: u64 = 4_000_000;

fn gcd(a: &Int, b: &Int) -> Int {
    let (mut a, mut b) = (a.abs(), b.abs());
    while !b.is_zero() {
        (a, b) = (b.clone(), a.divrem(&b).1);
    }
    a
}
fn power(b: &Rat, n: &Rat) -> Option<Rat> {
    let n = n.to_i64()?;
    if b.is_zero() {
        return if n > 0 { Some(Rat::zero()) } else { None };
    }
    if b.abs().is_one() {
        return Some(if b.is_neg() && n % 2 != 0 { Rat::from(-1) } else { Rat::one() });
    }
    let size = b.num().bits().max(b.den().bits()) as u64;
    if size.saturating_mul(n.unsigned_abs()) > MAX_BITS {
        return None;
    }
    Some(b.pow(n))
}
/// Product lo (lo+step) ... up to hi, by halves so the factors stay balanced.
fn run(lo: i64, hi: i64, step: i64) -> Int {
    if lo > hi {
        return Int::ONE;
    }
    let n = (hi - lo) / step;
    if n == 0 {
        return Int::from(lo);
    }
    let m = lo + n / 2 * step;
    run(lo, m, step) * run(m + step, hi, step)
}
fn round_half_even(x: &Rat) -> Rat {
    let f = Rat::from(x.floor());
    let half = Rat::frac(1, 2);
    let up = match (x - &f).cmp(&half) {
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Greater => true,
        _ => !f.num().is_even(),
    };
    if up { f + Rat::one() } else { f }
}
/// The value of a function at rational arguments; None if undefined, irrational, too large
/// to compute, or simply not in this table.
pub(crate) fn apply(h: &str, a: &[Rat]) -> Option<Rat> {
    let int = |r: &Rat| if r.is_int() { Some(r.num().clone()) } else { None };
    let small = |r: &Rat, max: i64| r.to_i64().filter(|n| (0..=max).contains(n));
    let one = Rat::one();
    Some(match (h, a) {
        ("Plus", _) => a.iter().fold(Rat::zero(), |s, x| &s + x),
        ("Times", _) => a.iter().fold(one, |s, x| &s * x),
        ("Subtract", [x, y]) => x - y,
        ("Divide", [_, y]) if y.is_zero() => return None,
        ("Divide", [x, y]) => x / y,
        ("Minus", [x]) => -x,
        ("Power", [b, n]) => power(b, n)?,
        ("Abs", [x]) => x.abs(),
        ("Sign", [x]) => Rat::from(x.num().signum() as i64),
        ("Floor", [x]) => Rat::from(x.floor()),
        ("Ceiling", [x]) => -Rat::from((-x).floor()),
        ("Round", [x]) => round_half_even(x),
        ("IntegerPart", [x]) => if x.is_neg() { -Rat::from((-x).floor()) } else { Rat::from(x.floor()) },
        ("FractionalPart", [x]) => x - &apply("IntegerPart", a)?,
        ("Max", [_, ..]) => a.iter().max()?.clone(),
        ("Min", [_, ..]) => a.iter().min()?.clone(),
        ("Mod" | "Quotient", [_, n]) if n.is_zero() => return None,
        ("Quotient", [m, n]) => Rat::from((m / n).floor()),
        ("Mod", [m, n]) => m - &(n * &Rat::from((m / n).floor())),
        ("GCD", [_, ..]) => Rat::from(a.iter().try_fold(Int::ZERO, |g, x| Some(gcd(&g, &int(x)?)))?),
        ("LCM", [_, ..]) => Rat::from(a.iter().try_fold(Int::ONE, |l, x| {
            let x = int(x)?;
            Some(if l.is_zero() || x.is_zero() { Int::ZERO } else { (&l * &x).abs() / gcd(&l, &x) })
        })?),
        ("Factorial", [n]) => Rat::from(run(1, small(n, 50_000)?, 1)),
        ("Factorial2", [n]) => {
            let n = small(n, 50_000)?;
            Rat::from(run(if n % 2 == 0 { 2 } else { 1 }, n, 2))
        }
        ("Gamma", [n]) => apply("Factorial", &[small(n, 50_001).filter(|n| *n > 0).map(|n| Rat::from(n - 1))?])?,
        ("Binomial", [n, k]) => {
            // n (n-1) ... (n-k+1) / k!  for whole k >= 0. Below that, conventions differ unless n >= 0.
            let k = if n.is_int() && !n.is_neg() && k.is_int() {
                if k.is_neg() || k > n {
                    return Some(Rat::zero());
                }
                let other = n - k;
                if *k < other { k.clone() } else { other }
            } else {
                k.clone()
            };
            let k = small(&k, 20_000)?;
            let mut r = Rat::one();
            for j in 0..k {
                r = r * (n - &Rat::from(j)) / Rat::from(j + 1);
            }
            r
        }
        ("Fibonacci" | "LucasL", [n]) => {
            let n = small(n, 50_000)?;
            let (mut x, mut y) = if h == "Fibonacci" { (Int::ZERO, Int::ONE) } else { (Int::from(2), Int::ONE) };
            for _ in 0..n {
                (x, y) = (y.clone(), &x + &y);
            }
            Rat::from(x)
        }
        ("PowerMod", [b, e, m]) => {
            let (b, e, m) = (int(b)?, int(e)?, int(m)?);
            if e.is_neg() || m.signum() <= 0 {
                return None;
            }
            Rat::from(power_mod(&b, &e, &m))
        }
        ("Numerator", [x]) => Rat::from(x.num().clone()),
        ("Denominator", [x]) => Rat::from(x.den().clone()),
        _ => return None,
    })
}
/// The value of an expression built from rational numbers and the functions in `apply`.
pub(crate) fn value(e: &Expr) -> Option<Rat> {
    if let Some(r) = e.as_rat() {
        return Some(r);
    }
    let h = e.head_name()?;
    let (h, a) = match (h, e.args()) {
        // Statistics and extremes of a list
        ("Total" | "Mean" | "Max" | "Min" | "GCD" | "LCM", [l]) if l.args_of("List").is_some_and(|v| !v.is_empty()) => (if h == "Total" { "Plus" } else { h }, l.args()),
        (h, a) => (h, a),
    };
    let v: Vec<Rat> = a.iter().map(value).collect::<Option<_>>()?;
    if h == "Mean" && e.args()[0].args_of("List").is_some() {
        return Some(apply("Plus", &v)? / Rat::from(v.len() as i64));
    }
    apply(h, &v)
}
/// Truth of a statement about numbers that `value` can compute.
pub(crate) fn truth(e: &Expr) -> Option<bool> {
    if e.is_sym("True") || e.is_sym("False") {
        return Some(e.is_sym("True"));
    }
    let a = e.args();
    let nums = || a.iter().map(value).collect::<Option<Vec<Rat>>>();
    let chain = |f: fn(&Rat, &Rat) -> bool| Some(a.len() > 1 && nums()?.windows(2).all(|w| f(&w[0], &w[1]))).filter(|_| a.len() > 1);
    match (e.head_name()?, a) {
        ("Equal", _) => chain(|x, y| x == y),
        ("Less", _) => chain(|x, y| x < y),
        ("LessEqual", _) => chain(|x, y| x <= y),
        ("Greater", _) => chain(|x, y| x > y),
        ("GreaterEqual", _) => chain(|x, y| x >= y),
        ("Unequal", [x, y]) => Some(value(x)? != value(y)?),
        ("Not", [p]) => Some(!truth(p)?),
        ("And", _) => a.iter().map(truth).collect::<Option<Vec<_>>>().map(|v| v.into_iter().all(|t| t)),
        ("Or", _) => a.iter().map(truth).collect::<Option<Vec<_>>>().map(|v| v.into_iter().any(|t| t)),
        ("PrimeQ", [n]) => is_prime(&value(n).filter(|n| n.is_int())?.num().abs()),
        ("IntegerQ", [n]) => Some(value(n)?.is_int()),
        ("EvenQ" | "OddQ", [n]) => {
            let n = value(n)?;
            Some(n.is_int() && n.num().is_even() == (e.head_name() == Some("EvenQ")))
        }
        ("Divisible", [m, n]) => {
            let (m, n) = (value(m)?, value(n)?);
            if n.is_zero() { None } else { Some((m / n).is_int()) }
        }
        ("CoprimeQ", [m, n]) => {
            let (m, n) = (value(m)?, value(n)?);
            Some(m.is_int() && n.is_int() && gcd(m.num(), n.num()).is_one())
        }
        _ => None,
    }
}

fn power_mod(b: &Int, e: &Int, m: &Int) -> Int {
    let mut r = Int::ONE.div_floor(m).1;
    let b = b.div_floor(m).1;
    for i in (0..e.bits()).rev() {
        r = (&r * &r).div_floor(m).1;
        if e.bit(i) {
            r = (&r * &b).div_floor(m).1;
        }
    }
    r
}
/// The Miller-Rabin test in base a finds a proof that the odd n > a is composite.
fn witness(n: &Int, a: i64) -> bool {
    let top = n - &Int::ONE;
    let mut s = 0;
    while !top.bit(s) {
        s += 1;
    }
    let mut x = power_mod(&Int::from(a), &top.shr(s), n);
    if x.is_one() || x == top {
        return false;
    }
    for _ in 1..s {
        x = (&x * &x).div_floor(n).1;
        if x == top {
            return false;
        }
    }
    true
}
/// Is n prime? A witness settles "no" at any size. Without one, "yes" is a theorem only below
/// 3317044064679887385961981 (Sorenson and Webster, for the first 13 prime bases).
pub(crate) fn is_prime(n: &Int) -> Option<bool> {
    const BASES: [i64; 13] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];
    if *n < Int::from(2) {
        return Some(false);
    }
    if n.bits() > 20_000 {
        return None;
    }
    for p in BASES.map(Int::from) {
        if *n == p {
            return Some(true);
        }
        if n.divrem(&p).1.is_zero() {
            return Some(false);
        }
    }
    if BASES.iter().any(|a| witness(n, *a)) {
        return Some(false);
    }
    if *n < Int::parse("3317044064679887385961981")? { Some(true) } else { None }
}
