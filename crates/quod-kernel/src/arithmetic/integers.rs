//! Whole numbers: rounding, remainders, divisors, factorials, and the greatest of several numbers.
use super::arith::{plus, split, times};
use super::digits::{self, Constant};
use super::number::{C, N};
use crate::registry::Out;
use crate::{Cx, Kind, Stop};
use quod_code::{Elementary, Numeric};
use quod_expr::{flag, sym, Expr, Sym};
use quod_num::{ComplexBall, Int, Iv, Rat, RealBall};

type R = Result<Out, Stop>;

// ---------- numbers ----------
fn step(x: &RealBall, f: fn(&Rat) -> Int) -> RealBall {
    let Some((a, b)) = x.bounds() else { return RealBall::unknown() };
    let (a, b) = (f(&a), f(&b));
    if a == b { RealBall::int(&a) } else { RealBall::interval(&a.into(), &b.into()) }
}
fn floor(r: &Rat) -> Int {
    r.floor()
}
fn ceiling(r: &Rat) -> Int {
    -(-r).floor()
}
fn truncate(r: &Rat) -> Int {
    if r.is_neg() { ceiling(r) } else { floor(r) }
}
/// The whole number that `f` gives everywhere in `x`. As a ball it would be rounded to the digits that are worked with.
fn same(x: &RealBall, f: fn(&Rat) -> Int) -> Option<Int> {
    x.bounds().map(|(a, b)| (f(&a), f(&b))).filter(|(a, b)| a == b).map(|p| p.0)
}
/// Halves go to the even neighbour.
fn round(r: &Rat) -> Int {
    let two = r * &Rat::from(2);
    if two.is_int() && !r.is_int() {
        let f = r.floor();
        return if f.is_even() { f } else { f + Int::ONE };
    }
    (r + &Rat::frac(1, 2)).floor()
}
pub(super) static FLOOR: Elementary = Elementary::new("Floor", f64::floor).iv(|x| x.floor()).ball(|x| step(x, floor)).complex_ball(|z| on_line(z, floor));
pub(super) static CEILING: Elementary = Elementary::new("Ceiling", |x| x.ceil() + 0.0).iv(|x| x.ceil()).ball(|x| step(x, ceiling)).complex_ball(|z| on_line(z, ceiling));
pub(super) static ROUND: Elementary = Elementary::new("Round", |x| x.round_ties_even() + 0.0).ball(|x| step(x, round)).complex_ball(|z| on_line(z, round));
pub(super) static TRUNCATE: Elementary = Elementary::new("IntegerPart", |x| x.trunc() + 0.0).ball(|x| step(x, truncate)).complex_ball(|z| on_line(z, truncate));
fn on_line(z: &ComplexBall, f: fn(&Rat) -> Int) -> ComplexBall {
    // The real and the imaginary part each for itself.
    ComplexBall { re: step(&z.re, f), im: step(&z.im, f) }
}
/// `Mod[m, n]` with the sign of `n`.
pub(super) struct Remainder;
impl Numeric for Remainder {
    fn name(&self) -> &str {
        "Mod"
    }
    fn real(&self, x: &[f64]) -> f64 {
        let (m, n) = (x[0], x[1]);
        let r = m % n;
        let r = if r != 0.0 && (r < 0.0) != (n < 0.0) { r + n } else { r + 0.0 };
        // Below that a machine number has fewer digits.
        if r.is_subnormal() { f64::NAN } else { r }
    }
    fn ball(&self, x: &[RealBall]) -> Option<RealBall> {
        if let (Some((a, b)), Some((c, d))) = (x[0].bounds(), x[1].bounds()) {
            if a == b && c == d && !c.is_zero() {
                return Some(RealBall::rat(&(&a - &(&c * &Rat::from((&a / &c).floor())))));
            }
        }
        let q = step(&(&x[0] / &x[1]), floor);
        q.as_int().map(|_| &x[0] - &(&x[1] * &q))
    }
    fn iv(&self, x: &[Iv]) -> Option<Iv> {
        let q = x[0].div(x[1]).floor();
        (q.lo() == q.hi()).then(|| x[0].sub(x[1].mul(q)))
    }
    fn complex_ball(&self, x: &[ComplexBall]) -> Option<ComplexBall> {
        if x.iter().all(|z| z.is_real()) { self.ball(&[x[0].re.clone(), x[1].re.clone()]).map(ComplexBall::from) } else { None }
    }
}
pub(super) static MOD: Remainder = Remainder;
/// The factorial: `Gamma[x + 1]`.
pub(super) static FACTORIAL: Elementary = Elementary::new("Factorial", |x| quod_num::iv::gamma(x + 1.0)).iv(|x| x.add(1.0.into()).gamma()).ball(|x| gamma(&x.add_i(1).into()).re).complex_ball(|z| gamma(&z.add_i(1)));
pub(super) static GAMMA: Elementary = Elementary::new("Gamma", quod_num::iv::gamma).iv(|x| x.gamma()).ball(|x| gamma(&x.clone().into()).re).complex_ball(gamma);
fn gamma(z: &ComplexBall) -> ComplexBall {
    quod_special::enclose("Gamma", std::slice::from_ref(z)).unwrap_or(ComplexBall::unknown())
}

