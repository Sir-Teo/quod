//! Which claim of the checker establishes which answer. Each function says what must have been proved for the value to be
//! the value of the call, builds it from the arguments and looks for it in the claim. Nothing here trusts a caller.
use quod_engine::verify::{conj, difference, family, goals, not_negative, no_others, ode_goal, put_raw, relation};
use quod_engine::{arith::canon, solve};
use quod_expr::{sym, Expr, Node};

fn eq(a: &Expr, b: &Expr) -> Expr {
    Expr::fn2(sym::EQUAL, a.clone(), b.clone())
}
/// The statements of a claim.
fn parts(claim: &Expr) -> Vec<Expr> {
    let mut out = vec![];
    let mut todo = vec![claim];
    while let Some(c) = todo.pop() {
        match c.args_if(sym::AND) {
            Some(v) => todo.extend(v),
            None => out.push(c.clone()),
        }
    }
    out
}
fn call(h: &str, a: &[Expr], v: &Expr, claim: &Expr) -> bool {
    *claim == eq(&Expr::call(h, a.to_vec()), v)
}
macro_rules! direct {
    ($($f:ident $h:literal;)*) => { $(pub fn $f(a: &[Expr], v: &Expr, claim: &Expr) -> bool { call($h, a, v, claim) })* };
}
direct! {
    det "Det"; inverse "Inverse"; dot "Dot"; eigenvalues "Eigenvalues"; gcd "GCD"; lcm "LCM"; prime_q "PrimeQ"; factor_integer "FactorInteger"; sum "Sum";
}
pub fn never(_: &[Expr], _: &Expr, _: &Expr) -> bool {
    false
}
pub fn derivative(a: &[Expr], v: &Expr, claim: &Expr) -> bool {
    a.len() == 2 && call("D", a, v, claim)
}
pub fn antiderivative(a: &[Expr], v: &Expr, claim: &Expr) -> bool {
    matches!(a, [f, x] if x.as_sym().is_some() && *claim == eq(&Expr::fn2(sym::D, v.clone(), x.clone()), f))
}
fn proved(have: &[Expr], goal: &[(Expr, Expr)]) -> bool {
    goal.iter().all(|(a, b)| have.contains(&eq(a, b)))
}
/// Was it proved that nothing is missing, and only for real numbers although no domain was named?
pub fn whole(a: &[Expr], v: &Expr, claim: &Expr) -> Option<bool> {
    let have = parts(claim);
    no_others(a, v).iter().find(|w| have.contains(&w.claim())).map(|w| w.domain == "Reals" && a.len() < 3)
}
/// Every solution shown satisfies every equation, and there are no others: no complex ones or, where these were not asked for
/// by name, no real ones, which the answer then has to say. If there are none at all it is enough that the two sides never meet.
pub fn solutions(a: &[Expr], v: &Expr, claim: &Expr) -> bool {
    let have = parts(claim);
    let eqs: Vec<Expr> = conj(&a[0]).into_iter().filter(|q| !q.is(sym::TRUE)).collect();
    let whole = whole(a, v, claim).is_some();
    if v.is_list() && v.is_empty() {
        if whole {
            return true;
        }
        let real = a.get(2).is_some_and(|d| !d.is_sym("Complexes"));
        return eqs.iter().filter(|q| !relation(q)).any(|q| {
            let g = difference(q);
            // `never_zero` speaks about real values of the variables.
            let never = |e: &Expr| have.contains(&Expr::fn2(sym::UNEQUAL, e.clone(), Expr::from(0))) && (real || e.variables().is_empty());
            never(&g) || have.iter().filter_map(|c| c.args_if(sym::EQUAL)).any(|c| c[0] == g && (never(&c[1]) || c[1].args_if(sym::TIMES).is_some_and(|t| t.iter().any(never)) || numerator(&c[1]).is_some_and(|t| never(&t))))
        });
    }
    let free = v.args().iter().any(|t| t.is_list() && t.is_empty());
    v.is_list() && (whole || free) && v.args().iter().all(|t| {
        // No rule at all: whatever the unknowns are.
        if t.is_list() && t.is_empty() {
            return eqs.iter().all(|q| have.contains(&eq(&difference(q), &Expr::from(0))));
        }
        t.is_list() && t.args().iter().all(|r| r.args_if(sym::RULE).is_some()) && eqs.iter().all(|q| {
            if relation(q) { ordered(&have, &put_raw(q, t.args())) } else { goals(q, t.args()).iter().any(|g| proved(&have, g)) || under(&have, &put_raw(&difference(q), t.args())) }
        })
    })
}
/// Is this 0 because a parameter is not negative, and is that a part of what was proved?
fn under(have: &[Expr], g: &Expr) -> bool {
    not_negative(g, have, &mut vec![]).is_some_and(|all| all.iter().all(|g| have.contains(&eq(g, &Expr::from(0)))))
}
fn numerator(e: &Expr) -> Option<Expr> {
    Some(quod_engine::simplify::numden(e).0)
}
/// Is each link of the chain among the comparisons that were proved?
fn ordered(have: &[Expr], q: &Expr) -> bool {
    let fits: &[&str] = match q.head_name() {
        Some("Less") => &["Less"],
        Some("Greater") => &["Greater"],
        Some("LessEqual") => &["Less", "Equal"],
        Some("GreaterEqual") => &["Greater", "Equal"],
        Some("Unequal") => &["Less", "Greater"],
        _ => return false,
    };
    // With parameters it may be a condition of the answer, and then it stands in the claim as it is.
    let apart = |a: &Expr, b: &Expr| have.contains(&Expr::fn2(sym::UNEQUAL, Expr::call("Subtract", vec![a.clone(), b.clone()]), Expr::from(0)));
    have.contains(q) || matches!(q.args_if(sym::UNEQUAL), Some([a, b]) if apart(a, b)) || q.args().windows(2).all(|w| fits.iter().any(|h| have.contains(&Expr::call(h, w.to_vec()))))
}
/// Every solution shown satisfies the equation and the conditions given with it, and there are no others.
pub fn ode(a: &[Expr], v: &Expr, claim: &Expr) -> bool {
    let [e, y, x] = a else { return false };
    let y = if let Node::Fn(h, _) = y.node() { h.clone() } else { y.clone() };
    let have = parts(claim);
    let zero = |g: &Expr| have.contains(&eq(g, &Expr::from(0)));
    let whole = v.is_list() && family(&conj(e), &y, x, v).is_some_and(|f| have.contains(&f.claim()));
    whole && v.args().iter().all(|s| conj(e).iter().all(|q| ode_goal(q, &y, x, s).is_some_and(|g| zero(&g) || zero(&canon(&g)))))
}
/// The line meets the curve at the point and has its slope there.
pub fn tangent(a: &[Expr], v: &Expr, claim: &Expr) -> bool {
    let ([f, x, p], Some([_, line])) = (a, v.args_if(sym::EQUAL)) else { return false };
    let g = Expr::call("Subtract", vec![f.clone(), line.clone()]);
    let have = parts(claim);
    let zero = |e: &Expr| have.contains(&eq(&e.subst_raw(x, p), &Expr::from(0)));
    zero(&g) && quod_check::diff(&g, x).is_some_and(|d| zero(&d))
}
/// Does the list of solutions account for all of them? Known from the method; the checker looks at each one.
pub fn accounted(a: &[Expr]) -> Option<(bool, bool)> {
    solve::request(&canon(&a[0]), &a[1..]).ok()?.map(|s| (s.complete, s.all_real))
}
