//! Rounding. What is known only by a decimal is rounded only if no digit that is still unknown can change the result.
use crate::write::{rational, text};
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};

/// `f` of a number that may go on for ever. It is worked out inside narrower and narrower bounds until both ends of them
/// give the same. `finest` is the power of ten of the last digit that matters.
pub fn settle<T: PartialEq>(cx: &mut Cx, x: &Expr, finest: i64, f: impl Fn(&Rat) -> T) -> R<T> {
    if x.as_real().is_some() {
        cx.rests_on(Basis::Machine);
    }
    if x.as_rat().is_some() || x.as_real().is_some() {
        cx.spend(200)?;
        return Ok(f(&rational(cx, x)?));
    }
    cx.rests_on(Basis::Certified);
    let mut digits = 40 + finest.unsigned_abs();
    for _ in 0..8 {
        let v = cx.value(&Expr::call("N", vec![x.clone(), Expr::from(digits as i64)]))?;
        let Node::Dec(r, known) = v.node() else {
            if let Some(r) = v.as_rat() { return Ok(f(&r)) }
            return cx.refuse(No::Input, say!("{x} is not a real number that can be written with digits", x));
        };
        let off = r.abs() * Rat::from(10).pow(1 - *known as i64);
        cx.spend(digits * digits / 16)?;
        let (lo, hi) = (f(&(r - &off)), f(&(r + &off)));
        if lo == hi {
            return Ok(lo);
        }
        digits *= 2;
    }
    cx.refuse(No::Undefined, "The number lies so close to the border between two results that its digits do not settle which one it is")
}
pub const RULES: &[&str] = &["HalfUp", "HalfEven", "HalfDown", "Up", "Down", "Ceiling", "Floor"];
/// To a whole number, by one of the rules.
fn to_whole(x: &Rat, rule: &str) -> Int {
    let floor = x.floor();
    if x.is_int() {
        return floor;
    }
    let up = &floor + &Int::from(1);
    let (near, far) = if x.is_neg() { (&up, &floor) } else { (&floor, &up) };
    let over = (x - &Rat::from(floor.clone())).cmp(&Rat::frac(1, 2));
    let half = |tie: &Int| match over { std::cmp::Ordering::Less => floor.clone(), std::cmp::Ordering::Greater => up.clone(), _ => tie.clone() };
    match rule { "HalfEven" => half(if floor.is_even() { &floor } else { &up }), "HalfDown" => half(near), "Up" => far.clone(), "Down" => near.clone(), "Ceiling" => up, "Floor" => floor, _ => half(far) }
}
fn rule(e: &Expr) -> &str {
    e.as_str().unwrap_or("HalfUp")
}
/// Says what was done with a half, but only where that matters.
fn say_rule(cx: &mut Cx, rule: &str, tie: Option<(String, String)>) {
    match rule {
        "HalfUp" => match tie {
            Some((even, _)) if even.is_empty() => cx.note("It lies exactly in the middle and was rounded away from 0, as at school"),
            Some((even, _)) => cx.note(say!("It lies exactly in the middle and was rounded away from 0, as at school. Halves to the even digit, as banks and computers often round, would give {even}", even)),
            None => cx.note("Rounded to the nearest; a half would go away from 0, as at school"),
        },
        "HalfEven" => cx.note("Rounded to the nearest; a half goes to the even digit"),
        "HalfDown" => cx.note("Rounded to the nearest; a half goes towards 0"),
        "Up" => cx.note("Always rounded away from 0"),
        "Down" => cx.note("Always rounded towards 0"),
        "Ceiling" => cx.note("Always rounded up, towards larger numbers"),
        _ => cx.note("Always rounded down, towards smaller numbers"),
    }
}
/// A number that is a multiple of 10^-places, with all these places.
pub fn fixed(r: &Rat, places: usize) -> String {
    let n = to_whole(&(r * &Rat::from(10).pow(places as i64)), "HalfUp");
    let t = n.abs().to_string();
    let t = if t.len() <= places { "0".repeat(places + 1 - t.len()) + &t } else { t };
    let (a, b) = t.split_at(t.len() - places);
    format!("{}{a}{}{b}", if n.is_neg() { "-" } else { "" }, if places > 0 { "." } else { "" })
}
/// How many places a fraction has behind the point, if they end.
pub fn places(r: &Rat) -> Option<usize> {
    let (mut d, mut most) = (r.den().clone(), 0);
    for p in [2, 5] {
        let mut k = 0;
        loop {
            let (q, rest) = d.divrem(&Int::from(p));
            if !rest.is_zero() || k > 100_000 {
                break;
            }
            d = q;
            k += 1;
        }
        most = most.max(k);
    }
    d.is_one().then_some(most)
}
/// In full, `0.375`; `None` if the digits do not end.
pub fn plain(r: &Rat) -> Option<String> {
    places(r).map(|k| fixed(r, k))
}
/// `x` in steps of 10^-k, and the note about the rule.
fn at_places(cx: &mut Cx, x: &Expr, k: i64, how: &str) -> R<Rat> {
    let (up, down) = (Rat::from(10).pow(k), Rat::from(10).pow(-k));
    let n = settle(cx, x, -k, |r| to_whole(&(r * &up), how))?;
    if x.as_real().is_some() {
        cx.note("The number was taken as it is written. In the memory of the computer it lies a little beside that");
    }
    let tie = rational(cx, x).ok().filter(|_| x.is_number()).map(|r| &r * &up).filter(|r| r.den().to_i64() == Some(2));
    let show = |n: &Int| fixed(&(Rat::from(n.clone()) * &down), k.max(0) as usize);
    let tie = tie.map(|r| (to_whole(&r, "HalfEven"), n.clone())).map(|(e, n)| if e == n { (String::new(), String::new()) } else { (show(&e), String::new()) });
    say_rule(cx, how, tie);
    Ok(Rat::from(n) * down)
}
fn few(cx: &Cx, e: &Expr, least: i64) -> R<i64> {
    match e.as_i64().filter(|n| (least..=1000).contains(n)) { Some(n) => Ok(n), None => cx.refuse(No::Input, say!("The number of places goes from {least} to 1000", least)) }
}
pub fn to(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, how) = (few(cx, &a[1], -1000)?, rule(&a[2]));
    Ok(Out::Done(Expr::rat(at_places(cx, &a[0], k, how)?)))
}
/// A number that shows its zeros: 2.50 is a decimal of three digits, and 2.68 needs no such help and stays exact.
fn zeros_kept(r: Rat, wanted: usize) -> R {
    let bare = r.is_zero() || places(&r).is_none_or(|k| k >= wanted);
    Ok(Out::Done(if bare { Expr::rat(r) } else { let n = wanted as i64 + order(&r) + 1; Expr::dec(r, n.max(1) as u32) }))
}
pub fn written(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, how) = (few(cx, &a[1], 0)?, rule(&a[2]));
    let r = at_places(cx, &a[0], k, how)?;
    zeros_kept(r, k as usize)
}
/// The power of ten of the first digit.
fn order(r: &Rat) -> i64 {
    let r = r.abs();
    let mut k = r.num().to_string().len() as i64 - r.den().to_string().len() as i64;
    while Rat::from(10).pow(k) > r {
        k -= 1;
    }
    while Rat::from(10).pow(k + 1) <= r {
        k += 1;
    }
    k
}
fn significant(cx: &mut Cx, a: &[Expr]) -> R<(Rat, i64, i64)> {
    let (n, how) = (few(cx, &a[1], 1)?, rule(&a[2]));
    if a[0].is_int(0) {
        return cx.refuse(No::Undefined, "0 has no first digit that counts, so it cannot be rounded to significant figures");
    }
    let k = settle(cx, &a[0], 0, order)?;
    let r = at_places(cx, &a[0], n - 1 - k, how)?;
    // 9.99 becomes 10.0 and has one digit more before the point
    let k = order(&r);
    Ok((r, n, k))
}
pub fn to_significant(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::rat(significant(cx, a)?.0)))
}
pub fn written_significant(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, n, k) = significant(cx, a)?;
    if k > n - 1 && n < 30 {
        cx.note(say!("To show which digits count, write {t}", t = scientific(&r, n as usize, k)));
    }
    zeros_kept(r, (n - 1 - k).max(0) as usize)
}
fn scientific(r: &Rat, digits: usize, k: i64) -> String {
    let m = fixed(&(r * &Rat::from(10).pow(-k)), digits - 1);
    format!("{m} × 10^{k}")
}
/// To a multiple of a step: the nearest ten, quarter or 0.05.
fn multiple(cx: &mut Cx, x: &Expr, step: &Expr, how: &str) -> R<Rat> {
    let s = rational(cx, step)?;
    if s <= Rat::zero() {
        return cx.refuse(No::Input, "The step has to be above 0");
    }
    let n = settle(cx, x, -20, |r| to_whole(&(r / &s), how))?;
    let tie = x.as_rat().map(|r| &r / &s).filter(|r| r.den().to_i64() == Some(2)).map(|r| to_whole(&r, "HalfEven")).map(|e| (if e == n { String::new() } else { show(&(Rat::from(e) * &s), &s) }, String::new()));
    say_rule(cx, how, tie);
    Ok(Rat::from(n) * s)
}
/// With as many places as the step has, and thirds as fractions.
fn show(r: &Rat, step: &Rat) -> String {
    places(step).map_or_else(|| r.to_string(), |k| fixed(r, k))
}
pub fn nearest(cx: &mut Cx, a: &[Expr]) -> R {
    let how = rule(&a[2]);
    let r = multiple(cx, &a[0], &a[1], how)?;
    zeros_kept(r, places(&rational(cx, &a[1])?).unwrap_or(0))
}
pub fn amount(cx: &mut Cx, a: &[Expr]) -> R {
    let [v, u] = a[0].args() else { return Ok(Out::Same) };
    let r = multiple(cx, v, &a[1], "HalfUp")?;
    Ok(Out::Done(Expr::call("Quantity", vec![Expr::rat(r), u.clone()])))
}
pub fn up(cx: &mut Cx, a: &[Expr]) -> R {
    let r = multiple(cx, &a[0], &a[1], "Ceiling")?;
    zeros_kept(r, places(&rational(cx, &a[1])?).unwrap_or(0))
}
pub fn down(cx: &mut Cx, a: &[Expr]) -> R {
    let r = multiple(cx, &a[0], &a[1], "Floor")?;
    zeros_kept(r, places(&rational(cx, &a[1])?).unwrap_or(0))
}

