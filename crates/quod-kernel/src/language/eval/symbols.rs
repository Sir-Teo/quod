//! What a symbol has beside its value: attributes, lists of definitions, options, default values, texts.
use super::*;
use crate::language::defs::More;

/// Names of attributes that are kept. The others of the Wolfram Language would have no effect here.
fn attribute(s: Sym) -> Option<u32> {
    attr::NAMES.iter().find(|n| s.is(n.0)).map(|n| n.1)
}
/// The attributes in these bits, in the order of the alphabet, the shortest list that says it.
fn names(mut bits: u32) -> Vec<Expr> {
    let mut v = vec![];
    for (n, b) in attr::NAMES {
        if bits & b == *b {
            v.push(*n);
            bits &= !b;
        }
    }
    v.sort();
    v.into_iter().map(Expr::sym).collect()
}
/// Does `name` fit `pattern`, where `*` stands for any letters and `@` for some that are no capitals?
pub(in crate::language) fn fits(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    // Row `i` says which beginnings of the name the first `i` signs of the pattern fit.
    let mut row = vec![false; n.len() + 1];
    row[0] = true;
    for c in p {
        let old = row.clone();
        for j in 0..=n.len() {
            row[j] = match c {
                '*' => old[j] || j > 0 && row[j - 1],
                '@' => j > 0 && !n[j - 1].is_uppercase() && (old[j - 1] || row[j - 1]),
                _ => j > 0 && n[j - 1] == c && old[j - 1],
            };
        }
    }
    row[n.len()]
}
/// The rules in a list of options, however deeply they are nested in lists.
fn rules_of(e: &Expr) -> Option<Vec<Expr>> {
    let mut out = vec![];
    let mut todo = vec![e.clone()];
    while let Some(e) = todo.pop() {
        work::spend(4);
        match e.head_sym() {
            Some(sym::LIST | sym::ASSOCIATION) => todo.extend(e.args().iter().rev().cloned()),
            Some(sym::RULE | sym::RULE_DELAYED) if e.len() == 2 => out.push(e),
            _ => return None,
        }
    }
    Some(out)
}
/// `a` and `"a"` name the same option.
fn same_name(a: &Expr, b: &Expr) -> bool {
    let name = |e: &Expr| e.as_str().map(str::to_string).or_else(|| e.as_sym().map(|s| s.to_string()));
    a == b || name(a).is_some_and(|n| name(b) == Some(n))
}
impl Kernel {
    /// Names, lists of names and strings such as `"tmp*"`: the symbols meant. `all`: a pattern also finds protected ones.
    pub(super) fn meant(&self, a: &[Expr], all: bool) -> R<Vec<Sym>> {
        let mut v = vec![];
        let mut todo: Vec<&Expr> = a.iter().rev().collect();
        while let Some(x) = todo.pop() {
            self.cx.spend(8)?;
            if let Some(s) = self.name(x) {
                v.push(s);
            } else if x.is_list() {
                todo.extend(x.args().iter().rev());
            } else if let Some(t) = x.as_str() {
                let t = t.strip_prefix("Global`").unwrap_or(t);
                if !t.contains(['*', '@']) {
                    v.push(Sym::new(t));
                    continue;
                }
                let have = self.defs.symbols();
                self.cx.spend((8 + t.len() as u64) * have.len() as u64)?;
                let mut have: Vec<Sym> = have.into_iter().filter(|s| !self.taken(*s) && (all || self.attrs(*s) & attr::PROTECTED == 0) && fits(t, s.name())).collect();
                have.sort_by_key(|s| s.name());
                v.extend(have);
            } else {
                return self.cx.refuse(Kind::Input, format!("{} is not a name", x.text(60).0));
            }
        }
        Ok(v)
    }
    /// What the arguments of the built-in that is running depend on.
    fn asked(&self) -> Prov {
        self.vprov[self.cx.base..].iter().fold(Prov::NONE, |p, q| p.and(&q.whole()))
    }
    /// What the definitions of `s` as such depend on, for a function that looks at them.
    fn told(&mut self, s: Sym) {
        if let Some((v, p)) = self.defs.get(s).and_then(|d| d.own.as_ref()) {
            if v.as_sym() == Some(s) {
                let p = p.whole();
                self.cx.used.join(&p);
            }
        }
    }
    pub(crate) fn clear(&mut self, a: &[Expr], all: bool) -> R<Out> {
        let p = self.asked();
        for s in self.meant(a, false)? {
            self.changeable(s)?;
            if s == sym::ASSUMPTIONS {
                self.assume(self.cx.facts.none());
                continue;
            }
            let Some(old) = self.defs.get(s) else { continue };
            let was = old.attrs.unwrap_or(0);
            if was & attr::LOCKED != 0 && all {
                return self.cx.refuse(Kind::Input, format!("The attributes of {s} are locked"));
            }
            if all {
                self.defs.take(s);
            } else {
                let d = self.defs.edit(s);
                *d = SymDef {
                    attrs: d.attrs,
                    more: d.more.as_ref().map(|m| Arc::new(More { up: Default::default(), sub: Default::default(), sub_lit: Default::default(), options: m.options.clone(), default: m.default.clone(), texts: m.texts.clone() })),
                    ..Default::default()
                };
            }
            self.forgotten(s, p.clone());
            if all && was & (attr::FLAT | attr::ORDERLESS | attr::ONE_IDENTITY) != 0 {
                self.recompile(s)?;
            }
        }
        Ok(Out::Done(Expr::null()))
    }
    /// `how`: which attributes `s` has, from those it had.
    fn attribute(&mut self, s: Sym, how: impl Fn(u32) -> u32) -> R<bool> {
        let p = self.asked();
        let old = self.attrs(s);
        let new = how(old);
        if new == old {
            return Ok(false);
        }
        if self.taken(s) && !self.loading {
            return self.cx.refuse(Kind::Input, format!("{s} is built in and its attributes can't be changed"));
        }
        if old & attr::LOCKED != 0 {
            return self.cx.refuse(Kind::Input, format!("The attributes of {s} are locked"));
        }
        if (old ^ new) & !attr::PROTECTED != 0 && old & attr::PROTECTED != 0 {
            self.changeable(s)?;
        }
        self.defs.edit(s).attrs = Some(new);
        self.depends(s, &p);
        if (old ^ new) & (attr::FLAT | attr::ORDERLESS | attr::ONE_IDENTITY) != 0 {
            self.recompile(s)?;
        }
        Ok(true)
    }
    fn bits(&self, a: &[Expr]) -> R<u32> {
        let mut b = 0;
        for x in a.iter().flat_map(|x| x.args_if(sym::LIST).unwrap_or(std::slice::from_ref(x))) {
            let s = x.as_sym().or_else(|| x.as_str().map(Sym::new));
            b |= match s.and_then(attribute) {
                Some(b) => b,
                None if s.is_some_and(|s| s.is("Stub")) => {
                    return self.cx.refuse(Kind::Unsupported, format!("The attribute {x} would have no effect here yet"));
                }
                None => return self.cx.refuse(Kind::Input, format!("{} is not an attribute", x.text(60).0)),
            };
        }
        Ok(b)
    }
    pub(crate) fn set_attributes(&mut self, a: &[Expr], on: bool) -> R<Out> {
        let b = self.bits(&a[1..])?;
        for s in self.meant(&a[..1], false)? {
            self.attribute(s, |old| if on { old | b } else { old & !b })?;
        }
        Ok(Out::Done(Expr::null()))
    }
    pub(crate) fn attributes(&mut self, a: &[Expr]) -> R<Out> {
        if let Some(v) = a[0].args_if(sym::LIST) {
            return Ok(Out::Eval(Expr::list(v.iter().map(|x| Expr::fn1(sym::ATTRIBUTES, x.clone())).collect())));
        }
        let [s] = self.meant(a, true)?[..] else { return Ok(Out::Same) };
        self.told(s);
        // These have no row in the table that could say it
        let own: &[&str] = match s.name() {
            "Pi" | "E" | "Degree" | "GoldenRatio" | "EulerGamma" | "Catalan" => &["Constant", "Protected", "ReadProtected"],
            "True" | "False" | "Null" | "List" => &["Locked", "Protected"],
            _ => return Ok(Out::Done(Expr::list(names(self.attrs(s))))),
        };
        Ok(Out::Done(Expr::list(own.iter().map(|n| Expr::sym(n)).collect())))
    }
    /// `Protect` and `Unprotect` give the names of those they changed.
    pub(crate) fn protect(&mut self, a: &[Expr], on: bool) -> R<Out> {
        let mut v = vec![];
        for s in self.meant(a, true)? {
            if self.attribute(s, |b| if on { b | attr::PROTECTED } else { b & !attr::PROTECTED })? {
                v.push(Expr::str(s.to_string()));
            }
        }
        Ok(Out::Done(Expr::list(v)))
    }
    pub(crate) fn values_of(&mut self, what: &str, a: &[Expr]) -> R<Out> {
        let [s] = self.meant(a, true)?[..] else { return Ok(Out::Same) };
        self.told(s);
        let rule = |l: Expr, r: &Expr| Expr::fn2(sym::RULE_DELAYED, Expr::fn1(sym::HOLD_PATTERN, l), r.clone());
        let of = |h: Sym, more: Vec<Expr>| Expr::of(h, [vec![Expr::symbol(s)], more].concat());
        let more = self.defs.get(s).and_then(|d| d.more.clone());
        match what {
            "Messages" => return Ok(Out::Done(Expr::list(more.as_ref().map_or(vec![], |m| m.texts.iter().map(|t| rule(of(sym::MESSAGE_NAME, vec![t.0.clone()]), &t.1)).collect())))),
            "DefaultValues" => return Ok(Out::Done(Expr::list(more.as_ref().map_or(vec![], |m| m.default.iter().map(|d| rule(of(sym::DEFAULT, d.0.iter().map(|k| Expr::from(*k as i64)).collect()), &d.1)).collect())))),
            // They are kept like other definitions for calls with `s` in them.
            "UpValues" | "NValues" | "FormatValues" => {
                let v = self.listed("UpValues", s)?;
                let about = |r: &Expr| match super::define::call_of(&r.args()[0]).head_sym() {
                    Some(sym::N) => "NValues",
                    Some(sym::FORMAT) => "FormatValues",
                    _ => "UpValues",
                };
                return Ok(Out::Done(Expr::list(v.args().iter().filter(|r| about(r) == what).cloned().collect())));
            }
            _ => {}
        }
        Ok(Out::Done(self.listed(what, s)?))
    }
    /// `ValueQ[e]` for a name; what else has a value is seen by evaluating it.
    pub(crate) fn has_value(&mut self, s: Sym) -> bool {
        self.told(s);
        self.defs.get(s).is_some_and(|d| d.has_value(s))
    }

