//! Equations, systems and inequalities.
use crate::arith::*;
use crate::diff::Step;
use crate::numeric;
use crate::roots;
use crate::simplify::*;
use quod_expr::Expr;
use quod_num::{work, Rat};
use quod_poly::Poly;

#[derive(Default)]
pub struct Solved {
    pub roots: Vec<Expr>,
    pub steps: Vec<Step>,
    /// Proved: `roots` holds every solution in the domain asked for (complex numbers unless
    /// said otherwise), as long as the `conditions` hold. Never set together with `everywhere`.
    pub complete: bool,
    /// Every step kept all real solutions, so none is missing. An argument, not a checked proof.
    pub all_real: bool,
    /// Some roots are decimal approximations.
    pub approx: bool,
    /// The equation holds for every x that satisfies the `conditions`; `roots` is empty.
    pub everywhere: bool,
    /// What the answer assumes: a != 0 for a x == b, a >= 0 for Sqrt[x] == a, x != 1 for a pole.
    pub conditions: Vec<Expr>,
    /// Remarks in words, such as what happens when a condition fails.
    pub notes: Vec<String>,
    /// Roots of irreducible polynomials of degree two or more: certainly not rational.
    irrational: Vec<Expr>,
}
fn step(rule: impl Into<String>, l: &Expr, r: &Expr) -> Step {
    Step::new(rule, l.clone(), r.clone(), vec![])
}
/// lhs - rhs of an equation; a bare expression means "= 0".
pub fn residual(eq: &Expr) -> Expr {
    match eq.args_of("Equal") {
        Some([a, b]) => sub(a, b),
        _ => eq.clone(),
    }
}
fn free_int(n: usize) -> Expr {
    Expr::call("C", vec![i(n as i64)])
}
fn unequal(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Unequal", vec![a.clone(), b.clone()])
}
fn push(v: &mut Vec<Expr>, c: Expr) {
    if !v.contains(&c) {
        v.push(c);
    }
}
fn undefined(e: &Expr) -> bool {
    ["ComplexInfinity", "Indeterminate", "Infinity"].iter().any(|n| e.contains(&s(n)))
}