// ---------- powers of ten ----------
/// The digits that are shown if the number has no end.
const SHOWN: i64 = 10;
fn mantissa(cx: &mut Cx, x: &Expr) -> R<(Rat, usize, i64)> {
    if x.is_int(0) {
        return Ok((Rat::zero(), 1, 0));
    }
    let k = settle(cx, x, 0, order)?;
    if let Some(p) = rational(cx, x).ok().filter(|_| x.is_number()).and_then(|r| places(&(r * Rat::from(10).pow(-k)))) {
        return Ok((rational(cx, x)?, p + 1, k));
    }
    let up = Rat::from(10).pow(SHOWN - 1 - k);
    let n = settle(cx, x, k - SHOWN, |r| to_whole(&(r * &up), "HalfUp"))?;
    cx.note(say!("Rounded to {n} digits, because the number goes on for ever", n = SHOWN));
    let r = Rat::from(n) / up;
    let k = order(&r);
    Ok((r, SHOWN as usize, k))
}
pub fn notation(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, digits, k) = mantissa(cx, &a[0])?;
    text(scientific(&r, digits, k))
}
pub fn engineering(cx: &mut Cx, a: &[Expr]) -> R {
    const PREFIX: [(&str, i64); 11] = [("pico", -12), ("nano", -9), ("micro", -6), ("milli", -3), ("kilo", 3), ("mega", 6), ("giga", 9), ("tera", 12), ("peta", 15), ("exa", 18), ("femto", -15)];
    let (r, digits, k) = mantissa(cx, &a[0])?;
    let third = k.div_euclid(3) * 3;
    if let Some(p) = PREFIX.iter().find(|p| p.1 == third) {
        cx.note(say!("10^{k} is the prefix {name}", k = third, name = p.0));
    }
    let places = (digits as i64 - 1 - (k - third)).max(0) as usize;
    text(format!("{} × 10^{third}", fixed(&(r * Rat::from(10).pow(-third)), places)))
}
pub fn ordinary(cx: &mut Cx, a: &[Expr]) -> R {
    let r = rational(cx, &a[0])?;
    match plain(&r).filter(|t| t.len() <= 2000) { Some(t) => text(t), None => cx.refuse(No::Unsupported, "Its digits do not end, or there are more than 2000 of them") }
}
/// `MantissaExponent[3.4 10^30]` is {0.34, 31}, as the Wolfram Language has it: the digits lie below 1.
pub fn parts(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, b) = (rational(cx, &a[0])?, a[1].as_i64().unwrap_or(10));
    let (base, mut k, mut m) = (Rat::from(b), 0i64, r.clone());
    cx.spend(200 * (r.num().bits() + r.den().bits()) as u64)?;
    if (r.num().bits() + r.den().bits()) > 20_000 {
        return cx.refuse(No::Unsupported, "This number is too long to be taken apart here");
    }
    while m.abs() >= Rat::one() {
        m = m / &base;
        k += 1;
    }
    while !m.is_zero() && m.abs() * &base < Rat::one() {
        m = m * &base;
        k -= 1;
    }
    let real = a[0].as_real().is_some();
    if real {
        cx.rests_on(Basis::Machine);
    }
    Ok(Out::Done(Expr::list(vec![if real { Expr::real(m.to_f64()) } else { Expr::rat(m) }, Expr::from(k)])))
}
/// How many digits count in a decimal as it was typed.
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("").trim_start_matches('-').to_lowercase();
    let m = t.split('e').next().unwrap_or("").replace(',', "");
    let d = m.replace('.', "");
    let d = d.trim_start_matches('0');
    if d.is_empty() {
        return cx.refuse(No::Undefined, "In 0 no digit counts as the first one");
    }
    let sure = d.trim_end_matches('0').len();
    if m.contains('.') || sure == d.len() {
        cx.note("Zeros in front do not count; zeros between other digits do, and so do zeros at the end behind a point");
        return Ok(Out::Done(Expr::from(d.len() as i64)));
    }
    cx.note(say!("Zeros at the end of a whole number do not count unless somebody says so. Here it could be up to {most}: write the number with a power of ten to show which is meant", most = d.len()));
    Ok(Out::Done(Expr::from(sure as i64)))
}

