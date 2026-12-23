//! Heads whose arguments the evaluator handles itself: branches, loops, scopes, assumptions.
use super::*;

impl Kernel {
    /// Heads whose arguments the evaluator handles itself. `None`: this one is an ordinary call after all.
    pub(super) fn core(&mut self, h: Sym, e: &Expr) -> R<Option<Act>> {
        let a = e.args();
        let base = self.vals.len() as u32;
        Ok(Some(match (h, a) {
            (sym::IF, [t, _, ..]) if a.len() <= 4 => {
                self.push(Frame::If { e: e.clone() })?;
                Act::Eval(t.clone())
            }
            (sym::COMPOUND, [x, ..]) => {
                if a.len() > 1 {
                    self.push(Frame::Seq { e: e.clone(), i: 1 })?;
                }
                Act::Eval(x.clone())
            }
            (sym::AND | sym::OR, [x, ..]) => {
                self.push(Frame::AndOr { e: e.clone(), i: 0, base, open: self.open.clone(), ver: self.defs.version() })?;
                Act::Eval(x.clone())
            }
            (sym::SET, [l, r]) => {
                if let Some((e, r)) = self.grows(l, r) {
                    self.push(Frame::Set { e })?;
                    return Ok(Some(Act::Eval(r)));
                }
                self.push(Frame::Set { e: e.clone() })?;
                Act::Eval(r.clone())
            }
            (sym::APPEND_TO | sym::PREPEND_TO | sym::ASSOCIATE_TO | sym::KEY_DROP_FROM, [_, r]) => {
                self.push(Frame::Set { e: e.clone() })?;
                Act::Eval(r.clone())
            }
            (sym::SET_DELAYED, [_, _]) => {
                let (e, p) = self.closed(e)?;
                if let Some([x]) = e.args()[1].args_if(sym::EVALUATE) {
                    let x = x.clone();
                    self.under(p)?;
                    self.push(Frame::Set { e })?;
                    return Ok(Some(Act::Eval(x)));
                }
                self.prov = p;
                self.assign(&e, e.args()[1].clone())?
            }
            (sym::EVALUATE, [x]) => Act::Eval(x.clone()),
            (sym::CONDITIONAL, [v, c]) => {
                let (c, p) = self.closed(c)?;
                self.next_check(Box::new(Check { value: v.clone(), keep: p, todo: vec![Cond::new(c, Why::Rewrite)], now: 0, fresh: true }))?
            }
            (sym::MODULE | sym::WITH, [_, _]) => {
                // Not part of a definition: give it slots of its own.
                let (c, p) = self.closed(e)?;
                let l = self.compiled(&c, usize::MAX, |c| {
                    let mut n = 0;
                    let body = lower::scopes(c, &[], &mut n);
                    (body.len() == 3).then_some(Lambda { params: 0, slots: n, body })
                })?;
                let start = self.env.len();
                self.env.resize(start + l.slots as usize, Expr::null());
                self.eprov.resize(start + l.slots as usize, Prov::NONE);
                return self.enter(start, l.body.clone(), p, &Prov::NONE).map(Some);
            }
            (sym::MODULE | sym::WITH, [_, _, _]) if lower::lowered(e) => self.with(e.clone(), 0, base as usize)?,
            (sym::WHILE, [t, ..]) if a.len() <= 2 => {
                self.push(Frame::While { e: e.clone(), body: false, base })?;
                Act::Eval(t.clone())
            }
            (sym::DO | sym::TABLE | sym::SUM, [_, it]) => {
                let v = iterator(it);
                if v.is_empty() {
                    return self.cx.refuse(Kind::Input, "An iterator needs at least the number of rounds");
                }
                let bounds = if v.len() == 1 { v } else { &v[1..] };
                let r = Expr::of(sym::SLOTS, bounds.to_vec());
                self.push(Frame::Range { e: e.clone(), base })?;
                Act::Eval(r)
            }
            (sym::AND | sym::OR, []) => self.ret(Expr::bool(h == sym::AND), Prov::NONE),
            (sym::BLOCK, [l, _]) => {
                if !l.is_list() {
                    return self.cx.refuse(Kind::Input, "Block needs a list of names");
                }
                self.cx.spend(32 * l.len() as u64)?;
                let mut inits = vec![];
                for x in l.args() {
                    let (s, init) = match x.args_if(sym::SET) {
                        Some([s, r]) => (self.name(s), Some(r)),
                        _ => (self.name(x), None),
                    };
                    let Some(s) = s else { return self.cx.refuse(Kind::Input, "Block needs a list of names") };
                    if self.taken(s) {
                        return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be reassigned"));
                    }
                    inits.extend(init.cloned());
                }
                self.push(Frame::Inits { e: e.clone() })?;
                Act::Eval(Expr::of(sym::SLOTS, inits))
            }
            (sym::ASSUMING, [p, x]) => {
                let (p, q) = self.closed(p)?;
                self.under(q)?;
                let new = self.cx.facts.with([p]);
                self.defs.touch_buckets(new.bloom());
                let old = std::mem::replace(&mut self.cx.facts, new);
                self.push(Frame::Assume(Box::new(old)))?;
                Act::Eval(x.clone())
            }
            (sym::CATCH, [x]) => {
                self.push(Frame::Catch { base })?;
                Act::Eval(x.clone())
            }
            (sym::BREAK | sym::CONTINUE, []) => {
                self.prov = Prov::NONE;
                return Err(if h == sym::BREAK { Stop::Break } else { Stop::Continue });
            }
            _ => return Ok(None),
        }))
    }
    /// Initial values of a lowered `Module` or `With`, from number `i` on; then the body.
    pub(super) fn with(&mut self, e: Expr, i: usize, base: usize) -> R<Act> {
        let decl = e.args()[0].args();
        if let Some(k) = (i..decl.len()).find(|k| !decl[*k].args().is_empty()) {
            let r = decl[k].args()[1].clone();
            self.push(Frame::With { e, i: k as u32, base: base as u32 })?;
            return Ok(Act::Eval(r));
        }
        self.cx.spend(16 * decl.len() as u64)?;
        let module = e.head().is(sym::MODULE);
        let n = decl.len() as u32;
        let first = if module { self.serials.take(n).map_or_else(|| self.no_names(), Ok)? } else { 0 };
        let standing = if module { self.standing() } else { Prov::NONE };
        let mut k = base;
        for (j, (d, name)) in decl.iter().zip(e.args()[2].args()).enumerate() {
            let slot = d.as_sym().or_else(|| d.args()[0].as_sym()).and_then(|s| s.as_local()).unwrap() + self.at;
            let init = (!d.args().is_empty()).then(|| {
                k += 1;
                (std::mem::take(&mut self.vals[k - 1]), std::mem::take(&mut self.vprov[k - 1]))
            });
            if module {
                let t = name.as_sym().unwrap().temporary(first + j as u32);
                if let Some((v, p)) = init {
                    self.defs.edit(t).own = Some((v, p.and(&standing)));
                }
                (self.env[slot], self.eprov[slot]) = (Expr::symbol(t), Prov::NONE);
            } else if let Some((v, p)) = init {
                (self.env[slot], self.eprov[slot]) = (v, p);
            }
        }
        self.cut(base);
        if module {
            let prev = std::mem::replace(&mut self.inner, first);
            self.push(Frame::Temps { first, n, prev })?;
        }
        Ok(Act::Eval(e.args()[1].clone()))
    }
    /// `r` is about to be kept by `s`, which may live longer than the variables that `r` mentions.
    pub(super) fn escape(&mut self, s: Sym, r: &Expr) {
        self.escaped |= r.flags() & flag::TEMP != 0 && s.serial() < self.inner;
    }
    pub(super) fn drop_temps(&mut self, first: u32, n: u32, v: Option<&Expr>) {
        // A variable that is still mentioned by the result or by a definition has to live on.
        if self.escaped || v.is_some_and(|v| v.flags() & flag::TEMP != 0) {
            return;
        }
        self.defs.drop_temps(first, n);
    }
    pub(super) fn next_round(&mut self, mut l: Box<Loop>) -> R<Act> {
        self.cx.spend(8)?;
        let v = match &mut l.it {
            Iter::Int { next, end, step } => {
                let n = *next;
                if if *step > 0 { n > *end } else { n < *end } {
                    None
                } else {
                    // Past the end of the machine range is past the end.
                    match n.checked_add(*step) {
                        Some(m) => *next = m,
                        None => (*next, *end) = if *step > 0 { (1, 0) } else { (0, 1) },
                    }
                    Some(Expr::from(n))
                }
            }
            Iter::Items { list, k } => {
                *k += 1;
                list.at(*k - 1)
            }
        };
        if let Some(v) = v {
            if let Some(s) = l.var {
                self.defs.edit(s).own = Some((v, Prov::NONE));
            }
            let body = l.body.clone();
            l.top = self.vals.len() as u32;
            self.push(Frame::Loop(l))?;
            return Ok(Act::Eval(body));
        }
        self.finish_loop(l)
    }
    /// The end of what a loop or a `Block` did to `s`.
    pub(super) fn release(&mut self, s: Sym, old: Option<Arc<SymDef>>) {
        self.bound.pop();
        self.defs.restore(s, old);
    }
    pub(super) fn finish_loop(&mut self, l: Box<Loop>) -> R<Act> {
        if let Some(s) = l.var {
            self.release(s, l.saved);
        }
        let base = l.base as usize;
        match l.what {
            What::Do => Ok(self.ret(Expr::null(), l.add)),
            What::Table => {
                // Elements that mention the variable must be looked at again now that it has its old meaning.
                let again = l.var.map_or(0, quod_expr::symbol_bit);
                if again != 0 && self.vals[base..].iter().any(|v| v.bloom() & again != 0) {
                    let v = self.vals.drain(base..).zip(self.vprov.drain(base..)).map(|(v, p)| guard(v, p)).collect();
                    self.under(l.add)?;
                    return Ok(Act::Eval(Expr::list(v)));
                }
                let r = self.rebuild(Expr::symbol(sym::LIST), None, base);
                self.prov.join(&l.add);
                Ok(r)
            }
            What::Sum => {
                let v = self.vals.split_off(base).into_iter().zip(self.vprov.split_off(base)).map(|(v, p)| guard(v, p)).collect();
                self.under(l.add)?;
                Ok(Act::Eval(Expr::of(sym::PLUS, v)))
            }
        }
    }
    pub(super) fn range(&mut self, e: &Expr, r: &Expr, base: usize, add: Prov) -> R<Act> {
        let it = iterator(&e.args()[1]);
        let var = if it.len() > 1 { self.name(&it[0]) } else { None };
        if it.len() > 1 && var.is_none_or(|v| self.taken(v)) {
            return self.cx.refuse(Kind::Input, "The variable of an iterator must be a name that is not built in");
        }
        let int = |k: usize| r.args().get(k).and_then(|x| x.as_i64()).filter(|n| *n != i64::MIN);
        let items = var.is_some() && r.len() == 1 && r.args()[0].is_list();
        if !items && (r.len() > 3 || (0..r.len()).any(|k| int(k).is_none())) {
            let shown = self.closed(&e.args()[1])?.0;
            return self.cx.refuse(Kind::Unsupported, format!("The range {shown} is not made of whole numbers"));
        }
        let it = match r.len() {
            1 if items => Iter::Items { list: r.args()[0].clone(), k: 0 },
            1 => Iter::Int { next: 1, end: int(0).unwrap(), step: 1 },
            2 => Iter::Int { next: int(0).unwrap(), end: int(1).unwrap(), step: 1 },
            _ => Iter::Int { next: int(0).unwrap(), end: int(1).unwrap(), step: int(2).unwrap() },
        };
        let what = match e.head_sym() {
            Some(sym::TABLE) => What::Table,
            Some(sym::SUM) => What::Sum,
            _ => What::Do,
        };
        let mut _room = None;
        if let Iter::Int { next, end, step } = it {
            if step == 0 {
                let shown = self.closed(&e.args()[1])?.0;
                return self.cx.refuse(Kind::Input, format!("The range {shown} never moves on, because its step is 0"));
            }
            let n = ((end as i128 - next as i128) / step as i128 + 1).max(0) as u64;
            if what != What::Do {
                // 24 bytes per element; ask for them before starting, not when they are gone.
                _room = Some(self.cx.reserve(n.saturating_mul(24))?);
            }
        }
        let body = e.args()[0].clone();
        let saved = var.and_then(|s| self.defs.take(s));
        self.bound.extend(var);
        self.next_round(Box::new(Loop { what, var, saved, it, body, base: base as u32, top: base as u32, add, _room }))
    }
}
/// `{i, a, b}` without the braces; `n` alone is `{n}`.
fn iterator(it: &Expr) -> &[Expr] {
    if it.is_list() { it.args() } else { std::slice::from_ref(it) }
}
