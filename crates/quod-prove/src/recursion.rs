//! Sequences by their first value and a rule for the next one: "if a_1 = 1 and a_(n+1) = 2 a_n + 1 then a_n = 2^n - 1". The
//! sequence is a function of which the file supposes just that, and the proof goes from each number to the next.
use crate::logic::*;
use crate::sentence::{self, symbols};
use crate::statement::*;
use crate::term::{all, and, eq, fun, imp, inv, le, minus, name, number, plus, power, say as words, times, Node, Term};
use crate::ways::equal::inverses;
use crate::write::{questions, Book, Fact, Writer};
use crate::{accept, solved, Judged, Outcome, Prover, Try};
use quod_expr::Expr;
use quod_num::Rat;

struct Rule { a: String, n: String, start: i64, first: Rat, next: Expr, claim: Claim }
/// The value a_n in a formula while it is read
const VALUE: &str = "y";
/// a_{n+1}, a_n+1 before a sign, a(n + 1): all as a_(n+1), without spaces inside
fn tidy(t: &str) -> String {
    let mut t = t.replace(['{', '['], "(").replace(['}', ']'], ")").replace("( ", "(").replace(" )", ")");
    for w in ["n", "k"] { for s in ["+ 1", "+1 ", " +1"] { t = t.replace(&format!("_({w}{s})"), &format!("_({w}+1)")).replace(&format!("_({w} {s})"), &format!("_({w}+1)")); } t = t.replace(&format!("_{w}+1 ="), &format!("_({w}+1) =")).replace(&format!("_({w})"), &format!("_{w}")); }
    t
}
fn read(text: &str) -> Option<Rule> {
    let mut t = tidy(text.trim().trim_end_matches(['.', '?', '!']).trim());
    for w in [" for all natural numbers n", " for all natural n", " for every natural number n", " for all n >= 1", " for all n >= 0", " for n >= 1", " for n >= 0", " for all n", " for every n"] { t = t.replace(w, ""); }
    for w in [" then ", " and ", " prove that ", " show that ", ", ", "; ", ". ", ": "] { t = t.replace(w, "\n"); }
    const BEFORE: &[&str] = &["prove that ", "show that ", "is it true that ", "prove ", "if ", "let ", "given ", "with ", "then ", "and ", "the sequence with ", "the sequence ", "a sequence has ", "a sequence with ", "where "];
    let (mut start, mut step, mut claim) = (None, None, None);
    for c in t.split('\n').map(str::trim).filter(|c| !c.is_empty()) {
        let mut c = c;
        while let Some(r) = BEFORE.iter().find_map(|w| c.strip_prefix(w)) { c = r.trim(); }
        if claim.is_some() { return None }
        let (l, r, rel) = [("<=", Rel::Le), (">=", Rel::Ge), ("≤", Rel::Le), ("≥", Rel::Ge), ("<", Rel::Lt), (">", Rel::Gt), ("=", Rel::Eq)].iter().find_map(|(s, rel)| c.split_once(s).map(|(l, r)| (l.trim(), r.trim(), *rel)))?;
        let (a, at) = l.split_once('_')?;
        if a.len() != 1 || !a.starts_with(|c: char| c.is_ascii_lowercase()) { return None }
        if let (Ok(k), Rel::Eq) = (at.parse::<i64>(), rel) {
            if start.is_some() || !(0..=1).contains(&k) { return None }
            start = Some((a.to_string(), k, value(&sentence::formula(r)?, &Values::new())?));
            continue;
        }
        let n = at.trim_matches(['(', ')']).split('+').next()?.to_string();
        if !["n", "k"].contains(&&*n) || a == n || a == VALUE { return None }
        let formula = |t: &str| { let e = sentence::formula(&t.replace(&format!("{a}_{n}"), &format!(" {VALUE} ")))?; symbols(&e).iter().all(|s| **s == *n || **s == *VALUE).then_some(e) };
        if at == format!("({n}+1)") { if step.is_some() || rel != Rel::Eq { return None } let e = formula(r)?; step = Some((a.to_string(), n, e)); }
            else if at == n { let e = formula(r)?; if symbols(&e).iter().any(|s| **s == *VALUE) { return None } claim = Some((a.to_string(), n, Claim::Rel(rel, Expr::sym(VALUE), e))); }
            else { return None }
    }
    let ((a, start, first), (b, n, next), (c, m, claim)) = (start?, step?, claim?);
    (a == b && b == c && n == m).then_some(Rule { a, n, start, first, next, claim })
}
pub fn judge(text: &str) -> Option<Judged> {
    // Every question of the program comes by here
    if text.len() > 300 || text.matches('_').count() < 3 { return None }
    let r = read(text)?;
    let shown = |e: &Expr| say(&e.subst_raw(&Expr::sym(VALUE), &Expr::sym("A#"))).replace("A#", &format!("{}_{}", r.a, r.n));
    let Claim::Rel(rel, _, wanted) = &r.claim else { return None };
    let (a, n) = (&r.a, &r.n);
    let reading = format!("for every sequence with {a}_{} = {} and {a}_({n} + 1) = {} for every {n} from {} on: {a}_{n} {} {} for every {n} from {} on", r.start, r.first, shown(&r.next), r.start, rel.sign(), say(wanted), r.start);
    let done = |outcome| Some(Judged { reading: reading.clone(), statement: None, asked: true, outcome });
    // The first terms
    let mut v = r.first.clone();
    let mut row = vec![];
    for k in r.start..r.start + 25 {
        let at = Values::from([(VALUE.into(), v.clone()), (n.as_str().into(), Rat::from(k))]);
        row.push(v.to_string());
        if r.claim.holds(&at) == Some(false) { return done(Outcome::Fails(format!("The sequence begins {}. For {n} = {k} the claim gives {}", row.join(", "), value(wanted, &at)?))) }
        match value(&r.next, &at) { Some(w) if w.num().bits() + w.den().bits() < 2000 => v = w, Some(_) => break, None => return done(Outcome::CannotTell(format!("The rule has no value after {}.", row.join(", ")))) }
    }
    let Some(f) = file(&r, &reading) else { return done(Outcome::CannotTell(format!("I have no proof. It holds for the first {} terms.", row.len()))) };
    done(Outcome::Proved(f))
}
/// 1/2 as the number that it is
fn numbers(t: Term) -> Term {
    let mut list = vec![];
    inverses(&t, &mut list);
    list.iter().filter_map(|d| Some((d, d.as_number().filter(|r| !r.is_zero())?))).fold(t, |t, (d, r)| t.swap(&inv(d), &number(r.recip())))
}
fn file(r: &Rule, reading: &str) -> Option<crate::File> {
    let (f, n, from, one) = (name(&r.a), name(&r.n), number(r.start), number(1));
    let term = |e: &Expr, at: &Term| -> Option<Term> { let mut l = Lower::new(vec![r.n.as_str().into(), VALUE.into()]); let t = numbers(l.term(e)?); Some(t.swap(&name(VALUE), &f.apply(at)).swap(&n, at)) };
    let says = |at: &Term| -> Option<Term> { let mut l = Lower::new(vec![r.n.as_str().into(), VALUE.into()]); Some(numbers(l.claim(&r.claim)?).swap(&name(VALUE), &f.apply(at)).swap(&n, at)) };
    let late = r.start > 0;
    let sized = |at: &Term, p: Term| imp(&nat(at), &if late { imp(&le(&from, at), &p) } else { p });
    let rule = all(&r.n, &sized(&n, eq(&f.apply(&plus(&n, &one)), &term(&r.next, &n)?)));
    let begin = eq(&f.apply(&from), &number(r.first.clone()));
    let result = all(&r.n, &sized(&n, says(&n)?));
    let goal = all(&r.a, &imp(&begin, &imp(&rule, &result)));
    let mut w = Writer::new(Book::shared(), vec![(r.a.as_str().into(), "(-> num num)".into()), (r.n.as_str().into(), "num".into())])?;
    // That the value is a number goes with it, because an order needs it
    let whole = |at: &Term| Some(and(&real(&f.apply(at)), &says(at)?));
    let c = {
        let mut me = Prover::new(&mut w);
        let c = me.suppose(&begin, |me, b| {
            let b = b.clone();
            me.suppose(&rule, |me, step| {
                let every = me.by_rule(&f, r.start, &b, &step.clone(), &whole)?;
                let g = me.suppose(&nat(&n), |me, nn_| {
                    let nn_ = nn_.clone();
                    if !late { return me.from_rule(&every, &n, &nn_, None) }
                    me.suppose(&le(&from, &n), |me, l| { let l = me.w.lemma("leUse", &[&from, &n], &[l]); me.from_rule(&every, &n, &nn_, Some(&l)) })
                })?;
                Some(me.w.rule_ge(&r.n, &g))
            })
        })?;
        me.w.rule_ge(&r.a, &c)
    };
    if c.says != goal { return None }
    let (means, can) = questions(&goal);
    let means = match means { Some(q) => Some(solved(&mut w, &q)?), None => None };
    // Such a sequence, so that the condition is no empty one: the claim itself if it is a formula, or c q^n + b if the rule is
    // q a_n + m. The 0 keeps 3^n from being written as (^ 3), a function without its number
    let uc = name("uc");
    let one_of_them = match &r.claim {
        Claim::Rel(Rel::Eq, _, e) => term(e, &uc),
        _ if symbols(&r.next).iter().all(|s| **s == *VALUE) => (|| {
            let at = |y: i64| value(&r.next, &Values::from([(VALUE.into(), Rat::from(y))]));
            let (m, q) = (at(0)?, &at(1)? - &at(0)?);
            if at(5)? != &(&q * &Rat::from(5)) + &m || q.is_zero() { return None }
            if q.is_one() { return Some(plus(&number(&r.first - &(&m * &Rat::from(r.start))), &times(&number(m), &uc))) }
            let b = &m / &(&Rat::one() - &q);
            let c = &(&r.first - &b) / &if late { q.clone() } else { Rat::one() };
            Some(plus(&times(&number(c), &power(&number(q), &uc)), &number(b)))
        })(),
        _ => None,
    };
    let can = can.zip(one_of_them).and_then(|(q, t)| Prover::new(&mut w).example(&q, &[fun("uc", &plus(&t, &number(0)))]));
    let (k, goes) = (if r.n == "k" { "j" } else { "k" }, words(&name(&r.a)));
    let notes = vec![format!("Beginning: {goes}_{} is {}, and that fits the claim.", r.start, r.first), format!("Step: suppose that the claim holds for {k}. The rule gives {goes}_({k} + 1). Put in what is known of {goes}_{k}, and the claim for {k} + 1 comes out."), format!("So it goes over from each number to the next one, and holds for every {} from {} on.", r.n, r.start)];
    accept(&w, reading, &[], &[], &c, means.as_ref(), can.as_ref(), None, notes)
}
impl Prover<'_, '_> {
    /// `for all n: p(n)` from the first value b and the rule for the next one, where p(n) speaks of f(n)
    fn by_rule(&mut self, f: &Term, start: i64, b: &Fact, step: &Fact, p: &dyn Fn(&Term) -> Option<Term>) -> Try {
        let (from, one, k, u) = (number(start), number(1), name("ka"), name("ua"));
        let was = std::mem::take(&mut self.cx);
        let done = (|| {
            let first = {
                let (goal, v) = (p(&from)?, b.says.split().1.get(1).map(|t| (*t).clone())?);
                let (g, e) = (self.solve(&goal.swap(&f.apply(&from), &v))?, self.w.turned(b));
                self.w.rule_rw("ua", &goal.swap(&f.apply(&from), &u), &e, &g)
            };
            let up = plus(&k, &one);
            let next = self.suppose(&nat(&k), |me, nk| {
                let nk = nk.clone();
                let go = |me: &mut Self, more: Option<&Fact>| me.suppose(&p(&k)?, |me, _| {
                    let g = me.w.rule_sp(step, &[&k]);
                    let g = me.w.rule_mp(&g, &[&nk]);
                    let g = match more { Some(m) => { let l = me.w.lemma("leMake", &[&from, &k], &[m]); me.w.rule_mp(&g, &[&l]) } None => g };
                    me.know(&g);
                    // The rule instead of the next value, and back
                    let [_, t] = g.says.of("=")?;
                    let (t, goal, e) = (t.clone(), p(&up)?, me.w.turned(&g));
                    me.powers(&t);
                    let r = me.real(&t)?;
                    me.know(&r);
                    let c = me.solve(&goal.swap(&f.apply(&up), &t))?;
                    Some(me.w.rule_rw("ua", &goal.swap(&f.apply(&up), &u), &e, &c))
                });
                if start > 0 { me.suppose(&nn(&minus(&k, &from)), |me, m| { let m = m.clone(); go(me, Some(&m)) }) } else { go(me, None) }
            })?;
            let next = self.w.rule_ge("ka", &next);
            let p = fun("uc", &p(&name("uc"))?);
            Some(if start > 0 { let nf = self.nat(&from)?; self.w.lemma("inductFrom", &[&p, &from], &[&nf, &first, &next]) } else { self.w.lemma("induct", &[&p], &[&first, &next]) })
        })();
        self.cx = was;
        done
    }
    /// What `by_rule` gives, for n. Of two parts the second
    fn from_rule(&mut self, every: &Fact, n: &Term, natural: &Fact, above: Option<&Fact>) -> Try {
        let g = self.w.rule_sp(every, &[n]);
        let g = self.w.rule_mp(&g, &[natural]);
        let g = match above { Some(l) => self.w.rule_mp(&g, &[l]), None => g };
        Some(self.w.halves(&g).map_or(g, |h| h.1))
    }
    /// That f(n) is a number, for a sequence f by a rule
    pub(crate) fn real_by_rule(&mut self, t: &Term) -> Try {
        let Node::Apply(f, n) = t.node() else { return None };
        if !f.as_name()?.starts_with(|c: char| c.is_ascii_lowercase()) { return None }
        let step = self.cx.iter().find(|r| r.says.binds("all").is_some_and(|(v, b)| { let mut e = b; while let Some([_, q]) = e.of::<2>("=>") { e = q.clone(); } e.of::<2>("=").is_some_and(|[l, _]| *l == f.apply(&plus(&name(&v), &number(1)))) }))?.clone();
        let (b, start) = [0, 1].into_iter().find_map(|k| Some((self.cx.iter().find(|e| e.says.of::<2>("=").is_some_and(|[l, r]| *l == f.apply(&number(k)) && r.as_number().is_some()))?.clone(), k)))?;
        let nn_ = self.nat(n)?;
        let every = self.by_rule(f, start, &b, &step, &|at| Some(real(&f.apply(at))))?;
        let above = if start > 0 { Some(self.sure_nn(&minus(n, &number(start)))?) } else { None };
        self.from_rule(&every, n, &nn_, above.as_ref())
    }
}