// ---------- values ----------
/// The number, when the argument is one written out and real.
fn number(e: &Expr) -> Option<N> {
    C::of(e).filter(|c| c.is_real()).map(|c| c.re)
}
/// Floor, Ceiling, Round, IntegerPart and FractionalPart.
pub(super) fn rounded(cx: &mut Cx, h: Sym, a: &[Expr]) -> R {
    let x = &a[0];
    if let [x, y] = a {
        // To multiples of y.
        let q = Expr::fn2(sym::TIMES, x.clone(), Expr::fn2(sym::POWER, y.clone(), Expr::from(-1)));
        return Ok(Out::Eval(Expr::fn2(sym::TIMES, y.clone(), Expr::fn1(h, q))));
    }
    let f = match h.name() {
        "Floor" => floor,
        "Ceiling" => ceiling,
        "Round" => round,
        _ => truncate,
    };
    match number(x) {
        Some(N::Exact(r)) => return Ok(Out::Done(Expr::int(f(&r)))),
        Some(N::Real(v)) if v.is_finite() => {
            cx.machine();
            return Ok(Out::Done(Expr::int(f(&Rat::from_f64(v).unwrap()))));
        }
        Some(N::Dec(r, d)) => {
            let e = r.abs() / Rat::from(Int::from(10).pow(d as u64));
            let (p, q) = (f(&(&r - &e)), f(&(&r + &e)));
            return if p == q { Ok(Out::Done(Expr::int(p))) } else { cx.refuse(Kind::Undefined, "The digits of this number do not say which whole number it is. Start with more digits, as in N[expr, 50]") };
        }
        _ => {}
    }
    if x.is(sym::INFINITY) || split(x).1.is(sym::INFINITY) && split(x).0.is(-1) {
        return Ok(Out::Done(x.clone()));
    }
    if let Some(c) = Constant::new(cx, x) {
        // Floor[Pi 10^20]: with enough digits the bounds agree, unless it is a whole number itself.
        for bits in [80, 200, 600, 2000] {
            cx.spend(1)?;
            let Some(z) = c.enclose(bits) else { continue };
            if z.im.sign().is_some_and(|s| s != 0) {
                let part = |p| Expr::fn1(h, super::elementary::call(p, x.clone()));
                return Ok(Out::Eval(Expr::fn2(sym::PLUS, part("Re"), Expr::fn2(sym::TIMES, Expr::symbol(sym::I), part("Im")))));
            }
            if !z.is_real() {
                continue;
            }
            if let Some(n) = same(&z.re, f) {
                return Ok(Out::Done(Expr::int(n)));
            }
            if bits >= 200 {
                let n = Expr::int(round(&z.re.mid_rat().unwrap_or(Rat::zero())));
                if quod_check::equal(x, &n).is_some() {
                    return Ok(Out::Done(n));
                }
            }
        }
        return Ok(Out::Same);
    }
    if cx.decide(&Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::INTEGERS))) == Some(true) {
        return Ok(Out::Done(x.clone()));
    }
    if matches!(h.name(), "Floor" | "Ceiling") {
        if let Some(n) = cx.whole_part(x, h == sym::CEILING) {
            return Ok(Out::Done(Expr::int(n)));
        }
    }
    // Whole terms go out of Floor, Ceiling and Round: Round[x + 1] is not 1 + Round[x] for x = 1/2, but the others are.
    if let Some(v) = x.args_if(sym::PLUS).filter(|_| matches!(h.name(), "Floor" | "Ceiling")) {
        let mut out = vec![];
        let mut stay = vec![];
        for t in v {
            if cx.decide(&Expr::fn2(sym::ELEMENT, t.clone(), Expr::symbol(sym::INTEGERS))) == Some(true) { out.push(t.clone()) } else { stay.push(t.clone()) }
        }
        if !out.is_empty() {
            out.push(Expr::fn1(h, plus(cx, &stay)?));
            return Ok(Out::Eval(Expr::of(sym::PLUS, out)));
        }
    }
    Ok(Out::Same)
}
/// `Mod[m, n]` and `Mod[m, n, d]`, with exact numbers, decimals and constants.
pub(super) fn modulo(cx: &mut Cx, a: &[Expr]) -> R {
    if let [m, n, d] = a {
        let x = Expr::fn2(sym::PLUS, m.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), d.clone()));
        return Ok(Out::Eval(Expr::fn2(sym::PLUS, d.clone(), Expr::fn2(sym::MOD, x, n.clone()))));
    }
    let (m, n) = (&a[0], &a[1]);
    if n.is_int(0) {
        return Ok(Out::Done(Expr::symbol(sym::INDETERMINATE)));
    }
    if let (Some(p), Some(q)) = (m.as_i64(), n.as_i64()) {
        // The loops of programs come here.
        if let Some(r) = p.checked_rem_euclid(q) {
            return Ok(Out::Done(Expr::from(if q < 0 && r != 0 { r + q } else { r })));
        }
    }
    if let (Some(p), Some(q)) = (m.as_rat(), n.as_rat()) {
        cx.spend(Int::mul_cost(p.num().bits() as u64 + p.den().bits() as u64, q.num().bits() as u64 + q.den().bits() as u64))?;
        let k = Rat::from((&p / &q).floor());
        return Ok(Out::Done(Expr::rat(&p - &(&k * &q))));
    }
    if [m, n].iter().any(|e| e.as_real().is_some()) && [m, n].iter().all(|e| number(e).is_some()) {
        // The kernel does it with machine numbers.
        return Ok(Out::Same);
    }
    if m == n {
        cx.needs(m, &[])?;
        cx.need(Expr::fn2(sym::UNEQUAL, n.clone(), Expr::from(0)))?;
        return Ok(Out::Done(Expr::from(0)));
    }
    if digits::is_constant(cx, m) && digits::is_constant(cx, n) {
        let q = Expr::fn2(sym::TIMES, m.clone(), Expr::fn2(sym::POWER, n.clone(), Expr::from(-1)));
        let k = cx.value(&Expr::fn1(sym::FLOOR, q))?;
        if k.as_int().is_some() {
            let t = times(cx, &[Expr::from(-1), k, n.clone()])?;
            return Ok(Out::Done(plus(cx, &[m.clone(), t])?));
        }
        return Ok(Out::Same);
    }
    // Multiples of n go: Mod[x + 3, 2] = Mod[1 + x, 2], and Mod[2 k, 2] = 0 for a whole number k.
    if let Some(q) = n.as_rat() {
        let v = m.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(m));
        let mut out = vec![];
        for t in v {
            let (k, r) = split(t);
            let Some(k) = k.as_rat() else { return Ok(Out::Same) };
            let whole = r.is_int(1) || cx.decide(&Expr::fn2(sym::ELEMENT, r.clone(), Expr::symbol(sym::INTEGERS))) == Some(true);
            if !whole {
                out.push(t.clone());
                continue;
            }
            let j = Rat::from((k / &q).floor());
            out.push(times(cx, &[Expr::rat(k - &(&j * &q)), r])?);
        }
        let x = plus(cx, &out)?;
        if x != *m {
            return Ok(Out::Eval(Expr::fn2(sym::MOD, x, n.clone())));
        }
        // What is assumed may leave one remainder.
        if q > Rat::zero() && cx.decide(&Expr::of(sym::AND, vec![Expr::fn2(sym::LESS_EQUAL, 0.into(), m.clone()), Expr::fn2(sym::LESS, m.clone(), n.clone())])) == Some(true) {
            return Ok(Out::Done(m.clone()));
        }
        if let (Some(q @ 2..=50), Some(true)) = (n.as_i64(), cx.decide(&Expr::fn2(sym::ELEMENT, m.clone(), Expr::symbol(sym::INTEGERS)))) {
            for k in 0..q {
                let t = Expr::fn2(sym::TIMES, Expr::frac(1, q), plus(cx, &[m.clone(), (-k).into()])?);
                if cx.decide(&Expr::fn2(sym::ELEMENT, t, Expr::symbol(sym::INTEGERS))) == Some(true) {
                    return Ok(Out::Done(k.into()));
                }
            }
        }
    }
    Ok(Out::Same)
}
pub(super) fn quotient(cx: &mut Cx, a: &[Expr]) -> R {
    if a[1].is_int(0) {
        return Ok(Out::Done(Expr::symbol(if a[0].is_int(0) { sym::INDETERMINATE } else { sym::COMPLEX_INFINITY })));
    }
    if let [Some(m), Some(n)] = [&a[0], &a[1]].map(Expr::as_int).as_slice() {
        if a.len() == 2 {
            cx.spend(Int::mul_cost(m.bits() as u64 / 64 + 1, n.bits() as u64 / 64 + 1).saturating_mul(4))?;
            return Ok(Out::Done(Expr::int(m.div_floor(n).0)));
        }
    }
    let x = if a.len() == 3 { Expr::fn2(sym::PLUS, a[0].clone(), Expr::fn2(sym::TIMES, Expr::from(-1), a[2].clone())) } else { a[0].clone() };
    if !a.iter().all(|x| digits::is_constant(cx, x)) {
        return Ok(Out::Same);
    }
    Ok(Out::Eval(Expr::fn1(sym::FLOOR, Expr::fn2(sym::TIMES, x, Expr::fn2(sym::POWER, a[1].clone(), Expr::from(-1))))))
}
/// The greatest and the least of numbers, and a number without its whole part.
pub(super) struct Exactly {
    pub name: &'static str,
    real: fn(&[f64]) -> f64,
    ball: fn(&[RealBall]) -> Option<RealBall>,
    iv: fn(&[Iv]) -> Option<Iv>,
}
impl Numeric for Exactly {
    fn name(&self) -> &str {
        self.name
    }
    fn real(&self, x: &[f64]) -> f64 {
        if x.is_empty() || x.iter().any(|x| x.is_nan()) {
            return f64::NAN;
        }
        // Below that a machine number has fewer digits.
        Some((self.real)(x)).filter(|y| !y.is_subnormal()).unwrap_or(f64::NAN)
    }
    fn ball(&self, x: &[RealBall]) -> Option<RealBall> {
        (self.ball)(x)
    }
    fn iv(&self, x: &[Iv]) -> Option<Iv> {
        (self.iv)(x)
    }
    fn complex_ball(&self, x: &[ComplexBall]) -> Option<ComplexBall> {
        let x: Vec<RealBall> = x.iter().map(|z| z.is_real().then(|| z.re.clone())).collect::<Option<_>>()?;
        self.ball(&x).map(ComplexBall::from)
    }
}
fn fraction(x: &[RealBall]) -> Option<RealBall> {
    let (a, b) = x[0].bounds()?;
    let t = truncate(&a);
    if a == b { Some(RealBall::rat(&(&a - &Rat::from(t)))) } else { (t == truncate(&b)).then(|| &x[0] - &RealBall::int(&t)) }
}
/// The interval between the greatest of the lower ends and the greatest of the upper ones.
fn greatest(x: &[RealBall]) -> Option<RealBall> {
    let ends: Vec<(Rat, Rat)> = x.iter().map(|b| b.bounds()).collect::<Option<_>>()?;
    let (lo, hi) = (ends.iter().map(|e| &e.0).max()?, ends.iter().map(|e| &e.1).max()?);
    // One that lies above all others is the value itself, with all its digits.
    let alone = |k: usize| ends.iter().enumerate().all(|(j, e)| j == k || e.1 <= ends[k].0);
    Some((0..x.len()).find(|k| alone(*k)).map_or_else(|| RealBall::interval(lo, hi), |k| x[k].clone()))
}
pub(super) static MAX: Exactly = Exactly { name: "Max", real: |x| x.iter().copied().fold(f64::NEG_INFINITY, f64::max), ball: greatest, iv: |x| x.iter().copied().reduce(|a, b| a.max(b)) };
pub(super) static MIN: Exactly = Exactly {
    name: "Min",
    real: |x| x.iter().copied().fold(f64::INFINITY, f64::min),
    ball: |x| greatest(&x.iter().map(|b| -b.clone()).collect::<Vec<_>>()).map(|b| -b),
    iv: |x| x.iter().copied().reduce(|a, b| a.min(b)),
};
pub(super) static FRACTION: Exactly = Exactly { name: "FractionalPart", real: |x| x[0].fract() + 0.0, ball: fraction, iv: |_| None };
/// Max and Min, over numbers, lists and names.
pub(super) fn extreme(cx: &mut Cx, a: &[Expr], max: bool) -> R {
    let h = if max { sym::MAX } else { sym::MIN };
    let mut v = vec![];
    let mut todo: Vec<Expr> = a.iter().rev().cloned().collect();
    while let Some(e) = todo.pop() {
        cx.spend(4)?;
        if let Some(x) = e.args_if(h) {
            todo.extend(x.iter().rev().cloned());
        } else if e.is_list() {
            todo.extend((0..e.len()).rev().filter_map(|k| e.at(k)));
        } else if let Some(x) = e.as_assoc() {
            cx.spend(4 * x.len() as u64)?;
            let values: Vec<Expr> = x.iter().map(|p| p.1.clone()).collect();
            todo.extend(values.into_iter().rev());
        } else {
            v.push(e);
        }
    }
    let inf = |up: bool| if up { Expr::symbol(sym::INFINITY) } else { Expr::fn2(sym::TIMES, Expr::from(-1), Expr::symbol(sym::INFINITY)) };
    if v.iter().any(|e| e.is(sym::INDETERMINATE) || e.is(sym::COMPLEX_INFINITY)) {
        return Ok(Out::Done(Expr::symbol(sym::INDETERMINATE)));
    }
    if let Some(e) = v.iter().find(|e| C::of(e).is_some_and(|c| !c.is_real()) || e.as_str().is_some() || e.is(sym::TRUE) || e.is(sym::FALSE) || e.is(sym::NULL)) {
        return cx.refuse(Kind::Input, format!("{} is no real number, so there is no greatest or least here", e.text(60).0));
    }
    // A picture, a graph, a relation: handed back it would look like the greatest of its numbers
    if let Some(e) = v.iter().find(|e| cx.is_form(e)) {
        return cx.refuse(Kind::Input, format!("{} is no number, so it has no greatest or least", e.text(60).0));
    }
    if v.contains(&inf(max)) {
        return Ok(Out::Done(inf(max)));
    }
    v.retain(|e| *e != inf(!max));
    // Numbers first, which is one pass; then the rest, against each other.
    let mut best: Option<Expr> = None;
    let (mut names, mut seen): (Vec<Expr>, _) = (vec![], std::collections::HashSet::new());
    for e in v {
        if N::of(&e).is_none() {
            if seen.insert(e.clone()) {
                names.push(e);
            }
            continue;
        }
        let keep = best.as_ref().is_some_and(|b| super::arith::compare(cx, b, &e).is_some_and(|o| if max { o.is_ge() } else { o.is_le() }));
        if !keep {
            best = Some(e);
        }
    }
    names.extend(best);
    // Among very many names nobody expects them to be compared.
    let (mut out, names) = if names.len() > 60 { (names, vec![]) } else { (vec![], names) };
    for e in names {
        let mut fits = true;
        let mut k = 0;
        while k < out.len() {
            let ge = Expr::fn2(if max { sym::GREATER_EQUAL } else { sym::LESS_EQUAL }, out[k].clone(), e.clone());
            match cx.decide(&ge) {
                Some(true) => {
                    fits = false;
                    cx.needs(&e, &[])?;
                    break;
                }
                Some(false) => {
                    let gone = out.remove(k);
                    cx.needs(&gone, &[])?;
                }
                None => k += 1,
            }
        }
        if fits {
            out.push(e);
        }
    }
    out.sort_by(quod_expr::cmp);
    Ok(match out.len() {
        0 => Out::Done(inf(!max)),
        1 => Out::Done(out.remove(0)),
        _ if out == a => Out::Same,
        _ => Out::Done(Expr::of(h, out)),
    })
}
/// GCD and LCM of whole numbers and fractions.
pub(super) fn divisors(cx: &mut Cx, a: &[Expr], gcd: bool) -> R {
    let Some(v) = a.iter().map(|e| e.as_rat()).collect::<Option<Vec<Rat>>>() else { return Ok(Out::Same) };
    if v.is_empty() {
        return Ok(Out::Done(Expr::from(if gcd { 0 } else { 1 })));
    }
    let (mut n, mut d) = (Int::from(if gcd { 0 } else { 1 }), Int::from(if gcd { 1 } else { 0 }));
    for r in v {
        let r = r.abs();
        if !gcd && r.is_zero() {
            return Ok(Out::Done(Expr::from(0)));
        }
        cx.spend(4)?;
        let g = |cx: &Cx, a: &Int, b: &Int| cx.afford(a.try_gcd(b));
        let l = |cx: &Cx, a: &Int, b: &Int| Ok::<Int, Stop>(cx.afford((a / &g(cx, a, b)?).try_mul(b))?);
        (n, d) = if gcd { (g(cx, &n, r.num())?, l(cx, &d, r.den())?) } else { (l(cx, &n, r.num())?, g(cx, &d, r.den())?) };
    }
    Ok(Out::Done(Expr::rat(Rat::new(n, d))))
}
/// `n!` and `n!!` with room asked for first.
fn product(cx: &mut Cx, n: u64, by: u64) -> Result<Int, Stop> {
    let bits = (n / by).saturating_mul(64 - n.leading_zeros() as u64);
    let _room = cx.reserve(bits / 8)?;
    cx.spend(Int::mul_cost(bits / 2, bits / 2).saturating_mul(2))?;
    // Halving keeps both factors of a product alike in size.
    let mut parts: Vec<Int> = (1..=n).rev().step_by(by as usize).map(|k| Int::from(k as i64)).collect();
    while parts.len() > 1 {
        parts = parts.chunks(2).map(|c| if let [a, b] = c { a.try_mul(b) } else { Some(c[0].clone()) }).collect::<Option<Vec<Int>>>().map_or_else(|| cx.afford(None), Ok)?;
    }
    Ok(parts.pop().unwrap_or(Int::ONE))
}
const LARGEST: u64 = 100_000_000;
/// Factorial, and Gamma for whole numbers and halves.
pub(super) fn factorial(cx: &mut Cx, a: &[Expr], shift: i64) -> R {
    let x = &a[0];
    if x.is(sym::INFINITY) {
        return Ok(Out::Done(x.clone()));
    }
    let Some(r) = x.as_rat() else {
        if x.as_real().is_some_and(|x| x < 0.0 && x.fract() == 0.0 && x + shift as f64 <= -1.0) {
            return Ok(Out::Done(Expr::symbol(sym::COMPLEX_INFINITY)));
        }
        return Ok(Out::Same);
    };
    // Gamma[n] is (n - 1)!
    let r = r + Rat::from(shift);
    if r.is_int() {
        if r.is_neg() {
            return Ok(Out::Done(Expr::symbol(sym::COMPLEX_INFINITY)));
        }
        let Some(n) = r.num().to_u64().filter(|n| *n <= LARGEST) else { return cx.refuse(Kind::Budget, "This factorial is too large to write down") };
        let _room = cx.reserve(n.saturating_mul(64 - n.leading_zeros() as u64) / 8)?;
        return Ok(Out::Done(Expr::int(cx.afford(Int::try_factorial(n))?)));
    }
    if *r.den() != Int::from(2) {
        return Ok(Out::Same);
    }
    // Gamma[1/2 + k] = Sqrt[Pi] (2k - 1)!!/2^k, and for negative k the reciprocal.
    let k = (&r + &Rat::frac(1, 2)).num().clone();
    let Some(k) = k.to_i64().filter(|k| k.unsigned_abs() < 1_000_000) else { return cx.refuse(Kind::Budget, "This factorial is too large to write down") };
    let m = k.unsigned_abs();
    let odd = if m == 0 { Int::ONE } else { product(cx, 2 * m - 1, 2)? };
    let two = Int::from(2).pow(m);
    let c = if k >= 0 { Rat::new(odd, two) } else { Rat::new(if m % 2 == 1 { -two } else { two }, odd) };
    let root = Expr::fn2(sym::POWER, Expr::symbol(sym::PI), Expr::frac(1, 2));
    Ok(Out::Done(super::complex::scaled(cx, &root, &c)?))
}
pub(super) fn factorial2(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_i64() {
        Some(-1 | 0) => Ok(Out::Done(Expr::from(1))),
        Some(n) if n > 0 && n as u64 <= LARGEST => Ok(Out::Done(Expr::int(product(cx, n as u64, 2)?))),
        _ => Ok(Out::Same),
    }
}
/// `Binomial[n, k]` for a whole number `k`: a polynomial in `n`.
pub(super) fn binomial(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k) = (&a[0], &a[1]);
    let Some(j) = k.as_int() else { return Ok(Out::Same) };
    if let Some(m) = n.as_int() {
        if !m.is_neg() {
            if j.is_neg() || j > m {
                return Ok(Out::Done(Expr::from(0)));
            }
            let other = m - j;
            let Some(j) = (if other < *j { other } else { j.clone() }).to_u64().filter(|j| *j <= LARGEST) else { return cx.refuse(Kind::Budget, "This binomial coefficient is too large to write down") };
            let bits = j.saturating_mul(m.bits() as u64);
            let _room = cx.reserve(bits / 8)?;
            return Ok(Out::Done(Expr::int(cx.afford(Int::try_binomial(m, j))?)));
        }
        if j.is_neg() {
            // Binomial[n, k] = Binomial[n, n - k] is what is left of the definition here.
            if j > m {
                return Ok(Out::Done(Expr::from(0)));
            }
            return Ok(Out::Eval(Expr::call("Binomial", vec![n.clone(), Expr::int(m - j)])));
        }
    }
    if j.is_neg() {
        return Ok(if n.as_rat().is_some() { Out::Done(Expr::from(0)) } else { Out::Same });
    }
    let Some(j) = j.to_i64().filter(|j| *j <= 20 || n.as_rat().is_some() && *j < 10_000) else { return Ok(Out::Same) };
    if j == 0 {
        cx.needs(n, &[])?;
        return Ok(Out::Done(Expr::from(1)));
    }
    if n.as_rat().is_none() && j > 1 && !digits::is_constant(cx, n) {
        return Ok(Out::Same);
    }
    let mut v = vec![Expr::rat(Rat::new(Int::ONE, Int::factorial(j as u64)))];
    for i in 0..j {
        v.push(plus(cx, &[n.clone(), Expr::from(-i)])?);
    }
    Ok(Out::Done(times(cx, &v)?))
}
/// For long numbers the test is not a proof, but no exception is known. A proof is looked for where it is cheap.
pub(super) fn sure(cx: &mut Cx, p: &Int) {
    if !quod_num::prime::is_provable_range(p) && (p.bits() > 256 || quod_num::prime::certify(p) != Some(true)) {
        cx.rests_on(crate::Basis::Sampled);
    }
}
pub(super) fn is_prime(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_int() else { return Ok(Out::Done(Expr::bool(false))) };
    // As in Wolfram, -7 is a prime number too.
    let p = quod_num::prime::is_prime(&n.abs());
    cx.spend(1)?;
    match p {
        Some(b) => {
            if b {
                sure(cx, &n.abs());
            }
            Ok(Out::Done(Expr::bool(b)))
        }
        None => cx.refuse(Kind::Budget, "Whether this number is prime could not be found out"),
    }
}
/// Is it a number of this kind, as it stands? Names are none, and whole numbers were looked at before by `is_prime`.
pub(super) fn is_number(cx: &Cx, a: &[Expr], h: &str) -> bool {
    let x = &a[0];
    match h {
        "EvenQ" => x.as_int().is_some_and(|n| n.is_even()),
        "OddQ" => x.as_int().is_some_and(|n| !n.is_even()),
        "IntegerQ" => x.as_int().is_some(),
        "PrimeQ" => false,
        "NumberQ" => C::of(x).is_some(),
        _ => C::of(x).is_some() || x.flags() & flag::INFINITE == 0 && digits::is_constant(cx, x),
    }
}
