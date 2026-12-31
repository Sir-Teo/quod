//! Numbers, times and equations in plain words.
use crate::lex::int;
use crate::solve::{Poly, Used};
use crate::words::{book, dim, Dims, Unit};
use crate::world::*;
use quod_num::Rat;

/// 2.5, 1,080, 10/3
pub fn number(r: &Rat) -> String {
    let mut d = r.den().clone();
    let (mut k, two, five) = (0u64, quod_num::Int::from(2), quod_num::Int::from(5));
    for p in [&two, &five] {
        let mut n = 0;
        loop { let (q, m) = d.divrem(p); if !m.is_zero() { break } d = q; n += 1 }
        k = k.max(n);
    }
    if !d.is_one() || k > 9 {
        let whole = r.abs().floor();
        if whole.is_zero() { return r.to_string() }
        let rest = &r.abs() - &Rat::from(whole.clone());
        return format!("{}{whole} {rest}", if r.is_neg() { "-" } else { "" });
    }
    let all = &r.abs() * &Rat::from(quod_num::Int::from(10).pow(k));
    let mut s = all.num().to_string();
    while (s.len() as u64) <= k { s.insert(0, '0') }
    let (a, b) = s.split_at(s.len() - k as usize);
    let mut out = String::new();
    for (i, c) in a.chars().enumerate() { if i > 0 && (a.len() - i) % 3 == 0 && a.len() > 3 { out.push(',') } out.push(c) }
    format!("{}{out}{}{b}", if r.is_neg() { "-" } else { "" }, if k > 0 { "." } else { "" })
}
fn with(r: &Rat, u: &Unit) -> String {
    let n = r / &u.size;
    let s = number(&n);
    let s = if u.dims == dim("money") && s.split_once('.').is_some_and(|x| x.1.len() == 1) { format!("{s}0") } else { s };
    format!("{s} {}", if n.is_one() { &u.name } else { &u.many })
}
fn unit(w: &str) -> &'static Unit {
    &book().unit(w)[0]
}
/// An amount in the unit that is asked for, or in one that fits it
pub fn amount(r: &Rat, d: &Dims, u: Option<&Unit>, money: &str) -> String {
    if let Some(u) = u { return with(r, u) }
    let is = |x: &str| *d == dim(x);
    if d.is_empty() { return number(r) }
    if is("money") {
        let n = number(r);
        let n = match n.split_once('.') { Some((_, b)) if b.len() == 1 => format!("{n}0"), _ => n };
        // A pound can be a weight as well
        let coin = book().unit(money).iter().find(|u| u.dims == dim("money"));
        let u = coin.map_or("", |u| if r.is_one() { &u.name } else { &u.many });
        return format!("{n} {u}").trim_end().into();
    }
    if is("time") {
        if !r.is_int() || r.is_neg() { return with(r, unit(if *r < int(1) { "second" } else { "minute" })) }
        let (h, m) = r.num().divrem(&60.into());
        let (h, m) = (Rat::from(h), Rat::from(m));
        if h.is_zero() { return with(r, unit("minute")) }
        let day = &h / &int(24);
        if m.is_zero() && day.is_int() { return format!("{} {}", number(&day), if day.is_one() { "day" } else { "days" }) }
        let h = format!("{} {}", number(&h), if h.is_one() { "hour" } else { "hours" });
        return if m.is_zero() { h } else { format!("{h} {}", with(&m, unit("minute"))) };
    }
    if is("clock") { return clock(r.to_i64().unwrap_or(0), true) }
    for (x, w) in [("len", "metre"), ("mass", "kilogram"), ("vol", "litre"), ("year", "year"), ("temp", "degree")] { if is(x) { return with(r, unit(w)) } }
    if d.get("len") == Some(&1) && d.get("time") == Some(&-1) && d.len() == 2 { return with(r, unit("km/h")) }
    if d.get("len") == Some(&2) { return with(r, unit("m2")) }
    number(r)
}
/// Minutes after midnight as a time of day
pub fn clock(m: i64, half: bool) -> String {
    let m = m.rem_euclid(1440);
    let (h, n) = (m / 60, m % 60);
    if !half { return format!("{h}:{n:02}") }
    format!("{}:{n:02} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "am" } else { "pm" })
}
/// Morning or evening was not said: the hour alone
pub fn hour(m: i64) -> String {
    let m = m.rem_euclid(720);
    format!("{}:{:02}", if m < 60 { 12 } else { m / 60 }, m % 60)
}
fn sum(w: &World, p: &Poly, sign: i64) -> String {
    let mut s = String::new();
    for (m, c) in &p.0 {
        let c = c * &int(sign);
        if c.is_neg() == (sign > 0) && !c.is_zero() && c.is_neg() { continue }
        let dims = p.vars().first().map(|v| w.vars[*v].dims.clone()).unwrap_or_default();
        let t = if m.is_empty() { if p.0.keys().all(|m| m.len() < 2) { amount(&c, &dims, None, &w.money) } else { number(&c) } } else {
            let v = m.iter().map(|v| w.vars[*v].name.as_str()).collect::<Vec<_>>().join(" × ");
            if c.is_one() { v } else { format!("{} × {v}", number(&c)) }
        };
        if !s.is_empty() { s.push_str(" + ") }
        s.push_str(&t);
    }
    if s.is_empty() { "0".into() } else { s }
}
/// "10 + marbles of Joy", "80 euros − the discount"
pub fn worth(w: &World, p: &Poly) -> String {
    let part = |neg: bool| Poly(p.0.iter().filter(|(_, c)| c.is_neg() == neg).map(|(m, c)| (m.clone(), c.abs())).collect());
    let (up, down) = (part(false), part(true));
    if down.0.is_empty() { sum(w, &up, 1) } else { format!("{} − {}", sum(w, &up, 1), sum(w, &down, 1).replace(" + ", " − ")) }
}
/// "a + b = c"
fn equation(w: &World, p: &Poly) -> String {
    let split = |neg: bool| Poly(p.0.iter().filter(|(_, c)| c.is_neg() == neg).map(|(m, c)| (m.clone(), c.abs())).collect());
    format!("{} = {}", sum(w, &split(false), 1), sum(w, &split(true), 1))
}
/// The equations a result rests on, in the order of the story
pub fn steps(w: &World, used: Used) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for (i, e) in w.eqs.iter().enumerate() { if used >> i & 1 == 1 { let s = equation(w, &e.p); if !v.contains(&s) { v.push(s) } } }
    v
}
