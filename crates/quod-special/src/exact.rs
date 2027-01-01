//! Known exact values, as expressions. Every one is a theorem from the DLMF chapters on the
//! function concerned; the tests compare each with its rigorous enclosure.
use crate::bernoulli;
use quod_expr::Expr;
use quod_num::{Int, Rat};

fn n(k: i64) -> Expr {
    Expr::from(k)
}
fn q(r: Rat) -> Expr {
    Expr::rat(r)
}
fn f(a: i64, b: i64) -> Expr {
    Expr::frac(a, b)
}
fn sum(v: Vec<Expr>) -> Expr {
    let v: Vec<Expr> = v.into_iter().filter(|x| !x.is_int(0)).collect();
    match v.len() {
        0 => n(0),
        1 => v[0].clone(),
        _ => Expr::call("Plus", v),
    }
}
fn prod(v: Vec<Expr>) -> Expr {
    if v.iter().any(|x| x.is_int(0)) {
        return n(0);
    }
    let v: Vec<Expr> = v.into_iter().filter(|x| !x.is_int(1)).collect();
    match v.len() {
        0 => n(1),
        1 => v[0].clone(),
        _ => Expr::call("Times", v),
    }
}
fn pow(b: Expr, e: Expr) -> Expr {
    if e.is_int(1) { b } else if e.is_int(0) { n(1) } else { Expr::call("Power", vec![b, e]) }
}
fn call(h: &str, x: Expr) -> Expr {
    Expr::call(h, vec![x])
}
fn pi() -> Expr {
    Expr::sym("Pi")
}
fn sqrt_pi() -> Expr {
    pow(pi(), f(1, 2))
}
fn log(x: Expr) -> Expr {
    if x.is_int(1) { n(0) } else { call("Log", x) }
}
fn ln2() -> Expr {
    log(n(2))
}
fn zeta(k: i64) -> Option<Expr> {
    match k {
        0 => Some(f(-1, 2)),
        1 => None,
        _ if k > 0 && k % 2 == 0 && k <= 200 => {
            let (a, b) = bernoulli(k as usize / 2)?.get(k as usize / 2 - 1)?.clone();
            let c = Rat::new(a.abs() * Int::ONE.shl(k as usize - 1), b * Int::factorial(k as u64));
            Some(prod(vec![q(c), pow(pi(), n(k))]))
        }
        _ if k > 0 => if k <= 1 << 20 { Some(call("Zeta", n(k))) } else { None },
        _ if k % 2 == 0 => Some(n(0)),
        _ if k > -400 => {
            let (a, b) = bernoulli((1 - k) as usize / 2)?.get((1 - k) as usize / 2 - 1)?.clone();
            Some(q(Rat::new(a, b * Int::from(k - 1))))
        }
        _ => None,
    }
}
/// For a whole number or one more than a half: 1 or 1/2, and the sum of 1/t^k over what lies between, one step apart.
fn stepped(k: i64, a: &Rat) -> Option<(Rat, Rat)> {
    let first = if a.is_int() { Rat::one() } else { Rat::frac(1, 2) };
    let steps = (a - &first).to_i64().filter(|n| (1..=50).contains(n) && (2..=12).contains(&k))?;
    let sum = (0..steps).fold(Rat::zero(), |s, j| s + (&first + &Rat::from(j)).pow(-k));
    Some((first, sum))
}
/// Gamma at integers and half-integers.
fn gamma(z: &Rat) -> Option<Expr> {
    if let Some(k) = z.to_i64() {
        return if (1..=3000).contains(&k) { Some(Expr::int(Int::factorial(k as u64 - 1))) } else { None };
    }
    let k = (z - &Rat::frac(1, 2)).to_i64().filter(|k| k.abs() <= 1000)?;
    // Gamma(k + 1/2) = (1/2)(3/2)...(k - 1/2) sqrt(pi)
    let mut c = Rat::one();
    for j in 0..k.abs() {
        c = c * Rat::frac(2 * j + 1, if k > 0 { 2 } else { -2 });
    }
    Some(prod(vec![q(if k > 0 { c } else { c.recip() }), sqrt_pi()]))
}
/// Rational arithmetic with `n` steps on these numbers stays quick.
fn light(n: i64, v: &[&Rat]) -> bool {
    n as usize * v.iter().map(|r| r.num().bits() + r.den().bits()).sum::<usize>() < 6000
}
fn harmonic(k: i64) -> Rat {
    (1..=k).fold(Rat::zero(), |s, j| s + Rat::frac(1, j))
}
fn digamma(z: &Rat) -> Option<Expr> {
    let g = prod(vec![n(-1), Expr::sym("EulerGamma")]);
    if let Some(k) = z.to_i64() {
        return if (1..=400).contains(&k) { Some(sum(vec![q(harmonic(k - 1)), g])) } else { None };
    }
    let k = (z - &Rat::frac(1, 2)).to_i64().filter(|k| k.abs() <= 300)?;
    // digamma(k + 1/2) = -gamma - 2 log 2 + 2 sum 1/(2j - 1); symmetric under z -> 1 - z here
    let m = if k >= 0 { k } else { -k };
    let c = (1..=m).fold(Rat::zero(), |s, j| s + Rat::frac(2, 2 * j - 1));
    Some(sum(vec![q(c), g, prod(vec![n(-2), ln2()])]))
}
/// The terminating series sum_{k<=m} prod (a_i)_k / ((c)_k k!) z^k.
fn polynomial(m: i64, a: &[&Rat], c: &Rat, z: &Rat) -> Rat {
    let (mut t, mut s) = (Rat::one(), Rat::one());
    for k in 0..m {
        let j = Rat::from(k);
        // Another upper parameter may end the series first, before c + k reaches zero.
        if a.iter().any(|x| (*x + &j).is_zero()) {
            break;
        }
        t = a.iter().fold(t, |t, x| t * (*x + &j)) * z / ((c + &j) * Rat::from(k + 1));
        s = s + &t;
    }
    s
}
/// K(1/2) = Gamma(1/4)^2 / (4 sqrt(pi))
fn k_half() -> Expr {
    prod(vec![f(1, 4), pow(pi(), f(-1, 2)), pow(call("Gamma", f(1, 4)), n(2))])
}

