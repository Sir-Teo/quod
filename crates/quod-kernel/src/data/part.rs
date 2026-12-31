//! Parts of lists and associations: taking them out, and changing them.
use super::seq::*;
use super::R;
use crate::language::view;
use crate::prov::{guard, Prov, Val, Why};
use crate::registry::{Out, Resume};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr};

// ---------- which parts ----------
/// Position `k`, counted from the end if negative, among `n`.
pub(super) fn index(k: i64, n: usize) -> Option<usize> {
    let j = if k < 0 { n as i64 + k } else { k - 1 };
    (0..n as i64).contains(&j).then_some(j as usize)
}
fn missing<T>(cx: &Cx, k: impl std::fmt::Display, n: usize) -> Result<T, Stop> {
    cx.refuse(Kind::Input, format!("Part {k} does not exist: there are {n}"))
}
/// The same for a part of `e`. The usual reason with a call is that its function is not one that Quod knows.
fn no_part<T>(cx: &Cx, k: i64, e: &Expr) -> Result<T, Stop> {
    match e.head_sym().filter(|h| !cx.is_built_in(*h) && e.args_if(*h).is_some()) {
        Some(h) => cx.refuse(Kind::Input, format!("{h} is not a function that is known here, so {} stays as it is written and has no part {k}", e.text(60).0)),
        None => missing(cx, k, e.len()),
    }
}
/// A place counted from either end; `All` is the given one.
fn end(e: &Expr, all: i64, n: usize) -> Option<i64> {
    match e.as_i64() {
        Some(k) if k < 0 => Some(n as i64 + k),
        Some(k) => Some(k - 1),
        None => e.is(sym::ALL).then_some(all),
    }
}
/// `a;;b;;s`. `None`: not known yet.
fn span(cx: &Cx, a: &[Expr], n: usize) -> Result<Option<Run>, Stop> {
    let one = Expr::from(1);
    let step = a.get(2).unwrap_or(&one);
    let Some(s) = step.as_i64().or(step.is(sym::ALL).then_some(1)) else { return Ok(None) };
    let last = n as i64 - 1;
    let (Some(from), Some(to)) = (a.first().and_then(|x| if s < 0 && x.is_int(1) && a[1].is(sym::ALL) { Some(last) } else { end(x, if s < 0 { last } else { 0 }, n) }), a.get(1).and_then(|x| end(x, if s < 0 { 0 } else { last }, n))) else {
        return Ok(None);
    };
    let shown = || Expr::of(sym::SPAN, a.to_vec()).text(60).0;
    if s == 0 {
        return cx.refuse(Kind::Input, format!("The range {} never moves on, because its step is 0", shown()));
    }
    // Nothing at all if it ends right before it begins; that may also be at either end of the list.
    let empty = (to - from) * s.signum() == -1;
    if (to - from) * s.signum() < -1 || from.min(to) < -(empty as i64) || from.max(to) > last + empty as i64 {
        return cx.refuse(Kind::Input, format!("The parts {} do not exist: there are {n}", shown()));
    }
    let len = if empty { 0 } else { (to - from) / s + 1 };
    Ok(Some(Run { from, step: s, len: len as usize }))
}
/// What `Take` and its relatives are told: `n`, `-n`, `{m}`, `{m, n}`, `{m, n, s}`, `UpTo[n]`, `All`, `None`, `a;;b`.
pub(super) fn run(cx: &Cx, e: &Expr, n: usize) -> Result<Option<Run>, Stop> {
    if let Some(k) = e.as_i64() {
        if k.unsigned_abs() > n as u64 {
            return cx.refuse(Kind::Input, format!("There are only {n} elements, not {}", k.unsigned_abs()));
        }
        return Ok(Some(if k < 0 { Run::between(n - k.unsigned_abs() as usize, n) } else { Run::between(0, k as usize) }));
    }
    match (e.head_sym(), e.args()) {
        _ if e.is(sym::ALL) => Ok(Some(Run::all(n))),
        _ if e.is(sym::NONE) => Ok(Some(Run::all(0))),
        (Some(sym::UP_TO), [k]) => Ok(k.as_i64().filter(|k| *k >= 0).map(|k| Run::between(0, n.min(k as usize)))),
        (Some(sym::SPAN), a) => span(cx, a, n),
        (Some(sym::LIST), [k]) => match k.as_i64() {
            Some(k) => index(k, n).map_or_else(|| missing(cx, k, n), |j| Ok(Some(Run::between(j, j + 1)))),
            None => Ok(None),
        },
        (Some(sym::LIST), a @ ([_, _] | [_, _, _])) => span(cx, a, n),
        _ if e.is_number() || e.as_str().is_some() || e.is_list() => cx.refuse(Kind::Input, format!("{} does not say how many elements", e.text(60).0)),
        _ => Ok(None),
    }
}
/// `Missing["KeyAbsent", k]`.
pub(super) fn absent(k: &Expr) -> Expr {
    Expr::fn2(sym::MISSING, Expr::str("KeyAbsent"), k.clone())
}
/// What is taken for granted when the key `k` was not found in `a`: a name may later stand for one of its numbers.
pub(super) fn not_found(cx: &mut Cx, a: &Expr, k: &Expr) -> Result<(), Stop> {
    let Some(pairs) = a.as_assoc().filter(|_| k.as_sym().is_some_and(|s| !cx.is_built_in(s))) else { return Ok(()) };
    cx.spend(pairs.len() as u64)?;
    let numbers: Vec<&Expr> = pairs.iter().map(|p| p.0).filter(|k| k.is_number()).take(5).collect();
    if numbers.len() > 4 {
        cx.owes(&Prov::cond(Expr::fn1(sym::NOT, Expr::call("KeyExistsQ", vec![a.clone(), k.clone()])), Why::Undecided));
    } else {
        numbers.iter().for_each(|x| cx.owes(&Prov::cond(Expr::fn2(sym::UNEQUAL, k.clone(), (*x).clone()), Why::Undecided)));
    }
    Ok(())
}

