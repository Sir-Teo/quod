//! Things in boxes: `if 10 pigeons sit in 9 holes then some hole has at least 2 pigeons`, `among 13 people two have their birthday in
//! the same month`. c(k) things are in box k and S(k) in the first k boxes; if no box had m things, there would be too few.
use crate::logic::*;
use crate::term::*;
use crate::write::{questions, Book, Fact, Writer};
use crate::{accept, File, Judged, Outcome};
use quod_num::Rat;

/// `things` in `boxes`, and at least `least` of them in one box. `every`: in each of them
struct Said { things: i64, boxes: i64, least: i64, every: bool, thing: String, a_box: String }

fn number_word(t: &str) -> Option<i64> {
    const WORDS: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    WORDS.iter().position(|w| *w == t).map(|n| n as i64).or_else(|| t.parse().ok()).filter(|n| (0..=1_000_000).contains(n))
}
/// `at least 2`, `more than 1`, `two or more`: how many, and the words after it
fn least(t: &str) -> Option<(i64, &str)> {
    let (t, more) = if let Some(r) = t.strip_prefix("at least ") { (r, 0) } else if let Some(r) = t.strip_prefix("more than ") { (r, 1) } else { (t, 0) };
    let (n, r) = t.split_once(' ').unwrap_or((t, ""));
    let or_more = r.strip_prefix("or more");
    Some((number_word(n)? + more, or_more.unwrap_or(r).trim()))
}
fn read(text: &str) -> Option<Said> {
    if text.len() > 160 { return None }
    let t = crate::sentence::calm(text).to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
    let t = ["prove that ", "show that ", "prove ", "is it true that "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    if let Some(r) = ["among any ", "among ", "of any ", "in any group of ", "in a group of ", "in every group of "].iter().find_map(|w| t.strip_prefix(w)) {
        let (n, r) = r.split_once(' ')?;
        let things = number_word(n)?;
        let (thing, r) = ["people", "persons", "pupils", "students", "children", "whole numbers", "integers", "numbers"].iter().find_map(|w| Some((*w, r.strip_prefix(w)?.trim_start_matches(',').trim_start())))?;
        let (m, r) = least(["there are always ", "there are ", "there must be ", "always "].iter().find_map(|w| r.strip_prefix(w)).unwrap_or(r))?;
        let r = ["of them ", "who ", "that ", "must ", "always "].iter().fold(r, |r, w| r.strip_prefix(w).unwrap_or(r));
        let (boxes, a_box) = if thing.ends_with("numbers") || thing == "integers" {
            let k = ["leave the same remainder when divided by ", "have the same remainder when divided by ", "leave the same remainder on division by ", "with the same remainder when divided by "].iter().find_map(|w| r.strip_prefix(w))?;
            let k = number_word(k)?;
            (k, format!("remainder on division by {k}"))
        } else {
            match r {
                "have their birthday in the same month" | "have a birthday in the same month" | "have their birthdays in the same month" | "were born in the same month" | "are born in the same month" | "share a birth month" | "share a birthday month" => (12, "month".into()),
                "have their birthday on the same day" | "share a birthday" | "have the same birthday" | "share the same birthday" | "with the same birthday" => (366, "day of the year, with 29 February".into()),
                "were born on the same day of the week" | "were born on the same weekday" | "are born on the same day of the week" | "have their birthday on the same day of the week" => (7, "day of the week".into()),
                _ => return None,
            }
        };
        return Some(Said { things, boxes, least: m, every: false, thing: thing.into(), a_box });
    }
    let (p, q) = t.strip_prefix("if ")?.split_once(" then ")?;
    let p = p.trim_end_matches(',');
    let w: Vec<&str> = p.split(' ').collect();
    // 25 pupils are in 3 classes
    let k = w.iter().rposition(|w| ["in", "into", "on", "among"].contains(w)).filter(|k| *k >= 2 && w.len() == k + 3)?;
    let (things, boxes) = (number_word(w[0])?, number_word(w[k + 1])?);
    let (thing, a_box) = (w[1], w[k + 2]);
    if !w[2..k].iter().all(|w| ["sit", "are", "is", "put", "placed", "live", "go", "fly", "distributed", "spread", "divided", "shared", "lie", "stand"].contains(w)) { return None }
    let (every, q) = [("every ", true), ("each ", true), ("some ", false), ("at least one ", false), ("one ", false), ("a ", false), ("there is a ", false)].iter().find_map(|(w, e)| Some((*e, q.strip_prefix(w)?)))?;
    let (one, q) = q.split_once(' ')?;
    // classes and class, boxes and box, holes and hole
    if ![format!("{one}s"), format!("{one}es"), one.to_string()].iter().any(|p| p == a_box) { return None }
    let q = ["has ", "have ", "contains ", "holds ", "gets ", "with "].iter().find_map(|w| q.strip_prefix(w))?;
    let (m, r) = least(q)?;
    if !(r.is_empty() || r == thing || r == "of them") { return None }
    // `some hole has 2 pigeons` may mean exactly two
    if !every && !q.starts_with("at least ") && !q.starts_with("more than ") && !q.contains("or more") { return None }
    Some(Said { things, boxes, least: m, every, thing: thing.into(), a_box: one.into() })
}
pub fn judge(text: &str) -> Option<Judged> {
    let s = read(text)?;
    if s.boxes < 1 { return None }
    let Said { things, boxes, least: m, thing, a_box, .. } = &s;
    let reading = format!("{things} {thing} are counted in {boxes} boxes, one for each {a_box}: {} at least {m} of them", if s.every { "every box has" } else { "some box has" });
    let done = |outcome| Some(Judged { reading: reading.clone(), statement: None, asked: true, outcome });
    let full = (things + boxes - 1) / boxes;
    if s.every {
        if *m > 0 && *boxes > 1 { return done(Outcome::Fails(format!("All {things} can be in one box. Then the other {} have none", boxes - 1))) }
        return None;
    }
    if *m > full { return done(Outcome::Fails(format!("Spread them evenly: then no box has more than {full}"))) }
    if *m < 1 { return None }
    done(match file(*things, *boxes, *m, &reading) { Some(f) => Outcome::Proved(f), None => Outcome::CannotTell("I have no proof.".into()) })
}
fn nat(t: &Term) -> Term { call("Nat", &[t]) }
fn file(things: i64, boxes: i64, m: i64, about: &str) -> Option<File> {
    let kinds = [("c", "(-> num num)"), ("S", "(-> num num)"), ("k", "num")];
    let mut w = Writer::new(Book::shared(), kinds.map(|(n, k)| (n.into(), k.into())).to_vec())?;
    let (c, s, k, one) = (name("c"), name("S"), name("k"), number(1));
    let next = plus(&k, &one);
    let (all_, most) = (number(boxes), number(m - 1));
    let given = [
        all("k", &imp(&nat(&k), &nat(&c.apply(&next)))),
        eq(&s.apply(&number(0)), &number(0)),
        all("k", &imp(&nat(&k), &eq(&s.apply(&next), &plus(&s.apply(&k), &c.apply(&next))))),
        eq(&s.apply(&all_), &number(things)),
    ];
    // Box k + 1 with k from 0 on, so that every count that is spoken of is one that is given
    let body = and(&nat(&k), &and(&le(&next, &all_), &le(&number(m), &c.apply(&next))));
    let goal = some("k", &body);
    let g: Vec<Fact> = given.iter().map(|t| w.rule_as(t)).collect();
    // Suppose there is no such box
    let none = w.rule_as(&not(&goal));
    let (nk, low, high) = (w.rule_as(&nat(&k)), w.rule_as(&nonneg(&minus(&k, &one))), w.rule_as(&nonneg(&minus(&all_, &k))));
    let before = { let n1 = with(&mut w, |p| p.nat(&one))?; w.lemma("natSub", &[&k, &one], &[&nk, &n1, &low]) };
    let nc = w.rule_sp(&g[0], &[&minus(&k, &one)]);
    let nc = w.rule_mp(&nc, &[&before]);
    let last = minus(&k, &one);
    let at = c.apply(&plus(&last, &one));
    let free = minus(&most, &at);
    let whole = with(&mut w, |p| { p.know(&nc); p.solve(&call("whole", &[&neg(&free)])) })?;
    let r = with(&mut w, |p| { p.know(&nc); p.solve(&call("Real", &[&free])) })?;
    let sign = w.lemma("signs", &[&free], &[&r]);
    let small = nonneg(&free);
    let f = w.cases::<()>(&sign, &small, |_, h| Ok(h.clone()), |w, h| {
        let f = w.lemma("wholeStrict", &[&neg(&free)], &[&whole, h]);
        let there = with(w, |p| { for f in [&f, &high, &before] { p.know(f); } p.solve(&body.put("k", &last)) }).ok_or(())?;
        let there = w.there_is("k", &body, &last, &there);
        Ok(w.clash(&there, &none, &small))
    }).ok()?;
    let same = w.rule_ri(&plus(&last, &one), &k);
    let f = w.rule_rw("ua", &nonneg(&minus(&most, &c.apply(&name("ua")))), &same, &f);
    let f = w.rule_im(&high.says, &f);
    let f = w.rule_im(&low.says, &f);
    let f = w.rule_im(&nk.says, &f);
    let f = w.rule_ge("k", &f);
    let nb = with(&mut w, |p| p.nat(&all_))?;
    let l = w.lemma("boxes", &[&c, &s, &most], &[&g[1], &g[2]]);
    let l = w.rule_sp(&l, &[&all_]);
    let f = w.rule_mp(&l, &[&nb, &f]);
    let over = minus(&times(&most, &all_), &number(things));
    let f = w.rule_rw("ua", &nonneg(&minus(&times(&most, &all_), &name("ua"))), &g[3], &f);
    let p = w.rule_li(&Rat::from(things - (m - 1) * boxes));
    let p = w.recast("Pos", &p, &neg(&over));
    let f = w.lemma("nnClash", &[&over], &[&f, &p]);
    let f = w.rule_im(&none.says, &f);
    let mut f = w.lemma("contrary", &[&goal], &[&f]);
    for h in [&g[3], &g[2], &g[1]] { f = w.rule_im(&h.says, &f); }
    let f = w.rule_ge("S", &f);
    let f = w.rule_im(&g[0].says, &f);
    let f = w.rule_ge("c", &f);
    let can = questions(&f.says).1.and_then(|q| in_the_first(&mut w, &q, things));
    let means = match questions(&f.says).0 { Some(q) => Some(meant(&mut w, &q, &nat(&c.apply(&next)), None)?), None => None };
    let notes = vec![
        "c(k) is how many are in box k, and S(k) is how many are in the first k boxes: S(0) = 0, and S(k + 1) = S(k) + c(k + 1).".into(),
        format!("Suppose no box had {m} or more. Then every box has at most {}.", m - 1),
        format!("Then the first k boxes have at most {}·k together: that is so for k = 0, and every new box adds at most {}.", m - 1, m - 1),
        format!("So all {boxes} boxes have at most {}·{boxes} = {}. But there are {things}. That cannot be.", m - 1, (m - 1) * boxes),
    ];
    accept(&w, about, &[], &[], &f, means.as_ref(), can.as_ref(), None, notes)
}
fn nonneg(t: &Term) -> Term { le(&number(0), t) }
fn with(w: &mut Writer, f: impl FnOnce(&mut crate::Prover) -> Try) -> Try { f(&mut crate::Prover::new(w)) }
/// That c(k + 1) has a value for every k that is spoken of: it is given that it is a natural number
fn meant(w: &mut Writer, q: &Term, is: &Term, counts: Option<&Fact>) -> Try {
    if let Some((x, p)) = q.binds("all") { let f = meant(w, &p, is, counts)?; return Some(w.rule_ge(&x, &f)) }
    let [h, p] = q.of("=>")?;
    let (h, p) = (w.rule_as(h), p.clone());
    let f = match counts {
        Some(all) if h.says == nat(&name("k")) => { let f = w.rule_sp(all, &[&name("k")]); let f = w.rule_mp(&f, &[&h]); with(w, |me| { me.know(&f); me.know(&h); me.solve(&p) })? }
        _ => { let all = h.says.binds("all").filter(|(_, b)| b.of("=>").is_some_and(|[_, t]| t == is)).map(|_| h.clone()); meant(w, &p, is, counts.or(all.as_ref()))? }
    };
    Some(w.rule_im(&h.says, &f))
}
/// That they can be counted so: all of them are in the first box. c(k + 1) = n 0^k and S(k) = n (1 - 0^k), where 0^0 = 1
fn in_the_first(w: &mut Writer, q: &Term, n: i64) -> Try {
    let (u, one) = (name("ud"), number(1));
    if let Some((x, p)) = q.binds("some") {
        let o = |t: &Term| power(&number(0), t);
        let v = fun("ud", &if &*x == "c" { times(&number(n), &o(&minus(&u, &one))) } else { times(&number(n), &minus(&one, &o(&u))) });
        let f = in_the_first(w, &p.put(&x, &v), n)?;
        return Some(w.there_is_function(&x, &p, &v, &f));
    }
    if let Some([a, b]) = q.of("&") { let (a, b) = (a.clone(), b.clone()); let (a, b) = (in_the_first(w, &a, n)?, in_the_first(w, &b, n)?); return Some(w.both(&a, &b)) }
    if let Some((x, p)) = q.binds("all") {
        let [h, goal] = p.of("=>")?;
        let (h, goal, k) = (w.rule_as(h), goal.clone(), name(&x));
        let f = if goal.of::<1>("Nat").is_some() {
            let z = w.lemma("natZero", &[], &[]);
            let pw = w.lemma("natPow", &[&number(0), &k], &[&z, &h]);
            let same = w.rule_ri(&k, &minus(&plus(&k, &one), &one));
            let pw = w.rule_rw("ua", &nat(&power(&number(0), &name("ua"))), &same, &pw);
            with(w, |p| { p.know(&pw); p.solve(&goal) })?
        } else {
            let e = w.lemma("powNext", &[&number(0), &k], &[&h]);
            let r = w.rule_ri(&minus(&plus(&k, &one), &one), &k);
            let l = { let t = power(&number(0), &minus(&plus(&k, &one), &one)); let f = w.rule_rf(&t); w.rule_rw("ua", &eq(&t, &power(&number(0), &name("ua"))), &r, &f) };
            with(w, |p| { p.know(&e); p.know(&l); p.solve(&goal) })?
        };
        let f = w.rule_im(&h.says, &f);
        return Some(w.rule_ge(&x, &f));
    }
    // S(0) = 0, or all of them are there after the last box
    let [l, _] = q.of("=")?;
    let k = { let mut at = None; fn find(t: &Term, at: &mut Option<Term>) { if let Some([b, n]) = t.of("^") { if *b == number(0) { *at = Some(n.clone()); } } t.split().1.iter().for_each(|a| find(a, at)); } find(l, &mut at); at? };
    let f = if k == number(0) { w.rule_ri(&power(&number(0), &number(0)), &one) } else { let (nk, pk) = (with(w, |p| p.nat(&k))?, w.rule_li(k.as_number()?)); w.lemma("zeroPow", &[&k], &[&nk, &pk]) };
    let q = q.clone();
    with(w, |p| { p.know(&f); p.solve(&q) })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boxes_are_counted() {
        for (t, right) in [
            ("if 10 pigeons sit in 9 holes then some hole has at least 2 pigeons", Some(true)), ("if 10 pigeons sit in 10 holes then some hole has at least 2 pigeons", Some(false)),
            ("if 25 pupils are in 3 classes then one class has at least 9 pupils", Some(true)), ("if 24 pupils are in 3 classes then one class has at least 9 pupils", Some(false)),
            ("if 10 pigeons sit in 5 holes then every hole has 2 pigeons", Some(false)), ("among 13 people two have their birthday in the same month", Some(true)), ("among 12 people two were born in the same month", Some(false)),
            ("among 367 people two share a birthday", Some(true)), ("among 366 people two share a birthday", Some(false)), ("among any 5 whole numbers two leave the same remainder when divided by 4", Some(true)),
            ("if 10 pigeons sit in 9 holes then some hole has 2 pigeons", None), ("if 10 pigeons sit in 9 holes then some pigeon has at least 2 holes", None),
        ] {
            let got = judge(t).map(|j| match j.outcome { Outcome::Proved(f) => { assert!(f.said.condition == Some(true), "{t}"); true } Outcome::Fails(_) => false, _ => panic!("{t}") });
            assert_eq!(got, right, "{t}");
        }
    }
}
