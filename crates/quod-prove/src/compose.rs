//! One proof file from the lines of a sheet. Each line has a closed statement of its own that was proved already; here they are
//! put into the places where the pupil wrote them. What does not fit gives no file, and nothing false can come of a slip:
//! quod-proof checks the whole.
use crate::logic::*;
use crate::refute::search;
use crate::sheet::Act;
use crate::statement::*;
use crate::term::*;
use crate::ways::Prover;
use crate::write::{Book, Fact, Writer};
use crate::{finished, statement, File};
use quod_expr::Expr;
use quod_num::Rat;
use std::sync::Arc;

struct Maker<'a> { root: &'a Statement, all: Vec<Arc<str>> }

pub(crate) fn file(s: &Statement, all: &[Arc<str>], acts: &[Act]) -> Option<File> {
    let l = s.lower(false)?;
    let e = l.whole(s);
    let mut letters = l.letters.clone();
    for x in all { if !letters.iter().any(|y| y.0 == *x) { letters.push((x.clone(), "num".into())); } }
    let mut w = Writer::new(Book::shared(), letters)?;
    w.most = 60_000;
    // The letter of a step gets another name than the one in the statement: that one is still in use around it
    let m = Maker { root: s, all: all.iter().cloned().chain(["kb".into()]).collect() };
    let left = l.sums.len() * 3 + s.letters.len() + 2 * l.roots.len() + l.sorts.len() + l.given.len();
    let c = m.enter(&mut Prover::new(&mut w), &e, left, acts)?;
    finished(w, s, false, &l, &e, &c, vec![], search(s).fits.as_ref())
}
/// The letter x with another name, everywhere
fn renamed(a: &Act, x: &str, y: &str) -> Act {
    let c = |c: &Claim| at(c, x, y);
    let st = |s: &Statement| Statement { there: s.there, letters: s.letters.iter().map(|l| if *l.name == *x { Letter { name: y.into(), sort: l.sort } } else { l.clone() }).collect(), given: s.given.iter().map(c).collect(), added: s.added, claim: c(&s.claim) };
    let all = |v: &[Act]| v.iter().map(|a| renamed(a, x, y)).collect();
    let parts = |v: &[(Claim, Vec<Act>)]| v.iter().map(|(p, v)| (c(p), all(v))).collect();
    match a {
        Act::Have(s) => Act::Have(st(s)),
        Act::Name { letter, says, value, whole } => Act::Name { letter: letter.clone(), says: c(says), value: value.subst_raw(&Expr::sym(x), &Expr::sym(y)), whole: whole.as_ref().map(st) },
        Act::Cases { goal, cover, cases } => Act::Cases { goal: c(goal), cover: st(cover), cases: parts(cases) },
        Act::Against { goal, supposed, acts } => Act::Against { goal: c(goal), supposed: c(supposed), acts: all(acts) },
        Act::Ways { goal, ways } => Act::Ways { goal: c(goal), ways: parts(ways) },
        Act::Induct { .. } => a.clone(),
    }
}
fn at(c: &Claim, x: &str, y: &str) -> Claim { crate::sheet::map(c, &|e| e.subst_raw(&Expr::sym(x), &Expr::sym(y))) }

