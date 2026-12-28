//! Whole numbers: every x is m q + r with r from 0 to m - 1, and each of these cases is settled by multiplying out.
use super::algebra::*;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_num::{Int, Rat};
use quod_poly::Poly;
use std::sync::Arc;

/// `t = by k + rest for a whole k`
struct Rest { k: Arc<str>, of: Term, by: i64, rest: i64 }
fn rest_of(g: &Term) -> Option<Rest> {
    let (k, b) = g.binds("some")?;
    let [w, e] = b.of("&")?;
    w.of::<1>("whole")?;
    let [t, r] = e.of("=")?;
    let mut a = Atoms(vec![name(&k)]);
    let c = a.poly(r)?.univariate(0)?;
    Some(Rest { k, of: t.clone(), by: c.get(1)?.to_i64()?, rest: c[0].to_i64()? })
}
/// Does it say of something that it leaves a remainder, or that it does not?
fn on_rest(g: &Term) -> bool { rest_of(g).is_some() || g.of::<1>("~").is_some_and(|[p]| rest_of(p).is_some()) }
/// The common multiple of all that is divided by
pub fn modulus(t: &Term, m: &mut Int) {
    if let Some(r) = rest_of(t) { *m = m.lcm(&Int::from(r.by)); return }
    if let Some([s]) = t.of("whole") { if let Some(p) = Atoms::default().poly(s) { p.terms().for_each(|x| *m = m.lcm(x.1.den())); } return }
    t.split().1.iter().for_each(|a| modulus(a, m));
}
pub fn whole_poly(p: &Poly) -> bool { p.terms().all(|x| x.1.is_int()) }
/// p = by * K + d with 0 <= d < by, if the terms with letters are divisible
fn divided(p: &Poly, by: i64) -> Option<(Poly, i64)> {
    let c = p.terms().find(|t| t.0.iter().all(|e| *e == 0)).map_or(Rat::zero(), |t| t.1.clone());
    if !c.is_int() { return None }
    let d = c.num().div_floor(&Int::from(by)).1.to_i64()?;
    let k = p.sub(&Poly::constant(d.into())).scale(&Rat::frac(1, by));
    whole_poly(&k).then_some((k, d))
}

