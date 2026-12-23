//! Linear programming in exact rational arithmetic: two-phase simplex (Dantzig's rule, with
//! Bland's rule against cycling) and branch and bound for whole-number variables.
//!
//! The answer carries its own proof. [`dual_bound`] turns multipliers for the constraints into
//! a limit no feasible point can beat; an optimum is reported only after that limit has been
//! recomputed from the original data and found equal to the value reached.
use crate::{bad, no, Kind, Status, R};
use quod_num::Rat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rel {
    Le,
    Ge,
    Eq,
}
#[derive(Clone, Debug)]
pub struct Row {
    pub a: Vec<Rat>,
    pub rel: Rel,
    pub b: Rat,
}
#[derive(Clone, Debug)]
pub struct Problem {
    pub maximize: bool,
    pub c: Vec<Rat>,
    pub rows: Vec<Row>,
    /// Limits of each variable; None means unlimited.
    pub lower: Vec<Option<Rat>>,
    pub upper: Vec<Option<Rat>>,
    /// Which variables must be whole numbers.
    pub integer: Vec<bool>,
}
impl Problem {
    /// Continuous variables, all at least zero.
    pub fn new(maximize: bool, c: Vec<Rat>, rows: Vec<Row>) -> Problem {
        let n = c.len();
        Problem { maximize, c, rows, lower: vec![Some(Rat::zero()); n], upper: vec![None; n], integer: vec![false; n] }
    }
}
#[derive(Clone, Debug)]
pub enum Outcome {
    Optimal {
        x: Vec<Rat>,
        value: Rat,
        /// Shadow prices: how much the optimum changes per unit of each right-hand side
        /// (empty when whole numbers are required).
        dual: Vec<Rat>,
        /// Proven to be the only optimal point; false means others may be equally good.
        unique: bool,
    },
    Infeasible {
        /// Multipliers whose combination of the constraints is contradictory (empty for
        /// whole-number problems, where every branch was refuted separately).
        proof: Vec<Rat>,
    },
    Unbounded {
        x: Vec<Rat>,
        /// Going from x in this direction stays feasible and improves forever.
        ray: Vec<Rat>,
    },
}
#[derive(Clone, Debug)]
pub struct Solved {
    pub outcome: Outcome,
    pub pivots: usize,
    /// Arithmetic work done, in the units of the limit given to [`solve`].
    pub work: usize,
    pub status: Status,
}
fn dot(a: &[Rat], b: &[Rat]) -> Rat {
    a.iter().zip(b).filter(|(x, y)| !x.is_zero() && !y.is_zero()).fold(Rat::zero(), |s, (x, y)| &s + &(x * y))
}
/// A lower bound for c.x over all feasible x, from one multiplier per constraint (nonnegative
/// for >=, nonpositive for <=). None if the multipliers have wrong signs or give no bound.
pub fn dual_bound(p: &Problem, c: &[Rat], y: &[Rat]) -> Option<Rat> {
    let mut s = Rat::zero();
    for (r, y) in p.rows.iter().zip(y) {
        if (r.rel == Rel::Ge && y.is_neg()) || (r.rel == Rel::Le && y.num().signum() > 0) {
            return None;
        }
        s = &s + &(y * &r.b);
    }
    for j in 0..c.len() {
        let red = p.rows.iter().zip(y).fold(c[j].clone(), |s, (r, y)| &s - &(y * &r.a[j]));
        let end = match red.num().signum() {
            0 => continue,
            1 => p.lower[j].as_ref()?,
            _ => p.upper[j].as_ref()?,
        };
        s = &s + &(&red * end);
    }
    Some(s)
}
/// Does x satisfy every constraint and limit exactly?
pub fn feasible(p: &Problem, x: &[Rat]) -> bool {
    let fits = |v: &Rat, rel: Rel, b: &Rat| match rel {
        Rel::Le => v <= b,
        Rel::Ge => v >= b,
        Rel::Eq => v == b,
    };
    p.rows.iter().all(|r| fits(&dot(&r.a, x), r.rel, &r.b))
        && x.iter().zip(&p.lower).all(|(x, l)| l.as_ref().is_none_or(|l| x >= l))
        && x.iter().zip(&p.upper).all(|(x, u)| u.as_ref().is_none_or(|u| x <= u))
}

