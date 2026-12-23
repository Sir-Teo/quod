//! Calls of the functions of the table: arity, domain, numeric form, and what the result depends on.
use super::*;
use crate::arithmetic::{arith, digits};
use quod_check::Proof;
use quod_num::RealBall;

impl Kernel {
    pub(super) fn builtin(&mut self, e: Expr, h: Sym, base: usize) -> R<Act> {
        let Some(f) = self.reg.get(h) else { return Ok(self.rebuild(Expr::symbol(h), Some(&e), base)) };
        let (imp, (lo, hi), numeric, n) = (f.imp, f.arity, f.numeric, self.vals.len() - base);
        let (has_domain, binds, cases) = (!f.domain.is_empty(), f.binds, f.attrs & attr::CASES == attr::CASES || f.attrs & attr::NUMERIC != 0);
        let mut inner = binds.map(|b| (b, f.nearly));
        let behind = self.reg.behind(h, n).map(|f| (f.imp, f.binds, f.nearly));
        // Rules by which numbers are computed, and searches, take what they do not know for an unknown number.
        let looks = matches!(imp, Imp::Run(..)) && f.attrs & (attr::NUMERIC | attr::GENERIC) == 0;
        if n == 1 && lo > 1 && f.attrs & (attr::OPERATOR | attr::OPERATOR_LAST) != 0 {
            return Ok(self.rebuild(Expr::symbol(h), Some(&e), base));
        }
        let takes = lo <= n && n <= hi;
        if !takes && behind.is_none() {
            let want = if lo == hi { format!("{lo}") } else if hi == usize::MAX { format!("at least {lo}") } else { format!("{lo} to {hi}") };
            return self.cx.refuse(Kind::Input, format!("{h} takes {want} argument{} but was given {n}", if want == "1" || want == "at least 1" { "" } else { "s" }));
        }
        if self.vprov[base..].iter().any(|p| !p.is_none()) {
            // How often a function given as an argument runs may depend on the other arguments.
            let p = self.vprov[base..].iter().fold(Prov::NONE, |s, p| s.and(&p.whole()));
            for v in self.vals[base..].to_vec() {
                self.mark(&v, &p.clone().beside(&v));
            }
        }
        let mut proof = None;
        let mut out = if takes { self.ask_one(h, imp, binds, looks, base, &mut proof) } else { Ok(Out::Same) };
        if let (Ok(Out::Same), Some((imp, binds, nearly))) = (&out, behind) {
            inner = binds.map(|b| (b, nearly));
            (self.cx.used, self.cx.todo) = (Prov::NONE, vec![]);
            out = self.ask_one(h, imp, binds, looks, base, &mut proof);
        }
        if let Ok(Out::Same) = out {
            // Nothing was done, so nothing that was looked at matters.
            (self.cx.used, self.cx.todo) = (Prov::NONE, vec![]);
            let a = &self.vals[base..];
            if has_domain && a.iter().all(|x| x.bloom() == 0) {
                // A number for which there is no value must not stand in a formula as if there were one.
                if let Some(d) = self.reg.domain(h, a) {
                    if let Truth::No(_) = self.cx.facts.decide(&d) {
                        out = Err(Stop::Invalid(d));
                    }
                }
            }
            if let (Ok(Out::Same), Some(f)) = (&out, numeric) {
                match machine(f, a) {
                    Machine::Value(y) => {
                        self.cx.used = self.cx.machine.clone();
                        out = Ok(Out::Done(Expr::real(y)));
                    }
                    Machine::Small => out = arith::small(&Cx::bare()),
                    // Numbers with as many digits as were typed, and complex ones.
                    Machine::Nothing if a.iter().any(|x| x.flags() & flag::INEXACT != 0) && a.iter().all(|x| x.bloom() == 0 && !x.is_list()) => {
                        out = self.lend(base, |cx, a| Ok(digits::inexact(cx, &Expr::of(h, a.to_vec()))?.map_or(Out::Same, |c| Out::Done(c.expr()))));
                    }
                    Machine::Nothing => {}
                }
            }
            if let Ok(Out::Same) = out {
                return Ok(self.rebuild(Expr::symbol(h), Some(&e), base));
            }
        }
        // Measured and looked-up values are used up here: what follows from them has their sources, whether or not the
        // built-in thought of it.
        for v in self.vals[base..].to_vec() {
            self.sources_of(&v);
        }
        if self.overtaken(base) {
            out = out.map(|o| if let Out::Done(v) = o { Out::Eval(v) } else { o });
        }
        if let Ok(Out::Done(v)) = &out {
            let lost = |v: &Expr| v.is(sym::COMPLEX_INFINITY) || v.is(sym::INDETERMINATE);
            if lost(v) && !self.vals[base..].iter().any(lost) {
                // `Check` hears of 1/0, though it has a value.
                self.cx.noted = self.cx.noted.wrapping_add(1);
            }
        }
        let bound = inner.map(|(b, nearly)| (b(&self.vals[base..]), nearly));
        let mut p = self.drop_args(base);
        if let (true, Ok(Out::Done(v) | Out::Eval(v))) = (cases, &out) {
            p = p.covered(v);
        }
        if let Some((bound, nearly)) = bound {
            p.join(&std::mem::take(&mut self.cx.used));
            p = p.outside(&bound, nearly);
            // A rule for `x > 0` was passed over since nobody knows whether `x > 0`, but in an integral from -1 to 1 it is
            // so for some x and not for others: no value rests on that.
            let split = p.whole().conds().iter().find(|c| c.why == Why::Undecided && c.call.is_none() && bound.iter().any(|x| c.pred.contains(x))).cloned();
            if let (true, Some(c)) = (out.is_ok(), split) {
                let text = format!("This was worked out as if {} held, which need not be so for every value that is meant here. Write the cases with Piecewise or If", c.pred.text(100).0.replace('\u{1}', ""));
                out = self.cx.refuse(Kind::Unsupported, text);
            }
        }
        if let Some(p) = proof.filter(|_| out.is_ok()) {
            self.push(Frame::Proof(p))?;
        }
        self.finish(out, p, looks)
    }
    /// Ask one implementation about the arguments from `base` on.
    fn ask_one(&mut self, h: Sym, imp: Imp, binds: Option<fn(&[Expr]) -> Vec<Expr>>, looks: bool, base: usize, proof: &mut Option<Arc<Proof>>) -> R<Out> {
        match imp {
            Imp::Core | Imp::Inert => Ok(Out::Same),
            // Whatever it said about the `If`, it might be another thing about the branch.
            Imp::Run(..) if looks && self.vals[base..].iter().any(|v| v.head_sym().is_some_and(crate::cx::is_branch)) => Ok(Out::Same),
            Imp::Run(by, f) => {
                let r = self.lend(base, f);
                if !matches!(r, Ok(Out::Same)) {
                    self.cx.used.join(&Prov::basis_of(by));
                }
                r
            }
            Imp::Parts(f) => {
                let v: Vec<Val> = self.vals[base..].iter().zip(&self.vprov[base..]).map(|(v, p)| Val::new(v.clone(), p.clone())).collect();
                let r = self.lend(base, |cx, _| f(cx, &v));
                if !matches!(r, Ok(Out::Same)) {
                    // Such a function says itself what the result depends on, by passing on guarded elements.
                    self.vprov[base..].fill(Prov::NONE);
                }
                r
            }
            Imp::Search(f, answers) => {
                let found = self.lend(base, f);
                let (v, basis) = match found {
                    Err(s) => (Err(s), Basis::Exact),
                    Ok(Found::Nothing) => (Ok(None), Basis::Exact),
                    Ok(Found::Again(e)) => return Ok(if e.head().is(h) && e.args() == &self.vals[base..] { Out::Same } else { Out::Eval(e) }),
                    Ok(Found::Proved(v, p)) if !p.is_trivial() && answers(&self.vals[base..], &v, p.claim()) => {
                        *proof = Some(Arc::new(p));
                        (Ok(Some(v)), Basis::Exact)
                    }
                    // A proof of something else, or of nothing, is not evidence for this answer.
                    Ok(Found::Proved(v, _) | Found::Weak(v, Basis::Exact)) => (Ok(Some(v)), Basis::Unchecked),
                    Ok(Found::Weak(v, b)) => (Ok(Some(v)), b),
                };
                match v {
                    Err(s) => Err(s),
                    // The question again: nothing was found.
                    Ok(Some(v)) if v.head().is(h) && v.args() == &self.vals[base..] => Ok(Out::Same),
                    Ok(None) => Ok(Out::Same),
                    Ok(Some(v)) => {
                        if let Some(p) = proof {
                            self.cx.used = std::mem::take(&mut self.cx.used).vouched();
                            self.cx.todo.extend(p.conditions().iter().map(|c| Cond::new(c.clone(), Why::Rewrite)));
                        }
                        self.cx.used.join(&Prov::basis_of(basis));
                        // The checker compares where both sides are defined. A variable that only the question has, as in
                        // an integral from 0 to 1, is no matter of the answer.
                        let bound = binds.map_or(vec![], |f| f(&self.vals[base..]));
                        let args = self.vals[base..].to_vec();
                        args.iter().try_for_each(|a| self.cx.needs(a, std::slice::from_ref(&v), &|c| bound.iter().any(|x| c.contains(x)))).map(|_| Out::Eval(v))
                    }
                }
            }
        }
    }
    pub(super) fn sources_of(&mut self, v: &Expr) {
        if v.flags() & flag::OBJ != 0 {
            v.visit(&mut |t| {
                t.leaf_dyn().iter().flat_map(|l| l.sources()).for_each(|s| self.cx.used.join(&Prov::source(s.clone())));
                t.flags() & flag::OBJ != 0
            });
        }
    }
    /// Take what a built-in said, whose arguments depended on `p`. `looks`: what they are made of mattered.
    pub(super) fn finish(&mut self, out: R<Out>, mut p: Prov, looks: bool) -> R<Act> {
        p.join(&std::mem::take(&mut self.cx.used));
        if looks {
            p = p.firm();
        }
        let todo = std::mem::take(&mut self.cx.todo);
        let out = match out {
            Err(Stop::Invalid(c)) => {
                self.invalid(&c);
                return Ok(self.ret(Expr::symbol(sym::INDETERMINATE), p));
            }
            Err(s) => {
                // A thrown or returned value depends on what the argument of `Throw` or `Return` did.
                todo.iter().for_each(|c| p.join(&Prov::cond(c.pred.clone(), c.why)));
                self.prov = p;
                return Err(s);
            }
            Ok(o) => o,
        };
        let (v, done) = match out {
            Out::Same => unreachable!("handled by the caller"),
            Out::Done(v) => (v, true),
            Out::Eval(v) => (v, false),
            Out::Then(e, r) => {
                todo.iter().for_each(|c| p.join(&Prov::cond(c.pred.clone(), c.why)));
                let open = self.open.clone();
                self.open.join(&p);
                self.push(Frame::Native { r, acc: p, open })?;
                return Ok(Act::Eval(e));
            }
        };
        if done && !self.defs.ready(&v) && v.bloom() & self.defs.impure == 0 {
            self.defs.stamp(&v);
        }
        if !todo.is_empty() {
            return self.next_check(Box::new(Check { value: v, keep: p, todo, now: 0, fresh: false }));
        }
        if done {
            return Ok(self.ret(v, p));
        }
        self.under(p)?;
        Ok(Act::Eval(v))
    }
}
enum Machine {
    Value(f64),
    /// There is a value, or there may be one, and it is too close to 0 for a machine number.
    Small,
    Nothing,
}
/// A numeric function of numbers, at least one of them a machine number.
fn machine(f: &dyn quod_code::Numeric, a: &[Expr]) -> Machine {
    if !a.iter().any(|x| x.as_real().is_some()) {
        return Machine::Nothing;
    }
    let mut x = vec![];
    for e in a {
        let exact = e.as_rat();
        let Some(y) = e.as_real().or_else(|| exact.as_ref().map(|r| r.to_f64())) else { return Machine::Nothing };
        if y.abs() < f64::MIN_POSITIVE && exact.is_some_and(|r| !r.is_zero()) {
            return Machine::Small;
        }
        x.push(y);
    }
    if x.iter().any(|x| !x.is_finite()) {
        return Machine::Nothing;
    }
    let y = f.real(&x);
    if y.abs() >= f64::MIN_POSITIVE && y.is_finite() {
        return Machine::Value(y);
    }
    // The author promised that 0 means 0. It is believed only with a second opinion, because what follows from it (that a
    // quotient is infinite, that a branch is taken) is wrong in kind and not in the last digit.
    let ball = f.ball(&x.iter().map(|x| RealBall::f64(*x)).collect::<Vec<_>>());
    match ball {
        Some(b) if y == 0.0 && b.is_zero() => Machine::Value(0.0),
        Some(b) if y.is_nan() && b.bounds().is_none_or(|(lo, hi)| lo.to_f64().abs().max(hi.to_f64().abs()) >= f64::MIN_POSITIVE) => Machine::Nothing,
        None if y.is_nan() => Machine::Nothing,
        _ if y.is_infinite() => Machine::Nothing,
        _ => Machine::Small,
    }
}
