//! Patterns as small programs for a backtracking machine.
//!
//! The matcher holds its own state and never calls the evaluator. When a `Condition` or `PatternTest` must be
//! evaluated it stops with `Ev::Ask` and is resumed with the answer. So matching cannot overflow the stack, cannot
//! change definitions behind the evaluator's back, and conditions may themselves use any amount of matching.
use crate::language::defs::Simple;
use quod_expr::{flag, sym, Expr, Node, Sym};
use quod_num::work;
use std::sync::Arc;

#[derive(Debug)]
enum P {
    Lit(Expr),
    Blank(Option<Expr>),
    /// `__` (min 1) or `___` (min 0)
    Seq(u32, Option<Expr>),
    Bind(u32, u32),
    Cond(u32, Expr),
    Test(u32, Expr),
    Alt(Vec<u32>),
    Except(Arc<Prog>),
    Opt(u32, Option<Expr>),
    /// `p..`
    Rep(u32),
    Call { head: u32, args: Vec<u32>, how: How },
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum How {
    Ordered,
    Orderless { flat: bool },
}
#[derive(Debug)]
pub struct Prog {
    nodes: Vec<P>,
    root: u32,
    pub names: Vec<Sym>,
    /// (min, max) elements each node consumes.
    arity: Vec<(u32, u32)>,
    /// Contains a test that may call user code, so whether it matches can change over time.
    pub impure: bool,
}
const MANY: u32 = u32::MAX;

fn default_of(h: &Expr) -> Option<Expr> {
    match h.as_sym()? {
        sym::PLUS => Some(Expr::from(0)),
        sym::TIMES | sym::POWER => Some(Expr::from(1)),
        _ => None,
    }
}
impl Prog {
    /// `order` says whether a head is Orderless, and Flat.
    pub fn new(p: &Expr, order: &dyn Fn(Sym) -> (bool, bool)) -> Prog {
        let mut g = Prog { nodes: vec![], root: 0, names: vec![], arity: vec![], impure: false };
        g.root = g.add(p, None, order);
        let names: Vec<(Sym, u32)> = g.names.iter().enumerate().map(|(i, s)| (*s, i as u32)).collect();
        for n in &mut g.nodes {
            if let P::Cond(_, t) = n {
                *t = crate::language::lower::bind(t, &names);
            }
        }
        g
    }
    /// The arguments as tests that need one look each, if the whole pattern is that simple.
    pub(crate) fn simple(&self) -> Option<Vec<(Simple, Option<u32>)>> {
        let P::Call { head, args, how: How::Ordered } = &self.nodes[self.root as usize] else { return None };
        if !matches!(&self.nodes[*head as usize], P::Lit(_)) {
            return None;
        }
        let test = |k: u32| match &self.nodes[k as usize] {
            P::Lit(e) => Some(Simple::Lit(e.clone())),
            P::Blank(None) => Some(Simple::Any),
            P::Blank(Some(h)) => Some(Simple::Head(h.clone())),
            _ => None,
        };
        let mut seen = vec![];
        args.iter()
            .map(|k| match &self.nodes[*k as usize] {
                P::Bind(s, q) if !seen.contains(s) => {
                    seen.push(*s);
                    Some((test(*q)?, Some(*s)))
                }
                _ => Some((test(*k)?, None)),
            })
            .collect()
    }
    fn push(&mut self, p: P, a: (u32, u32)) -> u32 {
        self.nodes.push(p);
        self.arity.push(a);
        self.nodes.len() as u32 - 1
    }
    fn slot(&mut self, s: Sym) -> u32 {
        match self.names.iter().position(|x| *x == s) {
            Some(k) => k as u32,
            None => {
                self.names.push(s);
                self.names.len() as u32 - 1
            }
        }
    }
    fn add(&mut self, p: &Expr, outer: Option<&Expr>, order: &dyn Fn(Sym) -> (bool, bool)) -> u32 {
        if p.flags() & flag::PATTERN == 0 {
            return self.push(P::Lit(p.clone()), (1, 1));
        }
        let Node::Fn(h, a) = p.node() else { return self.push(P::Lit(p.clone()), (1, 1)) };
        match (h.as_sym(), a) {
            (Some(sym::BLANK), _) => self.push(P::Blank(a.first().cloned()), (1, 1)),
            (Some(sym::BLANK_SEQ), _) => self.push(P::Seq(1, a.first().cloned()), (1, MANY)),
            (Some(sym::BLANK_NULL_SEQ), _) => self.push(P::Seq(0, a.first().cloned()), (0, MANY)),
            (Some(sym::PATTERN), [n, q]) if n.as_sym().is_some() => {
                let q = self.add(q, outer, order);
                let s = self.slot(n.as_sym().unwrap());
                let ar = self.arity[q as usize];
                self.push(P::Bind(s, q), ar)
            }
            (Some(sym::CONDITION), [q, t]) => {
                self.impure = true;
                let q = self.add(q, outer, order);
                let ar = self.arity[q as usize];
                self.push(P::Cond(q, t.clone()), ar)
            }
            (Some(sym::PATTERN_TEST), [q, t]) => {
                self.impure |= !t.as_sym().is_some_and(|s| s.is_fixed());
                let q = self.add(q, outer, order);
                let ar = self.arity[q as usize];
                self.push(P::Test(q, t.clone()), ar)
            }
            (Some(sym::ALTERNATIVES), _) => {
                let v: Vec<u32> = a.iter().map(|q| self.add(q, outer, order)).collect();
                let lo = v.iter().map(|k| self.arity[*k as usize].0).min().unwrap_or(1);
                let hi = v.iter().map(|k| self.arity[*k as usize].1).max().unwrap_or(1);
                self.push(P::Alt(v), (lo, hi))
            }
            (Some(sym::EXCEPT), [q, ..]) => {
                let g = Prog::new(q, order);
                self.impure |= g.impure;
                self.push(P::Except(Arc::new(g)), (1, 1))
            }
            (Some(sym::HOLD_PATTERN), [q]) => self.add(q, outer, order),
            (Some(sym::VERBATIM), [q]) => self.push(P::Lit(q.clone()), (1, 1)),
            (Some(sym::REPEATED), [q]) => {
                let q = self.add(q, outer, order);
                self.push(P::Rep(q), (1, MANY))
            }
            (Some(sym::OPTIONAL), [q, d @ ..]) => {
                let d = d.first().cloned().or_else(|| outer.and_then(default_of));
                let q = self.add(q, outer, order);
                self.push(P::Opt(q, d), (0, 1))
            }
            _ => {
                let head = self.add(h, None, order);
                let mut args: Vec<u32> = a.iter().map(|q| self.add(q, Some(h), order)).collect();
                let how = match h.as_sym().map(order) {
                    Some((true, flat)) => {
                        // Most specific first, so that free variables only take what is left.
                        args.sort_by_key(|k| match &self.nodes[*k as usize] {
                            P::Lit(_) => 0,
                            P::Call { .. } => 1,
                            P::Opt(..) => 3,
                            _ if self.arity[*k as usize].1 > 1 => 4,
                            _ => 2,
                        });
                        How::Orderless { flat }
                    }
                    _ => How::Ordered,
                };
                self.push(P::Call { head, args, how }, (1, 1))
            }
        }
    }
}

/// What a pattern element is matched against: one expression, or a run of arguments of one.
#[derive(Clone, Debug)]
pub enum Sub {
    One(Expr),
    Span(Expr, u32, u32),
}
impl Sub {
    fn items(&self) -> &[Expr] {
        match self {
            Sub::One(e) => std::slice::from_ref(e),
            Sub::Span(h, a, b) => &h.args()[*a as usize..*b as usize],
        }
    }
    pub fn to_expr(&self) -> Expr {
        work::spend(self.items().len() as u64);
        match self.items() {
            [e] => e.clone(),
            v => Expr::of(sym::SEQUENCE, v.to_vec()),
        }
    }
}
#[derive(Clone)]
enum Goal {
    One(u32, Sub),
    /// Arguments `i..` of call pattern `p` against a run of elements.
    Args { p: u32, i: u32, holder: Expr, lo: u32, hi: u32 },
    Bag { p: u32, i: u32, rest: Arc<Vec<Expr>> },
    Bind(u32, Sub),
    Cond(u32),
    Test(u32, Sub, u32),
}
enum Alt {
    /// Give the element n, n+1, ..., max of the available items.
    Len { p: u32, i: u32, holder: Expr, lo: u32, hi: u32, n: u32, max: u32 },
    Other { p: u32, k: u32, e: Sub },
    Pick { p: u32, i: u32, rest: Arc<Vec<Expr>>, k: u32 },
}
struct Choice {
    goals: usize,
    trail: usize,
    next: u32,
    alt: Alt,
    /// Lengths of `same` and `apart`.
    pairs: (usize, usize),
}
type Pairs = Vec<(Expr, Expr)>;
pub enum Ev {
    Match,
    Fail,
    /// Evaluate this with the present bindings as slots; then call `answer`.
    Ask(Expr),
}
const NIL: u32 = u32::MAX;

#[derive(Default)]
pub struct Matcher {
    prog: Option<Arc<Prog>>,
    pub binds: Vec<Option<Sub>>,
    trail: Vec<u32>,
    goals: Vec<(Goal, u32)>,
    choices: Vec<Choice>,
    top: u32,
    /// Somewhere the pattern has a number where the call has a name.
    pub near: bool,
    /// Take a number and a name for the same, and list in `same` where that was done.
    pub lenient: bool,
    pub same: Pairs,
    /// The match rests on this: in each of these lists not all pairs are the same.
    pub apart: Vec<Pairs>,
}
impl Matcher {
    pub fn start(&mut self, prog: &Arc<Prog>, e: &Expr) {
        self.binds.clear();
        self.binds.resize(prog.names.len(), None);
        self.trail.clear();
        self.goals.clear();
        self.choices.clear();
        (self.near, self.lenient) = (false, false);
        self.same.clear();
        self.apart.clear();
        self.goals.push((Goal::One(prog.root, Sub::One(e.clone())), NIL));
        self.top = 0;
        self.prog = Some(prog.clone());
    }
    fn goal(&mut self, g: Goal, next: u32) -> u32 {
        self.goals.push((g, next));
        self.goals.len() as u32 - 1
    }
    fn bind(&mut self, s: u32, v: Sub) -> bool {
        match &self.binds[s as usize] {
            Some(w) => {
                work::spend(v.items().len() as u64);
                w.items() == v.items()
            }
            None => {
                self.binds[s as usize] = Some(v);
                self.trail.push(s);
                true
            }
        }
    }
    pub fn answer(&mut self, ok: bool) -> Ev {
        if ok { self.run() } else { self.back() }
    }
    /// Look for a further match after a successful one.
    pub fn back(&mut self) -> Ev {
        if self.retry() { self.run() } else { Ev::Fail }
    }
    fn retry(&mut self) -> bool {
        let prog = self.prog.clone().unwrap();
        loop {
            let Some(c) = self.choices.last_mut() else { return false };
            let (g, t, next, pairs) = (c.goals, c.trail, c.next, c.pairs);
            // Work out the next alternative, dropping the choice point when it is the last one.
            let (goals, done): ([Option<Goal>; 2], bool) = match &mut c.alt {
                Alt::Len { p, i, holder, lo, hi, n, max } => {
                    let P::Call { args, .. } = &prog.nodes[*p as usize] else { unreachable!() };
                    let k = *n;
                    *n += 1;
                    let rest = Goal::Args { p: *p, i: *i + 1, holder: holder.clone(), lo: *lo + k, hi: *hi };
                    let q = args[*i as usize];
                    let first = match &prog.nodes[q as usize] {
                        P::Opt(q, d) if k == 0 => d.clone().map(|d| Goal::One(*q, Sub::One(d))),
                        P::Opt(q, _) => Some(Goal::One(*q, Sub::One(holder.args()[*lo as usize].clone()))),
                        _ => Some(Goal::One(q, Sub::Span(holder.clone(), *lo, *lo + k))),
                    };
                    if first.is_none() {
                        // An optional element without a default cannot be left out.
                        if *n > *max {
                            self.choices.pop();
                        }
                        continue;
                    }
                    (([first, Some(rest)]), *n > *max)
                }
                Alt::Other { p, k, e } => {
                    let P::Alt(v) = &prog.nodes[*p as usize] else { unreachable!() };
                    let q = v[*k as usize];
                    *k += 1;
                    ([Some(Goal::One(q, e.clone())), None], *k as usize >= v.len())
                }
                Alt::Pick { p, i, rest, k } => {
                    let P::Call { args, .. } = &prog.nodes[*p as usize] else { unreachable!() };
                    let q = args[*i as usize];
                    let j = *k as usize;
                    *k += 1;
                    if j < rest.len() {
                        work::spend(rest.len() as u64);
                        let mut r = (**rest).clone();
                        let x = r.remove(j);
                        let q = if let P::Opt(q, _) = &prog.nodes[q as usize] { *q } else { q };
                        let last = *k as usize >= rest.len() && prog.arity[args[*i as usize] as usize].0 > 0;
                        ([Some(Goal::One(q, Sub::One(x))), Some(Goal::Bag { p: *p, i: *i + 1, rest: Arc::new(r) })], last)
                    } else {
                        // Take nothing.
                        let skip = Goal::Bag { p: *p, i: *i + 1, rest: rest.clone() };
                        let first = match &prog.nodes[q as usize] {
                            P::Opt(q, Some(d)) => Goal::One(*q, Sub::One(d.clone())),
                            P::Opt(..) => {
                                self.choices.pop();
                                continue;
                            }
                            _ => Goal::One(q, Sub::Span(Expr::list(vec![]), 0, 0)),
                        };
                        ([Some(first), Some(skip)], true)
                    }
                }
            };
            if done {
                self.choices.pop();
            }
            self.goals.truncate(g);
            self.same.truncate(pairs.0);
            self.apart.truncate(pairs.1);
            for s in self.trail.drain(t..) {
                self.binds[s as usize] = None;
            }
            self.top = next;
            for x in goals.into_iter().rev().flatten() {
                self.top = self.goal(x, self.top);
            }
            return true;
        }
    }
    fn choose(&mut self, next: u32, alt: Alt) -> bool {
        self.choices.push(Choice { goals: self.goals.len(), trail: self.trail.len(), next, alt, pairs: (self.same.len(), self.apart.len()) });
        self.retry()
    }
    pub fn run(&mut self) -> Ev {
        let prog = self.prog.clone().unwrap();
        loop {
            if self.top == NIL {
                return Ev::Match;
            }
            if !work::spend(8) {
                // The evaluator notices that the budget is gone before it does anything else.
                return Ev::Fail;
            }
            let (g, next) = self.goals[self.top as usize].clone();
            let ok = match g {
                Goal::Bind(s, v) => {
                    self.top = next;
                    self.bind(s, v)
                }
                Goal::Cond(p) => {
                    let P::Cond(_, t) = &prog.nodes[p as usize] else { unreachable!() };
                    self.top = next;
                    return Ev::Ask(t.clone());
                }
                Goal::Test(p, v, k) => {
                    let P::Test(_, f) = &prog.nodes[p as usize] else { unreachable!() };
                    let Some(x) = v.items().get(k as usize).cloned() else {
                        self.top = next;
                        continue;
                    };
                    self.top = self.goal(Goal::Test(p, v, k + 1), next);
                    return Ev::Ask(Expr::apply(f.clone(), vec![x]));
                }
                Goal::One(p, v) => match &prog.nodes[p as usize] {
                    P::Lit(e) => {
                        self.top = next;
                        match v.items() {
                            [x] if x == e => true,
                            [x] if e.is_number() && x.as_sym().is_some() => {
                                self.near = true;
                                if self.lenient {
                                    self.same.push((e.clone(), x.clone()));
                                }
                                self.lenient
                            }
                            _ => false,
                        }
                    }
                    P::Blank(h) => {
                        self.top = next;
                        matches!(v.items(), [x] if h.as_ref().is_none_or(|h| x.head() == h))
                    }
                    P::Seq(lo, h) => {
                        self.top = next;
                        let v = v.items();
                        v.len() >= *lo as usize
                            && h.as_ref().is_none_or(|h| {
                                work::spend(v.len() as u64);
                                v.iter().all(|x| x.head() == h)
                            })
                    }
                    P::Bind(s, q) => {
                        // Most often the inside is a plain blank: decide it here.
                        if let (P::Blank(None), [_]) = (&prog.nodes[*q as usize], v.items()) {
                            self.top = next;
                            self.bind(*s, v)
                        } else {
                            let n = self.goal(Goal::Bind(*s, v.clone()), next);
                            self.top = self.goal(Goal::One(*q, v), n);
                            true
                        }
                    }
                    P::Cond(q, _) => {
                        let n = self.goal(Goal::Cond(p), next);
                        self.top = self.goal(Goal::One(*q, v), n);
                        true
                    }
                    P::Test(q, _) => {
                        let n = self.goal(Goal::Test(p, v.clone(), 0), next);
                        self.top = self.goal(Goal::One(*q, v), n);
                        true
                    }
                    P::Alt(_) => self.choose(next, Alt::Other { p, k: 0, e: v }),
                    P::Except(g) => {
                        self.top = next;
                        let mut m = Matcher::default();
                        let v = v.to_expr();
                        m.start(g, &v);
                        // A test inside Except cannot be asked from here; refuse the match, which is the safe side.
                        let ok = matches!(m.run(), Ev::Fail);
                        if ok && m.near {
                            m.start(g, &v);
                            m.lenient = true;
                            let mut ev = m.run();
                            loop {
                                ev = match ev {
                                    Ev::Fail => break,
                                    Ev::Ask(_) => m.answer(true),
                                    Ev::Match => {
                                        self.apart.push(std::mem::take(&mut m.same));
                                        m.back()
                                    }
                                }
                            }
                        }
                        ok
                    }
                    P::Opt(q, _) => {
                        self.top = self.goal(Goal::One(*q, v), next);
                        true
                    }
                    P::Rep(q) => {
                        self.top = next;
                        for x in v.items().iter().rev() {
                            self.top = self.goal(Goal::One(*q, Sub::One(x.clone())), self.top);
                        }
                        !v.items().is_empty()
                    }
                    P::Call { head, args, how } => {
                        let [e] = v.items() else {
                            if !self.fail() {
                                return Ev::Fail;
                            }
                            continue;
                        };
                        let e = e.clone();
                        self.call(&prog, p, *head, args, *how, e, next)
                    }
                },
                Goal::Args { p, i, holder, lo, hi } => {
                    let P::Call { args, .. } = &prog.nodes[p as usize] else { unreachable!() };
                    let have = hi - lo;
                    match args.get(i as usize) {
                        None => {
                            self.top = next;
                            have == 0
                        }
                        Some(&q) => {
                            let (a, b) = prog.arity[q as usize];
                            if (a, b) == (1, 1) {
                                if have == 0 {
                                    false
                                } else {
                                    let x = holder.args()[lo as usize].clone();
                                    let n = self.goal(Goal::Args { p, i: i + 1, holder, lo: lo + 1, hi }, next);
                                    self.top = self.goal(Goal::One(q, Sub::One(x)), n);
                                    true
                                }
                            } else {
                                let rest = &args[i as usize + 1..];
                                let min: u32 = rest.iter().map(|r| prog.arity[*r as usize].0).sum();
                                let max = rest.iter().fold(0u32, |s, r| s.saturating_add(prog.arity[*r as usize].1));
                                let (from, to) = (a.max(have.saturating_sub(max)), b.min(have.saturating_sub(min)));
                                if have < min || from > to {
                                    false
                                } else {
                                    // An optional element prefers to be present; a sequence prefers to be short.
                                    let opt = matches!(prog.nodes[q as usize], P::Opt(..));
                                    if opt && from == 0 && to == 1 {
                                        self.choices.push(Choice { goals: self.goals.len(), trail: self.trail.len(), next, alt: Alt::Len { p, i, holder: holder.clone(), lo, hi, n: 0, max: 0 }, pairs: (self.same.len(), self.apart.len()) });
                                        self.choose(next, Alt::Len { p, i, holder, lo, hi, n: 1, max: 1 })
                                    } else {
                                        self.choose(next, Alt::Len { p, i, holder, lo, hi, n: from, max: to })
                                    }
                                }
                            }
                        }
                    }
                }
                Goal::Bag { p, i, rest } => {
                    let P::Call { args, how, head } = &prog.nodes[p as usize] else { unreachable!() };
                    match args.get(i as usize) {
                        None => {
                            self.top = next;
                            rest.is_empty()
                        }
                        Some(&q) if i as usize + 1 == args.len() && rest.len() > 1 => {
                            // The last element takes everything left: as a sequence, or wrapped when the head is Flat.
                            let (_, hi) = prog.arity[q as usize];
                            let h = if let P::Lit(h) = &prog.nodes[*head as usize] { h.clone() } else { Expr::null() };
                            work::spend(rest.len() as u64);
                            let all = Expr::apply(h, rest.to_vec());
                            let v = if hi > 1 {
                                Sub::Span(all, 0, rest.len() as u32)
                            } else if *how == (How::Orderless { flat: true }) {
                                Sub::One(all)
                            } else {
                                if !self.fail() {
                                    return Ev::Fail;
                                }
                                continue;
                            };
                            let q = if let P::Opt(q, _) = &prog.nodes[q as usize] { *q } else { q };
                            self.top = self.goal(Goal::One(q, v), next);
                            true
                        }
                        Some(&q) => {
                            if rest.is_empty() && prog.arity[q as usize].0 > 0 {
                                false
                            } else {
                                self.choose(next, Alt::Pick { p, i, rest, k: 0 })
                            }
                        }
                    }
                }
            };
            if !ok && !self.fail() {
                return Ev::Fail;
            }
        }
    }
    fn fail(&mut self) -> bool {
        self.retry()
    }
    #[allow(clippy::too_many_arguments)]
    fn call(&mut self, prog: &Prog, p: u32, head: u32, args: &[u32], how: How, e: Expr, next: u32) -> bool {
        let same = match (&prog.nodes[head as usize], e.is_atom()) {
            (_, true) => false,
            (P::Lit(h), _) => h == e.head(),
            _ => true,
        };
        if !same {
            // x matches a_. x^n_. through the default values.
            let P::Lit(h) = &prog.nodes[head as usize] else { return false };
            if default_of(h).is_some() && args.iter().any(|k| matches!(prog.nodes[*k as usize], P::Opt(_, Some(_)))) {
                let one = Expr::apply(h.clone(), vec![e]);
                self.top = match how {
                    How::Ordered => self.goal(Goal::Args { p, i: 0, holder: one, lo: 0, hi: 1 }, next),
                    How::Orderless { .. } => self.goal(Goal::Bag { p, i: 0, rest: Arc::new(one.args().to_vec()) }, next),
                };
                return true;
            }
            return false;
        }
        let n = e.args().len() as u32;
        let min: u32 = args.iter().map(|r| prog.arity[*r as usize].0).sum();
        let max = args.iter().fold(0u32, |s, r| s.saturating_add(prog.arity[*r as usize].1));
        if n < min || (n > max && how != (How::Orderless { flat: true })) {
            return false;
        }
        let body = match how {
            How::Ordered => Goal::Args { p, i: 0, holder: e.clone(), lo: 0, hi: n },
            How::Orderless { .. } => Goal::Bag { p, i: 0, rest: Arc::new(e.args().to_vec()) },
        };
        self.top = self.goal(body, next);
        if !matches!(prog.nodes[head as usize], P::Lit(_)) {
            self.top = self.goal(Goal::One(head, Sub::One(e.head().clone())), self.top);
        }
        true
    }
}
