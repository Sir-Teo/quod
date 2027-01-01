//! Heads whose arguments the evaluator handles itself: branches, loops, scopes, assumptions.
use super::generic::Span;
use super::*;
use crate::arithmetic::arith;

/// Sums and products of more terms than this are asked for as a formula first.
const LONG: u64 = 20_000;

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
                if a.iter().any(|x| x.head_sym() == Some(sym::LABEL)) {
                    self.push(Frame::Labels { e: e.clone(), base })?;
                }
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
            (sym::UPSET | sym::APPEND_TO | sym::PREPEND_TO | sym::ASSOCIATE_TO | sym::KEY_DROP_FROM, [_, r]) | (sym::TAGSET, [_, _, r]) => {
                self.push(Frame::Set { e: e.clone() })?;
                Act::Eval(r.clone())
            }
            (sym::UNSET, [_]) | (sym::TAG_UNSET, [_, _]) => {
                self.prov = Prov::NONE;
                self.assign(e, Expr::null())?
            }
            (sym::INCREMENT | sym::DECREMENT | sym::PRE_INCREMENT | sym::PRE_DECREMENT, [x]) | (sym::ADD_TO | sym::SUBTRACT_FROM | sym::TIMES_BY | sym::DIVIDE_BY, [x, _]) => {
                if let Some(s) = self.name(x) {
                    if self.taken(s) {
                        return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be reassigned"));
                    }
                    if !self.defs.get(s).is_some_and(|d| d.has_value(s)) {
                        return self.cx.refuse(Kind::Input, format!("{s} has no value yet that could be changed. Give it one first, as in {s} = 0"));
                    }
                }
                self.push(Frame::Step { e: e.clone() })?;
                Act::Eval(x.clone())
            }
            (sym::SET_DELAYED | sym::UPSET_DELAYED, [_, _]) | (sym::TAGSET_DELAYED, [_, _, _]) => {
                let (e, p) = self.closed(e)?;
                if let Some([x]) = e.args()[a.len() - 1].args_if(sym::EVALUATE) {
                    let x = x.clone();
                    self.under(p)?;
                    self.push(Frame::Set { e })?;
                    return Ok(Some(Act::Eval(x)));
                }
                self.prov = p;
                self.assign(&e, e.args()[a.len() - 1].clone())?
            }
            (sym::EVALUATE, [x]) => Act::Eval(x.clone()),
            (sym::CONDITIONAL, [v, c]) => {
                let (c, p) = self.closed(c)?;
                self.next_check(Box::new(Check { value: v.clone(), keep: p, todo: vec![Cond::new(c, Why::Rewrite)], now: 0, fresh: true }))?
            }
            (sym::WITH, [_, .., _]) if lower::nest(e).is_some() => Act::Eval(lower::nest(e).unwrap()),
            (sym::MODULE | sym::WITH, [l, _]) => {
                if !l.is_list() {
                    return self.cx.refuse(Kind::Input, format!("{h} needs a list of names"));
                }
                // Not part of a definition: give it slots of its own.
                let (c, p) = self.closed(e)?;
                if h == sym::WITH && c.args()[0].args().iter().any(|x| x.head_sym() == Some(sym::SET_DELAYED)) {
                    self.shallow([&c])?;
                    let Some(x) = lower::inserted(&c, &self.serials) else { return self.cx.refuse(Kind::Input, "With needs a list such as {x = 1}") };
                    self.under(p)?;
                    return Ok(Some(Act::Eval(x)));
                }
                if let Some(x) = c.args()[0].args().iter().find(|x| !(x.as_sym().is_some() && h == sym::MODULE || x.args_if(sym::SET).is_some_and(|v| v.len() == 2 && v[0].as_sym().is_some()))) {
                    return self.cx.refuse(Kind::Input, format!("{h} needs a list such as {{x = 1}}, and {} does not belong there", x.text(60).0));
                }
                let l = self.compiled(&c, usize::MAX, |c| {
                    let mut n = 0;
                    let body = lower::scopes(c, &[], &mut n);
                    (body.len() == 3).then_some(Lambda { params: 0, slots: n, body })
                })?;
                let start = self.env.len();
                self.env.resize(start + l.slots as usize, Expr::null());
                self.eprov.resize(start + l.slots as usize, Prov::NONE);
                return self.enter_scope(start, l.body.clone(), p).map(Some);
            }
            (sym::MODULE | sym::WITH, [_, _, _]) if lower::lowered(e) => self.with(e.clone(), 0, base as usize)?,
            (sym::WHILE, [_, ..]) if a.len() <= 2 => self.round(e.clone(), Round::Test, base)?,
            (sym::FOR, [_, _, _, ..]) if a.len() <= 4 => self.round(e.clone(), Round::Start, base)?,
            (sym::DO | sym::TABLE | sym::SUM | sym::PRODUCT, [_, _, ..]) => self.iterate(e.clone(), base, false)?,
            (sym::NESTED, [x]) if x.head().is(sym::DO) && x.len() > 1 => self.iterate(x.clone(), base, true)?,
            (sym::WHICH, []) => self.ret(Expr::null(), Prov::NONE),
            (sym::WHICH, [t, ..]) => {
                if a.len() % 2 == 1 {
                    return self.cx.refuse(Kind::Input, "Which needs a value for each test");
                }
                self.push(Frame::Which { e: e.clone(), i: 0 })?;
                Act::Eval(t.clone())
            }
            (sym::SWITCH, [x, _, _, ..]) => {
                if a.len() % 2 == 0 {
                    return self.cx.refuse(Kind::Input, "Switch needs a value for each form");
                }
                let s = Switch { e: e.clone(), v: Expr::null(), k: 0, at: Round::Start, m: Fit::default(), prog: None, look: Prov::NONE, doubt: Prov::NONE };
                self.push(Frame::Switch(Box::new(s)))?;
                Act::Eval(x.clone())
            }
            (sym::FIT, [c, x]) => {
                self.push(Frame::Fit { x: x.clone() })?;
                Act::Eval(c.clone())
            }
            (sym::LATE, [x]) => {
                self.push(Frame::Try)?;
                Act::Eval(x.clone())
            }
            (sym::CHECK, [x, _, ..]) => {
                self.push(Frame::Watch { e: e.clone(), noted: self.cx.noted, named: self.cx.named.len() as u32, base })?;
                Act::Eval(x.clone())
            }
            (sym::QUIET, [x, ..]) if a.len() <= 3 => {
                self.push(Frame::Quiet { e: e.clone(), notes: self.cx.notes.len() as u32, noted: self.cx.noted, named: self.cx.named.len() as u32 })?;
                Act::Eval(x.clone())
            }
            (sym::GOTO, [t]) => {
                let t = self.closed(t)?.0;
                self.prov = Prov::NONE;
                return Err(Stop::Goto(t));
            }
            (sym::ABORT, []) => {
                self.prov = Prov::NONE;
                // `CheckAbort` inside an `AbortProtect` hears of it at once, and what is around that only when it is done.
                match self.frames.iter_mut().rev().take_while(|f| !matches!(f, Frame::Floor)).find(|f| matches!(f, Frame::Shield { .. } | Frame::Protect { .. })) {
                    Some(Frame::Protect { late }) => *late = true,
                    _ => return Err(Stop::Abort),
                }
                Act::Ret(Expr::null())
            }
            (sym::CHECK_ABORT, [x, other]) => {
                self.push(Frame::Shield { other: other.clone(), base })?;
                Act::Eval(x.clone())
            }
            (sym::ABORT_PROTECT, [x]) => {
                self.push(Frame::Protect { late: false })?;
                Act::Eval(x.clone())
            }
            (sym::WITH_CLEANUP, [x, last]) => {
                self.push(Frame::Cleanup { last: last.clone() })?;
                Act::Eval(x.clone())
            }
            (sym::WITH_CLEANUP, [first, x, last]) => Act::Eval(Expr::of(sym::COMPOUND, vec![first.clone(), Expr::fn2(sym::WITH_CLEANUP, x.clone(), last.clone())])),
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
                    if s == sym::ASSUMPTIONS {
                        return self.cx.refuse(Kind::Unsupported, "Use Assuming[..., ...] to assume something for a while");
                    }
                    if self.taken(s) {
                        return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be reassigned"));
                    }
                    inits.extend(init.cloned());
                }
                self.push(Frame::Inits { e: e.clone() })?;
                Act::Eval(Expr::of(sym::SLOTS, inits))
            }
            (sym::ASSUMING, [p, _]) => {
                self.push(Frame::Suppose { e: e.clone() })?;
                Act::Eval(p.clone())
            }
            (sym::CATCH, [x]) => {
                self.push(Frame::Catch { base, tag: None })?;
                Act::Eval(x.clone())
            }
            (sym::CATCH, [_, of @ ..]) if of.len() <= 2 => {
                let of = Expr::of(sym::SLOTS, of.to_vec());
                self.push(Frame::Tag { e: e.clone() })?;
                Act::Eval(of)
            }
            (sym::BREAK | sym::CONTINUE, []) => {
                self.prov = Prov::NONE;
                return Err(if h == sym::BREAK { Stop::Break } else { Stop::Continue });
            }
            _ => return Ok(None),
        }))
    }
    /// The place of `Label[t]` in a sequence of statements.
    pub(super) fn label(&mut self, e: &Expr, t: &Expr) -> R<Option<u32>> {
        for (i, x) in e.args().iter().enumerate() {
            if let Some([l]) = x.args_if(sym::LABEL) {
                if self.closed(l)?.0 == *t {
                    return Ok(Some(i as u32));
                }
            }
        }
        Ok(None)
    }
    /// The names of messages from argument `i` of `Check` or `Quiet` on. `None`: all of them.
    fn listed_messages(&mut self, e: &Expr, i: usize) -> R<Option<Vec<String>>> {
        let mut out = vec![];
        for x in e.args().iter().skip(i) {
            let x = self.closed(x)?.0;
            for m in x.args_if(sym::LIST).unwrap_or(std::slice::from_ref(&x)) {
                match m.as_sym() {
                    _ if m.args_if(sym::MESSAGE_NAME).is_some() => out.push(crate::language::session::message_name(m)),
                    Some(s) if s.is("All") => return Ok(None),
                    Some(sym::NONE) => {}
                    _ => return self.cx.refuse(Kind::Input, format!("{} is not the name of a message, such as f::bad", m.text(60).0)),
                }
            }
        }
        Ok(if e.len() > i { Some(out) } else { None })
    }
    /// Was there anything, since these numbers, that this `Check` listens for?
    pub(super) fn heard(&mut self, e: &Expr, noted: u32, named: u32) -> R<bool> {
        Ok(self.cx.noted != noted && self.listed_messages(e, 2)?.is_none_or(|v| self.cx.named[named as usize..].iter().any(|m| v.contains(&crate::language::session::message_name(&m.0)))))
    }
    /// Does this `Check` listen for what the call `at` refused? Refusals have no names: those of `Part` are all `Part::...`.
    pub(super) fn wanted(&mut self, e: &Expr, at: Option<&Expr>) -> R<bool> {
        let h = at.and_then(|x| x.head_sym()).map_or("", |s| s.name());
        Ok(self.listed_messages(e, 2)?.is_none_or(|v| v.iter().any(|m| m.split_once("::").is_some_and(|m| m.0 == h))))
    }
    /// `Quiet` ends: what was noted since is forgotten, all of it or certain messages.
    pub(super) fn hush(&mut self, e: &Expr, notes: u32, noted: u32, named: u32) -> R<()> {
        let Some(v) = self.listed_messages(&e.with_args(e.args().iter().take(2).cloned().collect()), 1)? else {
            self.cx.notes.truncate(notes as usize);
            self.cx.named.truncate(named as usize);
            self.cx.noted = noted;
            return Ok(());
        };
        let new = self.cx.named.split_off(named as usize);
        for m in new {
            if !v.contains(&crate::language::session::message_name(&m.0)) {
                self.cx.named.push(m);
                continue;
            }
            if let Some(k) = self.cx.notes.iter().skip(notes as usize).position(|n| *n == m.1) {
                self.cx.notes.remove(notes as usize + k);
            }
            self.cx.noted = self.cx.noted.wrapping_sub(1);
        }
        Ok(())
    }
    /// From now on `new` is assumed. What was assumed before is returned.
    pub(crate) fn assume(&mut self, new: Assumptions) -> Assumptions {
        self.defs.touch_buckets(self.cx.facts.bloom() | new.bloom());
        self.defs.edit(sym::ASSUMPTIONS).own = Some((new.statement(), Prov::NONE));
        std::mem::replace(&mut self.cx.facts, new)
    }
    /// The same until what was assumed before is put back with this.
    pub(crate) fn suppose(&mut self, new: Assumptions) -> Assumptions {
        let lasting = self.defs.lasting;
        let old = self.assume(new);
        self.defs.lasting = lasting;
        old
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
            self.push(Frame::Temps { first, n, prev, vals: base as u32 })?;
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
                    Some((Expr::from(n), Prov::NONE))
                }
            }
            Iter::Items { list, k } => {
                *k += 1;
                list.at(*k - 1).map(|v| (v, Prov::NONE))
            }
            Iter::Line { from, step, k, n } if *k < *n => {
                let mut cx = Cx::bare();
                let by = arith::times(&mut cx, &[Expr::from(*k), step.clone()])?;
                *k += 1;
                let v = arith::plus(&mut cx, &[from.clone(), by])?;
                // `{x, 0, 1, 0.5}` begins with 0.0.
                let real = from.as_real().is_some() || step.as_real().is_some();
                Some(if real { (v.as_rat().map_or(v, |r| Expr::real(r.to_f64())), self.cx.machine.clone()) } else { (v, Prov::NONE) })
            }
            Iter::Line { .. } => None,
        };
        if let Some(v) = v {
            if let Some(s) = l.var {
                self.defs.edit(s).own = Some(v);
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
            What::Sum | What::Product => {
                let v = self.vals.split_off(base).into_iter().zip(self.vprov.split_off(base)).map(|(v, p)| guard(v, p)).collect();
                self.under(l.add)?;
                Ok(Act::Eval(Expr::of(if l.what == What::Sum { sym::PLUS } else { sym::TIMES }, v)))
            }
        }
    }
    /// Begin with the first range of a `Do`, `Table` and so on.
    fn iterate(&mut self, e: Expr, base: u32, inner: bool) -> R<Act> {
        let v = iterator(&e.args()[1]);
        if v.is_empty() {
            return self.cx.refuse(Kind::Input, "An iterator needs at least the number of rounds");
        }
        let r = Expr::of(sym::SLOTS, if v.len() == 1 { v } else { &v[1..] }.to_vec());
        self.push(Frame::Range { e, base, inner })?;
        Ok(Act::Eval(r))
    }
    /// The bounds of a range have been evaluated to `s.r`.
    pub(super) fn range(&mut self, s: Steps) -> R<Act> {
        let (it, r) = (iterator(&s.e.args()[1]), &s.r);
        if it.len() > 1 {
            let var = self.name(&it[0]);
            if var.is_none_or(|v| self.taken(v)) {
                return self.cx.refuse(Kind::Input, "The variable of an iterator must be a name that is not built in");
            }
            if let Some(v) = var {
                self.changeable(v)?;
            }
        }
        let int = |k: usize| r.args().get(k).and_then(|x| x.as_i64()).filter(|n| *n != i64::MIN);
        if it.len() > 1 && r.len() == 1 && r.args()[0].is_list() {
            let list = r.args()[0].clone();
            return self.run_loop(s, Iter::Items { list, k: 0 }, 0);
        }
        if r.is_empty() || r.len() > 3 {
            let shown = self.closed(&s.e.args()[1])?.0;
            return self.cx.refuse(Kind::Input, format!("The range {shown} is not like {{i, 1, 10}}"));
        }
        if r.args().get(2).is_some_and(|d| d.as_rat().is_some_and(|d| d.is_zero()) || d.as_real() == Some(0.0)) {
            let shown = self.closed(&s.e.args()[1])?.0;
            return self.cx.refuse(Kind::Input, format!("The range {shown} never moves on, because its step is 0"));
        }
        if (0..r.len()).any(|k| int(k).is_none()) {
            // The number of steps decides, and not what the bounds are: it may be a number although they are none.
            let one = Expr::from(1);
            let (a, b, d) = match r.args() {
                [b] => (&one, b, &one),
                [a, b] => (a, b, &one),
                [a, b, d, ..] => (a, b, d),
                [] => unreachable!("refused above"),
            };
            let n = Expr::fn2(sym::PLUS, b.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), a.clone()));
            let n = Expr::fn2(sym::TIMES, n, Expr::fn2(sym::POWER, d.clone(), Expr::from(-1)));
            self.push(Frame::Steps(Box::new(s)))?;
            return Ok(Act::Eval(n));
        }
        let (next, end, step) = match r.len() {
            1 => (1, int(0).unwrap(), 1),
            2 => (int(0).unwrap(), int(1).unwrap(), 1),
            _ => (int(0).unwrap(), int(1).unwrap(), int(2).unwrap()),
        };
        let n = ((end as i128 - next as i128) / step as i128 + 1).max(0) as u64;
        self.run_loop(s, Iter::Int { next, end, step }, n)
    }
    /// `q` is how many steps fit between the bounds.
    pub(super) fn line(&mut self, s: Steps, q: &Expr) -> R<Act> {
        let (from, step) = match s.r.args() {
            [_] => (Expr::from(1), Expr::from(1)),
            [a, _] => (a.clone(), Expr::from(1)),
            [a, _, d, ..] => (a.clone(), d.clone()),
            [] => unreachable!("refused above"),
        };
        let forever = q.is(sym::INFINITY) && s.e.head().is(sym::DO);
        let n = match (q.as_rat(), q.as_real()) {
            _ if forever => Some(i64::MAX),
            (Some(q), _) => Some(if q.is_neg() { 0 } else { q.floor().to_i64().map_or(i64::MAX, |n| n.saturating_add(1)) }),
            // 0.3/0.1 is a little less than 3, and the third step is meant to be there.
            (_, Some(q)) if q.is_finite() => Some(if q < 0.0 { 0 } else { ((q * (1.0 + 4.0 * f64::EPSILON)).floor() as i64).saturating_add(1) }),
            _ => None,
        };
        let Some(n) = n else {
            if self.formula(&s) {
                return self.args(s.e, 0, s.base as usize);
            }
            let shown = self.closed(&s.e.args()[1])?.0;
            return self.cx.refuse(Kind::Unsupported, format!("The number of steps in the range {shown} is not known"));
        };
        self.run_loop(s, Iter::Line { from, step, k: 0, n }, n as u64)
    }
    /// Is there somebody else to ask about this call as it is written?
    fn formula(&self, s: &Steps) -> bool {
        s.e.head_sym().is_some_and(|h| self.reg.behind(h, s.e.len()).is_some())
    }
    /// `n`: the number of rounds.
    fn run_loop(&mut self, s: Steps, it: Iter, n: u64) -> R<Act> {
        let what = match s.e.head_sym() {
            Some(sym::TABLE) => What::Table,
            Some(sym::SUM) => What::Sum,
            Some(sym::PRODUCT) => What::Product,
            _ => What::Do,
        };
        // Term by term is what the definition says. A formula is asked for where that would take too long, and only if the
        // terms may be looked at all at once.
        if n > LONG && matches!(what, What::Sum | What::Product) && self.formula(&s) {
            let v = iterator(&s.e.args()[1]);
            if let Some(x) = v.first().filter(|_| v.len() > 1).and_then(|x| self.name(x)) {
                let terms = Expr::list(std::iter::once(&s.e.args()[0]).chain(&s.e.args()[2..]).cloned().collect());
                let terms = self.closed(&terms)?.0;
                if self.single(&terms, x, Span::Whole).is_none() {
                    return self.args(s.e, 0, s.base as usize);
                }
            }
        }
        // 24 bytes per element; ask for them before starting, not when they are gone.
        let _room = if what != What::Do && n > 0 { Some(self.cx.reserve(n.saturating_mul(24))?) } else { None };
        let [body, first, rest @ ..] = s.e.args() else { unreachable!("it has a range") };
        let body = if rest.is_empty() {
            body.clone()
        } else {
            let next = s.e.with_args(std::iter::once(body).chain(rest).cloned().collect());
            if what == What::Do { Expr::fn1(sym::NESTED, next) } else { next }
        };
        let first = iterator(first);
        let var = if first.len() > 1 { self.name(&first[0]) } else { None };
        if matches!(what, What::Table | What::Sum) && self.swiftly(&body, var, &it, n)? {
            let l = Loop { what, var: None, saved: None, it, body, base: s.base, top: s.base, add: s.add, inner: s.inner, _room };
            return self.finish_loop(Box::new(l));
        }
        if what == What::Do {
            if let Some(once) = self.added(&body, var, &it, n)? {
                self.under(s.add)?;
                return Ok(Act::Eval(Expr::call("CompoundExpression", vec![once, Expr::null()])));
            }
        }
        let saved = var.and_then(|s| self.defs.take(s));
        self.bound.extend(var);
        self.next_round(Box::new(Loop { what, var, saved, it, body, base: s.base, top: s.base, add: s.add, inner: s.inner, _room }))
    }
    /// The next thing to do in a `While` or `For`.
    pub(super) fn round(&mut self, e: Expr, at: Round, base: u32) -> R<Act> {
        // In the order in which they come: `For[start, test, step, body]`.
        let k: [usize; 4] = if e.head().is(sym::FOR) { [0, 1, 3, 2] } else { [9, 0, 1, 9] };
        let mut at = at;
        loop {
            let (i, next) = match at {
                Round::Start => (k[0], Round::Test),
                Round::Test => (k[1], Round::Test),
                Round::Body => (k[2], Round::Step),
                Round::Step => (k[3], Round::Test),
            };
            if let Some(x) = e.args().get(i).cloned() {
                self.push(Frame::While { e, at, base })?;
                return Ok(Act::Eval(x));
            }
            at = next;
        }
    }
    /// An `If` or `Which` whose first test is `v` and could not be decided; the other arguments are as they were written.
    pub(super) fn stuck(&mut self, h: Sym, v: Expr, others: &[Expr], mut p: Prov) -> R<Act> {
        let mut rest = vec![v];
        for x in others {
            let (x, q) = self.closed(x)?;
            rest.push(x);
            p.join(&q);
        }
        let e = Expr::of(h, rest);
        let pending = self.pending(&e);
        if !pending.is_empty() {
            let p = p.whole().beside(&e.args()[0]);
            for (x, c) in pending {
                self.waits(&x, &c.and(&p));
            }
        }
        let e = self.detached(e, &mut p);
        self.defs.stamp(&e);
        let test = &e.args()[0];
        p.join(&Kernel::undecided(test, true).and(&Kernel::undecided(test, false)).open(&e));
        Ok(self.ret(e, p))
    }
    /// `v` is the value, a form, or the answer to a test of one, depending on `s.at`.
    pub(super) fn switch(&mut self, mut s: Box<Switch>, v: Expr) -> R<Act> {
        s.look.join(&std::mem::take(&mut self.prov).whole());
        let mut now = match s.at {
            Round::Start => {
                s.v = v;
                None
            }
            Round::Test => {
                self.shallow([&v])?;
                let prog = Arc::new(self.program(&v));
                let now = s.m.start(&prog, &s.v, false, &self.serials)?;
                s.prog = Some(prog);
                Some(now)
            }
            _ => {
                s.doubt.join(&Kernel::undecided(&v, true));
                Some(s.m.answer(v.is(sym::TRUE), &self.serials)?)
            }
        };
        self.cx.spend(16)?;
        loop {
            match now.take() {
                Some(Now::Ask(t)) => {
                    s.at = Round::Body;
                    self.push(Frame::Switch(s))?;
                    return Ok(Act::Eval(t));
                }
                Some(Now::Yes) => {
                    for v in std::mem::take(&mut s.m.m.apart) {
                        if let Some(p) = self.apart(v.iter().map(|(l, x)| (l, x))) {
                            self.assume_apart(p, &mut s.look, &mut s.doubt);
                        }
                    }
                    let p = s.look.firm().and(&s.doubt);
                    let p = if self.decided(&s.e, &p) { Prov::NONE } else { p };
                    self.under(p)?;
                    return Ok(Act::Eval(s.e.args()[2 * s.k].clone()));
                }
                Some(Now::No) => {
                    // A form also fails to match when the budget is gone.
                    self.cx.spend(8)?;
                    if s.m.m.near {
                        let prog = s.prog.take().unwrap();
                        let mut doubt = std::mem::take(&mut s.doubt);
                        self.nearly(&prog, &s.v.clone(), false, &mut s.look, &mut doubt)?;
                        s.doubt = doubt;
                    }
                    let x = s.e.args()[2 * s.k].clone();
                    if !s.doubt.is_none() && self.acts(&x) {
                        self.waits(&x, &s.look.clone().and(&s.doubt));
                    }
                }
                None => {}
            }
            s.k += 1;
            let Some(form) = s.e.args().get(2 * s.k - 1).cloned() else { break };
            s.at = Round::Test;
            self.push(Frame::Switch(s))?;
            return Ok(Act::Eval(form));
        }
        // None matches: the call stands for itself.
        let (mut rest, mut p) = (vec![s.v], s.look);
        for x in &s.e.args()[1..] {
            let (x, q) = self.closed(x)?;
            rest.push(x);
            p.join(&q);
        }
        let e = self.detached(Expr::of(sym::SWITCH, rest), &mut p);
        self.defs.stamp(&e);
        p.join(&s.doubt.open(&e));
        Ok(self.ret(e, p))
    }
    /// `v` is what `x++` or `x += d` starts from.
    pub(super) fn step_from(&mut self, e: &Expr, v: Expr) -> R<Act> {
        let p = std::mem::take(&mut self.prov);
        let (h, x) = (e.head_sym().unwrap(), &e.args()[0]);
        if self.name(x).is_none() && !v.is_atom() && v.head() == x.head() && !x.head().is(sym::PART) {
            return self.cx.refuse(Kind::Input, format!("{} has no value yet that could be changed", v.text(60).0));
        }
        let set = Expr::fn2(sym::SET, x.clone(), Expr::null());
        if matches!(h, sym::INCREMENT | sym::DECREMENT) {
            self.push(Frame::Was { v: v.clone(), p: p.clone() })?;
        }
        let one = match h {
            sym::INCREMENT | sym::PRE_INCREMENT => Some(1),
            sym::DECREMENT | sym::PRE_DECREMENT => Some(-1),
            _ => None,
        };
        if let Some(n) = one.zip(v.as_i64()).and_then(|(d, n)| n.checked_add(d)) {
            self.prov = p;
            return self.assign(&set, Expr::from(n));
        }
        let v = guard(v, p);
        let new = match (h, one) {
            (_, Some(d)) => Expr::fn2(sym::PLUS, v, Expr::from(d)),
            (sym::ADD_TO, _) => Expr::fn2(sym::PLUS, v, e.args()[1].clone()),
            (sym::SUBTRACT_FROM, _) => Expr::fn2(sym::PLUS, v, Expr::fn2(sym::TIMES, Expr::from(-1), e.args()[1].clone())),
            (sym::TIMES_BY, _) => Expr::fn2(sym::TIMES, v, e.args()[1].clone()),
            _ => Expr::fn2(sym::TIMES, v, Expr::fn2(sym::POWER, e.args()[1].clone(), Expr::from(-1))),
        };
        self.push(Frame::Set { e: set })?;
        Ok(Act::Eval(new))
    }
}
/// `{i, a, b}` without the braces; `n` alone is `{n}`.
fn iterator(it: &Expr) -> &[Expr] {
    if it.is_list() { it.args() } else { std::slice::from_ref(it) }
}
