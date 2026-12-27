//! Equations in whole numbers: a x + b y = c, Pell's equation and its relatives, sums of powers, amounts that cannot be made.
use crate::tool::*;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

// ---------- x^2 - d y^2 = n ----------
type P = (Int, Int);
/// G^2 - d B^2 for the continued fraction of (p + sqrt d)/q, until q becomes 1 or -1: the first G and B, and with `whole`
/// those of the end of the first period. `None` if it comes back without.
fn chain(cx: &mut Cx, d: &Int, p: Int, q: Int, period: bool) -> R<Option<(P, usize)>> {
    let r = d.root(2);
    let (p0, q0) = (p.clone(), q.clone());
    let (mut p, mut q) = (p, q);
    let (mut a0, mut a1, mut b0, mut b1) = (Int::ZERO, Int::ONE, Int::ONE, Int::ZERO);
    let mut mark: Option<(Int, Int)> = None;
    for k in 0..200_000usize {
        cx.spend(30 + a1.bits() as u64 / 16)?;
        if k > 0 && (q.is_one() || (!period && q == i(-1))) { return Ok(Some(((&(&q0 * &a1) - &(&p0 * &b1), b1), k))) }
        // From here on it repeats: 0 < p <= r and r - p < q <= r + p
        if !p.is_neg() && !p.is_zero() && p <= r && !q.is_neg() && &r - &p < q && q <= &r + &p {
            match &mark { Some(m) if *m == (p.clone(), q.clone()) => return Ok(None), None => mark = Some((p.clone(), q.clone())), _ => {} }
        }
        // floor((p + sqrt d)/q), also for q < 0
        let t = if q.is_neg() { (&(&p + &r) + &Int::ONE).div_floor(&q).0 } else { (&p + &r).div_floor(&q).0 };
        let (a, b) = (&(&t * &a1) + &a0, &(&t * &b1) + &b0);
        (a0, a1, b0, b1) = (a1, a, b1, b);
        p = &(&t * &q) - &p;
        q = (d - &(&p * &p)).divrem(&q).0;
    }
    cx.refuse(No::Unsupported, "The smallest solution has too many digits to be worked out here")
}
struct Pell { one: P, minus: Option<P>, len: usize }
fn unit(cx: &mut Cx, d: &Int) -> R<Pell> {
    let Some((first, len)) = chain(cx, d, Int::ZERO, Int::ONE, true)? else { return cx.refuse(No::Unsupported, "The continued fraction of this root is too long") };
    // The end of a period of odd length has the right side -1
    Ok(if len % 2 == 1 { Pell { one: times(d, &first, &first), minus: Some(first), len } } else { Pell { one: first, minus: None, len } })
}
fn times(d: &Int, (a, b): &P, (x, y): &P) -> P {
    (&(a * x) + &(d * &(b * y)), &(a * y) + &(b * x))
}
/// One solution of each family for n, by Lagrange, Matthews and Mollin.
fn families(cx: &mut Cx, d: &Int, n: &Int, u: &Pell) -> R<Vec<P>> {
    let Some(m) = n.to_i64().map(i64::abs).filter(|m| *m <= 2_000_000) else { return cx.refuse(No::Unsupported, "On the right side this is done for numbers up to 2,000,000") };
    let mut out: Vec<P> = vec![];
    for f in 1..=i(m).root(2).to_i64().unwrap_or(1) {
        if m % (f * f) != 0 { continue }
        let k = m / (f * f);
        let want = &i(k) * &i(n.signum() as i64);
        cx.spend(4 * k as u64)?;
        let rest = rem(d, &i(k)).to_i64().unwrap_or(0) as i128;
        for z in -(k - 1) / 2..=k / 2 {
            if (z as i128 * z as i128 - rest) % k as i128 != 0 { continue }
            let Some((mut s, _)) = chain(cx, d, i(z), i(k), false)? else { continue };
            let is = &(&s.0 * &s.0) - &(d * &(&s.1 * &s.1));
            if is != want { let Some(t) = &u.minus else { continue }; s = times(d, &s, t) }
            out.push((&s.0 * &i(f), &s.1 * &i(f)));
        }
    }
    Ok(out)
}
/// All solutions with x and y from 0 on, the smallest first, up to where each family has given so many.
fn list(d: &Int, v: &[P], one: &P, each: usize) -> Vec<P> {
    let back = (one.0.clone(), -&one.1);
    let (mut all, mut sure): (Vec<P>, Option<Int>) = (vec![], None);
    for s in v {
        // Down to the smallest |y| of the family, then up on both sides
        let mut s = s.clone();
        for k in [one, &back] { loop { let t = times(d, &s, k); if t.1.abs() < s.1.abs() { s = t } else { break } } }
        for k in [one, &back] {
            let mut t = s.clone();
            for _ in 0..each { all.push((t.0.abs(), t.1.abs())); t = times(d, &t, k) }
            let end = t.1.abs();
            if sure.as_ref().is_none_or(|m| end < *m) { sure = Some(end) }
        }
    }
    all.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    all.dedup();
    all.retain(|s| sure.as_ref().is_some_and(|m| s.1 < *m));
    all
}
fn equation(d: &Int, n: &Int) -> String {
    format!("x^2 {} {} y^2 = {n}", if d.is_neg() { "+" } else { "-" }, if d.abs().is_one() { String::new() } else { d.abs().to_string() }).replace("  ", " ")
}
fn pair(p: &P) -> Expr {
    Expr::list(vec![Expr::int(p.0.clone()), Expr::int(p.1.clone())])
}
pub fn is_pell(e: &Expr) -> bool {
    e.args_of("PellForm").is_some_and(|a| a.len() == 2 && a[0].as_int().is_some_and(|d| !d.is_neg() && !d.is_zero()) && a[1].as_int().is_some())
}
pub fn said_pell(e: &Expr) -> String {
    match e.args_of("PellForm") { Some([d, n]) => match (d.as_int(), n.as_int()) { (Some(d), Some(n)) => equation(d, n), _ => e.to_string() }, _ => e.to_string() }
}
pub fn pell(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, n) = match a[0].args_of("PellForm") { Some([d, n]) => (d.as_int().cloned().unwrap_or_default(), n.as_int().cloned().unwrap_or_default()), _ => (a[0].as_int().cloned().unwrap_or_default(), Int::ONE) };
    if d <= Int::ZERO { return cx.refuse(No::Input, "Pell's equation is x^2 - d y^2 = 1 with a whole number d from 1 on") }
    let text = equation(&d, &n);
    if n.is_zero() || root(&d).is_some() {
        // (x - r y)(x + r y) = n has only finitely many cases
        let Some(r) = root(&d) else { return findings("PellSolve", a, format!("{text} has only the solution x = 0, y = 0, because the root of {d} is no fraction"), vec![("Solutions", Expr::list(vec![pair(&(Int::ZERO, Int::ZERO))]))]) };
        if n.is_zero() { return findings("PellSolve", a, format!("{text} holds for x = {0} y and x = -{0} y with any whole y", if r.is_one() { String::new() } else { r.to_string() }).replace("  ", " "), vec![]) }
        let f = primes(cx, &n)?;
        let mut div = vec![Int::ONE];
        for (p, e) in f { div = (0..=e).flat_map(|k| div.iter().map(|x| x * &p.pow(k as u64)).collect::<Vec<_>>()).collect() }
        cx.spend(div.len() as u64 * 50)?;
        let two = i(2);
        let mut v: Vec<P> = div.iter().filter_map(|u| { let w = n.divrem(u).0; let (x, y) = (u + &w, &w - u); if !x.is_even() || !y.is_even() { return None } let (y, t) = y.divrem(&(&two * &r)); t.is_zero().then(|| (x.divrem(&two).0.abs(), y.abs())) }).collect();
        v.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
        v.dedup();
        let says = if v.is_empty() { format!("{text} has no solution in whole numbers") } else { format!("{text} has only finitely many solutions, because {d} is a square: {}, with any signs", listed(&v.iter().map(|p| format!("x = {}, y = {}", p.0, p.1)).collect::<Vec<_>>())) };
        return findings("PellSolve", a, says, vec![("Solutions", Expr::list(v.iter().map(pair).collect()))]);
    }
    let u = unit(cx, &d)?;
    if n.is_one() {
        let next: Vec<P> = std::iter::successors(Some(u.one.clone()), |p| Some(times(&d, p, &u.one))).take(3).collect();
        let short = |p: &P| p.0.bits() < 1500;
        let says = format!("The smallest solution of {text} apart from x = 1, y = 0 is {}. There are infinitely many", if short(&u.one) { format!("x = {}, y = {}", u.one.0, u.one.1) } else { format!("a number x with {} digits", u.one.0.to_string().len()) });
        let mut rest = vec![("Smallest solution", pair(&u.one))];
        if short(&next[2]) {
            rest.push(("The next ones", Expr::list(next[1..].iter().map(pair).collect())));
            rest.push(("From one to the next", s(format!("({}, {})", terms(&[(u.one.0.clone(), "x"), (&d * &u.one.1, "y")]), terms(&[(u.one.1.clone(), "x"), (u.one.0.clone(), "y")])))));
        }
        rest.push(("Terms before the continued fraction of the root repeats", Expr::from(u.len as i64)));
        rest.push(("With -1 on the right", match &u.minus { Some(m) if short(m) => pair(m), Some(_) => s("solutions exist"), None => s("no solution") }));
        return findings("PellSolve", a, says, rest);
    }
    let v = families(cx, &d, &n, &u)?;
    let all = list(&d, &v, &u.one, 4);
    let step = format!("({}, {})", terms(&[(u.one.0.clone(), "x"), (&d * &u.one.1, "y")]), terms(&[(u.one.1.clone(), "x"), (u.one.0.clone(), "y")]));
    match all.first() {
        None => findings("PellSolve", a, format!("{text} has no solution in whole numbers"), vec![("Solutions", Expr::list(vec![]))]),
        Some(p) => findings("PellSolve", a, format!("The smallest solution of {text} is x = {}, y = {}. There are infinitely many", p.0, p.1), vec![("Smallest solutions", Expr::list(all.iter().take(6).map(pair).collect())), ("From one to another", s(step))]),
    }
}

