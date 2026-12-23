//! Independent checks. Expressions are evaluated exactly at algebraic points with their own
//! arithmetic (not through the polynomial translation), so a certificate is re-checked by a
//! different route than the one that produced it.
use crate::budget::{unsupported, Res};
use crate::nf;
use crate::ralg::RealAlg;
use quod_expr::{Expr, Node};
use quod_num::Rat;

pub type Env = [(Expr, RealAlg)];

fn lookup(env: &Env, s: &Expr) -> Option<RealAlg> {
    env.iter().rev().find(|(n, _)| n == s).map(|(_, v)| v.clone())
}
/// Exact value; `None` where the expression is undefined (a zero denominator, an even root of
/// a negative number, a principal root of a negative number).
pub fn eval_num(e: &Expr, env: &Env) -> Res<Option<RealAlg>> {
    if !e.is_atom() {
        if let Some(v) = lookup(env, e) {
            return Ok(Some(v));
        }
    }
    match &**e {
        Node::Int(n) => return Ok(Some(RealAlg::rat(Rat::from(n.clone())))),
        Node::Rat(r) | Node::Dec(r, _) => return Ok(Some(RealAlg::rat(r.clone()))),
        Node::Real(x) => return Ok(Rat::parse(&format!("{x}")).map(RealAlg::rat)),
        Node::Sym(s) => {
            if let Some(v) = lookup(env, e) {
                return Ok(Some(v));
            }
            if s.name() == "GoldenRatio" {
                let r5 = RealAlg::int(5).sqrt()?;
                return Ok(Some(r5.add(&RealAlg::int(1))?.mul(&RealAlg::rat(Rat::frac(1, 2)))?));
            }
            return unsupported(format!("{} has no value here.", s.name()));
        }
        Node::Str(_) => return unsupported("Text has no numeric value."),
        Node::Fn(..) => {}
    }
    let a = e.args();
    macro_rules! val {
        ($x:expr) => {
            match eval_num($x, env)? {
                Some(v) => v,
                None => return Ok(None),
            }
        };
    }
    Ok(Some(match (e.head_name().unwrap_or(""), a) {
        ("Plus", _) => {
            let mut s = RealAlg::int(0);
            for x in a {
                s = s.add(&val!(x))?;
            }
            s
        }
        ("Times", _) => {
            let mut s = RealAlg::int(1);
            for x in a {
                s = s.mul(&val!(x))?;
            }
            s
        }
        ("Power", [b, x]) => {
            let b = val!(b);
            let Some(r) = crate::formula::numeric(x) else { return unsupported(format!("{e} is not algebraic.")) };
            if r.is_int() {
                if b.sign() == 0 && r.is_neg() {
                    return Ok(None);
                }
                b.powi(r.num().to_i64().unwrap_or(i64::MAX))?
            } else {
                let q = r.den().to_u64().filter(|q| *q <= 64).unwrap_or(0) as u32;
                if q == 0 || b.sign() < 0 || (b.sign() == 0 && r.is_neg()) {
                    return Ok(None);
                }
                b.nth_root(q)?.powi(r.num().to_i64().unwrap_or(i64::MAX))?
            }
        }
        ("Sqrt", [b]) => {
            let b = val!(b);
            if b.sign() < 0 {
                return Ok(None);
            }
            b.sqrt()?
        }
        ("CubeRoot", [b]) => val!(b).nth_root(3)?,
        ("Surd", [b, k]) => {
            let b = val!(b);
            let k = k.as_i64().filter(|k| (1..=64).contains(k)).unwrap_or(0) as u32;
            if k == 0 || (k % 2 == 0 && b.sign() < 0) {
                return Ok(None);
            }
            b.nth_root(k)?
        }
        ("Abs", [b]) => {
            let b = val!(b);
            if b.sign() < 0 { b.neg() } else { b }
        }
        ("Sign", [b]) => RealAlg::int(val!(b).sign() as i64),
        ("Min" | "Max", _) => {
            let mut best: Option<RealAlg> = None;
            for x in a.iter().flat_map(|x| x.args_of("List").map_or(vec![x.clone()], |v| v.to_vec())) {
                let v = val!(&x);
                best = Some(match best {
                    None => v,
                    Some(b) => {
                        if (e.head_name() == Some("Max")) == (v > b) { v } else { b }
                    }
                });
            }
            match best {
                Some(b) => b,
                None => return unsupported("Min and Max need arguments."),
            }
        }
        ("Root", [f, k]) => {
            let (Some([body]), Some(k)) = (f.args_of("Function"), k.as_i64()) else { return unsupported("Not a Root object.") };
            match root_of(body, k, env)? {
                Some(v) => v,
                None => return Ok(None),
            }
        }
        _ => return unsupported(format!("{e} cannot be evaluated exactly here.")),
    }))
}
/// The k-th real root (with multiplicity) of a polynomial in Slot[1] whose coefficients are
/// evaluated in the environment.
fn root_of(body: &Expr, k: i64, env: &Env) -> Res<Option<RealAlg>> {
    let slot = Expr::sym("\u{1}root");
    let body = body.subst_raw(&Expr::call("Slot", vec![Expr::from(1)]), &slot);
    let t = crate::formula::translate(&Expr::call("Equal", vec![body, Expr::from(0)]), std::slice::from_ref(&slot))?;
    let mut atoms = vec![];
    t.f.atoms(&mut atoms);
    let Some(p) = atoms.first().cloned().cloned() else { return Ok(None) };
    let cs = p.coeffs(0);
    // evaluate each coefficient (a polynomial in the other symbols) exactly
    let mut vals = vec![];
    for c in &cs {
        let mut acc = RealAlg::int(0);
        for (m, q) in c.terms() {
            let mut term = RealAlg::rat(q.clone());
            for (i, &e) in m.iter().enumerate() {
                if e > 0 {
                    let Some(v) = lookup(env, &t.names[i]) else { return unsupported(format!("{} has no value here.", t.names[i])) };
                    term = term.mul(&v.powi(e as i64)?)?;
                }
            }
            acc = acc.add(&term)?;
        }
        vals.push(acc);
    }
    while vals.last().is_some_and(|v| v.sign() == 0) {
        vals.pop();
    }
    if vals.len() <= 1 {
        return Ok(None);
    }
    let (kf, els) = nf::field_of(&vals)?;
    let mut list = vec![];
    for r in nf::kp_roots(&kf, &els)? {
        for _ in 0..r.mult {
            list.push(r.val.clone());
        }
    }
    Ok(list.get((k - 1).max(0) as usize).cloned().filter(|_| k >= 1))
}
/// Truth value; `None` where some part is undefined (then the statement counts as false).
pub fn eval_bool(e: &Expr, env: &Env) -> Res<Option<bool>> {
    eval_bool_mode(e, env, false)
}
/// With `lazy`, And and Or stop at the first deciding part (used for solution formulas, whose
/// earlier conditions guard the later ones).
pub fn eval_bool_mode(e: &Expr, env: &Env, lazy: bool) -> Res<Option<bool>> {
    if e.is_sym("True") {
        return Ok(Some(true));
    }
    if e.is_sym("False") {
        return Ok(Some(false));
    }
    let a = e.args();
    let h = e.head_name().unwrap_or("");
    let cmp = |r: &str, x: &RealAlg, y: &RealAlg| -> bool {
        match r {
            "Less" => x < y,
            "LessEqual" => x <= y,
            "Greater" => x > y,
            "GreaterEqual" => x >= y,
            "Equal" => x == y,
            _ => x != y,
        }
    };
    Ok(match h {
        "And" | "List" => {
            let mut out = Some(true);
            for x in a {
                match eval_bool_mode(x, env, lazy)? {
                    None => return Ok(None),
                    Some(false) if lazy => return Ok(Some(false)),
                    Some(false) => out = Some(false),
                    _ => {}
                }
            }
            out
        }
        "Or" => {
            let mut out = Some(false);
            for x in a {
                match eval_bool_mode(x, env, lazy)? {
                    None if lazy => {}
                    None => return Ok(None),
                    Some(true) if lazy => return Ok(Some(true)),
                    Some(true) => out = Some(true),
                    _ => {}
                }
            }
            out
        }
        "Not" if a.len() == 1 => eval_bool_mode(&a[0], env, lazy)?.map(|b| !b),
        "Implies" if a.len() == 2 => match (eval_bool(&a[0], env)?, eval_bool(&a[1], env)?) {
            (Some(p), Some(q)) => Some(!p || q),
            _ => None,
        },
        "Equivalent" | "Xor" if a.len() >= 2 => {
            let mut v = vec![];
            for x in a {
                match eval_bool(x, env)? {
                    Some(b) => v.push(b),
                    None => return Ok(None),
                }
            }
            Some(if h == "Xor" { v.iter().filter(|b| **b).count() % 2 == 1 } else { v.iter().all(|b| *b) || v.iter().all(|b| !*b) })
        }
        "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" if a.len() >= 2 => {
            let mut vs = vec![];
            for x in a {
                match eval_num(x, env)? {
                    Some(v) => vs.push(v),
                    None => return Ok(None),
                }
            }
            Some(vs.windows(2).all(|w| cmp(h, &w[0], &w[1])))
        }
        "Unequal" if a.len() >= 2 => {
            let mut vs = vec![];
            for x in a {
                match eval_num(x, env)? {
                    Some(v) => vs.push(v),
                    None => return Ok(None),
                }
            }
            Some((0..vs.len()).all(|i| (i + 1..vs.len()).all(|j| vs[i] != vs[j])))
        }
        "Inequality" if a.len() >= 3 && a.len() % 2 == 1 => {
            let mut vs = vec![];
            for x in a.iter().step_by(2) {
                match eval_num(x, env)? {
                    Some(v) => vs.push(v),
                    None => return Ok(None),
                }
            }
            Some((0..vs.len() - 1).all(|i| cmp(a[2 * i + 1].as_sym().map_or("", |s| s.name()), &vs[i], &vs[i + 1])))
        }
        "Element" if a.len() == 2 => {
            let v = match eval_num(&a[0], env)? {
                Some(v) => v,
                None => return Ok(None),
            };
            match a[1].as_sym().map(|s| s.name()) {
                Some("Reals") => Some(true),
                Some("Integers") => Some(v.as_rat().is_some_and(|r| r.is_int())),
                _ => return unsupported("Unknown domain."),
            }
        }
        _ => return unsupported(format!("{e} cannot be checked by evaluation.")),
    })
}

