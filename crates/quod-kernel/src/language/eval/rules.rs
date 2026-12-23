//! Which rule applies to a call, and running its right side.
use super::*;

impl Kernel {
    pub(super) fn literal(&mut self, h: Sym, base: usize) -> R<Option<Act>> {
        let Some(d) = self.defs.get(h).filter(|d| !d.lit.is_empty()) else { return Ok(None) };
        let a = &self.vals[base..];
        let Some((_, v, p)) = d.lit.get(&call_hash(&Expr::symbol(h), a)).and_then(|v| v.iter().find(|x| x.0.args() == a)) else { return Ok(None) };
        let (v, p) = (v.clone(), p.clone());
        // That this rule applies depended on what the arguments are.
        let look = self.drop_args(base);
        if look.is_none() && p.is_none() && self.defs.ready(&v) {
            return Ok(Some(self.ret(v, p)));
        }
        let v = self.again(v, p);
        self.enter(self.env.len(), v, look, &Prov::NONE).map(Some)
    }
    /// Try the rules from number `t.k` on.
    pub(super) fn rules(&mut self, mut t: Trial) -> R<Act> {
        let base = t.base as usize;
        self.ver = t.ver;
        while let Some(r) = t.rules.get(t.k).cloned() {
            t.k += 1;
            let n = (self.vals.len() - base) as u64;
            self.cx.spend(4 + n + r.slots as u64)?;
            let Some(tests) = &r.simple else {
                self.cx.spend(8 * n)?;
                let call = Expr::apply(t.e.head().clone(), self.vals[base..].to_vec());
                let mut m = Matcher::default();
                m.start(&r.prog, &call);
                let ev = m.run();
                // The pattern may have looked anywhere.
                let own = self.vprov[base..].iter().fold(Prov::NONE, |s, p| s.and(&p.whole()));
                t.look.join(&own);
                match self.matched(Box::new(Ask { t, m, own }), ev)? {
                    Ok(a) => return Ok(a),
                    Err(b) => t = b,
                }
                self.passed(&r, &mut t);
                continue;
            };
            let a = &self.vals[base..];
            let ok = tests.len() == a.len()
                && tests.iter().zip(a).all(|((t, _), x)| match t {
                    Simple::Any => true,
                    Simple::Head(h) => x.head() == h,
                    Simple::Lit(l) => x == l,
                });
            for ((s, _), p) in tests.iter().zip(&self.vprov[base..]) {
                if !p.is_none() && !matches!(s, Simple::Any) {
                    t.look.join(&p.whole());
                }
            }
            if !ok {
                self.passed(&r, &mut t);
                continue;
            }
            let start = self.env.len();
            self.env.resize(start + r.slots as usize, Expr::null());
            self.eprov.resize(start + r.slots as usize, Prov::NONE);
            if let Some(c) = &r.cond {
                for (i, (_, s)) in tests.iter().enumerate() {
                    if let Some(s) = s {
                        self.env[start + *s as usize] = self.vals[base + i].clone();
                        self.eprov[start + *s as usize] = self.vprov[base + i].clone();
                    }
                }
                t.prev = std::mem::replace(&mut self.at, start) as u32;
                self.push(Frame::Cond(Box::new(t)))?;
                return Ok(Act::Eval(c.clone()));
            }
            for (i, (_, s)) in tests.iter().enumerate() {
                if let Some(s) = s {
                    self.env[start + *s as usize] = std::mem::take(&mut self.vals[base + i]);
                    self.eprov[start + *s as usize] = std::mem::take(&mut self.vprov[base + i]);
                }
            }
            self.cut(base);
            self.believe(&mut t);
            return self.enter(start, r.rhs.clone(), t.look, &r.prov);
        }
        let h = t.e.head().as_sym().unwrap();
        if !matches!(self.reg.get(h).map(|f| &f.imp), None | Some(Imp::Inert)) {
            self.believe(&mut t);
        }
        self.under(t.look)?;
        self.builtin(t.e, h, base)
    }
    /// A rule was not used. What it would have done has not happened, and that may depend on something.
    pub(super) fn passed(&mut self, r: &Rule, t: &mut Trial) {
        let p = t.look.clone();
        self.decided(&r.rhs, &p);
        if !t.doubt.is_none() && self.acts(&r.rhs) {
            t.acts = true;
            self.waits(&r.rhs, &p.and(&t.doubt));
        }
    }
    /// The conditions that could not be decided matter after all: another rule applies, or a built-in function does.
    pub(super) fn believe(&mut self, t: &mut Trial) {
        if t.acts {
            self.path.join(&t.doubt);
        }
        t.look.join(&std::mem::take(&mut t.doubt));
    }
    /// `v` was wanted as `True` or `False` and is neither. If it may become one of them, what follows is right only as
    /// long as it is not `not`.
    pub(super) fn undecided(v: &Expr, not: bool) -> Prov {
        if v.is(sym::TRUE) || v.is(sym::FALSE) || v.bloom() == 0 {
            return Prov::NONE;
        }
        Prov::cond(if not { Expr::fn1(sym::NOT, v.clone()) } else { v.clone() }, Why::Undecided)
    }
    /// Run `body` in the slots from `start`. If the caller has nothing left to do, its slots are given up first, so a
    /// tail call uses no space.
    pub(super) fn enter(&mut self, start: usize, body: Expr, look: Prov, rule: &Prov) -> R<Act> {
        if let Some(Frame::Env { add, .. }) = self.frames.last_mut() {
            add.join(&look);
            self.env.drain(self.at..start);
            self.eprov.drain(self.at..start);
            self.open.join(&look);
        } else {
            let (prev, vals, open) = (std::mem::replace(&mut self.at, start) as u32, self.vals.len() as u32, self.open.clone());
            // The body may assign: that this definition was chosen is a decision like any other.
            self.open.join(&look);
            self.push(Frame::Env { prev, vals, add: look, open })?;
        }
        if !rule.is_none() {
            // The right side was derived under conditions on the pattern variables: check them for these arguments.
            let rule = rule.whole();
            let keep = rule.conds().iter().fold(rule.unconditional().and(&self.slot_prov(&body)), |p, c| p.and(&self.slot_prov(&c.pred)));
            let conds = rule.conds().iter().map(|c| Ok(Cond { pred: self.closed(&c.pred)?.0, why: c.why })).collect::<R<_>>()?;
            let value = self.closed(&body)?.0;
            return self.next_check(Box::new(Check { value, keep, todo: conds, now: 0, fresh: false }));
        }
        Ok(Act::Eval(body))
    }
    /// The matcher of a complicated pattern stopped. `Err`: it does not match.
    pub(super) fn matched(&mut self, mut a: Box<Ask>, ev: Ev) -> R<Result<Act, Trial>> {
        let start = self.env.len();
        match ev {
            Ev::Fail => return Ok(Err(a.t)),
            Ev::Ask(t) => {
                self.fill(start, &a);
                a.t.prev = std::mem::replace(&mut self.at, start) as u32;
                self.push(Frame::Ask(a))?;
                return Ok(Ok(Act::Eval(t)));
            }
            Ev::Match => {}
        }
        self.fill(start, &a);
        let mut t = a.t;
        let r = t.rules[t.k - 1].clone();
        if let Some(c) = &r.cond {
            t.prev = std::mem::replace(&mut self.at, start) as u32;
            self.push(Frame::Cond(Box::new(t)))?;
            return Ok(Ok(Act::Eval(c.clone())));
        }
        self.cut(t.base as usize);
        self.believe(&mut t);
        self.enter(start, r.rhs.clone(), t.look, &r.prov).map(Ok)
    }
    pub(super) fn fill(&mut self, start: usize, a: &Ask) {
        let slots = a.t.rules[a.t.k - 1].slots as usize;
        self.env.resize(start + slots, Expr::null());
        self.eprov.resize(start + slots, Prov::NONE);
        for (i, b) in a.m.binds.iter().enumerate() {
            if let Some(b) = b {
                self.env[start + i] = b.to_expr();
                self.eprov[start + i] = a.own.clone();
            }
        }
    }
    pub(super) fn beta(&mut self, f: &Expr, base: usize) -> R<Act> {
        let n = self.vals.len() - base;
        if f.len() > 2 {
            return self.cx.refuse(Kind::Unsupported, "Attributes of a function without a name are not supported yet");
        }
        let l = self.compiled(f, if f.len() == 1 { n } else { usize::MAX }, |f| lower::lambda(f, n))?;
        if n < l.params as usize {
            return self.cx.refuse(Kind::Input, format!("This function needs {} arguments but got {n}", l.params));
        }
        self.cx.spend(l.slots as u64)?;
        let start = self.env.len();
        self.vals.truncate(base + l.params as usize);
        self.vprov.truncate(base + l.params as usize);
        self.env.extend(self.vals.drain(base..));
        self.eprov.extend(self.vprov.drain(base..));
        self.env.resize(start + l.slots as usize, Expr::null());
        self.eprov.resize(start + l.slots as usize, Prov::NONE);
        self.enter(start, l.body.clone(), Prov::NONE, &Prov::NONE)
    }
    pub(super) fn compiled(&mut self, f: &Expr, n: usize, make: impl Fn(&Expr) -> Option<Lambda>) -> R<Arc<Lambda>> {
        let key = (std::ptr::from_ref(f.head()) as usize, n);
        if let Some((_, l)) = self.lambdas.get(&key) {
            return Ok(l.clone());
        }
        self.shallow([f])?;
        let Some(l) = make(f).map(Arc::new) else { return self.cx.refuse(Kind::Input, "The parameters of a function must be names") };
        if self.lambdas.len() >= 256 {
            self.lambdas.clear();
        }
        self.lambdas.insert(key, (f.clone(), l.clone()));
        Ok(l)
    }

    /// Names are turned into slots by functions that call themselves and look at shared parts again and again, so the
    /// text of a program may be neither nested nor long without limit. Values may.
    pub(super) fn shallow<'a>(&self, v: impl IntoIterator<Item = &'a Expr>) -> R<()> {
        let mut n = 0u64;
        for e in v {
            n = n.saturating_add(e.size());
            if e.depth() > 2000 {
                return self.cx.refuse(Kind::Budget, "This definition is nested too deeply");
            }
        }
        if n > 20_000_000 {
            return self.cx.refuse(Kind::Budget, "This definition is too long");
        }
        self.cx.spend(n)
    }
}
