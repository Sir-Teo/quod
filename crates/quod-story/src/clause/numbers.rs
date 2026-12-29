//! The numbers and units that a clause tells: none of them may get lost.
use crate::grammar::*;
use crate::lex::int;
use crate::words::Unit;
use quod_num::Rat;

/// Is there a number anywhere in it?
pub fn number_in(n: &Np) -> bool {
    let np = number_in;
    !matches!(n.amt, Amt::No) || n.size.is_some() || n.time.is_some() || n.per != Per::No || n.more != 0 || n.other || n.of.iter().chain(&n.own).chain(&n.than).any(|x| np(x)) || n.and.iter().any(np) || n.post.iter().any(|p| np(&p.np)) || !n.rel.is_empty() || !n.ratio.is_empty()
}
pub fn numbered(c: &Clause) -> bool {
    let np = |n: &Np| number_in(n) || n.nth.is_some();
    c.subj.iter().chain(&c.objs).chain(c.pps.iter().map(|p| &p.np)).any(np) || c.adj.is_some() || c.to.is_some() || c.not
}
/// The numbers that a clause tells, each with the forms in which it can stand in an equation
pub fn told_numbers(c: &Clause) -> Vec<Vec<Rat>> {
    fn put(n: &Rat, size: &Rat, v: &mut Vec<Vec<Rat>>) {
        if n.is_one() && size.is_one() || n.is_zero() { return }
        let x = n * size;
        let mut f = vec![n.clone(), x.clone(), n.recip(), x.recip()];
        // One hour is known only by its minutes: a one stands in every equation
        if n.is_one() { f = vec![x.clone(), x.recip()] }
        if size.is_one() { f.push(&int(12) * n) }
        v.push(f.iter().map(|r| r.abs()).collect());
    }
    fn amt(a: &Amt, v: &mut Vec<Vec<Rat>>) {
        match a {
            Amt::Num(n) => put(n, &Rat::one(), v),
            // "25 percent off", "a third fewer": what is left of it can stand in an equation too
            Amt::Part(n) | Amt::Times(n) => { put(n, &Rat::one(), v); if let (false, Some(f)) = (n.is_one() || n.is_zero(), v.last_mut()) { let one = Rat::one(); f.extend([(&one - n).abs(), &one + n]) } }
            Amt::Unit(n, u) => put(n, &u.size, v),
            _ => {}
        }
    }
    fn np(n: &Np, v: &mut Vec<Vec<Rat>>) {
        // "Every night" is no number
        if n.and.is_empty() && !(["every", "each"].contains(&n.det.as_str()) && matches!(&n.amt, Amt::Unit(x, _) if x.is_one())) { amt(&n.amt, v) }
        if let Some((x, u)) = &n.size { put(x, &u.size, v) }
        if let Some((m, _)) = n.time { v.push(vec![int(m), int(m + 720)]) }
        n.ratio.iter().for_each(|r| put(r, &Rat::one(), v));
        if let Per::Of(p) = &n.per { if !matches!(&p.amt, Amt::Unit(x, _) if x.is_one()) { np(p, v) } }
        n.of.iter().chain(&n.own).chain(&n.than).for_each(|x| np(x, v));
        n.and.iter().chain(n.post.iter().map(|p| &p.np)).for_each(|x| np(x, v));
        n.rel.iter().for_each(|c| v.extend(told_numbers(c)));
    }
    let mut v = vec![];
    c.subj.iter().chain(&c.objs).chain(c.pps.iter().map(|p| &p.np)).for_each(|n| np(n, &mut v));
    if let Some(a) = &c.adj { amt(&a.by, &mut v); if let Some(t) = &a.times { put(t, &Rat::one(), &mut v) } a.than.iter().for_each(|n| np(n, &mut v)) }
    if let Some(t) = &c.to { v.extend(told_numbers(t)) }
    v
}
/// The units that are used
pub(super) fn units_in(c: &Clause) -> Vec<Unit> {
    fn np(n: &Np, v: &mut Vec<Unit>) {
        if let Amt::Unit(_, u) | Amt::AskUnit(u) = &n.amt { v.push(u.clone()) }
        if let Some((_, u)) = &n.size { v.push(u.clone()) }
        if let Per::Of(p) = &n.per { np(p, v) }
        for x in n.of.iter().chain(&n.own).chain(&n.than) { np(x, v) }
        for x in n.and.iter().chain(n.post.iter().map(|p| &p.np)) { np(x, v) }
    }
    let mut v = vec![];
    for n in c.subj.iter().chain(&c.objs).chain(c.pps.iter().map(|p| &p.np)) { np(n, &mut v) }
    if let Some(Amt::Unit(_, u) | Amt::AskUnit(u)) = c.adj.as_ref().map(|a| &a.by) { v.push(u.clone()) }
    v
}
pub type Slots = Vec<(String, Np)>;
/// Is it asked for?
pub fn asks(n: &Np) -> bool {
    matches!(n.amt, Amt::Ask | Amt::AskUnit(_))
}
/// "How much", "what": asked, and nothing said of what
pub fn bare(n: &Np) -> bool {
    n.amt == Amt::Ask && n.noun.is_empty() && n.more == 0
}