// ---------- any equation in whole numbers ----------
/// a x + b y + ... = c, as coefficients behind their letters
fn linear(e: &Expr) -> Option<(Vec<(Expr, Rat)>, Rat)> {
    let [l, r] = e.args_of("Equal")? else { return None };
    let (mut v, mut c): (Vec<(Expr, Rat)>, Rat) = (vec![], Rat::zero());
    for (side, sign) in [(l, Rat::one()), (r, Rat::frac(-1, 1))] {
        let parts = side.args_of("Plus").map_or(vec![side.clone()], <[Expr]>::to_vec);
        for t in parts {
            if let Some(k) = t.as_rat() { c = &c - &(&k * &sign); continue }
            let (k, x) = match t.args_of("Times") { Some([k, x]) => (k.as_rat()?, x.clone()), None => (Rat::one(), t.clone()), _ => return None };
            x.as_sym()?;
            let k = &k * &sign;
            match v.iter_mut().find(|y| y.0 == x) { Some(y) => y.1 = &y.1 + &k, None => v.push((x, k)) }
        }
    }
    v.sort_by(|a, b| a.0.to_string().cmp(&b.0.to_string()));
    Some((v, c))
}
pub fn is_equation(e: &Expr) -> bool {
    e.args_of("Equal").is_some_and(|a| a.len() == 2) && (1..=4).contains(&e.variables().len()) && !e.any(&mut |t| t.as_str().is_some() || t.is_list())
}
const NONE: &str = "The whole solutions of this equation cannot be found with the methods that are here: for linear equations, those of degree two in two letters, and those with only finitely many candidates";
pub fn solutions(cx: &mut Cx, a: &[Expr]) -> R {
    let sign = a[1].as_str().unwrap_or("any");
    let Some(least) = (match sign { "any" => Some(None), "positive" => Some(Some(1)), "nonnegative" => Some(Some(0)), _ => None }) else { return cx.refuse(No::Input, "Which numbers are wanted is said as \"any\", \"positive\" or \"nonnegative\"") };
    if let Some((v, c)) = linear(&a[0]) { if v.len() == 2 && v.iter().all(|x| !x.1.is_zero()) { return line(cx, a, &v, &c, least) } }
    // Pell's equation and its relatives have a theory of their own
    if least.is_none() { if let Some(p) = crate::read::pell(&a[0].to_string().replace("==", "=")) { return pell(cx, &[p]) } }
    let vars = Expr::list(a[0].variables());
    let limits: Vec<Expr> = least.map_or(vec![], |l| a[0].variables().into_iter().map(|x| Expr::call("GreaterEqual", vec![x, Expr::from(l)])).collect());
    let all = if limits.is_empty() { a[0].clone() } else { Expr::call("And", [a[0].clone()].into_iter().chain(limits).collect()) };
    let r = match cx.attempt(&Expr::call("Reduce", vec![all, vars, Expr::sym("Integers")]), 200_000_000)? { Ok(r) => r, Err(why) if why.pattern.contains("real numbers only") => return cx.refuse(No::Unsupported, NONE), Err(why) => return cx.refuse(No::Unsupported, why) };
    if r.args_of("Reduce").is_some() { return cx.refuse(No::Unsupported, NONE) }
    // Finitely many are a list of points
    let point = |e: &Expr| -> Option<Vec<(String, Int)>> { let v = e.args_of("And").map_or(vec![e.clone()], <[Expr]>::to_vec); v.iter().map(|q| match q.args_of("Equal") { Some([x, n]) => Some((x.as_sym()?.name().to_string(), n.as_int()?.clone())), _ => None }).collect() };
    let rows = if r.is_sym("False") { Some(vec![]) } else { r.args_of("Or").map_or(vec![r.clone()], <[Expr]>::to_vec).iter().map(point).collect::<Option<Vec<_>>>() };
    match rows {
        Some(v) if v.is_empty() => findings("IntegerSolutions", a, format!("There is no solution in {}", name(sign)), vec![("Number of solutions", Expr::from(0))]),
        Some(v) => {
            let one = |p: &Vec<(String, Int)>| p.iter().map(|(x, n)| format!("{x} = {n}")).collect::<Vec<_>>().join(", ");
            let n = v.len();
            let says = match n { 1 => format!("There is one solution in {}: {}", name(sign), one(&v[0])), 2..=6 => format!("There are {n} solutions in {}: {}", name(sign), v.iter().map(one).collect::<Vec<_>>().join("; ")), _ => format!("There are {n} solutions in {}", name(sign)) };
            findings("IntegerSolutions", a, says, vec![("Number of solutions", Expr::from(n as i64)), ("Solutions", Expr::list(v.iter().map(|p| Expr::list(p.iter().map(|x| Expr::int(x.1.clone())).collect())).collect()))])
        }
        None => findings("IntegerSolutions", a, format!("Solutions in {}", name(sign)), vec![("Condition", r)]),
    }
}
fn name(sign: &str) -> &'static str {
    match sign { "positive" => "positive whole numbers", "nonnegative" => "whole numbers from 0 on", _ => "whole numbers" }
}
fn line(cx: &mut Cx, a: &[Expr], v: &[(Expr, Rat)], c: &Rat, least: Option<i64>) -> R {
    // Without fractions
    let m = v[0].1.den().lcm(&v[1].1.den().lcm(c.den()));
    let whole = |r: &Rat| (r.num() * &m).divrem(r.den()).0;
    let (p, q, c) = (whole(&v[0].1), whole(&v[1].1), whole(c));
    let (x, y) = (v[0].0.to_string(), v[1].0.to_string());
    let (g, u, _) = p.xgcd(&q);
    let (g, u) = if g.is_neg() { (-&g, -&u) } else { (g, u) };
    let text = format!("{} = {c}", terms(&[(p.clone(), x.as_str()), (q.clone(), y.as_str())]));
    if cx.explains() { cx.step("CommonDivisorOfCoefficients", Expr::call("GCD", vec![Expr::int(p.clone()), Expr::int(q.clone())]), Expr::int(g.clone())) }
    if !rem(&c, &g).is_zero() { return findings("IntegerSolutions", a, format!("There is no solution in whole numbers: the left side of {text} is always a multiple of {g}, and {c} is not"), vec![("Largest common divisor", Expr::int(g))]) }
    let (dx, dy) = (q.divrem(&g).0, -&p.divrem(&g).0);
    let (dx, dy) = if dx.is_neg() { (-&dx, -&dy) } else { (dx, dy) };
    // The solution with the smallest x from 0 on
    let x0 = rem(&(&u * &c.divrem(&g).0), &dx);
    let y0 = (&c - &(&p * &x0)).divrem(&q).0;
    let points = |v: &[P]| Expr::list(v.iter().map(pair).collect());
    let way = |z: &Int, d: &Int| { let t = term(d, "t"); if !z.is_zero() { format!("{z}{t}") } else if d.is_neg() { t.trim_start().replacen("- ", "-", 1) } else { t.trim_start().replacen("+ ", "", 1) } };
    if let Some(l) = least {
        let l = i(l);
        // x0 + dx t >= l from t0 on; y falls or rises with t
        let up = |z: &Int, d: &Int| -(-&(&l - z)).div_floor(d).0;
        let t0 = up(&x0, &dx);
        if !dy.is_neg() {
            let t0 = t0.max(up(&y0, &dy));
            let at = |t: &Int| (&x0 + &(&dx * t), &y0 + &(&dy * t));
            let v: Vec<P> = (0..4).map(|k| at(&(&t0 + &i(k)))).collect();
            return findings("IntegerSolutions", a, format!("There are infinitely many solutions in {}: {x} = {}, {y} = {} for t = 0, 1, 2 and so on", name(a[1].as_str().unwrap_or("")), way(&v[0].0, &dx), way(&v[0].1, &dy)), vec![("The first ones", points(&v))]);
        }
        let t1 = (&y0 - &l).div_floor(&-&dy).0;
        let n = &(&t1 - &t0) + &Int::ONE;
        if n <= Int::ZERO { return findings("IntegerSolutions", a, format!("There is no solution in {}, although there are some with negative numbers, such as {x} = {x0}, {y} = {y0}", name(a[1].as_str().unwrap_or(""))), vec![("Number of solutions", Expr::from(0))]) }
        let k = n.to_i64().unwrap_or(i64::MAX).min(60);
        let v: Vec<P> = (0..k).map(|t| { let t = &t0 + &i(t); (&x0 + &(&dx * &t), &y0 + &(&dy * &t)) }).collect();
        let says = format!("There {} in {}{}", if n.is_one() { "is one solution".into() } else { format!("are {n} solutions") }, name(a[1].as_str().unwrap_or("")), if v.len() <= 6 { format!(": {}", v.iter().map(|p| format!("{x} = {}, {y} = {}", p.0, p.1)).collect::<Vec<_>>().join("; ")) } else { String::new() });
        return findings("IntegerSolutions", a, says, vec![("Number of solutions", Expr::int(n.clone())), (if n > i(k) { "The first ones" } else { "Solutions" }, points(&v))]);
    }
    if cx.explains() { cx.step("OneWholeSolution", a[0].clone(), Expr::list(vec![Expr::call("Equal", vec![v[0].0.clone(), Expr::int(x0.clone())]), Expr::call("Equal", vec![v[1].0.clone(), Expr::int(y0.clone())])])) }
    findings("IntegerSolutions", a, format!("{x} = {}, {y} = {} for every whole number t, and there are no others", way(&x0, &dx), way(&y0, &dy)), vec![("One solution", pair(&(x0.clone(), y0.clone()))), ("Why these are all", s(format!("Adding {dx} to {x} and {dy} to {y} changes nothing on the left side of {text}")))])
}

