//! Functions that look for patterns in an expression and replace what they find.
//!
//! They compare what is written, as definitions do: a name does not match a number, and because it may get that value later,
//! the result says that it was taken for another. A test that is neither true nor false counts as failed, and the result
//! says that too.
//!
//! Every function here is a loop with a stack of its own, which stops with `Out::Then` where a test has to be evaluated. So
//! neither the depth of an expression nor what the tests do takes room on the native stack.
use super::R;
use crate::data::seq::pack;
use crate::language::defs::Rule;
use crate::language::eval::{Kernel, Set};
use crate::language::fit::{Fit, Now};
use crate::language::pat::Prog;
use crate::language::view;
use crate::prov::{guard, Prov, Val};
use crate::registry::{Out, Resume};
use crate::{Cx, Kind, Step};
use quod_expr::{sym, Expr, Sym};
use quod_num::work;
use std::collections::HashMap;
use std::sync::Arc;

/// Levels `from` to `to`; a negative number means "parts of depth n".
#[derive(Clone, Copy)]
struct Levels {
    from: i64,
    to: i64,
    heads: bool,
}
impl Levels {
    fn has(&self, level: i64, e: &Expr) -> bool {
        // An atom has depth 1.
        let depth = || view::depth(e);
        (if self.from >= 0 { level >= self.from } else { depth() <= -self.from }) && (if self.to >= 0 { level <= self.to } else { depth() >= -self.to })
    }
    /// Can a part on a deeper level than this one belong to it?
    fn below(&self, level: i64) -> bool {
        self.to < 0 || level < self.to
    }
}
fn levels(cx: &Cx, spec: Option<&Expr>, or: (i64, i64), heads: bool) -> Result<Levels, crate::Stop> {
    let num = |e: &Expr| e.as_i64().or_else(|| e.is(sym::INFINITY).then_some(i64::MAX));
    let r = match spec {
        None => Some(or),
        Some(s) if s.is(sym::ALL) => Some((0, i64::MAX)),
        Some(s) => match (s.is_list(), s.len()) {
            (true, 1) => num(&s.at(0).unwrap()).map(|n| (n, n)),
            (true, 2) => num(&s.at(0).unwrap()).zip(num(&s.at(1).unwrap())),
            (true, _) => None,
            _ => num(s).map(|n| (1, n)),
        },
    };
    match r {
        Some((from, to)) => Ok(Levels { from, to, heads }),
        None => cx.refuse(Kind::Input, format!("{} does not say which levels are meant. Use 2 for levels 1 and 2, {{2}} for level 2 alone, or Infinity", spec.unwrap().text(60).0)),
    }
}
/// `Heads -> True` at the end of the arguments, and the arguments without it.
fn heads(a: &[Expr], or: bool) -> (&[Expr], bool) {
    match a.split_last() {
        Some((o, rest)) => match o.args_if(sym::RULE) {
            Some([l, r]) if l.is_sym("Heads") && (r.is(sym::TRUE) || r.is(sym::FALSE)) => (rest, r.is(sym::TRUE)),
            _ => (a, or),
        },
        None => (a, or),
    }
}
fn most(cx: &Cx, n: Option<&Expr>) -> Result<usize, crate::Stop> {
    match n {
        None => Ok(usize::MAX),
        Some(n) if n.is(sym::INFINITY) => Ok(usize::MAX),
        Some(n) => match n.as_i64().and_then(|n| usize::try_from(n).ok()) {
            Some(n) => Ok(n),
            None => cx.refuse(Kind::Input, format!("{} is not a number of results", n.text(60).0)),
        },
    }
}
fn is_rule(e: &Expr) -> bool {
    matches!(e.head_sym(), Some(sym::RULE | sym::RULE_DELAYED)) && e.len() == 2
}
/// Part `k` of what `view::grouped` made, counted from 1, or the head for 0.
fn child(e: &Expr, k: usize) -> Expr {
    if k == 0 { e.head().clone() } else { e.at(k - 1).unwrap() }
}
/// The same where the parts of an association are its values, as they are for functions that take levels.
fn valued(e: &Expr, k: usize) -> Expr {
    k.checked_sub(1).and_then(|k| Some(e.as_assoc()?.nth(k)?.1.clone())).unwrap_or_else(|| child(e, k))
}
/// The value of a test: neither true nor false counts as false, on that condition.
fn yes(cx: &mut Cx, v: &Expr) -> bool {
    let p = Kernel::undecided(v, true);
    if !p.is_none() {
        cx.st_mut().used.join(&p);
    }
    v.is(sym::TRUE)
}

