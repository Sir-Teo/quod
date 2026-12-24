//! Shows that a differential equation has no solutions besides those of a family.
//!
//! `p_n y^(n) + ... + p_0 y = q` has one solution for each choice of `y, ..., y^(n-1)` at a point, on every interval where
//! the functions are continuous and `p_n` is not 0. So a family with `n` constants holds all of them if its Wronskian is
//! not 0 at some point of the interval, for then it is 0 at none (Abel). `y' = f(x, y)`, where `f` is a polynomial in
//! `y`, has one solution through each point (Picard and Lindelöf).
use crate::prover::{polynomial, small, vanishing, Zero};
use crate::{diff, eqn, equal, names, norm, Kind, Proof};
use quod_expr::Expr;

/// An equation for a function of `x`.
pub struct Curves<'a> {
    /// What is to be 0, with the names `ys` for y, y', y''...
    pub equation: &'a Expr,
    pub ys: &'a [Expr],
    pub x: &'a Expr,
    /// The derivative of which order has which value at which point.
    pub starts: &'a [(usize, Expr, Expr)],
}
impl Curves<'_> {
    /// The statement that every solution is `sol` for some values of `C[1]`, `C[2]`..., on each interval as above.
    pub fn claim(&self, sol: &Expr) -> Expr {
        let mut v = vec![eqn(self.equation, &Expr::from(0))];
        v.extend((1..self.ys.len()).map(|k| eqn(&self.ys[k], &Expr::call("D", vec![self.ys[0].clone(), Expr::list(vec![self.x.clone(), Expr::from(k as i64)])]))));
        v.extend(self.starts.iter().map(|(k, at, w)| eqn(&Expr::call("ReplaceAll", vec![self.ys[*k].clone(), Expr::call("Rule", vec![self.x.clone(), at.clone()])]), w)));
        Expr::call("Implies", vec![Expr::call("And", v), eqn(&self.ys[0], sol)])
    }
    /// Proves [`Curves::claim`], and that `sol` is a solution.
    pub fn only(&self, sol: &Expr) -> Option<Proof> {
        let Curves { equation: e, ys, x, starts } = *self;
        let n = ys.len().checked_sub(1).filter(|n| (1..=4).contains(n))?;
        let mut all = vec![e, sol, x];
        all.extend(ys);
        starts.iter().for_each(|s| all.extend([&s.1, &s.2]));
        if !all.into_iter().all(small) || !names::variable(x) || sol.contains(&ys[0]) || starts.iter().any(|s| s.0 > n || s.1.contains(x) || s.2.contains(x)) {
            return None;
        }
        let zero = Expr::from(0);
        // Names for the constants, to differentiate by.
        let of = |k: usize| Expr::call("C", vec![Expr::from(k as i64)]);
        let cs: Vec<Expr> = (1..=n).map(|k| Expr::sym(&format!("\u{1}c{k}"))).collect();
        let named = cs.iter().enumerate().fold(sol.clone(), |s, (k, c)| s.subst_raw(&of(k + 1), c));
        if named.any(&mut |t| t.head_name() == Some("C")) {
            return None;
        }
        let up = |f: &Expr| (0..n).try_fold(vec![f.clone()], |mut v, _| {
            v.push(diff(v.last()?, x)?);
            Some(v)
        });
        let mut proofs = vec![];
        let curve = up(&named)?;
        proofs.push(equal(&ys.iter().zip(&curve).fold(e.clone(), |e, (y, f)| e.subst_raw(y, f)), &zero)?);
        for (k, at, w) in starts {
            proofs.push(equal(&curve[*k].subst_raw(x, at), w)?);
        }
        let lead = diff(e, &ys[n])?;
        // Of the first degree in all of `v`, with coefficients that have none of them.
        let first = |e: &Expr, v: &[Expr]| v.iter().all(|y| polynomial(e, y) && diff(e, y).is_some_and(|d| v.iter().all(|z| diff(&d, z).is_some_and(|d| equal(&d, &zero).is_some()))));
        let mut given = vec![];
        let mut never = |e: &Expr| match vanishing(e) {
            (Zero::Always, _) => None,
            (Zero::Never, g) => {
                given.extend(g);
                Some(())
            }
            (Zero::Unsure, _) => {
                given.push(Expr::call("Unequal", vec![e.clone(), Expr::from(0)]));
                Some(())
            }
        };
        if starts.is_empty() {
            let used = cs.iter().filter(|c| named.contains(c)).count();
            if used < n || !first(e, ys) || !first(&named, &cs) {
                return None;
            }
            never(&lead)?;
            let rows: Vec<Vec<Expr>> = cs.iter().map(|c| up(&diff(&named, c)?)).collect::<Option<_>>()?;
            never(&determinant(&rows.iter().map(|r| &r[..n]).collect::<Vec<_>>()))?;
        } else {
            let at = &starts[0].1;
            let mut orders: Vec<usize> = starts.iter().map(|s| s.0).collect();
            orders.sort_unstable();
            // Through a point: linear, or y' = f(x, y) with a polynomial in y.
            let steep = n == 1 && polynomial(e, &ys[0]) && first(e, &ys[1..]) && equal(&diff(&lead, &ys[0])?, &zero).is_some();
            if starts.iter().any(|s| s.1 != *at) || orders != (0..n).collect::<Vec<_>>() || cs.iter().any(|c| named.contains(c)) || !(steep || first(e, ys)) {
                return None;
            }
            // The equation has to mean something at the point itself.
            let there = |e: &Expr| e.subst_raw(x, at);
            if !norm::attempt(|m| m.norm(&there(e))).is_ok_and(|r| r.1.given.is_empty()) {
                return None;
            }
            never(&there(&lead))?;
        }
        proofs.push(Proof::new(Kind::Whole, self.claim(sol), given));
        let all = Proof::all(proofs)?;
        // A condition on the constants belongs to the solution, and this is about all of them.
        let fine = !all.given.iter().any(|g| cs.iter().any(|c| g.contains(c)));
        fine.then_some(Proof { kind: Kind::Whole, claim: self.claim(sol), ..all })
    }
}
fn determinant(rows: &[&[Expr]]) -> Expr {
    if rows.len() == 1 {
        return rows[0][0].clone();
    }
    let minor = |k: usize| {
        let rest: Vec<Vec<Expr>> = rows[1..].iter().map(|r| r.iter().enumerate().filter(|x| x.0 != k).map(|x| x.1.clone()).collect()).collect();
        determinant(&rest.iter().map(|r| &r[..]).collect::<Vec<_>>())
    };
    Expr::call("Plus", (0..rows.len()).map(|k| Expr::call("Times", vec![Expr::from(1 - 2 * (k as i64 % 2)), rows[0][k].clone(), minor(k)])).collect())
}
