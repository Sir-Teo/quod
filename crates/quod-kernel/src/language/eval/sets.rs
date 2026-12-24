//! Patterns and lists of rules that are used outside definitions, compiled once and found again by address.
use super::*;

/// The rules of `ReplaceAll` and the like, sorted so that a list of thousands is not searched from end to end.
#[derive(Default)]
pub(crate) struct Set {
    pub rules: Vec<Arc<Rule>>,
    /// Rules without patterns, by their left sides.
    pub lits: HashMap<Expr, usize>,
    /// The other rules, by the head that everything they match has.
    heads: HashMap<Expr, Vec<usize>>,
    any: Vec<usize>,
    /// No patterns at all.
    pub plain: bool,
    /// Whether a rule fits may depend on more than the expression.
    pub impure: bool,
    /// The rules for numbers. What a name stands for could be one.
    numbers: Vec<usize>,
    /// Those for calls with numbers in them, by the heads of these.
    shapes: HashMap<Expr, Vec<usize>>,
    /// Could a rule without a pattern fit a complex number, or take one apart if that were not seen to?
    inner: bool,
}
impl Set {
    /// The first rule from number `from` on that could fit `e`.
    pub fn next(&self, e: &Expr, from: usize) -> Option<usize> {
        let after = |v: &Vec<usize>| v.get(v.partition_point(|k| *k < from)).copied();
        let lit = if self.lits.is_empty() { None } else { self.lits.get(e).copied().filter(|k| *k >= from) };
        let head = if self.heads.is_empty() { None } else { self.heads.get(view::head(e)).and_then(after) };
        let number = if self.numbers.is_empty() || e.as_sym().is_none() { None } else { after(&self.numbers) };
        let shape = if self.shapes.is_empty() || e.is_atom() || e.bloom() == 0 { None } else { self.shapes.get(e.head()).and_then(after) };
        [lit, head, number, shape, after(&self.any)].into_iter().flatten().min()
    }
    /// Without patterns there is nothing to try out, unless a name may stand for a number or `I` is inside.
    pub fn plain(&self, e: &Expr) -> bool {
        self.plain && (self.numbers.is_empty() && self.shapes.is_empty() || e.bloom() == 0) && !(self.inner && e.any(&mut |t| t.is(sym::I)))
    }
    /// Could a rule fit a list, or its head?
    pub fn takes_lists(&self) -> bool {
        let list = Expr::symbol(sym::LIST);
        !self.any.is_empty() || self.heads.contains_key(&list) || self.heads.contains_key(&Expr::symbol(sym::SYMBOL)) || self.lits.keys().any(|l| l.is_list() || *l == list)
    }
}
impl Kernel {
    /// Is `p` a pattern that only itself matches?
    fn is_literal(&self, p: &Expr) -> bool {
        p.flags() & flag::PATTERN == 0 && (p.is_atom() || p.head().as_sym().is_none_or(|h| self.attrs(h) & attr::FLAT == 0))
    }
    fn keep_set(&mut self, e: &Expr, make: impl FnOnce(&mut Kernel) -> R<Set>) -> R<Arc<Set>> {
        if self.sets.0 != self.defs.meaning || self.sets.1.len() >= 256 {
            self.sets = (self.defs.meaning, HashMap::new());
        }
        let key = std::ptr::from_ref(e.head()) as usize;
        if let Some((_, s)) = self.sets.1.get(&key).filter(|s| s.0.ptr_eq(e)) {
            return Ok(s.clone());
        }
        let s = Arc::new(make(self)?);
        if !e.is_atom() {
            self.sets.1.insert(key, (e.clone(), s.clone()));
        }
        Ok(s)
    }
    /// `r` is a rule or a list of rules.
    pub(crate) fn rule_set(&mut self, r: &Expr) -> R<Arc<Set>> {
        self.keep_set(r, |k| {
            let v = r.args_if(sym::LIST).unwrap_or(std::slice::from_ref(r));
            let mut s = Set { plain: true, ..Default::default() };
            for (i, x) in v.iter().enumerate() {
                k.cx.spend(64)?;
                let [l, r] = x.args() else { return k.cx.refuse(Kind::Input, format!("{} is not a rule such as x -> 2", x.text(60).0)) };
                if k.is_literal(l) && r.head_sym() != Some(sym::CONDITION) && lower::late(r).is_none() {
                    if view::is_number(l) {
                        s.numbers.push(i);
                    } else if !l.is_atom() && l.any(&mut |t| t.is_number() || t.as_packed().is_some()) {
                        s.shapes.entry(l.head().clone()).or_default().push(i);
                    }
                    s.inner |= view::is_number(l) || l.is(sym::PLUS) || l.is(sym::TIMES) || matches!(l.head_sym(), Some(sym::PLUS | sym::TIMES));
                    // A second rule for the same thing matters only to `ReplaceList`.
                    if *s.lits.entry(l.clone()).or_insert(i) != i {
                        s.any.push(i);
                    }
                    s.rules.push(Arc::new(Rule {
                        lhs: l.clone(), prog: Arc::new(k.program(&Expr::fn1(sym::VERBATIM, l.clone()))), simple: None, rhs: r.clone(), cond: None, slots: 0, prov: Prov::NONE, age: 0, late: false, shown: (l.clone(), r.clone()),
                    }));
                    continue;
                }
                let r = k.rule(sym::NULL, l.clone(), r.clone(), Prov::NONE, true)?;
                s.plain = false;
                s.impure |= r.prog.impure || r.late;
                match &r.prog.head {
                    Some(h) => s.heads.entry(h.clone()).or_default().push(i),
                    None => s.any.push(i),
                }
                s.rules.push(Arc::new(r));
            }
            Ok(s)
        })
    }
    /// A pattern alone.
    pub(crate) fn pattern(&mut self, p: &Expr) -> R<Arc<Prog>> {
        if p.is_atom() {
            return Ok(Arc::new(self.program(p)));
        }
        let s = self.keep_set(p, |k| {
            k.shallow([p])?;
            let prog = Arc::new(k.program(p));
            Ok(Set { rules: vec![Arc::new(Rule { lhs: p.clone(), prog, simple: None, rhs: Expr::null(), cond: None, slots: 0, prov: Prov::NONE, age: 0, late: false, shown: (p.clone(), Expr::null()) })], ..Default::default() })
        })?;
        Ok(s.rules[0].prog.clone())
    }
}