// ---------- looking for parts ----------
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Want {
    Match,
    Cases,
    Count,
    Position,
    Free,
    Member,
    FirstCase,
    FirstPosition,
}
/// A part, the same with its children as a program sees them, and the number of the child that comes next.
struct Place {
    e: Expr,
    parts: Expr,
    at: usize,
}
impl Place {
    fn new(e: Expr, at: usize) -> Place {
        Place { parts: view::grouped(&e), e, at }
    }
}
struct Scan {
    want: Want,
    prog: Arc<Prog>,
    /// `Cases[e, p -> r]`
    rule: Option<Arc<Rule>>,
    lev: Levels,
    /// The parts being looked into, the innermost last.
    stack: Vec<Place>,
    fit: Fit,
    found: Vec<Expr>,
    count: usize,
    most: usize,
    /// What to give if nothing is found.
    or: Expr,
    /// The value that is awaited is not a test but the right side of a rule.
    late: bool,
    /// Where names do not matter for what was found: see `Kernel::compared`.
    names: Prov,
}
impl Resume for Scan {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let now = if std::mem::take(&mut self.late) {
            if !v.is(sym::FAIL) {
                self.found.push(v);
                Now::Yes
            } else {
                self.fit.more(cx.kernel()?.serials())?
            }
        } else {
            let ok = yes(cx, &v);
            self.fit.answer(ok, cx.kernel()?.serials())?
        };
        self.run(cx, Some(now))
    }
}
impl Scan {
    /// `now`: what became of the part that was being tested when the loop stopped.
    fn run(mut self: Box<Self>, cx: &mut Cx, mut now: Option<Now>) -> R {
        loop {
            cx.spend(8)?;
            if let Some(n) = now.take() {
                if !matches!(n, Now::Ask(_)) {
                    let yes = matches!(n, Now::Yes);
                    // Something that is there is there, whatever the names in other places stand for.
                    if yes && matches!(self.want, Want::Free | Want::Member) {
                        self.names = Prov::NONE;
                    }
                    self.names.join(&cx.kernel()?.compared(&self.fit.m, &self.prog, &self.stack.last().unwrap().e, false, yes)?);
                }
                match n {
                    Now::Ask(t) => return Ok(Out::Then(t, self)),
                    Now::No => {}
                    Now::Yes => {
                        if let Some(r) = self.rule.as_ref().filter(|r| r.late && self.found.len() == self.count) {
                            let v = self.fit.result(r, view::head(&self.stack.last().unwrap().e), cx.kernel()?.serials())?;
                            self.late = true;
                            return Ok(Out::Then(Expr::fn1(sym::LATE, v), self));
                        }
                        if let Some(end) = self.hit(cx)? {
                            cx.owes(&self.names);
                            return Ok(end);
                        }
                    }
                }
                // The part on top is done.
                self.stack.pop();
                if self.stack.is_empty() {
                    cx.owes(&self.names);
                    return Ok(self.end());
                }
            }
            let level = self.stack.len() as i64 - 1;
            let Place { e, parts, at } = self.stack.last_mut().unwrap();
            if !view::is_atom(e) && self.lev.below(level) && *at <= parts.len() {
                // Children first, so what lies deeper is found before what it lies in.
                // `FreeQ` looks at the keys as well: what depends on a name is not free of it.
                let c = if self.want == Want::Free { child(parts, *at) } else { valued(parts, *at) };
                *at += 1;
                // Do not go where nothing can be found.
                if !view::is_atom(&c) || self.lev.has(level + 1, &c) {
                    let first = !self.lev.heads || self.want != Want::Free && c.as_assoc().is_some();
                    self.stack.push(Place::new(c, first as usize));
                }
                continue;
            }
            let e = e.clone();
            now = Some(if self.lev.has(level, &e) { self.fit.start(&self.prog, &e, false, cx.kernel()?.serials())? } else { Now::No });
        }
    }
    /// A part matches.
    fn hit(&mut self, cx: &mut Cx) -> Result<Option<Out>, crate::Stop> {
        let e = &self.stack.last().unwrap().e;
        self.count += 1;
        match self.want {
            Want::Match | Want::Member => return Ok(Some(Out::Done(Expr::bool(true)))),
            Want::Free => return Ok(Some(Out::Done(Expr::bool(false)))),
            Want::Count => {}
            Want::Cases | Want::FirstCase => match &self.rule {
                None => self.found.push(e.clone()),
                Some(r) if self.found.len() < self.count => {
                    let v = self.fit.result(r, view::head(e), cx.kernel()?.serials())?;
                    self.found.push(v);
                }
                // It is there already: it had to be evaluated.
                Some(_) => {}
            },
            Want::Position | Want::FirstPosition => {
                cx.spend(self.stack.len() as u64)?;
                let n = self.stack.len();
                let place = |p: &Place| p.e.as_assoc().and_then(|a| a.nth(p.at - 2)).map_or_else(|| Expr::from(p.at as i64 - 1), |p| Expr::fn1(sym::KEY, p.0.clone()));
                self.found.push(pack(self.stack[..n - 1].iter().map(place).collect()));
            }
        }
        if self.count < self.most {
            return Ok(None);
        }
        let v = std::mem::take(&mut self.found);
        Ok(Some(match self.want {
            Want::FirstCase | Want::FirstPosition => Out::Eval(v.into_iter().next().unwrap()),
            _ => Out::Eval(Expr::list(v)),
        }))
    }
    fn end(self) -> Out {
        match self.want {
            Want::Match | Want::Member => Out::Done(Expr::bool(false)),
            Want::Free => Out::Done(Expr::bool(true)),
            Want::Count => Out::Done(Expr::from(self.count as i64)),
            Want::Cases | Want::Position => Out::Eval(Expr::list(self.found)),
            Want::FirstCase | Want::FirstPosition => Out::Eval(self.or),
        }
    }
}
/// `F[e, pattern, levels, n]`; the default of `FirstCase` and `FirstPosition` stands before the levels.
pub(super) fn scan(cx: &mut Cx, a: &[Expr], want: Want) -> R {
    if a.len() == 1 {
        return Ok(Out::Same);
    }
    let (a, heads) = heads(a, matches!(want, Want::Position | Want::Free | Want::FirstPosition));
    let [e, p, rest @ ..] = a else { return cx.refuse(Kind::Input, "A pattern to look for is missing") };
    if cx.is_open(e) && !matches!(want, Want::Match | Want::Free) {
        return Ok(Out::Same);
    }
    let first = matches!(want, Want::FirstCase | Want::FirstPosition);
    let (or, rest) = if first && !rest.is_empty() { (rest[0].clone(), &rest[1..]) } else { (Expr::call("Missing", vec![Expr::str("NotFound")]), rest) };
    let most = match want {
        Want::Cases | Want::Position => most(cx, rest.get(1))?,
        Want::Count => usize::MAX,
        _ => 1,
    };
    let lev = match want {
        Want::Match => Levels { from: 0, to: 0, heads: false },
        Want::Free => levels(cx, rest.first(), (0, i64::MAX), heads)?,
        Want::Position | Want::FirstPosition => levels(cx, rest.first(), (0, i64::MAX), heads)?,
        _ => levels(cx, rest.first(), (1, 1), heads)?,
    };
    if most == 0 {
        return Ok(Out::Done(Expr::list(vec![])));
    }
    let rule = if matches!(want, Want::Cases | Want::FirstCase) && is_rule(p) { Some(cx.kernel()?.rule_set(p)?.rules[0].clone()) } else { None };
    let prog = match &rule {
        Some(r) => r.prog.clone(),
        None => cx.kernel()?.pattern(p)?,
    };
    let s = Scan { want, prog, rule, lev, stack: vec![Place::new(e.clone(), (!heads || want != Want::Free && e.as_assoc().is_some()) as usize)], fit: Fit::default(), found: vec![], count: 0, most, or, late: false, names: Prov::NONE };
    Box::new(s).run(cx, None)
}

