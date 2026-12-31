//! Calls of the functions of the table: arity, domain, numeric form, and what the result depends on.
use super::*;
use crate::arithmetic::{arith, digits};
use quod_check::Proof;
use quod_expr::Data;
use quod_num::RealBall;

/// Tests that look at how something is written, and not at the number it is.
const WRITTEN: &[&str] = &["SameQ", "UnsameQ", "TrueQ", "AtomQ", "MatchQ"];
/// Functions that find their way themselves: a `Method` for them says how, and not what.
const OWN_WAY: &[&str] = &[
    "Solve", "NSolve", "Reduce", "FindRoot", "FindInstance", "Integrate", "NIntegrate", "Sum", "NSum", "NProduct", "Limit", "DSolve", "NDSolve", "NDSolveValue", "FindMinimum", "FindMaximum", "FindMinValue",
    "FindMaxValue", "FindArgMin", "FindArgMax", "NMinimize", "NMaximize", "NMinValue", "NMaxValue", "NArgMin", "NArgMax", "Minimize", "Maximize", "LinearSolve", "Det", "Inverse", "Eigenvalues", "Eigenvectors",
    "Eigensystem", "MatrixRank", "RowReduce", "NullSpace", "FindFit", "NonlinearModelFit", "PrimeQ", "FactorInteger", "Resultant", "GroebnerBasis",
];
/// Functions that can be asked over another domain than the ordinary numbers. `Over -> d`, and `Modulus -> 5` and
/// `Extension -> Sqrt[2]`, which are other words for it, become a last argument `DomainOf["Modulus", 5]`: what the functions
/// do there is kept with these values, by the area that has them.
pub const OVER: &[&str] = &[
    "Factor", "Solve", "Roots", "Expand", "PolynomialGCD", "PolynomialLCM", "PolynomialExtendedGCD", "PolynomialQuotient", "PolynomialRemainder", "PolynomialQuotientRemainder", "IrreduciblePolynomialQ",
    "Det", "Inverse", "LinearSolve", "RowReduce", "NullSpace", "MatrixRank", "MatrixPower", "Dot",
];
/// What somebody hears who gave a function too many arguments, or too few.
fn miscounted(h: Sym, lo: usize, hi: usize, n: usize) -> String {
    let want = if lo == hi { format!("{lo}") } else if hi == usize::MAX { format!("at least {lo}") } else { format!("{lo} to {hi}") };
    format!("{h} takes {want} argument{} but was given {n}", if want == "1" || want == "at least 1" { "" } else { "s" })
}
/// `Method -> ...` for a function that finds its way itself.
fn way(h: Sym, v: &Expr) -> bool {
    v.args_if(sym::RULE).is_some_and(|r| r.first().is_some_and(|r| r.is_sym("Method"))) && OWN_WAY.contains(&h.name())
}
/// Functions besides those of `data/` that take an array of machine numbers for the list of its rows.
const WHOLE: &[&str] = &["Max", "Min", "Cases", "Count", "Position", "FirstCase", "FirstPosition", "DeleteCases", "MemberQ", "FreeQ", "Dot"];
impl Kernel {
    /// Arrays from an area, such as the points of a picture, become lists for a function that looks at elements.
    fn unpacked(&mut self, h: Sym, base: usize) -> R<()> {
        for k in base..self.vals.len() {
            let v = match self.vals[k].head_name() {
                Some("NumericArray") => self.vals[k].clone(),
                // A table is the list of its rows
                Some("Dataset") if h.name() != "Normal" && self.vals[k].len() == 1 => {
                    self.vals[k] = self.vals[k].args()[0].clone();
                    continue;
                }
                _ => continue,
            };
            let (Some(p), Some(shape)) = (v.args().first().and_then(|d| d.as_packed()), v.args().get(2).and_then(view::shape)) else { continue };
            let odd = match p.data() {
                Data::F64(v) => v.iter().any(|x| !x.is_finite()),
                Data::F32(v) => v.iter().any(|x| !x.is_finite()),
                Data::C64(v) => v.iter().flatten().any(|x| !x.is_finite()),
                _ => false,
            };
            if odd {
                return self.cx.refuse(Kind::Undefined, format!("The array holds infinite numbers or places without a number, and {h} needs numbers"));
            }
            self.cx.spend(p.data().len() as u64)?;
            self.vals[k] = Expr::packed(shape, p.data().clone());
        }
        Ok(())
    }
    /// Has the function of the table that many arguments? Asked before it runs over a list, which would hide a wrong number.
    pub(super) fn counted(&mut self, h: Sym, base: usize) -> R<()> {
        let Some(f) = self.reg.get(h) else { return Ok(()) };
        let ((lo, hi), n) = (f.arity, self.vals[base..].iter().filter(|v| !way(h, v)).count());
        let one = n == 1 && lo > 1 && f.attrs & (attr::OPERATOR | attr::OPERATOR_LAST) != 0;
        // `Factor[{p, q}, Modulus -> 5]`, and definitions that are kept with a value among the arguments
        let over = OVER.contains(&h.name()) && self.vals.last().is_some_and(|v| v.head_sym() == Some(sym::RULE));
        if lo <= n && n <= hi || one || over || f.is_inert() || self.reg.behind(h, n).is_some() || self.ups(base).is_some() {
            return Ok(());
        }
        self.cx.refuse(Kind::Input, miscounted(h, lo, hi, n))
    }
    pub(super) fn builtin(&mut self, e: Expr, h: Sym, base: usize) -> R<Act> {
        if self.vals.len() > base + 1 && self.vals.last().is_some_and(|v| v.head_sym() == Some(sym::RULE)) && OVER.contains(&h.name()) {
            // The bridge has its own way to factor with roots
            let name = |v: &Expr| Some(v.args()[0].as_sym()?.name()).filter(|n| matches!(*n, "Over" | "Modulus") || *n == "Extension" && h.name() != "Factor" && !v.args()[1].is_sym("None") && !v.args()[1].is_sym("Automatic"));
            let known = Expr::sym("DomainOf").as_sym().is_some_and(|s| self.reg.get(s).is_some());
            if let Some((v, n)) = self.vals.last().filter(|_| known).and_then(|v| Some((v.args()[1].clone(), name(v)?))) {
                let mut a = self.vals[base..].to_vec();
                *a.last_mut().expect("an option") = Expr::call("DomainOf", vec![Expr::str(n), v]);
                let p = self.drop_args(base);
                return self.finish(Ok(Out::Eval(Expr::of(h, a))), p, false);
            }
        }
        if self.vals.len() > base + 1 && self.vals.last().is_some_and(|v| v.head_sym() == Some(sym::RULE)) && OWN_WAY.contains(&h.name()) {
            while let Some(k) = (base + 1..self.vals.len()).find(|k| way(h, &self.vals[*k])) {
                self.vprov.remove(k);
                if !self.vals.remove(k).args()[1].is_sym("Automatic") {
                    self.cx.note(format!("{h} chooses the way itself here, so Method was not used"));
                }
            }
        }
        let Some(f) = self.reg.get(h) else { return Ok(self.rebuild(Expr::symbol(h), Some(&e), base)) };
        let (imp, (lo, hi), numeric, n) = (f.imp, f.arity, f.numeric, self.vals.len() - base);
        let (has_domain, binds, cases) = (!f.domain.is_empty(), f.binds, f.attrs & attr::CASES == attr::CASES || f.attrs & attr::NUMERIC != 0);
        let mut inner = binds.map(|b| (b, f.nearly, f.covers));
        let behind = self.reg.behind(h, n).map(|f| (f.imp, f.binds, f.nearly, f.covers));
        // Rules by which numbers are computed, and searches, take what they do not know for an unknown number.
        let (at_parts, parts) = (f.attrs & attr::STANDS != 0, f.attrs & attr::PARTS != 0);
        let looks = matches!(imp, Imp::Run(..) | Imp::Body(_)) && f.attrs & (attr::NUMERIC | attr::GENERIC) == 0;
        if n == 1 && lo > 1 && f.attrs & (attr::OPERATOR | attr::OPERATOR_LAST) != 0 {
            return Ok(self.rebuild(Expr::symbol(h), Some(&e), base));
        }
        let takes = lo <= n && n <= hi;
        if !takes && behind.is_none() {
            return self.cx.refuse(Kind::Input, miscounted(h, lo, hi, n));
        }
        if self.vprov[base..].iter().any(|p| !p.is_none()) {
            // How often a function given as an argument runs may depend on the other arguments.
            let p = self.vprov[base..].iter().fold(Prov::NONE, |s, p| s.and(&p.whole()));
            for v in self.vals[base..].to_vec() {
                self.mark(&v, &p.clone().beside(&v));
            }
        }
        if (parts || WHOLE.contains(&h.name())) && !matches!(imp, Imp::Inert) {
            self.unpacked(h, base)?;
        }
        let mut proof = None;
        let mut out = match takes {
            true if parts => self.ask_parts(h, imp, binds, looks, base, &mut proof),
            true => self.ask_one(h, imp, binds, looks, base, &mut proof),
            false => Ok(Out::Same),
        };
        if let (Ok(Out::Same), Some((imp, binds, nearly, covers))) = (&out, behind) {
            inner = binds.map(|b| (b, nearly, covers));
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
                let near = machine(f, a);
                match near {
                    Machine::Value(y) => {
                        self.cx.used = self.cx.machine.clone();
                        out = Ok(Out::Done(Expr::real(y)));
                    }
                    // Numbers with as many digits as were typed, complex ones, and what is too close to 0 for a machine number.
                    Machine::Small | Machine::Nothing if a.iter().any(|x| x.flags() & flag::INEXACT != 0) && a.iter().all(|x| x.bloom() == 0 && !x.is_list()) => {
                        out = self.lend(base, |cx, a| Ok(digits::inexact(cx, &Expr::of(h, a.to_vec()))?.map_or(Out::Same, |c| Out::Done(c.expr()))));
                        if let (Machine::Small, Ok(Out::Same)) = (near, &out) {
                            out = arith::small(&Cx::bare());
                        }
                    }
                    Machine::Small => out = arith::small(&Cx::bare()),
                    Machine::Nothing => {}
                }
            }
            if let Ok(Out::Same) = out {
                return Ok(self.rebuild(Expr::symbol(h), Some(&e), base));
            }
        }
        // What it says about the parts of `Quartiles[...]`, a function that does not exist, is said about these words only.
        if at_parts {
            let nobody = |v: &Expr| v.head_sym().filter(|s| !v.is_atom() && self.nobody_knows(*s));
            if let Some(s) = self.vals[base..].iter().find_map(nobody) {
                match &mut out {
                    Ok(Out::Done(v) | Out::Eval(v)) if !v.contains(&Expr::symbol(s)) => {
                        self.cx.used.join(&Prov::basis_of(Basis::Nothing));
                        self.cx.note(format!("{s} is not a function that is known here, so this is about the expression {s}[...] and not about a value of it"));
                    }
                    Err(Stop::Refuse(r)) => r.text += &format!(". There is no function {s} here"),
                    _ => {}
                }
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
        let mut bound = inner.map(|(b, nearly, covers)| (b(&self.vals[base..]), nearly, covers));
        if let Imp::Body(b) = imp {
            bound = Some((b.binds(&self.vals[base..]), false, false)).filter(|b| !b.0.is_empty());
        }
        let mut p = self.drop_args(base);
        if let (true, Ok(Out::Done(v) | Out::Eval(v))) = (cases, &out) {
            p.join(&std::mem::take(&mut self.cx.used));
            p = p.covered(v);
        }
        if let Some((bound, nearly, covers)) = bound {
            p.join(&std::mem::take(&mut self.cx.used));
            p = p.outside(&bound, nearly);
            if covers {
                if let Ok(Out::Done(v) | Out::Eval(v)) = &out {
                    let left = |c: &&Cond| c.why != Why::Number && c.pred.head_sym() != Some(sym::ELEMENT) && bound.iter().any(|x| c.pred.contains(x) && !v.contains(x));
                    if let Some(c) = p.conds().iter().copied().chain(&self.cx.todo).find(left) {
                        let text = format!("An answer was found that needs {} everywhere in the range, and that could not be shown", c.pred.text(100).0);
                        return self.cx.refuse(Kind::Unsupported, text);
                    }
                }
            } else {
                // A rule for `x > 0` was passed over since nobody knows whether `x > 0`, but where x runs over many values it
                // is so for some and not for others: no value rests on that.
                let split = p.whole().conds().iter().find(|c| c.why == Why::Undecided && c.call.is_none() && bound.iter().any(|x| c.pred.contains(x))).map(|c| c.pred.clone());
                if let (true, Some(c)) = (out.is_ok(), split) {
                    let text = format!("This was worked out as if {} held, which need not be so for every value that is meant here. Write the cases with Piecewise or If", c.text(100).0.replace('\u{1}', ""));
                    out = self.cx.refuse(Kind::Unsupported, text);
                }
            }
        }
        if let Some(p) = proof.filter(|_| out.is_ok()) {
            self.push(Frame::Proof(p))?;
        }
        self.finish(out, p, looks)
    }
    /// Is this written like the name of a function of the system, without being one or having a definition?
    fn nobody_knows(&self, s: Sym) -> bool {
        let n = s.name();
        n.len() > 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && s.serial() == 0 && !self.knows(s)
    }
    /// The same for a function that looks at parts, with the complex numbers in sums and products as one part each.
    fn ask_parts(&mut self, h: Sym, imp: Imp, binds: Option<fn(&[Expr]) -> Vec<Expr>>, looks: bool, base: usize, proof: &mut Option<Arc<Proof>>) -> R<Out> {
        let mut old = vec![];
        for k in base..self.vals.len() {
            if let Some(v) = view::regrouped(&self.vals[k]) {
                old.push((k, std::mem::replace(&mut self.vals[k], v)));
            }
        }
        let out = self.ask_one(h, imp, binds, looks, base, proof);
        // Sums within the result are written out again.
        let out = if old.is_empty() { out } else { out.map(|o| if let Out::Done(v) = o { Out::Eval(v) } else { o }) };
        old.into_iter().for_each(|(k, v)| self.vals[k] = v);
        out
    }
    /// Ask one implementation about the arguments from `base` on.
    fn ask_one(&mut self, h: Sym, imp: Imp, binds: Option<fn(&[Expr]) -> Vec<Expr>>, looks: bool, base: usize, proof: &mut Option<Arc<Proof>>) -> R<Out> {
        match imp {
            Imp::Core | Imp::Inert => Ok(Out::Same),
            // How the unknown of a statement is written says nothing about the numbers it stands for.
            Imp::Run(..) if !self.cx.facts.all().is_empty() && WRITTEN.contains(&h.name()) && self.vals[base..].iter().any(|v| self.cx.runs(v)) => Ok(Out::Same),
            // Whatever it said about the `If`, it might be another thing about the branch.
            Imp::Run(..) | Imp::Body(_) if looks && self.vals[base..].iter().any(|v| v.head_sym().is_some_and(crate::cx::is_branch)) => Ok(Out::Same),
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
            Imp::Body(b) => match self.lend(base, |cx, a| b.call(cx, a)) {
                Err(s) => Err(s),
                Ok(Said::Out(o)) => Ok(o),
                Ok(Said::Found(f)) => {
                    let bound = b.binds(&self.vals[base..]);
                    self.found(h, Ok(f), &|a, v, c| b.answers(a, v, c), bound, base, proof)
                }
            },
            Imp::Search(f, answers) => {
                let found = self.lend(base, f);
                let bound = binds.map_or(vec![], |f| f(&self.vals[base..]));
                self.found(h, found, &answers, bound, base, proof)
            }
        }
    }
    /// What a search found, with the weight of its evidence.
    fn found(&mut self, h: Sym, found: R<Found>, answers: &dyn Fn(&[Expr], &Expr, &Expr) -> bool, bound: Vec<Expr>, base: usize, proof: &mut Option<Arc<Proof>>) -> R<Out> {
        let (v, basis) = match found {
            Err(s) => (Err(s), Basis::Exact),
            Ok(Found::Nothing) => (Ok(None), Basis::Exact),
            Ok(Found::Again(e)) => return Ok(if e.head().is(h) && e.args() == &self.vals[base..] { Out::Same } else { Out::Eval(e) }),
            Ok(Found::Proved(v, p)) if !p.is_trivial() && answers(&self.vals[base..], &v, p.claim()) => {
                *proof = Some(Arc::new(p));
                (Ok(Some(v)), Basis::Exact)
            }
            // A proof of something else, or of nothing, is not evidence for this answer.
            Ok(Found::Proved(v, _) | Found::Weak(v, Basis::Exact | Basis::Taught)) => (Ok(Some(v)), Basis::Unchecked),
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
                    self.cx.todo.extend(p.conditions().iter().map(|c| Cond::new(c.clone(), Why::Formula)));
                }
                self.cx.used.join(&Prov::basis_of(basis));
                // The checker compares where both sides are defined. A variable that only the question has, as in
                // an integral from 0 to 1, is no matter of the answer.
                let args = self.vals[base..].to_vec();
                args.iter().try_for_each(|a| self.cx.needs(a, std::slice::from_ref(&v), &|c| bound.iter().any(|x| c.contains(x)))).map(|_| Out::Eval(v))
            }
        }
    }
    /// A `Listable` function of blocks of machine numbers, without a call for each element. `None`: some element needs more
    /// than arithmetic, and then all of them go the ordinary way, which also knows what to say about it.
    pub(super) fn blocks(&mut self, h: Sym, base: usize) -> R<Option<Act>> {
        let a = &self.vals[base..];
        if !a.iter().any(|x| x.is_list() && x.flags() & flag::INEXACT != 0) || !a.iter().all(|x| x.is_list() && x.bloom() == 0 || x.is_number() || x.is(sym::E)) || !self.vprov[base..].iter().all(|p| p.even() || p.free()) {
            return Ok(None);
        }
        let Some(f) = self.reg.get(h).filter(|f| f.arity.0 <= a.len() && a.len() <= f.arity.1 && f.binds.is_none()) else { return Ok(None) };
        let Imp::Run(by, run) = f.imp else { return Ok(None) };
        if self.defs.get(h).is_some_and(SymDef::has_rules) || self.reg.behind(h, a.len()).is_some() {
            return Ok(None);
        }
        let (a, numeric) = (a.to_vec(), f.numeric);
        let (notes, noted) = (self.cx.notes.len(), self.cx.noted);
        let one = |k: &mut Kernel, v: Vec<Expr>| {
            let depth = k.vals.len();
            k.vals.extend(v);
            let r = k.lend(depth, run);
            let r = match r {
                Ok(Out::Done(v)) => (v.is_number() || v.is(sym::TRUE) || v.is(sym::FALSE)).then_some(v),
                Ok(Out::Same) => numeric.and_then(|f| if let Machine::Value(y) = machine(f, &k.vals[depth..]) { k.cx.used.join(&k.cx.machine); Some(Expr::real(y)) } else { None }),
                _ => None,
            };
            k.vals.truncate(depth);
            r.filter(|_| k.cx.todo.is_empty() && k.cx.used.conds().is_empty())
        };
        let r = self.rows(h, &a, 0, &one)?;
        let used = std::mem::take(&mut self.cx.used);
        let Some(v) = r else {
            self.cx.todo.clear();
            self.cx.notes.truncate(notes);
            self.cx.noted = noted;
            return Ok(None);
        };
        let p = self.drop_args(base).whole().and(&used).and(&Prov::basis_of(by));
        Ok(Some(self.ret(v, p)))
    }
    fn rows(&mut self, h: Sym, a: &[Expr], deep: u32, one: &dyn Fn(&mut Kernel, Vec<Expr>) -> Option<Expr>) -> R<Option<Expr>> {
        let Some(n) = a.iter().find(|x| x.is_list()).map(|x| x.len()) else { return Ok(None) };
        if n == 0 || deep > 8 || a.iter().any(|x| x.is_list() && x.len() != n) {
            return Ok(None);
        }
        let row = |k: usize| a.iter().map(|x| if x.is_list() { x.at(k).expect("within the list") } else { x.clone() }).collect::<Vec<_>>();
        let mut out = Vec::with_capacity(n);
        if row(0).iter().any(|x| x.is_list()) {
            for k in 0..n {
                let Some(v) = self.rows(h, &row(k), deep + 1, one)? else { return Ok(None) };
                out.push(v);
            }
            return Ok(Some(Expr::list(out)));
        }
        if let Some(v) = whole_row(h, a, n) {
            self.cx.spend(2 + n as u64 / 2)?;
            self.cx.used.join(&self.cx.machine);
            return Ok(Some(Expr::reals(v)));
        }
        self.cx.spend(16 * n as u64)?;
        for k in 0..n {
            let v = row(k);
            // Exact numbers alone may have an answer that is more than a number.
            if !v.iter().any(|x| x.as_real().is_some()) {
                return Ok(None);
            }
            let Some(v) = one(self, v) else { return Ok(None) };
            out.push(v);
        }
        Ok(Some(pack(out)))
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
/// Sums, products and powers of two rows of machine numbers, or of such a row and a number, if all results are ordinary
/// machine numbers.
fn whole_row(h: Sym, a: &[Expr], n: usize) -> Option<Vec<f64>> {
    enum Side<'a> {
        Row(&'a [f64]),
        One(f64),
    }
    fn side(e: &Expr) -> Option<Side<'_>> {
        match e.as_packed().map(|p| (p.shape().len(), p.data())) {
            Some((1, Data::F64(v))) => Some(Side::Row(v)),
            Some(_) => None,
            None if e.is(sym::E) => Some(Side::One(std::f64::consts::E)),
            None => e.as_real().or_else(|| e.as_rat().map(|r| (r.is_zero(), r.to_f64())).filter(|r| r.0 || r.1.is_normal()).map(|r| r.1)).map(Side::One),
        }
    }
    fn all(a: Side, b: Side, n: usize, f: impl Fn(f64, f64) -> f64, good: impl Fn(f64, f64, f64) -> bool) -> Option<Vec<f64>> {
        let mut fine = true;
        let mut g = |x: f64, y: f64| {
            let r = f(x, y);
            fine &= good(x, y, r);
            r
        };
        let v = match (a, b) {
            (Side::Row(a), Side::Row(b)) => a.iter().zip(b).map(|(x, y)| g(*x, *y)).collect(),
            (Side::Row(a), Side::One(y)) => a.iter().map(|x| g(*x, y)).collect(),
            (Side::One(x), Side::Row(b)) => b.iter().map(|y| g(x, *y)).collect(),
            (Side::One(x), Side::One(y)) => vec![g(x, y); n],
        };
        fine.then_some(v)
    }
    let [a, b] = a else { return None };
    let exp = a.is(sym::E);
    let (a, b) = (side(a)?, side(b)?);
    match h {
        sym::POWER if exp => all(a, b, n, |_, y| y.exp(), |_, _, r| r.is_normal()),
        _ if exp => None,
        sym::PLUS => all(a, b, n, |x, y| x + y, |_, _, r| r.is_finite()),
        sym::TIMES => all(a, b, n, |x, y| x * y, |x, y, r| r.is_normal() || r == 0.0 && (x == 0.0 || y == 0.0)),
        sym::POWER => all(a, b, n, f64::powf, |x, y, r| r.is_normal() || x == 0.0 && y > 0.0),
        _ => None,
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
