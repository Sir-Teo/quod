//! Assignments and definitions.
//!
//! A definition is kept with a symbol: with `f` for `f[x_]` (`down`) and `f[a_][b_]` (`sub`), with `g` for `g /: f[g[x_]]`
//! (`up`). `UpSet` keeps it with every symbol on the first level, `TagSet` with the one it names.
use super::*;
use crate::language::defs::Lits;

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Down,
    Sub,
    Up,
}
/// The call on the left side of a definition, without the conditions around it.
pub(super) fn call_of(mut l: &Expr) -> &Expr {
    while let (Some(sym::CONDITION), [x, _]) | (Some(sym::HOLD_PATTERN), [x]) = (l.head_sym(), l.args()) {
        l = x;
    }
    l
}
/// The same left side around another call.
fn around(l: &Expr, call: Expr) -> Expr {
    match (l.head_sym(), l.args()) {
        (Some(sym::CONDITION), [x, c]) => Expr::fn2(sym::CONDITION, around(x, call), c.clone()),
        (Some(sym::HOLD_PATTERN), [x]) => Expr::fn1(sym::HOLD_PATTERN, around(x, call)),
        _ => call,
    }
}
/// `f` of `f[a][b]`.
pub(super) fn base_of(e: &Expr) -> Option<Sym> {
    let mut h = e.head();
    while !h.is_atom() {
        h = h.head();
    }
    h.as_sym()
}
/// The symbol with which `x`, an argument of a call, would keep a definition for that call.
fn tag_of(mut x: &Expr) -> Option<Sym> {
    loop {
        x = match (x.head_sym(), x.args()) {
            (Some(sym::PATTERN), [_, q]) | (Some(sym::HOLD_PATTERN | sym::LONGEST | sym::SHORTEST | sym::REPEATED | sym::REPEATED_NULL), [q, ..]) => q,
            (Some(sym::CONDITION | sym::PATTERN_TEST), [q, _]) | (Some(sym::OPTIONAL), [q, ..]) => q,
            (Some(sym::BLANK | sym::BLANK_SEQ | sym::BLANK_NULL_SEQ), [h]) => return h.as_sym(),
            _ => return x.as_sym().or_else(|| (!x.is_atom()).then(|| base_of(x)).flatten()),
        };
    }
}
/// The left side of the assignment `e`.
fn left(e: &Expr) -> &Expr {
    let a = e.args();
    if matches!(e.head_sym(), Some(sym::UNSET | sym::TAG_UNSET)) { &a[a.len() - 1] } else { &a[a.len() - 2] }
}

