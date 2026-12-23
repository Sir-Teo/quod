//! Changing a part of what a name stands for, without making a copy: `l[[i]] = v`, `as[k] = v`, `AppendTo[l, v]`.
//!
//! The value is taken out of the definition, changed, and put back. Nobody else holds it then, so a loop over all elements
//! takes time in proportion to their number. If another name has the same value, the first change makes a copy.
use super::*;
use crate::data::part::{self, Change};

impl Kernel {
    /// Is `l` a part of the value of a name, or the name itself in a command that changes values? Which name, and what
    /// says where. `as[k]` is such a part if `as` stands for an association, and `as[j][k]` too.
    pub(super) fn place(&self, l: &Expr) -> Option<(Sym, Vec<Expr>)> {
        if let Some([x, at @ ..]) = l.args_if(sym::PART) {
            return Some((x.as_sym()?, at.to_vec())).filter(|p| !p.1.is_empty());
        }
        let mut keys = vec![];
        let mut l = l;
        while !l.is_atom() {
            keys.extend(l.args().iter().rev().map(|k| Expr::fn1(sym::KEY, k.clone())));
            l = l.head();
        }
        let s = l.as_sym().filter(|_| !keys.is_empty())?;
        self.defs.get(s)?.own.as_ref()?.0.as_assoc()?;
        keys.reverse();
        Some((s, keys))
    }
    /// `s = Append[s, x]` is `AppendTo[s, x]`, which needs no copy; the same for `Prepend` and `StringJoin`.
    pub(super) fn grows(&self, l: &Expr, r: &Expr) -> Option<(Expr, Expr)> {
        let to = match r.head_sym()? {
            sym::APPEND => sym::APPEND_TO,
            sym::PREPEND => sym::PREPEND_TO,
            sym::STRING_JOIN => sym::STRING_JOIN,
            _ => return None,
        };
        let s = self.name(l)?;
        let (v, x) = match r.args() {
            [s, x] if s == l && (to != sym::STRING_JOIN || x.as_str().is_some()) => (&self.defs.get(self.name(s)?)?.own.as_ref()?.0, x.clone()),
            [s, more @ ..] if to == sym::STRING_JOIN && s == l => (&self.defs.get(self.name(s)?)?.own.as_ref()?.0, Expr::of(to, more.to_vec())),
            _ => return None,
        };
        // `x` must not change `s` before it is read.
        let fits = if to == sym::STRING_JOIN { v.as_str().is_some() } else { v.is_list() || v.as_assoc().is_some() };
        (fits && self.quick(&Expr::symbol(s)).is_some() && !self.acts(&x) && !self.taken(s)).then(|| (Expr::fn2(to, l.clone(), Expr::null()), x))
    }
    /// A command such as `AppendTo` for something that is not simply a name or a part of its value: `f[1]`, or a name whose
    /// value is not a list.
    pub(super) fn change_elsewhere(&mut self, e: &Expr, l: Expr, r: Expr) -> R<Act> {
        if let Some(s) = l.as_sym() {
            let q = std::mem::take(&mut self.prov);
            return self.change(e, s, &[], Val::new(r, q), Prov::NONE);
        }
        if l.is_atom() {
            return self.cx.refuse(Kind::Input, format!("{l} has no value that could be changed"));
        }
        let new = Expr::apply(plainly(e), vec![l.clone(), guard(r, std::mem::take(&mut self.prov))]);
        Ok(Act::Eval(Expr::fn2(sym::SET, l, new)))
    }
    /// Carry out the change that `e` asks for at `at` in the value of `s`, with `new`. `look`: what `at` depends on.
    pub(super) fn change(&mut self, e: &Expr, s: Sym, mut at: &[Expr], mut new: Val, look: Prov) -> R<Act> {
        self.changeable(s)?;
        if s == sym::ASSUMPTIONS {
            return self.cx.refuse(Kind::Unsupported, "Assumptions are changed as a whole, as in $Assumptions = $Assumptions && x > 0");
        }
        if e.head_sym() == Some(sym::UNSET) {
            // `as[k] =.` takes the key out.
            let Some((k, rest)) = at.split_last().and_then(|(k, rest)| Some((k.args_if(sym::KEY)?.first()?, rest))) else {
                return self.cx.refuse(Kind::Input, format!("Only the values of names and the keys of associations can be unset. Use Delete or ReplacePart for a part of {s}"));
            };
            (at, new) = (rest, Val::new(k.clone(), Prov::NONE));
        }
        let Some((old, _)) = self.defs.get(s).filter(|d| d.has_value(s)).and_then(|d| d.own.as_ref()) else {
            return self.cx.refuse(Kind::Input, format!("{s} has no value yet, so there is nothing in it to change"));
        };
        let how = match e.head_sym() {
            Some(sym::APPEND_TO | sym::ASSOCIATE_TO) => Change::Append,
            Some(sym::PREPEND_TO) => Change::Prepend,
            Some(sym::KEY_DROP_FROM | sym::UNSET) => Change::Drop,
            Some(sym::STRING_JOIN) => Change::Text,
            _ => Change::Put,
        };
        if how != Change::Put && new.expr().head_sym() == Some(sym::SEQUENCE) {
            return self.cx.refuse(Kind::Input, format!("{} takes one value here, and {} is several or none", e.head(), new.expr().text(60).0));
        }
        let whole = at.is_empty() && how != Change::Put;
        if whole && !(self.quick(&Expr::symbol(s)).is_some() && (old.is_list() || old.as_assoc().is_some() || old.as_str().is_some() && new.expr().as_str().is_some())) {
            // The long way: what `s` stands for has to be evaluated first, or what comes out.
            let new = Expr::apply(plainly(e), vec![Expr::fn1(sym::EVALUATE, Expr::symbol(s)), guard(new.expr().clone(), new.prov().clone())]);
            return Ok(Act::Eval(Expr::fn2(sym::SET, Expr::symbol(s), new)));
        }
        // A sequence comes apart when the list is looked at again.
        let ready = self.defs.ready(old) && new.expr().head_sym() != Some(sym::SEQUENCE) && (self.defs.ready(new.expr()) || new.expr().bloom() == 0);
        self.escape(s, new.expr());
        let standing = self.standing().and(&look.firm());
        let (mut v, mut p) = self.defs.edit(s).own.take().expect("there was a value");
        let r = part::change(&mut Cx::of(self), (&mut v, &mut p), at, &new, how);
        p.join(&standing);
        self.defs.edit(s).own = Some((v.clone(), p.clone()));
        if r? && ready {
            self.defs.stamp(&v);
        }
        Ok(match (how, e.head_sym()) {
            (Change::Put, Some(sym::SET_DELAYED)) | (_, Some(sym::UNSET)) => self.ret(Expr::null(), Prov::NONE),
            (Change::Put, _) => self.ret(new.expr().clone(), new.prov().clone()),
            _ => self.ret(v, p),
        })
    }
    /// `as[k...]`, where the head has just become an association. What the other values depend on does not matter, so it goes
    /// along as if it were an argument.
    pub(super) fn keys(&mut self, v: Expr, e: &Expr) -> R<Act> {
        let base = self.vals.len();
        let p = std::mem::take(&mut self.prov);
        self.ver = self.defs.version();
        let e = Expr::apply(v.clone(), std::iter::once(Expr::null()).chain(e.args().iter().cloned()).collect());
        self.push_val(v, p);
        self.args(e, 1, base)
    }
    pub(super) fn key(&mut self, base: usize) -> R<Act> {
        let v: Vec<Val> = self.vals.drain(base..).zip(self.vprov.drain(base..)).map(|(v, p)| Val::new(v, p)).collect();
        let out = self.lend(base, |cx, _| part::keyed(cx, &v));
        self.finish(out, Prov::NONE, false)
    }
    /// `Select[EvenQ][l]` is `Select[l, EvenQ]`, for the functions that say so.
    pub(super) fn operator(&mut self, h: &Expr, base: usize) -> Option<Act> {
        let s = h.head_sym()?;
        let a = self.reg.get(s)?.attrs & (attr::OPERATOR | attr::OPERATOR_LAST);
        let ([f], 1) = (h.args(), self.vals.len() - base) else { return None };
        if a == 0 {
            return None;
        }
        let x = guard(self.vals.pop()?, self.vprov.pop()?);
        Some(Act::Eval(if a & attr::OPERATOR != 0 { Expr::fn2(s, f.clone(), x) } else { Expr::fn2(s, x, f.clone()) }))
    }
}
/// The function that gives the new value for a command that changes one.
fn plainly(e: &Expr) -> Expr {
    match e.head_sym() {
        Some(sym::KEY_DROP_FROM | sym::UNSET) => Expr::sym("KeyDrop"),
        Some(sym::PREPEND_TO) => Expr::symbol(sym::PREPEND),
        Some(sym::STRING_JOIN) => Expr::symbol(sym::STRING_JOIN),
        _ => Expr::symbol(sym::APPEND),
    }
}
