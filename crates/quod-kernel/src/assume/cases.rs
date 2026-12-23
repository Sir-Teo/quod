//! Answers by cases.
use super::R;
use crate::arithmetic::poly;
use crate::registry::{Out, Resume};
use crate::{Cx, Kind};
use quod_expr::{sym, Expr, Sym};

fn all(v: &[Expr]) -> Expr {
    if let [c] = v { c.clone() } else if v.is_empty() { Expr::bool(true) } else { Expr::of(sym::AND, v.to_vec()) }
}
fn not(c: &Expr) -> Expr {
    Expr::fn1(sym::NOT, c.clone())
}
/// The tests of a `Piecewise` are being evaluated, one after the other.
struct Tests {
    left: std::vec::IntoIter<Expr>,
    value: Expr,
    /// Cases whose test could not be decided.
    open: Vec<(Expr, Expr)>,
    rest: Expr,
}
/// Value and test of the next case.
fn next(cx: &Cx, mut t: Tests) -> R {
    let Some(c) = t.left.next() else { return Ok(Out::Same) };
    let Some([v, test]) = c.args_if(sym::LIST) else { return cx.refuse(Kind::Input, format!("{} is not a value with a condition, such as {{1, x > 0}}", c.text(60).0)) };
    let test = test.clone();
    t.value = v.clone();
    Ok(Out::Then(test, Box::new(t)))
}
impl Resume for Tests {
    fn resume(mut self: Box<Self>, cx: &mut Cx, test: Expr) -> R {
        let sure = test.is(sym::TRUE);
        if sure && self.open.is_empty() {
            return Ok(Out::Eval(self.value));
        }
        if sure {
            self.rest = std::mem::take(&mut self.value);
        } else if !test.is(sym::FALSE) {
            let v = std::mem::take(&mut self.value);
            self.open.push((v, test));
        }
        if !sure && self.left.len() > 0 {
            return next(cx, *self);
        }
        if self.open.is_empty() {
            return Ok(Out::Eval(self.rest));
        }
        // Each value where its test holds and those before do not.
        let mut before = vec![];
        let mut out: Vec<(Expr, Expr)> = vec![];
        for (v, c) in self.open {
            before.push(c.clone());
            let v = cx.case(&v, &before)?;
            *before.last_mut().unwrap() = not(&c);
            match out.last_mut() {
                // The same value twice in a row is one case.
                Some(o) if o.0 == v => o.1 = Expr::fn2(sym::OR, o.1.clone(), c),
                _ => out.push((v, c)),
            }
        }
        let rest = cx.case(&self.rest, &before)?;
        Ok(Out::Done(write(out, rest)))
    }
}
fn write(v: Vec<(Expr, Expr)>, rest: Expr) -> Expr {
    Expr::fn2(sym::PIECEWISE, Expr::list(v.into_iter().map(|(v, c)| Expr::list(vec![v, c])).collect()), rest)
}
pub(super) fn piecewise(cx: &mut Cx, a: &[Expr]) -> R {
    let rest = a.get(1).cloned().unwrap_or_else(|| Expr::from(0));
    let Some(v) = a[0].args_if(sym::LIST) else {
        return if cx.is_open(&a[0]) { Ok(Out::Same) } else { cx.refuse(Kind::Input, "Piecewise needs a list of values with conditions, such as {{1, x > 0}, {2, x < 0}}") };
    };
    if v.is_empty() {
        return Ok(Out::Eval(rest));
    }
    next(cx, Tests { left: v.to_vec().into_iter(), value: Expr::null(), open: vec![], rest })
}
/// Most cases that are written out.
const MOST: usize = 64;
/// A part of `e` that has cases, as cases: values with conditions, and the value where none of them holds.
fn split(cx: &mut Cx, e: &Expr) -> Option<(Expr, Vec<(Expr, Expr)>, Expr)> {
    let mut todo = vec![e.clone()];
    let real = |cx: &mut Cx, x: &Expr| cx.decide(&Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS))) == Some(true);
    let ge = |x: &Expr, y: Expr| Expr::fn2(sym::GREATER_EQUAL, x.clone(), y);
    let less = |x: &Expr, y: Expr| Expr::fn2(sym::LESS, x.clone(), y);
    while let Some(t) = todo.pop() {
        if !cx.spend(4).is_ok() {
            return None;
        }
        let r = match (t.head_sym(), t.args()) {
            (Some(sym::FUNCTION | sym::HOLD), _) => continue,
            (Some(sym::ABS), [u]) if real(cx, u) => Some((vec![(Expr::fn2(sym::TIMES, (-1).into(), u.clone()), less(u, 0.into()))], u.clone())),
            (Some(sym::SIGN), [u]) if real(cx, u) => Some((vec![((-1).into(), less(u, 0.into())), (1.into(), Expr::fn2(sym::GREATER, u.clone(), 0.into()))], 0.into())),
            (Some(h @ (sym::MAX | sym::MIN)), [x, y, more @ ..]) if real(cx, x) && real(cx, y) => {
                let c = if h == sym::MAX { ge(x, y.clone()) } else { Expr::fn2(sym::LESS_EQUAL, x.clone(), y.clone()) };
                let with = |x: &Expr| if more.is_empty() { x.clone() } else { Expr::of(h, [x].into_iter().chain(more).cloned().collect()) };
                Some((vec![(with(x), c)], with(y)))
            }
            (Some(sym::IF), [c, x, y]) => Some((vec![(x.clone(), c.clone())], y.clone())),
            (Some(sym::PIECEWISE), [v, d]) => Some((v.args().iter().map(|c| (c.args()[0].clone(), c.args()[1].clone())).collect(), d.clone())),
            _ => None,
        };
        if let Some((v, d)) = r {
            return Some((t, v, d));
        }
        todo.extend(t.args().iter().cloned());
    }
    None
}
pub(super) fn expand(cx: &mut Cx, a: &[Expr]) -> R {
    if let [e, p] = a {
        return Ok(Out::Eval(Expr::fn2(sym::ASSUMING, p.clone(), Expr::fn1(Sym::new("PiecewiseExpand"), e.clone()))));
    }
    let v = poly::each(cx, &a[0], &|cx, e| {
        // Values, all that holds there, and of that what has to be said: every case before is written down completely, so that
        // its test is false goes without saying.
        let mut out: Vec<(Expr, Expr)> = vec![];
        let mut todo = vec![(e.clone(), Vec::<Expr>::new(), Vec::<Expr>::new())];
        while let Some((e, given, said)) = todo.pop() {
            if out.len() + todo.len() > MOST {
                return cx.refuse(Kind::Budget, "There are too many cases to write them all down");
            }
            let Some((part, cases, d)) = split(cx, &e) else {
                let c = all(&said);
                match out.last_mut() {
                    Some(o) if o.0 == e => o.1 = Expr::fn2(sym::OR, o.1.clone(), c),
                    _ => out.push((e, c)),
                }
                continue;
            };
            let with = |v: &Expr| e.rebuild_with(&|t| (*t == part).then(|| v.clone()), &mut |e| e);
            let (mut holds, mut new, mut whole) = (given, vec![], false);
            for (v, c) in cases {
                let c = cx.case(&c, &holds)?;
                if c.is(sym::FALSE) {
                    continue;
                }
                whole = c.is(sym::TRUE);
                let (mut g, mut s) = (holds.clone(), said.clone());
                if !whole {
                    g.push(c.clone());
                    s.push(c.clone());
                }
                new.push((cx.case(&with(&v), &g)?, g, s));
                if whole {
                    break;
                }
                holds.push(not(&c));
            }
            if !whole {
                new.push((cx.case(&with(&d), &holds)?, holds, said));
            }
            todo.extend(new.into_iter().rev());
        }
        let last = out.pop().unwrap().0;
        // Cases with the value of the last one at the end say nothing.
        while out.last().is_some_and(|c| c.0 == last) {
            out.pop();
        }
        Ok(if out.is_empty() { last } else { write(out, last) })
    })?;
    Ok(if v == a[0] { Out::Done(v) } else { Out::Eval(v) })
}
