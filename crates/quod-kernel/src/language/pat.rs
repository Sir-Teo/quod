//! Patterns as small programs for a backtracking machine.
//!
//! The matcher holds its own state and never calls the evaluator. When a `Condition` or `PatternTest` must be
//! evaluated it stops with `Ev::Ask` and is resumed with the answer. So matching cannot overflow the stack, cannot
//! change definitions behind the evaluator's back, and conditions may themselves use any amount of matching.
//!
//! What a pattern matches, and which match comes first:
//! * The elements of a call are served from left to right. A sequence takes as few arguments as possible, inside
//!   `Longest` as many; an optional element takes one before it takes none.
//! * In an `Orderless` function an element takes a set of arguments: small sets first, then by position.
//! * In a `Flat` function `f` an element that may be a call of `f` also takes several arguments, as `f[...]`. One argument
//!   alone is taken as `f[a]`, then as `a`; with `OneIdentity` only as `a`.
//! `tests/patterns.rs` compares all of this with a matcher that tries every way there is.
use crate::language::defs::Simple;
use crate::language::view;
use crate::registry::attr;
use quod_expr::{flag, sym, Expr, Node, Sym};
use quod_num::work;
use std::sync::Arc;

#[derive(Debug)]
enum P {
    Lit(Expr),
    Blank(Option<Expr>),
    /// `__` (at least 1) or `___` (at least 0)
    Seq(u32, Option<Expr>),
    Bind(u32, u32),
    Cond(u32, Expr),
    Test(u32, Expr),
    Alt(Vec<u32>),
    /// Not the first, but the second. The program is the first once more, to ask what would make it match.
    Except(u32, u32, Arc<Prog>),
    Opt(u32, Option<Expr>),
    /// `p..`: from so many to so many times
    Rep(u32, u32, u32),
    /// `Longest` (true) and `Shortest`
    Order(u32, bool),
    /// `PatternSequence`
    Row(Vec<u32>),
    /// `OrderlessPatternSequence`
    Loose(Vec<u32>),
    /// `OptionsPattern[]`
    Options,
    /// `KeyValuePattern[...]`
    Keys(Vec<u32>),
    Call { head: u32, args: Vec<u32>, how: How },
}
/// The attributes of a head that matter here.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct How {
    flat: bool,
    orderless: bool,
    one: bool,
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
    /// Every `OptionsPattern`: the name its options are bound to, and whose options they are (`Null` if it does not say).
    pub options: Vec<(Sym, Expr)>,
    /// If every call it matches has this head, that head.
    pub head: Option<Expr>,
}
const MANY: u32 = u32::MAX;

