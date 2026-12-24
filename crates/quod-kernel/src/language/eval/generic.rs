//! Expressions in which a name stands for every number of a range: the terms of a sum, an integrand.
//!
//! Evaluating such an expression once says something about all numbers only if nothing in it asked what the name *is*
//! (`EvenQ[k]` is False, `Length[k]` is 0, `f[k_Integer]` does not match), and only where the conditions of the result
//! hold. `single` finds the first; `over` settles the second, case by case.
use super::*;
use crate::prov::points;

/// Over what a name runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Span {
    /// Whole numbers, every one of which counts.
    Whole,
    /// An interval, where single points do not count.
    Interval,
    /// The same, but the answer is a function of the name: an antiderivative. What it needs is said with it.
    Function,
    /// The neighbourhood of a point, without the point.
    Near,
    /// Real numbers, every one of which counts.
    Line,
    /// The same for the unknown of an equation: what a case needs of it is told with the case, because it says which
    /// solutions there are and not whether there is an answer.
    Unknown,
}
/// `value` where all of `when` holds.
#[derive(Clone, Debug)]
pub struct Case {
    pub value: Expr,
    pub when: Vec<Expr>,
    /// What the value needs of the name besides, for `Span::Unknown`.
    pub needs: Vec<Expr>,
}
/// Most cases that are told apart.
const MOST: usize = 24;
/// They ask what stands there, and a name is not what a number would be. `EvenQ` and the like are not among them, because
/// what they say of a name is right for almost every real number.
const ASKS: &[&str] = &["NumberQ", "NumericQ", "AtomQ", "Positive", "Negative", "NonNegative", "NonPositive", "Head", "ToString", "StringLength", "Characters", "IntegerDigits", "RealDigits", "DigitCount", "Length", "MatchQ", "FreeQ", "Count", "Cases", "Select", "Sort", "Union", "TrueQ"];
/// Another value each time, or something that happens once for every term.
const ONCE: &[&str] = &["Print", "Echo", "AbsoluteTime", "SessionTime", "Now", "Today"];
/// Parts of the evaluator that do with a name what they do with a number.
const PLAIN: &[Sym] = &[sym::LIST, sym::IF, sym::WHICH, sym::PIECEWISE, sym::EQUAL, sym::UNEQUAL, sym::LESS, sym::GREATER, sym::LESS_EQUAL, sym::GREATER_EQUAL, sym::AND, sym::OR, sym::NOT, sym::FUNCTION, sym::SLOT, sym::COMPOUND, sym::SUM, sym::PRODUCT, sym::D, sym::INTEGRATE, sym::ELEMENT, sym::MODULE, sym::WITH, sym::BLOCK];
const TAKES_LISTS: &[&str] = &["Length", "Total", "First", "Last", "Dot", "Det", "Tr"];

