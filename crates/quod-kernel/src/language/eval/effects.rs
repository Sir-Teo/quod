//! What would have happened if an undecided test had been decided: assignments and jumps that may have taken place.
use super::*;

impl Kernel {
    /// All names that evaluating `e` may read, itself or in the definitions of the names in it.
    pub(super) fn reads(&self, e: &Expr, names: &mut HashSet<Sym>) {
        let mut todo = vec![e.clone()];
        while let Some(e) = todo.pop() {
            work::spend(e.size().min(1 << 20));
            e.visit(&mut |t| {
                let Some(s) = t.as_sym().filter(|s| s.as_local().is_none() && names.insert(*s)) else { return true };
                if let Some(d) = self.defs.get(s) {
                    todo.extend(d.own.iter().map(|o| &o.0).chain(d.lit.values().flatten().map(|l| &l.1)).cloned());
                    todo.extend(d.down.iter().flat_map(|r| std::iter::once(&r.rhs).chain(&r.cond)).cloned());
                }
                true
            });
        }
    }
    /// `e` is an `If` that was not decided. Its branches may be evaluated when the loop or `Block` they stand in is over,
    /// so they take the values of its names with them.
    pub(super) fn detached(&mut self, e: Expr, p: &mut Prov) -> Expr {
        if self.bound.is_empty() {
            return e;
        }
        let mut bound = self.bound.clone();
        bound.sort_by_key(|s| (s.id(), s.serial()));
        bound.dedup();
        let mut a = e.args().to_vec();
        for k in 1..a.len() {
            // What is read by way of definitions, and not here.
            let mut far = HashSet::new();
            a[k].visit(&mut |t| {
                if t.as_sym().is_some_and(|s| !bound.contains(&s)) {
                    self.reads(t, &mut far);
                }
                true
            });
            // Under a scope the name may be another one, and on the left of an assignment it must stay a name.
            let plain = !a[k].any(&mut |t| t.head_sym().is_some_and(|h| h != sym::IF && self.attrs(h) & attr::HOLD_COMPLETE != 0));
            // A name without a value may leave a `Block` in a result, and what is computed from it by arithmetic then has the
            // same value inside and outside.
            let sums = !a[k].any(&mut |t| t.head_sym().map_or(t.as_sym().is_none() && !t.args().is_empty(), |h| ![sym::LIST, sym::PLUS, sym::TIMES, sym::POWER].contains(&h)));
            let mut kept = vec![];
            for &s in &bound {
                let here = a[k].contains_sym(s);
                if !here && !far.contains(&s) {
                    continue;
                }
                let d = self.defs.get(s);
                if d.is_some_and(|d| d.has_rules()) {
                    // Definitions of functions cannot be taken along.
                    self.path.join(&Kernel::undecided(&a[0], k == 1));
                    continue;
                }
                match d.and_then(|d| d.own.clone()) {
                    Some((v, q)) => {
                        p.join(&q.whole());
                        if plain && !far.contains(&s) {
                            a[k] = a[k].subst_raw(&Expr::symbol(s), &v);
                        } else {
                            kept.push(Expr::fn2(sym::SET, Expr::symbol(s), v));
                        }
                    }
                    None if sums && !far.contains(&s) => {}
                    None => kept.push(Expr::symbol(s)),
                }
            }
            if !kept.is_empty() {
                a[k] = Expr::fn2(sym::BLOCK, Expr::list(kept), a[k].clone());
            }
        }
        Expr::of(sym::IF, a)
    }
    /// A decision about which parts of `e` run was taken, and it depended on `p`. If they can do more than give a value,
    /// everything from now on depends on it, and so does every variable that they might have assigned: that it was left
    /// alone is a consequence too. False: only the value of `e` depends on it, which is left to the caller.
    pub(super) fn decided(&mut self, e: &Expr, p: &Prov) -> bool {
        if p.is_none() {
            return true;
        }
        if !self.acts(e) {
            return false;
        }
        self.path.join(&p.whole());
        self.mark(e, p);
        true
    }
    /// Can evaluating this do more than give a value: assign, or leave a loop or a function?
    pub(super) fn acts(&self, e: &Expr) -> bool {
        self.effects(e, None)
    }
    /// Variables that `e` assigns, if it runs, depend on `p` from now on.
    pub(super) fn mark(&mut self, e: &Expr, p: &Prov) {
        let mut names = vec![];
        self.effects(e, Some(&mut names));
        names.sort_by_key(|s| (s.id(), s.serial()));
        names.dedup();
        names.retain(|s| !self.taken(*s));
        let leaves = !names.is_empty() && self.jumps(e);
        for s in names {
            if leaves {
                self.defs.edit(s).stays.join(&p.whole());
            }
            // A name without a value stands for itself, and that is a value too: it would have another one otherwise.
            let old = self.defs.get(s).and_then(|d| d.own.clone()).unwrap_or_else(|| (Expr::symbol(s), Prov::NONE));
            let new = old.1.clone().and(&p.whole());
            // Changing a definition makes everything that mentions the name be looked at again, so not without need.
            if new != old.1 {
                self.defs.edit(s).own = Some((old.0, new));
            }
        }
    }
    /// `e` does more than give a value, and whether it runs could not be decided. The computation goes on without it, which is
    /// right as long as `p` is: what it would have assigned depends on that, and if it would have left the place where it
    /// stands, all that is done from now on.
    pub(super) fn waits(&mut self, e: &Expr, p: &Prov) {
        self.mark(e, p);
        if self.jumps(e) {
            self.path.join(&p.whole());
        }
    }
    /// Can evaluating `e` leave the place where it stands, by `Throw`, `Return`, `Break` or `Continue`, itself or in the
    /// definitions of the names in it?
    pub(super) fn jumps(&self, e: &Expr) -> bool {
        const THROW: u8 = 1;
        const RETURN: u8 = 2;
        const BREAK: u8 = 4;
        const CONTINUE: u8 = 8;
        // The second part says which jumps end inside.
        let mut todo = vec![(e.clone(), 0, true)];
        let mut seen: HashSet<(Expr, u8)> = HashSet::new();
        let mut found = false;
        while let Some((e, ends, here)) = todo.pop() {
            work::spend(e.size().min(1 << 20));
            e.visit(&mut |t| {
                let (jump, end) = match t.head_sym() {
                    Some(sym::THROW) => (THROW, 0),
                    Some(sym::RETURN) => (RETURN, 0),
                    Some(sym::BREAK) => (BREAK, 0),
                    Some(sym::CONTINUE) => (CONTINUE, 0),
                    Some(sym::CATCH) => (0, THROW),
                    Some(sym::FUNCTION) => (0, RETURN),
                    Some(sym::DO | sym::WHILE) => (0, BREAK | CONTINUE),
                    Some(sym::TABLE | sym::SUM) => (0, CONTINUE),
                    _ => (0, 0),
                };
                found |= jump & !ends != 0;
                if end & !ends != 0 {
                    todo.extend(t.args().iter().filter(|a| seen.insert(((*a).clone(), ends | end))).map(|a| (a.clone(), ends | end, here)));
                    return false;
                }
                let Some(s) = t.as_sym() else { return !found };
                if let Some(i) = s.as_local() {
                    todo.extend(self.env.get(self.at + i).filter(|_| here).map(|v| (v.clone(), ends, false)));
                } else if let Some(d) = self.defs.get(s).filter(|_| seen.insert((t.clone(), ends))) {
                    let rules = d.down.iter().flat_map(|r| std::iter::once(&r.rhs).chain(&r.cond));
                    let all = d.own.iter().map(|o| &o.0).chain(d.lit.values().flatten().map(|l| &l.1)).chain(rules);
                    todo.extend(all.map(|x| (x.clone(), ends | RETURN, false)));
                }
                !found
            });
            if found {
                return true;
            }
        }
        false
    }
    /// The branches of an undecided `If` that do more than give a value, each with what is true as long as it did not run.
    pub(super) fn pending(&self, e: &Expr) -> Vec<(Expr, Prov)> {
        let Some((c, v)) = e.args().split_first() else { return vec![] };
        v.iter().zip([true, false]).filter(|(x, _)| self.acts(x)).map(|(x, not)| (x.clone(), Kernel::undecided(c, not))).collect()
    }
    /// Does `e` mention, itself or in the definitions of the names in it, anything that does more than give a value?
    /// With `names` the search goes on to the end and collects what is assigned.
    pub(super) fn effects(&self, e: &Expr, mut names: Option<&mut Vec<Sym>>) -> bool {
        // Slots belong to the frame that is running; those in definitions have no value now.
        let mut todo = vec![(e.clone(), true)];
        let mut seen: Vec<Sym> = vec![];
        let mut found = false;
        while let Some((e, here)) = todo.pop() {
            let value = |s: Sym| s.as_local().map_or_else(|| Some(Expr::symbol(s)), |i| if here { self.env.get(self.at + i).cloned() } else { None });
            work::spend(e.size().min(1 << 20));
            e.visit(&mut |t| {
                if let Some(s) = t.head_sym().filter(|s| self.attrs(*s) & attr::ACTS != 0) {
                    found = true;
                    let mut l = t.args().first();
                    while let Some(x) = l.filter(|x| x.as_sym().is_none() && !x.is_atom()) {
                        l = Some(x.head());
                    }
                    if let (Some(v), Some(s)) = (&mut names, l.and_then(|x| value(x.as_sym()?)?.as_sym()).filter(|_| s != sym::THROW && s != sym::RETURN)) {
                        v.push(s);
                    }
                }
                let Some(s) = t.as_sym() else { return !found || names.is_some() };
                match value(s) {
                    Some(v) if v.as_sym().is_none() => {
                        if s.as_local().is_some() && !v.is_atom() {
                            todo.push((v, false));
                        }
                    }
                    Some(v) => {
                        let s = v.as_sym().unwrap();
                        if let Some(d) = self.defs.get(s).filter(|_| !seen.contains(&s)) {
                            seen.push(s);
                            let rules = d.down.iter().flat_map(|r| std::iter::once(&r.rhs).chain(&r.cond));
                            let all = d.own.iter().map(|o| &o.0).chain(d.lit.values().flatten().map(|l| &l.1)).chain(rules);
                            todo.extend(all.filter(|x| !x.is_atom() || x.as_sym().is_some()).map(|x| (x.clone(), false)));
                        }
                    }
                    None => {}
                }
                !found || names.is_some()
            });
            if found && names.is_none() {
                return true;
            }
        }
        found
    }
}
