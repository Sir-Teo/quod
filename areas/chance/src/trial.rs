//! Experiments as values: tries that succeed or not, the sum of some dice, a draw from a bag, birthdays. For each the exact
//! chance of an event, how all outcomes are spread, and the same thing tried many times with random numbers.
use crate::exact::*;
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// What fractions are worked out with in full. Beyond that the answer is a machine number.
const FULL: u64 = 1500;
pub enum Trial {
    Tries(u64, Rat),
    Dice(u64, u64),
    Bag(Vec<(String, u64)>, u64, bool),
    Days(u64, u64),
}
pub fn trial(e: &Expr) -> Option<Trial> {
    let n = |e: &Expr| e.as_i64().and_then(|n| u64::try_from(n).ok());
    Some(match (e.head_name()?, e.args()) {
        ("Tries", [k, p]) => Trial::Tries(n(k).filter(|n| (1..=1_000_000_000).contains(n))?, p.as_rat().filter(|_| is_chance(p))?),
        ("DiceTotal", [k, d]) => Trial::Dice(n(k).filter(|n| (1..=100).contains(n))?, n(d).filter(|d| (2..=1000).contains(d))?),
        ("BagDraw", [b, k, back]) if is_bag(b) => {
            let v: Vec<(String, u64)> = b.args().iter().filter_map(|r| r.args_of("Rule")).filter_map(|r| Some((r[0].as_str()?.to_string(), n(&r[1])?))).collect();
            let (all, back, k) = (v.iter().map(|x| x.1).sum::<u64>(), if back.is_sym("True") { true } else if back.is_sym("False") { false } else { return None }, n(k).filter(|k| (1..=2000).contains(k))?);
            if all == 0 || !back && k > all { return None }
            Trial::Bag(v, k, back)
        }
        ("Birthdays", [k, d]) => Trial::Days(n(k).filter(|n| (1..=1_000_000).contains(n))?, n(d).filter(|d| (1..=1_000_000).contains(d))?),
        _ => return None,
    })
}
pub fn is(e: &Expr) -> bool {
    trial(e).is_some()
}
pub fn is_event(e: &Expr) -> bool {
    is_count(e) || is_drawn(e) || e.as_str() == Some("shared")
}
pub fn said(e: &Expr) -> String {
    match trial(e) {
        Some(Trial::Tries(n, p)) => format!("{n} {} with a chance of {} each", if n == 1 { "try" } else { "tries" }, percent(p.to_f64())),
        Some(Trial::Dice(n, d)) => format!("the sum of {}", dice_said(&Expr::call("DiceSet", vec![Expr::from(n as i64), Expr::from(d as i64)]))),
        Some(Trial::Bag(_, n, back)) => format!("{n} from {}{}", bag_said(&e.args()[0]), if back { ", each put back" } else { "" }),
        Some(Trial::Days(n, _)) => format!("the birthdays of {n} people"),
        None => e.to_string(),
    }
}
fn rat(a: &Int, b: &Int) -> Rat {
    Rat::new(a.clone(), b.clone())
}
/// From here to there, within what can happen.
fn limits(cx: &Cx, e: &Expr, lo: u64, hi: u64) -> R<Option<(u64, u64)>> {
    let (a, b) = match (span(e), e.as_str()) { (Some((a, b)), _) => (a as u64, b.map_or(hi, |b| b as u64)), (_, Some("all")) => (hi, hi), _ => return cx.refuse(No::Input, "This event does not belong to this experiment") };
    Ok(Some((a.max(lo), b.min(hi))).filter(|(a, b)| a <= b))
}
fn add(v: &[Int]) -> Int {
    v.iter().fold(Int::from(0), |a, b| &a + b)
}
/// The fraction as well if it can be read, for the page shows 5/16 as 0.3125.
pub fn exactly(cx: &mut Cx, p: &Rat) {
    let lead = if p.is_int() || p.den().bits() > 40 { String::new() } else { format!("{p} = ") };
    // Only here it is known that nothing was rounded
    if p.is_int() { return cx.note(if p.is_zero() { "This cannot happen" } else { "This always happens" }) }
    told(cx, tens(p), tens(&(&Rat::one() - p)), lead);
}
/// A machine number: what it shows as 0 or as 1 may still be something between them.
pub fn note(cx: &mut Cx, p: f64) {
    note_both(cx, p, 1.0 - p);
}
/// The same where the chance of the opposite is known better than 1 - p.
pub fn note_both(cx: &mut Cx, p: f64, q: f64) {
    told(cx, p.log10(), q.log10(), String::new());
}
/// The logarithm to the base 10, also of fractions far below the smallest machine number.
fn tens(p: &Rat) -> f64 {
    let k = p.num().bits() as i64 - p.den().bits() as i64;
    (p * &Rat::from(2).pow(-k)).to_f64().log10() + k as f64 * std::f64::consts::LOG10_2
}
/// The chance as it is shown: a fraction that is too long to be read as its decimal, however small it is.
fn decimal(p: &Rat) -> Expr {
    if p.to_f64() > 1e-290 || p.is_zero() { return Expr::real(p.to_f64()) }
    let shift = Rat::from(10).pow(14 - tens(p).floor() as i64);
    Expr::dec(&Rat::from((&(p * &shift) + &Rat::frac(1, 2)).floor()) / &shift, 15)
}
/// "1 in 6 or so", which says more to most people than 16.7 %. The chance and that of the opposite come as powers of ten.
fn told(cx: &mut Cx, p: f64, q: f64, lead: String) {
    if p == f64::NEG_INFINITY { return cx.note("This is so small that a machine number shows it as 0. It can still happen") }
    if q == f64::NEG_INFINITY { return cx.note("This is so close to 1 that a machine number shows it as 1. It can still fail") }
    let round = |x: f64| match -x {
        e if e > 15.0 => format!("{:.1} × 10^{}", 10f64.powf(e.fract()), e.floor()),
        e => { let x = 10f64.powf(e); if x < 20.0 { let t = format!("{x:.1}"); t.trim_end_matches(".0").to_string() } else { let k = 10f64.powi((e.floor() as i32 - 2).max(0)); quod_area::tables::grouped(((x / k).round() * k) as usize) } }
    };
    let part = |x: f64| if x < -290.0 { format!("{:.1} × 10^{}%", 10f64.powf(x - x.floor()), x.floor() + 2.0) } else { percent(10f64.powf(x)) };
    cx.note(if p <= q { say!("{pct}, about 1 in {n}", pct = lead + &part(p), n = round(p)) } else { say!("{pct}. It fails about 1 time in {n}", pct = lead + &part(p), n = round(q)) });
}
/// `ChanceOf[Tries[5, 1/2], {3, 3}]`
pub fn chance_of(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = trial(&a[0]) else { return cx.refuse(No::Input, "This is no experiment that is known here") };
    let p = exact(cx, &t, &a[1])?;
    match p {
        // A fraction with hundreds of digits helps nobody
        Ok(p) if p.den().bits() > 64 => { cx.rests_on(Basis::Machine); exactly(cx, &p); cx.note("The exact fraction is too long to read, so this is its decimal"); Ok(Out::Done(decimal(&p))) }
        Ok(p) => { exactly(cx, &p); Ok(Out::Done(Expr::rat(p))) }
        Err(0.0) => cx.refuse(No::Unsupported, "The chance is smaller than 10^-300, too small for the numbers that are used for so many tries"),
        Err(x) => { cx.rests_on(Basis::Machine); note(cx, x); Ok(Out::Done(Expr::real(x))) }
    }
}
/// The chance as a fraction, or as a machine number if the experiment is too large for that.
fn exact(cx: &mut Cx, t: &Trial, event: &Expr) -> R<Result<Rat, f64>> {
    let none = Ok(Ok(Rat::zero()));
    let text = |t: String| s(&t);
    match t {
        Trial::Tries(n, p) => {
            let (n, q) = (*n, &Rat::one() - p);
            let Some((a, b)) = limits(cx, event, 0, n)? else { return none };
            if n > FULL || p.den().bits() as u64 * n > 200_000 {
                cx.spend(20 * (b - a).min(3_000_000))?;
                return Ok(if p.is_zero() || q.is_zero() { Ok(if (if p.is_zero() { 0 } else { n }) >= a && (if p.is_zero() { 0 } else { n }) <= b { Rat::one() } else { Rat::zero() }) } else { Err(long(n, p.to_f64(), a, b)) });
            }
            cx.spend(n * n * (1 + p.den().bits() as u64 / 8))?;
            let (v, all) = tries(n, p);
            let r = rat(&add(&v[a as usize..=b as usize]), &all);
            if cx.explains() && n > 1 {
                let term = |k: u64| format!("C({n}, {k}) ({p})^{k} ({q})^{}", n - k);
                if a == b {
                    cx.step("CountPatterns", text(format!("{a} of the {n} tries succeed")), text(format!("C({n}, {a}) = {} patterns", choose(n, a))));
                    cx.step("OnePattern", text(format!("({p})^{a} ({q})^{}", n - a)), Expr::rat(&p.pow(a as i64) * &q.pow((n - a) as i64)));
                    cx.step("Multiply", text(term(a)), Expr::rat(r.clone()));
                } else if b == n && a <= 3 {
                    cx.step("Opposite", text(format!("1 - ({})", (0..a).map(term).collect::<Vec<_>>().join(" + "))), Expr::rat(r.clone()));
                } else if b - a < 6 {
                    cx.step("AddUp", text((a..=b).map(term).collect::<Vec<_>>().join(" + ")), Expr::rat(r.clone()));
                }
            }
            Ok(Ok(r))
        }
        Trial::Dice(n, d) => {
            let Some((a, b)) = limits(cx, event, *n, n * d)? else { return none };
            cx.spend(n * n * d * 4)?;
            let v = sums(*n, *d);
            let good = add(&v[(a - n) as usize..=(b - n) as usize]);
            let all = Int::from(*d as i64).pow(*n);
            cx.step("CountThrows", text(format!("{} equally likely throws", all)), text(if *n == 1 { format!("{good} of them") } else { format!("{good} of them have such a sum") }));
            if *n == 2 && a == b {
                let v: Vec<String> = (1..=*d).filter(|x| a > *x && a - x <= *d).take(12).map(|x| format!("{x} + {}", a - x)).collect();
                cx.step("ListThem", text(format!("a sum of {a}")), text(v.join(", ")));
            }
            Ok(Ok(rat(&good, &all)))
        }
        Trial::Days(n, d) => {
            if event.as_str() != Some("shared") { return cx.refuse(No::Input, "Birthdays are asked about with \"shared\"") }
            if *n > 400 {
                return Ok(if n > d { Ok(Rat::one()) } else { Err(1.0 - all_different_near(*n, *d)) });
            }
            cx.spend(n * n * 4)?;
            let p = &Rat::one() - &all_different(*n, *d);
            if cx.explains() {
                cx.step("Opposite", text(format!("nobody shares: {d}/{d} x {}/{d} x {}/{d} x ... with {n} factors", d - 1, d.saturating_sub(2))), Expr::real(1.0 - p.to_f64()));
            }
            Ok(Ok(p))
        }
        Trial::Bag(v, n, back) => {
            let all: u64 = v.iter().map(|x| x.1).sum();
            let ways = if *back { Int::from(all as i64).pow(*n) } else { choose(all, *n) };
            cx.spend(200 * n * (v.len() as u64 + 1))?;
            let good = match event.as_str() {
                Some("same") => add(&v.iter().map(|x| if *back { Int::from(x.1 as i64).pow(*n) } else { choose(x.1, *n) }).collect::<Vec<_>>()),
                // Every colour at most once: the elementary symmetric sum of the counts
                Some("different") => {
                    let mut e = vec![Int::from(0); *n as usize + 1];
                    e[0] = Int::from(1);
                    for x in v { for k in (1..=*n as usize).rev() { e[k] = &e[k] + &(&e[k - 1] * &Int::from(x.1 as i64)); } }
                    let one = e[*n as usize].clone();
                    if *back { &one * &(1..=*n).fold(Int::from(1), |a, k| &a * &Int::from(k as i64)) } else { one }
                }
                Some(_) => return cx.refuse(No::Input, "This event does not belong to a bag"),
                None => {
                    let mut want: Vec<(u64, u64, u64)> = vec![];
                    for r in event.args().iter().filter_map(|r| r.args_of("Rule")) {
                        let Some(name) = r[0].as_str() else { continue };
                        let Some(x) = v.iter().find(|x| x.0 == name) else { return cx.refuse(No::Input, say!("There is nothing {name} in the bag, which has {all}", name = name.to_string(), all = v.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", "))) };
                        let Some((a, b)) = limits(cx, &r[1], 0, *n)? else { return none };
                        want.push((x.1, a, b));
                    }
                    // One colour after the other, and the rest of the bag takes what is left of the draw
                    let named: u64 = want.iter().map(|w| w.0).sum();
                    let mut e = vec![Int::from(0); *n as usize + 1];
                    e[0] = Int::from(1);
                    want.push((all - named, 0, *n));
                    cx.spend(n * n * want.len() as u64 * 10)?;
                    for (have, a, b) in want {
                        let mut f = vec![Int::from(0); *n as usize + 1];
                        for (k, x) in e.iter().enumerate().filter(|x| !x.1.is_zero()) {
                            for j in a..=b.min(*n - k as u64) {
                                // With each put back the places in the draw count as well
                                let w = if *back { &Int::from(have as i64).pow(j) * &choose(k as u64 + j, j) } else { choose(have, j) };
                                f[k + j as usize] = &f[k + j as usize] + &(x * &w);
                            }
                        }
                        e = f;
                    }
                    e[*n as usize].clone()
                }
            };
            if cx.explains() {
                cx.step("CountDraws", text(if *back { format!("{all}^{n} ways to draw, one after the other") } else { format!("C({all}, {n}) ways to draw") }), Expr::int(ways.clone()));
                cx.step("CountGood", text("the ways among them that fit".into()), Expr::int(good.clone()));
            }
            Ok(Ok(rat(&good, &ways)))
        }
    }
}
/// The outcomes that a picture shows, each with its chance, and which of them are asked for.
fn spread(cx: &mut Cx, t: &Trial, event: &Expr) -> R<Option<Vec<(u64, f64, bool)>>> {
    let (v, lo, e): (Vec<f64>, u64, Expr) = match t {
        Trial::Tries(n, p) if *n <= FULL => { cx.spend(n * n)?; let (v, all) = tries(*n, p); (v.iter().map(|x| rat(x, &all).to_f64()).collect(), 0, event.clone()) }
        Trial::Dice(n, d) if n * d <= 2000 => { cx.spend(n * n * d)?; let all = Int::from(*d as i64).pow(*n); (sums(*n, *d).iter().map(|x| rat(x, &all).to_f64()).collect(), *n, event.clone()) }
        // How many of the one colour that is asked about
        Trial::Bag(_, n, _) if event.args_of("List").is_some_and(|l| l.len() == 1) => {
            let r = event.args()[0].args().to_vec();
            let mut v = vec![];
            for k in 0..=(*n).min(60) {
                let k = Expr::from(k as i64);
                v.push(exact(cx, t, &list(vec![Expr::call("Rule", vec![r[0].clone(), list(vec![k.clone(), k])])]))?.map_or_else(|x| x, |x| x.to_f64()));
            }
            (v, 0, r[1].clone())
        }
        _ => return Ok(None),
    };
    let asked = limits(cx, &e, lo, lo + v.len() as u64 - 1)?;
    Ok(Some(v.into_iter().enumerate().map(|(k, p)| { let k = k as u64 + lo; (k, p, asked.is_some_and(|(a, b)| (a..=b).contains(&k))) }).collect()))
}
/// Bars for all outcomes, those that are asked for in colour.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = trial(&a[0]) else { return cx.refuse(No::Input, "This is no experiment that is known here") };
    let Some(v) = spread(cx, &t, &a[1])? else { return cx.refuse(No::Unsupported, "There is no picture of this experiment") };
    let top = v.iter().map(|x| x.1).fold(0.0, f64::max);
    // What is too rare to be seen is left out at both ends
    let seen: Vec<_> = { let a = v.iter().position(|x| x.1 > top * 1e-3 || x.2).unwrap_or(0); let b = v.iter().rposition(|x| x.1 > top * 1e-3 || x.2 && x.1 > top * 1e-6).unwrap_or(0); if b < a { return cx.refuse(No::Undefined, "There is nothing to draw") } v[a..=b].to_vec() };
    if seen.len() < 2 || seen.len() > 200 {
        return cx.refuse(No::Unsupported, "Between 2 and 200 outcomes can be drawn");
    }
    let (n, every) = (seen.len() as f64, seen.len().div_ceil(16));
    let what = match t { Trial::Tries(..) => "how many succeed", Trial::Dice(..) => "the sum", _ => "how many are drawn" };
    let mut p = Picture::new([-0.8, n - 0.2], [-0.24 * top, 1.16 * top]).option("stretch", Expr::bool(true));
    for (k, (x, h, asked)) in seen.iter().enumerate() {
        let k0 = k as f64;
        p = p.area([[k0 - 0.4, 0.0], [k0 + 0.4, 0.0], [k0 + 0.4, *h], [k0 - 0.4, *h]], if *asked { "series1" } else { "faint" }).mark(&format!("o{x}"), say!("{x}: {pct}", x = *x as usize, pct = percent(*h)), None);
        if k % every == 0 { p = p.text([k0, -0.08 * top], x.to_string(), "ink", 0); }
        if seen.len() <= 13 && *h > 0.04 * top { p = p.text([k0, h + 0.05 * top], percent(*h), "dim", 0); }
    }
    let asked: f64 = v.iter().filter(|x| x.2).map(|x| x.1).sum();
    let p = p.line([[-0.6, 0.0], [n - 0.4, 0.0]], "dim", 1.0).text([(n - 1.0) / 2.0, -0.2 * top], what, "dim", 0);
    let said = if v.iter().all(|x| x.2) { say!("All outcomes as bars") } else { say!("All outcomes as bars, those that are asked for in colour. Together they have {pct}", pct = percent(asked)) };
    Ok(Out::Done(p.say(said).done()))
}
/// One run of the experiment: did it happen?
fn happens(t: &Trial, event: &Expr, r: &mut quod_area::Random) -> bool {
    let within = |n: u64, all: u64, e: &Expr| match span(e) { Some((a, b)) => n >= a as u64 && b.is_none_or(|b| n <= b as u64), None => n == all };
    match t {
        Trial::Tries(n, p) => { let p = p.to_f64(); within((0..*n).filter(|_| r.unit() < p).count() as u64, *n, event) }
        Trial::Dice(n, d) => within((0..*n).map(|_| 1 + r.below(*d)).sum(), n * d, event),
        Trial::Days(n, d) => { let mut v: Vec<u64> = (0..*n).map(|_| r.below(*d)).collect(); v.sort(); v.windows(2).any(|w| w[0] == w[1]) }
        Trial::Bag(v, n, back) => {
            let (mut left, mut got) = (v.iter().map(|x| x.1).collect::<Vec<_>>(), vec![0u64; v.len()]);
            for _ in 0..*n {
                let mut k = r.below(left.iter().sum());
                for (j, x) in left.iter_mut().enumerate() {
                    if k < *x { got[j] += 1; if !back { *x -= 1; } break }
                    k -= *x;
                }
            }
            match event.as_str() {
                Some("same") => got.contains(n),
                Some(_) => got.iter().all(|x| *x < 2),
                None => event.args().iter().filter_map(|r| r.args_of("Rule")).all(|r| v.iter().position(|x| Some(x.0.as_str()) == r[0].as_str()).is_some_and(|j| within(got[j], *n, &r[1]))),
            }
        }
    }
}
/// The share of successes while the experiment is done again and again, against the exact chance.
pub fn tried(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = trial(&a[0]) else { return cx.refuse(No::Input, "This is no experiment that is known here") };
    let times = a[2].as_i64().filter(|n| (10..=100_000).contains(n)).map_or_else(|| cx.refuse(No::Input, "An experiment is done from 10 to 100,000 times here"), |n| Ok(n as u64))?;
    let each = match t { Trial::Tries(n, _) | Trial::Dice(n, _) | Trial::Bag(_, n, _) | Trial::Days(n, _) => n };
    if each * times > 20_000_000 {
        return cx.refuse(No::Unsupported, "This experiment is too long to be done so often");
    }
    let p = exact(cx, &t, &a[1])?.map_or_else(|x| x, |x| x.to_f64());
    cx.spend(3 * each * times)?;
    cx.rests_on(Basis::Sampled);
    let mut r = cx.random("experiment")?;
    let (mut good, mut line) = (0u64, vec![]);
    let every = (times / 400).max(1);
    for k in 1..=times {
        good += happens(&t, &a[1], &mut r) as u64;
        if k % every == 0 || k < 20 { line.push([k as f64, good as f64 / k as f64]); }
    }
    let seen = line.iter().skip(line.len() / 20).map(|x| x[1]);
    let (lo, hi) = seen.fold((p, p), |(a, b), x| (a.min(x), b.max(x)));
    let room = ((hi - lo) * 0.3).max(0.02 * p.max(1e-9)).max(1e-9);
    let (lo, hi) = ((lo - room).max(0.0), (hi + room).min(1.0));
    let n = times as f64;
    let size = hi - lo;
    line.iter_mut().for_each(|x| x[1] = x[1].clamp(lo, hi));
    let share = good as f64 / n;
    let grouped = quod_area::tables::grouped;
    let p = Picture::new([-0.12 * n, 1.02 * n], [lo - 0.16 * size, hi + 0.1 * size]).option("stretch", Expr::bool(true))
        .line([[0.0, p], [n, p]], "good", 1.5).text([n, p + 0.05 * size], format!("exact {}", percent(p)), "good", -1)
        .line(line, "series1", 1.5).line([[0.0, lo], [n, lo]], "dim", 1.0)
        .text([0.0, lo - 0.1 * size], "0", "dim", 0).text([n, lo - 0.1 * size], format!("{} times", grouped(times as usize)), "dim", -1)
        .text([-0.01 * n, lo], percent(lo), "dim", -1).text([-0.01 * n, hi], percent(hi), "dim", -1)
        .say(say!("The share of times that it happened, while it was done {n} times: {got} at the end", n = grouped(times as usize), got = percent(share)));
    cx.note(say!("Done {n} times with random numbers, it happened {good} times, which is {pct}", n = grouped(times as usize), good = grouped(good as usize), pct = percent(share)));
    Ok(Out::Done(p.done()))
}
