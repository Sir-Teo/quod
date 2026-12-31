//! Shows that a list of solutions misses none.
//!
//! From the equations follow others, step by step, until they name the unknowns: `x = 3`, or `x = pi/6 + 2 pi n` for some
//! whole number `n`. Each step says "if this is so, then one of these is so" and may allow too much, never too little. In the
//! end every place that is left is in the list, or is no solution: an equation has another value or none there, or a
//! relation fails. How the list was found is not asked. Its values serve as guesses for roots, which are then divided out.
use super::*;

/// The numbers among which solutions are sought.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Domain {
    Complexes,
    Reals,
    Rationals,
    Integers,
}
pub(crate) struct Question<'a> {
    /// Each is to be 0.
    pub eqs: &'a [Expr],
    /// Relations such as `x > 0` and `x != 1`.
    pub limits: &'a [Expr],
    pub vars: &'a [Expr],
    /// For each solution the variables and their values. A variable that is not named is free.
    pub list: Vec<Vec<(Expr, Expr)>>,
    pub dom: Domain,
    /// What the answer is said to need.
    pub given: &'a [Expr],
}
/// What is left to be shown at some point: that no place where all of `eqs` are 0 is missing.
#[derive(Clone)]
struct Left {
    eqs: Vec<Expr>,
    at: Vec<(Expr, Expr)>,
}
enum Plan {
    /// There is no such place.
    Never,
    /// Every unknown has its value or is free.
    Named,
    Split(Vec<Left>),
}
pub(crate) const WHOLE: &str = "\u{1}n";
const MEMBER: &str = "\u{1}c";
/// A sum of products with whole coefficients: numbers that `whole_turns` and `is_whole` know.
fn whole(k: usize) -> Expr {
    Expr::sym(&format!("{WHOLE}{k}"))
}
fn sum(v: Vec<Expr>) -> Expr {
    Expr::call("Plus", v)
}
fn times(v: Vec<Expr>) -> Expr {
    Expr::call("Times", v)
}
fn less(a: &Expr, b: &Expr) -> Expr {
    sum(vec![a.clone(), times(vec![Expr::from(-1), b.clone()])])
}
/// Is `e` a quotient of polynomials in `xs`? Then what holds for real values holds for complex ones too.
fn rational(e: &Expr, xs: &[Expr]) -> bool {
    if xs.contains(e) || !xs.iter().any(|x| e.contains(x)) {
        return true;
    }
    match (e.head_name(), e.args()) {
        (Some("Plus" | "Times" | "Minus" | "Subtract" | "Divide"), a) => a.iter().all(|t| rational(t, xs)),
        (Some("Power"), [b, n]) => rational(b, xs) && n.as_i64().is_some(),
        _ => false,
    }
}