// ---------- Part ----------
enum At {
    One(usize),
    Head,
    Many(Vec<usize>),
    Run(Run),
    /// A key that is not there.
    None(Expr),
    /// Keys, not all of which are there.
    Keys(Vec<Expr>),
}
/// `None`: nobody knows yet.
fn at(cx: &mut Cx, e: &Expr, s: &Expr) -> Result<Option<At>, Stop> {
    let n = e.len();
    if let Some(k) = s.as_i64() {
        return if k == 0 { Ok(Some(At::Head)) } else { index(k, n).map_or_else(|| no_part(cx, k, e), |j| Ok(Some(At::One(j)))) };
    }
    if s.is(sym::ALL) {
        return Ok(Some(At::Run(Run::all(n))));
    }
    if let Some(a) = s.args_if(sym::SPAN) {
        return Ok(span(cx, a, n)?.map(At::Run));
    }
    if let Some(a) = e.as_assoc() {
        let key = |s: &Expr| s.args_if(sym::KEY).and_then(|a| a.first().cloned()).or_else(|| s.as_str().map(|_| s.clone()));
        if let Some(k) = key(s) {
            return Ok(Some(match a.position(&k) {
                Some(j) => At::One(j),
                None => {
                    not_found(cx, e, &k)?;
                    At::None(k)
                }
            }));
        }
        if let Some(keys) = s.args_if(sym::LIST).filter(|v| !v.is_empty()).and_then(|v| v.iter().map(key).collect::<Option<Vec<_>>>()) {
            let all: Option<Vec<usize>> = keys.iter().map(|k| a.position(k)).collect();
            return Ok(Some(all.map_or(At::Keys(keys), At::Many)));
        }
    } else if s.args_if(sym::KEY).is_some() || s.as_str().is_some() {
        return cx.refuse(Kind::Input, format!("{} is a key, and this is not an association but {}", s.text(60).0, e.text(60).0));
    }
    if s.is_list() {
        cx.spend(s.len() as u64)?;
        let mut v = Vec::with_capacity(s.len());
        for i in 0..s.len() {
            let Some(k) = s.at(i).unwrap().as_i64() else { return Ok(None) };
            match index(k, n) {
                Some(j) => v.push(j),
                None => return no_part(cx, k, e),
            }
        }
        return Ok(Some(At::Many(v)));
    }
    if s.is_number() {
        return cx.refuse(Kind::Input, format!("{} is not the number of a part", s.text(60).0));
    }
    Ok(None)
}
/// The part of `v` at `s`. `None`: nobody knows yet.
fn get(cx: &mut Cx, v: Val, s: &[Val]) -> Result<Option<Val>, Stop> {
    let mut v = v;
    for (i, a) in s.iter().enumerate() {
        if cx.is_open(v.expr()) {
            return Ok(None);
        }
        if view::is_atom(v.expr()) && !a.expr().is_int(0) {
            return cx.refuse(Kind::Input, format!("{} has no parts", v.expr().text(60).0));
        }
        let look = a.prov().whole().firm();
        v = seen(&v);
        let Some(w) = at(cx, v.expr(), a.expr())? else { return Ok(None) };
        let many = match w {
            At::One(k) => {
                v = v.full(k);
                v = Val::new(v.expr().clone(), v.prov().clone().and(&look));
                continue;
            }
            At::Head => {
                v = Val::new(view::head(v.expr()).clone(), v.prov().level().firm().and(&look));
                continue;
            }
            At::None(k) => return Ok(Some(Val::new(absent(&k), v.prov().level().firm().and(&look)))),
            At::Keys(keys) => {
                let a = v.expr().as_assoc().expect("keys are for associations");
                let pairs = keys.into_iter().map(|k| (k.clone(), a.position(&k).map_or_else(|| Val::plain(absent(&k)), |j| v.el(j)))).collect();
                association(pairs, v.prov().level())
            }
            At::Many(m) => pick(cx, &v, m.into_iter())?,
            At::Run(r) if r.from == 0 && r.step == 1 && r.len == v.len() => v,
            At::Run(r) => pick(cx, &v, r.iter())?,
        };
        let rest = &s[i + 1..];
        if rest.is_empty() {
            return Ok(Some(Val::new(many.expr().clone(), many.prov().clone().and(&look))));
        }
        // Rows of different kinds, each by itself. Every level is one more argument of the call that somebody typed.
        if s.len() > 64 {
            return cx.refuse(Kind::Unsupported, "Parts can be taken at up to 64 levels at once");
        }
        cx.spend(4 * many.len() as u64)?;
        let mut out = Vec::with_capacity(many.len());
        for x in many.els() {
            match get(cx, x, rest)? {
                Some(x) => out.push(x),
                None => return Ok(None),
            }
        }
        let level = many.prov().level().and(&look);
        return Ok(Some(rebuilt(&many, out, level)));
    }
    Ok(Some(v))
}
/// The elements of `v` replaced by others, in an association the values.
pub(super) fn rebuilt(v: &Val, new: Vec<Val>, level: Prov) -> Val {
    match v.expr().as_assoc() {
        Some(a) => association(a.iter().map(|p| p.0.clone()).zip(new).collect(), level),
        None => like(v.expr().head(), new, level),
    }
}
pub(super) fn part(cx: &mut Cx, a: &[Val]) -> R {
    match get(cx, a[0].clone(), &a[1..])? {
        // `(a + b)[[{1}]]` is another sum and has to be evaluated; an element is a value.
        Some(v) if a.len() > 1 && a[1..].iter().all(|s| s.expr().as_i64().is_some_and(|k| k != 0)) => element(cx, a[0].expr(), &a[1..], v),
        Some(v) => give(cx, v),
        None => Ok(Out::Same),
    }
}
/// `as[k, ...]`: `a` is the association and the keys.
pub(crate) fn keyed(cx: &mut Cx, a: &[Val]) -> R {
    let mut v = a[0].clone();
    let mut keys = a[1..].iter();
    while let Some(k) = keys.next() {
        let look = k.firm();
        let e = k.expr().args_if(sym::KEY).and_then(|a| a.first()).unwrap_or(k.expr());
        let Some(pairs) = v.expr().as_assoc() else {
            // What was found is a function or a list of its own.
            let rest = std::iter::once(k).chain(keys).map(Val::guarded).collect();
            return Ok(Out::Eval(Expr::apply(v.guarded(), rest)));
        };
        v = match pairs.position(e) {
            Some(j) => {
                let x = v.full(j);
                Val::new(x.expr().clone(), x.prov().clone().and(&look))
            }
            None => {
                not_found(cx, v.expr(), e)?;
                Val::new(absent(e), v.prov().level().firm().and(&look))
            }
        };
    }
    value(cx, v)
}

