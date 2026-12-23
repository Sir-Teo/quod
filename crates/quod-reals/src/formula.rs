//! Statements as formulas over polynomial sign conditions. Abs, Min, Max and Sign are removed
//! by exact case splits; roots and rational powers become new variables r with r^q = u and
//! r >= 0; fractions become polynomial conditions with the denominator nonzero. Each rewrite
//! keeps the domain: a statement is false where one of its expressions is undefined.
use crate::budget::{bad, spend, unsupported, Res};
use crate::ex;
use crate::ralg::RealAlg;
use quod_expr::{Expr, Node};
use quod_num::Rat;
use quod_poly::Poly;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Rel {
    Lt,
    Le,
    Eq,
    Ne,
    Ge,
    Gt,
}
impl Rel {
    pub fn holds(self, s: i32) -> bool {
        match self {
            Rel::Lt => s < 0,
            Rel::Le => s <= 0,
            Rel::Eq => s == 0,
            Rel::Ne => s != 0,
            Rel::Ge => s >= 0,
            Rel::Gt => s > 0,
        }
    }
    pub fn not(self) -> Rel {
        match self {
            Rel::Lt => Rel::Ge,
            Rel::Le => Rel::Gt,
            Rel::Eq => Rel::Ne,
            Rel::Ne => Rel::Eq,
            Rel::Ge => Rel::Lt,
            Rel::Gt => Rel::Le,
        }
    }
    /// The relation after multiplying the polynomial by -1.
    pub fn flip(self) -> Rel {
        match self {
            Rel::Lt => Rel::Gt,
            Rel::Le => Rel::Ge,
            Rel::Ge => Rel::Le,
            Rel::Gt => Rel::Lt,
            r => r,
        }
    }
    pub fn head(self) -> &'static str {
        match self {
            Rel::Lt => "Less",
            Rel::Le => "LessEqual",
            Rel::Eq => "Equal",
            Rel::Ne => "Unequal",
            Rel::Ge => "GreaterEqual",
            Rel::Gt => "Greater",
        }
    }
    pub fn from_head(h: &str) -> Option<Rel> {
        Some(match h {
            "Less" => Rel::Lt,
            "LessEqual" => Rel::Le,
            "Equal" => Rel::Eq,
            "Unequal" => Rel::Ne,
            "GreaterEqual" => Rel::Ge,
            "Greater" => Rel::Gt,
            _ => return None,
        })
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Q {
    Ex,
    All,
}

/// A first-order formula over the reals; atoms say `p rel 0`.
#[derive(Clone, Debug, PartialEq)]
pub enum F {
    T,
    Fa,
    A(Poly, Rel),
    And(Vec<F>),
    Or(Vec<F>),
    Not(Box<F>),
    Qu(Q, usize, Box<F>),
}
impl F {
    pub fn atom(p: Poly, r: Rel) -> F {
        if let Some(c) = p.as_constant() {
            return if r.holds(if c.is_zero() { 0 } else if c.is_neg() { -1 } else { 1 }) { F::T } else { F::Fa };
        }
        // Divide by the positive content: the sign is unchanged.
        let c = p.content();
        let p = p.scale(&c.recip());
        F::A(p, r)
    }
    pub fn and(v: Vec<F>) -> F {
        let mut out = vec![];
        for f in v {
            match f {
                F::T => {}
                F::Fa => return F::Fa,
                F::And(a) => out.extend(a),
                f => {
                    if !out.contains(&f) {
                        out.push(f)
                    }
                }
            }
        }
        match out.len() {
            0 => F::T,
            1 => out.pop().unwrap(),
            _ => F::And(out),
        }
    }
    pub fn or(v: Vec<F>) -> F {
        let mut out = vec![];
        for f in v {
            match f {
                F::Fa => {}
                F::T => return F::T,
                F::Or(a) => out.extend(a),
                f => {
                    if !out.contains(&f) {
                        out.push(f)
                    }
                }
            }
        }
        match out.len() {
            0 => F::Fa,
            1 => out.pop().unwrap(),
            _ => F::Or(out),
        }
    }
    pub fn not(self) -> F {
        match self {
            F::T => F::Fa,
            F::Fa => F::T,
            F::A(p, r) => F::A(p, r.not()),
            F::Not(f) => *f,
            F::And(v) => F::or(v.into_iter().map(F::not).collect()),
            F::Or(v) => F::and(v.into_iter().map(F::not).collect()),
            F::Qu(q, x, f) => F::Qu(if q == Q::Ex { Q::All } else { Q::Ex }, x, Box::new(f.not())),
        }
    }
    /// Visit every atom polynomial.
    pub fn atoms<'a>(&'a self, out: &mut Vec<&'a Poly>) {
        match self {
            F::A(p, _) => out.push(p),
            F::And(v) | F::Or(v) => v.iter().for_each(|f| f.atoms(out)),
            F::Not(f) | F::Qu(_, _, f) => f.atoms(out),
            _ => {}
        }
    }
    pub fn has_quantifier(&self) -> bool {
        match self {
            F::Qu(..) => true,
            F::And(v) | F::Or(v) => v.iter().any(F::has_quantifier),
            F::Not(f) => f.has_quantifier(),
            _ => false,
        }
    }
    /// Truth value given the sign of each atom, with `None` for signs not yet known.
    pub fn eval3(&self, sign: &mut dyn FnMut(&Poly) -> Option<i32>) -> Option<bool> {
        match self {
            F::T => Some(true),
            F::Fa => Some(false),
            F::A(p, r) => sign(p).map(|s| r.holds(s)),
            F::Not(f) => f.eval3(sign).map(|b| !b),
            F::And(v) => {
                let mut unknown = false;
                for f in v {
                    match f.eval3(sign) {
                        Some(false) => return Some(false),
                        None => unknown = true,
                        _ => {}
                    }
                }
                if unknown { None } else { Some(true) }
            }
            F::Or(v) => {
                let mut unknown = false;
                for f in v {
                    match f.eval3(sign) {
                        Some(true) => return Some(true),
                        None => unknown = true,
                        _ => {}
                    }
                }
                if unknown { None } else { Some(false) }
            }
            F::Qu(..) => None,
        }
    }
    /// Prenex form: quantifiers in order (outermost first) and the quantifier-free matrix.
    /// Exists over an Or (and ForAll over an And) distributes, so variables of the parts that
    /// `same` allows to coincide are merged into one.
    pub fn prenex(self, same: &dyn Fn(usize, usize) -> bool) -> (Vec<(Q, usize)>, F) {
        let or = matches!(self, F::Or(_));
        match self {
            F::Qu(q, x, b) => {
                let (mut pre, m) = b.prenex(same);
                pre.insert(0, (q, x));
                (pre, m)
            }
            F::Not(g) => g.not().prenex(same),
            F::And(v) | F::Or(v) => {
                let glue = if or { Q::Ex } else { Q::All };
                let mut parts: Vec<(Vec<(Q, usize)>, F)> = v.into_iter().map(|g| g.prenex(same)).collect();
                let mut pre: Vec<(Q, usize)> = vec![];
                while parts.iter().any(|p| !p.0.is_empty()) {
                    let start = pre.len();
                    for (rest, m) in parts.iter_mut() {
                        let mut taken: Vec<usize> = vec![];
                        while rest.first().is_some_and(|f| f.0 == glue) {
                            let (_, x) = rest.remove(0);
                            match (start..pre.len()).find(|j| !taken.contains(j) && same(pre[*j].1, x)) {
                                Some(j) => {
                                    taken.push(j);
                                    let mut perm: Vec<usize> = (0..=x.max(m.vars().last().copied().unwrap_or(0))).collect();
                                    perm[x] = pre[j].1;
                                    *m = remap_f(m, &perm);
                                }
                                None => {
                                    taken.push(pre.len());
                                    pre.push((glue, x));
                                }
                            }
                        }
                    }
                    if pre.len() == start {
                        for (rest, _) in parts.iter_mut() {
                            while rest.first().is_some_and(|f| f.0 != glue) {
                                pre.push(rest.remove(0));
                            }
                        }
                    }
                }
                let ms = parts.into_iter().map(|p| p.1).collect();
                (pre, if or { F::or(ms) } else { F::and(ms) })
            }
            f => (vec![], f),
        }
    }
    /// Variables occurring in atoms.
    pub fn vars(&self) -> Vec<usize> {
        let mut a = vec![];
        self.atoms(&mut a);
        let mut out: Vec<usize> = vec![];
        for p in a {
            for v in 0..p.nvars() {
                if p.has_var(v) && !out.contains(&v) {
                    out.push(v);
                }
            }
        }
        out.sort();
        out
    }
    /// Whether variable v occurs in an atom.
    pub fn atoms_have(&self, v: usize) -> bool {
        self.vars().contains(&v)
    }
    /// Variables with a free occurrence.
    pub fn free_vars(&self) -> Vec<usize> {
        match self {
            F::A(..) => self.vars(),
            F::And(v) | F::Or(v) => {
                let mut out: Vec<usize> = v.iter().flat_map(|g| g.free_vars()).collect();
                out.sort();
                out.dedup();
                out
            }
            F::Not(g) => g.free_vars(),
            F::Qu(_, x, g) => g.free_vars().into_iter().filter(|v| v != x).collect(),
            _ => vec![],
        }
    }
    pub fn map_atoms(&self, f: &mut dyn FnMut(&Poly, Rel) -> F) -> F {
        match self {
            F::A(p, r) => f(p, *r),
            F::And(v) => F::and(v.iter().map(|g| g.map_atoms(f)).collect()),
            F::Or(v) => F::or(v.iter().map(|g| g.map_atoms(f)).collect()),
            F::Not(g) => g.map_atoms(f).not(),
            F::Qu(q, x, g) => F::Qu(*q, *x, Box::new(g.map_atoms(f))),
            g => g.clone(),
        }
    }
}