/// Solve one equation over the complex numbers.
pub fn solve(eq: &Expr, x: &Expr) -> Option<Solved> {
    solve_in(eq, x, Domain::default())
}
/// Solve one equation over a domain. None means no answer, never "no solutions".
pub fn solve_in(eq: &Expr, x: &Expr, dom: Domain) -> Option<Solved> {
    solved(eq, x, dom, true)
}
/// `solve` without the search through 20000 places, for those who can use only the solutions of an exact method.
pub fn exactly(eq: &Expr, x: &Expr) -> Option<Solved> {
    solved(eq, x, Domain::default(), false)
}
fn solved(eq: &Expr, x: &Expr, dom: Domain, seek: bool) -> Option<Solved> {
    let exact = if inexact(eq) { exact_decimals(eq) } else { eq.clone() };
    let mut out = unrestricted(&exact, x, seek)?;
    if dom != Domain::default() {
        restrict(&mut out, &residual(&exact), x, dom)?;
    }
    if inexact(eq) && !out.roots.is_empty() {
        out.roots = out.roots.iter().map(decimal).collect();
        out.approx = out.roots.iter().any(inexact);
    }
    let mut conds = vec![];
    out.conditions.iter().flat_map(tidy).for_each(|c| push(&mut conds, c));
    out.conditions = conds;
    Some(out)
}
/// A shorter form of the same condition; empty if it always holds.
pub fn tidy(c: &Expr) -> Vec<Expr> {
    if !matches!(c.head_name(), Some("Greater" | "GreaterEqual" | "Less" | "LessEqual")) || c.args().len() != 2 {
        return vec![c.clone()];
    }
    if let [v] = &c.variables()[..] {
        match inequality(c, v) {
            Some(r) if r.is_sym("True") => return vec![],
            Some(r) if !r.is_sym("False") && r.leaves() <= c.leaves() => return r.args_of("And").map_or(vec![r.clone()], |a| a.to_vec()),
            _ => {}
        }
    }
    let (a, b) = (&c.args()[0], &c.args()[1]);
    let (k, g) = split_coef(&together(a));
    if b.is_int(0) && k.as_rat().is_some_and(|k| !k.is_neg()) { vec![Expr::call(c.head_name().unwrap(), vec![g, b.clone()])] } else { vec![c.clone()] }
}
fn inexact(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.node(), quod_expr::Node::Real(_) | quod_expr::Node::Dec(..)))
}
/// Decimals in the input stand for the fractions they spell.
fn exact_decimals(e: &Expr) -> Expr {
    map(&e.clone(), &|t| match t.node() {
        quod_expr::Node::Real(v) => Rat::parse(&format!("{v}")).map(Expr::rat),
        quod_expr::Node::Dec(r, _) => Some(Expr::rat(r.clone())),
        _ => None,
    })
}
fn decimal(r: &Expr) -> Expr {
    if let Some(v) = numeric::ball_const(r, 200) {
        return Expr::real(v.to_f64());
    }
    numeric::eval(r, &[]).filter(|v| v.finite()).map_or(r.clone(), numeric::complex_expr)
}
const REAL_ONLY: &str = "This holds for real values; it can fail for complex ones.";
/// |x|^2 = x^2 holds on the real line only.
fn fails_off_axis(eq: &Expr, x: &Expr) -> bool {
    let Some([a, b]) = eq.args_of("Equal") else { return false };
    let env = |k: usize| a.variables().into_iter().chain(b.variables()).map(|v| { let im = if v == *x { 4.3 - 2.0 * k as f64 } else { 0.0 }; (v, numeric::c(0.7 + 0.4 * k as f64, im)) }).collect::<Vec<_>>();
    (0..4).any(|k| numeric::eval(a, &env(k)).zip(numeric::eval(b, &env(k))).is_some_and(|(p, q)| p.finite() && q.finite() && (p.re - q.re).hypot(p.im - q.im) > 1e-6 * (p.abs() + q.abs())))
}
fn unrestricted(eq: &Expr, x: &Expr, seek: bool) -> Option<Solved> {
    let e = residual(eq);
    let mut out = Solved::default();
    let everywhere = |out: Solved| {
        let notes = if fails_off_axis(eq, x) { vec![REAL_ONLY.to_string()] } else { vec![] };
        Some(Solved { everywhere: true, complete: false, conditions: poles(&e, x), notes, ..out })
    };
    if !e.contains(x) {
        return if quod_check::prove_zero(&e) {
            everywhere(out)
        } else if nonzero(&e) {
            Some(Solved { complete: true, all_real: true, ..out })
        } else {
            None
        };
    }
    let zero = i(0);
    let (top, _) = numden(&e);
    let mut n = settled(&top)?;
    if n.is_int(0) {
        return everywhere(out);
    }
    if n != e {
        out.steps.push(step("Bring everything to one side over a common denominator", eq, &Expr::call("Equal", vec![n.clone(), zero.clone()])));
    }
    if let Some(mut cs) = coeffs(&n, x) {
        // Radicals of parameters can hide a zero coefficient too.
        let k = cs.len();
        while cs.last().is_some_and(|c| c.as_rat().is_none() && quod_check::prove_zero(c)) {
            cs.pop();
        }
        if cs.is_empty() {
            return everywhere(out);
        }
        if cs.len() < k {
            n = from_coeffs(&cs, x);
        }
        if cs.len() == 1 {
            // A nonzero constant, or a condition on the parameters alone
            let c = &cs[0];
            if c.variables().is_empty() && !nonzero(c) {
                return None;
            }
            out.conditions = nonzero_conditions(c);
            out.notes = out.conditions.iter().filter_map(|c| excluded(&e, x, c)).collect();
            out.complete = true;
            out.all_real = true;
            return Some(out);
        }
        let r = poly_roots(&n, &cs, x, &mut out.steps)?;
        out = Solved { steps: out.steps, ..r };
        out.notes = out.conditions.iter().filter_map(|c| excluded(&e, x, c)).collect();
        discard_poles(&mut out, &e, x);
        return Some(out);
    }
    if quod_check::prove_zero(&e) {
        return everywhere(out);
    }
    if holds_widely(&e, x) {
        return None; // true on an interval: isolated roots would misrepresent it
    }
    let mut w = Walk { steps: out.steps, ..Walk::default() };
    let solved = transcendental(&n, x, &mut w, &[], 0);
    if solved {
        // Squaring and inverting can add false solutions; keep only those that satisfy the equation.
        let mut found = vec![];
        let mut gaps = false;
        for (r, conds) in std::mem::take(&mut w.out) {
            let r = if r.contains(&free_int(1)) { expand(&r) } else { simplify(&r) };
            if found.iter().any(|f: &(Expr, Vec<Expr>)| f.0 == r) {
                continue;
            }
            match fits(&e, x, &r, &conds) {
                Some(Some(c)) => {
                    gaps |= members(&r).iter().any(undefined);
                    found.push((r, c));
                }
                Some(None) => {
                    // A false solution is named, and why it is none.
                    let v = simplify(&subst(&e, x, &r));
                    if v.is_number() && !v.is_int(0) && w.steps.len() < 30 {
                        w.steps.push(step("This is no solution. Put into the equation, with everything on one side, it does not give 0", &Expr::call("Equal", vec![x.clone(), r]), &Expr::call("Unequal", vec![v, i(0)])));
                    }
                }
                None => return None,
            }
        }
        let mut found = settle(found, &mut w.conditions)?;
        sort_roots(&mut found);
        out = Solved { roots: merge_families(found), steps: w.steps, all_real: !w.lost, conditions: w.conditions, ..Solved::default() };
        out.notes = out.conditions.iter().filter_map(|c| excluded(&e, x, c)).collect();
        discard_poles(&mut out, &e, x);
        if gaps {
            out.notes.push("Integers C[1] that make a solution undefined are left out.".into());
        }
        if !out.roots.is_empty() || out.all_real && e.variables().len() == 1 {
            return Some(out);
        }
        if e.variables().len() > 1 {
            return None; // an empty list would claim too much
        }
    } else {
        out.steps = w.steps;
    }
    if !seek {
        return None;
    }
    // Locate real roots numerically. This never hides roots an exact method failed to find.
    let v = roots::search(&simple_zeros(&e), x);
    if v.roots.is_empty() && !solved {
        return None;
    }
    out.approx = v.roots.iter().any(|r| r.as_rat().is_none() && matches!(r.node(), quod_expr::Node::Real(_)));
    out.roots = v.roots;
    out.all_real = false;
    let r = roots::RANGE as i64;
    out.notes.push(format!("Found by a numerical search for real solutions between -{r} and {r}; there may be others."));
    if v.more {
        out.notes.push("There are more solutions than shown; these are the ones closest to 0.".into());
    }
    for t in v.touching.iter().take(4) {
        out.notes.push(format!("There may also be a double solution near {}.", Expr::real(*t)));
    }
    Some(out)
}
/// The same zeros without repetition: (x - cos x)^2 changes no sign, but x - cos x does.
fn simple_zeros(e: &Expr) -> Expr {
    let g = factor(e);
    let ts = g.args_of("Times").map_or(vec![g.clone()], |v| v.to_vec());
    let repeated = |t: &Expr| t.base_exp().1.as_i64().is_some_and(|n| n > 1);
    if ts.iter().any(repeated) { times(ts.iter().map(|t| if repeated(t) { t.base_exp().0 } else { t.clone() }).collect()) } else { e.clone() }
}
fn nonzero(e: &Expr) -> bool {
    if !e.variables().is_empty() {
        return false;
    }
    let sure = |e: &Expr| numeric::sign_real(e).is_some_and(|s| s != 0);
    sure(e) || numeric::complex_parts(e).is_some_and(|(a, b)| sure(&a) || sure(&b))
}
/// The numerator `e` without those coefficients that are numbers equal to 0, however they are written: that K is not 0 in
/// `K x == 1` is not to be taken for granted. None if it is not known of one of them.
fn settled(e: &Expr) -> Option<Expr> {
    let odd = |e: &Expr| e.variables().is_empty() && !e.is_number() && !e.contains(&free_int(1));
    if !e.any(&mut |t| !t.is_atom() && odd(t) || t.is_sym("Pi") || t.is_sym("E")) {
        return Some(e.clone());
    }
    let Some((c, f)) = ratform(e) else { return Some(e.clone()) };
    let fixed: Vec<bool> = c.kernels.iter().map(odd).collect();
    if !fixed.contains(&true) {
        return Some(e.clone());
    }
    let mut groups: Vec<(Vec<u32>, Poly)> = vec![];
    for (m, k) in f.0.terms() {
        let side = |keep: bool| m.iter().enumerate().map(|(j, n)| if fixed[j] == keep { *n } else { 0 }).collect::<Vec<u32>>();
        let (outer, inner) = (side(false), Poly::term(side(true).into_iter().collect(), k.clone()));
        match groups.iter_mut().find(|g| g.0 == outer) {
            Some(g) => g.1 = g.1.add(&inner),
            None => groups.push((outer, inner)),
        }
    }
    let mut out = f.0.clone();
    for (m, k) in groups {
        let v = c.expr(&k);
        if v.is_number() || nonzero(&v) {
            continue;
        }
        if !quod_check::prove_zero(&v) {
            return None;
        }
        out = out.sub(&k.mul(&Poly::term(m.into_iter().collect(), Rat::one())));
    }
    Some(if out == f.0 { e.clone() } else { c.expr(&out) })
}
/// `e` with one form for all constants in it that are proved to be equal, and with a fraction for those that are one.
pub fn one_form(e: &Expr) -> Expr {
    let mut seen: Vec<(Expr, f64, Expr)> = vec![];
    fn collect(e: &Expr, seen: &mut Vec<(Expr, f64, Expr)>) {
        if e.is_atom() || seen.iter().any(|s| s.0 == *e) || work::stopped() {
            return;
        }
        if !e.variables().is_empty() || e.contains(&free_int(1)) || matches!(e.head_name(), Some("Equal" | "List" | "And" | "Unequal" | "Less" | "LessEqual" | "Greater" | "GreaterEqual")) {
            e.args().iter().for_each(|a| collect(a, seen));
            return;
        }
        let Some(v) = numeric::real(e).filter(|v| v.is_finite() && v.abs() < 1e6) else { return };
        let same = seen.iter().find(|s| (s.1 - v).abs() < 1e-9 * (1.0 + v.abs()) && quod_check::prove_zero(&sub(e, &s.2))).map(|s| s.2.clone());
        let plain = || {
            let r = (1..=1000i64).find(|d| (v * *d as f64 - (v * *d as f64).round()).abs() < 1e-9).map(|d| q((v * d as f64).round() as i64, d))?;
            quod_check::prove_zero(&sub(e, &r)).then_some(r)
        };
        let to = same.or_else(plain).unwrap_or(e.clone());
        seen.push((e.clone(), v, to));
    }
    collect(e, &mut seen);
    if seen.iter().all(|s| s.0 == s.2) {
        return e.clone();
    }
    map(e, &|t| seen.iter().find(|s| s.0 == *t && s.0 != s.2).map(|s| s.2.clone()))
}
/// What must not be 0 for `e` to have a value: bases of negative powers, and what stands under a function with poles.
fn denominators(e: &Expr) -> Vec<Expr> {
    let mut v = vec![];
    e.any(&mut |t| {
        let d = match (t.head_name(), t.args()) {
            (Some("Power"), [b, n]) if n.as_rat().is_some_and(|r| r.is_neg()) => b.clone(),
            (Some("Tan" | "Sec"), [u]) => f("Cos", u),
            (Some("Cot" | "Csc"), [u]) => f("Sin", u),
            (Some("Log"), [u]) => u.clone(),
            _ => return false,
        };
        if !d.is_number() && !d.is_sym("E") && !(matches!(t.head_name(), Some("Log")) && d.variables().is_empty()) {
            push(&mut v, d);
        }
        false
    });
    v
}
fn poles(e: &Expr, x: &Expr) -> Vec<Expr> {
    let mut v = vec![];
    for d in denominators(e) {
        nonzero_conditions(&d).into_iter().for_each(|c| push(&mut v, c));
    }
    v.sort_by_key(|c| !c.contains(x));
    v
}
/// d != 0, one condition per factor and in solved form where possible; empty if d is never zero.
pub fn nonzero_conditions(d: &Expr) -> Vec<Expr> {
    let g = factor(d);
    let mut out = vec![];
    for t in g.args_of("Times").map_or(vec![g.clone()], |v| v.to_vec()) {
        let b = t.base_exp().0;
        let vs = b.variables();
        if vs.is_empty() || b.is_sym("E") {
            continue;
        }
        if let Some([u]) = b.args_of("Log") {
            nonzero_conditions(&sub(u, &i(1))).into_iter().for_each(|c| push(&mut out, c));
            continue;
        }
        if let ([v], Some(_)) = (&vs[..], coeffs(&b, &vs[0])) {
            if let Some(r) = unrestricted(&b, v, false).filter(|r| r.complete && !r.approx) {
                r.roots.iter().filter(|r| numeric::real(r).is_some()).for_each(|r| push(&mut out, unequal(v, r)));
                continue;
            }
        }
        push(&mut out, unequal(&b, &i(0)));
    }
    out
}
/// Attach conditions to candidates. A candidate whose conditions can never hold is dropped;
/// None if the rest need different ones, since the answer carries a single list.
fn settle<T>(found: Vec<(T, Vec<Expr>)>, conds: &mut Vec<Expr>) -> Option<Vec<T>> {
    let mut keep: Vec<(T, Vec<Expr>)> = vec![];
    for (r, c) in found {
        let mut v = vec![];
        c.iter().flat_map(tidy).for_each(|c| push(&mut v, c));
        let never = v.iter().any(|c| matches!(&c.variables()[..], [p] if inequality(c, p).is_some_and(|r| r.is_sym("False"))));
        if !never {
            keep.push((r, v));
        }
    }
    let first = keep.first().map_or(vec![], |k| k.1.clone());
    if keep.iter().any(|k| k.1.len() != first.len() || !k.1.iter().all(|c| first.contains(c))) {
        return None;
    }
    first.into_iter().for_each(|c| push(conds, c));
    Some(keep.into_iter().map(|k| k.0).collect())
}
/// The parameter value p == v at which the condition c fails.
fn special(c: &Expr) -> Option<(Expr, Expr)> {
    let [a, b] = c.args_of("Unequal")? else { return None };
    let g = sub(a, b);
    g.variables().into_iter().find_map(|p| linear(&g, &p).map(|l| (p, together(&neg(&div(&l.1, &l.0))))))
}
/// What becomes of the equation when the condition c fails.
fn excluded(e: &Expr, x: &Expr, c: &Expr) -> Option<String> {
    if c.contains(x) {
        return None;
    }
    let (p, v) = special(c)?;
    let at = subst(e, &p, &v);
    if undefined(&at) {
        return None;
    }
    let n = numden(&at).0;
    let same = n.is_int(0) || !n.contains(x) && quod_check::prove_zero(&n);
    // Not where the two sides have no value.
    let every = if denominators(e).iter().any(|d| d.contains(x)) { format!("every {x} for which both sides have a value") } else { format!("every {x}") };
    let n = if same || n.contains(x) || n.variables().is_empty() { n } else { split_coef(&factor(&n)).1.base_exp().0 };
    Some(if same {
        format!("If {p} == {v}, {every} is a solution.")
    } else if n.contains(x) {
        format!("If {p} == {v}, the equation becomes {n} == 0.")
    } else if n.variables().is_empty() {
        format!("If {p} == {v}, there is no solution.")
    } else {
        format!("If {p} == {v}, there is no solution unless {n} == 0, and then {every} is one.")
    })
}
/// Drop roots at which a denominator vanishes, and record when that depends on a parameter.
fn discard_poles(out: &mut Solved, e: &Expr, x: &Expr) {
    let all = out.roots.len();
    let dens = denominators(e);
    for d in &dens {
        if !d.contains(x) {
            nonzero_conditions(d).into_iter().for_each(|c| push(&mut out.conditions, c));
            continue;
        }
        let mut keep = vec![];
        for r in std::mem::take(&mut out.roots) {
            let at = |r: &Expr| simplify(&subst(d, x, r));
            if r.contains(&free_int(1)) {
                if let Some(v) = where_nonzero(&r, &subst(d, x, &r)) {
                    keep.extend(v);
                    continue;
                }
                let hit = members(&r).iter().map(|r| is_zero(&at(r))).collect::<Vec<_>>();
                if hit.contains(&true) {
                    nonzero_conditions(d).into_iter().for_each(|c| push(&mut out.conditions, c));
                }
                if hit.contains(&false) {
                    keep.push(r);
                }
                continue;
            }
            let v = at(&r);
            if undefined(&v) || is_zero(&v) {
                continue;
            }
            if !v.variables().is_empty() {
                nonzero_conditions(&v).into_iter().for_each(|c| push(&mut out.conditions, c));
            }
            keep.push(r);
        }
        out.roots = keep;
    }
    if out.roots.len() < all {
        let d = if let [d] = &dens[..] { d.clone() } else { Expr::list(dens) };
        out.steps.push(step("Discard values that make a denominator zero", &d, &Expr::list(out.roots.clone())));
    }
}
/// The members of the family `r` for which `d`, where C[1] is that of the family, is not 0: the family itself, those with
/// every m-th C[1], or none. None if that is not certain.
fn where_nonzero(r: &Expr, d: &Expr) -> Option<Vec<Expr>> {
    let (c1, n) = (free_int(1), s("\u{1}n"));
    let d = simplify(d);
    if !d.contains(&c1) {
        return if is_zero(&d) { Some(vec![]) } else if nonzero(&d) { Some(vec![r.clone()]) } else { None };
    }
    if !d.variables().is_empty() {
        return None;
    }
    let line = |e: &Expr| coeffs(&e.subst_raw(&c1, &n), &n).filter(|c| c.len() == 2);
    // a + b C[1] is 0 for at most one whole number, which then is a condition and no family of its own.
    if let Some(c) = line(&d) {
        let k = simplify(&neg(&div(&c[0], &c[1])));
        let whole = match k.as_rat() {
            Some(k) => k.is_int(),
            None => {
                let b = numeric::ball_const(&k, 200)?;
                let near = Expr::int((Rat::new(b.mid.clone(), quod_num::Int::ONE.shl(b.p)) + Rat::frac(1, 2)).floor());
                !nonzero(&sub(&k, &near))
            }
        };
        return (!whole).then(|| vec![r.clone()]);
    }
    // Made of sines and cosines of fractions of a turn, it comes back to the same value.
    let mut turns = vec![];
    let periodic = !d.subst_raw(&c1, &n).any(&mut |t| match (t.head_name(), t.args()) {
        (Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc"), [u]) if u.contains(&n) => {
            turns.push(coeffs(u, &n).filter(|c| c.len() == 2).and_then(|c| div(&c[1], &mul(&i(2), &s("Pi"))).as_rat()));
            false
        }
        _ => false,
    }) && {
        // C[1] stands nowhere else.
        let rest = map(&d, &|t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc")).then(|| i(0)));
        !rest.contains(&c1)
    };
    let turns: Vec<Rat> = turns.into_iter().collect::<Option<_>>()?;
    if !periodic || turns.is_empty() {
        return None;
    }
    let m = turns.iter().try_fold(1i64, |m, t| { let q = t.den().to_i64()?; Some(m / gcd(m as usize, q as usize) as i64 * q) }).filter(|m| *m <= 24)?;
    let mut fine = vec![];
    for j in 0..m {
        let v = simplify(&subst(&d, &c1, &i(j)));
        if undefined(&v) || quod_check::prove_zero(&v) {
            continue;
        }
        if !nonzero(&v) {
            return None;
        }
        fine.push(j);
    }
    if fine.len() as i64 == m {
        return Some(vec![r.clone()]);
    }
    // The shortest step that describes the rest
    let step = (1..=m).find(|t| m % t == 0 && fine.iter().all(|j| fine.contains(&((j + t) % m))))?;
    Some(fine.into_iter().filter(|j| *j < step).map(|j| expand(&subst(r, &c1, &add(&mul(&i(step), &c1), &i(j))))).collect())
}
/// A few members of the family r(C[1]).
fn members(r: &Expr) -> Vec<Expr> {
    if !r.contains(&free_int(1)) {
        return vec![r.clone()];
    }
    (0..3).chain(-3..0).map(|k| subst(r, &free_int(1), &i(k))).collect()
}
/// Does the candidate satisfy e = 0? Some(Some(conditions)) if it does when they hold,
/// Some(None) if it does not, None if it cannot be decided.
fn fits(e: &Expr, x: &Expr, r: &Expr, conds: &[Expr]) -> Option<Option<Vec<Expr>>> {
    if undefined(r) {
        return Some(None);
    }
    let constant = r.variables().is_empty() && e.variables().iter().all(|v| v == x);
    if constant && members(r).iter().all(|r| numeric::eval(r, &[]).is_some_and(|v| !v.finite())) {
        return Some(None);
    }
    let holds = |r: &Expr| {
        let v = subst(e, x, r);
        !undefined(&v) && (vanishes(&v) || vanishes(&simplify(&v)))
    };
    let ok: Vec<bool> = members(r).iter().map(holds).collect();
    if ok.iter().all(|t| *t) {
        return Some(Some(vec![]));
    }
    let c1 = free_int(1);
    if r.contains(&c1) {
        // Values such as sqrt(x) = a + b C[1] exclude half of the integers.
        if constant && ok[..3] == [true; 3] && !ok[3..].contains(&true) {
            return Some(Some(vec![Expr::call("GreaterEqual", vec![c1, i(0)])]));
        }
        if constant && !ok.contains(&true) {
            return Some(None);
        }
        // A pole may exclude single members; that is recorded later.
        let den = |r: &Expr| denominators(e).iter().any(|d| is_zero(&simplify(&subst(d, x, r))));
        return if constant && members(r).iter().zip(&ok).all(|(r, ok)| *ok || den(r)) { Some(Some(vec![])) } else { None };
    }
    if constant {
        return Some(None);
    }
    // With parameters: does the root hold exactly when the conditions do?
    let at: Vec<Expr> = conds.iter().map(|c| canon(&Expr::apply(s(c.head_name().unwrap()), c.args().iter().map(|a| simplify(&subst(a, x, r))).collect()))).collect();
    match holds_when(&subst(e, x, r), &at)? {
        true => Some(Some(at.into_iter().filter(|c| !c.variables().is_empty()).collect())),
        false => Some(None),
    }
}
/// Zero test for one candidate root: a proof if possible, else tight intervals.
fn vanishes(v: &Expr) -> bool {
    if !v.variables().is_empty() {
        return is_zero(v);
    }
    if quod_check::prove_zero(v) {
        return true;
    }
    if let Some(b) = numeric::ball_const(v, 400) {
        return b.contains_zero();
    }
    numeric::eval(v, &[]).is_some_and(|v| v.abs() < 1e-11)
}
/// Sample the parameters: Some(true) if v = 0 exactly where all conditions hold, Some(false)
/// if neither ever happens, None for anything in between.
fn holds_when(v: &Expr, conds: &[Expr]) -> Option<bool> {
    let mut vars = v.variables();
    conds.iter().flat_map(|c| c.variables()).for_each(|c| push(&mut vars, c));
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let (mut yes, mut n) = (0, 0);
    for k in 0..120 {
        let env: Vec<(Expr, numeric::C)> = vars
            .iter()
            .map(|p| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let u = (seed >> 11) as f64 / (1u64 << 53) as f64;
                (p.clone(), numeric::c((u - 0.5) * [0.7, 4.0, 25.0][k % 3], 0.0))
            })
            .collect();
        let val = |e: &Expr| numeric::eval(e, &env).filter(|v| v.finite());
        let Some(z) = val(v) else { continue };
        let sure = conds.iter().try_fold(true, |all, c| {
            let (l, r) = (val(&c.args()[0])?, val(&c.args()[1])?);
            let real = l.im.abs() < 1e-9 && r.im.abs() < 1e-9;
            let d = l.re - r.re;
            Some(all && real && match c.head_name()? { "GreaterEqual" | "Greater" => d >= 0.0, "LessEqual" | "Less" => d <= 0.0, _ => d != 0.0 })
        })?;
        if (z.abs() < 1e-8) != sure {
            return None;
        }
        n += 1;
        yes += sure as i32;
    }
    match (n, yes) {
        (n, _) if n < 20 => None,
        (_, 0) => Some(false),
        _ => Some(true),
    }
}
/// Drop single values and families that lie inside another family a + b C[1].
fn merge_families(v: Vec<Expr>) -> Vec<Expr> {
    let line = |r: &Expr| {
        let n = s("\u{1}n");
        let c = coeffs(&r.subst_raw(&free_int(1), &n), &n)?;
        (c.len() <= 2 && r.variables().is_empty()).then(|| (c[0].clone(), c.get(1).cloned().unwrap_or(i(0))))
    };
    let whole = |a: &Expr, b: &Expr| simplify(&div(a, b)).as_rat().is_some_and(|r| r.is_int());
    let l: Vec<_> = v.iter().map(line).collect();
    let inside = |j: usize, k: usize| match (&l[j], &l[k]) {
        (Some((a, b)), Some((c, d))) if j != k && !d.is_int(0) => {
            whole(b, d) && whole(&sub(a, c), d) && (j > k || !(whole(d, b) && !b.is_int(0)))
        }
        _ => false,
    };
    let keep: Vec<bool> = (0..v.len()).map(|j| !(0..v.len()).any(|k| inside(j, k))).collect();
    v.into_iter().zip(keep).filter(|t| t.1).map(|t| t.0).collect()
}
fn sort_roots(v: &mut [Expr]) {
    v.sort_by(|a, b| {
        let k = |e: &Expr| numeric::eval(e, &[]).map_or((f64::MAX, 0.0), |c| (c.re, c.im));
        let (p, q) = (k(a), k(b));
        // Conjugates may differ by rounding in the real part.
        let near = (p.0 - q.0).abs() < 1e-14 * p.0.abs() || p.0 == q.0;
        if near { p.1.total_cmp(&q.1) } else { p.0.total_cmp(&q.0) }
    });
}

