//! Recurrences: constant coefficients (any roots), first order with variable coefficients,
//! hypergeometric solutions of higher order, and divide-and-conquer growth.
use crate::closed::from_ratio;
use crate::hyper::{petkovsek, Fac, Term, Value, N};
use crate::outcome::Outcome;
use crate::rf::{con, with_budget, Ctx, RF};
use crate::util::{self, add, div, mul, n as int, pow, powi, sqrt, sub};
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{factor, Poly};

/// Solve a square system over a field of rational functions.
pub fn solve_rf(mut m: Vec<Vec<RF>>) -> Option<Vec<RF>> {
    let r = m.len();
    for c in 0..r {
        let i = (c..r).filter(|&i| !m[i][c].is_zero()).min_by_key(|&i| m[i][c].n.len() + m[i][c].d.len())?;
        m.swap(c, i);
        let k = m[c][c].inv()?;
        m[c].iter_mut().for_each(|x| *x = x.mul(&k));
        let row = m[c].clone();
        for (j, o) in m.iter_mut().enumerate() {
            if j != c && !o[c].is_zero() {
                let k = o[c].clone();
                o.iter_mut().zip(&row).for_each(|(x, y)| *x = x.sub(&k.mul(y)));
            }
        }
    }
    Some(m.into_iter().map(|mut w| w.pop().unwrap()).collect())
}