/// Re-check an answer's certificate by exact evaluation, independently of how it was found.
/// Returns the number of facts checked, or what failed.
pub fn check(a: &crate::answer::Answer) -> Result<usize, String> {
    crate::budget::entry(|| {
        let r = check_inner(a);
        if crate::budget::poisoned() { Err("The check needed more work than the limit allows.".into()) } else { r }
    })
}
fn check_inner(a: &crate::answer::Answer) -> Result<usize, String> {
    use crate::answer::Status;
    if a.status == Status::Refused {
        return Ok(0);
    }
    let c = &a.certificate;
    let mut n = 0;
    let quantified = c.statement.as_ref().is_some_and(|s| {
        let mut q = false;
        s.any(&mut |t| {
            if matches!(t.head_name(), Some("ForAll" | "Exists")) {
                q = true;
            }
            false
        });
        q
    });
    for (e, v) in &c.known {
        if !agrees_60(e, v) {
            return Err(format!("{e} does not match its stated exact value."));
        }
        n += 1;
    }
    // closed Root objects in the answer are evaluated once, not at every point
    let mut closed: Vec<(Expr, RealAlg)> = vec![];
    a.result.any(&mut |t| {
        if t.head_name() == Some("Root") && t.variables().is_empty() && !closed.iter().any(|(e, _)| e == t) {
            if let Ok(Some(v)) = eval_num(t, &[]) {
                closed.push((t.clone(), v));
            }
        }
        false
    });
    let with_known = |asg: &Env| -> Vec<(Expr, RealAlg)> {
        let mut env = c.known.clone();
        env.extend(closed.iter().cloned());
        env.extend(asg.iter().cloned());
        env
    };
    let truthy = |e: &Expr, env: &Env| -> Result<bool, String> {
        // one variable: exact signs of the polynomials at the point are much cheaper than
        // evaluating every term as an algebraic number
        if env.len() == 1 {
            if let Some(b) = by_polynomials(e, &env[0]) {
                return Ok(b);
            }
        }
        match eval_bool_mode(e, &with_known(env), true) {
            Ok(b) => Ok(b == Some(true)),
            // too large to evaluate term by term (say x^200 at an algebraic x): one variable
            // statements fall back to exact signs of their polynomials at the point
            Err(r) if env.len() == 1 => by_polynomials(e, &env[0]).ok_or(r.reason),
            Err(r) => Err(r.reason),
        }
    };
    for (asg, truth) in &c.cells {
        // the statement itself at the sample point (quantifier-free statements only)
        if let (Some(s), false) = (&c.statement, quantified) {
            let got = truthy(s, asg)?;
            if got != *truth {
                return Err(format!("The statement is {got} at {} but the cell says {truth}.", crate::answer::rules(asg)));
            }
            n += 1;
        }
        // the answer at the same point (Reduce-style answers whose result is a condition)
        if a.result.head_name() != Some("List") && c.method.starts_with("cylindrical") && !c.method.contains("objective") {
            let got = truthy(&a.result, asg)?;
            if got != *truth {
                return Err(format!("The answer is {got} at {} but the statement is {truth} there.", crate::answer::rules(asg)));
            }
            n += 1;
        }
    }
    for (cs, k) in &c.root_counts {
        let p = crate::univ::zpoly_signed(cs);
        let sq = p.squarefree_part().map_err(|r| r.reason)?;
        let got = crate::zpoly::sturm_count(&crate::zpoly::sturm(&sq), None, None);
        if got != *k {
            return Err(format!("A polynomial has {got} real roots by Sturm's theorem, not {k}."));
        }
        n += 1;
    }
    for (l, r) in &c.identities {
        if !identity(l, r)? {
            return Err(format!("{l} == {r} does not hold."));
        }
        n += 1;
    }
    for (e, asg, v) in &c.values {
        match eval_num(e, &with_known(asg)).map_err(|r| r.reason)? {
            Some(w) if &w == v => n += 1,
            _ => return Err(format!("{e} does not take the stated value at {}.", crate::answer::rules(asg))),
        }
    }
    for asg in a.witness.iter() {
        if let (Some(s), false) = (&c.statement, quantified) {
            if c.method.starts_with("cylindrical") && !c.method.contains("objective") && !truthy(s, asg)? {
                return Err(format!("The statement is false at the stated witness {}.", crate::answer::rules(asg)));
            }
        }
    }
    for asg in a.counterexample.iter() {
        if let (Some(s), false) = (&c.statement, quantified) {
            if truthy(s, asg)? {
                return Err(format!("The statement is true at the stated counterexample {}.", crate::answer::rules(asg)));
            }
            n += 1;
        }
    }
    Ok(n)
}
/// Truth of a quantifier-free statement in one variable at a point, by exact signs of the
/// polynomials it translates to.
fn by_polynomials(e: &Expr, at: &(Expr, RealAlg)) -> Option<bool> {
    let t = crate::formula::translate(e, std::slice::from_ref(&at.0)).ok()?;
    if t.names.len() != 1 || t.f.has_quantifier() {
        return None;
    }
    t.f.eval3(&mut |p| {
        p.as_constant().map(|c| c.num().signum()).or_else(|| p.univariate(0).map(|u| at.1.sign_of(&crate::univ::zpoly_signed(&u))))
    })
}
/// A closed form agrees with an exact value to 60 digits (rigorous interval arithmetic).
pub fn agrees_60(e: &Expr, v: &RealAlg) -> bool {
    if let Ok(Some(w)) = eval_num(e, &[]) {
        return &w == v;
    }
    let Some(b) = crate::radical::ball(e, 400) else { return false };
    let Some(x) = b.round_digits(70) else { return false };
    let (lo, hi) = v.bounds(260);
    let tol = Rat::new(quod_num::Int::from(1u64), quod_num::Int::from(10u64).pow(60));
    &lo - &tol <= x && x <= &hi + &tol
}
/// l == r exactly: by evaluation when both are closed, else as polynomials in their symbols.
pub fn identity(l: &Expr, r: &Expr) -> Result<bool, String> {
    let mut d = crate::ex::sub(l, r);
    // replace C[k] parameters by fresh symbols
    let mut params = vec![];
    d.any(&mut |t| {
        if t.head_name() == Some("C") && !params.contains(t) {
            params.push(t.clone());
        }
        false
    });
    for (k, p) in params.into_iter().enumerate() {
        d = d.subst_raw(&p, &Expr::sym(&format!("\u{1}c{k}")));
    }
    let vars = d.variables();
    if vars.is_empty() {
        return match eval_num(&d, &[]).map_err(|x| x.reason)? {
            Some(v) => Ok(v.sign() == 0),
            None => Err(format!("{d} is undefined.")),
        };
    }
    let e = d;
    let syms = e.variables();
    let t = crate::formula::translate(&Expr::call("Equal", vec![e, Expr::from(0)]), &syms).map_err(|x| x.reason)?;
    match &t.f {
        crate::formula::F::T => Ok(true),
        crate::formula::F::A(p, crate::formula::Rel::Eq) => Ok(p.is_zero()),
        _ => Ok(false),
    }
}