impl Kernel {
    /// Definitions of `s` may be changed.
    pub(super) fn changeable(&self, s: Sym) -> R<()> {
        if self.taken(s) && !self.loading {
            return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be redefined"));
        }
        if !self.loading && self.attrs(s) & attr::PROTECTED != 0 {
            return self.cx.refuse(Kind::Input, format!("{s} is protected. Enter Unprotect[{s}] first"));
        }
        Ok(())
    }
    /// `e` is the assignment, `r` its right side, and `self.prov` what that depends on.
    pub(super) fn assign(&mut self, e: &Expr, r: Expr) -> R<Act> {
        let (l, q) = self.closed(left(e))?;
        self.prov.join(&q);
        let h = e.head_sym().unwrap();
        let grows = matches!(h, sym::APPEND_TO | sym::PREPEND_TO | sym::ASSOCIATE_TO | sym::KEY_DROP_FROM | sym::STRING_JOIN);
        if let Some((s, specs)) = self.place(&l).filter(|_| grows || matches!(h, sym::SET | sym::SET_DELAYED | sym::UNSET)) {
            let p = std::mem::take(&mut self.prov);
            self.vals.push(r);
            self.vprov.push(p);
            self.push(Frame::Change { e: e.clone(), s })?;
            return Ok(Act::Eval(Expr::of(sym::SLOTS, specs)));
        }
        if grows {
            return self.change_elsewhere(e, l, r);
        }
        let tag = match h {
            sym::TAGSET | sym::TAGSET_DELAYED | sym::TAG_UNSET => match self.name(&e.args()[0]) {
                None => return self.cx.refuse(Kind::Input, format!("{} is not a name that could keep a definition", e.args()[0])),
                t => t,
            },
            _ => None,
        };
        if let Some(s) = l.as_sym() {
            if h == sym::UPSET || h == sym::UPSET_DELAYED || tag.is_some_and(|t| t != s) {
                return self.cx.refuse(Kind::Input, format!("{s} has no parts that could keep this definition. Use {s} = ... instead"));
            }
            if self.taken(s) {
                return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be reassigned"));
            }
            self.changeable(s)?;
            let p = std::mem::take(&mut self.prov);
            if s == sym::ASSUMPTIONS {
                let none = self.cx.facts.none();
                self.assume(if h == sym::UNSET { none } else { none.with([r.clone()]) });
                return Ok(self.assigned(h, r, p));
            }
            if h == sym::UNSET || h == sym::TAG_UNSET {
                self.forgotten(s, p);
                return Ok(self.ret(Expr::null(), Prov::NONE));
            }
            self.escape(s, &r);
            let q = p.clone().and(&self.standing());
            let d = self.defs.edit(s);
            (d.own, d.stays) = (Some((r.clone(), q)), Prov::NONE);
            return Ok(self.assigned(h, r, p));
        }
        if l.is_list() && matches!(h, sym::SET | sym::SET_DELAYED | sym::UNSET) {
            let p = std::mem::take(&mut self.prov);
            if h != sym::UNSET && (!r.is_list() || r.len() != l.len()) {
                let what = if r.is_list() { format!("there are {} values for {} names", r.len(), l.len()) } else { format!("{} is not a list", r.text(60).0) };
                return self.cx.refuse(Kind::Input, format!("Each name on the left needs one value on the right, but {what}"));
            }
            return self.each(Box::new(Each { head: h, left: l, right: Val::new(r, p), k: 0 }));
        }
        if let (Some(sym::EVALUATE), [_]) = (l.head_sym(), l.args()) {
            // Which name is meant has to be worked out first.
            let p = std::mem::take(&mut self.prov);
            let x = l.args()[0].clone();
            self.push(Frame::Left(Box::new((Expr::fn2(h, Expr::null(), Expr::null()), r, p))))?;
            return Ok(Act::Eval(x));
        }
        let c = call_of(&l);
        if c.is_atom() {
            return self.cx.refuse(Kind::Input, format!("{l} can't be given a definition"));
        }
        if tag.is_none() && matches!(c.head_sym(), Some(sym::ATTRIBUTES | sym::OPTIONS | sym::DEFAULT | sym::MESSAGE_NAME)) {
            return self.set_about(h, c, r);
        }
        self.shallow([&l])?;
        let parts = self.parts(c);
        let p = std::mem::take(&mut self.prov);
        self.vals.push(r);
        self.vprov.push(p);
        let tag = tag.map_or(Expr::null(), Expr::symbol);
        self.push(Frame::SetTo { e: Expr::of(h, vec![tag, l.clone()]) })?;
        Ok(Act::Eval(parts))
    }
    pub(super) fn assigned(&mut self, h: Sym, r: Expr, p: Prov) -> Act {
        if matches!(h, sym::SET | sym::UPSET | sym::TAGSET) { self.ret(r, p) } else { self.ret(Expr::null(), Prov::NONE) }
    }
    /// The arguments on a left side are evaluated, as far as the function evaluates arguments, and the call is not.
    fn parts(&self, c: &Expr) -> Expr {
        let at = c.head().as_sym().map_or(0, |s| self.attrs(s));
        let mut v = vec![if c.head().is_atom() { c.head().clone() } else { self.parts(c.head()) }];
        for (i, x) in c.args().iter().enumerate() {
            let held = at & if i == 0 { attr::HOLD_FIRST } else { attr::HOLD_REST } != 0 && (at & attr::COMPLETE != 0 || x.head_sym() != Some(sym::EVALUATE));
            v.push(if held { Expr::fn1(sym::UNEVALUATED, x.clone()) } else { x.clone() });
        }
        Expr::of(sym::SLOTS, v)
    }
    /// `v` is what `parts` became; the right side waits on the stack.
    pub(super) fn set_to(&mut self, e: &Expr, v: &Expr) -> R<Act> {
        fn joined(v: &Expr) -> Expr {
            let a = v.args();
            Expr::apply(if a[0].head_sym() == Some(sym::SLOTS) { joined(&a[0]) } else { a[0].clone() }, a[1..].to_vec())
        }
        let (r, p) = (self.vals.pop().unwrap(), self.vprov.pop().unwrap());
        let look = std::mem::take(&mut self.prov).whole();
        let h = e.head_sym().unwrap();
        let lhs = around(&e.args()[1], joined(v));
        self.define(h, e.args()[0].as_sym().filter(|t| *t != sym::NULL), lhs, r.clone(), p.clone().and(&look))
            .map(|found| if found { self.assigned(h, r, p) } else { self.ret(Expr::symbol(sym::FAILED), look) })
    }
    /// Give each name of a list its element.
    pub(super) fn each(&mut self, mut a: Box<Each>) -> R<Act> {
        let Some(l) = a.left.args().get(a.k).cloned() else {
            let (r, p) = (a.right.expr().clone(), a.right.prov().clone());
            return Ok(self.assigned(a.head, r, p));
        };
        self.cx.spend(16)?;
        let (r, p) = if a.head == sym::UNSET { (Expr::null(), Prov::NONE) } else { (a.right.expr().at(a.k).unwrap(), a.right.prov().part(a.k)) };
        a.k += 1;
        let e = if a.head == sym::UNSET { Expr::fn1(a.head, l) } else { Expr::fn2(a.head, l, Expr::null()) };
        self.push(Frame::Each(a))?;
        self.prov = p;
        self.assign(&e, r)
    }
    /// The value of `s` is gone. If that depends on something, a name that stands for itself says so.
    pub(super) fn forgotten(&mut self, s: Sym, p: Prov) {
        let p = p.whole().and(&self.standing());
        let d = self.defs.edit(s);
        (d.own, d.stays) = ((!p.is_none()).then(|| (Expr::symbol(s), p)), Prov::NONE);
    }
    /// Keep or forget a definition. False: there was nothing to forget.
    fn define(&mut self, h: Sym, tag: Option<Sym>, lhs: Expr, rhs: Expr, prov: Prov) -> R<bool> {
        let call = call_of(&lhs).clone();
        let base = base_of(&call);
        let own = if call.head().is_atom() { Place::Down } else { Place::Sub };
        let tags = || {
            let mut v: Vec<Sym> = vec![];
            for t in call.args().iter().filter_map(tag_of) {
                if !v.contains(&t) {
                    v.push(t);
                }
            }
            v
        };
        let to: Vec<(Sym, Place)> = match (h, tag, base) {
            (sym::UPSET | sym::UPSET_DELAYED, ..) => tags().into_iter().filter(|s| !self.taken(*s)).map(|s| (s, Place::Up)).collect(),
            (_, Some(t), b) if b != Some(t) => {
                if !tags().contains(&t) {
                    return self.cx.refuse(Kind::Input, format!("{t} does not stand in {} where it could keep the definition: it has to be an argument, or the function of an argument", call.text(80).0));
                }
                vec![(t, Place::Up)]
            }
            // How `f[x]` is written, or what its number is, is said about `f`.
            (_, None, Some(sym::N | sym::FORMAT)) if own == Place::Down && !call.is_empty() => match tag_of(&call.args()[0]) {
                Some(t) => vec![(t, Place::Up)],
                None => vec![],
            },
            (_, _, Some(b)) => vec![(b, own)],
            _ => vec![],
        };
        if to.is_empty() {
            return self.cx.refuse(Kind::Input, format!("{} can't be given a definition", lhs.text(80).0));
        }
        let prov = prov.and(&self.standing());
        let mut found = false;
        for (s, place) in to {
            self.changeable(s)?;
            if place == Place::Up && call.head().as_sym().is_some_and(|f| matches!(self.reg.get(f).map(|f| &f.imp), Some(Imp::Core))) {
                return self.cx.refuse(Kind::Unsupported, format!("{} works before its arguments are known, so {s} can't change what it does", call.head()));
            }
            if matches!(h, sym::UNSET | sym::TAG_UNSET) {
                found |= self.undefine(s, place, &lhs, &prov)?;
                continue;
            }
            found = true;
            self.escape(s, &rhs);
            self.escape(s, &lhs);
            self.keep(s, place, lhs.clone(), rhs.clone(), prov.clone())?;
        }
        Ok(found)
    }
    /// The arguments in the order in which a call has them when it is looked up.
    fn arranged(&self, lhs: &Expr) -> Expr {
        let call = call_of(lhs);
        let Some(h) = call.head().as_sym() else { return lhs.clone() };
        let at = self.attrs(h);
        if at & (attr::FLAT | attr::ORDERLESS) == 0 {
            return lhs.clone();
        }
        let mut v = vec![];
        for x in call.args() {
            match x.args_if(h) {
                Some(a) if at & attr::FLAT != 0 => v.extend_from_slice(a),
                _ => v.push(x.clone()),
            }
        }
        if at & attr::ORDERLESS != 0 {
            work::spend(2 * v.len() as u64 * (v.len() as u64 + 1).ilog2() as u64);
            v.sort_by(quod_expr::cmp);
        }
        around(lhs, call.with_args(v))
    }
    fn keep(&mut self, s: Sym, place: Place, lhs: Expr, rhs: Expr, prov: Prov) -> R<()> {
        let lhs = self.arranged(&lhs);
        // A call without patterns is found by its hash, unless it may be a part of another one.
        let flat = lhs.head().as_sym().is_some_and(|h| self.attrs(h) & attr::FLAT != 0);
        if place != Place::Up && lhs.flags() & flag::PATTERN == 0 && !flat && rhs.head_sym() != Some(sym::CONDITION) && lower::late(&rhs).is_none() {
            let h = call_hash(lhs.head(), lhs.args());
            let d = self.defs.edit(s);
            let v = if place == Place::Down { &mut d.lit } else { &mut d.more().sub_lit }.entry(h).or_default();
            match v.iter_mut().find(|x| x.0 == lhs) {
                Some(x) => (x.1, x.2) = (rhs, prov),
                None => v.push((lhs, rhs, prov)),
            }
            return Ok(());
        }
        let rule = Arc::new(self.rule(s, lhs, rhs, prov, false)?);
        let new = shape(&rule);
        let alike = |r: &Rule| r.prog.names.len() == rule.prog.names.len() && r.lhs.len() == rule.lhs.len() && shape(r) == new;
        let mut down = self.defs.get(s).map_or(vec![], |d| rules_in(d, place).to_vec());
        self.cx.spend(32 * down.len() as u64)?;
        let impure = rule.prog.impure || rule.cond.is_some() || rule.late;
        // The same pattern up to the names of its variables replaces the old definition.
        match down.iter().position(|r| alike(r)) {
            Some(k) => down[k] = Arc::new(Rule { age: down[k].age, ..Arc::into_inner(rule).expect("not shared yet") }),
            None => order::insert(&mut down, rule),
        }
        // If the budget ran out, the order may not be the right one, and the definition is not made.
        self.cx.spend(0)?;
        let d = self.defs.edit(s);
        d.impure |= impure;
        *rules_mut(d, place) = Arc::new(down);
        if impure {
            self.defs.impure |= quod_expr::symbol_bit(s);
        }
        if place == Place::Up {
            self.defs.ups |= quod_expr::symbol_bit(s);
        }
        Ok(())
    }
    /// `lhs` and `rhs` with the conditions that belong to them, ready to be tried. `of`: whose definition it is. `whole`:
    /// the conditions become part of the pattern, also where the evaluator could look at them for itself.
    pub(super) fn rule(&mut self, of: Sym, lhs: Expr, rhs: Expr, prov: Prov, whole: bool) -> R<Rule> {
        let shown = (lhs.clone(), rhs.clone());
        self.shallow([&lhs, &rhs])?;
        let (mut conds, mut l) = (vec![], &lhs);
        while let (Some(sym::CONDITION), [x, c]) = (l.head_sym(), l.args()) {
            conds.push(c.clone());
            l = x;
        }
        let mut lhs = if let Some([x]) = l.args_if(sym::HOLD_PATTERN) { x.clone() } else { l.clone() };
        let mut rhs = rhs;
        while let Some([x, c]) = rhs.args_if(sym::CONDITION) {
            conds.push(c.clone());
            rhs = x.clone();
        }
        let mut prog = self.program(&lhs);
        if (whole || prog.simple().is_none()) && !conds.is_empty() {
            // Such a pattern can match in several ways, and any of them may satisfy the condition.
            lhs = conds.drain(..).fold(lhs, |l, c| Expr::fn2(sym::CONDITION, l, c));
        }
        if !prog.options.is_empty() {
            let of = |e: &Expr| option_values(e, &prog.options, of);
            (lhs, rhs) = (of(&lhs), of(&rhs));
            conds.iter_mut().for_each(|c| *c = of(c));
        }
        if lhs.head_sym() == Some(sym::CONDITION) {
            prog = self.program(&lhs);
        }
        let late = lower::late(&rhs);
        let names: lower::Names = prog.names.iter().enumerate().map(|(i, s)| (*s, i as u32)).collect();
        let mut slots = names.len() as u32;
        let cond = conds.into_iter().reduce(|a, b| Expr::fn2(sym::AND, a, b)).map(|c| lower::scopes(&c, &names, &mut slots));
        let is_late = late.is_some();
        let rhs = lower::scopes(&late.unwrap_or(rhs), &names, &mut slots);
        let prov = match prov.is_none() {
            true => prov,
            // Conditions may mention the pattern variables.
            false => prov.whole().conds().iter().fold(prov.whole().unconditional(), |p, c| {
                let q = Prov::cond(lower::bind(&c.pred, &names), c.why);
                p.and(&c.call.as_ref().map_or(q.clone(), |f| q.open(&lower::bind(f, &names))))
            }),
        };
        Ok(Rule { simple: prog.simple(), age: self.defs.version(), prog: Arc::new(prog), lhs, rhs, cond, slots, prov, late: is_late, shown })
    }
    /// A pattern with the attributes and default values that functions have now.
    pub(super) fn program(&self, p: &Expr) -> Prog {
        Prog::new(p, &About { attrs: &|s| self.attrs(s), default: &|s, i, n| self.default_of(s, i, n) })
    }
    /// `Default[f, i, n]`: what an optional argument number `i` of `n` is when it is missing.
    pub(super) fn default_of(&self, s: Sym, i: usize, n: usize) -> Option<Expr> {
        match s {
            sym::PLUS => return Some(Expr::from(0)),
            sym::TIMES => return Some(Expr::from(1)),
            sym::POWER => return (i == 2).then(|| Expr::from(1)),
            _ => {}
        }
        let all = &self.defs.get(s)?.more.as_ref()?.default;
        [&[i, n][..], &[i], &[]].iter().find_map(|k| all.iter().find(|d| d.0 == **k)).map(|d| d.1.clone())
    }
    /// `f[2] =.`
    fn undefine(&mut self, s: Sym, place: Place, lhs: &Expr, prov: &Prov) -> R<bool> {
        let lhs = self.arranged(lhs);
        let Some(d) = self.defs.get(s) else { return Ok(false) };
        self.cx.spend(32 * rules_in(d, place).len() as u64)?;
        let new = shape_of(&lhs, &self.program(call_of(&lhs)).names);
        let k = rules_in(d, place).iter().position(|r| r.shown.0 == lhs || shape_of(&r.shown.0, &r.prog.names) == new);
        let h = call_hash(lhs.head(), lhs.args());
        let lits = match place {
            Place::Down => Some(&d.lit),
            Place::Sub => d.more.as_ref().map(|m| &m.sub_lit),
            Place::Up => None,
        };
        let lit = lits.and_then(|m| m.get(&h)).is_some_and(|v| v.iter().any(|x| x.0 == lhs));
        if k.is_none() && !lit {
            self.cx.note(format!("There is no definition for {}", lhs.text(80).0));
            return Ok(false);
        }
        let d = self.defs.edit(s);
        if let Some(k) = k {
            let mut v = rules_in(d, place).to_vec();
            v.remove(k);
            *rules_mut(d, place) = Arc::new(v);
        }
        if lit {
            let m = if place == Place::Down { &mut d.lit } else { &mut d.more().sub_lit };
            let v = m.get_mut(&h).unwrap();
            v.retain(|x| x.0 != lhs);
            if v.is_empty() {
                m.remove(&h);
            }
        }
        self.depends(s, prov);
        Ok(true)
    }
    /// Something about `s` changed that is not a value, and that it did depends on `p`: whoever uses the name is told.
    pub(super) fn depends(&mut self, s: Sym, p: &Prov) {
        let p = p.whole().and(&self.standing());
        if p.is_none() {
            return;
        }
        let d = self.defs.edit(s);
        let (v, q) = d.own.take().unwrap_or_else(|| (Expr::symbol(s), Prov::NONE));
        d.own = Some((v, q.and(&p)));
    }
    /// The attributes of `s` changed in a way that matters to patterns: definitions that mention it are compiled again.
    pub(super) fn recompile(&mut self, s: Sym) -> R<()> {
        self.defs.meaning += 1;
        let all = self.defs.symbols();
        self.cx.spend(8 * all.len() as u64)?;
        for t in all.into_iter().chain((s.serial() != 0).then_some(s)) {
            let d = self.defs.get(t).unwrap();
            let used = |e: &Expr| e.contains_sym(s);
            if t != s && !d.rules().any(|r| used(&r.lhs)) {
                continue;
            }
            for place in [Place::Down, Place::Sub, Place::Up] {
                let d = self.defs.get(t).unwrap();
                let old = rules_in(d, place).clone();
                // What was found by its hash may have to be found as a part now.
                let lits: Vec<(Expr, Expr, Prov)> = match place {
                    Place::Down if t == s => d.lit.values().flatten().cloned().collect(),
                    _ => vec![],
                };
                if lits.is_empty() && !old.iter().any(|r| used(&r.lhs)) {
                    continue;
                }
                let d = self.defs.edit(t);
                *rules_mut(d, place) = Arc::default();
                if place == Place::Down {
                    d.lit = Lits::default();
                }
                let mut old: Vec<&Arc<Rule>> = old.iter().collect();
                old.sort_by_key(|r| r.age);
                for r in old {
                    let names: Vec<Expr> = r.prog.names.iter().map(|s| Expr::symbol(*s)).collect();
                    let text = |e: &Expr| close(e, &names, &self.serials);
                    let w = r.prov.whole();
                    let prov = w.conds().iter().fold(Some(w.unconditional()), |p, c| {
                        let q = Prov::cond(text(&c.pred)?, c.why);
                        Some(p?.and(&match &c.call {
                            Some(f) => q.open(&text(f)?),
                            None => q,
                        }))
                    });
                    let Some(prov) = prov else { return self.no_names() };
                    self.keep(t, place, r.shown.0.clone(), r.shown.1.clone(), prov)?;
                }
                for (l, v, p) in lits {
                    self.keep(t, place, l, v, p)?;
                }
            }
        }
        Ok(())
    }
    /// The definitions of `s` as rules, as `DownValues` and the like show them.
    pub(super) fn listed(&mut self, what: &str, s: Sym) -> R<Expr> {
        let hold = |l: &Expr| if let Some([_]) = l.args_if(sym::HOLD_PATTERN) { l.clone() } else { Expr::fn1(sym::HOLD_PATTERN, l.clone()) };
        let rule = |l: &Expr, r: &Expr| Expr::fn2(sym::RULE_DELAYED, hold(l), r.clone());
        let Some(d) = self.defs.get(s) else { return Ok(Expr::list(vec![])) };
        let empty = Lits::default();
        let (lits, rules) = match what {
            "OwnValues" => return Ok(Expr::list(d.own.iter().filter(|_| d.has_value(s)).map(|o| rule(&Expr::symbol(s), &o.0)).collect())),
            "DownValues" => (&d.lit, rules_in(d, Place::Down)),
            "SubValues" => (d.more.as_ref().map_or(&empty, |m| &m.sub_lit), rules_in(d, Place::Sub)),
            _ => (&empty, rules_in(d, Place::Up)),
        };
        let mut v: Vec<(&Expr, &Expr, &Prov)> = lits.values().flatten().map(|l| (&l.0, &l.1, &l.2)).collect();
        self.cx.spend(16 * (v.len() + 1) as u64 * (v.len() as u64 + 1).ilog2().max(1) as u64)?;
        v.sort_by(|a, b| quod_expr::cmp(a.0, b.0));
        v.extend(rules.iter().map(|r| (&r.shown.0, &r.shown.1, &r.prov)));
        let used = v.iter().fold(Prov::NONE, |p, x| p.and(&x.2.whole()));
        let r = Expr::list(v.iter().map(|x| rule(x.0, x.1)).collect());
        self.cx.used.join(&used);
        Ok(r)
    }
}
fn rules_in(d: &SymDef, place: Place) -> &Arc<Vec<Arc<Rule>>> {
    static NONE: std::sync::LazyLock<Arc<Vec<Arc<Rule>>>> = std::sync::LazyLock::new(Default::default);
    match (place, &d.more) {
        (Place::Down, _) => &d.down,
        (Place::Sub, Some(m)) => &m.sub,
        (Place::Up, Some(m)) => &m.up,
        _ => &NONE,
    }
}
fn rules_mut(d: &mut SymDef, place: Place) -> &mut Arc<Vec<Arc<Rule>>> {
    match place {
        Place::Down => &mut d.down,
        Place::Sub => &mut d.more().sub,
        Place::Up => &mut d.more().up,
    }
}
/// The left side up to the names of its variables.
fn shape_of(l: &Expr, names: &[Sym]) -> Expr {
    names.iter().enumerate().fold(l.clone(), |e, (i, s)| e.subst_raw(&Expr::symbol(*s), &Expr::local(i as u32)))
}
fn shape(r: &Rule) -> (Expr, Option<Expr>) {
    (shape_of(&r.lhs, &r.prog.names), r.cond.clone())
}
/// `OptionValue[x]` beside a pattern with `OptionsPattern[]`: the value among the options that the call was given, or
/// else among those of the function.
fn option_values(e: &Expr, options: &[(Sym, Expr)], f: Sym) -> Expr {
    let given = Expr::list(options.iter().map(|o| Expr::symbol(o.0)).collect());
    let mut whose: Vec<Expr> = options.iter().map(|o| if o.1.is(sym::NULL) { Expr::symbol(f) } else { o.1.clone() }).collect();
    let whose = if whose.len() == 1 { whose.pop().unwrap() } else { Expr::list(whose) };
    e.rebuild_with(&|_| None, &mut |t| match t.args_if(sym::OPTION_VALUE) {
        Some([x]) => Expr::of(sym::OPTION_VALUE, vec![whose.clone(), given.clone(), x.clone()]),
        _ => t,
    })
}