/// One irreducible factor q(r) of a characteristic polynomial. The part it contributes is
/// sum over roots r of q of sum_j c_j(r) n^j r^n.
#[derive(Clone, Debug)]
pub struct Part {
    /// q, lowest coefficient first
    pub q: Vec<RF>,
    /// c[j] as a polynomial in r, lowest first
    pub c: Vec<Vec<RF>>,
}
/// A sequence given by a characteristic polynomial, solved exactly.
#[derive(Clone, Debug)]
pub struct CFinite {
    pub parts: Vec<Part>,
}
/// p_0 + p_1 r + ... as a polynomial in variable w.
fn char_poly(p: &[RF], w: usize) -> Poly {
    let d = p.iter().fold(Poly::one(), |d, c| d.mul(&c.d.div_exact(&crate::rf::gcd(&d, &c.d)).unwrap()));
    p.iter().enumerate().fold(Poly::zero(), |s, (i, c)| s.add(&c.n.mul(&d.div_exact(&c.d).unwrap()).mul(&Poly::var_pow(w, i as u32))))
}
/// Power sums of the roots of q, m = 0..=top.
fn power_sums(q: &[RF], top: usize) -> Vec<RF> {
    let d = q.len() - 1;
    let k = q[d].inv().unwrap();
    // monic coefficients e_i of r^(d-i)
    let e: Vec<RF> = (1..=d).map(|i| q[d - i].mul(&k)).collect();
    let mut s = vec![RF::from(d as i64)];
    for m in 1..=top {
        // Newton's identities
        let mut t = if m <= d { e[m - 1].mul(&RF::from(-(m as i64))) } else { RF::from(0) };
        for i in 1..=d.min(m - 1) {
            t = t.sub(&e[i - 1].mul(&s[m - i]));
        }
        s.push(t);
    }
    s
}
impl CFinite {
    /// The sequence with characteristic polynomial `p` (lowest first, p_0 != 0) and the
    /// first `deg p` values.
    pub fn new(p: &[RF], init: &[RF], nvars: usize) -> Option<CFinite> {
        let d = p.len() - 1;
        if init.len() < d || p[0].is_zero() || p[d].is_zero() || d > 24 {
            return None;
        }
        let w = nvars;
        let fs: Vec<(Vec<RF>, u32)> = factor(&char_poly(p, w)).1.into_iter().filter(|f| f.0.has_var(w)).map(|(f, e)| (f.coeffs(w).into_iter().map(RF::from).collect(), e)).collect();
        // Unknown c_{i,j,s}: value at m is sum m^j s_{m+s}(q_i) c.
        let sums: Vec<Vec<RF>> = fs.iter().map(|(q, _)| power_sums(q, d + q.len())).collect();
        let rows = (0..d)
            .map(|m| {
                let mut row = vec![];
                for ((q, e), s) in fs.iter().zip(&sums) {
                    for j in 0..*e {
                        for t in 0..q.len() - 1 {
                            row.push(s[m + t].mul(&Rat::from(m as i64).pow(j as i64).into()));
                        }
                    }
                }
                row.push(init[m].clone());
                row
            })
            .collect();
        let mut x = solve_rf(rows)?.into_iter();
        let parts = fs.iter().map(|(q, e)| Part { q: q.clone(), c: (0..*e).map(|_| (1..q.len()).map(|_| x.next().unwrap()).collect()).collect() }).collect();
        Some(CFinite { parts })
    }
    /// Exact value at n.
    pub fn at(&self, n: usize) -> RF {
        self.parts.iter().fold(RF::from(0), |t, p| {
            let s = power_sums(&p.q, n + p.q.len());
            p.c.iter().enumerate().fold(t, |t, (j, c)| {
                let k: RF = Rat::from(n as i64).pow(j as i64).into();
                c.iter().enumerate().fold(t, |t, (i, c)| t.add(&c.mul(&s[n + i]).mul(&k)))
            })
        })
    }
    pub fn expr(&self, ctx: &Ctx, n: &Expr) -> Expr {
        let mut out = vec![];
        for p in &self.parts {
            for (j, c) in p.c.iter().enumerate() {
                if c.iter().all(|x| x.is_zero()) {
                    continue;
                }
                let t = root_term(ctx, &p.q, c, n);
                let nj = powi(n, j as i64);
                match t.args_of("Plus").filter(|_| j > 0) {
                    Some(a) => out.extend(a.iter().map(|x| mul(x, &nj))),
                    None => out.push(mul(&t, &nj)),
                }
            }
        }
        util::sum(out)
    }
}
/// sum over roots r of q of c(r) r^n, as explicitly as possible.
fn root_term(ctx: &Ctx, q: &[RF], c: &[RF], n: &Expr) -> Expr {
    let e = |r: &RF| ctx.expr(r);
    match q.len() {
        2 => {
            let r = q[0].neg().div(&q[1]).unwrap();
            mul(&e(&c[0]), &power_n(ctx, &r, n))
        }
        3 => {
            // r = u +- sqrt(v)
            let k = q[2].inv().unwrap();
            let half: RF = Rat::frac(1, 2).into();
            let u = q[1].mul(&k).mul(&half).neg();
            let v = u.mul(&u).sub(&q[0].mul(&k));
            // coefficient a +- b sqrt(v)
            let (a, b) = (c[0].add(&c[1].mul(&u)), c[1].clone());
            if let Some(vv) = v.constant().filter(|x| x.is_neg()) {
                // rho^n (2a cos(n t) - 2b sqrt(-v) sin(n t))
                let m = q[0].mul(&k); // rho^2
                let rho = sqrt(&e(&m));
                let s = sqrt(&Expr::rat(-vv));
                let t = angle(&u, &m, &s, ctx);
                let two = RF::from(2);
                let nt = mul(n, &t);
                let inner = sub(&mul(&e(&two.mul(&a)), &util::call("Cos", &[&nt])), &mul(&mul(&e(&two.mul(&b)), &s), &util::call("Sin", &[&nt])));
                let f = match m.constant() {
                    Some(r) => {
                        // sqrt(m)^n = m^(n/2), with perfect squares taken out
                        let r2 = util::sqrt(&Expr::rat(r));
                        if r2.as_rat().is_some() { pow(&r2, n) } else { pow(&e(&m), &div(n, &int(2))) }
                    }
                    None => pow(&rho, n),
                };
                return match inner.args_of("Plus") {
                    Some(p) if !f.is_int(1) => util::sum(p.iter().map(|x| mul(&f, x)).collect()),
                    _ => mul(&f, &inner),
                };
            }
            let s = sqrt(&e(&v));
            let one = |sg: i64| {
                let r = add(&e(&u), &mul(&int(sg), &s));
                let co = add(&e(&a), &mul(&int(sg), &mul(&e(&b), &s)));
                mul(&co, &pow(&r, n))
            };
            add(&one(1), &one(-1))
        }
        _ => {
            let x = Expr::call("Slot", vec![int(1)]);
            let f = |c: &[RF]| util::sum(c.iter().enumerate().map(|(i, c)| mul(&e(c), &powi(&x, i as i64))).collect());
            let fun = |b: Expr| Expr::call("Function", vec![b]);
            Expr::call("RootSum", vec![fun(f(q)), fun(mul(&f(c), &pow(&x, n)))])
        }
    }
}
/// r^n with the sign and parameters kept readable.
fn power_n(ctx: &Ctx, r: &RF, n: &Expr) -> Expr {
    match r.constant() {
        Some(k) if k.is_one() => int(1),
        Some(k) if !k.is_int() && k.num().abs().is_one() => {
            let p = pow(&Expr::int(k.den().clone()), &util::neg(n));
            if k.is_neg() { mul(&pow(&int(-1), n), &p) } else { p }
        }
        Some(k) => pow(&Expr::rat(k), n),
        None => pow(&ctx.expr(r), n),
    }
}
/// The angle in (0, pi) with cosine u/sqrt(m) and sine s/sqrt(m).
fn angle(u: &RF, m: &RF, s: &Expr, ctx: &Ctx) -> Expr {
    let pi = util::sym("Pi");
    if u.is_zero() {
        return div(&pi, &int(2));
    }
    let neg = u.constant().is_some_and(|c| c.is_neg());
    let c2 = u.mul(u).div(m).and_then(|x| x.constant());
    for (r, a, b) in [((1, 4), 1, 3), ((1, 2), 1, 4), ((3, 4), 1, 6)] {
        if c2 == Some(Rat::frac(r.0, r.1)) {
            let t = Rat::frac(a, b);
            return mul(&Expr::rat(if neg { Rat::one() - t } else { t }), &pi);
        }
    }
    let t = util::call("ArcTan", &[&div(s, &ctx.expr(&if neg { u.neg() } else { u.clone() }))]);
    if neg { sub(&pi, &t) } else { t }
}
/// Fibonacci and Lucas numbers, when the characteristic polynomial is r^2 - r - 1.
pub fn fibonacci_form(p: &[RF], init: &[RF], ctx: &Ctx, n: &Expr) -> Option<Expr> {
    let k = p.last()?.inv()?;
    if p.len() != 3 || p[0].mul(&k) != RF::from(-1) || p[1].mul(&k) != RF::from(-1) {
        return None;
    }
    let fib = |s: i64| -> i64 {
        // F(s) for small s of either sign
        let (mut a, mut b) = (0i64, 1i64);
        for _ in 0..s.abs() {
            (a, b) = (b, a + b);
        }
        if s < 0 && s % 2 == 0 { -a } else { a }
    };
    for s in [0, 1, 2, -1, 3, -2] {
        // init = c (F(s), F(s+1))
        if init[0].mul(&fib(s + 1).into()) == init[1].mul(&fib(s).into()) {
            let c = if fib(s) != 0 { init[0].div(&fib(s).into())? } else { init[1].div(&fib(s + 1).into())? };
            return Some(mul(&ctx.expr(&c), &util::call("Fibonacci", &[&add(n, &int(s))])));
        }
    }
    let b = init[0].mul(&Rat::frac(1, 2).into());
    let a = init[1].sub(&b);
    Some(add(&mul(&ctx.expr(&a), &util::call("Fibonacci", &[n])), &mul(&ctx.expr(&b), &util::call("LucasL", &[n]))))
}

