//! Finite and infinite sums, with the reason each answer can be trusted.
use crate::apart::{apart, tail, zeta, Piece};
use crate::asym::{convergence, power_series, Kind};
use crate::facts;
use crate::hyper::{growth, gosper, slopes, Fac, Growth, Term, K};
use crate::num::{self, C};
use crate::outcome::{Outcome, Status};
use crate::prove::{absorb, combine, pieces, prove_sum, SumProof};
use crate::rf::{con, with_budget, Ctx, RF};
use crate::util::{self, add, call, div, mul, n as int, neg, pow, powi, sqrt, sub, sym};
use quod_expr::Expr;
use quod_num::{Ball, Int, Rat};
use quod_poly::Poly;

fn context(k: &Expr) -> Ctx {
    Ctx::new(&[&sym("$n"), k])
}
/// F with F(k+1) - F(k) = f(k), by Gosper's algorithm on each group of similar terms.
/// `None` means no such F of hypergeometric type exists, or the term is outside the method.
pub fn indefinite(f: &Expr, k: &Expr) -> Option<Expr> {
    let mut ctx = context(k);
    let ts = pieces(&mut ctx, &util::tidy(f)).ok()?;
    let nv = ctx.vars.len();
    let mut out = vec![];
    for (t, s) in combine(ts.into_iter().filter(|t| !t.is_zero()).collect()) {
        let t = t.times(&s);
        if t.is_zero() {
            continue;
        }
        let y: RF = gosper(&t.ratio(K)?, K, nv)?;
        out.push(simplest(&ctx, &t.times(&y)));
    }
    Some(util::sum(out))
}
/// Shift a Gamma factor by one when that swallows a denominator: k k!/k reads k!.
fn simplest(ctx: &Ctx, t: &Term) -> Expr {
    absorb(&t.reduced()).expr(ctx)
}
/// Collect similar terms of a closed form in n.
pub fn combine_terms(e: &Expr, n: &Expr) -> Expr {
    let mut ctx = Ctx::new(&[n, &sym("$k")]);
    let Ok(ts) = pieces(&mut ctx, e) else { return e.clone() };
    let ts = ts.into_iter().filter(|t| !t.is_zero()).map(|t| t.reduced()).collect();
    let v = util::sum(combine(ts).into_iter().filter(|g| !g.1.is_zero()).map(|(t, s)| t.times(&s).reduced().expr(&ctx)).collect());
    if v.leaves() < e.leaves() { v } else { e.clone() }
}
/// Indefinite sum of a rational function using harmonic numbers; the closed form is
/// F(k) with F(k+1) - F(k) = f(k), proved by partial fractions. `hi` is the upper limit, if
/// there is one, which decides the direction for poles on either side of the range.
fn harmonic(f: &Expr, k: &Expr, hi: Option<&Expr>) -> Option<Expr> {
    let mut ctx = context(k);
    let hi = hi.and_then(|h| ctx.read(h, &[k]));
    let r = ctx.read(&util::tidy(f), &[k])?;
    let (quo, ps) = apart(&r, K)?;
    let p = quo.iter().enumerate().fold(RF::from(0), |s, (i, c)| s.add(&c.mul(&Poly::var_pow(K, i as u32).into())));
    let mut out = vec![];
    let nv = ctx.vars.len();
    // the part Gosper can do
    let mut rat = RF::from(0);
    if !p.is_zero() {
        rat = rat.add(&p.mul(&gosper(&Term::rational(&p).ratio(K)?, K, nv)?));
    }
    // classes c/(k + a)^m with a modulo whole numbers
    let mut cls: Vec<(u32, RF, RF)> = vec![];
    for p in &ps {
        let (a, c) = p.linear(K)?;
        match cls.iter_mut().find(|x| x.0 == p.power && a.sub(&x.1).constant().is_some_and(|d| d.is_int())) {
            Some(x) => {
                // F for 1/(k+a)^m is F for 1/(k+b)^m plus the terms in between
                let d = a.sub(&x.1).constant()?.to_i64().filter(|d| d.abs() < 500)?;
                for i in d.min(0)..d.max(0) {
                    let t = RF::var(K).add(&x.1).add(&i.into()).powi(-(p.power as i64))?.mul(&c);
                    rat = if d > 0 { rat.add(&t) } else { rat.sub(&t) };
                }
                x.2 = x.2.add(&c);
            }
            None => cls.push((p.power, a, c)),
        }
    }
    for (m, a, c) in cls.iter().filter(|x| !x.2.is_zero()) {
        // Poles above the range: 1/(k + a)^m = (-1)^m/(-a - k)^m counts down instead.
        let past = hi.as_ref().and_then(|h| a.neg().sub(h).constant()).filter(|p| *p > Rat::zero());
        let arg = |s: i64| match past {
            Some(_) => ctx.expr(&a.neg().sub(&RF::var(K)).add(&(s + 1).into())),
            None => ctx.expr(&RF::var(K).add(a).add(&s.into())),
        };
        let sign = if past.is_some() && m % 2 == 0 { -1 } else { 1 };
        let whole = past.as_ref().map_or(a.constant(), |p| Some(p.clone())).is_some_and(|a| a.is_int());
        out.push(util::product(vec![int(sign), ctx.expr(c), if whole {
            if *m == 1 { call("HarmonicNumber", &[&arg(-1)]) } else { call("HarmonicNumber", &[&arg(-1), &int(*m as i64)]) }
        } else {
            let k = Rat::from(Int::factorial(*m as u64 - 1)).recip() * Rat::from(if m % 2 == 1 { 1 } else { -1 });
            mul(&Expr::rat(k), &call("PolyGamma", &[&int(*m as i64 - 1), &arg(0)]))
        }]));
    }
    out.push(ctx.expr(&rat));
    Some(util::sum(out))
}
fn describe(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> String {
    format!("the sum of {f} for {k} from {lo} to {hi}")
}
/// The sum of f for k from lo to hi. Chooses between direct addition, telescoping,
/// creative telescoping and the infinite-series methods.
pub fn sum(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Outcome {
    let read = describe(f, k, lo, hi);
    if k.as_sym().is_none() {
        return Outcome::refused(format!("{k} is not a variable")).read(read);
    }
    if f.any(&mut |x| matches!(x.node(), quod_expr::Node::Real(_) | quod_expr::Node::Dec(..))) {
        return Outcome::refused("the term contains rounded decimals; write them as fractions to get an exact answer").read(read);
    }
    if lo.contains(k) || hi.contains(k) {
        return Outcome::refused("a limit may not contain the summation variable").read(read);
    }
    let (f, lo, hi) = (util::tidy(f), util::tidy(lo), util::tidy(hi));
    if hi.is_sym("Infinity") && lo.is_sym("Infinity") || hi == neg(&sym("Infinity")) {
        return Outcome::refused("the range of the sum is empty or undefined at infinity").read(read);
    }
    let go = |f: &Expr| {
        let o = if hi.is_sym("Infinity") || lo == neg(&sym("Infinity")) { infinite(f, k, &lo, &hi) } else { finite(f, k, &lo, &hi) };
        located(o, f, k, &lo, &hi)
    };
    let mut o = go(&f);
    let vague = |o: &Outcome| o.status != Status::Exact || o.value.as_ref().is_some_and(|v| v.any(&mut |x| matches!(x.head_name(), Some("DifferenceRoot" | "HypergeometricPFQ"))));
    if vague(&o) {
        if let Some(p) = split(&f, k, &go).filter(|p| !vague(p)) {
            o = p;
        }
    }
    o.read(read)
}
/// Sum the parts of f one by one, with factors free of k in front.
fn split(f: &Expr, k: &Expr, go: &dyn Fn(&Expr) -> Outcome) -> Option<Outcome> {
    let g = crate::parts::linear_trig(f, k).unwrap_or_else(|| util::expand(f));
    let ts = g.args_of("Plus").map_or(vec![g.clone()], |v| v.to_vec());
    let (mut out, mut conds, mut notes): (Vec<Expr>, Vec<Expr>, Vec<String>) = (vec![], vec![], vec![]);
    let mut whys: Vec<String> = vec![];
    if ts.len() > 12 {
        return None;
    }
    for t in &ts {
        let (w, c): (Vec<Expr>, Vec<Expr>) = t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec()).into_iter().partition(|x| x.contains(k));
        let w = util::product(w);
        if w == *f {
            return None;
        }
        let o = go(&w);
        let v = o.value.filter(|v| o.status == Status::Exact && !["Infinity", "Indeterminate"].iter().any(|s| v.contains(&sym(s))))?;
        out.push(util::product(c.into_iter().chain([v]).collect()));
        o.conditions.into_iter().for_each(|c| if !conds.contains(&c) { conds.push(c) });
        notes.extend(o.notes);
        if !whys.contains(&o.reason) {
            whys.push(o.reason);
        }
    }
    let why = if ts.len() > 1 { format!("the {} parts were summed separately: {}", ts.len(), whys.join("; ")) } else { whys.join("; ") };
    let mut o = Outcome::exact(util::sum(out), why).when(conds);
    notes.dedup();
    o.notes = notes;
    Some(o)
}
/// Add what the terms and the denominators of the answer need, or refuse if a term is infinite.
fn located(mut o: Outcome, f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Outcome {
    let Some(v) = o.value.clone().filter(|_| o.status == Status::Exact) else { return o };
    match facts::terms_exist(f, k, lo, hi, &o.conditions) {
        Err(e) => return Outcome::refused(e),
        Ok(c) => o.conditions.extend(c),
    }
    // a sum written out term by term is undefined only where a term is
    if lo.as_i64().is_none() || hi.as_i64().is_none() {
        let c = facts::missing(&v, &o.conditions, &[k]);
        o.conditions.extend(c);
        let c = facts::factorials(&v, &o.conditions);
        o.conditions.extend(c);
    }
    o.conditions = facts::simplest(o.conditions);
    o
}
/// Notes that let a reader re-check a telescoping proof by hand.
fn proof_notes(p: &SumProof, o: Outcome) -> Outcome {
    let s: Vec<String> = p.recurrence.iter().enumerate().filter(|x| !x.1.is_int(0)).map(|(i, a)| format!("({a}) S[{}]", add(&p.n, &int(i as i64)))).collect();
    let mut o = o
        .note(format!("recurrence: {} == {} for {} >= {}", s.join(" + "), p.boundary, p.n, p.from))
        .note(format!("certificate: R = {}, with G = R F and sum_j a_j F[{} + j, {}] == G[{2} + 1] - G[{2}]", p.certificate, p.n, p.k));
    for (n, v) in &p.before {
        o = o.note(format!("at {} = {n} the sum is {v}", p.n));
    }
    o
}
fn finite(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Outcome {
    if let (Some(a), Some(b)) = (lo.as_i64(), hi.as_i64()) {
        if b < a {
            return Outcome::exact(int(0), "the range is empty");
        }
        // a short formula is better than a long list of sines
        if b.saturating_sub(a) >= 8 {
            if let Some(o) = waves(f, k, lo, hi) {
                return o;
            }
        }
        if b.saturating_sub(a) <= 2000 {
            if facts::has_cases(f) {
                let v: Option<Vec<Expr>> = (a..=b).map(|i| facts::evaluate(&util::subst(f, k, &int(i)))).collect();
                let v = v.map(util::sum).filter(|v| !singular(v) && !facts::has_choices(v));
                return v.map_or(Outcome::refused("a condition or a whole-number function in the terms could not be decided"), |v| Outcome::exact(v, format!("all {} terms were worked out and added exactly", b - a + 1)));
            }
            if let Some(e) = direct(f, k, a, b) {
                return Outcome::exact(e, format!("all {} terms were added exactly", b - a + 1));
            }
            let mut ctx = context(k);
            if let Ok(t) = Term::read(&mut ctx, f) {
                if let Some(i) = with_budget(20_000_000, || (a..=b).find(|i| t.eval(0, *i).is_none())).flatten() {
                    return Outcome::refused(format!("the term at {k} = {i} is infinite or undefined"));
                }
            }
        }
        if let Some(o) = difference(f, k, lo, hi) {
            return o;
        }
        return Outcome::refused("these terms could not be added exactly");
    }
    if let Some(o) = waves(f, k, lo, hi).or_else(|| logarithms(f, k, lo, hi)) {
        return o;
    }
    let vars = hi.variables();
    let Some(n) = vars.iter().find(|v| *v != k).or(lo.variables().iter().find(|v| *v != k)).cloned() else {
        return Outcome::refused("the limits must be whole numbers or contain a variable");
    };
    let range = |from: i64| [call("Element", &[&n, &sym("Integers")]), call("GreaterEqual", &[&n, &int(from)])];
    let proof = prove_sum(f, k, lo, hi, &n);
    if let Ok(p) = &proof {
        if let Some(c) = &p.closed {
            let c = combine_terms(c, &n);
            return proof_notes(p, Outcome::exact(c, "proved by telescoping: a rational-function identity, the end terms and the starting values were all re-checked exactly")).when(range(p.first));
        }
    }
    if let Some(o) = difference(f, k, lo, hi) {
        return o;
    }
    match proof {
        Ok(p) => {
            // the recurrence may be proved only from a later n on; check the first ones directly
            let d = p.recurrence.len() - 1;
            let holds = |m: i64| {
                let at = |e: &Expr| util::subst(e, &n, &int(m));
                let v: Option<Vec<Expr>> = p.recurrence.iter().enumerate().map(|(i, c)| Some(mul(&at(c), p.initial.get((m - p.first) as usize + i)?))).collect();
                v.is_some_and(|v| Ctx::new(&[]).read(&sub(&util::sum(v), &at(&p.boundary)), &[]).is_some_and(|r| r.is_zero()))
            };
            if !(p.first..p.from).all(holds) {
                return proof_notes(&p, Outcome::refused("a recurrence was proved, but it does not reach back to the first values, so no single formula is given"));
            }
            // where the leading coefficient vanishes, the next value has to be given
            let free = (p.first..p.first + p.initial.len() as i64 - d as i64).filter(|m| util::subst(&p.recurrence[d], &n, &int(*m)).is_int(0)).max();
            let given = free.map_or(0, |m| (m + 1 - p.first) as usize) + d.max(1);
            let a = sym("a");
            let at = |i: i64| Expr::apply(a.clone(), vec![add(&n, &int(i))]);
            let lhs = util::sum(p.recurrence.iter().enumerate().map(|(i, c)| mul(c, &at(i as i64))).collect());
            let mut eqs = vec![util::eq(&lhs, &p.boundary)];
            eqs.extend(p.initial.iter().take(given).enumerate().map(|(i, v)| util::eq(&Expr::apply(a.clone(), vec![int(p.first + i as i64)]), v)));
            let sys = Expr::list(eqs);
            {
                let o = crate::rsolve::rsolve(&sys, &a, &n);
                if let (Status::Exact, Some(v)) = (o.status, &o.value) {
                    if !v.any(&mut |x| matches!(x.head_name(), Some("Sum" | "Product"))) {
                        return proof_notes(&p, Outcome::exact(v.clone(), "the recurrence was proved by creative telescoping, then solved exactly with matching starting values")).when(range(p.first));
                    }
                }
            }
            let v = Expr::apply(Expr::call("DifferenceRoot", vec![Expr::call("Function", vec![Expr::list(vec![a, n.clone()]), sys])]), vec![n.clone()]);
            proof_notes(&p, Outcome::exact(v, "no closed form of hypergeometric type with rational data was found, so the sum is given by a proved recurrence and starting values")).when(range(p.first))
        }
        Err(e) => Outcome::refused(format!("no closed form was found: {e}")),
    }
}
/// Conditions under which lo, lo + 1, ... ends exactly at hi: a whole number of steps, not
/// negative (an empty sum is hi = lo - 1). `None` if the limits never fit.
fn steps_fit(lo: &Expr, hi: &Expr) -> Option<Vec<Expr>> {
    let gap = util::expand(&sub(hi, lo));
    if let Some(g) = gap.as_rat() {
        return (g.is_int() && g >= Rat::from(-1)).then(Vec::new);
    }
    // whole constants do not matter for being whole
    let c = gap.args_of("Plus").and_then(|v| v[0].as_rat()).unwrap_or(Rat::zero());
    let free = if c.is_int() { sub(&gap, &Expr::rat(c)) } else { gap };
    let free = if util::coeff(&free).0.is_neg() { neg(&free) } else { free };
    let mut v = vec![call("Element", &[&free, &sym("Integers")])];
    v.push(if lo.as_i64().is_none() && hi.as_i64().is_some() { call("LessEqual", &[lo, &add(hi, &int(1))]) } else { call("GreaterEqual", &[hi, &sub(lo, &int(1))]) });
    Some(v)
}
/// Sum of c Cos[b k + d] or c Sin[b k + d]: twice the sine of b/2 times a term telescopes.
fn waves(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Option<Outcome> {
    let mut out = vec![];
    let mut conds: Vec<Expr> = vec![];
    for t in f.args_of("Plus").map_or(vec![f.clone()], |v| v.to_vec()) {
        let (w, c): (Vec<Expr>, Vec<Expr>) = t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec()).into_iter().partition(|x| x.contains(k));
        let [w] = &w[..] else { return None };
        let (h @ ("Sin" | "Cos"), [x]) = (w.head_name()?, w.args()) else { return None };
        let d = util::subst(x, k, &int(0));
        let b = div(&util::expand(&sub(x, &d)), k);
        if b.contains(k) || b.is_int(0) {
            return None;
        }
        let half = |e: &Expr| util::expand(&mul(&Expr::frac(1, 2), e));
        let s = call("Sin", &[&half(&b)]);
        if s.is_int(0) {
            return None;
        }
        let count = add(&sub(hi, lo), &int(1));
        let mid = add(&half(&mul(&b, &add(lo, hi))), &d);
        out.push(util::product(c.into_iter().chain([call("Sin", &[&half(&mul(&b, &count))]), call(h, &[&mid]), powi(&s, -1)]).collect()));
        let ne = call("Unequal", &[&s, &int(0)]);
        if !b.variables().is_empty() && !conds.contains(&ne) {
            conds.push(ne);
        }
    }
    let mut o = Outcome::exact(util::sum(out), "multiplying each term by 2 Sin[b/2] turns it into a difference of neighbouring sines or cosines, so the sum telescopes");
    conds.extend(steps_fit(lo, hi)?);
    o.conditions = conds;
    Some(o)
}
/// Sum of c Log[r(k)] with a rational r > 0: the logarithm of a product.
fn logarithms(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Option<Outcome> {
    let (w, c): (Vec<Expr>, Vec<Expr>) = f.args_of("Times").map_or(vec![f.clone()], |v| v.to_vec()).into_iter().partition(|x| x.contains(k));
    let [w] = &w[..] else { return None };
    let [x] = w.args_of("Log")? else { return None };
    let l = lo.as_i64()?;
    let n = hi.as_sym().map(|_| hi.clone())?;
    let mut ctx = Ctx::new(&[&n]);
    let r = ctx.read(&util::subst(x, k, &n), &[&n])?;
    if r.nvars() > 1 {
        return None;
    }
    // positive for whole k >= lo: no sign change after lo, and positive there
    let roots: Vec<f64> = [&r.n, &r.d].iter().filter(|p| p.has_var(0)).flat_map(|p| num::roots(&p.coeffs(0).iter().map(|c| c.as_constant().unwrap().to_f64()).collect::<Vec<_>>())).filter(|z| z.1.abs() < 1e-9).map(|z| z.0).collect();
    if roots.iter().any(|z| *z > l as f64 - 1e-9) || !(crate::rf::horner(&r.n, &l.into()) / crate::rf::horner(&r.d, &l.into()) > Rat::zero()) {
        return None;
    }
    // P(n + 1)/P(n) = r(n + 1), P(l) = r(l)
    let ratio = Fac::from_rf(&r).shift(0, 1);
    let start = Term::one().times(&r.at(0, &l.into())?).eval(0, 0)?;
    let p = util::tidy(&combine_terms(&crate::closed::from_ratio(&ctx, &ratio, l, &start)?, &n));
    Some(Outcome::exact(util::product(c.into_iter().chain([call("Log", &[&p])]).collect()), "a sum of logarithms is the logarithm of the product, and the product was found from the ratio of its neighbours").when([call("Element", &[&n, &sym("Integers")]), call("GreaterEqual", &[&n, &int(l)])]))
}
/// Fourier series that sum to polynomials or a logarithm on 0 <= x <= 2 Pi.
fn trigonometric(f: &Expr, k: &Expr, lo: i64) -> Option<Outcome> {
    let (w, c): (Vec<Expr>, Vec<Expr>) = f.args_of("Times").map_or(vec![f.clone()], |v| v.to_vec()).into_iter().partition(|x| x.contains(k));
    if lo != 1 {
        return None;
    }
    let i = w.iter().position(|x| matches!(x.head_name(), Some("Sin" | "Cos")))?;
    let sine = w[i].head_name() == Some("Sin");
    let x = div(&util::expand(&w[i].args()[0]), k);
    let rest = util::product(w.iter().enumerate().filter(|x| x.0 != i).map(|x| x.1.clone()).collect());
    let m = Some(rest.base_exp()).filter(|b| b.0 == *k)?.1.as_i64().map(|m| -m).filter(|m| (1..=12).contains(m))?;
    if x.contains(k) {
        return None;
    }
    let two_pi = mul(&int(2), &sym("Pi"));
    // bring a number into [0, 2 Pi]
    let x = match num::eval(&x, &[]) {
        Some(v) if x.variables().is_empty() => sub(&x, &mul(&two_pi, &int((v.0 / (2.0 * std::f64::consts::PI)).floor() as i64))),
        _ => x,
    };
    let strict = m == 1;
    let v = if sine == (m % 2 != 0) {
        // Bernoulli polynomial of x/(2 Pi)
        let mut b = vec![Rat::one()];
        for i in 1..=m {
            let s = (0..i).fold(Rat::zero(), |s, j| s + Rat::from(util::binomial(i + 1, j)) * &b[j as usize]);
            b.push(-s / Rat::from(i + 1));
        }
        let y = div(&x, &two_pi);
        let poly = util::sum((0..=m).map(|j| mul(&Expr::rat(Rat::from(util::binomial(m, j)) * &b[(m - j) as usize]), &powi(&y, j))).collect());
        let sg = if (m / 2 + sine as i64) % 2 == 0 { -1 } else { 1 };
        let sg = if sine { if (m / 2) % 2 == 0 { -1 } else { 1 } } else { sg };
        let c = Expr::rat(Rat::from(sg) / (Rat::from(2) * Rat::from(Int::factorial(m as u64))));
        util::expand(&util::product(vec![c, powi(&two_pi, m), poly]))
    } else if m == 1 {
        // -Log[2 - 2 Cos[x]]/2
        mul(&Expr::frac(-1, 2), &call("Log", &[&sub(&int(2), &mul(&int(2), &call("Cos", &[&x])))]))
    } else {
        return None;
    };
    let mut o = Outcome::exact(util::product(c.into_iter().chain([v]).collect()), "it is the Fourier series of a Bernoulli polynomial or of the logarithm of a sine, known in closed form on one period");
    if !x.variables().is_empty() {
        let h = if strict { "Less" } else { "LessEqual" };
        o = o.when([call(h, &[&int(0), &x, &two_pi])]);
    } else if strict && x.is_int(0) {
        return None;
    }
    Some(o)
}
/// F(hi + 1) - F(lo) for an antidifference that is finite on the whole range.
pub(crate) fn difference(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Option<Outcome> {
    // terms must be finite: only accept denominators nonzero for whole k >= lo
    let mut ctx = context(k);
    if let (Some(r), Some(l)) = (ctx.read(f, &[k]), lo.as_i64()) {
        if let Some(c) = crate::rf::linear_roots(&r.d, K).0.iter().filter_map(|x| x.0.constant()).find(|c| c.is_int() && *c >= Rat::from(l)) {
            return Some(Outcome::refused(format!("the term at {k} = {c} is infinite: its denominator is 0 there")));
        }
    }
    let steps = steps_fit(lo, hi);
    let gosper = "the terms are differences of neighbouring values of one function (Gosper's algorithm), so everything between the ends cancels";
    let fractions = "partial fractions turn the sum into harmonic numbers, whose steps are 1/k^m by definition";
    let mut first = None;
    let parts = |x: &Expr| indefinite(x, k).or_else(|| harmonic(x, k, None));
    let run = |g: &mut dyn FnMut() -> Option<Expr>| with_budget(20_000_000, g).flatten();
    let (big, why) = run(&mut || indefinite(f, k))
        .map(|e| (e, gosper))
        .or_else(|| run(&mut || harmonic(f, k, Some(hi))).map(|e| (e, fractions)))
        .or_else(|| {
            let e = run(&mut || {
                let (e, c) = crate::parts::harmonic(f, k, &parts)?;
                first = Some(-c);
                Some(e)
            })?;
            Some((e, "summation by parts moves the step onto the harmonic number, whose step is 1/k"))
        })
        .or_else(|| run(&mut || crate::parts::fibonacci(f, k)).map(|e| (e, "the sum is a combination of two neighbouring Fibonacci or Lucas numbers whose step is exactly the term")))?;
    if first.is_some_and(|m| lo.as_i64().is_none_or(|l| l < m)) {
        return None;
    }
    let at = |x: &Expr| util::subst(&big, k, x);
    let v = sub(&at(&add(hi, &int(1))), &at(lo));
    let v = util::tidy(&map_harmonic(&v));
    if singular(&v) {
        return None;
    }
    let v = match hi.variables().first() {
        Some(n) => combine_terms(&v, n),
        None => v,
    };
    let Some(mut c) = steps else {
        return Some(Outcome::refused("the limits are not a whole number of steps apart"));
    };
    // 0^k is 1 at k = 0 only, so the empty sum needs its own value
    if f.any(&mut |x| x.args_of("Power").is_some_and(|p| p[0].is_int(0) && p[1].contains(k))) {
        c = c.into_iter().map(|c| if c.head_name() == Some("GreaterEqual") { call("GreaterEqual", &[hi, lo]) } else { c }).collect();
    }
    Some(Outcome::exact(v, why).note(format!("antidifference: {big}")).when(c))
}
fn singular(e: &Expr) -> bool {
    e.any(&mut |x| {
        x.args_of("Power").is_some_and(|p| p[0].is_int(0) && util::coeff(&p[1]).0.is_neg())
            || matches!(x.head_name(), Some("PolyGamma" | "Gamma" | "HarmonicNumber")) && {
                let h = x.head_name() == Some("HarmonicNumber");
                let a = if h { x.args().first() } else { x.args().last() };
                a.and_then(|a| a.as_rat()).is_some_and(|a| a.is_int() && a <= Rat::from(-(h as i64)))
            }
    })
}
/// HarmonicNumber at small whole numbers has a rational value.
fn map_harmonic(e: &Expr) -> Expr {
    if let Some(a) = e.args_of("HarmonicNumber") {
        if let Some(n) = a[0].as_i64().filter(|n| (0..200).contains(n)) {
            let m = a.get(1).map_or(Some(1), |m| m.as_i64());
            if let Some(m) = m {
                return Expr::rat((1..=n).fold(Rat::zero(), |s, i| s + Rat::from(i).pow(-m)));
            }
        }
    }
    if let Some([m, q]) = e.args_of("PolyGamma") {
        if let (true, Some(q)) = (m.is_int(0), q.as_rat()) {
            if let Some(v) = tail(&Ctx::default(), 1, &q.into()) {
                return neg(&v);
            }
        }
    }
    match e.node() {
        quod_expr::Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(map_harmonic).collect()),
        _ => e.clone(),
    }
}
fn direct(f: &Expr, k: &Expr, a: i64, b: i64) -> Option<Expr> {
    let mut ctx = context(k);
    if let Ok(t) = Term::read(&mut ctx, f) {
        let s = with_budget(20_000_000, || (a..=b).try_fold(crate::hyper::Value::zero(), |s, i| s.add(&t.eval(0, i)?)));
        if let Some(Some(v)) = s {
            return Some(v.expr(&ctx));
        }
        return None;
    }
    if b - a > 200 || f.contains(&sym("Infinity")) {
        return None;
    }
    let v = util::sum((a..=b).map(|i| util::subst(f, k, &int(i))).collect());
    // refuse anything containing a division by zero
    if singular(&v) { None } else { Some(v) }
}

// ----- infinite series -----

/// Floating-point value of a convergent series and the size of its likely error, from
/// cancellation or from how far extrapolations of different order disagree.
fn nsum(f: &Expr, k: &Expr, lo: i64, env: &[(Expr, C)]) -> Option<(C, f64)> {
    let mut ctx = context(k);
    let term = Term::read(&mut ctx, f).ok();
    let direct = |i: i64| {
        let mut e = env.to_vec();
        e.push((k.clone(), C::re(i as f64)));
        num::eval_wide(f, &e)
    };
    // Large factorials overflow, so hypergeometric terms are stepped by their ratio.
    let step = term.as_ref().and_then(|t| t.ratio(K)).and_then(|r| {
        let r = r.rf();
        let part = |p: &Poly| p.coeffs(K).iter().map(|c| num::eval(&ctx.poly_expr(c), env)).collect::<Option<Vec<C>>>();
        Some((part(&r.n)?, part(&r.d)?))
    });
    let cache: std::cell::RefCell<Vec<C>> = Default::default();
    let at = |i: i64| -> Option<C> {
        let Some((n, d)) = &step else { return direct(i) };
        let mut v = cache.borrow_mut();
        while v.len() as i64 <= i - lo {
            let j = lo + v.len() as i64;
            let h = |p: &[C]| p.iter().rev().fold(C::re(0.0), |s, c| s.scale(j as f64 - 1.0) + *c);
            let t = match v.last() {
                Some(t) if t.abs() > 0.0 && h(d).abs() > 0.0 => *t * h(n) / h(d),
                _ if j - lo < 60 => direct(j)?,
                Some(t) => *t,
                None => return None,
            };
            v.push(t);
        }
        Some(v[(i - lo) as usize])
    };
    let zero = C::re(0.0);
    // geometric or faster
    let mut s = zero;
    let (mut big, mut all) = (0f64, 0f64);
    let mut quiet = 0;
    for i in lo..lo + 4000 {
        let Some(t) = at(i) else { break };
        s = s + t;
        big = big.max(t.abs());
        all += t.abs();
        quiet = if t.abs() < 1e-17 * big { quiet + 1 } else { 0 };
        if quiet >= 4 {
            return Some((s, 1e-15 * all));
        }
    }
    let (a, b, c) = (at(lo + 60)?, at(lo + 61)?, at(lo + 62)?);
    if a.0 * b.0 < 0.0 && b.0 * c.0 < 0.0 {
        if c.abs() >= a.abs() {
            return None;
        }
        // Cohen, Rodriguez Villegas, Zagier (2000), after skipping some terms
        let skip = 12;
        let head = (lo..lo + skip).try_fold(zero, |s, i| Some(s + at(i)?))?;
        let n = 24;
        let mut d = (3.0 + 8f64.sqrt()).powi(n);
        d = (d + 1.0 / d) / 2.0;
        let (mut b, mut c, mut s) = (-1.0, -d, zero);
        for i in 0..n as i64 {
            let sg = if i % 2 == 0 { 1.0 } else { -1.0 };
            c = b - c;
            s = s + at(lo + skip + i)?.scale(c * sg);
            let i = i as f64;
            b *= (i + n as f64) * (i - n as f64) / ((i + 0.5) * (i + 1.0));
        }
        return Some((head + s.scale(1.0 / d), 1e-15 * big));
    }
    // power decay: t_k ~ k^theta, tails expand in N^(theta + 1 - j)
    let theta = term.as_ref().and_then(|t| match growth(&t.ratio(K)?.rf(), K) {
        Growth::Power { theta, .. } => num::eval(&ctx.expr(&theta), env).map(|c| c.0),
        _ => None,
    });
    let theta = theta.or_else(|| {
        // p-series read off numerically and rounded to a simple fraction
        let r = |n: i64| Some((at(2 * n)?.0 / at(n)?.0).log2());
        let (x, y) = (r(4000)?, r(8000)?);
        let t = 2.0 * y - x;
        let q = (t * 12.0).round() / 12.0;
        if (t - q).abs() < 1e-4 { Some(q) } else { None }
    })?;
    if theta >= -1.0 {
        return None;
    }
    let mut tab: Vec<C> = vec![];
    let (mut s, mut i) = (zero, lo);
    for j in 0..9 {
        let stop = lo + (16 << j);
        while i < stop {
            s = s + at(i)?;
            i += 1;
        }
        // midpoint bookkeeping: tails in powers of 1/(N + lo) differ only in later terms
        tab.push(s);
    }
    let base: Vec<f64> = (0..9).map(|j| (lo + (16i64 << j)) as f64).collect();
    // Fit limit + sum c_j N^(theta+1-j) through the last m partial sums; two fits must agree.
    let fit = |m: usize| -> Option<C> {
        let o = 9 - m;
        let mut a: Vec<Vec<f64>> = (o..9)
            .map(|r| {
                let mut row = vec![1.0];
                row.extend((0..m as i32 - 1).map(|j| (base[r] / base[o]).powf(theta + 1.0 - j as f64)));
                row.extend([tab[r].0, tab[r].1]);
                row
            })
            .collect();
        for c in 0..m {
            let p = (c..m).max_by(|x, y| a[*x][c].abs().total_cmp(&a[*y][c].abs()))?;
            a.swap(c, p);
            let row = a[c].clone();
            for (r, o) in a.iter_mut().enumerate() {
                if r != c {
                    let k = o[c] / row[c];
                    o.iter_mut().zip(&row).for_each(|(x, y)| *x -= k * y);
                }
            }
        }
        Some(C(a[0][m] / a[0][0], a[0][m + 1] / a[0][0]))
    };
    let (x, y, z) = (fit(8)?, fit(7)?, fit(6)?);
    let e = (x - y).abs().max((x - z).abs());
    if num::close(x, y, 1e-8) { Some((x, e.max(1e-15 * big))) } else { None }
}
/// Compare a closed form with the series itself at sample values of the parameters.
/// Some(true): agrees; Some(false): disagrees; None: could not be evaluated.
fn agrees(v: &Expr, f: &Expr, k: &Expr, lo: i64) -> Option<bool> {
    let mut vars = f.variables();
    vars.retain(|x| x != k);
    let mut seen = None;
    for sample in [[0.37, 0.81, 0.23], [-0.29, 0.62, 0.47], [2.3, 3.7, 1.9], [0.11, 0.17, 0.13], [0.21, 1.3, 2.7]] {
        let env: Vec<(Expr, C)> = vars.iter().zip(sample).map(|(v, x)| (v.clone(), C::re(x))).collect();
        if vars.len() > 3 {
            return None;
        }
        // the sample must lie inside the region of convergence
        let numeric = |x: i64| {
            let mut e = env.clone();
            e.push((k.clone(), C::re(x as f64)));
            num::eval_wide(f, &e).map(|c| c.abs())
        };
        if !vars.is_empty() && numeric(lo + 121).zip(numeric(lo + 60)).is_some_and(|(a, b)| a > 0.9 * b) {
            continue;
        }
        if let (Some(a), Some((b, e))) = (num::eval(v, &env), nsum(f, k, lo, &env)) {
            if e > 1e-7 * (1.0 + b.abs()) {
                continue;
            }
            if !num::close(a, b, 1e-7) {
                return Some(false);
            }
            seen = Some(true);
        }
        if vars.is_empty() {
            break;
        }
    }
    seen
}
/// Accept a closed form unless the numbers contradict it.
fn checked(v: Expr, f: &Expr, k: &Expr, lo: i64, why: &str) -> Option<Outcome> {
    match agrees(&v, f, k, lo) {
        Some(false) => None,
        Some(true) => Some(Outcome::exact(v, why).note("cross-check: adding up the series numerically gives the same value")),
        None => Some(Outcome::exact(v, why)),
    }
}
fn infinite(f: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Outcome {
    if lo == &neg(&sym("Infinity")) {
        // split a two-sided sum
        if hi.is_sym("Infinity") {
            let a = infinite(f, k, &int(0), hi);
            let b = infinite(&util::subst(f, k, &neg(k)), k, &int(1), hi);
            return match (&a.value, &b.value) {
                (Some(x), Some(y)) if a.status == Status::Exact && b.status == Status::Exact => {
                    let odd = |x: &Expr| x.is_sym("Indeterminate") || x.is_sym("Infinity") || neg(x).is_sym("Infinity");
                    if odd(x) || odd(y) {
                        let v = if x == y || !odd(y) { x.clone() } else if !odd(x) { y.clone() } else { sym("Indeterminate") };
                        return Outcome::exact(v, if odd(x) { a.reason.clone() } else { b.reason.clone() }).when(a.conditions.iter().chain(&b.conditions).cloned());
                    }
                    let mut o = Outcome::exact(combine_const(&add(x, y)), "the two halves were summed separately").when(a.conditions.clone()).note(a.reason.clone());
                    b.conditions.iter().filter(|c| !a.conditions.contains(c)).for_each(|c| o.conditions.push(c.clone()));
                    o
                }
                _ => Outcome::refused("one half of this two-sided sum could not be done"),
            };
        }
        return infinite(&util::subst(f, k, &neg(k)), k, &neg(hi), &sym("Infinity"));
    }
    let Some(l) = lo.as_i64() else {
        if let Some(v) = telescope(f, k, lo).filter(|v| !singular(v)) {
            return Outcome::exact(v, "the terms are differences of neighbouring values of one function that tends to 0");
        }
        // count from 0 instead
        return infinite(&util::subst(f, k, &add(k, lo)), k, &int(0), hi);
    };
    if !f.contains(k) && !f.variables().is_empty() {
        return Outcome::refused(format!("every term equals {f}, so the series converges only if that is 0"));
    }
    // finiteness of every term
    let mut ctx = context(k);
    let term = Term::read(&mut ctx, f);
    if let Ok(t) = &term {
        let bad = t.rat.f.iter().filter(|x| x.1 < 0).flat_map(|x| crate::rf::linear_roots(&x.0, K).0).find_map(|r| r.0.constant().filter(|c| c.is_int() && *c >= Rat::from(l)));
        if let Some(b) = bad {
            // a zero of another factor may still save the term
            if t.eval(0, b.to_i64().unwrap_or(l)).is_none() {
                return Outcome::refused(format!("the term at {k} = {b} is infinite, so the sum is undefined"));
            }
        }
    }
    let params: Vec<Expr> = f.variables().into_iter().filter(|v| v != k).collect();
    if !params.is_empty() {
        // a sum that ends by itself, such as over Binomial[n, k]
        for n in &params {
            if let Ok(p) = prove_sum(f, k, lo, hi, n) {
                if let Some(c) = &p.closed {
                    // a formula for every value of the parameter is better, as (1 + x)^a
                    if params.len() > 1 {
                        let o = converging(f, k, lo, l, &params);
                        if let (Status::Exact, Some(v)) = (o.status, o.value.as_ref().filter(|v| !v.any(&mut |x| x.head_name() == Some("HypergeometricPFQ")))) {
                            // one formula for both: inside the radius, or where the series ends
                            if util::tidy(&sub(v, &combine_terms(c, n))).is_int(0) && !o.conditions.is_empty() {
                                let all = |v: Vec<Expr>| if v.len() == 1 { v[0].clone() } else { Expr::call("And", v) };
                                let ends = all(vec![call("Element", &[n, &sym("Integers")]), call("GreaterEqual", &[n, &int(p.first)])]);
                                let either = Expr::call("Or", vec![all(o.conditions.clone()), ends]);
                                return Outcome { conditions: vec![either], ..o };
                            }
                            return o;
                        }
                    }
                    let c = combine_terms(c, n);
                    return proof_notes(&p, Outcome::exact(c, "the terms vanish beyond a point, and the finite sum was proved by telescoping")).when([call("Element", &[n, &sym("Integers")]), call("GreaterEqual", &[n, &int(p.first)])]);
                }
            }
        }
    }
    if let Some(o) = trigonometric(f, k, l) {
        return o;
    }
    if f.any(&mut |x| matches!(x.head_name(), Some("Sin" | "Cos" | "Fibonacci" | "LucasL"))) {
        // sum of f(k + lo) from the Z-transform at 1
        if let Some((v, radii)) = crate::ztransform::value_at_one(&util::subst(f, k, &add(k, lo)), k) {
            let size: Vec<Option<f64>> = radii.iter().map(|r| if r.variables().is_empty() { num::eval(r, &[]).map(|c| c.0) } else { None }).collect();
            if size.iter().all(|s| s.is_none_or(|s| s < 1.0 - 1e-12)) {
                let c: Vec<Expr> = radii.iter().zip(&size).filter(|x| x.1.is_none()).map(|(r, _)| call("Less", &[r, &int(1)])).collect();
                return Outcome::exact(v, "the generating function was found exactly and evaluated at 1, inside its region of convergence").when(c);
            }
            // a single Fibonacci term c r^k F(k) grows like (golden ratio r)^k
            if let ([Some(s)], true) = (&size[..], f.args_of("Plus").is_none() && f.any(&mut |x| matches!(x.head_name(), Some("Fibonacci" | "LucasL")))) {
                let far = |i: i64| num::eval(f, &[(k.clone(), C::re((l + i) as f64))]).map(|c| c.0.signum() as i64);
                if let (Some(a), Some(b), true) = (far(50), far(51), *s > 1.0 + 1e-12) {
                    let v = if a != b { sym("Indeterminate") } else if a > 0 { sym("Infinity") } else { neg(&sym("Infinity")) };
                    return Outcome::exact(v, "the series diverges: its terms grow like a power of a number above 1");
                }
            }
        }
    }
    converging(f, k, lo, l, &params)
}
/// The value of a series after its convergence has been settled.
fn converging(f: &Expr, k: &Expr, lo: &Expr, l: i64, params: &[Expr]) -> Outcome {
    let f = &if l >= 0 { util::falling(f, k) } else { f.clone() };
    let mut ctx = context(k);
    let term = Term::read(&mut ctx, f);
    let mut conds: Vec<Expr> = vec![];
    let mut notes = vec![];
    let c = convergence(f, k);
    match c.kind {
        Kind::Diverges => {
            let far = |i: i64| num::eval(f, &[(k.clone(), C::re(i as f64))]).map(|c| c.0);
            let mut sg = far(150).zip(far(151)).zip(far(152)).map(|((a, b), c)| (a.signum() + b.signum() + c.signum()) as i64);
            // A wave such as Cos[k] keeps one sign for a few terms, which says nothing about the rest
            let wave = f.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan")) && num::eval(&t.args()[0], &[(k.clone(), C::re(1e6))]).is_none_or(|c| c.0.abs() > 10.0));
            if wave {
                let signs: Vec<f64> = (150..400).filter_map(far).map(f64::signum).collect();
                if signs.windows(2).all(|w| w[0] == w[1]) {
                    return Outcome::refused(format!("the series diverges ({}): {}", c.test, c.reason));
                }
                sg = None;
            }
            let same = c.test != "term test" || sg.is_some_and(|s| s.abs() == 3);
            let v = match sg {
                Some(3) if same => sym("Infinity"),
                Some(-3) if same => neg(&sym("Infinity")),
                _ => sym("Indeterminate"),
            };
            return Outcome::exact(v, format!("the series diverges ({}): {}", c.test, c.reason)).when(c.needs);
        }
        Kind::Absolute | Kind::Conditional => {
            notes.push(format!("{} ({}): {}", if c.kind == Kind::Absolute { "converges absolutely" } else { "converges conditionally" }, c.test, c.reason));
        }
        Kind::Depends => conds.push(c.condition.clone().unwrap()),
        Kind::Unknown => {
            if params.is_empty() {
                return Outcome::refused("whether this series converges could not be decided, so no value is claimed");
            }
            let ps = params.iter().find_map(|x| power_series(f, k, x).ok());
            match ps {
                Some(p) => {
                    if p.interval.is_sym("True") {
                        notes.push(p.reason);
                    } else {
                        conds.push(p.interval);
                        notes.push(p.reason);
                    }
                }
                None => match term.as_ref().ok().and_then(|t| Some(growth(&t.ratio(K)?.rf(), K))) {
                    Some(Growth::Fast) => notes.push("the ratio of neighbouring terms tends to 0, so the series converges for all parameter values".into()),
                    Some(Growth::Power { limit, .. }) if limit != RF::from(1) => {
                        conds.push(Expr::call("Less", vec![call("Abs", &[&ctx.expr(&limit)]), int(1)]));
                    }
                    Some(Growth::Power { theta, .. }) => conds.push(crate::asym::above(&neg(&ctx.expr(&theta)), 1, false)),
                    _ => return Outcome::refused("whether this series converges could not be decided, so no value is claimed"),
                },
            }
        }
    }
    let finish = |mut o: Outcome| {
        o.conditions.extend(conds.clone());
        o.notes.extend(notes.clone());
        o
    };
    if let Some(v) = with_budget(30_000_000, || telescope(f, k, lo)).flatten() {
        if let Some(o) = checked(v, f, k, l, "the terms are differences of neighbouring values of one function that tends to 0 (Gosper's algorithm)") {
            return finish(o);
        }
    }
    let known = with_budget(30_000_000, || {
        let t = term.as_ref().ok()?;
        rational_series(t, &ctx, l)
            .and_then(|(v, why)| checked(v, f, k, l, why))
            .or_else(|| hypergeometric(t, &ctx, l).and_then(|(v, why)| checked(v, f, k, l, &why)))
    })
    .flatten()
    .or_else(|| special(f, k, l).and_then(|(v, why)| checked(v, f, k, l, why)));
    if let Some(o) = known {
        return finish(o);
    }
    if params.is_empty() {
        if let Ok(t) = &term {
            if let Some(v) = enclosure(t, &ctx, l, 30) {
                return finish(Outcome::new(v, Status::Enclosed, "no closed form was found; the digits are guaranteed by interval arithmetic and a geometric bound on the rest of the series"));
            }
        }
        if let Some((v, e)) = nsum(f, k, l, &[]) {
            // only the digits that the method supports
            let digits = (v.0.abs() / (5.0 * e).max(1e-300)).log10().floor().min(15.0);
            if digits >= 3.0 {
                let v = format!("{:.*e}", digits as usize - 1, v.0).parse().unwrap_or(v.0);
                return finish(Outcome::estimate(Expr::real(v), "no closed form was found; this is a numerical value, rounded to the digits that seem right but not guaranteed"));
            }
            if v.abs() <= e {
                return finish(Outcome::refused("the series converges, but no closed form was found and its terms cancel too strongly for a numerical value"));
            }
        }
    }
    finish(Outcome::refused("the series converges, but no closed form was found"))
}
/// -G(lo) when the antidifference G tends to 0, or the limit minus G(lo).
fn telescope(f: &Expr, k: &Expr, lo: &Expr) -> Option<Expr> {
    let mut ctx = context(k);
    let ts = pieces(&mut ctx, f).ok()?;
    let nv = ctx.vars.len();
    let at = {
        let r = ctx.read(lo, &[k])?;
        r.poly()?.clone()
    };
    let mut out = vec![];
    for (t, s) in combine(ts) {
        let t = t.times(&s);
        if t.is_zero() {
            continue;
        }
        let y = gosper(&t.ratio(K)?, K, nv)?;
        let g = absorb(&t.times(&y).reduced());
        // limit of G
        if g.gam.is_empty() && g.pows.is_empty() {
            let r = g.rat.rf();
            let (a, b) = (r.n.degree(K), r.d.degree(K));
            if a > b {
                return None;
            }
            if a == b {
                out.push(ctx.expr(&RF::new(r.n.lc(K), r.d.lc(K))));
            }
        } else {
            match growth(&g.ratio(K)?.rf(), K) {
                Growth::Fast => {}
                Growth::Power { limit, theta } => match limit.constant().map(|c| c.abs().cmp(&Rat::one())) {
                    Some(std::cmp::Ordering::Less) => {}
                    Some(std::cmp::Ordering::Equal) if theta.constant()?.is_neg() => {}
                    None if !limit.has_var(K) && limit.nvars() > 0 => {} // the caller states |limit| < 1
                    _ => return None,
                },
                Growth::Blow => return None,
            }
        }
        out.push(neg(&g.subst(K, &at)?.reduced().expr(&ctx)));
    }
    let v = util::sum(out);
    if v.any(&mut |x| x.args_of("Power").is_some_and(|p| p[0].is_int(0))) { None } else { Some(util::tidy(&v)) }
}
/// z with t(k) = R(k) z^k, if the term has that shape.
fn geometric_part(t: &Term) -> Option<RF> {
    if !t.gam.is_empty() {
        return None;
    }
    let mut z = RF::from(1);
    for (b, x) in &t.pows {
        let (_, s, _) = slopes(x)?;
        z = z.mul(&RF::from(b.clone()).powi(s)?);
    }
    Some(z)
}
fn rational_series(t: &Term, ctx: &Ctx, lo: i64) -> Option<(Expr, &'static str)> {
    let t = &t.reduced();
    let z = geometric_part(t)?;
    // constant left over from the powers
    let mut scale = Term { rat: Fac::one(), pows: t.pows.clone(), gam: vec![] }.eval(0, 0)?.r;
    let r = t.rat.rf();
    let nv = ctx.vars.len();
    let minus = z == RF::from(-1);
    let (quo, ps) = apart(&r, K)?;
    let zero_free = |a: &RF| a.constant().is_none_or(|a| !a.is_int() || a > Rat::from(-lo));
    let mut out = vec![];
    if z == RF::from(1) || minus {
        if !quo.is_empty() {
            return None;
        }
        let (quad, ps): (Vec<_>, Vec<_>) = ps.iter().partition(|p| p.q.degree(K) == 2 && !minus);
        if !quad.is_empty() {
            out.push(crate::apart::quadratics(ctx, &quad, K, lo)?);
        }
        for p in ps {
            if p.q.degree(K) == 2 {
                out.push(crate::apart::alternating(ctx, p, K, lo)?);
                continue;
            }
            let (a, c) = p.linear(K)?;
            let m = p.power;
            if !zero_free(&a) {
                return None;
            }
            let q = a.add(&lo.into());
            if minus {
                let half: RF = Rat::frac(1, 2).into();
                let (x, y) = (tail(ctx, m, &q.mul(&half))?, tail(ctx, m, &q.add(&1.into()).mul(&half))?);
                let s = Rat::from(2).pow(-(m as i64)) * Rat::from(if lo % 2 == 0 { 1 } else { -1 });
                out.push(mul(&ctx.expr(&c.mul(&s.into())), &util::expand(&sub(&x, &y))));
            } else {
                out.push(util::expand(&mul(&ctx.expr(&c), &tail(ctx, m, &q)?)));
            }
        }
        let v = combine_const(&util::expand(&mul(&ctx.expr(&scale), &util::sum(out))));
        return Some((v, if minus { "partial fractions leave alternating sums with known values (zeta, digamma or hyperbolic functions)" } else { "partial fractions reduce it to values of the zeta, digamma or cotangent functions at known points" }));
    }
    // |z| < 1: polylogarithms
    let ze = ctx.expr(&z);
    let p = quo.iter().enumerate().fold(RF::from(0), |s, (i, c)| s.add(&c.mul(&Poly::var_pow(K, i as u32).into())));
    if !p.is_zero() {
        let mut u = Term { rat: Fac::from_rf(&p), pows: t.pows.clone(), gam: vec![] };
        let y = gosper(&u.ratio(K)?, K, nv)?;
        u = u.times(&y);
        out.push(neg(&u.subst(K, &con(lo))?.reduced().expr(ctx)));
        // the leftover constant is already inside u
        if !scale.is_zero() {
            let k = out.pop()?;
            out.push(div(&k, &ctx.expr(&scale)));
        }
    }
    for p in &ps {
        let (a, c) = p.linear(K)?;
        if !zero_free(&a) {
            return None;
        }
        out.push(mul(&ctx.expr(&c), &lerch(ctx, &ze, p, &a, lo)?));
    }
    if scale.is_zero() {
        scale = RF::from(0);
    }
    let v = util::expand(&mul(&ctx.expr(&scale), &util::sum(out)));
    Some((v, "partial fractions reduce it to a geometric series and to logarithms or polylogarithms, by definition of those functions"))
}
/// sum_{k>=lo} z^k/(k+a)^m
fn lerch(ctx: &Ctx, z: &Expr, p: &Piece, a: &RF, lo: i64) -> Option<Expr> {
    let m = p.power as i64;
    let first = |upto: i64, den: &dyn Fn(i64) -> Rat| util::sum((0..upto).map(|j| mul(&powi(z, j), &Expr::rat(den(j).pow(-m)))).collect());
    match a.constant() {
        Some(a) if a.is_int() => {
            // j = k + a from lo + a >= 1
            let (a, s) = (a.to_i64()?, a.to_i64()? + lo);
            if s > 200 {
                return None;
            }
            let li = if m == 1 { neg(&call("Log", &[&sub(&int(1), z)])) } else { polylog(m, z) };
            let head = util::sum((1..s).map(|j| mul(&powi(z, j), &Expr::rat(Rat::from(j).pow(-m)))).collect());
            Some(mul(&powi(z, -a), &sub(&li, &head)))
        }
        Some(a) if a.den() == &Int::from(2) => {
            // k + a = (2 j + 1)/2 with j = k + a - 1/2
            let s = (&a - &Rat::frac(1, 2)).to_i64()?;
            if !(0..200).contains(&(lo + s)) {
                return None;
            }
            let (w, negative) = root_of(z);
            let full = if m == 1 {
                div(&call(if negative { "ArcTan" } else { "ArcTanh" }, &[&w]), &w)
            } else if !negative {
                div(&sub(&polylog(m, &w), &polylog(m, &neg(&w))), &mul(&int(2), &w))
            } else {
                return None;
            };
            let head = first(lo + s, &|j| Rat::from(2 * j + 1));
            Some(util::product(vec![powi(z, -s), powi(&int(2), m), sub(&full, &head)]))
        }
        _ => Some(mul(&powi(z, lo), &Expr::call("LerchPhi", vec![z.clone(), int(m), ctx.expr(&a.add(&lo.into()))]))),
    }
}
fn polylog(m: i64, z: &Expr) -> Expr {
    if m == 2 && z.as_rat() == Some(Rat::frac(1, 2)) {
        let l = call("Log", &[&int(2)]);
        return sub(&div(&powi(&sym("Pi"), 2), &int(12)), &div(&powi(&l, 2), &int(2)));
    }
    call("PolyLog", &[&int(m), z])
}
/// w with z = w^2, or z = -w^2 (second result true).
pub(crate) fn root_of(z: &Expr) -> (Expr, bool) {
    let (c, t) = util::coeff(z);
    let negative = c.is_neg();
    let a = if negative { neg(z) } else { z.clone() };
    let mut w = vec![sqrt(&Expr::rat(c.abs()))];
    for f in t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec()) {
        match f.args_of("Power") {
            Some([b, e]) if e.as_i64().is_some_and(|e| e % 2 == 0) => w.push(powi(b, e.as_i64().unwrap() / 2)),
            _ if f.is_int(1) => {}
            _ => return (sqrt(&a), negative),
        }
    }
    (util::product(w), negative)
}
/// Gather logs and constants once more.
fn combine_const(e: &Expr) -> Expr {
    util::tidy(&util::expand(e))
}

// ----- hypergeometric series -----
struct Pfq {
    a: Vec<RF>,
    b: Vec<RF>,
    z: RF,
}
/// Write a ratio as prod (k + a_i)/prod (k + b_j) * z/(k + 1) after shifting k by lo.
fn pfq(r: &Fac, lo: i64) -> Option<Pfq> {
    let r = r.shift(K, lo);
    let mut z = RF::from(r.c.clone());
    let (mut a, mut b) = (vec![], vec![]);
    for (p, e) in &r.f {
        match p.degree(K) {
            0 => z = z.mul(&RF::from(p.clone()).powi(*e)?),
            1 => {
                let c = p.coeffs(K);
                z = z.mul(&RF::from(c[1].clone()).powi(*e)?);
                let v = RF::new(c[0].clone(), c[1].clone());
                (0..e.abs()).for_each(|_| if *e > 0 { a.push(v.clone()) } else { b.push(v.clone()) });
            }
            _ => return None,
        }
    }
    match b.iter().position(|x| x == &RF::from(1)) {
        Some(i) => {
            b.remove(i);
        }
        None => a.push(RF::from(1)),
    }
    let key = |x: &RF| (x.constant().is_none(), x.constant());
    a.sort_by(|x, y| key(x).cmp(&key(y)));
    b.sort_by(|x, y| key(x).cmp(&key(y)));
    Some(Pfq { a, b, z })
}
fn hypergeometric(t: &Term, ctx: &Ctx, lo: i64) -> Option<(Expr, String)> {
    let t = t.reduced();
    // P(k) b_k: apply P(z d/dz) to the series of b_k
    let (mut p, mut base) = (Fac::one(), t.clone());
    base.rat.f.retain(|(q, e)| {
        let take = *e > 0 && q.has_var(K);
        if take {
            p.f.push((q.clone(), *e));
        }
        !take
    });
    if !p.f.is_empty() {
        if let Some(v) = with_polynomial(&base, &p.part(1), ctx, lo) {
            return Some((v, "the series is a polynomial in the index times a known series, which differentiation handles".into()));
        }
    }
    let h = pfq(&t.ratio(K)?, lo)?;
    // a name with dozens of parameters helps nobody
    if h.a.len() + h.b.len() > 12 {
        return None;
    }
    // skip leading zeros
    let first = t.eval(0, lo)?;
    if first.r.is_zero() {
        return None;
    }
    let c = first.expr(ctx);
    let z = ctx.expr(&h.z);
    if let Some((v, why)) = closed_pfq(&h, &z, ctx) {
        return Some((util::tidy(&spread(&c, &v)), why));
    }
    let l = |v: &[RF]| Expr::list(v.iter().map(|x| ctx.expr(x)).collect());
    let v = mul(&c, &Expr::call("HypergeometricPFQ", vec![l(&h.a), l(&h.b), z]));
    Some((v, "the ratio of neighbouring terms matches a generalized hypergeometric series, whose name is the answer".into()))
}
fn spread(c: &Expr, v: &Expr) -> Expr {
    match v.args_of("Plus") {
        Some(a) => util::sum(a.iter().map(|x| mul(c, x)).collect()),
        None => mul(c, v),
    }
}
fn with_polynomial(base: &Term, p: &Poly, ctx: &Ctx, lo: i64) -> Option<Expr> {
    if p.degree(K) > 8 {
        return None;
    }
    // zeros of P may have hidden terms with k < lo; sum b_k from lo as is
    let h = pfq(&base.ratio(K)?, lo)?;
    let first = base.eval(0, lo)?;
    if first.r.is_zero() {
        return None;
    }
    let y = sym("z$");
    let (v, _) = closed_pfq(&h, &y, ctx)?;
    // sum b_k (z/z0)^k from lo: z^lo C(z) with C evaluated through theta = z d/dz
    let g = mul(&powi(&y, lo), &v);
    let cs = p.coeffs(K);
    let mut th = g;
    let mut acc = vec![];
    for (i, c) in cs.iter().enumerate() {
        if i > 0 {
            th = util::expand(&mul(&y, &util::tidy(&quod_check::diff(&th, &y)?)));
        }
        acc.push(mul(&ctx.poly_expr(c), &th));
    }
    let z = ctx.expr(&h.z);
    let s = util::subst(&util::sum(acc), &y, &z);
    let s = spread(&div(&first.expr(ctx), &powi(&z, lo)), &s);
    Some(util::tidy(&util::expand(&s)))
}
fn closed_pfq(h: &Pfq, z: &Expr, ctx: &Ctx) -> Option<(Expr, String)> {
    let one = int(1);
    let q = |n: i64, d: i64| Rat::frac(n, d);
    let num = |v: &[RF]| v.iter().map(|x| x.constant()).collect::<Option<Vec<Rat>>>();
    let nums = num(&h.a).zip(num(&h.b));
    let (w, negative) = root_of(z);
    let f = |s: &str, x: &Expr| call(s, &[x]);
    let named = |v: Expr, s: &str| Some((v, format!("the terms are those of the Taylor series of {s}")));
    match (h.a.len(), h.b.len()) {
        (0, 0) => return named(util::exp(z), "the exponential function"),
        (1, 0) => return named(pow(&sub(&one, z), &neg(&ctx.expr(&h.a[0]))), "a power of 1 - z (the binomial series)"),
        _ => {}
    }
    if let Some((a, b)) = &nums {
        let is = |x: &[Rat], y: &[Rat]| a == x && b == y;
        let r = |e: &Expr| sqrt(&sub(&one, e));
        if is(&[], &[q(1, 2)]) {
            return named(f(if negative { "Cos" } else { "Cosh" }, &mul(&int(2), &w)), "cosine or hyperbolic cosine");
        }
        if is(&[], &[q(3, 2)]) {
            let x = mul(&int(2), &w);
            return named(div(&f(if negative { "Sin" } else { "Sinh" }, &x), &x), "sine or hyperbolic sine");
        }
        if a.is_empty() && b.len() == 1 && b[0].is_int() && b[0] > Rat::zero() {
            let n = b[0].to_i64()? - 1;
            let c = Expr::int(Int::factorial(n as u64));
            let x = mul(&int(2), &w);
            return named(util::product(vec![c, powi(&w, -n), call(if negative { "BesselJ" } else { "BesselI" }, &[&int(n), &x])]), "a Bessel function");
        }
        if is(&[q(1, 1)], &[q(2, 1)]) {
            return named(div(&sub(&util::exp(z), &one), z), "(E^z - 1)/z");
        }
        if a.len() == 1 && a[0].is_one() && b.len() == 1 && b[0].is_int() && b[0] > Rat::from(2) && b[0] < Rat::from(30) {
            // (n-1)! z^(1-n) (e^z - first terms)
            let n = b[0].to_i64()?;
            let head = util::sum((0..n - 1).map(|j| div(&powi(z, j), &Expr::int(Int::factorial(j as u64)))).collect());
            return named(util::expand(&util::product(vec![Expr::int(Int::factorial(n as u64 - 1)), powi(z, 1 - n), sub(&util::exp(z), &head)])), "the exponential function without its first terms");
        }
        if is(&[q(1, 2)], &[q(3, 2)]) {
            return named(util::product(vec![Expr::frac(1, 2), sqrt(&sym("Pi")), f(if negative { "Erf" } else { "Erfi" }, &w), powi(&w, -1)]), "the error function");
        }
        let s2 = |x: &[(i64, i64)]| x.iter().map(|p| q(p.0, p.1)).collect::<Vec<_>>();
        if is(&s2(&[(1, 1), (1, 1)]), &s2(&[(2, 1)])) {
            return named(neg(&div(&f("Log", &sub(&one, z)), z)), "the logarithm");
        }
        if is(&s2(&[(1, 2), (1, 1)]), &s2(&[(3, 2)])) {
            return named(div(&f(if negative { "ArcTan" } else { "ArcTanh" }, &w), &w), "the inverse tangent");
        }
        let arcsin = f(if negative { "ArcSinh" } else { "ArcSin" }, &w);
        if is(&s2(&[(1, 2), (1, 2)]), &s2(&[(3, 2)])) {
            return named(div(&arcsin, &w), "the inverse sine");
        }
        if is(&s2(&[(1, 1), (1, 1)]), &s2(&[(3, 2)])) {
            return named(div(&arcsin, &mul(&w, &r(z))), "ArcSin[x]/Sqrt[1 - x^2]");
        }
        if is(&s2(&[(1, 1), (1, 1)]), &s2(&[(1, 2)])) {
            let sg = if negative { -1 } else { 1 };
            return named(add(&powi(&sub(&one, z), -1), &util::product(vec![int(sg), w, arcsin, pow(&sub(&one, z), &Expr::frac(-3, 2))])), "the derivative of ArcSin[x]/Sqrt[1 - x^2]");
        }
        if is(&s2(&[(1, 1), (1, 1), (1, 1)]), &s2(&[(3, 2), (2, 1)])) {
            let sg = if negative { -1 } else { 1 };
            return named(util::product(vec![int(sg), powi(&arcsin, 2), powi(z, -1)]), "the square of the inverse sine");
        }
        if is(&s2(&[(1, 2), (1, 1)]), &s2(&[(2, 1)])) {
            return named(div(&int(2), &add(&one, &r(z))), "2/(1 + Sqrt[1 - z])");
        }
        if is(&s2(&[(1, 1), (1, 1), (3, 2)]), &s2(&[(2, 1), (2, 1)])) {
            return named(util::product(vec![int(-4), powi(z, -1), f("Log", &div(&add(&one, &r(z)), &int(2)))]), "the logarithm of 1 + Sqrt[1 - z]");
        }
        if is(&s2(&[(1, 2), (1, 2)]), &s2(&[(1, 1)])) && !z.is_int(1) {
            return named(util::product(vec![int(2), powi(&sym("Pi"), -1), f("EllipticK", z)]), "the complete elliptic integral K");
        }
    }
    // Theorems at z = 1 and z = -1.
    let g = |x: &RF| f("Gamma", &ctx.expr(x));
    if h.a.len() == 2 && h.b.len() == 1 && z.is_int(1) {
        let (a, b, c) = (&h.a[0], &h.a[1], &h.b[0]);
        let s = c.sub(a).sub(b);
        let bad = |x: &RF| x.constant().is_some_and(|x| x.is_int() && x <= Rat::zero());
        if bad(c) || s.constant().is_some_and(|s| s <= Rat::zero()) {
            return None;
        }
        if bad(&c.sub(a)) || bad(&c.sub(b)) {
            return Some((int(0), "Gauss's theorem for the hypergeometric series at 1".into()));
        }
        return Some((util::product(vec![g(c), g(&s), powi(&g(&c.sub(a)), -1), powi(&g(&c.sub(b)), -1)]), "Gauss's theorem for the hypergeometric series at 1".into()));
    }
    if h.a.len() == 2 && h.b.len() == 1 && z.is_int(-1) {
        for (a, b) in [(&h.a[0], &h.a[1]), (&h.a[1], &h.a[0])] {
            if h.b[0] == a.sub(b).add(&1.into()) {
                let half = a.mul(&Rat::frac(1, 2).into()).add(&1.into());
                return Some((
                    util::product(vec![g(&h.b[0]), g(&half), powi(&g(&a.add(&1.into())), -1), powi(&g(&half.sub(b)), -1)]),
                    "Kummer's theorem for the hypergeometric series at -1".into(),
                ));
            }
        }
    }
    if h.a.len() == 3 && h.b.len() == 2 && z.is_int(1) {
        for (i, j, l) in [(0, 1, 2), (1, 0, 2), (2, 0, 1)] {
            let (a, b, c) = (&h.a[i], &h.a[j], &h.a[l]);
            let (x, y) = (a.sub(b).add(&1.into()), a.sub(c).add(&1.into()));
            if h.b == [x.clone(), y.clone()] || h.b == [y.clone(), x.clone()] {
                let hf = a.mul(&Rat::frac(1, 2).into()).add(&1.into());
                let top = [&hf, &x, &y, &hf.sub(b).sub(c)];
                let bot = [&a.add(&1.into()), &hf.sub(b), &hf.sub(c), &x.sub(c)];
                let pole = |x: &RF| x.constant().is_some_and(|x| x.is_int() && x <= Rat::zero());
                if top.iter().chain(&bot).any(|x| pole(x)) {
                    continue;
                }
                let mut v: Vec<Expr> = top.iter().map(|x| g(x)).collect();
                v.extend(bot.iter().map(|x| powi(&g(x), -1)));
                return Some((util::product(v), "Dixon's theorem for the well-poised series 3F2 at 1".into()));
            }
        }
    }
    None
}
/// p-series with a symbolic exponent, logarithmic and harmonic-number series.
fn special(f: &Expr, k: &Expr, lo: i64) -> Option<(Expr, &'static str)> {
    let (c, t) = util::coeff(f);
    let c = Expr::rat(c);
    let fs = t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec());
    let (konst, fs): (Vec<Expr>, Vec<Expr>) = fs.into_iter().partition(|g| !g.contains(k));
    let c = mul(&c, &util::product(konst));
    let head = |g: &dyn Fn(i64) -> Expr| util::sum((1..lo).map(g).collect());
    let exponent = |g: &Expr| -> Option<Expr> { g.args_of("Power").filter(|v| &v[0] == k && !v[1].contains(k)).map(|v| neg(&v[1])).or(if g == k { Some(int(-1)) } else { None }) };
    if lo < 1 {
        return None;
    }
    if let [g] = &fs[..] {
        let p = exponent(g)?;
        return Some((mul(&c, &sub(&call("Zeta", &[&p]), &head(&|i| util::pow(&int(i), &neg(&p))))), "it is the defining series of the zeta function"));
    }
    if let [x, y] = &fs[..] {
        for (g, h) in [(x, y), (y, x)] {
            let Some(p) = exponent(g) else { continue };
            // (-1)^(k + s) k^-p
            if h == &call("Log", &[k]) {
                let d = Expr::apply(Expr::apply(Expr::call("Derivative", vec![int(1)]), vec![sym("Zeta")]), vec![p.clone()]);
                return Some((mul(&c, &sub(&neg(&d), &head(&|i| mul(&call("Log", &[&int(i)]), &util::pow(&int(i), &neg(&p)))))), "differentiating the zeta series term by term brings down -Log[k]"));
            }
            if let Some([b, e]) = h.args_of("Power") {
                if b.is_int(-1) {
                    let s = sub(e, k).as_i64().or(add(e, k).as_i64())?;
                    let sg = int(if s % 2 == 0 { -1 } else { 1 });
                    let eta = mul(&sub(&int(1), &pow(&int(2), &sub(&int(1), &p))), &call("Zeta", &[&p]));
                    let first = head(&|i| mul(&int(if i % 2 == 1 { 1 } else { -1 }), &util::pow(&int(i), &neg(&p))));
                    return Some((util::product(vec![c, sg, sub(&eta, &first)]), "removing twice the even terms from the zeta series gives the alternating one"));
                }
            }
            // Euler: sum H_k/k^q
            if let (true, Some(q)) = (h == &call("HarmonicNumber", &[k]) && lo == 1, p.as_i64().filter(|q| (2..=20).contains(q))) {
                let mut v = vec![mul(&Expr::frac(q + 2, 2), &zeta(q + 1))];
                v.extend((1..q - 1).map(|j| util::product(vec![Expr::frac(-1, 2), zeta(j + 1), zeta(q - j)])));
                return Some((mul(&c, &util::sum(v)), "Euler's formula for sums of harmonic numbers over powers"));
            }
        }
    }
    None
}
/// Guaranteed digits of a series whose term ratio tends to a rational limit below 1 in size.
fn enclosure(t: &Term, ctx: &Ctx, lo: i64, digits: u32) -> Option<Expr> {
    if ctx.vars.len() > 2 {
        return None;
    }
    let r = t.ratio(K)?.rf();
    if r.n.degree(K).max(r.d.degree(K)) > 120 {
        return None;
    }
    let limit = match growth(&r, K) {
        Growth::Fast => Rat::zero(),
        Growth::Power { limit, .. } => limit.constant()?.abs(),
        Growth::Blow => return None,
    };
    if limit >= Rat::one() {
        return None;
    }
    let rho = (&limit + &Rat::one()) / Rat::from(2);
    // rho^2 d^2 - n^2 has only non-negative coefficients after a shift: |ratio| <= rho from there on
    let gap = r.d.mul(&r.d).scale(&(&rho * &rho)).sub(&r.n.mul(&r.n));
    let mut from = lo.max(1);
    while crate::rf::shift(&gap, K, from).terms().any(|x| x.1.is_neg()) {
        from *= 2;
        if from > 100_000 {
            return None;
        }
    }
    let p = digits as usize * 4 + 80;
    let first = t.eval(0, lo)?;
    let c = first.r.constant()?;
    if !first.left.is_empty() || c.is_zero() {
        return None;
    }
    let (mut term, mut s) = (Ball::rat(&c, p), Ball::from_i64(0, p));
    for k in lo..lo + 40_000 {
        s = s.add(&term);
        let x = Rat::from(k);
        let q = r.at(K, &x)?.constant()?;
        term = term.mul(&Ball::rat(&q, p));
        if k + 1 >= from {
            // |rest| <= |t_{k+1}|/(1 - rho)
            let b = Rat::new(term.mid.abs() + &term.rad, Int::ONE.shl(p)) / (Rat::one() - &rho);
            if b.is_zero() || b < Rat::from(10).pow(-(digits as i64) - 6) {
                let s = s.add(&Ball::interval(&-&b, &b, p));
                return s.round_digits(digits as usize).map(|v| Expr::dec(v, digits));
            }
        }
    }
    None
}
