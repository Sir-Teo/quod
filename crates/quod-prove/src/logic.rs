//! Small arguments made of the lemmas: and, or, not, there is; which numbers are real, natural, whole, above 0 or not 0.
use crate::term::*;
use crate::write::{Fact, Writer};
use quod_num::Rat;

pub type Try = Option<Fact>;

/// The parts of a statement about numbers that the lemmas know
/// n is prime: natural, above 1, and in every way to write it as a product of two natural numbers one of them is 1
pub const PRIME: &str = "(fun na (& (Nat na) (& (Pos (- na 1)) (all ma (all mb (=> (Nat ma) (Nat mb) (= na (* ma mb)) (| (= ma 1) (= mb 1))))))))";
pub fn pos(t: &Term) -> Term { call("Pos", &[t]) }
pub fn nn(t: &Term) -> Term { le(&number(0), t) }
pub fn real(t: &Term) -> Term { call("Real", &[t]) }
pub fn nat(t: &Term) -> Term { call("Nat", &[t]) }
pub fn whole(t: &Term) -> Term { call("whole", &[t]) }
pub fn zero(t: &Term) -> Term { eq(t, &number(0)) }

impl Writer<'_> {
    pub fn both(&mut self, a: &Fact, b: &Fact) -> Fact { self.lemma("andMake", &[&a.says, &b.says], &[a, b]) }
    pub fn halves(&mut self, h: &Fact) -> Option<(Fact, Fact)> {
        let [p, q] = h.says.of("&")?;
        let (p, q) = (p.clone(), q.clone());
        Some((self.lemma("andLeft", &[&p, &q], &[h]), self.lemma("andRight", &[&p, &q], &[h])))
    }
    pub fn left(&mut self, h: &Fact, q: &Term) -> Fact { self.lemma("orLeft", &[&h.says, q], &[h]) }
    pub fn right(&mut self, p: &Term, h: &Fact) -> Fact { self.lemma("orRight", &[p, &h.says], &[h]) }
    /// `goal` in both cases of `h`
    pub fn cases<E>(&mut self, h: &Fact, goal: &Term, one: impl FnOnce(&mut Self, &Fact) -> Result<Fact, E>, two: impl FnOnce(&mut Self, &Fact) -> Result<Fact, E>) -> Result<Fact, E> {
        let [p, q] = h.says.of("|").expect("an `or`");
        let (p, q) = (p.clone(), q.clone());
        let a = self.suppose(&p, one)?;
        let b = self.suppose(&q, two)?;
        Ok(self.lemma("orCases", &[&p, &q, goal], &[h, &a, &b]))
    }
    /// not p, because False follows from it
    pub fn deny<E>(&mut self, p: &Term, then: impl FnOnce(&mut Self, &Fact) -> Result<Fact, E>) -> Result<Fact, E> {
        let f = self.suppose(p, then)?;
        Ok(self.lemma("notMake", &[p], &[&f]))
    }
    /// Anything, from p and not p
    pub fn clash(&mut self, h: &Fact, against: &Fact, goal: &Term) -> Fact { self.lemma("clash", &[&h.says, goal], &[h, against]) }
    pub fn anything(&mut self, f: &Fact, goal: &Term) -> Fact { if is_false(goal) { f.clone() } else { self.lemma("falseAny", &[goal], &[f]) } }
    /// (some x p) from p with t in the place of x
    pub fn there_is(&mut self, x: &str, p: &Term, t: &Term, h: &Fact) -> Fact { self.lemma("someMake", &[&fun(x, p), t], &[h]) }
    /// The same where x is a function. The word `some` for functions is another one than for numbers, so the lemma does not fit
    pub fn there_is_function(&mut self, x: &str, p: &Term, v: &Term, h: &Fact) -> Fact {
        let (goal, pc, gr) = (some(x, p), name("pc"), name("gr"));
        let given = self.rule_as(&all(x, &imp(p, &pc)));
        let f = self.rule_sp(&given, &[v]);
        let f = self.rule_mp(&f, &[h]);
        let f = self.rule_im(&given.says, &f);
        let f = self.rule_ge("pc", &f);
        let d = self.rule_df("some", "(-> num num)", "(fun Pf (all pc (=> (all Fa (=> (Pf Fa) pc)) pc)))");
        let r = self.rule_rf(&goal);
        let e = self.rule_rw("gr", &eq(&gr.apply(&fun(x, p)), &goal), &d, &r);
        self.rule_rw("pa", &name("pa"), &e, &f)
    }
    /// The same where x says something of numbers, as a set does. The file needs the letter Q for it
    pub fn there_is_set(&mut self, x: &str, p: &Term, v: &Term, h: &Fact) -> Fact {
        let (goal, pc, q) = (some(x, p), name("pc"), name("Q"));
        let given = self.rule_as(&all(x, &imp(p, &pc)));
        let f = self.rule_sp(&given, &[v]);
        let f = self.rule_mp(&f, &[h]);
        let f = self.rule_im(&given.says, &f);
        let f = self.rule_ge("pc", &f);
        let d = self.rule_df("some", "(-> num bool)", "(fun gq (all pc (=> (all Pa (=> (gq Pa) pc)) pc)))");
        let r = self.rule_rf(&goal);
        let e = self.rule_rw("Q", &eq(&q.apply(&fun(x, p)), &goal), &d, &r);
        self.rule_rw("pa", &name("pa"), &e, &f)
    }
    /// The same for things of any other kind. `with`: letters of the file for a statement about such a
    /// thing, for such a thing, and for a statement about such statements
    pub fn there_is_kind(&mut self, x: &str, p: &Term, v: &Term, h: &Fact, kind: &str, with: [&str; 3]) -> Fact {
        let (goal, pc, q) = (some(x, p), name("pc"), name(with[2]));
        let given = self.rule_as(&all(x, &imp(p, &pc)));
        let f = self.rule_sp(&given, &[v]);
        let f = self.rule_mp(&f, &[h]);
        let f = self.rule_im(&given.says, &f);
        let f = self.rule_ge("pc", &f);
        let d = self.rule_df("some", kind, &format!("(fun {0} (all pc (=> (all {1} (=> ({0} {1}) pc)) pc)))", with[0], with[1]));
        let r = self.rule_rf(&goal);
        let e = self.rule_rw(with[2], &eq(&q.apply(&fun(x, p)), &goal), &d, &r);
        self.rule_rw("pa", &name("pa"), &e, &f)
    }
    /// `goal` from (some x p), by a proof for a letter x about which only p is known
    pub fn take<E>(&mut self, h: &Fact, goal: &Term, then: impl FnOnce(&mut Self, &Fact) -> Result<Fact, E>) -> Result<Fact, E> {
        let (x, p) = h.says.binds("some").expect("a `there is`");
        let f = self.suppose(&p, then)?;
        let f = self.rule_ge(&x, &f);
        Ok(self.lemma("someUse", &[&fun(&x, &p), goal], &[h, &f]))
    }

    // ---------- signs and kinds of numbers ----------
    pub fn number_real(&mut self, r: &Rat) -> Fact {
        let t = number(r.clone());
        if r.is_zero() { return self.lemma("realZero", &[], &[]) }
        let p = self.rule_li(&r.abs());
        let a = self.lemma("posReal", &[&number(r.abs())], &[&p]);
        if !r.is_neg() { return a }
        let n = self.lemma("realNeg", &[&number(r.abs())], &[&a]);
        self.recast("Real", &n, &t)
    }
    /// t is real, if `known` says so for its letters
    pub fn real(&mut self, t: &Term, known: &mut dyn FnMut(&mut Self, &Term) -> Try) -> Try {
        if let Some(r) = t.as_number() { return Some(self.number_real(&r.clone())) }
        if let Some(f) = known(self, &real(t)) { return Some(f) }
        for (word, lemma) in [("+", "realAdd"), ("*", "realMul")] {
            if let Some([a, b]) = t.of(word) {
                let (a, b) = (a.clone(), b.clone());
                let (f, g) = (self.real(&a, known)?, self.real(&b, known)?);
                return Some(self.lemma(lemma, &[&a, &b], &[&f, &g]));
            }
        }
        if let Some([a]) = t.of("inv") {
            let a = a.clone();
            let f = self.real(&a, known)?;
            let n = self.nonzero(&a, known)?;
            return Some(self.lemma("realInv", &[&a], &[&n, &f]));
        }
        if let Some([a, n]) = t.of("^") {
            let (a, n) = (a.clone(), n.clone());
            // 10^20 is a number: twenty factors would only make the file long, and Lean gives up on them
            if let (Some(r), Some(k)) = (a.as_number(), natural(&n).filter(|k| *k <= 60)) {
                let g = self.number_real(&(0..k).fold(Rat::from(1), |p, _| &p * r));
                return Some(self.recast("Real", &g, t));
            }
            let f = self.real(&a, known)?;
            if let Some(k) = natural(&n) {
                // a a ... a, multiplied out
                let (mut p, mut g) = (number(1), self.number_real(&Rat::from(1)));
                for _ in 0..k {
                    let q = times(&p, &a);
                    g = self.lemma("realMul", &[&p, &a], &[&g, &f]);
                    p = q;
                }
                return Some(self.recast("Real", &g, t));
            }
            let g = self.nat(&n, known)?;
            return Some(self.lemma("realPow", &[&a, &n], &[&f, &g]));
        }
        None
    }
    /// t is natural
    pub fn nat(&mut self, t: &Term, known: &mut dyn FnMut(&mut Self, &Term) -> Try) -> Try {
        if let Some(k) = natural(t) { return Some(self.count_up(k)) }
        if let Some(f) = known(self, &nat(t)) { return Some(f) }
        for (word, lemma) in [("+", "natAdd"), ("*", "natMul"), ("^", "natPow")] {
            if let Some([a, b]) = t.of(word) {
                let (a, b) = (a.clone(), b.clone());
                let (f, g) = (self.nat(&a, known)?, self.nat(&b, known)?);
                return Some(self.lemma(lemma, &[&a, &b], &[&f, &g]));
            }
        }
        None
    }
    fn count_up(&mut self, k: i64) -> Fact {
        let t = number(k);
        if k == 0 { return self.lemma("natZero", &[], &[]) }
        let f = if k % 2 == 1 {
            let h = self.count_up(k - 1);
            self.lemma("natNext", &[&number(k - 1)], &[&h])
        } else {
            let h = self.count_up(k / 2);
            self.lemma("natAdd", &[&number(k / 2), &number(k / 2)], &[&h, &h])
        };
        self.recast("Nat", &f, &t)
    }
    /// t is a whole number
    pub fn whole(&mut self, t: &Term, known: &mut dyn FnMut(&mut Self, &Term) -> Try) -> Try {
        if let Some(r) = t.as_number() {
            if !r.is_int() { return None }
            let k = r.abs().to_i64()?;
            let f = self.count_up(k);
            let f = self.lemma("natWhole", &[&number(k)], &[&f]);
            if !r.is_neg() { return Some(f) }
            let f = self.lemma("wholeNeg", &[&number(k)], &[&f]);
            return Some(self.recast("whole", &f, t));
        }
        if let Some(f) = known(self, &whole(t)) { return Some(f) }
        if let Some(f) = known(self, &nat(t)) { return Some(self.lemma("natWhole", &[t], &[&f])) }
        for (word, lemma) in [("+", "wholeAdd"), ("*", "wholeMul")] {
            if let Some([a, b]) = t.of(word) {
                let (a, b) = (a.clone(), b.clone());
                let (f, g) = (self.whole(&a, known)?, self.whole(&b, known)?);
                return Some(self.lemma(lemma, &[&a, &b], &[&f, &g]));
            }
        }
        if let Some([a, n]) = t.of("^") {
            let (a, n) = (a.clone(), n.clone());
            let (f, g) = (self.whole(&a, known)?, self.nat(&n, known)?);
            return Some(self.lemma("wholePow", &[&a, &n], &[&f, &g]));
        }
        None
    }
    /// t is above 0, as far as that can be seen from its form
    pub fn pos(&mut self, t: &Term, known: &mut dyn FnMut(&mut Self, &Term) -> Try) -> Try {
        if let Some(r) = t.as_number() { return if *r > Rat::zero() { Some(self.rule_li(&r.clone())) } else { None } }
        if let Some(f) = known(self, &pos(t)) { return Some(f) }
        if let Some([a, b]) = t.of("*") {
            let (a, b) = (a.clone(), b.clone());
            let (f, g) = (self.pos(&a, known)?, self.pos(&b, known)?);
            return Some(self.lemma("posMul", &[&a, &b], &[&f, &g]));
        }
        if let Some([a, b]) = t.of("+") {
            let (a, b) = (a.clone(), b.clone());
            if let Some(f) = self.pos(&a, known) {
                let g = self.nonneg(&b, known)?;
                return Some(self.lemma("posNnAdd", &[&a, &b], &[&f, &g]));
            }
            let f = self.nonneg(&a, known)?;
            let g = self.pos(&b, known)?;
            let h = self.lemma("posNnAdd", &[&b, &a], &[&g, &f]);
            return Some(self.recast("Pos", &h, t));
        }
        if let Some([a]) = t.of("inv") {
            let a = a.clone();
            let f = self.pos(&a, known)?;
            return Some(self.lemma("posInv", &[&a], &[&f]));
        }
        if let Some([a, n]) = t.of("^") {
            let (a, n) = (a.clone(), n.clone());
            let f = self.pos(&a, known)?;
            let g = self.nat(&n, known)?;
            return Some(self.lemma("posPow", &[&a, &n], &[&f, &g]));
        }
        None
    }
    /// 0 <= t, as far as that can be seen from its form
    pub fn nonneg(&mut self, t: &Term, known: &mut dyn FnMut(&mut Self, &Term) -> Try) -> Try {
        if t.as_number().is_some_and(Rat::is_zero) { return Some(self.lemma("nnZero", &[], &[])) }
        if let Some(f) = known(self, &nn(t)) { return Some(f) }
        if let Some(f) = self.pos(t, known) { return Some(self.lemma("posNn", &[t], &[&f])) }
        if let Some(f) = known(self, &nat(t)) { return Some(self.lemma("natNn", &[t], &[&f])) }
        for (word, lemma) in [("+", "nnAdd"), ("*", "nnMul")] {
            if let Some([a, b]) = t.of(word) {
                let (a, b) = (a.clone(), b.clone());
                if word == "*" && a == b {
                    let f = self.real(&a, known)?;
                    return Some(self.lemma("nnSquare", &[&a], &[&f]));
                }
                let (f, g) = (self.nonneg(&a, known)?, self.nonneg(&b, known)?);
                return Some(self.lemma(lemma, &[&a, &b], &[&f, &g]));
            }
        }
        if let Some([a, n]) = t.of("^") {
            let (a, k) = (a.clone(), natural(n)? as u32);
            if k == 0 { return None }
            if k % 2 == 0 && self.real(&a, known).is_some() {
                let half = power(&a, &number(k as i64 / 2));
                let g = self.real(&half, known)?;
                let h = self.lemma("nnSquare", &[&half], &[&g]);
                return Some(self.recast("0<=", &h, t));
            }
            let f = self.nonneg(&a, known)?;
            let (mut p, mut g) = (a.clone(), f.clone());
            for _ in 1..k {
                g = self.lemma("nnMul", &[&p, &a], &[&g, &f]);
                p = times(&p, &a);
            }
            return Some(self.recast("0<=", &g, t));
        }
        None
    }
    /// t is not 0
    pub fn nonzero(&mut self, t: &Term, known: &mut dyn FnMut(&mut Self, &Term) -> Try) -> Try {
        let z = not(&zero(t));
        if let Some(f) = known(self, &z) { return Some(f) }
        if let Some(r) = t.as_number() {
            if r.is_zero() { return None }
            if r.is_neg() {
                let p = self.rule_li(&r.abs());
                let p = self.recast("Pos", &p, &neg(t));
                let f = self.lemma("negNotZero", &[t], &[&p]);
                return Some(f);
            }
        }
        if let Some(f) = self.pos(t, known) { return Some(self.lemma("posNotZero", &[t], &[&f])) }
        if let Some([a, b]) = t.of("*") {
            let (a, b) = (a.clone(), b.clone());
            let (f, g) = (self.nonzero(&a, known)?, self.nonzero(&b, known)?);
            return Some(self.lemma("mulNotZero", &[&a, &b], &[&f, &g]));
        }
        if let Some([a]) = t.of("inv") {
            let a = a.clone();
            let f = self.nonzero(&a, known)?;
            return Some(self.lemma("invNotZero", &[&a], &[&f]));
        }
        if let Some([a, n]) = t.of("^") {
            let a = a.clone();
            let k = natural(n)?;
            let f = self.nonzero(&a, known)?;
            let (mut p, mut g) = (number(1), self.nonzero(&number(1), known)?);
            for _ in 0..k {
                g = self.lemma("mulNotZero", &[&p, &a], &[&g, &f]);
                p = times(&p, &a);
            }
            let e = self.rule_ri(&p, t);
            let u = self.letter("ua");
            return Some(self.rule_rw("ua", &not(&zero(&u)), &e, &g));
        }
        None
    }
}