/// sum_i coef_i(n) a(n + i) = rhs(n), lowest index 0.
struct Recurrence {
    ctx: Ctx,
    coef: Vec<RF>,
    rhs: Vec<Expr>,
    init: Vec<(i64, RF)>,
}
fn shift_of(arg: &Expr, n: &Expr) -> Option<i64> {
    sub(arg, n).as_i64()
}
fn as_list(e: &Expr) -> Vec<Expr> {
    match e.args_of("List").or(e.args_of("And")) {
        Some(v) => v.to_vec(),
        None => vec![e.clone()],
    }
}
fn is_call(e: &Expr, a: &Expr) -> bool {
    matches!(&**e, quod_expr::Node::Fn(h, v) if h == a && v.len() == 1)
}
fn has_call(e: &Expr, a: &Expr) -> bool {
    e.any(&mut |x| is_call(x, a))
}
fn read(eqs: &Expr, a: &Expr, n: &Expr) -> Result<Recurrence, String> {
    let mut ctx = Ctx::new(&[n, &util::sym("$k")]);
    let mut init = vec![];
    let mut main = None;
    for q in as_list(eqs) {
        let Some([l, r]) = q.args_of("Equal") else { return Err(format!("{q} is not an equation; write it with ==")) };
        if let Some(i) = Some(l).filter(|l| is_call(l, a)).and_then(|l| l.args()[0].as_i64()) {
            let v = ctx.read(&util::tidy(r), &[n]).filter(|v| !v.has_var(N)).ok_or(format!("the starting value {r} is not something this method can handle"))?;
            init.push((i, v));
        } else if main.replace(sub(l, r)).is_some() {
            return Err("there is more than one recurrence; systems are not supported".into());
        }
    }
    let e = util::expand(&util::tidy(&main.ok_or("there is no recurrence among the equations")?));
    let terms = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
    let (mut by, mut rhs) = (vec![], vec![]);
    for t in terms {
        if !has_call(&t, a) {
            rhs.push(t);
            continue;
        }
        let fs = t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec());
        let (u, c): (Vec<Expr>, Vec<Expr>) = fs.into_iter().partition(|f| has_call(f, a));
        let i = match &u[..] {
            [f] if is_call(f, a) => shift_of(&f.args()[0], n).ok_or(format!("{f} is not {a} at {n} plus a whole number"))?,
            _ => return Err("this recurrence is not linear in the unknown sequence".into()),
        };
        let c = ctx.read(&util::product(c), &[n]).ok_or("a coefficient is not a rational function")?;
        by.push((i, c));
    }
    let lo = by.iter().map(|x| x.0).min().ok_or("the unknown sequence does not appear")?;
    let hi = by.iter().map(|x| x.0).max().unwrap();
    if hi - lo > 20 {
        return Err("the order is above 20".into());
    }
    let mut coef = vec![RF::from(0); (hi - lo) as usize + 1];
    let back = Poly::var(N).sub(&con(lo));
    for (i, c) in by {
        let c = c.subst(N, &back).ok_or("a coefficient is infinite")?;
        let j = (i - lo) as usize;
        coef[j] = coef[j].add(&c);
    }
    let v = sub(n, &int(lo));
    let rhs = rhs.iter().map(|t| util::neg(&util::subst(t, n, &v))).collect();
    init.sort_by_key(|x| x.0);
    if init.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err("a starting value is given twice".into());
    }
    if coef.iter().all(|c| c.is_zero()) || coef[0].is_zero() || coef.last().unwrap().is_zero() {
        return Err("the recurrence collapses: its first or last coefficient is zero".into());
    }
    Ok(Recurrence { ctx, coef, rhs, init })
}
/// Forcing written as polynomial(n) * b^n.
fn exp_poly(ctx: &mut Ctx, t: &Expr) -> Option<(RF, RF)> {
    let t = Term::read(ctx, t).ok()?;
    let mut b = RF::from(1);
    if !t.gam.is_empty() {
        return None;
    }
    let mut c = t.rat.rf();
    for (p, x) in &t.pows {
        let (s, _, r) = crate::hyper::slopes(x)?;
        b = b.mul(&RF::from(p.clone()).powi(s)?);
        c = c.mul(&RF::from(p.clone()).powi(r.as_constant()?.to_i64()?)?);
    }
    if c.d.has_var(N) { None } else { Some((c, b)) }
}
fn values_at(e: &Expr, n: &Expr, ctx: &mut Ctx, m: i64) -> Option<RF> {
    ctx.read(&util::subst(e, n, &int(m)), &[])
}

