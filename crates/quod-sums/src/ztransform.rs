//! Z-transforms, F(z) = sum over n >= 0 of f(n) z^(-n), and their inverses.
use crate::laplace::step_at;
use crate::num;
use crate::outcome::{Outcome, Status};
use crate::pieces::samples;
use crate::quasi::{factorial, quasi, Cx};
use crate::rf::{with_budget, Ctx, RF};
use crate::rsolve::CFinite;
use crate::util::{self, call, div, exp, mul, n as int, pow, powi, sub, sym};
use quod_expr::Expr;
use quod_num::Rat;

fn factors(e: &Expr) -> Vec<Expr> {
    e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec())
}
fn terms(e: &Expr) -> Vec<Expr> {
    let e = util::expand(e);
    e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec())
}
struct Image {
    /// F = sum of extra factor * rational function; the factor is E^(a/z) or 1
    parts: Vec<(Expr, RF)>,
    radii: Vec<Expr>,
}
/// (-z d/dz)^p of g * E^(a/z)
fn times_n(mut g: RF, a: Option<&RF>, p: i64) -> RF {
    let z = RF::var(0);
    for _ in 0..p {
        let mut h = z.mul(&g.derivative(0)).neg();
        if let Some(a) = a {
            h = h.add(&g.mul(a).div(&z).unwrap());
        }
        g = h;
    }
    g
}
fn image(ctx: &mut Ctx, x: &Expr, n: &Expr) -> Option<Image> {
    let z = RF::var(0);
    let fs = factors(x);
    if let Some(i) = fs.iter().position(|f| matches!(f.head_name(), Some("KroneckerDelta" | "DiscreteDelta" | "UnitStep" | "HeavisideTheta"))) {
        let f = &fs[i];
        let k = match f.args() {
            [u] => step_at(u, n)?,
            [a, b] if a == n => b.clone(),
            [a, b] if b == n => a.clone(),
            _ => return None,
        };
        let k = k.as_i64().filter(|k| k.abs() <= 200)?;
        let mut g = fs.clone();
        g.remove(i);
        let g = util::product(g);
        if matches!(f.head_name(), Some("KroneckerDelta" | "DiscreteDelta")) {
            if k < 0 {
                return Some(Image { parts: vec![], radii: vec![] });
            }
            let v = ctx.read(&util::subst(&g, n, &int(k)), &[])?;
            return Some(Image { parts: vec![(int(1), v.mul(&z.powi(-k)?))], radii: vec![] });
        }
        if f.head_name() == Some("HeavisideTheta") && k >= 0 {
            return None; // its value at 0 is not defined
        }
        if k <= 0 {
            return image(ctx, &g, n);
        }
        // z^-k Z[g(n + k)]
        let zk = z.powi(-k)?;
        let mut out = Image { parts: vec![], radii: vec![] };
        for y in terms(&util::subst(&g, n, &util::add(n, &int(k)))) {
            let i = image(ctx, &y, n)?;
            out.parts.extend(i.parts.into_iter().map(|(e, r)| (e, r.mul(&zk))));
            out.radii.extend(i.radii);
        }
        return Some(out);
    }
    // named sequences with known generating functions
    if let Some(i) = fs.iter().position(|f| matches!(f.head_name(), Some("Fibonacci" | "LucasL" | "HarmonicNumber")) && f.args().len() == 1) {
        let mut g = fs.clone();
        let h = g.remove(i);
        // powers lam^n rescale z
        let (pw, g): (Vec<Expr>, Vec<Expr>) = g.into_iter().partition(|f| f.contains(n));
        let (mut lam, mut c0) = (RF::from(1), RF::from(1));
        for f in pw {
            let [b, e] = f.args_of("Power")? else { return None };
            let e = util::expand(e);
            let k = util::subst(&e, n, &int(0));
            let a = util::tidy(&div(&util::expand(&sub(&e, &k)), n)).as_i64()?;
            if b.contains(n) {
                return None;
            }
            let b = ctx.read(b, &[])?;
            lam = lam.mul(&b.powi(a)?);
            c0 = c0.mul(&b.powi(k.as_i64()?)?);
        }
        let zl = z.div(&lam)?;
        let c = ctx.read(&util::product(g), &[n])?.mul(&c0);
        let k = step_at(&util::neg(&h.args()[0]), &util::neg(n))?.as_i64().filter(|k| k.abs() <= 200)?;
        if c.has_var(ctx.index(n)) {
            return None;
        }
        if h.head_name() == Some("HarmonicNumber") {
            if k != 0 {
                return None;
            }
            let l = call("Log", &[&ctx.expr(&zl.div(&zl.sub(&RF::from(1)))?)]);
            return Some(Image { parts: vec![(l, c.mul(&zl).div(&zl.sub(&RF::from(1)))?)], radii: vec![util::tidy(&call("Abs", &[&ctx.expr(&lam)]))] });
        }
        // f(k), f(k + 1) start the recurrence f(n+2) = f(n+1) + f(n)
        let (mut a, mut b): (RF, RF) = if h.head_name() == Some("Fibonacci") { (0.into(), 1.into()) } else { (2.into(), 1.into()) };
        for _ in 0..k.abs() {
            (a, b) = if k > 0 { (b.clone(), a.add(&b)) } else { (b.sub(&a), a) };
        }
        let den = zl.mul(&zl).sub(&zl).sub(&RF::from(1));
        let num = zl.mul(&a.mul(&zl).add(&b).sub(&a));
        return Some(Image { parts: vec![(int(1), num.div(&den)?.mul(&c))], radii: vec![util::tidy(&mul(&call("Abs", &[&ctx.expr(&lam)]), &util::add(&Expr::frac(1, 2), &mul(&Expr::frac(1, 2), &util::sqrt(&int(5))))))] });
    }
    // powers lam^n, one 1/n!, the rest a quasi-polynomial
    let (mut lam, mut fact, mut rest) = (RF::from(1), false, vec![]);
    let mut c0 = RF::from(1);
    for f in &fs {
        if let Some([b, e]) = f.args_of("Power") {
            if !b.contains(n) && !b.is_sym("E") {
                let e = util::expand(e);
                let k = util::subst(&e, n, &int(0));
                let a = util::tidy(&div(&util::expand(&sub(&e, &k)), n));
                if let Some(a) = a.as_i64() {
                    let b = ctx.read(b, &[])?;
                    lam = lam.mul(&b.powi(a)?);
                    c0 = c0.mul(&match k.as_i64() {
                        Some(k) => b.powi(k)?,
                        None => ctx.read(&pow(&ctx.expr(&b), &k), &[])?,
                    });
                    continue;
                }
            }
            if e.is_int(-1) && b.args_of("Factorial").is_some_and(|v| v[0] == *n) && !fact {
                fact = true;
                continue;
            }
        }
        rest.push(f.clone());
    }
    let mut out = Image { parts: vec![], radii: vec![] };
    let mut q = quasi(ctx, &util::product(rest), n)?;
    while let Some(y) = q.pop() {
        let p = factorial(&y.p)?;
        let c = Cx::real(c0.clone()).mul(&y.c);
        let mut l = lam.clone();
        if !y.l.re.is_zero() {
            l = l.mul(&ctx.read(&exp(&ctx.expr(&y.l.re)), &[])?);
        }
        if fact {
            if !y.l.im.is_zero() || !c.im.is_zero() {
                return None;
            }
            let e = exp(&div(&ctx.expr(&l), &ctx.vars[0]));
            out.parts.push((e, times_n(c.re, Some(&l), p)));
            continue;
        }
        if y.l.im.is_zero() {
            if !c.im.is_zero() {
                return None;
            }
            // lam^n -> z/(z - lam)
            out.parts.push((int(1), times_n(c.re.mul(&z).div(&z.sub(&l))?, None, p)));
        } else {
            let conj = Cx { re: y.l.re.clone(), im: y.l.im.neg() };
            let i = q.iter().position(|x| x.p == y.p && x.l == conj)?;
            let d = Cx::real(c0.clone()).mul(&q.remove(i).c);
            let (cc, cs) = (c.add(&d), Cx::i().mul(&c.sub(&d)));
            if !cc.im.is_zero() || !cs.im.is_zero() {
                return None;
            }
            let b = ctx.expr(&y.l.im);
            let (co, si) = (ctx.read(&call("Cos", &[&b]), &[])?, ctx.read(&call("Sin", &[&b]), &[])?);
            let lc = l.mul(&co);
            let den = z.mul(&z).sub(&z.mul(&lc).mul(&RF::from(2))).add(&l.mul(&l));
            let num = cc.re.mul(&z.sub(&lc)).add(&cs.re.mul(&l).mul(&si)).mul(&z);
            out.parts.push((int(1), times_n(num.div(&den)?, None, p)));
        }
        out.radii.push(util::tidy(&call("Abs", &[&ctx.expr(&l)])));
    }
    Some(out)
}
fn outside(radii: &[Expr], z: &Expr) -> Expr {
    let mut v: Vec<Expr> = vec![];
    for r in radii {
        let r = match r.args_of("Abs") {
            Some([x]) if x.as_rat().is_some() => Expr::rat(x.as_rat().unwrap().abs()),
            Some([x]) if x.variables().is_empty() && num::eval(x, &[]).is_some_and(|c| c.0 > 0.0 && c.1 == 0.0) => x.clone(),
            _ => r.clone(),
        };
        if !v.contains(&r) {
            v.push(r);
        }
    }
    let val: Option<Vec<f64>> = v.iter().map(|r| num::eval(r, &[]).map(|c| c.0)).collect();
    let b = match val {
        _ if v.is_empty() => int(0),
        Some(x) => v[(0..v.len()).max_by(|a, b| x[*a].total_cmp(&x[*b])).unwrap()].clone(),
        None if v.len() == 1 => v[0].clone(),
        None => Expr::call("Max", v),
    };
    call("Greater", &[&call("Abs", &[z]), &b])
}
/// Coefficients of z^0, z^-1, ... of a rational function that is finite at infinity.
fn coefficients(r: &RF, count: usize) -> Option<Vec<RF>> {
    let d = r.d.degree(0) as usize;
    let mut n: Vec<RF> = r.n.coeffs(0).into_iter().map(RF::from).collect();
    let dc: Vec<RF> = r.d.coeffs(0).into_iter().map(RF::from).collect();
    if n.len() > d + 1 {
        return None;
    }
    n.resize(d + 1, RF::from(0));
    let inv = dc[d].inv()?;
    let mut out: Vec<RF> = vec![];
    for k in 0..count {
        let mut v = if k <= d { n[d - k].clone() } else { RF::from(0) };
        for j in 1..=k.min(d) {
            v = v.sub(&dc[d - j].mul(&out[k - j]));
        }
        out.push(v.mul(&inv));
    }
    Some(out)
}
/// sum of f(n) for n from 0 to infinity as the transform at z = 1, with the radii that
/// must be below 1.
pub(crate) fn value_at_one(f: &Expr, n: &Expr) -> Option<(Expr, Vec<Expr>)> {
    let z = sym("z$");
    let mut ctx = Ctx::new(&[&z]);
    let (mut v, mut radii) = (RF::from(0), vec![]);
    for x in terms(&util::tidy(f)) {
        let i = image(&mut ctx, &x, n)?;
        for (e, r) in i.parts {
            if !e.is_int(1) {
                return None;
            }
            v = v.add(&r);
        }
        radii.extend(i.radii);
    }
    Some((ctx.expr(&v.at(0, &Rat::one())?), radii))
}
/// ZTransform[f, n, z].
pub fn ztransform(f: &Expr, n: &Expr, z: &Expr) -> Outcome {
    let read = format!("Z-transform of {f}: the sum of ({f}) {z}^(-{n}) for {n} from 0 to Infinity");
    if n.as_sym().is_none() || z.as_sym().is_none() || f.contains(z) || n == z {
        return Outcome::refused("the two variables must be different symbols, and the sequence may not contain the new one").read(read);
    }
    let r = with_budget(20_000_000, || {
        let mut ctx = Ctx::new(&[z]);
        let mut parts: Vec<(Expr, RF)> = vec![];
        let mut radii = vec![];
        for x in terms(&util::tidy(f)) {
            let i = image(&mut ctx, &x, n)?;
            for (e, r) in i.parts {
                match parts.iter_mut().find(|p| p.0 == e) {
                    Some(p) => p.1 = p.1.add(&r),
                    None => parts.push((e, r)),
                }
            }
            radii.extend(i.radii);
        }
        // compare the first terms with the sequence
        let tidy = |r: &RF| ctx.expr(r);
        let mut checked = false;
        if parts.iter().all(|p| p.0.is_int(1)) {
            let whole = parts.first().map_or(RF::from(0), |p| p.1.clone());
            let c = coefficients(&whole, 8)?;
            let env = samples(f, &[n]);
            for (k, c) in c.iter().enumerate() {
                let want = util::subst(f, n, &int(k as i64));
                let (a, b) = (num::eval(&tidy(c), &env)?, num::eval(&want, &env));
                match b {
                    Some(b) if num::close(a, b, 1e-9) => checked = true,
                    Some(_) => return None,
                    None => {}
                }
            }
        }
        let v = util::sum(parts.iter().map(|(e, r)| mul(&ctx.expr(r), e)).collect());
        Some((v, outside(&radii, z), checked))
    });
    match r {
        None => Outcome::refused("this transform needs more work than the budget allows"),
        Some(Some((v, c, checked))) => {
            let o = Outcome::exact(v, "linearity and the rules for powers, shifts and multiplication by n were applied exactly").when([c]);
            if checked { o.note("cross-check: expanding the result in 1/z gives back the first eight terms") } else { o }
        }
        Some(None) => {
            // the defining sum, with 1/z as a plain parameter
            let u = sym("u$");
            let mut o = crate::sums::sum(&mul(f, &pow(&u, n)), n, &int(0), &sym("Infinity"));
            let back = |e: &Expr| util::subst(e, &u, &powi(z, -1));
            o.value = o.value.map(|v| back(&v));
            o.conditions = o.conditions.iter().map(back).collect();
            o.notes.retain(|n| !n.contains("u$"));
            if o.conditions.iter().any(|c| c.args_of("Equal").is_some()) {
                o = Outcome::refused("the terms grow faster than any power of z can shrink them, so the sum diverges for every z");
            } else if o.status != Status::Exact {
                o = Outcome::refused("no closed form was found for the defining sum");
            }
            o
        }
    }
    .read(read)
}
/// InverseZTransform[F, z, n] for a rational F, or E^(a/z).
pub fn inverse_ztransform(f: &Expr, z: &Expr, n: &Expr) -> Outcome {
    let read = format!("the sequence of {n} >= 0 whose Z-transform is {f}");
    if n.as_sym().is_none() || z.as_sym().is_none() || f.contains(n) || n == z {
        return Outcome::refused("the two variables must be different symbols, and the function may not contain the new one").read(read);
    }
    let r = with_budget(20_000_000, || inverse(&util::tidy(f), z, n));
    match r {
        None => Outcome::refused("this transform needs more work than the budget allows"),
        Some(Err(e)) => Outcome::refused(e),
        Some(Ok(o)) => o,
    }
    .read(read)
}
fn inverse(f: &Expr, z: &Expr, n: &Expr) -> Result<Outcome, String> {
    let mut ctx = Ctx::new(&[z]);
    let Some(r) = ctx.read(f, &[z]) else {
        // c E^(a/z) z^-m: a^(n-m)/(n-m)!
        let (mut a, mut m, mut c) = (int(0), 0, vec![]);
        for g in factors(f) {
            let (b, e) = g.base_exp();
            let v = util::tidy(&util::expand(&mul(&e, z)));
            if b.is_sym("E") && !v.contains(z) {
                a = util::add(&a, &v);
            } else if b == *z && e.as_i64().is_some_and(|k| (-200..=0).contains(&k)) {
                m -= e.as_i64().unwrap();
            } else if !g.contains(z) {
                c.push(g);
            } else {
                return Err(format!("no rule inverts {f}"));
            }
        }
        let k = sub(n, &int(m));
        c.push(pow(&a, &k));
        c.push(powi(&call("Factorial", &[&k]), -1));
        if m > 0 {
            c.push(call("UnitStep", &[&k]));
        }
        return Ok(Outcome::exact(util::product(c), "the exponential series in 1/z was read off term by term"));
    };
    let d = r.d.degree(0) as usize;
    if r.n.degree(0) as usize > d {
        return Err("this function grows at infinity, so it is not the transform of a sequence that starts at 0".into());
    }
    // zero roots of the denominator only change finitely many terms
    let dc: Vec<RF> = r.d.coeffs(0).into_iter().map(RF::from).collect();
    let m = dc.iter().take_while(|c| c.is_zero()).count();
    let p = &dc[m..];
    let deg = p.len() - 1;
    // for n > m - 1 + ... the recurrence of p holds; start where it surely does
    let c = coefficients(&r, 2 * d + 8).unwrap();
    let start = m + 1;
    let nv = ctx.vars.len();
    // step the recurrence backwards from the values at start, start+1, ... to 0
    let mut seq: Vec<RF> = c[start..start + deg].to_vec();
    if deg > 0 {
        let inv = p[0].inv().unwrap();
        for _ in 0..start {
            let v = (1..=deg).fold(RF::from(0), |s, j| s.sub(&p[j].mul(&seq[j - 1]))).mul(&inv);
            seq.insert(0, v);
        }
    }
    let (mut out, model) = if deg == 0 {
        (vec![], None)
    } else {
        let g = CFinite::new(p, &seq[..deg], nv).ok_or("the denominator is too large")?;
        (vec![g.expr(&ctx, n)], Some(g))
    };
    // corrections at the first few places, and a check of the rest
    for (k, v) in c.iter().enumerate() {
        let diff = v.sub(&model.as_ref().map_or(RF::from(0), |g| g.at(k)));
        if diff.is_zero() {
            continue;
        }
        if k >= start {
            return Err("internal check failed: the closed form does not match the expansion".into());
        }
        out.push(mul(&ctx.expr(&diff), &call("KroneckerDelta", &[n, &int(k as i64)])));
    }
    let v = util::sum(out);
    Ok(Outcome::exact(v, "the expansion in 1/z satisfies the recurrence given by the denominator, which was solved exactly")
        .when([call("GreaterEqual", &[n, &int(0)])])
        .note(format!("cross-check: the first {} terms of the expansion agree exactly", c.len())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;
    #[test]
    fn show() {
        let (n, z) = (sym("n"), sym("z"));
        let out = |x: &str, o: Outcome| println!("{x}\n    {} {:?} | {} | {:?} {:?}", o.value.map_or("-".into(), |v| v.to_string()), o.status, o.reason, o.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>(), o.notes);
        for x in ["1", "n", "n^2 2^n", "a^n", "Cos[b n]", "a^n Sin[b n]", "1/n!", "a^n/n!", "n a^n/n!", "KroneckerDelta[n,3]", "UnitStep[n-2]", "n UnitStep[n-1]", "(-1)^n", "Binomial[2n,n]", "1/(n+1)", "2^(n+1)", "Exp[-n]", "Sin[Pi n/2]", "n!", "Binomial[n,2]"] {
            out(x, ztransform(&parse(x).unwrap(), &n, &z));
        }
        for x in ["z/(z-1)", "z/(z-1)^2", "z/(z^2-z-1)", "1/z^3", "z^2/(z^2+1)", "1/(z(z-2))", "(z+1)/(z-a)", "E^(1/z)", "z/((z-1/2)(z-1/3))", "z^2/(z-1)", "Exp[a/z]/z^2", "z/(z^2-2z+4)", "1", "Log[z]"] {
            out(x, inverse_ztransform(&parse(x).unwrap(), &z, &n));
        }
    }
}