/// Rename variables: variable i becomes perm[i].
pub fn remap(p: &Poly, perm: &[usize]) -> Poly {
    let mut r = Poly::zero();
    for (m, c) in p.terms() {
        let mut n = vec![0u32; perm.iter().copied().max().map_or(0, |x| x + 1)];
        for (i, &e) in m.iter().enumerate() {
            if e > 0 {
                n[perm[i]] = e;
            }
        }
        while n.last() == Some(&0) {
            n.pop();
        }
        r = r.add(&Poly::term(n, c.clone()));
    }
    r
}
pub fn remap_f(f: &F, perm: &[usize]) -> F {
    match f {
        F::A(p, r) => F::A(remap(p, perm), *r),
        F::And(v) => F::And(v.iter().map(|g| remap_f(g, perm)).collect()),
        F::Or(v) => F::Or(v.iter().map(|g| remap_f(g, perm)).collect()),
        F::Not(g) => F::Not(Box::new(remap_f(g, perm))),
        F::Qu(q, x, g) => F::Qu(*q, perm[*x], Box::new(remap_f(g, perm))),
        g => g.clone(),
    }
}

/// What a variable index stands for.
#[derive(Clone, Debug)]
pub enum VarKind {
    /// A symbol from the input.
    User,
    /// A root such as Sqrt[x]: the expression it replaces.
    Aux,
    /// A closed algebraic number such as Sqrt[2], with its exact value.
    Const(RealAlg),
}
/// The translation of a statement.
#[derive(Clone, Debug)]
pub struct Translated {
    /// Exactly the points where the statement is defined and true.
    pub f: F,
    /// Name (or replaced expression) of each variable index.
    pub names: Vec<Expr>,
    pub kinds: Vec<VarKind>,
    /// Variables declared to be integers with Element[x, Integers].
    pub integers: Vec<usize>,
    /// Notes on how the input was read, for the "read as" line.
    pub notes: Vec<String>,
}
impl Translated {
    pub fn index_of(&self, s: &Expr) -> Option<usize> {
        self.names.iter().position(|n| n == s).filter(|&i| matches!(self.kinds[i], VarKind::User))
    }
    /// Whether the formula involves closed algebraic numbers other than rationals.
    pub fn has_consts(&self) -> bool {
        self.f.vars().iter().any(|&v| matches!(self.kinds[v], VarKind::Const(_)))
    }
}
/// A statement as two formulas: where it is true and where it is false. Where neither holds
/// it is undefined (a zero denominator, an even root of a negative number). And, Or and Not
/// combine them as in Kleene's three-valued logic: `x > 1 || 1/x > 5` is true at x = 2 whatever
/// happens to 1/x elsewhere, and a branch of Abs or Min that is not taken has no say.
#[derive(Clone, Debug)]
struct Tv {
    t: F,
    f: F,
    /// Conditions for being defined: the user variables each involves, and whether it only
    /// excludes the zeros of a polynomial.
    dom: Vec<(Vec<usize>, bool)>,
}
impl Tv {
    fn total(t: F) -> Tv {
        Tv { f: t.clone().not(), t, dom: vec![] }
    }
    fn not(self) -> Tv {
        Tv { t: self.f, f: self.t, dom: self.dom }
    }
    fn and(v: Vec<Tv>) -> Tv {
        let (mut t, mut f, mut dom) = (vec![], vec![], vec![]);
        for x in v {
            t.push(x.t);
            f.push(x.f);
            for d in x.dom {
                if !dom.contains(&d) {
                    dom.push(d);
                }
            }
        }
        Tv { t: F::and(t), f: F::or(f), dom }
    }
    fn or(v: Vec<Tv>) -> Tv {
        Tv::and(v.into_iter().map(Tv::not).collect()).not()
    }
}
/// A helper variable r with r^q = b.
struct Aux {
    r: usize,
    /// r^q d = n (and r >= 0 for an even root).
    def: F,
    /// Everything needed for b^(1/q) to be a real number.
    need: Vec<F>,
    /// The part of `need` that `def` already implies.
    implied: Option<F>,
    /// User variables it depends on.
    deps: Vec<usize>,
}
struct Tr {
    names: Vec<Expr>,
    kinds: Vec<VarKind>,
    /// symbol -> index for free variables
    free: Vec<(Expr, usize)>,
    /// bound symbols, innermost last
    scope: Vec<(Expr, usize)>,
    aux: Vec<Aux>,
    /// Conditions met while reading the current comparison.
    conds: Vec<F>,
    integers: Vec<usize>,
    notes: Vec<String>,
    /// (radicand numerator, denominator, index, real odd root) -> helper
    cache: Vec<((Poly, Poly, u32, bool), usize)>,
}
fn poly_vars(p: &Poly) -> Vec<usize> {
    (0..p.nvars()).filter(|&v| p.has_var(v)).collect()
}