// ---------- domains ----------
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Field {
    #[default]
    Complex,
    Real,
    Rational,
    Integer,
}
/// A set of numbers to solve over, such as Reals or NonNegativeIntegers.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Domain {
    pub field: Field,
    /// The relation to zero that is required: "Greater", "LessEqual", ...
    pub sign: Option<&'static str>,
}
impl Domain {
    pub const REAL: Domain = Domain { field: Field::Real, sign: None };
}
pub fn domain(e: &Expr) -> Option<Domain> {
    let n = e.as_sym()?.name();
    if n == "Complexes" {
        return Some(Domain::default());
    }
    let (sign, set) = [("NonNegative", "GreaterEqual"), ("NonPositive", "LessEqual"), ("Positive", "Greater"), ("Negative", "Less")]
        .into_iter()
        .find_map(|(p, h)| n.strip_prefix(p).map(|r| (Some(h), r)))
        .unwrap_or((None, n));
    let field = match set { "Reals" => Field::Real, "Rationals" => Field::Rational, "Integers" => Field::Integer, _ => return None };
    Some(Domain { field, sign })
}
/// Keep the roots that lie in the domain. None when membership cannot be decided.
fn restrict(out: &mut Solved, e: &Expr, x: &Expr, d: Domain) -> Option<()> {
    if out.everywhere {
        return Some(());
    }
    let mut keep = vec![];
    for r in std::mem::take(&mut out.roots) {
        let mut c = vec![];
        if member(&r, d, out.irrational.contains(&r), &mut c)? && real_valued_at(e, x, &r, &mut c)? {
            keep.push((r, c));
        }
    }
    let k = keep.len();
    out.roots = settle(keep, &mut out.conditions)?;
    if out.roots.is_empty() && k > 0 {
        return None; // dropped for every parameter value: say nothing rather than "none"
    }
    out.approx &= out.roots.iter().any(|r| r.any(&mut |t| matches!(t.node(), quod_expr::Node::Real(_))));
    Some(())
}
/// Sign of a constant, from decimals if exact arithmetic does not apply.
fn sign_of(v: &Expr) -> Option<i32> {
    numeric::sign_real(v).or_else(|| numeric::eval(v, &[]).filter(|v| v.im == 0.0 && v.re.abs() > 1e-9 && v.finite()).map(|v| v.re.signum() as i32))
}
fn is_real(v: &Expr) -> Option<bool> {
    if v.contains(&free_int(1)) {
        // Real for every integer if it is a polynomial in C[1] with real coefficients
        let n = s("\u{1}n");
        let c = coeffs(&v.subst_raw(&free_int(1), &n), &n)?;
        return c.iter().map(is_real).collect::<Option<Vec<_>>>()?.iter().all(|t| *t).then_some(true);
    }
    if v.is_number() || numeric::ball_const(v, 200).is_some() {
        return Some(true);
    }
    if let Some(t) = numeric::complex_parts(v).and_then(|(_, im)| sign_of(&im)) {
        return Some(t == 0);
    }
    numeric::eval(v, &[]).filter(|c| c.finite() && c.im.abs() > 1e-6 * (1.0 + c.abs())).map(|_| false)
}
fn member(r: &Expr, d: Domain, irrational: bool, conds: &mut Vec<Expr>) -> Option<bool> {
    let family = r.contains(&free_int(1));
    if d.field == Field::Complex {
        return Some(true);
    }
    if !r.variables().is_empty() {
        if family || r.contains(&s("I")) {
            return None;
        }
        if d.field == Field::Real {
            real_conditions(r, conds)?;
        } else {
            let n = if d.field == Field::Integer { "Integers" } else { "Rationals" };
            push(conds, Expr::call("Element", vec![r.clone(), s(n)]));
        }
        if let Some(h) = d.sign {
            push(conds, Expr::call(h, vec![r.clone(), i(0)]));
        }
        return Some(true);
    }
    if !is_real(r)? {
        return Some(false);
    }
    if d.field != Field::Real {
        if irrational {
            return Some(false);
        }
        let v = if family {
            let n = s("\u{1}n");
            coeffs(&expand(r).subst_raw(&free_int(1), &n), &n)?
        } else {
            vec![simplify(r)]
        };
        let v: Option<Vec<Rat>> = v.iter().map(|c| c.as_rat()).collect();
        match v {
            Some(v) if d.field == Field::Rational || v.iter().all(|c| c.is_int()) => {}
            Some(_) if !family => return Some(false),
            None if !family && d.field == Field::Integer => {
                // Not an integer if a tight interval misses the nearest one
                let b = numeric::ball_const(r, 200)?;
                let n = Expr::int((Rat::new(b.mid.clone(), quod_num::Int::ONE.shl(b.p)) + Rat::frac(1, 2)).floor());
                return numeric::sign_real(&sub(r, &n)).map(|t| t == 0);
            }
            _ => return None,
        }
    }
    let Some(h) = d.sign else { return Some(true) };
    if family {
        return None;
    }
    compare(h, r, &i(0))
}
fn compare(h: &str, a: &Expr, b: &Expr) -> Option<bool> {
    let t = sign_of(&sub(a, b))?;
    Some(match h { "Greater" => t > 0, "GreaterEqual" => t >= 0, "Less" => t < 0, "LessEqual" => t <= 0, "Unequal" => t != 0, _ => return None })
}
/// Over the reals every part of the equation has to be real too: no roots or logarithms of negative numbers.
fn real_valued_at(e: &Expr, x: &Expr, r: &Expr, conds: &mut Vec<Expr>) -> Option<bool> {
    let mut need = vec![];
    range_needs(e, x, &mut need);
    for c in need {
        for r in members(r) {
            let [a, b] = c.args() else { continue };
            let (a, b) = (simplify(&subst(a, x, &r)), simplify(&subst(b, x, &r)));
            if a.variables().is_empty() && b.variables().is_empty() {
                if !compare(c.head_name()?, &a, &b)? {
                    // One bad member does not settle a whole family.
                    return if r.contains(&free_int(1)) { None } else { Some(false) };
                }
            } else {
                push(conds, Expr::call(c.head_name()?, vec![a, b]));
            }
        }
    }
    Some(true)
}
/// Conditions for the parts of e that contain x to be real, given that x is.
fn range_needs(e: &Expr, x: &Expr, out: &mut Vec<Expr>) {
    e.any(&mut |t| {
        let mut need = |h: &str, a: &Expr, b: Expr| push(out, Expr::call(h, vec![a.clone(), b]));
        match (t.head_name(), t.args()) {
            (_, a) if !a.iter().any(|a| a.contains(x)) => {}
            (Some("Power"), [b, n]) if n.as_rat().is_none_or(|r| !r.is_int()) && b.contains(x) => need("GreaterEqual", b, i(0)),
            (Some("Log"), [u]) => need("Greater", u, i(0)),
            (Some("ArcSin" | "ArcCos" | "ArcTanh"), [u]) => {
                need("GreaterEqual", u, i(-1));
                need("LessEqual", u, i(1));
            }
            (Some("ArcCosh"), [u]) => need("GreaterEqual", u, i(1)),
            _ => {}
        }
        false
    });
}
/// Conditions for v to be real when its parameters are.
fn real_conditions(v: &Expr, conds: &mut Vec<Expr>) -> Option<()> {
    if v.contains(&s("I")) {
        return None;
    }
    let mut need = vec![];
    v.variables().iter().for_each(|p| range_needs(v, p, &mut need));
    for c in need {
        let [a, b] = c.args() else { continue };
        if a.variables().is_empty() {
            if !compare(c.head_name()?, a, b)? {
                return None;
            }
        } else {
            push(conds, c);
        }
    }
    Some(())
}

