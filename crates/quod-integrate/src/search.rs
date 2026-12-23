//! Changing variables until the field is simple enough, with a budget. A state is an
//! integral of g(t) dt together with t as a function of x; each substitution is invertible by
//! elementary functions, so a proof of non-elementarity in any state applies to the original.
use crate::liouville;
use crate::num;
use crate::ops::*;
use crate::pmint::*;
use crate::pretty;
use crate::tower::*;
use crate::verify::Env;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::Poly;
use std::rc::Rc;

pub const TABLE: &str = "the table of basic integrals";
const RISCH: &str = "the parallel Risch method";

#[derive(Clone)]
pub struct State {
    pub g: Expr,
    pub var: Expr,
    /// The variable in terms of the original one.
    pub back: Expr,
    /// Already integrated, in terms of the original variable.
    pub acc: Expr,
    pub samples: Rc<Vec<Env>>,
    pub how: Vec<String>,
    names: Rc<Vec<Expr>>,
}
pub struct Hit {
    pub f: Expr,
    pub conditions: Vec<Expr>,
    pub how: Vec<String>,
    pub by: &'static str,
}
pub struct Search<'a> {
    pub x: Expr,
    pub fuel: Fuel,
    pub fresh: usize,
    /// Called with each antiderivative in x; returns true to stop.
    pub accept: &'a mut dyn FnMut(Hit) -> bool,
    pub impossible: Option<String>,
    seen: Vec<Expr>,
}
/// Rough difficulty: radicals first, their degree next, then the number of generators.
fn cost(t: &Tower, f: &Elem) -> usize {
    let on = t.support(&[f]);
    let mut c = 0;
    for i in 1..on.len() {
        if !on[i] {
            continue;
        }
        if t.g[i].cst {
            c += 1;
            continue;
        }
        c += match &t.g[i].kind {
            Kind::Root(m, r) => 6 + 3 * (0..r.n.nvars()).map(|v| r.n.degree(v) as usize).sum::<usize>() + 2 * *m as usize,
            Kind::Cos | Kind::Cosh => 0,
            Kind::Log(a) | Kind::Prim(_, a) => 3 + (a.n.len() + a.d.len()) / 2,
            _ => 3,
        };
    }
    c + (f.n.len() + f.d.len()) / 6 + (f.d.nvars() > 0) as usize * f.d.degree(0) as usize / 3
}
impl<'a> Search<'a> {
    pub fn new(x: &Expr, fuel: Fuel, accept: &'a mut dyn FnMut(Hit) -> bool) -> Search<'a> {
        Search { x: x.clone(), fuel, fresh: 0, accept, impossible: None, seen: vec![] }
    }
    fn var(&mut self) -> Expr {
        self.fresh += 1;
        s(&format!("u\u{1}{}", self.fresh))
    }
    fn emit(&mut self, st: &State, f: Found, by: &'static str) -> bool {
        let g = add(&st.acc, &subst(&f.f, &st.var, &st.back));
        (self.accept)(Hit { f: g, conditions: f.conditions, how: st.how.clone(), by })
    }
    /// Work outwards from f, easiest field first. Returns true if an answer was accepted.
    pub fn run(&mut self, f: &Expr, samples: Rc<Vec<Env>>) -> bool {
        let x = self.x.clone();
        let st = State { g: f.clone(), var: x.clone(), back: x.clone(), acc: i(0), samples, how: vec![], names: letters(f) };
        // sin(a x + b): make the angle itself the variable
        let mut shift = None;
        f.any(&mut |t| {
            if let (Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc" | "Sinh" | "Cosh" | "Tanh"), [u]) = (t.head_name(), t.args()) {
                if let Some((a, b)) = linear(u, &x) {
                    if !b.is_int(0) {
                        shift = Some((a, b, u.clone()));
                    }
                }
            }
            shift.is_some()
        });
        let mut open: Vec<(usize, State)> = vec![];
        if let Some((a, b, w)) = shift {
            let u = self.var();
            let phi = div(&sub(&u, &b), &a);
            open.extend(self.change(&st, f, &phi, &u, &w, "substitute").map(|s| (0, s)));
        }
        open.extend(self.inner(&st).into_iter().map(|s| (0, s)));
        if let Some(g) = harmonics(f, &x) {
            open.push((0, State { g, how: vec!["write products of sines and cosines as sums".into()], ..st.clone() }));
        }
        open.push((1, st));
        let mut done: Vec<(Tower, Elem, State)> = vec![];
        let mut steps = 0;
        let mut hyper = None;
        while !open.is_empty() && steps < 26 && self.fuel.left() > 0 {
            let k = (0..open.len()).min_by_key(|&k| open[k].0).unwrap();
            let (_, st) = open.swap_remove(k);
            steps += 1;
            if let Some(r) = direct(&st.g, &st.var) {
                if self.emit(&st, Found { f: r, conditions: vec![] }, TABLE) {
                    return true;
                }
            }
            let Ok((mut t, es)) = Tower::build(&[st.g.clone()], &st.var, st.samples.clone(), self.fuel.clone()) else { continue };
            t.note_logands(&st.g);
            let fe = es[0].clone();
            if fe.is_zero() {
                if self.emit(&st, Found { f: i(0), conditions: vec![] }, "nothing left to integrate") {
                    return true;
                }
                continue;
            }
            if t.is_const(&fe) {
                // locally constant, such as |x|/x
                if self.emit(&st, Found { f: mul(&t.expr(&fe), &st.var), conditions: vec![] }, TABLE) {
                    return true;
                }
                continue;
            }
            if self.impossible.is_none() {
                if let Ok(Some(r)) = liouville::prove(&t, &fe) {
                    self.impossible = Some(told(&st, &x, r));
                }
            }
            if let (true, Some(r)) = (hyper.is_none(), liouville::chebyshev(&st.g, &st.var)) {
                self.impossible.get_or_insert(told(&st, &x, r));
                hyper = crate::special::binomial(&st.g, &st.var).map(|f| (f, st.clone()));
            }
            if self.impossible.is_none() {
                let r = attempt(&mut t, &fe, &Options { excess: 1, extra_den: 0, specials: false });
                if let Ok(Some(r)) = r {
                    if self.emit(&st, r, RISCH) {
                        return true;
                    }
                }
                if let Ok(Some(r)) = crate::rational::integrate(&mut t, &fe) {
                    if self.emit(&st, Found { f: r, conditions: vec![] }, "partial fractions and logarithms of the roots") {
                        return true;
                    }
                }
            }
            for next in self.moves(&t, &fe, &st) {
                if next.g.leaves() > 400 || !self.new_state(&next.g, &next.var) {
                    continue;
                }
                if let Ok((t2, e2)) = Tower::build(&[next.g.clone()], &next.var, next.samples.clone(), self.fuel.clone()) {
                    // keep only the normalised integrand: signs settled, parity used up
                    let g = merged_roots(&t2, &e2[0], &next.samples).unwrap_or_else(|| t2.expr(&e2[0]));
                    if !self.new_state(&g, &next.var) && g != next.g {
                        continue;
                    }
                    // what is left after parts is usually the point of doing them
                    let bonus = if next.how.last().is_some_and(|h| h.starts_with("integrate by parts")) { 12 } else { 0 };
                    let c = (cost(&t2, &e2[0]) + 2 * next.how.len()).saturating_sub(bonus);
                    if c < 90 {
                        open.push((c, State { g, ..next }));
                    }
                }
            }
            done.push((t, fe, st));
        }
        // A wider ansatz, then special functions, on the easiest fields.
        done.sort_by_key(|(t, f, s)| cost(t, f) + 2 * s.how.len());
        if self.impossible.is_none() {
            for (t, fe, st) in done.iter_mut().take(6) {
                if let Ok(Some(r)) = attempt(t, fe, &Options { excess: 2, extra_den: 1, specials: false }) {
                    if self.emit(st, r, RISCH) {
                        return true;
                    }
                }
            }
        }
        for o in [Options { excess: 1, extra_den: 0, specials: true }, Options { excess: 2, extra_den: 0, specials: true }] {
            for (t, fe, st) in done.iter_mut().take(12) {
                if let Ok(Some(r)) = attempt(t, fe, &o) {
                    if self.emit(st, r, RISCH) {
                        return true;
                    }
                }
            }
        }
        if let Some((f, st)) = hyper {
            return self.emit(&st, Found { f, conditions: vec![] }, "the hypergeometric series");
        }
        false
    }
    /// Substitutions u = g(x) read off the integrand: g is the argument of a function or the
    /// base of a power, and f/g' depends on x only through g.
    fn inner(&mut self, st: &State) -> Vec<State> {
        let x = st.var.clone();
        // g, the text to replace, and whether that text is c g^2 with its factor c
        let mut gs: Vec<(Expr, Expr, Option<Rat>)> = vec![];
        st.g.any(&mut |t| {
            if let Some(ts) = t.args_of("Plus") {
                for a in ts {
                    let (c, r) = split_coef(a);
                    let half: Option<Vec<Expr>> = (r.args_of("Times").map_or(vec![r.clone()], |a| a.to_vec()).iter())
                        .map(|u| {
                            let (b, k) = u.base_exp();
                            let h = mul(&k, &q(1, 2));
                            (b.is_sym("E") || h.as_rat().is_some_and(|h| h.is_int())).then(|| pow(&b, &h))
                        })
                        .collect();
                    if let Some(g) = half.map(times).filter(|g| r.contains(&x) && g.leaves() > 1 && linear(g, &x).is_none()) {
                        if !gs.iter().any(|h| h.1 == *a) {
                            gs.push((g, a.clone(), Some(c)));
                        }
                    }
                }
                return false;
            }
            for a in t.args() {
                if t.head_name() != Some("Times") && a.contains(&x) && a.leaves() > 1 && !gs.iter().any(|h| h.1 == *a) && linear(a, &x).is_none() {
                    gs.push((a.clone(), a.clone(), None));
                }
            }
            false
        });
        gs.sort_by_key(|g| std::cmp::Reverse(g.0.leaves()));
        let mut out = vec![];
        for (g, text, square) in gs.iter().take(12) {
            let u = self.var();
            let put = square.as_ref().map_or(u.clone(), |c| mul(&Expr::rat(c.clone()), &powi(&u, 2)));
            let Some(dg) = diff(g, &x) else { continue };
            let pts: Vec<Env> = st.samples.iter().filter_map(|p| num::real(g, p).map(|v| p.iter().cloned().chain([(u.clone(), v)]).collect())).collect();
            if pts.len() < 2 {
                continue;
            }
            // most candidates fail, and three points show it
            let h = div(&subst(&st.g, text, &put), &dg);
            let moved = |p: &Env, k: f64| -> Env { p.iter().map(|q| if q.0 == x { (q.0.clone(), q.1 + k) } else { q.clone() }).collect() };
            let same = |p: &Env| match (num::eval(&h, p), num::eval(&h, &moved(p, 0.0137))) {
                (Some(a), Some(b)) if a.finite() && b.finite() => a.sub(b).abs() <= 1e-6 * (a.abs() + b.abs()),
                _ => true,
            };
            if !pts.iter().take(5).all(same) {
                continue;
            }
            let Ok((t, es)) = Tower::build(&[h], &x, Rc::new(pts.clone()), self.fuel.clone()) else { continue };
            let on = t.support(&[&es[0]]);
            if on[0] || (1..on.len()).any(|i| on[i] && !t.g[i].cst) {
                continue;
            }
            let mut how = st.how.clone();
            how.push(format!("substitute {}", named(st, &self.x, g)));
            out.push(State {
                g: t.expr(&es[0]),
                var: u,
                back: subst(g, &st.var, &st.back),
                acc: st.acc.clone(),
                samples: Rc::new(pts.into_iter().map(|p| p.into_iter().filter(|q| q.0 != x).collect()).collect()),
                how,
                names: st.names.clone(),
            });
        }
        out
    }
    /// Record an integrand, whatever its variable is called; false if it was there already.
    fn new_state(&mut self, g: &Expr, var: &Expr) -> bool {
        let h = subst(g, var, &s("\u{1}"));
        if self.seen.contains(&h) {
            return false;
        }
        self.seen.push(h);
        true
    }
    /// New state for var = phi(t), t = back(var).
    fn change(&mut self, st: &State, g: &Expr, phi: &Expr, t: &Expr, back: &Expr, why: &str) -> Option<State> {
        let ng = mul(&subst(g, &st.var, phi), &diff(phi, t)?);
        self.finish(st, ng, phi, t, back, why)
    }
    fn finish(&mut self, st: &State, ng: Expr, phi: &Expr, t: &Expr, back: &Expr, why: &str) -> Option<State> {
        let mut pts = vec![];
        for p in st.samples.iter() {
            if let Some(v) = num::real(back, p) {
                let mut e: Env = p.iter().filter(|q| q.0 != st.var).cloned().collect();
                e.push((t.clone(), v));
                // stay on the branch where phi really inverts back
                let orig = p.iter().find(|q| q.0 == st.var).map(|q| q.1);
                if let (Some(w), Some(o)) = (num::real(phi, &e), orig) {
                    if (w - o).abs() < 1e-6 * (1.0 + o.abs()) {
                        pts.push(e);
                    }
                }
            }
        }
        if pts.len() < 2 {
            return None;
        }
        let mut how = st.how.clone();
        how.push(format!("{why} {}", named(st, &self.x, back)));
        Some(State {
            g: ng,
            var: t.clone(),
            back: subst(back, &st.var, &st.back),
            acc: st.acc.clone(),
            samples: Rc::new(pts),
            how,
            names: st.names.clone(),
        })
    }
    fn moves(&mut self, t: &Tower, fe: &Elem, st: &State) -> Vec<State> {
        let mut out: Vec<State> = vec![];
        if st.how.len() >= 5 {
            return out;
        }
        let x = st.var.clone();
        // do not undo the last substitution
        let was = |hs: &[&str]| st.how.last().is_some_and(|h| h.starts_with("subst")) && st.back.head_name().is_some_and(|h| hs.contains(&h));
        let g = t.expr(fe);
        let on = t.support(&[fe]);
        let live: Vec<usize> = (1..on.len()).filter(|&i| on[i] && !t.g[i].cst).collect();
        let only = |ks: &dyn Fn(usize) -> bool| live.iter().all(|&i| ks(i));
        // --- roots of linear and Moebius functions, and of powers of x
        let mut lin: Vec<(Expr, i64)> = vec![];
        for e in [&g, &st.g] {
            e.any(&mut |u| {
                if let Some([b, n]) = u.args_of("Power") {
                    if let (true, Some(r)) = (b.contains(&x), n.as_rat().filter(|r| !r.is_int())) {
                        let m = r.den().to_i64().unwrap_or(1);
                        match lin.iter_mut().find(|l| l.0 == *b) {
                            Some(l) => l.1 = quod_num::Int::from(l.1).lcm(r.den()).to_i64().unwrap_or(1),
                            None => lin.push((b.clone(), m)),
                        }
                    }
                }
                false
            });
        }
        for (b, m) in lin.iter().filter(|l| l.1 <= 12).take(6) {
            let Some((n, d)) = numden(b, &x) else { continue };
            if n.degree() <= 1 && d.degree() <= 1 {
                let (a1, b1, c1, d1) = (n.c(1), n.c(0), d.c(1), d.c(0));
                let u = self.var();
                let p = powi(&u, *m);
                // b = u^m
                let phi = div(&sub(&mul(&d1, &p), &b1), &sub(&a1, &mul(&c1, &p)));
                let back = pow(b, &q(1, *m));
                out.extend(self.change(st, &g, &phi, &u, &back, "substitute"));
            }
        }
        // --- powers of x
        let mut ks = vec![];
        for e in [&g, &st.g] {
            e.any(&mut |u| {
                if let Some([b, n]) = u.args_of("Power") {
                    if *b == x {
                        if let Some(k) = n.as_i64().map(|k| k.abs()).filter(|k| *k >= 2 && *k <= 12) {
                            if !ks.contains(&k) {
                                ks.push(k);
                            }
                        }
                    }
                }
                false
            });
        }
        let mut div2 = vec![];
        for k in &ks {
            for j in 2..=*k {
                if k % j == 0 && !div2.contains(&j) {
                    div2.push(j);
                }
            }
        }
        for k in div2.into_iter().take(6) {
            let u = self.var();
            let phi = pow(&u, &q(1, k));
            if let Some(s) = self.change(st, &g, &phi, &u, &powi(&x, k), "substitute") {
                // worthwhile only if every fractional power of u cancels
                if let Ok((t2, e2)) = Tower::build(&[s.g.clone()], &s.var, s.samples.clone(), self.fuel.clone()) {
                    let on2 = t2.support(&[&e2[0]]);
                    let stray = t2.radicals().iter().any(|&i| on2[i] && matches!(&t2.g[i].kind, Kind::Root(_, r) if r.n == Poly::var(0)));
                    if !stray {
                        out.push(State { g: t2.expr(&e2[0]), ..s });
                    }
                }
            }
        }
        // --- x^m (a + b x^n)^p with (m+1)/n + p an integer: u^s = b + a x^-n
        if let Some((c, m, p, (a, n1), (b, n2))) = liouville::binomial_form(&st.g, &x) {
            let m = m + &n1 * &p;
            let n = n2 - n1;
            let k = (m + Rat::one()) / &n + &p;
            if let (false, true, Some(sd)) = (p.is_int(), k.is_int(), p.den().to_i64().filter(|s| *s <= 8)) {
                let u = self.var();
                let (ae, be) = (Expr::rat(a), Expr::rat(b));
                let w = sub(&powi(&u, sd), &be);
                let xn = div(&ae, &w);
                let ng = times(vec![
                    c,
                    Expr::rat(-n.recip()),
                    pow(&xn, &Expr::rat(k - Rat::one())),
                    pow(&u, &Expr::rat(&p * &Rat::from(sd) + Rat::from(sd - 1))),
                    times(vec![ae.clone(), i(sd), powi(&w, -2)]),
                ]);
                let phi = pow(&xn, &Expr::rat(n.recip()));
                let back = pow(&add(&be, &mul(&ae, &pow(&x, &Expr::rat(-&n)))), &q(1, sd));
                out.extend(self.finish(st, ng, &phi, &u, &back, "substitute"));
            }
        }
        // --- one angle: tangent, sine, cosine, half-angle tangent
        for &i0 in &live {
            let ang = match &t.g[i0].kind {
                Kind::Sin(_) | Kind::Sinh(_) => t.g[i0].expr.args()[0].clone(),
                _ => continue,
            };
            let hyp = matches!(t.g[i0].kind, Kind::Sinh(_));
            let Some((a, b)) = linear(&ang, &x) else { continue };
            if was(&["ArcSin", "ArcCos", "ArcTan", "ArcSinh", "ArcTanh"]) {
                continue;
            }
            if live.iter().any(|&j| j != i0 && matches!(t.g[j].kind, Kind::Sin(_) | Kind::Sinh(_))) {
                continue;
            }
            let (sn, cs) = (t.g[i0].expr.clone(), t.g[i0 + 1].expr.clone());
            let one = i(1);
            let u = self.var();
            let u2 = powi(&u, 2);
            let sg = if hyp { -1 } else { 1 };
            let r = pow(&add(&one, &mul(&i(sg), &u2)), &q(-1, 2));
            let den = powi(&add(&one, &mul(&i(sg), &u2)), -1);
            let co = sqrt(&sub(&one, &mul(&i(sg), &u2)));
            let si = if hyp { sqrt(&sub(&u2, &one)) } else { sqrt(&sub(&one, &u2)) };
            let (tn, asn, acs, atn) = if hyp { ("Tanh", "ArcSinh", "ArcCosh", "ArcTanh") } else { ("Tan", "ArcSin", "ArcCos", "ArcTan") };
            // (sin, cos, angle, back, name)
            let modes = [
                (mul(&u, &r), r.clone(), f(atn, &u), f(tn, &ang), tn),
                (u.clone(), co, f(asn, &u), sn.clone(), if hyp { "Sinh" } else { "Sin" }),
                (si, u.clone(), f(acs, &u), cs.clone(), if hyp { "Cosh" } else { "Cos" }),
                (times(vec![i(2), u.clone(), den.clone()]), mul(&sub(&one, &mul(&i(sg), &u2)), &den), mul(&i(2), &f(atn, &u)), f(tn, &mul(&q(1, 2), &ang)), "half"),
            ];
            let has_x = g.any(&mut |t| *t == x) && subst(&subst(&g, &sn, &one), &cs, &one).contains(&x);
            for (s1, c1, inv, back, name) in modes {
                let ainv = powi(&a, -1);
                let phi = mul(&ainv, &sub(&inv, &b));
                if has_x && !matches!(name, "Tan" | "half" | "Tanh") {
                    continue;
                }
                let g1 = subst(&subst(&g, &sn, &s1), &cs, &c1);
                let Some(dphi) = diff(&phi, &u) else { continue };
                let ng = mul(&subst(&g1, &x, &phi), &dphi);
                let why = format!("substitute {}", named(st, &self.x, &back));
                // the substitution is formal, so any sample with a real image will do
                let mut pts = vec![];
                for p in st.samples.iter() {
                    if let Some(v) = num::real(&back, p) {
                        let mut e: Env = p.iter().filter(|q| q.0 != x).cloned().collect();
                        e.push((u.clone(), v));
                        let ok = |a: &Expr, b: &Expr| matches!((num::real(a, p), num::real(b, &e)), (Some(p), Some(q)) if (p - q).abs() < 1e-6 * (1.0 + p.abs()));
                        if ok(&sn, &s1) && ok(&cs, &c1) {
                            pts.push(e);
                        }
                    }
                }
                if pts.len() < 2 {
                    continue;
                }
                let mut how = st.how.clone();
                how.push(why);
                out.push(State {
                    g: ng,
                    var: u.clone(),
                    back: subst(&back, &x, &st.back),
                    acc: st.acc.clone(),
                    samples: Rc::new(pts),
                    how,
                    names: st.names.clone(),
                });
            }
        }
        // --- exponentials, logarithms, inverse functions as the new variable
        for &i0 in &live {
            let e = t.g[i0].expr.clone();
            match &t.g[i0].kind {
                Kind::Exp(..) => {
                    let Some([b, ex]) = e.args_of("Power") else { continue };
                    if b.contains(&x) {
                        continue;
                    }
                    let Some((a, c)) = linear(ex, &x) else { continue };
                    if !only(&|j| !matches!(t.g[j].kind, Kind::Sin(_) | Kind::Sinh(_)) || !linear(&t.g[j].expr.args()[0], &x).is_some()) {
                        continue;
                    }
                    let u = self.var();
                    let phi = mul(&powi(&a, -1), &sub(&div(&log(&u), &log(b)), &c));
                    let ng = mul(&subst(&subst(&g, &e, &u), &x, &phi), &diff(&phi, &u).unwrap_or(i(0)));
                    out.extend(self.finish(st, ng, &phi, &u, &e, "substitute"));
                }
                Kind::Log(a) if linear(&t.expr(a), &x).is_some() && !t.radicals().iter().any(|&r| on[r] && matches!(&t.g[r].kind, Kind::Root(_, q) if (1..q.n.nvars()).all(|j| !q.n.has_var(j)))) => {
                    let u = self.var();
                    let Some((a, b)) = linear(&t.expr(a), &x) else { continue };
                    let phi = div(&sub(&exp(&u), &b), &a);
                    let ng = mul(&subst(&subst(&g, &e, &u), &x, &phi), &div(&exp(&u), &a));
                    out.extend(self.finish(st, ng, &phi, &u, &e, "substitute"));
                }
                Kind::Prim(h @ ("ArcSin" | "ArcCos" | "ArcTan" | "ArcSinh" | "ArcTanh"), a) if *a == Elem::var(0) && !was(&["Sin", "Cos", "Tan", "Sinh", "Tanh"]) => {
                    let u = self.var();
                    let inv = match *h {
                        "ArcSin" => "Sin",
                        "ArcCos" => "Cos",
                        "ArcTan" => "Tan",
                        "ArcSinh" => "Sinh",
                        _ => "Tanh",
                    };
                    let phi = f(inv, &u);
                    let ng = mul(&subst(&subst(&g, &e, &u), &x, &phi), &diff(&phi, &u).unwrap_or(i(0)));
                    out.extend(self.finish(st, ng, &phi, &u, &e, "substitute"));
                }
                _ => {}
            }
        }
        // --- Euler substitution on a conic in x
        for &y in &live {
            if let Kind::Root(2, r) = &t.g[y].kind {
                if r.d.is_one() && (1..r.n.nvars()).all(|j| !r.n.has_var(j) || t.g[j].cst) && r.n.degree(0) == 2 {
                    out.extend(self.euler(t, &g, st, y, &r.n));
                }
            }
        }
        // --- reciprocal, for algebraic integrands with a pole at 0
        if !t.radicals().is_empty() && fe.d.monomial_content().first().copied().unwrap_or(0) > 0 {
            let u = self.var();
            out.extend(self.change(st, &g, &powi(&u, -1), &u, &powi(&x, -1), "substitute"));
        }
        out.extend(self.parts(t, fe, st, &live));
        out
    }
    fn euler(&mut self, t: &Tower, g: &Expr, st: &State, y: usize, r: &Poly) -> Vec<State> {
        let x = &st.var;
        let cs: Vec<Expr> = r.coeffs(0).iter().map(|c| t.poly_expr(c)).collect();
        let (c, b, a) = (&cs[0], &cs[1], &cs[2]);
        let ye = t.g[y].expr.clone();
        let val = |e: &Expr| st.samples.iter().find_map(|p| num::real(e, p)).or_else(|| num::real(e, &[]));
        let mut out = vec![];
        let sq = |e: &Expr| e.as_rat().filter(|r| !r.is_neg()).is_some_and(|r| { let s = sqrt(&Expr::rat(r)); s.as_rat().is_some() });
        let u = self.var();
        let mut forms = vec![];
        if val(a).is_some_and(|v| v > 0.0) {
            // y = u - sqrt(a) x
            let sa = sqrt(a);
            let xs = div(&sub(&powi(&u, 2), c), &add(b, &times(vec![i(2), sa.clone(), u.clone()])));
            let ys = sub(&u, &mul(&sa, &xs));
            forms.push((!sq(a), xs, ys, add(&ye, &mul(&sa, x))));
        }
        if val(c).is_some_and(|v| v > 0.0) {
            // y = x u + sqrt(c)
            let sc = sqrt(c);
            let xs = div(&sub(&times(vec![i(2), sc.clone(), u.clone()]), b), &sub(a, &powi(&u, 2)));
            let ys = add(&mul(&xs, &u), &sc);
            forms.push((!sq(c), xs, ys, div(&sub(&ye, &sc), x)));
        }
        let disc = pretty::expand_consts(&sub(&powi(b, 2), &times(vec![i(4), a.clone(), c.clone()])));
        if val(&disc).is_some_and(|v| v > 0.0) && val(a).is_some_and(|v| v < 0.0) {
            // y = (x - r) u at a root r
            let rt = div(&sub(&neg(b), &sqrt(&disc)), &mul(&i(2), a));
            let rt = pretty::expand_consts(&rt);
            // u^2 (x - r) = a (x - r2)
            let r2 = pretty::expand_consts(&sub(&neg(&div(b, a)), &rt));
            let xs = div(&sub(&mul(&powi(&u, 2), &rt), &mul(a, &r2)), &sub(&powi(&u, 2), a));
            let ys = mul(&sub(&xs, &rt), &u);
            forms.push((!sq(&disc), xs, ys, div(&ye, &sub(x, &rt))));
        }
        forms.sort_by_key(|f| f.0);
        for (_, xs, ys, back) in forms.into_iter().take(2) {
            let z = s("\u{1}y");
            let g1 = subst(&subst(&subst(g, &ye, &z), x, &xs), &z, &ys);
            let Some(dx) = diff(&xs, &u) else { continue };
            out.extend(self.finish(st, mul(&g1, &dx), &xs, &u, &back, "Euler substitution"));
        }
        out
    }
    /// int G' T = G T - int G T' for a logarithm or inverse function T.
    fn parts(&mut self, t: &Tower, fe: &Elem, st: &State, live: &[usize]) -> Vec<State> {
        let mut out = vec![];
        for &k in live.iter().rev() {
            if !matches!(t.g[k].kind, Kind::Log(_) | Kind::Prim(..)) || fe.n.degree(k) != 1 || fe.d.has_var(k) {
                continue;
            }
            if live.iter().any(|&j| t.g[j].d.has(k) || matches!(&t.g[j].kind, Kind::Root(_, r) if r.has(k))) {
                continue;
            }
            let cs = fe.n.coeffs(k);
            let Ok(a) = t.make(cs[1].clone(), fe.d.clone()) else { continue };
            let Ok(h) = t.make(cs[0].clone(), fe.d.clone()) else { continue };
            let Ok((mut t2, e2)) = Tower::build(&[t.expr(&a)], &st.var, st.samples.clone(), self.fuel.clone()) else { continue };
            let r = attempt(&mut t2, &e2[0], &Options { excess: 1, extra_den: 0, specials: false });
            let Ok(Some(r)) = r else { continue };
            if has(&r.f, &["Log", "ArcTan"]) && live.len() > 3 {
                continue;
            }
            let te = t.g[k].expr.clone();
            let dt = t.expr(&t.g[k].d);
            let mut how = st.how.clone();
            how.push(format!("integrate by parts, differentiating {}", named(st, &self.x, &te).split_once(" = ").unwrap().1));
            out.push(State {
                g: sub(&t.expr(&h), &mul(&r.f, &dt)),
                acc: add(&st.acc, &subst(&mul(&r.f, &te), &st.var, &st.back)),
                how,
                ..st.clone()
            });
            break;
        }
        out
    }
}
/// When two square roots occur only through their product, the integrand with a single root.
fn merged_roots(t: &Tower, f: &Elem, samples: &[Env]) -> Option<Expr> {
    let rs: Vec<usize> = t.radicals().into_iter().filter(|&i| f.has(i) && matches!(&t.g[i].kind, Kind::Root(2, r) if r.d.is_one())).collect();
    let [a, b] = rs[..] else { return None };
    let odd = |p: &Poly| p.terms().all(|(m, _)| m.get(a).unwrap_or(&0) % 2 == m.get(b).unwrap_or(&0) % 2);
    if !odd(&f.n) || !odd(&f.d) {
        return None;
    }
    let (Kind::Root(_, p), Kind::Root(_, q)) = (&t.g[a].kind, &t.g[b].kind) else { return None };
    if q.has(a) || p.has(b) {
        return None;
    }
    let y = sqrt(&t.poly_expr(&p.n.mul(&q.n)));
    let r = div(&mul(&t.g[a].expr, &t.g[b].expr), &y);
    let v: Vec<f64> = samples.iter().filter_map(|p| num::real(&r, p)).collect();
    let sg = v.first()?.round();
    if v.len() != samples.len() || v.iter().any(|w| (w - sg).abs() > 1e-6) || sg.abs() != 1.0 {
        return None;
    }
    let e = t.expr(f);
    // y_a y_b -> y, written as y_b = y/y_a so that every pair cancels
    let e = subst(&e, &t.g[b].expr, &times(vec![i(sg as i64), y, powi(&t.g[a].expr, -1)]));
    if e.any(&mut |u| *u == t.g[a].expr) { None } else { Some(e) }
}
/// Letters for the substitutions, skipping those the integrand uses itself.
fn letters(f: &Expr) -> Rc<Vec<Expr>> {
    let used = f.variables();
    let all = ["u", "v", "w", "p", "q", "r", "s", "t", "y", "z"].map(s).into_iter().filter(|l| !used.contains(l));
    let more = (1..=8).map(|k| s(&format!("u{k}")));
    Rc::new(std::iter::once(i(0)).chain(all.chain(more).take(8)).collect())
}
/// "v = u^2" at depth 1, and so on.
fn named(st: &State, orig: &Expr, e: &Expr) -> String {
    let d = st.how.iter().filter(|h| h.contains('=')).count().min(6);
    let old = if d == 0 { orig.clone() } else { st.names[d].clone() };
    format!("{} = {}", st.names[d + 1], subst(e, &st.var, &old))
}
/// A reason in the letters shown to the reader.
fn told(st: &State, orig: &Expr, r: String) -> String {
    if st.var == *orig {
        return r;
    }
    let d = st.how.iter().filter(|h| h.contains('=')).count().min(6);
    let how: Vec<&str> = st.how.iter().map(|h| h.trim_start_matches("substitute ")).collect();
    format!("With {}: {}", how.join(" and "), r.replace(&st.var.to_string(), &st.names[d].to_string()))
}
/// (a, b) with e = a x + b.
pub fn linear(e: &Expr, x: &Expr) -> Option<(Expr, Expr)> {
    let a = diff(e, x)?;
    if a.contains(x) || a.is_int(0) {
        return None;
    }
    let b = subst(e, x, &i(0));
    Some((a, b))
}
/// A rational function of x with rational coefficients as polynomial plus proper fraction.
pub fn proper(e: &Expr, x: &Expr) -> Option<Expr> {
    let (t, es) = Tower::build(&[e.clone()], x, Rc::new(vec![]), Fuel::new(200_000)).ok()?;
    let (n, d) = (&es[0].n, &es[0].d);
    if d.is_one() || (1..n.nvars().max(d.nvars())).any(|i| es[0].has(i)) {
        return None;
    }
    let (q, r) = n.divrem_uni(d, 0);
    Some(add(&t.poly_expr(&q), &div(&t.poly_expr(&r), &t.poly_expr(d))))
}
/// Products of sines and cosines as sums, when an angle a x has |a| > 20 or a denominator
/// above 6: such multiple angles are too long as polynomials in one sine and cosine.
fn harmonics(f: &Expr, x: &Expr) -> Option<Expr> {
    let fast = |u: &Expr| linear(u, x).and_then(|l| l.0.as_rat()).is_some_and(|a| a.abs() > Rat::from(20) || *a.den() > quod_num::Int::from(6));
    if !f.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos")) && t.args().len() == 1 && fast(&t.args()[0])) {
        return None;
    }
    let mut out = vec![];
    for t in f.args_of("Plus").map_or(vec![f.clone()], |v| v.to_vec()) {
        // (coefficient, angle, is it a cosine)
        let mut sum = vec![(i(1), i(0), true)];
        for u in t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec()) {
            let (b, k) = u.base_exp();
            let (h, n) = (b.head_name(), k.as_i64().unwrap_or(0));
            if !matches!(h, Some("Sin" | "Cos")) || !(1..=5).contains(&n) || linear(&b.args()[0], x).is_none() {
                sum.iter_mut().for_each(|s| s.0 = mul(&s.0, &u));
                continue;
            }
            let (v, cos) = (&b.args()[0], h == Some("Cos"));
            for _ in 0..n {
                sum = (sum.iter())
                    .flat_map(|(c, w, wc)| {
                        // sin sin = (cos(-) - cos(+))/2, cos sin = (sin(+) - sin(-))/2, ...
                        let c = mul(&q(1, 2), c);
                        let (lo, hi) = match (*wc, cos) {
                            (_, true) => (c.clone(), c.clone()),
                            (false, false) => (c.clone(), neg(&c)),
                            (true, false) => (neg(&c), c.clone()),
                        };
                        let cs = *wc == cos;
                        [(lo, sub(w, v), cs), (hi, add(w, v), cs)]
                    })
                    .collect();
                if sum.len() > 64 {
                    return None;
                }
            }
        }
        out.extend(sum.into_iter().map(|(c, w, cs)| match (w.is_int(0), cs) {
            (true, true) => c,
            (true, false) => i(0),
            _ => mul(&c, &crate::ops::f(if cs { "Cos" } else { "Sin" }, &pretty::tidy(&w))),
        }));
    }
    Some(pretty::tidy(&plus(out)))
}
/// c (a x + b)^r, c E^(a x + b) and c Sin[a x + b], with numbers for r, a and c, and sums of
/// these.
fn direct(e: &Expr, x: &Expr) -> Option<Expr> {
    if let Some(ts) = e.args_of("Plus") {
        return ts.iter().map(|t| direct(t, x)).collect::<Option<Vec<_>>>().map(plus);
    }
    if !e.contains(x) {
        return Some(mul(e, x));
    }
    let mut hot = None;
    for t in e.args_of("Times").map_or(vec![e.clone()], |a| a.to_vec()) {
        if t.contains(x) && hot.replace(t).is_some() {
            return None;
        }
    }
    let hot = hot?;
    if let (Some(h @ ("Sin" | "Cos")), [u]) = (hot.head_name(), hot.args()) {
        let (a, _) = linear(u, x).filter(|l| l.0.as_rat().is_some())?;
        let (g, sg) = if h == "Sin" { ("Cos", -1) } else { ("Sin", 1) };
        return Some(times(vec![i(sg), e.clone(), powi(&hot, -1), powi(&a, -1), f(g, u)]));
    }
    let (b, k) = hot.base_exp();
    if let Some(r) = k.as_rat() {
        let (a, _) = linear(&b, x)?;
        let r1 = r + Rat::one();
        if a.as_rat().is_none() {
            return None;
        }
        if r1.is_zero() {
            return Some(times(vec![e.clone(), b.clone(), powi(&a, -1), log(&b)]));
        }
        return Some(times(vec![e.clone(), b, powi(&a, -1), Expr::rat(r1.recip())]));
    }
    let (a, _) = linear(&k, x).filter(|l| b.is_sym("E") && l.0.as_rat().is_some())?;
    Some(div(e, &a))
}
struct Cf(Vec<Expr>);
impl Cf {
    fn degree(&self) -> usize {
        self.0.len() - 1
    }
    fn c(&self, k: usize) -> Expr {
        self.0.get(k).cloned().unwrap_or(i(0))
    }
}
/// Numerator and denominator of a rational function of x as coefficient lists.
fn numden(e: &Expr, x: &Expr) -> Option<(Cf, Cf)> {
    let (t, es) = Tower::build(&[e.clone()], x, Rc::new(vec![]), Fuel::new(200_000)).ok()?;
    let on = t.support(&[&es[0]]);
    if (1..on.len()).any(|i| on[i] && !t.g[i].cst) {
        return None;
    }
    let f = |p: &Poly| Cf(p.coeffs(0).iter().map(|c| t.poly_expr(c)).collect());
    Some((f(&es[0].n), f(&es[0].d)))
}
