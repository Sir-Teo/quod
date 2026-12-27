//! Random walks: a step to one side or the other, each with the same chance.
use crate::tool::{away, done, film, rule, whole};
use quod_area::draw::Picture;
use quod_area::Random;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

const MOST: i64 = 5000;
pub fn path(steps: i64, flat: bool, seed: i64) -> Vec<[i64; 2]> {
    let mut r = Random::new(seed as u64, "walk");
    let mut v = vec![[0, 0]];
    for k in 0..steps as usize {
        let [x, y] = v[k];
        v.push(if flat { match r.below(4) { 0 => [x + 1, y], 1 => [x - 1, y], 2 => [x, y + 1], _ => [x, y - 1] } } else { [x + 1, y + if r.below(2) == 0 { 1 } else { -1 }] });
    }
    v
}
fn asked(cx: &Cx, a: &[Expr]) -> R<(i64, bool, i64)> {
    Ok((whole(cx, &a[0], 1, MOST, "The number of steps")?, whole(cx, &a[1], 1, 2, "The number of dimensions")? == 2, whole(cx, &a[2], 0, i64::MAX, "The number of the run")?))
}
pub fn play(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, flat, seed) = asked(cx, a)?;
    cx.note(if flat { "Each step goes right, left, up or down, each with the chance 1/4" } else { "Each step goes up or down by one, each with the chance 1/2" });
    cx.note("The same number of the run is the same walk again. Another number is another walk");
    let runs = Expr::list(vec![Expr::list(vec![Expr::sym("run"), Expr::from(seed), Expr::str("run")]), Expr::from(1), Expr::from(seed.max(100)), Expr::from(1)]);
    film(cx, Expr::call("RandomWalkAt", vec![Expr::sym("t"), a[0].clone(), a[1].clone(), Expr::sym("run")]), "t", "steps", (0, n), vec![runs])
}
/// The first `t` steps of a walk of `n`. The picture is large enough for all of them, so that it does not jump.
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, flat, seed) = asked(cx, &a[1..])?;
    let t = whole(cx, &a[0], 0, n, "The number of steps so far")?;
    cx.spend(300_000)?;
    let v = path(n, flat, seed);
    let ends = |k: usize| v.iter().fold((0, 0), |b, p| (b.0.min(p[k]), b.1.max(p[k])));
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    let pad = |a: i64, b: i64| { let d = 0.05 * (b - a) as f64 + 0.6; [a as f64 - d, b as f64 + d] };
    let now = v[t as usize];
    let so_far = v[..=t as usize].iter().map(|p| p.map(|x| x as f64));
    let mut p = Picture::new(pad(x0, x1), pad(y0, y1));
    if !flat { p = p.option("axes", Expr::bool(true)).option("grid", Expr::bool(true)) }
    p = if t > 0 { p.line(so_far, "series1", if n > 500 { 1.0 } else { 1.8 }) } else { p };
    let size = 0.012 * ((x1 - x0) as f64).max((y1 - y0) as f64).max(12.0);
    if flat { p = p.circle([0.0, 0.0], 1.6 * size, "ink", 1.4) }
    p = if flat { p.disc(now.map(|x| x as f64), size, "ink") } else { p };
    done(if flat { p.say(say!("Steps: {t}. Seen from the ring where it began, the walk is {place}", t, place = away(now[0], now[1]))) } else { p.say(say!("Steps: {t}. The walk is at {y}. It began at 0", t, y = now[1])) }.done())
}
/// How far away one is on average: exact for a line, and the root of the mean square for both.
pub fn far(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, MOST, "The number of steps")?;
    let flat = whole(cx, &a[1], 1, 2, "The number of dimensions")? == 2;
    cx.spend(200 * n as u64)?;
    let root = cx.value(&Expr::call("Sqrt", vec![Expr::from(n)]))?;
    let root = rule("root of the mean square distance", root);
    cx.note("On average one is where one began, because all sides are alike. How far away one is does grow, like the root of the number of steps");
    done(Expr::list(if flat { vec![root] } else {
        vec![rule("mean distance", Expr::rat(mean(n))), root]
    }))
}
/// The mean of |S| after n > 0 steps: n C(n-1, (n-1)/2 rounded down) / 2^(n-1).
pub fn mean(n: i64) -> Rat {
    &Rat::from(&Int::from(n) * &middle(n - 1)) / &Rat::from(Int::from(2).pow(n as u64 - 1))
}
fn middle(n: i64) -> Int {
    (0..n / 2).fold(Int::ONE, |c, k| &(&c * &Int::from(n - k)) / &Int::from(k + 1))
}
/// The chance to stand where one began after exactly so many steps.
pub fn back(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, MOST, "The number of steps")?;
    let flat = whole(cx, &a[1], 1, 2, "The number of dimensions")? == 2;
    cx.spend(200 * n as u64 + 1)?;
    if n % 2 == 1 { cx.note("After an odd number of steps one is never where one began") }
    done(Expr::rat(home(n, flat)))
}
pub fn home(n: i64, flat: bool) -> Rat {
    let one = place(n, 0);
    // On a plane the two diagonal directions are walks of their own
    if flat { &one * &one } else { one }
}
/// Where it can be after so many steps, and how likely that is.
pub fn chance(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, MOST, "The number of steps")?;
    let Some(x) = a[1].as_i64() else { return cx.refuse(No::Input, "The place is a whole number") };
    cx.spend(200 * n as u64 + 1)?;
    let p = place(n, x);
    if p.is_zero() { cx.note("This place cannot be reached with so many steps") }
    done(Expr::rat(p))
}
/// The chance to be at `x` after `n` steps on a line.
pub fn place(n: i64, x: i64) -> Rat {
    if x.unsigned_abs() > n as u64 || (n - x).rem_euclid(2) == 1 { return Rat::from(0) }
    let up = (n + x) / 2;
    let ways = (0..up.min(n - up)).fold(Int::ONE, |c, k| &(&c * &Int::from(n - k)) / &Int::from(k + 1));
    &Rat::from(ways) / &Rat::from(Int::from(2).pow(n as u64))
}