/// Solve a linear recurrence for a[n]. `a` may be given as `a` or `a[n]`.
pub fn rsolve(eqs: &Expr, a: &Expr, n: &Expr) -> Outcome {
    let a = match &**a {
        quod_expr::Node::Fn(h, _) => h.clone(),
        _ => a.clone(),
    };
    let read_as = format!("solve the recurrence {eqs} for {a}[{n}]");
    if let Some(o) = divide_and_conquer(eqs, &a, n) {
        return o.read(read_as);
    }
    let r = with_budget(40_000_000, || read(eqs, &a, n).and_then(|r| solve(r, &a, n)));
    match r {
        Some(Ok(o)) => o,
        Some(Err(e)) => Outcome::refused(e),
        None => Outcome::refused("this recurrence needs more work than the budget allows"),
    }
    .read(read_as)
}
fn solve(mut r: Recurrence, a: &Expr, n: &Expr) -> Result<Outcome, String> {
    let j = r.coef.len() - 1;
    if j == 0 {
        let v = div(&util::sum(r.rhs.clone()), &r.ctx.expr(&r.coef[0]));
        return Ok(Outcome::exact(v, "the equation gives each term directly"));
    }
    let constant = r.coef.iter().all(|c| !c.has_var(N));
    if constant {
        if let Some(o) = constant_coefficients(&mut r, a, n)? {
            return Ok(o);
        }
    }
    if j == 1 {
        return first_order(&mut r, a, n);
    }
    if !r.rhs.is_empty() {
        return Err("a recurrence of order 2 or more with changing coefficients is only solved without a forcing term".into());
    }
    higher_order(&mut r, a, n)
}
/// Starting values as consecutive terms, or None if there are none.
fn starts(r: &Recurrence, j: usize) -> Result<Option<(i64, Vec<RF>)>, String> {
    if r.init.is_empty() {
        return Ok(None);
    }
    let s = r.init[0].0;
    if r.init.iter().enumerate().any(|(i, x)| x.0 != s + i as i64) || r.init.len() < j {
        return Err(format!("this needs either no starting values or {j} consecutive ones"));
    }
    Ok(Some((s, r.init.iter().map(|x| x.1.clone()).collect())))
}
fn constant_coefficients(r: &mut Recurrence, a: &Expr, n: &Expr) -> Result<Option<Outcome>, String> {
    let j = r.coef.len() - 1;
    let nv0 = r.ctx.vars.len();
    let mut forcing: Vec<(RF, RF)> = vec![];
    for t in r.rhs.clone() {
        let Some((c, b)) = exp_poly(&mut r.ctx, &t) else { return Ok(None) };
        match forcing.iter_mut().find(|f| f.1 == b) {
            Some(f) => f.0 = f.0.add(&c),
            None => forcing.push((c, b)),
        }
    }
    let _ = nv0;
    forcing.retain(|f| !f.0.is_zero());
    if forcing.iter().any(|f| f.1.is_zero()) {
        return Err("the forcing term contains 0^n".into());
    }
    let nv = r.ctx.vars.len();
    let w = nv;
    // Characteristic polynomial times (r - b)^(m + 1) for each forcing term n^m b^n.
    let mut full = char_poly(&r.coef, w);
    let own = full.clone();
    for (c, b) in &forcing {
        let l = Poly::var(w).mul(&b.d).sub(&b.n);
        full = full.mul(&l.pow(c.n.degree(N) + 1));
    }
    let p: Vec<RF> = full.coeffs(w).into_iter().map(RF::from).collect();
    let d = p.len() - 1;
    let st = starts(r, j)?;
    let (s, given) = st.clone().unwrap_or((0, vec![RF::from(0); j]));
    // Iterate the recurrence for exact values v_0 = a(s), v_1, ...
    let lead = r.coef[j].inv().unwrap();
    let force = |m: i64| -> Option<RF> {
        forcing.iter().try_fold(RF::from(0), |t, (c, b)| Some(t.add(&c.at(N, &Rat::from(m))?.mul(&b.powi(m)?))))
    };
    let mut v = given[..j].to_vec();
    while v.len() < d + 6 {
        let m = v.len() - j;
        let mut t = force(s + m as i64).ok_or("the forcing term is infinite at a starting point")?;
        for i in 0..j {
            t = t.sub(&r.coef[i].mul(&v[m + i]));
        }
        v.push(t.mul(&lead));
    }
    if given.iter().zip(&v).any(|(x, y)| x != y) {
        return Err("the starting values contradict the recurrence".into());
    }
    let sol = CFinite::new(&p, &v, nv).ok_or("the linear system for the coefficients could not be solved")?;
    if (0..v.len()).any(|m| sol.at(m) != v[m]) {
        return Err("internal check failed: the solution does not reproduce the sequence".into());
    }
    let t = sub(n, &int(s));
    let reason = "it satisfies the recurrence for every n because each part is built from a root of the characteristic polynomial, and it matches the starting values exactly";
    let mut out = if st.is_some() {
        let e = match fibonacci_form(&p, &v, &r.ctx, &t).filter(|_| forcing.is_empty() && v[..2].iter().all(|x| x.constant().is_some())) {
            Some(e) => e,
            None if s == 0 => sol.expr(&r.ctx, n),
            None => {
                // write the answer in n itself: roots to the power n, coefficients rescaled
                match shift_solution(&sol, &p, s, nv) {
                    Some(q) => q.expr(&r.ctx, n),
                    None => sol.expr(&r.ctx, &t),
                }
            }
        };
        Outcome::exact(e, reason).when([util::call("GreaterEqual", &[n, &int(s)])])
    } else {
        // Drop the homogeneous part of the zero-start solution, then add free constants.
        let (mut e, mut k) = (vec![], 0);
        let of: Vec<(Poly, u32)> = factor(&own).1.into_iter().filter(|f| f.0.has_var(w)).collect();
        for part in &sol.parts {
            let q = char_poly(&part.q, w).primitive().1;
            let mult = of.iter().find(|f| f.0.primitive().1 == q).map_or(0, |f| f.1 as usize);
            let mut keep = part.clone();
            keep.c.iter_mut().take(mult).flatten().for_each(|c| *c = RF::from(0));
            e.push(CFinite { parts: vec![keep] }.expr(&r.ctx, n));
            for m in 0..mult {
                let mut fresh = |out: &mut Vec<Expr>, t: Expr| {
                    k += 1;
                    out.push(util::product(vec![Expr::call("C", vec![int(k)]), powi(n, m as i64), t]));
                };
                match part.q.len() {
                    2 => fresh(&mut e, root_term(&r.ctx, &part.q, &[RF::from(1)], n)),
                    3 => {
                        let half: RF = Rat::frac(1, 2).into();
                        let basis = root_term(&r.ctx, &part.q, &[half.clone(), RF::from(0)], n);
                        if basis.args_of("Plus").is_some() {
                            let two = root_term(&r.ctx, &part.q, &[RF::from(1), RF::from(0)], n);
                            two.args().iter().for_each(|t| fresh(&mut e, t.clone()));
                        } else {
                            // cosine and sine
                            fresh(&mut e, basis.clone());
                            fresh(&mut e, cos_to_sin(&basis));
                        }
                    }
                    l => {
                        for i in 0..l - 1 {
                            let mut c = vec![RF::from(0); l - 1];
                            c[i] = RF::from(1);
                            fresh(&mut e, root_term(&r.ctx, &part.q, &c, n));
                        }
                    }
                }
            }
        }
        Outcome::exact(util::sum(e), "every solution of a linear recurrence is one particular solution plus the solutions built from the characteristic roots").note(if k == 1 { "C[1] is a free constant".to_string() } else { format!("C[1] to C[{k}] are free constants") })
    };
    let x = util::sym(["r", "z", "x", "w"].into_iter().find(|s| !r.ctx.vars.contains(&util::sym(s))).unwrap_or("r$"));
    let name = x.clone();
    let mut c2 = r.ctx.clone();
    c2.vars.push(x);
    out = out.note(format!("characteristic polynomial in {name}: {}", c2.factored(&own.primitive().1)));
    let _ = a;
    Ok(Some(out))
}
fn cos_to_sin(e: &Expr) -> Expr {
    match &**e {
        quod_expr::Node::Fn(h, a) if h.is_sym("Cos") => Expr::call("Sin", a.clone()),
        quod_expr::Node::Fn(h, a) if h.is_sym("Times") => Expr::apply(h.clone(), a.iter().map(cos_to_sin).collect()),
        _ => e.clone(),
    }
}
/// The same sequence indexed from 0 instead of s, by running the recurrence backwards.
fn shift_solution(sol: &CFinite, p: &[RF], s: i64, nv: usize) -> Option<CFinite> {
    let d = p.len() - 1;
    if s.abs() > 60 {
        return None;
    }
    let mut v: Vec<RF> = (0..d).map(|i| sol.at(i)).collect();
    let k = p[0].inv()?;
    if s > 0 {
        for _ in 0..s {
            let t = (1..=d).fold(RF::from(0), |t, i| t.sub(&p[i].mul(&v[i - 1])));
            v.insert(0, t.mul(&k));
            v.pop();
        }
    } else {
        v = (0..d).map(|i| sol.at(i + (-s) as usize)).collect();
    }
    CFinite::new(p, &v, nv)
}
fn first_order(r: &mut Recurrence, a: &Expr, n: &Expr) -> Result<Outcome, String> {
    let nv = r.ctx.vars.len();
    let ratio = r.coef[0].neg().div(&r.coef[1]).ok_or("the leading coefficient is zero")?;
    let h = Fac::from_rf(&ratio);
    let bad = h.f.iter().filter_map(|(q, _)| crate::rf::max_int_root(q, N)).max();
    let st = starts(r, 1)?;
    let s = st.as_ref().map_or(bad.map_or(0, |b| b + 1), |x| x.0);
    let c = st.as_ref().map_or(Expr::call("C", vec![int(1)]), |x| r.ctx.expr(&x.1[0]));
    if bad.is_some_and(|b| b >= s) {
        return Err(format!("a coefficient vanishes or is infinite at {n} = {}, so the recurrence does not determine the sequence past that point", bad.unwrap()));
    }
    let when = [util::call("GreaterEqual", &[n, &int(s)])];
    // y(s) = 1
    let one = Value { r: RF::from(1), left: vec![] };
    let y = from_ratio(&r.ctx, &h, s, &one).unwrap_or_else(|| {
        let k = Expr::call("K", vec![int(1)]);
        Expr::call("Product", vec![util::subst(&r.ctx.expr(&ratio), n, &k), Expr::list(vec![k, int(s), sub(n, &int(1))])])
    });
    if r.rhs.is_empty() {
        return Ok(Outcome::exact(mul(&c, &y), "the solution is the running product of the ratio of neighbouring terms, written in closed form").when(when));
    }
    // a(n) = y(n) (c + sum_{i=s}^{n-1} g(i)/(c_1(i) y(i+1)))
    let y1 = util::subst(&y, n, &add(n, &int(1)));
    let k = util::sym("k");
    let mut parts = vec![mul(&c, &y)];
    let mut closed = true;
    for g in r.rhs.clone() {
        let u = div(&div(&g, &r.ctx.expr(&r.coef[1])), &y1);
        let uk = util::subst(&u, n, &k);
        match crate::sums::indefinite(&uk, &k) {
            Some(big) => {
                let d = sub(&util::subst(&big, &k, n), &util::subst(&big, &k, &int(s)));
                parts.push(util::expand(&mul(&y, &d)));
            }
            None => {
                // harmonic numbers and other sums known in closed form
                let o = crate::sums::difference(&util::tidy(&uk), &k, &int(s), &sub(n, &int(1)));
                if let Some(v) = o.and_then(|o| Some((o.status, o.value?))).filter(|o| o.0 == crate::outcome::Status::Exact).map(|o| o.1).filter(|v| !v.contains(&k)) {
                    parts.push(util::expand(&mul(&y, &v)));
                    continue;
                }
                closed = false;
                let i = Expr::call("K", vec![int(1)]);
                let sum = Expr::call("Sum", vec![util::subst(&uk, &k, &i), Expr::list(vec![i, int(s), sub(n, &int(1))])]);
                parts.push(mul(&y, &sum));
            }
        }
    }
    let e = crate::sums::combine_terms(&util::sum(parts), n);
    // Replay a few exact steps as an independent check.
    if let Some(x) = &st {
        let mut v = x.1[0].clone();
        for m in s..s + 6 {
            let close = |a: &RF, b: &RF, ctx: &Ctx| {
                let e = Expr::list(vec![ctx.expr(a), ctx.expr(b)]);
                let env = crate::pieces::samples(&e, &[]);
                crate::num::eval(&e.args()[0], &env).zip(crate::num::eval(&e.args()[1], &env)).is_none_or(|(a, b)| crate::num::close(a, b, 1e-9))
            };
            if closed && values_at(&e, n, &mut r.ctx, m).is_some_and(|w| w != v && !close(&w, &v, &r.ctx)) {
                return Err("internal check failed: the solution does not reproduce the sequence".into());
            }
            let g = r.rhs.clone().iter().try_fold(RF::from(0), |t, g| Some(t.add(&values_at(g, n, &mut r.ctx, m)?)));
            let (Some(g), Some(c0), Some(c1)) = (g, r.coef[0].at(N, &m.into()), r.coef[1].at(N, &m.into())) else { break };
            let Some(w) = g.sub(&c0.mul(&v)).div(&c1) else { break };
            v = w;
        }
    }
    let _ = (a, nv);
    let o = Outcome::exact(e, "variation of constants turns a first-order recurrence into one sum");
    Ok(if closed { o } else { o.note("the remaining sum has no closed form of hypergeometric type, so it is left as a sum") }.when(when))
}
fn higher_order(r: &mut Recurrence, a: &Expr, n: &Expr) -> Result<Outcome, String> {
    let nv = r.ctx.vars.len();
    let j = r.coef.len() - 1;
    let d = r.coef.iter().fold(Poly::one(), |d, c| d.mul(&c.d.div_exact(&crate::rf::gcd(&d, &c.d)).unwrap()));
    let p: Vec<Poly> = r.coef.iter().map(|c| c.n.mul(&d.div_exact(&c.d).unwrap())).collect();
    let ys = petkovsek(&p, N, nv);
    if ys.is_empty() {
        return Err("no solution of hypergeometric type with rational data was found".into());
    }
    let clean = |f: &Poly| crate::rf::max_int_root(f, N).map_or(0, |x| x + 1);
    let n1 = ys.iter().flat_map(|y| y.f.iter().map(|x| clean(&x.0))).max().unwrap_or(0).max(clean(&p[j]));
    let one = Value { r: RF::from(1), left: vec![] };
    let forms: Vec<Expr> = ys.iter().map(|y| from_ratio(&r.ctx, y, n1, &one)).collect::<Option<_>>().ok_or("a solution was found but it has no closed form")?;
    let when = [util::call("GreaterEqual", &[n, &int(n1)])];
    let why = "each part was found by Petkovšek's algorithm and satisfies the recurrence as an identity of rational functions";
    let Some((s, mut v)) = starts(r, j)? else {
        let e = util::sum(forms.iter().enumerate().map(|(i, f)| mul(&Expr::call("C", vec![int(i as i64 + 1)]), f)).collect());
        let o = Outcome::exact(e, why).when(when);
        return Ok(if ys.len() == j { o } else { o.note(format!("these are {} of {j} independent solutions; the others are not of this type over the rationals", ys.len())) });
    };
    // Run the recurrence up to n1 .. n1 + j - 1 and fit.
    while s + (v.len() as i64) < n1 + j as i64 + 3 {
        let m = v.len() - j;
        let x = Rat::from(s + m as i64);
        let c: Vec<RF> = p.iter().map(|q| RF::from(q.clone()).at(N, &x).unwrap()).collect();
        let t = (0..j).fold(RF::from(0), |t, i| t.sub(&c[i].mul(&v[m + i])));
        v.push(t.div(&c[j]).ok_or(format!("the leading coefficient vanishes at {n} = {}, so the starting values do not determine the sequence", s + m as i64))?);
    }
    if s > n1 {
        return Err(format!("starting values are needed from {n} = {n1}"));
    }
    let off = (n1 - s) as usize;
    let mut w = vec![RF::from(1); ys.len()];
    let mut rows = vec![];
    for i in 0..j {
        rows.push(w.iter().cloned().chain([v[off + i].clone()]).collect::<Vec<_>>());
        for (x, y) in w.iter_mut().zip(&ys) {
            *x = x.mul(&y.rf().at(N, &Rat::from(n1 + i as i64)).ok_or("a ratio is infinite")?);
        }
    }
    let sq: Vec<Vec<RF>> = rows[..ys.len()].to_vec();
    let c = solve_rf(sq).ok_or("the starting values could not be matched")?;
    if rows.iter().any(|row| (0..ys.len()).fold(RF::from(0), |t, i| t.add(&c[i].mul(&row[i]))) != row[ys.len()]) {
        return Err("solutions of hypergeometric type exist, but this one with these starting values is not a combination of them".into());
    }
    let e = util::sum(forms.iter().zip(&c).map(|(f, c)| mul(&r.ctx.expr(c), f)).collect());
    let _ = a;
    Ok(Outcome::exact(e, why).when(when))
}

