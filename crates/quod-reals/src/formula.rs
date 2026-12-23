//! Statements as formulas over polynomial sign conditions. Abs, Min, Max and Sign are removed
//! by exact case splits; roots and rational powers become new variables r with r^q = u and
//! r >= 0; fractions become polynomial conditions with the denominator nonzero. Each rewrite
//! keeps the domain: a statement is false where one of its expressions is undefined.
use crate::budget::{bad, spend, unsupported, Res};
use crate::ex;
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
    fn from_head(h: &str) -> Option<Rel> {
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
    /// Negation normal form followed by pulling quantifiers out (bound variables are unique).
    pub fn prenex(self) -> (Vec<(Q, usize)>, F) {
        fn go(f: F, pre: &mut Vec<(Q, usize)>) -> F {
            match f {
                F::Qu(q, x, b) => {
                    pre.push((q, x));
                    go(*b, pre)
                }
                F::And(v) => F::and(v.into_iter().map(|g| go(g, pre)).collect()),
                F::Or(v) => F::or(v.into_iter().map(|g| go(g, pre)).collect()),
                F::Not(g) => go(g.not(), pre),
                g => g,
            }
        }
        let mut pre = vec![];
        let m = go(self.nnf(), &mut pre);
        (pre, m)
    }
    fn nnf(self) -> F {
        match self {
            F::Not(f) => f.not().nnf_inner(),
            f => f.nnf_inner(),
        }
    }
    fn nnf_inner(self) -> F {
        match self {
            F::And(v) => F::and(v.into_iter().map(F::nnf).collect()),
            F::Or(v) => F::or(v.into_iter().map(F::nnf).collect()),
            F::Qu(q, x, f) => F::Qu(q, x, Box::new(f.nnf())),
            F::Not(f) => f.not().nnf(),
            f => f,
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
    pub fn size(&self) -> usize {
        match self {
            F::And(v) | F::Or(v) => 1 + v.iter().map(F::size).sum::<usize>(),
            F::Not(f) | F::Qu(_, _, f) => 1 + f.size(),
            _ => 1,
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
    /// u^(p/q) and friends: the expression it replaces.
    Aux(Expr),
}
/// The translation of a statement.
#[derive(Clone, Debug)]
pub struct Translated {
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
        self.names.iter().position(|n| n == s && true).filter(|&i| matches!(self.kinds[i], VarKind::User))
    }
}

struct Tr {
    names: Vec<Expr>,
    kinds: Vec<VarKind>,
    /// symbol -> index for free variables
    free: Vec<(Expr, usize)>,
    /// bound symbols, innermost last
    scope: Vec<(Expr, usize)>,
    /// pending aux definitions: (aux index, definition, variables it depends on)
    aux: Vec<(usize, F, Vec<usize>)>,
    /// pending domain conditions: (condition, variables)
    dom: Vec<(F, Vec<usize>)>,
    integers: Vec<usize>,
    notes: Vec<String>,
    /// cache: replaced expression -> aux index (so Sqrt[x] used twice is one variable)
    cache: Vec<(Expr, usize)>,
}
fn poly_vars(p: &Poly) -> Vec<usize> {
    (0..p.nvars()).filter(|&v| p.has_var(v)).collect()
}
fn fvars(f: &F) -> Vec<usize> {
    f.vars()
}

/// Translate a statement. `vars` lists the variables that will be solved for (others are
/// parameters); they get indices first, in order.
pub fn translate(e: &Expr, vars: &[Expr]) -> Res<Translated> {
    let mut t = Tr { names: vec![], kinds: vec![], free: vec![], scope: vec![], aux: vec![], dom: vec![], integers: vec![], notes: vec![], cache: vec![] };
    for v in vars {
        if v.as_sym().is_none() {
            return bad(format!("{v} is not a variable."));
        }
        t.var(v);
    }
    let f = t.formula(e)?;
    // Wrap what is left at the top: aux variables of free variables, and free domains.
    let f = t.close(f, &[])?;
    Ok(Translated { f, names: t.names, kinds: t.kinds, integers: t.integers, notes: t.notes })
}
impl Tr {
    fn var(&mut self, s: &Expr) -> usize {
        if let Some((_, i)) = self.scope.iter().rev().find(|(n, _)| n == s) {
            return *i;
        }
        if let Some((_, i)) = self.free.iter().find(|(n, _)| n == s) {
            return *i;
        }
        let i = self.names.len();
        self.names.push(s.clone());
        self.kinds.push(VarKind::User);
        self.free.push((s.clone(), i));
        i
    }
    fn fresh(&mut self, name: Expr, k: VarKind) -> usize {
        let i = self.names.len();
        self.names.push(name);
        self.kinds.push(k);
        i
    }
    /// Attach the pending aux definitions and domain conditions whose innermost variable is
    /// `bound` (or, with `bound` empty, everything left), quantified as `q`.
    fn close(&mut self, body: F, bound: &[usize]) -> Res<F> {
        let inside = |vs: &[usize], scope: &[(Expr, usize)]| -> bool {
            // true if no variable in vs is bound by an enclosing scope still open
            vs.iter().all(|v| !scope.iter().any(|(_, i)| i == v))
        };
        let mut f = body;
        // aux definitions first (innermost), newest first so nested roots nest correctly
        loop {
            let pos = self.aux.iter().rposition(|(_, _, d)| {
                if bound.is_empty() { true } else { d.iter().any(|v| bound.contains(v)) && inside(d, &self.scope) }
            });
            let Some(k) = pos else { break };
            let (r, def, _) = self.aux.remove(k);
            f = F::Qu(Q::Ex, r, Box::new(F::and(vec![def, f])));
        }
        let mut doms = vec![];
        let mut i = 0;
        while i < self.dom.len() {
            let d = &self.dom[i].1;
            if bound.is_empty() || d.iter().any(|v| bound.contains(v)) && inside(d, &self.scope) {
                doms.push(self.dom.remove(i).0);
            } else {
                i += 1;
            }
        }
        Ok(F::and(doms.into_iter().chain([f]).collect()))
    }
    fn formula(&mut self, e: &Expr) -> Res<F> {
        spend(4)?;
        if e.is_sym("True") {
            return Ok(F::T);
        }
        if e.is_sym("False") {
            return Ok(F::Fa);
        }
        let a = e.args();
        let h = e.head_name().unwrap_or("");
        Ok(match h {
            "And" | "List" => F::and(a.iter().map(|x| self.formula(x)).collect::<Res<_>>()?),
            "Or" => F::or(a.iter().map(|x| self.formula(x)).collect::<Res<_>>()?),
            "Not" if a.len() == 1 => self.formula(&a[0])?.not(),
            "Implies" if a.len() == 2 => F::or(vec![self.formula(&a[0])?.not(), self.formula(&a[1])?]),
            "Equivalent" if a.len() >= 2 => {
                let fs: Vec<F> = a.iter().map(|x| self.formula(x)).collect::<Res<_>>()?;
                F::or(vec![F::and(fs.clone()), F::and(fs.into_iter().map(F::not).collect())])
            }
            "Xor" if a.len() == 2 => {
                let (p, q) = (self.formula(&a[0])?, self.formula(&a[1])?);
                F::or(vec![F::and(vec![p.clone(), q.clone().not()]), F::and(vec![p.not(), q])])
            }
            "Equal" | "Less" | "LessEqual" | "Greater" | "GreaterEqual" if a.len() >= 2 => {
                let r = Rel::from_head(h).unwrap();
                F::and(a.windows(2).map(|w| self.relation(&w[0], &w[1], r)).collect::<Res<_>>()?)
            }
            "Unequal" if a.len() >= 2 => {
                let mut v = vec![];
                for i in 0..a.len() {
                    for j in i + 1..a.len() {
                        v.push(self.relation(&a[i], &a[j], Rel::Ne)?);
                    }
                }
                F::and(v)
            }
            "Inequality" if a.len() >= 3 && a.len() % 2 == 1 => {
                let mut v = vec![];
                for k in (0..a.len() - 2).step_by(2) {
                    let r = a[k + 1].as_sym().and_then(|s| Rel::from_head(s.name())).ok_or_else(|| crate::budget::Refusal {
                        kind: crate::budget::Kind::BadInput,
                        reason: format!("{} is not a comparison.", a[k + 1]),
                        hint: None,
                    })?;
                    v.push(self.relation(&a[k], &a[k + 2], r)?);
                }
                F::and(v)
            }
            "ForAll" | "Exists" if (2..=3).contains(&a.len()) => {
                let q = if h == "ForAll" { Q::All } else { Q::Ex };
                let xs: Vec<Expr> = a[0].args_of("List").map_or(vec![a[0].clone()], |v| v.to_vec());
                let mut idx = vec![];
                for x in &xs {
                    if x.as_sym().is_none() {
                        return bad(format!("{x} cannot be quantified: it is not a variable."));
                    }
                    let i = self.fresh(x.clone(), VarKind::User);
                    self.scope.push((x.clone(), i));
                    idx.push(i);
                }
                let mut body = self.formula(&a[a.len() - 1])?;
                if a.len() == 3 {
                    let c = self.formula(&a[1])?;
                    body = if q == Q::All { F::or(vec![c.not(), body]) } else { F::and(vec![c, body]) };
                }
                for _ in &xs {
                    self.scope.pop();
                }
                // attach aux variables and domains of the bound variables, innermost first
                let mut f = body;
                for (k, &i) in idx.iter().enumerate().rev() {
                    self.scope.extend(xs[..k].iter().cloned().zip(idx[..k].iter().copied()));
                    let inner = self.close_one(f, i, q)?;
                    for _ in 0..k {
                        self.scope.pop();
                    }
                    f = F::Qu(q, i, Box::new(inner));
                }
                f
            }
            "Element" if a.len() == 2 => {
                let xs: Vec<Expr> = a[0].args_of("Alternatives").or(a[0].args_of("List")).map_or(vec![a[0].clone()], |v| v.to_vec());
                for x in xs {
                    if x.as_sym().is_none() {
                        return unsupported(format!("Membership of {x} in {} is not handled.", a[1]));
                    }
                    let i = self.var(&x);
                    match a[1].as_sym().map(|s| s.name()) {
                        Some("Reals") => {}
                        Some("Integers") => self.integers.push(i),
                        _ => return unsupported(format!("Only Reals and Integers are handled as domains here, not {}.", a[1])),
                    }
                }
                F::T
            }
            _ => {
                return match e.as_sym() {
                    Some(s) => bad(format!("{} is a symbol, not a true-or-false statement.", s.name())),
                    None => bad(format!("{e} is not a true-or-false statement.")),
                };
            }
        })
    }
    /// Domain and aux of one bound variable, quantified by q.
    fn close_one(&mut self, body: F, x: usize, q: Q) -> Res<F> {
        let mut f = body;
        loop {
            let pos = self.aux.iter().rposition(|(_, _, d)| d.contains(&x) && d.iter().all(|v| *v == x || !self.scope_after(*v, x)));
            let Some(k) = pos else { break };
            let (r, def, _) = self.aux.remove(k);
            f = F::Qu(Q::Ex, r, Box::new(F::and(vec![def, f])));
        }
        let mut doms = vec![];
        let mut i = 0;
        while i < self.dom.len() {
            if self.dom[i].1.contains(&x) {
                doms.push(self.dom.remove(i).0);
            } else {
                i += 1;
            }
        }
        let d = F::and(doms);
        Ok(if q == Q::Ex { F::and(vec![d, f]) } else { F::or(vec![d.not(), f]) })
    }
    /// Is variable v bound inside the scope of x (so it would escape)? Indices grow inward.
    fn scope_after(&self, v: usize, x: usize) -> bool {
        v > x && matches!(self.kinds[v], VarKind::User) && !self.free.iter().any(|(_, i)| *i == v)
    }
    fn relation(&mut self, a: &Expr, b: &Expr, r: Rel) -> Res<F> {
        let d = ex::sub(a, b);
        self.atom(&d, r)
    }
    /// e rel 0, after splitting Abs, Min, Max and Sign into cases.
    fn atom(&mut self, e: &Expr, r: Rel) -> Res<F> {
        spend(8)?;
        let mut found: Option<Expr> = None;
        e.any(&mut |t| {
            if found.is_none() && matches!(t.head_name(), Some("Abs" | "Min" | "Max" | "Sign" | "Clip")) && !t.args().is_empty() {
                // innermost first: only take it if no argument contains another one
                let inner = t.args().iter().any(|x| x.any(&mut |u| matches!(u.head_name(), Some("Abs" | "Min" | "Max" | "Sign"))));
                if !inner {
                    found = Some(t.clone());
                }
            }
            false
        });
        let Some(t) = found else { return self.poly_atom(e, r) };
        let a = t.args();
        let sub = |to: &Expr| e.subst_raw(&t, to);
        Ok(match (t.head_name().unwrap(), a) {
            ("Abs", [u]) => F::or(vec![
                F::and(vec![self.atom(u, Rel::Ge)?, self.atom(&sub(u), r)?]),
                F::and(vec![self.atom(u, Rel::Lt)?, self.atom(&sub(&ex::neg(u)), r)?]),
            ]),
            ("Sign", [u]) => F::or(vec![
                F::and(vec![self.atom(u, Rel::Gt)?, self.atom(&sub(&ex::int(1)), r)?]),
                F::and(vec![self.atom(u, Rel::Eq)?, self.atom(&sub(&ex::int(0)), r)?]),
                F::and(vec![self.atom(u, Rel::Lt)?, self.atom(&sub(&ex::int(-1)), r)?]),
            ]),
            ("Max" | "Min", _) => {
                let a: Vec<Expr> = a.iter().flat_map(|x| x.args_of("List").map_or(vec![x.clone()], |v| v.to_vec())).collect();
                if a.is_empty() {
                    return bad("Min and Max need at least one argument.");
                }
                let big = t.head_name() == Some("Max");
                let mut cases = vec![];
                // the k-th argument is the extreme one (ties go to the first)
                for k in 0..a.len() {
                    let mut c = vec![];
                    for j in 0..a.len() {
                        if j == k {
                            continue;
                        }
                        let d = ex::sub(&a[k], &a[j]);
                        let rel = match (big, j < k) {
                            (true, true) => Rel::Gt,
                            (true, false) => Rel::Ge,
                            (false, true) => Rel::Lt,
                            (false, false) => Rel::Le,
                        };
                        c.push(self.atom(&d, rel)?);
                    }
                    c.push(self.atom(&sub(&a[k]), r)?);
                    cases.push(F::and(c));
                }
                F::or(cases)
            }
            ("Clip", [u]) => {
                let one = ex::int(1);
                F::or(vec![
                    F::and(vec![self.atom(&ex::add(vec![u.clone(), one.clone()]), Rel::Lt)?, self.atom(&sub(&ex::int(-1)), r)?]),
                    F::and(vec![self.atom(&ex::sub(u, &one), Rel::Gt)?, self.atom(&sub(&one), r)?]),
                    F::and(vec![self.atom(&ex::add(vec![u.clone(), one.clone()]), Rel::Ge)?, self.atom(&ex::sub(u, &one), Rel::Le)?, self.atom(&sub(u), r)?]),
                ])
            }
            _ => return bad(format!("{t} has the wrong number of arguments.")),
        })
    }
    fn poly_atom(&mut self, e: &Expr, r: Rel) -> Res<F> {
        let (n, d) = self.term(e)?;
        Ok(match r {
            Rel::Eq | Rel::Ne => F::atom(n, r),
            _ => F::atom(n.mul(&d), r),
        })
    }
    fn domain(&mut self, f: F) {
        let vs = fvars(&f);
        if f == F::T {
            return;
        }
        // a condition on a helper variable belongs inside that helper's scope: attach it to
        // the definition of the newest helper it mentions (helpers are unique, so this is
        // the same as requiring it outside)
        if let Some(k) = self.aux.iter().rposition(|(r, _, _)| vs.contains(r)) {
            let def = std::mem::replace(&mut self.aux[k].1, F::T);
            self.aux[k].1 = F::and(vec![def, f]);
            return;
        }
        if !self.dom.iter().any(|(g, _)| g == &f) {
            self.dom.push((f, vs));
        }
    }
    /// A rational function N/D in the variables, recording domain conditions.
    fn term(&mut self, e: &Expr) -> Res<(Poly, Poly)> {
        spend(4)?;
        let one = Poly::one();
        match &**e {
            Node::Int(n) => return Ok((Poly::constant(Rat::from(n.clone())), one)),
            Node::Rat(r) => return Ok((Poly::constant(r.clone()), one)),
            Node::Dec(r, _) => return Ok((Poly::constant(r.clone()), one)),
            Node::Real(x) => {
                let r = Rat::parse(&format!("{x}")).filter(|_| x.is_finite());
                let Some(r) = r else { return bad("This number is not finite.") };
                self.notes.push(format!("read the decimal {x} as the exact number {r}"));
                return Ok((Poly::constant(r), one));
            }
            Node::Str(_) => return bad("Text cannot be compared with numbers."),
            Node::Sym(s) => {
                return match s.name() {
                    "Pi" | "E" | "EulerGamma" | "Catalan" => unsupported(format!(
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
                Some(k) if (1..=64).contains(&k) && k % 2 == 1 => self.root(x, k as u32, 1, true, e),
                Some(k) if (2..=64).contains(&k) => self.root(x, k as u32, 1, false, e),
                _ => bad(format!("Surd needs a positive integer index, not {k}.")),
            },
            ("Power", [b, x]) => {
                let folded = numeric(x).map(Expr::rat);
                let x = folded.as_ref().unwrap_or(x);
                if let Some(k) = x.as_i64() {
                    if k.unsigned_abs() > 10_000 {
                        return unsupported("Exponents this large are not handled.");
                    }
                    let (n, d) = self.term(b)?;
                    if k >= 0 {
                        return Ok((n.pow(k as u32), d.pow(k as u32)));
                    }
                    self.domain(F::atom(n.clone(), Rel::Ne));
                    let k = (-k) as u32;
                    return reduce(d.pow(k), n.pow(k));
                }
                if let Some(r) = x.as_rat() {
                    let q = r.den().to_u64().filter(|q| *q <= 64);
                    let p = r.num().to_i64().filter(|p| p.unsigned_abs() <= 1000);
                    if let (Some(q), Some(p)) = (q, p) {
                        return self.root(b, q as u32, p, false, e);
                    }
                }
                if x.contains(&Expr::sym("I")) || b.is_sym("E") || !x.variables().is_empty() || x.is_number() {
                    return unsupported(format!("{e} is not an algebraic expression of the variables, so exact real reasoning does not cover it."));
                }
                unsupported(format!("The power {e} is not handled."))
            }
            (h, _) => unsupported(format!(
                "{h} is not algebraic, so exact real reasoning does not cover it (polynomials, fractions, roots, Abs, Min and Max are)."
            )),
        }
    }
    /// b^(p/q) through a new variable r with r^q = b (r >= 0 unless the root is the real odd
    /// root). Principal roots need b >= 0.
    fn root(&mut self, b: &Expr, q: u32, p: i64, odd_real: bool, whole: &Expr) -> Res<(Poly, Poly)> {
        let (n, d) = self.term(b)?;
        let key = ex::call("Surd", vec![b.clone(), ex::int(q as i64), Expr::bool(odd_real)]);
        let r = match self.cache.iter().find(|(k, _)| *k == key) {
            Some((_, r)) => *r,
            None => {
                let r = self.fresh(whole.clone(), VarKind::Aux(whole.clone()));
                self.cache.push((key, r));
                let rv = Poly::var(r);
                let def = F::atom(rv.pow(q).mul(&d).sub(&n), Rel::Eq);
                let def = if odd_real { def } else { F::and(vec![def, F::atom(rv.clone(), Rel::Ge)]) };
                let mut deps = poly_vars(&n);
                deps.extend(poly_vars(&d));
                // through helpers to the user variables they depend on
                let more: Vec<usize> = self.aux.iter().filter(|(a, _, _)| deps.contains(a)).flat_map(|(_, _, d)| d.clone()).collect();
                deps.extend(more);
                deps.sort();
                deps.dedup();
                if !odd_real {
                    self.domain(F::atom(n.mul(&d), Rel::Ge));
                }
                self.aux.push((r, def, deps));
                r
            }
        };
        let rv = Poly::var(r);
        if p >= 0 {
            Ok((rv.pow(p as u32), Poly::one()))
        } else {
            self.domain(F::atom(n, Rel::Ne));
            Ok((Poly::one(), rv.pow((-p) as u32)))
        }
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

/// Coefficients (lowest degree first) of a polynomial expression in one variable x.
pub fn univariate_coeffs(e: &Expr, x: &Expr) -> Res<Vec<Rat>> {
    let t = translate(&ex::call("Equal", vec![e.clone(), ex::int(0)]), std::slice::from_ref(x))?;
    if t.names.len() > 1 {
        return bad(format!("{e} is not a polynomial in {x} alone."));
    }
    let mut a = vec![];
    t.f.atoms(&mut a);
    match a.first() {
        Some(p) => p.univariate(0).ok_or_else(|| crate::budget::Refusal { kind: crate::budget::Kind::BadInput, reason: "not univariate".into(), hint: None }),
        None => bad(format!("{e} is constant.")),
    }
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
        let t = tr("Abs[x - 1] < 2", &["x"]);
        assert!(matches!(t.f, F::Or(_)));
        let t = tr("Sqrt[x] > x - 2", &["x"]);
        assert_eq!(t.names.len(), 2);
        assert!(matches!(t.f, F::And(_)), "{:?}", t.f);
        let t = tr("1/x > 1", &["x"]);
        let s = to_expr(&t.f, &t.names).to_string();
        assert!(s.contains("!= 0") || s.contains("x > ") || s.contains("x^2"), "{s}");
        let t = tr("ForAll[y, x y^2 + 1 > 0]", &["x"]);
        assert!(t.f.has_quantifier());
        assert!(translate(&quod_expr::parse("Sin[x] > 0").unwrap(), &[]).is_err());
        assert!(translate(&quod_expr::parse("x + 1").unwrap(), &[]).is_err());
    }
}