// ---------- sums of powers, and amounts that cannot be made ----------
/// n as a sum of k powers with the exponent p, the largest first.
pub fn powers(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), Some(k), Some(p)) = (a[0].as_int().cloned(), a[1].as_i64(), a[2].as_i64()) else { return cx.refuse(No::Input, "PowersRepresentations wants three whole numbers: the sum, how many powers, and the exponent") };
    if n.is_neg() || !(1..=6).contains(&k) || !(1..=20).contains(&p) { return cx.refuse(No::Input, "The sum is a whole number from 0 on, made of 1 to 6 powers with an exponent from 1 to 20") }
    let v = represent(cx, &n, k as usize, p as u64)?;
    done(Expr::list(v.into_iter().map(|r| Expr::list(r.into_iter().rev().map(Expr::int).collect())).collect()))
}
fn represent(cx: &mut Cx, n: &Int, k: usize, p: u64) -> R<Vec<Vec<Int>>> {
    fn go(cx: &mut Cx, n: &Int, k: usize, p: u64, most: &Int, had: &mut Vec<Int>, out: &mut Vec<Vec<Int>>) -> R<()> {
        cx.spend(160 + n.bits() as u64)?;
        if k == 1 {
            let r = if n.is_zero() { Int::ZERO } else { n.root(p) };
            if &r.pow(p) == n && r <= *most { let mut v = had.clone(); v.push(r); if out.len() >= 10_000 { return cx.refuse(No::Unsupported, "There are more than 10,000 ways, too many for a list") } out.push(v) }
            return Ok(());
        }
        let mut x = if n.is_zero() { Int::ZERO } else { n.root(p).min(most.clone()) };
        // The largest of k powers is at least the k-th part
        while !x.is_neg() && &i(k as i64) * &x.pow(p) >= *n {
            had.push(x.clone());
            go(cx, &(n - &x.pow(p)), k - 1, p, &x, had, out)?;
            had.pop();
            x = &x - &Int::ONE;
        }
        Ok(())
    }
    let mut out = vec![];
    let most = if n.is_zero() { Int::ZERO } else { n.root(p) };
    go(cx, n, k, p, &most, &mut vec![], &mut out)?;
    Ok(out)
}
pub fn sums(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, k, p) = (a[0].as_int().cloned().unwrap_or_default(), a[1].as_i64().unwrap_or(2), a[2].as_i64().unwrap_or(2));
    if n.is_neg() || !(2..=6).contains(&k) || !(2..=20).contains(&p) { return cx.refuse(No::Input, "This is for a whole number from 0 on, and for 2 to 6 powers") }
    let what = match (k, p) { (_, 2) => format!("{} squares", count(k)), (_, 3) => format!("{} cubes", count(k)), _ => format!("{} powers with the exponent {p}", count(k)) };
    let mark = |v: &Vec<Int>| v.iter().map(|x| format!("{x}^{p}")).collect::<Vec<_>>().join(" + ");
    // For two squares the primes say it at once, also for long numbers
    if (k, p) == (2, 2) && !n.is_zero() {
        let f = primes(cx, &n)?;
        if let Some((q, e)) = f.iter().find(|(q, e)| rem(q, &i(4)) == i(3) && e % 2 == 1) {
            return findings("SumOfPowers", a, format!("{n} is no sum of two squares: the prime {q} leaves 3 when it is divided by 4 and is in it {}", if *e == 1 { "once".into() } else { format!("{e} times, which is odd") }), vec![("Ways", Expr::from(0))]);
        }
        let r: i64 = f.iter().filter(|(q, _)| rem(q, &i(4)).is_one()).map(|(_, e)| *e as i64 + 1).product();
        if n.bits() > 44 { cx.note(say!("{n} is so long that the ways were counted by its primes and not all of them were looked for", n = Expr::int(n.clone()))); return findings("SumOfPowers", a, format!("{n} is a sum of two squares in {} way{}", (r + 1) / 2, if r < 3 { "" } else { "s" }), vec![("Ways", Expr::from((r + 1) / 2))]) }
    }
    let v = represent(cx, &n, k as usize, p as u64)?;
    let says = match v.as_slice() {
        [] => format!("{n} is no sum of {what} of whole numbers from 0 on"),
        [r] => format!("{n} = {}, and there is no other way with {what}", mark(r)),
        v if v.len() <= 6 => format!("{} ways: {n} = {}", v.len(), v.iter().map(mark).collect::<Vec<_>>().join(" = ")),
        v => format!("{n} is a sum of {what} in {} ways, for example {}", v.len(), mark(&v[0])),
    };
    findings("SumOfPowers", a, says, vec![("Ways", Expr::from(v.len() as i64)), ("All of them", Expr::list(v.into_iter().take(200).map(|r| Expr::list(r.into_iter().map(Expr::int).collect())).collect()))])
}
fn count(k: i64) -> &'static str {
    ["two", "three", "four", "five", "six"].get((k - 2).max(0) as usize).copied().unwrap_or("several")
}
/// The smallest amount in every class of remainders by the smallest number: Dijkstra's way, by Nijenhuis.
fn reach(cx: &mut Cx, v: &[i64]) -> R<Vec<i64>> {
    let m = v[0];
    cx.spend(m as u64 * v.len() as u64 * 60)?;
    let _room = cx.room(m as u64 * 40)?;
    let mut best = vec![i64::MAX; m as usize];
    best[0] = 0;
    let mut heap = std::collections::BinaryHeap::from([std::cmp::Reverse((0i64, 0usize))]);
    while let Some(std::cmp::Reverse((n, r))) = heap.pop() {
        if n > best[r] { continue }
        for x in &v[1..] {
            let (t, q) = (n + x, ((n + x) % m) as usize);
            if t < best[q] { best[q] = t; heap.push(std::cmp::Reverse((t, q))) }
        }
    }
    Ok(best)
}
pub fn is_sizes(e: &Expr) -> bool {
    e.is_list() && (2..=20).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).and_then(|x| x.as_i64()).is_some_and(|n| n > 0))
}
fn sizes(cx: &mut Cx, e: &Expr) -> R<Vec<i64>> {
    let mut v: Vec<i64> = (0..e.len()).filter_map(|k| e.at(k)?.as_i64()).collect();
    v.sort_unstable();
    v.dedup();
    if v[0] > 2_000_000 || v[v.len() - 1] > 1_000_000_000_000 { return cx.refuse(No::Unsupported, "The smallest number may be up to 2,000,000 here") }
    Ok(v)
}
pub fn frobenius(cx: &mut Cx, a: &[Expr]) -> R {
    let v = sizes(cx, &a[0])?;
    let g = v.iter().fold(0, |g, x| i(g).gcd(&i(*x)).to_i64().unwrap_or(1));
    if g > 1 { cx.note(say!("All of these are multiples of {g}, so no number between the multiples of {g} can ever be made", g = Expr::from(g))); return done(Expr::sym("Infinity")) }
    if v[0] == 1 { cx.note("With 1 every number can be made, so not even 1 is missing"); return done(Expr::from(-1)) }
    let n = reach(cx, &v)?.into_iter().max().unwrap_or(0) - v[0];
    done(Expr::from(n))
}
pub fn unreachable(cx: &mut Cx, a: &[Expr]) -> R {
    let v = sizes(cx, &a[0])?;
    let g = v.iter().fold(0, |g, x| i(g).gcd(&i(*x)).to_i64().unwrap_or(1));
    let names = listed(&v.iter().map(|x| x.to_string()).collect::<Vec<_>>());
    if g > 1 { return findings("UnreachableAmounts", a, format!("There is no largest one: {names} are all multiples of {g}, so no other number can ever be made from them"), vec![("Common divisor", Expr::from(g))]) }
    if v[0] == 1 { return findings("UnreachableAmounts", a, "Every amount can be made, because 1 is among the numbers".into(), vec![("How many cannot be made", Expr::from(0))]) }
    let best = reach(cx, &v)?;
    let m = v[0];
    let n = best.iter().max().unwrap_or(&0) - m;
    let many: i64 = best.iter().map(|x| x / m).sum();
    let mut rest = vec![("Largest that cannot be made", Expr::from(n)), ("How many cannot be made", Expr::from(many))];
    if many <= 100 { rest.push(("All of them", Expr::ints((1..=n).filter(|t| *t < best[(*t % m) as usize]).collect()))) }
    findings("UnreachableAmounts", a, format!("{n} is the largest whole number that cannot be made by adding {names}, each as often as you like. Every larger one can"), rest)
}