/// All roots of a polynomial, with repetitions removed.
fn poly_roots(n: &Expr, cs: &[Expr], x: &Expr, steps: &mut Vec<Step>) -> Option<Solved> {
    let zero = i(0);
    let (c, fr) = ratform(n)?;
    let v = c.kernels.iter().position(|t| t == x)?;
    if settled(cs.last()?).is_none_or(|c| c.is_int(0)) {
        return None; // it would not have this degree
    }
    let (fs, free): (Vec<_>, Vec<_>) = quod_poly::factor(&fr.0).1.into_iter().partition(|(p, _)| p.has_var(v));
    let mut out = Solved::default();
    // The equation keeps its degree, and is not 0 = 0, only while these stay nonzero.
    for p in free.iter().map(|(p, _)| p.clone()).chain(fs.iter().map(|(p, _): &(Poly, u32)| p.lc(v))) {
        nonzero_conditions(&c.expr(&p)).into_iter().for_each(|c| push(&mut out.conditions, c));
    }
    let fac = factor(n);
    if fs.len() > 1 || fs.iter().any(|f| f.1 > 1) {
        steps.push(step("Factor", &Expr::call("Equal", vec![n.clone(), zero.clone()]), &Expr::call("Equal", vec![fac, zero.clone()])));
    }
    let (mut with_mult, mut certain) = (vec![], true);
    for (p, m) in &fs {
        let pe = c.expr(p);
        let cs: Vec<Expr> = p.coeffs(v).iter().map(|q| c.expr(q)).collect();
        let eq0 = Expr::call("Equal", vec![pe.clone(), zero.clone()]);
        let rs = match irreducible_roots(&cs) {
            Some((rs, rule)) => {
                steps.push(step(rule, &eq0, &Expr::list(rs.iter().map(|r| Expr::call("Equal", vec![x.clone(), r.clone()])).collect())));
                rs
            }
            None => {
                let u: Vec<Rat> = p.univariate(v)?;
                out.approx = true;
                let (z, sure) = roots::polynomial(&u)?;
                certain &= sure;
                let rs: Vec<Expr> = z.into_iter().map(numeric::complex_expr).collect();
                steps.push(step("No formula in radicals was found, so compute the roots numerically", &eq0, &Expr::list(rs.clone())));
                rs
            }
        };
        for r in &rs {
            for _ in 0..*m {
                with_mult.push(r.clone());
            }
        }
        if p.degree(v) > 1 && p.univariate(v).is_some() {
            out.irrational.extend(rs.iter().cloned());
        }
        out.roots.extend(rs);
    }
    // Decimal roots are complete when isolating disks accounted for all of them.
    out.complete = if out.approx { certain } else { quod_check::prove_roots(n, cs.last()?, x, &with_mult) };
    out.all_real = true;
    sort_roots(&mut out.roots);
    Some(out)
}
/// Roots of an irreducible polynomial given by coefficients, lowest first.
fn irreducible_roots(cs: &[Expr]) -> Option<(Vec<Expr>, &'static str)> {
    let n = cs.len() - 1;
    let gaps: Vec<usize> = (1..=n).filter(|&k| !cs[k].is_int(0)).collect();
    match n {
        1 => Some((vec![together(&neg(&div(&cs[0], &cs[1])))], "Isolate the variable")),
        2 => {
            let (c, b, a) = (&cs[0], &cs[1], &cs[2]);
            let disc = factor(&sub(&powi(b, 2), &times(vec![i(4), a.clone(), c.clone()])));
            let rt = sqrt(&disc);
            let k = powi(&mul(&i(2), a), -1);
            let g = |sg: i64| {
                let e = mul(&k, &add(&neg(b), &mul(&i(sg), &rt)));
                if e.variables().is_empty() { expand(&e) } else { e }
            };
            let rule = if b.is_int(0) { "Take square roots of both sides" } else { "Quadratic formula: x = (−b ± √(b² − 4ac)) / 2a" };
            Some((vec![g(-1), g(1)], rule))
        }
        _ if gaps.len() == 1 => {
            // a x^n + c = 0
            let r = neg(&div(&cs[0], &cs[n]));
            let negative = numeric::sign_real(&r) == Some(-1);
            let base = power(&if negative { neg(&r) } else { r }, &q(1, n as i64));
            let v = (0..n as i64)
                .map(|k| {
                    let ang = mul(&q(2 * k + negative as i64, n as i64), &s("Pi"));
                    let (co, si) = (f("Cos", &ang), f("Sin", &ang));
                    let unit = if co.head_name() == Some("Cos") || si.head_name() == Some("Sin") || co.args().iter().any(|t| t.head_name() == Some("Cos")) {
                        exp(&mul(&s("I"), &ang))
                    } else {
                        add(&co, &mul(&s("I"), &si))
                    };
                    expand(&mul(&base, &unit))
                })
                .collect();
            Some((v, "Take n-th roots, including the complex ones"))
        }
        _ => {
            // Polynomial in x^k
            let k = gaps.iter().fold(0usize, |g, &e| gcd(g, e));
            if k > 1 {
                let inner: Vec<Expr> = cs.iter().step_by(k).cloned().collect();
                let (rs, _) = irreducible_roots(&inner)?;
                let mut out = vec![];
                for r in rs {
                    if k == 2 {
                        let t = denest(&r);
                        out.push(neg(&t));
                        out.push(t);
                    } else {
                        let mut c = vec![i(0); k + 1];
                        c[0] = neg(&r);
                        c[k] = i(1);
                        out.extend(irreducible_roots(&c)?.0);
                    }
                }
                return Some((out, "Solve for the power of x first, then take roots"));
            }
            None
        }
    }
}
fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}
/// sqrt(a + b sqrt(c)) = sqrt(u) + sqrt(v) when a^2 - b^2 c is a perfect square.
pub fn denest(e: &Expr) -> Expr {
    let plain = || sqrt(e);
    let Some([a, t]) = e.args_of("Plus") else { return plain() };
    let (Some(a), t2) = (a.as_rat(), powi(t, 2)) else { return plain() };
    let Some(t2) = t2.as_rat() else { return plain() };
    let w = sqrt(&Expr::rat(&a * &a - t2));
    let Some(w) = w.as_rat() else { return plain() };
    let h = Rat::frac(1, 2);
    let (u, v) = ((&a + &w) * h.clone(), (&a - &w) * h);
    if u.is_neg() || v.is_neg() {
        return plain();
    }
    let (u, v) = (sqrt(&Expr::rat(u)), sqrt(&Expr::rat(v)));
    if numeric::sign(t) == Some(-1) { sub(&u, &v) } else { add(&u, &v) }
}

