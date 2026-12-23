//! The evaluator against another one that remembers nothing: no caches, no slots, no search order worked out beforehand.
//! It walks through the expression as the description of the language says, puts values in place of names by copying, and
//! looks at every definition and every match again each time. Both run the same random programs and must agree.
//!
//! Arithmetic and comparisons of finished arguments are taken from a kernel without definitions: they are tested elsewhere.
mod matcher;
use matcher::{every, Ask, Env, FLAT, ONE, ORDERLESS};
use quod_expr::{flag, parse, sym, Expr, Sym};
use quod_kernel::{session, Kernel, Kind};
use quod_num::work::Limits;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering::{self, *};
use std::collections::HashMap;

enum Stop {
    Break,
    Continue,
    Return(Expr),
    Throw(Expr, Option<Expr>),
    /// The program is wrong.
    Bad,
    /// It takes too long, and nothing is compared.
    Long,
}
type V = Result<Expr, Stop>;
#[derive(Clone)]
struct Def {
    lhs: Expr,
    conds: Vec<Expr>,
    rhs: Expr,
}
#[derive(Clone, Default)]
struct About {
    own: Option<Expr>,
    down: Vec<Def>,
    up: Vec<Def>,
    sub: Vec<Def>,
    attrs: Vec<String>,
}
struct World {
    all: RefCell<HashMap<Sym, About>>,
    steps: Cell<u32>,
    depth: Cell<u32>,
    names: Cell<u32>,
    writes: Cell<u32>,
    /// Loops and `Block`s that are running.
    inside: Cell<u32>,
    helper: RefCell<Kernel>,
}
fn call(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
fn name(e: &Expr) -> &'static str {
    e.head_sym().map_or("", |s| s.name())
}
/// Names bound by a scope or a rule for its other arguments.
fn bound(e: &Expr) -> Vec<Sym> {
    let of = |l: &Expr| -> Vec<Sym> {
        let one = |x: &Expr| x.as_sym().or_else(|| x.args().first()?.as_sym());
        if l.is_list() { l.args().iter().filter_map(one).collect() } else { l.as_sym().into_iter().collect() }
    };
    match (name(e), e.args()) {
        ("Function", [_]) => vec![],
        ("Function", [l, ..]) | ("Module" | "With", [l, _]) => of(l),
        ("SetDelayed" | "RuleDelayed", [l, _]) | ("TagSetDelayed", [_, l, _]) => {
            let mut v = vec![];
            l.visit(&mut |t| {
                v.extend(t.args_if(sym::PATTERN).and_then(|a| a[0].as_sym()));
                true
            });
            v
        }
        _ => vec![],
    }
}
/// A sequence stays in one piece in these.
fn together(e: &Expr) -> bool {
    matches!(name(e), "Set" | "SetDelayed" | "TagSetDelayed" | "Rule" | "RuleDelayed")
}
fn mentions(e: &Expr, s: Sym) -> bool {
    e.any(&mut |t| t.as_sym() == Some(s))
}
fn holds(a: &[String], k: usize) -> bool {
    a.iter().any(|a| match a.as_str() {
        "HoldAll" | "HoldAllComplete" => true,
        "HoldFirst" => k == 0,
        "HoldRest" => k > 0,
        _ => false,
    })
}
impl World {
    fn new() -> World {
        let mut helper = session();
        helper.input("SetAttributes[sorted,Orderless]").unwrap().value().unwrap();
        World { all: Default::default(), steps: Cell::new(0), depth: Cell::new(0), names: Cell::new(0), writes: Cell::new(0), inside: Cell::new(0), helper: RefCell::new(helper) }
    }
    fn fresh(&self, s: Sym) -> Sym {
        self.names.set(self.names.get() + 1);
        Sym::new(&format!("{}${}", s.name().split('$').next().unwrap(), 1000 + self.names.get()))
    }
    fn attrs(&self, s: Sym) -> Vec<String> {
        let own = self.all.borrow().get(&s).map_or(vec![], |d| d.attrs.clone());
        let v: &[&str] = match s.name() {
            "Set" | "Increment" | "Decrement" | "PreIncrement" | "PreDecrement" | "AddTo" | "TimesBy" | "Catch" => &["HoldFirst"],
            "If" | "Switch" | "RuleDelayed" => &["HoldRest"],
            "SetDelayed" | "TagSetDelayed" | "UpSetDelayed" | "Hold" | "Function" | "Module" | "With" | "Block" | "CompoundExpression" | "And" | "Or" | "Which" | "While" | "For" | "Do" | "Table" | "Sum" | "Product" | "Clear" | "Unset" => &["HoldAll"],
            "Plus" | "Times" | "Power" | "Subtract" => &["Listable"],
            _ => &[],
        };
        own.into_iter().chain(v.iter().map(|s| s.to_string())).collect()
    }
    /// What a kernel without definitions makes of it.
    fn plain(&self, e: &Expr) -> V {
        let r = self.helper.borrow_mut().answer(e, Limits { units: Some(1_000_000), ..Default::default() });
        r.value().cloned().map_err(|r| if r.kind == Kind::Budget { Stop::Long } else { Stop::Bad })
    }
    /// Values in place of names. Names bound inside are renamed if a value mentions them.
    fn put(&self, e: &Expr, m: &Env) -> Expr {
        if m.is_empty() {
            return e.clone();
        }
        if let Some(s) = e.as_sym() {
            return match m.iter().find(|x| x.0 == s) {
                Some((_, v)) if v.len() == 1 => v[0].clone(),
                Some((_, v)) => Expr::of(sym::SEQUENCE, v.clone()),
                None => e.clone(),
            };
        }
        if e.is_atom() {
            return e.clone();
        }
        let b = bound(e);
        if b.is_empty() {
            let mut a = vec![];
            let whole = together(e);
            for x in e.args() {
                match m.iter().find(|b| Some(b.0) == x.as_sym()) {
                    Some((_, v)) if !whole => a.extend(v.iter().cloned()),
                    _ => a.push(self.put(x, m)),
                }
            }
            return Expr::apply(self.put(e.head(), m), a);
        }
        let inner: Env = m.iter().filter(|x| !b.contains(&x.0) && mentions(e, x.0)).cloned().collect();
        let mut new: Env = vec![];
        for s in b {
            if inner.iter().any(|x| x.1.iter().any(|v| mentions(v, s))) {
                new.push((s, vec![Expr::symbol(self.fresh(s))]));
            }
        }
        // First the new names, everywhere but in the initial values.
        let (l, rest) = (&e.args()[0], &e.args()[1..]);
        let raw = |x: &Expr| new.iter().fold(x.clone(), |x, (s, t)| x.subst_raw(&Expr::symbol(*s), &t[0]));
        let first = if l.is_list() && name(e) != "Function" && !["SetDelayed", "RuleDelayed", "TagSetDelayed"].contains(&name(e)) {
            Expr::list(l.args().iter().map(|x| match x.args() {
                [n, v] => Expr::apply(x.head().clone(), vec![raw(n), self.put(v, m)]),
                _ => raw(x),
            }).collect())
        } else if name(e) == "Function" {
            raw(l)
        } else {
            self.put(&raw(l), &inner)
        };
        let out = |x: &Expr| self.put(&raw(x), &inner);
        Expr::apply(e.head().clone(), std::iter::once(first).chain(rest.iter().map(out)).collect())
    }
    /// The matches of `p`, with tests evaluated here. All tests are evaluated, also those that nobody would ask after the
    /// first match, so programs with tests that do something are not compared.
    fn every(&self, p: &Expr, e: &Expr) -> Result<Vec<Env>, Stop> {
        let how = |h: &Expr| {
            let a = h.as_sym().map_or(vec![], |s| self.attrs(s));
            let has = |s: &str| a.iter().any(|a| a == s);
            has("Flat") as u32 * FLAT + has("Orderless") as u32 * ORDERLESS + has("OneIdentity") as u32 * ONE
        };
        let (writes, stopped) = (self.writes.get(), Cell::new(false));
        let holds = |t: &Expr, env: &Env| self.ev(&self.put(t, env)).map_or_else(|_| stopped.replace(true), |v| v.is(sym::TRUE));
        let v = every(p, std::slice::from_ref(e), &vec![], &Ask { how: &how, holds: &holds });
        if stopped.get() || writes != self.writes.get() { Err(Stop::Long) } else { Ok(v) }
    }
    fn matches(&self, p: &Expr, e: &Expr) -> Result<bool, Stop> {
        Ok(!self.every(p, e)?.is_empty())
    }
    fn ev(&self, e: &Expr) -> V {
        self.steps.set(self.steps.get() + 1);
        if self.steps.get() > 6000 || e.leaves() > 2000 || self.depth.get() > 60 {
            return Err(Stop::Long);
        }
        if let Some(s) = e.as_sym() {
            let own = self.all.borrow().get(&s).and_then(|d| d.own.clone());
            return own.map_or(Ok(e.clone()), |v| self.body(&v));
        }
        if e.is_atom() {
            return Ok(e.clone());
        }
        self.depth.set(self.depth.get() + 1);
        let r = self.call(e);
        self.depth.set(self.depth.get() - 1);
        r
    }
    fn call(&self, e: &Expr) -> V {
        let h = self.ev(e.head())?;
        let attrs = match (name(&h), h.args()) {
            ("Function", [_, _, a]) => vec![a.to_string()],
            _ => h.as_sym().map_or(vec![], |s| self.attrs(s)),
        };
        let has = |s: &str| attrs.iter().any(|a| a == s);
        let (mut a, writes) = (vec![], self.writes.get());
        for (k, x) in e.args().iter().enumerate() {
            let y = match () {
                _ if !holds(&attrs, k) => self.ev(x)?,
                _ if name(x) == "Evaluate" => self.ev(&x.args()[0])?,
                _ => x.clone(),
            };
            match y.args_if(sym::SEQUENCE) {
                Some(v) if !together(e) => a.extend_from_slice(v),
                _ => a.push(y),
            }
        }
        if name(&h) == "Function" {
            return self.function(&h, a);
        }
        if has("Listable") {
            if let Some(n) = a.iter().find(|x| x.is_list()).map(|x| x.len()) {
                if a.iter().any(|x| x.is_list() && x.len() != n) {
                    return Err(Stop::Bad);
                }
                let row = |k: usize| Expr::apply(h.clone(), a.iter().map(|x| if x.is_list() { x.at(k).unwrap() } else { x.clone() }).collect());
                return self.ev(&Expr::list((0..n).map(row).collect()));
            }
        }
        if has("Flat") {
            a = a.into_iter().flat_map(|x| if *x.head() == h { x.args().to_vec() } else { vec![x] }).collect();
        }
        if has("Orderless") {
            a = self.helper.borrow_mut().answer(&call("sorted", a), Limits::default()).value().unwrap().args().to_vec();
        }
        let e = Expr::apply(h.clone(), a.clone());
        for x in &a {
            let of = |p: fn(&About) -> &Vec<Def>, s: Option<Sym>| s.and_then(|s| self.all.borrow().get(&s).map(|d| World::sorted(p(d)))).unwrap_or_default();
            if let Some(v) = self.rules(&of(|d| &d.up, x.as_sym().or(x.head_sym())), &e)? {
                return Ok(v);
            }
        }
        let mut base = &h;
        while !base.is_atom() {
            base = base.head();
        }
        let defs = base.as_sym().and_then(|s| self.all.borrow().get(&s).map(|d| if h.is_atom() { World::sorted(&d.down) } else { World::sorted(&d.sub) })).unwrap_or_default();
        if let Some(v) = self.rules(&defs, &e)? {
            return Ok(v);
        }
        let v = self.built_in(name(&e), &a, &e)?;
        // `c + (c = 5)`: the first argument has another value now. Whether it is looked at once more is not settled.
        if v == e && writes != self.writes.get() && has("Listable") { Err(Stop::Long) } else { Ok(v) }
    }
    fn function(&self, f: &Expr, a: Vec<Expr>) -> V {
        let body = match f.args() {
            [b] => {
                let mut m = vec![];
                for k in 1..=3 {
                    m.push((Sym::new(&format!("SlotSequence{k}")), a.get(k - 1..).unwrap_or(&[]).to_vec()));
                    m.extend(a.get(k - 1).map(|x| (Sym::new(&format!("Slot{k}")), vec![x.clone()])));
                }
                self.put(&slots(b), &m)
            }
            [_, b, ..] => {
                let names = bound(f);
                if a.len() < names.len() {
                    return Err(Stop::Bad);
                }
                self.put(b, &names.into_iter().zip(a).map(|(n, v)| (n, vec![v])).collect())
            }
            _ => return Err(Stop::Bad),
        };
        self.body(&body)
    }
    fn body(&self, b: &Expr) -> V {
        match self.ev(b) {
            Err(Stop::Return(v)) => Ok(v),
            r => r,
        }
    }
    fn rules(&self, defs: &[Def], e: &Expr) -> Result<Option<Expr>, Stop> {
        for d in defs {
            let p = d.conds.iter().fold(d.lhs.clone(), |p, c| Expr::fn2(sym::CONDITION, p, c.clone()));
            if let Some(m) = self.every(&p, e)?.first() {
                return self.body(&self.put(&d.rhs, m)).map(Some);
            }
        }
        Ok(None)
    }
    fn edit<T>(&self, s: Sym, f: impl FnOnce(&mut About) -> T) -> T {
        self.writes.set(self.writes.get() + 1);
        f(self.all.borrow_mut().entry(s).or_default())
    }
    fn set(&self, l: &Expr, r: &Expr, tag: Option<Sym>) -> Result<(), Stop> {
        if let Some(s) = l.as_sym() {
            self.edit(s, |d| d.own = Some(r.clone()));
            return Ok(());
        }
        if l.is_list() {
            if !r.is_list() || r.len() != l.len() {
                return Err(Stop::Bad);
            }
            return (0..l.len()).try_for_each(|k| self.set(&l.at(k).unwrap(), &r.at(k).unwrap(), tag));
        }
        let (mut l, mut r, mut conds) = (l.clone(), r.clone(), vec![]);
        while let Some([x, c]) = l.clone().args_if(sym::CONDITION) {
            conds.push(c.clone());
            l = x.clone();
        }
        while let Some([x, c]) = r.clone().args_if(sym::CONDITION) {
            conds.push(c.clone());
            r = x.clone();
        }
        let l = self.left(&l)?;
        if tag.is_some_and(|t| !l.args().iter().any(|x| x.as_sym().or(x.head_sym()) == Some(t))) {
            return Err(Stop::Bad);
        }
        let (s, place): (Sym, fn(&mut About) -> &mut Vec<Def>) = match tag {
            Some(t) => (t, |d| &mut d.up),
            None if l.head().is_atom() => (l.head_sym().unwrap(), |d| &mut d.down),
            None => (l.head().head_sym().unwrap(), |d| &mut d.sub),
        };
        let new = Def { lhs: l, conds, rhs: r };
        self.edit(s, |d| {
            let v = place(d);
            match v.iter().position(|o| shape(o) == shape(&new)) {
                Some(k) => v[k] = new,
                None => v.push(new),
            }
        });
        Ok(())
    }
    /// The arguments on the left of a definition are evaluated if the function evaluates them, and the call itself is not.
    fn left(&self, l: &Expr) -> V {
        let attrs = l.head().as_sym().map_or(vec![], |s| self.attrs(s));
        let a = l.args().iter().enumerate().map(|(k, x)| if holds(&attrs, k) { Ok(x.clone()) } else { self.ev(x) }).collect::<Result<Vec<_>, _>>()?;
        Ok(Expr::apply(if l.head().is_atom() { l.head().clone() } else { self.left(l.head())? }, a))
    }
    /// The definitions in the order in which they are tried.
    fn sorted(v: &[Def]) -> Vec<Def> {
        let mut v = v.to_vec();
        let plain = |d: &Def| d.lhs.flags() & flag::PATTERN == 0 && d.conds.is_empty();
        let mut out: Vec<Def> = v.iter().filter(|d| plain(d)).cloned().collect();
        v.retain(|d| !plain(d));
        while !v.is_empty() {
            let k = (0..v.len()).find(|k| !v.iter().any(|o| before(o, &v[*k]))).unwrap();
            out.push(v.remove(k));
        }
        out
    }
    fn block(&self, names: &[Sym], f: impl FnOnce() -> V) -> V {
        let old: Vec<(Sym, Option<About>)> = names.iter().map(|s| (*s, self.all.borrow_mut().remove(s))).collect();
        self.inside.set(self.inside.get() + 1);
        let r = f();
        self.inside.set(self.inside.get() - 1);
        for (s, d) in old {
            self.all.borrow_mut().remove(&s);
            if let Some(d) = d {
                self.all.borrow_mut().insert(s, d);
            }
        }
        r
    }
    fn range(&self, it: &Expr) -> Result<(Option<Sym>, Vec<Expr>), Stop> {
        let ints = |from: i64, to: i64, by: i64| (0..).map(|k| from + k * by).take_while(|x| if by > 0 { *x <= to } else { *x >= to }).map(Expr::from).collect();
        let num = |e: &Expr| self.ev(e)?.as_i64().ok_or(Stop::Bad);
        Ok(match it.args() {
            // `Do[x, 3]`
            [] => (None, ints(1, it.as_i64().ok_or(Stop::Long)?, 1)),
            [n] => (None, ints(1, num(n)?, 1)),
            [v, n] => {
                let (s, n) = (v.as_sym(), self.ev(n)?);
                (s, if n.is_list() { n.args().to_vec() } else { ints(1, n.as_i64().ok_or(Stop::Bad)?, 1) })
            }
            [v, a, b] => (v.as_sym(), ints(num(a)?, num(b)?, 1)),
            [v, a, b, c] => (v.as_sym(), ints(num(a)?, num(b)?, num(c)?)),
            _ => return Err(Stop::Bad),
        })
    }
    fn repeat(&self, h: &str, body: &Expr, its: &[Expr], inner: bool) -> V {
        let Some((it, rest)) = its.split_first() else { return self.ev(body) };
        let (s, v) = self.range(it)?;
        let run = || {
            let mut out = vec![];
            for x in v {
                if let Some(s) = s {
                    self.edit(s, |d| d.own = Some(x));
                }
                match self.repeat(h, body, rest, true) {
                    Ok(v) => out.push(v),
                    Err(Stop::Continue) if rest.is_empty() => out.push(Expr::null()),
                    Err(Stop::Break) if h == "Do" && !inner => break,
                    Err(s) => return Err(s),
                }
            }
            match h {
                "Do" => Ok(Expr::null()),
                "Table" => Ok(Expr::list(out)),
                "Sum" => self.ev(&Expr::of(sym::PLUS, out)),
                _ => self.ev(&Expr::of(sym::TIMES, out)),
            }
        };
        match s {
            Some(s) => self.block(&[s], run),
            None => run(),
        }
    }
    /// Everything, the outer parts first; what was replaced is not looked into.
    fn replace(&self, e: &Expr, rules: &[Expr]) -> V {
        for r in rules {
            if let Some(m) = self.every(&r.args()[0], e)?.first() {
                return Ok(self.put(&r.args()[1], m));
            }
        }
        if e.is_atom() {
            return Ok(e.clone());
        }
        Ok(Expr::apply(self.replace(e.head(), rules)?, e.args().iter().map(|x| self.replace(x, rules)).collect::<Result<_, _>>()?))
    }
    fn built_in(&self, h: &str, a: &[Expr], e: &Expr) -> V {
        let null = || Ok(Expr::null());
        let free = |x: &Expr| x.as_sym().map_or(matches!(name(x), "Map" | "Cases" | "Count" | "DeleteCases" | "MemberQ"), |s| ![sym::NULL, sym::TRUE, sym::FALSE].contains(&s));
        let branch = |x: &Expr| matches!(name(x), "If" | "Which" | "Switch");
        match (h, a) {
            ("Sequence", [x]) => Ok(x.clone()),
            ("Hold" | "List" | "Function" | "Rule" | "RuleDelayed" | "Sequence" | "Pattern" | "Blank" | "Condition", _) => Ok(e.clone()),
            ("ReleaseHold", [x]) => self.ev(&if name(x) == "Hold" { Expr::of(sym::SEQUENCE, x.args().to_vec()) } else { x.clone() }),
            ("Evaluate", _) => self.ev(&Expr::of(sym::SEQUENCE, a.to_vec())),
            ("CompoundExpression", _) => a.iter().try_fold(Expr::null(), |_, x| self.ev(x)),
            ("If", [t, y, rest @ ..]) => match () {
                _ if t.is(sym::TRUE) => self.ev(y),
                _ if t.is(sym::FALSE) => rest.first().map_or_else(null, |n| self.ev(n)),
                _ => rest.get(1).map_or_else(|| self.open(e), |u| self.ev(u)),
            },
            ("Which", _) if a.len() % 2 != 0 => Err(Stop::Bad),
            ("Which", _) => {
                for (k, x) in a.chunks(2).enumerate() {
                    let t = self.ev(&x[0])?;
                    if t.is(sym::TRUE) {
                        return self.ev(&x[1]);
                    }
                    if !t.is(sym::FALSE) {
                        return self.open(&call("Which", std::iter::once(t).chain(a[2 * k + 1..].iter().cloned()).collect()));
                    }
                }
                null()
            }
            ("Switch", [_, rest @ ..]) if rest.len() % 2 != 0 => Err(Stop::Bad),
            ("Switch", [x, rest @ ..]) => {
                for q in rest.chunks(2) {
                    if self.matches(&self.ev(&q[0])?, x)? {
                        return self.ev(&q[1]);
                    }
                }
                self.open(e)
            }
            ("And" | "Or", _) => {
                let (end, mut left) = (h == "Or", vec![]);
                for x in a {
                    let v = self.ev(x)?;
                    if v == Expr::bool(end) {
                        return Ok(v);
                    }
                    if !v.is(sym::TRUE) && !v.is(sym::FALSE) {
                        left.push(v);
                    }
                }
                self.plain(&call(h, left))
            }
            ("While", [t, b]) => self.round(None, t, b),
            ("For", [s, t, next, b]) => {
                self.ev(s)?;
                self.round(Some(next), t, b)
            }
            ("Do" | "Table" | "Sum" | "Product", [b, its @ ..]) => self.repeat(h, b, its, false),
            ("Module", [l, b]) => {
                let mut m: Env = vec![];
                for x in l.args() {
                    let s = x.as_sym().or_else(|| x.args()[0].as_sym()).unwrap();
                    let t = self.fresh(s);
                    if let [_, v] = x.args() {
                        let v = self.ev(v)?;
                        self.edit(t, |d| d.own = Some(v));
                    }
                    m.push((s, vec![Expr::symbol(t)]));
                }
                self.ev(&self.put(b, &m))
            }
            ("With", [l, b]) => {
                let m = l.args().iter().map(|x| Ok((x.args()[0].as_sym().unwrap(), vec![self.ev(&x.args()[1])?]))).collect::<Result<Env, Stop>>()?;
                self.ev(&self.put(b, &m))
            }
            ("Block", [l, b]) => {
                let mut v = vec![];
                for x in l.args() {
                    v.push((x.as_sym().or_else(|| x.args()[0].as_sym()).unwrap(), x.args().get(1).map(|v| self.ev(v)).transpose()?));
                }
                self.block(&v.iter().map(|x| x.0).collect::<Vec<_>>(), || {
                    v.into_iter().for_each(|(s, v)| self.edit(s, |d| d.own = v));
                    self.ev(b)
                })
            }
            ("Set", [l, r]) => self.set(l, r, None).map(|_| r.clone()),
            ("SetDelayed", [l, r]) => self.set(l, r, None).and_then(|_| null()),
            ("TagSetDelayed", [s, l, r]) => self.set(l, r, s.as_sym()).and_then(|_| null()),
            ("Clear" | "Unset", _) => {
                for s in a.iter().filter_map(|x| x.as_sym()) {
                    self.edit(s, |d| *d = if h == "Clear" { About { attrs: d.attrs.clone(), ..Default::default() } } else { About { own: None, ..d.clone() } });
                }
                null()
            }
            ("SetAttributes" | "ClearAttributes", [f, x]) => {
                // The helper must leave alone what is held.
                self.plain(e)?;
                self.edit(f.as_sym().ok_or(Stop::Bad)?, |d| {
                    d.attrs.retain(|a| *a != x.to_string());
                    if h == "SetAttributes" {
                        d.attrs.push(x.to_string());
                    }
                });
                null()
            }
            ("Increment" | "Decrement" | "PreIncrement" | "PreDecrement" | "AddTo" | "TimesBy", [x, by @ ..]) => {
                let s = x.as_sym().filter(|s| self.all.borrow().get(s).is_some_and(|d| d.own.is_some())).ok_or(Stop::Bad)?;
                let old = self.ev(x)?;
                let by = by.first().cloned().unwrap_or(Expr::from(if h.ends_with("Decrement") { -1 } else { 1 }));
                let new = self.ev(&Expr::fn2(if h == "TimesBy" { sym::TIMES } else { sym::PLUS }, old.clone(), by))?;
                self.edit(s, |d| d.own = Some(new.clone()));
                Ok(if ["Increment", "Decrement"].contains(&h) { old } else { new })
            }
            ("Break", []) => Err(Stop::Break),
            ("Continue", []) => Err(Stop::Continue),
            ("Return", [v]) => Err(Stop::Return(v.clone())),
            ("Throw", [v]) => Err(Stop::Throw(v.clone(), None)),
            ("Throw", [v, t]) => Err(Stop::Throw(v.clone(), Some(t.clone()))),
            ("Catch", [x]) => match self.ev(x) {
                Err(Stop::Throw(v, None)) => Ok(v),
                r => r,
            },
            ("Catch", [x, p]) => match self.ev(x) {
                Err(Stop::Throw(v, Some(t))) => if self.matches(p, &t)? { Ok(v) } else { Err(Stop::Throw(v, Some(t))) },
                r => r,
            },
            // docs/FOUNDATION.md: nothing is said about an `If` that is still open, nor about the elements of a name without
            // a value, which may be a list some day.
            ("Map" | "MatchQ" | "Cases" | "Count" | "DeleteCases" | "MemberQ" | "FreeQ", _) if a.iter().any(branch) => Ok(e.clone()),
            ("Map", [_, x]) if free(x) => Ok(e.clone()),
            ("Map", [f, l]) if !l.is_atom() => self.ev(&Expr::apply(l.head().clone(), l.args().iter().map(|x| Expr::apply(f.clone(), vec![x.clone()])).collect())),
            ("Map", [_, x]) => Ok(x.clone()),
            ("Cases" | "Count" | "DeleteCases" | "MemberQ", [x, _]) if free(x) => Ok(e.clone()),
            ("MatchQ", [x, p]) => Ok(Expr::bool(self.matches(p, x)?)),
            ("Cases", [x, r]) if name(r) == "RuleDelayed" || name(r) == "Rule" => {
                let v: Vec<Vec<Env>> = x.args().iter().map(|x| self.every(&r.args()[0], x)).collect::<Result<_, _>>()?;
                self.ev(&Expr::list(v.iter().filter_map(|v| v.first()).map(|m| self.put(&r.args()[1], m)).collect()))
            }
            ("DeleteCases", [x, _]) if x.is_atom() => Ok(x.clone()),
            ("Cases" | "DeleteCases", [x, p]) => {
                let mut v = vec![];
                for x in x.args() {
                    v.extend((self.matches(p, x)? == (h == "Cases")).then(|| x.clone()));
                }
                Ok(if h == "Cases" { Expr::list(v) } else { self.ev(&Expr::apply(x.head().clone(), v))? })
            }
            ("Count", [x, p]) => {
                let v = x.args().iter().map(|x| self.matches(p, x)).collect::<Result<Vec<_>, _>>()?;
                Ok(Expr::from(v.into_iter().filter(|x| *x).count() as i64))
            }
            ("MemberQ", [x, p]) => Ok(Expr::bool(x.args().iter().map(|x| self.matches(p, x)).collect::<Result<Vec<_>, _>>()?.contains(&true))),
            ("FreeQ", [x, p]) => {
                let mut v = vec![];
                x.visit(&mut |t| {
                    v.push(self.matches(p, t));
                    true
                });
                Ok(Expr::bool(!v.into_iter().collect::<Result<Vec<_>, _>>()?.contains(&true)))
            }
            ("ReplaceAll", [x, r]) => self.ev(&self.replace(x, if r.is_list() { r.args() } else { &a[1..] })?),
            ("ReplaceRepeated", [x, r]) => {
                let mut x = x.clone();
                loop {
                    let y = self.ev(&self.replace(&x, if r.is_list() { r.args() } else { &a[1..] })?)?;
                    if x == y {
                        return Ok(x);
                    }
                    x = y;
                }
            }
            ("Plus" | "Times" | "Power" | "Subtract" | "Minus" | "Divide" | "Less" | "Greater" | "LessEqual" | "GreaterEqual" | "Equal" | "Unequal" | "SameQ" | "UnsameQ" | "Length" | "Part" | "EvenQ" | "Not" | "Head", _) => {
                let v = self.plain(e)?;
                if v == *e { Ok(v) } else { self.ev(&v) }
            }
            // A sequence brought more arguments than there may be. Some functions could take them, and this one does not know.
            ("Throw" | "Catch" | "Return" | "Map" | "MatchQ" | "Cases" | "Count" | "DeleteCases" | "MemberQ" | "FreeQ" | "ReplaceAll" | "ReplaceRepeated", _) => Err(Stop::Long),
            _ => Ok(e.clone()),
        }
    }
    /// An `If` that cannot be decided. In a loop or a `Block` its branches take the values of the names there with them,
    /// see docs/FOUNDATION.md, and here they do not.
    fn open(&self, e: &Expr) -> V {
        if self.inside.get() > 0 { Err(Stop::Long) } else { Ok(e.clone()) }
    }
    fn round(&self, next: Option<&Expr>, t: &Expr, b: &Expr) -> V {
        while self.ev(t)?.is(sym::TRUE) {
            match self.ev(b) {
                Ok(_) | Err(Stop::Continue) => {}
                Err(Stop::Break) => break,
                Err(s) => return Err(s),
            }
            next.map(|n| self.ev(n)).transpose()?;
        }
        Ok(Expr::null())
    }
}
/// Names in place of `#1` and the others in the body of a function. Functions inside have their own.
fn slots(e: &Expr) -> Expr {
    match (name(e), e.args()) {
        ("Slot" | "SlotSequence", [k]) => Expr::sym(&format!("{}{k}", name(e))),
        ("Function", [_]) => e.clone(),
        _ if e.is_atom() => e.clone(),
        _ => Expr::apply(slots(e.head()), e.args().iter().map(slots).collect()),
    }
}
/// The left side and its conditions with other names.
fn shape(d: &Def) -> Vec<Expr> {
    let names = bound(&call("SetDelayed", vec![d.lhs.clone(), Expr::null()]));
    std::iter::once(&d.lhs).chain(&d.conds).map(|e| names.iter().enumerate().fold(e.clone(), |e, (k, s)| e.subst_raw(&Expr::symbol(*s), &Expr::sym(&format!("shape{k}"))))).collect()
}
/// Is everything that `a` matches matched by `b`? Only for the forms that the programs below use.
fn compare(a: &Expr, b: &Expr) -> Option<Ordering> {
    let strip = |p: &Expr| {
        let (mut p, mut test) = (p.clone(), false);
        loop {
            p = match (name(&p), p.args()) {
                ("Pattern", [_, q]) => q.clone(),
                ("Condition" | "PatternTest", [q, _]) => {
                    test = true;
                    q.clone()
                }
                _ => return (p, test),
            };
        }
    };
    let ((p, s), (q, t)) = (strip(a), strip(b));
    let blank = |p: &Expr| name(p) == "Blank";
    let o = match (blank(&p), blank(&q)) {
        _ if p == q => Equal,
        (true, true) => if q.args().is_empty() { Less } else if p.args().is_empty() { Greater } else { return None },
        (false, true) => if q.args().first().is_none_or(|h| p.head() == h) { Less } else { return None },
        (true, false) => return compare(b, a).map(Ordering::reverse),
        (false, false) => {
            if p.is_atom() || q.is_atom() || p.head() != q.head() || p.len() != q.len() {
                return None;
            }
            let mut o = Equal;
            for (x, y) in p.args().iter().zip(q.args()) {
                o = match (o, compare(x, y)?) {
                    (Equal, n) => n,
                    (o, n) if n == Equal || n == o => o,
                    _ => return None,
                };
            }
            o
        }
    };
    match (s, t) {
        (false, false) => Some(o),
        (true, true) => (a == b).then_some(o),
        (true, false) => (o != Greater).then_some(Less),
        (false, true) => (o != Less).then_some(Greater),
    }
}
fn before(a: &Def, b: &Def) -> bool {
    // A name that occurs twice asks for more.
    let twice = |d: &Def| {
        let v = bound(&call("SetDelayed", vec![d.lhs.clone(), Expr::null()]));
        v.len() - v.iter().collect::<std::collections::HashSet<_>>().len()
    };
    let (n, m) = (twice(a), twice(b));
    match compare(&a.lhs, &b.lhs) {
        Some(Less) => m <= n,
        Some(Equal) => m < n && (b.conds.is_empty() || !a.conds.is_empty()) || m == n && b.conds.is_empty() && !a.conds.is_empty(),
        _ => false,
    }
}

