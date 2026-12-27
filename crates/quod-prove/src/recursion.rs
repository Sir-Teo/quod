//! Sequences by their first value and a rule for the next one: "if a_1 = 1 and a_(n+1) = 2 a_n + 1 then a_n = 2^n - 1". The
//! sequence is a function of which the file supposes just that, and the proof goes from each number to the next.
use crate::logic::*;
use crate::sentence::{self, symbols};
use crate::statement::*;
use crate::term::{all, and, eq, fun, imp, inv, le, minus, name, number, plus, power, times, Node, Term};
use crate::ways::{algebra::Atoms, equal::inverses};
use crate::write::{questions, Book, Fact, Writer};
use crate::{accept, solved, Judged, Outcome, Prover, Try};
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::Poly;

/// The terms are called by their distance from the first one that the rule speaks of. `firsts` are as many as the rule looks back
struct Rule { a: String, n: String, start: i64, firsts: Vec<Rat>, next: Expr, claim: Claim, wide: bool }
/// The values a_n and a_(n + 1) in a formula while it is read
const VALUES: [&str; 2] = ["q", "w"];
/// `a(0)`, `f(n + 1)`: a letter and in brackets behind it a number or a letter that counts. Nobody writes a product like that
pub(crate) fn applied(t: &str) -> Option<char> {
    let c: Vec<char> = t.chars().collect();
    (0..c.len()).find_map(|k| {
        if !c[k].is_ascii_alphabetic() || k > 0 && (c[k - 1].is_alphabetic() || c[k - 1] == '_') || c.get(k + 1) != Some(&'(') { return None }
        let inside: String = c[k + 2..].iter().take_while(|c| **c != ')').filter(|c| **c != ' ').collect();
        let counts = |w: &str| ["n", "k", "m", "x", "t"].contains(&w) && !w.starts_with(c[k]);
        (!inside.is_empty() && inside.chars().all(|c| c.is_ascii_digit()) || counts(&inside)).then_some(c[k])
    })
}
/// a_{n+1}, a(n + 1), a_n+1 before a sign: all as a_(n+1), without spaces inside
fn tidy(t: &str) -> String {
    let mut t = t.replace(['{', '['], "(").replace(['}', ']'], ")").replace("( ", "(").replace(" )", ")");
    if let Some(a) = applied(&t).filter(|_| !t.contains('_')) {
        let (c, mut out): (Vec<char>, String) = (t.chars().collect(), String::new());
        for k in 0..c.len() { out.push(c[k]); if c[k] == a && c.get(k + 1) == Some(&'(') && !(k > 0 && c[k - 1].is_alphabetic()) { out.push('_'); } }
        t = out;
    }
    for w in ["n", "k"] {
        for (s, d) in [("+", 1), ("+", 2), ("-", 1), ("-", 2)] {
            for x in [format!("{w} {s} {d}"), format!("{w}{s} {d}"), format!("{w} {s}{d}")] { t = t.replace(&format!("_({x})"), &format!("_({w}{s}{d})")); }
            t = t.replace(&format!("_{w}{s}{d} ="), &format!("_({w}{s}{d}) ="));
        }
        t = t.replace(&format!("_({w})"), &format!("_{w}"));
    }
    for d in 0..=2 { t = t.replace(&format!("_({d})"), &format!("_{d}")); }
    t
}
/// `for all n >= 1` at the end of a part: what is left, and the first n if one is named
fn range<'a>(c: &'a str, n: &str) -> Option<(&'a str, Option<i64>)> {
    let Some((l, r)) = c.rsplit_once(" for ").or(c.strip_prefix("for ").map(|r| ("", r))) else { return Some((c, None)) };
    let r = ["all ", "every ", "each "].iter().find_map(|w| r.strip_prefix(w)).unwrap_or(r);
    let r = ["natural numbers", "natural number", "natural", "whole numbers", "integers", "integer"].iter().find_map(|w| r.strip_prefix(w)).unwrap_or(r).trim();
    if r.is_empty() || r == n { return Some((l, None)) }
    let r = r.strip_prefix(n)?.trim();
    let (r, more) = if let Some(r) = r.strip_prefix(">=").or(r.strip_prefix('≥')) { (r, 0) } else { (r.strip_prefix('>')?, 1) };
    Some((l, Some(r.trim().parse::<i64>().ok()? + more)))
}
fn read(text: &str) -> Option<Rule> {
    let mut t = tidy(crate::sentence::calm(text));
    let n = ["n", "k"].into_iter().find(|w| t.contains(&format!("_{w}")))?;
    for w in [" for all ", " for every ", " for each ", " for n ", " for k "] { t = t.replace(&format!(",{w}"), w); }
    for w in [" then ", " and ", " prove that ", " show that ", ", ", "; ", ". ", ": "] { t = t.replace(w, "\n"); }
    const BEFORE: &[&str] = &["prove that ", "show that ", "is it true that ", "prove ", "if ", "let ", "given ", "with ", "then ", "and ", "the sequence with ", "the sequence ", "a sequence has ", "a sequence with ", "where "];
    let mut name_: Option<String> = None;
    let (mut firsts, mut step, mut claim) = (vec![], None, None);
    for c in t.split('\n').map(|c| c.trim().trim_end_matches([',', '.', ';'])).filter(|c| !c.is_empty()) {
        let mut c = c;
        while let Some(r) = BEFORE.iter().find_map(|w| c.strip_prefix(w)) { c = r.trim(); }
        if claim.is_some() { return None }
        let (c, from) = range(c, n)?;
        let sign = [("<=", Rel::Le), (">=", Rel::Ge), ("≤", Rel::Le), ("≥", Rel::Ge), ("<", Rel::Lt), (">", Rel::Gt), ("=", Rel::Eq)].iter().find_map(|(s, rel)| c.split_once(s).map(|(l, r)| (l.trim(), r.trim(), *rel)));
        let (l, r) = match &sign { Some((l, r, _)) => (*l, *r), None => c.split_once(" is ").map(|(l, r)| (l.trim(), r.trim()))? };
        let (a, at) = l.split_once('_')?;
        if a.len() != 1 || !a.starts_with(|c: char| c.is_ascii_alphabetic()) || name_.as_ref().is_some_and(|o| o != a) || a == n { return None }
        name_ = Some(a.into());
        if let (Ok(k), Some((_, _, Rel::Eq))) = (at.parse::<i64>(), &sign) {
            if from.is_some() || step.is_some() { return None }
            firsts.push((k, value(&sentence::formula(r)?, &Values::new())?));
            continue;
        }
        let shift = |t: &str| -> Option<i64> { if t == n { return Some(0) } let r = t.strip_prefix('(')?.strip_suffix(')')?.strip_prefix(n)?; r.strip_prefix('+').unwrap_or(r).parse().ok() };
        let at = shift(at)?;
        // The terms in it as letters of their own, and how far each is from n
        let formula = |t: &str| -> Option<(Expr, Vec<i64>)> {
            let (mut out, mut rest, mut list) = (String::new(), t, vec![]);
            // u, v and y stand for the terms from here on, so nobody else may use them
            let mine = |t: &str| t.contains(['u', 'v', 'y']);
            while let Some(k) = rest.find(&format!("{a}_")) {
                if rest[..k].ends_with(char::is_alphabetic) || mine(&rest[..k]) { return None }
                let tail = &rest[k + 2..];
                let end = if tail.starts_with('(') { tail.find(')')? + 1 } else { 1 };
                let s = shift(&tail[..end])?;
                if !list.contains(&s) { list.push(s); }
                out += &format!("{} ({}) ", &rest[..k], TERMS[list.iter().position(|x| *x == s)?]);
                if list.len() > 2 { return None }
                rest = &tail[end..];
            }
            if mine(rest) { return None }
            let e = sentence::formula(&(out + rest))?;
            symbols(&e).iter().all(|s| **s == *n || TERMS.contains(&&**s)).then_some((e, list))
        };
        if let Some((_, _, Rel::Eq)) = sign { if step.is_none() {
            let (e, list) = formula(r)?;
            if !list.is_empty() {
                let low = *list.iter().min()?;
                let order = at - low;
                if !(1..=2).contains(&order) || list.iter().any(|s| *s >= at) { return None }
                // In the terms of the lowest one: a_(n - 1) = ... becomes a_n = ...
                let e = list.iter().zip(TERMS).fold(e.subst_raw(&Expr::sym(n), &shifted(n, -low)), |e, (s, t)| e.subst_raw(&Expr::sym(t), &Expr::sym(VALUES[(s - low) as usize])));
                step = Some((order as usize, e, from.map(|f| f + low)));
                continue;
            }
        } }
        if at != 0 || step.is_none() { return None }
        let of = Expr::sym(VALUES[0]);
        let c = match sign {
            Some((_, r, rel)) => { let (e, list) = formula(r)?; if !list.is_empty() { return None } Claim::Rel(rel, of, e) }
            None => match r.trim_start_matches("always ") {
                "even" => Claim::Rest { of, by: 2, rest: 0, never: false }, "odd" => Claim::Rest { of, by: 2, rest: 1, never: false },
                "positive" => Claim::Rel(Rel::Gt, of, 0.into()), "a whole number" | "an integer" | "whole" => Claim::Whole(of),
                r => { let by = r.strip_prefix("divisible by ").or(r.strip_prefix("a multiple of "))?.trim().parse::<i64>().ok().filter(|d| (1..=1000).contains(d))?; Claim::Rest { of, by, rest: 0, never: false } }
            },
        };
        claim = Some((c, from));
    }
    let ((order, next, ruled), (claim, claimed)) = (step?, claim?);
    let start = firsts.first()?.0;
    if firsts.len() != order || !(0..=1).contains(&start) || firsts.iter().enumerate().any(|(j, f)| f.0 != start + j as i64) || ruled.is_some_and(|r| r != start) || claimed.is_some_and(|c| c < start) { return None }
    Some(Rule { a: name_?, n: n.into(), start, firsts: firsts.into_iter().map(|f| f.1).collect(), next, claim, wide: claimed.is_some_and(|c| c > start) })
}
const TERMS: [&str; 3] = ["u", "v", "y"];
fn shifted(n: &str, by: i64) -> Expr { if by == 0 { Expr::sym(n) } else { Expr::call("Plus", vec![Expr::sym(n), by.into()]) } }
pub fn judge(text: &str) -> Option<Judged> {
    // Every question of the program comes by here
    if text.len() > 300 || text.matches('_').count() < 3 && text.matches('(').count() < 3 { return None }
    let r = read(text)?;
    let (a, n) = (&r.a, &r.n);
    let shown = |e: &Expr| say(&e.subst_raw(&Expr::sym(VALUES[0]), &Expr::sym("A#")).subst_raw(&Expr::sym(VALUES[1]), &Expr::sym("B#"))).replace("A#", &format!("{a}_{n}")).replace("B#", &format!("{a}_({n} + 1)"));
    let begin: Vec<String> = r.firsts.iter().enumerate().map(|(j, v)| format!("{a}_{} = {v}", r.start + j as i64)).collect();
    let claimed = r.claim.say().replace(VALUES[0], &format!("{a}_{n}"));
    let reading = format!("for every sequence with {} and {a}_({n} + {}) = {} for every {n} from {} on: {claimed} for every {n} from {} on", begin.join(", "), r.firsts.len(), shown(&r.next), r.start, r.start);
    let done = |outcome| Some(Judged { reading: reading.clone(), statement: None, asked: true, outcome });
    // The first terms
    let mut v = r.firsts.clone();
    let mut row: Vec<String> = vec![];
    for k in r.start..r.start + 25 {
        let mut at = Values::from([(VALUES[0].into(), v[0].clone()), (n.as_str().into(), Rat::from(k))]);
        if let Some(w) = v.get(1) { at.insert(VALUES[1].into(), w.clone()); }
        row.push(v[0].to_string());
        if r.claim.holds(&at) == Some(false) {
            if r.wide { return done(Outcome::CannotTell(format!("It is wrong for {n} = {k}, and I look at such sequences only from their first term on."))) }
            return done(Outcome::Fails(match &r.claim { Claim::Rel(_, _, e) if value(e, &at).is_some() => format!("The sequence begins {}. For {n} = {k} the claim gives {}", row.join(", "), value(e, &at)?), _ => format!("The sequence begins {}. For {n} = {k} the claim is wrong", row.join(", ")) }))
        }
        match value(&r.next, &at) { Some(w) if w.num().bits() + w.den().bits() < 2000 => { v.remove(0); v.push(w); } Some(_) => break, None => return done(Outcome::CannotTell(format!("The rule has no value after {}.", row.join(", ")))) }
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
    // The names in a file are small: capital letters are those of sums and of n!
    let small = r.a.to_ascii_lowercase();
    // q and w stand for the values here, so a sequence with such a name gets another one in the file
    let small = if VALUES.contains(&&*small) { "a".to_string() } else { small };
    if small == r.n || !may_be_letter(&small) { return None }
    let (f, n, from, one, order) = (name(&small), name(&r.n), number(r.start), number(1), r.firsts.len() as i64);
    let mut l = Lower::new([&*r.n, VALUES[0], VALUES[1], &small].map(Into::into).to_vec());
    let (next, claim) = (numbers(l.term(&r.next)?), numbers(l.claim(&r.claim)?));
    if !l.roots.is_empty() || !l.curves.is_empty() { return None }
    let put = |t: &Term, at: &Term| t.swap(&name(VALUES[1]), &f.apply(&plus(at, &one))).swap(&name(VALUES[0]), &f.apply(at)).swap(&n, at);
    let says = |at: &Term| Some(put(&claim, at));
    let late = r.start > 0;
    let sized = |at: &Term, p: Term| imp(&nat(at), &if late { imp(&le(&from, at), &p) } else { p });
    let rule = all(&r.n, &sized(&n, eq(&f.apply(&plus(&n, &number(order))), &put(&next, &n))));
    let begin: Vec<Term> = r.firsts.iter().enumerate().map(|(j, v)| eq(&f.apply(&number(r.start + j as i64)), &number(v.clone()))).collect();
    let result = all(&r.n, &sized(&n, says(&n)?));
    let inner = all(&small, &begin.iter().rev().fold(imp(&rule, &result), |t, b| imp(b, &t)));
    let goal = l.around(inner);
    let letters: Vec<_> = l.letters().into_iter().filter(|x| !VALUES.contains(&&*x.0)).map(|x| if *x.0 == *small { (x.0, "(-> num num)".into()) } else { x }).collect();
    let mut w = Writer::new(Book::shared(), letters)?;
    // That the value is a number goes with it, because an order needs it
    let whole = |at: &Term| Some(and(&real(&f.apply(at)), &says(at)?));
    let mut at_last = |me: &mut Prover, given: &[Fact]| {
        let (step, firsts) = given.split_last()?;
        let every = me.by_rule(&f, r.start, firsts, step, &whole)?;
        let g = me.suppose(&nat(&n), |me, nn_| {
            let nn_ = nn_.clone();
            if !late { return me.from_rule(&every, &n, &nn_, None, order > 1) }
            me.suppose(&le(&from, &n), |me, l| { let l = me.w.lemma("leUse", &[&from, &n], &[l]); me.from_rule(&every, &n, &nn_, Some(&l), order > 1) })
        })?;
        Some(me.w.rule_ge(&r.n, &g))
    };
    let c = Prover::new(&mut w).opened(&goal, &f, &mut vec![], begin.len() + 1, &mut at_last)?;
    if c.says != goal { return None }
    let (means, can) = questions(&goal);
    let means = match means { Some(q) => Some(solved(&mut w, &q)?), None => None };
    // Such a sequence, so that the condition is no empty one: the claim itself if it is a formula, or c q^n + b if the rule is
    // q a_n + m. The 0 keeps 3^n from being written as (^ 3), a function without its number
    let uc = name("uc");
    let one_of_them = match &r.claim {
        _ if !l.sums().is_empty() => None,
        Claim::Rel(Rel::Eq, ..) => claim.of::<2>("=").map(|[_, e]| put(e, &uc)),
        _ if order == 1 && symbols(&r.next).iter().all(|s| **s == *VALUES[0]) => (|| {
            let at = |y: i64| value(&r.next, &Values::from([(VALUES[0].into(), Rat::from(y))]));
            let (m, q) = (at(0)?, &at(1)? - &at(0)?);
            if at(5)? != &(&q * &Rat::from(5)) + &m || q.is_zero() { return None }
            if q.is_one() { return Some(plus(&number(&r.firsts[0] - &(&m * &Rat::from(r.start))), &times(&number(m), &uc))) }
            let b = &m / &(&Rat::one() - &q);
            let c = &(&r.firsts[0] - &b) / &if late { q.clone() } else { Rat::one() };
            Some(plus(&times(&number(c), &power(&number(q), &uc)), &number(b)))
        })(),
        _ => None,
    };
    let can = can.zip(one_of_them).and_then(|(q, t)| Prover::new(&mut w).example(&q, &[fun("uc", &plus(&t, &number(0)))]));
    let (k, a) = (if r.n == "k" { "j" } else { "k" }, &r.a);
    let beginning: Vec<String> = r.firsts.iter().enumerate().map(|(j, v)| format!("{a}_{} is {v}", r.start + j as i64)).collect();
    let notes = if order == 1 {
        vec![format!("Beginning: {}, and that fits the claim.", beginning[0]), format!("Step: suppose that the claim holds for {k}. The rule gives {a}_({k} + 1). Put in what is known of {a}_{k}, and the claim for {k} + 1 comes out."), format!("So it goes over from each number to the next one, and holds for every {} from {} on.", r.n, r.start)]
    } else {
        vec![format!("Beginning: {}, and both fit the claim.", beginning.join(" and ")), format!("The rule looks back at two terms. So we suppose the claim for two neighbours, {k} and {k} + 1, and show it for {k} + 2."), format!("Step: the rule gives {a}_({k} + 2). Put in what is known of {a}_{k} and {a}_({k} + 1), and the claim for {k} + 2 comes out."), format!("So it goes over from each pair of neighbours to the next one, and holds for every {} from {} on.", r.n, r.start)]
    };
    let mut notes = notes;
    if !l.sums().is_empty() { notes.insert(0, "Of n! two things are used: 0! = 1 and (k + 1)! = (k + 1)·k!.".into()); }
    accept(&w, reading, &[], &[], &c, means.as_ref(), can.as_ref(), None, notes)
}
/// What is done with the first values and the rule
type Ending<'a> = &'a mut dyn FnMut(&mut Prover, &[Fact]) -> Try;
impl Prover<'_, '_> {
    /// Takes off what stands before the result: the functions with their rules, and behind the letter f as many conditions as `count`
    fn opened(&mut self, goal: &Term, f: &Term, given: &mut Vec<Fact>, count: usize, then: Ending) -> Try {
        if given.len() == count { return then(self, given) }
        if let Some((x, b)) = goal.binds("all") { let c = self.opened(&b, f, given, count, then)?; return Some(self.w.rule_ge(&x, &c)) }
        let [p, q] = goal.of("=>")?;
        let (p, q) = (p.clone(), q.clone());
        let mine = p.has(f);
        self.suppose(&p, |me, h| { if mine { given.push(h.clone()); } let c = me.opened(&q, f, given, count, then); if mine { given.pop(); } c })
    }
    /// `for all n: p(n)` from the first values and the rule for the next one, where p(n) speaks of f(n). With two first values it is
    /// p(n) and p(n + 1)
    fn by_rule(&mut self, f: &Term, start: i64, firsts: &[Fact], step: &Fact, p: &dyn Fn(&Term) -> Option<Term>) -> Try {
        let (from, one, k, u, two) = (number(start), number(1), name("ka"), name("ua"), firsts.len() > 1);
        let was = std::mem::take(&mut self.cx);
        // The rules of n! and of sums stay
        self.cx = was.iter().filter(|h| !h.says.has(f) && (h.says.binds("all").is_some() || h.says.of::<2>("=").is_some_and(|[l, _]| matches!(l.node(), Node::Apply(g, x) if g.as_name().is_some() && x.as_number().is_some())))).cloned().collect();
        let p2 = |t: &Term| if two { Some(and(&p(t)?, &p(&plus(t, &one))?)) } else { p(t) };
        let done = (|| {
            let mut first = vec![];
            for (j, b) in firsts.iter().enumerate() {
                let at = if j == 0 { from.clone() } else { plus(&from, &one) };
                // f(1) = v, said of 0 + 1
                let b = if j == 0 { b.clone() } else { let v = b.says.split().1[1].clone(); let e = self.w.rule_ri(&number(start + 1), &at); self.w.rule_rw("ua", &eq(&f.apply(&u), &v), &e, b) };
                let (goal, v) = (p(&at)?, b.says.split().1.get(1).map(|t| (*t).clone())?);
                let (g, e) = (self.solve(&goal.swap(&f.apply(&at), &v))?, self.w.turned(&b));
                first.push(self.w.rule_rw("ua", &goal.swap(&f.apply(&at), &u), &e, &g));
            }
            let first = if two { self.w.both(&first[0], &first[1]) } else { first.pop()? };
            let up = plus(&k, &one);
            let next = self.suppose(&nat(&k), |me, nk| {
                let nk = nk.clone();
                let go = |me: &mut Self, more: Option<&Fact>| me.suppose(&p2(&k)?, |me, h| {
                    let old = if two { me.w.halves(h) } else { None };
                    let g = me.w.rule_sp(step, &[&k]);
                    let g = me.w.rule_mp(&g, &[&nk]);
                    let g = match more { Some(m) => { let l = me.w.lemma("leMake", &[&from, &k], &[m]); me.w.rule_mp(&g, &[&l]) } None => g };
                    // k + 2 is (k + 1) + 1
                    let to = if two { plus(&up, &one) } else { up.clone() };
                    let g = if two { let t = g.says.split().1[1].clone(); let e = me.w.rule_ri(&plus(&k, &number(2)), &to); me.w.rule_rw("ua", &eq(&f.apply(&u), &t), &e, &g) } else { g };
                    me.know(&g);
                    // The rule instead of the next value, and back
                    let [_, t] = g.says.of("=")?;
                    let (t, goal, e) = (t.clone(), p(&to)?, me.w.turned(&g));
                    me.powers(&t);
                    me.sums(&goal);
                    let r = me.real(&t)?; 
                    me.know(&r);
                    let at = goal.swap(&f.apply(&to), &t);
                    let c = me.solve(&at).or_else(|| me.by_old_rests(&at))?;
                    let c = me.w.rule_rw("ua", &goal.swap(&f.apply(&to), &u), &e, &c);
                    Some(match old { Some((_, b)) => me.w.both(&b, &c), None => c })
                });
                if start > 0 { me.suppose(&nn(&minus(&k, &from)), |me, m| { let m = m.clone(); go(me, Some(&m)) }) } else { go(me, None) }
            })?;
            let next = self.w.rule_ge("ka", &next);
            let p = fun("uc", &p2(&name("uc"))?);
            Some(if start > 0 { let nf = self.nat(&from)?; self.w.lemma("inductFrom", &[&p, &from], &[&nf, &first, &next]) } else { self.w.lemma("induct", &[&p], &[&first, &next]) })
        })();
        self.cx = was;
        done
    }
    /// `f is real, and 2 a + b leaves the rest r` from what a and b leave
    fn by_old_rests(&mut self, goal: &Term) -> Try {
        let [r, goal] = goal.of("&")?;
        let (r, goal) = (self.solve(&r.clone())?, goal.clone());
        let (n, olds) = (self.cx.len(), self.cx.iter().filter(|h| self.is_quotient(&h.says)).cloned().collect::<Vec<_>>());
        let f = self.with_quotients(&goal, &olds, &["qa", "qb"]);
        self.cx.truncate(n);
        Some(self.w.both(&r, &f?))
    }
    fn with_quotients(&mut self, goal: &Term, olds: &[Fact], names: &[&str]) -> Try {
        if let (Some((h, olds)), Some((q, names))) = (olds.split_first(), names.split_first()) { return self.take(h, q, goal, |me, _| me.with_quotients(goal, olds, names)) }
        // t with the known quotients in it, less its rest and divided
        let (k, body) = goal.binds("some")?;
        let [_, e] = body.of("&")?;
        let [t, r] = e.of("=")?;
        let known: Vec<(Term, Term)> = self.equations().iter().filter_map(|e| e.says.of::<2>("=").map(|[l, r]| (l.clone(), r.clone()))).filter(|(_, r)| r.has(&name("qa")) || r.has(&name("qb"))).collect();
        let t = known.iter().fold(t.clone(), |t, (l, r)| t.swap(l, r));
        let mut a = Atoms(vec![name(&k)]);
        let by = a.poly(r)?.univariate(0)?;
        let p = a.poly(&t)?.sub(&Poly::constant(by[0].clone())).scale(&by.get(1)?.recip());
        let quotient = a.term(&p);
        self.this_one(goal, &quotient)
    }
    /// What `by_rule` gives, for n. Of two parts the second
    fn from_rule(&mut self, every: &Fact, n: &Term, natural: &Fact, above: Option<&Fact>, two: bool) -> Try {
        let g = self.w.rule_sp(every, &[n]);
        let g = self.w.rule_mp(&g, &[natural]);
        let g = match above { Some(l) => self.w.rule_mp(&g, &[l]), None => g };
        let g = if two { self.w.halves(&g)?.0 } else { g };
        Some(self.w.halves(&g).map_or(g, |h| h.1))
    }
    /// That f(n) is a number, for a sequence f by a rule
    pub(crate) fn real_by_rule(&mut self, t: &Term) -> Try {
        let Node::Apply(f, n) = t.node() else { return None };
        if !f.as_name()?.starts_with(|c: char| c.is_ascii_lowercase()) { return None }
        let ruled = |r: &Fact, order: i64| r.says.binds("all").is_some_and(|(v, b)| { let mut e = b; while let Some([_, q]) = e.of::<2>("=>") { e = q.clone(); } e.of::<2>("=").is_some_and(|[l, _]| *l == f.apply(&plus(&name(&v), &number(order)))) });
        let (order, step) = [1, 2].into_iter().find_map(|o| Some((o, self.cx.iter().find(|r| ruled(r, o))?.clone())))?;
        let value_at = |k: i64| self.cx.iter().find(|e| e.says.of::<2>("=").is_some_and(|[l, r]| *l == f.apply(&number(k)) && r.as_number().is_some())).cloned();
        let start = (0..2).find(|k| value_at(*k).is_some())?;
        let firsts: Vec<Fact> = (start..start + order).map(value_at).collect::<Option<_>>()?;
        let nn_ = self.nat(n)?;
        let every = self.by_rule(f, start, &firsts, &step, &|at| Some(real(&f.apply(at))))?;
        let above = if start > 0 { Some(self.sure_nn(&minus(n, &number(start)))?) } else { None };
        self.from_rule(&every, n, &nn_, above.as_ref(), order > 1)
    }
}