impl Maker<'_> {
    fn enter(&self, me: &mut Prover, goal: &Term, left: usize, acts: &[Act]) -> Try {
        if left == 0 { return self.run(me, acts, goal) }
        if let Some((x, b)) = goal.binds("all") {
            let f = self.enter(me, &b, left - 1, acts)?;
            return Some(me.w.rule_ge(&x, &f));
        }
        let [p, q] = goal.of("=>")?;
        me.suppose(&p.clone(), |me, _| self.enter(me, &q.clone(), left - 1, acts))
    }
    /// A claim as it stands in the file, with the same letters for its sums as in the statement
    fn term(&self, me: &mut Prover, c: &Claim) -> Option<Term> {
        let letters = self.all.iter().map(|n| Letter { name: n.clone(), sort: Sort::Whole }).collect();
        // A root has its own letters p and q, and gives none to others
        let given = self.root.all_claims().filter(|c| !matches!(c, Claim::NoRoot(_))).cloned().collect();
        let l = Statement { there: false, letters, given, added: 0, claim: c.clone() }.lower(false)?;
        let bound: Vec<_> = l.letters.iter().filter(|l| *l.0 != *"kb").cloned().collect();
        me.w.declare(&bound).then_some(l.claim)
    }
    fn formula(&self, me: &mut Prover, e: &Expr) -> Option<Term> { self.term(me, &Claim::Rel(Rel::Eq, e.clone(), 0.into()))?.of("=").map(|[a, _]| a.clone()) }
    /// The claim of a closed statement, for the letters around it
    fn have(&self, me: &mut Prover, s: &Statement) -> Try {
        let l = s.lower(false)?;
        let e = l.whole(s);
        let bound: Vec<_> = l.letters.iter().filter(|l| *l.0 != *"kb").cloned().collect();
        if !me.w.declare(&bound) { return None }
        let want = self.term(me, &s.claim)?;
        let mut f = statement(me.w, &e, &mut vec![])?;
        // The letters are named as in e: a fact that is the same up to them may have others
        let mut shape = e;
        while !f.says.same(&want) {
            if let Some((x, b)) = shape.binds("all") {
                f = me.w.rule_sp(&f, &[&name(&x)]);
                shape = b;
                continue;
            }
            let [p, q] = shape.of::<2>("=>").map(|[p, q]| [p.clone(), q.clone()])?;
            let h = me.cx.iter().find(|h| h.says.same(&p)).cloned().or_else(|| me.solve(&p))?;
            f = me.w.rule_mp(&f, &[&h]);
            shape = q;
        }
        Some(f)
    }
    /// A claim in the form that is wanted
    fn as_goal(&self, me: &mut Prover, f: Fact, goal: &Term) -> Try {
        if f.says.same(goal) { return Some(f) }
        me.know(&f);
        me.solve(goal)
    }
    fn run(&self, me: &mut Prover, acts: &[Act], goal: &Term) -> Try {
        let Some((a, rest)) = acts.split_first() else {
            return me.cx.iter().find(|f| f.says.same(goal)).cloned().or_else(|| me.solve(goal));
        };
        let f = match a {
            Act::Have(s) => {
                let f = self.have(me, s)?;
                // 0 = 1: the contradiction
                if f.says == eq(&number(0), &number(1)) {
                    let f = me.w.turned(&f);
                    let no = me.w.lemma("oneNotZero", &[], &[]);
                    return Some(me.w.clash(&f, &no, goal));
                }
                f
            }
            Act::Name { letter, says, value, whole } => {
                let there = self.named(me, letter, says, value, whole.as_ref())?;
                return me.take(&there, letter, goal, |me, _| self.run(me, rest, goal));
            }
            Act::Cases { goal: c, cover, cases } => {
                let h = self.have(me, cover)?;
                { let c = self.term(me, c)?; self.cases(me, &h, cases, &c)? }
            }
            Act::Against { goal: Claim::NoRoot(k), supposed, acts } => self.no_root(me, *k, supposed, acts, goal)?,
            Act::Against { goal: c, supposed, acts } => {
                let (c, p) = (self.term(me, c)?, self.term(me, supposed)?);
                let no = me.suppose(&p, |me, _| self.run(me, acts, &name("False")))?;
                let f = me.suppose(&not(&c), |me, _| { let h = me.solve(&p)?; Some(me.w.rule_mp(&no, &[&h])) })?;
                me.w.lemma("contrary", &[&c], &[&f])
            }
            Act::Ways { goal: c, ways } => {
                let [a, b] = self.term(me, c)?.of::<2>("&").map(|[a, b]| [a.clone(), b.clone()])?;
                let mut one = |g: &Term, acts: &[Act]| { let [p, q] = g.of("=>")?; let (p, q) = (p.clone(), q.clone()); me.suppose(&p, |me, _| self.run(me, acts, &q)) };
                let (a, b) = (one(&a, &ways[0].1)?, one(&b, &ways[1].1)?);
                me.w.both(&a, &b)
            }
            Act::Induct { goal: c, letter, low, first, start, step } => { let t = self.term(me, c)?; self.induct(me, &t, c, letter, *low, first, start, step)? }
        };
        if f.says.same(goal) { return Some(f) }
        let n = me.cx.len();
        me.know(&f);
        let f = self.run(me, rest, goal);
        me.cx.truncate(n);
        f
    }
    /// √k = p/q leads to a contradiction for a fraction that is reduced, so there is none at all. That every fraction can be
    /// reduced is a lemma
    fn no_root(&self, me: &mut Prover, k: i64, supposed: &Claim, acts: &[Act], goal: &Term) -> Try {
        let r = crate::sheet::odd_prime(k)?;
        let [p, q, no] = ["p", "q", "False"].map(name);
        let e = self.term(me, supposed)?;
        let (tk, tr) = (number(k), number(r));
        let unlike = not(&zero(&q));
        let parts = |x: &Term| { let u = name("ud"); not(&some("ud", &and(&whole(&u), &eq(x, &times(&tr, &u))))) };
        let either = or(&parts(&p), &parts(&q));
        let f = me.suppose(&nat(&p), |me, _| me.suppose(&nat(&q), |me, _| me.suppose(&unlike, |me, _| me.suppose(&e, |me, _| me.suppose(&either, |me, _| self.run(me, acts, &no))))))?;
        let f = me.w.rule_ge("q", &f);
        let f = me.w.rule_ge("p", &f);
        let (nr, above) = (me.nat(&tr)?, me.solve(&pos(&minus(&tr, &number(1))))?);
        let f = me.w.lemma("reducedRoot", &[&tk, &tr], &[&nr, &above, &f]);
        let [h] = goal.of("~")?;
        let h = h.clone();
        me.refuse(&h, |me, h| me.take(h, "p", &no, |me, h| me.take(&h.clone(), "q", &no, |me, h| {
            let (a, t) = me.w.halves(h)?;
            let (b, t) = me.w.halves(&t)?;
            let (c, d) = me.w.halves(&t)?;
            let f = me.w.rule_sp(&f, &[&p, &q]);
            Some(me.w.rule_mp(&f, &[&a, &b, &c, &d]))
        })))
    }
    fn cases(&self, me: &mut Prover, h: &Fact, cases: &[(Claim, Vec<Act>)], goal: &Term) -> Try {
        let ((_, acts), more) = cases.split_first()?;
        if more.is_empty() {
            let n = me.cx.len();
            me.know(h);
            let f = self.run(me, acts, goal);
            me.cx.truncate(n);
            return f;
        }
        let [p, q] = h.says.of::<2>("|").map(|[p, q]| [p.clone(), q.clone()])?;
        let a = me.suppose(&p, |me, _| self.run(me, acts, goal))?;
        let b = me.w.rule_as(&q);
        let b = self.cases(me, &b, more, goal)?;
        let b = me.w.rule_im(&q, &b);
        Some(me.w.lemma("orCases", &[&p, &q, goal], &[h, &a, &b]))
    }
    /// `there is an x with this equation`, by the value that solves it
    fn named(&self, me: &mut Prover, x: &str, says: &Claim, value: &Expr, whole: Option<&Statement>) -> Try {
        let v = self.formula(me, value);
        let e = self.term(me, says)?;
        let kind = if whole.is_some() { "whole" } else { "Real" };
        let body = and(&call(kind, &[&name(x)]), &e);
        let there = some(x, &body);
        let with = |me: &mut Prover, v: &Term| {
            let is = if kind == "Real" { me.real(v)? } else { me.known(|w, k| w.whole(v, k))? };
            let e = e.put(x, v);
            let [a, b] = e.of("=")?;
            let f = me.equal(&a.clone(), &b.clone())?;
            let both = me.w.both(&is, &f);
            Some(me.w.there_is(x, &body, v, &both))
        };
        let Some(s) = whole else { return with(me, &v?) };
        if let Claim::Whole(_) = s.claim { return with(me, &v?) }
        let h = self.have(me, s)?;
        if h.says.same(&there) { return Some(h) }
        let shift = if let Claim::Rest { of, by, rest, .. } = &s.claim {
            // x is the quotient and a number more
            let some = Values::from_iter(symbols(value).into_iter().map(|x| (x, Rat::from(0))));
            let r = &crate::statement::value(value, &some)? - &(&(&crate::statement::value(of, &some)? - &Rat::from(*rest)) / &Rat::from(*by));
            r.is_int().then_some(r)?
        } else { Rat::zero() };
        me.take(&h, "qa", &there, |me, _| { let q = name("qa"); with(me, &if shift.is_zero() { q } else { plus(&q, &number(shift)) }) })
    }
    #[allow(clippy::too_many_arguments)]
    fn induct(&self, me: &mut Prover, goal: &Term, c: &Claim, x: &str, low: i64, first: &[Statement], start: &(i64, Vec<Act>), step: &(Arc<str>, Vec<Act>)) -> Try {
        let (n, m) = (name(x), start.0);
        if low > 0 && !first.is_empty() { return None }
        let at = |t: &Term| goal.swap(&n, t);
        let own = |me: &mut Prover, c: &Claim, by: &Expr| self.term(me, &crate::sheet::map(c, &|e| e.subst_raw(&Expr::sym(x), by)));
        let mm = number(m);
        let first_goal = own(me, c, &m.into())?;
        let z = self.run(me, &start.1, &first_goal)?;
        let z = self.as_goal(me, z, &at(&mm))?;
        let (k, one) = (name("kb"), number(1));
        let acts: Vec<Act> = step.1.iter().map(|a| renamed(a, &step.0, "kb")).collect();
        let next = plus(&k, &one);
        let want = own(me, c, &Expr::call("Plus", vec![Expr::sym("kb"), 1.into()]))?;
        // What is supposed about n around it says nothing about k
        let above = nn(&minus(&k, &mm));
        let s = me.suppose(&nat(&k), |me, nk| {
            me.sums_at(&k, nk);
            let last = |me: &mut Prover| me.suppose(&at(&k), |me, _| { let f = self.run(me, &acts, &want)?; self.as_goal(me, f, &at(&next)) });
            if m == 0 { last(me) } else { me.suppose(&above, |me, _| last(me)) }
        })?;
        let s = me.w.rule_ge("kb", &s);
        let p = fun("uc", &at(&name("uc")));
        let u = name("ua");
        let (nx, all) = (me.nat(&n)?, if m == 0 { me.w.lemma("induct", &[&p], &[&z, &s]) } else { let nm = me.nat(&mm)?; me.w.lemma("inductFrom", &[&p, &mm], &[&nm, &z, &s]) });
        if m == 0 || low == m {
            let f = me.w.rule_sp(&all, &[&n]);
            let f = me.w.rule_mp(&f, &[&nx]);
            if m == 0 { return Some(f) }
            let far = me.solve(&nn(&minus(&n, &mm)))?;
            return Some(me.w.rule_mp(&f, &[&far]));
        }
        // From m on it is so. For the numbers m - 1, ..., 0 it was tried, and each brings it one number further down:
        // for all natural k it holds for j + k
        let far = plus(&mm, &k);
        let mut down = me.suppose(&nat(&k), |me, nk| {
            let nf = me.nat(&far)?;
            let f = me.w.rule_sp(&all, &[&far]);
            let low = me.w.lemma("natNn", &[&k], &[nk]);
            let low = me.w.recast("0<=", &low, &minus(&far, &mm));
            Some(me.w.rule_mp(&f, &[&nf, &low]))
        })?;
        down = me.w.rule_ge("kb", &down);
        for j in (0..m).rev() {
            let jj = number(j);
            let form = |t: &Term| at(&plus(&jj, t));
            let f = self.have(me, &first[j as usize])?;
            let f = self.as_goal(me, f, &at(&jj))?;
            let e = me.w.rule_ri(&jj, &plus(&jj, &number(0)));
            let zero = me.w.rule_rw("ua", &at(&u), &e, &f);
            let up = me.suppose(&nat(&k), |me, nk| {
                let g = me.w.rule_sp(&down, &[&k]);
                let g = me.w.rule_mp(&g, &[nk]);
                let e = me.w.rule_ri(&plus(&number(j + 1), &k), &plus(&jj, &next));
                Some(me.w.rule_rw("ua", &at(&u), &e, &g))
            })?;
            let up = me.w.rule_ge("kb", &up);
            down = me.w.lemma("natStep", &[&fun("ua", &form(&u))], &[&zero, &up]);
        }
        let f = me.w.rule_sp(&down, &[&n]);
        let f = me.w.rule_mp(&f, &[&nx]);
        let e = me.w.rule_ri(&plus(&number(0), &n), &n);
        Some(me.w.rule_rw("ua", &at(&u), &e, &f))
    }
}
use crate::sentence::symbols;
