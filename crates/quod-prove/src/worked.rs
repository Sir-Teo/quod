//! Files for results of other areas that are worked out from a definition: a balance that grows from one period to the next, the
//! chance that nothing happens in a row of tries, a mean. The file says what the result means, and shows that it is the one.
use crate::logic::*;
use crate::term::*;
use crate::write::{questions, Book, Writer};
use crate::{accept, solved, File};
use quod_num::Rat;

/// f(0) = first, and f(k + 1) = factor f(k) + more. The factor is `slope` k + `level`
#[derive(Clone, Debug)]
pub struct Steps { pub first: Rat, pub slope: Rat, pub level: Rat, pub more: Rat, pub n: u32 }
impl Steps {
    fn factor(&self, k: &Term) -> Term {
        let level = number(self.level.clone());
        if self.slope.is_zero() { level } else { plus(&level, &times(&number(self.slope.clone()), k)) }
    }
    fn next(&self, k: &Term, v: &Term) -> Term { let t = times(&self.factor(k), v); if self.more.is_zero() { t } else { plus(&t, &number(self.more.clone())) } }
    pub fn value(&self) -> Rat { (0..self.n).fold(self.first.clone(), |v, k| &(&(&(&self.slope * &Rat::from(k as i64)) + &self.level) * &v) + &self.more) }
    /// `f(n) = value`, or with `rest` that 1 - f(n) is one minus it
    pub fn file(&self, about: &str, rest: bool, notes: Vec<String>) -> Option<File> {
        if self.n > 120 { return None }
        let (f, k, u, one) = (name("f"), name("k"), name("ua"), number(1));
        let begin = eq(&f.apply(&number(0)), &number(self.first.clone()));
        let rule = all("k", &imp(&nat(&k), &eq(&f.apply(&plus(&k, &one)), &self.next(&k, &f.apply(&k)))));
        let n = number(self.n as i64);
        let last = |t: &Term| if rest { minus(&one, t) } else { t.clone() };
        let result = number(if rest { &Rat::one() - &self.value() } else { self.value() });
        let goal = all("f", &imp(&begin, &imp(&rule, &eq(&last(&f.apply(&n)), &result))));
        let mut w = Writer::new(Book::shared(), vec![("f".into(), "(-> num num)".into()), ("k".into(), "num".into())])?;
        w.most = 30_000;
        let c = w.suppose::<()>(&begin, |w, h| {
            let first = h.clone();
            w.suppose(&rule, |w, r| {
                let (mut h, mut v) = (first, self.first.clone());
                let mut nj = w.lemma("natZero", &[], &[]);
                for j in 0..self.n {
                    let (at, up) = (number(j as i64), number(j as i64 + 1));
                    let g = w.rule_sp(r, &[&at]);
                    let g = w.rule_mp(&g, &[&nj]);
                    let there = f.apply(&plus(&at, &one));
                    // The value for j is put in, and the next one is worked out
                    let g = w.rule_rw("ua", &eq(&there, &self.next(&at, &u)), &h, &g);
                    let next = &(&(&(&self.slope * &Rat::from(j as i64)) + &self.level) * &v) + &self.more;
                    let e = w.rule_ri(&self.next(&at, &number(v.clone())), &number(next.clone()));
                    let g = w.rule_rw("ua", &eq(&there, &u), &e, &g);
                    let e = w.rule_ri(&plus(&at, &one), &up);
                    h = w.rule_rw("ua", &eq(&f.apply(&u), &number(next.clone())), &e, &g);
                    v = next;
                    let m = w.lemma("natNext", &[&at], &[&nj]);
                    nj = w.rule_rw("ua", &nat(&u), &e, &m);
                }
                if !rest { return Ok(h) }
                let r = w.rule_rf(&last(&f.apply(&n)));
                let g = w.rule_rw("ua", &eq(&last(&f.apply(&n)), &last(&u)), &h, &r);
                let e = w.rule_ri(&last(&number(v)), &result);
                Ok(w.rule_rw("ua", &eq(&last(&f.apply(&n)), &u), &e, &g))
            })
        }).ok()?;
        let c = w.rule_ge("f", &c);
        if c.says != goal { return None }
        let (means, can) = questions(&goal);
        let means = match means { Some(q) => Some(solved(&mut w, &q)?), None => None };
        let can = can.zip(self.closed()).and_then(|(q, v)| crate::ways::Prover::new(&mut w).example(&q, &[v]));
        accept(&w, about, &[], &[], &c, means.as_ref(), can.as_ref(), None, notes)
    }
    /// The function itself, if the factor is always the same: a q^k + b
    fn closed(&self) -> Option<Term> {
        if !self.slope.is_zero() || self.level.is_zero() { return None }
        let (uc, q) = (name("uc"), &self.level);
        if q.is_one() { return Some(fun("uc", &plus(&number(self.first.clone()), &times(&number(self.more.clone()), &uc)))) }
        let b = &self.more / &(&Rat::one() - q);
        let grown = times(&number(&self.first - &b), &power(&number(q.clone()), &uc));
        Some(fun("uc", &if b.is_zero() { grown } else { plus(&grown, &number(b)) }))
    }
}
/// The mean of these numbers: the differences from it add up to 0, and from no other number are the squares of the differences smaller together
pub fn mean(list: &[Rat], about: &str) -> Option<(Rat, File)> {
    if !(2..=40).contains(&list.len()) { return None }
    let m = &list.iter().fold(Rat::zero(), |s, x| &s + x) / &Rat::from(list.len() as i64);
    let (t, tm) = (name("t"), number(m.clone()));
    let sum = |f: &dyn Fn(&Rat) -> Term| list.iter().map(f).reduce(|a, b| plus(&a, &b)).expect("two numbers");
    let off = |x: &Rat, t: &Term| minus(&number(x.clone()), t);
    let squares = |t: &Term| sum(&|x| power(&off(x, t), &number(2)));
    let goal = and(&eq(&sum(&|x| off(x, &tm)), &number(0)), &all("t", &imp(&real(&t), &le(&squares(&tm), &squares(&t)))));
    let mut w = Writer::new(Book::shared(), vec![("t".into(), "num".into())])?;
    w.most = 30_000;
    // With t instead of the mean m the squares are larger by n (t - m)^2, for n numbers
    let c = {
        let first = w.rule_ri(&sum(&|x| off(x, &tm)), &number(0));
        let (back, n) = (-m.clone(), number(list.len() as i64));
        let d = plus(&t, &number(back.clone()));
        let every = w.suppose::<()>(&real(&t), |w, r| {
            let rm = w.number_real(&back);
            let rd = w.lemma("realAdd", &[&t, &number(back.clone())], &[r, &rm]);
            let (q, c) = (w.lemma("nnSquare", &[&d], &[&rd]), w.rule_li(&Rat::from(list.len() as i64)));
            let c = w.lemma("posNn", &[&n], &[&c]);
            let f = w.lemma("nnMul", &[&n, &times(&d, &d)], &[&c, &q]);
            let f = w.recast("0<=", &f, &minus(&squares(&t), &squares(&tm)));
            Ok(w.lemma("leMake", &[&squares(&tm), &squares(&t)], &[&f]))
        }).ok()?;
        let every = w.rule_ge("t", &every);
        w.both(&first, &every)
    };
    if c.says != goal { return None }
    let (means, _) = questions(&goal);
    let means = match means { Some(q) => Some(solved(&mut w, &q)?), None => None };
    let notes = vec![format!("The numbers above {m} are together as far away from it as the numbers below it: the differences add up to 0. This is so for the mean and for no other number."), format!("The mean is also the number from which the squares of the differences are smallest together: for another number t they are larger by {} times (t - {m})^2.", list.len())];
    Some((m, accept(&w, about, &[], &[], &c, means.as_ref(), None, None, notes)?))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn files_for_balances_chances_and_means() {
        let r = |a, b| Rat::frac(a, b);
        for (s, rest, v) in [(Steps { first: 1000.into(), slope: 0.into(), level: r(21, 20), more: 0.into(), n: 3 }, false, r(9261, 8)), (Steps { first: 1000.into(), slope: 0.into(), level: r(21, 20), more: (-100).into(), n: 2 }, false, r(1795, 2)),
            (Steps { first: 1.into(), slope: 0.into(), level: r(5, 6), more: 0.into(), n: 4 }, true, r(671, 1296)), (Steps { first: 1.into(), slope: r(-1, 365), level: 1.into(), more: 0.into(), n: 3 }, true, r(1093, 133225))] {
            let f = s.file("a test", rest, vec![]).expect("a file");
            assert!(f.said.then.ends_with(&format!("= {v}")), "{}", f.said.then);
            assert_eq!(f.said.condition, Some(s.slope.is_zero()), "{}", f.said.then);
            assert!(crate::lean::lean(&f.text).is_some());
        }
        let (m, f) = mean(&[2.into(), 4.into(), 9.into()], "a mean").expect("a file");
        assert_eq!(m, 5.into());
        assert!(f.said.then.contains("2 - 5 + (4 - 5) + (9 - 5) = 0"), "{}", f.said.then);
        assert!(mean(&(0..40).map(|k| r(k * k - 300, 7)).collect::<Vec<_>>(), "a long mean").is_some());
    }
}