/// A search for solutions of e(x) = 0 by inverting functions from the outside in.
#[derive(Default)]
struct Walk {
    /// Candidates, each with what must hold for the steps leading to it to be reversible.
    out: Vec<(Expr, Vec<Expr>)>,
    steps: Vec<Step>,
    conditions: Vec<Expr>,
    /// Some step may have dropped a real solution.
    lost: bool,
}
fn transcendental(e: &Expr, x: &Expr, w: &mut Walk, conds: &[Expr], depth: u32) -> bool {
    if depth > 6 {
        return false;
    }
    let mut forms = vec![e.clone()];
    let mut k = 0;
    while k < forms.len() && !work::stopped() {
        let mark = (w.out.len(), w.steps.len(), w.conditions.len(), w.lost);
        if by_kernels(&forms[k], x, w, conds, depth) {
            return true;
        }
        w.out.truncate(mark.0);
        w.steps.truncate(mark.1);
        w.conditions.truncate(mark.2);
        w.lost = mark.3;
        if k == 0 {
            // A product, or one common angle, may succeed where the plain form does not.
            // What a stopped rewriting leaves is worth nothing, and can be so large that even comparing it takes seconds.
            let t = trig_expand(&to_sincos(e));
            let ways: [&dyn Fn() -> Expr; 3] = [&|| factor(e), &|| one_trig(&t), &|| factor(&t)];
            for way in ways {
                if work::stopped() {
                    return false;
                }
                let g = way();
                if !work::stopped() {
                    push(&mut forms, g);
                }
            }
        }
        k += 1;
    }
    false
}
/// Solve e = 0 by treating one x-dependent kernel as the unknown, then inverting it.
fn by_kernels(e: &Expr, x: &Expr, w: &mut Walk, conds: &[Expr], depth: u32) -> bool {
    if matches!(e.head_name(), Some("Times" | "Power")) {
        // A product vanishes with one of its factors; an exponential never does.
        let mut simpler = false;
        let mut ok = true;
        for t in e.args_of("Times").map_or(vec![e.clone()], |a| a.to_vec()).iter().filter(|t| t.contains(x)) {
            let (b, n) = t.base_exp();
            match n.as_rat() {
                Some(r) if r.is_neg() => simpler = true,
                Some(_) if b == *e => {}
                Some(_) => {
                    simpler = true;
                    ok &= transcendental(&b, x, w, conds, depth + 1);
                }
                None => {
                    simpler = true;
                    w.lost |= b.contains(x);
                }
            }
        }
        if simpler {
            return ok;
        }
    }
    if let Some(cs) = coeffs(e, x) {
        let mut st = vec![];
        if let Some(r) = poly_roots(e, &cs, x, &mut st) {
            if r.approx {
                return false;
            }
            w.steps.extend(st);
            r.conditions.into_iter().for_each(|c| push(&mut w.conditions, c));
            w.out.extend(r.roots.into_iter().map(|r| (r, conds.to_vec())));
            return true;
        }
        return cs.len() == 1;
    }
    if let Some((u, v)) = two_powers(e, x) {
        w.lost |= !always_real(&u);
        return match numeric::sign_real(&v) {
            Some(1) => {
                let g = expand(&sub(&u, &log(&v)));
                w.steps.push(step("Take logarithms", &Expr::call("Equal", vec![e.clone(), i(0)]), &Expr::call("Equal", vec![g.clone(), i(0)])));
                transcendental(&g, x, w, conds, depth + 1)
            }
            // A power of a positive number is positive.
            s => s == Some(-1),
        };
    }
    let tries = [e.clone(), one_trig(&to_sincos(e)), to_sincos(e), log_join(e, x)];
    for g in &tries {
        let Some((mut c, fr)) = ratform(g) else { continue };
        let ks: Vec<usize> = (0..c.kernels.len()).filter(|&j| c.kernels[j].contains(x) && fr.0.has_var(j)).collect();
        if ks.len() == 1 {
            let k = c.kernels[ks[0]].clone();
            let u = s("\u{1}u");
            let pe = c.expr(&fr.0);
            // Swapped inside c, because e^b e^x written out would merge into e^(b + x).
            c.kernels[ks[0]] = u.clone();
            let pu = c.expr(&fr.0);
            let Some(cs) = coeffs(&pu, &u) else { continue };
            let mut st = vec![];
            let Some(r) = poly_roots(&pu, &cs, &u, &mut st).filter(|r| !r.approx) else { continue };
            r.conditions.into_iter().for_each(|c| push(&mut w.conditions, c));
            for v in &r.roots {
                w.steps.push(step(format!("Solve for ⟦{k}⟧"), &Expr::call("Equal", vec![pe.clone(), i(0)]), &Expr::call("Equal", vec![k.clone(), v.clone()])));
                if !invert(&k, v, x, w, conds, depth) {
                    return false;
                }
            }
            return true;
        }
        // A sin u + B cos u = 0  ->  tan u = -B/A
        if ks.len() == 2 {
            let (a, b) = (&c.kernels[ks[0]], &c.kernels[ks[1]]);
            let (sn, cs) = if a.head_name() == Some("Sin") { (a, b) } else { (b, a) };
            if let (Some([u]), Some([y])) = (sn.args_of("Sin"), cs.args_of("Cos")) {
                if u == y {
                    let pe = c.expr(&fr.0);
                    let t = s("\u{1}t");
                    let by_cos = together(&div(&pe, cs)).subst_raw(sn, &mul(&t, cs));
                    let g = together(&canon(&by_cos));
                    if !g.contains(x) {
                        if let Some(l) = coeffs(&g, &t).filter(|l| l.len() == 2) {
                            let v = together(&neg(&div(&l[0], &l[1])));
                            return invert(&f("Tan", u), &v, x, w, conds, depth);
                        }
                    }
                    // Rational case via t = tan(u/2)
                    let den = powi(&add(&i(1), &powi(&t, 2)), -1);
                    let g = canon(&pe.subst_raw(sn, &times(vec![i(2), t.clone(), den.clone()])).subst_raw(cs, &mul(&sub(&i(1), &powi(&t, 2)), &den)));
                    let (g, _) = numden(&g);
                    if let Some(cf) = coeffs(&g, &t) {
                        let mut st = vec![];
                        if let Some(r) = poly_roots(&g, &cf, &t, &mut st).filter(|r| !r.approx) {
                            let h = f("Tan", &mul(&q(1, 2), u));
                            // u = pi is invisible to tan(u/2)
                            let at_pi = together(&canon(&pe.subst_raw(sn, &i(0)).subst_raw(cs, &i(-1))));
                            if is_zero(&at_pi) {
                                let v = plus(vec![s("Pi"), times(vec![i(2), s("Pi"), free_int(1)])]);
                                if !transcendental(&sub(u, &v), x, w, conds, depth + 1) {
                                    return false;
                                }
                            }
                            return r.roots.iter().all(|v| invert(&h, v, x, w, conds, depth));
                        }
                    }
                }
            }
        }
        // One radical next to x itself: isolate it and raise both sides to a power.
        let rad: Vec<usize> = ks.iter().copied().filter(|&j| c.kernels[j].args_of("Power").is_some_and(|a| a[1].as_rat().is_some_and(|r| !r.is_int()))).collect();
        if let Some(&j) = rad.first() {
            let l = fr.0.coeffs(j);
            if l.len() == 2 {
                let [b, n] = c.kernels[j].args_of("Power").unwrap() else { continue };
                let n = n.as_rat().unwrap();
                if n.num().is_one() {
                    let m = n.den().to_i64().unwrap_or(2);
                    let (p, a) = (c.expr(&l[0]), c.expr(&l[1]));
                    let g = expand(&sub(&mul(&powi(&a, m), b), &powi(&neg(&p), m)));
                    w.steps.push(step("Isolate the root and raise both sides to a power (this can add false solutions, checked below)", &Expr::call("Equal", vec![mul(&a, &c.kernels[j]), neg(&p)]), &Expr::call("Equal", vec![g.clone(), i(0)])));
                    let mut conds = conds.to_vec();
                    conds.push(Expr::call("GreaterEqual", vec![div(&neg(&p), &a), i(0)]));
                    return transcendental(&g, x, w, &conds, depth + 1);
                }
            }
        }
    }
    false
}
/// c 2^x + d 5^(x + 1) = 0 and the like: `(u, v)` with `E^u = v` for the quotient of the two.
fn two_powers(e: &Expr, x: &Expr) -> Option<(Expr, Expr)> {
    let [a, b] = e.args_of("Plus")? else { return None };
    let split = |t: &Expr| {
        let (mut c, mut u) = (vec![], vec![]);
        for t in t.args_of("Times").map_or(vec![t.clone()], |a| a.to_vec()) {
            let (b, n) = t.base_exp();
            if !t.contains(x) {
                c.push(t);
            } else if positive_const(&b) {
                u.push(mul(&n, &log(&b)));
            } else {
                return None;
            }
        }
        (!u.is_empty()).then(|| (times(c), plus(u)))
    };
    let ((c, u), (d, w)) = (split(a)?, split(b)?);
    Some((sub(&u, &w), simplify(&neg(&div(&d, &c)))))
}
/// Use sin^2 = 1 - cos^2 when that leaves a single trigonometric kernel.
fn one_trig(e: &Expr) -> Expr {
    let e = canon(e);
    let count = |e: &Expr, h: &str| e.any(&mut |t| t.head_name() == Some(h));
    if !(count(&e, "Sin") && count(&e, "Cos")) {
        // cos 2x with sin x: expand the multiple angle
        return e;
    }
    let ex = trig_expand(&e);
    for (a, b) in [("Sin", "Cos"), ("Cos", "Sin")] {
        let g = map(&ex, &|t| {
            let [p, n] = t.args_of("Power")? else { return None };
            let [u] = p.args_of(a)? else { return None };
            let n = n.as_i64().filter(|n| *n > 0 && n % 2 == 0)?;
            Some(powi(&sub(&i(1), &powi(&f(b, u), 2)), n / 2))
        });
        let g = expand(&g);
        if !count(&g, a) {
            return g;
        }
    }
    e
}
/// log A + log B -> log(A B); spurious roots are filtered afterwards.
fn log_join(e: &Expr, x: &Expr) -> Expr {
    let Some(a) = e.args_of("Plus") else { return e.clone() };
    let (mut arg, mut rest) = (vec![], vec![]);
    for t in a {
        let (c, l) = split_coef(t);
        match (c.as_i64(), l.args_of("Log")) {
            (Some(k), Some([u])) if u.contains(x) => arg.push(powi(u, k)),
            _ => rest.push(t.clone()),
        }
    }
    if arg.len() < 2 {
        return e.clone();
    }
    rest.push(Expr::call("Log", vec![together(&times(arg))]));
    plus(rest)
}
/// Real for every real value of its variables?
fn always_real(e: &Expr) -> bool {
    match (e.head_name(), e.args()) {
        (None, _) => !e.is_sym("I"),
        _ if e.variables().is_empty() && numeric::sign_real(e).is_some() => true,
        (Some("Power"), [b, n]) => (n.as_int().is_some() || positive_const(b)) && always_real(b) && always_real(n),
        (Some(h), a) => matches!(h, "Plus" | "Times" | "Sin" | "Cos" | "Tan" | "ArcTan" | "Sinh" | "Cosh" | "Tanh" | "ArcSinh" | "Abs" | "Erf" | "C") && a.iter().all(always_real),
    }
}
/// Solve kernel(x) = v.
fn invert(k: &Expr, v: &Expr, x: &Expr, w: &mut Walk, conds: &[Expr], depth: u32) -> bool {
    let c1 = free_int(1);
    let n2pi = times(vec![i(2), s("Pi"), c1.clone()]);
    let npi = times(vec![s("Pi"), c1.clone()]);
    let complex = v.contains(&s("I"));
    let sign = numeric::sign_real(v);
    let a = k.args();
    let (Some(h), Some(u)) = (k.head_name(), a.first()) else { return false };
    let exponential = h == "Power" && a[1].contains(x);
    let u = if exponential { &a[1] } else { u };
    if exponential && a[0].contains(x) {
        return false;
    }
    if v.contains(&c1) {
        // A bounded function meets only finitely many members of a family.
        if matches!(h, "Sin" | "Cos") {
            let near = |n: i64| subst(v, &c1, &i(n));
            let (p, d) = (numeric::real(&near(0)), numeric::real(&sub(&near(1), &near(0))));
            let (Some(p), Some(d)) = (p, d.filter(|d| d.abs() > 0.01)) else { return false };
            let (lo, hi) = (((-1.0 - p) / d).min((1.0 - p) / d), ((-1.0 - p) / d).max((1.0 - p) / d));
            return (lo.ceil() as i64 - 1..=hi.floor() as i64 + 1).all(|n| invert(k, &simplify(&near(n)), x, w, conds, depth));
        }
        if !(h == "Power" && !exponential || h == "Log") {
            return false;
        }
    }
    // These stay real for real x only if their argument does; otherwise solutions may be missed.
    if matches!(h, "Sin" | "Cos" | "Tan" | "Sinh" | "Cosh" | "Tanh" | "Abs") {
        if h == "Abs" && !always_real(u) {
            return false; // |u| = v is then more than u = ±v
        }
        w.lost |= !always_real(u);
    }
    let mut now = conds.to_vec();
    let mut need = |h: &str, b: Expr| {
        if v.contains(x) || !v.variables().is_empty() {
            now.push(Expr::call(h, vec![v.clone(), b]));
        }
    };
    match h {
        "Power" if !exponential => need("GreaterEqual", i(0)),
        "Abs" => need("GreaterEqual", i(0)),
        "ArcSin" => {
            need("GreaterEqual", mul(&q(-1, 2), &s("Pi")));
            need("LessEqual", mul(&q(1, 2), &s("Pi")));
        }
        "ArcTan" => {
            need("Greater", mul(&q(-1, 2), &s("Pi")));
            need("Less", mul(&q(1, 2), &s("Pi")));
        }
        "ArcCos" => {
            need("GreaterEqual", i(0));
            need("LessEqual", s("Pi"));
        }
        _ => {}
    }
    let mut go = |u: &Expr, y: Expr| transcendental(&expand(&sub(u, &y)), x, w, &now, depth + 1);
    match h {
        "Power" if exponential => {
            let b = &a[0];
            if v.is_int(0) {
                return true; // never zero
            }
            let l = |v: &Expr| simplify(&div(&log(v), &log(b)));
            if b.is_sym("E") && u.contains(&s("I")) {
                // An imaginary exponent brings all the values of the logarithm into play.
                return go(u, add(&l(v), &mul(&s("I"), &n2pi)));
            }
            if complex || sign == Some(-1) {
                w.lost |= !positive_const(b) || !always_real(u);
                return true; // no real solution from this branch
            }
            w.lost |= !positive_const(b) || !always_real(u);
            transcendental(&expand(&sub(u, &l(v))), x, w, &now, depth + 1)
        }
        "Power" => {
            let Some(r) = a[1].as_rat() else { return false };
            if sign == Some(-1) && r.num().is_one() {
                return true; // principal roots are never negative
            }
            let ok = go(u, simplify(&power(v, &Expr::rat(r.recip()))));
            w.lost |= !r.num().is_one() && complex;
            ok
        }
        "Log" => go(u, exp(v)),
        "Sin" | "Cos" if complex || numeric::sign_real(&sub(&f("Abs", v), &i(1))) == Some(1) => true,
        "Sin" => {
            let t = f("ArcSin", v);
            let r = go(u, add(&t, &n2pi));
            let o = sub(&s("Pi"), &t);
            if is_zero(&sub(&o, &t)) { r } else { r && go(u, add(&o, &n2pi)) }
        }
        "Cos" => {
            let t = f("ArcCos", v);
            let r = go(u, add(&t, &n2pi));
            if t.is_int(0) || t.is_sym("Pi") { r } else { r && go(u, sub(&n2pi, &t)) }
        }
        "Tan" if complex => true,
        "Tan" => go(u, add(&f("ArcTan", v), &npi)),
        "ArcSin" => go(u, f("Sin", v)),
        "ArcCos" => go(u, f("Cos", v)),
        "ArcTan" => go(u, f("Tan", v)),
        "Sinh" => go(u, f("ArcSinh", v)),
        // tanh u = ±1 has no solution at all
        "Tanh" if v.is_int(1) || v.is_int(-1) => true,
        "Tanh" => go(u, f("ArcTanh", v)),
        "Cosh" => go(u, f("ArcCosh", v)) && go(u, neg(&f("ArcCosh", v))),
        "Abs" if complex || sign == Some(-1) => true,
        "Abs" => go(u, v.clone()) && (v.is_int(0) || go(u, neg(v))),
        _ => false,
    }
}
/// Is e = 0 at a good share of sample points? Then the equation is no longer about single values.
pub fn holds_widely(e: &Expr, x: &Expr) -> bool {
    // Five neighbouring samples in a row at rounding-error level means an interval, not a root.
    let mut run = 0;
    (0..120).any(|k| {
        let t = -9.7 + 0.1671 * k as f64;
        let zero = numeric::at(e, x, t).is_some_and(|v| v == 0.0 || v.abs() < 1e-13 * (1.0 + t.abs()) && t.abs() < 4.0)
            // A small value is not zero if intervals say otherwise.
            && Rat::from_f64(t).and_then(|r| numeric::ball(e, &[(x.clone(), quod_num::Ball::rat(&r, 300))], 300)).is_none_or(|b| b.contains_zero());
        run = if zero { run + 1 } else { 0 };
        run >= 5
    })
}

