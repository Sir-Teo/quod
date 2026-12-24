//! Random numbers. They follow from a seed that the answer names, so every result can be repeated.
use super::session::Dice;
use crate::data::seq::pack;
use crate::prov::Basis;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr};
use quod_num::Int;

type R = Result<Out, Stop>;

pub(super) const FUNCTIONS: &[Function] = &[
    f("RandomInteger", "RandomInteger[{a, b}, n] is a list of n random whole numbers from a to b; RandomInteger[b] is one from 0 to b").args(0, 2).run(Basis::Exact, |cx, a| {
        let (lo, hi) = match a.first() {
            None => (Int::from(0), Int::from(1)),
            Some(r) => match range(r).and_then(|(a, b)| Some((a.as_int()?.clone(), b.as_int()?.clone()))) {
                Some((a, b)) if a <= b => (a, b),
                Some((a, b)) if r.as_int().is_some() => (b, a),
                Some(_) => return cx.refuse(Kind::Input, "The smaller number comes first in RandomInteger[{a, b}]"),
                None => return cx.refuse(Kind::Input, format!("RandomInteger needs whole numbers as limits, not {}", r.text(60).0)),
            },
        };
        let n = &(&hi - &lo) + &Int::from(1);
        let size = n.bits() as u64 / 64 + 2;
        many(cx, a.get(1), size, move |d| Expr::int(&lo + &below(d, &n)))
    }).examples(&[("RandomInteger[{3,3}]", "3"), ("Length[RandomInteger[9,5]]", "5")]),
    f("RandomReal", "RandomReal[{a, b}, n] is a list of n random numbers between a and b; RandomReal[] is one between 0 and 1").args(0, 2).run(Basis::Exact, |cx, a| {
        let (lo, hi) = match a.first() {
            None => (0.0, 1.0),
            Some(r) => {
                let ends = match range(r) {
                    Some((x, y)) => (number(cx, &x)?, number(cx, &y)?),
                    None => (None, None),
                };
                let (Some(x), Some(y)) = ends else { return cx.refuse(Kind::Input, format!("RandomReal needs numbers as limits, not {}", r.text(60).0)) };
                (x, y)
            }
        };
        if !(hi - lo).is_finite() {
            return cx.refuse(Kind::Input, "These limits are too far apart for machine numbers");
        }
        many(cx, a.get(1), 2, move |d| {
            let u = d.unit();
            Expr::real(lo * (1.0 - u) + hi * u)
        })
    }).examples(&[("0<=RandomReal[]<1", "True"), ("Dimensions[RandomReal[{-1,1},{2,3}]]", "{2,3}")]),
    f("RandomComplex", "RandomComplex[{a, b}, n] is a list of n random complex numbers in the rectangle with the corners a and b; RandomComplex[] is one between 0 and 1 + I").args(0, 2).run(Basis::Exact, |cx, a| {
        let ends = match a.first() {
            None => Some((0.into(), Expr::fn2(sym::PLUS, 1.into(), Expr::sym("I")))),
            Some(r) => range(r),
        };
        let mut c = [None; 4];
        if let Some((x, y)) = ends {
            for (k, (part, e)) in [("Re", &x), ("Im", &x), ("Re", &y), ("Im", &y)].into_iter().enumerate() {
                c[k] = number(cx, &Expr::call(part, vec![e.clone()]))?;
            }
        }
        let [Some(p), Some(q), Some(r), Some(s)] = c else { return cx.refuse(Kind::Input, "RandomComplex needs two numbers as corners") };
        if !(r - p).is_finite() || !(s - q).is_finite() {
            return cx.refuse(Kind::Input, "These corners are too far apart for machine numbers");
        }
        let Out::Done(v) = many(cx, a.get(1), 6, move |d| {
            let (u, v) = (d.unit(), d.unit());
            Expr::fn2(sym::PLUS, Expr::real(p * (1.0 - u) + r * u), Expr::fn2(sym::TIMES, Expr::real(q * (1.0 - v) + s * v), Expr::sym("I")))
        })? else { unreachable!() };
        Ok(Out::Eval(v))
    }).examples(&[("0<=Im[RandomComplex[]]<1", "True"), ("Length[RandomComplex[{-1-I,1+I},5]]", "5")]),
    f("RandomPrime", "RandomPrime[{a, b}, n] is a list of n random prime numbers from a to b; RandomPrime[b] is one up to b").args(1, 2).run(Basis::Exact, |cx, a| {
        if let Some(n) = a.get(1) {
            let one = Expr::call("RandomPrime", vec![a[0].clone()]);
            let turns: Vec<Expr> = if n.is_list() { n.args().to_vec() } else { vec![n.clone()] };
            return Ok(Out::Eval(Expr::call("Table", [vec![one], turns.into_iter().map(|n| Expr::list(vec![n])).collect()].concat())));
        }
        let Some((lo, hi)) = range(&a[0]).and_then(|(x, y)| Some((x.as_int()?.clone(), y.as_int()?.clone()))) else {
            return cx.refuse(Kind::Input, format!("RandomPrime needs whole numbers as limits, not {}", a[0].text(60).0));
        };
        let lo = lo.max(2.into());
        if lo > hi {
            return cx.refuse(Kind::Undefined, "There is no prime number in this range");
        }
        let n = &(&hi - &lo) + &Int::from(1);
        let short = n.to_u64().filter(|n| *n <= 2000);
        // One of `b` numbers with b bits is prime on average, so missing all of these has a chance of 1 in 10^40 if there are any
        // as usual. A short range is looked through instead.
        let mut found = vec![];
        for k in 0..short.unwrap_or(150 * hi.bits() as u64) {
            let x = if short.is_some() { &lo + &Int::from(k) } else { &lo + &below(dice(cx), &n) };
            cx.spend(16)?;
            match quod_num::prime::is_prime(&x) {
                Some(true) if short.is_none() => return drawn(cx, Expr::int(x)),
                Some(true) => found.push(x),
                Some(false) => {}
                None => {
                    cx.spend(1)?;
                    return cx.refuse(Kind::Budget, "Whether these large numbers are prime takes too long to find out");
                }
            }
        }
        if found.is_empty() {
            return cx.refuse(Kind::Undefined, if short.is_some() { "There is no prime number in this range" } else { "No prime number was found in this range" });
        }
        let k = dice(cx).below(found.len() as u64) as usize;
        drawn(cx, Expr::int(found.swap_remove(k)))
    }).examples(&[("RandomPrime[{8,12}]", "11"), ("PrimeQ[RandomPrime[10^30]]", "True")]),
    f("RandomChoice", "RandomChoice[list, n] chooses n times from the list; RandomChoice[weights -> list] prefers those with more weight").args(1, 2).run(Basis::Exact, |cx, a| {
        let Some((w, l)) = weighted(cx, &a[0], "RandomChoice")? else { return Ok(Out::Same) };
        if l.is_empty() {
            return cx.refuse(Kind::Undefined, "There is nothing to choose from in an empty list");
        }
        let sums = w.as_deref().map(running);
        many(cx, a.get(1), 2, move |d| match &sums {
            None => l.at(d.below(l.len() as u64) as usize).unwrap(),
            Some(s) => l.at(pick(d, s)).unwrap(),
        })
    }).examples(&[("RandomChoice[{a}]", "a"), ("RandomChoice[{0,1}->{a,b},2]", "{b,b}")]),
    f("RandomSample", "RandomSample[list, n] takes n different elements from the list; RandomSample[list] mixes the list").args(1, 2).run(Basis::Exact, |cx, a| {
        let Some((w, l)) = weighted(cx, &a[0], "RandomSample")? else { return Ok(Out::Same) };
        let most = w.as_ref().map_or(l.len(), |w| w.iter().filter(|w| **w > 0.0).count());
        let n = match a.get(1) {
            None => most,
            Some(n) => match (n.as_i64(), n.args_if(sym::UP_TO).and_then(|v| v.first()?.as_i64())) {
                (_, Some(n)) if n >= 0 => (n as usize).min(most),
                (Some(n), _) if n >= 0 && n as usize <= most => n as usize,
                (Some(n), _) => return cx.refuse(Kind::Input, format!("There are no {n} different elements among {most}")),
                _ => return cx.refuse(Kind::Input, format!("{} is not a number of elements", n.text(60).0)),
            },
        };
        let _room = cx.reserve(16 * l.len() as u64)?;
        cx.spend(l.len() as u64)?;
        let mut at: Vec<usize> = (0..l.len()).collect();
        if let Some(mut w) = w {
            let mut v = vec![];
            for _ in 0..n {
                cx.spend(4 * l.len() as u64)?;
                let k = pick(dice(cx), &running(&w));
                w[k] = 0.0;
                v.push(l.at(k).unwrap());
            }
            return drawn(cx, pack(v));
        }
        for k in 0..n {
            if k % 256 == 0 {
                cx.spend(256 * 8)?;
            }
            let j = k + dice(cx).below((l.len() - k) as u64) as usize;
            at.swap(k, j);
        }
        drawn(cx, pack(at[..n].iter().map(|k| l.at(*k).unwrap()).collect()))
    }).examples(&[("Sort[RandomSample[{3,1,2}]]", "{1,2,3}"), ("Length[RandomSample[Range[9],4]]", "4")]),
    f("SeedRandom", "SeedRandom[n] makes the random numbers that follow the same every time; SeedRandom[] makes them others").attrs(ACTS).args(0, 1).run(Basis::Exact, |cx, a| {
        let s = &mut cx.kernel()?.cx.session;
        let seed = match a.first().map(|n| (n, n.as_int())) {
            None => match s.outside.seed() {
                Some(n) => n,
                None => s.dice.next(),
            },
            Some((_, Some(n))) if !n.is_neg() && n.to_u64().is_some() => {
                s.dice = Dice::new(n.to_u64().unwrap());
                return Ok(Out::Done(Expr::null()));
            }
            Some((e, n)) if n.is_some() || e.as_str().is_some() => e.stable_hash(),
            Some((e, _)) => return cx.refuse(Kind::Input, format!("SeedRandom needs a whole number or a text, not {}", e.text(60).0)),
        };
        s.dice = Dice::new(seed % Dice::MOST);
        Ok(Out::Done(Expr::null()))
    }).examples(&[("(SeedRandom[5];RandomReal[])==(SeedRandom[5];RandomReal[])", "True")]),
];

