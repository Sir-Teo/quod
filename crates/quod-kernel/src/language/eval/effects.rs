//! What would have happened if an undecided test had been decided: assignments and jumps that may have taken place.
use super::*;

impl Kernel {
    /// All names that evaluating `e` may read, itself or in the definitions of the names in it.
    pub(super) fn reads(&self, e: &Expr, names: &mut HashSet<Sym>) {
        let mut todo = vec![e.clone()];
        while let Some(e) = todo.pop() {
            work::spend(8);
            e.visit(&mut |t| {
                let Some(s) = t.as_sym().filter(|s| s.as_local().is_none() && names.insert(*s)) else { return true };
                if let Some(d) = self.defs.get(s) {
                    todo.extend(d.bodies().cloned());
                }
                true
            });
        }
    }
    /// `e` is an `If`, `Which` or `Switch` that was not decided. Its branches may be evaluated when the loop or `Block` they stand in is over,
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
            let plain = !a[k].any(&mut |t| t.head_sym().is_some_and(|h| !crate::cx::is_branch(h) && self.attrs(h) & attr::HOLD_COMPLETE != 0));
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
                    if e.head().is(sym::SWITCH) {
                        self.path.join(&Prov::cond(Expr::fn1(sym::NOT, Expr::fn2(sym::MATCHQ, a[0].clone(), a[k - (k + 1) % 2].clone())), Why::Undecided));
                    } else {
                        self.path.join(&Kernel::undecided(&a[0], k == 1));
                    }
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
        e.with_args(a)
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
        if p.is_none() {
            return;
        }
        let p = &p.firm();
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
        // What it would have sown would be in the list of a `Reap`.
        let sows = || {
            let mut names = HashSet::new();
            self.reads(e, &mut names);
            names.iter().any(|s| s.name() == "Sow")
        };
        if self.jumps(e) || sows() {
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
        const OUT: u8 = 16;
        // The second part says which jumps end inside.
        let mut todo = vec![(e.clone(), 0, true)];
        let mut seen: HashSet<(Expr, u8)> = HashSet::new();
        let mut found = false;
        while let Some((e, ends, here)) = todo.pop() {
            work::spend(8);
            e.visit(&mut |t| {
                let (jump, end) = match t.head_sym() {
                    // What only one kind of `Catch` or a named function stops is not followed further.
                    Some(sym::THROW) if t.len() > 1 => (OUT, 0),
                    Some(sym::RETURN) if t.len() > 1 => (OUT, 0),
                    Some(sym::THROW) => (THROW, 0),
                    Some(sym::RETURN) => (RETURN, 0),
                    Some(sym::BREAK) => (BREAK, 0),
                    Some(sym::CONTINUE) => (CONTINUE, 0),
                    Some(sym::GOTO | sym::ABORT) => (OUT, 0),
                    Some(sym::CATCH) if t.len() == 1 => (0, THROW),
                    Some(sym::FUNCTION) => (0, RETURN),
                    Some(sym::DO | sym::WHILE | sym::FOR) => (0, BREAK | CONTINUE),
                    Some(sym::TABLE | sym::SUM | sym::PRODUCT) => (0, CONTINUE),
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
                    todo.extend(d.bodies().map(|x| (x.clone(), ends | RETURN, false)));
                }
                !found
            });
            if found {
                return true;
            }
        }
        false
    }
    /// The branches of an undecided `If` or `Which` that do more than give a value, each with what is true as long as it did not run.
    pub(super) fn pending(&self, e: &Expr) -> Vec<(Expr, Prov)> {
        let Some((c, v)) = e.args().split_first() else { return vec![] };
        // In `Which` everything but the first value has to wait for the test to be false.
        v.iter().zip(std::iter::once(true).chain(std::iter::repeat(false))).filter(|(x, _)| self.acts(x)).map(|(x, not)| (x.clone(), Kernel::undecided(c, not))).collect()
    }
    /// Does `e` mention, itself or in the definitions of the names in it, anything that does more than give a value?
    /// With `names` the search goes on to the end and collects what is assigned.
    pub(super) fn effects(&self, e: &Expr, mut names: Option<&mut Vec<Sym>>) -> bool {
        // Slots belong to the frame that is running; those in definitions have no value now. The third part are the
        // variables of the `Module`s and `Block`s around: what is assigned to them is forgotten at the end of the scope.
        let mut todo: Vec<(Expr, bool, Vec<Sym>)> = vec![(e.clone(), true, vec![])];
        let mut seen: HashSet<Sym> = HashSet::new();
        let mut found = false;
        while let Some((e, here, own)) = todo.pop() {
            let value = |s: Sym| s.as_local().map_or_else(|| Some(Expr::symbol(s)), |i| if here { self.env.get(self.at + i).cloned() } else { None });
            work::spend(8);
            e.visit(&mut |t| {
                if t.as_packed().is_some() {
                    return false;
                }
                let h = t.head_sym();
                if let (true, Some(sym::MODULE | sym::BLOCK), [l, body @ ..]) = (names.is_some(), h, t.args()) {
                    if l.is_list() {
                        todo.extend(l.args().iter().filter_map(|x| x.args().get(1)).map(|x| (x.clone(), here, own.clone())));
                        let mut own = own.clone();
                        own.extend(l.args().iter().filter_map(|x| x.as_sym().or_else(|| x.args().first()?.as_sym())));
                        todo.extend(body.iter().map(|x| (x.clone(), here, own.clone())));
                        return false;
                    }
                }
                if let Some(s) = h.filter(|s| self.attrs(*s) & attr::ACTS != 0) {
                    found = true;
                    if let Some(v) = &mut names {
                        let mut to = vec![];
                        assigned(s, t.args(), &mut to);
                        for x in to {
                            match x.as_sym().and_then(value).map(|x| x.as_sym()) {
                                Some(s) => v.extend(s.filter(|s| !own.contains(s))),
                                // `Clear["tmp*"]`
                                None if x.as_str().is_some() => v.extend(self.meant(std::slice::from_ref(x), false).unwrap_or_default()),
                                None => {}
                            }
                        }
                    }
                }
                let Some(s) = t.as_sym() else { return !found || names.is_some() };
                match value(s) {
                    Some(v) if v.as_sym().is_none() => {
                        if s.as_local().is_some() && !v.is_atom() {
                            todo.push((v, false, vec![]));
                        }
                    }
                    Some(v) => {
                        let s = v.as_sym().unwrap();
                        if let Some(d) = self.defs.get(s).filter(|_| seen.insert(s)) {
                            todo.extend(d.bodies().filter(|x| !x.is_atom() || x.as_sym().is_some()).map(|x| (x.clone(), false, vec![])));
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
/// Whose value or definitions the call of `h` with these arguments changes: names, and strings such as `"tmp*"`.
fn assigned<'a>(h: Sym, a: &'a [Expr], out: &mut Vec<&'a Expr>) {
    let mut todo: Vec<&Expr> = match h {
        sym::THROW | sym::RETURN | sym::BREAK | sym::CONTINUE | sym::GOTO | sym::ABORT => return,
        sym::CLEAR | sym::CLEAR_ALL | sym::REMOVE | sym::PROTECT | sym::UNPROTECT => a.iter().collect(),
        // These change the session and no name.
        _ if matches!(h.name(), "Sow" | "SeedRandom") => return,
        // Every symbol on the first level.
        sym::UPSET | sym::UPSET_DELAYED => a.first().map_or(vec![], |l| l.args().iter().collect()),
        _ => a.first().into_iter().collect(),
    };
    while let Some(mut x) = todo.pop() {
        work::spend(4);
        loop {
            x = match (x.head_sym(), x.args()) {
                (Some(sym::LIST), v) => {
                    todo.extend(v);
                    break;
                }
                (Some(sym::CONDITION | sym::HOLD_PATTERN | sym::PART | sym::ATTRIBUTES | sym::OPTIONS | sym::DEFAULT | sym::MESSAGE_NAME), [y, ..]) => y,
                (Some(sym::PATTERN), [_, y]) => y,
                (Some(sym::BLANK | sym::BLANK_SEQ | sym::BLANK_NULL_SEQ), [y]) => y,
                _ if x.is_atom() => {
                    out.push(x);
                    break;
                }
                _ => x.head(),
            };
        }
    }
}