/// What the matcher has to know about names.
pub(crate) struct About<'a> {
    pub attrs: &'a dyn Fn(Sym) -> u32,
    /// `Default[f, i, n]`
    pub default: &'a dyn Fn(Sym, usize, usize) -> Option<Expr>,
}
impl About<'_> {
    fn how(&self, h: &Expr) -> How {
        let a = h.as_sym().map_or(0, self.attrs);
        How { flat: a & attr::FLAT != 0, orderless: a & attr::ORDERLESS != 0, one: a & attr::ONE_IDENTITY != 0 }
    }
}
impl Prog {
    pub fn new(p: &Expr, about: &About) -> Prog {
        let mut g = Prog { nodes: vec![], root: 0, names: vec![], arity: vec![], impure: false, options: vec![], head: None };
        g.root = g.add(p, None, about, true);
        let names: Vec<(Sym, u32)> = g.names.iter().enumerate().map(|(i, s)| (*s, i as u32)).collect();
        for n in &mut g.nodes {
            if let P::Cond(_, t) | P::Test(_, t) = n {
                *t = crate::language::lower::bind(t, &names);
            }
        }
        g.head = g.only_head(g.root);
        g
    }
    fn only_head(&self, k: u32) -> Option<Expr> {
        match &self.nodes[k as usize] {
            P::Lit(e) if !view::is_atom(e) => Some(e.head().clone()),
            P::Blank(Some(h)) => Some(h.clone()),
            P::Bind(_, q) | P::Cond(q, _) | P::Test(q, _) | P::Order(q, _) => self.only_head(*q),
            P::Call { head, args, .. } => match &self.nodes[*head as usize] {
                P::Lit(h) if !self.defaults(args) => Some(h.clone()),
                _ => None,
            },
            _ => None,
        }
    }
    /// `a` matches `a_. x_^n_.` through values for what is missing.
    fn defaults(&self, args: &[u32]) -> bool {
        args.iter().any(|k| matches!(self.nodes[*k as usize], P::Opt(_, Some(_))))
    }
    /// The arguments as tests that need one look each, if the whole pattern is that simple.
    pub(crate) fn simple(&self) -> Option<Vec<(Simple, Option<u32>)>> {
        let P::Call { head, args, how: How { flat: false, orderless: false, .. } } = &self.nodes[self.root as usize] else { return None };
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
    /// `outer`: the head this is an argument of, its number and how many there are. `top`: the pattern as a whole.
    fn add(&mut self, p: &Expr, outer: Option<(&Expr, usize, usize)>, about: &About, top: bool) -> u32 {
        // `a + c` alone can match a part of `a + b + c`.
        let part = top && !view::is_atom(p) && about.how(p.head()).flat;
        if p.flags() & flag::PATTERN == 0 && !part {
            return self.push(P::Lit(p.clone()), (1, 1));
        }
        let p = &view::grouped(p);
        let Node::Fn(h, a) = p.node() else { return self.push(P::Lit(p.clone()), (1, 1)) };
        let own = |g: &Prog, k: u32| g.arity[k as usize];
        match (h.as_sym(), a) {
            (Some(sym::BLANK), [] | [_]) => self.push(P::Blank(a.first().cloned()), (1, 1)),
            (Some(sym::BLANK_SEQ), [] | [_]) => self.push(P::Seq(1, a.first().cloned()), (1, MANY)),
            (Some(sym::BLANK_NULL_SEQ), [] | [_]) => self.push(P::Seq(0, a.first().cloned()), (0, MANY)),
            (Some(sym::PATTERN), [n, q]) if n.as_sym().is_some() => {
                let q = self.add(q, outer, about, false);
                let s = self.slot(n.as_sym().unwrap());
                let ar = own(self, q);
                self.push(P::Bind(s, q), ar)
            }
            (Some(sym::CONDITION), [q, t]) => {
                self.impure = true;
                let q = self.add(q, outer, about, top);
                let ar = own(self, q);
                self.push(P::Cond(q, t.clone()), ar)
            }
            (Some(sym::PATTERN_TEST), [q, t]) => {
                self.impure |= !t.as_sym().is_some_and(|s| s.is_fixed());
                let q = self.add(q, outer, about, false);
                let ar = own(self, q);
                self.push(P::Test(q, t.clone()), ar)
            }
            (Some(sym::ALTERNATIVES), _) => {
                let v: Vec<u32> = a.iter().map(|q| self.add(q, outer, about, false)).collect();
                let lo = v.iter().map(|k| own(self, *k).0).min().unwrap_or(1);
                let hi = v.iter().map(|k| own(self, *k).1).max().unwrap_or(1);
                self.push(P::Alt(v), (lo, hi))
            }
            (Some(sym::EXCEPT), [not] | [not, _]) => {
                let g = Prog::new(not, about);
                self.impure |= g.impure;
                let not = self.add(not, None, about, false);
                let q = match a.get(1) {
                    Some(q) => self.add(q, outer, about, false),
                    None => self.push(P::Blank(None), (1, 1)),
                };
                let ar = own(self, q);
                self.push(P::Except(not, q, Arc::new(g)), ar)
            }
            (Some(sym::HOLD_PATTERN), [q]) => self.add(q, outer, about, top),
            (Some(sym::VERBATIM), [q]) => self.push(P::Lit(q.clone()), (1, 1)),
            (Some(sym::REPEATED | sym::REPEATED_NULL), [_] | [_, _]) => {
                let least = h.is(sym::REPEATED) as u32;
                let num = |e: &Expr| e.as_i64().map(|n| n.clamp(0, MANY as i64 - 1) as u32).or(e.is(sym::INFINITY).then_some(MANY));
                let range = match a.get(1) {
                    None => Some((least, MANY)),
                    Some(r) => match r.args_if(sym::LIST) {
                        Some([n]) => num(n).map(|n| (n, n)),
                        Some([n, m]) => num(n).zip(num(m)),
                        _ => num(r).map(|n| (least, n)),
                    },
                };
                // Something else as a range is not a pattern.
                let Some((lo, hi)) = range else { return self.push(P::Lit(p.clone()), (1, 1)) };
                let q = self.add(&a[0], outer, about, false);
                let (x, y) = own(self, q);
                let most = if hi == 0 || y == 0 { 0 } else { y.saturating_mul(hi) };
                self.push(P::Rep(q, lo, hi), (x.saturating_mul(lo), most))
            }
            (Some(sym::OPTIONAL), [q] | [q, _]) => {
                let d = a.get(1).cloned().or_else(|| outer.and_then(|(h, i, n)| (about.default)(h.as_sym()?, i, n)));
                let q = self.add(q, outer, about, false);
                let hi = own(self, q).1;
                self.push(P::Opt(q, d), (0, hi))
            }
            (Some(sym::LONGEST | sym::SHORTEST), [q]) => {
                let q = self.add(q, outer, about, false);
                let ar = own(self, q);
                self.push(P::Order(q, h.is(sym::LONGEST)), ar)
            }
            (Some(sym::PATTERN_SEQ | sym::ORDERLESS_SEQ), _) => {
                let v: Vec<u32> = a.iter().map(|q| self.add(q, None, about, false)).collect();
                let ar = v.iter().fold((0u32, 0u32), |s, k| (s.0.saturating_add(own(self, *k).0), s.1.saturating_add(own(self, *k).1)));
                self.push(if h.is(sym::PATTERN_SEQ) { P::Row(v) } else { P::Loose(v) }, ar)
            }
            (Some(sym::OPTIONS_PATTERN), [] | [_]) => {
                // A name that nobody can type.
                let name = sym::OPTIONS_PATTERN.temporary(self.options.len() as u32 + 1);
                self.options.push((name, a.first().cloned().unwrap_or(Expr::null())));
                let (s, q) = (self.slot(name), self.push(P::Options, (0, MANY)));
                self.push(P::Bind(s, q), (0, MANY))
            }
            (Some(sym::KEY_VALUE_PATTERN), [ps]) => {
                let v = ps.args_if(sym::LIST).unwrap_or(std::slice::from_ref(ps)).iter().map(|q| self.add(q, None, about, false)).collect();
                self.push(P::Keys(v), (1, 1))
            }
            _ => {
                let head = self.add(h, None, about, false);
                let how = about.how(h);
                let mut args: Vec<u32> = a.iter().enumerate().map(|(i, q)| self.add(q, Some((h, i + 1, a.len())), about, false)).collect();
                if how.orderless {
                    // What is fixed first: it binds nothing, so the order of the matches stays the same.
                    args.sort_by_key(|k| !matches!(&self.nodes[*k as usize], P::Lit(_)));
                }
                self.push(P::Call { head, args, how }, (1, 1))
            }
        }
    }
    /// Could this element of a call of a `Flat` function `h` be a call of `h` itself?
    fn wraps(&self, k: u32, h: &Expr) -> bool {
        match &self.nodes[k as usize] {
            P::Blank(g) => g.as_ref().is_none_or(|g| g == h),
            P::Bind(_, q) | P::Cond(q, _) | P::Test(q, _) | P::Order(q, _) | P::Opt(q, _) | P::Except(_, q, _) => self.wraps(*q, h),
            P::Alt(v) => v.iter().any(|q| self.wraps(*q, h)),
            P::Call { head, args, how } => how.one && self.defaults(args) || if let P::Lit(g) = &self.nodes[*head as usize] { g == h } else { true },
            _ => false,
        }
    }
    fn longest(&self, k: u32) -> bool {
        match &self.nodes[k as usize] {
            P::Bind(_, q) | P::Cond(q, _) | P::Test(q, _) => self.longest(*q),
            P::Order(_, l) => *l,
            _ => false,
        }
    }
    /// Is it clear that `x` does not match? A number against a name is not.
    fn hopeless(&self, mut k: u32, x: &Expr) -> bool {
        loop {
            k = match &self.nodes[k as usize] {
                P::Bind(_, q) | P::Cond(q, _) | P::Test(q, _) | P::Order(q, _) | P::Opt(q, _) => *q,
                P::Lit(e) => return x != e && meets(e, x).is_none(),
                P::Blank(Some(h)) => return view::head(x) != h,
                P::Call { head, args, .. } => return matches!(&self.nodes[*head as usize], P::Lit(h) if !view::is_call(x, h)) && !self.defaults(args),
                _ => return false,
            }
        }
    }
    /// The elements of a call or of a sequence.
    fn elements(&self, k: u32) -> (&[u32], How) {
        match &self.nodes[k as usize] {
            P::Call { args, how, .. } => (args, *how),
            P::Row(v) | P::Loose(v) | P::Keys(v) => (v, How::default()),
            _ => unreachable!("only these have elements"),
        }
    }
    /// How many of `have` elements number `i` may take, if the ones after it are to get theirs. `open`: some may be left.
    fn room(&self, p: u32, i: u32, have: u32, open: bool) -> Option<Lens> {
        let (args, how) = self.elements(p);
        let q = args[i as usize];
        let wide = |k: u32| if how.flat && self.arity[k as usize].1 == 1 && self.wraps(k, self.head_of(p)) { MANY } else { self.arity[k as usize].1 };
        let (lo, hi) = (self.arity[q as usize].0, wide(q));
        let rest = &args[i as usize + 1..];
        let min = rest.iter().fold(0u32, |s, r| s.saturating_add(self.arity[*r as usize].0));
        let max = if open { MANY } else { rest.iter().fold(0u32, |s, r| s.saturating_add(wide(*r))) };
        let (from, to) = (lo.max(have.saturating_sub(max)), hi.min(have.checked_sub(min)?));
        let opt = matches!(self.nodes[q as usize], P::Opt(..));
        (from <= to).then(|| Lens::new(from, to, self.longest(q), opt, how.flat && !how.one && hi != self.arity[q as usize].1))
    }
    fn head_of(&self, p: u32) -> &Expr {
        static NONE: Expr = Expr::symbol(sym::NULL);
        match &self.nodes[p as usize] {
            P::Call { head, .. } => if let P::Lit(h) = &self.nodes[*head as usize] { h } else { &NONE },
            _ => &NONE,
        }
    }
}
/// The numbers of arguments an element tries to take, in order.
#[derive(Clone, Debug)]
struct Lens {
    now: Option<u32>,
    last: u32,
    down: bool,
    /// Taking nothing comes last.
    none: bool,
    /// One argument is tried twice: as `f[a]` and as `a`.
    twice: bool,
    second: bool,
}
impl Lens {
    fn new(lo: u32, hi: u32, down: bool, opt: bool, twice: bool) -> Lens {
        let none = opt && lo == 0;
        let lo = lo.max(none as u32);
        let (first, last) = if down { (hi, lo) } else { (lo, hi) };
        Lens { now: if none && hi == 0 { Some(0) } else { Some(first) }, last: if none && hi == 0 { 0 } else { last }, down, none: none && hi > 0, twice, second: false }
    }
    /// How many, and whether one alone is taken as `f[a]`.
    fn take(&mut self) -> Option<(u32, bool)> {
        let n = self.now?;
        if self.twice && n == 1 && !self.second {
            self.second = true;
            return Some((1, true));
        }
        self.second = false;
        self.now = match () {
            _ if n == self.last => std::mem::take(&mut self.none).then_some(0),
            _ if self.down => Some(n - 1),
            _ => Some(n + 1),
        };
        if self.now == Some(0) {
            self.last = 0;
        }
        Some((n, false))
    }
    fn is_empty(&self) -> bool {
        self.now.is_none()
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
    /// The same as arguments of an expression.
    fn held(self) -> (Expr, u32, u32) {
        match self {
            Sub::One(e) => (Expr::list(vec![e]), 0, 1),
            Sub::Span(h, a, b) => (h, a, b),
        }
    }
}
#[derive(Clone)]
enum Goal {
    One(u32, Sub),
    /// Elements `i..` of `p` against a run of arguments, in order. `open`: some may be left over at the end.
    Args { p: u32, i: u32, holder: Expr, lo: u32, hi: u32, from: Option<u32> },
    /// The same in any order. `open`: some of so many may be left over, but not all.
    Bag { p: u32, i: u32, rest: Arc<Vec<Expr>>, open: Option<u32> },
    Bind(u32, Sub),
    /// The names in an optional element that is not there get its default value.
    Absent(u32, Expr),
    Cond(u32),
    Test(u32, Sub, u32),
    /// `n` times more, at least.
    Again { p: u32, n: u32, holder: Expr, lo: u32, hi: u32 },
    /// What must not match has matched: give up everything since choice number `k`.
    Not(u32),
    /// Elements `i..` of a `KeyValuePattern`.
    Key { p: u32, i: u32, holder: Expr },
}
enum Alt {
    /// Give the element that many arguments.
    Len { p: u32, i: u32, holder: Expr, lo: u32, hi: u32, from: Option<u32>, lens: Lens },
    Other { p: u32, k: u32, e: Sub },
    /// Give it the arguments with the numbers `set`.
    Pick { p: u32, i: u32, rest: Arc<Vec<Expr>>, open: Option<u32>, lens: Lens, set: Vec<u32>, wrap: bool, more: bool },
    /// The next piece of a repeated pattern.
    Piece { p: u32, n: u32, holder: Expr, lo: u32, hi: u32, k: u32, max: u32 },
    /// It did not match, as wanted.
    Not { p: u32, v: Sub },
    Key { p: u32, i: u32, holder: Expr, k: u32 },
    /// Match only some of the arguments of a `Flat` function, from number `s` on.
    Part { p: u32, e: Expr, s: u32 },
}
struct Choice {
    goals: usize,
    trail: usize,
    next: u32,
    alt: Alt,
    /// Lengths of `same` and `apart`.
    pairs: (usize, usize),
    lenient: bool,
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
    /// Only some arguments of a `Flat` function have to match. What was left is then in `outside`.
    part: bool,
    pub outside: Option<(Vec<Expr>, Vec<Expr>)>,
    /// Somewhere the pattern has a number where the call has a name.
    pub near: bool,
    /// Take a number and a name for the same, and list in `same` where that was done.
    pub lenient: bool,
    pub same: Pairs,
    /// The match rests on this: in each of these lists not all pairs are the same.
    pub apart: Vec<Pairs>,
}
/// The next set of as many numbers below `n`, by position.
fn advance(set: &mut [u32], n: u32) -> bool {
    let k = set.len();
    for j in (0..k).rev() {
        if set[j] < n - (k - j) as u32 {
            set[j] += 1;
            for i in j + 1..k {
                set[i] = set[i - 1] + 1;
            }
            return true;
        }
    }
    false
}
impl Matcher {
    /// `part`: a rule for `a + c` may be used on `a + b + c`.
    pub fn start(&mut self, prog: &Arc<Prog>, e: &Expr, part: bool) {
        self.binds.clear();
        self.binds.resize(prog.names.len(), None);
        self.trail.clear();
        self.goals.clear();
        self.choices.clear();
        (self.near, self.lenient, self.part, self.outside) = (false, false, part, None);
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
    /// What name number `i` stands for. While the search goes on, a name without a value is only itself; in the end, it
    /// belongs to an alternative that was not taken, and stands for nothing.
    pub fn bound(&self, i: usize, end: bool) -> Expr {
        match &self.binds[i] {
            Some(b) => b.to_expr(),
            None if end => Expr::of(sym::SEQUENCE, vec![]),
            None => Expr::symbol(self.prog.as_ref().unwrap().names[i]),
        }
    }
    pub fn answer(&mut self, ok: bool) -> Ev {
        if ok { self.run() } else { self.back() }
    }
    /// Look for a further match after a successful one.
    pub fn back(&mut self) -> Ev {
        if self.retry() { self.run() } else { Ev::Fail }
    }
    /// Go back to the last choice and make the next one.
    fn retry(&mut self) -> bool {
        let prog = self.prog.clone().unwrap();
        loop {
            if !work::spend(4) {
                return false;
            }
            let Some(c) = self.choices.last_mut() else { return false };
            let (g, t, next, pairs, lenient) = (c.goals, c.trail, c.next, c.pairs, c.lenient);
            // Work out the next alternative, dropping the choice when it is the last one.
            let (goals, done): ([Option<Goal>; 2], bool) = match &mut c.alt {
                Alt::Len { p, i, holder, lo, hi, from, lens } => {
                    let Some((n, wrap)) = lens.take() else {
                        self.choices.pop();
                        continue;
                    };
                    let q = prog.elements(*p).0[*i as usize];
                    let rest = Goal::Args { p: *p, i: *i + 1, holder: holder.clone(), lo: *lo + n, hi: *hi, from: *from };
                    let done = lens.is_empty();
                    match element(&prog, *p, q, &holder.args()[*lo as usize..(*lo + n) as usize], wrap, || Sub::Span(holder.clone(), *lo, *lo + n)) {
                        Some(f) => ([Some(f), Some(rest)], done),
                        None => continue,
                    }
                }
                Alt::Other { p, k, e } => {
                    let P::Alt(v) = &prog.nodes[*p as usize] else { unreachable!() };
                    let Some(q) = v.get(*k as usize) else {
                        self.choices.pop();
                        continue;
                    };
                    *k += 1;
                    ([Some(Goal::One(*q, e.clone())), None], *k as usize >= v.len())
                }
                Alt::Pick { p, i, rest, open, lens, set, wrap, more } => {
                    let q = prog.elements(*p).0[*i as usize];
                    if !std::mem::take(more) {
                        let Some((n, w)) = lens.take() else {
                            self.choices.pop();
                            continue;
                        };
                        *wrap = w;
                        *set = (0..n).collect();
                    }
                    let here = set.clone();
                    *more = !here.is_empty() && here.len() < rest.len() && advance(set, rest.len() as u32);
                    let done = !*more && lens.is_empty();
                    work::spend(1 + here.len() as u64);
                    if let ([j], true) = (&here[..], prog.arity[q as usize].1 == 1) {
                        if !*wrap && prog.hopeless(q, &rest[*j as usize]) {
                            if done {
                                self.choices.pop();
                            }
                            continue;
                        }
                    }
                    work::spend(rest.len() as u64);
                    let taken: Vec<Expr> = here.iter().map(|j| rest[*j as usize].clone()).collect();
                    let mut skip = here.iter().peekable();
                    let left = rest.iter().enumerate().filter(|(j, _)| skip.next_if(|s| **s as usize == *j).is_none()).map(|(_, x)| x.clone()).collect();
                    let left = Goal::Bag { p: *p, i: *i + 1, rest: Arc::new(left), open: *open };
                    match element(&prog, *p, q, &taken, *wrap, || Sub::Span(Expr::list(taken.clone()), 0, taken.len() as u32)) {
                        Some(f) => ([Some(f), Some(left)], done),
                        None => continue,
                    }
                }
                Alt::Piece { p, n, holder, lo, hi, k, max } => {
                    if *k > *max {
                        self.choices.pop();
                        continue;
                    }
                    let P::Rep(q, ..) = &prog.nodes[*p as usize] else { unreachable!() };
                    let m = *k;
                    *k += 1;
                    let piece = Goal::One(*q, Sub::Span(holder.clone(), *lo, *lo + m));
                    ([Some(piece), Some(Goal::Again { p: *p, n: *n + 1, holder: holder.clone(), lo: *lo + m, hi: *hi })], *k > *max)
                }
                Alt::Not { p, v } => {
                    let P::Except(_, q, other) = &prog.nodes[*p as usize] else { unreachable!() };
                    let (q, v, near) = (*q, v.clone(), std::mem::take(&mut self.near));
                    let apart = if near { would(other, &v.to_expr()) } else { vec![] };
                    self.near = near;
                    self.choices.pop();
                    self.undo(g, t, next, pairs, lenient);
                    self.apart.extend(apart);
                    self.top = self.goal(Goal::One(q, v), self.top);
                    return true;
                }
                Alt::Key { p, i, holder, k } => {
                    let Some(x) = holder.args().get(*k as usize) else {
                        self.choices.pop();
                        continue;
                    };
                    *k += 1;
                    let q = prog.elements(*p).0[*i as usize];
                    ([Some(Goal::One(q, Sub::One(x.clone()))), Some(Goal::Key { p: *p, i: *i + 1, holder: holder.clone() })], *k as usize >= holder.len())
                }
                Alt::Part { p, e, s } => {
                    let (n, from) = (e.len() as u32, *s);
                    *s += 1;
                    if prog.elements(*p).1.orderless {
                        ([Some(Goal::Bag { p: *p, i: 0, rest: Arc::new(e.args().to_vec()), open: Some(e.len() as u32) }), None], true)
                    } else {
                        ([Some(Goal::Args { p: *p, i: 0, holder: e.clone(), lo: from, hi: n, from: Some(from) }), None], *s >= n)
                    }
                }
            };
            if done {
                self.choices.pop();
            }
            self.undo(g, t, next, pairs, lenient);
            for x in goals.into_iter().rev().flatten() {
                self.top = self.goal(x, self.top);
            }
            return true;
        }
    }
    fn undo(&mut self, goals: usize, trail: usize, next: u32, pairs: (usize, usize), lenient: bool) {
        self.goals.truncate(goals);
        self.same.truncate(pairs.0);
        self.apart.truncate(pairs.1);
        self.lenient = lenient;
        for s in self.trail.drain(trail..) {
            self.binds[s as usize] = None;
        }
        self.top = next;
    }
    fn later(&mut self, next: u32, alt: Alt) {
        self.choices.push(Choice { goals: self.goals.len(), trail: self.trail.len(), next, alt, pairs: (self.same.len(), self.apart.len()), lenient: self.lenient });
    }
    fn choose(&mut self, next: u32, alt: Alt) -> bool {
        self.later(next, alt);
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
            self.top = next;
            let ok = match g {
                Goal::Bind(s, v) => self.bind(s, v),
                Goal::Absent(k, d) => match &prog.nodes[k as usize] {
                    P::Bind(s, q) => {
                        self.top = self.goal(Goal::Absent(*q, d.clone()), next);
                        self.bind(*s, Sub::One(d))
                    }
                    P::Cond(q, _) | P::Test(q, _) | P::Order(q, _) => {
                        self.top = self.goal(Goal::Absent(*q, d), next);
                        true
                    }
                    _ => true,
                },
                Goal::Cond(p) => {
                    let P::Cond(_, t) = &prog.nodes[p as usize] else { unreachable!() };
                    return Ev::Ask(t.clone());
                }
                Goal::Test(p, v, k) => {
                    let P::Test(_, f) = &prog.nodes[p as usize] else { unreachable!() };
                    let Some(x) = v.items().get(k as usize).cloned() else { continue };
                    self.top = self.goal(Goal::Test(p, v, k + 1), next);
                    return Ev::Ask(Expr::apply(f.clone(), vec![x]));
                }
                Goal::Not(k) => {
                    self.choices.truncate(k as usize);
                    false
                }
                Goal::One(p, v) => self.one(&prog, p, v, next),
                Goal::Args { p, i, holder, lo, hi, from } => {
                    let args = prog.elements(p).0;
                    let have = hi - lo;
                    match args.get(i as usize) {
                        None => match from {
                            None => have == 0,
                            Some(s) if lo > s => {
                                work::spend(holder.len() as u64);
                                self.outside = Some((holder.args()[..s as usize].to_vec(), holder.args()[lo as usize..].to_vec()));
                                true
                            }
                            Some(_) => false,
                        },
                        Some(&q) => match prog.room(p, i, have, from.is_some()) {
                            None => false,
                            // Most often there is nothing to choose.
                            Some(l) if l.now == Some(1) && l.last == 1 && !l.none && !l.twice => {
                                let x = holder.args()[lo as usize].clone();
                                let n = self.goal(Goal::Args { p, i: i + 1, holder, lo: lo + 1, hi, from }, next);
                                self.top = self.goal(Goal::One(q, Sub::One(x)), n);
                                true
                            }
                            Some(lens) => self.choose(next, Alt::Len { p, i, holder, lo, hi, from, lens }),
                        },
                    }
                }
                Goal::Bag { p, i, rest, open } => match prog.elements(p).0.get(i as usize) {
                    None => match open {
                        None => rest.is_empty(),
                        Some(n) => {
                            self.outside = Some((vec![], rest.to_vec()));
                            n > rest.len() as u32
                        }
                    },
                    Some(_) => match prog.room(p, i, rest.len() as u32, open.is_some()) {
                        None => false,
                        Some(lens) => self.choose(next, Alt::Pick { p, i, rest, open, lens, set: vec![], wrap: false, more: false }),
                    },
                },
                Goal::Again { p, n, holder, lo, hi } => {
                    let P::Rep(q, least, most) = &prog.nodes[p as usize] else { unreachable!() };
                    let (a, b) = prog.arity[*q as usize];
                    if lo == hi {
                        // Those that are still missing have to match nothing.
                        if n >= *least {
                            true
                        } else if a > 0 {
                            false
                        } else {
                            let n = self.goal(Goal::Again { p, n: n + 1, holder: holder.clone(), lo, hi }, next);
                            self.top = self.goal(Goal::One(*q, Sub::Span(holder, lo, lo)), n);
                            true
                        }
                    } else if n >= *most {
                        false
                    } else {
                        // A piece that takes nothing would help nobody while something is left.
                        self.choose(next, Alt::Piece { p, n, holder, lo, hi, k: a.max(1), max: b.min(hi - lo) })
                    }
                }
                Goal::Key { p, i, holder } => i as usize >= prog.elements(p).0.len() || self.choose(next, Alt::Key { p, i, holder, k: 0 }),
            };
            if !ok && !self.retry() {
                return Ev::Fail;
            }
        }
    }
    fn one(&mut self, prog: &Prog, p: u32, v: Sub, next: u32) -> bool {
        match &prog.nodes[p as usize] {
            P::Lit(e) => match v.items() {
                [x] if x == e => true,
                [x] => match meets(e, x) {
                    Some(v) => {
                        self.near = true;
                        if self.lenient {
                            self.same.extend(v);
                        }
                        self.lenient
                    }
                    None => false,
                },
                _ => false,
            },
            P::Blank(h) => matches!(v.items(), [x] if h.as_ref().is_none_or(|h| view::head(x) == h)),
            P::Seq(lo, h) => {
                let v = v.items();
                v.len() >= *lo as usize
                    && h.as_ref().is_none_or(|h| {
                        work::spend(v.len() as u64);
                        v.iter().all(|x| view::head(x) == h)
                    })
            }
            P::Bind(s, q) => {
                // Most often the inside is a plain blank: decide it here.
                if let (P::Blank(None), [_]) = (&prog.nodes[*q as usize], v.items()) {
                    return self.bind(*s, v);
                }
                let n = self.goal(Goal::Bind(*s, v.clone()), next);
                self.top = self.goal(Goal::One(*q, v), n);
                true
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
            P::Except(not, ..) => {
                let k = self.choices.len() as u32;
                self.later(next, Alt::Not { p, v: v.clone() });
                (self.near, self.lenient) = (false, false);
                let n = self.goal(Goal::Not(k), NIL);
                self.top = self.goal(Goal::One(*not, v), n);
                true
            }
            P::Opt(q, d) if v.items().is_empty() => match d {
                Some(d) => {
                    self.top = self.goal(Goal::Absent(*q, d.clone()), next);
                    true
                }
                None => false,
            },
            P::Opt(q, _) | P::Order(q, _) => {
                self.top = self.goal(Goal::One(*q, v), next);
                true
            }
            P::Rep(q, lo, hi) => {
                let (h, a, b) = v.held();
                let n = b - a;
                if prog.arity[*q as usize] != (1, 1) {
                    self.top = self.goal(Goal::Again { p, n: 0, holder: h, lo: a, hi: b }, next);
                    return true;
                }
                if n < *lo || n > *hi {
                    return false;
                }
                work::spend(8 * n as u64);
                for x in h.args()[a as usize..b as usize].iter().rev() {
                    self.top = self.goal(Goal::One(*q, Sub::One(x.clone())), self.top);
                }
                true
            }
            P::Row(_) => {
                let (h, a, b) = v.held();
                self.top = self.goal(Goal::Args { p, i: 0, holder: h, lo: a, hi: b, from: None }, next);
                true
            }
            P::Loose(_) => {
                let rest = Arc::new(v.items().to_vec());
                work::spend(rest.len() as u64);
                self.top = self.goal(Goal::Bag { p, i: 0, rest, open: None }, next);
                true
            }
            P::Options => {
                let mut todo: Vec<&Expr> = v.items().iter().collect();
                while let Some(x) = todo.pop() {
                    work::spend(2);
                    match x.head_sym() {
                        Some(sym::RULE | sym::RULE_DELAYED) if x.len() == 2 => {}
                        Some(sym::LIST | sym::ASSOCIATION) => todo.extend(x.args()),
                        _ => return false,
                    }
                }
                true
            }
            P::Keys(_) => {
                let [x] = v.items() else { return false };
                work::spend(x.len() as u64);
                if !matches!(x.head_sym(), Some(sym::LIST | sym::ASSOCIATION)) || !x.args().iter().all(|r| matches!(r.head_sym(), Some(sym::RULE | sym::RULE_DELAYED)) && r.len() == 2) {
                    return false;
                }
                self.top = self.goal(Goal::Key { p, i: 0, holder: x.clone() }, next);
                true
            }
            P::Call { head, args, how } => {
                let [e] = v.items() else { return false };
                let e = e.clone();
                self.call(prog, p, *head, args, *how, e, next)
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn call(&mut self, prog: &Prog, p: u32, head: u32, args: &[u32], how: How, e: Expr, next: u32) -> bool {
        let lit = if let P::Lit(h) = &prog.nodes[head as usize] { Some(h) } else { None };
        let part = std::mem::take(&mut self.part);
        let seen = match lit {
            Some(h) => view::call(&e, h),
            None => (!view::is_atom(&e)).then(|| view::grouped(&e)),
        };
        let e = match (seen, lit) {
            (Some(e), _) => {
                if part && how.flat && e.len() > 1 && !args.is_empty() {
                    self.later(next, Alt::Part { p, e: e.clone(), s: 0 });
                }
                e
            }
            // x matches a_. x^n_. through the default values.
            (None, Some(h)) if how.one && prog.defaults(args) => Expr::apply(h.clone(), vec![e]),
            _ => return false,
        };
        let n = e.len() as u32;
        let body = if how.orderless { Goal::Bag { p, i: 0, rest: Arc::new(e.args().to_vec()), open: None } } else { Goal::Args { p, i: 0, holder: e.clone(), lo: 0, hi: n, from: None } };
        work::spend(n as u64);
        self.top = self.goal(body, next);
        if lit.is_none() {
            self.top = self.goal(Goal::One(head, Sub::One(e.head().clone())), self.top);
        }
        true
    }
}
/// Element `q` of `p` takes `items`. `None`: it cannot be left out.
fn element(prog: &Prog, p: u32, q: u32, items: &[Expr], wrap: bool, span: impl FnOnce() -> Sub) -> Option<Goal> {
    if let (P::Opt(q, d), []) = (&prog.nodes[q as usize], items) {
        return Some(Goal::Absent(*q, d.clone()?));
    }
    if items.is_empty() || prog.arity[q as usize].1 != 1 {
        return Some(Goal::One(q, span()));
    }
    Some(Goal::One(q, Sub::One(match items {
        [x] if !wrap => x.clone(),
        v => view::joined(prog.head_of(p), v),
    })))
}
/// Does `x` differ from `e` only where `e` has a number and `x` a name? These places. In a sum or a product, whose terms stand
/// in an order that depends on what they are, what both have is left out first.
pub(crate) fn meets(e: &Expr, x: &Expr) -> Option<Pairs> {
    let (mut out, mut todo) = (vec![], vec![(e.clone(), x.clone())]);
    while let Some((e, x)) = todo.pop() {
        if e == x {
            continue;
        }
        if view::is_number(&e) && x.as_sym().is_some() {
            out.push((e, x));
            continue;
        }
        if x.bloom() == 0 || view::is_atom(&e) || view::is_atom(&x) || e.len() != x.len() || e.head() != x.head() || !work::spend(e.len() as u64) {
            return None;
        }
        let (e, x) = (view::grouped(&e), view::grouped(&x));
        let own = |e: &Expr, x: &Expr| (0..e.len()).filter_map(|k| e.at(k)).filter(|a| !x.args().contains(a)).collect::<Vec<Expr>>();
        let (a, b) = if e.len() < 50 && matches!(e.head_sym(), Some(sym::PLUS | sym::TIMES)) { (own(&e, &x), own(&x, &e)) } else { ((0..e.len()).filter_map(|k| e.at(k)).collect(), x.args().to_vec()) };
        if a.len() != b.len() {
            return None;
        }
        todo.extend(a.into_iter().zip(b));
    }
    Some(out)
}
/// What `prog` would need to match `e`: in each of these lists all pairs have to be the same.
fn would(prog: &Arc<Prog>, e: &Expr) -> Vec<Pairs> {
    let mut m = Matcher::default();
    let mut out = vec![];
    m.start(prog, e, false);
    m.lenient = true;
    let mut ev = m.run();
    loop {
        ev = match ev {
            Ev::Fail => return out,
            // A test that cannot be asked about these values may be true.
            Ev::Ask(_) => m.answer(true),
            Ev::Match => {
                out.push(std::mem::take(&mut m.same));
                m.back()
            }
        }
    }
}