// ---------- changing ----------
/// What to do at a place.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Change {
    Put,
    Append,
    Prepend,
    /// Take out keys.
    Drop,
    /// Add to the end of a string.
    Text,
}
/// Change the value `e` with the dependencies `p` at `at`, without a copy where nobody else holds it. `Ok(false)`: what comes
/// out has to be evaluated again. If it refuses, nothing has changed.
pub(crate) fn change(cx: &mut Cx, (e, p): (&mut Expr, &mut Prov), at: &[Expr], new: &Val, how: Change) -> Result<bool, Stop> {
    if at.len() > 64 {
        return cx.refuse(Kind::Unsupported, "Parts can be changed at up to 64 levels at once");
    }
    let Some((first, rest)) = at.split_first() else { return here(cx, e, p, new, how) };
    let none = |cx: &Cx, e: &Expr| cx.refuse(Kind::Input, format!("{} is not a list, so no part of it can be changed", e.text(60).0));
    if view::is_atom(e) {
        return none(cx, e);
    }
    if let Some(v) = view::regrouped(e) {
        let old = std::mem::replace(e, v);
        return change(cx, (e, p), at, new, how).inspect_err(|_| *e = old);
    }
    let n = e.len();
    // A new key can only be given a value, not changed inside.
    if let (Some(a), Some([k])) = (e.as_assoc(), first.args_if(sym::KEY).or(first.as_str().map(|_| std::slice::from_ref(first)))) {
        let pos = a.position(k);
        let (mut x, mut q) = match pos {
            Some(j) => (a.nth(j).expect("a position").1.clone(), p.own(j)),
            None if rest.is_empty() && how == Change::Put => (Expr::null(), Prov::NONE),
            None => return cx.refuse(Kind::Input, format!("There is no key {} whose value could be changed", k.text(60).0)),
        };
        if rest.is_empty() && how == Change::Put {
            e.set_key(k.clone(), new.expr().clone());
            p.set_part(pos.unwrap_or(n), n, new.prov().clone());
            return Ok(true);
        }
        e.set_key(k.clone(), Expr::null());
        let r = change(cx, (&mut x, &mut q), rest, new, how);
        e.set_key(k.clone(), x);
        p.set_part(pos.unwrap_or(n), n, q);
        return r;
    }
    let plain = e.is_list() || e.as_assoc().is_some();
    let many: Vec<usize> = match self::at(cx, e, first)? {
        Some(At::One(j)) => return one(cx, (e, p), j, rest, new, how).map(|r| r && plain),
        Some(At::Many(v)) => v,
        Some(At::Run(r)) => r.iter().collect(),
        Some(At::Head) if rest.is_empty() && how == Change::Put && e.as_assoc().is_none() => {
            cx.spend(n as u64)?;
            *e = Expr::apply(new.expr().clone(), (0..n).map(|k| e.at(k).unwrap()).collect());
            p.join(&new.firm());
            return Ok(false);
        }
        Some(At::Head) => return cx.refuse(Kind::Unsupported, "Only the head as a whole can be replaced"),
        _ => return cx.refuse(Kind::Input, format!("{} does not say which part is to be changed", first.text(60).0)),
    };
    // A list of as many values gives one to each place; anything else goes everywhere.
    let each = how == Change::Put && new.is_list() && new.len() == many.len();
    if how == Change::Put && new.is_list() && !each && rest.is_empty() && many.len() > 1 && new.len() > 0 && many.iter().all(|k| !e.at(*k).unwrap().is_list()) {
        return cx.refuse(Kind::Input, format!("{} values were given for {} places", new.len(), many.len()));
    }
    cx.spend(16 * many.len() as u64)?;
    // Nothing has changed if it refuses, so it is tried on a copy.
    let (old, was) = (e.clone(), p.clone());
    let mut ok = plain;
    for (i, j) in many.into_iter().enumerate() {
        let x = if each { new.full(i) } else { new.clone() };
        match one(cx, (e, p), j, rest, &x, how) {
            Ok(r) => ok &= r,
            Err(s) => {
                (*e, *p) = (old, was);
                return Err(s);
            }
        }
    }
    Ok(ok)
}
/// Change element `j`, or something inside it.
fn one(cx: &mut Cx, (e, p): (&mut Expr, &mut Prov), j: usize, rest: &[Expr], new: &Val, how: Change) -> Result<bool, Stop> {
    let n = e.len();
    let put = |e: &mut Expr, x: Expr| match e.as_assoc().and_then(|a| a.nth(j)).map(|p| p.0.clone()) {
        Some(k) => e.set_key(k, x),
        None => e.set_at(j, x),
    };
    if rest.is_empty() && how == Change::Put {
        put(e, new.expr().clone());
        p.set_part(j, n, new.prov().clone());
        return Ok(true);
    }
    let v = Val::new(e.clone(), Prov::NONE).el(j);
    let (mut x, mut q) = (v.expr().clone(), p.own(j));
    drop(v);
    if view::is_atom(&x) {
        return cx.refuse(Kind::Input, format!("{} is not a list, so no part of it can be changed", x.text(60).0));
    }
    // Out of the list while it is changed, so that nobody else holds it.
    put(e, Expr::null());
    let r = change(cx, (&mut x, &mut q), rest, new, how);
    put(e, x);
    p.set_part(j, n, q);
    r
}
/// Change `e` itself.
fn here(cx: &mut Cx, e: &mut Expr, p: &mut Prov, new: &Val, how: Change) -> Result<bool, Stop> {
    cx.spend(4)?;
    if how == Change::Text {
        let t = new.expr().as_str().expect("the caller looked");
        cx.spend(t.len() as u64 / 8)?;
        e.push_str(t);
        p.join(new.prov());
        return Ok(true);
    }
    if view::is_atom(e) {
        return cx.refuse(Kind::Input, format!("{} is not a list, so nothing can be added to it or taken out", e.text(60).0));
    }
    let n = e.len();
    if e.as_assoc().is_some() {
        if how == Change::Drop {
            let one = new.expr().args_if(sym::KEY).unwrap_or(std::slice::from_ref(new.expr()));
            let keys: Vec<Expr> = if new.is_list() { new.expr().args().iter().map(|k| k.args_if(sym::KEY).and_then(|a| a.first()).unwrap_or(k).clone()).collect() } else { one.to_vec() };
            cx.spend(8 * keys.len() as u64)?;
            if p.has_parts() {
                let v = super::assoc::without(cx, &Val::new(e.clone(), p.clone()), &keys)?;
                (*e, *p) = (v.expr().clone(), v.prov().clone());
            } else {
                keys.iter().for_each(|k| drop(e.take_key(k)));
            }
            p.join(&new.firm());
            return Ok(true);
        }
        let Some(more) = super::assoc::pairs(cx, new)? else {
            return cx.refuse(Kind::Input, format!("Only rules such as key -> value can be added to an association, not {}", new.expr().text(60).0));
        };
        if how == Change::Append {
            for (k, v) in more {
                let n = e.len();
                let j = e.as_assoc().and_then(|a| a.position(&k)).unwrap_or(n);
                e.set_key(k, v.expr().clone());
                p.set_part(j, n, v.prov().clone());
            }
        } else {
            let v = super::assoc::prepend(&Val::new(e.clone(), p.clone()), more);
            (*e, *p) = (v.expr().clone(), v.prov().clone());
        }
        p.join(&new.prov().level());
        return Ok(true);
    }
    if new.expr().is(sym::NOTHING) && e.is_list() {
        p.join(&new.prov().whole());
        return Ok(true);
    }
    match how {
        Change::Append => {
            e.push(new.expr().clone());
            p.set_part(n, n, new.prov().clone());
        }
        Change::Prepend => {
            // Moving numbers along costs next to nothing, taking a list apart does not.
            cx.spend(1 + n as u64 / 8)?;
            if n > 0 && p.even() && p.own(0) == *new.prov() && e.insert_flat(0, new.expr()) {
                return Ok(true);
            }
            cx.spend(4 * n as u64)?;
            let v = prepended(&Val::new(e.clone(), p.clone()), new);
            (*e, *p) = (v.expr().clone(), v.prov().clone());
        }
        _ => return cx.refuse(Kind::Input, format!("{} is not an association, so it has no keys", e.text(60).0)),
    }
    Ok(e.is_list())
}
pub(super) fn prepended(v: &Val, x: &Val) -> Val {
    let all = std::iter::once(x.clone()).chain((0..v.len()).map(|k| v.item(k))).collect();
    like(v.expr().head(), all, v.prov().level())
}