// ---------- whole requests ----------
/// The answer to Solve[equations, variables, domain].
#[derive(Default)]
pub struct Solutions {
    /// One list of rules per solution; a variable without a rule is free.
    pub list: Vec<Vec<Expr>>,
    pub steps: Vec<Step>,
    /// The next six mean the same as in `Solved`.
    pub complete: bool,
    pub all_real: bool,
    pub approx: bool,
    pub everywhere: bool,
    pub conditions: Vec<Expr>,
    pub notes: Vec<String>,
}
impl Solutions {
    pub fn to_expr(&self) -> Expr {
        if self.everywhere { Expr::bool(true) } else { Expr::list(self.list.iter().cloned().map(Expr::list).collect()) }
    }
}
/// Solve[e, vars, domain] with evaluated arguments: `rest` holds vars and domain, both optional.
/// Ok(None) means unevaluated. This is the single entry point for the evaluator and the answer layer.
pub fn request(e: &Expr, rest: &[Expr]) -> Result<Option<Solutions>, String> {
    let dom = match rest.get(1) {
        None => Domain::default(),
        Some(d) => domain(d).ok_or_else(|| {
            format!("I can't solve over {d}. Use Complexes, Reals, Rationals or Integers, or one of the last three with Positive, Negative, NonNegative or NonPositive in front")
        })?,
    };
    if rest.len() > 2 {
        return Ok(None);
    }
    let all = crate::verify::conj(e);
    let vars = match rest.first() {
        Some(v) => v.args_of("List").map_or(vec![v.clone()], |v| v.to_vec()),
        None => e.variables(),
    };
    if all.iter().any(|q| q.is_sym("False")) {
        return Ok(Some(Solutions { complete: true, all_real: true, ..Solutions::default() }));
    }
    let relation = |q: &Expr| matches!(q.head_name(), Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Unequal"));
    let all: Vec<Expr> = all.iter().map(one_form).collect();
    let (limits, eqs): (Vec<Expr>, Vec<Expr>) = all.into_iter().filter(|q| !q.is_sym("True")).partition(relation);
    if eqs.is_empty() {
        return Ok(limits.is_empty().then(|| Solutions { everywhere: true, ..Solutions::default() }));
    }
    Ok((|| {
        let mut r = match (&eqs[..], &vars[..]) {
            ([q], [x]) => {
                let r = solve_in(q, x, dom)?;
                let list = r.roots.iter().map(|v| vec![Expr::call("Rule", vec![x.clone(), v.clone()])]).collect();
                Solutions { list, steps: r.steps, complete: r.complete, all_real: r.all_real, approx: r.approx, everywhere: r.everywhere, conditions: r.conditions, notes: r.notes }
            }
            _ => system_in(&eqs, &vars, dom)?,
        };
        if dom.field != Field::Complex {
            r.notes.retain(|n| n != REAL_ONLY);
        }
        if rest.len() > 1 && dom.field == Field::Complex && r.everywhere && r.notes.iter().any(|n| n == REAL_ONLY) {
            return None;
        }
        if dom.field == Field::Complex && !r.complete && !r.everywhere {
            if r.list.is_empty() && rest.len() > 1 {
                return None; // asked for complex solutions, which were not searched for
            }
            r.notes.push(real_only(&r.list).into());
        }
        if limits.is_empty() {
            return Some(r);
        }
        if r.everywhere {
            return None;
        }
        for x in &vars {
            // Said of the equation by itself
            r.notes.iter_mut().for_each(|n| *n = n.replace(&format!("every {x} is"), &format!("every {x} that meets the conditions is")));
        }
        let mut keep = vec![];
        let mut todo = std::mem::take(&mut r.list);
        // What must not be 0 leaves out some members of a family.
        for d in limits.iter().filter_map(|c| c.args_of("Unequal")).map(|a| sub(&a[0], &a[1])) {
            let mut next = vec![];
            for t in todo {
                match &t[..] {
                    [r] if r.contains(&free_int(1)) => {
                        let (x, v) = (&r.args()[0], &r.args()[1]);
                        next.extend(where_nonzero(v, &subst(&d, x, v))?.into_iter().map(|v| vec![Expr::call("Rule", vec![x.clone(), v])]));
                    }
                    _ => next.push(t),
                }
            }
            todo = next;
        }
        for t in todo {
            let mut c = vec![];
            let family = t.iter().any(|r| r.contains(&free_int(1)));
            let left: Vec<Expr> = limits.iter().filter(|c| !(family && c.head_name() == Some("Unequal"))).cloned().collect();
            if allowed(&left, &t, &mut c)? {
                keep.push((t, c));
            } else if r.steps.len() < 30 {
                let one = |v: Vec<Expr>| if v.len() == 1 { v[0].clone() } else { Expr::list(v) };
                let t = t.iter().map(|r| Expr::call("Equal", r.args().to_vec())).collect();
                r.steps.push(step("This is no solution, because it does not meet the condition", &one(t), &one(left)));
            }
        }
        r.list = settle(keep, &mut r.conditions)?;
        Some(r)
    })())
}
/// What is said of a list that lacks no real solution, but may lack others.
pub fn real_only(list: &[Vec<Expr>]) -> &'static str {
    let real = |v: &Expr| {
        let v = v.subst_raw(&free_int(1), &i(1));
        !v.contains(&s("I")) && (!v.variables().is_empty() || numeric::real(&v).is_some())
    };
    if list.iter().flatten().any(|r| r.args().get(1).is_some_and(|v| !real(v))) {
        "There may be more solutions that are not real numbers."
    } else {
        "Only real solutions were searched for."
    }
}
/// Does a solution satisfy the extra inequalities?
fn allowed(limits: &[Expr], t: &[Expr], conds: &mut Vec<Expr>) -> Option<bool> {
    if !limits.is_empty() && t.iter().any(|r| r.contains(&free_int(1))) {
        return None; // it holds for some members and not for others
    }
    for c in limits {
        let a: Vec<Expr> = c.args().iter().map(|a| simplify(&t.iter().fold(a.clone(), |a, r| subst(&a, &r.args()[0], &r.args()[1])))).collect();
        for p in a.windows(2) {
            if undefined(&p[0]) || undefined(&p[1]) {
                return Some(false);
            }
            let apart = sub(&p[0], &p[1]);
            if c.head_name() == Some("Unequal") && apart.variables().is_empty() {
                // Not to be equal is a matter for complex numbers too.
                if nonzero(&apart) {
                    continue;
                }
                return quod_check::prove_zero(&apart).then_some(false);
            }
            if apart.variables().is_empty() {
                // An order relation needs two real numbers.
                if !(is_real(&p[0])? && is_real(&p[1])?) || !compare(c.head_name()?, &p[0], &p[1])? {
                    return Some(false);
                }
            } else {
                push(conds, Expr::call(c.head_name()?, p.to_vec()));
            }
        }
    }
    Some(true)
}
fn system_in(eqs: &[Expr], vars: &[Expr], dom: Domain) -> Option<Solutions> {
    let mut r = system(eqs, vars)?;
    if dom != Domain::default() && !r.everywhere {
        let mut keep = vec![];
        'next: for t in std::mem::take(&mut r.list) {
            let mut c = vec![];
            for p in &t {
                if !member(&p.args()[1], dom, false, &mut c)? {
                    continue 'next;
                }
            }
            keep.push((t, c));
        }
        r.list = settle(keep, &mut r.conditions)?;
    }
    Some(r)
}
/// Polynomial systems by Groebner basis and back-substitution.
pub fn system(eqs: &[Expr], vars: &[Expr]) -> Option<Solutions> {
    let mut out = Solutions { complete: true, ..Solutions::default() };
    branch(eqs, &[], vars, 0, &mut out)?;
    if out.everywhere {
        // No equation is left: everything that keeps the denominators nonzero is a solution.
        out = Solutions { everywhere: true, ..Solutions::default() };
        for e in eqs {
            let g = residual(e);
            vars.iter().flat_map(|v| poles(&g, v)).for_each(|c| push(&mut out.conditions, c));
        }
    }
    // A condition can be an accident of the elimination order. If the formulas are still right
    // where it fails, it is not needed.
    let conds = std::mem::take(&mut out.conditions);
    let few = conds.len() <= 4;
    out.conditions = conds.into_iter().filter(|c| !(few && needless(c, eqs, vars, &out.list).unwrap_or(false))).collect();
    out.all_real = out.complete;
    Some(out)
}
fn needless(c: &Expr, eqs: &[Expr], vars: &[Expr], list: &[Vec<Expr>]) -> Option<bool> {
    if !vars.iter().all(|v| !c.contains(v)) || list.is_empty() {
        return None;
    }
    let (p, v) = special(c)?;
    let at = |e: &Expr| subst(e, &p, &v);
    let (eqs, want): (Vec<Expr>, Vec<Vec<Expr>>) = (eqs.iter().map(at).collect(), list.iter().map(|t| t.iter().map(at).collect()).collect());
    if eqs.iter().chain(want.iter().flatten()).any(undefined) {
        return None;
    }
    let mut r = Solutions { complete: true, ..Solutions::default() };
    branch(&eqs, &[], vars, 0, &mut r)?;
    let same = |a: &[Expr], b: &[Expr]| a.len() == b.len() && covers(a, b);
    Some(r.complete && !r.everywhere && r.list.len() == want.len() && want.iter().all(|a| r.list.iter().any(|b| same(a, b))))
}
/// Solutions of eqs together with the polynomials `more`, which single out a special case.
fn branch(eqs: &[Expr], more: &[Expr], vars: &[Expr], depth: u32, out: &mut Solutions) -> Option<()> {
    let mut c = Conv::default();
    for v in vars {
        c.kernel(v);
    }
    let mut ps = vec![];
    for e in eqs.iter().map(residual).chain(more.iter().cloned()) {
        let p = reduce(&c.frac(&settled(&numden(&e).0)?)?).0;
        if !p.is_zero() {
            ps.push(p);
        }
    }
    let free = |e: &Expr| !vars.iter().any(|v| e.contains(v));
    if c.kernels.iter().skip(vars.len()).any(|k| !free(k)) {
        return None;
    }
    if ps.is_empty() {
        out.everywhere |= depth == 0;
        return Some(());
    }
    let mut g = vec![];
    for p in quod_poly::groebner(&ps, 3000)? {
        let e = settled(&c.expr(&p))?;
        if e.is_int(0) {
            continue;
        }
        if !free(&e) {
            g.push(e);
        } else if e.variables().is_empty() {
            // A relation between constants: true, or a contradiction
            if quod_check::prove_zero(&e) {
                continue;
            }
            return nonzero(&e).then_some(());
        } else {
            // Only special parameter values allow a solution.
            if depth == 0 {
                nonzero_conditions(&e).into_iter().for_each(|c| push(&mut out.conditions, c));
                out.notes.push(format!("There can be solutions only if {} == 0.", factor(&e)));
            }
            return Some(());
        }
    }
    // Cases set aside while solving: polynomials in the variables that were assumed nonzero.
    let mut later: Vec<Expr> = vec![];
    let mut sols: Vec<Vec<(Expr, Expr)>> = vec![vec![]];
    for (k, v) in vars.iter().enumerate().rev() {
        let mut next = vec![];
        for sol in &sols {
            let at = |p: &Expr| settled(&numden(&simplify(&sol.iter().fold(p.clone(), |p, (a, b)| subst(&p, a, b)))).0);
            let mut eqs: Vec<Expr> = g.iter().filter(|p| !vars[..k].iter().any(|w| p.contains(w))).map(at).collect::<Option<_>>()?;
            eqs.retain(|p| p.contains(v));
            eqs.sort_by_key(|p| coeffs(p, v).map_or(99, |c| c.len()));
            let Some(first) = eqs.first() else {
                next.push(sol.clone()); // v stays free
                continue;
            };
            let r = unrestricted(first, v, true)?;
            if r.approx || r.everywhere {
                return None;
            }
            out.complete &= r.complete;
            for c in r.conditions {
                if free(&c) { push(&mut out.conditions, c) } else { push(&mut later, sub(&c.args()[0], &c.args()[1])) }
            }
            for x in r.roots {
                let x = simplify(&x);
                let rest: Vec<Expr> = eqs[1..].iter().map(|p| simplify(&subst(p, v, &x))).filter(|p| !is_zero(p)).collect();
                if let Some(p) = rest.iter().find(|p| !free(p)) {
                    push(&mut later, p.clone()); // holds only for special values of a free variable
                } else if rest.is_empty() {
                    let mut t = sol.clone();
                    t.push((v.clone(), x));
                    next.push(t);
                }
            }
        }
        sols = next;
    }
    for t in sols {
        let at = |e: &Expr| t.iter().fold(e.clone(), |e, (a, b)| subst(&e, a, b));
        // A denominator that vanishes makes the equation meaningless there.
        let dens: Vec<Expr> = eqs.iter().flat_map(|e| denominators(&residual(e))).map(|d| simplify(&at(&d))).collect();
        if dens.iter().any(|d| undefined(d) || is_zero(d)) {
            continue;
        }
        let rest: Vec<Expr> = eqs.iter().map(|e| at(&residual(e))).filter(|r| !quod_check::prove_zero(r)).collect();
        if rest.iter().any(nonzero) {
            continue;
        }
        out.complete &= rest.is_empty();
        dens.iter().flat_map(nonzero_conditions).for_each(|c| push(&mut out.conditions, c));
        let row: Vec<Expr> = vars.iter().filter_map(|v| Some(Expr::call("Rule", vec![v.clone(), t.iter().find(|(a, _)| a == v)?.1.clone()]))).collect();
        if !out.list.contains(&row) && !out.list.iter().any(|t| covers(t, &row)) {
            out.list.push(row);
        }
    }
    for p in later {
        if depth >= 3 {
            out.complete = false;
            break;
        }
        let more: Vec<Expr> = more.iter().cloned().chain([p]).collect();
        branch(eqs, &more, vars, depth + 1, out)?;
    }
    Some(())
}
/// Is the solution b a special case of a, which leaves some variables free?
fn covers(a: &[Expr], b: &[Expr]) -> bool {
    a.iter().all(|r| {
        let at = |e: &Expr| b.iter().fold(e.clone(), |e, t| subst(&e, &t.args()[0], &t.args()[1]));
        is_zero(&simplify(&sub(&at(&r.args()[0]), &at(&r.args()[1]))))
    })
}