/// How an original variable is written with nonnegative ones.
enum Sub {
    Shift(usize, Rat),
    Flip(usize, Rat),
    Split(usize, usize),
}
struct Tableau {
    t: Vec<Vec<Rat>>,
    basis: Vec<usize>,
    /// Columns before this one may enter the basis.
    real: usize,
    pivots: usize,
    work: usize,
    limit: usize,
}
impl Tableau {
    fn pivot(&mut self, cost: &mut [Rat], r: usize, c: usize) -> R<()> {
        self.pivots += 1;
        let k = self.t[r][c].recip();
        self.t[r].iter_mut().filter(|v| !v.is_zero()).for_each(|v| *v = &*v * &k);
        let row = std::mem::take(&mut self.t[r]);
        let nz: Vec<usize> = (0..row.len()).filter(|j| !row[*j].is_zero()).collect();
        let mut work = 0;
        let mut clear = |v: &mut [Rat]| {
            let f = v[c].clone();
            if !f.is_zero() {
                for &j in &nz {
                    v[j] = &v[j] - &(&f * &row[j]);
                    work += 1 + (v[j].num().bits() + v[j].den().bits()) / 64;
                }
            }
        };
        self.t.iter_mut().filter(|v| !v.is_empty()).for_each(|v| clear(v));
        clear(cost);
        self.t[r] = row;
        self.basis[r] = c;
        self.work += work;
        if self.work > self.limit {
            return no(Kind::Budget, "The linear program is too large for exact arithmetic within the work limit.");
        }
        Ok(())
    }
    /// Reduced costs for a cost vector (last entry: minus the objective value).
    fn price(&self, c: &[Rat]) -> Vec<Rat> {
        let mut d = c.to_vec();
        for (r, b) in self.t.iter().zip(&self.basis) {
            let f = c[*b].clone();
            if !f.is_zero() {
                d.iter_mut().zip(r).for_each(|(d, v)| *d = &*d - &(&f * v));
            }
        }
        d
    }
    /// Minimise; Some(column) if unbounded along it.
    fn run(&mut self, d: &mut [Rat]) -> R<Option<usize>> {
        let w = d.len() - 1;
        let mut stalled = 0;
        loop {
            let mut enter = None;
            for j in 0..self.real {
                if d[j].is_neg() && enter.is_none_or(|e: usize| stalled < 30 && d[j] < d[e]) {
                    enter = Some(j);
                }
            }
            let Some(c) = enter else { return Ok(None) };
            let mut leave: Option<(Rat, usize)> = None;
            for i in 0..self.t.len() {
                if self.t[i][c].num().signum() > 0 {
                    let q = &self.t[i][w] / &self.t[i][c];
                    if leave.as_ref().is_none_or(|(b, k)| q < *b || (q == *b && self.basis[i] < self.basis[*k])) {
                        leave = Some((q, i));
                    }
                }
            }
            let Some((q, r)) = leave else { return Ok(Some(c)) };
            stalled = if q.is_zero() { stalled + 1 } else { 0 };
            self.pivot(d, r, c)?;
        }
    }
}