impl Norm {
    fn is_whole(&self, i: usize) -> bool {
        matches!(&self.k[i].kind, Kind::Symbol(s) if s.starts_with(WHOLE))
    }
    /// Is `c key` an even multiple of pi, times whole numbers?
    pub(super) fn whole_turns(&self, key: &Frac, c: &Rat) -> bool {
        let Some((m, _)) = key.n.lead().filter(|_| key.d.is_one() && key.n.len() == 1) else { return false };
        let pi = |i: usize| matches!(&self.k[i].kind, Kind::Symbol(s) if s == "Pi");
        let used = || m.iter().enumerate().filter(|(_, e)| **e > 0);
        (c * &Rat::frac(1, 2)).is_int() && used().filter(|(i, e)| pi(*i) && **e == 1).count() == 1 && used().count() > 1 && used().all(|(i, _)| pi(i) || self.is_whole(i))
    }
    /// Which kernels depend on one of `xs`?
    fn unknown(&self, xs: &[Expr]) -> Vec<bool> {
        let mut v: Vec<bool> = vec![];
        for k in &self.k {
            let of = |u: &Frac| (0..v.len()).any(|i| v[i] && (u.n.has_var(i) || u.d.has_var(i)));
            let is = match &k.kind {
                Kind::Symbol(s) => xs.iter().any(|x| x.is_sym(s)),
                Kind::Imag => false,
                Kind::Exp(u) | Kind::Sin(u) | Kind::Root(u) | Kind::Abs(u) => of(u),
                Kind::Cos => v[v.len() - 1],
                Kind::Fn(_, a) => a.iter().any(of),
            };
            v.push(is);
        }
        v
    }
    fn expr_of(&self, u: &Frac) -> Option<Expr> {
        let n = self.poly_expr(&u.n)?;
        Some(if u.d.is_one() { n } else { times(vec![n, Expr::call("Power", vec![self.poly_expr(&u.d)?, Expr::from(-1)])]) })
    }
    fn poly_expr(&self, p: &Poly) -> Option<Expr> {
        let mut v = vec![];
        for (m, c) in p.terms() {
            let mut t = vec![Expr::rat(c.clone())];
            for (i, e) in m.iter().enumerate().filter(|(_, e)| **e > 0) {
                t.push(Expr::call("Power", vec![self.kernel_expr(i)?, Expr::from(*e as i64)]));
            }
            v.push(times(t));
        }
        Some(sum(v))
    }
    fn kernel_expr(&self, i: usize) -> Option<Expr> {
        let k = &self.k[i];
        let part = |u: &Frac| Some(times(vec![Expr::frac(1, k.l), self.expr_of(u)?]));
        Some(match &k.kind {
            Kind::Symbol(s) => Expr::sym(s),
            Kind::Imag => Expr::sym("I"),
            Kind::Exp(u) => Expr::call("Power", vec![Expr::sym("E"), part(u)?]),
            Kind::Sin(u) => Expr::call("Sin", vec![part(u)?]),
            Kind::Cos => {
                let Kernel { kind: Kind::Sin(u), l, .. } = &self.k[i - 1] else { return None };
                Expr::call("Cos", vec![times(vec![Expr::frac(1, *l), self.expr_of(u)?])])
            }
            Kind::Root(u) => Expr::call("Power", vec![self.expr_of(u)?, Expr::frac(1, k.l)]),
            Kind::Abs(u) => Expr::call("Abs", vec![self.expr_of(u)?]),
            Kind::Fn(h, a) if h.chars().all(|c| c.is_alphanumeric()) => Expr::call(h, a.iter().map(|u| self.expr_of(u)).collect::<Option<_>>()?),
            Kind::Fn(..) => return None,
        })
    }
    /// `p` with a value in the place of kernel `i`.
    fn put(&self, p: &[Frac], v: &Frac) -> R<Frac> {
        p.iter().rev().try_fold(int(0), |s, c| self.add(&self.mul(&s, v)?, c))
    }
    fn fracs(p: &Poly, i: usize) -> Vec<Frac> {
        p.coeffs(i).into_iter().map(|n| Frac { n, d: Poly::one() }).collect()
    }
    /// Certainly not a real number, whatever its names stand for?
    fn unreal(&self, u: &Frac) -> bool {
        self.fixed(u) && self.value(u, 300).is_some_and(|v| v.im.is_some_and(|b| !b.contains_zero()))
    }
    /// The roots of a polynomial with these coefficients, lowest first. `real`: only the real ones. The guesses are divided
    /// out first. `None`: some roots are not known.
    fn all_roots(&mut self, mut c: Vec<Frac>, guesses: &[Frac], real: bool) -> R<Vec<Frac>> {
        let mut out: Vec<Frac> = vec![];
        while c.len() > 1 && self.is_zero(&c[0])? {
            c.remove(0);
            if out.is_empty() {
                out.push(int(0));
            }
        }
        for g in guesses {
            while c.len() > 2 && self.is_zero(&self.put(&c, g)?)? {
                // Division by x - g
                let mut q = vec![c[c.len() - 1].clone()];
                for a in c[1..c.len() - 1].iter().rev() {
                    q.push(self.add(a, &self.mul(q.last().unwrap(), g)?)?);
                }
                q.reverse();
                c = q;
                if !out.iter().any(|o| self.same(o, g).unwrap_or(false)) {
                    out.push(g.clone());
                }
            }
        }
        let n = c.len() - 1;
        if n == 0 {
            return Ok(out);
        }
        if real && n % 2 == 0 && c.iter().skip(1).step_by(2).all(|a| a.n.is_zero()) {
            // Even powers with coefficients of one sign
            let s = |f: &dyn Fn(&Frac) -> u8| c.iter().step_by(2).all(|a| f(a) > 0) && f(&c[0]) == 2;
            if s(&|a| self.sign(a)) || s(&|a| self.sign(&self.neg(a))) {
                return Ok(out);
            }
        }
        match n {
            1 => out.push(self.neg(&self.div(&c[0], &c[1])?)),
            2 => {
                let four = self.mul(&int(4), &self.mul(&c[2], &c[0])?)?;
                let disc = self.sub(&self.mul(&c[1], &c[1])?, &four)?;
                if real && c.iter().all(|a| self.real(a)) && self.sign(&self.neg(&disc)) == 2 {
                    return Ok(out);
                }
                let r = self.pow_rat(&disc, &Rat::frac(1, 2))?;
                let k = self.inv(&self.mul(&int(2), &c[2])?)?;
                for r in [r.clone(), self.neg(&r)] {
                    out.push(self.mul(&k, &self.sub(&r, &c[1])?)?);
                }
            }
            // a x^n + c with an odd n has one real root
            _ if real && n % 2 == 1 && c[1..n].iter().all(|a| a.n.is_zero()) => {
                let v = self.neg(&self.div(&c[0], &c[n])?);
                let part = Rat::frac(1, n as i64);
                let m = self.neg(&v);
                match (self.sign(&v), self.sign(&m)) {
                    (0, 0) => return Err(Stop::Unknown),
                    (0, _) => {
                        let r = self.pow_rat(&m, &part)?;
                        out.push(self.neg(&r));
                    }
                    _ => out.push(self.pow_rat(&v, &part)?),
                }
            }
            _ => return Err(Stop::Unknown),
        }
        Ok(out)
    }
}