struct Gen {
    r: u64,
    /// Names that have a meaning here.
    names: Vec<&'static str>,
    loops: u32,
    defines: bool,
}
const VARS: &[&str] = &["a", "b", "c"];
impl Gen {
    fn below(&mut self, n: usize) -> usize {
        self.r ^= self.r << 13;
        self.r ^= self.r >> 7;
        self.r ^= self.r << 17;
        ((self.r >> 11) % n as u64) as usize
    }
    fn pick(&mut self, v: &[&'static str]) -> &'static str {
        v[self.below(v.len())]
    }
    fn atom(&mut self) -> String {
        match self.below(8) {
            0..=2 if !self.names.is_empty() => self.pick(&self.names.clone()).into(),
            3 | 4 => self.pick(VARS).into(),
            5 => self.pick(&["u", "{1,2}", "{}", "{2,{1}}"]).into(),
            _ => self.below(4).to_string(),
        }
    }
    fn test(&mut self, d: usize) -> String {
        match self.below(8) {
            0 => format!("MatchQ[{},{}]", self.expr(d), self.pattern(1)),
            1 => format!("({}{}{})", self.test(d), self.pick(&["&&", "||"]), self.test(d)),
            2 => format!("({}==={})", self.expr(d), self.expr(d)),
            3 => format!("Not[{}]", self.test(d)),
            4 => format!("{}[{},{}]", self.pick(&["MemberQ", "FreeQ"]), self.expr(d), self.pattern(0)),
            _ => format!("({}{}{})", self.expr(d), self.pick(&["<", ">", "==", "<="]), self.expr(d)),
        }
    }
    fn body(&mut self, d: usize) -> String {
        let v: Vec<String> = (0..1 + self.below(3)).map(|_| self.expr(d)).collect();
        format!("({})", v.join(";"))
    }
    fn within<T>(&mut self, name: &'static str, f: impl FnOnce(&mut Gen) -> T) -> T {
        self.names.push(name);
        let s = f(self);
        self.names.pop();
        s
    }
    fn looped(&mut self, f: impl FnOnce(&mut Gen) -> String) -> String {
        self.loops += 1;
        let s = f(self);
        self.loops -= 1;
        s
    }
    /// A pattern for one expression, with the names p and q.
    fn pattern(&mut self, d: usize) -> String {
        let x = self.pick(&["p", "q"]);
        match self.below(if d == 0 { 8 } else { 13 }) {
            0..=2 => format!("{x}_"),
            3 => format!("{x}_Integer"),
            4 => "_List".into(),
            5 => self.below(3).to_string(),
            6 => format!("{x}_?EvenQ"),
            7 => format!("Except[{}]", self.below(2)),
            8 => format!("{{{},{}}}", self.pattern(d - 1), self.pattern(d - 1)),
            9 => format!("{{{x}__,{}}}", self.pattern(d - 1)),
            10 => format!("{{{x}___}}"),
            11 => format!("({x}_/;{x}>{})", self.below(3)),
            _ => format!("{{({}|{})..}}", self.below(3), self.pick(&["_Integer", "_List"])),
        }
    }
    fn expr(&mut self, d: usize) -> String {
        if d == 0 {
            return self.atom();
        }
        let d = d - 1;
        match self.below(48) {
            0 => self.atom(),
            1..=3 => format!("({}{}{})", self.expr(d), self.pick(&["+", "*", "-"]), self.expr(d)),
            4 | 5 => format!("If[{},{},{}]", self.test(d), self.body(d), self.expr(d)),
            6 | 7 => format!("{{{},{}}}", self.expr(d), self.expr(d)),
            8..=10 => format!("{}[{}]", self.pick(&["f", "g"]), self.expr(d)),
            11 | 12 => format!("{}[{},{}]", self.pick(&["h", "k"]), self.expr(d), self.expr(d)),
            13 | 14 => {
                let (v, i) = (self.pick(&["x", "y", "a"]), self.expr(d));
                format!("Module[{{{v}={i}}},{}]", self.within(v, |g| g.body(d)))
            }
            15 => {
                let (v, i) = (self.pick(&["x", "y"]), self.expr(d));
                format!("With[{{{v}={i}}},{}]", self.within(v, |g| g.body(d)))
            }
            16 => format!("Block[{{{}={}}},{}]", self.pick(VARS), self.expr(d), self.body(d)),
            17 => {
                let v = self.pick(&["x", "y"]);
                format!("Function[{{{v}}},{}][{}]", self.within(v, |g| g.expr(d)), self.expr(d))
            }
            18 => format!("({}+#1&)[{}]", self.expr(d), self.expr(d)),
            19 => format!("{{##,#}}&[{},{}]", self.expr(d), self.expr(d)),
            20 | 21 => {
                let (h, v, n) = (self.pick(&["Table", "Sum", "Product"]), self.pick(&["i", "j"]), 1 + self.below(3));
                format!("{h}[{},{{{v},{n}}}]", self.within(v, |g| g.expr(d)))
            }
            22 => format!("Table[{},{{i,{}}},{{j,i}}]", self.within("i", |g| g.within("j", |g| g.expr(d))), 1 + self.below(3)),
            23 => {
                let l = self.expr(d);
                format!("{}[{},{{i,{l}}}]", self.pick(&["Table", "Sum"]), self.within("i", |g| g.expr(d)))
            }
            24 | 25 => format!("Do[{},{{i,{}}}]", self.within("i", |g| g.looped(|g| g.body(d))), 1 + self.below(4)),
            26 => format!("Module[{{n=0}},While[n<{},n++;{}];n]", 1 + self.below(3), self.within("n", |g| g.looped(|g| g.body(d)))),
            27 => format!("Module[{{n}},For[n=0,n<{},n++,{}];n]", 1 + self.below(3), self.within("n", |g| g.looped(|g| g.body(d)))),
            28 => format!("Which[{},{},{},{}]", self.test(d), self.expr(d), self.test(d), self.expr(d)),
            29 => format!("Switch[{},{},{},{},{},_,0]", self.expr(d), self.pattern(1), self.expr(d), self.pattern(1), self.expr(d)),
            30..=32 => format!("({}={})", self.pick(VARS), self.expr(d)),
            33 => format!("({}:={})", self.pick(VARS), self.expr(d)),
            34 => format!("({{a,b}}={{{},{}}})", self.expr(d), self.expr(d)),
            35 => format!("({}{})", self.pick(VARS), self.pick(&["++", "--", "+=2", "*=2"])),
            36 => format!("Catch[{}]", self.body(d)),
            37 => format!("Catch[{},{}]", self.body(d), self.pick(&["u", "_", "1"])),
            38 => format!("Throw[{}]", self.expr(d)),
            39 => format!("Throw[{},{}]", self.expr(d), self.pick(&["u", "1"])),
            40 => format!("Map[{},{}]", self.pick(&["f", "g", "(#+1&)"]), self.expr(d)),
            41 => {
                let (e, p) = (self.expr(d), self.pattern(1));
                let r = self.within("p", |g| g.within("q", |g| g.expr(d)));
                format!("({e}{}{p}:>{r})", self.pick(&["/. ", "/. ", "//. "]))
            }
            42 => format!("{}[{},{}]", self.pick(&["Cases", "Count", "DeleteCases"]), self.expr(d), self.pattern(1)),
            43 => format!("Cases[{},{}:>{}]", self.expr(d), self.pattern(1), self.within("p", |g| g.expr(d))),
            44 => format!("ReleaseHold[Hold[{}]]", self.expr(d)),
            45 if self.loops > 0 => self.pick(&["Break[]", "Continue[]"]).into(),
            46 if self.defines => format!("Return[{}]", self.expr(d)),
            47 => format!("Hold[{},Evaluate[{}]]", self.expr(d), self.expr(d)),
            _ => self.definition(d),
        }
    }
    fn definition(&mut self, d: usize) -> String {
        let f = self.pick(&["f", "g"]);
        let was = (std::mem::replace(&mut self.defines, true), std::mem::take(&mut self.loops));
        let n = self.below(3);
        let s = match self.below(12) {
            0..=2 => format!("({f}[x_]:={})", self.within("x", |g| g.body(d))),
            3 => format!("({f}[{n}]={})", self.expr(d)),
            4 => format!("({f}[x_{}]:={})", self.pick(&["Integer", "List", "?EvenQ"]), self.within("x", |g| g.body(d))),
            5 => format!("({f}[x_]:={}/;x>{n})", self.within("x", |g| g.body(d))),
            6 => format!("({f}[x_/;x<{n}]:={})", self.within("x", |g| g.body(d))),
            7 => format!("(h[{}]:={})", self.pick(&["x_,y_", "x_,0", "0,y_", "x_,x_", "{x_,_},y_"]), self.within("x", |g| g.within("y", |g| g.body(d)))),
            8 => format!("(g/:f[g[x_]]:={})", self.within("x", |g| g.body(d))),
            9 => format!("(k[x_][y_]:={})", self.within("x", |g| g.within("y", |g| g.body(d)))),
            10 => format!("({f}[x_]:=({f}[x]={}))", self.within("x", |g| g.expr(d))),
            _ => format!("(f[x_]:=Module[{{y=x}},{}])", self.within("x", |g| g.within("y", |g| g.body(d)))),
        };
        (self.defines, self.loops) = was;
        s
    }
    fn program(&mut self) -> Vec<String> {
        let mut v = vec!["a=1;b=2;".to_string()];
        if self.below(3) == 0 {
            v.push(format!("SetAttributes[{},{}]", self.pick(&["f", "h", "k"]), self.pick(&["Listable", "Orderless", "Flat", "HoldFirst", "HoldAll", "HoldRest"])));
        }
        for _ in 0..2 + self.below(4) {
            let d = 1 + self.below(3);
            v.push(match self.below(12) {
                0..=4 => self.definition(d),
                5 => format!("{}[{}]", self.pick(&["Clear", "Unset"]), self.pick(&["a", "b", "c"])),
                6 => format!("Clear[{}]", self.pick(&["f", "g", "h"])),
                _ => self.expr(d),
            });
        }
        v.push("{a,b,c,f[1],g[2],h[1,2],k[1,0],k[1][2],f[g[3]],f[{1,2}]}".into());
        v
    }
}
/// Without the conditions that go with a part where nothing is evaluated, as in `Hold[ConditionalExpression[1, c < 2]]`:
/// the reference takes the same branches and does not write down why.
fn bare(e: &Expr) -> Expr {
    match e.args() {
        _ if e.is_atom() => e.clone(),
        [v, _] if name(e) == "ConditionalExpression" => bare(v),
        a => Expr::apply(bare(e.head()), a.iter().map(bare).collect()),
    }
}
/// Names made for `Module` have other numbers in the other evaluator.
fn plain(e: &Expr) -> String {
    let s = e.to_string();
    let mut parts = s.split('$');
    let first = parts.next().unwrap().to_string();
    parts.fold(first, |s, p| s + p.trim_start_matches(|c: char| c.is_ascii_digit()))
}
fn compare_all(seeds: std::ops::Range<u64>) {
    let (mut same, mut refused, mut long, mut gone) = (0, 0, 0, 0);
    for seed in seeds {
        let mut g = Gen { r: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1, names: vec![], loops: 0, defines: false };
        (0..5).for_each(|_| {
            g.below(2);
        });
        let p = g.program();
        let (mut k, w) = (session(), World::new());
        for (n, l) in p.iter().enumerate() {
            let e = parse(l).unwrap_or_else(|e| panic!("{l}: {}", e.msg));
            w.steps.set(0);
            let want = w.ev(&e);
            if let Err(Stop::Long) = want {
                long += 1;
                break;
            }
            let r = k.answer(&e, Limits { units: Some(3_000_000), ..Default::default() });
            let at = || format!("seed {seed}: {}", p[..=n].join("
    "));
            match (r.value(), want) {
                // A value was found for a `c` nobody knew and is now used where `c` is known and the value is wrong. The
                // reference has forgotten what it took for granted.
                (Ok(v), Ok(want)) if plain(&bare(v)) != plain(&want) && r.notes().iter().any(|n| n.contains("a condition that does not hold here")) => {
                    gone += 1;
                    break;
                }
                (Ok(v), Ok(want) | Err(Stop::Return(want))) => {
                    assert_eq!(plain(&bare(v)), plain(&want), "{}", at());
                    same += 1;
                }
                (Err(r), _) if r.kind == Kind::Budget => {
                    long += 1;
                    break;
                }
                (Err(_), Err(_)) => {
                    refused += 1;
                    break;
                }
                (Err(r), Ok(v)) => panic!("{}
refused: {}
but it is {v}", at(), r.text),
                (Ok(v), Err(_)) => panic!("{}
{v}, but that should be refused", at()),
            }
        }
    }
    println!("{same} answers are the same, {refused} programs were wrong, {long} too long, {gone} values gone");
    assert!(same > 10 * long && refused < same / 5 && gone < 2 + same / 10_000, "{same} {refused} {long} {gone}");
}
#[test]
fn an_evaluator_that_remembers_nothing_agrees() {
    // The reference calls itself for every part of an expression.
    std::thread::Builder::new().stack_size(1 << 28).spawn(|| compare_all(1..8000)).unwrap().join().unwrap();
}