fn dice<'a>(cx: &'a mut Cx) -> &'a mut Dice {
    &mut cx.st_mut().session.dice
}
/// What was drawn is a sample and proves nothing about what it was drawn from.
fn drawn(cx: &mut Cx, e: Expr) -> R {
    cx.rests_on(Basis::Sampled);
    Ok(Out::Done(e))
}
/// `{a, b}`, or 0 and `b`.
fn range(r: &Expr) -> Option<(Expr, Expr)> {
    match r.is_list() {
        true if r.len() == 2 => Some((r.at(0)?, r.at(1)?)),
        true => None,
        false => Some((0.into(), r.clone())),
    }
}
fn number(cx: &mut Cx, e: &Expr) -> Result<Option<f64>, Stop> {
    if let Some(r) = e.as_rat() {
        return Ok(Some(r.to_f64()).filter(|x| x.is_finite()));
    }
    Ok(cx.value(&Expr::fn1(sym::N, e.clone()))?.as_real().filter(|x| x.is_finite()))
}
fn below(d: &mut Dice, n: &Int) -> Int {
    if let Some(n) = n.to_u64() {
        return Int::from(d.below(n));
    }
    // As many bits as `n` has; what is too large is thrown again.
    let bits = n.bits();
    loop {
        let mut x = Int::from(0);
        for _ in 0..bits.div_ceil(64) {
            x = &x.shl(64) + &Int::from(d.next());
        }
        let x = x.shr(bits.div_ceil(64) * 64 - bits);
        if x < *n {
            return x;
        }
    }
}
/// One of these, or as many as `shape` says, each of the size `size` in words.
fn many(cx: &mut Cx, shape: Option<&Expr>, size: u64, one: impl Fn(&mut Dice) -> Expr) -> R {
    let Some(shape) = shape else {
        let e = one(dice(cx));
        return drawn(cx, e);
    };
    let dims: Option<Vec<usize>> = if shape.is_list() { (0..shape.len()).map(|k| shape.at(k)).collect() } else { Some(vec![shape.clone()]) }
        .and_then(|v: Vec<Expr>| v.iter().map(|n| usize::try_from(n.as_i64()?).ok()).collect());
    let Some(dims) = dims.filter(|d| d.len() <= 16) else { return cx.refuse(Kind::Input, format!("{} does not say how many random values there are to be", shape.text(60).0)) };
    let n = dims.iter().fold(1u64, |n, d| n.saturating_mul(*d as u64));
    let _room = cx.reserve(n.saturating_mul(8 + 8 * size))?;
    cx.spend(n.saturating_mul(8 * size))?;
    let d = dice(cx);
    let mut v: Vec<Expr> = (0..n).map(|_| one(d)).collect();
    for k in dims.iter().skip(1).rev() {
        v = if *k == 0 { vec![] } else { v.chunks(*k).map(|c| pack(c.to_vec())).collect() };
    }
    if n == 0 && dims.len() > 1 {
        let inner = dims[1..].iter().rev().fold(None, |e: Option<Expr>, k| Some(Expr::list(vec![e.unwrap_or_else(|| Expr::from(0)); *k])));
        return drawn(cx, Expr::list(vec![inner.unwrap(); dims[0]]));
    }
    drawn(cx, pack(v))
}
/// The elements, and their weights in `weights -> elements`.
fn weighted(cx: &mut Cx, e: &Expr, name: &str) -> Result<Option<(Option<Vec<f64>>, Expr)>, Stop> {
    if let Some([w, l]) = e.args_if(sym::RULE) {
        if w.is_list() && l.is_list() && w.len() == l.len() {
            let mut v = vec![];
            for k in 0..w.len() {
                match number(cx, &w.at(k).unwrap())? {
                    Some(x) if x >= 0.0 => v.push(x),
                    _ => return cx.refuse(Kind::Input, "Weights are numbers that are not negative"),
                }
            }
            if v.iter().sum::<f64>() > 0.0 || v.is_empty() {
                return Ok(Some((Some(v), l.clone())));
            }
            return cx.refuse(Kind::Input, "At least one weight has to be larger than 0");
        }
        return cx.refuse(Kind::Input, format!("{name} needs one weight for each element, as in {{1, 2}} -> {{a, b}}"));
    }
    match e.is_list() {
        true => Ok(Some((None, e.clone()))),
        // A letter may become a list
        false if cx.is_open(e) => Ok(None),
        false => cx.refuse(Kind::Input, format!("{name} needs a list, and {} is none", e.text(60).0)),
    }
}
fn running(w: &[f64]) -> Vec<f64> {
    let mut s = 0.0;
    w.iter().map(|w| { s += w; s }).collect()
}
fn pick(d: &mut Dice, sums: &[f64]) -> usize {
    let x = d.unit() * sums.last().unwrap();
    let k = sums.partition_point(|s| *s <= x);
    // Rounding may lead past the end; the last one that has a weight is where the sum was reached.
    if k < sums.len() { k } else { sums.partition_point(|s| s < sums.last().unwrap()) }
}
