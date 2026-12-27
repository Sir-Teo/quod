//! Functions of which only something is supposed: that they are even, that they increase. What is known of all numbers is said of
//! those at which the function stands in the goal and in what is known already.
use super::growth::taken_of;
use super::Prover;
use crate::functions::{says, Kind};
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;

/// Every value of f at a real number is real
pub fn real_valued(f: &Term) -> Term { let x = name("x"); all("x", &imp(&real(&x), &real(&f.apply(&x)))) }

impl Prover<'_, '_> {
    /// Values of the functions at the numbers in question
    pub fn calls(&mut self, goal: &Term) {
        let functions: Vec<(Term, Fact, Vec<(Kind, Fact)>)> = self.cx.iter().filter_map(|r| {
            let (_, b) = r.says.binds("all")?;
            let [_, q] = b.of("=>")?;
            let [t] = q.of("Real")?;
            let Node::Apply(f, _) = t.node() else { return None };
            if !r.says.same(&real_valued(f)) { return None }
            let known = Kind::ALL.iter().filter_map(|k| { let p = says(*k, &|t| f.apply(t)); Some((*k, self.cx.iter().find(|g| g.says.same(&p))?.clone())) }).collect();
            Some((f.clone(), r.clone(), known))
        }).collect();
        let levels = std::mem::replace(&mut self.levels, 1);
        for _ in 0..if functions.is_empty() { 0 } else { 5 } {
            let before = self.cx.len();
            for (f, r, known) in &functions {
                let mut at = vec![];
                for t in self.cx.iter().map(|f| &f.says).chain([goal]) { taken_of(t, f, &mut at); }
                at.truncate(8);
                for a in &at {
                    let Some(ra) = self.real(a) else { continue };
                    let g = self.w.rule_sp(r, &[a]);
                    let g = self.w.rule_mp(&g, &[&ra]);
                    self.know(&g);
                    for b in &at { let _ = self.two_values(f, known, a, b, &ra); }
                }
            }
            if self.cx.len() == before { break }
        }
        self.levels = levels;
    }
    /// s = t, because s < t and t < s both lead to values of a function that cannot be
    pub fn neither_larger(&mut self, goal: &Term) -> Try {
        let [s, t] = goal.of("=")?;
        if !Kind::ALL[2..4].iter().any(|k| self.cx.iter().any(|g| { let Some((_, b)) = g.says.binds("all") else { return false }; let mut v = std::collections::BTreeSet::new(); b.names(&mut v); v.iter().any(|f| g.says.same(&says(*k, &|t| name(f).apply(t)))) })) { return None }
        let d = minus(s, t);
        let (s, t) = (s.clone(), t.clone());
        let side = |me: &mut Self, d: &Term| {
            let r = me.real(d)?;
            let f = me.suppose(&pos(&neg(d)), |me, _| { let no = name("False"); me.calls(&no); me.contradiction() })?;
            Some(me.w.lemma("nnContrary", &[d], &[&r, &f]))
        };
        let (a, b) = (side(self, &d)?, side(self, &neg(&d))?);
        let z = self.w.lemma("nnBoth", &[&d], &[&a, &b]);
        Some(self.w.lemma("zeroSub", &[&s, &t], &[&z]))
    }
    fn two_values(&mut self, f: &Term, known: &[(Kind, Fact)], a: &Term, b: &Term, ra: &Fact) -> Option<()> {
        let (fa, fb) = (f.apply(a), f.apply(b));
        let new = |me: &Self, t: &Term| !me.cx.iter().any(|g| g.says == *t);
        let rb = self.real(b)?;
        // The same number has the same value
        if a != b && new(self, &eq(&fa, &fb)) && new(self, &eq(&fb, &fa)) {
            if let Some(e) = self.same_by_equations(a, b) {
                let s = self.w.rule_rf(&fa);
                let g = self.w.rule_rw("ua", &eq(&fa, &f.apply(&name("ua"))), &e, &s);
                self.know(&g);
            }
        }
        for (k, p) in known {
            match k {
                Kind::Even | Kind::Odd => {
                    let to = if *k == Kind::Even { fb.clone() } else { neg(&fb) };
                    if !new(self, &eq(&fa, &to)) { continue }
                    let Some(e) = self.same_by_equations(&neg(b), a) else { continue };
                    let g = self.w.rule_sp(p, &[b]);
                    let g = self.w.rule_mp(&g, &[&rb]);
                    let g = self.w.rule_rw("ua", &eq(&f.apply(&name("ua")), &to), &e, &g);
                    self.know(&g);
                }
                Kind::Up | Kind::Down => {
                    if a == b || !new(self, &if *k == Kind::Up { lt(&fa, &fb) } else { lt(&fb, &fa) }) { continue }
                    let Some(d) = self.sure_pos(&minus(b, a)) else { continue };
                    let l = self.w.lemma("ltMake", &[a, b], &[&d]);
                    let g = self.w.rule_sp(p, &[a, b]);
                    let g = self.w.rule_mp(&g, &[ra, &rb, &l]);
                    self.know(&g);
                }
                Kind::One => {
                    if a == b || !new(self, &eq(a, b)) || !new(self, &eq(b, a)) { continue }
                    let Some(e) = self.same_by_equations(&fa, &fb) else { continue };
                    let g = self.w.rule_sp(p, &[a, b]);
                    let g = self.w.rule_mp(&g, &[ra, &rb, &e]);
                    self.know(&g);
                }
            }
        }
        Some(())
    }
}
