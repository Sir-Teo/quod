//! The ways to prove. A [`Prover`] holds what is supposed and known at a place of the proof and takes the goal apart from the
//! outside; the ways do the rest. A way that does not get there gives None, and what it wrote does not come into the file.
pub mod algebra;
pub mod angles;
mod bounded;
mod descent;
mod divides;
pub mod equal;
pub mod functions;
pub mod growth;
mod induct;
mod irrational;
mod limits;
mod remainders;
pub(crate) mod signs;
mod tight;
mod witness;
use crate::logic::*;
use crate::term::*;
use crate::write::{Fact, Writer};
use algebra::Atoms;

pub struct Prover<'a, 'b> {
    pub w: &'a mut Writer<'b>,
    pub cx: Vec<Fact>,
    /// What a person is told about the proof
    pub notes: Vec<String>,
    /// How deep one way calls another
    depth: usize,
    /// Induction is tried once for each letter
    induced: Vec<String>,
    /// Orders are not used to answer questions that come up while orders are used
    in_signs: bool,
    /// How far products of what is known are looked at when orders are used
    levels: usize,
    /// How often the whole numbers were cut in two
    halved: usize,
    /// How many cases are open
    cases: usize,
    /// Sine and cosine, if the statement has them, and what they are already said of in single letters
    pub(crate) turns: Option<angles::Turns>,
    turned: Vec<Term>,
}
/// Whether p stands there, or follows by a look at it
fn look(w: &mut Writer, cx: &[Fact], p: &Term) -> Try {
    if let Some(f) = cx.iter().find(|f| f.says.same(p)) { return Some(f.clone()) }
    if let Some([t]) = p.of("Real") {
        for (word, lemma) in [("Nat", "natReal"), ("whole", "wholeReal"), ("Pos", "posReal")] {
            if let Some(f) = cx.iter().find(|f| f.says == call(word, &[t])) { return Some(w.lemma(lemma, &[t], &[&f.clone()])) }
        }
        return None;
    }
    let (word, t) = if let Some([t]) = p.of("Pos") { ("Pos", t) } else if let Some([o, t]) = p.of("<=") { if o.as_number()?.is_zero() { ("0<=", t) } else { return None } } else { return None };
    // The same number in another form
    let mut a = Atoms::default();
    let want = a.poly(t)?;
    for f in cx {
        let s = match (word, f.says.of("Pos"), f.says.of("<=")) { ("Pos", Some([s]), _) => s, ("0<=", _, Some([o, s])) if o.as_number().is_some_and(|r| r.is_zero()) => s, _ => continue };
        if a.poly(s)? == want { return Some(w.recast(word, f, t)) }
    }
    None
}

impl<'a, 'b> Prover<'a, 'b> {
    pub fn new(w: &'a mut Writer<'b>) -> Self { Prover { w, cx: vec![], notes: vec![], depth: 0, induced: vec![], in_signs: false, levels: 3, halved: 0, cases: 0, turns: None, turned: vec![] } }