/// a[n] == p a[n/q] + f(n): exact value on powers of q, and the growth rate (master theorem,
/// Bentley, Haken, Saxe 1980; with logarithms as in Cormen et al.).
fn divide_and_conquer(eqs: &Expr, a: &Expr, n: &Expr) -> Option<Outcome> {
    let list = as_list(eqs);
    let main = list.iter().find(|q| q.args_of("Equal").is_some_and(|v| v.iter().any(|s| s.contains(&Expr::apply(a.clone(), vec![n.clone()])))))?;
    let [l, r] = main.args_of("Equal")? else { return None };
    let e = util::expand(&util::tidy(&sub(l, r)));
    let (mut p, mut q, mut f, mut c0) = (Rat::zero(), None, vec![], Rat::zero());
    for t in e.args_of("Plus")?.iter() {
        if !has_call(t, a) {
            f.push(t.clone());
            continue;
        }
        let (c, u) = util::coeff(t);
        if !is_call(&u, a) {
            return None;
        }
        let x = u.args()[0].clone();
        let x = x.args_of("Floor").or(x.args_of("Ceiling")).map_or(x.clone(), |v| v[0].clone());
        let (s, rest) = util::coeff(&x);
        if &rest != n {
            return None;
        }
        if s.is_one() {
            c0 = c;
        } else {
            if q.is_some_and(|z: Rat| z != s) {
                return Some(Outcome::refused("the pieces have different sizes; only equal pieces are supported"));
            }
            q = Some(s);
            p = p + c;
        }
    }
    let q = q?.recip();
    if c0.is_zero() {
        return None;
    }
    let p = -(&p / &c0);
    let f = util::sum(f.iter().map(|t| mul(&Expr::rat(-c0.recip()), t)).collect());
    if q <= Rat::one() || p.is_neg() || p.is_zero() {
        return Some(Outcome::refused("divide and conquer needs a positive number of pieces, each smaller than the whole"));
    }
    if !q.is_int() || p < Rat::one() {
        return Some(Outcome::refused("the master theorem is applied only for a whole shrink factor and at least one piece"));
    }
    // f ~ c n^s log(n)^t, with s and t read from the dominant term
    let mut best: Option<(Rat, i64, Rat)> = None;
    for t in f.args_of("Plus").map_or(vec![f.clone()], |v| v.to_vec()) {
        if t.is_int(0) {
            continue;
        }
        let (c, rest) = util::coeff(&t);
        let (mut s, mut lg, mut ok) = (Rat::zero(), 0, true);
        for g in rest.args_of("Times").map_or(vec![rest.clone()], |v| v.to_vec()) {
            let (b, x) = g.base_exp();
            if &b == n && x.as_rat().is_some() {
                s = x.as_rat()?;
            } else if b.args_of("Log").is_some_and(|v| v.last() == Some(n) && (v.len() == 1 || v[0].as_rat().is_some_and(|r| r > Rat::one()))) && x.as_i64().is_some_and(|k| k > 0) {
                lg = x.as_i64()?;
            } else if g.contains(n) {
                ok = false;
            }
        }
        if !ok {
            return Some(Outcome::refused(format!("the cost {t} is not of the form c {n}^s Log[{n}]^t")));
        }
        if best.as_ref().is_none_or(|b| (&s, lg) > (&b.0, b.1)) {
            best = Some((s, lg, c));
        }
    }
    if best.as_ref().is_some_and(|b| b.2.is_neg()) {
        return Some(Outcome::refused("the master theorem needs a cost that is positive for large n"));
    }
    let crit = if let Some(k) = exact_log(&p, &q) { Expr::rat(k) } else { div(&util::call("Log", &[&Expr::rat(p.clone())]), &util::call("Log", &[&Expr::rat(q.clone())])) };
    let log = |k: i64| powi(&util::call("Log", &[n]), k);
    let (theta, case) = match &best {
        None => (pow(n, &crit), "there is no extra cost, so the leaves decide"),
        Some((s, t, _)) => {
            // compare q^s with p exactly: s = u/v, q^u against p^v
            let (u, v) = (s.num().to_i64()?, s.den().to_i64()?);
            if u.abs() > 400 || v > 400 {
                return None;
            }
            match q.pow(u).cmp(&p.pow(v)) {
                std::cmp::Ordering::Less => (pow(n, &crit), "the leaves of the recursion dominate"),
                std::cmp::Ordering::Equal => (mul(&pow(n, &crit), &log(t + 1)), "every level of the recursion costs about the same"),
                std::cmp::Ordering::Greater => (mul(&pow(n, &Expr::rat(s.clone())), &log(*t)), "the work at the top dominates"),
            }
        }
    };
    let growth = Expr::call("Theta", vec![theta]);
    // On n = q^m the recurrence is linear in m.
    let start = list.iter().find_map(|e| {
        let v = e.args_of("Equal")?;
        if is_call(&v[0], a) && v[0].args()[0].as_i64()? == 1 { Some(v[1].clone()) } else { None }
    });
    let b = Expr::sym("b$");
    let m = Expr::sym("m$");
    let size = pow(&Expr::rat(q.clone()), &m);
    let logn = div(&util::call("Log", &[n]), &util::call("Log", &[&Expr::rat(q.clone())]));
    let exact = start.and_then(|v| {
        // f(q^m): write n^s as (q^s)^m and Log[n] as m Log[q]
        let g = f.args_of("Plus").map_or(vec![f.clone()], |v| v.to_vec()).iter().map(|t| {
            let fs = t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec());
            Some(util::product(fs.iter().map(|g| {
                let (bb, x) = g.base_exp();
                if &bb == n {
                    Some(pow(&pow(&Expr::rat(q.clone()), &x), &m)).filter(|e| e.args_of("Power").is_some_and(|v| v[0].as_rat().is_some()) || e.is_number())
                } else if let Some(v) = bb.args_of("Log") {
                    let base = if v.len() == 2 { div(&util::call("Log", &[&Expr::rat(q.clone())]), &util::call("Log", &[&v[0]])) } else { util::call("Log", &[&Expr::rat(q.clone())]) };
                    Some(pow(&mul(&m, &base), &x))
                } else {
                    Some(g.clone())
                }
            }).collect::<Option<Vec<_>>>()?))
        }).collect::<Option<Vec<_>>>()?;
        let at = |e: Expr| Expr::apply(b.clone(), vec![e]);
        let g = util::subst(&util::sum(g), &m, &add(&m, &int(1)));
        let eq1 = util::eq(&at(add(&m, &int(1))), &add(&mul(&Expr::rat(p.clone()), &at(m.clone())), &g));
        let o = rsolve(&Expr::list(vec![eq1, util::eq(&at(int(0)), &v)]), &b, &m);
        // back to n: p^m = n^log_q(p), (q^s)^m = n^s
        fn back(e: &Expr, m: &Expr, n: &Expr, q: &Rat, logn: &Expr) -> Expr {
            if let Some([b, x]) = e.args_of("Power") {
                if let (Some(b), true) = (b.as_rat(), x == m) {
                    let k = exact_log(&b, q).map(Expr::rat).unwrap_or_else(|| div(&util::call("Log", &[&Expr::rat(b)]), &util::call("Log", &[&Expr::rat(q.clone())])));
                    return pow(n, &k);
                }
            }
            if e == m {
                return logn.clone();
            }
            match &**e {
                quod_expr::Node::Fn(h, a) => util::tidy(&Expr::apply(h.clone(), a.iter().map(|x| back(x, m, n, q, logn)).collect())),
                _ => e.clone(),
            }
        }
        o.value.map(|v| back(&v, &m, n, &q, &logn))
    });
    let _ = size;
    let thm = format!("by the master theorem the solution grows like {growth}: {case}");
    Some(match exact {
        Some(e) => Outcome::exact(e, format!("exact when {n} is a power of {q}: the recurrence is then linear in the exponent")).when([util::call("Element", &[&logn, &util::sym("Integers")])]).note(thm),
        None => Outcome::exact(growth, thm),
    })
}
/// k with q^k = p, for rational k with a small denominator.
fn exact_log(p: &Rat, q: &Rat) -> Option<Rat> {
    let r = p.to_f64().ln() / q.to_f64().ln();
    (1..=6).find_map(|d| {
        let k = (r * d as f64).round() as i64;
        if k.abs() < 200 && (r * d as f64 - k as f64).abs() < 1e-9 && q.pow(k) == p.pow(d) { Some(Rat::frac(k, d)) } else { None }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;
    #[test]
    fn show() {
        for s in [
            "{a[n+2]==a[n+1]+a[n], a[0]==0, a[1]==1}",
            "{a[n+2]==a[n+1]+a[n], a[0]==2, a[1]==5}",
            "{a[n+1]==3a[n]+2, a[0]==1}",
            "a[n+1]==3a[n]+2",
            "{a[n+2]==4a[n+1]-4a[n], a[0]==1, a[1]==6}",
            "a[n+2]==4a[n+1]-4a[n]",
            "{a[n+2]==2a[n+1]-2a[n], a[0]==1, a[1]==1}",
            "a[n+2]==-a[n]",
            "a[n+2]==3a[n+1]-2a[n]+n 2^n+5",
            "{a[n]==a[n-1]+n^2, a[0]==0}",
            "{a[n+1]==r a[n]+c, a[0]==p}",
            "{a[n+3]==a[n+2]+a[n+1]+a[n], a[0]==0,a[1]==0,a[2]==1}",
            "{a[n+1]==(n+1)a[n], a[0]==1}",
            "{a[n+1]==(n+1)a[n]+n, a[0]==1}",
            "{a[n+1]==(n+1)a[n]+(n+1)!, a[0]==1}",
            "{n a[n]==(n+1)a[n-1]+2n, a[1]==1}",
            "a[n+1]==a[n](n+1)/(n+2)",
            "(n-1)a[n+2]-(n^2+3n-2)a[n+1]+2n(n+1)a[n]==0",
            "{a[n]==2a[n/2]+n, a[1]==0}",
            "a[n]==7a[n/2]+n^2",
            "a[n]==2a[n/2]+n Log[n]",
            "a[n]==a[n/2]+1",
            "{a[n+1]==a[n]^2, a[0]==2}",
            "{a[n+2]==a[n+1]+a[n], a[1]==1, a[2]==1}",
            "{a[n+2]==2a[n+1]+a[n], a[1]==1, a[2]==2}",
            "{a[n+1]==1/(n^2+1) a[n], a[0]==1}",
        ] {
            let o = rsolve(&parse(s).unwrap(), &parse("a[n]").unwrap(), &util::sym("n"));
            println!("{s}\n   {:?} {:?} {}\n   {:?} {:?}", o.value, o.status, o.reason, o.conditions, o.notes);
        }
    }
}
