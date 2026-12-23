//! Calls of the functions of the table: arity, domain, numeric form, and what the result depends on.
use super::*;

impl Kernel {
    pub(super) fn builtin(&mut self, e: Expr, h: Sym, base: usize) -> R<Act> {
        let Some(f) = self.reg.get(h) else { return Ok(self.rebuild(Expr::symbol(h), Some(&e), base)) };
        let (imp, (lo, hi), numeric, n) = (f.imp, f.arity, f.numeric, self.vals.len() - base);
        let (has_domain, binds) = (!f.domain.is_empty(), f.binds);
        if n < lo || n > hi {
            let want = if lo == hi { format!("{lo}") } else if hi == usize::MAX { format!("at least {lo}") } else { format!("{lo} to {hi}") };
            return self.cx.refuse(Kind::Input, format!("{h} takes {want} argument{} but was given {n}", if want == "1" { "" } else { "s" }));
        }
        if self.vprov[base..].iter().any(|p| !p.is_none()) {
            // How often a function given as an argument runs may depend on the other arguments.
            let p = self.vprov[base..].iter().fold(Prov::NONE, |s, p| s.and(&p.whole()));
            for v in self.vals[base..].to_vec() {
                self.mark(&v, &p);
            }
        }
        let mut proof = None;
        let mut out = match imp {
            Imp::Core => return Ok(self.rebuild(Expr::symbol(h), Some(&e), base)),
            Imp::Inert => Ok(Out::Same),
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
                    Ok(Found::Proved(v, p)) if !p.is_trivial() && answers(&self.vals[base..], &v, p.claim()) => {
                        proof = Some(Arc::new(p));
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
                        if let Some(p) = &proof {
                            self.cx.used = std::mem::take(&mut self.cx.used).vouched();
                            self.cx.todo.extend(p.conditions().iter().map(|c| Cond { pred: c.clone(), why: Why::Rewrite }));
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
        };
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
            if let (Ok(Out::Same), Some(y)) = (&out, numeric.and_then(|f| machine(f, a))) {
                self.cx.used = self.cx.machine.clone();
                out = Ok(Out::Done(Expr::real(y)));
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
        let p = self.drop_args(base);
        if let Some(p) = proof.filter(|_| out.is_ok()) {
            self.push(Frame::Proof(p))?;
        }
        self.finish(out, p)
    }
    pub(super) fn sources_of(&mut self, v: &Expr) {
        if v.flags() & flag::OBJ != 0 {
            v.visit(&mut |t| {
                t.leaf_dyn().iter().flat_map(|l| l.sources()).for_each(|s| self.cx.used.join(&Prov::source(s.clone())));
                t.flags() & flag::OBJ != 0
            });
        }
    }
    /// Take what a built-in said, whose arguments depended on `p`.
    pub(super) fn finish(&mut self, out: R<Out>, mut p: Prov) -> R<Act> {
        p.join(&std::mem::take(&mut self.cx.used));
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
/// A numeric function of numbers, at least one of them a machine number.
fn machine(f: &dyn quod_code::Numeric, a: &[Expr]) -> Option<f64> {
    if !a.iter().any(|x| x.as_real().is_some()) {
        return None;
    }
    let x = a.iter().map(|x| x.as_real().or_else(|| x.as_rat().map(|r| r.to_f64()))).collect::<Option<Vec<f64>>>()?;
    Some(f.real(&x)).filter(|y| y.is_finite() && x.iter().all(|x| x.is_finite()))
}