/// Default work limit: a few seconds at most.
pub const WORK: usize = 6_000_000;
/// Solve a linear (or mixed whole-number) program exactly.
pub fn solve(p: &Problem, work: usize) -> R<Solved> {
    let n = p.c.len();
    if n == 0 {
        return bad("There is no variable to choose.");
    }
    if p.rows.iter().any(|r| r.a.len() != n) || p.lower.len() != n || p.upper.len() != n || p.integer.len() != n {
        return bad(format!("Every constraint needs exactly {n} coefficients, one per variable."));
    }
    if p.integer.iter().any(|b| *b) {
        return branch(p, work);
    }
    relax(p, work)
}
fn relax(p: &Problem, limit: usize) -> R<Solved> {
    let n = p.c.len();
    // Limits that contradict each other need no simplex; fold them into a readable refusal.
    if (0..n).any(|j| matches!((&p.lower[j], &p.upper[j]), (Some(l), Some(u)) if l > u)) {
        let why = "A variable has a lower limit above its upper limit, so nothing satisfies all conditions.";
        return Ok(Solved { outcome: Outcome::Infeasible { proof: vec![] }, pivots: 0, work: 0, status: Status::exact(why) });
    }
    let c: Vec<Rat> = p.c.iter().map(|v| if p.maximize { -v } else { v.clone() }).collect();
    // Columns: substituted variables, slacks, then one artificial per row.
    let mut subs = vec![];
    let mut k = 0;
    let mut rows: Vec<(Vec<Rat>, Rel, Rat)> = p.rows.iter().map(|r| (r.a.clone(), r.rel, r.b.clone())).collect();
    for j in 0..n {
        match (&p.lower[j], &p.upper[j]) {
            (Some(l), u) => {
                if let Some(u) = u {
                    let mut a = vec![Rat::zero(); n];
                    a[j] = Rat::one();
                    rows.push((a, Rel::Le, u.clone()));
                }
                subs.push(Sub::Shift(k, l.clone()));
                k += 1;
            }
            (None, Some(u)) => {
                subs.push(Sub::Flip(k, u.clone()));
                k += 1;
            }
            _ => {
                subs.push(Sub::Split(k, k + 1));
                k += 2;
            }
        }
    }
    let m = rows.len();
    let slacks = rows.iter().filter(|r| r.1 != Rel::Eq).count();
    let real = k + slacks;
    let w = real + m;
    let spread = |a: &[Rat]| -> (Vec<Rat>, Rat) {
        let (mut v, mut shift) = (vec![Rat::zero(); w + 1], Rat::zero());
        for (a, s) in a.iter().zip(&subs) {
            match s {
                Sub::Shift(k, l) => {
                    v[*k] = a.clone();
                    shift = &shift + &(a * l);
                }
                Sub::Flip(k, u) => {
                    v[*k] = -a;
                    shift = &shift + &(a * u);
                }
                Sub::Split(k, l) => {
                    v[*k] = a.clone();
                    v[*l] = -a;
                }
            }
        }
        (v, shift)
    };
    let mut t = vec![];
    let mut sign = vec![];
    let mut s = k;
    for (i, (a, rel, b)) in rows.iter().enumerate() {
        let (mut v, shift) = spread(a);
        v[w] = b - &shift;
        if *rel != Rel::Eq {
            v[s] = Rat::from(if *rel == Rel::Le { 1 } else { -1 });
            s += 1;
        }
        let neg = v[w].is_neg();
        if neg {
            v.iter_mut().for_each(|x| *x = -&*x);
        }
        sign.push(neg);
        v[real + i] = Rat::one();
        t.push(v);
    }
    let mut tab = Tableau { t, basis: (real..w).collect(), real, pivots: 0, work: 0, limit };
    // Phase 1: drive the artificial variables to zero.
    let mut c1 = vec![Rat::zero(); w + 1];
    c1[real..w].iter_mut().for_each(|v| *v = Rat::one());
    let mut d = tab.price(&c1);
    tab.run(&mut d)?;
    // Multipliers of the original constraints, from the artificial columns.
    let mult = |d: &[Rat], base: &Rat| -> Vec<Rat> {
        (0..p.rows.len()).map(|i| { let y = base - &d[real + i]; if sign[i] { -y } else { y } }).collect()
    };
    let corrupt = || no(Kind::NotConverged, "The certificate did not check out, so no answer is given.");
    if d[w].is_neg() {
        let y = mult(&d, &Rat::one());
        let zero = vec![Rat::zero(); n];
        return if dual_bound(p, &zero, &y).is_some_and(|b| b.num().signum() > 0) {
            Ok(Solved { outcome: Outcome::Infeasible { proof: y }, pivots: tab.pivots, work: tab.work, status: Status::exact("Proved: a combination of the conditions contradicts itself, so nothing satisfies them all.") })
        } else {
            corrupt()
        };
    }
    // Swap leftover artificials out; a row without other entries is redundant and harmless.
    for i in 0..m {
        if tab.basis[i] >= real {
            if let Some(j) = (0..real).find(|j| !tab.t[i][*j].is_zero()) {
                tab.pivot(&mut d, i, j)?;
            }
        }
    }
    let (mut c2, _) = spread(&c);
    c2[w] = Rat::zero();
    let mut d = tab.price(&c2);
    let ray = tab.run(&mut d)?;
    let point = |v: &dyn Fn(usize) -> Rat, dir: bool| -> Vec<Rat> {
        let z = Rat::zero();
        subs.iter()
            .map(|s| match s {
                Sub::Shift(k, l) => &v(*k) + if dir { &z } else { l },
                Sub::Flip(k, u) => (if dir { &z } else { u }) - &v(*k),
                Sub::Split(k, l) => &v(*k) - &v(*l),
            })
            .collect()
    };
    let col = |k: usize| tab.basis.iter().position(|b| *b == k);
    let x = point(&|k| col(k).map_or(Rat::zero(), |i| tab.t[i][w].clone()), false);
    if !feasible(p, &x) {
        return corrupt();
    }
    if let Some(e) = ray {
        let r = point(&|k| if k == e { Rat::one() } else { col(k).map_or(Rat::zero(), |i| -&tab.t[i][e]) }, true);
        let zero = Rat::zero();
        let stays = p.rows.iter().all(|q| {
            let v = dot(&q.a, &r);
            match q.rel {
                Rel::Le => v <= zero,
                Rel::Ge => v >= zero,
                Rel::Eq => v.is_zero(),
            }
        }) && (0..n).all(|j| (p.lower[j].is_none() || !r[j].is_neg()) && (p.upper[j].is_none() || r[j] <= zero));
        return if stays && dot(&c, &r).is_neg() {
            Ok(Solved { outcome: Outcome::Unbounded { x, ray: r }, pivots: tab.pivots, work: tab.work, status: Status::exact("Proved: there is a direction in which every condition stays satisfied and the value improves forever.") })
        } else {
            corrupt()
        };
    }
    let y = mult(&d, &Rat::zero());
    let v = dot(&c, &x);
    if dual_bound(p, &c, &y).as_ref() != Some(&v) {
        return corrupt();
    }
    let unique = (0..real).all(|j| col(j).is_some() || d[j].num().signum() > 0);
    let flip = |v: Rat| if p.maximize { -v } else { v };
    Ok(Solved {
        outcome: Outcome::Optimal { x, value: flip(v), dual: y.into_iter().map(flip).collect(), unique },
        pivots: tab.pivots,
        work: tab.work,
        status: Status::exact("Proved in exact fractions: the point satisfies every condition, and a weighted sum of the conditions shows that nothing can do better."),
    })
}
fn branch(p: &Problem, limit: usize) -> R<Solved> {
    let mut stack = vec![Problem { integer: vec![false; p.c.len()], ..p.clone() }];
    let mut best: Option<(Vec<Rat>, Rat)> = None;
    let (mut nodes, mut pivots, mut work) = (0, 0, 0);
    while let Some(q) = stack.pop() {
        nodes += 1;
        if nodes > 4000 {
            return no(Kind::Budget, "Too many cases for the whole-number search within the work limit.");
        }
        let s = relax(&q, limit.saturating_sub(work))?;
        pivots += s.pivots;
        work += s.work + 100;
        let (x, v) = match s.outcome {
            Outcome::Infeasible { .. } => continue,
            Outcome::Unbounded { .. } => return no(Kind::NoAnswer, "Without the whole-number condition the problem has no limit, and this method cannot settle the whole-number case."),
            Outcome::Optimal { x, value, .. } => (x, value),
        };
        if best.as_ref().is_some_and(|(_, b)| if p.maximize { v <= *b } else { v >= *b }) {
            continue;
        }
        // Branch on the first fractional variable, exploring the nearer side first.
        let Some(j) = (0..x.len()).find(|j| p.integer[*j] && !x[*j].is_int()) else {
            best = Some((x, v));
            continue;
        };
        let f = Rat::from(x[j].floor());
        let (mut lo, mut hi) = (q.clone(), q);
        hi.lower[j] = Some(&f + &Rat::one());
        let up = &x[j] - &f > Rat::frac(1, 2);
        lo.upper[j] = Some(f);
        stack.extend(if up { [lo, hi] } else { [hi, lo] });
    }
    let status = Status::exact(match &best {
        Some(_) => format!("Proved in exact fractions: all {nodes} case(s) were either solved or shown unable to do better."),
        None => format!("Proved: no whole-number choice satisfies the conditions ({nodes} case(s) checked)."),
    });
    let outcome = match best {
        Some((x, value)) => Outcome::Optimal { x, value, dual: vec![], unique: false },
        None => Outcome::Infeasible { proof: vec![] },
    };
    Ok(Solved { outcome, pivots, work, status })
}
