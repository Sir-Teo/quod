//! Whole numbers as rows of bits. A negative number has infinitely many 1s in front: -1 is all of them.
use super::R;
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::Expr;
use quod_num::Int;

pub(super) const FUNCTIONS: &[Function] = &[
    f("BitAnd", "the bits that all of the numbers have").attrs(LISTABLE | FLAT | ORDERLESS | ONE_IDENTITY).run(Exact, |cx, a| fold(cx, a, "BitAnd", -1, |x, y| x & y)).examples(&[("BitAnd[12,10]", "8"), ("BitAnd[-2,7]", "6")]),
    f("BitOr", "the bits that at least one of the numbers has").attrs(LISTABLE | FLAT | ORDERLESS | ONE_IDENTITY).run(Exact, |cx, a| fold(cx, a, "BitOr", 0, |x, y| x | y)).examples(&[("BitOr[12,10]", "14")]),
    f("BitXor", "the bits that an odd number of the numbers have").attrs(LISTABLE | FLAT | ORDERLESS | ONE_IDENTITY).run(Exact, |cx, a| fold(cx, a, "BitXor", 0, |x, y| x ^ y)).examples(&[("BitXor[12,10]", "6")]),
    f("BitNot", "BitNot[n] turns every bit round: -1 - n").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| Ok(match whole(cx, &a[0], "BitNot")? {
        Some(n) => Out::Done(Expr::int(&Int::from(-1) - &n)),
        None => Out::Same,
    })).examples(&[("BitNot[5]", "-6")]),
    f("BitShiftLeft", "BitShiftLeft[n, k] moves the bits k places to the left: n 2^k").attrs(LISTABLE).args(1, 2).run(Exact, |cx, a| shift(cx, a, "BitShiftLeft", 1)).examples(&[("BitShiftLeft[3,4]", "48")]),
    f("BitShiftRight", "BitShiftRight[n, k] moves the bits k places to the right: Floor[n/2^k]").attrs(LISTABLE).args(1, 2).run(Exact, |cx, a| shift(cx, a, "BitShiftRight", -1)).examples(&[("BitShiftRight[48,4]", "3")]),
    f("BitLength", "how many bits it takes to write n").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| Ok(match whole(cx, &a[0], "BitLength")? {
        Some(n) => Out::Done(Expr::from(if n.is_neg() { &Int::from(-1) - &n } else { n }.bits() as i64)),
        None => Out::Same,
    })).examples(&[("BitLength[255]", "8")]),
];

/// `None`: not known yet.
fn whole(cx: &Cx, e: &Expr, name: &str) -> Result<Option<Int>, Stop> {
    match e.as_int() {
        Some(n) => Ok(Some(n.clone())),
        None if e.is_number() => cx.refuse(Kind::Input, format!("{name} needs whole numbers, and {} is none", e.text(60).0)),
        None => Ok(None),
    }
}
/// The lowest `n` words.
fn words(x: &Int, n: usize) -> Vec<u64> {
    let below = if x.is_neg() { &Int::from(-1) - x } else { x.clone() };
    let b = below.to_le_bytes();
    let mut v: Vec<u64> = b[1..].chunks(8).map(|c| c.iter().rev().fold(0, |a, x| a << 8 | *x as u64)).collect();
    v.resize(n, 0);
    if x.is_neg() {
        v.iter_mut().for_each(|w| *w = !*w);
    }
    v
}
fn fold(cx: &mut Cx, a: &[Expr], name: &str, none: i64, f: fn(u64, u64) -> u64) -> R {
    let mut v = vec![];
    for x in a {
        match whole(cx, x, name)? {
            Some(n) => v.push(n),
            None => return Ok(Out::Same),
        }
    }
    let n = v.iter().map(|x| x.bits() / 64 + 2).max().unwrap_or(1);
    cx.spend(4 * n as u64 * v.len() as u64)?;
    let r = v.iter().map(|x| words(x, n)).fold(vec![none as u64; n], |r, x| r.into_iter().zip(x).map(|(p, q)| f(p, q)).collect());
    // The highest word is only the sign.
    let neg = r[n - 1] >> 63 == 1;
    let bytes: Vec<u8> = [0].into_iter().chain(r.iter().flat_map(|w| (if neg { !w } else { *w }).to_le_bytes())).collect();
    let m = Int::from_le_bytes(&bytes).expect("a sign and words");
    Ok(Out::Done(Expr::int(if neg { &Int::from(-1) - &m } else { m })))
}
fn shift(cx: &mut Cx, a: &[Expr], name: &str, sign: i64) -> R {
    let Some(n) = whole(cx, &a[0], name)? else { return Ok(Out::Same) };
    let k = match a.get(1) {
        None => Int::from(1),
        Some(k) => match whole(cx, k, name)? {
            Some(k) => k,
            None => return Ok(Out::Same),
        },
    };
    let left = k.is_neg() != (sign > 0);
    let by = k.abs().to_u64().unwrap_or(u64::MAX);
    if n.is_zero() || !left && by >= n.bits() as u64 {
        return Ok(Out::Done(Expr::from(if n.is_neg() { -1 } else { 0 })));
    }
    if !left {
        cx.spend(n.bits() as u64 / 64 + 1)?;
        // Down also for negative numbers.
        return Ok(Out::Done(Expr::int(if n.is_neg() { &Int::from(-1) - &(&Int::from(-1) - &n).shr(by as usize) } else { n.shr(by as usize) })));
    }
    let _room = cx.reserve((by / 8).saturating_add(n.bits() as u64 / 8))?;
    cx.spend(by / 64 + n.bits() as u64 / 64 + 1)?;
    Ok(Out::Done(Expr::int(n.shl(by as usize))))
}
