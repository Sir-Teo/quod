//! Definite sums proved by creative telescoping.
//!
//! A proof has four parts, all re-checked by [`SumProof::verify`], which never searches:
//!
//! 1. an identity between rational functions,
//!    `sum_j a_j(n) F(n+j, k) = G(n, k+1) - G(n, k)` with `G = R F`;
//! 2. every Gamma factor and denominator involved is finite at the whole numbers used, so
//!    the identity may be summed over k there;
//! 3. the end terms left over after summing;
//! 4. enough starting values, where "enough" accounts for whole-number roots of the leading
//!    coefficient.
use crate::closed::from_ratio;
use crate::hyper::{gosper, petkovsek, slopes, zeilberger, Fac, Term, Value, K, N};
use crate::rf::{con, linear_roots, with_budget, Ctx, RF};
use crate::util::{self, n as int};
use crate::num;
use crate::outcome::Outcome;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::Poly;

/// Everything needed to check a definite sum again from scratch.
#[derive(Clone, Debug)]
pub struct SumProof {
    pub summand: Expr,
    pub k: Expr,
    pub lo: Expr,
    pub hi: Expr,
    pub n: Expr,
    /// a_0(n), ..., a_J(n)
    pub recurrence: Vec<Expr>,
    /// R(n, k) with G = R F.
    pub certificate: Expr,
    /// Right-hand side of the summed recurrence, from the end terms.
    pub boundary: Expr,
    /// The recurrence is proved for whole n >= this.
    pub from: i64,
    /// End terms handled separately at (lower, upper) end.
    pub trim: (i64, i64),
    /// S(first), S(first+1), ... computed exactly.
    pub first: i64,
    pub initial: Vec<Expr>,
    pub closed: Option<Expr>,
    /// Values at whole n below `first`, where the closed form does not apply.
    pub before: Vec<(i64, Expr)>,
}

/// Whole n >= n0 and lo <= k <= hi, both ends integer-linear in n.
struct Region {
    n0: i64,
    lo: (i64, i64),
    hi: (i64, i64),
}
impl Region {
    /// Smallest value of s n + t k + c, or None if unbounded below.
    fn min(&self, s: i64, t: i64, c: &Rat) -> Option<Rat> {
        let mut best: Option<Rat> = None;
        for e in [self.lo, self.hi] {
            if s + t * e.0 < 0 {
                return None;
            }
            let v = &Rat::from((s + t * e.0) * self.n0 + t * e.1) + c;
            best = Some(best.map_or(v.clone(), |b| b.min(v)));
        }
        best
    }
    /// Can the polynomial be shown to have no zero at whole points of the region?
    /// Factors with parameters are nonzero for general parameter values.
    fn nonzero(&self, p: &Poly) -> bool {
        if p.nvars() > 2 {
            return true;
        }
        if let Some((s, t, c)) = slopes(p) {
            let Some(c) = c.as_constant() else { return true };
            let g = quod_num::Int::from(s).gcd(&quod_num::Int::from(t));
            if g.is_zero() || !(&c / &Rat::from(g)).is_int() {
                return !c.is_zero() || !(s == 0 && t == 0);
            }
            return self.min(s, t, &c).is_some_and(|m| m > Rat::zero()) || self.min(-s, -t, &-c).is_some_and(|m| m > Rat::zero());
        }
        if !p.has_var(K) {
            return linear_roots(p, N).0.iter().all(|r| r.0.constant().is_none_or(|c| !c.is_int() || c < Rat::from(self.n0)));
        }
        // Expand around a corner; equal signs everywhere mean no zero.
        let n = Poly::var(N).add(&con(self.n0));
        let at = |e: (i64, i64), s: i64| Poly::var(N).add(&con(self.n0)).scale(&Rat::from(e.0)).add(&con(e.1)).add(&Poly::var(K).scale(&Rat::from(s)));
        [at(self.lo, 1), at(self.hi, -1)].iter().any(|k| {
            let q = p.subst(K, &Poly::var(2)).subst(N, &n).subst(2, k);
            let neg = q.lead().is_some_and(|x| x.1.is_neg());
            q.terms().all(|x| x.1.is_neg() == neg) && q.terms().any(|x| x.0.is_empty())
        })
    }
    fn finite(&self, t: &Term) -> Result<(), String> {
        for (u, e) in &t.gam {
            let (s, r, c) = slopes(u).ok_or("internal: Gamma argument")?;
            if let (true, Some(c)) = (*e > 0, c.as_constant().filter(|c| c.is_int())) {
                if self.min(s, r, &c).is_none_or(|m| m < Rat::one()) {
                    return Err("a factorial of a negative number appears inside the range".into());
                }
            }
        }
        match t.rat.f.iter().find(|(p, e)| *e < 0 && !self.nonzero(p)) {
            Some(_) => Err("a denominator may vanish inside the range".into()),
            None => Ok(()),
        }
    }
}
/// Use 1/(M Gamma(M + j)) = M^-1 (M+j)...(M-1)/Gamma(M) = (M+j)...(M-1)/Gamma(M+1), j <= 0,
/// to absorb denominators into reciprocal Gammas, which are finite everywhere.
pub fn absorb(t: &Term) -> Term {
    let mut t = t.clone();
    let mut i = 0;
    while i < t.rat.f.len() {
        let (l, e) = t.rat.f[i].clone();
        let hit = if e >= 0 || (!l.has_var(N) && !l.has_var(K)) {
            None
        } else {
            t.gam.iter().position(|(u, g)| *g < 0 && multiple(u, &l).is_some_and(|(_, j)| j <= 0))
        };
        let Some(g) = hit else {
            i += 1;
            continue;
        };
        let u = t.gam[g].0.clone();
        let (q, j) = multiple(&u, &l).unwrap();
        let m = l.scale(&Rat::from(q));
        let mut one = Term::one();
        one.rat.push(&l, 1);
        one.rat.c = &one.rat.c * &Rat::from(q);
        (j..0).for_each(|x| one.rat.push(&m.add(&con(x)), 1));
        one.gam = vec![(u, 1), (m.add(&con(1)), -1)];
        t = t.mul(&one);
        i = 0;
    }
    t
}
/// u = q l + j with whole q != 0 and j.
fn multiple(u: &Poly, l: &Poly) -> Option<(i64, i64)> {
    let (a, b) = (slopes(u)?, slopes(l)?);
    let q = if b.0 != 0 { a.0.checked_rem(b.0).filter(|r| *r == 0).map(|_| a.0 / b.0) } else { a.1.checked_rem(b.1).filter(|r| *r == 0).map(|_| a.1 / b.1) }?;
    let j = u.sub(&l.scale(&Rat::from(q))).as_constant()?.to_i64()?;
    if q == 0 { None } else { Some((q, j)) }
}
/// Is a term in n alone zero for every whole n >= n0, with nothing infinite?
fn vanishes(t: &Term, r: &Region) -> bool {
    if t.is_zero() {
        return true;
    }
    // From n1 on, some reciprocal Gamma sits at a pole; before that, look at each n.
    let n1 = t.gam.iter().filter(|x| x.1 < 0).filter_map(|(u, _)| {
        let (s, _, c) = slopes(u)?;
        let c = c.as_constant()?.to_i64()?;
        if s < 0 { Some((c - 1).div_euclid(-s) + 1) } else if s == 0 && c <= 0 { Some(r.n0) } else { None }
    });
    let Some(n1) = n1.min().filter(|x| x - r.n0 < 40) else { return false };
    (r.n0..n1).all(|n| t.eval(n, 0).is_some_and(|v| v.r.is_zero())) && Region { n0: r.n0.max(n1), ..*r }.finite(t).is_ok()
}
fn line(e: (i64, i64), by: i64) -> Poly {
    Poly::var(N).scale(&Rat::from(e.0)).add(&con(e.1 + by))
}