/// Expressions whose zeros are the only places where g(x) may change its sign, for a g made of functions that are continuous
/// wherever they are real; with 0 for one that is a pole, 1 for a zero of g, 2 for an edge of the domain.
fn breaks(g: &Expr, x: &Expr) -> Option<Vec<(Expr, u8)>> {
    let (n, den) = numden(g);
    // Only functions that are continuous wherever they are real
    if g.any(&mut |t| t.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times" | "Power" | "Log" | "Abs" | "Erf" | "Sin" | "Cos" | "ArcSin" | "ArcCos" | "ArcTan" | "Sinh" | "Cosh" | "Tanh" | "ArcSinh" | "ArcCosh" | "ArcTanh"))) {
        return None;
    }
    // The truth value can only change at a root, a pole, or an edge of the domain.
    let mut breaks: Vec<(Expr, u8)> = vec![(n, 1), (den, 0)];
    breaks.extend(denominators(g).into_iter().map(|d| (numden(&d).0, 0))); // cancelling a pole does not remove it
    g.any(&mut |t| {
        let u = &t.args().first().cloned().unwrap_or(i(0));
        match t.args_of("Power") {
            _ if !u.contains(x) => {}
            _ if t.head_name() == Some("Log") => breaks.push((numden(u).0, 0)),
            Some([_, p]) if p.as_rat().is_some_and(|r| r.den().is_even()) => breaks.push((numden(u).0, 2)),
            Some([_, p]) if p.contains(x) => breaks.push((numden(u).0, 0)),
            _ if matches!(t.head_name(), Some("ArcSin" | "ArcCos" | "ArcCosh" | "ArcTanh")) => {
                breaks.push((sub(u, &i(1)), 2));
                breaks.push((add(u, &i(1)), 2));
            }
            _ => {}
        }
        false
    });
    Some(breaks)
}
/// The same without saying which is which.
pub fn edges(g: &Expr, x: &Expr) -> Option<Vec<Expr>> {
    Some(breaks(g, x)?.into_iter().map(|b| b.0).collect())
}

