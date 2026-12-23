//! Names become slots once, when a definition or function is compiled; a call then copies nothing.
//!
//! * `bind` replaces names by slots, respecting inner scopes that use the same name.
//! * `scopes` also gives slots to the variables of `With` and `Module` that are certain to be evaluated in this frame.
//! * `close` puts the values back when an expression leaves the frame: into `Hold`, a closure, a definition. A name bound
//!   inside is renamed if a value mentions it, so nothing is ever captured.
use crate::language::defs::Serials;
use quod_expr::{symbol_bit, sym, Expr, Node, Sym};

pub(crate) type Names = Vec<(Sym, u32)>;

/// Names bound by `e` for its other arguments, if it is a scoping construct with literal names.
pub(crate) fn binder(e: &Expr) -> Vec<Sym> {
    let one = |x: &Expr| x.as_sym().or_else(|| x.args_if(sym::SET).or(x.args_if(sym::SET_DELAYED)).and_then(|v| v.first()?.as_sym())).filter(|s| s.as_local().is_none());
    match (e.head_sym(), e.args()) {
        (Some(sym::FUNCTION), _) if numbered(e) => vec![],
        (Some(sym::FUNCTION | sym::MODULE | sym::WITH), [l, _, ..]) => match l.args_if(sym::LIST) {
            Some(v) => v.iter().filter_map(one).collect(),
            None => one(l).into_iter().collect(),
        },
        (_, [.., l, _]) if delayed(e) && l.flags() & quod_expr::flag::PATTERN != 0 => {
            let mut v = vec![];
            l.visit(&mut |t| {
                v.extend(t.args_if(sym::PATTERN).and_then(|p| p.first()?.as_sym()));
                t.flags() & quod_expr::flag::PATTERN != 0
            });
            v
        }
        _ => vec![],
    }
}
/// Without this `binds` is false for every condition.
pub(crate) fn may_bind(e: &Expr) -> bool {
    matches!(e.head_sym(), Some(sym::FUNCTION | sym::RULE | sym::RULE_DELAYED))
}
/// Does the condition speak about a name that the function or rule `e` binds? Then it belongs inside.
pub(crate) fn binds(e: &Expr, pred: &Expr) -> bool {
    match (e.head_sym(), e.args()) {
        (Some(sym::FUNCTION), _) if numbered(e) => pred.flags() & quod_expr::flag::SLOT != 0,
        (Some(sym::FUNCTION), _) => binder(e).iter().any(|s| pred.contains_sym(*s)),
        (Some(sym::RULE | sym::RULE_DELAYED), [l, _]) if l.flags() & quod_expr::flag::PATTERN != 0 => {
            binder(&Expr::fn2(sym::RULE_DELAYED, l.clone(), Expr::null())).iter().any(|s| pred.contains_sym(*s))
        }
        _ => false,
    }
}
/// The names of patterns on the left side stand for what they match on the right side.
fn delayed(e: &Expr) -> bool {
    matches!((e.head_sym(), e.len()), (Some(sym::SET_DELAYED | sym::RULE_DELAYED | sym::UPSET_DELAYED), 2) | (Some(sym::TAGSET_DELAYED), 3))
}
/// `With[a, b, body]` is `With[a, With[b, body]]`.
pub(crate) fn nest(e: &Expr) -> Option<Expr> {
    let [first, rest @ .., body] = e.args_if(sym::WITH)? else { return None };
    if rest.is_empty() || !first.is_list() || lowered(e) {
        return None;
    }
    let inner = rest.iter().rev().fold(body.clone(), |b, l| Expr::fn2(sym::WITH, l.clone(), b));
    Some(Expr::fn2(sym::WITH, first.clone(), inner))
}
/// `With[{x := a}, body]` with `a` put in place of `x` as it is.
pub(crate) fn inserted(e: &Expr, serials: &Serials) -> Option<Expr> {
    let [l, body] = e.args_if(sym::WITH)? else { return None };
    let (now, later): (Vec<Expr>, Vec<Expr>) = l.args().iter().cloned().partition(|x| x.args_if(sym::SET_DELAYED).is_none());
    let mut names: Names = vec![];
    let mut env = vec![];
    for x in later {
        names.push((x.args().first()?.as_sym()?, env.len() as u32));
        env.push(x.args().get(1)?.clone());
    }
    let body = bind(body, &names);
    close(&if now.is_empty() { body } else { Expr::fn2(sym::WITH, Expr::list(now), body) }, &env, serials)
}
/// `Module[{t = a}, b /; c]` on the right side of a rule: whether the rule applies is known only when `c` is evaluated,
/// and `t` is there for both. The condition becomes `Fit$[c, b]`, which gives the rule up unless `c` is true.
pub(crate) fn late(e: &Expr) -> Option<Expr> {
    fn end(e: &Expr) -> Option<Expr> {
        match e.args_if(sym::CONDITION) {
            Some([x, c]) => Some(Expr::fn2(sym::FIT, c.clone(), end(x).unwrap_or_else(|| x.clone()))),
            _ => late(e),
        }
    }
    let [first @ .., last] = e.args() else { return None };
    if first.is_empty() || !matches!(e.head_sym(), Some(sym::MODULE | sym::WITH | sym::BLOCK)) {
        return None;
    }
    let last = end(last)?;
    Some(e.with_args(first.iter().cloned().chain([last]).collect()))
}
/// Where to look for these names. A built-in name leaves no trace in `bloom`: `Module[{D = 3}, D]` is looked through.
fn mask(n: &[(Sym, u32)]) -> u64 {
    n.iter().fold(0, |m, s| if symbol_bit(s.0) == 0 { ANYWHERE } else { m | symbol_bit(s.0) })
}
const ANYWHERE: u64 = u64::MAX;
/// The initial values in the declaration of `With` and `Module` belong to the outside.
fn inits(e: &Expr, f: &mut dyn FnMut(&Expr) -> Expr) -> Expr {
    let Some(v) = e.args()[0].args_if(sym::LIST) else { return e.args()[0].clone() };
    Expr::list(v.iter().map(|x| match x.args_if(sym::SET) {
        Some([l, r]) => Expr::fn2(sym::SET, l.clone(), f(r)),
        _ => match x.args_if(sym::SET_DELAYED) {
            Some([l, r]) => Expr::fn2(sym::SET_DELAYED, l.clone(), f(r)),
            _ => x.clone(),
        },
    }).collect())
}
pub(crate) fn bind(e: &Expr, names: &[(Sym, u32)]) -> Expr {
    go(e, names, mask(names))
}
fn go(e: &Expr, names: &[(Sym, u32)], m: u64) -> Expr {
    if m != ANYWHERE && e.bloom() & m == 0 {
        return e.clone();
    }
    if let Some(e) = nest(e) {
        return go(&e, names, m);
    }
    match e.node() {
        Node::Sym(s) => names.iter().find(|n| n.0 == *s).map_or_else(|| e.clone(), |n| Expr::local(n.1)),
        Node::Fn(h, a) => {
            let b = binder(e);
            if !b.is_empty() {
                let inner: Names = names.iter().filter(|n| !b.contains(&n.0)).copied().collect();
                let k = mask(&inner);
                let first = match e.head_sym() {
                    Some(sym::FUNCTION) => a[0].clone(),
                    // On the left of a tag there is no pattern.
                    _ if delayed(e) => go(&a[0], if a.len() == 3 { names } else { &inner }, if a.len() == 3 { m } else { k }),
                    _ => inits(e, &mut |x| go(x, names, m)),
                };
                return e.with_args(std::iter::once(first).chain(a[1..].iter().map(|x| go(x, &inner, k))).collect());
            }
            Expr::apply(go(h, names, m), a.iter().map(|x| go(x, names, m)).collect())
        }
        _ => e.clone(),
    }
}
/// Heads whose arguments, if they are evaluated at all, are evaluated in the frame of the call.
fn stays(s: Sym) -> bool {
    use sym::*;
    matches!(
        s,
        COMPOUND | IF | WHICH | WHILE | AND | OR | NOT | PLUS | TIMES | POWER | LIST | EQUAL | UNEQUAL | LESS | GREATER | LESS_EQUAL | GREATER_EQUAL | SAMEQ
            | UNSAMEQ | DO | TABLE | SUM | PRODUCT | BLOCK | SET | ADD_TO | SUBTRACT_FROM | TIMES_BY | DIVIDE_BY | INCREMENT | DECREMENT | PRE_INCREMENT | PRE_DECREMENT
            | FOR | SWITCH | CATCH | CHECK | QUIET | FIT
    )
}
/// `bind`, and slots for the local variables of scopes in evaluated positions. `next` is the next free slot.
/// A scope handled here becomes `Module[{slot = init, ...}, body, {names}]`.
pub(crate) fn scopes(e: &Expr, names: &[(Sym, u32)], next: &mut u32) -> Expr {
    if let Some(e) = nest(e) {
        return scopes(&e, names, next);
    }
    let Node::Fn(h, a) = e.node() else { return bind(e, names) };
    match h.as_sym() {
        Some(s @ (sym::MODULE | sym::WITH)) if a.len() == 2 && a[0].is_list() => {
            let ok = a[0].args().iter().all(|x| x.as_sym().is_some() && s == sym::MODULE || x.args_if(sym::SET).is_some_and(|v| v.len() == 2 && v[0].as_sym().is_some()));
            if !ok {
                return bind(e, names);
            }
            let vars = binder(e);
            let mut inner: Names = names.iter().filter(|n| !vars.contains(&n.0)).copied().collect();
            let decl = a[0].args().iter().zip(&vars).map(|(x, v)| {
                let slot = Expr::local(*next);
                inner.push((*v, *next));
                *next += 1;
                match x.args_if(sym::SET) {
                    Some([_, r]) => Expr::fn2(sym::SET, slot, bind(r, names)),
                    _ => slot,
                }
            });
            let decl = Expr::list(decl.collect());
            let body = scopes(&a[1], &inner, next);
            Expr::apply(h.clone(), vec![decl, body, Expr::list(vars.into_iter().map(Expr::symbol).collect())])
        }
        Some(s) if stays(s) => Expr::apply(h.clone(), a.iter().map(|x| scopes(x, names, next)).collect()),
        _ => bind(e, names),
    }
}
/// Was this `Module` or `With` made by `scopes`? The same with three arguments may also have been typed.
pub(crate) fn lowered(e: &Expr) -> bool {
    let slot = |x: &Expr| x.as_sym().or_else(|| x.args_if(sym::SET)?.first()?.as_sym()).is_some_and(|s| s.as_local().is_some());
    matches!(e.args(), [l, _, n] if l.is_list() && n.is_list() && l.len() == n.len() && l.args().iter().all(slot))
}
/// The parameters and body of `Function`, ready to run in a frame of `slots`.
pub(crate) struct Lambda {
    pub params: u32,
    pub slots: u32,
    pub body: Expr,
}
/// Does the function speak of its arguments as `#1`, `#2`?
pub(crate) fn numbered(f: &Expr) -> bool {
    matches!(f.args(), [_]) || matches!(f.args(), [n, _, _] if n.is(sym::NULL))
}
pub(crate) fn lambda(f: &Expr, given: usize) -> Option<Lambda> {
    match f.args() {
        [body] | [_, body, _] if numbered(f) => {
            // #1, #2, ... ## stay as they are where an inner function owns them.
            let n = given as u32;
            let b = holes(body, n, f);
            let mut next = n;
            Some(Lambda { params: n, slots: 0, body: scopes(&b, &[], &mut next) }).map(|l| Lambda { slots: next, ..l })
        }
        [_, body, ..] => {
            let mut names: Names = vec![];
            let ps = f.args()[0].args_if(sym::LIST).unwrap_or(std::slice::from_ref(&f.args()[0]));
            for (i, p) in ps.iter().enumerate() {
                names.push((p.as_sym()?, i as u32));
            }
            let mut next = names.len() as u32;
            let body = scopes(body, &names, &mut next);
            Some(Lambda { params: names.len() as u32, slots: next, body })
        }
        _ => None,
    }
}
/// Slots for `#1` and `##`; `#0` is the function `f` itself.
fn holes(e: &Expr, n: u32, f: &Expr) -> Expr {
    if e.flags() & quod_expr::flag::SLOT == 0 {
        return e.clone();
    }
    match (e.head_sym(), e.args()) {
        (Some(sym::SLOT), [k]) => match k.as_i64() {
            Some(k) if k >= 1 && k <= n as i64 => Expr::local(k as u32 - 1),
            Some(0) => f.clone(),
            // `#name` is the value for the key in the first argument, an association.
            None if n > 0 && k.as_str().is_some() => Expr::apply(Expr::local(0), vec![k.clone()]),
            _ => e.clone(),
        },
        (Some(sym::SLOT_SEQ), [k]) => match k.as_i64() {
            Some(k) if k >= 1 => Expr::of(sym::SEQUENCE, (k as u32 - 1..n).map(Expr::local).collect()),
            _ => e.clone(),
        },
        (Some(sym::FUNCTION), _) if numbered(e) => e.clone(),
        _ => match e.node() {
            Node::Fn(h, a) => {
                let mut v = Vec::with_capacity(a.len());
                for x in a {
                    let y = holes(x, n, f);
                    match y.args_if(sym::SEQUENCE) {
                        // Every argument keeps what it alone depends on.
                        Some(s) if x.head().is(sym::SLOT_SEQ) => v.extend_from_slice(s),
                        _ => v.push(y),
                    }
                }
                Expr::apply(holes(h, n, f), v)
            }
            _ => e.clone(),
        },
    }
}
/// Put the values of the frame in place of its slots. `None` when there are no fresh names left.
pub(crate) fn close(e: &Expr, env: &[Expr], serials: &Serials) -> Option<Expr> {
    if !e.has_local() {
        return Some(e.clone());
    }
    if let Some(e) = nest(e) {
        return close(&e, env, serials);
    }
    let Node::Fn(h, a) = e.node() else {
        return Some(e.as_sym().and_then(|s| s.as_local()).and_then(|i| env.get(i)).cloned().unwrap_or_else(|| e.clone()));
    };
    if let (Some(sym::MODULE | sym::WITH), [decl, body, names]) = (h.as_sym(), a) {
        // A scope that `scopes` gave slots to becomes an ordinary scope again. Its variables get their names back, unless
        // a value that is put inside mentions the same name.
        let slot = |d: &Expr| d.as_sym().or_else(|| d.args().first()?.as_sym()).and_then(|s| s.as_local());
        let own: Vec<usize> = decl.args().iter().filter_map(slot).collect();
        let used = mentioned(body, env, &own);
        let mut inner = env.to_vec();
        let mut new = vec![];
        for (d, n) in decl.args().iter().zip(names.args()) {
            let s = n.as_sym()?;
            let t = Expr::symbol(if used == 0 || symbol_bit(s) != 0 && used & symbol_bit(s) == 0 { s } else { s.temporary(serials.take(1)?) });
            let k = slot(d)?;
            if inner.len() <= k {
                inner.resize(k + 1, Expr::null());
            }
            inner[k] = t.clone();
            new.push(match d.args() {
                [_, r] => Expr::fn2(sym::SET, t, close(r, env, serials)?),
                _ => t,
            });
        }
        return Some(Expr::fn2(h.as_sym()?, Expr::list(new), close(body, &inner, serials)?));
    }
    let b = binder(e);
    if !b.is_empty() && (delayed(e) || a[1..].iter().any(|x| x.has_local())) {
        // Would a value put inside be captured by a name bound here?
        let used = mentioned(e, env, &[]);
        let mut r = e.clone();
        for s in b.into_iter().filter(|s| used != 0 && symbol_bit(*s) == 0 || used & symbol_bit(*s) != 0) {
            r = rename(&r, s, s.temporary(serials.take(1)?));
        }
        return Some(Expr::apply(r.head().clone(), all(e.head(), r.args(), env, serials)?));
    }
    Some(Expr::apply(close(h, env, serials)?, all(h, a, env, serials)?))
}
/// A name that stands for several arguments puts all of them there, also where nothing is evaluated. In `a = x` and
/// `a -> x` they stay together.
fn all(h: &Expr, a: &[Expr], env: &[Expr], serials: &Serials) -> Option<Vec<Expr>> {
    let whole = matches!(h.as_sym(), Some(sym::SET | sym::SET_DELAYED | sym::RULE | sym::RULE_DELAYED | sym::TAGSET | sym::TAGSET_DELAYED | sym::UPSET | sym::UPSET_DELAYED));
    let mut v = Vec::with_capacity(a.len());
    for x in a {
        let y = close(x, env, serials)?;
        match y.args_if(sym::SEQUENCE) {
            Some(s) if x.is_atom() && !whole => v.extend_from_slice(s),
            _ => v.push(y),
        }
    }
    Some(v)
}
/// The symbols of the values that `close` would put into `e`, leaving out the slots `own`.
fn mentioned(e: &Expr, env: &[Expr], own: &[usize]) -> u64 {
    let mut used = 0;
    e.visit(&mut |t| {
        used |= t.as_sym().and_then(|s| s.as_local()).filter(|i| !own.contains(i)).and_then(|i| env.get(i)).map_or(0, |v| v.bloom());
        t.has_local()
    });
    used
}
/// Rename a bound variable of the scope `e`; initial values in its declaration keep the outer meaning.
fn rename(e: &Expr, s: Sym, t: Sym) -> Expr {
    let (from, to) = (Expr::symbol(s), Expr::symbol(t));
    if delayed(e) {
        return e.subst_raw(&from, &to);
    }
    let decl = match e.args()[0].args_if(sym::LIST) {
        Some(v) => Expr::list(v.iter().map(|x| match x.args_if(sym::SET) {
            Some([l, r]) => Expr::fn2(sym::SET, if *l == from { to.clone() } else { l.clone() }, r.clone()),
            _ => match x.args_if(sym::SET_DELAYED) {
                Some([l, r]) => Expr::fn2(sym::SET_DELAYED, if *l == from { to.clone() } else { l.clone() }, r.clone()),
                _ => x.subst_raw(&from, &to),
            },
        }).collect()),
        None => e.args()[0].subst_raw(&from, &to),
    };
    e.with_args(std::iter::once(decl).chain(e.args()[1..].iter().map(|x| x.subst_raw(&from, &to))).collect())
}