/// The parsed problem.
struct Problem {
    ctx: Ctx,
    f: Term,
    lo: (i64, i64),
    hi: (i64, i64),
}
fn end(ctx: &mut Ctx, e: &Expr) -> Option<(i64, i64)> {
    let main = [ctx.vars[0].clone()];
    let p = ctx.read(e, &[&main[0]])?;
    let (s, t, c) = slopes(p.poly()?)?;
    if t != 0 { None } else { Some((s, c.as_constant()?.to_i64()?)) }
}
impl Problem {
    fn read(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, n: &Expr) -> Result<Problem, String> {
        if n.as_sym().is_none() || k.as_sym().is_none() || n == k {
            return Err("the two variables must be different symbols".into());
        }
        let mut ctx = Ctx::new(&[n, k]);
        let f = Term::read(&mut ctx, f)?;
        let infinite = hi.is_sym("Infinity");
        let floor = hi.args_of("Floor").map(|a| a[0].clone());
        let down = util::tidy(lo) == util::neg(&util::sym("Infinity"));
        // Reciprocal Gammas may already end the sum: beyond the new end every term is zero.
        let natural = |up: bool| -> Option<(i64, i64)> {
            if f.gam.iter().any(|(u, e)| *e > 0 && slopes(u).is_none_or(|s| if up { s.1 < 0 } else { s.1 > 0 })) && (infinite && up || down && !up) {
                return None;
            }
            f.gam.iter().filter(|x| x.1 < 0).find_map(|(u, _)| {
                let (s, t, c) = slopes(u)?;
                let c = c.as_constant()?.to_i64()?;
                match (up, t) {
                    (true, -1) => Some((s, c - 1)),
                    (true, t) if t < -1 && s >= 0 && c >= 1 => Some((s, c - 1)),
                    (false, 1) => Some((-s, 1 - c)),
                    _ => None,
                }
            })
        };
        let hi = if infinite {
            natural(true).ok_or("the sum does not end by itself, so this method needs a finite upper limit")?
        } else if let Some(x) = floor {
            // floor(n/m): allowed when the terms beyond it, up to n, are zero anyway
            let (m, rest) = util::coeff(&x);
            let q = m.recip().to_i64().filter(|_| &rest == n).ok_or("only Floor[n/m] is supported as an upper limit")?;
            let ends = f.gam.iter().any(|(u, e)| *e < 0 && slopes(u).is_some_and(|(s, t, c)| t < 0 && s >= 1 && -t == q * s && c.as_constant().is_some_and(|c| c.is_int() && c <= Rat::one())));
            let clean = f.gam.iter().all(|(u, e)| *e < 0 || slopes(u).is_some_and(|(s, t, _)| s + t >= 0));
            if !ends || !clean {
                return Err("the terms beyond the rounded upper limit do not vanish by themselves".into());
            }
            (1, 0)
        } else {
            end(&mut ctx, hi).ok_or("the upper limit must have the form a n + b with whole a and b")?
        };
        let lo = if down { natural(false).ok_or("the sum does not start by itself, so this method needs a finite lower limit")? } else {
            end(&mut ctx, lo).ok_or("the lower limit must have the form a n + b with whole a and b")?
        };
        if hi.0 < lo.0 {
            return Err("the range of summation is empty for large n".into());
        }
        Ok(Problem { ctx, f, lo, hi })
    }
    /// The sum itself at a given n, exactly.
    fn direct(&self, n: i64) -> Option<Value> {
        let (a, b) = (self.lo.0 * n + self.lo.1, self.hi.0 * n + self.hi.1);
        if b - a > 400 {
            return None;
        }
        (a..=b).try_fold(Value::zero(), |s, k| s.add(&self.f.eval(n, k)?))
    }
    /// Sum the telescoped identity over k; returns the right-hand side as dissimilar terms in n.
    fn boundary(&self, a: &[Poly], cert: &Fac, n0: i64, trim: (i64, i64)) -> Result<Vec<Term>, String> {
        let j = a.len() as i64 - 1;
        let (lo, hi) = ((self.lo.0, self.lo.1 + trim.0), (self.hi.0, self.hi.1 - trim.1));
        // the range may be empty (hi = lo - 1) but never worse
        if (hi.0 - lo.0) * n0 + hi.1 - lo.1 < -1 {
            return Err("the range is too short at the first n".into());
        }
        let r = Region { n0, lo, hi };
        let wide = Region { n0, lo, hi: (hi.0, hi.1 + 1) };
        for i in 0..=j {
            r.finite(&self.f.shift(N, i))?;
        }
        let g = absorb(&Term { rat: self.f.rat.mul(cert), ..self.f.clone() });
        let mut ends: Vec<Term> = vec![];
        if !cert.c.is_zero() {
            wide.finite(&g)?;
            ends.push(g.subst(K, &line(hi, 1)).ok_or("an end term is infinite")?);
            ends.push(g.subst(K, &line(lo, 0)).ok_or("an end term is infinite")?.times(&RF::from(-1)));
        }
        for (i, p) in a.iter().enumerate().filter(|x| !x.1.is_zero()) {
            let i = i as i64;
            let fi = self.f.shift(N, i).times(&p.clone().into());
            // k from lo(n+i) up to lo - 1, and from hi + 1 up to hi(n+i)
            let (l, h) = (self.lo.0 * i + self.lo.1, self.hi.0 * i + self.hi.1);
            let sides = [(lo.0, l..lo.1), (hi.0, hi.1 + 1..h + 1)];
            if lo.1 < l || hi.1 > h {
                // a moving end can also drop terms: they enter with a minus sign
                for x in lo.1..l {
                    ends.push(fi.subst(K, &line((lo.0, x), 0)).ok_or("an end term is infinite")?.times(&RF::from(-1)));
                }
                for x in h + 1..hi.1 + 1 {
                    ends.push(fi.subst(K, &line((hi.0, x), 0)).ok_or("an end term is infinite")?.times(&RF::from(-1)));
                }
            }
            for (s, range) in sides {
                for x in range {
                    ends.push(fi.subst(K, &line((s, x), 0)).ok_or("an end term is infinite")?);
                }
            }
        }
        let point = Region { n0, lo: (0, 0), hi: (0, 0) };
        let mut live = vec![];
        for t in ends {
            let t = absorb(&t);
            if !vanishes(&t, &point) {
                point.finite(&t)?;
                live.push(t);
            }
        }
        let out: Vec<Term> = combine(live).into_iter().filter(|g| !g.1.is_zero()).map(|(t, s)| t.times(&s)).filter(|t| !vanishes(&absorb(t), &point)).collect();
        out.iter().try_for_each(|t| point.finite(&absorb(t)))?;
        Ok(out)
    }
}
/// Group similar terms: each group is (term, rational multiplier).
pub fn combine(ts: Vec<Term>) -> Vec<(Term, RF)> {
    let mut groups: Vec<(Term, RF)> = vec![];
    for t in ts {
        match groups.iter_mut().find_map(|(g, s)| t.over(g).map(|r| (s, r))) {
            Some((s, r)) => *s = s.add(&r),
            None => groups.push((t, RF::from(1))),
        }
    }
    groups
}
/// Split a closed form into hypergeometric pieces.
pub fn pieces(ctx: &mut Ctx, e: &Expr) -> Result<Vec<Term>, String> {
    if let Ok(t) = Term::read(ctx, e) {
        return Ok(vec![t]);
    }
    let e = util::expand(e);
    match e.args_of("Plus") {
        Some(a) => a.iter().map(|x| Term::read(ctx, x)).collect(),
        None => Term::read(ctx, &e).map(|t| vec![t]),
    }
}
/// First whole n from which a recurrence with this leading coefficient determines S(n+J).
fn settled(lead: &Poly, n0: i64) -> i64 {
    linear_roots(lead, N).0.iter().filter_map(|r| r.0.constant()?.to_i64()).filter(|r| *r >= n0).max().map_or(n0, |r| r + 1)
}
impl SumProof {
    /// Re-check every part. `Ok` carries one line per part.
    pub fn verify(&self) -> Result<Vec<String>, String> {
        with_budget(40_000_000, || self.verify_inner()).unwrap_or(Err("the check needed too much arithmetic".into()))
    }
    fn verify_inner(&self) -> Result<Vec<String>, String> {
        let mut p = Problem::read(&self.summand, &self.k, &self.lo, &self.hi, &self.n)?;
        let main = [self.n.clone(), self.k.clone()];
        let m = [&main[0], &main[1]];
        let a: Vec<Poly> = self
            .recurrence
            .iter()
            .map(|e| p.ctx.read(e, &m)?.poly().filter(|q| !q.has_var(K)).cloned())
            .collect::<Option<_>>()
            .ok_or("the recurrence coefficients must be polynomials in n")?;
        let lead = a.last().filter(|q| !q.is_zero()).ok_or("the recurrence is empty")?.clone();
        let cert = p.ctx.read(&self.certificate, &m).ok_or("the certificate must be a rational function")?;
        // 1. the rational-function identity, divided by F
        let rk = p.f.ratio(K).ok_or("the summand is not hypergeometric in k")?.rf();
        let mut lhs = RF::from(0);
        for (j, q) in a.iter().enumerate() {
            let r = p.f.shift(N, j as i64).over(&p.f).ok_or("the summand is not hypergeometric in n")?;
            lhs = lhs.add(&r.mul(&q.clone().into()));
        }
        let next = cert.subst(K, &Poly::var(K).add(&con(1))).ok_or("bad certificate")?;
        if lhs != next.mul(&rk).sub(&cert) {
            return Err("the certificate identity is false".into());
        }
        let mut out = vec!["the certificate identity holds as an identity of rational functions".to_string()];
        // 2 and 3. finiteness and end terms
        let rhs = p.boundary(&a, &Fac::certificate(&cert), self.from, self.trim)?;
        let mut diff = rhs.clone();
        if !self.boundary.is_int(0) {
            diff.extend(pieces(&mut p.ctx, &self.boundary)?.iter().map(|t| t.times(&RF::from(-1))));
        }
        if combine(diff).iter().any(|g| !g.1.is_zero()) {
            return Err("the end terms do not match".into());
        }
        out.push(format!("all terms are finite and the end terms add up for every whole {} >= {}", self.n, self.from));
        // 4. starting values
        for (i, v) in self.initial.iter().enumerate() {
            let s = p.direct(self.first + i as i64).ok_or("a starting value could not be computed")?;
            let v = if v.is_int(0) { Value::zero() } else { Term::read(&mut p.ctx, v)?.eval(0, 0).ok_or("bad starting value")? };
            if !s.same(&v) {
                return Err("a starting value is wrong".into());
            }
        }
        let Some(closed) = &self.closed else {
            // the recurrence only pins down the sum if enough values are given
            let need = settled(&lead, self.from) + a.len() as i64 - 1 - self.first;
            if (self.initial.len() as i64) < need {
                return Err("too few starting values".into());
            }
            return Ok(out);
        };
        let ts = pieces(&mut p.ctx, closed)?;
        if ts.iter().any(|t| !t.is_zero() && t.ratio(K).is_none_or(|r| r != Fac::one())) {
            return Err("the closed form may not contain the summation variable".into());
        }
        // The recurrence applied to the closed form, grouped by similar terms.
        let mut all: Vec<Term> = rhs.iter().map(|t| t.times(&RF::from(-1))).collect();
        for t in ts.iter().filter(|t| !t.is_zero()) {
            for (j, q) in a.iter().enumerate().filter(|x| !x.1.is_zero()) {
                all.push(t.shift(N, j as i64).times(&q.clone().into()));
            }
        }
        if combine(all).iter().any(|g| !g.1.is_zero()) {
            return Err("the closed form does not satisfy the recurrence".into());
        }
        // The closed form must be finite from where the recurrence takes over.
        let start = settled(&lead, self.from);
        let point = Region { n0: self.from.max(self.first), lo: (0, 0), hi: (0, 0) };
        for t in &ts {
            point.finite(&absorb(t))?;
        }
        let last = start + a.len() as i64 - 2;
        for i in self.first..=last.max(self.first) {
            let s = p.direct(i).ok_or("a starting value could not be computed")?;
            let v = ts.iter().try_fold(Value::zero(), |s, t| s.add(&t.eval(i, 0)?)).ok_or("the closed form is undefined at a starting value")?;
            if !s.same(&v) {
                return Err(format!("the closed form is wrong at {} = {i}", self.n));
            }
        }
        out.push(format!("the closed form satisfies the same recurrence and agrees at {} = {} to {}", self.n, self.first, last.max(self.first)));
        Ok(out)
    }
}