/// The opposite of a condition on real numbers.
fn opposite(c: &Expr) -> Expr {
    let turned = match (c.head_sym(), c.args()) {
        (Some(sym::NOT), [a]) => return a.clone(),
        (Some(sym::LESS), [_, _]) => sym::GREATER_EQUAL,
        (Some(sym::GREATER), [_, _]) => sym::LESS_EQUAL,
        (Some(sym::LESS_EQUAL), [_, _]) => sym::GREATER,
        (Some(sym::GREATER_EQUAL), [_, _]) => sym::LESS,
        (Some(sym::EQUAL), [_, _]) => sym::UNEQUAL,
        (Some(sym::UNEQUAL), [_, _]) => sym::EQUAL,
        _ => return Expr::fn1(sym::NOT, c.clone()),
    };
    Expr::of(turned, c.args().to_vec())
}
impl Kernel {
    /// The function because of which `e`, evaluated with the name `x` in it, would not say what it is for a number in the
    /// place of `x`. `None`: whatever was decided on the way is among the conditions of the value.
    pub(crate) fn single(&self, e: &Expr, x: Sym, span: Span) -> Option<String> {
        let whole = span == Span::Whole;
        if whole && self.acts(e) {
            return Some("An assignment".into());
        }
        // Names that carry `x` with them: the variables of functions, and names whose value mentions it.
        let mut names = HashSet::new();
        self.reads(e, &mut names);
        let mut with = vec![x];
        for s in names {
            let Some((v, _)) = self.defs.get(s).and_then(|d| d.own.as_ref()) else { continue };
            let mut far = HashSet::new();
            self.reads(v, &mut far);
            if far.contains(&x) {
                with.push(s);
            }
        }
        let mut seen = HashSet::new();
        let mut todo = vec![e.clone()];
        let mut found = None;
        while let Some(e) = todo.pop() {
            work::spend(8);
            e.visit(&mut |t| {
                if found.is_some() {
                    return false;
                }
                work::spend(2);
                if let Some(s) = t.as_sym() {
                    if s.as_local().is_none() && seen.insert(s) {
                        if let Some(d) = self.defs.get(s) {
                            todo.extend(d.own.iter().map(|o| o.0.clone()));
                            todo.extend(d.lit.values().flatten().map(|l| l.1.clone()));
                            todo.extend(d.down.iter().flat_map(|r| std::iter::once(&r.rhs).chain(&r.cond).cloned()));
                        }
                    }
                    return true;
                }
                let Some(h) = t.head_sym() else { return true };
                if h == sym::FUNCTION && t.len() > 1 {
                    let p = &t.args()[0];
                    with.extend(p.as_sym().into_iter().chain(p.args().iter().filter_map(|s| s.as_sym())));
                }
                let varies = |a: &Expr| a.has_local() || a.any(&mut |u| u.head_sym() == Some(sym::SLOT) || u.as_sym().is_some_and(|s| with.contains(&s)));
                let name = h.name();
                if whole && (ONCE.contains(&name) || name.starts_with("Random")) {
                    found = Some(name.to_string());
                    return false;
                }
                if !t.args().iter().any(varies) {
                    return true;
                }
                if let Some(d) = self.defs.get(h).filter(|d| d.has_rules()) {
                    if !self.even_handed(d, whole) {
                        found = Some(name.to_string());
                    }
                    return found.is_none();
                }
                let Some(f) = self.reg.get(h) else { return true };
                let explicit = |a: &Expr| matches!(a.head_sym(), Some(sym::LIST | sym::TABLE));
                let fine = if whole {
                    f.attrs & (attr::NUMERIC | attr::GENERIC) != 0
                        || PLAIN.contains(&h) || name == "Boole"
                        || TAKES_LISTS.contains(&name) && t.args().iter().all(explicit)
                        || h == sym::TABLE && !t.args()[1..].iter().any(varies)
                        || h == sym::PART && explicit(&t.args()[0]) && !t.args()[1..].iter().any(varies)
                        || h == sym::SWITCH && t.args()[1..].iter().step_by(2).all(|p| p.is_number() || p.head_sym() == Some(sym::BLANK) && p.is_empty())
                } else {
                    !ASKS.contains(&name) || TAKES_LISTS.contains(&name) && t.args().iter().all(explicit)
                };
                if !fine {
                    found = Some(name.to_string());
                }
                fine
            });
        }
        found
    }
    /// Do the definitions of a function treat a name like any number, except for conditions of which the result tells?
    fn even_handed(&self, d: &SymDef, whole: bool) -> bool {
        if !whole {
            // A pattern for whole numbers is met by no name, and by almost no number.
            let asks = |t: &Expr| t.as_sym().is_some_and(|s| ASKS.contains(&s.name()) || matches!(s.name(), "Real" | "Rational" | "Complex" | "Symbol"));
            return !d.down.iter().any(|r| r.lhs.any(&mut |t| asks(t)));
        }
        d.more.is_none()
            && d.lit.values().flatten().all(|l| l.0.args().iter().all(|a| a.is_number()))
            && d.down.iter().all(|r| !r.late && r.simple.as_ref().is_some_and(|v| v.iter().all(|s| match &s.0 {
                Simple::Any => true,
                Simple::Lit(e) => e.is_number(),
                Simple::Head(_) => false,
            })))
    }
}
impl Cx<'_> {
    /// What `body` is while the name `x` runs over numbers for which `given` holds: one case, or several of which exactly one
    /// holds at a time. No condition on `x` is left unsaid. The error says in a sentence why there is no such answer; then
    /// the numbers have to be put in one by one.
    pub fn over(&mut self, body: &Expr, x: &Expr, given: &[Expr], span: Span) -> R<Result<Vec<Case>, String>> {
        let Some(s) = x.as_sym() else { return self.refuse(Kind::Input, format!("{} is not a variable", x.text(60).0)) };
        if let Some(name) = self.kernel()?.single(body, s, span) {
            let who = if name.starts_with("An ") { name } else { format!("The function {name}") };
            return Ok(Err(format!("{who} asks for a single number, and {x} stands for many")));
        }
        self.spend(16)?;
        let mut out: Vec<Case> = vec![];
        let mut todo = vec![(body.clone(), Vec::<Expr>::new(), false)];
        while let Some((e, when, known)) = todo.pop() {
            if out.len() + todo.len() >= MOST {
                return Ok(Err("There are too many cases to tell apart".into()));
            }
            // First without the range, which is only used if something about `x` has to be decided.
            let facts: Vec<Expr> = if known { given.iter().chain(&when).cloned().collect() } else { vec![] };
            let (v, p) = self.apart(&e, &facts)?;
            let (mut split, mut open, mut mine, mut needs) = (None, None, vec![], vec![]);
            // A call that the range may decide.
            let mut again = false;
            for c in p.whole().conds() {
                let about = c.pred.contains(x);
                if !about {
                    if c.why != Why::Assumed || !facts.contains(&c.pred) {
                        mine.push(c.clone());
                    }
                    continue;
                }
                if span == Span::Function && c.why == Why::Rewrite {
                    mine.push(c.clone());
                    continue;
                }
                let dull = c.why == Why::Number
                    || c.why == Why::Default
                    || facts.contains(&c.pred)
                    || c.call.as_ref().is_some_and(|f| v.contains(f))
                    || !matches!(span, Span::Whole | Span::Line | Span::Unknown) && points(&c.pred, x);
                if dull {
                    again |= !given.is_empty() && !facts.contains(&c.pred) && c.why == Why::Undecided;
                    continue;
                }
                if matches!(span, Span::Interval | Span::Function) {
                    if let Some(about) = self.scattered(&c.pred, x)? {
                        mine.extend(about.map(|p| Cond { pred: p, why: c.why, call: None }));
                        continue;
                    }
                }
                match c.why {
                    Why::Rewrite if span == Span::Unknown && c.call.is_none() => {
                        needs.push(c.pred.clone());
                        continue;
                    }
                    Why::Undecided if !when.contains(&c.pred) => split = split.or(Some(c.pred.clone())),
                    _ if matches!(span, Span::Near | Span::Line | Span::Unknown) => mine.push(c.clone()),
                    _ => open = open.or(Some(c.pred.clone())),
                }
            }
            if (split.is_some() || open.is_some() || again) && !known {
                todo.push((e, when, true));
                continue;
            }
            if let Some(c) = open {
                return Ok(Err(format!("It could not be shown that {} for every {x} of the range", c.text(80).0)));
            }
            if let Some(c) = split {
                let not = opposite(&c);
                // A single number is put in, so that everything about it can be decided.
                let at = not.args_if(sym::EQUAL).filter(|a| a[0] == *x && a[1].is_number()).map(|a| a[1].clone());
                let with = |c: &Expr| when.iter().cloned().chain([c.clone()]).collect::<Vec<_>>();
                todo.push((e.clone(), with(&c), true));
                todo.push((at.map_or(e.clone(), |a| e.subst_raw(x, &a)), with(&not), true));
                continue;
            }
            let st = self.st_mut();
            st.used.join(&p.unconditional());
            for c in &mine {
                let p = Prov::cond(c.pred.clone(), c.why);
                st.used.join(&if let Some(f) = &c.call { p.open(f) } else { p });
            }
            out.push(Case { value: v, when, needs });
        }
        Ok(Ok(out))
    }
    /// Does `pred` fail at isolated values of `x` only, so that an integral does not see them? Then it says what else has to
    /// hold for that, about the other names. It is certain for a formula in which `x` stands once, and for one made of
    /// functions without steps and branches, which is zero everywhere or at isolated points.
    fn scattered(&mut self, pred: &Expr, x: &Expr) -> R<Option<Option<Expr>>> {
        const SMOOTH: &[&str] = &["Plus", "Times", "Exp", "Sin", "Cos", "Tan", "Cot", "Sec", "Csc", "Sinh", "Cosh", "Tanh", "Coth", "Sech", "Csch"];
        const ONTO: &[&str] = &["Power", "Log", "Abs", "ArcSin", "ArcCos", "ArcTan", "ArcSinh", "ArcCosh", "ArcTanh", "Erf"];
        let whole = pred.args_if(sym::NOT).and_then(|a| a[0].args_if(sym::ELEMENT)).filter(|a| a[1].is(sym::INTEGERS));
        let g = match (pred.args_if(sym::UNEQUAL), whole) {
            (Some([a, b]), _) => Expr::fn2(sym::PLUS, a.clone(), Expr::fn2(sym::TIMES, (-1).into(), b.clone())),
            (_, Some(a)) => a[0].clone(),
            _ => return Ok(None),
        };
        let g = self.value(&g)?;
        let alone = g.variables().iter().all(|v| v == x);
        let (mut smooth, mut onto, mut poly, mut times) = (true, true, true, 0);
        self.spend(g.size())?;
        g.visit(&mut |t| {
            times += (t == x) as u32;
            if t.is_atom() || !t.contains(x) {
                return true;
            }
            let h = t.head_name().unwrap_or("");
            let even = h == "Power" && if t.args()[1].contains(x) { t.args()[0].is(sym::E) || t.args()[0].as_rat().is_some_and(|b| !b.is_neg() && !b.is_zero()) } else { t.args()[1].as_i64().is_some() };
            poly &= matches!(h, "Plus" | "Times") || h == "Power" && t.args()[1].as_i64().is_some_and(|n| n > 0);
            smooth &= even || SMOOTH.contains(&h);
            onto &= SMOOTH.contains(&h) || ONTO.contains(&h);
            true
        });
        if times == 0 {
            return Ok(None);
        }
        let zero = || Expr::from(0);
        if !smooth && !(alone && onto && times == 1) {
            return Ok(None);
        }
        if alone {
            // One value that is not zero, or two that differ, show that it is not the same everywhere.
            let at = [Expr::frac(1, 3), Expr::frac(7, 5), Expr::frac(-9, 4)].map(|v| g.subst_raw(x, &v));
            let apart = |cx: &mut Self, a: &Expr, b: Expr| cx.decide(&Expr::fn2(sym::UNEQUAL, a.clone(), b)) == Some(true);
            let seen = if whole.is_some() { apart(self, &at[0], at[1].clone()) || apart(self, &at[0], at[2].clone()) } else { at.iter().any(|a| apart(self, a, zero())) };
            return Ok(seen.then_some(None));
        }
        if !poly {
            return Ok(None);
        }
        // A 0 at the end of the list does no harm here, so what the list says about its length is not needed.
        let (c, p) = self.apart(&Expr::call("CoefficientList", vec![g, x.clone()]), &[])?;
        self.st_mut().used.join(&p.unconditional());
        let Some(c) = c.args_if(sym::LIST).filter(|v| v.iter().all(|c| !c.contains(x))) else { return Ok(None) };
        let c = &c[whole.is_some() as usize..];
        if c.iter().any(|c| c.is_number() && !c.is_int(0)) {
            return Ok(Some(None));
        }
        let c: Vec<Expr> = c.iter().filter(|c| !c.is_int(0)).map(|c| Expr::fn2(sym::UNEQUAL, c.clone(), zero())).collect();
        Ok((!c.is_empty()).then(|| Some(if c.len() == 1 { c[0].clone() } else { Expr::of(sym::OR, c) })))
    }
    /// The value of `e`, in which `xs` are about to become the arguments of a function: what the value needs of them is
    /// written into it, and looked at when the function is used.
    pub fn as_body(&mut self, e: &Expr, xs: &[Expr]) -> R<Expr> {
        let (v, p) = self.apart(e, &[])?;
        let whole = p.whole();
        let (mine, rest): (Vec<&Cond>, Vec<&Cond>) = whole.conds().iter().partition(|c| xs.iter().any(|x| c.pred.contains(x)));
        let st = self.st_mut();
        st.used.join(&p.unconditional());
        rest.into_iter().for_each(|c| st.used.join(&Prov::cond(c.pred.clone(), c.why)));
        let asks = |c: &&Cond| c.why != Why::Number && c.call.as_ref().is_none_or(|f| !v.contains(f));
        let needed: Vec<Expr> = mine.into_iter().filter(asks).map(|c| c.pred.clone()).collect();
        Ok(if needed.is_empty() { v } else { self.under(v, needed) })
    }
    /// `over`, written as one expression.
    pub fn at_once(&mut self, body: &Expr, x: &Expr, given: &[Expr], span: Span) -> R<Result<Expr, String>> {
        let body = self.with_assumed(body, std::slice::from_ref(x))?;
        Ok(match self.over(&body, x, given, span)? {
            Ok(mut cases) if cases.len() == 1 => Ok(cases.remove(0).value),
            Ok(cases) => Ok(self.value(&joined(cases))?),
            Err(why) => Err(format!("{why}. So this has no formula.")),
        })
    }
    /// The value of `e`, and what it needs of the unknowns `xs`: that is for the caller to say about each solution.
    pub fn about(&mut self, e: &Expr, xs: &[Expr]) -> R<(Expr, Vec<Expr>)> {
        let (v, p) = self.apart(e, &[])?;
        let st = self.st_mut();
        st.used.join(&p.unconditional());
        let mut needs = vec![];
        for c in p.whole().conds() {
            if c.why == Why::Rewrite && c.call.is_none() && xs.iter().any(|x| c.pred.contains(x)) {
                needs.push(c.pred.clone());
                continue;
            }
            let p = Prov::cond(c.pred.clone(), c.why);
            st.used.join(&if let Some(f) = &c.call { p.open(f) } else { p });
        }
        Ok((v, needs))
    }
    /// The value of `e` where `given` holds, and what it depends on, kept apart.
    fn apart(&mut self, e: &Expr, given: &[Expr]) -> R<(Expr, Prov)> {
        let k = self.kernel()?;
        let used = std::mem::take(&mut k.cx.used);
        let old = (!given.is_empty()).then(|| k.suppose(k.cx.facts.with(given.iter().cloned())));
        let r = k.nested(e);
        if let Some(o) = old {
            k.suppose(o);
        }
        let p = std::mem::replace(&mut k.cx.used, used);
        Ok((r?, p))
    }
}
/// Cases as one expression.
fn joined(mut cases: Vec<Case>) -> Expr {
    let last = cases.pop().map_or(Expr::null(), |c| c.value);
    while cases.last().is_some_and(|c| c.value == last) {
        cases.pop();
    }
    if cases.is_empty() {
        return last;
    }
    let all = |v: Vec<Expr>| if v.len() == 1 { v[0].clone() } else { Expr::of(sym::AND, v) };
    Expr::fn2(sym::PIECEWISE, Expr::list(cases.into_iter().map(|c| Expr::list(vec![c.value, all(c.when)])).collect()), last)
}