    // ---------- what is known ----------
    pub fn known<T>(&mut self, f: impl FnOnce(&mut Writer<'b>, &mut dyn FnMut(&mut Writer, &Term) -> Try) -> T) -> T {
        let cx = self.cx.clone();
        f(self.w, &mut |w, p| look(w, &cx, p))
    }
    pub fn real(&mut self, t: &Term) -> Try {
        if let Some(f) = self.known(|w, k| w.real(t, k)) { return Some(f) }
        // 1/t is real if t is not 0, and that may need a proof of its own
        let mut list = vec![];
        equal::inverses(t, &mut list);
        if list.is_empty() { return None }
        for t in list { let f = self.nonzero(&t)?; self.know(&f); }
        self.known(|w, k| w.real(t, k))
    }
    pub fn nat(&mut self, t: &Term) -> Try { self.known(|w, k| w.nat(t, k)) }
    /// Puts a fact among the known ones, together with its parts
    pub fn know(&mut self, f: &Fact) {
        if growth::growing(&f.says).is_some() { self.cx.push(f.clone()); return }
        if let Some((a, b)) = self.w.halves(f) {
            self.know(&a);
            self.know(&b);
            return;
        }
        if let Some([p]) = f.says.of("prime") {
            let p = p.clone();
            for l in ["primeNat", "primeAbove"] { let g = self.w.lemma(l, &[&p], &[f]); self.cx.push(g); }
        }
        let two = |t: &[&Term; 2]| (t[0].clone(), t[1].clone());
        if let Some((s, t)) = f.says.of("<").as_ref().map(two) {
            let g = self.w.lemma("ltUse", &[&s, &t], &[f]);
            let g = if s == number(0) { self.w.recast("Pos", &g, &t) } else { g };
            self.cx.push(g);
        }
        if let Some((s, t)) = f.says.of("<=").as_ref().map(two).filter(|p| p.0 != number(0)) {
            let g = self.w.lemma("leUse", &[&s, &t], &[f]);
            self.cx.push(g);
        }
        if !self.cx.iter().any(|g| g.says.same(&f.says)) { self.cx.push(f.clone()); }
    }
    /// Proves something while p is supposed
    pub fn suppose(&mut self, p: &Term, then: impl FnOnce(&mut Self, &Fact) -> Try) -> Try {
        let n = self.cx.len();
        let h = self.w.rule_as(p);
        self.know(&h);
        let c = then(self, &h);
        self.cx.truncate(n);
        Some(self.w.rule_im(p, &c?))
    }
    /// goal in both cases of h
    pub fn split(&mut self, h: &Fact, goal: &Term, mut then: impl FnMut(&mut Self, &Fact) -> Try) -> Try {
        let [p, q] = h.says.of("|")?;
        let (p, q) = (p.clone(), q.clone());
        let a = self.suppose(&p, &mut then)?;
        let b = self.suppose(&q, &mut then)?;
        Some(self.w.lemma("orCases", &[&p, &q, goal], &[h, &a, &b]))
    }
    /// goal from `there is x with p`, where x is a letter that stands nowhere else
    pub fn take(&mut self, h: &Fact, x: &str, goal: &Term, then: impl FnOnce(&mut Self, &Fact) -> Try) -> Try {
        let [f] = h.says.of("some")?;
        let f = f.clone();
        let c = self.suppose(&f.apply(&name(x)), then)?;
        let c = self.w.rule_ge(x, &c);
        Some(self.w.lemma("someUse", &[&f, goal], &[h, &c]))
    }

    // ---------- the goal, from the outside ----------
    pub fn solve(&mut self, goal: &Term) -> Try {
        if self.w.stuck() || self.depth > 40 { return None }
        self.depth += 1;
        let notes = self.notes.len();
        let f = self.parts(goal);
        self.depth -= 1;
        if f.is_none() { self.notes.truncate(notes); }
        f
    }
    fn parts(&mut self, goal: &Term) -> Try {
        if let Some(f) = self.cx.iter().find(|f| f.says.same(goal)) { return Some(f.clone()) }
        if let Some((x, b)) = goal.binds("all") {
            let f = self.solve(&b)?;
            return Some(self.w.rule_ge(&x, &f));
        }
        if let Some([p, q]) = goal.of("=>") {
            let q = q.clone();
            return self.suppose(&p.clone(), |me, _| me.solve(&q));
        }
        if let Some([p, q]) = goal.of("&") {
            let (p, q) = (p.clone(), q.clone());
            // Of "if and only if"
            let turned = p.of::<2>("=>").zip(q.of::<2>("=>")).is_some_and(|([a, b], [c, d])| a == d && b == c);
            if turned { self.notes.push("First from left to right.".into()); }
            let a = self.solve(&p)?;
            if turned { self.notes.push("Now from right to left.".into()); }
            let b = self.solve(&q)?;
            return Some(self.w.both(&a, &b));
        }
        if let Some(f) = self.by_angles(goal) { return f }
        if let Some([t]) = goal.of("Real") { let t = t.clone(); return self.real(&t).or_else(|| { self.powers(goal); self.sums(goal); self.growth(goal, false); self.calls(goal); self.real(&t) }).or_else(|| self.real_by_rule(&t)).or_else(|| self.real_sum(&t)) }
        if let Some([t]) = goal.of("Nat") { let t = t.clone(); return self.nat(&t).or_else(|| { self.sums(goal); self.natural(&t) }) }
        if let Some([p]) = goal.of("~") {
            // Not (p and q), not (p or q): the parts are supposed, and that cannot be
            if p.of::<2>("&").is_some() || p.of::<2>("|").is_some() || p.of::<2>("=>").is_some() { let p = p.clone(); return self.refuse(&p, |me, _| me.solve(&name("False"))) }
        }
        // What is no quotient: the number that is there comes before an induction
        if goal.of::<1>("some").is_some() && !self.is_quotient(goal) { return self.witness(goal) }
        // That n! is a whole number is known only with its rule
        if self.about_wholes(goal) || { self.sums(goal); self.about_wholes(goal) } {
            self.sums(goal);
            return self.descent(goal).or_else(|| self.divides(goal)).or_else(|| self.by_primes(goal)).or_else(|| self.remainders(goal)).or_else(|| self.with_values(goal)).or_else(|| self.induction(goal)).or_else(|| self.witness(goal));
        }
        if goal.of::<1>("some").is_some() { return self.witness(goal) }
        if let Some(f) = self.irrational(goal) { return Some(f) }
        if goal.of::<1>("~").is_some_and(|[p]| p.of::<1>("prime").is_some()) {
            let [p] = goal.of("~")?;
            let p = p.clone();
            return self.no_prime(goal).or_else(|| self.refuse(&p, |me, _| me.by_primes(&name("False"))));
        }
        if goal.of::<1>("prime").is_some() { return self.is_prime(goal) }
        // 0 = 1 stands for a contradiction in a statement
        if *goal == eq(&number(0), &number(1)) { if let Some(f) = self.solve(&name("False")) { return Some(self.w.anything(&f, goal)) } }
        if is_false(goal) { if let Some(f) = self.rests_clash() { return Some(f) } }
        self.powers(goal);
        self.sums(goal);
        self.calls(goal);
        if let Some(f) = self.by_growth(goal) { return Some(f) }
        if let Some(f) = self.bounded_sum(goal) { return Some(f) }
        self.direct(goal).or_else(|| self.neither_larger(goal)).or_else(|| self.by_primes(goal)).or_else(|| self.by_cases(goal)).or_else(|| self.by_wholes(goal)).or_else(|| self.with_values(goal)).or_else(|| self.induction(goal))
    }
    /// With what a letter is known to be in its place: an odd n is 2 k + 1, and then the goal is about k
    fn with_values(&mut self, goal: &Term) -> Try {
        for f in self.equations() {
            let [x, v] = f.says.of("=")?;
            let (x, v) = (x.clone(), v.clone());
            if x.as_name().is_none() || !goal.has(&x) || v.has(&x) { continue }
            let next = goal.swap(&x, &v);
            let notes = self.notes.len();
            let Some(g) = self.solve(&next) else { continue };
            self.notes.insert(notes, format!("Write {} in the place of {x}.", say(&v)));
            let e = self.w.turned(&f);
            return Some(self.w.rule_rw("uc", &goal.swap(&x, &name("uc")), &e, &g));
        }
        // There is such a k, and its name must be free
        for f in self.cx.clone() {
            let Some([x, _]) = f.says.binds("some").and_then(|(_, b)| { let [_, e] = b.of("&")?; let [x, v] = e.of("=")?; Some([x.clone(), v.clone()]) }) else { continue };
            if x.as_name().is_none() || !goal.has(&x) || self.equations().iter().any(|e| e.says.of::<2>("=").is_some_and(|[l, _]| *l == x)) { continue }
            let Some(k) = ["qa", "qb", "qc", "qd"].into_iter().find(|k| !goal.has(&name(k)) && !self.cx.iter().any(|f| f.says.has(&name(k)))) else { continue };
            if let Some(g) = self.take(&f, k, goal, |me, _| me.with_values(goal)) { return Some(g) }
        }
        None
    }
    /// Without looking at cases
    pub fn direct(&mut self, goal: &Term) -> Try {
        if let Some([p]) = goal.of("~") {
            let p = p.clone();
            if let Some([s, t]) = p.of("=") {
                let (s, t) = (s.clone(), t.clone());
                if t == number(0) { return self.nonzero(&s) }
                // a, b different: one of them is larger, or a - b is not 0
                if let Some(f) = self.no_multiple(goal).or_else(|| self.no_remainder(goal)) { return Some(f) }
                let f = self.nonzero(&minus(&s, &t))?;
                return self.refuse(&p, |me, h| { let z = me.w.lemma("subZero", &[&s, &t], &[h]); Some(me.w.clash(&z, &f, &name("False"))) });
            }
            return self.refuse(&p, |me, _| me.absurd());
        }
        if let Some([s, t]) = goal.of("=") { return self.equal(&s.clone(), &t.clone()) }
        if let Some([t]) = goal.of("Pos") { return self.sure_pos(&t.clone()) }
        if let Some([s, t]) = goal.of("<") {
            let (s, t) = (s.clone(), t.clone());
            let f = self.sure_pos(&minus(&t, &s))?;
            return Some(self.w.lemma("ltMake", &[&s, &t], &[&f]));
        }
        if let Some([s, t]) = goal.of("<=") {
            let (s, t) = (s.clone(), t.clone());
            let f = self.sure_nn(&minus(&t, &s)).or_else(|| self.tight(&minus(&t, &s), 2))?;
            return Some(if s == number(0) { self.w.recast("0<=", &f, &t) } else { self.w.lemma("leMake", &[&s, &t], &[&f]) });
        }
        if goal.of::<2>("|").is_some() { return self.one_of(goal) }
        if is_false(goal) { return self.absurd() }
        None
    }
    pub fn refuse(&mut self, p: &Term, then: impl FnOnce(&mut Self, &Fact) -> Try) -> Try {
        let f = self.suppose(p, then)?;
        Some(self.w.lemma("notMake", &[p], &[&f]))
    }
    /// p or q: one of the two, or a product that is 0
    fn one_of(&mut self, goal: &Term) -> Try {
        if let Some(f) = self.zero_product(goal) { return Some(f) }
        let [p, q] = goal.of("|")?;
        let (p, q) = (p.clone(), q.clone());
        if let Some(f) = self.solve_quick(&p) { return Some(self.w.left(&f, &q)) }
        if let Some(f) = self.solve_quick(&q) { return Some(self.w.right(&p, &f)) }
        // q, if p does not hold
        let e = self.w.lemma("eitherWay", &[&p], &[]);
        self.split(&e, goal, |me, h| if h.says == p { Some(me.w.left(h, &q)) } else { let f = me.solve_quick(&q)?; Some(me.w.right(&p, &f)) })
    }
    fn solve_quick(&mut self, goal: &Term) -> Try {
        if goal.of::<2>("&").is_some() || self.about_wholes(goal) { self.solve(goal) } else { look(self.w, &self.cx.clone(), goal).or_else(|| self.direct(goal)) }
    }
    /// The cases of an `or`, or of an equation that is a product
    fn by_cases(&mut self, goal: &Term) -> Try {
        if self.cases >= 5 { return None }
        for k in 0..self.cx.len() {
            let h = self.cx[k].clone();
            let h = if h.says.of::<2>("|").is_some() { h } else if let Some(h) = self.as_product(&h) { h } else { continue };
            // This case is not looked at again
            let old = self.cx.remove(k);
            self.cases += 1;
            let f = self.split(&h, goal, |me, _| me.solve(goal));
            self.cases -= 1;
            self.cx.insert(k, old);
            return f;
        }
        None
    }
}
impl Prover<'_, '_> {
    /// That there is a root x, where no fraction is one: somewhere in b stands x^n = t, and a lemma has the root for it
    fn root_there(&mut self, goal: &Term, x: &str, b: &Term, at: &[Term]) -> Try {
        fn find(p: &Term, v: &Term) -> Option<(Term, Term)> {
            if let Some((_, b)) = p.binds("some") { return find(&b, v) }
            if let Some([a, b]) = p.of("&") { return find(a, v).or_else(|| find(b, v)) }
            let [l, t] = p.of("=")?;
            let [r, n] = l.of("^")?;
            (r == v).then(|| (t.clone(), n.clone()))
        }
        let v = name(x);
        let (t, n) = find(b, &v)?;
        let facts = [self.solve(&le(&number(0), &t))?, self.nat(&n)?, self.w.rule_li(n.as_number()?)];
        let f = self.w.lemma("rootThere", &[&t, &n], &facts.iter().collect::<Vec<_>>());
        self.take(&f, x, goal, |me, h| {
            let (low, _) = me.w.halves(h)?;
            let r = me.w.lemma("nnReal", &[&v], &[&low]);
            me.know(&r);
            let f = me.example(b, at)?;
            Some(me.w.there_is(x, b, &v, &f))
        })
    }
    /// That a condition can hold: `there is` with these values
    pub fn example(&mut self, goal: &Term, at: &[Term]) -> Try {
        // That there are such functions as e^x and ln x is a lemma
        let there = |w: &mut Writer| if goal.same(&growth::grows(&name("expo"))) { Some(w.lemma("expoThere", &[], &[])) } else if goal.same(&growth::undoes(&name("expo"), &name("loga"))) { Some(w.lemma("logaThere", &[], &[])) } else { None };
        if goal.has(&name("expo")) { if let Some(f) = there(self.w) { return Some(f) } }
        if let (Some((x, b)), Some((v, at))) = (goal.binds("some"), at.split_first()) {
            if v.is(&x) { return self.root_there(goal, &x, &b, at) }
            let f = self.example(&b.put(&x, v), at)?;
            return Some(if matches!(v.node(), Node::Fun(..)) || v.is("expo") || v.is("loga") { self.w.there_is_function(&x, &b, v, &f) } else { self.w.there_is(&x, &b, v, &f) });
        }
        if let Some([p, q]) = goal.of("&") {
            let (p, q) = (p.clone(), q.clone());
            let a = self.example(&p, at)?;
            let n = self.cx.len();
            if goal.has(&name("expo")) { self.know(&a) } else { self.cx.push(a.clone()) }
            let b = self.example(&q, at);
            self.cx.truncate(n);
            return Some(self.w.both(&a, &b?));
        }
        self.solve(goal)
    }
}