// ---------- fractions near a number ----------
/// The fraction nearest to `x` with a denominator up to `most`, from the continued fraction of `x`.
pub fn near(x: &Rat, most: &Int) -> Rat {
    if x.den() <= most {
        return x.clone();
    }
    let (mut p, mut q) = ((Int::from(0), Int::from(1)), (Int::from(1), Int::from(0)));
    let (mut n, mut d) = (x.num().clone(), x.den().clone());
    loop {
        let (a, rest) = n.div_floor(&d);
        let next = &q.0 + &(&a * &q.1);
        if next > *most {
            break;
        }
        (p, q) = ((p.1.clone(), &p.0 + &(&a * &p.1)), (q.1.clone(), next));
        (n, d) = (d, rest);
    }
    let k = (most - &q.0).divrem(&q.1).0;
    let one = Rat::new(&p.0 + &(&k * &p.1), &q.0 + &(&k * &q.1));
    let two = Rat::new(p.1, q.1);
    if (&two - x).abs() <= (&one - x).abs() { two } else { one }
}
pub fn fraction(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(most) = a[1].as_int().filter(|n| !n.is_neg() && !n.is_zero() && n.bits() < 200) else { return cx.refuse(No::Input, "The largest denominator is a whole number from 1 on") };
    let r = settle(cx, &a[0], -(most.to_string().len() as i64 * 2), |x| near(x, most))?;
    let off = cx.value(&Expr::call("N", vec![Expr::call("Abs", vec![Expr::call("Subtract", vec![a[0].clone(), Expr::rat(r.clone())])])]))?;
    if off.is_int(0) || off.as_real() == Some(0.0) {
        cx.note("This is the number itself");
    } else if let Some(x) = off.as_real() {
        cx.note(say!("It is off by about {x}", x = format!("{x:.1e}").parse::<f64>().unwrap_or(x)));
    }
    Ok(Out::Done(Expr::rat(r)))
}