// ---------- the functions ----------
/// Parts by position at the first level, or at more levels with one description each. `keep` turns a description into
/// the positions that stay.
fn levels(cx: &mut Cx, a: &[Val], name: &str, keep: &dyn Fn(&Cx, &Expr, usize) -> Result<Option<Kept>, Stop>) -> R {
    if a.len() > 64 {
        return cx.refuse(Kind::Unsupported, format!("{name} works at up to 63 levels at once"));
    }
    if !listy(cx, a[0].expr(), name)? {
        return Ok(Out::Same);
    }
    fn go(cx: &mut Cx, v: &Val, s: &[Val], name: &str, keep: &dyn Fn(&Cx, &Expr, usize) -> Result<Option<Kept>, Stop>) -> Result<Option<Val>, Stop> {
        if !listy(cx, v.expr(), name)? {
            return Ok(None);
        }
        let Some(k) = keep(cx, s[0].expr(), v.len())? else { return Ok(None) };
        let w = match k {
            Kept::Run(r) => pick(cx, v, r.iter())?,
            Kept::But(r) => {
                let (lo, hi) = if r.step > 0 { (r.from, r.step) } else { (r.from + (r.len as i64 - 1).max(0) * r.step, -r.step) };
                let out = |k: usize| r.len > 0 && (k as i64) >= lo && (k as i64 - lo) % hi == 0 && (k as i64 - lo) / hi < r.len as i64;
                cx.spend(v.len() as u64)?;
                pick(cx, v, (0..v.len()).filter(|k| !out(*k)).collect::<Vec<_>>().into_iter())?
            }
        };
        let look = s[0].firm();
        if s.len() == 1 {
            return Ok(Some(Val::new(w.expr().clone(), w.prov().clone().and(&look))));
        }
        let mut out = vec![];
        for x in w.els() {
            match go(cx, &x, &s[1..], name, keep)? {
                Some(x) => out.push(x),
                None => return Ok(None),
            }
        }
        let level = w.prov().level().and(&look);
        Ok(Some(rebuilt(&w, out, level)))
    }
    match go(cx, &a[0], &a[1..], name, keep)? {
        Some(v) => give(cx, v),
        None => Ok(Out::Same),
    }
}
enum Kept {
    Run(Run),
    But(Run),
}
pub(super) fn take(cx: &mut Cx, a: &[Val]) -> R {
    levels(cx, a, "Take", &|cx, s, n| Ok(run(cx, s, n)?.map(Kept::Run)))
}
pub(super) fn drop_(cx: &mut Cx, a: &[Val]) -> R {
    levels(cx, a, "Drop", &|cx, s, n| Ok(run(cx, s, n)?.map(Kept::But)))
}
/// `First` and `Last`, with a second argument for what they are of an empty list.
pub(super) fn end_of(cx: &mut Cx, a: &[Val], last: bool) -> R {
    let name = if last { "Last" } else { "First" };
    let v = &a[0];
    if cx.is_open(v.expr()) {
        return Ok(Out::Same);
    }
    match (v.len(), a.get(1)) {
        (0, Some(d)) => {
            cx.owes(&v.prov().level().firm());
            value(cx, d.clone())
        }
        (0, None) => cx.refuse(Kind::Input, format!("{} has no {} element", v.expr().text(60).0, if last { "last" } else { "first" })),
        _ if view::is_atom(v.expr()) => listy(cx, v.expr(), name).map(|_| Out::Same),
        (n, _) => element(cx, v.expr(), &[Val::plain(1.into())], v.full(if last { n - 1 } else { 0 })),
    }
}
/// `Most` and `Rest`.
pub(super) fn all_but_one(cx: &mut Cx, a: &[Val], first: bool) -> R {
    let (v, name) = (&a[0], if first { "Rest" } else { "Most" });
    if !listy(cx, v.expr(), name)? {
        return Ok(Out::Same);
    }
    match v.len() {
        0 => cx.refuse(Kind::Input, format!("{} has no elements, so none can be left out", v.expr().text(60).0)),
        n => {
            let r = pick(cx, v, Run::between(first as usize, n - !first as usize).iter())?;
            give(cx, r)
        }
    }
}
pub(super) fn append(cx: &mut Cx, a: &[Val], front: bool) -> R {
    let v = &a[0];
    if !listy(cx, v.expr(), if front { "Prepend" } else { "Append" })? {
        return Ok(Out::Same);
    }
    cx.spend(2 * v.len() as u64)?;
    let (mut e, mut p) = (v.expr().clone(), v.prov().clone());
    let how = if front { Change::Prepend } else { Change::Append };
    if e.as_assoc().is_some() && a[1].expr().as_sym().is_some() {
        return Ok(Out::Same);
    }
    here(cx, &mut e, &mut p, &a[1], how)?;
    give(cx, Val::new(e, p))
}
/// The positions that `Insert`, `Delete`, `MapAt` and the like are given: one, or a list of them, each a list of parts.
pub(super) fn places(cx: &Cx, s: &Expr) -> Result<Option<Vec<Vec<Expr>>>, Stop> {
    let part = |e: &Expr| e.as_i64().is_some() || e.as_str().is_some() || matches!(e.head_sym(), Some(sym::KEY | sym::SPAN)) || e.is(sym::ALL);
    cx.spend(4 * s.len() as u64 + 1)?;
    if part(s) {
        return Ok(Some(vec![vec![s.clone()]]));
    }
    if !s.is_list() {
        return Ok(None);
    }
    let a = s.args();
    if a.iter().all(part) && !a.is_empty() {
        return Ok(Some(vec![a.to_vec()]));
    }
    Ok(a.iter().map(|p| if p.is_list() && p.args().iter().all(part) { Some(p.args().to_vec()) } else { None }).collect())
}
fn not_places<T>(cx: &Cx, e: &Expr) -> Result<T, Stop> {
    cx.refuse(Kind::Input, format!("{} is not a position or a list of positions", e.text(60).0))
}
/// A position that names one place, as numbers from 0. Keys of associations become the number of their pair.
fn path(cx: &mut Cx, e: &Expr, p: &[Expr], grow: bool) -> Result<Vec<usize>, Stop> {
    let mut e = e.clone();
    let mut out = Vec::with_capacity(p.len());
    for (i, s) in p.iter().enumerate() {
        cx.spend(1)?;
        if view::is_atom(&e) {
            return cx.refuse(Kind::Input, format!("{} has no parts", e.text(60).0));
        }
        // An element can be put one place after the last.
        let n = e.len();
        if let Some(k) = s.as_i64().filter(|k| grow && i + 1 == p.len() && (*k == n as i64 + 1 || *k < 0)) {
            let j = if k > 0 { n as i64 } else { n as i64 + 1 + k };
            if j < 0 {
                return missing(cx, k, n);
            }
            out.push(j as usize);
            return Ok(out);
        }
        match at(cx, &e, s)? {
            Some(At::One(j)) => {
                out.push(j);
                e = view::grouped(Val::plain(e).el(j).expr());
            }
            _ => return cx.refuse(Kind::Input, format!("{} is not the position of one element", s.text(60).0)),
        }
    }
    Ok(out)
}
/// All positions in the order of the expression, none inside another one's reach twice.
fn paths(cx: &mut Cx, e: &Expr, s: &Expr, grow: bool) -> Result<Option<Vec<Vec<usize>>>, Stop> {
    let Some(v) = places(cx, s)? else {
        return if s.is_list() || s.is_number() { not_places(cx, s) } else { Ok(None) };
    };
    v.iter().map(|p| path(cx, e, p, grow)).collect::<Result<Vec<_>, Stop>>().map(Some)
}
/// `v` with each place in `at`, sorted and without its first `deep` numbers, given to `f`: what to put there instead.
fn edit(cx: &mut Cx, v: &Val, at: &[(Vec<usize>, usize)], deep: usize, f: &mut dyn FnMut(Option<Val>, usize) -> Vec<Val>) -> Result<Val, Stop> {
    cx.spend(2 * v.len() as u64)?;
    if deep > 256 {
        return cx.refuse(Kind::Budget, "This position is nested too deeply");
    }
    let mut out: Vec<Val> = Vec::with_capacity(v.len() + at.len());
    let mut i = 0;
    for k in 0..=v.len() {
        let x = (k < v.len()).then(|| v.item(k));
        let mut j = i;
        while j < at.len() && at[j].0[deep] == k {
            j += 1;
        }
        let (here, below): (Vec<_>, Vec<_>) = at[i..j].iter().cloned().partition(|p| p.0.len() == deep + 1);
        i = j;
        let x = match x {
            Some(_) if !below.is_empty() => {
                // In an association the value is what lies below.
                let key = v.expr().as_assoc().and_then(|a| a.nth(k)).map(|p| p.0.clone());
                let y = edit(cx, &seen(&v.el(k)), &below, deep + 1, f)?;
                Some(key.map_or(y.clone(), |key| Val::new(Expr::fn2(sym::RULE, key, y.expr().clone()), y.prov().clone())))
            }
            x => x,
        };
        match here.is_empty() {
            true => out.extend(x),
            false => {
                let mut x = x;
                for (_, n) in here {
                    let mut new = f(x.take(), n);
                    x = new.pop();
                    out.append(&mut new);
                }
                out.extend(x);
            }
        }
    }
    let p = v.prov().level();
    if v.expr().as_assoc().is_some() {
        let pairs = out.iter().filter_map(|r| Some((r.expr().args().first()?.clone(), Val::new(r.expr().args().get(1)?.clone(), r.prov().clone())))).collect();
        return Ok(association(pairs, p));
    }
    Ok(like(v.expr().head(), out, p))
}
fn sorted(v: Vec<Vec<usize>>) -> Vec<(Vec<usize>, usize)> {
    let mut v: Vec<_> = v.into_iter().zip(0..).collect();
    v.sort();
    v
}
/// The positions in `s` are numbers from 1 on in a list without conditions: a common case that needs no paths.
pub(super) fn delete(cx: &mut Cx, a: &[Val]) -> R {
    if !listy(cx, a[0].expr(), "Delete")? {
        return Ok(Out::Same);
    }
    let Some(at) = paths(cx, a[0].expr(), a[1].expr(), false)? else { return Ok(Out::Same) };
    let mut at = sorted(at);
    at.dedup_by(|a, b| a.0 == b.0);
    let v = edit(cx, &a[0], &at, 0, &mut |_, _| vec![])?;
    cx.owes(&a[1].firm());
    give(cx, v)
}
pub(super) fn insert(cx: &mut Cx, a: &[Val]) -> R {
    if !listy(cx, a[0].expr(), "Insert")? {
        return Ok(Out::Same);
    }
    let Some(at) = paths(cx, a[0].expr(), a[2].expr(), true)? else { return Ok(Out::Same) };
    let new = a[1].clone();
    let v = edit(cx, &a[0], &sorted(at), 0, &mut |x, _| std::iter::once(new.clone()).chain(x).collect())?;
    cx.owes(&a[2].firm());
    give(cx, v)
}
/// `ReplacePart[e, {i -> v, {j, k} -> w}]`.
pub(super) fn replace_part(cx: &mut Cx, a: &[Val]) -> R {
    if !listy(cx, a[0].expr(), "ReplacePart")? {
        return Ok(Out::Same);
    }
    let r = &a[1];
    let rules: Vec<Val> = if r.is_list() { r.els().collect() } else { vec![r.clone()] };
    let (mut all, mut new): (Vec<Vec<usize>>, Vec<Val>) = (vec![], vec![]);
    for r in &rules {
        let (Some(sym::RULE | sym::RULE_DELAYED), [s, v]) = (r.expr().head_sym(), r.expr().args()) else {
            return if cx.is_open(r.expr()) { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("{} is not a rule such as 2 -> x", r.expr().text(60).0)) };
        };
        if s.flags() & quod_expr::flag::PATTERN != 0 {
            return by_pattern(cx, a);
        }
        let Some(at) = paths(cx, a[0].expr(), s, false)? else { return Ok(Out::Same) };
        cx.spend(64)?;
        new.extend(at.iter().map(|_| Val::new(v.clone(), r.prov().clone())));
        all.extend(at);
    }
    // Of two rules for one place the first is used.
    let mut at = sorted(all);
    at.dedup_by(|a, b| a.0 == b.0);
    let v = edit(cx, &a[0], &at, 0, &mut |x, n| match x.as_ref().and_then(|x| x.expr().args_if(sym::RULE)).filter(|r| r.len() == 2 && a[0].expr().as_assoc().is_some()) {
        Some([k, _]) => vec![Val::new(Expr::fn2(sym::RULE, k.clone(), new[n].expr().clone()), new[n].prov().clone())],
        _ => vec![new[n].clone()],
    })?;
    cx.owes(&r.prov().level());
    // A delayed right side has not been evaluated.
    if rules.iter().any(|r| r.expr().head_sym() == Some(sym::RULE_DELAYED)) { Ok(Out::Eval(v.again())) } else { give(cx, v) }
}
/// `ReplacePart[e, {i_, i_} -> v]`: the rules see the position of every part as deep down as their patterns are long.
fn by_pattern(cx: &mut Cx, a: &[Val]) -> R {
    let r = &a[1];
    let rules: Vec<Val> = if r.is_list() { r.els().collect() } else { vec![r.clone()] };
    // How many numbers a pattern stands for
    fn long(p: &Expr) -> Option<Vec<usize>> {
        match (p.head_sym(), p.args()) {
            (Some(sym::CONDITION | sym::PATTERN_TEST), [p, ..]) => long(p),
            (Some(sym::PATTERN), [_, p]) => long(p),
            (Some(sym::ALTERNATIVES), v) => Some(v.iter().map(long).collect::<Option<Vec<_>>>()?.concat()),
            (Some(sym::LIST), v) if p.is_list() => {
                let many = |e: &Expr| e.any(&mut |t| matches!(t.head_name(), Some("BlankSequence" | "BlankNullSequence" | "Repeated" | "RepeatedNull")));
                (!v.is_empty() && !v.iter().any(many)).then(|| vec![v.len()])
            }
            _ => Some(vec![1]),
        }
    }
    // {i_} and i_ mean the same places; the rule is asked for the form that it is written for
    fn whole(p: &Expr) -> bool {
        match (p.head_sym(), p.args()) {
            (Some(sym::CONDITION | sym::PATTERN_TEST), [p, ..]) => whole(p),
            (Some(sym::PATTERN), [_, p]) => whole(p),
            _ => p.is_list(),
        }
    }
    let mut deep = vec![];
    let mut asked = vec![];
    for r in &rules {
        let (Some(h @ (sym::RULE | sym::RULE_DELAYED)), [s, v]) = (r.expr().head_sym(), r.expr().args()) else { return cx.refuse(Kind::Input, format!("{} is not a rule such as 2 -> x", r.expr().text(60).0)) };
        let Some(n) = long(s) else { return cx.refuse(Kind::Unsupported, "A pattern for a position says here how deep it goes: {_, 2}, but not {__}") };
        deep.extend(n);
        // Places that are given without a pattern stand for themselves, counted from the end too
        if s.flags() & quod_expr::flag::PATTERN == 0 && s.any(&mut |t| t.as_i64().is_some_and(|n| n < 0)) {
            return cx.refuse(Kind::Unsupported, "Beside a pattern the other places are counted from the beginning here");
        }
        asked.push((whole(s), Expr::fn2(h, s.clone(), Expr::list(vec![Expr::str("here"), v.clone()]))));
    }
    deep.sort_unstable();
    deep.dedup();
    let mut at: Vec<Vec<usize>> = vec![];
    fn down(cx: &Cx, v: &Expr, p: &mut Vec<usize>, deep: &[usize], at: &mut Vec<Vec<usize>>) -> Result<(), Stop> {
        cx.spend(8 + p.len() as u64)?;
        if deep.contains(&p.len()) {
            at.push(p.clone());
        }
        if p.len() < *deep.last().unwrap_or(&0) && !view::is_atom(v) {
            for k in 0..v.len() {
                p.push(k);
                down(cx, Val::plain(v.clone()).el(k).expr(), p, deep, at)?;
                p.pop();
            }
        }
        Ok(())
    }
    down(cx, a[0].expr(), &mut vec![], &deep, &mut at)?;
    cx.spend(64 * at.len() as u64)?;
    let keyed = |p: &[usize]| {
        let mut e = a[0].expr().clone();
        Expr::list(p.iter().map(|k| {
            let (n, next) = match e.as_assoc().and_then(|a| a.nth(*k)) {
                Some((name, v)) => (Expr::fn1(sym::KEY, name.clone()), v.clone()),
                None => (Expr::from(*k as i64 + 1), e.at(*k).unwrap_or(Expr::null())),
            };
            e = next;
            n
        }).collect())
    };
    let ask = |p: &[usize]| {
        let k = keyed(p);
        let one = if p.len() == 1 { k.at(0).unwrap() } else { k.clone() };
        // The first rule that fits is used, each in its own way of writing a place
        asked.iter().rev().fold(Expr::null(), |rest, (whole, r)| Expr::fn2(sym::REPLACE, if *whole { k.clone() } else { one.clone() }, Expr::list(vec![r.clone(), Expr::fn2(sym::RULE_DELAYED, Expr::fn1(sym::BLANK, Expr::null()).with_args(vec![]), rest)])))
    };
    let calls: Vec<Expr> = at.iter().map(|p| ask(p)).collect();
    let (l, look) = (a[0].clone(), r.firm());
    batch(calls, move |cx, v| {
        cx.owes(&look);
        let new = |k: usize| v.expr().at(k).filter(|x| x.is_list() && x.len() == 2 && x.at(0).and_then(|s| s.as_str().map(|s| s == "here")) == Some(true)).and_then(|x| x.at(1));
        let hits: Vec<usize> = (0..at.len()).filter(|k| new(*k).is_some()).collect();
        // A part inside another one that goes is not changed
        let inside = |p: &[usize]| hits.iter().any(|k| at[*k].len() < p.len() && p.starts_with(&at[*k]));
        let mut places: Vec<(Vec<usize>, usize)> = hits.iter().filter(|k| !inside(&at[**k])).map(|k| (at[*k].clone(), *k)).collect();
        places.sort();
        let p = v.prov().whole();
        let r = edit(cx, &l, &places, 0, &mut |x, k| {
            let n = new(k).expect("it was there");
            match x.as_ref().and_then(|x| x.expr().args_if(sym::RULE)).filter(|r| r.len() == 2 && l.expr().as_assoc().is_some()) {
                Some([name, _]) => vec![Val::new(Expr::fn2(sym::RULE, name.clone(), n), p.clone())],
                _ => vec![Val::new(n, p.clone())],
            }
        })?;
        cx.owes(&p);
        give(cx, r)
    })
}
/// `MapAt[f, e, places]`.
pub(super) fn map_at(cx: &mut Cx, a: &[Val]) -> R {
    if !listy(cx, a[1].expr(), "MapAt")? {
        return Ok(Out::Same);
    }
    let Some(v) = places(cx, a[2].expr())? else {
        return if a[2].is_list() || a[2].expr().is_number() { not_places(cx, a[2].expr()) } else { Ok(Out::Same) };
    };
    let f = a[0].guarded();
    // `All` and spans name many places at once.
    let mut all = vec![];
    for p in v {
        spread(cx, a[1].expr(), &p, &mut vec![], &mut all)?;
    }
    let v = edit(cx, &a[1], &sorted(all), 0, &mut |x, _| {
        let x = x.expect("the place exists");
        let apply = |x: &Val| Val::plain(Expr::apply(f.clone(), vec![x.guarded()]));
        match x.expr().args_if(sym::RULE).filter(|_| a[1].expr().as_assoc().is_some()) {
            Some([k, y]) => vec![Val::plain(Expr::fn2(sym::RULE, k.clone(), apply(&Val::new(y.clone(), x.prov().clone())).expr().clone()))],
            _ => vec![apply(&x)],
        }
    })?;
    cx.owes(&a[2].firm());
    Ok(Out::Eval(v.again()))
}
fn spread(cx: &mut Cx, e: &Expr, p: &[Expr], done: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) -> Result<(), Stop> {
    let Some((s, rest)) = p.split_first() else {
        out.push(done.clone());
        return Ok(());
    };
    if p.len() + done.len() > 64 || view::is_atom(e) {
        return cx.refuse(Kind::Input, format!("{} has no parts", e.text(60).0));
    }
    let v: Vec<usize> = match at(cx, e, s)? {
        Some(At::One(j)) => vec![j],
        Some(At::Run(r)) => r.iter().collect(),
        Some(At::Many(v)) => v,
        _ => return not_places(cx, s),
    };
    cx.spend(4 * v.len() as u64)?;
    for j in v {
        done.push(j);
        spread(cx, &view::grouped(Val::plain(e.clone()).el(j).expr()), rest, done, out)?;
        done.pop();
    }
    Ok(())
}
/// `Extract[e, place]` and `Extract[e, {place, ...}]`, with a third argument a function put around each.
pub(super) fn extract(cx: &mut Cx, a: &[Val]) -> R {
    if !listy(cx, a[0].expr(), "Extract")? {
        return Ok(Out::Same);
    }
    let s = a[1].expr();
    let Some(v) = places(cx, s)? else {
        return if s.is_list() || s.is_number() { not_places(cx, s) } else { Ok(Out::Same) };
    };
    let many = s.is_list() && s.args().first().is_none_or(|p| p.is_list());
    let mut out = vec![];
    let held = cx.holds(a[0].expr().head()) || v.iter().any(|p| p.len() > 1) && a[0].expr().any(&mut |t| !t.is_atom() && cx.holds(t.head()));
    for p in v {
        cx.spend(32)?;
        let p: Vec<Val> = p.into_iter().map(Val::plain).collect();
        let Some(x) = get(cx, Val::new(a[0].expr().clone(), a[0].prov().clone()), &p)? else { return Ok(Out::Same) };
        out.push(match a.get(2) {
            Some(h) => Val::plain(Expr::apply(h.guarded(), vec![x.guarded()])),
            None => x,
        });
    }
    cx.owes(&a[1].firm());
    let r = if many { list(out, Prov::NONE) } else { out.pop().expect("one place") };
    match held || a.len() > 2 {
        true => Ok(Out::Eval(r.again())),
        false => value(cx, r),
    }
}
/// A list of calls that have been evaluated, put into the place of what they were made from.
pub(super) struct Filled(pub Val, pub Prov);
impl Resume for Filled {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let new = Val::new(v, cx.came());
        let out = rebuilt(&self.0, new.els().collect(), self.1.and(&new.prov().level()));
        give(cx, out)
    }
    fn looks(&self) -> bool {
        false
    }
}
/// The values of `calls`, one for each element of `v`, with the shape of `v`.
pub(super) fn filled(v: &Val, calls: Vec<Expr>) -> Out {
    match v.expr().as_assoc() {
        Some(_) => Out::Then(Expr::list(calls), Box::new(Filled(v.clone(), v.prov().level()))),
        None => Out::Eval(guard(v.expr().with_args(calls), v.prov().level())),
    }
}
