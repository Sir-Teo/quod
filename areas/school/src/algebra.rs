//! Formulas and equations: putting in, functions of functions, division, expansions, and two equations at once.
use crate::tool::*;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

fn eq(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Equal", vec![a.clone(), b.clone()])
}
fn polynomial(cx: &mut Cx, f: &Expr, x: &Expr) -> R<()> {
    if yes(cx, "PolynomialQ[ff, xx]", &[("ff", f), ("xx", x)]) { Ok(()) } else { cx.refuse(No::Input, say!("{f} is no polynomial in {x}", f, x)) }
}
/// The coefficients of a polynomial, that of x^0 first.
fn coefficients(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Vec<Expr>> {
    polynomial(cx, f, x)?;
    let c = ask(cx, "CoefficientList[ff, xx]", &[("ff", f), ("xx", x)])?.args().to_vec();
    Ok(if c.is_empty() { vec![Expr::from(0)] } else { c })
}
/// a, b and c of a x^2 + b x + c = 0
fn quadratic(cx: &mut Cx, e: &Expr, x: &Expr) -> R<[Expr; 3]> {
    let x = letter(e, x);
    let f = match e.args_of("Equal") { Some([a, b]) => ask(cx, "Expand[aa - bb]", &[("aa", a), ("bb", b)])?, _ => e.clone() };
    match <[Expr; 3]>::try_from(coefficients(cx, &f, &x)?) {
        Ok([c, b, a]) => Ok([a, b, c]),
        Err(_) => cx.refuse(No::Input, say!("{e} is no quadratic equation: the highest power has to be the square", e)),
    }
}
/// An equation solved as pupils learn it first: everything on one side, into factors, and each factor is 0.
pub fn by_factors(cx: &mut Cx, a: &[Expr]) -> R {
    let x = letter(&a[0], &a[1]);
    let f = match a[0].args_of("Equal") { Some([l, r]) => ask(cx, "Expand[aa - bb]", &[("aa", l), ("bb", r)])?, _ => ask(cx, "Expand[ee]", &[("ee", &a[0])])? };
    let zero = eq(&f, &Expr::from(0));
    if !yes(cx, "PolynomialQ[ff, xx]", &[("ff", &f), ("xx", &x)]) || !f.contains(&x) {
        return cx.refuse(No::Input, say!("This works for an equation with powers of one letter, and {e} is not one", e = a[0]));
    }
    if zero != a[0] {
        cx.step("OneSide", a[0].clone(), zero.clone());
    }
    let g = ask(cx, "Factor[ff]", &[("ff", &f)])?;
    let factors: Vec<Expr> = g.args_of("Times").map_or(vec![g.clone()], <[Expr]>::to_vec).into_iter().map(|p| p.args_of("Power").map_or(p.clone(), |q| q[0].clone())).filter(|p| p.contains(&x)).collect();
    if coefficients(cx, &f, &x)?.len() > 2 && factors.len() < 2 && factors[0] == g {
        return cx.refuse(No::Unsupported, say!("{f} has no factors with whole numbers. Complete the square, or use the quadratic formula", f));
    }
    cx.step("IntoFactors", zero, eq(&g, &Expr::from(0)));
    let mut out: Vec<Expr> = vec![];
    for p in factors {
        let e = eq(&p, &Expr::from(0));
        let v = roots(cx, &e, &x)?;
        if v.is_empty() {
            cx.note(say!("The factor {p} is 0 for no real number", p));
        } else {
            cx.step("FactorIsZero", e, Expr::list(v.iter().map(|v| eq(&x, v)).collect()));
        }
        out.extend(v);
    }
    let v = ask(cx, "Sort[vv]", &[("vv", &Expr::list(out))])?;
    Ok(Out::Done(Expr::list(v.args().iter().map(|r| Expr::list(vec![Expr::call("Rule", vec![x.clone(), r.clone()])])).collect())))
}
pub fn substitute(cx: &mut Cx, a: &[Expr]) -> R {
    let mut e = side(&a[0]).unwrap_or(a[0].clone());
    for r in a[1].args() {
        let [x, v] = r.args() else { continue };
        if !e.contains(x) {
            return cx.refuse(No::Input, say!("There is no {x} in {e}", x, e = a[0]));
        }
        e = at(&e, x, v);
    }
    let v = cx.value(&e)?;
    cx.step("PutIn", a[0].clone(), e.clone());
    cx.step("WorkedOut", e, v.clone());
    Ok(Out::Done(v))
}
// ---------- functions with names ----------
struct Names<'a>(&'a [Expr]);
impl Names<'_> {
    fn of(&self, n: &str) -> Option<(Expr, Expr)> {
        self.0.iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].head_name() == Some(n)).map(|r| (r[0].args()[0].clone(), r[1].clone()))
    }
}
/// f(...) of what stands inside; `g` in fg(3) goes first.
fn chain(cx: &mut Cx, names: &Names, t: &str) -> R<Expr> {
    let bad = |cx: &mut Cx| cx.refuse(No::Input, say!("{t} could not be read. Write fg(3), f(g(x)), f^-1(5) or f'(2)", t = t.to_string()));
    let (head, inside) = match t.split_once('(').and_then(|(h, r)| Some((h, r.strip_suffix(')')?))) { Some(x) => x, None => return bad(cx) };
    let mut v = if inside.contains('(') && inside.starts_with(|c: char| c.is_ascii_lowercase()) && names.of(&inside[..1]).is_some() {
        chain(cx, names, inside)?
    } else {
        match quod_expr::parse_math(inside) { Ok(e) if crate::read::is_curve(&e) => e, _ => return bad(cx) }
    };
    // From the right: each letter with what is written behind it
    let head = head.replace("⁻¹", "^-1").replace('∘', "");
    let mut marks: Vec<(char, String)> = vec![];
    for c in head.chars() {
        match marks.last_mut() { _ if c.is_ascii_lowercase() => marks.push((c, String::new())), Some(m) => m.1.push(c), None => return bad(cx) }
    }
    if let [.., (f, _), (g, _)] = &marks[..] {
        cx.note(say!("In {f}{g} the function {g} goes first", f = f.to_string(), g = g.to_string()));
    }
    for (n, mark) in marks.into_iter().rev() {
        let Some((x, f)) = names.of(&n.to_string()) else { return cx.refuse(No::Input, say!("Nothing was said about the function {n}", n = n.to_string())) };
        let from = v.clone();
        v = match &mark[..] {
            "" => { let g = at(&f, &x, &v); let r = ask(cx, "Expand[gg]", &[("gg", &g)])?; cx.step("Apply", g, r.clone()); r }
            m if m.chars().all(|c| c == '\'') => {
                let d = ask(cx, "D[ff, {xx, nn}]", &[("ff", &f), ("xx", &x), ("nn", &Expr::from(m.len() as i64))])?;
                cx.step("Differentiate", f, d.clone());
                let g = at(&d, &x, &v);
                let r = cx.value(&g)?;
                cx.step("Apply", g, r.clone());
                r
            }
            "^-1" => {
                // One solution for this value is not enough: x^2 = 0 has one, and x^2 has no inverse
                match crate::curves::once(cx, &f, &x)? {
                    Some(false) => return cx.refuse(No::Undefined, say!("The function {f} takes some values more than once, so it has no inverse without a smaller domain", f)),
                    None => return cx.refuse(No::Unsupported, say!("Whether {f} takes each value only once could not be decided", f)),
                    Some(true) => {}
                }
                // Another letter for the input, as the value may have an x in it
                let t = Expr::sym("t$");
                let s = roots(cx, &eq(&at(&f, &x, &t), &from), &t)?;
                let [one] = &s[..] else { return cx.refuse(No::Undefined, say!("The function {f} never has the value {v}", f, v = from)) };
                let r = ask(cx, "Simplify[ee]", &[("ee", one)])?;
                cx.step("SolveForInput", eq(&at(&f, &x, &put("y", &[])), &from), eq(&put("y", &[]), &r));
                r
            }
            _ => return bad(cx),
        };
    }
    Ok(v)
}
pub fn work_out(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[1].as_str().unwrap_or("").to_string();
    let names = Names(a[0].args());
    let Some((l, r)) = t.split_once('=') else { return chain(cx, &names, &t).map(Out::Done) };
    let l = chain(cx, &names, l)?;
    let r = if r.contains('(') && names.of(&r[..1]).is_some() { chain(cx, &names, r)? } else {
        match quod_expr::parse_math(r) { Ok(e) if crate::read::is_curve(&e) => e, _ => return cx.refuse(No::Input, "The right side of this equation could not be read") }
    };
    let e = eq(&l, &r);
    let x = only(&e, "x");
    let v = roots(cx, &e, &x)?;
    cx.step("SolveThis", e, Expr::list(v.iter().map(|v| eq(&x, v)).collect()));
    Ok(Out::Done(Expr::list(v)))
}
// ---------- division ----------
pub fn remainder(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (side(&a[0]).unwrap_or(a[0].clone()), side(&a[1]).unwrap_or(a[1].clone()));
    let x = letter(&p, &a[2]);
    polynomial(cx, &p, &x)?;
    let c = coefficients(cx, &q, &x)?;
    let r = ask(cx, "PolynomialRemainder[pp, qq, xx]", &[("pp", &p), ("qq", &q), ("xx", &x)])?;
    if let [b, m] = &c[..] {
        let z = ask(cx, "-bb/mm", &[("bb", b), ("mm", m)])?;
        cx.step("ZeroOfDivisor", eq(&q, &Expr::from(0)), eq(&x, &z));
        cx.step("RemainderTheorem", at(&p, &x, &z), r.clone());
    } else {
        let w = ask(cx, "PolynomialQuotient[pp, qq, xx]", &[("pp", &p), ("qq", &q), ("xx", &x)])?;
        cx.step("DivideOut", Expr::call("Times", vec![p.clone(), Expr::call("Power", vec![q.clone(), Expr::from(-1)])]), w);
    }
    Ok(Out::Done(r))
}
/// Written division: the leading terms give a term of the quotient, and what it makes is taken away.
pub fn long_division(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (side(&a[0]).unwrap_or(a[0].clone()), side(&a[1]).unwrap_or(a[1].clone()));
    let x = letter(&p, &a[2]);
    let (mut rest, d) = (coefficients(cx, &p, &x)?, coefficients(cx, &q, &x)?);
    let lead = d[d.len() - 1].clone();
    if lead.is_int(0) {
        return cx.refuse(No::Undefined, "Nothing can be divided by 0");
    }
    cx.spend((rest.len() * d.len() * 200) as u64)?;
    let poly = |c: &[Expr]| Expr::call("Plus", c.iter().enumerate().filter(|(_, c)| !c.is_int(0)).map(|(k, c)| match k { 0 => c.clone(), 1 => Expr::call("Times", vec![c.clone(), x.clone()]), _ => put("cc xx^kk", &[("cc", c), ("xx", &x), ("kk", &Expr::from(k as i64))]) }).collect());
    let mut quotient = vec![Expr::from(0); (rest.len() + 1).saturating_sub(d.len()).max(1)];
    while rest.len() >= d.len() {
        let k = rest.len() - d.len();
        let c = ask(cx, "rr/dd", &[("rr", &rest[rest.len() - 1]), ("dd", &lead)])?;
        if !c.is_int(0) {
            let from = cx.value(&poly(&rest))?;
            for (j, e) in d.iter().enumerate() {
                rest[k + j] = ask(cx, "Simplify[rr - cc dd]", &[("rr", &rest[k + j]), ("cc", &c), ("dd", e)])?;
            }
            let mut term = vec![Expr::from(0); k];
            term.push(c.clone());
            let (term, left) = (cx.value(&poly(&term))?, cx.value(&poly(&rest))?);
            cx.step("DivideLeading", Expr::call("Plus", vec![from, Expr::call("Times", vec![Expr::from(-1), term, q.clone()])]), left);
        }
        quotient[k] = c;
        rest.pop();
    }
    let (w, r) = (cx.value(&poly(&quotient))?, cx.value(&poly(&rest))?);
    Ok(Out::Done(rules(vec![("Quotient", w), ("Remainder", r)])))
}
pub fn is_factor(cx: &mut Cx, a: &[Expr]) -> R {
    let Out::Done(r) = remainder(cx, &[a[1].clone(), a[0].clone(), a[2].clone()])? else { return Ok(Out::Same) };
    let zero = ask(cx, "Expand[rr]", &[("rr", &r)])?.is_int(0);
    if zero {
        cx.note(say!("The remainder is 0, so {q} is a factor", q = a[0]));
    } else if r.variables().is_empty() {
        cx.note(say!("The remainder is {r} and not 0, so {q} is no factor", r, q = a[0]));
    } else {
        return cx.refuse(No::Input, say!("The remainder is {r}. Whether that is 0 depends on the letters in it", r));
    }
    Ok(Out::Done(Expr::bool(zero)))
}
pub fn by_theorem(cx: &mut Cx, a: &[Expr]) -> R {
    let p = side(&a[0]).unwrap_or(match a[0].args_of("Equal") { Some([l, r]) => ask(cx, "Expand[ll - rr]", &[("ll", l), ("rr", r)])?, _ => a[0].clone() });
    let x = letter(&p, &a[1]);
    let c = coefficients(cx, &p, &x)?;
    let (Some(last), Some(_)) = (c[0].as_i64(), c.iter().map(Expr::as_int).collect::<Option<Vec<_>>>()) else { return cx.refuse(No::Input, "The factor theorem is tried here with whole numbers as coefficients") };
    if c.len() < 3 || last == 0 || last.unsigned_abs() > 1_000_000 {
        return cx.refuse(No::Input, "This needs a polynomial of degree 2 or more that is not 0 for 0. Take out common factors first");
    }
    let mut tried = 0;
    let found = (1..=last.abs()).filter(|d| last % d == 0).flat_map(|d| [d, -d]).find_map(|d| {
        tried += 1;
        let v = match cx.value(&at(&p, &x, &Expr::from(d))) { Ok(v) => v, Err(e) => return Some(Err(e)) };
        if tried < 7 || v.is_int(0) {
            cx.step("TryDivisor", at(&p, &x, &Expr::from(d)), v.clone());
        }
        v.is_int(0).then_some(Ok(d))
    }).transpose()?;
    let all = ask(cx, "Factor[pp]", &[("pp", &p)])?;
    match found {
        None => cx.note(say!("No divisor of {last} makes it 0, so there is no factor {x} - a with a whole number a", last, x)),
        Some(d) => {
            let q = ask(cx, "xx - dd", &[("xx", &x), ("dd", &Expr::from(d))])?;
            let w = ask(cx, "PolynomialQuotient[pp, qq, xx]", &[("pp", &p), ("qq", &q), ("xx", &x)])?;
            cx.step("DivideByFactor", p.clone(), Expr::call("Times", vec![q, w]));
            cx.step("FactorRest", p, all.clone());
        }
    }
    Ok(Out::Done(all))
}
pub fn partial(cx: &mut Cx, a: &[Expr]) -> R {
    let f = side(&a[0]).unwrap_or(a[0].clone());
    let x = letter(&f, &a[1]);
    let with = [("ff", &f), ("xx", &x)];
    let (p, q) = (ask(cx, "Numerator[Together[ff]]", &with)?, ask(cx, "Denominator[Together[ff]]", &with)?);
    polynomial(cx, &p, &x)?;
    let n = coefficients(cx, &q, &x)?.len();
    if n < 2 {
        return cx.refuse(No::Input, say!("There is no {x} below the line, so there is nothing to split", x));
    }
    let v = ask(cx, "Apart[ff, xx]", &with)?;
    let g = ask(cx, "Factor[qq]", &[("qq", &q)])?;
    // Together has factored it already, so the step starts from what was typed
    let typed = ask(cx, "Denominator[ff]", &with)?;
    if g != typed && typed.contains(&x) {
        cx.step("FactorBelow", typed, g);
    }
    let high = coefficients(cx, &p, &x)?.len();
    if high >= n {
        let whole = ask(cx, "PolynomialQuotient[pp, qq, xx]", &[("pp", &p), ("qq", &q), ("xx", &x)])?;
        cx.step("TopHeavy", f.clone(), whole);
    }
    // Different linear factors: cover one up and put its zero into the rest
    let zeros = roots(cx, &eq(&q, &Expr::from(0)), &x)?;
    if zeros.len() == n - 1 {
        let d = ask(cx, "D[qq, xx]", &[("qq", &q), ("xx", &x)])?;
        for z in &zeros {
            let r = ask(cx, "Simplify[nn/dd]", &[("nn", &at(&p, &x, z)), ("dd", &at(&d, &x, z))])?;
            let part = ask(cx, "rr/(xx - zz)", &[("rr", &r), ("xx", &x), ("zz", z)])?;
            cx.step("CoverUp", eq(&x, z), part);
        }
    }
    Ok(Out::Done(v))
}
pub fn both_parts(cx: &mut Cx, a: &[Expr]) -> R {
    let with = [("pp", &a[0]), ("qq", &a[1]), ("xx", &a[2])];
    polynomial(cx, &a[0], &a[2])?;
    polynomial(cx, &a[1], &a[2])?;
    if yes(cx, "qq == 0", &with) {
        return cx.refuse(No::Undefined, "Nothing can be divided by 0");
    }
    Ok(Out::Eval(put("{PolynomialQuotient[pp, qq, xx], PolynomialRemainder[pp, qq, xx]}", &with)))
}
// ---------- expansions ----------
/// c (p + q)^n with a number p, q = k x^m and any fraction n
pub fn binomial(cx: &mut Cx, a: &[Expr]) -> R {
    let f = side(&a[0]).unwrap_or(a[0].clone());
    let x = letter(&f, &a[2]);
    let no = |cx: &mut Cx| cx.refuse(No::Input, say!("{f} is not a power of a sum of two terms, such as (1 + 2 x)^5", f));
    let (mut c, mut base) = (vec![], None);
    for e in f.args_of("Times").map_or(vec![f.clone()], <[Expr]>::to_vec) {
        let (b, n) = match (e.args_of("Power"), e.args_of("Sqrt")) { (Some([b, n]), _) => (b.clone(), n.clone()), (_, Some([b])) => (b.clone(), Expr::frac(1, 2)), _ => (e.clone(), Expr::from(1)) };
        if b.args_of("Plus").is_some_and(|p| p.len() == 2) && base.is_none() && n.as_rat().is_some() { base = Some((b, n)) } else { c.push(e) }
    }
    let Some((b, n)) = base else { return no(cx) };
    let (p, q) = match b.args() { [p, q] if p.contains(&x) && !q.contains(&x) => (q.clone(), p.clone()), [p, q] => (p.clone(), q.clone()), _ => return no(cx) };
    let c = cx.value(&Expr::call("Times", c))?;
    let Some(r) = n.as_rat() else { return no(cx) };
    if !q.contains(&x) || c.contains(&x) || !ask(cx, "Exponent[qq, xx]", &[("qq", &q), ("xx", &x)])?.as_i64().is_some_and(|m| m > 0) || ask(cx, "Expand[qq]", &[("qq", &q)])?.head_name() == Some("Plus") {
        return no(cx);
    }
    let step = ask(cx, "Exponent[qq, xx]", &[("qq", &q), ("xx", &x)])?.as_i64().unwrap_or(1);
    if a[1].is_int(0) && !(r.is_int() && !r.is_neg()) {
        cx.note("Only the first four terms are given, as no number of terms was named");
    }
    let whole = if r.is_int() && !r.is_neg() { r.num().to_i64().filter(|n| *n < 200) } else { None };
    if r.is_int() && !r.is_neg() && whole.is_none() {
        return cx.refuse(No::Input, "This would have more than 200 terms. Ask for the first few of them");
    }
    // So many terms, or up to a power
    let last = match &a[1] {
        e if e.is_int(0) => whole.unwrap_or(3),
        e => match e.as_i64() { Some(k) => k - 1, None => e.args_of("Power").and_then(|p| p[1].as_i64()).unwrap_or(1) / step },
    }.min(whole.unwrap_or(i64::MAX));
    if last > 200 {
        return cx.refuse(No::Input, "Ask for at most 200 terms");
    }
    cx.step("BinomialFormula", f.clone(), put("Sum[Binomial[nn, k] pp^(nn - k) qq^k, k]", &[("nn", &n), ("pp", &p), ("qq", &q)]));
    if whole.is_none() {
        if yes(cx, "pp == 0", &[("pp", &p)]) || !yes(cx, "pp > 0", &[("pp", &p)]) && !r.is_int() {
            return cx.refuse(No::Undefined, "The number in front has to be above 0 for a power like this");
        }
        let small = ask(cx, "Simplify[qq/pp]", &[("qq", &q), ("pp", &p)])?;
        cx.need(put("Abs[ss] < 1", &[("ss", &small)]))?;
        cx.note("The full expansion never ends. These are its first terms, and it is right only where the condition holds");
    }
    let mut terms = vec![];
    for k in 0..=last {
        let with = [("cc", &c), ("nn", &n), ("pp", &p), ("qq", &q), ("kk", &Expr::from(k))];
        // x^0 would bring the condition that x is not 0
        let text = if k == 0 { "cc pp^nn" } else { "cc Binomial[nn, kk] pp^(nn - kk) qq^kk" };
        let t = ask(cx, text, &with)?;
        if last < 9 {
            cx.step("BinomialTerm", put(text, &with), t.clone());
        }
        terms.push(t);
    }
    Ok(Out::Done(cx.value(&Expr::call("Plus", terms))?))
}
/// Logarithm of a product, a quotient, a power: as sums of logarithms.
pub fn spread(cx: &mut Cx, a: &[Expr]) -> R {
    let f = a[0].clone();
    let mut parts = vec![];
    f.visit(&mut |t| {
        if let Some([u]) = t.args_of("Log") {
            u.visit(&mut |v| {
                let v = v.args_of("Power").map_or(v.clone(), |p| p[0].clone());
                let product = v.head_name() == Some("Times");
                if !product && !v.variables().is_empty() && !parts.contains(&v) {
                    parts.push(v);
                }
                product
            });
        }
        true
    });
    fn open(u: &Expr) -> Expr {
        let log = |u: &Expr| Expr::call("Log", vec![u.clone()]);
        match (u.args_of("Times"), u.args_of("Power"), u.args_of("Sqrt")) {
            (Some(v), _, _) => Expr::call("Plus", v.iter().map(open).collect()),
            (_, Some([b, n]), _) => Expr::call("Times", vec![n.clone(), open(b)]),
            (_, _, Some([b])) => Expr::call("Times", vec![Expr::frac(1, 2), open(b)]),
            _ => log(u),
        }
    }
    let v = f.rebuild_with(&|_| None, &mut |t| match t.args_of("Log") { Some([u]) => open(u), _ => t });
    let v = cx.value(&v)?;
    if v != f {
        for p in parts {
            cx.need(put("pp > 0", &[("pp", &p)]))?;
        }
    } else {
        cx.note("There is no product, quotient or power inside this logarithm. The logarithm of a sum cannot be split");
    }
    cx.step("LogRules", f, v.clone());
    Ok(Out::Done(v))
}
/// 2 log x + log y as log(x^2 y).
pub fn join(cx: &mut Cx, a: &[Expr]) -> R {
    let f = &a[0];
    let terms = f.args_of("Plus").map_or(vec![f.clone()], <[Expr]>::to_vec);
    let (mut base, mut product, mut parts): (Option<Option<Expr>>, Vec<Expr>, Vec<Expr>) = (None, vec![], vec![]);
    for t in terms {
        let all = t.args_of("Times").map_or(vec![t.clone()], <[Expr]>::to_vec);
        // Log[b, x] is Log[x]/Log[b] for the kernel
        let below = |e: &Expr| e.args_of("Power").filter(|p| p[1].is_int(-1) && p[0].variables().is_empty()).and_then(|p| p[0].args_of("Log").map(|b| b[0].clone()));
        let b = all.iter().find_map(below);
        let logs: Vec<&Expr> = all.iter().filter(|e| e.head_name() == Some("Log")).collect();
        let [log] = &logs[..] else { return cx.refuse(No::Input, "Every part has to be a number times one logarithm, such as 2 log(x) + log(y)") };
        if *base.get_or_insert(b.clone()) != b {
            return cx.refuse(No::Input, "Logarithms with different bases do not join into one");
        }
        let n = Expr::call("Times", all.iter().filter(|e| *e != *log && below(e).is_none()).cloned().collect());
        let u = log.args()[0].clone();
        if !u.variables().is_empty() && !parts.contains(&u) {
            parts.push(u.clone());
        }
        product.push(Expr::call("Power", vec![u, n]));
    }
    let v = cx.value(&Expr::call("Times", product))?;
    for p in parts {
        cx.need(put("pp > 0", &[("pp", &p)]))?;
    }
    let v = match base.flatten() { Some(b) => Expr::call("Log", vec![b, v]), None => Expr::call("Log", vec![v]) };
    cx.step("LogRules", f.clone(), v.clone());
    Ok(Out::Done(v))
}
pub fn square(cx: &mut Cx, a: &[Expr]) -> R {
    let f = side(&a[0]).unwrap_or(a[0].clone());
    let x = letter(&f, &a[1]);
    let [p, q, r] = quadratic(cx, &f, &x)?;
    let with = [("aa", &p), ("bb", &q), ("cc", &r), ("xx", &x)];
    let (h, k) = (ask(cx, "bb/(2 aa)", &with)?, ask(cx, "Simplify[cc - bb^2/(4 aa)]", &with)?);
    if !p.is_int(1) {
        let out = ask(cx, "aa (xx^2 + xx bb/aa) + cc", &with)?;
        cx.step("TakeOutFactor", f.clone(), out);
    }
    let middle = ask(cx, "bb/aa", &with)?;
    cx.step("HalfTheMiddle", middle, h.clone());
    let v = ask(cx, "aa (xx + hh)^2 + kk", &[with[0], with[3], ("hh", &h), ("kk", &k)])?;
    cx.step("AddAndTakeAway", f, v.clone());
    Ok(Out::Done(v))
}
/// "in the form ...": one wave, or one square.
pub fn in_form(cx: &mut Cx, a: &[Expr]) -> R {
    if a[1].as_str().is_some_and(|t| t.starts_with('R')) { crate::curves::harmonic(cx, a) } else { square(cx, &[a[0].clone(), a[2].clone()]) }
}
pub fn horner(cx: &mut Cx, a: &[Expr]) -> R {
    let x = only(&a[0], "x");
    let c = coefficients(cx, &a[0], &x)?;
    let e = c.iter().rev().fold(Expr::from(0), |s, c| {
        if s.is_int(0) { return c.clone() }
        let m = if s.is_int(1) { x.clone() } else { Expr::call("Times", vec![x.clone(), s]) };
        if c.is_int(0) { m } else { Expr::call("Plus", vec![c.clone(), m]) }
    });
    Ok(Out::Eval(e))
}
// ---------- quadratics ----------
/// How many real solutions there are: for a quadratic by the discriminant, for others by finding them.
pub fn nature(cx: &mut Cx, a: &[Expr]) -> R {
    let x = letter(&a[0], &a[1]);
    let e = if a[0].args_of("Equal").is_some() { a[0].clone() } else { eq(&a[0], &Expr::from(0)) };
    let f = ask(cx, "Expand[ll - rr]", &[("ll", &e.args()[0]), ("rr", &e.args()[1])])?;
    let two = yes(cx, "PolynomialQ[ff, xx]", &[("ff", &f), ("xx", &x)]) && ask(cx, "Exponent[ff, xx]", &[("ff", &f), ("xx", &x)])?.is_int(2);
    if !two {
        let v = roots(cx, &e, &x)?;
        if v.iter().any(|r| r.contains(&put("C[1]", &[]))) {
            return Ok(Out::Done(Expr::str("infinitely many real solutions")));
        }
        cx.step("SolveThis", e, Expr::list(v.iter().map(|v| eq(&x, v)).collect()));
        return Ok(Out::Done(Expr::str(match v.len() { 0 => "no real solution".into(), 1 => "one real solution".into(), n => format!("{n} different real solutions") })));
    }
    let [p, q, r] = quadratic(cx, &f, &x)?;
    let with = [("aa", &p), ("bb", &q), ("cc", &r)];
    let d = ask(cx, "bb^2 - 4 aa cc", &with)?;
    cx.step("Discriminant", put("bb^2 - 4 aa cc", &with), d.clone());
    let Some(s) = size(cx, &d)? else { return cx.refuse(No::Input, say!("The discriminant is {d}. How many solutions there are depends on its sign", d)) };
    cx.note(say!("The discriminant is {d}", d));
    Ok(Out::Done(Expr::str(if d.is_int(0) { "one real solution, which counts twice" } else if s > 0.0 { "two different real solutions" } else { "no real solution, but two complex ones" })))
}
pub fn vieta(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q, r] = quadratic(cx, &a[0], &a[1])?;
    let with = [("aa", &p), ("bb", &q), ("cc", &r)];
    let (s, t) = (ask(cx, "-bb/aa", &with)?, ask(cx, "cc/aa", &with)?);
    cx.step("SumOfRoots", put("-bb/aa", &with), s.clone());
    cx.step("ProductOfRoots", put("cc/aa", &with), t.clone());
    Ok(Out::Eval(rules(vec![("Sum of the roots", s), ("Product of the roots", t)])))
}
pub fn from_roots(cx: &mut Cx, a: &[Expr]) -> R {
    let with = [("pp", &a[0]), ("qq", &a[1]), ("xx", &Expr::sym("x"))];
    let v = ask(cx, "Expand[(xx - pp) (xx - qq)]", &with)?;
    cx.step("FactorsFromRoots", put("(xx - pp) (xx - qq)", &with), v.clone());
    cx.note("Any multiple of this equation has the same roots");
    Ok(Out::Eval(eq(&v, &Expr::from(0))))
}
/// The polynomial through points, after Lagrange.
pub fn through(cx: &mut Cx, a: &[Expr]) -> R {
    let p: Vec<[Expr; 2]> = a[0].args().iter().enumerate().map(|(k, p)| if p.is_list() && p.len() == 2 { [p.args()[0].clone(), p.args()[1].clone()] } else { [Expr::from(k as i64 + 1), p.clone()] }).collect();
    if p.is_empty() || p.iter().any(|p| p.iter().any(|e| e.is_list() || e.as_str().is_some())) {
        return cx.refuse(No::Input, "Give points such as {{0, 1}, {1, 2}, {2, 5}}");
    }
    cx.spend((p.len() * p.len() * p.len()) as u64 * 200)?;
    let mut sum = vec![];
    for (j, [u, v]) in p.iter().enumerate() {
        let mut t = vec![v.clone()];
        for (_, [w, _]) in p.iter().enumerate().filter(|(k, _)| *k != j) {
            if yes(cx, "uu == ww", &[("uu", u), ("ww", w)]) {
                return cx.refuse(No::Undefined, say!("Two of the points have the same first number {u}, and a function has one value there", u));
            }
            t.push(put("(xx - ww)/(uu - ww)", &[("xx", &a[1]), ("uu", u), ("ww", w)]));
        }
        sum.push(Expr::call("Times", t));
    }
    let v = ask(cx, "Expand[ss]", &[("ss", &Expr::call("Plus", sum))])?;
    if a[1].as_sym().is_some() {
        for [u, w] in p.iter().take(6) {
            cx.step("GoesThrough", at(&v, &a[1], u), w.clone());
        }
    }
    Ok(Out::Done(v))
}
/// The one parabola through three points.
pub fn parabola(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].len() != 3 {
        return cx.refuse(No::Input, "A parabola is settled by exactly three points");
    }
    let x = Expr::sym("x");
    let Out::Done(v) = through(cx, &[a[0].clone(), x.clone()])? else { return Ok(Out::Same) };
    if !ask(cx, "Exponent[vv, xx]", &[("vv", &v), ("xx", &x)])?.is_int(2) {
        return cx.refuse(No::Undefined, "These three points lie on a straight line, so there is no parabola through them");
    }
    Ok(Out::Done(eq(&Expr::sym("y"), &v)))
}
// ---------- points, lines, vectors ----------
fn whole(e: &Expr) -> [Expr; 2] {
    match e.args_of("Equal") { Some([a, b]) => [a.clone(), b.clone()], _ => [Expr::sym("y"), e.clone()] }
}
pub fn lies_on(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (Expr::sym("x"), Expr::sym("y"));
    let [l, r] = whole(&a[1]).map(|e| at(&at(&e, &x, &a[0].args()[0]), &y, &a[0].args()[1]));
    let (p, q) = (cx.value(&l)?, cx.value(&r)?);
    cx.step("LeftSide", l, p.clone());
    cx.step("RightSide", r, q.clone());
    match cx.decide(&eq(&p, &q)) {
        Some(b) => Ok(Out::Done(Expr::bool(b))),
        None => cx.refuse(No::Input, say!("Whether {p} equals {q} depends on the letters in them", p, q)),
    }
}
/// The letter in a point or a curve, so that the point lies on it.
pub fn missing(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (Expr::sym("x"), Expr::sym("y"));
    let k = &a[0];
    if *k == x || *k == y || !a[1].contains(k) && !a[2].contains(k) {
        return cx.refuse(No::Input, say!("The letter {k} has to stand in the point or in the curve, and x and y are taken", k));
    }
    let [l, r] = whole(&a[2]).map(|e| at(&at(&e, &x, &a[1].args()[0]), &y, &a[1].args()[1]));
    let e = eq(&l, &r);
    let v = roots(cx, &e, k)?;
    cx.step("PutIn", a[2].clone(), e);
    if v.is_empty() {
        return cx.refuse(No::Undefined, say!("There is no such real number {k}", k));
    }
    Ok(Out::Done(Expr::list(v.iter().map(|v| eq(k, v)).collect())))
}
pub fn line_through(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (a[0].args(), a[1].args());
    let with = [("pp", &p[0]), ("qq", &p[1]), ("rr", &q[0]), ("ss", &q[1])];
    if yes(cx, "pp == rr", &with) {
        if yes(cx, "qq == ss", &with) {
            return cx.refuse(No::Undefined, "The two points are the same, so many lines go through them");
        }
        return Ok(Out::Done(eq(&Expr::sym("x"), &p[0])));
    }
    let m = ask(cx, "(ss - qq)/(rr - pp)", &with)?;
    cx.step("SlopeOfLine", put("(ss - qq)/(rr - pp)", &with), m.clone());
    let e = ask(cx, "Expand[mm (x - pp) + qq]", &[("mm", &m), with[0], with[1]])?;
    let e = eq(&Expr::sym("y"), &e);
    cx.step("LineFromSlope", put("y - qq == mm (x - pp)", &[("mm", &m), with[0], with[1]]), e.clone());
    Ok(Out::Done(e))
}
pub fn slope(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (a[0].args(), a[1].args());
    let with = [("pp", &p[0]), ("qq", &p[1]), ("rr", &q[0]), ("ss", &q[1])];
    if yes(cx, "pp == rr", &with) {
        return cx.refuse(No::Undefined, "The line through these points stands upright, or they are the same, so there is no slope");
    }
    let m = ask(cx, "(ss - qq)/(rr - pp)", &with)?;
    cx.step("SlopeOfLine", put("(ss - qq)/(rr - pp)", &with), m.clone());
    Ok(Out::Done(m))
}
pub fn crossings(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (Expr::sym("x"), Expr::sym("y"));
    let [l, r] = whole(&a[0]);
    let which = a[1].as_str().unwrap_or("both");
    if a[0].variables().iter().any(|v| *v != x && *v != y) {
        return cx.refuse(No::Input, "The curve has to be written with x and y");
    }
    let mut out = vec![];
    for (axis, zero, z) in [("x", &y, &x), ("y", &x, &y)] {
        if which != "both" && which != axis {
            continue;
        }
        let e = cx.value(&eq(&at(&l, zero, &Expr::from(0)), &at(&r, zero, &Expr::from(0))))?;
        if e.is_sym("True") {
            return cx.refuse(No::Undefined, "The curve is this axis itself");
        }
        let v = if e.is_sym("False") || e.any(&mut |t| t.is_sym("ComplexInfinity") || t.is_sym("Indeterminate")) { vec![] } else { roots(cx, &e, z)? };
        cx.step(if axis == "x" { "SetYToZero" } else { "SetXToZero" }, e, Expr::list(v.iter().map(|v| eq(z, v)).collect()));
        let name = if axis == "x" { "Crossing with the x-axis" } else { "Crossing with the y-axis" };
        if v.is_empty() {
            out.push((if axis == "x" { "Meets the x-axis" } else { "Meets the y-axis" }, Expr::str("nowhere")));
        }
        out.extend(v.into_iter().map(|v| (name, if axis == "x" { spot(v, Expr::from(0)) } else { spot(Expr::from(0), v) })));
    }
    Ok(Out::Eval(rules(out)))
}
fn vectors(cx: &mut Cx, a: &[Expr]) -> R<()> {
    let zero = |cx: &mut Cx, v: &Expr| v.args().iter().all(|e| yes(cx, "ee == 0", &[("ee", e)]));
    if a[0].len() != a[1].len() {
        return cx.refuse(No::Input, "The two vectors need the same number of parts");
    }
    if zero(cx, &a[0]) || zero(cx, &a[1]) { cx.refuse(No::Undefined, "The vector 0 has no direction") } else { Ok(()) }
}
pub fn same_direction(cx: &mut Cx, a: &[Expr]) -> R {
    vectors(cx, a)?;
    let (u, v) = (a[0].args(), a[1].args());
    for j in 0..u.len() {
        for k in 0..j {
            let d = ask(cx, "uu zz - vv ww", &[("uu", &u[k]), ("zz", &v[j]), ("vv", &u[j]), ("ww", &v[k])])?;
            match cx.decide(&eq(&d, &Expr::from(0))) {
                Some(true) => {}
                Some(false) => return Ok(Out::Done(Expr::bool(false))),
                None => return cx.refuse(No::Input, "This depends on the letters in the vectors"),
            }
        }
    }
    cx.note("One is a multiple of the other");
    Ok(Out::Done(Expr::bool(true)))
}
pub fn right_angle(cx: &mut Cx, a: &[Expr]) -> R {
    vectors(cx, a)?;
    let d = ask(cx, "uu . vv", &[("uu", &a[0]), ("vv", &a[1])])?;
    cx.step("DotProduct", put("uu . vv", &[("uu", &a[0]), ("vv", &a[1])]), d.clone());
    match cx.decide(&eq(&d, &Expr::from(0))) {
        Some(b) => { cx.note(say!("The dot product is {d}", d)); Ok(Out::Done(Expr::bool(b))) }
        None => cx.refuse(No::Input, say!("The dot product is {d}. Whether it is 0 depends on the letters in it", d)),
    }
}
// ---------- several equations ----------
pub fn together(cx: &mut Cx, a: &[Expr]) -> R {
    let letters = a[0].variables();
    let l = Expr::list(letters.clone());
    let v = ask(cx, "Solve[ee, ll]", &[("ee", &a[0]), ("ll", &l)])?;
    if !v.is_list() || v.args().iter().any(|s| !s.is_list()) {
        return cx.refuse(No::Unsupported, "These equations could not be solved exactly");
    }
    if let ([e, f], [x, y]) = (a[0].args(), &letters[..]) {
        if let (Some([p, q, c]), Some([r, s, d])) = (linear(cx, e, x, y)?, linear(cx, f, x, y)?) {
            eliminate_step(cx, [&p, &q, &c], [&r, &s, &d], x, y)?;
        }
    }
    if v.is_empty() {
        cx.note("There is no solution: the equations contradict each other");
    } else if v.args().iter().any(|s| s.len() < letters.len()) {
        cx.note("The equations leave a letter free, so there are infinitely many solutions");
    }
    if let [one] = v.args() { Ok(Out::Done(Expr::list(one.args().iter().map(|r| eq(&r.args()[0], &r.args()[1])).collect()))) } else { Ok(Out::Done(v)) }
}
/// p x + q y = c
fn linear(cx: &mut Cx, e: &Expr, x: &Expr, y: &Expr) -> R<Option<[Expr; 3]>> {
    let Some([l, r]) = e.args_of("Equal") else { return Ok(None) };
    let g = ask(cx, "Expand[ll - rr]", &[("ll", l), ("rr", r)])?;
    let (p, q) = (ask(cx, "D[gg, xx]", &[("gg", &g), ("xx", x)])?, ask(cx, "D[gg, yy]", &[("gg", &g), ("yy", y)])?);
    let c = cx.value(&at(&at(&g, x, &Expr::from(0)), y, &Expr::from(0)))?;
    let c = ask(cx, "-cc", &[("cc", &c)])?;
    Ok((p.as_rat().is_some() && q.as_rat().is_some() && !p.is_int(0) && !q.is_int(0) && c.as_rat().is_some()).then_some([p, q, c]))
}
fn eliminate_step(cx: &mut Cx, a: [&Expr; 3], b: [&Expr; 3], x: &Expr, y: &Expr) -> R<()> {
    // As many y in one equation as in the other; then one is added or taken away
    let of = |cx: &mut Cx, v: [&Expr; 3], m: &Expr| ask(cx, "{mm pp, mm qq, mm cc}", &[("mm", m), ("pp", v[0]), ("qq", v[1]), ("cc", v[2])]);
    let with = [("pp", a[1]), ("qq", b[1])];
    let (m, n) = (ask(cx, "Abs[qq]/GCD[pp, qq]", &with)?, ask(cx, "Abs[pp]/GCD[pp, qq]", &with)?);
    let (g, h) = (of(cx, a, &m)?, of(cx, b, &n)?);
    let show = |v: &Expr| put("pp xx + qq yy == cc", &[("pp", &v.args()[0]), ("qq", &v.args()[1]), ("cc", &v.args()[2]), ("xx", x), ("yy", y)]);
    let raw = |v: [&Expr; 3]| show(&Expr::list(v.map(Expr::clone).to_vec()));
    if !m.is_int(1) { cx.step("MultiplyEquation", raw(a), show(&g)) }
    if !n.is_int(1) { cx.step("MultiplyEquation", raw(b), show(&h)) }
    let same = g.args()[1] == h.args()[1];
    let d = ask(cx, if same { "gg - hh" } else { "gg + hh" }, &[("gg", &g), ("hh", &h)])?;
    let left = put("pp xx == cc", &[("pp", &d.args()[0]), ("cc", &d.args()[2]), ("xx", x)]);
    cx.step(if same { "SubtractEquations" } else { "AddEquations" }, Expr::list(vec![show(&g), show(&h)]), left.clone());
    if d.args()[0].is_int(0) {
        return Ok(());
    }
    let v = ask(cx, "cc/pp", &[("pp", &d.args()[0]), ("cc", &d.args()[2])])?;
    if !d.args()[0].is_int(1) { cx.step("DivideOut", left, eq(x, &v)) }
    let w = ask(cx, "(cc - pp vv)/qq", &[("cc", a[2]), ("pp", a[0]), ("vv", &v), ("qq", a[1])])?;
    cx.step("PutBack", at(&raw(a), x, &v), eq(y, &w));
    Ok(())
}
/// Two equations without one of their letters, by the resultant.
pub fn eliminate(cx: &mut Cx, a: &[Expr]) -> R {
    let list = |e: &Expr| e.args_of("List").map_or(vec![e.clone()], <[Expr]>::to_vec);
    let mut e: Vec<Expr> = vec![];
    for q in a[0].args_of("And").map_or_else(|| list(&a[0]), <[Expr]>::to_vec) {
        let Some([l, r]) = q.args_of("Equal") else { return cx.refuse(No::Input, "Give equations such as {x + y == 3, x - z == 1}") };
        e.push(ask(cx, "Numerator[Together[ll - rr]]", &[("ll", l), ("rr", r)])?);
    }
    for x in list(&a[1]) {
        if x.as_sym().is_none() {
            return cx.refuse(No::Input, "Name the letters that are to go");
        }
        let (with, without): (Vec<Expr>, Vec<Expr>) = e.into_iter().partition(|e| e.contains(&x));
        for p in &with {
            polynomial(cx, p, &x)?;
        }
        e = without;
        for p in with.iter().skip(1) {
            let r = ask(cx, "Resultant[pp, qq, xx]", &[("pp", &with[0]), ("qq", p), ("xx", &x)])?;
            e.push(ask(cx, "Factor[rr]", &[("rr", &r)])?);
        }
    }
    e.retain(|e| !e.is_int(0));
    cx.note("Every solution of the equations fulfils this. The other way round there may be a few more");
    let mut e: Vec<Expr> = e.iter().map(|e| eq(e, &Expr::from(0))).collect();
    Ok(match e.len() { 0 => Out::Done(Expr::bool(true)), 1 => Out::Eval(e.remove(0)), _ => Out::Eval(Expr::call("And", e)) })
}
/// The same done to both sides.
pub fn sides(cx: &mut Cx, a: &[Expr], text: &str) -> R {
    let Some([l, r]) = a[0].args_of("Equal") else { return cx.refuse(No::Input, "Give an equation, such as 2 x == 6") };
    let of = |s: &Expr| put(text, &[("ss", s), ("ww", &a[1])]);
    if text != "ss + ww" && text != "ss - ww" {
        if yes(cx, "ww == 0", &[("ww", &a[1])]) {
            return cx.refuse(No::Undefined, "Multiplying by 0 or dividing by 0 destroys the equation");
        }
        if !a[1].variables().is_empty() {
            cx.need(put("ww != 0", &[("ww", &a[1])]))?;
        }
    }
    let v = eq(&of(l), &of(r));
    Ok(Out::Eval(put("Expand[ll] == Expand[rr]", &[("ll", &v.args()[0]), ("rr", &v.args()[1])])))
}
pub fn add(cx: &mut Cx, a: &[Expr]) -> R {
    sides(cx, a, "ss + ww")
}
pub fn subtract(cx: &mut Cx, a: &[Expr]) -> R {
    sides(cx, a, "ss - ww")
}
pub fn multiply(cx: &mut Cx, a: &[Expr]) -> R {
    sides(cx, a, "ss ww")
}
pub fn divide(cx: &mut Cx, a: &[Expr]) -> R {
    sides(cx, a, "ss/ww")
}
// ---------- slopes of curves that are given otherwise ----------
pub fn implicit(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([l, r]) = a[0].args_of("Equal") else { return cx.refuse(No::Input, "Give an equation in x and y, such as x^2 + y^2 == 25") };
    let g = ask(cx, "ll - rr", &[("ll", l), ("rr", r)])?;
    let (gx, gy) = (ask(cx, "D[gg, xx]", &[("gg", &g), ("xx", &a[2])])?, ask(cx, "D[gg, yy]", &[("gg", &g), ("yy", &a[1])])?);
    if gy.is_int(0) {
        return cx.refuse(No::Input, say!("There is no {y} in this equation", y = a[1]));
    }
    cx.step("DifferentiateByX", a[0].clone(), gx.clone());
    cx.step("DifferentiateByY", a[0].clone(), gy.clone());
    cx.need(put("dd != 0", &[("dd", &gy)]))?;
    Ok(Out::Eval(put("Factor[Together[-aa/bb]]", &[("aa", &gx), ("bb", &gy)])))
}
pub fn parametric(cx: &mut Cx, c: &[Expr]) -> R {
    let a = c[0].args();
    let t = c[0].variables()[0].clone();
    let (dx, dy) = (ask(cx, "D[ff, tt]", &[("ff", &a[0]), ("tt", &t)])?, ask(cx, "D[ff, tt]", &[("ff", &a[1]), ("tt", &t)])?);
    if dx.is_int(0) {
        return cx.refuse(No::Undefined, "x does not change, so the curve is an upright line");
    }
    cx.step("DifferentiateXByT", a[0].clone(), dx.clone());
    cx.step("DifferentiateYByT", a[1].clone(), dy.clone());
    cx.need(put("dd != 0", &[("dd", &dx)]))?;
    let v = ask(cx, "Simplify[aa/bb]", &[("aa", &dy), ("bb", &dx)])?;
    cx.step("OneByTheOther", put("aa/bb", &[("aa", &dy), ("bb", &dx)]), v.clone());
    Ok(Out::Done(v))
}
pub fn polar(cx: &mut Cx, a: &[Expr]) -> R {
    let with = [("zz", &a[0])];
    let (p, q) = (ask(cx, "Re[zz]", &with)?, ask(cx, "Im[zz]", &with)?);
    let (Some(x), Some(y)) = (size(cx, &p)?, size(cx, &q)?) else { return cx.refuse(No::Input, "This needs a complex number such as 3 + 4 I") };
    let with = [("pp", &p), ("qq", &q)];
    let r = ask(cx, "Simplify[Sqrt[pp^2 + qq^2]]", &with)?;
    cx.step("Modulus", put("Sqrt[pp^2 + qq^2]", &with), r.clone());
    if x == 0.0 && y == 0.0 {
        return Ok(Out::Eval(rules(vec![("Modulus", r), ("Argument", Expr::str("none, for the number 0"))])));
    }
    let t = if x == 0.0 { put(if y > 0.0 { "Pi/2" } else { "-Pi/2" }, &[]) } else { put(if x > 0.0 { "ArcTan[qq/pp]" } else if y >= 0.0 { "ArcTan[qq/pp] + Pi" } else { "ArcTan[qq/pp] - Pi" }, &with) };
    let v = cx.value(&t)?;
    cx.step("Argument", t, v.clone());
    let d = ask(cx, "180 vv/Pi", &[("vv", &v)])?;
    let d = size(cx, &d)?.unwrap_or(f64::NAN);
    let d = if (d - d.round()).abs() < 1e-9 { Expr::from(d.round() as i64) } else { Expr::real((d * 1e4).round() / 1e4) };
    Ok(Out::Eval(rules(vec![("Modulus", r), ("Argument", v), ("Argument in degrees", d)])))
}
pub fn degree(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, v) = (side(&a[0]).unwrap_or(a[0].clone()), a[0].variables());
    let with = [("ff", &f), ("ll", &Expr::list(f.variables()))];
    if v.is_empty() || !yes(cx, "PolynomialQ[ff, ll]", &with) {
        return cx.refuse(No::Input, say!("{f} is no polynomial", f));
    }
    if v.len() > 1 {
        cx.note("The powers of all letters in a term are added");
    }
    let r = ask(cx, "CoefficientRules[Expand[ff], ll]", &with)?;
    let most = r.args().iter().filter_map(|r| r.args().first()).map(|p| p.args().iter().filter_map(Expr::as_i64).sum::<i64>()).max();
    match most { Some(n) => Ok(Out::Done(Expr::from(n))), None => cx.refuse(No::Undefined, "The polynomial 0 has no degree") }
}
/// The solutions alone, without the names of the letters.
fn solved(cx: &mut Cx, a: &[Expr], by: &str) -> R {
    let with = [("ee", &a[0]), ("ll", &a[1]), ("dd", &a[2])];
    let v = ask(cx, &(if a[2].is_sym("Complexes") { format!("{by}[ee, ll]") } else { format!("{by}[ee, ll, dd]") }), &with)?;
    if !v.is_list() || v.args().iter().any(|s| !s.is_list()) {
        return cx.refuse(No::Input, "This needs equations and their letters, and it has to be possible to solve them");
    }
    let of = |s: &Expr, l: &Expr| s.args().iter().find_map(|r| r.args_of("Rule").filter(|r| r[0] == *l)).map_or(l.clone(), |r| r[1].clone());
    Ok(Out::Done(Expr::list(v.args().iter().map(|s| if a[1].is_list() { Expr::list(a[1].args().iter().map(|l| of(s, l)).collect()) } else { of(s, &a[1]) }).collect())))
}
pub fn solve_values(cx: &mut Cx, a: &[Expr]) -> R {
    solved(cx, a, "Solve")
}
pub fn solve_numbers(cx: &mut Cx, a: &[Expr]) -> R {
    solved(cx, a, "NSolve")
}
pub fn wronskian(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].len();
    if n == 0 || n > 8 {
        return cx.refuse(No::Input, "Give one to eight functions in a list");
    }
    let mut rows = vec![a[0].clone()];
    for _ in 1..n {
        let last = rows[rows.len() - 1].clone();
        rows.push(ask(cx, "D[ll, xx]", &[("ll", &last), ("xx", &a[1])])?);
    }
    Ok(Out::Eval(put("Simplify[Det[mm]]", &[("mm", &Expr::list(rows))])))
}
/// The number in front first, also when it is 1, as code that takes the list apart expects.
pub fn factor_list(cx: &mut Cx, a: &[Expr]) -> R {
    let f = side(&a[0]).unwrap_or(a[0].clone());
    if f.args_of("Equal").is_some() {
        return cx.refuse(No::Input, "Only a formula has factors, not an equation. Bring everything to one side first");
    }
    let f = ask(cx, "Factor[ff]", &[("ff", &f)])?;
    let parts = f.args_of("Times").map_or(vec![f.clone()], <[Expr]>::to_vec);
    let (numbers, rest): (Vec<Expr>, Vec<Expr>) = parts.into_iter().partition(|p| p.variables().is_empty());
    let mut out = vec![Expr::list(vec![cx.value(&Expr::call("Times", numbers))?, Expr::from(1)])];
    for p in rest {
        let (base, often) = match p.args_of("Power") { Some([b, k]) if k.as_i64().is_some() => (b.clone(), k.clone()), _ => (p, Expr::from(1)) };
        out.push(Expr::list(vec![base, often]));
    }
    Ok(Out::Done(Expr::list(out)))
}
