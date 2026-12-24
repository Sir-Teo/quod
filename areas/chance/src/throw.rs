//! Coins, dice and cards that are thrown and drawn here, with random numbers.
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

fn times(cx: &Cx, e: &Expr, most: i64) -> R<usize> {
    match e.as_i64().filter(|n| (1..=most).contains(n)) { Some(n) => Ok(n as usize), None => cx.refuse(No::Input, say!("From 1 to {most} of them can be thrown at once", most = quod_area::tables::grouped(most as usize))) }
}
/// From the generator of the language, so that SeedRandom gives another throw.
fn drawn(cx: &mut Cx, f: &str, from: Expr, n: usize, again: &str) -> R<Vec<i64>> {
    cx.spend(10 * n as u64)?;
    cx.rests_on(Basis::Sampled);
    let v = cx.value(&Expr::call(f, vec![from, Expr::from(n as i64)]))?;
    cx.note(say!("The same question always gives the same throw. For another one: SeedRandom[7]; {again}", again));
    let v: Option<Vec<i64>> = (0..v.len()).map(|k| v.at(k)?.as_i64()).collect();
    v.filter(|v| v.len() == n).map_or_else(|| cx.refuse(No::Unsupported, "The random numbers could not be read"), Ok)
}
pub fn flips(cx: &mut Cx, a: &[Expr]) -> R {
    let n = times(cx, &a[0], 100_000)?;
    let v: Vec<bool> = drawn(cx, "RandomInteger", Expr::ints(vec![0, 1]), n, &format!("CoinFlips[{n}]"))?.iter().map(|k| *k == 0).collect();
    let word = |b: &bool| if *b { "heads" } else { "tails" };
    if n == 1 { return Ok(Out::Done(s(word(&v[0])))); }
    let k = v.iter().filter(|b| **b).count();
    if n > 100 {
        cx.note(say!("Half of them would be {h}. A difference of {d} or less is quite usual", h = Expr::rat(quod_num::Rat::frac(n as i64, 2)), d = (n as f64).sqrt().ceil() as usize));
        return Ok(Out::Done(list(vec![rule("heads", Expr::from(k as i64)), rule("tails", Expr::from((n - k) as i64))])));
    }
    cx.note(say!("heads: {k}, tails: {t}", k, t = n - k));
    Ok(Out::Done(list(v.iter().map(|b| s(word(b))).collect())))
}
pub fn roll(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([k, d]) = a[0].args_of("DiceSet") else { return Ok(Out::Same) };
    let (n, d) = (times(cx, k, 10_000)?, times(cx, d, 1_000_000)?);
    let v = drawn(cx, "RandomInteger", Expr::ints(vec![1, d as i64]), n, &format!("DiceRolls[{}]", a[0]))?;
    if n == 1 { return Ok(Out::Done(Expr::from(v[0]))); }
    cx.note(say!("Together {sum}", sum = v.iter().sum::<i64>() as usize));
    Ok(Out::Done(Expr::ints(v)))
}
/// The faces with their dots.
pub fn faces(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Option<Vec<i64>> = if a[0].is_list() { (0..a[0].len()).map(|k| a[0].at(k)?.as_i64()).collect() } else { a[0].as_i64().map(|n| vec![n]) };
    let Some(v) = v.filter(|v| !v.is_empty() && v.len() <= 30 && v.iter().all(|k| (1..7).contains(k))) else { return cx.refuse(No::Input, "Up to 30 dice with 1 to 6 dots can be drawn") };
    cx.spend(1000)?;
    let (wide, high) = (v.len().min(10) as f64, v.len().div_ceil(10) as f64);
    let mut p = Picture::new([-0.1, 1.2 * wide], [-1.2 * high, 0.1]);
    for (j, k) in v.iter().enumerate() {
        let (x, y) = (1.2 * (j % 10) as f64, -1.2 * (j / 10) as f64 - 1.0);
        let c = 0.12;
        p = p.line([[x + c, y], [x + 1.0 - c, y], [x + 1.0, y + c], [x + 1.0, y + 1.0 - c], [x + 1.0 - c, y + 1.0], [x + c, y + 1.0], [x, y + 1.0 - c], [x, y + c], [x + c, y]], "ink", 2.0).mark(&format!("d{j}"), say!("a {k}", k = *k as usize), None);
        let (l, m, h) = (0.25, 0.5, 0.75);
        let dots: &[(f64, f64)] = match k { 1 => &[(m, m)], 2 => &[(l, h), (h, l)], 3 => &[(l, h), (m, m), (h, l)], 4 => &[(l, h), (h, l), (l, l), (h, h)], 5 => &[(l, h), (h, l), (l, l), (h, h), (m, m)], _ => &[(l, l), (l, m), (l, h), (h, l), (h, m), (h, h)] };
        for (a, b) in dots { p = p.disc([x + a, y + b], 0.085, "series1"); }
    }
    Ok(Out::Done(p.say(say!("Dice that show {all}", all = v.iter().map(i64::to_string).collect::<Vec<_>>().join(", "))).done()))
}
pub fn draw(cx: &mut Cx, a: &[Expr]) -> R {
    let n = times(cx, &a[0], 52)?;
    let pack = drawn(cx, "RandomSample", Expr::ints((0..52).collect()), n, &format!("DrawCards[{n}]"))?;
    let name = |c: i64| s(&format!("{} of {}", ["ace", "2", "3", "4", "5", "6", "7", "8", "9", "10", "jack", "queen", "king"][c as usize % 13], ["hearts", "spades", "diamonds", "clubs"][c as usize / 13]));
    if n == 1 { return Ok(Out::Done(name(pack[0]))); }
    Ok(Out::Done(list(pack.iter().map(|c| name(*c)).collect())))
}