const FUEL: i64 = 60_000_000;
/// Find a recurrence for S(n) = sum of f over lo <= k <= hi, and a closed form if there is a
/// hypergeometric one over the rationals. The result has passed [`SumProof::verify`].
pub fn prove_sum(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, n: &Expr) -> Result<SumProof, String> {
    with_budget(FUEL, || search(f, k, lo, hi, n, None)).unwrap_or(Err("this sum needs more work than the budget allows".into()))
}
/// Prove a claimed closed form. For a one-step recurrence this is the
/// Wilf-Zeilberger method applied to the claim.
pub fn prove_identity(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, n: &Expr, claim: &Expr) -> Result<SumProof, String> {
    with_budget(FUEL, || search(f, k, lo, hi, n, Some(claim))).unwrap_or(Err("this identity needs more work than the budget allows".into()))
}
/// Decide a claimed closed form: True with the proof in the notes, or False with a value of
/// n where it fails.
pub fn outcome(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, n: &Expr, claim: &Expr) -> Outcome {
    let read = format!("whether the sum of {f} for {k} from {lo} to {hi} equals {claim} for every whole {n}");
    if k.as_sym().is_none() || k == n || [lo, hi, claim].iter().any(|e| e.contains(k)) {
        return Outcome::refused("the summation index must be a symbol that appears only in the summand").read(read);
    }
    match prove_identity(f, k, lo, hi, n, claim) {
        Ok(p) => {
            let mut o = Outcome::exact(Expr::bool(true), "both sides satisfy the same recurrence, certified by a telescoping identity that was checked by substitution, and they agree at the starting values")
                .when([Expr::call("Element", vec![n.clone(), util::sym("Integers")]), Expr::call("GreaterEqual", vec![n.clone(), util::n(p.first)])])
                .note(format!("certificate R({n}, {k}) = {}: with G = R times the summand, G({k} + 1) - G({k}) is the recurrence applied to the summand", p.certificate));
            o.notes.extend(p.verify().unwrap_or_default());
            let known = o.conditions.clone();
            let whole = [k, n];
            let more = [f, claim].iter().flat_map(|e| crate::facts::missing(e, &known, &whole)).collect::<Vec<_>>();
            o.conditions = crate::facts::simplest(known.into_iter().chain(more).collect());
            o.read(read)
        }
        Err(e) => {
            if let Some(from) = with_budget(8_000_000, || by_steps(f, k, lo, hi, n, claim)).flatten() {
                return Outcome::exact(Expr::bool(true), format!("raising {n} by 1 adds exactly the next term to the claimed form, and both sides agree at {n} = {from}, so induction gives every later {n}"))
                    .when([Expr::call("Element", vec![n.clone(), util::sym("Integers")]), Expr::call("GreaterEqual", vec![n.clone(), util::n(from)])])
                    .when(crate::facts::missing(claim, &[], &[k, n]))
                    .read(read);
            }
            for m in 0..=8 {
                if let Some(why) = differs(f, k, lo, hi, n, claim, m) {
                    return Outcome::exact(Expr::bool(false), why).read(read);
                }
            }
            for m in 0..=8 {
                if let Some((a, b)) = at_point(f, k, lo, hi, n, claim, m) {
                    return Outcome::estimate(Expr::bool(false), format!("at {n} = {m} the sum is about {} but the claimed form is about {}; both were only computed with ordinary rounding", shown(a), shown(b))).read(read);
                }
            }
            Outcome::refused(format!("the identity was neither proved nor refuted: {e}")).read(read)
        }
    }
}
fn shown(c: num::C) -> String {
    let r = (c.0 * 1e9).round() / 1e9;
    if c.1.abs() < 1e-12 { format!("{r}") } else { format!("{r} + {} I", c.1) }
}
/// Induction on n for a summand without n and an upper limit n + c: the claim must grow by
/// exactly f(n + c). Harmonic and Fibonacci numbers are brought to one index first. Returns
/// the first n covered.
fn by_steps(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, n: &Expr, claim: &Expr) -> Option<i64> {
    let (l, c) = (lo.as_i64()?, util::sub(hi, n).as_i64()?);
    if f.contains(n) {
        return None;
    }
    let step = util::sub(&util::sub(&util::subst(claim, n, &util::add(n, &int(1))), claim), &util::subst(f, k, &util::add(n, &int(c + 1))));
    let mut ctx = Ctx::new(&[n, k]);
    let mut left = pieces(&mut ctx, &util::expand(&one_index(&util::tidy(&step), n))).ok()?;
    left.retain(|t| !t.is_zero());
    if combine(left).iter().any(|g| !g.1.is_zero()) {
        return None;
    }
    // the empty sum when the claim allows it, else the first term alone
    let agree = |m: i64| {
        let mut v: Vec<Expr> = (l..=m + c).map(|i| crate::facts::evaluate(&util::subst(f, k, &int(i)))).collect::<Option<_>>()?;
        v.push(util::neg(&crate::facts::evaluate(&util::subst(claim, n, &int(m)))?));
        Ctx::new(&[n]).read(&util::sum(v), &[]).map(|d| d.is_zero())
    };
    (l - c - 1..=l - c).find(|m| agree(*m) == Some(true)).filter(|m| (*m..*m + 6).all(|m| agree(m) == Some(true)))
}
/// HarmonicNumber[n + i], Fibonacci[n + i] and LucasL[n + i] in terms of the index n, whose values become
/// plain unknowns.
fn one_index(e: &Expr, n: &Expr) -> Expr {
    let quod_expr::Node::Fn(h, a) = e.node() else { return e.clone() };
    let shift = |x: &Expr| util::sub(x, n).as_i64().filter(|i| i.abs() <= 40);
    match (e.head_name(), &a[..]) {
        (Some("HarmonicNumber"), [x, r @ ..]) if shift(x).is_some() => {
            let i = shift(x).unwrap();
            let p = r.first().map_or(int(1), |r| r.clone());
            let at = |t: i64| util::pow(&util::add(n, &int(t)), &util::neg(&p));
            let (from, to, sign) = if i > 0 { (1, i, 1) } else { (i + 1, 0, -1) };
            let mut v = vec![util::sym(&format!("Harmonic${p}"))];
            v.extend((from..=to).map(|t| util::mul(&int(sign), &at(t))));
            util::sum(v)
        }
        (Some(h @ ("Fibonacci" | "LucasL")), [x]) if shift(x).is_some() => {
            // F(n + i) = F(i - 1) F(n) + F(i) F(n + 1), and the same rule for Lucas numbers
            let i = shift(x).unwrap();
            let fib = |i: i64| crate::facts::evaluate(&util::call("Fibonacci", &[&int(i)])).unwrap_or(int(0));
            let at = |i: i64| util::sym(&format!("{h}${i}"));
            util::add(&util::mul(&fib(i - 1), &at(0)), &util::mul(&fib(i), &at(1)))
        }
        _ => util::tidy(&Expr::apply(h.clone(), a.iter().map(|x| one_index(x, n)).collect())),
    }
}
/// Both sides at n = m as exact fractions, with the given values for the parameters.
fn exact_sides(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, n: &Expr, claim: &Expr, m: i64, env: &[(Expr, Expr)]) -> Option<(Rat, Rat)> {
    let at = |e: &Expr| env.iter().fold(util::subst(e, n, &int(m)), |e, (x, v)| util::subst(&e, x, v));
    let value = |e: &Expr| crate::facts::evaluate(&at(e)).and_then(|v| v.as_rat());
    let (a, b) = (value(lo)?.to_i64()?, value(hi)?.to_i64()?);
    if b - a > 60 {
        return None;
    }
    let g = at(f);
    let s = (a..=b).try_fold(Rat::zero(), |s, i| Some(s + crate::facts::evaluate(&util::subst(&g, k, &int(i)))?.as_rat()?))?;
    Some((s, value(claim)?))
}
/// A proven difference of the two sides at n = m: by fractions, or by interval arithmetic.
fn differs(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, n: &Expr, claim: &Expr, m: i64) -> Option<String> {
    let all = Expr::list(vec![f.clone(), lo.clone(), hi.clone(), claim.clone()]);
    let free: Vec<Expr> = all.variables().into_iter().filter(|x| x != n && x != k).collect();
    // whole numbers first: binomials and factorials of them are exact
    for shift in [0, 1] {
        let env: Vec<(Expr, Expr)> = free.iter().enumerate().map(|(i, x)| (x.clone(), if shift == 0 { int(11 + 2 * i as i64) } else { Expr::frac(7 + 4 * i as i64, 3) })).collect();
        if let Some((a, b)) = exact_sides(f, k, lo, hi, n, claim, m, &env) {
            if a != b {
                let place: Vec<String> = env.iter().map(|(x, v)| format!(", {x} = {v}")).collect();
                return Some(format!("at {n} = {m}{} the sum is {a} but the claimed form is {b}", place.concat()));
            }
        }
    }
    if !free.is_empty() {
        return None;
    }
    let at = |e: &Expr| util::subst(e, n, &int(m));
    let (a, b) = (at(lo).as_i64()?, at(hi).as_i64()?);
    if b - a > 60 {
        return None;
    }
    let g = at(f);
    let s = util::sum((a..=b).map(|i| util::subst(&g, k, &int(i))).collect());
    let c = at(claim);
    let gap = crate::holonomic::ball(&util::sub(&s, &c), 200)?;
    let (s, c) = (num::eval(&s, &[])?, num::eval(&c, &[])?);
    gap.sign().filter(|s| *s != 0).map(|_| format!("at {n} = {m} the sum is {} but the claimed form is {}", shown(s), shown(c)))
}
/// Both sides at n = m by plain addition, if they differ by more than rounding explains.
fn at_point(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, n: &Expr, claim: &Expr, m: i64) -> Option<(num::C, num::C)> {
    let env = crate::pieces::samples(&Expr::list(vec![f.clone(), claim.clone()]), &[n, k]);
    let at = |e: &Expr| util::subst(e, n, &util::n(m));
    let whole = |e: &Expr| num::eval(&at(e), &env).filter(|c| c.1 == 0.0 && (c.0 - c.0.round()).abs() < 1e-12).map(|c| c.0 as i64);
    let (a, b) = (whole(lo)?, whole(hi)?);
    if b - a > 2000 {
        return None;
    }
    let g = at(f);
    let (s, size) = (a..=b).try_fold((num::C::re(0.0), 1.0), |(s, z), i| num::eval(&util::subst(&g, k, &util::n(i)), &env).map(|t| (s + t, z + t.abs())))?;
    let c = num::eval(&at(claim), &env)?;
    (s.0.is_finite() && c.0.is_finite() && (s - c).abs() > 1e-8 * (size + c.abs())).then_some((s, c))
}
fn search(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr, n: &Expr, claim: Option<&Expr>) -> Result<SumProof, String> {
    let (f, lo, hi) = (util::tidy(f), util::tidy(lo), util::tidy(hi));
    let mut p = Problem::read(&f, k, &lo, &hi, n)?;
    let nv = p.ctx.vars.len();
    let z = zeilberger(&p.f, 6, nv).ok_or("no recurrence of order up to 6 was found")?;
    if z.a.iter().chain(z.cert.f.iter().map(|f| &f.0)).any(|q| q.len() > 1000) {
        return Err("the certificate would have thousands of terms, too long to be useful".into());
    }
    // smallest n and least trimming for which the summation step is legitimate
    let mut why = String::new();
    let mut hit = None;
    'find: for n0 in 0..=8 {
        for t in 0..=8 {
            let trim = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (0, 3), (2, 0), (1, 2), (2, 2)][t];
            match p.boundary(&z.a, &z.cert, n0, trim) {
                Ok(r) => {
                    hit = Some((n0, trim, r));
                    break 'find;
                }
                Err(e) => why = e,
            }
        }
    }
    let (from, trim, rhs) = hit.ok_or(format!("a recurrence exists, but summing it is not justified here: {why}"))?;
    let j = z.a.len() - 1;
    let start = settled(&z.a[j], from);
    let first = (0..=start).find(|i| (*i..=start + j as i64 + 1).all(|m| p.direct(m).is_some())).ok_or("the sum is undefined at small n")?;
    let count = (start - first) as usize + j.max(1);
    let init: Vec<Value> = (0..count + 3).map(|i| p.direct(first + i as i64)).collect::<Option<_>>().ok_or("the sum could not be evaluated at small n")?;
    let mut proof = SumProof {
        summand: f,
        k: k.clone(),
        lo,
        hi,
        n: n.clone(),
        recurrence: z.a.iter().map(|q| p.ctx.factored(q)).collect(),
        certificate: p.ctx.expr(&z.cert.rf()),
        boundary: util::sum(rhs.iter().map(|t| t.expr(&p.ctx)).collect()),
        from,
        trim,
        first,
        initial: init.iter().take(count).map(|v| v.expr(&p.ctx)).collect(),
        closed: None,
        before: vec![],
    };
    if let Some(c) = claim {
        proof.closed = Some(c.clone());
        proof.verify_inner()?;
        return Ok(proof);
    }
    let cands = closed_forms(&mut p, &z.a, &rhs, start);
    for c in cands {
        proof.closed = Some(c);
        // A form can fail at the first few n only because it is written with a denominator.
        for extra in 0..=(start + 1 - first).max(1) {
            proof.first = first + extra;
            proof.initial = init.iter().skip(extra as usize).take(count.saturating_sub(extra as usize).max(1)).map(|v| v.expr(&p.ctx)).collect();
            if proof.verify_inner().is_ok() {
                proof.before = (0..extra as usize).map(|i| (first + i as i64, init[i].expr(&p.ctx))).collect();
                return Ok(proof);
            }
        }
        proof.first = first;
        proof.initial = init.iter().take(count).map(|v| v.expr(&p.ctx)).collect();
    }
    proof.closed = None;
    proof.verify_inner()?;
    Ok(proof)
}
fn closed_forms(p: &mut Problem, a: &[Poly], rhs: &[Term], start: i64) -> Vec<Expr> {
    let j = a.len() - 1;
    let nv = p.ctx.vars.len();
    let mut out = vec![];
    // Move the starting point past zeros and poles of a ratio.
    let clean = |r: &Fac| r.f.iter().filter_map(|(q, _)| Some(settled(q, start))).max().unwrap_or(start);
    if j == 0 {
        let d = RF::new(Poly::one(), a[0].clone());
        out.push(util::sum(rhs.iter().map(|r| nice(&p.ctx, &r.times(&d))).collect()));
        return out;
    }
    if j == 1 {
        let h = Fac::from_poly(&a[0].neg()).mul(&Fac::from_poly(&a[1]).powi(-1));
        let n1 = clean(&h);
        let Some(s) = p.direct(n1) else { return out };
        if rhs.is_empty() {
            out.extend(if s.r.is_zero() { Some(int(0)) } else { from_ratio(&p.ctx, &h, n1, &s) });
            return out;
        }
        // particular solution, one end term at a time
        let mut part = vec![];
        for b in rhs {
            // Seek T = R(n) b(n) with a_1 T(n+1) + a_0 T(n) = b. With u = b/(a_1 h) the
            // difference of T/h, Gosper's y gives T = y b/(a_1 h(n+1)/h(n)).
            let Some(rb) = b.ratio(N) else { return out };
            let a1 = Fac::from_poly(&a[1]);
            let q = rb.mul(&a1).mul(&a1.shift(N, 1).powi(-1)).mul(&h.powi(-1).shift(N, 1));
            let Some(y) = gosper(&q, N, nv) else { return out };
            let Some(c) = y.mul(&h.powi(-1).rf()).div(&a[1].clone().into()) else { return out };
            part.push(b.times(&c));
        }
        // the homogeneous part fixes the starting value
        for n1 in n1..n1 + 4 {
            let d = part.iter().try_fold(p.direct(n1), |s, t| Some(s?.add(&t.eval(n1, 0)?.scale(&RF::from(-1))))).flatten();
            let Some(d) = d else { continue };
            let mut e: Vec<Expr> = part.iter().map(|t| nice(&p.ctx, t)).collect();
            if !d.r.is_zero() {
                let Some(w) = from_ratio(&p.ctx, &h, n1, &d) else { return out };
                e.push(w);
            }
            out.push(util::sum(e));
            break;
        }
        return out;
    }
    if !rhs.is_empty() {
        return out;
    }
    let ys = with_budget(8_000_000, || petkovsek(a, N, nv)).unwrap_or_default();
    if ys.is_empty() {
        return out;
    }
    let n1 = ys.iter().map(clean).max().unwrap();
    // Fit sum_i c_i y_i to the values at n1, n1+1, ...; y_i(n1) = 1.
    let mut rows: Vec<Vec<Poly>> = vec![];
    let mut w = vec![RF::from(1); ys.len()];
    let Some(unit) = (n1..n1 + 3).find_map(|i| p.direct(i).filter(|v| !v.r.is_zero())) else { return out };
    let unit = Value { r: RF::from(1), ..unit };
    for i in 0..j as i64 {
        let Some(s) = p.direct(n1 + i).and_then(|v| v.over(&unit)) else { return out };
        let row: Vec<RF> = w.iter().cloned().chain([s.neg()]).collect();
        let d = row.iter().fold(Poly::one(), |d, r| d.mul(&r.d));
        rows.push(row.iter().map(|r| r.n.mul(&d.div_exact(&r.d).unwrap())).collect());
        for (x, y) in w.iter_mut().zip(&ys) {
            let Some(r) = y.rf().at(N, &Rat::from(n1 + i)) else { return out };
            *x = x.mul(&r);
        }
    }
    let Some(sol) = crate::rf::null_vector(&rows, nv) else { return out };
    if sol[ys.len()].is_zero() {
        return out;
    }
    let parts: Option<Vec<Expr>> = ys
        .iter()
        .zip(&sol)
        .filter(|x| !x.1.is_zero())
        .map(|(y, c)| from_ratio(&p.ctx, y, n1, &unit.scale(&RF::new(c.clone(), sol[ys.len()].clone()))))
        .collect();
    out.extend(parts.map(util::sum));
    out
}
/// A term in n rewritten through its ratio when that reads better.
fn nice(ctx: &Ctx, t: &Term) -> Expr {
    let plain = t.expr(ctx);
    // a long polynomial factor is not going to read better
    if t.rat.f.iter().any(|(q, _)| q.len() > 60) {
        return plain;
    }
    for n1 in 0..4 {
        if let (Some(r), Some(v)) = (t.ratio(N), t.eval(n1, 0)) {
            if r.f.iter().all(|(q, _)| settled(q, n1) == n1) && !v.r.is_zero() {
                if let Some(e) = from_ratio(ctx, &r, n1, &v) {
                    return if e.leaves() < plain.leaves() { e } else { plain };
                }
            }
        }
    }
    plain
}