    // ---------- options, default values and texts ----------
    /// `Options[f] = ...`, `Attributes[f] = ...`, `Default[f] = ...`, `f::name = ...`; `c` is the left side.
    pub(super) fn set_about(&mut self, h: Sym, c: &Expr, r: Expr) -> R<Act> {
        let p = std::mem::take(&mut self.prov);
        let Some(s) = c.args().first().and_then(|x| self.name(x)) else { return self.cx.refuse(Kind::Input, format!("{} can't be given a definition", c.text(60).0)) };
        let unset = h == sym::UNSET;
        if h != sym::SET && h != sym::SET_DELAYED && !unset {
            return self.cx.refuse(Kind::Input, format!("{} can only be set with =", c.text(60).0));
        }
        self.changeable(s)?;
        let bad = |k: &Kernel| k.cx.refuse(Kind::Input, format!("{} can't be given a definition", c.text(60).0));
        match (c.head_sym().unwrap(), &c.args()[1..]) {
            (sym::ATTRIBUTES, []) => {
                let b = if unset { 0 } else { self.bits(std::slice::from_ref(&r))? };
                // The value depends on what the right side does, and nothing else would say so.
                self.cx.base = self.vprov.len();
                self.attribute(s, |_| b)?;
            }
            (sym::OPTIONS, []) => {
                if !unset && rules_of(&r).is_none() {
                    return self.cx.refuse(Kind::Input, format!("Options are given as a list of rules such as {{a -> 1}}, and {} is none", r.text(60).0));
                }
                let q = p.whole().and(&self.standing());
                self.escape(s, &r);
                self.defs.edit(s).more().options = (!unset).then(|| (r.clone(), q));
            }
            (sym::DEFAULT, at) if at.len() <= 2 => {
                let Some(at) = at.iter().map(|x| x.as_i64().and_then(|n| usize::try_from(n).ok())).collect::<Option<Vec<_>>>() else { return bad(self) };
                self.escape(s, &r);
                let v = &mut self.defs.edit(s).more().default;
                v.retain(|d| d.0 != at);
                if !unset {
                    v.push((at, r.clone()));
                }
            }
            (sym::MESSAGE_NAME, [name]) => {
                let name = name.clone();
                let v = &mut self.defs.edit(s).more().texts;
                v.retain(|d| d.0 != name);
                if !unset {
                    v.push((name, r.clone()));
                }
            }
            _ => return bad(self),
        }
        self.depends(s, &p);
        Ok(self.assigned(h, r, p))
    }
    /// `Options[f]`
    fn options_of(&mut self, f: &Expr) -> R<Vec<Expr>> {
        if let Some(s) = f.as_sym() {
            self.told(s);
            let Some((e, p)) = self.defs.get(s).and_then(|d| d.more.as_ref()?.options.clone()) else { return Ok(vec![]) };
            self.cx.used.join(&p);
            return Ok(rules_of(&e).unwrap_or_default());
        }
        if let Some(v) = f.args_if(sym::LIST) {
            // Several functions, or the options themselves.
            let mut out = vec![];
            for x in v {
                out.extend(match rules_of(x) {
                    Some(r) if !x.is_atom() => r,
                    _ => self.options_of(x)?,
                });
            }
            return Ok(out);
        }
        Ok(rules_of(f).filter(|_| !f.is_atom()).unwrap_or_default())
    }
    pub(crate) fn options(&mut self, a: &[Expr]) -> R<Out> {
        let v = self.options_of(&a[0])?;
        // The functions of the table do not list what they take after their arguments, and {} would say that there is nothing.
        // Whoever brought them may know
        if let Some(s) = a[0].as_sym().filter(|s| v.is_empty() && self.reg.get(*s).is_some()) {
            if self.reg.get(Sym::new("DefaultOptions")).is_some() { return Ok(Out::Eval(Expr::call("DefaultOptions", a.to_vec()))) }
            return self.cx.refuse(Kind::Unsupported, format!("Options lists what a program has set with Options[f] = ..., and for the built-in function {s} there is no such list here"));
        }
        let v = match a.get(1) {
            Some(x) => v.into_iter().filter(|r| x.args_if(sym::LIST).unwrap_or(std::slice::from_ref(x)).iter().any(|x| same_name(x, &r.args()[0]))).collect(),
            None => v,
        };
        Ok(Out::Done(Expr::list(v)))
    }
    pub(crate) fn set_options(&mut self, a: &[Expr]) -> R<Out> {
        let p = self.asked();
        let Some(new) = rules_of(&Expr::list(a[1..].to_vec())) else { return self.cx.refuse(Kind::Input, "Options are given as rules such as a -> 1") };
        for s in self.meant(&a[..1], false)? {
            self.changeable(s)?;
            let mut v = self.options_of(&Expr::symbol(s))?;
            for r in &new {
                match v.iter_mut().find(|o| same_name(&o.args()[0], &r.args()[0])) {
                    Some(o) => *o = Expr::apply(r.head().clone(), vec![o.args()[0].clone(), r.args()[1].clone()]),
                    None => return self.cx.refuse(Kind::Input, format!("{} is not an option of {s}", r.args()[0])),
                }
            }
            let q = p.clone().and(&self.standing());
            let v = Expr::list(v);
            self.escape(s, &v);
            self.defs.edit(s).more().options = Some((v, q));
        }
        self.options(&a[..1])
    }
    /// `OptionValue[f, {given}, name]`, also without `given`.
    pub(crate) fn option_value(&mut self, a: &[Expr]) -> R<Out> {
        let (f, given, name) = match a {
            [f, name] => (f, vec![], name),
            [f, given, name] => match rules_of(given) {
                Some(v) => (f, v, name),
                None => return self.cx.refuse(Kind::Input, format!("Options are given as rules such as a -> 1, and {} is none", given.text(60).0)),
            },
            _ => return self.cx.refuse(Kind::Input, "OptionValue belongs on the right side of a definition with OptionsPattern[] on the left"),
        };
        if let Some(v) = name.args_if(sym::LIST) {
            let one = |x: &Expr| Expr::apply(Expr::symbol(sym::OPTION_VALUE), a[..a.len() - 1].iter().chain([x]).cloned().collect());
            return Ok(Out::Eval(Expr::list(v.iter().map(one).collect())));
        }
        let own = self.options_of(f)?;
        for r in &given {
            self.cx.spend(8 * own.len() as u64)?;
            if !own.iter().any(|o| same_name(&o.args()[0], &r.args()[0])) {
                self.cx.note(format!("{} is not an option of {} and has no effect", r.args()[0], f.text(60).0));
            }
        }
        match given.iter().chain(&own).find(|r| same_name(&r.args()[0], name)) {
            Some(r) => Ok(Out::Eval(r.args()[1].clone())),
            None => self.cx.refuse(Kind::Input, format!("{name} is not an option of {}", f.text(60).0)),
        }
    }
    pub(crate) fn default_value(&mut self, a: &[Expr]) -> R<Out> {
        let at: Option<Vec<usize>> = a[1..].iter().map(|x| usize::try_from(x.as_i64()?).ok()).collect();
        let (Some(s), Some(at)) = (a[0].as_sym(), at) else { return Ok(Out::Same) };
        self.told(s);
        Ok(self.default_of(s, at.first().copied().unwrap_or(0), at.get(1).copied().unwrap_or(0)).map_or(Out::Same, Out::Eval))
    }
    /// `f::name`
    pub(crate) fn text_of(&mut self, a: &[Expr]) -> Option<Expr> {
        let s = a[0].as_sym()?;
        self.told(s);
        let own = self.defs.get(s).and_then(|d| d.more.as_ref()?.texts.iter().find(|t| same_name(&t.0, &a[1])).map(|t| t.1.clone()));
        let table = |k: &Kernel| k.reg.get(s).filter(|_| a[1].as_str() == Some("usage")).map(|f| Expr::str(f.usage()));
        own.or_else(|| table(self)).or_else(|| if s.is("General") { crate::language::session::general(a[1].as_str()?) } else { None })
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn names_by_pattern() {
        for (p, n, ok) in [("*", "x", true), ("a*", "abc", true), ("a*c", "abc", true), ("a*c", "abd", false), ("a@", "abc", true), ("a@", "aBc", false), ("a@", "a", false), ("*b*", "abc", true)] {
            assert_eq!(super::fits(p, n), ok, "{p} {n}");
        }
    }
}
