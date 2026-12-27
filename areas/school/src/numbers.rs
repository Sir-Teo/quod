//! Sequences, and what the first school years ask about numbers.
use crate::read::tree;
use crate::tool::*;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// What a list of numbers does from one to the next.
enum Grows {
    By(Expr),
    Times(Expr),
    /// The rule in n
    Rule(Expr),
}
fn grows(cx: &mut Cx, s: &Expr) -> R<Grows> {
    if !s.is_list() {
        return Ok(Grows::Rule(s.clone()));
    }
    let v = s.args();
    if let [p, q] = v {
        return cx.refuse(No::Input, say!("Two numbers do not say how they go on: {p}, {q} can begin with equal steps or with equal factors. Give at least three", p, q));
    }
    let steady = |cx: &mut Cx, text: &str| -> R<Option<Expr>> {
        let mut first: Option<Expr> = None;
        for w in v.windows(2) {
            let d = ask(cx, text, &[("aa", &w[0]), ("bb", &w[1])])?;
            match &first { None => first = Some(d), Some(f) if *f == d => {} _ => return Ok(None) }
        }
        Ok(first)
    };
    if let Some(d) = steady(cx, "Simplify[bb - aa]")? {
        return Ok(Grows::By(d));
    }
    if !v.iter().any(|e| e.is_int(0)) {
        if let Some(r) = steady(cx, "Simplify[bb/aa]")? {
            return Ok(Grows::Times(r));
        }
    }
    // Differences of differences: a rule with n^2 needs four numbers to be more than a guess
    let twice: Vec<Expr> = v.windows(3).map(|w| ask(cx, "Simplify[cc - 2 bb + aa]", &[("aa", &w[0]), ("bb", &w[1]), ("cc", &w[2])])).collect::<R<_>>()?;
    if v.len() > 3 && twice.iter().all(|d| *d == twice[0]) {
        let f = ask(cx, "InterpolatingPolynomial[ll, n]", &[("ll", s)])?;
        return Ok(Grows::Rule(f));
    }
    cx.refuse(No::Input, "These numbers are not arithmetic, geometric or quadratic, so nobody can say from them alone how they go on")
}
/// The n-th term as a formula, with a note about what was taken for granted.
fn rule(cx: &mut Cx, s: &Expr) -> R<Expr> {
    let n = Expr::sym("n");
    let first = || s.args()[0].clone();
    match grows(cx, s)? {
        Grows::By(d) => {
            cx.step("CommonDifference", put("bb - aa", &[("aa", &s.args()[0]), ("bb", &s.args()[1])]), d.clone());
            cx.note("The numbers are taken to go on in equal steps");
            Ok(put("aa + (nn - 1) dd", &[("aa", &first()), ("nn", &n), ("dd", &d)]))
        }
        Grows::Times(r) => {
            cx.step("CommonRatio", put("bb/aa", &[("aa", &s.args()[0]), ("bb", &s.args()[1])]), r.clone());
            cx.note("The numbers are taken to go on by the same factor");
            Ok(put("aa rr^(nn - 1)", &[("aa", &first()), ("nn", &n), ("rr", &r)]))
        }
        Grows::Rule(f) => {
            if s.is_list() {
                cx.note(say!("The numbers are taken to go on by the rule {f}", f));
            }
            Ok(f)
        }
    }
}
pub fn term(cx: &mut Cx, a: &[Expr]) -> R {
    let f = rule(cx, &a[1])?;
    let e = at(&f, &Expr::sym("n"), &a[0]);
    let v = cx.value(&e)?;
    cx.step("PutInNumber", f, e);
    Ok(Out::Done(v))
}
pub fn first_terms(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(many) = a[0].as_i64().filter(|n| *n <= 1000) else { return cx.refuse(No::Input, "Ask for 1 to 1000 terms") };
    let f = rule(cx, &a[1])?;
    (1..=many).map(|k| cx.value(&at(&f, &Expr::sym("n"), &Expr::from(k)))).collect::<R<Vec<_>>>().map(|v| Out::Done(Expr::list(v)))
}
/// The numbers after those that were given.
pub fn next(cx: &mut Cx, a: &[Expr]) -> R {
    if !a[0].is_list() {
        return cx.refuse(No::Input, "Give the first numbers of the sequence, such as 3, 7, 11");
    }
    let Some(many) = a[1].as_i64().filter(|n| (1..=1000).contains(n)) else { return cx.refuse(No::Input, "Ask for 1 to 1000 terms") };
    let (f, l) = (rule(cx, &a[0])?, a[0].len() as i64);
    let v = (l + 1..=l + many).map(|k| cx.value(&at(&f, &Expr::sym("n"), &Expr::from(k)))).collect::<R<Vec<_>>>()?;
    Ok(Out::Done(if many == 1 { v[0].clone() } else { Expr::list(v) }))
}
pub fn rule_of(cx: &mut Cx, a: &[Expr]) -> R {
    if !a[0].is_list() {
        return cx.refuse(No::Input, "Give the first numbers of the sequence, such as 3, 7, 11");
    }
    let f = rule(cx, &a[0])?;
    let v = ask(cx, "Expand[ff]", &[("ff", &f)])?;
    if v != f {
        cx.step("Tidy", f, v.clone());
    }
    Ok(Out::Done(v))
}
/// x, f(x), f(f(x)) and so on, as decimals: how pupils find a solution of x = f(x) with a pocket calculator.
pub fn iterate(cx: &mut Cx, a: &[Expr]) -> R {
    let x = letter(&a[0], &a[3]);
    let f = match a[0].args_of("Equal") { Some([l, r]) if *l == x || l.is_sym("y") => r.clone(), Some(_) => return cx.refuse(No::Input, "Write it as x = ..., with x alone on the left"), None => a[0].clone() };
    let Some(many) = a[2].as_i64().filter(|n| (1..=1000).contains(n)) else { return cx.refuse(No::Input, "Ask for 1 to 1000 steps") };
    let mut v = vec![ask(cx, "N[ss]", &[("ss", &a[1])])?];
    for _ in 0..many {
        let from = &v[v.len() - 1];
        let to = ask(cx, "N[ff]", &[("ff", &at(&f, &x, from))])?;
        if size(cx, &to)?.is_none_or(|s| s.abs() > 1e100) {
            return cx.refuse(No::Undefined, say!("The steps leave the numbers that can be used, after {from}", from = from));
        }
        v.push(to);
    }
    let apart = size(cx, &put("aa - bb", &[("aa", &v[v.len() - 1]), ("bb", &v[v.len() - 2])]))?.unwrap_or(f64::NAN).abs();
    if apart < 1e-3 { cx.note(say!("The last two values are {d} apart. A value that no longer changes solves x = {f}", d = format!("{apart:.1e}"), f)) } else { cx.note("The values have not settled yet") }
    Ok(Out::Done(Expr::list(v)))
}
/// Fractions as long as they stay short, so that 0.1 is a tenth in every step.
pub fn euler(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(many) = a[3].as_i64().filter(|n| (1..=1000).contains(n)) else { return cx.refuse(No::Input, "Ask for 1 to 1000 steps") };
    let (x, y, h) = (Expr::sym("x"), Expr::sym("y"), &a[2]);
    if yes(cx, "hh == 0", &[("hh", h)]) {
        return cx.refuse(No::Input, "With steps of 0 the solution stays where it is");
    }
    let (mut p, mut q) = (a[1].args()[0].clone(), a[1].args()[1].clone());
    let mut v = vec![(p.clone(), q.clone())];
    for _ in 0..many {
        let m = cx.value(&at(&at(&a[0], &x, &p), &y, &q))?;
        if size(cx, &m)?.is_none_or(|m| m.abs() > 1e100) {
            return cx.refuse(No::Undefined, say!("The slope {f} has no value that can be used at ({p}, {q})", f = a[0], p, q));
        }
        let next = put("qq + hh mm", &[("qq", &q), ("hh", h), ("mm", &m)]);
        q = cx.value(&next)?;
        p = ask(cx, "pp + hh", &[("pp", &p), ("hh", h)])?;
        if q.as_rat().is_none_or(|q| q.den().bits() > 200) { q = ask(cx, "N[qq]", &[("qq", &q)])? }
        cx.step("WorkedOut", next, q.clone());
        v.push((p.clone(), q.clone()));
    }
    let mut points = vec![];
    for (p, q) in &v {
        points.push(spot(ask(cx, "N[pp]", &[("pp", p)])?, ask(cx, "N[qq]", &[("qq", q)])?));
    }
    let last = points[points.len() - 1].args().to_vec();
    cx.note("This is an approximation, and smaller steps come nearer to the solution: half the step makes the error about half as large");
    Ok(Out::Done(rules(vec![(&format!("y at x = {}", last[0]), last[1].clone()), ("Steps", Expr::list(points))])))
}
/// The equation with the letter in it is solved for the term that comes last, and the terms follow one after another.
pub fn recurrence_table(cx: &mut Cx, a: &[Expr]) -> R {
    let (eqs, f) = (if a[0].is_list() { a[0].args().to_vec() } else { vec![a[0].clone()] }, &a[1]);
    let (n, from, to) = match a[2].args() {
        [n, to] if a[2].is_list() => (n, 1, to.as_i64()),
        [n, from, to] if a[2].is_list() && from.as_i64().is_some() => (n, from.as_i64().unwrap_or(1), to.as_i64()),
        _ => return cx.refuse(No::Input, "Say which terms, as in {n, 1, 10}"),
    };
    let (Some(to), true) = (to.filter(|t| (from..from + 10_000).contains(t)), f.as_sym().is_some()) else { return cx.refuse(No::Input, "Say which terms, as in {n, 1, 10}, with at most 10000 of them") };
    let place = |e: &Expr| Expr::apply(f.clone(), vec![e.clone()]);
    let mut known: std::collections::BTreeMap<i64, Expr> = Default::default();
    let mut rule = None;
    for e in &eqs {
        let Some([l, r]) = e.args_of("Equal") else { return cx.refuse(No::Input, "This needs equations, such as a[n + 1] == 2 a[n] and a[1] == 3") };
        let first = (*l.head() == *f && l.len() == 1).then(|| l.args()[0].as_i64()).flatten();
        match first { Some(k) => { known.insert(k, r.clone()); } None if rule.is_none() => rule = Some(e.clone()), None => return cx.refuse(No::Unsupported, "This works for one sequence with one rule") }
    }
    let Some(rule) = rule else { return cx.refuse(No::Input, "This needs a rule for the next term, such as a[n + 1] == 2 a[n]") };
    let mut shifts = vec![];
    let mut odd = false;
    rule.any(&mut |t| {
        if *t.head() == *f && t.len() == 1 {
            match offset(&t.args()[0], n) { Some(k) => if !shifts.contains(&k) { shifts.push(k) }, None => odd = true }
        }
        false
    });
    let (Some(high), Some(low), false) = (shifts.iter().max().copied(), shifts.iter().min().copied(), odd) else { return cx.refuse(No::Unsupported, "The rule has to speak of terms such as a[n], a[n + 1] and a[n - 2]") };
    let next = Expr::sym("next");
    let term = |k: i64| place(&if k == 0 { n.clone() } else { Expr::call("Plus", vec![Expr::from(k), n.clone()]) });
    let mut e = rule.clone();
    for k in &shifts {
        e = e.subst_raw(&cx.value(&term(*k))?, &if *k == high { next.clone() } else { Expr::sym(&format!("before{}", k - low)) });
    }
    let v = ask(cx, "Solve[ee, vv]", &[("ee", &e), ("vv", &next)])?;
    let one = match v.args() { [s] if v.is_list() => s.args().first().and_then(|r| r.args_of("Rule")).map(|r| r[1].clone()), _ => None };
    let Some(formula) = one else { return cx.refuse(No::Unsupported, "The rule does not say in one way what the next term is") };
    let begin = known.keys().next().copied().unwrap_or(from);
    for m in begin..=to {
        if known.contains_key(&m) {
            continue;
        }
        let mut t = at(&formula, n, &Expr::from(m - high));
        for k in shifts.iter().filter(|k| **k != high) {
            let Some(v) = known.get(&(m - high + k)) else { return cx.refuse(No::Input, say!("The beginning is not enough: {t} is needed first", t = place(&Expr::from(m - high + k)))) };
            t = t.subst_raw(&Expr::sym(&format!("before{}", k - low)), v);
        }
        let v = cx.value(&t)?;
        known.insert(m, v);
    }
    if from < begin {
        return cx.refuse(No::Input, say!("The beginning is not enough: {t} is needed first", t = place(&Expr::from(from))));
    }
    Ok(Out::Done(Expr::list((from..=to).filter_map(|k| known.get(&k).cloned()).collect())))
}
/// How far a place such as n + 2 lies after n.
fn offset(e: &Expr, n: &Expr) -> Option<i64> {
    if e == n {
        return Some(0);
    }
    match e.args_of("Plus")? { [a, b] if a == n => b.as_i64(), [a, b] if b == n => a.as_i64(), _ => None }
}
pub fn sum_first(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, n) = (rule(cx, &a[1])?, &a[0]);
    let how = if a[1].is_list() { grows(cx, &a[1])? } else { Grows::Rule(f.clone()) };
    let k = Expr::sym("n");
    let v = ask(cx, "Sum[ff, {kk, 1, nn}]", &[("ff", &f), ("kk", &k), ("nn", n)])?;
    if v.any(&mut |t| t.head_name() == Some("Sum")) {
        return cx.refuse(No::Unsupported, "This sum could not be worked out exactly");
    }
    match how {
        Grows::By(d) => cx.step("ArithmeticSum", put("nn/2 (2 aa + (nn - 1) dd)", &[("nn", n), ("aa", &a[1].args()[0]), ("dd", &d)]), v.clone()),
        Grows::Times(r) if !r.is_int(1) => cx.step("GeometricSum", put("aa (1 - rr^nn)/(1 - rr)", &[("nn", n), ("aa", &a[1].args()[0]), ("rr", &r)]), v.clone()),
        _ => cx.step("AddTerms", put("Sum[ff, {kk, 1, nn}]", &[("ff", &f), ("kk", &k), ("nn", n)]), v.clone()),
    }
    Ok(Out::Done(v))
}
fn endless(cx: &mut Cx, a: &Expr, r: &Expr) -> R {
    if !yes(cx, "-1 < rr < 1", &[("rr", r)]) {
        return cx.refuse(No::Undefined, say!("The terms are multiplied by {r} each time and do not go to 0, so the sum has no limit", r));
    }
    let with = [("aa", a), ("rr", r)];
    let v = ask(cx, "aa/(1 - rr)", &with)?;
    cx.step("SumToInfinity", put("aa/(1 - rr)", &with), v.clone());
    Ok(Out::Done(v))
}
pub fn sum_all(cx: &mut Cx, a: &[Expr]) -> R {
    match grows(cx, &a[0])? {
        Grows::Times(r) => {
            cx.step("CommonRatio", put("bb/aa", &[("aa", &a[0].args()[0]), ("bb", &a[0].args()[1])]), r.clone());
            endless(cx, &a[0].args()[0], &r)
        }
        Grows::Rule(f) if !a[0].is_list() => series(cx, &[f]),
        _ => cx.refuse(No::Undefined, "Only a geometric sequence whose ratio is between -1 and 1 has a sum to infinity"),
    }
}
pub fn sum_ratio(cx: &mut Cx, a: &[Expr]) -> R {
    endless(cx, &a[0].args()[0], &a[0].args()[1])
}
/// The sum over n = 1, 2, 3 and so on.
pub fn series(cx: &mut Cx, a: &[Expr]) -> R {
    let n = only(&a[0], "n");
    let with = [("ff", &a[0]), ("nn", &n)];
    let v = match cx.attempt(&put("Sum[ff, {nn, 1, Infinity}]", &with), 60_000_000)? { Ok(v) => v, Err(s) => return cx.refuse(No::Undefined, s) };
    let bad = |v: &Expr| v.any(&mut |t| t.is_sym("Infinity") || t.is_sym("ComplexInfinity") || t.is_sym("Indeterminate"));
    if bad(&v) || yes(cx, "SumConvergence[ff, nn] == False", &with) {
        return cx.refuse(No::Undefined, "This sum has no limit: it diverges");
    }
    if v.any(&mut |t| t.head_name() == Some("Sum")) {
        return cx.refuse(No::Unsupported, "No exact value of this sum is known here");
    }
    cx.note(say!("Taken as the sum for {n} = 1, 2, 3 and so on without an end", n));
    Ok(Out::Done(v))
}
pub fn difference(cx: &mut Cx, a: &[Expr]) -> R {
    match grows(cx, &a[0])? { Grows::By(d) => Ok(Out::Done(d)), _ => cx.refuse(No::Undefined, "The steps between these numbers are not equal, so there is no common difference") }
}
pub fn ratio(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args();
    if a[0].is_list() && v.iter().any(|e| e.is_int(0)) || !a[0].is_list() {
        return cx.refuse(No::Undefined, "There is no common ratio here");
    }
    let r = ask(cx, "Simplify[bb/aa]", &[("aa", &v[0]), ("bb", &v[1])])?;
    for w in v.windows(2) {
        if ask(cx, "Simplify[bb/aa]", &[("aa", &w[0]), ("bb", &w[1])])? != r {
            return cx.refuse(No::Undefined, "The quotients of these numbers are not equal, so there is no common ratio");
        }
    }
    Ok(Out::Done(r))
}
pub fn sort(cx: &mut Cx, a: &[Expr]) -> R {
    if !a[0].is_list() {
        return cx.refuse(No::Input, "Give the first numbers of the sequence, such as 3, 7, 11");
    }
    Ok(Out::Done(Expr::str(match grows(cx, &a[0]) {
        Ok(Grows::By(d)) if d.is_int(0) => "both: all terms are equal",
        Ok(Grows::By(d)) => { cx.note(say!("The common difference is {d}", d)); "arithmetic" }
        Ok(Grows::Times(r)) => { cx.note(say!("The common ratio is {r}", r)); "geometric" }
        Ok(Grows::Rule(f)) => { cx.note(say!("The differences grow by the same number each time. The rule is {f}", f)); "neither: it is quadratic" }
        Err(e) => return Err(e),
    })))
}
/// The place of a number in a sequence, or nothing.
fn position(cx: &mut Cx, s: &Expr, v: &Expr) -> R<Option<Expr>> {
    let (f, n) = (rule(cx, s)?, Expr::sym("n"));
    let e = Expr::call("Equal", vec![f, v.clone()]);
    let r = roots(cx, &e, &n)?;
    cx.step("SolveForPlace", e, Expr::list(r.iter().map(|r| Expr::call("Equal", vec![n.clone(), r.clone()])).collect()));
    Ok(r.into_iter().find(|r| r.as_int().is_some_and(|k| !k.is_neg() && !k.is_zero())))
}
pub fn place(cx: &mut Cx, a: &[Expr]) -> R {
    match position(cx, &a[0], &a[1])? { Some(k) => Ok(Out::Done(k)), None => cx.refuse(No::Undefined, say!("{v} is no term of this sequence", v = a[1])) }
}
pub fn has(cx: &mut Cx, a: &[Expr]) -> R {
    let k = position(cx, &a[1], &a[0])?;
    if let Some(k) = &k {
        cx.note(say!("It is term number {k}", k));
    }
    Ok(Out::Done(Expr::bool(k.is_some())))
}
pub fn arithmetic(cx: &mut Cx, a: &[Expr]) -> R {
    let with = [("aa", &a[0]), ("dd", &a[1]), ("nn", &a[2])];
    let v = ask(cx, "nn/2 (2 aa + (nn - 1) dd)", &with)?;
    cx.step("ArithmeticSum", put("nn/2 (2 aa + (nn - 1) dd)", &with), v.clone());
    Ok(Out::Eval(rules(vec![("Sum", v), ("Last term", put("aa + (nn - 1) dd", &with))])))
}
pub fn geometric(cx: &mut Cx, a: &[Expr]) -> R {
    let with = [("aa", &a[0]), ("rr", &a[1]), ("nn", &a[2])];
    let text = if a[1].is_int(1) { "nn aa" } else { "aa (1 - rr^nn)/(1 - rr)" };
    let v = ask(cx, text, &with)?;
    cx.step("GeometricSum", put(text, &with), v.clone());
    Ok(Out::Eval(rules(vec![("Sum", v), ("Last term", put("aa rr^(nn - 1)", &with))])))
}
/// A sum with both its ends said.
pub fn sum_between(cx: &mut Cx, a: &[Expr]) -> R {
    let n = only(&a[0], "n");
    let k = Expr::sym(if a[2].contains(&n) { "k$" } else { n.as_sym().map_or("n", |s| s.name()) });
    let f = at(&a[0], &n, &k);
    let with = [("ff", &f), ("kk", &k), ("aa", &a[1]), ("bb", &a[2])];
    if [&a[1], &a[2]].iter().any(|e| e.as_int().is_none() && e.variables().is_empty() && !e.is_sym("Infinity") || e.as_i64().is_none_or(|n| n.unsigned_abs() > 1_000_000_000) && e.as_int().is_some()) {
        return cx.refuse(No::Input, "A sum goes from one whole number to another, both below a thousand millions");
    }
    if yes(cx, "bb < aa", &with) {
        return cx.refuse(No::Input, "The sum has to begin with the smaller number");
    }
    let v = ask(cx, "Sum[ff, {kk, aa, bb}]", &with)?;
    if v.any(&mut |t| t.head_name() == Some("Sum")) {
        return cx.refuse(No::Unsupported, "This sum could not be worked out exactly");
    }
    if v.any(&mut |t| t.is_sym("Infinity") || t.is_sym("ComplexInfinity") || t.is_sym("Indeterminate")) {
        return cx.refuse(No::Undefined, "This sum has no limit");
    }
    let v = ask(cx, "Factor[vv]", &[("vv", &v)])?;
    cx.step("AddTerms", put("Sum[ff, {kk, aa, bb}]", &[("ff", &a[0]), ("kk", &n), with[2], with[3]]), v.clone());
    Ok(Out::Done(v))
}
/// The first terms of u(n + 1) = f(u(n), n).
pub fn by_rule(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, i) = (&a[0].args()[0], a[0].args()[1].args());
    let n = a[1].as_i64().unwrap_or(0);
    if !(1..=1000).contains(&n) {
        return cx.refuse(No::Input, "Ask for 1 to 1000 terms");
    }
    let mut v = vec![i[1].clone()];
    let first = i[0].as_i64().unwrap_or(1);
    for k in 0..n - 1 {
        cx.spend(1000)?;
        let e = at(&at(f, &Expr::sym("u"), &v[v.len() - 1]), &Expr::sym("n"), &Expr::from(first + k));
        let t = cx.value(&e)?;
        if t.size() > 2000 {
            return cx.refuse(No::Input, "The terms grow too long to be written out. Ask for fewer of them");
        }
        if k < 6 {
            cx.step("NextTerm", e, t.clone());
        }
        v.push(t);
    }
    Ok(Out::Done(Expr::list(v)))
}
/// Terms from the last ones: x(n) = c1 x(n-1) + c2 x(n-2) + ...
pub fn recurrence(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, mut v) = (a[0].args().to_vec(), a[1].args().to_vec());
    let n = a[2].as_i64().unwrap_or(-1);
    if c.is_empty() || v.len() < c.len() || !(1..=10_000).contains(&n) {
        return cx.refuse(No::Input, "This needs at least as many first terms as factors, and a number of terms from 1 to 10000");
    }
    cx.spend(n as u64 * c.len() as u64 * 100)?;
    while (v.len() as i64) < n {
        let k = v.len();
        let t = Expr::call("Plus", c.iter().enumerate().map(|(j, c)| Expr::call("Times", vec![c.clone(), v[k - 1 - j].clone()])).collect());
        v.push(cx.value(&t)?);
    }
    v.truncate(n as usize);
    Ok(Out::Done(Expr::list(v)))
}
// ---------- the first years ----------
/// One step after the other: brackets, powers, times and divided by, plus and minus.
pub fn order(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut e) = a[0].as_str().and_then(tree) else { return cx.refuse(No::Input, "Give numbers with + - * / ^ and brackets") };
    // Is this a number, or a number as it stands inside a sum or a product, -5 or 1/5?
    fn bare(e: &Expr) -> bool {
        e.as_rat().is_some() || e.args_of("Times").is_some_and(|v| v.len() == 2 && v[0].is_int(-1) && v[1].as_rat().is_some()) || e.args_of("Power").is_some_and(|v| v[1].is_int(-1) && v[0].as_rat().is_some())
    }
    fn next(e: &Expr) -> Option<Expr> {
        e.args().iter().filter(|a| !bare(a)).find_map(next).or_else(|| (!e.is_atom() && e.args().iter().all(bare)).then(|| e.clone()))
    }
    for _ in 0..100 {
        let Some(part) = next(&e).filter(|_| !bare(&e) || e.as_rat().is_none()) else { break };
        let v = cx.value(&part)?;
        if v == part || v.as_rat().is_none() {
            break;
        }
        let rule = match part.head_name() { Some("Power" | "Sqrt") => "PowerFirst", Some("Times") => "TimesNext", _ => "PlusLast" };
        let to = if e == part { v.clone() } else { e.subst_raw(&part, &v) };
        cx.step(rule, part, v);
        e = to.clone();
        if e.as_rat().is_none() {
            cx.step("NowItIs", a[0].clone(), to);
        }
    }
    cx.value(&e).map(Out::Done)
}
/// Before a rise or a fall by so many percent.
fn before(cx: &mut Cx, a: &[Expr], up: bool) -> R {
    let with = [("vv", &a[0]), ("pp", &a[1])];
    if !up && yes(cx, "pp == 1", &with) {
        return cx.refuse(No::Undefined, "After a decrease by 100 % nothing is left, whatever there was before");
    }
    let f = ask(cx, if up { "1 + pp" } else { "1 - pp" }, &with)?;
    cx.step("Multiplier", put(if up { "1 + pp" } else { "1 - pp" }, &with), f.clone());
    let v = ask(cx, "vv/ff", &[with[0], ("ff", &f)])?;
    cx.step("DivideByMultiplier", put("vv/ff", &[with[0], ("ff", &f)]), v.clone());
    Ok(Out::Done(v))
}
pub fn before_rise(cx: &mut Cx, a: &[Expr]) -> R {
    before(cx, a, true)
}
pub fn before_fall(cx: &mut Cx, a: &[Expr]) -> R {
    before(cx, a, false)
}
fn proportion(cx: &mut Cx, a: &[Expr], text: &str) -> R {
    let (y, p) = (&a[0], &a[1]);
    let x = p.variables().first().cloned().unwrap_or(Expr::sym("x"));
    let k = Expr::sym("k");
    let form = put(text, &[("kk", &k), ("pp", p)]);
    let pairs = |v: &Expr| v.args().iter().map(|r| (r.args()[0].clone(), r.args()[1].clone())).collect::<Vec<_>>();
    let known = pairs(&a[2]);
    let of = |v: &[(Expr, Expr)], n: &Expr| v.iter().find(|p| p.0 == *n).map(|p| p.1.clone());
    let (Some(y0), Some(x0)) = (of(&known, y), of(&known, &x)) else { return cx.refuse(No::Input, say!("This needs one pair of values, for {x} and for {y}", x, y)) };
    let put_in = Expr::call("Equal", vec![y0, at(&form, &x, &x0)]);
    let v = roots(cx, &put_in, &k)?;
    let [c] = &v[..] else { return cx.refuse(No::Undefined, "These values settle no constant of proportionality") };
    cx.step("FindConstant", put_in, Expr::call("Equal", vec![k.clone(), c.clone()]));
    let form = cx.value(&at(&form, &k, c))?;
    let whole = Expr::call("Equal", vec![y.clone(), form.clone()]);
    let general = (format!("{y} for every {x}"), form.clone());
    cx.step("FormulaNow", Expr::call("Equal", vec![y.clone(), put(text, &[("kk", &k), ("pp", p)])]), whole);
    let want = &a[3].args()[0];
    let given = a[3].args()[1].args();
    if *want == *y && given[0] == x {
        let e = at(&form, &x, &given[1]);
        let v = cx.value(&e)?;
        cx.step("PutIn", form, e);
        return Ok(Out::Eval(rules(vec![(&general.0, general.1), (&y.to_string(), v)])));
    }
    if *want == x && given[0] == *y {
        let e = Expr::call("Equal", vec![form, given[1].clone()]);
        let v = roots(cx, &e, &x)?;
        cx.step("SolveThis", e, Expr::list(v.iter().map(|v| Expr::call("Equal", vec![x.clone(), v.clone()])).collect()));
        let v = if let [one] = &v[..] { one.clone() } else { Expr::list(v) };
        return Ok(Out::Eval(rules(vec![(&general.0, general.1), (&x.to_string(), v)])));
    }
    cx.refuse(No::Input, say!("Ask for {y} when {x} is known, or the other way round", x, y))
}
pub fn direct(cx: &mut Cx, a: &[Expr]) -> R {
    proportion(cx, a, "kk pp")
}
pub fn inverse(cx: &mut Cx, a: &[Expr]) -> R {
    proportion(cx, a, "kk/pp")
}
/// What was rounded: between which numbers it lay.
pub fn bounds(cx: &mut Cx, a: &[Expr]) -> R {
    // 3.4 is meant as it is written, not as the machine keeps it
    let given = a[0].as_rat().or_else(|| quod_area::unit::exact(&a[0].to_string())?.as_rat());
    let (Some(x), Some(t)) = (given.as_ref(), a[1].as_str()) else { return cx.refuse(No::Input, "Give a number and how it was rounded, such as 1 decimal place") };
    let Some((n, what)) = crate::read::rounding_of(t) else { return cx.refuse(No::Input, "Say how it was rounded: 1 decimal place, 2 significant figures or the nearest 10") };
    let ten = |k: i64| if k < 0 { Rat::frac(1, 10).pow(-k) } else { Rat::from(10).pow(k) };
    let (one, two) = match what {
        'd' => (ten(-n), ten(-n)),
        's' if !x.is_zero() => {
            let mut k = x.to_f64().abs().log10().floor() as i64;
            while x.abs() >= ten(k + 1) { k += 1 }
            while x.abs() < ten(k) { k -= 1 }
            // Just below a power of ten the numbers lie closer
            (ten(k + 1 - n), if x.abs() == ten(k) && n > 0 { ten(k - n) } else { ten(k + 1 - n) })
        }
        'n' => (Rat::from(n), Rat::from(n)),
        _ => return cx.refuse(No::Undefined, "0 has no significant figures"),
    };
    if !(x / &one).is_int() {
        return cx.refuse(No::Input, say!("{x} is not rounded like this: it has more digits", x = a[0]));
    }
    let half = Rat::frac(1, 2);
    let (down, up) = if x.is_neg() { (&one, &two) } else { (&two, &one) };
    let (lo, hi) = (x - &(down * &half), x + &(up * &half));
    cx.step("HalfAUnit", Expr::rat(one.clone()), Expr::rat(&one * &half));
    cx.note("The number itself is at least the lower bound and smaller than the upper bound");
    Ok(Out::Done(rules(vec![("Lower bound", Expr::rat(lo)), ("Upper bound", Expr::rat(hi))])))
}
pub fn primes(cx: &mut Cx, a: &[Expr]) -> R {
    if !yes(cx, "nn > 1", &[("nn", &a[0])]) {
        return cx.refuse(No::Undefined, "Only a whole number above 1 is a product of prime numbers");
    }
    let v = ask(cx, "FactorInteger[nn]", &[("nn", &a[0])])?;
    let mut rest = a[0].clone();
    let mut text = vec![];
    for f in v.args() {
        let [p, k] = f.args() else { return cx.refuse(No::Unsupported, "This number could not be taken apart in the time there is") };
        let k = k.as_i64().unwrap_or(1);
        for _ in 0..k.min(40) {
            let next = ask(cx, "nn/pp", &[("nn", &rest), ("pp", p)])?;
            cx.step("DivideByPrime", put("nn/pp", &[("nn", &rest), ("pp", p)]), next.clone());
            rest = next;
        }
        text.push(if k == 1 { p.to_string() } else { format!("{p}^{k}") });
    }
    Ok(Out::Done(Expr::str(text.join(" × "))))
}
pub fn as_power(cx: &mut Cx, a: &[Expr]) -> R {
    let with = [("nn", &a[0]), ("bb", &a[1])];
    if !yes(cx, "nn > 0 && bb > 0 && bb != 1", &with) {
        return cx.refuse(No::Undefined, "Both numbers have to be above 0, and the base may not be 1");
    }
    let e = ask(cx, "Simplify[Log[nn]/Log[bb]]", &with)?;
    let s = size(cx, &e)?.unwrap_or(f64::NAN);
    // A fraction with a small denominator, tried exactly
    let hit = (1..=12i64).find_map(|q| { let p = (s * q as f64).round(); ((s * q as f64 - p).abs() < 1e-9 && p.abs() < 1e6).then(|| Expr::frac(p as i64, q)) });
    match hit.filter(|e| yes(cx, "bb^ee == nn", &[with[0], with[1], ("ee", e)])) {
        Some(e) => Ok(Out::Done(Expr::str(format!("{}^{}", a[1], if e.as_i64().is_some_and(|n| n >= 0) { e.to_string() } else { format!("({e})") })))),
        None => cx.refuse(No::Undefined, say!("{n} is no power of {b} with a whole number or a simple fraction above", n = a[0], b = a[1])),
    }
}
/// Written multiplication and addition: one line for every digit of the second number, or for every column.
pub fn written(cx: &mut Cx, a: &[Expr]) -> R {
    // The picture of area-tiles also knows decimals
    if a[0].as_str().is_some_and(|t| t.contains('.') && t.contains('+')) { return Ok(Out::Eval(Expr::call("WrittenPicture", a.to_vec()))) }
    let Some(e) = a[0].as_str().and_then(tree) else { return cx.refuse(No::Input, "Give two whole numbers, such as 34 x 27") };
    let parts: Vec<i64> = e.args().iter().filter_map(Expr::as_i64).collect();
    let digits = |n: i64| -> Vec<i64> { let t = n.to_string(); t.bytes().rev().enumerate().map(|(k, b)| i64::from(b - b'0') * 10i64.pow(k as u32)).collect() };
    let small = parts.len() == e.len() && parts.iter().all(|n| (0..1_000_000_000).contains(n));
    match (e.head_name(), &parts[..]) {
        (Some("Times"), [p, q]) if small => {
            let mut lines = vec![];
            for d in digits(*q).into_iter().filter(|d| *d != 0) {
                let w = Expr::from(p * d);
                cx.step("TimesOneDigit", Expr::call("Times", vec![Expr::from(*p), Expr::from(d)]), w.clone());
                lines.push(w);
            }
            let v = Expr::from(p * q);
            if lines.len() > 1 { cx.step("AddLines", Expr::call("Plus", lines), v.clone()) }
            Ok(Out::Done(v))
        }
        (Some("Plus"), v) if small && v.len() > 1 => {
            let columns = v.iter().map(|n| digits(*n).len()).max().unwrap_or(0);
            let mut sums = vec![];
            for c in 0..columns {
                let d: Vec<i64> = v.iter().map(|n| digits(*n).get(c).copied().unwrap_or(0)).collect();
                let s = Expr::from(d.iter().sum::<i64>());
                cx.step("AddColumn", Expr::call("Plus", d.into_iter().map(Expr::from).collect()), s.clone());
                sums.push(s);
            }
            let s = Expr::from(v.iter().sum::<i64>());
            if sums.len() > 1 { cx.step("AddLines", Expr::call("Plus", sums), s.clone()) }
            Ok(Out::Done(s))
        }
        _ => cx.refuse(No::Input, "This shows the written way for the product of two whole numbers, or for a sum of whole numbers"),
    }
}
/// 12.5125 as 12 degrees, 30 minutes and 45 seconds.
pub fn dms(cx: &mut Cx, a: &[Expr]) -> R {
    let of = a[0].args_of("Quantity").map_or(a[0].clone(), |q| q[0].clone());
    let v = ask(cx, "Round[100*3600 Abs[dd]]", &[("dd", &of)])?;
    let (Some(h), Some(s)) = (v.as_i64(), size(cx, &of)?) else { return cx.refuse(No::Input, "Give the angle as a number of degrees") };
    let (d, m, r) = (h / 360_000, h / 6000 % 60, h % 6000);
    if !yes(cx, "360000 Abs[dd] == hh", &[("dd", &of), ("hh", &v)]) {
        cx.note("Rounded to a hundredth of a second");
    }
    let sec = if r % 100 == 0 { (r / 100).to_string() } else { format!("{}.{:02}", r / 100, r % 100).trim_end_matches('0').to_string() };
    Ok(Out::Done(Expr::str(format!("{}{d}° {m}′ {sec}″", if s < 0.0 && h > 0 { "-" } else { "" }))))
}
pub fn from_dms(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args();
    if !(1..=3).contains(&v.len()) || v.iter().any(|e| size(cx, e).ok().flatten().is_none()) || v[1..].iter().any(|e| !yes(cx, "0 <= ee < 60", &[("ee", e)])) {
        return cx.refuse(No::Input, "Give {degrees, minutes, seconds}, with minutes and seconds from 0 to below 60");
    }
    let less = yes(cx, "ee < 0", &[("ee", &v[0])]);
    let rest = Expr::call("Plus", v[1..].iter().zip([60, 3600]).map(|(e, n)| Expr::call("Times", vec![e.clone(), Expr::frac(1, n)])).collect());
    ask(cx, if less { "dd - ee" } else { "dd + ee" }, &[("dd", &v[0]), ("ee", &rest)]).map(Out::Done)
}
/// 5/6 as 0.8(3), by written division: when a remainder comes back, the digits repeat from there.
pub fn recurring(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(r) = a[0].as_rat() else { return cx.refuse(No::Input, "Give a fraction, such as 5/6") };
    let (Some(p), Some(q)) = (r.num().abs().to_i64(), r.den().to_i64().filter(|q| *q <= 10_000)) else { return cx.refuse(No::Input, "This is done for fractions with a number up to 10000 below the line") };
    let (mut rest, mut seen, mut digits) = (p % q, vec![], String::new());
    while rest != 0 && !seen.contains(&rest) {
        cx.spend(seen.len() as u64)?;
        seen.push(rest);
        digits += &(rest * 10 / q).to_string();
        rest = rest * 10 % q;
    }
    let sign = if r.is_neg() { "-" } else { "" };
    let start = seen.iter().position(|s| *s == rest);
    Ok(Out::Done(Expr::str(match start {
        Some(k) => { cx.note("The digits in brackets repeat without an end"); format!("{sign}{}.{}({})", p / q, &digits[..k], &digits[k..]) }
        None => { cx.note("This decimal ends, so it is not recurring"); if digits.is_empty() { format!("{sign}{}", p / q) } else { format!("{sign}{}.{digits}", p / q) } }
    })))
}