/// Translate a statement. `vars` lists the variables that will be solved for (others are
/// parameters); they get indices first, in order.
pub fn translate(e: &Expr, vars: &[Expr]) -> Res<Translated> {
    let mut t = reader();
    for v in vars {
        if v.as_sym().is_none() {
            return bad(format!("{v} is not a variable."));
        }
        t.var(v);
    }
    let tv = t.formula(e)?;
    if !tv.dom.is_empty() {
        t.note("Where an expression in it is undefined (division by zero, an even root of a negative number), a comparison is neither true nor false, and the statement counts as not true.");
    }
    let f = t.bind(tv.t, &[]);
    let f = t.freshen(f, &mut vec![]);
    Ok(Translated { f, names: t.names, kinds: t.kinds, integers: t.integers, notes: t.notes })
}
/// Atoms that must hold wherever the formula does.
fn forced(f: &F) -> Vec<F> {
    match f {
        F::A(..) => vec![f.clone()],
        F::And(v) => v.iter().flat_map(forced).collect(),
        F::Or(v) => {
            let mut it = v.iter().map(forced);
            let first = it.next().unwrap_or_default();
            it.fold(first, |acc, g| acc.into_iter().filter(|a| g.contains(a)).collect())
        }
        F::Qu(_, x, g) => forced(g).into_iter().filter(|a| !a.vars().contains(x)).collect(),
        _ => vec![],
    }
}
impl Tr {
    fn var(&mut self, s: &Expr) -> usize {
        if let Some((_, i)) = self.scope.iter().rev().find(|(n, _)| n == s) {
            return *i;
        }
        if let Some((_, i)) = self.free.iter().find(|(n, _)| n == s) {
            return *i;
        }
        let i = self.fresh(s.clone(), VarKind::User);
        self.free.push((s.clone(), i));
        i
    }
    fn fresh(&mut self, name: Expr, k: VarKind) -> usize {
        self.names.push(name);
        self.kinds.push(k);
        self.names.len() - 1
    }
    fn note(&mut self, s: impl Into<String>) {
        let s = s.into();
        if !self.notes.contains(&s) {
            self.notes.push(s);
        }
    }
    /// The user variables behind some indices (through helpers; closed numbers have none).
    fn users(&self, vs: &[usize]) -> Vec<usize> {
        let mut out = vec![];
        for &v in vs {
            match &self.kinds[v] {
                VarKind::User => out.push(v),
                VarKind::Aux => out.extend(self.aux.iter().find(|a| a.r == v).map_or(vec![], |a| a.deps.clone())),
                VarKind::Const(_) => {}
            }
        }
        out.sort();
        out.dedup();
        out
    }
    /// Quantify the helpers that depend on the block of variables being closed (all of them
    /// when `block` is empty), newest first so nested roots nest correctly.
    fn bind(&self, f: F, block: &[usize]) -> F {
        self.aux.iter().rev().filter(|a| block.is_empty() || a.deps.iter().any(|d| block.contains(d))).fold(f, bind_one)
    }
    /// Give every quantifier its own variable index.
    fn freshen(&mut self, f: F, seen: &mut Vec<usize>) -> F {
        match f {
            F::And(v) => F::And(v.into_iter().map(|g| self.freshen(g, seen)).collect()),
            F::Or(v) => F::Or(v.into_iter().map(|g| self.freshen(g, seen)).collect()),
            F::Not(g) => F::Not(Box::new(self.freshen(*g, seen))),
            F::Qu(q, x, g) => {
                let (mut x, mut g) = (x, *g);
                if seen.contains(&x) {
                    let y = self.fresh(self.names[x].clone(), self.kinds[x].clone());
                    let mut perm: Vec<usize> = (0..self.names.len()).collect();
                    perm[x] = y;
                    g = remap_f(&g, &perm);
                    x = y;
                }
                seen.push(x);
                F::Qu(q, x, Box::new(self.freshen(g, seen)))
            }
            f => f,
        }
    }
    fn formula(&mut self, e: &Expr) -> Res<Tv> {
        spend(4)?;
        if e.is_sym("True") {
            return Ok(Tv::total(F::T));
        }
        if e.is_sym("False") {
            return Ok(Tv::total(F::Fa));
        }
        let a = e.args();
        let h = e.head_name().unwrap_or("");
        Ok(match h {
            "And" | "List" => Tv::and(self.all(a)?),
            "Or" => Tv::or(self.all(a)?),
            "Nand" => Tv::and(self.all(a)?).not(),
            "Nor" => Tv::or(self.all(a)?).not(),
            "Not" if a.len() == 1 => self.formula(&a[0])?.not(),
            "Implies" if a.len() == 2 => Tv::or(vec![self.formula(&a[0])?.not(), self.formula(&a[1])?]),
            "Equivalent" if a.len() >= 2 => {
                let fs = self.all(a)?;
                Tv::or(vec![Tv::and(fs.clone()), Tv::and(fs.into_iter().map(Tv::not).collect())])
            }
            "Xor" if !a.is_empty() => {
                let mut fs = self.all(a)?.into_iter();
                let first = fs.next().unwrap();
                fs.fold(first, |p, q| Tv::or(vec![Tv::and(vec![p.clone(), q.clone().not()]), Tv::and(vec![p.not(), q])]))
            }
            "If" if a.len() == 3 => {
                let c = self.formula(&a[0])?;
                Tv::or(vec![Tv::and(vec![c.clone(), self.formula(&a[1])?]), Tv::and(vec![c.not(), self.formula(&a[2])?])])
            }
            "Equal" | "Less" | "LessEqual" | "Greater" | "GreaterEqual" if a.len() >= 2 => {
                let r = Rel::from_head(h).unwrap();
                Tv::and(a.windows(2).map(|w| self.relation(&w[0], &w[1], r)).collect::<Res<_>>()?)
            }
            "Unequal" if a.len() >= 2 => {
                let mut v = vec![];
                for i in 0..a.len() {
                    for j in i + 1..a.len() {
                        v.push(self.relation(&a[i], &a[j], Rel::Ne)?);
                    }
                }
                Tv::and(v)
            }
            "Inequality" if a.len() >= 3 && a.len() % 2 == 1 => {
                let mut v = vec![];
                for k in (0..a.len() - 2).step_by(2) {
                    let Some(r) = a[k + 1].as_sym().and_then(|s| Rel::from_head(s.name())) else {
                        return bad(format!("{} is not a comparison.", a[k + 1]));
                    };
                    v.push(self.relation(&a[k], &a[k + 2], r)?);
                }
                Tv::and(v)
            }
            "Positive" | "Negative" | "NonNegative" | "NonPositive" if a.len() == 1 => {
                let r = match h {
                    "Positive" => Rel::Gt,
                    "Negative" => Rel::Lt,
                    "NonNegative" => Rel::Ge,
                    _ => Rel::Le,
                };
                self.relation(&a[0], &ex::int(0), r)?
            }
            "ForAll" | "Exists" if (2..=3).contains(&a.len()) => self.quantified(h == "ForAll", a)?,
            "Element" if a.len() == 2 => {
                let xs: Vec<Expr> = a[0].args_of("Alternatives").or(a[0].args_of("List")).map_or(vec![a[0].clone()], |v| v.to_vec());
                let mut out = vec![];
                for x in xs {
                    match a[1].as_sym().map(|s| s.name()) {
                        // defined and real is all that is asked; everything here is real
                        Some("Reals") => out.push(self.relation(&x, &x, Rel::Eq)?),
                        Some("Integers") if x.as_sym().is_some() => {
                            let i = self.var(&x);
                            self.integers.push(i);
                        }
                        Some("Integers") => return unsupported(format!("Only single variables can be declared integers, not {x}.")),
                        _ => return unsupported(format!("Only Reals and Integers are handled as domains here, not {}.", a[1])),
                    }
                }
                Tv::and(out)
            }
            _ => {
                return match e.as_sym() {
                    Some(s) => bad(format!("{} is a symbol, not a true-or-false statement.", s.name())),
                    None => bad(format!("{e} is not a true-or-false statement.")),
                };
            }
        })
    }
    fn all(&mut self, a: &[Expr]) -> Res<Vec<Tv>> {
        a.iter().map(|x| self.formula(x)).collect()
    }
    /// ForAll and Exists. A quantified variable ranges over the values where the body is
    /// defined; when there are none, the quantified statement is itself undefined.
    fn quantified(&mut self, all: bool, a: &[Expr]) -> Res<Tv> {
        let xs: Vec<Expr> = a[0].args_of("List").map_or(vec![a[0].clone()], |v| v.to_vec());
        let mut block = vec![];
        for x in &xs {
            if x.as_sym().is_none() {
                return bad(format!("{x} cannot be quantified: it is not a variable."));
            }
            let i = self.fresh(x.clone(), VarKind::User);
            self.scope.push((x.clone(), i));
            block.push(i);
        }
        let mut body = self.formula(&a[a.len() - 1])?;
        if a.len() == 3 {
            let c = self.formula(&a[1])?;
            body = if all { Tv::or(vec![c.not(), body]) } else { Tv::and(vec![c, body]) };
        }
        self.scope.truncate(self.scope.len() - xs.len());
        if block.is_empty() {
            return Ok(body);
        }
        if all {
            body = body.not();
        }
        // now compute Exists; ForAll is its mirror image
        let wrap = |f: F| block.iter().rev().fold(f, |f, &i| F::Qu(Q::Ex, i, Box::new(f)));
        let yes = wrap(self.bind(body.t, &block));
        let mut no = yes.clone().not();
        let mut dom = vec![];
        if !body.dom.is_empty() {
            // a few excluded points of the bound variables alone never empty their range
            let harmless = body.dom.iter().all(|(vs, ne)| *ne && vs.iter().all(|v| block.contains(v)));
            if !harmless {
                no = F::and(vec![no, wrap(self.bind(body.f, &block))]);
                dom = body.dom.into_iter().map(|(vs, _)| (vs.into_iter().filter(|v| !block.contains(v)).collect(), false)).collect();
            }
            self.note(format!("{} over {} ranges over the values where every expression involved is defined.", if all { "ForAll" } else { "Exists" }, xs.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")));
        }
        let r = Tv { t: yes, f: no, dom };
        Ok(if all { r.not() } else { r })
    }
    fn relation(&mut self, a: &Expr, b: &Expr, r: Rel) -> Res<Tv> {
        for (x, s) in [(a, 1), (b, -1)] {
            // comparisons with an infinite end hold for every real number on the right side
            let inf = if x.is_sym("Infinity") { 1 } else if x.args_of("DirectedInfinity").is_some_and(|v| v.len() == 1 && v[0].is_int(-1)) || x.args_of("Times").is_some_and(|v| v.len() == 2 && v[0].is_int(-1) && v[1].is_sym("Infinity")) { -1 } else { 0 };
            if inf != 0 {
                let other = if s == 1 { b } else { a };
                let d = self.atom(&ex::sub(other, other), Rel::Eq)?;
                return Ok(Tv::and(vec![d, Tv::total(if r.holds(s * inf) { F::T } else { F::Fa })]));
            }
        }
        let d = ex::sub(a, b);
        self.atom(&d, r)
    }
    /// e rel 0, after splitting Abs, Min, Max, Sign, Clip and Piecewise into cases.
    fn atom(&mut self, e: &Expr, r: Rel) -> Res<Tv> {
        spend(8)?;
        const SPLIT: [&str; 11] = ["Abs", "Min", "Max", "Sign", "Clip", "RealAbs", "RealSign", "UnitStep", "Boole", "If", "Piecewise"];
        let splits = |t: &Expr| t.head_name().is_some_and(|h| SPLIT.contains(&h));
        let mut found: Option<Expr> = None;
        e.any(&mut |t| {
            // innermost first: only take it if no argument contains another one
            if found.is_none() && splits(t) && !t.args().iter().any(|x| x.any(&mut |u| splits(u))) {
                found = Some(t.clone());
            }
            false
        });
        let Some(t) = found else { return self.poly_atom(e, r) };
        let cases = self.cases(&t)?;
        let mut out = vec![];
        for (c, v) in cases {
            if c.t == F::Fa {
                continue;
            }
            let s = self.atom(&e.subst_raw(&t, &v), r)?;
            out.push(Tv { t: F::and(vec![c.t.clone(), s.t]), f: F::and(vec![c.t, s.f]), dom: c.dom.into_iter().chain(s.dom).collect() });
        }
        // the cases exclude each other, so the whole is false where the case that applies is
        let mut dom = vec![];
        for d in out.iter().flat_map(|c| c.dom.iter()) {
            if !dom.contains(d) {
                dom.push(d.clone());
            }
        }
        let (t, f) = out.into_iter().map(|c| (c.t, c.f)).unzip();
        Ok(Tv { t: F::or(t), f: F::or(f), dom })
    }
    /// The cases of a piecewise function: conditions that exclude each other, with values.
    fn cases(&mut self, t: &Expr) -> Res<Vec<(Tv, Expr)>> {
        let a = t.args();
        let (zero, one) = (ex::int(0), ex::int(1));
        Ok(match (t.head_name().unwrap(), a) {
            ("Abs" | "RealAbs", [u]) => vec![(self.atom(u, Rel::Ge)?, u.clone()), (self.atom(u, Rel::Lt)?, ex::neg(u))],
            ("Sign" | "RealSign", [u]) => vec![(self.atom(u, Rel::Gt)?, one), (self.atom(u, Rel::Eq)?, zero), (self.atom(u, Rel::Lt)?, ex::int(-1))],
            ("UnitStep", [u]) => vec![(self.atom(u, Rel::Ge)?, one), (self.atom(u, Rel::Lt)?, zero)],
            ("Boole", [c]) => {
                let c = self.formula(c)?;
                vec![(c.clone(), one), (c.not(), zero)]
            }
            ("If", [c, x, y]) => {
                let c = self.formula(c)?;
                vec![(c.clone(), x.clone()), (c.not(), y.clone())]
            }
            ("Piecewise", [_] | [_, _]) => {
                let Some(ps) = a[0].args_of("List") else { return bad("Piecewise needs a list of {value, condition} pairs.") };
                let mut out = vec![];
                let mut rest = Tv::total(F::T);
                for p in ps {
                    let Some([v, c]) = p.args_of("List") else { return bad("Piecewise needs a list of {value, condition} pairs.") };
                    let c = self.formula(c)?;
                    out.push((Tv::and(vec![rest.clone(), c.clone()]), v.clone()));
                    rest = Tv::and(vec![rest, c.not()]);
                }
                out.push((rest, a.get(1).cloned().unwrap_or(zero)));
                out
            }
            ("Clip", [u, rest @ ..]) if rest.len() <= 2 => {
                let pair = |k: usize, d: (Expr, Expr)| -> Res<(Expr, Expr)> {
                    match rest.get(k).map(|l| l.args_of("List")) {
                        None => Ok(d),
                        Some(Some([x, y])) => Ok((x.clone(), y.clone())),
                        _ => bad("Clip needs its limits as a list {min, max}."),
                    }
                };
                let (lo, hi) = pair(0, (ex::int(-1), one))?;
                if let (Some(x), Some(y)) = (numeric(&lo), numeric(&hi)) {
                    if x > y {
                        return bad(format!("Clip needs its lower limit first, but {x} is larger than {y}."));
                    }
                }
                let (vlo, vhi) = pair(1, (lo.clone(), hi.clone()))?;
                let (below, above) = (self.atom(&ex::sub(u, &lo), Rel::Lt)?, self.atom(&ex::sub(u, &hi), Rel::Gt)?);
                let inside = Tv::and(vec![below.clone().not(), above.clone().not()]);
                vec![(below.clone(), vlo), (Tv::and(vec![below.not(), above]), vhi), (inside, u.clone())]
            }
            ("Max" | "Min", _) => {
                let a: Vec<Expr> = a.iter().flat_map(|x| x.args_of("List").map_or(vec![x.clone()], |v| v.to_vec())).collect();
                if a.is_empty() {
                    return bad("Min and Max need at least one argument.");
                }
                let big = t.head_name() == Some("Max");
                let mut out = vec![];
                // the k-th argument is the extreme one (ties go to the first)
                for k in 0..a.len() {
                    // comparing it with itself keeps an undefined argument from being ignored
                    let mut c = vec![self.atom(&ex::sub(&a[k], &a[k]), Rel::Eq)?];
                    for j in 0..a.len() {
                        if j != k {
                            let rel = match (big, j < k) {
                                (true, true) => Rel::Gt,
                                (true, false) => Rel::Ge,
                                (false, true) => Rel::Lt,
                                (false, false) => Rel::Le,
                            };
                            c.push(self.atom(&ex::sub(&a[k], &a[j]), rel)?);
                        }
                    }
                    out.push((Tv::and(c), a[k].clone()));
                }
                out
            }
            _ => return bad(format!("{t} has the wrong number of arguments.")),
        })
    }
    fn poly_atom(&mut self, e: &Expr, r: Rel) -> Res<Tv> {
        self.conds.clear();
        let (n, d) = self.term(e)?;
        let conds = std::mem::take(&mut self.conds);
        let base = self.sign_atom(if matches!(r, Rel::Eq | Rel::Ne) { n } else { n.mul(&d) }, r)?;
        let mut dom = vec![];
        for c in &conds {
            let e = (self.users(&c.vars()), matches!(c, F::A(_, Rel::Ne)));
            if !dom.contains(&e) {
                dom.push(e);
            }
        }
        let with = |b: F| F::and(conds.iter().cloned().chain([b]).collect());
        Ok(Tv { t: with(base.clone()), f: with(base.not()), dom })
    }
    /// p rel 0, decided at once when only closed numbers occur in it.
    fn sign_atom(&self, p: Poly, r: Rel) -> Res<F> {
        let vs = poly_vars(&p);
        if vs.is_empty() || vs.iter().any(|&v| !matches!(self.kinds[v], VarKind::Const(_))) {
            return Ok(F::atom(p, r));
        }
        let mut s = RealAlg::int(0);
        for (m, c) in p.terms() {
            let mut t = RealAlg::rat(c.clone());
            for (i, &e) in m.iter().enumerate() {
                if let (VarKind::Const(v), true) = (&self.kinds[i], e > 0) {
                    t = t.mul(&v.powi(e as i64)?)?;
                }
            }
            s = s.add(&t)?;
        }
        Ok(if r.holds(s.sign()) { F::T } else { F::Fa })
    }
    fn need(&mut self, p: Poly, r: Rel) -> Res<()> {
        let f = self.sign_atom(p, r)?;
        if f != F::T && !self.conds.contains(&f) {
            self.conds.push(f);
        }
        Ok(())
    }
    /// A rational function N/D in the variables, recording the conditions for it to be defined.
    fn term(&mut self, e: &Expr) -> Res<(Poly, Poly)> {
        spend(4)?;
        let one = Poly::one();
        match e.node() {
            Node::Int(n) => return Ok((Poly::constant(Rat::from(n.clone())), one)),
            Node::Rat(r) => return Ok((Poly::constant(r.clone()), one)),
            Node::Dec(r, _) => return Ok((Poly::constant(r.clone()), one)),
            Node::Real(x) => {
                let r = Rat::parse(&format!("{x}")).filter(|_| x.is_finite());
                let Some(r) = r else { return bad("This number is not finite.") };
                self.note(format!("The decimal {x} is read as the exact number {r}."));
                return Ok((Poly::constant(r), one));
            }
            Node::Str(_) => return bad("Text cannot be compared with numbers."),
            Node::Sym(s) => {
                return match s.name() {
                    "Pi" | "E" | "EulerGamma" | "Catalan" | "Degree" => unsupported(format!(
                        "{} is not an algebraic number, so exact real reasoning about it is out of scope here.",
                        s.name()
                    )),
                    "GoldenRatio" => self.term(&ex::mul(vec![ex::num(Rat::frac(1, 2)), ex::add(vec![ex::int(1), ex::sqrt(&ex::int(5))])])),
                    "I" => unsupported("This works over the real numbers, and I is not real."),
                    "Infinity" | "ComplexInfinity" | "Indeterminate" => bad(format!("{} is not a number.", s.name())),
                    "True" | "False" => bad("A true-or-false value cannot be used as a number."),
                    _ => Ok((Poly::var(self.var(e)), one)),
                };
            }
            Node::Fn(..) => {}
        }
        let a = e.args();
        match (e.head_name().unwrap_or(""), a) {
            ("Plus", _) => {
                let (mut n, mut d) = (Poly::zero(), Poly::one());
                for x in a {
                    let (n2, d2) = self.term(x)?;
                    self.size(&n, &n2)?;
                    let g = d.gcd(&d2);
                    let (q1, q2) = (d.div_exact(&g).unwrap(), d2.div_exact(&g).unwrap());
                    n = n.mul(&q2).add(&n2.mul(&q1));
                    d = d.mul(&q2);
                }
                reduce(n, d)
            }
            ("Times", _) => {
                let (mut n, mut d) = (Poly::one(), Poly::one());
                for x in a {
                    let (n2, d2) = self.term(x)?;
                    self.size(&n, &n2)?;
                    n = n.mul(&n2);
                    d = d.mul(&d2);
                }
                reduce(n, d)
            }
            ("Subtract", [x, y]) => self.term(&ex::sub(x, y)),
            ("Minus", [x]) => self.term(&ex::neg(x)),
            ("Divide", [x, y]) => self.term(&ex::mul(vec![x.clone(), ex::pow(y, ex::int(-1))])),
            ("Sqrt", [x]) => self.root(x, 2, 1, false, e),
            ("CubeRoot", [x]) => self.root(x, 3, 1, true, e),
            ("Surd", [x, k]) => match k.as_i64() {
                Some(k) if (1..=64).contains(&k.abs()) => self.root(x, k.unsigned_abs() as u32, k.signum(), k % 2 != 0, e),
                _ => bad(format!("Surd needs a whole number between 1 and 64 as its index, not {k}.")),
            },
            ("Power", [b, x]) => {
                let folded = numeric(x).map(Expr::rat);
                let x = folded.as_ref().unwrap_or(x);
                if let Some(k) = x.as_i64() {
                    let (n, d) = self.term(b)?;
                    let size = n.len().max(d.len()) as u64;
                    // a power of a sum with t terms has about k^(t-1) terms
                    let grows = size.min(4).saturating_sub(1) as u32;
                    if k.unsigned_abs() > 10_000 || k.unsigned_abs().saturating_pow(grows) > 20_000 {
                        return unsupported("Exponents this large are not handled.");
                    }
                    spend(k.unsigned_abs().saturating_pow(grows).saturating_mul(64))?;
                    if k >= 0 {
                        return Ok((n.pow(k as u32), d.pow(k as u32)));
                    }
                    if n.is_zero() {
                        return bad("The statement divides by zero.");
                    }
                    self.need(n.clone(), Rel::Ne)?;
                    let k = (-k) as u32;
                    return reduce(d.pow(k), n.pow(k));
                }
                if let Some(r) = x.as_rat() {
                    let q = r.den().to_u64().filter(|q| *q <= if b.variables().is_empty() { 1000 } else { 64 });
                    let p = r.num().to_i64().filter(|p| p.unsigned_abs() <= 1000);
                    return match (q, p) {
                        (Some(q), Some(p)) => self.root(b, q as u32, p, false, e),
                        _ => unsupported(format!("The power {e} is too large to handle exactly.")),
                    };
                }
                unsupported(format!("{e} is not an algebraic expression of the variables, so exact real reasoning does not cover it."))
            }
            ("Root", _) => self.closed(e),
            ("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc", [_]) if crate::verify::eval_num(e, &[]).is_ok() => self.closed(e),
            (h, _) => unsupported(format!(
                "{h} is not algebraic, so exact real reasoning does not cover it (polynomials, fractions, roots, Abs, Min and Max are)."
            )),
        }
    }
    /// Refuse products too large to expand.
    fn size(&self, a: &Poly, b: &Poly) -> Res<()> {
        let k = a.len() as u64 * b.len() as u64;
        if k > 2_000_000 {
            return unsupported("The expression is too large to expand.");
        }
        spend(k * 8)
    }
    /// A closed algebraic number: its own symbol with a known exact value.
    fn closed(&mut self, e: &Expr) -> Res<(Poly, Poly)> {
        let Some(v) = crate::verify::eval_num(e, &[])? else {
            self.note(format!("{e} is not a real number, so comparisons with it are never true (principal roots of negative numbers are complex; CubeRoot and Surd give the real root)."));
            self.conds.push(F::Fa);
            return Ok((Poly::zero(), Poly::one()));
        };
        if let Some(r) = v.as_rat() {
            return Ok((Poly::constant(r.clone()), Poly::one()));
        }
        let known = self.kinds.iter().position(|k| matches!(k, VarKind::Const(w) if *w == v));
        let i = known.unwrap_or_else(|| self.fresh(e.clone(), VarKind::Const(v)));
        Ok((Poly::var(i), Poly::one()))
    }
    /// b^(p/q) through a new variable r with r^q = b (r >= 0 unless it is the real odd root).
    /// Principal roots need b >= 0.
    fn root(&mut self, b: &Expr, q: u32, p: i64, odd_real: bool, whole: &Expr) -> Res<(Poly, Poly)> {
        if b.variables().is_empty() {
            let r = if odd_real { ex::call("Surd", vec![b.clone(), ex::int(q as i64)]) } else { ex::pow(b, ex::num(Rat::frac(1, q as i64))) };
            let r = if q == 2 { ex::call("Sqrt", vec![b.clone()]) } else { r };
            let (n, _) = self.closed(if p == 1 { whole } else { &r })?;
            if p >= 0 {
                return Ok((n.pow(p as u32), Poly::one()));
            }
            if n.is_zero() {
                return if self.conds.contains(&F::Fa) { Ok((Poly::zero(), Poly::one())) } else { bad("The statement divides by zero.") };
            }
            return reduce(Poly::one(), n.pow((-p) as u32));
        }
        let outer = std::mem::take(&mut self.conds);
        let (n, d) = self.term(b)?;
        let mut implied = None;
        if !odd_real {
            let k = self.conds.len();
            self.need(n.mul(&d), Rel::Ge)?;
            implied = self.conds.get(k).cloned();
        }
        let need = std::mem::replace(&mut self.conds, outer);
        for c in &need {
            if !self.conds.contains(c) {
                self.conds.push(c.clone());
            }
        }
        let key = (n.clone(), d.clone(), q, odd_real);
        let r = match self.cache.iter().find(|(k, _)| *k == key) {
            Some((_, r)) => *r,
            None => {
                let mut deps = poly_vars(&n);
                deps.extend(poly_vars(&d));
                let deps = self.users(&deps);
                let r = self.fresh(whole.clone(), VarKind::Aux);
                self.cache.push((key, r));
                let rv = Poly::var(r);
                let def = F::atom(rv.pow(q).mul(&d).sub(&n), Rel::Eq);
                let def = if odd_real { def } else { F::and(vec![def, F::atom(rv, Rel::Ge)]) };
                self.aux.push(Aux { r, def, need, implied, deps });
                r
            }
        };
        let rv = Poly::var(r);
        if p >= 0 {
            Ok((rv.pow(p as u32), Poly::one()))
        } else {
            self.need(n, Rel::Ne)?;
            Ok((Poly::one(), rv.pow((-p) as u32)))
        }
    }
}
/// Exists r with its definition, as deep inside `f` as possible. Where the root is not a
/// real number r is set to 0: there every comparison using it carries a false condition.
fn bind_one(f: F, a: &Aux) -> F {
    if !f.free_vars().contains(&a.r) {
        return f;
    }
    match f {
        // Exists distributes over Or, and each branch then needs the root only for itself
        F::Or(v) => F::or(v.into_iter().map(|g| bind_one(g, a)).collect()),
        F::And(v) if v.iter().filter(|g| g.free_vars().contains(&a.r)).count() == 1 && a.need.iter().all(|c| !v.contains(c)) => F::and(v.into_iter().map(|g| bind_one(g, a)).collect()),
        g => {
            let must = forced(&g);
            let def = if a.need.iter().all(|c| must.contains(c)) {
                a.def.clone()
            } else {
                let off = F::or(a.need.iter().map(|c| c.clone().not()).collect());
                F::or(vec![F::and(a.need.iter().cloned().chain([a.def.clone()]).collect()), F::and(vec![off, F::atom(Poly::var(a.r), Rel::Eq)])])
            };
            let g = match &a.implied {
                Some(c) if must.contains(c) => drop_atom(g, c),
                _ => g,
            };
            F::Qu(Q::Ex, a.r, Box::new(F::and(vec![def, g])))
        }
    }
}
/// The formula with an atom known to hold replaced by True.
fn drop_atom(f: F, c: &F) -> F {
    if &f == c {
        return F::T;
    }
    match f {
        F::And(v) => F::and(v.into_iter().map(|g| drop_atom(g, c)).collect()),
        F::Or(v) => F::or(v.into_iter().map(|g| drop_atom(g, c)).collect()),
        F::Qu(q, x, g) => F::Qu(q, x, Box::new(drop_atom(*g, c))),
        f => f,
    }
}
/// The exact value of a numeric expression built from rationals with + * and integer powers.
pub fn numeric(e: &Expr) -> Option<Rat> {
    if let Some(r) = e.as_rat() {
        return Some(r);
    }
    match (e.head_name()?, e.args()) {
        ("Plus", a) => a.iter().try_fold(Rat::zero(), |s, x| Some(&s + &numeric(x)?)),
        ("Times", a) => a.iter().try_fold(Rat::one(), |s, x| Some(&s * &numeric(x)?)),
        ("Power", [b, x]) => {
            let (b, k) = (numeric(b)?, x.as_i64()?);
            if b.is_zero() && k < 0 || k.unsigned_abs() > 4096 {
                return None;
            }
            Some(b.pow(k))
        }
        ("Rational", [p, q]) => {
            let q = q.as_rat()?;
            if q.is_zero() { None } else { Some(&p.as_rat()? / &q) }
        }
        _ => None,
    }
}
fn reduce(n: Poly, d: Poly) -> Res<(Poly, Poly)> {
    if d.is_zero() {
        return bad("The statement divides by zero.");
    }
    if let Some(c) = d.as_constant() {
        return Ok((n.scale(&c.recip()), Poly::one()));
    }
    let g = n.gcd(&d);
    let (n, d) = if g.as_constant().is_some() { (n, d) } else { (n.div_exact(&g).unwrap(), d.div_exact(&g).unwrap()) };
    // keep the denominator's leading coefficient positive
    let (c, d2) = d.primitive();
    Ok((n.scale(&c.recip()), d2))
}

/// A rational function of x alone with rational coefficients.
pub struct RationalFn {
    /// Numerator and denominator, lowest degree first, without common factors.
    pub num: Vec<Rat>,
    pub den: Vec<Rat>,
    /// Polynomials that must not vanish for the expression as written to be defined.
    pub nonzero: Vec<Vec<Rat>>,
}
/// Read an expression as a rational function of x; an error says what stands in the way.
pub fn rational_function(e: &Expr, x: &Expr) -> Res<RationalFn> {
    let mut t = reader();
    t.var(x);
    let (n, d) = t.term(e)?;
    let cs = |p: &Poly| -> Res<Vec<Rat>> {
        match p.univariate(0) {
            Some(c) if t.names.len() == 1 => Ok(c),
            _ => bad(format!("{e} is not a polynomial or fraction in {x} alone with rational coefficients.")),
        }
    };
    let mut nonzero = vec![];
    for c in &t.conds {
        match c {
            F::A(p, Rel::Ne) => nonzero.push(cs(p)?),
            _ => return bad(format!("{e} is not a polynomial or fraction in {x}.")),
        }
    }
    Ok(RationalFn { num: cs(&n)?, den: cs(&d)?, nonzero })
}
fn reader() -> Tr {
    Tr { names: vec![], kinds: vec![], free: vec![], scope: vec![], aux: vec![], conds: vec![], integers: vec![], notes: vec![], cache: vec![] }
}
/// Read a polynomial in x (variable 0) whose coefficients are polynomials in other symbols
/// and closed numbers; also the names and kinds of the variables.
pub fn read_poly(e: &Expr, x: &Expr) -> Res<(Poly, Vec<Expr>, Vec<VarKind>)> {
    let mut t = reader();
    t.var(x);
    let (n, d) = t.term(e)?;
    let Some(c) = d.as_constant().filter(|_| t.conds.is_empty() && t.aux.is_empty()) else { return bad(format!("{e} is not a polynomial.")) };
    Ok((n.scale(&c.recip()), t.names, t.kinds))
}
/// The denominators of a rational expression in several symbols, with the symbol names.
pub fn denominators(e: &Expr) -> Res<(Vec<Poly>, Vec<Expr>)> {
    let mut t = reader();
    t.term(e)?;
    if !t.aux.is_empty() || t.kinds.iter().any(|k| matches!(k, VarKind::Const(_))) {
        return bad(format!("{e} is not a rational expression."));
    }
    let mut out = vec![];
    for c in &t.conds {
        match c {
            F::A(p, Rel::Ne) => out.push(p.clone()),
            _ => return bad(format!("{e} is not a rational expression.")),
        }
    }
    Ok((out, t.names))
}
/// Whether a rational expression in several symbols is identically zero.
pub fn zero_identity(e: &Expr) -> Res<bool> {
    let mut t = reader();
    let (n, _) = t.term(e)?;
    if !t.aux.is_empty() || t.kinds.iter().any(|k| matches!(k, VarKind::Const(_))) {
        return bad(format!("{e} is not a rational expression."));
    }
    Ok(n.is_zero())
}
/// Coefficients (lowest degree first) of a polynomial expression in one variable x.
pub fn univariate_coeffs(e: &Expr, x: &Expr) -> Res<Vec<Rat>> {
    let r = rational_function(e, x)?;
    if r.den.len() != 1 || !r.nonzero.is_empty() {
        return bad(format!("{e} is not a polynomial in {x}."));
    }
    let k = r.den[0].recip();
    Ok(r.num.iter().map(|c| c * &k).collect())
}

/// A polynomial as an expression in the given variable names.
pub fn poly_expr(p: &Poly, names: &[Expr]) -> Expr {
    let mut terms = vec![];
    for (m, c) in p.terms().rev() {
        let mut f = vec![ex::num(c.clone())];
        for (i, &e) in m.iter().enumerate() {
            if e > 0 {
                f.push(ex::pow(&names[i], ex::int(e as i64)));
            }
        }
        terms.push(ex::mul(f));
    }
    ex::add(terms)
}
/// The atom p rel 0 as a readable comparison: constant moved right, leading sign positive.
pub fn atom_expr(p: &Poly, r: Rel, names: &[Expr]) -> Expr {
    let (p, r) = match p.lead() {
        Some((_, c)) if c.is_neg() => (p.neg(), r.flip()),
        _ => (p.clone(), r),
    };
    let c = p.terms().find(|(m, _)| m.is_empty()).map(|(_, c)| c.clone()).unwrap_or_else(Rat::zero);
    let lhs = poly_expr(&p.sub(&Poly::constant(c.clone())), names);
    ex::call(r.head(), vec![lhs, ex::num(-c)])
}
pub fn to_expr(f: &F, names: &[Expr]) -> Expr {
    match f {
        F::T => Expr::bool(true),
        F::Fa => Expr::bool(false),
        F::A(p, r) => atom_expr(p, *r, names),
        F::And(v) => ex::and(v.iter().map(|g| to_expr(g, names)).collect()),
        F::Or(v) => ex::or(v.iter().map(|g| to_expr(g, names)).collect()),
        F::Not(g) => ex::call("Not", vec![to_expr(g, names)]),
        F::Qu(q, x, g) => ex::call(if *q == Q::Ex { "Exists" } else { "ForAll" }, vec![names[*x].clone(), to_expr(g, names)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tr(s: &str, v: &[&str]) -> Translated {
        let e = quod_expr::parse(s).unwrap();
        translate(&e, &v.iter().map(|x| Expr::sym(x)).collect::<Vec<_>>()).unwrap()
    }
    #[test]
    fn translates() {
        let t = tr("x^2 < 1 && x != 0", &["x"]);
        assert_eq!(t.names.len(), 1);
        // Abs is split into cases without new variables; a root gets a helper variable
        let t = tr("Abs[x - 1] < 2", &["x"]);
        assert_eq!(t.names.len(), 1);
        assert!(!t.f.has_quantifier());
        let t = tr("Sqrt[x] > x - 2", &["x"]);
        assert_eq!(t.names.len(), 2);
        let t = tr("1/x > 1", &["x"]);
        let s = to_expr(&t.f, &t.names).to_string();
        assert!(s.contains("!= 0") || s.contains("x > ") || s.contains("x^2"), "{s}");
        let t = tr("ForAll[y, x y^2 + 1 > 0]", &["x"]);
        assert!(t.f.has_quantifier());
        assert!(translate(&quod_expr::parse("Sin[x] > 0").unwrap(), &[]).is_err());
        assert!(translate(&quod_expr::parse("x + 1").unwrap(), &[]).is_err());
    }
}