// ---------- replacing ----------
/// A part whose children are being rebuilt.
struct Open {
    e: Expr,
    /// The same with its children as a program sees them.
    parts: Expr,
    done: Vec<Expr>,
    /// Number of the child that comes next; 0 is the head.
    at: usize,
    /// Some child is another one now, or gone.
    changed: bool,
}
struct Rewrite {
    set: Arc<Set>,
    /// `None`: every part, the outer ones first, and what was replaced is not looked into. With levels the inner ones come
    /// first, and the outer ones are looked at with what has become of them.
    lev: Option<Levels>,
    /// `DeleteCases`
    delete: bool,
    most: usize,
    stack: Vec<Open>,
    fit: Fit,
    /// The part being tried, the number of the next rule, and whether the awaited value is a right side.
    e: Expr,
    k: usize,
    late: bool,
    /// Large parts that occur again and again are rewritten once.
    seen: HashMap<Expr, Expr>,
    /// What the expression depended on.
    under: Prov,
    /// Names, and calls of unknown functions, that were replaced: conditions about them speak of the new value now.
    made: Vec<(Expr, Expr)>,
}
enum Todo {
    Enter(Expr),
    Try,
    Matched(Now),
    /// `None`: gone.
    Leave(Option<Expr>),
}
impl Resume for Rewrite {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let todo = if std::mem::take(&mut self.late) {
            if v.is(sym::FAIL) { Todo::Matched(self.fit.more(cx.kernel()?.serials())?) } else { Todo::Leave(Some(v)) }
        } else {
            let ok = yes(cx, &v);
            Todo::Matched(self.fit.answer(ok, cx.kernel()?.serials())?)
        };
        self.run(cx, todo)
    }
}
impl Rewrite {
    fn run(mut self: Box<Self>, cx: &mut Cx, mut todo: Todo) -> R {
        loop {
            cx.spend(8)?;
            todo = match todo {
                Todo::Enter(e) => {
                    let level = self.stack.len() as i64;
                    match &self.lev {
                        None => {
                            if let Some(v) = self.seen.get(&e).filter(|_| e.size() > 64) {
                                Todo::Leave(Some(v.clone()))
                            } else {
                                (self.e, self.k) = (e, 0);
                                Todo::Try
                            }
                        }
                        Some(l) if !view::is_atom(&e) && l.below(level) => self.open(e),
                        Some(l) if l.has(level, &e) => {
                            (self.e, self.k) = (e, 0);
                            Todo::Try
                        }
                        Some(_) => Todo::Leave(Some(e)),
                    }
                }
                Todo::Try => match self.set.next(&self.e, self.k).filter(|_| self.most > 0) {
                    Some(k) => {
                        self.k = k + 1;
                        let part = !self.delete;
                        let r = &self.set.rules[k];
                        Todo::Matched(self.fit.start(&r.prog, &self.e, part, cx.kernel()?.serials())?)
                    }
                    None if self.lev.is_none() && !view::is_atom(&self.e) => {
                        let e = std::mem::take(&mut self.e);
                        self.open(e)
                    }
                    None => Todo::Leave(Some(std::mem::take(&mut self.e))),
                },
                Todo::Matched(Now::Ask(t)) => return Ok(Out::Then(t, self)),
                Todo::Matched(Now::No) => {
                    let p = cx.kernel()?.compared(&self.fit.m, &self.set.rules[self.k - 1].prog, &self.e, !self.delete, false)?;
                    cx.owes(&p);
                    Todo::Try
                }
                Todo::Matched(Now::Yes) => {
                    self.most -= 1;
                    let p = cx.kernel()?.compared(&self.fit.m, &self.set.rules[self.k - 1].prog, &self.e, !self.delete, true)?;
                    cx.owes(&p);
                    if self.delete {
                        Todo::Leave(None)
                    } else {
                        let r = self.set.rules[self.k - 1].clone();
                        let v = self.fit.result(&r, view::head(&self.e), cx.kernel()?.serials())?;
                        if r.late {
                            self.late = true;
                            return Ok(Out::Then(Expr::fn1(sym::LATE, v), self));
                        }
                        if cx.explains() {
                            cx.step(Step::new("replacement", self.e.clone(), v.clone()).with(Expr::fn2(sym::RULE_DELAYED, r.shown.0.clone(), r.shown.1.clone())));
                        }
                        if !self.under.is_none() && names_something(cx, &self.e) {
                            self.made.push((self.e.clone(), v.clone()));
                        }
                        Todo::Leave(Some(v))
                    }
                }
                Todo::Leave(v) => {
                    let Some(o) = self.stack.last_mut() else {
                        let v = v.unwrap_or_else(|| Expr::of(sym::SEQUENCE, vec![]));
                        return Ok(Out::Eval(guard(v, rewritten(&self.under, &self.made))));
                    };
                    let key = if self.lev.is_some() { o.e.as_assoc().and_then(|a| a.nth(o.at.checked_sub(2)?)).map(|p| p.0.clone()) } else { None };
                    match v {
                        Some(v) => {
                            let old = if key.is_some() { valued(&o.parts, o.at - 1) } else { child(&o.parts, o.at - 1) };
                            o.changed = o.changed || !same(&old, &v);
                            o.done.push(key.map_or(v.clone(), |k| Expr::fn2(sym::RULE, k, v)));
                        }
                        None => o.changed = true,
                    }
                    self.next()
                }
            };
        }
    }
    fn open(&mut self, e: Expr) -> Todo {
        // Heads count as parts for `ReplaceAll`, and otherwise only if somebody asks for them.
        let with = self.lev.is_none_or(|l| l.heads && e.as_assoc().is_none());
        work::spend(e.len() as u64);
        let (done, at) = if with { (vec![], 0) } else { (vec![e.head().clone()], 1) };
        self.stack.push(Open { parts: view::grouped(&e), e, done, at, changed: false });
        self.next()
    }
    /// The next child of the part on top, or the part itself if there is none.
    fn next(&mut self) -> Todo {
        let o = self.stack.last_mut().unwrap();
        if o.at > o.parts.len() {
            return self.close();
        }
        o.at += 1;
        Todo::Enter(if self.lev.is_some() { valued(&o.parts, o.at - 1) } else { child(&o.parts, o.at - 1) })
    }
    fn close(&mut self) -> Todo {
        let o = self.stack.pop().unwrap();
        let v = if o.changed {
            let mut d = o.done;
            let h = d.remove(0);
            Expr::apply(h, d)
        } else {
            o.e.clone()
        };
        match self.lev {
            None => {
                if o.e.size() > 64 && !self.set.impure {
                    self.seen.insert(o.e, v.clone());
                }
                Todo::Leave(Some(v))
            }
            Some(l) if l.has(self.stack.len() as i64, &o.e) => {
                (self.e, self.k) = (v, 0);
                Todo::Try
            }
            Some(_) => Todo::Leave(Some(v)),
        }
    }
}
fn same(a: &Expr, b: &Expr) -> bool {
    a.ptr_eq(b) || a.is_atom() && a == b
}
/// A name that may get a value, or a call of a function that is not built in.
fn names_something(cx: &Cx, e: &Expr) -> bool {
    let free = |s: Sym| !cx.is_built_in(s);
    match e.as_sym() {
        Some(s) => free(s),
        None => !view::is_atom(e) && e.head().as_sym().is_some_and(free),
    }
}
/// The conditions, with what was replaced in the value replaced in them too.
fn rewritten(p: &Prov, made: &[(Expr, Expr)]) -> Prov {
    if p.is_none() || made.is_empty() {
        return p.clone();
    }
    let go = |e: &Expr| {
        let known = |e: &Expr| {
            work::spend(made.len() as u64);
            made.iter().find(|m| m.0 == *e).map(|m| m.1.clone())
        };
        e.rebuild_with(&known, &mut |e| e)
    };
    p.conds().iter().fold(p.unconditional(), |q, c| q.and(&Prov::cond(go(&c.pred), c.why)))
}
/// A rule or a list of rules. `None`: it may still become one.
fn rules<'a>(cx: &Cx, r: &'a Expr) -> Result<Option<&'a [Expr]>, crate::Stop> {
    let v = r.args_if(sym::LIST).unwrap_or(std::slice::from_ref(r));
    if v.iter().any(|r| cx.is_open(r)) {
        return Ok(None);
    }
    match v.iter().find(|r| !is_rule(r)) {
        Some(r) => cx.refuse(Kind::Input, format!("{} is not a rule such as x -> 2", r.text(60).0)),
        None => Ok(Some(v)),
    }
}
/// `F[e, {{r1, ...}, {r2, ...}}]` is one result for each of the lists of rules.
fn several(r: &Expr, f: &dyn Fn(&Expr) -> Expr) -> Option<Expr> {
    let v = r.args_if(sym::LIST)?;
    (!v.is_empty() && v.iter().all(|x| x.is_list())).then(|| Expr::list(v.iter().map(f).collect()))
}
/// `e /. rules`. Conditions are rewritten together with the value they belong to, element by element.
pub(super) fn replace_all(cx: &mut Cx, a: &[Val]) -> R {
    if a.len() == 1 {
        return Ok(Out::Same);
    }
    let (e, r, rp) = (a[0].expr(), a[1].expr(), a[1].prov().whole());
    let again = |r: &Expr| Expr::fn2(sym::REPLACE_ALL, guard(e.clone(), a[0].prov().clone()), guard(r.clone(), rp.clone()));
    if let Some(v) = several(r, &again) {
        return Ok(Out::Eval(guard(v, rp)));
    }
    let Some(list) = rules(cx, r)? else { return Ok(Out::Same) };
    cx.spend(list.len() as u64)?;
    let set = cx.kernel()?.rule_set(r)?;
    if set.plain(e) {
        if cx.explains() {
            // All of them happen at once, so this is one line.
            let to = e.rebuild_with(&|e| set.lits.get(e).map(|k| set.rules[*k].shown.1.clone()), &mut |e| e);
            if to != *e {
                cx.step(Step::new("replacement", e.clone(), to).with(r.clone()));
            }
        }
        return Ok(Out::Eval(literal(cx, &a[0], &set, &rp)));
    }
    let p = a[0].prov();
    if p.has_parts() && e.is_list() && !set.takes_lists() {
        // Every element for itself, with what it depends on.
        cx.spend(8 * e.len() as u64)?;
        let v = (0..e.len()).map(|k| Expr::fn2(sym::REPLACE_ALL, guard(e.at(k).unwrap(), p.part(k)), r.clone())).collect();
        return Ok(Out::Eval(guard(Expr::list(v), p.level().and(&rp))));
    }
    let mut under = p.whole();
    cx.st_mut().used.join(&rp);
    if set.impure {
        // The tests run because of what the expression is.
        cx.st_mut().used.join(&under.firm());
        under = Prov::NONE;
    }
    rewrite(cx, e, set, None, under)
}
fn rewrite(cx: &mut Cx, e: &Expr, set: Arc<Set>, lev: Option<Levels>, under: Prov) -> R {
    let w = Rewrite { set, lev, delete: false, most: usize::MAX, stack: vec![], fit: Fit::default(), e: Expr::null(), k: 0, late: false, seen: HashMap::new(), under, made: vec![] };
    Box::new(w).run(cx, Todo::Enter(e.clone()))
}
/// Rules without patterns.
fn literal(cx: &Cx, a: &Val, set: &Set, rp: &Prov) -> Expr {
    let value = |k: usize| set.rules[k].shown.1.clone();
    let go = |e: &Expr, names: bool| {
        let known = |e: &Expr| {
            work::spend(1);
            // A condition says which values the names in it may have. Replacing a name, or `f[1]` for an unknown `f`, says
            // more about them, and the condition is read again. Replacing 0 by 3 changes the value and says nothing about
            // names.
            set.lits.get(e).filter(|_| !names || names_something(cx, e)).map(|k| value(*k))
        };
        e.rebuild_with(&known, &mut |e| e)
    };
    fn deep(e: &Expr, p: &Prov, set: &Set, go: &dyn Fn(&Expr, bool) -> Expr, rp: &Prov) -> Expr {
        if p.has_parts() && e.is_list() && !set.lits.contains_key(e) && !set.lits.contains_key(&Expr::symbol(sym::LIST)) {
            let v = (0..e.len()).map(|k| deep(&e.at(k).unwrap(), &p.part(k), set, go, rp)).collect();
            return guard(Expr::list(v), p.level());
        }
        let w = p.whole();
        let q = w.conds().iter().fold(w.unconditional(), |q, c| {
            let p = Prov::cond(go(&c.pred, true), c.why);
            // To replace a call is to look at it.
            let call = c.call.as_ref().filter(|f| !set.lits.keys().any(|l| l.any(&mut |t| t == *f)));
            q.and(&call.map_or(p.clone(), |f| p.open(&go(f, false))))
        });
        guard(go(e, false), q.and(rp))
    }
    deep(a.expr(), a.prov(), set, &go, rp)
}
/// `Replace[e, rules, levels]`
pub(super) fn replace(cx: &mut Cx, a: &[Expr]) -> R {
    if a.len() == 1 {
        return Ok(Out::Same);
    }
    let (a, heads) = heads(a, false);
    let [e, r, rest @ ..] = a else { return cx.refuse(Kind::Input, "Rules are missing") };
    let again = |r: &Expr| Expr::of(sym::REPLACE, [e, r].into_iter().chain(rest).cloned().collect());
    if let Some(v) = several(r, &again) {
        return Ok(Out::Eval(v));
    }
    if rules(cx, r)?.is_none() {
        return Ok(Out::Same);
    }
    let lev = levels(cx, rest.first(), (0, 0), heads)?;
    let set = cx.kernel()?.rule_set(r)?;
    rewrite(cx, e, set, Some(lev), Prov::NONE)
}
/// `DeleteCases[e, pattern, levels, n]`
pub(super) fn delete_cases(cx: &mut Cx, a: &[Expr]) -> R {
    if a.len() == 1 {
        return Ok(Out::Same);
    }
    let (a, heads) = heads(a, false);
    let [e, p, rest @ ..] = a else { return cx.refuse(Kind::Input, "A pattern to look for is missing") };
    if cx.is_open(e) {
        return Ok(Out::Same);
    }
    let (lev, most) = (levels(cx, rest.first(), (1, 1), heads)?, most(cx, rest.get(1))?);
    let set = cx.kernel()?.rule_set(&Expr::fn2(sym::RULE_DELAYED, p.clone(), Expr::null()))?;
    let w = Rewrite { set, lev: Some(lev), delete: true, most, stack: vec![], fit: Fit::default(), e: Expr::null(), k: 0, late: false, seen: HashMap::new(), under: Prov::NONE, made: vec![] };
    Box::new(w).run(cx, Todo::Enter(e.clone()))
}
/// `e //. rules`: again and again, until nothing changes.
struct Repeat {
    rules: Expr,
    last: Expr,
    n: u32,
    most: Option<u32>,
}
impl Resume for Repeat {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        if v == self.last {
            return Ok(Out::Done(v));
        }
        if let Some(a) = v.args_if(sym::SEQUENCE) {
            // They would come apart in a call.
            cx.spend(a.len() as u64)?;
            return Ok(Out::Eval(Expr::of(sym::SEQUENCE, a.iter().map(|x| {
                let mut v = vec![x.clone(), self.rules.clone()];
                v.extend(self.most.map(|m| Expr::fn2(sym::RULE, Expr::sym("MaxIterations"), Expr::from(m.saturating_sub(self.n + 1) as i64))));
                Expr::of(sym::REPLACE_REPEATED, v)
            }).collect())));
        }
        self.n += 1;
        if self.most.is_some_and(|m| self.n >= m) {
            cx.note(format!("The rules were used {} times, and there may be something left that they fit", self.n));
            return Ok(Out::Done(v));
        }
        if self.n >= 65536 {
            return cx.refuse(Kind::Budget, "These rules were used 65536 times, and there is still something left that they fit. Do they ever come to an end?");
        }
        self.last = v;
        Ok(Out::Then(Expr::fn2(sym::REPLACE_ALL, self.last.clone(), self.rules.clone()), self))
    }
}
pub(super) fn replace_repeated(cx: &mut Cx, a: &[Expr]) -> R {
    let (e, r) = match a { [e, r, ..] => (e, r), _ => return Ok(Out::Same) };
    let most = match a.get(2).map(|o| o.args_if(sym::RULE)) {
        None => None,
        Some(Some([k, n])) if k.is_sym("MaxIterations") => match n.as_i64() {
            Some(n) if n >= 0 => Some(n as u32),
            None if n.is(sym::INFINITY) => None,
            _ => return cx.refuse(Kind::Input, "MaxIterations needs a number of rounds: 0, 1, 2, ... or Infinity"),
        },
        _ => return cx.refuse(Kind::Unsupported, "ReplaceRepeated knows the option MaxIterations"),
    };
    if most == Some(0) {
        return Ok(Out::Done(e.clone()));
    }
    if let Some(v) = several(r, &|r| Expr::of(sym::REPLACE_REPEATED, [&[e.clone(), r.clone()], &a[2..]].concat())) {
        return Ok(Out::Eval(v));
    }
    if rules(cx, r)?.is_none() {
        return Ok(Out::Same);
    }
    Ok(Out::Then(Expr::fn2(sym::REPLACE_ALL, e.clone(), r.clone()), Box::new(Repeat { rules: r.clone(), last: e.clone(), n: 0, most })))
}
/// `ReplaceList[e, rules, n]`: the result of every way in which a rule fits the whole expression.
struct Every {
    set: Arc<Set>,
    e: Expr,
    k: usize,
    fit: Fit,
    out: Vec<Expr>,
    most: usize,
    late: bool,
}
impl Resume for Every {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let now = if std::mem::take(&mut self.late) {
            if !v.is(sym::FAIL) {
                self.out.push(v);
            }
            self.fit.more(cx.kernel()?.serials())?
        } else {
            let ok = yes(cx, &v);
            self.fit.answer(ok, cx.kernel()?.serials())?
        };
        self.run(cx, Some(now))
    }
}
impl Every {
    fn run(mut self: Box<Self>, cx: &mut Cx, mut now: Option<Now>) -> R {
        loop {
            cx.spend(8)?;
            if self.out.len() >= self.most {
                break;
            }
            now = match now {
                Some(Now::Ask(t)) => return Ok(Out::Then(t, self)),
                Some(Now::Yes) => {
                    let p = cx.kernel()?.compared(&self.fit.m, &self.set.rules[self.k - 1].prog, &self.e, false, true)?;
                    cx.owes(&p);
                    let v = self.fit.result(&self.set.rules[self.k - 1], view::head(&self.e), cx.kernel()?.serials())?;
                    if self.set.rules[self.k - 1].late {
                        self.late = true;
                        return Ok(Out::Then(Expr::fn1(sym::LATE, v), self));
                    }
                    self.out.push(v);
                    Some(self.fit.more(cx.kernel()?.serials())?)
                }
                Some(Now::No) => {
                    let p = cx.kernel()?.compared(&self.fit.m, &self.set.rules[self.k - 1].prog, &self.e, false, false)?;
                    cx.owes(&p);
                    None
                }
                None => match self.set.next(&self.e, self.k) {
                    Some(k) => {
                        self.k = k + 1;
                        Some(self.fit.start(&self.set.rules[k].prog, &self.e, false, cx.kernel()?.serials())?)
                    }
                    None => break,
                },
            };
        }
        Ok(Out::Eval(Expr::list(self.out)))
    }
}
pub(super) fn replace_list(cx: &mut Cx, a: &[Expr]) -> R {
    let [e, r, rest @ ..] = a else { return Ok(Out::Same) };
    if let Some(v) = several(r, &|r| Expr::call("ReplaceList", [e, r].into_iter().chain(rest).cloned().collect())) {
        return Ok(Out::Eval(v));
    }
    if rules(cx, r)?.is_none() {
        return Ok(Out::Same);
    }
    let (most, set) = (most(cx, rest.first())?, cx.kernel()?.rule_set(r)?);
    Box::new(Every { set, e: e.clone(), k: 0, fit: Fit::default(), out: vec![], most, late: false }).run(cx, None)
}
/// `F[pattern][e]` is `F[e, pattern]`.
pub(super) fn turned(_: &mut Cx, f: &Expr, a: &[Expr]) -> R {
    match (f.args(), a) {
        ([p], [e]) => Ok(Out::Eval(Expr::apply(f.head().clone(), vec![e.clone(), p.clone()]))),
        _ => Ok(Out::Same),
    }
}