impl Prover<'_, '_> {
    pub fn about_wholes(&self, goal: &Term) -> bool {
        goal.of::<1>("some").is_some() || goal.of::<1>("whole").is_some() || goal.of::<1>("~").is_some_and(|[p]| p.of::<1>("some").is_some()) || goal.of::<2>("|").or(goal.of("&")).is_some_and(|[p, q]| self.about_wholes(p) && self.about_wholes(q))
    }
    /// Two things are known about remainders that cannot both be, as in `n^2 is even` and `n^2 is odd`
    pub fn rests_clash(&mut self) -> Try {
        if let Some((f, no)) = self.cx.iter().find_map(|f| { let no = not(&f.says); self.cx.iter().find(|g| g.says.same(&no)).map(|g| (f.clone(), g.clone())) }) { return Some(self.w.clash(&f, &no, &name("False"))) }
        let known: Vec<Fact> = self.cx.iter().filter(|f| on_rest(&f.says)).cloned().collect();
        for (k, h) in known.iter().enumerate() {
            // One that is denied would have to hold; one that holds would have to be denied
            let denied = h.says.of::<1>("~").map(|[p]| p.clone());
            let goal = denied.clone().unwrap_or_else(|| not(&h.says));
            let was = self.cx.clone();
            self.cx.retain(|f| !on_rest(&f.says) || known[k + 1..].iter().any(|g| g.id == f.id));
            let f = if known.len() > k + 1 || denied.is_some() { self.remainders(&goal) } else { None };
            self.cx = was;
            if let Some(f) = f { return Some(if denied.is_some() { self.w.clash(&f, h, &name("False")) } else { self.w.clash(h, &f, &name("False")) }) }
        }
        None
    }
    pub fn remainders(&mut self, goal: &Term) -> Try {
        if let Some(f) = self.settle(goal) { return Some(f) }
        // What is supposed about remainders goes into the statement, so that it changes with the letters
        let f = self.cx.iter().filter(|f| on_rest(&f.says)).rev().fold(goal.clone(), |g, f| imp(&f.says, &g));
        let given: Vec<Fact> = self.cx.iter().filter(|f| on_rest(&f.says)).cloned().collect();
        let mut names = Default::default();
        f.names(&mut names);
        let mut letters: Vec<Term> = self.cx.iter().filter_map(|h| h.says.of::<1>("whole").or(h.says.of("Nat")).map(|t| t[0].clone())).filter(|t| t.as_name().is_some_and(|n| names.contains(n))).collect();
        letters.sort_by_key(Term::to_string);
        letters.dedup();
        if letters.is_empty() || letters.len() > 3 || has_power(&f) { return None }
        let mut m = Int::from(1);
        modulus(&f, &mut m);
        let m = m.to_i64().filter(|m| *m <= 120)?;
        let m = [1, 2, 3, 4].iter().map(|k| k * m).filter(|m| *m > 1 && m.pow(letters.len() as u32) <= 150).find(|m| all_settled(&f, &letters, *m))?;
        let before = self.notes.len();
        let was = std::mem::take(&mut self.cx);
        self.cx = was.iter().filter(|h| !on_rest(&h.says)).cloned().collect();
        let done = self.each_rest(&f, &letters, m);
        self.cx = was;
        let done = done?;
        self.notes.truncate(before);
        self.tell_cases(&f, &letters, m);
        Some(self.w.rule_mp(&done, &given.iter().collect::<Vec<_>>()))
    }
    /// The cases with what the formula is in each, if there are few
    fn tell_cases(&mut self, f: &Term, letters: &[Term], m: i64) {
        let who = letters.iter().map(say).collect::<Vec<_>>();
        let count = m.pow(letters.len() as u32);
        self.notes.push(format!("Divide {} by {m}: what is left over is {}. So there are {count} cases.", who.join(" and "), if m == 2 { "0 or 1".into() } else { format!("one of the numbers 0 to {}", m - 1) }));
        // One conclusion about a remainder, behind the conditions
        let (mut goal, mut given) = (f.clone(), vec![]);
        while let Some([p, q]) = goal.of("=>") { given.push(p.clone()); goal = q.clone(); }
        let inside = goal.of::<1>("~").map_or(goal.clone(), |[p]| p.clone());
        let (Some(r), true) = (rest_of(&inside), count <= 6) else { self.notes.push("Put each case into the formula and multiply it out: every time it comes out as the statement says.".into()); return };
        let names = ["qa", "qb", "qc"];
        for c in 0..count {
            let rest = |j: usize| c / m.pow(j as u32) % m;
            let at = |t: &Term| letters.iter().enumerate().fold(t.clone(), |t, (j, x)| t.swap(x, &plus(&times(&number(m), &name(names[j])), &number(rest(j)))));
            let case = letters.iter().enumerate().map(|(j, x)| { let x = say(x); if rest(j) == 0 { format!("{x} = {m} {}", names[j]) } else { format!("{x} = {m} {} + {}", names[j], rest(j)) } }).collect::<Vec<_>>().join(" and ");
            if given.iter().any(|g| g.of::<1>("~").map_or(rest_of(g).is_some() && !settled(&at(g)), |[p]| settled(&at(p)))) { self.notes.push(format!("{case}: the condition does not hold, so nothing is to be shown.")); continue }
            let mut a = Atoms::default();
            let Some((k, d)) = a.poly(&at(&r.of)).and_then(|p| divided(&p, r.by)) else { continue };
            self.notes.push(format!("{case}: {} = {} · {}{}.", say(&r.of), r.by, { let k = a.term(&k); if k.as_name().is_some() || k.as_number().is_some_and(|k| !k.is_neg()) { say(&k) } else { format!("({})", say(&k)) } }, if d == 0 { String::new() } else { format!(" + {d}, which leaves {d}") }));
        }
    }
    pub(super) fn each_rest(&mut self, f: &Term, letters: &[Term], m: i64) -> Try {
        let Some((x, more)) = letters.split_first() else { return self.leaf(f) };
        let (q, r) = [("qa", "ra"), ("qb", "rb"), ("qc", "rc")][more.len()];
        let mm = number(m);
        let (nm, pm) = (self.nat(&mm)?, self.w.rule_li(&Rat::from(m)));
        let wx = self.known(|w, k| w.whole(x, k))?;
        let h = self.w.lemma("wholeRest", &[x, &mm], &[&nm, &pm, &wx]);
        let mq = times(&mm, &name(q));
        // H(e): below m, and then the statement for m q + e
        let form = |e: &Term| imp(&pos(&minus(&mm, e)), &f.swap(x, &plus(&mq, e)));
        self.take(&h, q, f, |me, h| me.take(h, r, f, |me, h| {
            let (_, h) = me.w.halves(h)?;
            let (nr, h) = me.w.halves(&h)?;
            let (e, low) = me.w.halves(&h)?;
            let (k, u) = (name("ka"), name("ua"));
            // From m on there is nothing
            let over = plus(&mm, &k);
            let last = form(&over);
            let mut all = me.suppose(&nat(&k), |me, nk| me.suppose(&pos(&minus(&mm, &over)), |me, p| {
                let p = me.w.recast("Pos", p, &neg(&k));
                let n = me.w.lemma("natNn", &[&k], &[nk]);
                let f = me.w.lemma("nnClash", &[&k], &[&n, &p]);
                let [_, goal] = last.of("=>")?;
                Some(me.w.anything(&f, goal))
            }))?;
            for i in (0..m).rev() {
                if me.w.stuck() { return None }
                let n = number(i);
                let here = f.swap(x, &plus(&mq, &n));
                let f = me.each_rest(&here, more, m)?;
                let f = me.w.rule_im(&pos(&minus(&mm, &n)), &f);
                let e = me.w.rule_ri(&n, &plus(&n, &number(0)));
                let zero = me.w.rule_rw("ua", &form(&u), &e, &f);
                let step = me.w.suppose(&nat(&k), |w, nk| {
                    let g = Fact { id: all.id.clone(), says: all.says.clone() };
                    let g = if i + 1 == m { let g = w.rule_ge("ka", &g); w.rule_sp(&g, &[&k]) } else { w.rule_sp(&g, &[&k]) };
                    let g = w.rule_mp(&g, &[nk]);
                    let s = w.rule_ri(&plus(&number(i + 1), &k), &plus(&n, &plus(&k, &number(1))));
                    Some(w.rule_rw("ua", &form(&u), &s, &g)).ok_or(())
                }).ok()?;
                let step = me.w.rule_ge("ka", &step);
                all = me.w.lemma("natStep", &[&fun("ua", &form(&plus(&n, &u)))], &[&zero, &step]);
            }
            let g = me.w.rule_sp(&all, &[&name(r)]);
            let g = me.w.rule_mp(&g, &[&nr]);
            let s = me.w.rule_ri(&plus(&number(0), &name(r)), &name(r));
            let g = me.w.rule_rw("ua", &form(&u), &s, &g);
            let g = me.w.rule_mp(&g, &[&low]);
            let e = me.w.turned(&e);
            Some(me.w.rule_rw("ua", &f.swap(x, &u), &e, &g))
        }))
    }
    fn leaf(&mut self, f: &Term) -> Try {
        if let Some([p, q]) = f.of("=>") {
            let q = q.clone();
            return self.suppose(&p.clone(), |me, h| {
                // One supposition that cannot be is enough
                if let Some(no) = me.impossible(h) { return Some(me.w.anything(&no, &q)) }
                me.leaf(&q)
            });
        }
        if f.of::<1>("some").is_some() && !self.is_quotient(f) { return self.witness_by(f, 0) }
        self.settle(f)
    }
    /// False, if t = by k + rest is not possible for a whole k, or if it is denied and holds
    fn impossible(&mut self, h: &Fact) -> Try {
        if let Some([p]) = h.says.of("~") {
            let f = self.settle(&p.clone())?;
            return Some(self.w.clash(&f, h, &name("False")));
        }
        let r = rest_of(&h.says)?;
        let (_, p) = self.normal(&r.of)?;
        let (_, d) = divided(&p.sub(&Poly::constant(r.rest.into())), r.by)?;
        if d == 0 { return None }
        let taken: Vec<&str> = ["rb", "ra", "rc", "nb"].into_iter().filter(|z| !self.cx.iter().any(|f| f.says.has(&name(z)))).collect();
        let z = *taken.first()?;
        self.take(h, z, &name("False"), |me, h| {
            let (wz, e) = me.w.halves(h)?;
            let (atoms, p) = me.normal(&r.of)?;
            let (k, d) = divided(&p.sub(&Poly::constant(r.rest.into())), r.by)?;
            // by (z - K) = d with 0 < d < by
            let (by, x) = (number(r.by), minus(&name(z), &atoms.term(&k)));
            let wx = me.known(|w, k| w.whole(&x, k))?;
            me.cx.push(wz);
            let (l, dd) = (times(&by, &x), number(d));
            let n = me.cx.len();
            me.cx.push(e);
            let e = me.equal(&l, &dd);
            me.cx.truncate(n - 1);
            let a = me.w.rule_li(&Rat::from(d));
            let b = me.w.rule_li(&Rat::from(r.by - d));
            let b = me.w.recast("Pos", &b, &minus(&by, &dd));
            Some(me.w.lemma("wholeNone", &[&x, &by, &dd], &[&wx, &e?, &a, &b]))
        })
    }
    /// s = t cannot be for whole numbers, because s - t is never divisible by some m: x^2 + y^2 = 3 leaves 1, 2 or 3 of 4
    pub fn no_remainder(&mut self, goal: &Term) -> Try {
        let [p] = goal.of("~")?;
        let [s, t] = p.of("=")?;
        let (p, d) = (p.clone(), minus(s, t));
        let mut a = Atoms::default();
        let all = a.poly(&d).filter(whole_poly)?;
        if a.0.is_empty() || a.0.len() > 3 || a.0.iter().any(|x| x.as_name().is_none()) { return None }
        // A square leaves few remainders of these
        for m in [4i64, 3, 5, 7, 8, 9, 11, 13, 16].into_iter().filter(|m| m.pow(a.0.len() as u32) <= 150) {
            let terms: Vec<(&[u32], i64)> = all.terms().map(|(e, c)| Some((&e[..], c.num().div_floor(&Int::from(m)).1.to_i64()?))).collect::<Option<_>>()?;
            let hit = |c: i64| terms.iter().map(|(e, k)| e.iter().enumerate().fold(*k, |v, (j, n)| (0..*n).fold(v, |v, _| v * (c / m.pow(j as u32) % m) % m))).sum::<i64>() % m == 0;
            if (0..m.pow(a.0.len() as u32)).any(hit) { continue }
            let (k, dd) = (name("xd"), a.term(&all));
            let body = |t: &Term| and(&call("whole", &[&k]), &eq(t, &times(&number(m), &k)));
            let Some(never) = self.remainders(&not(&some("xd", &body(&dd)))) else { continue };
            self.notes.insert(0, format!("If the sides were equal, {} would be 0, and 0 is divisible by {m}. But it is never divisible by {m}:", say(&dd)));
            return self.refuse(&p, |me, h| {
                me.know(h);
                let e = me.equal(&dd, &times(&number(m), &number(0)))?;
                let w = me.known(|w, k| w.whole(&number(0), k))?;
                let f = me.w.both(&w, &e);
                let f = me.w.there_is("xd", &body(&dd), &number(0), &f);
                Some(me.w.clash(&f, &never, &name("False")))
            });
        }
        None
    }
    /// s = t cannot be for whole numbers: by K = d with 0 < d < by, as in 4 a + 6 b = 1
    pub fn no_multiple(&mut self, goal: &Term) -> Try {
        let [p] = goal.of("~")?;
        let [s, t] = p.of("=")?;
        let (p, d) = (p.clone(), minus(s, t));
        let mut a = Atoms::default();
        let all = a.poly(&d)?;
        let by = all.terms().filter(|t| t.0.iter().any(|e| *e > 0)).try_fold(Int::from(0), |g, t| t.1.is_int().then(|| g.gcd(t.1.num())))?.to_i64().filter(|b| *b > 1)?;
        let (k, d) = divided(&all, by)?;
        if d == 0 { return None }
        let (x, by_, dd) = (a.term(&k.neg()), number(by), number(d));
        let wx = self.known(|w, k| w.whole(&x, k))?;
        self.notes.push(format!("If the sides were equal, {by} times the whole number {} would be {d}. But {d} is no multiple of {by}.", say(&x)));
        self.refuse(&p, |me, _| {
            let e = me.equal(&times(&by_, &x), &dd)?;
            let a = me.w.rule_li(&Rat::from(d));
            let b = me.w.rule_li(&Rat::from(by - d));
            let b = me.w.recast("Pos", &b, &minus(&by_, &dd));
            Some(me.w.lemma("wholeNone", &[&x, &by_, &dd], &[&wx, &e, &a, &b]))
        })
    }
    /// The polynomial of t after the equations for powers, and its letters
    pub fn normal(&mut self, t: &Term) -> Option<(Atoms, Poly)> {
        let eqs: Vec<[Term; 2]> = self.equations().iter().filter_map(|e| { let [l, r] = e.says.of("=")?; l.of::<2>("^").filter(|[_, n]| natural(n).is_none()).map(|_| [l.clone(), r.clone()]) }).collect();
        let mut atoms = Atoms::sorted(&std::iter::once(t).chain(eqs.iter().flatten()).collect::<Vec<_>>());
        // Longer exponents are replaced first
        atoms.0.sort_by_key(|a| std::cmp::Reverse(if a.of::<2>("^").is_some() { a.to_string().len() } else { 0 }));
        let polys: Vec<Poly> = eqs.iter().map(|[l, r]| Some(atoms.poly(l)?.sub(&atoms.poly(r)?))).collect::<Option<_>>()?;
        let p = atoms.poly(t)?;
        Some(if polys.is_empty() { (atoms, p) } else { let p = Ideal::new(&polys).rest(&p)?.0; (atoms, p) })
    }
    /// A statement about remainders that can be read off the formula
    pub fn settle(&mut self, goal: &Term) -> Try {
        if let Some(r) = rest_of(goal) {
            let (atoms, p) = self.normal(&r.of)?;
            let rest = Poly::constant(r.rest.into());
            if let Some((k, 0)) = divided(&p.sub(&rest), r.by) { return self.this_one(goal, &atoms.term(&k)) }
            // n^2 = 2 (2 k^2 + 2 k) + 1 is known: the other side shows it
            for e in self.equations() {
                let Some([a, b]) = e.says.of::<2>("=").map(|[a, b]| [a.clone(), b.clone()]) else { continue };
                for (a, b) in [(&a, &b), (&b, &a)] {
                    let mut all = Atoms::sorted(&[&r.of, a, b]);
                    let (Some(of), Some(l), Some(o)) = (all.poly(&r.of), all.poly(a), all.poly(b)) else { continue };
                    if of != l || of.is_zero() { continue }
                    if let Some((k, 0)) = divided(&o.sub(&rest), r.by) { if let Some(f) = self.this_one(goal, &all.term(&k)) { return Some(f) } }
                }
            }
            return None;
        }
        if let Some([p]) = goal.of("~") {
            let p = p.clone();
            rest_of(&p)?;
            return self.refuse(&p, |me, h| me.impossible(h));
        }
        if let Some([p, q]) = goal.of("|") {
            let (p, q) = (p.clone(), q.clone());
            if let Some(f) = self.settle(&p) { return Some(self.w.left(&f, &q)) }
            let f = self.settle(&q)?;
            return Some(self.w.right(&p, &f));
        }
        if let Some([p, q]) = goal.of("&") {
            let (p, q) = (p.clone(), q.clone());
            let (a, b) = (self.settle(&p)?, self.settle(&q)?);
            return Some(self.w.both(&a, &b));
        }
        let [t] = goal.of("whole")?;
        let t = t.clone();
        let mut a = Atoms::default();
        let p = a.poly(&t)?;
        if !whole_poly(&p) { return None }
        let s = a.term(&p);
        let f = self.known(|w, k| w.whole(&s, k))?;
        Some(self.w.recast("whole", &f, &t))
    }
    /// `there is a whole k with t = by k + rest`, with K for k
    pub fn this_one(&mut self, goal: &Term, k: &Term) -> Try {
        let r = rest_of(goal)?;
        let (_, body) = goal.binds("some")?;
        let f = self.known(|w, known| w.whole(k, known))?;
        let e = body.put(&r.k, k);
        let [_, e] = e.of("&")?;
        let [s, t] = e.of("=")?;
        let g = self.equal(&s.clone(), &t.clone())?;
        let h = self.w.both(&f, &g);
        Some(self.w.there_is(&r.k, &body, k, &h))
    }
}
pub fn has_power(t: &Term) -> bool { t.of::<2>("^").is_some_and(|[_, n]| natural(n).is_none()) || match t.node() { Node::Apply(a, b) => has_power(a) || has_power(b), Node::Fun(_, b) => has_power(b), _ => false } }

/// Whether the cases modulo m can all be read off
fn all_settled(f: &Term, letters: &[Term], m: i64) -> bool {
    let Some((x, more)) = letters.split_first() else { return settled(f) };
    (0..m).all(|i| all_settled(&f.swap(x, &plus(&times(&number(m), &name(["qa", "qb", "qc"][more.len()])), &number(i))), more, m))
}
fn settled(f: &Term) -> bool {
    let rest = |g: &Term| { let r = rest_of(g)?; Some(divided(&Atoms::default().poly(&r.of)?.sub(&Poly::constant(r.rest.into())), r.by)?.1) };
    if let Some([p, q]) = f.of("=>") { return rest(p).is_some_and(|d| d != 0) || p.of("~").is_some_and(|[p]| rest(p) == Some(0)) || settled(q) }
    if let Some([p, q]) = f.of("|") { return settled(p) || settled(q) }
    if let Some([p, q]) = f.of("&") { return settled(p) && settled(q) }
    if let Some([p]) = f.of("~") { return rest(p).is_some_and(|d| d != 0) }
    if let Some([t]) = f.of("whole") { return Atoms::default().poly(t).is_some_and(|p| whole_poly(&p)) }
    rest(f) == Some(0)
}
