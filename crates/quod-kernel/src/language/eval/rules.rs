//! Which rule applies to a call, and running its right side.
use super::*;
use crate::language::defs::Lits;
use crate::language::pat::meets;

impl Kernel {
    /// Definitions that the arguments bring with them, in the order of the arguments.
    pub(super) fn ups(&self, base: usize) -> Option<Rules> {
        let mut seen: Vec<Sym> = vec![];
        let mut all: Option<Rules> = None;
        for x in self.vals[base..].iter().filter(|x| x.bloom() & self.defs.ups != 0) {
            let Some(s) = x.as_sym().or_else(|| if x.is_atom() { None } else { define::base_of(x) }).filter(|s| !seen.contains(s)) else { continue };
            seen.push(s);
            let Some(m) = self.defs.get(s).and_then(|d| d.more.as_ref()).filter(|m| !m.up.is_empty()) else { continue };
            all = Some(match all {
                None => m.up.clone(),
                Some(v) => Arc::new(v.iter().chain(m.up.iter()).cloned().collect()),
            });
        }
        all
    }
    fn lits(&self, e: &Expr) -> Option<&Lits> {
        let l = match e.head().as_sym() {
            Some(h) => &self.defs.get(h)?.lit,
            None => &self.defs.get(define::base_of(e)?)?.more.as_ref()?.sub_lit,
        };
        Some(l).filter(|l| !l.is_empty())
    }
    /// The definitions kept with the function itself, after those of the arguments did not apply.
    pub(super) fn below(&mut self, e: Expr, base: u32, ver: u64, look: Prov, doubt: Prov, acts: bool) -> R<Act> {
        let (own, stage) = match e.head().as_sym() {
            Some(h) => (self.defs.get(h).map(|d| d.down.clone()), Stage::Down),
            None => (define::base_of(&e).and_then(|h| self.defs.get(h)?.more.as_ref()).map(|m| m.sub.clone()), Stage::Sub),
        };
        let mut t = Trial { e, rules: own.unwrap_or_default(), stage, k: 0, prev: 0, base, ver, look, doubt, acts };
        if let Some(r) = self.literal(&mut t)? {
            return Ok(r);
        }
        self.rules(t)
    }
    /// A definition for exactly this call. If there is none, `t` is told what that depends on.
    pub(super) fn literal(&mut self, t: &mut Trial) -> R<Option<Act>> {
        let base = t.base as usize;
        let Some(lits) = self.lits(&t.e) else { return Ok(None) };
        let (h, a) = (t.e.head(), &self.vals[base..]);
        let Some((_, v, p)) = lits.get(&call_hash(h, a)).and_then(|v| v.iter().find(|x| x.0.args() == a && x.0.head() == h)) else {
            // Other values of the arguments might have found one.
            self.vprov[base..].iter().filter(|p| !p.is_none()).for_each(|p| t.look.join(&p.whole()));
            if a.iter().any(|x| x.bloom() != 0) {
                // A name may stand for a number, and a call have the shape of one that is defined.
                let like = |l: &Expr| l.head() == h && l.len() == a.len() && l.args().iter().zip(a).all(|(l, x)| l == x || view::is_number(l) && self.unknown(x) || !x.is_atom() && l.head() == x.head() && l.len() == x.len());
                let all: Vec<(Expr, Expr)> = lits.values().flatten().filter(|x| like(&x.0)).map(|x| (x.0.clone(), x.1.clone())).collect();
                let seen = lits.len() as u64;
                self.cx.spend(8 * seen)?;
                for (l, rhs) in all {
                    self.cx.spend(8 * l.len() as u64)?;
                    let a = &self.vals[base..];
                    if let Some(p) = self.apart(l.args().iter().zip(a)) {
                        self.assume_apart(p, &mut t.look, &mut t.doubt);
                        self.passed(&rhs, t);
                    }
                }
            }
            return Ok(None);
        };
        let (v, p) = (v.clone(), p.clone());
        self.believe(t);
        // That this rule applies depended on what the arguments are.
        let look = self.drop_args(base).firm().and(&t.look);
        if look.is_none() && p.is_none() && self.defs.ready(&v) {
            return Ok(Some(self.ret(v, p)));
        }
        let v = self.again(v, p);
        self.enter(self.env.len(), v, look, &Prov::NONE).map(Some)
    }
    /// A name about which nothing is known.
    fn unknown(&self, x: &Expr) -> bool {
        x.as_sym().is_some_and(|s| !self.taken(s)) && self.defs.ready(x)
    }
    /// These parts of a pattern and of a call have to be the same for a rule to apply. `None`: they are not, or they
    /// are. Otherwise that depends on names standing where the pattern has a number, and this says when it does not apply.
    pub(super) fn apart<'a>(&self, pairs: impl Iterator<Item = (&'a Expr, &'a Expr)>) -> Option<Expr> {
        let mut v = vec![];
        for (l, x) in pairs.filter(|(l, x)| l != x) {
            for (l, x) in meets(l, x)? {
                if !self.unknown(&x) {
                    return None;
                }
                let p = Expr::fn2(sym::UNEQUAL, x, l);
                if !v.contains(&p) {
                    v.push(p);
                }
            }
        }
        if v.len() > 1 { Some(Expr::of(sym::OR, v)) } else { v.pop() }
    }
    /// A rule is passed over, which is right where `p` holds.
    pub(super) fn assume_apart(&mut self, p: Expr, look: &mut Prov, doubt: &mut Prov) {
        match self.cx.facts.decide(&p) {
            Truth::Yes(f) => f.used().iter().for_each(|c| look.join(&Prov::cond(c.pred.clone(), c.why))),
            _ => doubt.join(&Prov::cond(p, Why::Undecided)),
        }
    }
    /// For functions that look for patterns: `m` has just matched `e`, or not. Where do names not matter for that?
    pub(crate) fn compared(&mut self, m: &Matcher, prog: &Arc<Prog>, e: &Expr, part: bool, matches: bool) -> R<Prov> {
        let (mut look, mut doubt) = (Prov::NONE, Prov::NONE);
        if matches {
            for v in &m.apart {
                if let Some(p) = self.apart(v.iter().map(|(l, x)| (l, x))) {
                    self.assume_apart(p, &mut look, &mut doubt);
                }
            }
        } else if m.near {
            self.nearly(prog, e, part, &mut look, &mut doubt)?;
        }
        Ok(look.and(&doubt))
    }
    /// A pattern did not match, and compared a number with a name on the way: say what would have made it match.
    pub(super) fn nearly(&mut self, prog: &Arc<Prog>, call: &Expr, part: bool, look: &mut Prov, doubt: &mut Prov) -> R<()> {
        let mut m = Matcher::default();
        m.start(prog, call, part);
        m.lenient = true;
        let mut ev = m.run();
        loop {
            match ev {
                Ev::Fail => return self.cx.spend(0),
                // A test that cannot be asked about these values may be true.
                Ev::Ask(_) => ev = m.answer(true),
                Ev::Match => {
                    if let Some(p) = self.apart(m.same.iter().map(|(l, x)| (l, x))) {
                        self.assume_apart(p, look, doubt);
                    }
                    ev = m.back();
                }
            }
        }
    }
    /// Try the rules from number `t.k` on.
    pub(super) fn rules(&mut self, mut t: Trial) -> R<Act> {
        let base = t.base as usize;
        self.ver = t.ver;
        while let Some(r) = t.rules.get(t.k).cloned() {
            t.k += 1;
            let n = (self.vals.len() - base) as u64;
            self.cx.spend(4 + n + r.slots as u64)?;
            let other = t.stage != Stage::Down && r.prog.head.as_ref().is_some_and(|h| h != t.e.head());
            if other && t.stage == Stage::Up {
                continue;
            }
            let Some(tests) = r.simple.as_ref().filter(|_| !other) else {
                self.cx.spend(8 * n)?;
                let call = Expr::apply(t.e.head().clone(), self.vals[base..].to_vec());
                let mut m = Matcher::default();
                m.start(&r.prog, &call, true);
                let ev = m.run();
                // The pattern may have looked anywhere.
                let own = self.vprov[base..].iter().fold(Prov::NONE, |s, p| s.and(&p.whole()));
                t.look.join(&own);
                match self.matched(Box::new(Ask { t, m, own }), ev)? {
                    Ok(a) => return Ok(a),
                    Err(b) => t = b,
                }
                self.passed(&r.rhs, &mut t);
                continue;
            };
            let a = &self.vals[base..];
            let ok = tests.len() == a.len()
                && tests.iter().zip(a).all(|((t, _), x)| match t {
                    Simple::Any => true,
                    Simple::Head(h) => view::head(x) == h,
                    Simple::Lit(l) => x == l,
                });
            for ((s, _), p) in tests.iter().zip(&self.vprov[base..]) {
                if !p.is_none() && !matches!(s, Simple::Any) {
                    t.look.join(&p.whole());
                }
            }
            if !ok {
                let fits = tests.len() == a.len() && tests.iter().zip(a).all(|((t, _), x)| if let Simple::Head(h) = t { view::head(x) == h } else { true });
                let lits = tests.iter().zip(a).filter_map(|((t, _), x)| if let Simple::Lit(l) = t { Some((l, x)) } else { None });
                if let Some(p) = if fits { self.apart(lits) } else { None } {
                    self.assume_apart(p, &mut t.look, &mut t.doubt);
                }
                self.passed(&r.rhs, &mut t);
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
            // They are looked at once more if the definition may be given up again, or if somebody reads along.
            let keep = r.late || self.cx.steps.is_some();
            for (i, (_, s)) in tests.iter().enumerate() {
                if let Some(s) = s {
                    let (v, p) = (&mut self.vals[base + i], &mut self.vprov[base + i]);
                    (self.env[start + *s as usize], self.eprov[start + *s as usize]) = if keep { (v.clone(), p.clone()) } else { (std::mem::take(v), std::mem::take(p)) };
                }
            }
            return self.chosen(start, t, &r, None);
        }
        // A pattern also fails to match when the budget is gone.
        self.cx.spend(8)?;
        if t.stage == Stage::Up {
            return self.below(t.e, t.base, t.ver, t.look, t.doubt, t.acts);
        }
        let h = t.e.head().as_sym();
        let inert = match h {
            Some(h) => matches!(self.reg.get(h).map(|f| &f.imp), None | Some(Imp::Inert)),
            None => t.e.head().head_sym() != Some(sym::FUNCTION),
        };
        if inert && !(t.doubt.is_none() && t.look.is_none()) {
            // The call is a new object, because it is remembered as evaluated and the text of the program knows nothing of
            // the conditions. It stands for itself: what the refusals of the rules depend on matters once somebody looks at it.
            let Act::Ret(v) = self.rebuild(t.e.head().clone(), None, base) else { unreachable!() };
            self.prov.join(&t.doubt.and(&t.look).open(&v));
            return Ok(Act::Ret(v));
        }
        self.believe(&mut t);
        self.under(t.look)?;
        self.plain(t.e, base)
    }
    /// This rule is used. Its slots begin at `start`. `outside`: the arguments of a `Flat` function that it is not about.
    pub(super) fn chosen(&mut self, start: usize, mut t: Trial, r: &Rule, outside: Option<(Vec<Expr>, Vec<Expr>)>) -> R<Act> {
        let base = t.base as usize;
        if self.cx.steps.is_some() {
            let call = Expr::apply(t.e.head().clone(), self.vals[base..].to_vec());
            if let Some(to) = close(&r.rhs, &self.env[start..], &self.serials) {
                let of = Expr::fn2(sym::RULE_DELAYED, r.shown.0.clone(), r.shown.1.clone());
                Cx::of(self).step(crate::Step::new("definition", call, to).with(of));
            }
        }
        let body = match outside {
            Some((mut a, b)) if !a.is_empty() || !b.is_empty() => {
                a.push(r.rhs.clone());
                a.extend(b);
                Expr::apply(t.e.head().clone(), a)
            }
            _ => r.rhs.clone(),
        };
        let look;
        if r.late {
            look = t.look.clone();
            self.push(Frame::Late { base: base as u32, t: Some(Box::new(t)) })?;
        } else {
            self.cut(base);
            self.believe(&mut t);
            look = t.look;
        }
        self.enter(start, body, look, &r.prov)
    }
    /// The condition of `lower::late` has been evaluated to `v`; `x` comes next if it is true.
    pub(super) fn fit(&mut self, v: Expr, x: Expr) -> R<Act> {
        if !v.is(sym::TRUE) {
            return Err(Stop::Fail(v));
        }
        let p = std::mem::take(&mut self.prov).whole();
        self.under(p)?;
        // The innermost rule that waits is the one this condition belongs to: nothing between them but its scopes.
        if let Some(Frame::Late { t, .. }) = self.frames.iter_mut().rev().find(|f| matches!(f, Frame::Late { .. })) {
            if let Some(mut t) = t.take() {
                self.believe(&mut t);
                self.under(t.look)?;
            }
        }
        Ok(Act::Eval(x))
    }
    /// A rule was not used. What it would have done has not happened, and that may depend on something.
    pub(super) fn passed(&mut self, rhs: &Expr, t: &mut Trial) {
        let p = t.look.clone();
        self.decided(rhs, &p);
        if !t.doubt.is_none() && self.acts(rhs) {
            t.acts = true;
            self.waits(rhs, &p.and(&t.doubt));
        }
    }
    /// The conditions that could not be decided matter after all: another rule applies, or a built-in function does.
    pub(super) fn believe(&mut self, t: &mut Trial) {
        if t.acts {
            self.path.join(&t.doubt);
        }
        t.look = t.look.firm().and(&std::mem::take(&mut t.doubt));
    }
    /// `v` was wanted as `True` or `False` and is neither. If it may become one of them, which a list never does, what follows is right only as
    /// long as it is not `not`.
    pub(crate) fn undecided(v: &Expr, not: bool) -> Prov {
        if v.is(sym::TRUE) || v.is(sym::FALSE) || v.is_list() || v.bloom() == 0 {
            return Prov::NONE;
        }
        Prov::cond(if not { Expr::fn1(sym::NOT, v.clone()) } else { v.clone() }, Why::Undecided)
    }
    /// Run `body` in the slots from `start`. If the caller has nothing left to do, its slots are given up first, so a
    /// tail call uses no space.
    pub(super) fn enter(&mut self, start: usize, body: Expr, look: Prov, rule: &Prov) -> R<Act> {
        self.frame(start, look, true)?;
        if !rule.is_none() {
            // The right side was derived under conditions on the pattern variables: check them for these arguments.
            let rule = rule.whole();
            let keep = rule.conds().iter().fold(rule.unconditional().and(&self.slot_prov(&body)), |p, c| p.and(&self.slot_prov(&c.pred)));
            let mut close = |e: &Expr| self.closed(e).map(|r| r.0);
            let conds = rule.conds().iter().map(|c| Ok(Cond { pred: close(&c.pred)?, why: c.why, call: c.call.as_ref().map(&mut close).transpose()? })).collect::<R<_>>()?;
            let value = close(&body)?;
            let (todo, keep) = self.still(&value, conds, keep);
            return self.next_check(Box::new(Check { value, keep, todo, now: 0, fresh: false }));
        }
        Ok(Act::Eval(body))
    }
    /// The body of a `Module` or `With`.
    pub(super) fn enter_scope(&mut self, start: usize, body: Expr, look: Prov) -> R<Act> {
        self.frame(start, look, false)?;
        Ok(Act::Eval(body))
    }
    fn frame(&mut self, start: usize, look: Prov, ends: bool) -> R<()> {
        if let Some(Frame::Env { add, ends: here, .. }) = self.frames.last_mut() {
            *here |= ends;
            add.join(&look);
            self.env.drain(self.at..start);
            self.eprov.drain(self.at..start);
            self.open.join(&look);
        } else {
            let (prev, vals, open) = (std::mem::replace(&mut self.at, start) as u32, self.vals.len() as u32, self.open.clone());
            // The body may assign: that this definition was chosen is a decision like any other.
            self.open.join(&look);
            self.push(Frame::Env { prev, vals, ends, add: look, open })?;
        }
        Ok(())
    }
    /// The matcher of a complicated pattern stopped. `Err`: it does not match.
    pub(super) fn matched(&mut self, mut a: Box<Ask>, ev: Ev) -> R<Result<Act, Trial>> {
        let start = self.env.len();
        match ev {
            Ev::Fail => {
                if a.m.near {
                    let call = Expr::apply(a.t.e.head().clone(), self.vals[a.t.base as usize..].to_vec());
                    let prog = a.t.rules[a.t.k - 1].prog.clone();
                    self.nearly(&prog, &call, true, &mut a.t.look, &mut a.t.doubt)?;
                }
                return Ok(Err(a.t));
            }
            Ev::Ask(t) => {
                self.fill(start, &a, false);
                a.t.prev = std::mem::replace(&mut self.at, start) as u32;
                self.push(Frame::Ask(a))?;
                return Ok(Ok(Act::Eval(t)));
            }
            Ev::Match => {}
        }
        self.fill(start, &a, true);
        let outside = a.m.outside.take();
        let mut t = a.t;
        for v in &a.m.apart {
            if let Some(p) = self.apart(v.iter().map(|(l, x)| (l, x))) {
                self.assume_apart(p, &mut t.look, &mut t.doubt);
            }
        }
        let r = t.rules[t.k - 1].clone();
        if let Some(c) = &r.cond {
            t.prev = std::mem::replace(&mut self.at, start) as u32;
            self.push(Frame::Cond(Box::new(t)))?;
            return Ok(Ok(Act::Eval(c.clone())));
        }
        self.chosen(start, t, &r, outside).map(Ok)
    }
    pub(super) fn fill(&mut self, start: usize, a: &Ask, end: bool) {
        let slots = a.t.rules[a.t.k - 1].slots as usize;
        self.env.resize(start + slots, Expr::null());
        self.eprov.resize(start + slots, Prov::NONE);
        for i in 0..a.m.binds.len() {
            self.env[start + i] = a.m.bound(i, end);
            self.eprov[start + i] = a.own.clone();
        }
    }
    pub(super) fn beta(&mut self, f: &Expr, base: usize) -> R<Act> {
        let n = self.vals.len() - base;
        let l = self.compiled(f, if lower::numbered(f) { n } else { usize::MAX }, |f| lower::lambda(f, n))?;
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
    /// How `Function[x, body, attributes]` takes its arguments.
    pub(super) fn holds(&self, f: &Expr) -> R<u32> {
        let [_, _, a] = f.args() else { return Ok(0) };
        let mut b = 0;
        for x in a.args_if(sym::LIST).unwrap_or(std::slice::from_ref(a)) {
            b |= match attr::NAMES.iter().find(|n| x.as_sym().is_some_and(|s| s.is(n.0))) {
                Some((_, b)) if b & !(attr::HOLD_COMPLETE | attr::SEQ_HOLD | attr::LISTABLE) == 0 => *b,
                _ => return self.cx.refuse(Kind::Unsupported, format!("A function without a name can have the attributes HoldAll, HoldFirst, HoldRest, HoldAllComplete, SequenceHold and Listable, but not {}", x.text(60).0)),
            };
        }
        Ok(b)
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
