//! One differential equation taken apart: what is known, which letters, and whether a function is a solution.
use crate::read::{is_single, order};
use crate::tool::*;
use quod_area::{Cx, No, R};
use quod_expr::{Expr, Node};

pub struct Ode {
    /// Left side minus right side, with the letters y, y', y'' for y[x] and its derivatives.
    pub f: Expr,
    pub eq: Expr,
    pub order: usize,
    pub y: Expr,
    pub x: Expr,
    /// which derivative, where, what
    pub at: Vec<(usize, Expr, Expr)>,
}
pub fn letter(y: &Expr, k: usize) -> Expr {
    sym(&format!("{y}{}", "'".repeat(k)))
}
fn degree(h: &Expr) -> Option<(usize, &Expr)> {
    match h.node() {
        Node::Fn(i, b) if i.head_name() == Some("Derivative") && b.len() == 1 => Some((i.args().first()?.as_rat()?.to_f64() as usize, &b[0])),
        _ => Some((0, h)),
    }
}
pub fn open(cx: &Cx, e: &Expr) -> R<Ode> {
    if !is_single(e) { return cx.refuse(No::Input, "This is no differential equation that can be read here"); }
    let a = e.args();
    let (eqs, y, x) = (a[0].args(), a[1].clone(), a[2].clone());
    let flat = |e: &Expr| {
        fn go(e: &Expr, y: &Expr, x: &Expr) -> Expr {
            match e.node() {
                Node::Fn(h, a) => match degree(h).filter(|d| d.1 == y && a.len() == 1 && a[0] == *x) { Some((n, _)) => letter(y, n), None => Expr::apply(h.clone(), a.iter().map(|t| go(t, y, x)).collect()) },
                _ => e.clone(),
            }
        }
        go(e, &y, &x)
    };
    let side = |q: &Expr| { let s = q.args(); Expr::call("Plus", vec![flat(&s[0]), Expr::call("Times", vec![Expr::from(-1), flat(&s[1])])]) };
    let at = eqs[1..].iter().filter_map(|q| { let s = q.args_of("Equal")?; let Node::Fn(h, p) = s[0].node() else { return None }; let (n, _) = degree(h)?; Some((n, p.first()?.clone(), s[1].clone())) }).collect();
    Ok(Ode { f: side(&eqs[0]), eq: eqs[0].clone(), order: order(&eqs[0], &y), y, x, at })
}
impl Ode {
    /// The k-th derivative as a letter of its own, y''. Conditions that the kernel finds on the way speak about it.
    pub fn yy(&self, k: usize) -> Expr {
        letter(&self.y, k)
    }
    pub fn call(&self) -> Expr {
        Expr::apply(self.y.clone(), vec![self.x.clone()])
    }
    /// `y[x] -> e`, as DSolve has it.
    pub fn is(&self, e: Expr) -> Expr {
        list(vec![Expr::call("Rule", vec![self.call(), e])])
    }
    /// What is left when `s` is put in for y.
    pub fn residual(&self, cx: &mut Cx, s: &Expr) -> R<Expr> {
        let mut f = at(&self.f, &self.yy(0), s);
        let mut d = s.clone();
        for k in 1..=self.order {
            d = diff(cx, &d, &self.x)?;
            f = at(&f, &self.yy(k), &d);
        }
        Ok(f)
    }
    pub fn solves(&self, cx: &mut Cx, s: &Expr) -> R<Option<bool>> {
        let r = self.residual(cx, s)?;
        zero(cx, &r)
    }
    /// The same equation without what is known about one place, for the kernel.
    pub fn dsolve(&self, with: bool) -> Expr {
        let mut v = vec![self.eq.clone()];
        if with { v.extend(self.at.iter().map(|(n, a, b)| { let h = if *n == 0 { self.y.clone() } else { Expr::apply(Expr::call("Derivative", vec![Expr::from(*n as i64)]), vec![self.y.clone()]) }; equal(Expr::apply(h, vec![a.clone()]), b.clone()) })); }
        Expr::call("DSolve", vec![if v.len() == 1 { v.remove(0) } else { list(v) }, self.y.clone(), self.x.clone()])
    }
    /// y' = f(x, y), with the letter y; several when the equation has a power of y'.
    pub fn slopes(&self, cx: &mut Cx) -> R<Vec<Expr>> {
        if self.order != 1 { return Ok(vec![]); }
        let p = self.yy(1);
        // M + N y' = 0 without asking Solve
        if let Some((m, n)) = self.parts(cx)? { return Ok(vec![ask(cx, "-(mm) (oo)", &[("mm", &m), ("oo", &upside(&n))])?]); }
        Ok(roots(cx, &equal(self.f.clone(), Expr::from(0)), &p)?.unwrap_or_default())
    }
    /// M and N of M dx + N dy = 0, as they were typed, if y' stands there to the first power.
    pub fn parts(&self, cx: &mut Cx) -> R<Option<(Expr, Expr)>> {
        if self.order != 1 { return Ok(None); }
        let n = diff(cx, &self.f, &self.yy(1))?;
        if moves(cx, &n, &self.yy(1))? { return Ok(None); }
        let zero = |e: &Expr| at(e, &self.yy(1), &Expr::from(0));
        Ok(Some((zero(&self.f), zero(&n))))
    }
}