/// Solution set of a one-variable inequality as a disjunction of intervals.
pub fn inequality(e: &Expr, x: &Expr) -> Option<Expr> {
    let h = e.head_name()?;
    let (strict, up) = match h {
        "Less" => (true, false),
        "LessEqual" => (false, false),
        "Greater" => (true, true),
        "GreaterEqual" => (false, true),
        _ => return None,
    };
    if e.args().len() != 2 || e.variables().len() != 1 {
        return None;
    }
    let g = sub(&e.args()[0], &e.args()[1]);
    let breaks = breaks(&g, x)?;
    let mut pts: Vec<(Expr, u8)> = vec![]; // 0 excluded, 1 root, 2 domain edge
    for (p, zero) in breaks {
        let p = &p;
        if p.contains(x) {
            if p.as_sym().is_none() && p.args_of("Power").is_some_and(|a| a[0].is_sym("E")) {
                continue; // an exponential has no zeros
            }
            let r = solve(p, x)?;
            if r.approx || r.everywhere || r.roots.iter().any(|r| r.contains(&free_int(1))) || !(r.complete || r.all_real) {
                return None;
            }
            pts.extend(r.roots.into_iter().filter(|r| numeric::real(r).is_some()).map(|r| (r, zero)));
        }
    }
    pts.sort_by(|a, b| numeric::real(&a.0).unwrap().total_cmp(&numeric::real(&b.0).unwrap()));
    let mut uniq: Vec<(Expr, u8)> = vec![];
    for (p, k) in pts {
        match uniq.last_mut() {
            Some(l) if l.0 == p || is_zero(&sub(&l.0, &p)) => l.1 = if l.1 == 0 || k == 0 { 0 } else { l.1.min(k) },
            _ => uniq.push((p, k)),
        }
    }
    let pts = uniq;
    let vals: Vec<f64> = pts.iter().map(|p| numeric::real(&p.0).unwrap()).collect();
    let holds = |t: f64| {
        // Intervals settle signs that rounding would blur.
        let b = Rat::from_f64(t).and_then(|r| numeric::ball(&g, &[(x.clone(), quod_num::Ball::rat(&r, 300))], 300));
        b.and_then(|b| b.sign()).map_or_else(|| numeric::at(&g, x, t).is_some_and(|v| (v > 0.0) == up && v != 0.0), |v| v != 0 && (v > 0) == up)
    };
    let m = pts.len();
    let mids: Vec<bool> = (0..=m)
        .map(|k| {
            holds(match (k, m) {
                (_, 0) => 0.37,
                (0, _) => vals[0] - 1.0,
                (k, m) if k == m => vals[m - 1] + 1.0,
                _ => (vals[k - 1] + vals[k]) / 2.0,
            })
        })
        .collect();
    // At the edge of the domain the relation is decided by the exact value there.
    let ends: Option<Vec<bool>> = pts
        .iter()
        .map(|(p, k)| match k {
            1 => Some(!strict),
            2 => {
                let v = simplify(&subst(&g, x, p));
                if undefined(&v) || is_real(&v) == Some(false) { Some(false) } else { compare(h, &v, &i(0)) }
            }
            _ => Some(false),
        })
        .collect();
    let ends = ends?;
    let closed = |k: usize| ends[k];
    let mut parts = vec![];
    let mut k = 0;
    while k <= m {
        if mids[k] {
            let st = k;
            while k < m && mids[k + 1] && closed(k) {
                k += 1;
            }
            let lo = if st == 0 { None } else { Some(st - 1) };
            let hi = if k == m { None } else { Some(k) };
            let op = |c: bool| if c { "LessEqual" } else { "Less" };
            let mut c = vec![];
            if let (Some(a), Some(b)) = (lo, hi) {
                if closed(a) == closed(b) {
                    c.push(Expr::call(op(closed(a)), vec![pts[a].0.clone(), x.clone(), pts[b].0.clone()]));
                } else {
                    c.push(Expr::call(op(closed(a)), vec![pts[a].0.clone(), x.clone()]));
                    c.push(Expr::call(op(closed(b)), vec![x.clone(), pts[b].0.clone()]));
                }
            } else if let Some(a) = lo {
                c.push(Expr::call(if closed(a) { "GreaterEqual" } else { "Greater" }, vec![x.clone(), pts[a].0.clone()]));
            } else if let Some(b) = hi {
                c.push(Expr::call(op(closed(b)), vec![x.clone(), pts[b].0.clone()]));
            } else {
                return Some(Expr::bool(true));
            }
            parts.push(if c.len() == 1 { c.pop().unwrap() } else { Expr::call("And", c) });
        } else if k < m && closed(k) && !mids[k + 1] {
            parts.push(Expr::call("Equal", vec![x.clone(), pts[k].0.clone()]));
        }
        k += 1;
    }
    Some(match parts.len() {
        0 => Expr::bool(false),
        1 => parts.pop().unwrap(),
        _ => Expr::call("Or", parts),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(q: &str) -> Option<Solutions> {
        let e = quod_expr::parse(q).unwrap();
        request(&e.args()[0], &e.args()[1..]).unwrap()
    }
    /// What an answer needs to hold is said, not left to the reader.
    #[test]
    fn conditions() {
        for (q, want) in [
            ("Solve[Sqrt[x]==a,x]", "a >= 0"),
            ("Solve[Abs[x]==a,x]", "a >= 0"),
            ("Solve[x^2==a,x,Reals]", "a >= 0"),
            ("Solve[E^x==a,x,Reals]", "a > 0"),
            ("Solve[a x==1,x]", "a != 0"),
            ("Solve[2x==a,x,Integers]", "Element[a/2, Integers]"),
            ("Solve[(x^2-1)/(x-1)==x+1,x]", "x != 1"),
        ] {
            let r = ask(q).unwrap();
            assert_eq!(r.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>(), [want], "{q}");
        }
    }
    /// `complete` is claimed only with a reason, and identities are not "no solutions".
    #[test]
    fn completeness() {
        let r = ask("Solve[2(x+3)==2x+6,x]").unwrap();
        assert!(r.everywhere && r.to_expr().is_sym("True"));
        assert!(ask("Solve[x^2==2,x]").unwrap().complete);
        assert!(!ask("Solve[Cos[x]==x,x]").unwrap().complete);
        assert!(!ask("Solve[E^x==-1,x]").unwrap().complete);
        assert!(ask("Solve[E^x==-1,x,Complexes]").is_none());
        let none = ask("Solve[{1/x+1/y==1,x+y==0},{x,y}]").unwrap();
        assert!(none.list.is_empty() && none.complete);
        let e = quod_expr::parse("Solve[x==1,x,Primes]").unwrap();
        assert!(request(&e.args()[0], &e.args()[1..]).is_err());
    }
}
