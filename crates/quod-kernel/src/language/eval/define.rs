//! Assignments and definitions.
use super::*;

impl Kernel {
    /// `e` is the assignment, `r` its right side, and `self.prov` what that depends on.
    pub(super) fn assign(&mut self, e: &Expr, r: Expr) -> R<Act> {
        let (l, q) = self.closed(&e.args()[0])?;
        self.prov.join(&q);
        if let Some((s, specs)) = self.place(&l) {
            let p = std::mem::take(&mut self.prov);
            if specs.is_empty() {
                return self.change(e, s, &[], Val::new(r, p), Prov::NONE);
            }
            self.vals.push(r);
            self.vprov.push(p);
            self.push(Frame::SetTo { e: e.with_args(vec![l, Expr::null()]) })?;
            return Ok(Act::Eval(Expr::of(sym::SLOTS, specs)));
        }
        if !matches!(e.head_sym(), Some(sym::SET | sym::SET_DELAYED)) {
            return self.change_elsewhere(e, l, r);
        }
        if let Some(s) = l.as_sym() {
            if self.taken(s) {
                return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be reassigned"));
            }
            let p = std::mem::take(&mut self.prov);
            self.escape(s, &r);
            let q = p.clone().and(&self.standing());
            let d = self.defs.edit(s);
            (d.own, d.stays) = (Some((r.clone(), q)), Prov::NONE);
            return Ok(if e.head().is(sym::SET) { self.ret(r, p) } else { self.ret(Expr::null(), Prov::NONE) });
        }
        let mut c = &l;
        while let Some([x, _]) = c.args_if(sym::CONDITION) {
            c = x;
        }
        if c.is_atom() || c.head().as_sym().is_none() {
            return self.cx.refuse(Kind::Input, format!("{l} can't be given a definition"));
        }
        let parts = Expr::of(sym::SLOTS, c.args().to_vec());
        let p = std::mem::take(&mut self.prov);
        self.vals.push(r);
        self.vprov.push(p);
        self.push(Frame::SetTo { e: e.with_args(vec![l.clone(), Expr::null()]) })?;
        Ok(Act::Eval(parts))
    }
    pub(super) fn define(&mut self, lhs: Expr, mut conds: Vec<Expr>, rhs: Expr, prov: Prov) -> R<()> {
        let s = lhs.head().as_sym().unwrap();
        if self.attrs(s) & attr::PROTECTED != 0 && !self.loading {
            return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be redefined"));
        }
        let prov = prov.and(&self.standing());
        self.escape(s, &rhs);
        self.escape(s, &lhs);
        conds.iter().for_each(|c| self.escape(s, c));
        let mut rhs = rhs;
        while let Some([x, c]) = rhs.args_if(sym::CONDITION) {
            conds.push(c.clone());
            rhs = x.clone();
        }
        if lhs.flags() & flag::PATTERN == 0 && conds.is_empty() {
            let h = call_hash(lhs.head(), lhs.args());
            let v = self.defs.edit(s).lit.entry(h).or_default();
            match v.iter_mut().find(|x| x.0 == lhs) {
                Some(x) => (x.1, x.2) = (rhs, prov),
                None => v.push((lhs, rhs, prov)),
            }
            return Ok(());
        }
        self.shallow([&lhs, &rhs].into_iter().chain(&conds))?;
        let order = |s: Sym| {
            let a = self.attrs(s);
            (a & attr::ORDERLESS != 0, a & attr::FLAT != 0)
        };
        let mut prog = Prog::new(&lhs, &order);
        let mut lhs = lhs;
        if prog.simple().is_none() && !conds.is_empty() {
            // Such a pattern can match in several ways, and any of them may satisfy the condition.
            lhs = conds.drain(..).fold(lhs, |l, c| Expr::fn2(sym::CONDITION, l, c));
            prog = Prog::new(&lhs, &order);
        }
        let names: lower::Names = prog.names.iter().enumerate().map(|(i, s)| (*s, i as u32)).collect();
        let mut slots = names.len() as u32;
        let rhs = lower::scopes(&rhs, &names, &mut slots);
        let cond = conds.into_iter().reduce(|a, b| Expr::fn2(sym::AND, a, b)).map(|c| lower::scopes(&c, &names, &mut slots));
        let prov = match prov.is_none() {
            true => prov,
            // Conditions may mention the pattern variables.
            false => prov.whole().conds().iter().fold(prov.whole().unconditional(), |p, c| {
                let q = Prov::cond(lower::bind(&c.pred, &names), c.why);
                p.and(&c.call.as_ref().map_or(q.clone(), |f| q.open(&lower::bind(f, &names))))
            }),
        };
        let impure = prog.impure || cond.is_some();
        let rule = Arc::new(Rule { simple: prog.simple(), age: self.defs.version(), prog: Arc::new(prog), lhs, rhs, cond, slots, prov });
        // The same pattern up to the names of its variables replaces the old definition.
        let shape = |r: &Rule| {
            let n: Vec<_> = r.prog.names.iter().enumerate().map(|(i, s)| (*s, i as u32)).collect();
            (n.iter().fold(r.lhs.clone(), |e, (s, i)| e.subst_raw(&Expr::symbol(*s), &Expr::local(*i))), r.cond.clone())
        };
        let new = shape(&rule);
        let mut down = self.defs.get(s).map_or(vec![], |d| d.down.to_vec());
        self.cx.spend(32 * down.len() as u64)?;
        match down.iter().position(|r| shape(r) == new) {
            Some(k) => down[k] = Arc::new(Rule { age: down[k].age, ..Arc::into_inner(rule).expect("not shared yet") }),
            None => order::insert(&mut down, rule),
        }
        // If the budget ran out, the order may not be the right one, and the definition is not made.
        self.cx.spend(0)?;
        let d = self.defs.edit(s);
        d.impure |= impure;
        d.down = Arc::new(down);
        if impure {
            self.defs.impure |= quod_expr::symbol_bit(s);
        }
        Ok(())
    }
}