struct Search<'a> {
    q: &'a Question<'a>,
    /// The solutions with a name for the whole number in a family.
    list: Vec<Vec<(Expr, Expr)>>,
    left: usize,
    /// How many whole numbers have got a name.
    named: usize,
    used: Vec<Expr>,
}
/// The angles in x.
fn angles(e: &Expr, x: &Expr, out: &mut Vec<Expr>) {
    if let (Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc"), [u]) = (e.head_name(), e.args()) {
        if u.contains(x) && !out.contains(u) {
            out.push(u.clone());
        }
    }
    e.args().iter().for_each(|a| angles(a, x, out));
}
type Turned = (Vec<Expr>, Vec<Expr>, Vec<Vec<(Expr, Expr)>>);
/// The question for the angle `a x + b` in the place of `x`: `sin(3x + 1) = 1/2` is no harder than `sin x = 1/2`. The real
/// numbers go to the real numbers. Nothing if the angle is `x` itself.
fn straight(q: &Question) -> Option<Turned> {
    let ([x], Domain::Reals) = (q.vars, q.dom) else { return None };
    let mut us = vec![];
    q.eqs.iter().for_each(|e| angles(e, x, &mut us));
    if us.is_empty() || us.len() > 8 || q.given.iter().any(|c| c.contains(x)) {
        return None;
    }
    let line = |u: &Expr| {
        let at = |v: i64| u.subst_raw(x, &Expr::from(v));
        attempt(|n| {
            let (b, u) = (n.norm(&at(0))?, n.norm(u)?);
            let a = n.norm(&less(&at(1), &at(0)))?.constant().filter(|a| !a.is_zero()).ok_or(Stop::Unknown)?;
            let y = n.norm(x)?;
            let d = n.sub(&u, &n.add(&n.mul(&con(a.clone()), &y)?, &b)?)?;
            Ok((n.real(&b) && n.is_zero(&d)?).then_some(a))
        }).ok()?.0.map(|a| (a, at(0)))
    };
    let (a, b) = us.iter().map(line).collect::<Option<Vec<_>>>()?.into_iter().min_by(|p, q| p.0.abs().cmp(&q.0.abs()))?;
    if a.is_one() && attempt(|n| { let b = n.norm(&b)?; n.is_zero(&b) }).ok()?.0 {
        return None;
    }
    let back = times(vec![Expr::rat(a.recip()), less(x, &b)]);
    let to = |v: &Vec<(Expr, Expr)>| v.iter().map(|(x, v)| (x.clone(), sum(vec![times(vec![Expr::rat(a.clone()), v.clone()]), b.clone()]))).collect();
    let all = |v: &[Expr]| v.iter().map(|e| e.subst_raw(x, &back)).collect();
    Some((all(q.eqs), all(q.limits), q.list.iter().map(to).collect()))
}
/// Proves that the list misses nothing. Returns the conditions among `given` that this rests on.
pub(crate) fn every_solution(q: &Question) -> Option<Vec<Expr>> {
    if q.dom == Domain::Complexes && !q.eqs.iter().all(|e| rational(e, q.vars)) {
        return None;
    }
    let (c1, m) = (Expr::call("C", vec![Expr::from(1)]), Expr::sym(MEMBER));
    if q.given.iter().any(|c| c.contains(&c1)) {
        return None; // the list means some members of its families only
    }
    if let Some((eqs, limits, list)) = straight(q) {
        return every_solution(&Question { eqs: &eqs, limits: &limits, list, ..*q });
    }
    let list = q.list.iter().map(|s| s.iter().map(|(x, v)| (x.clone(), v.subst_raw(&c1, &m))).collect()).collect();
    let mut s = Search { q, list, left: 400, named: 0, used: vec![] };
    s.close(Left { eqs: q.eqs.to_vec(), at: vec![] }, 0).then_some(s.used)
}
impl Search<'_> {
    fn close(&mut self, st: Left, depth: usize) -> bool {
        if self.left == 0 || depth > 60 || !quod_num::work::spend(2000) {
            return false;
        }
        self.left -= 1;
        let named = self.named;
        let Ok(((plan, used, named), _)) = attempt(|n| {
            let (mut used, mut named) = (vec![], named);
            let p = self.plan(n, &st, &mut used, &mut named)?;
            Ok((p, used, named))
        }) else { return false };
        self.named = named;
        self.rely(used);
        match plan {
            Plan::Never => true,
            Plan::Named => self.settled(&st),
            Plan::Split(v) => v.into_iter().all(|s| self.close(s, depth + 1)),
        }
    }
    fn rely(&mut self, used: Vec<Expr>) {
        for c in used {
            if !self.used.contains(&c) {
                self.used.push(c);
            }
        }
    }
    /// Never 0, by itself or because the answer is said to need that. The checker's names stand for real numbers, so
    /// `x^2 + 1` counts as never 0 there, which is wrong for an unknown that may be complex.
    fn nonzero(&self, n: &mut Norm, u: &Frac, used: &mut Vec<Expr>) -> R<bool> {
        let free = |n: &Norm, p: &Poly| self.q.dom != Domain::Complexes || !n.unknown(self.q.vars).iter().enumerate().any(|(i, has)| *has && p.has_var(i));
        let u = &Frac { n: u.n.clone(), d: Poly::one() };
        if free(n, &u.n) && n.never_zero(u) {
            return Ok(true);
        }
        if n.is_zero(u)? {
            return Ok(false);
        }
        let mut p = u.n.clone();
        for c in self.q.given {
            let (Some("Unequal" | "Less" | "Greater"), [a, b]) = (c.head_name(), c.args()) else { continue };
            let g = match n.norm(&less(a, b)) {
                Err(Stop::Restart) => return Err(Stop::Restart),
                Ok(g) if g.n.as_constant().is_none() => g.n,
                _ => continue,
            };
            while let Some(r) = p.try_div(&g) {
                p = r;
                if !used.contains(c) {
                    used.push(c.clone());
                }
                if free(n, &p) && n.never_zero(&Frac { n: p.clone(), d: Poly::one() }) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
    /// The values that `e` takes at the solutions of the list, as guesses.
    fn guesses(&self, n: &mut Norm, e: &Expr, xs: &[Expr]) -> R<Vec<Frac>> {
        let mut out: Vec<Frac> = vec![];
        // Two numbers that differ in their first digits are not the same; only the others are compared exactly.
        let mut near: Vec<Option<Val>> = vec![];
        for s in &self.list {
            let family = s.iter().any(|t| t.1.contains(&Expr::sym(MEMBER)));
            for m in 0..if family { 4 } else { 1 } {
                let v = s.iter().fold(e.clone(), |e, (x, v)| e.subst_raw(x, &v.subst_raw(&Expr::sym(MEMBER), &Expr::from([0, 1, 2, -1][m as usize]))));
                if xs.iter().any(|x| v.contains(x)) {
                    continue;
                }
                match n.norm(&v) {
                    Ok(v) => {
                        let at = n.value(&v, 200);
                        let apart = |o: &Option<Val>| matches!((o, &at), (Some(a), Some(b)) if a.differs(b));
                        if !out.iter().zip(&near).any(|(o, a)| !apart(a) && n.same(o, &v).unwrap_or(false)) {
                            out.push(v);
                            near.push(at);
                        }
                    }
                    Err(Stop::Restart) => return Err(Stop::Restart),
                    Err(_) => {}
                }
            }
        }
        Ok(out)
    }

    /// One step.
    fn plan(&self, n: &mut Norm, st: &Left, used: &mut Vec<Expr>, named: &mut usize) -> R<Plan> {
        let xs: Vec<Expr> = self.q.vars.iter().filter(|x| !st.at.iter().any(|t| t.0 == **x)).cloned().collect();
        let real = self.q.dom != Domain::Complexes;
        let mut ps: Vec<(Expr, Poly)> = vec![];
        for e in &st.eqs {
            let u = match n.norm(e) {
                Err(Stop::Undefined) => return Ok(Plan::Never),
                u => u?,
            };
            let u = Frac { n: n.without_hidden(&u.n), d: u.d };
            if u.n.is_zero() {
                continue;
            }
            if self.nonzero(n, &u, used)? || real && n.unreal(&u) {
                return Ok(Plan::Never);
            }
            let has = n.unknown(&xs);
            // A relation between parameters is left out: that allows more.
            if (0..has.len()).any(|i| has[i] && u.n.has_var(i)) {
                if (0..has.len()).any(|i| has[i] && (u.n.has_var(i) || u.d.has_var(i)) && n.k[i].is.edge) {
                    return Err(Stop::Unknown);
                }
                ps.push((e.clone(), u.n));
            }
        }
        if ps.is_empty() {
            return Ok(Plan::Named);
        }
        let has = n.unknown(&xs);
        let kernels = |p: &Poly| (0..has.len().min(p.nvars())).filter(|i| has[*i] && p.has_var(*i)).collect::<Vec<usize>>();
        let symbol = |n: &Norm, i: usize| matches!(n.k[i].kind, Kind::Symbol(_));
        // Without `k`, and with other equations in its place
        let others = |k: usize| ps.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, p)| p.0.clone()).collect::<Vec<Expr>>();
        let instead = |k: usize, new: Vec<Vec<Expr>>| Plan::Split(new.into_iter().map(|v| Left { eqs: [others(k), v].concat(), at: st.at.clone() }).collect());
        let assign = |k: usize, x: &Expr, v: Expr| Left {
            eqs: others(k).iter().map(|e| e.subst_raw(x, &v)).collect(),
            at: st.at.iter().map(|(y, w)| (y.clone(), w.subst_raw(x, &v))).chain([(x.clone(), v.clone())]).collect(),
        };
        // Is the kernel `i` the only one in `p` that depends on the unknown it is?
        let alone = |n: &Norm, p: &Poly, i: usize| {
            let Kind::Symbol(s) = &n.k[i].kind else { return false };
            let deep = n.unknown(&[Expr::sym(s)]);
            kernels(p).iter().all(|j| *j == i || !deep[*j])
        };
        // a x + b with an `a` that is not 0. One that needs no condition for that comes first: the answer may not need it either.
        for free in [true, false] {
            for (k, (_, p)) in ps.iter().enumerate() {
                for i in kernels(p) {
                    if !symbol(n, i) || p.degree(i) != 1 || !alone(n, p, i) {
                        continue;
                    }
                    let c = Norm::fracs(p, i);
                    let mut needs = vec![];
                    if kernels(&c[1].n).is_empty() && self.nonzero(n, &c[1], &mut needs)? && (!free || needs.is_empty()) {
                        let v = n.neg(&n.div(&c[0], &c[1])?);
                        let (x, v) = (n.kernel_expr(i).ok_or(Stop::Unknown)?, n.expr_of(&v).ok_or(Stop::Unknown)?);
                        used.extend(needs);
                        return Ok(Plan::Split(vec![assign(k, &x, v)]));
                    }
                }
            }
        }
        // A product vanishes with one of its factors.
        for (k, (_, p)) in ps.iter().enumerate() {
            let (c, fs) = quod_poly::factor(p);
            if fs.len() < 2 && fs.first().is_none_or(|f| f.1 < 2) {
                continue;
            }
            // Trust is good, multiplying is better.
            let mut all = Poly::constant(c);
            for (f, e) in &fs {
                all = n.pm(&all, &n.poly_pow(f, *e)?)?;
            }
            if all != *p {
                return Err(Stop::Unknown);
            }
            let mut new = vec![];
            for (f, _) in fs {
                let u = Frac { n: f, d: Poly::one() };
                if !self.nonzero(n, &u, used)? {
                    if kernels(&u.n).is_empty() {
                        return Err(Stop::Unknown);
                    }
                    new.push(vec![n.expr_of(&u).ok_or(Stop::Unknown)?]);
                }
            }
            return Ok(instead(k, new));
        }
        // One kernel is all there is: its value is one of the roots.
        for (k, (_, p)) in ps.iter().enumerate() {
            let ks = kernels(p);
            let trig = match ks[..] {
                [i] if matches!(n.k[i].kind, Kind::Sin(_)) => Some(i),
                [i] if matches!(n.k[i].kind, Kind::Cos) => Some(i - 1),
                [i, j] if j == i + 1 && matches!(n.k[i].kind, Kind::Sin(_)) => Some(i),
                _ => None,
            };
            if let Some(i) = trig {
                return Ok(instead(k, self.angle(n, p, i, &xs, used, named)?));
            }
            let [i] = ks[..] else { continue };
            let name = n.kernel_expr(i).ok_or(Stop::Unknown)?;
            let guesses = self.guesses(n, &name, &xs)?;
            let c = Norm::fracs(p, i);
            if !self.nonzero(n, &c[c.len() - 1], used)? {
                // For the parameters where the first coefficient is 0 the equation is another one.
                continue;
            }
            let is_real = real && n.k[i].is.real;
            let roots = n.all_roots(c, &guesses, is_real)?;
            let mut new = vec![];
            for v in roots {
                if is_real && n.unreal(&v) {
                    continue;
                }
                new.extend(self.inverse(n, i, &v)?);
            }
            return Ok(instead(k, new.into_iter().map(|e| vec![e]).collect()));
        }
        // |u| is u or -u
        for (k, (_, p)) in ps.iter().enumerate() {
            for i in kernels(p) {
                if let Kind::Abs(u) = n.k[i].kind.clone() {
                    let c = Norm::fracs(p, i);
                    let sides = [n.put(&c, &u)?, n.put(&c, &n.neg(&u))?];
                    return Ok(instead(k, sides.iter().map(|s| Some(vec![n.expr_of(s)?])).collect::<Option<_>>().ok_or(Stop::Unknown)?));
                }
            }
        }
        // t^l = u for t = u^(1/l): both this and p vanish, so every combination of them does.
        for (k, (_, p)) in ps.iter().enumerate() {
            if let Some(i) = kernels(p).into_iter().rev().find(|i| matches!(n.k[*i].kind, Kind::Root(_))) {
                let Kind::Root(u) = n.k[i].kind.clone() else { return Err(Stop::Unknown) };
                let l = n.k[i].l as u32;
                let r = n.pm(&Poly::var_pow(i, l), &u.d)?.sub(&u.n);
                let e = self.without(n, &r, p, i)?.ok_or(Stop::Unknown)?;
                return Ok(instead(k, vec![vec![n.poly_expr(&e).ok_or(Stop::Unknown)?]]));
            }
        }
        for (k, (_, p)) in ps.iter().enumerate() {
            if let Some(e) = self.logarithms(n, p, &kernels(p), used)? {
                return Ok(instead(k, vec![vec![e]]));
            }
            if let Some(v) = self.powers(n, p, &kernels(p), used)? {
                return Ok(instead(k, v));
            }
        }
        // Two equations without one of their unknowns
        let mut best: Option<(u32, usize, usize, usize)> = None;
        for i in (0..has.len()).filter(|i| has[*i] && symbol(n, *i)) {
            for j in 0..ps.len() {
                for k in 0..j {
                    let (a, b) = (&ps[j].1, &ps[k].1);
                    if a.has_var(i) && b.has_var(i) && kernels(a).iter().chain(&kernels(b)).all(|t| symbol(n, *t)) {
                        let size = a.degree(i) * b.degree(i) * 100 + (a.len() + b.len()) as u32;
                        if best.is_none_or(|b| size < b.0) {
                            best = Some((size, i, j, k));
                        }
                    }
                }
            }
        }
        if let Some((_, i, j, k)) = best {
            if let Some(r) = self.without(n, &ps[j].1, &ps[k].1, i)? {
                let e = n.poly_expr(&r.primitive().1).ok_or(Stop::Unknown)?;
                if !ps.iter().any(|p| p.0 == e || p.1.primitive().1 == r.primitive().1) {
                    return Ok(Plan::Split(vec![Left { eqs: ps.iter().map(|p| p.0.clone()).chain([e]).collect(), at: st.at.clone() }]));
                }
            }
        }
        // a x + b where `a` may be 0
        for (k, (_, p)) in ps.iter().enumerate() {
            for i in kernels(p) {
                if symbol(n, i) && p.degree(i) == 1 && alone(n, p, i) {
                    let c = Norm::fracs(p, i);
                    let v = n.neg(&n.div(&c[0], &c[1])?);
                    let e = |u: &Frac| n.expr_of(u).ok_or(Stop::Unknown);
                    let zero = Left { eqs: [others(k), vec![e(&c[0])?, e(&c[1])?]].concat(), at: st.at.clone() };
                    return Ok(Plan::Split(vec![zero, assign(k, &n.kernel_expr(i).ok_or(Stop::Unknown)?, e(&v)?)]));
                }
            }
        }
        Err(Stop::Unknown)
    }
    /// A combination of `f` and `g` without the kernel `i`, by dividing with a remainder again and again. `None` if they
    /// have a factor in common.
    fn without(&self, n: &Norm, f: &Poly, g: &Poly, i: usize) -> R<Option<Poly>> {
        let (mut f, mut g) = if f.degree(i) < g.degree(i) { (g.clone(), f.clone()) } else { (f.clone(), g.clone()) };
        while g.degree(i) > 0 {
            let (lc, d) = (g.lc(i), g.degree(i));
            let mut r = f;
            while !r.is_zero() && r.degree(i) >= d {
                let t = n.pm(&r.lc(i), &Poly::var_pow(i, r.degree(i) - d))?;
                r = n.pm(&lc, &r)?.sub(&n.pm(&t, &g)?);
            }
            // Relations of the other kernels: sin^2 = 1 - cos^2 and the like
            let r = if n.relation(i).is_some() { r } else { n.reduce_poly(&r)?.0 };
            if r.is_zero() {
                return Ok(None);
            }
            (f, g) = (g, r.primitive().1);
        }
        Ok(Some(n.reduce_poly(&g)?.0))
    }
    /// What follows for the argument of kernel `i` from its value.
    fn inverse(&self, n: &mut Norm, i: usize, v: &Frac) -> R<Vec<Expr>> {
        let l = n.k[i].l;
        let (u, w) = match n.k[i].kind.clone() {
            Kind::Symbol(_) => (var(i), v.clone()),
            Kind::Exp(u) if n.real(&u) => {
                if n.is_zero(v)? || n.unreal(v) || n.sign(&n.neg(v)) > 0 {
                    return Ok(vec![]);
                }
                let w = n.log(v)?;
                (u, n.mul(&w, &int(l))?)
            }
            Kind::Root(u) => (u, n.powi(v, l)?),
            Kind::Abs(u) => {
                if n.sign(&n.neg(v)) == 2 {
                    return Ok(vec![]);
                }
                let (u, w) = (n.expr_of(&u).ok_or(Stop::Unknown)?, n.expr_of(v).ok_or(Stop::Unknown)?);
                return Ok(vec![less(&u, &w), sum(vec![u, w])]);
            }
            Kind::Fn(h, a) if a.len() == 1 => {
                let u = a[0].clone();
                let w = match &h[..] {
                    "Log" => n.exp(v)?,
                    "ArcSin" => n.sincos(v)?.0,
                    "ArcTan" => {
                        let (s, c) = n.sincos(v)?;
                        n.div(&s, &c)?
                    }
                    "ArcSinh" | "ArcTanh" => {
                        let (p, m) = (n.exp(v)?, n.exp(&n.neg(v))?);
                        let s = n.sub(&p, &m)?;
                        let d = if h == "ArcSinh" { int(2) } else { n.add(&p, &m)? };
                        n.div(&s, &d)?
                    }
                    _ => return Err(Stop::Unknown),
                };
                (u, w)
            }
            _ => return Err(Stop::Unknown),
        };
        let d = n.sub(&u, &w)?;
        Ok(vec![n.expr_of(&d).ok_or(Stop::Unknown)?])
    }
    /// An equation `p = 0` in the sine `i` and the cosine `i + 1` of a real angle, solved for the angle. Any angle with the
    /// right sine and cosine will do as a start, so that one from the list is taken where there is one.
    fn angle(&self, n: &mut Norm, p: &Poly, i: usize, xs: &[Expr], used: &mut Vec<Expr>, named: &mut usize) -> R<Vec<Vec<Expr>>> {
        let (Kind::Sin(key), l) = (n.k[i].kind.clone(), n.k[i].l) else { return Err(Stop::Unknown) };
        if !n.real(&key) {
            return Err(Stop::Unknown);
        }
        let t = n.mul(&key, &con(Rat::frac(1, l)))?;
        let t = n.expr_of(&t).ok_or(Stop::Unknown)?;
        let guesses = self.guesses(n, &t, xs)?;
        let mut turn = |start: Vec<Expr>, half: i64| {
            *named += 1;
            let m = times(vec![Expr::from(-half), Expr::sym("Pi"), whole(*named)]);
            sum([vec![t.clone(), m], start.into_iter().map(|s| times(vec![Expr::from(-1), s])).collect()].concat())
        };
        let say = |n: &Norm, u: &Frac| n.expr_of(u).ok_or(Stop::Unknown);
        let pi = Expr::sym("Pi");
        let c = Norm::fracs(p, i);
        let b: Vec<Frac> = c.get(1).map_or(vec![], |b| Norm::fracs(&b.n, i + 1));
        let a = Norm::fracs(&c[0].n, i + 1);
        // b sin t + a cos t = 0 fixes the angle up to half turns.
        if let ([a0, a1], [b0]) = (&a[..], &b[..]) {
            if a0.n.is_zero() && (self.nonzero(n, a1, used)? || self.nonzero(n, b0, used)?) {
                for g in &guesses {
                    let (s, co) = n.sincos(g)?;
                    let r = n.add(&n.mul(b0, &s)?, &n.mul(a1, &co)?)?;
                    if n.is_zero(&r)? {
                        return Ok(vec![vec![turn(vec![say(n, g)?], 1)]]);
                    }
                }
                if !self.nonzero(n, b0, used)? {
                    return Err(Stop::Unknown);
                }
                let r = say(n, &n.neg(&n.div(a1, b0)?))?;
                return Ok(vec![vec![turn(vec![Expr::call("ArcTan", vec![r])], 1)]]);
            }
        }
        let sine = c.len() > 1 && a.len() < 2 && b.len() < 2;
        // The values of the sine alone, or of the cosine once the sine is gone: A + B s = 0 gives A^2 = (1 - c^2) B^2.
        let poly = if sine || c.len() < 2 { p.clone() } else {
            let (a, b) = (&c[0].n, &c[1].n);
            let one = Poly::one().sub(&Poly::var_pow(i + 1, 2));
            n.pm(a, a)?.sub(&n.pm(&one, &n.pm(b, b)?)?)
        };
        let j = if sine { i } else { i + 1 };
        let mut at = vec![];
        for g in &guesses {
            let (s, co) = n.sincos(g)?;
            at.push(if sine { s } else { co });
        }
        let cs = Norm::fracs(&poly, j);
        if poly.is_zero() || !self.nonzero(n, &cs[cs.len() - 1], used)? {
            return Err(Stop::Unknown);
        }
        let mut out = vec![];
        for v in n.all_roots(cs, &at, true)? {
            let beyond = |n: &Norm, v: &Frac| n.sub(v, &int(1)).is_ok_and(|d| n.sign(&d) == 2);
            if n.unreal(&v) || beyond(n, &v) || beyond(n, &n.neg(&v)) {
                continue;
            }
            let mut start = None;
            for (g, w) in guesses.iter().zip(&at) {
                if n.same(w, &v)? {
                    start = Some(say(n, g)?);
                    break;
                }
            }
            let start = match start {
                Some(s) => s,
                None => Expr::call(if sine { "ArcSin" } else { "ArcCos" }, vec![say(n, &v)?]),
            };
            let back = times(vec![Expr::from(-1), start.clone()]);
            out.push(vec![turn(vec![start], 2)]);
            out.push(vec![turn(if sine { vec![pi.clone(), back] } else { vec![back] }, 2)]);
        }
        Ok(out)
    }
    /// c1 log(u1) + c2 log(u2) + ... + b = 0, where the ratios of the c are fractions: a product of powers.
    fn logarithms(&self, n: &mut Norm, p: &Poly, ks: &[usize], used: &mut Vec<Expr>) -> R<Option<Expr>> {
        let log = |n: &Norm, i: usize| matches!(&n.k[i].kind, Kind::Fn(h, _) if h == "Log");
        if ks.len() < 2 || !ks.iter().all(|i| log(n, *i) && p.degree(*i) == 1) {
            return Ok(None);
        }
        let (mut rest, mut c) = (p.clone(), vec![]);
        for &i in ks {
            let v = rest.coeffs(i);
            if ks.iter().any(|j| v[1].has_var(*j)) {
                return Ok(None);
            }
            c.push(Frac { n: v[1].clone(), d: Poly::one() });
            rest = v[0].clone();
        }
        if !self.nonzero(n, &c[0], used)? {
            return Ok(None);
        }
        let ratio: R<Vec<Option<Rat>>> = c.iter().map(|k| n.ratio(k, &c[0])).collect();
        let Some(q) = ratio?.into_iter().collect::<Option<Vec<Rat>>>() else { return Ok(None) };
        let m = q.iter().fold(Int::ONE, |m, q| m * q.den().clone());
        let m = Rat::from(m);
        let b = n.div(&Frac { n: rest, d: Poly::one() }, &c[0])?;
        let value = n.mul(&n.neg(&b), &con(m.clone()))?;
        let value = n.exp(&value)?;
        let (mut up, mut down) = (vec![], vec![n.expr_of(&value).ok_or(Stop::Unknown)?]);
        for (&i, q) in ks.iter().zip(&q) {
            let Kind::Fn(_, a) = &n.k[i].kind else { return Ok(None) };
            let e = (q * &m).to_i64().filter(|e| e.unsigned_abs() <= 40).ok_or(Stop::Unknown)?;
            let u = Expr::call("Power", vec![n.expr_of(&a[0]).ok_or(Stop::Unknown)?, Expr::from(e.abs())]);
            if e > 0 { up.push(u) } else { down.push(u) }
        }
        Ok(Some(less(&times(up), &times(down))))
    }
    /// a e^u + b e^v = 0 with real u and v
    fn powers(&self, n: &mut Norm, p: &Poly, ks: &[usize], used: &mut Vec<Expr>) -> R<Option<Vec<Vec<Expr>>>> {
        if ks.len() < 2 || !ks.iter().all(|i| matches!(&n.k[*i].kind, Kind::Exp(u) if n.real(u))) {
            return Ok(None);
        }
        let mut sides: Vec<(Vec<u32>, Poly)> = vec![];
        for (m, c) in p.terms() {
            let of: Vec<u32> = ks.iter().map(|i| *m.get(*i).unwrap_or(&0)).collect();
            let mut rest = m.clone();
            ks.iter().filter(|i| **i < m.len()).for_each(|i| rest[*i] = 0);
            let t = Poly::term(rest, c.clone());
            match sides.iter_mut().find(|s| s.0 == of) {
                Some(s) => s.1 = s.1.add(&t),
                None => sides.push((of, t)),
            }
        }
        let [(a, ca), (b, cb)] = &sides[..] else { return Ok(None) };
        let mut w = int(0);
        for (k, &i) in ks.iter().enumerate() {
            let Kind::Exp(u) = n.k[i].kind.clone() else { return Ok(None) };
            w = n.add(&w, &n.mul(&u, &con(Rat::frac(a[k] as i64 - b[k] as i64, n.k[i].l)))?)?;
        }
        let whole = |p: &Poly| Frac { n: p.clone(), d: Poly::one() };
        if !self.nonzero(n, &whole(ca), used)? {
            return Ok(None);
        }
        let v = n.neg(&n.div(&whole(cb), &whole(ca))?);
        if n.sign(&n.neg(&v)) > 0 {
            return Ok(Some(vec![]));
        }
        let r = n.log(&v)?;
        let d = n.sub(&w, &r)?;
        Ok(Some(vec![vec![n.expr_of(&d).ok_or(Stop::Unknown)?]]))
    }

    /// Is this place in the list, or no solution? A family may have to be taken apart for that.
    fn settled(&mut self, st: &Left) -> bool {
        let ns: Vec<Expr> = (1..=self.named).map(whole).filter(|m| st.at.iter().any(|t| t.1.contains(m))).collect();
        if self.one(st) {
            return true;
        }
        // Taken apart by one of the whole numbers in it
        ns.iter().any(|m| [2i64, 3, 4, 6, 12].iter().any(|k| {
            (0..*k).all(|j| {
                let v = sum(vec![times(vec![Expr::from(*k), m.clone()]), Expr::from(j)]);
                self.one(&Left { eqs: vec![], at: st.at.iter().map(|(x, w)| (x.clone(), w.subst_raw(m, &v))).collect() })
            })
        }))
    }
    fn one(&mut self, st: &Left) -> bool {
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        let at = |e: &Expr| st.at.iter().fold(e.clone(), |e, (x, v)| e.subst_raw(x, v));
        for s in &self.list {
            if attempt(|n| self.covers(n, s, &at)).is_ok_and(|r| r.0) {
                return true;
            }
        }
        let r = attempt(|n| {
            let mut used = vec![];
            let real = self.q.dom != Domain::Complexes;
            for (_, v) in &st.at {
                let u = n.norm(v)?;
                if real && n.unreal(&u) || matches!(self.q.dom, Domain::Integers) && n.between(&u) {
                    return Ok(Some(used));
                }
            }
            for e in self.q.eqs {
                match n.norm(&at(e)) {
                    Err(Stop::Undefined) => return Ok(Some(used)),
                    Err(Stop::Restart) => return Err(Stop::Restart),
                    Ok(u) if self.nonzero(n, &u, &mut used)? => return Ok(Some(used)),
                    _ => {}
                }
            }
            for q in self.q.limits {
                let a: Vec<Expr> = q.args().iter().map(at).collect();
                let free = a.iter().any(|a| self.q.vars.iter().any(|x| a.contains(x)));
                if (real || !free || q.head_name() == Some("Unequal")) && n.fails(q.head_name().unwrap_or(""), &a)? {
                    return Ok(Some(used));
                }
            }
            Ok(None)
        });
        match r {
            Ok((Some(used), _)) => {
                self.rely(used);
                true
            }
            _ => false,
        }
    }
    /// Is the place one of those that the solution `s` stands for?
    fn covers(&self, n: &mut Norm, s: &[(Expr, Expr)], at: &dyn Fn(&Expr) -> Expr) -> R<bool> {
        let c = Expr::sym(MEMBER);
        let mut member: Option<Expr> = None;
        for (x, v) in s.iter().filter(|t| t.1.contains(&c)) {
            let (a, b) = (at(&v.subst_raw(&c, &Expr::from(0))), at(&v.subst_raw(&c, &Expr::from(1))));
            let (a, b, x) = (n.norm(&a)?, n.norm(&b)?, n.norm(&at(x))?);
            let step = n.sub(&b, &a)?;
            if n.never_zero(&step) {
                let k = n.sub(&x, &a)?;
                let k = n.div(&k, &step)?;
                // A whole number, as a sum of products of whole numbers
                if !k.d.is_one() || !k.n.terms().all(|(m, c)| c.is_int() && m.iter().enumerate().all(|(i, e)| *e == 0 || n.is_whole(i))) {
                    return Ok(false);
                }
                member = Some(n.expr_of(&k).ok_or(Stop::Unknown)?);
            }
            break;
        }
        for (x, v) in s {
            let v = match &member {
                Some(m) => v.subst_raw(&c, m),
                None => v.clone(),
            };
            if v.contains(&c) {
                return Ok(false);
            }
            let (a, b) = (n.norm(&at(x))?, n.norm(&at(&v))?);
            if !n.same(&a, &b)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
impl Norm {
    /// Certainly strictly between two whole numbers?
    fn between(&self, u: &Frac) -> bool {
        const P: usize = 300;
        if let Some(q) = u.constant() {
            return !q.is_int();
        }
        self.value(u, P).filter(|v| v.im.is_none()).is_some_and(|v| {
            let floor = |x: Int| (Rat::from(x) / Rat::from(2).pow(P as i64)).floor();
            // The upper end is not a whole number itself, or the value might be it.
            let hi = Rat::from(v.re.hi()) / Rat::from(2).pow(P as i64);
            floor(v.re.lo()) == floor(v.re.hi()) && !hi.is_int() && !(Rat::from(v.re.lo()) / Rat::from(2).pow(P as i64)).is_int()
        })
    }
    /// Is a relation certainly not true here?
    fn fails(&mut self, h: &str, a: &[Expr]) -> R<bool> {
        for w in a.windows(2) {
            let d = match self.norm(&less(&w[0], &w[1])) {
                Err(Stop::Undefined) => return Ok(true),
                Err(Stop::Restart) => return Err(Stop::Restart),
                Err(_) => continue,
                Ok(d) => d,
            };
            let (up, down) = (self.sign(&d), self.sign(&self.neg(&d)));
            let zero = self.is_zero(&d)?;
            if match h {
                "Unequal" => zero,
                _ if self.unreal(&d) => true,
                "Less" => zero || up > 0,
                "LessEqual" => up == 2,
                "Greater" => zero || down > 0,
                "GreaterEqual" => down == 2,
                _ => false,
            } {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
