//! Independent checks. Expressions are evaluated exactly at algebraic points with their own
//! arithmetic (not through the polynomial translation), so a certificate is re-checked by a
//! different route than the one that produced it.
use crate::answer::{rules, Answer, Status};
use crate::budget::{spend, unsupported, Kind, Refusal, Res};
use crate::formula::{Rel, VarKind};
use crate::nf;
use crate::ralg::{dyadic_ceil, dyadic_floor, iv_add, iv_mul, Iv, RealAlg};
use crate::zpoly::ZPoly;
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};
use std::cmp::Ordering;

pub type Env = [(Expr, RealAlg)];

fn lookup(env: &Env, s: &Expr) -> Option<RealAlg> {
    env.iter().rev().find(|(n, _)| n == s).map(|(_, v)| v.clone())
}
/// cos(r Pi) exactly. With r/2 = p/q in lowest terms and x = 2 cos t, the polynomial
/// C_q(x) = 2 cos(q t) equals 2 exactly at x = 2 cos(2 Pi k/q), so the wanted number is found
/// by its position among those roots.
fn cos_pi(r: &Rat) -> Res<RealAlg> {
    let h = r * &Rat::frac(1, 2);
    let h = &h - &Rat::from(h.floor());
    let Some(q) = h.den().to_u64().filter(|q| *q <= 64) else {
        return unsupported("Angles are handled exactly only when they are multiples of Pi/32 or of 2 Pi/n with n at most 64.");
    };
    let p = h.num().to_u64().unwrap_or(0);
    let k = p.min(q - p) as usize;
    let (mut a, mut b) = (vec![Int::from(2)], vec![Int::ZERO, Int::ONE]);
    for _ in 1..q {
        let mut c = vec![Int::ZERO; b.len() + 1];
        for (i, v) in b.iter().enumerate() {
            c[i + 1] = v.clone();
        }
        for (i, v) in a.iter().enumerate() {
            c[i] = &c[i] - v;
        }
        a = std::mem::replace(&mut b, c);
    }
    b[0] = &b[0] - &Int::from(2);
    let roots = RealAlg::roots(&ZPoly::new(b))?;
    roots[roots.len() - 1 - k].0.mul(&RealAlg::rat(Rat::frac(1, 2)))
}
/// r when e is the angle r Pi.
fn pi_multiple(e: &Expr) -> Option<Rat> {
    if e.is_sym("Pi") {
        return Some(Rat::one());
    }
    if e.is_sym("Degree") {
        return Some(Rat::frac(1, 180));
    }
    if let Some(r) = crate::formula::numeric(e) {
        return r.is_zero().then_some(r);
    }
    match (e.head_name()?, e.args()) {
        ("Times", a) => {
            let mut r = Rat::one();
            let mut seen = false;
            for x in a {
                match crate::formula::numeric(x) {
                    Some(c) => r = &r * &c,
                    None if !seen => {
                        r = &r * &pi_multiple(x)?;
                        seen = true;
                    }
                    None => return None,
                }
            }
            seen.then_some(r)
        }
        ("Plus", a) => a.iter().try_fold(Rat::zero(), |s, x| Some(&s + &pi_multiple(x)?)),
        _ => None,
    }
}
/// cos(ArcCos[r]/n + q Pi) with n q whole, the form Viete's solution of a cubic takes: with
/// T_n the Chebyshev polynomial it is a root of T_n(c) = +-r, picked by interval arithmetic.
fn cos_viete(whole: &Expr, x: &Expr) -> Res<Option<RealAlg>> {
    let no = || unsupported(format!("{whole} cannot be evaluated exactly here."));
    let parts = x.args_of("Plus").map_or(vec![x.clone()], |v| v.to_vec());
    let (mut n, mut r, mut q) = (0, None, Rat::zero());
    for t in &parts {
        let fs = t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec());
        if let Some(u) = fs.iter().find_map(|u| u.args_of("ArcCos").filter(|a| a.len() == 1)) {
            let c = fs.iter().filter_map(crate::formula::numeric).fold(Rat::one(), |a, b| &a * &b);
            if fs.len() > 2 || r.is_some() || !c.num().is_one() || c.den() > &Int::from(16) {
                return no();
            }
            n = c.den().to_u64().unwrap_or(1) as usize;
            r = eval_num(&u[0], &[])?;
        } else if let Some(p) = pi_multiple(t) {
            q = &q + &p;
        } else {
            return no();
        }
    }
    let turns = &q * &Rat::from(n as i64);
    let (Some(r), true, Some(b)) = (r, turns.is_int(), crate::radical::ball(whole, 200)) else { return no() };
    let r = if turns.num().is_even() { r } else { r.neg() };
    // T_0 = 1, T_1 = c, T_(k+1) = 2 c T_k - T_(k-1)
    let (mut a, mut t) = (vec![Rat::one()], vec![Rat::zero(), Rat::one()]);
    for _ in 1..n {
        let mut c = vec![Rat::zero(); t.len() + 1];
        for (i, v) in t.iter().enumerate() {
            c[i + 1] = v * &Rat::from(2);
        }
        for (i, v) in a.iter().enumerate() {
            c[i] = &c[i] - v;
        }
        a = std::mem::replace(&mut t, c);
    }
    let (k, el) = nf::field_of(std::slice::from_ref(&r))?;
    let mut p: nf::KPoly = t.into_iter().map(|c| k.c(c)).collect();
    p[0] = k.sub(&p[0], &el[0]);
    let scale = Int::ONE.shl(b.p);
    let (lo, hi) = (Rat::new(b.lo(), scale.clone()), Rat::new(b.hi(), scale));
    let mut near = nf::kp_roots(&k, &p)?.into_iter().map(|r| r.val).filter(|v| {
        let (a, b) = v.bounds(150);
        a <= hi && lo <= b
    });
    match (near.next(), near.next()) {
        (Some(v), None) => Ok(Some(v)),
        _ => no(),
    }
}
/// Exact value; `None` where the expression is undefined (a zero denominator, an even root of
/// a negative number, a principal root of a negative number).
pub fn eval_num(e: &Expr, env: &Env) -> Res<Option<RealAlg>> {
    spend(8)?;
    if let Some(v) = lookup(env, e) {
        return Ok(Some(v));
    }
    match e.node() {
        Node::Int(n) => return Ok(Some(RealAlg::rat(Rat::from(n.clone())))),
        Node::Rat(r) | Node::Dec(r, _) => return Ok(Some(RealAlg::rat(r.clone()))),
        Node::Real(x) => {
            return match Rat::parse(&format!("{x}")).filter(|_| x.is_finite()) {
                Some(r) => Ok(Some(RealAlg::rat(r))),
                None => unsupported("This number is not finite."),
            }
        }
        Node::Sym(s) if s.name() == "GoldenRatio" => {
            let r5 = RealAlg::int(5).sqrt()?;
            return Ok(Some(r5.add(&RealAlg::int(1))?.mul(&RealAlg::rat(Rat::frac(1, 2)))?));
        }
        Node::Sym(s) => return unsupported(format!("{} has no value here.", s.name())),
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
    macro_rules! tru {
        ($x:expr) => {
            match eval_bool($x, env)? {
                Some(v) => v,
                None => return Ok(None),
            }
        };
    }
    // b^(p/q): the principal root, or the real one for odd q when `odd` is set
    let root = |b: &RealAlg, q: u32, p: i64, odd: bool| -> Res<Option<RealAlg>> {
        if (b.sign() < 0 && q > 1 && !(odd && q % 2 == 1)) || (b.sign() == 0 && p < 0) {
            return Ok(None);
        }
        Ok(Some(b.nth_root(q)?.powi(p)?))
    };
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
        ("Minus", [x]) => val!(x).neg(),
        ("Subtract", [x, y]) => val!(x).sub(&val!(y))?,
        ("Divide", [x, y]) => {
            let (n, d) = (val!(x), val!(y));
            if d.sign() == 0 {
                return Ok(None);
            }
            n.div(&d)?
        }
        ("Power", [b, x]) => {
            let b = val!(b);
            let Some(r) = crate::formula::numeric(x) else { return unsupported(format!("{e} is not algebraic.")) };
            let (Some(p), Some(q)) = (r.num().to_i64(), r.den().to_u64().filter(|q| *q <= if b.is_rational() { 1000 } else { 64 })) else { return unsupported("This power is too large to evaluate exactly.") };
            return root(&b, q as u32, p, false);
        }
        ("Sqrt", [b]) => return root(&val!(b), 2, 1, false),
        ("CubeRoot", [b]) => return root(&val!(b), 3, 1, true),
        ("Surd", [b, k]) => {
            let b = val!(b);
            let Some(k) = k.as_i64().filter(|k| (1..=64).contains(&k.abs())) else { return unsupported("Surd needs a whole number between 1 and 64 as its index.") };
            return root(&b, k.unsigned_abs() as u32, k.signum(), true);
        }
        ("Abs" | "RealAbs", [b]) => {
            let b = val!(b);
            if b.sign() < 0 { b.neg() } else { b }
        }
        ("Sign" | "RealSign", [b]) => RealAlg::int(val!(b).sign() as i64),
        ("UnitStep", [b]) => RealAlg::int((val!(b).sign() >= 0) as i64),
        ("Boole", [c]) => RealAlg::int(tru!(c) as i64),
        ("If", [c, x, y]) => return eval_num(if tru!(c) { x } else { y }, env),
        ("Piecewise", [ps, rest @ ..]) if rest.len() <= 1 => {
            for p in ps.args_of("List").unwrap_or(&[]) {
                let Some([v, c]) = p.args_of("List") else { return unsupported("Piecewise needs {value, condition} pairs.") };
                if tru!(c) {
                    return eval_num(v, env);
                }
            }
            match rest.first() {
                Some(d) => return eval_num(d, env),
                None => RealAlg::int(0),
            }
        }
        ("Clip", [u, rest @ ..]) if rest.len() <= 2 => {
            let pair = |k: usize| rest.get(k).and_then(|l| l.args_of("List")).filter(|l| l.len() == 2);
            if pair(rest.len().max(1) - 1).is_none() && !rest.is_empty() {
                return unsupported("Clip needs its limits as a list {min, max}.");
            }
            let u = val!(u);
            let (lo, hi) = match pair(0) {
                Some(l) => (val!(&l[0]), val!(&l[1])),
                None => (RealAlg::int(-1), RealAlg::int(1)),
            };
            let out = |k: usize, d: &RealAlg| pair(1).map_or(Ok(Some(d.clone())), |l| eval_num(&l[k], env));
            if u < lo {
                return out(0, &lo);
            }
            if u > hi {
                return out(1, &hi);
            }
            u
        }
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
            let (Some([body]), Some(k)) = (f.args_of("Function"), k.as_i64()) else { return unsupported("Only Root[polynomial &, k] is understood here.") };
            return root_of(body, k, env);
        }
        (h @ ("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc"), [x]) => {
            let Some(r) = pi_multiple(x) else { return cos_viete(e, x).and_then(|v| if h == "Cos" { Ok(v) } else { unsupported(format!("{e} cannot be evaluated exactly here.")) }) };
            let cos = cos_pi(&r)?;
            let sin = cos_pi(&(&r - &Rat::frac(1, 2)))?;
            let (n, d) = match h {
                "Sin" => return Ok(Some(sin)),
                "Cos" => return Ok(Some(cos)),
                "Tan" => (sin, cos),
                "Cot" => (cos, sin),
                "Sec" => (RealAlg::int(1), cos),
                _ => (RealAlg::int(1), sin),
            };
            if d.sign() == 0 {
                return Ok(None);
            }
            n.div(&d)?
        }
        _ => return unsupported(format!("{e} cannot be evaluated exactly here.")),
    }))
}
/// The k-th real root (with multiplicity) of a polynomial in Slot[1] whose coefficients are
/// evaluated in the environment.
fn root_of(body: &Expr, k: i64, env: &Env) -> Res<Option<RealAlg>> {
    let slot = Expr::sym("\u{1}root");
    let body = body.subst_raw(&Expr::call("Slot", vec![Expr::from(1)]), &slot);
    let (p, names, kinds) = crate::formula::read_poly(&body, &slot)?;
    // evaluate each coefficient (a polynomial in the other symbols) exactly
    let mut vals = vec![];
    for c in &p.coeffs(0) {
        let mut acc = RealAlg::int(0);
        for (m, q) in c.terms() {
            let mut term = RealAlg::rat(q.clone());
            for (i, &e) in m.iter().enumerate() {
                if e > 0 {
                    let v = match &kinds[i] {
                        VarKind::Const(v) => v.clone(),
                        _ => match lookup(env, &names[i]) {
                            Some(v) => v,
                            None => return unsupported(format!("{} has no value here.", names[i])),
                        },
                    };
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
    if vals.len() <= 1 || k < 1 {
        return Ok(None);
    }
    let (kf, els) = nf::field_of(&vals)?;
    let mut left = k as u64;
    for r in nf::kp_roots(&kf, &els)? {
        if left <= r.mult as u64 {
            return Ok(Some(r.val));
        }
        left -= r.mult as u64;
    }
    Ok(None)
}
/// Bounds on an expression by interval arithmetic, only where it is certainly defined.
fn enclose(e: &Expr, env: &Env, bits: usize) -> Option<Iv> {
    spend(16).ok()?;
    if let Some(v) = lookup(env, e) {
        return Some(v.bounds(bits));
    }
    match e.node() {
        Node::Int(n) => return Some((Rat::from(n.clone()), Rat::from(n.clone()))),
        Node::Rat(r) | Node::Dec(r, _) => return Some((r.clone(), r.clone())),
        _ => {}
    }
    let a = e.args();
    let iv = match (e.head_name()?, a) {
        ("Plus", _) => a.iter().try_fold((Rat::zero(), Rat::zero()), |s, x| Some(iv_add(&s, &enclose(x, env, bits)?)))?,
        ("Times", _) => a.iter().try_fold((Rat::one(), Rat::one()), |s, x| Some(iv_mul(&s, &enclose(x, env, bits)?)))?,
        ("Power", [b, x]) => {
            let k = x.as_i64().filter(|k| k.abs() <= 1000);
            let b0 = enclose(b, env, bits)?;
            match k {
                Some(k) => {
                    let u = k.abs();
                    let (lo, hi) = (b0.0.pow(u), b0.1.pow(u));
                    let straddles = b0.0.is_neg() && !b0.1.is_neg();
                    let p = if u % 2 == 1 { (lo, hi) } else if straddles { (Rat::zero(), lo.max(hi)) } else if lo <= hi { (lo, hi) } else { (hi, lo) };
                    if k >= 0 {
                        p
                    } else if p.1.is_neg() || (!p.0.is_neg() && !p.0.is_zero()) {
                        (p.1.recip(), p.0.recip())
                    } else {
                        return None;
                    }
                }
                None if x.as_rat() == Some(Rat::frac(1, 2)) => return sqrt_iv(&b0, bits),
                None => return None,
            }
        }
        ("Sqrt", [b]) => return sqrt_iv(&enclose(b, env, bits)?, bits),
        ("Abs", [b]) => {
            let b = enclose(b, env, bits)?;
            if !b.0.is_neg() {
                b
            } else if b.1.is_neg() {
                (-&b.1, -&b.0)
            } else {
                (Rat::zero(), (-&b.0).max(b.1))
            }
        }
        ("Min" | "Max", [_, ..]) => {
            let v: Vec<Iv> = a.iter().map(|x| enclose(x, env, bits)).collect::<Option<_>>()?;
            let (lo, hi) = (v.iter().map(|x| x.0.clone()), v.iter().map(|x| x.1.clone()));
            if e.head_name() == Some("Max") { (lo.max()?, hi.max()?) } else { (lo.min()?, hi.min()?) }
        }
        _ => return None,
    };
    Some((dyadic_floor(&iv.0, 2 * bits), dyadic_ceil(&iv.1, 2 * bits)))
}
fn sqrt_iv(b: &Iv, bits: usize) -> Option<Iv> {
    (!b.0.is_neg()).then(|| (crate::ralg::root_floor(&b.0, 2, bits), crate::ralg::root_ceil(&b.1, 2, bits)))
}
/// How two values compare; `None` where one is undefined. Bounds settle most comparisons,
/// exact arithmetic the rest.
fn compare(a: &Expr, b: &Expr, env: &Env) -> Res<Option<Ordering>> {
    let inf = |e: &Expr| {
        let minus = |v: &[Expr]| v.len() == 2 && v[0].is_int(-1) && v[1].is_sym("Infinity");
        if e.is_sym("Infinity") { 1 } else if e.args_of("DirectedInfinity").is_some_and(|v| v.len() == 1 && v[0].is_int(-1)) || e.args_of("Times").is_some_and(minus) { -1 } else { 0 }
    };
    let (x, y) = (inf(a), inf(b));
    if x != 0 || y != 0 {
        let other = if x != 0 { b } else { a };
        return Ok(if (x != 0 && y != 0) || eval_num(other, env)?.is_some() { Some(x.cmp(&y)) } else { None });
    }
    let known = |e: &Expr| lookup(env, e).or_else(|| e.as_rat().map(RealAlg::rat));
    if let (Some(x), Some(y)) = (known(a), known(b)) {
        return Ok(Some(x.cmp(&y)));
    }
    for bits in [48, 160] {
        if let (Some(x), Some(y)) = (enclose(a, env, bits), enclose(b, env, bits)) {
            if x.1 < y.0 {
                return Ok(Some(Ordering::Less));
            }
            if y.1 < x.0 {
                return Ok(Some(Ordering::Greater));
            }
        }
    }
    Ok(match (eval_num(a, env)?, eval_num(b, env)?) {
        (Some(x), Some(y)) => Some(x.cmp(&y)),
        _ => None,
    })
}
/// Three-valued And: false as soon as one part is false, else undefined if one part is.
fn all3(v: impl Iterator<Item = Res<Option<bool>>>) -> Res<Option<bool>> {
    let mut out = Some(true);
    let mut late = None;
    for x in v {
        match x {
            Ok(Some(false)) => return Ok(Some(false)),
            Ok(Some(true)) => {}
            Ok(None) => out = None,
            Err(r) => late = Some(r),
        }
    }
    late.map_or(Ok(out), Err)
}
/// Truth value; `None` where it is undefined. And, Or and Not are combined as in Kleene's
/// three-valued logic, so a false part settles an And whatever the other parts do.
pub fn eval_bool(e: &Expr, env: &Env) -> Res<Option<bool>> {
    if e.is_sym("True") {
        return Ok(Some(true));
    }
    if e.is_sym("False") {
        return Ok(Some(false));
    }
    let a = e.args();
    let h = e.head_name().unwrap_or("");
    let ev = |x: &Expr| eval_bool(x, env);
    let not = |r: Res<Option<bool>>| r.map(|v| v.map(|b| !b));
    let rel = |x: &Expr, r: &str, y: &Expr| -> Res<Option<bool>> {
        let Some(r) = Rel::from_head(r) else { return unsupported(format!("{r} is not a comparison.")) };
        Ok(compare(x, y, env)?.map(|o| r.holds(o as i32)))
    };
    match h {
        "And" | "List" => all3(a.iter().map(ev)),
        "Nand" => not(all3(a.iter().map(ev))),
        "Or" => not(all3(a.iter().map(|x| not(ev(x))))),
        "Nor" => all3(a.iter().map(|x| not(ev(x)))),
        "Not" if a.len() == 1 => not(ev(&a[0])),
        "Implies" if a.len() == 2 => not(all3([ev(&a[0]), not(ev(&a[1]))].into_iter())),
        "Equivalent" if a.len() >= 2 => {
            let v = a.iter().map(ev).collect::<Res<Vec<_>>>()?;
            Ok(if v.contains(&Some(true)) && v.contains(&Some(false)) { Some(false) } else if v.contains(&None) { None } else { Some(true) })
        }
        "Xor" if !a.is_empty() => {
            let v = a.iter().map(ev).collect::<Res<Option<Vec<bool>>>>()?;
            Ok(v.map(|v| v.iter().filter(|b| **b).count() % 2 == 1))
        }
        "If" if a.len() == 3 => {
            let c = ev(&a[0])?;
            c.map_or(Ok(None), |c| ev(&a[if c { 1 } else { 2 }]))
        }
        "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" if a.len() >= 2 => all3(a.windows(2).map(|w| rel(&w[0], h, &w[1]))),
        "Unequal" if a.len() >= 2 => all3((0..a.len()).flat_map(|i| (i + 1..a.len()).map(move |j| (i, j))).map(|(i, j)| rel(&a[i], h, &a[j]))),
        "Inequality" if a.len() >= 3 && a.len() % 2 == 1 => all3((0..a.len() - 2).step_by(2).map(|i| rel(&a[i], a[i + 1].as_sym().map_or("", |s| s.name()), &a[i + 2]))),
        "Positive" | "Negative" | "NonNegative" | "NonPositive" if a.len() == 1 => {
            let r = match h {
                "Positive" => "Greater",
                "Negative" => "Less",
                "NonNegative" => "GreaterEqual",
                _ => "LessEqual",
            };
            rel(&a[0], r, &Expr::from(0))
        }
        "Element" if a.len() == 2 => {
            let xs = a[0].args_of("Alternatives").or(a[0].args_of("List")).map_or(vec![a[0].clone()], |v| v.to_vec());
            let ints = match a[1].as_sym().map(|s| s.name()) {
                Some("Reals") => false,
                Some("Integers") => true,
                _ => return unsupported("Unknown domain."),
            };
            all3(xs.iter().map(|x| Ok(eval_num(x, env)?.map(|v| !ints || v.as_rat().is_some_and(|r| r.is_int())))))
        }
        _ => unsupported(format!("{e} cannot be checked by evaluation.")),
    }
}

/// Re-check an answer's certificate by exact evaluation, independently of how it was found.
/// Returns the number of facts checked, or what failed.
pub fn check(a: &Answer) -> Result<usize, String> {
    crate::budget::entry(|| match check_within(a, crate::budget::left()) {
        Check::Passed(n) => Ok(n),
        Check::Failed(e) => Err(e),
        Check::Unfinished(e) => Err(e),
    })
}
/// The outcome of re-checking an answer.
pub enum Check {
    /// This many facts hold.
    Passed(usize),
    /// A fact does not hold.
    Failed(String),
    /// The check itself could not be carried out, usually because the work limit was reached.
    Unfinished(String),
}
/// Re-check an answer with at most `share` units of work.
pub fn check_within(a: &Answer, share: u64) -> Check {
    match crate::budget::trial(share, || check_inner(a)) {
        Some(Ok(n)) => Check::Passed(n),
        Some(Err(Stop::Wrong(e))) => Check::Failed(e),
        Some(Err(Stop::Refused(r))) => Check::Unfinished(r.reason),
        None => Check::Unfinished("The check needs more work than the limit allows.".into()),
    }
}
enum Stop {
    Wrong(String),
    Refused(Refusal),
}
impl From<Refusal> for Stop {
    fn from(r: Refusal) -> Stop {
        Stop::Refused(r)
    }
}
fn wrong<T>(s: String) -> Result<T, Stop> {
    Err(Stop::Wrong(s))
}
/// Truth of a quantifier-free statement at a point; undefined counts as not true. Falls back
/// to exact signs in one number field when evaluating term by term is too much work.
fn truth_at(e: &Expr, env: &Env) -> Res<bool> {
    let direct = crate::budget::trial(crate::budget::left() / 16, || eval_bool(e, env));
    match direct {
        Some(Ok(b)) => Ok(b == Some(true)),
        Some(Err(r)) if r.kind != Kind::Budget => match in_field(e, env) {
            Ok(b) => Ok(b),
            Err(_) => Err(r),
        },
        _ => in_field(e, env),
    }
}
/// The same through the polynomial translation, with every sign computed in the number field
/// of the point.
fn in_field(e: &Expr, env: &Env) -> Res<bool> {
    let t = crate::formula::translate(e, &[])?;
    if t.f.has_quantifier() {
        return unsupported("Roots of variables are evaluated term by term.");
    }
    let mut vals = vec![];
    for (n, k) in t.names.iter().zip(&t.kinds) {
        vals.push(match (k, lookup(env, n)) {
            (VarKind::Const(v), _) => v.clone(),
            (_, Some(v)) => v,
            _ => return unsupported(format!("{n} has no value here.")),
        });
    }
    if let [v] = &vals[..] {
        return Ok(t.f.eval3(&mut |p| p.univariate(0).map(|u| v.sign_of(&crate::univ::zpoly_signed(&u)))).unwrap_or(false));
    }
    let mut err = None;
    let r = t.f.eval3(&mut |p| match sign_exact(p, &vals) {
        Ok(s) => Some(s),
        Err(e) => {
            err.get_or_insert(e);
            None
        }
    });
    match err {
        Some(e) => Err(e),
        None => Ok(r.unwrap_or(false)),
    }
}
/// The sign of p at a point with algebraic coordinates, exactly, without building the number
/// field of the point. By Liouville's inequality (Waldschmidt, Diophantine Approximation on
/// Linear Algebraic Groups, Prop. 3.14) a nonzero value f(a) with f in Z[x] satisfies
/// log|f(a)| >= -(D - 1) log L(f) - D sum_i deg_i(f) h(a_i), where D is the degree of the field,
/// L(f) the sum of the absolute values of the coefficients and h(a) = log M(a) / deg a; with
/// D at most the product of the degrees and M(a) at most the 2-norm of the minimal polynomial
/// (Landau), an enclosure inside (-2^-B, 2^-B) proves the value is zero.
fn sign_exact(p: &quod_poly::Poly, vals: &[RealAlg]) -> Res<i32> {
    if let Some(c) = p.as_constant() {
        return Ok(c.num().signum());
    }
    let f = p.primitive().1;
    let used: Vec<usize> = (0..vals.len()).filter(|&i| f.has_var(i)).collect();
    let mut distinct: Vec<&RealAlg> = vec![];
    for &i in &used {
        if !distinct.contains(&&vals[i]) {
            distinct.push(&vals[i]);
        }
    }
    let d = distinct.iter().try_fold(1u64, |d, v| d.checked_mul(v.degree() as u64)).filter(|d| *d <= 1 << 20);
    let Some(d) = d else { return unsupported("The point is too complicated to test exactly.") };
    let length = f.terms().fold(Int::ZERO, |a, (_, c)| &a + &c.num().abs());
    let mut big = (d - 1) * length.bits() as u64 + 2;
    for &i in &used {
        let (n, k) = (f.degree(i) as u64, vals[i].degree() as u64);
        big += (d * n).div_ceil(k) * vals[i].minpoly().norm2().bits() as u64;
    }
    if big > 1 << 22 {
        return unsupported("The point is too complicated to test exactly.");
    }
    let tiny = Rat::new(Int::ONE, Int::ONE.shl(big as usize));
    let mut bits = 64usize;
    loop {
        spend(f.len() as u64 * (bits as u64 / 32 + 1) * (used.len() as u64 + 1))?;
        let boxes: Vec<Iv> = (0..vals.len()).map(|i| if used.contains(&i) { vals[i].bounds(bits) } else { (Rat::zero(), Rat::zero()) }).collect();
        let mut acc = (Rat::zero(), Rat::zero());
        for (m, c) in f.terms() {
            let mut t = (c.clone(), c.clone());
            for (i, &e) in m.iter().enumerate() {
                for _ in 0..e {
                    t = iv_mul(&t, &boxes[i]);
                }
            }
            acc = iv_add(&acc, &t);
        }
        if !acc.0.is_neg() && !acc.0.is_zero() {
            return Ok(1);
        }
        if acc.1.is_neg() {
            return Ok(-1);
        }
        if -&tiny < acc.0 && acc.1 < tiny {
            return Ok(0);
        }
        if bits as u64 > 4 * big + 4096 {
            return unsupported("Internal error: a value could not be enclosed tightly enough.");
        }
        bits *= 2;
    }
}
/// The leading quantifiers of one kind (true for ForAll) with their variables, and the body,
/// when nothing quantified remains inside it.
pub(crate) fn leading_body(s: &Expr) -> Option<(bool, Vec<Expr>, Expr)> {
    let mut s = s.clone();
    let kind = s.head_name().filter(|h| matches!(*h, "ForAll" | "Exists"))?.to_string();
    let mut bound: Vec<Expr> = vec![];
    while s.head_name() == Some(&kind) {
        let a = s.args().to_vec();
        for x in a.first()?.args_of("List").map_or(vec![a[0].clone()], |v| v.to_vec()) {
            // an inner quantifier over the same name hides the outer one
            if bound.contains(&x) {
                return None;
            }
            bound.push(x);
        }
        s = match (a.len(), kind.as_str()) {
            (2, _) => a[1].clone(),
            (3, "ForAll") => Expr::call("Implies", vec![a[1].clone(), a[2].clone()]),
            (3, _) => crate::ex::and(vec![a[1].clone(), a[2].clone()]),
            _ => return None,
        };
    }
    (!has_quantifier(&s)).then_some((kind == "ForAll", bound, s))
}
pub(crate) fn has_quantifier(s: &Expr) -> bool {
    s.any(&mut |t| matches!(t.head_name(), Some("ForAll" | "Exists")))
}
fn check_inner(a: &Answer) -> Result<usize, Stop> {
    if a.status == Status::Refused {
        return Ok(0);
    }
    let c = &a.certificate;
    let mut n = 0;
    for (e, v) in &c.known {
        if !agrees_60(e, v) {
            return wrong(format!("{e} does not match its stated exact value."));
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
    let zero = RealAlg::int(0);
    // symbols without a value do not matter to the truth there: any value will do
    let full = |asg: &Env, s: &Expr| -> Vec<(Expr, RealAlg)> {
        let mut env: Vec<(Expr, RealAlg)> = s.variables().into_iter().filter(|v| lookup(asg, v).is_none() && !v.is_sym("GoldenRatio")).map(|v| (v, zero.clone())).collect();
        env.extend(c.known.iter().cloned());
        env.extend(closed.iter().cloned());
        env.extend(asg.iter().cloned());
        env
    };
    let statement = c.statement.as_ref().filter(|s| !has_quantifier(s));
    let body = |asg: &Env| -> Option<Expr> {
        statement.cloned().or_else(|| leading_body(c.statement.as_ref()?).filter(|(_, b, _)| asg.iter().all(|(n, _)| b.contains(n))).map(|t| t.2))
    };
    for (asg, truth) in &c.cells {
        if let Some(s) = statement {
            let got = truth_at(s, &full(asg, s))?;
            if got != *truth {
                return wrong(format!("The statement is {got} at {} but the cell says {truth}.", rules(asg)));
            }
            n += 1;
        }
        let got = truth_at(&a.result, &full(asg, &a.result))?;
        if got != *truth {
            return wrong(format!("The answer is {got} at {} but the statement is {truth} there.", rules(asg)));
        }
        n += 1;
    }
    for (e, asg, truth) in &c.facts {
        if truth_at(e, &full(asg, e))? != *truth {
            return wrong(format!("{e} is not {truth} at {}.", rules(asg)));
        }
        n += 1;
    }
    for (cs, k) in &c.root_counts {
        // Sturm's method is an independent count, but slow for long polynomials
        if cs.len() > 80 {
            continue;
        }
        spend((cs.len() as u64).pow(3) * 16)?;
        let sq = crate::univ::zpoly_signed(cs).squarefree_part()?;
        let got = crate::zpoly::sturm_count(&crate::zpoly::sturm(&sq), None, None);
        if got != *k {
            return wrong(format!("A polynomial has {got} real roots by Sturm's theorem, not {k}."));
        }
        n += 1;
    }
    for (cs, z) in &c.disks {
        spend((cs.len() * cs.len()) as u64 * 200)?;
        if !crate::complex::check_disks(cs, z) {
            return wrong("The disks around the complex roots do not account for every root.".into());
        }
        n += z.len();
    }
    for (l, r) in &c.identities {
        if !identity(l, r).map_err(Stop::Wrong)? {
            return wrong(format!("{l} == {r} does not hold."));
        }
        n += 1;
    }
    for (e, asg, v) in &c.values {
        match eval_num(e, &full(asg, e))? {
            Some(w) if &w == v => n += 1,
            _ => return wrong(format!("{e} does not take the stated value at {}.", rules(asg))),
        }
    }
    for (asg, want) in a.witness.iter().map(|w| (w, true)).chain(a.counterexample.iter().map(|w| (w, false))) {
        if let Some(s) = body(asg) {
            if truth_at(&s, &full(asg, &s))? != want {
                return wrong(format!("The statement is {} at the stated point {}.", !want, rules(asg)));
            }
            n += 1;
        }
    }
    Ok(n)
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
    // a sum of fractions is identically zero when its numerator is
    match crate::formula::zero_identity(&d) {
        Ok(b) => Ok(b),
        Err(r) => Err(r.reason),
    }
}