/// The exact value of a function at rational arguments, if it has a well-known closed form.
/// Values are proved identities; run the result through the evaluator to get canonical order.
/// `None` means "no simpler form known here" or "no value".
pub fn exact(name: &str, a: &[Rat]) -> Option<Expr> {
    crate::with_budget(crate::DEFAULT_BUDGET, || exact_here(name, a))
}
fn exact_here(name: &str, a: &[Rat]) -> Option<Expr> {
    let name = crate::info(name)?.name;
    let (zero, one, half) = (Rat::zero(), Rat::one(), Rat::frac(1, 2));
    let args: Vec<crate::Arg> = a.iter().map(|r| crate::Arg::Exact(r.clone())).collect();
    if let Some(r) = crate::check_call(crate::info(name)?, &args, 1).ok()? {
        return Some(q(r));
    }
    match (name, a) {
        ("Gamma", [z]) => gamma(z),
        ("Gamma", [a, z]) if z.is_zero() => gamma(a),
        // Gamma(n, z) = (n-1)! e^-z sum z^k/k!
        ("Gamma", [a, z]) if a.is_int() && *a >= one && *a <= Rat::from(12) => {
            let m = a.to_i64()?;
            let mut t = Rat::from(Int::factorial(m as u64 - 1));
            let mut s = Rat::zero();
            for k in 0..m {
                s = s + &t;
                t = &t * z / Rat::from(k + 1);
            }
            Some(prod(vec![q(s), pow(Expr::sym("E"), q(-z))]))
        }
        ("Factorial", [z]) => gamma(&(z + &one)),
        ("LogGamma", [z]) => match z.to_i64() {
            Some(k) if (1..=1000).contains(&k) => Some(log(Expr::int(Int::factorial(k as u64 - 1)))),
            _ if *z == half => Some(prod(vec![f(1, 2), log(pi())])),
            _ => None,
        },
        ("PolyGamma", [z]) => digamma(z),
        ("PolyGamma", [m, z]) => {
            let m = m.to_i64()?;
            if m == 0 {
                return digamma(z);
            }
            // Each step back adds (-1)^m m!/z^(m+1)
            if let Some((z0, past)) = stepped(m + 1, z) {
                let c = Rat::from(Int::factorial(m as u64)) * Rat::from(if m % 2 == 0 { 1 } else { -1 });
                return Some(sum(vec![exact("PolyGamma", &[Rat::from(m), z0])?, q(past * c)]));
            }
            // (-1)^(m+1) m! zeta(m+1) (2^(m+1) - 1 at 1/2)
            if m > 100 || *z != one && *z != half {
                return None;
            }
            let mut c = Int::factorial(m as u64);
            if *z == half {
                c = c * (Int::ONE.shl(m as usize + 1) - Int::ONE);
            }
            if m % 2 == 0 {
                c = -c;
            }
            let z = zeta(m + 1)?;
            // Merge rational factors so the result has a single one.
            match z.args_of("Times").and_then(|v| Some((v[0].as_rat()?, v[1].clone()))) {
                Some((r, p)) => Some(prod(vec![q(r * Rat::from(c)), p])),
                None => Some(prod(vec![Expr::int(c), z])),
            }
        }
        ("HarmonicNumber", [z]) => match z.to_i64() {
            Some(k) if (0..=400).contains(&k) => Some(q(harmonic(k))),
            _ if *z == half => Some(sum(vec![n(2), prod(vec![n(-2), ln2()])])),
            _ => None,
        },
        ("Beta", [x, y]) => {
            let int = |r: &Rat| r.to_i64().filter(|k| (1..=1000).contains(k));
            if let Some(k) = int(y).or(int(x)) {
                // B(x, k) = (k-1)! / (x (x+1) ... (x+k-1))
                let z = if int(y).is_some() { x } else { y };
                if !light(k, &[z]) {
                    return None;
                }
                let d = (0..k).fold(Rat::one(), |p, j| p * (z + &Rat::from(j)));
                return Some(q(Rat::from(Int::factorial(k as u64 - 1)) / d));
            }
            let h = |r: &Rat| (r - &half).to_i64().filter(|k| (0..=500).contains(k));
            let (i, j) = (h(x)?, h(y)?);
            let dbl = |k: i64| (0..k).fold(Rat::one(), |p, t| p * Rat::frac(2 * t + 1, 2));
            Some(prod(vec![q(dbl(i) * dbl(j) / Rat::from(Int::factorial((i + j) as u64))), pi()]))
        }
        ("Zeta", [s]) => zeta(s.to_i64()?).filter(|e| e.head_name() != Some("Zeta")),
        ("Zeta" | "HurwitzZeta", [s, a]) => {
            let k = s.to_i64()?;
            if *a == one {
                return zeta(k);
            }
            if *a == half && k > 1 {
                return match zeta(k)?.args() {
                    [r, p] if r.as_rat().is_some() && k <= 200 => Some(prod(vec![q(r.as_rat()? * Rat::from(Int::ONE.shl(k as usize) - Int::ONE)), p.clone()])),
                    _ if k <= 200 => Some(prod(vec![Expr::int(Int::ONE.shl(k as usize) - Int::ONE), zeta(k)?])),
                    _ => None,
                };
            }
            if let Some((a0, past)) = stepped(k, a) {
                return Some(sum(vec![exact("Zeta", &[s.clone(), a0])?, q(-past)]));
            }
            if !(-200..=0).contains(&k) || !light(1 - k, &[a]) {
                return None;
            }
            // -B_{n+1}(a)/(n+1) for s = -n (DLMF 25.11.14)
            let m = 1 - k;
            let b = bernoulli((m as usize / 2).max(1))?;
            let (mut v, mut c) = (Rat::zero(), Rat::one());
            for i in 0..=m {
                v = v * a;
                match i {
                    0 => v = v + &c,
                    1 => v = v - &c * &half,
                    _ if i % 2 == 0 => {
                        let (x, y) = b.get(i as usize / 2 - 1)?.clone();
                        v = v + &c * &Rat::new(x, y);
                    }
                    _ => {}
                }
                c = c * Rat::frac(m - i, i + 1);
            }
            Some(q(-(v / Rat::from(m))))
        }
        ("DirichletEta", [s]) => match s.to_i64()? {
            1 => Some(ln2()),
            0 => Some(f(1, 2)),
            k if (2..=200).contains(&k) && k % 2 == 0 => {
                let z = zeta(k)?;
                let r = z.args()[0].as_rat()?;
                Some(prod(vec![q(r * (one - Rat::from(2).pow(1 - k))), z.args()[1].clone()]))
            }
            k if (2..=200).contains(&k) => Some(prod(vec![q(one - Rat::from(2).pow(1 - k)), zeta(k)?])),
            k if k < 0 && k % 2 == 0 => Some(n(0)),
            k if (-200..0).contains(&k) => Some(q(zeta(k)?.as_rat()? * (one - Rat::from(2).pow(1 - k)))),
            _ => None,
        },
        ("DirichletBeta", [s]) => match s.to_i64()? {
            0 => Some(f(1, 2)),
            1 => Some(prod(vec![f(1, 4), pi()])),
            2 => Some(Expr::sym("Catalan")),
            3 => Some(prod(vec![f(1, 32), pow(pi(), n(3))])),
            k if k < 0 && k % 2 != 0 => Some(n(0)),
            k if (-200..0).contains(&k) => {
                // 4^-s (zeta(s, 1/4) - zeta(s, 3/4)): half an Euler number
                let h = |a: i64| exact("HurwitzZeta", &[s.clone(), Rat::frac(a, 4)])?.as_rat();
                Some(q((h(1)? - h(3)?) * Rat::from(4).pow(-k)))
            }
            _ => None,
        },
        ("PolyLog", [s, z]) => {
            let k = s.to_i64()?;
            let l1 = || log(q(&one - z));
            match k {
                _ if *z == one => zeta(k),
                1 if *z < one => Some(prod(vec![n(-1), l1()])),
                0 => Some(q(z / &(&one - z))),
                -20..=-1 if light(-k, &[z]) => {
                    // (x d/dx) maps z^j/(1-z)^m forms among themselves; use Eulerian numbers.
                    let m = (-k) as usize;
                    let mut e = vec![Int::ONE];
                    for i in 2..=m {
                        let g = |j: i64| if j >= 0 { e.get(j as usize).cloned().unwrap_or(Int::ZERO) } else { Int::ZERO };
                        e = (0..i as i64).map(|j| Int::from(j + 1) * g(j) + Int::from(i as i64 - j) * g(j - 1)).collect();
                    }
                    let top = e.iter().rev().fold(Rat::zero(), |s, c| s * z + Rat::from(c.clone())) * z;
                    // sum_j A(m, j) z^(m-j) / (1-z)^(m+1), and A is symmetric
                    Some(q(top / (&one - z).pow(m as i64 + 1)))
                }
                2 if *z == half => Some(sum(vec![prod(vec![f(1, 12), pow(pi(), n(2))]), prod(vec![f(-1, 2), pow(ln2(), n(2))])])),
                3 if *z == half => Some(sum(vec![
                    prod(vec![f(1, 6), pow(ln2(), n(3))]),
                    prod(vec![f(-1, 12), pow(pi(), n(2)), ln2()]),
                    prod(vec![f(7, 8), call("Zeta", n(3))]),
                ])),
                _ if *z == -&one && (2..=200).contains(&k) => {
                    // -(1 - 2^(1-k)) zeta(k)
                    let c = Rat::from(2).pow(1 - k) - one;
                    let e = zeta(k)?;
                    match e.args() {
                        [r, p] if k % 2 == 0 => Some(prod(vec![q(r.as_rat()? * c), p.clone()])),
                        _ => Some(prod(vec![q(c), e])),
                    }
                }
                _ => None,
            }
        }
        ("BesselJ" | "BesselI" | "BesselK" | "BesselY", [v, z]) if v.abs() == half && *z > zero => {
            // Elementary at half-integers: sqrt(2/(pi z)) times sin, cos, sinh, cosh or an exponential
            let pre = pow(prod(vec![q(Rat::from(2) / z), pow(pi(), n(-1))]), f(1, 2));
            let neg = v.is_neg();
            Some(match (name, neg) {
                ("BesselJ", false) => prod(vec![pre, call("Sin", q(z.clone()))]),
                ("BesselJ", true) => prod(vec![pre, call("Cos", q(z.clone()))]),
                ("BesselY", false) => prod(vec![n(-1), pre, call("Cos", q(z.clone()))]),
                ("BesselY", true) => prod(vec![pre, call("Sin", q(z.clone()))]),
                ("BesselI", false) => prod(vec![pre, call("Sinh", q(z.clone()))]),
                ("BesselI", true) => prod(vec![pre, call("Cosh", q(z.clone()))]),
                _ => prod(vec![pow(prod(vec![q((Rat::from(2) * z).recip()), pi()]), f(1, 2)), pow(Expr::sym("E"), q(-z))]),
            })
        }
        ("AiryAi", [z]) if z.is_zero() => Some(prod(vec![pow(n(3), f(-2, 3)), pow(call("Gamma", f(2, 3)), n(-1))])),
        ("AiryBi", [z]) if z.is_zero() => Some(prod(vec![pow(n(3), f(-1, 6)), pow(call("Gamma", f(2, 3)), n(-1))])),
        ("AiryAiPrime", [z]) if z.is_zero() => Some(prod(vec![n(-1), pow(n(3), f(-1, 3)), pow(call("Gamma", f(1, 3)), n(-1))])),
        ("AiryBiPrime", [z]) if z.is_zero() => Some(prod(vec![pow(n(3), f(1, 6)), pow(call("Gamma", f(1, 3)), n(-1))])),
        ("Hypergeometric0F1", [_, z]) if z.is_zero() => Some(n(1)),
        ("Hypergeometric1F1", [a, b, z]) => {
            if z.is_zero() || a.is_zero() {
                return Some(n(1));
            }
            if let Some(m) = a.to_i64().filter(|m| (-200..0).contains(m) && light(-m, &[b, z])) {
                return Some(q(polynomial(-m, &[a], b, z)));
            }
            if a == b { Some(pow(Expr::sym("E"), q(z.clone()))) } else { None }
        }
        ("Hypergeometric2F1", [a, b, c, z]) => {
            if z.is_zero() || a.is_zero() || b.is_zero() {
                return Some(n(1));
            }
            for (x, y) in [(a, b), (b, a)] {
                if let Some(m) = x.to_i64().filter(|m| (-200..0).contains(m) && light(-m, &[y, c, z])) {
                    // A polynomial
                    return Some(q(polynomial(-m, &[x, y], c, z)));
                }
            }
            if *z < one {
                if b == c || a == c {
                    let e = if b == c { a } else { b };
                    return Some(pow(q(&one - z), q(-e)));
                }
                if *a == one && *b == one && *c == Rat::from(2) {
                    return Some(prod(vec![q(-z.recip()), log(q(&one - z))]));
                }
            }
            None
        }
        ("EllipticK", [m]) => match () {
            _ if m.is_zero() => Some(prod(vec![f(1, 2), pi()])),
            _ if *m == half => Some(k_half()),
            _ if *m == -&one => Some(prod(vec![f(1, 4), pow(prod(vec![n(2), pi()]), f(-1, 2)), pow(call("Gamma", f(1, 4)), n(2))])),
            _ => None,
        },
        ("EllipticE", [m]) => match () {
            _ if m.is_zero() => Some(prod(vec![f(1, 2), pi()])),
            _ if *m == one => Some(n(1)),
            // Legendre's relation at m = 1/2: 2 E K - K^2 = pi/2
            _ if *m == half => Some(sum(vec![prod(vec![f(1, 2), k_half()]), prod(vec![pow(pi(), f(3, 2)), pow(call("Gamma", f(1, 4)), n(-2))])])),
            _ => None,
        },
        ("ArithmeticGeometricMean", [a, b]) if a == b => Some(q(a.clone())),
        ("EllipticTheta", [k, z, _]) if k.is_one() && z.is_zero() => Some(n(0)),
        ("EllipticTheta", [k, _, x]) if x.is_zero() => Some(n((*k > Rat::from(2)) as i64)),
        _ => None,
    }
}
