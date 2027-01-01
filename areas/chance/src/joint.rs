//! Chances and averages of several random numbers at once, and under a condition.
//!
//! What has only so many values is counted. A sum of numbers of one family is again a number of that family. For two numbers
//! with a density the plane is cut where the bounds of the event meet: in each strip the inner number lies between two curves,
//! and what is left is one integral. Every answer that comes from an integral is held against a coarse grid of 48 x 48 points.
use crate::laws::*;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

type Vars = Vec<(Expr, Expr)>;
const COMPARES: &[&str] = &["Less", "LessEqual", "Greater", "GreaterEqual", "Equal", "Unequal"];
fn is(e: &Expr, h: &str) -> bool { e.head_name() == Some(h) }
fn yes(e: &Expr) -> bool { e.is_sym("True") }
fn no(e: &Expr) -> bool { e.is_sym("False") }
fn one() -> Expr { n(1) }

// ---------- what is random ----------
/// The random numbers one by one, and what stands in their place in the question.
struct Drawn {
    vars: Vars,
    many: Option<(Vec<Expr>, Expr)>,
    put: Vec<(Expr, Expr)>,
}
fn read(cx: &mut Cx, f: &Expr, r: &Expr) -> R<Drawn> {
    let mut out = Drawn { vars: vec![], many: None, put: vec![] };
    for p in if r.is_list() { r.args() } else { std::slice::from_ref(r) } {
        let Some([x, d]) = p.args_of("Distributed") else { return cx.refuse(No::Input, say!("{p} does not say which distribution a number has. Write Distributed[x, NormalDistribution[]]", p)) };
        let d = cx.value(d)?;
        if is_process(&d) {
            if x.as_sym().is_none() { return cx.refuse(No::Input, say!("{x} cannot be the name of a process", x)) }
            process(cx, f, x, &d, &mut out)?;
        } else if is_many(&d) {
            let v = match x.args_of("List") { Some(v) if v.iter().all(|x| x.as_sym().is_some()) => v.to_vec(), _ => return cx.refuse(No::Input, say!("{d} gives several numbers, and each needs a name: a list of names stands first in Distributed", d)) };
            for x in &v { if cx.value(x)? != *x { return cx.refuse(No::Input, say!("{x} has a value already. Use another name for the random number", x)) } }
            if out.many.replace((v, d)).is_some() { return cx.refuse(No::Unsupported, "Only one distribution of several numbers at once can be asked about") }
        } else {
            let v = drawn(cx, p)?;
            if out.vars.iter().any(|w| w.0 == v[0].0) { return cx.refuse(No::Input, say!("{x} is there twice", x = v[0].0.clone())) }
            out.vars.extend(v);
        }
    }
    if out.many.is_some() && !out.vars.is_empty() { return cx.refuse(No::Unsupported, "A distribution of several numbers cannot be asked about together with others") }
    if out.many.is_none() && out.vars.is_empty() { return cx.refuse(No::Input, "No random number is named") }
    Ok(out)
}
/// `n[2] == 3` for a process `n`: its state at each time that occurs.
fn process(cx: &mut Cx, f: &Expr, x: &Expr, p: &Expr, out: &mut Drawn) -> R<()> {
    let mut at: Vec<Expr> = vec![];
    f.any(&mut |t| { if *t.head() == *x && t.len() == 1 && !at.contains(t) { at.push(t.clone()) } false });
    if at.is_empty() { return cx.refuse(No::Input, say!("The process is asked about at a time, such as {x}[2]", x)) }
    let state = |t: &Expr| Expr::apply(p.clone(), vec![t.clone()]);
    if let [e] = &at[..] {
        let u = letter(cx)?;
        out.put.push((e.clone(), u.clone()));
        let t = cx.value(&e.args()[0])?;
        out.vars.push((u, state(&t)));
        return Ok(());
    }
    // Several times: what comes between two of them is independent of what was before
    let mut v = vec![];
    for e in at { match worth(cx, &e.args()[0])? { Some(t) if t >= 0.0 => v.push((t, e)), _ => return cx.refuse(No::Unsupported, "For several times at once the times have to be numbers from 0 on") } }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    if !matches!(p.head_name(), Some("PoissonProcess" | "WienerProcess" | "BinomialProcess" | "RandomWalkProcess")) { return cx.refuse(No::Unsupported, "This process can be asked about at one time only") }
    let (mut last, mut sum) = (n(0), vec![]);
    for (_, e) in v {
        let t = e.args()[0].clone();
        let d = cx.value(&minus(t.clone(), last))?;
        if d.as_i64() != Some(0) {
            let u = letter(cx)?;
            out.vars.push((u.clone(), state(&d)));
            sum.push(u);
        }
        out.put.push((e, plus(sum.clone())));
        last = t;
    }
    Ok(())
}
fn placed(f: &Expr, put: &[(Expr, Expr)]) -> Expr {
    put.iter().fold(f.clone(), |f, (a, b)| with(&f, a, b))
}

// ---------- the two questions ----------
pub fn probability(cx: &mut Cx, e: &Expr, r: &Expr) -> R {
    let d = read(cx, e, r)?;
    let e = placed(e, &d.put);
    let (a, b) = match e.args_of("Conditioned") { Some([a, b]) => (a.clone(), Some(b.clone())), _ => (e, None) };
    let ask = |cx: &mut Cx, e: &Expr| -> R<Expr> {
        let v = match &d.many { Some((x, m)) => together_chance(cx, e, x, m)?, None => chance(cx, e, &d.vars, 0)? };
        match v { Some(v) => Ok(v), None => cx.refuse(No::Unsupported, "The chance of this event was not found: neither by counting nor as an integral") }
    };
    let Some(b) = b else { let v = ask(cx, &a)?; return Ok(Out::Eval(v)) };
    let under = ask(cx, &b)?;
    if number(cx, &under)? == Some(0.0) { return cx.refuse(No::Undefined, "The condition has the chance 0, so nothing can be said under it") }
    let both = ask(cx, &call("And", vec![a, b]))?;
    cx.note(say!("The chance of both is {both}, and that of the condition is {under}; the answer is the first divided by the second", both = both.clone(), under = under.clone()));
    Ok(Out::Eval(call("Simplify", vec![over(both, under)])))
}
pub fn expectation(cx: &mut Cx, f: &Expr, r: &Expr) -> R {
    let d = read(cx, f, r)?;
    let f = placed(f, &d.put);
    let not = "This average was not found: neither by counting nor as an integral";
    if let Some([g, b]) = f.args_of("Conditioned") {
        if d.many.is_some() { return cx.refuse(No::Unsupported, not) }
        let Some(p) = chance(cx, b, &d.vars, 0)? else { return cx.refuse(No::Unsupported, not) };
        if number(cx, &p)? == Some(0.0) { return cx.refuse(No::Undefined, "The condition has the chance 0, so nothing can be said under it") }
        let Some(m) = part(cx, g, b, &d.vars)? else { return cx.refuse(No::Unsupported, not) };
        return Ok(Out::Eval(call("Simplify", vec![over(m, p)])));
    }
    let v = match &d.many { Some((x, m)) => together_mean(cx, &f, x, m)?, None => mean(cx, &f, &d.vars)? };
    match v { Some(v) => Ok(Out::Eval(v)), None => cx.refuse(No::Unsupported, not) }
}
fn number(cx: &mut Cx, e: &Expr) -> R<Option<f64>> { worth(cx, e) }

// ---------- chances ----------
/// Comparisons without `Abs`, `Max` and `Min` where these stand alone on one side.
fn open(e: &Expr) -> Expr {
    if let Some(h) = e.head_name().filter(|h| ["And", "Or", "Not"].contains(h)) { return call(h, e.args().iter().map(open).collect()) }
    let Some(h) = e.head_name().filter(|h| COMPARES.contains(h)) else { return e.clone() };
    if e.len() > 2 && h != "Unequal" { return call("And", e.args().windows(2).map(|w| open(&call(h, w.to_vec()))).collect()) }
    let [a, b] = e.args() else { return e.clone() };
    let turned = |h: &str| match h { "Less" => "Greater", "LessEqual" => "GreaterEqual", "Greater" => "Less", "GreaterEqual" => "LessEqual", h => return h.to_string() }.to_string();
    let apart = |a: &Expr| ["Abs", "Max", "Min"].iter().any(|f| is(a, f));
    let (a, b, h) = if !apart(a) && apart(b) { (b, a, turned(h)) } else { (a, b, h.to_string()) };
    if !apart(a) || h == "Equal" || h == "Unequal" { return e.clone() }
    let small = h.starts_with("Less");
    let each = |j: &str| call(j, a.args().iter().map(|t| open(&call(&h, vec![t.clone(), b.clone()]))).collect());
    match a.head_name() {
        Some("Abs") => {
            let u = &a.args()[0];
            let (p, q) = (call(&h, vec![u.clone(), b.clone()]), call(&turned(&h), vec![u.clone(), times(vec![n(-1), b.clone()])]));
            call(if small { "And" } else { "Or" }, vec![p, q])
        }
        Some("Max") => each(if small { "And" } else { "Or" }),
        _ => each(if small { "Or" } else { "And" }),
    }
}
pub(crate) fn chance(cx: &mut Cx, e: &Expr, vars: &[(Expr, Expr)], deep: usize) -> R<Option<Expr>> {
    if deep > 40 { return Ok(None) }
    cx.spend(200)?;
    let vars: Vars = vars.iter().filter(|v| e.contains(&v.0)).cloned().collect();
    // Whether 3 is even is decided for each value; for a name alone it would be False
    if let Some(all) = together(cx, &vars)? {
        let mut v = vec![];
        for (at, p) in all {
            let t = cx.value(&vars.iter().zip(&at).fold(e.clone(), |e, ((x, _), v)| with(&e, x, v)))?;
            if yes(&t) { v.push(p) } else if !no(&t) { return cx.refuse(No::Input, say!("It could not be decided whether {t} holds", t)) }
        }
        return Ok(Some(cx.value(&plus(v))?));
    }
    let e = open(&cx.value(e)?);
    if yes(&e) || no(&e) { return Ok(Some(n(yes(&e) as i64))) }
    let e = cx.value(&e)?;
    let without = |cx: &mut Cx, p: Expr| cx.value(&minus(one(), p));
    match (e.head_name().unwrap_or(""), e.args()) {
        ("Not", [c]) => return match chance(cx, c, &vars, deep + 1)? { Some(p) => Ok(Some(without(cx, p)?)), None => Ok(None) },
        ("Unequal", [a, b]) => return match chance(cx, &call("Equal", vec![a.clone(), b.clone()]), &vars, deep + 1)? { Some(p) => Ok(Some(without(cx, p)?)), None => Ok(None) },
        ("Or", [a, rest @ ..]) => {
            // P(A or B) = P(A) + P(B) - P(A and B)
            let b = if rest.len() == 1 { rest[0].clone() } else { call("Or", rest.to_vec()) };
            let both = distributed(a, &b);
            let mut v = vec![];
            for (k, c) in [a.clone(), b, both].iter().enumerate() {
                let Some(p) = chance(cx, c, &vars, deep + 1)? else { return Ok(None) };
                v.push(if k == 2 { times(vec![n(-1), p]) } else { p });
            }
            return Ok(Some(cx.value(&plus(v))?));
        }
        _ => {}
    }
    if vars.len() == 1 { return alone(cx, &e, &vars[0].0, &vars[0].1, deep) }
    // a u + b v < c
    if let (true, [a, b]) = (COMPARES.contains(&e.head_name().unwrap_or("")), e.args()) {
        let l = cx.value(&call("Expand", vec![minus(a.clone(), b.clone())]))?;
        if let Some(d) = family_shifted(cx, &l, &vars)? {
            let z = letter(cx)?;
            return chance(cx, &call(e.head_name().unwrap_or(""), vec![z.clone(), d.1]), &[(z, d.0)], deep + 1);
        }
    }
    // One after another: each value of a number with few of them
    let mut endless = false;
    for (k, (x, d)) in vars.iter().enumerate() {
        let Some(a) = few(cx, d)? else { endless |= support(cx, d)?.is_some_and(|s| s.2); continue };
        let rest: Vars = vars.iter().enumerate().filter(|v| v.0 != k).map(|v| v.1.clone()).collect();
        let mut v = vec![];
        for (at, p) in a {
            let Some(q) = chance(cx, &with(&e, x, &at), &rest, deep + 1)? else { return Ok(None) };
            v.push(times(vec![p, q]));
        }
        return Ok(Some(cx.value(&plus(v))?));
    }
    if endless { return Ok(None) }
    if vars.len() > 2 { return in_order(cx, &e, &vars) }
    region(cx, &one(), &e, &vars)
}
/// Three and more numbers with a density in one order, x < y < z: one integral after the other, from the least on.
fn in_order(cx: &mut Cx, e: &Expr, vars: &[(Expr, Expr)]) -> R<Option<Expr>> {
    let mut less: Vec<(Expr, Expr)> = vec![];
    for c in e.args_of("And").unwrap_or(std::slice::from_ref(e)) {
        let turned = match c.head_name() { Some("Less" | "LessEqual") => false, Some("Greater" | "GreaterEqual") => true, _ => return Ok(None) };
        for w in c.args().windows(2) { less.push(if turned { (w[1].clone(), w[0].clone()) } else { (w[0].clone(), w[1].clone()) }) }
    }
    if less.iter().any(|(a, b)| [a, b].iter().any(|t| !vars.iter().any(|v| v.0 == **t))) { return Ok(None) }
    let (mut left, mut row): (Vars, Vars) = (vars.to_vec(), vec![]);
    while !left.is_empty() {
        // The one that nothing left lies below; there has to be just one each time
        let first: Vec<usize> = (0..left.len()).filter(|k| !less.iter().any(|(a, b)| *b == left[*k].0 && left.iter().any(|v| v.0 == *a))).collect();
        let [k] = first[..] else { return Ok(if first.is_empty() { Some(n(0)) } else { None }) };
        row.push(left.remove(k));
    }
    if row.windows(2).all(|w| w[0].1 == w[1].1) { return Ok(Some(quod_expr::Expr::frac(1, (1..=row.len() as i64).product()))) }
    let Some((a, b, _)) = support(cx, &row[0].1)? else { return Ok(None) };
    for v in &row { if support(cx, &v.1)?.is_none_or(|s| s.0 != a || s.1 != b) { return Ok(None) } }
    let t = letter(cx)?;
    let mut g = one();
    for (k, v) in row.iter().enumerate() {
        let u = letter(cx)?;
        let f = formula(cx, &v.1, &u, (&a, &b))?;
        let to = if k + 1 == row.len() { b.clone() } else { t.clone() };
        let assume = call("Rule", vec![Expr::sym("Assumptions"), call("Less", vec![a.clone(), t.clone(), b.clone()])]);
        let term = cx.value(&call("Expand", vec![times(vec![with(&g, &t, &u), f])]))?;
        g = match cx.attempt(&call("Integrate", vec![term, list(vec![u.clone(), a.clone(), to]), assume]), TRY)? { Ok(v) if !v.any(&mut |s| is(s, "Integrate") || s.is_sym("Indeterminate")) && !v.contains(&u) => v, _ => return Ok(None) };
    }
    Ok(Some(cx.value(&call("Simplify", vec![g]))?))
}
fn distributed(a: &Expr, b: &Expr) -> Expr {
    // And over Or, so that only comparisons are left inside
    match b.args_of("Or") { Some(v) => call("Or", v.iter().map(|b| distributed(a, b)).collect()), None => call("And", vec![a.clone(), b.clone()]) }
}
/// The values one by one. If they have no end, all but a part of 10^-17 of them, which makes the answer a machine number.
fn few(cx: &mut Cx, d: &Expr) -> R<Option<Atoms>> {
    if let Some(a) = atoms(cx, d)? { return Ok(Some(a)) }
    let Some((lo, hi, true)) = support(cx, d)? else { return Ok(None) };
    let (Some(a), true) = (lo.as_i64(), hi.is_sym("Infinity")) else { return Ok(None) };
    let (mut v, mut sum) = (vec![], 0.0);
    for k in a..a + 2000 {
        let Some(p) = worth(cx, &ask("PDF", vec![d.clone(), n(k)]))? else { return Ok(None) };
        sum += p;
        v.push((n(k), Expr::real(p)));
        if sum > 0.5 && p < 1e-17 {
            cx.rests_on(Basis::Machine);
            cx.note(say!("The values from {k} on were left out: together they have a chance below 10^-15", k));
            return Ok(Some(v));
        }
    }
    Ok(None)
}
/// A linear form without its constant is of a family, and the constant goes to the other side.
fn family_shifted(cx: &mut Cx, l: &Expr, vars: &[(Expr, Expr)]) -> R<Option<(Expr, Expr)>> {
    let c = cx.value(&vars.iter().fold(l.clone(), |l, v| with(&l, &v.0, &n(0))))?;
    if c.any(&mut |t| t.is_sym("ComplexInfinity") || t.is_sym("Indeterminate")) { return Ok(None) }
    let free = cx.value(&call("Expand", vec![minus(l.clone(), c.clone())]))?;
    Ok(family(cx, &free, vars)?.map(|d| (d, times(vec![n(-1), c]))))
}
/// An event about one number.
fn alone(cx: &mut Cx, e: &Expr, x: &Expr, d: &Expr, deep: usize) -> R<Option<Expr>> {
    let d = &match other_name(cx, d)? { Some(e) => cx.value(&e)?, None => d.clone() };
    if !is_other(d) {
        let v = cx.value(&call("Probability", vec![e.clone(), call("Distributed", vec![x.clone(), d.clone()])]))?;
        return Ok(Some(v).filter(|v| !v.any(&mut |t| is(t, "Probability"))));
    }
    match (d.head_name().unwrap_or(""), d.args()) {
        ("MixtureDistribution", _) => {
            let mut v = vec![];
            for (w, b) in mixed(cx, d)? { match chance(cx, e, &[(x.clone(), b)], deep + 1)? { Some(p) => v.push(times(vec![w, p])), None => return Ok(None) } }
            return Ok(Some(cx.value(&plus(v))?));
        }
        ("TransformedDistribution", _) => {
            let (f, vars) = changed(cx, d)?;
            return chance(cx, &with(e, x, &f), &vars, deep + 1);
        }
        ("CensoredDistribution" | "TruncatedDistribution", [_, base]) => {
            let (a, b, _) = ends(cx, d)?;
            let inner = call("And", vec![call("Less", vec![a.clone(), x.clone()]), call(if is(d, "CensoredDistribution") { "Less" } else { "LessEqual" }, vec![x.clone(), b.clone()]), e.clone()]);
            let Some(p) = chance(cx, &inner, &[(x.clone(), base.clone())], deep + 1)? else { return Ok(None) };
            if is(d, "TruncatedDistribution") { let z = share(cx, base, &a, &b)?; return Ok(Some(cx.value(&over(p, z))?)) }
            let mut v = vec![p];
            for (end, at) in [("LessEqual", &a), ("GreaterEqual", &b)] {
                let t = cx.value(&with(e, x, at))?;
                if yes(&t) { match chance(cx, &call(end, vec![x.clone(), at.clone()]), &[(x.clone(), base.clone())], deep + 1)? { Some(p) => v.push(p), None => return Ok(None) } } else if !no(&t) { return Ok(None) }
            }
            return Ok(Some(cx.value(&plus(v))?));
        }
        _ => {}
    }
    let Some((.., whole)) = support(cx, d)? else { return Ok(None) };
    let Some(all) = plain(e, x) else {
        // x^2 < 4 is written as intervals first
        if deep > 6 { return Ok(None) }
        let r = cx.value(&call("Reduce", vec![e.clone(), x.clone(), Expr::sym("Reals")]))?;
        return if r == *e || is(&r, "Reduce") { Ok(None) } else { chance(cx, &r, &[(x.clone(), d.clone())], deep + 7) };
    };
    let (mut lo, mut hi) = (vec![], vec![]);
    for (h, c) in all {
        let before = || if whole { plus(vec![call("Ceiling", vec![c.clone()]), n(-1)]) } else { c.clone() };
        match h.as_str() {
            "Equal" if !whole => return Ok(Some(n(0))),
            "Equal" => { lo.push(before()); hi.push(c) }
            "Greater" => lo.push(c),
            "GreaterEqual" => lo.push(before()),
            "LessEqual" => hi.push(c),
            _ => hi.push(before()),
        }
    }
    let top = |cx: &mut Cx, h: &str, v: Vec<Expr>| if v.is_empty() { Ok(None) } else { cx.value(&call(h, v)).map(Some) };
    let (lo, hi) = (top(cx, "Max", lo)?, top(cx, "Min", hi)?);
    let v = match (lo, hi) {
        (None, Some(b)) => ask("CDF", vec![d.clone(), b]),
        (Some(a), None) => ask("SurvivalFunction", vec![d.clone(), a]),
        (Some(a), Some(b)) => {
            match cx.decide(&call("LessEqual", vec![a.clone(), b.clone()])) { Some(true) => {} Some(false) => return Ok(Some(n(0))), None => cx.need(call("LessEqual", vec![a.clone(), b.clone()]))? }
            minus(ask("CDF", vec![d.clone(), b]), ask("CDF", vec![d.clone(), a]))
        }
        _ => return Ok(None),
    };
    Ok(Some(cx.value(&v)?))
}
/// Comparisons of `x` with what does not contain it, turned so that `x` stands first.
fn plain(e: &Expr, x: &Expr) -> Option<Vec<(String, Expr)>> {
    let mut v = vec![];
    for c in e.args_of("And").unwrap_or(std::slice::from_ref(e)) {
        let h = c.head_name().filter(|h| COMPARES.contains(h) && *h != "Unequal")?;
        for w in c.args().windows(2) {
            if w[0] == *x && !w[1].contains(x) { v.push((h.to_string(), w[1].clone())) } else if w[1] == *x && !w[0].contains(x) {
                v.push((match h { "Less" => "Greater", "LessEqual" => "GreaterEqual", "Greater" => "Less", "GreaterEqual" => "LessEqual", h => h }.into(), w[0].clone()))
            } else { return None }
        }
    }
    Some(v)
}

// ---------- averages ----------
/// The average of `f` over independent numbers.
pub(crate) fn mean(cx: &mut Cx, f: &Expr, vars: &[(Expr, Expr)]) -> R<Option<Expr>> {
    let vars: Vars = vars.iter().filter(|v| f.contains(&v.0)).cloned().collect();
    match &vars[..] { [] => return Ok(Some(f.clone())), [(x, d)] => return mean_of(cx, f, x, d), _ => {} }
    // Expanded, so that each term is a product of what belongs to one number each
    let g = cx.value(&call("Expand", vec![f.clone()]))?;
    if let Some(t) = g.args_of("Plus") {
        let mut v = vec![];
        for t in t { match mean(cx, t, &vars)? { Some(m) => v.push(m), None => return Ok(None) } }
        return Ok(Some(cx.value(&call("Simplify", vec![plus(v)]))?));
    }
    let g = cx.value(&call("PowerExpand", vec![g.clone()])).ok().filter(|_| g.args_of("Power").is_some_and(|p| is(&p[0], "Times"))).unwrap_or(g);
    if let Some(t) = g.args_of("Times") {
        let mut groups: Vec<Vec<Expr>> = vec![];
        for t in t {
            let near = |g: &Vec<Expr>| vars.iter().any(|v| t.contains(&v.0) && g.iter().any(|e| e.contains(&v.0)));
            let (hit, rest): (Vec<_>, Vec<_>) = groups.into_iter().partition(near);
            groups = rest;
            groups.push([hit.concat(), vec![t.clone()]].concat());
        }
        if groups.len() > 1 {
            let mut v = vec![];
            for g in groups { match mean(cx, &times(g), &vars)? { Some(m) => v.push(m), None => return Ok(None) } }
            return Ok(Some(cx.value(&times(v))?));
        }
    }
    part(cx, &g, &Expr::sym("True"), &vars)
}
/// The average of `f` where `e` holds and of 0 elsewhere.
fn part(cx: &mut Cx, f: &Expr, e: &Expr, vars: &[(Expr, Expr)]) -> R<Option<Expr>> {
    let vars: Vars = vars.iter().filter(|v| f.contains(&v.0) || e.contains(&v.0)).cloned().collect();
    if let Some(all) = together(cx, &vars)? {
        let mut v = vec![];
        for (at, p) in all {
            let put = |e: &Expr| vars.iter().zip(&at).fold(e.clone(), |e, ((x, _), v)| with(&e, x, v));
            let t = cx.value(&put(e))?;
            if yes(&t) { v.push(times(vec![put(f), p])) } else if !no(&t) { return cx.refuse(No::Input, say!("It could not be decided whether {t} holds", t)) }
        }
        return Ok(Some(cx.value(&plus(v))?));
    }
    let e = cx.value(e)?;
    if let [(x, d)] = &vars[..] {
        let Some((lo, hi, whole)) = support(cx, d)? else { return Ok(None) };
        if yes(&e) { return mean_of(cx, f, x, d) }
        let Some(all) = plain(&e, x) else { return Ok(None) };
        let (mut a, mut b) = (vec![lo], vec![hi]);
        for (h, c) in all {
            let up = |k: i64| if whole { plus(vec![call(if k > 0 { "Floor" } else { "Ceiling" }, vec![c.clone()]), n(k)]) } else { c.clone() };
            match h.as_str() { "Greater" => a.push(up(1)), "GreaterEqual" => a.push(if whole { call("Ceiling", vec![c]) } else { c }), "Less" => b.push(up(-1)), "LessEqual" => b.push(if whole { call("Floor", vec![c]) } else { c }), _ => return Ok(None) }
        }
        let (a, b) = (cx.value(&call("Max", a))?, cx.value(&call("Min", b))?);
        if cx.decide(&call("Less", vec![b.clone(), a.clone()])) == Some(true) { return Ok(Some(n(0))) }
        return added(cx, f, x, d, &a, &b, whole);
    }
    for (k, (x, d)) in vars.iter().enumerate() {
        let Some(a) = few(cx, d)? else { continue };
        let rest: Vars = vars.iter().enumerate().filter(|v| v.0 != k).map(|v| v.1.clone()).collect();
        let mut v = vec![];
        for (at, p) in a { match part(cx, &with(f, x, &at), &with(&e, x, &at), &rest)? { Some(m) => v.push(times(vec![p, m])), None => return Ok(None) } }
        return Ok(Some(cx.value(&plus(v))?));
    }
    if vars.len() != 2 { return Ok(None) }
    // The larger of two is one of them, and which one is an event of its own
    let mut bend = None;
    f.any(&mut |t| { if bend.is_none() && (is(t, "Abs") || (is(t, "Max") || is(t, "Min")) && t.len() == 2) && vars.iter().any(|v| t.contains(&v.0)) { bend = Some(t.clone()) } false });
    if let Some(t) = bend {
        let (a, b) = if is(&t, "Abs") { (t.args()[0].clone(), times(vec![n(-1), t.args()[0].clone()])) } else { (t.args()[0].clone(), t.args()[1].clone()) };
        let mut v = vec![];
        for (a, b) in [(&a, &b), (&b, &a)] {
            let when = call(if is(&t, "Min") { "Less" } else { "Greater" }, vec![a.clone(), b.clone()]);
            let when = cx.value(&if yes(&e) { when } else { call("And", vec![e.clone(), when]) })?;
            let g = cx.value(&with(f, &t, a))?;
            match part(cx, &g, &when, &vars)? { Some(m) => v.push(m), None => return Ok(None) }
        }
        return Ok(Some(cx.value(&call("Simplify", vec![plus(v)]))?));
    }
    region(cx, f, &open(&e), &vars)
}

// ---------- two numbers with a density ----------
/// `e < 0`, as it is for the inner number `x`.
enum Bound {
    /// Below `-b/a` where `a` is above 0, and above it where `a` is below 0.
    Line { a: Expr, at: Expr },
    /// Between the two roots of this.
    Between(Expr),
    /// A condition on the outer number alone.
    Outer(Expr),
}
const TRY: u64 = 30_000_000;
fn region(cx: &mut Cx, g: &Expr, e: &Expr, vars: &[(Expr, Expr)]) -> R<Option<Expr>> {
    if let Some(v) = e.args_of("Or") {
        // One after the other, and what both have in common once
        let (a, b) = (v[0].clone(), if v.len() == 2 { v[1].clone() } else { call("Or", v[1..].to_vec()) });
        let both = distributed(&a, &b);
        let mut s = vec![];
        for (k, c) in [a, b, both].iter().enumerate() { match region(cx, g, c, vars)? { Some(p) => s.push(if k == 2 { times(vec![n(-1), p]) } else { p }), None => return Ok(None) } }
        return Ok(Some(cx.value(&plus(s))?));
    }
    let mut less = vec![];
    if !yes(e) {
        for c in e.args_of("And").unwrap_or(std::slice::from_ref(e)) {
            if no(c) { return Ok(Some(n(0))) }
            let c = open(c);
            if let Some(v) = c.args_of("Or") {
                let rest: Vec<Expr> = e.args_of("And").unwrap_or(&[]).iter().filter(|x| open(x) != c).cloned().collect();
                let all = v.iter().map(|o| call("And", [vec![o.clone()], rest.clone()].concat())).collect();
                return region(cx, g, &call("Or", all), vars);
            }
            for c in c.args_of("And").unwrap_or(std::slice::from_ref(&c)) {
                let Some(h) = c.head_name() else { return Ok(None) };
                for w in c.args().windows(2) {
                    match h { "Less" | "LessEqual" => less.push(minus(w[0].clone(), w[1].clone())), "Greater" | "GreaterEqual" => less.push(minus(w[1].clone(), w[0].clone())), "Equal" => return Ok(Some(n(0))), _ => return Ok(None) }
                }
            }
        }
    }
    let mut v: Vec<Expr> = vec![];
    for e in less { v.push(cx.value(&call("Expand", vec![e]))?) }
    for turn in [false, true] {
        let (x, y) = if turn { (&vars[1], &vars[0]) } else { (&vars[0], &vars[1]) };
        let Some(p) = strips(cx, g, &v, x, y)? else { continue };
        return Ok(if near(cx, g, &v, vars, &p)? { Some(p) } else { None });
    }
    Ok(None)
}
fn zeros(cx: &mut Cx, e: &Expr, y: &Expr) -> R<Option<Vec<Expr>>> {
    if !e.contains(y) { return Ok(Some(vec![])) }
    let s = cx.value(&call("D", vec![e.clone(), y.clone()]))?;
    if !s.contains(y) {
        let c = with(e, y, &n(0));
        return Ok(Some(vec![cx.value(&times(vec![n(-1), over(c, s)]))?]));
    }
    let v = match cx.attempt(&call("Solve", vec![call("Equal", vec![e.clone(), n(0)]), y.clone(), Expr::sym("Reals")]), 5_000_000)? { Ok(v) => v, Err(_) => return Ok(None) };
    let Some(v) = v.args_of("List") else { return Ok(None) };
    Ok(v.iter().map(|r| r.args_of("List").and_then(|r| r.first()?.args_of("Rule")?.get(1).cloned())).collect())
}
fn strips(cx: &mut Cx, g: &Expr, less: &[Expr], (x, dx): &(Expr, Expr), (y, dy): &(Expr, Expr)) -> R<Option<Expr>> {
    let (Some((a, b, _)), Some((c, d, _))) = (support(cx, dx)?, support(cx, dy)?) else { return Ok(None) };
    let (Some(a0), Some(b0), Some(c0), Some(d0)) = (worth(cx, &a)?, worth(cx, &b)?, worth(cx, &c)?, worth(cx, &d)?) else { return Ok(None) };
    let (mut bounds, mut cuts, mut curves) = (vec![], vec![], vec![]);
    if a0.is_finite() { curves.push(a.clone()) }
    if b0.is_finite() { curves.push(b.clone()) }
    for e in less {
        if !e.contains(x) { cuts.push(e.clone()); bounds.push(Bound::Outer(e.clone())); continue }
        let s = cx.value(&call("D", vec![e.clone(), x.clone()]))?;
        let base = cx.value(&with(e, x, &n(0)))?;
        if !s.contains(x) {
            let at = cx.value(&times(vec![n(-1), over(base, s.clone())]))?;
            if s.contains(y) { cuts.push(s.clone()) }
            curves.push(at.clone());
            bounds.push(Bound::Line { a: s, at });
            continue;
        }
        let q = cx.value(&call("D", vec![s.clone(), x.clone()]))?;
        let start = cx.value(&with(&s, x, &n(0)))?;
        if q.contains(x) || q.contains(y) || start.as_i64() != Some(0) || worth(cx, &q)?.is_none_or(|q| q <= 0.0) { return Ok(None) }
        let r = cx.value(&over(times(vec![n(-2), base]), q))?;
        cuts.push(r.clone());
        let root = call("Sqrt", vec![r.clone()]);
        curves.push(root.clone());
        curves.push(times(vec![n(-1), root]));
        bounds.push(Bound::Between(r));
    }
    for i in 0..curves.len() { for j in 0..i { let e = cx.value(&minus(curves[i].clone(), curves[j].clone()))?; if e.contains(y) { cuts.push(e) } } }
    let mut at: Vec<(f64, Expr)> = vec![(c0, c), (d0, d)];
    for e in cuts {
        let Some(z) = zeros(cx, &e, y)? else { return Ok(None) };
        for z in z { match worth(cx, &z)? { Some(k) if k > c0 && k < d0 => at.push((k, z)), Some(_) => {} None => return Ok(None) } }
    }
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    at.dedup_by(|a, b| a.0 == b.0 || (a.0 - b.0).abs() < 1e-12 * a.0.abs().max(1.0));
    let mut all = vec![];
    for w in at.windows(2) {
        let (p, q) = (w[0].0, w[1].0);
        let mid = Expr::real(match (p.is_finite(), q.is_finite()) { (true, true) => 0.5 * (p + q), (true, false) => p + 1.0, (false, true) => q - 1.0, _ => 0.1 });
        let here = |cx: &mut Cx, e: &Expr| -> R<Option<f64>> { worth(cx, &with(e, y, &mid)) };
        let (mut lo, mut hi, mut empty) = ((a0, a.clone()), (b0, b.clone()), false);
        for bound in &bounds {
            match bound {
                Bound::Outer(e) => match here(cx, e)? { Some(v) => empty |= v >= 0.0, None => return Ok(None) },
                Bound::Line { a, at } => { let (Some(s), Some(v)) = (here(cx, a)?, here(cx, at)?) else { return Ok(None) }; if s > 0.0 { if v < hi.0 { hi = (v, at.clone()) } } else if v > lo.0 { lo = (v, at.clone()) } }
                Bound::Between(r) => {
                    let Some(v) = here(cx, r)? else { return Ok(None) };
                    if v <= 0.0 { empty = true; continue }
                    let root = call("Sqrt", vec![r.clone()]);
                    if v.sqrt() < hi.0 { hi = (v.sqrt(), root.clone()) }
                    if -v.sqrt() > lo.0 { lo = (-v.sqrt(), times(vec![n(-1), root])) }
                }
            }
        }
        if empty || lo.0 >= hi.0 { continue }
        let strip = (&w[0].1, &w[1].1);
        let inner = if g.contains(x) {
            let t = letter(cx)?;
            let f = formula(cx, dx, &t, (&a, &b))?;
            if f.any(&mut |t| is(t, "Piecewise") || is(t, "If") || is(t, "Abs")) { return Ok(None) }
            let assume = call("Rule", vec![Expr::sym("Assumptions"), call("Less", vec![strip.0.clone(), y.clone(), strip.1.clone()])]);
            match cx.attempt(&call("Integrate", vec![times(vec![with(g, x, &t), f]), list(vec![t.clone(), lo.1.clone(), hi.1.clone()]), assume]), TRY)? { Ok(v) if !v.any(&mut |s| is(s, "Integrate")) && !v.contains(&t) => v, _ => return Ok(None) }
        } else {
            let below = |cx: &mut Cx, e: &Expr, end: bool| -> R<Option<Expr>> {
                if end { return Ok(None) }
                let v = cx.value(&ask("CDF", vec![dx.clone(), e.clone()]))?;
                Ok(Some(picked(cx, &v, y, strip, true)?.unwrap_or(v)))
            };
            let f = below(cx, &lo.1, lo.0 == a0)?.unwrap_or(n(0));
            let h = below(cx, &hi.1, hi.0 == b0)?.unwrap_or(n(1));
            times(vec![g.clone(), minus(h, f)])
        };
        let t = letter(cx)?;
        let py = formula(cx, dy, &t, strip)?;
        let term = cx.value(&call("Expand", vec![times(vec![with(&inner, y, &t), py])]))?;
        let range = list(vec![t.clone(), strip.0.clone(), strip.1.clone()]);
        let exact = match cx.attempt(&call("Integrate", vec![term.clone(), range.clone()]), TRY)? { Ok(v) if !v.any(&mut |s| is(s, "Integrate") || s.is_sym("Indeterminate")) && !v.contains(&t) => Some(v), _ => None };
        match exact {
            Some(v) => all.push(v),
            None => match cx.attempt(&call("NIntegrate", vec![term, range]), TRY)? { Ok(v) if quod_area::draw::num(&v).is_some() => { cx.rests_on(Basis::Machine); all.push(v) } _ => return Ok(None) },
        }
    }
    Ok(Some(cx.value(&call("Simplify", vec![plus(all)]))?))
}
/// The same with 48 x 48 places of equal chance, with numbers for the letters. That finds a wrong strip or a wrong branch of an
/// integral, though not a wrong digit.
fn near(cx: &mut Cx, g: &Expr, less: &[Expr], vars: &[(Expr, Expr)], p: &Expr) -> R<bool> {
    const SIDE: usize = 48;
    let all = list([vec![g.clone(), p.clone()], less.to_vec(), vars.iter().map(|v| v.1.clone()).collect()].concat());
    let letters: Vec<Expr> = all.variables().into_iter().filter(|s| !vars.iter().any(|v| v.0 == *s)).collect();
    let put = |e: &Expr| letters.iter().enumerate().fold(e.clone(), |e, (k, s)| with(&e, s, &Expr::real([1.3, 0.7, 2.1, 1.7, 0.45, 2.6][k % 6])));
    let Some(want) = worth(cx, &put(p))? else { return Ok(false) };
    let mut q: Vec<Vec<f64>> = vec![];
    for (_, d) in vars {
        let mut v = vec![];
        for k in 0..SIDE { match worth(cx, &ask("Quantile", vec![put(d), Expr::real((k as f64 + 0.5) / SIDE as f64)]))? { Some(x) => v.push(x), None => return Ok(false) } }
        q.push(v);
    }
    let fs: Vec<Expr> = [vec![put(g)], less.iter().map(put).collect()].concat();
    let Ok(f) = cx.compile(&fs, &[vars[0].0.clone(), vars[1].0.clone()]) else { return Ok(false) };
    let (mut sum, mut size) = (0.0, 0.0);
    for x in &q[0] { for y in &q[1] {
        let Some(v) = f.run(&[*x, *y]) else { continue };
        if v[1..].iter().all(|v| *v < 0.0) { sum += v[0]; size += v[0].abs() }
    } }
    let k = (SIDE * SIDE) as f64;
    let (sum, size) = (sum / k, size / k);
    // The ends that a grid leaves out weigh more in an average than in a chance
    let room = if g.as_i64() == Some(1) { 0.04 } else { 0.03 + 0.15 * size.max(want.abs()) };
    Ok((sum - want).abs() < room)
}

// ---------- several numbers from one distribution ----------
fn linear(cx: &mut Cx, f: &Expr, x: &[Expr]) -> R<Option<(Vec<Expr>, Expr)>> {
    let mut c = vec![];
    for x in x { let d = cx.value(&call("D", vec![f.clone(), x.clone()]))?; c.push(d) }
    if c.iter().any(|c| x.iter().any(|x| c.contains(x))) { return Ok(None) }
    Ok(Some((c, cx.value(&x.iter().fold(f.clone(), |f, x| with(&f, x, &n(0))))?)))
}
fn counts(cx: &mut Cx, d: &Expr) -> R<Option<Vec<Vec<Expr>>>> {
    let (Some(m), Some(p)) = (d.args()[0].as_i64(), d.args().get(1)) else { return Ok(None) };
    let k = p.len();
    let mut v: Vec<Vec<i64>> = vec![vec![]];
    for _ in 1..k { v = v.into_iter().flat_map(|a| { let s: i64 = a.iter().sum(); (0..=m - s).map(move |j| [a.clone(), vec![j]].concat()) }).collect(); if v.len() > 20_000 { return cx.refuse(No::Unsupported, "These are too many cases to count") } }
    Ok(Some(v.into_iter().map(|a| { let s: i64 = a.iter().sum(); a.into_iter().chain([m - s]).map(n).collect() }).collect()))
}
fn together_chance(cx: &mut Cx, e: &Expr, x: &[Expr], d: &Expr) -> R<Option<Expr>> {
    if is(d, "MultinomialDistribution") {
        many_mean(cx, std::slice::from_ref(d))?;
        let Some(all) = counts(cx, d)? else { return Ok(None) };
        if x.len() != d.args()[1].len() { return cx.refuse(No::Input, "There are not as many names as kinds") }
        let mut v = vec![];
        for at in all { let t = cx.value(&x.iter().zip(&at).fold(e.clone(), |e, (x, v)| with(&e, x, v)))?; if yes(&t) { v.push(ask("PDF", vec![d.clone(), list(at)])) } else if !no(&t) { return Ok(None) } }
        return Ok(Some(cx.value(&plus(v.into_iter().map(|p| match p.args() { [d, at] => multinomial(d, at), _ => p }).collect()))?));
    }
    let (m, s) = normal_of(cx, d)?;
    if x.len() != m.len() { return cx.refuse(No::Input, "There are not as many names as numbers in this distribution") }
    let e = open(&cx.value(e)?);
    if yes(&e) || no(&e) { return Ok(Some(n(yes(&e) as i64))) }
    let along = |cx: &mut Cx, f: &Expr| -> R<Option<(Expr, Expr)>> {
        let Some((c, k)) = linear(cx, f, x)? else { return Ok(None) };
        let mean = cx.value(&plus(c.iter().zip(&m).map(|(c, m)| times(vec![c.clone(), m.clone()])).chain([k]).collect()))?;
        let var = cx.value(&plus((0..m.len()).flat_map(|i| (0..m.len()).map(move |j| (i, j))).map(|(i, j)| times(vec![c[i].clone(), c[j].clone(), s[i][j].clone()])).collect()))?;
        Ok(Some((mean, var)))
    };
    // Every comparison of a linear form is one about a normal number
    if let (true, [a, b]) = (COMPARES.contains(&e.head_name().unwrap_or("")), e.args()) {
        let Some((mean, var)) = along(cx, &minus(a.clone(), b.clone()))? else { return Ok(None) };
        let z = letter(cx)?;
        return chance(cx, &call(e.head_name().unwrap_or(""), vec![z.clone(), n(0)]), &[(z, call("NormalDistribution", vec![mean, call("Sqrt", vec![var])]))], 0);
    }
    if let Some([a, b]) = e.args_of("And") {
        // Two half planes through the middle: 1/4 + ArcSin[r]/(2 Pi)
        let mut l = vec![];
        let mut same = vec![];
        for c in [a, b] {
            let Some([p, q]) = c.head_name().filter(|h| COMPARES[..4].contains(h)).map(|_| c.args()) else { return Ok(None) };
            let Some((mean, _)) = along(cx, &minus(p.clone(), q.clone()))? else { return Ok(None) };
            let f = minus(p.clone(), q.clone());
            // A strip between two bounds of one form
            same.push((c.clone(), linear(cx, &f, x)?));
            if mean.as_i64() != Some(0) { continue }
            l.push(if c.head_name().is_some_and(|h| h.starts_with("Less")) { times(vec![n(-1), f]) } else { f });
        }
        if let [(c, Some((u, _))), (d, Some((v, _)))] = &same[..] {
            let neg: Vec<Expr> = v.iter().map(|v| cx.value(&times(vec![n(-1), v.clone()]))).collect::<R<_>>()?;
            if u == v || *u == neg {
                let form = plus(u.iter().zip(x).map(|(c, x)| times(vec![c.clone(), x.clone()])).collect());
                let Some((mean, var)) = along(cx, &form)? else { return Ok(None) };
                let z = letter(cx)?;
                let mut both = vec![];
                for (e, t) in [(c, false), (d, u != v)] {
                    let k = cx.value(&x.iter().fold(minus(e.args()[0].clone(), e.args()[1].clone()), |f, x| with(&f, x, &n(0))))?;
                    let zz = if t { times(vec![n(-1), z.clone()]) } else { z.clone() };
                    both.push(cx.value(&call("Reduce", vec![call(e.head_name().unwrap_or(""), vec![plus(vec![zz, k]), n(0)]), z.clone(), Expr::sym("Reals")]))?);
                }
                return chance(cx, &call("And", both), &[(z, call("NormalDistribution", vec![mean, call("Sqrt", vec![var])]))], 0);
            }
        }
        if let [f, g] = &l[..] {
            let (Some(vf), Some(vg), Some(vs)) = (along(cx, f)?, along(cx, g)?, along(cx, &plus(vec![f.clone(), g.clone()]))?) else { return Ok(None) };
            let c = over(minus(minus(vs.1, vf.1.clone()), vg.1.clone()), n(2));
            let r = over(c, call("Sqrt", vec![times(vec![vf.1, vg.1])]));
            return Ok(Some(cx.value(&call("Simplify", vec![plus(vec![Expr::frac(1, 4), over(call("ArcSin", vec![r]), times(vec![n(2), Expr::sym("Pi")]))])]))?));
        }
    }
    cx.refuse(No::Unsupported, "For normal numbers that depend on each other this knows one comparison of a sum of them, or two through the middle")
}
fn multinomial(d: &Expr, at: &Expr) -> Expr {
    let p = &d.args()[1];
    times([vec![call("Multinomial", at.args().to_vec())], p.args().iter().zip(at.args()).filter(|(_, k)| k.as_i64() != Some(0)).map(|(p, k)| pow(p, k.clone())).collect()].concat())
}
fn together_mean(cx: &mut Cx, f: &Expr, x: &[Expr], d: &Expr) -> R<Option<Expr>> {
    let (mu, t) = match (many_mean(cx, std::slice::from_ref(d))?, covariance(cx, std::slice::from_ref(d))?) { (Out::Eval(m), Out::Eval(t)) => (cx.value(&m)?, cx.value(&t)?), _ => return Ok(None) };
    if mu.len() != x.len() { return cx.refuse(No::Input, "There are not as many names as numbers in this distribution") }
    // Up to squares the means and the table of variances say everything
    let zero = |e: &Expr| x.iter().fold(e.clone(), |e, x| with(&e, x, &n(0)));
    let mut v = vec![zero(f)];
    let mut second = vec![];
    for i in 0..x.len() {
        let a = cx.value(&call("D", vec![f.clone(), x[i].clone()]))?;
        v.push(times(vec![zero(&a), mu.args()[i].clone()]));
        for j in 0..x.len() {
            let b = cx.value(&call("D", vec![a.clone(), x[j].clone()]))?;
            if x.iter().any(|x| b.contains(x)) { second.clear(); return if is(d, "MultinomialDistribution") { by_count(cx, f, x, d) } else { cx.refuse(No::Unsupported, "For numbers that depend on each other this knows averages of sums, products of two and squares") } }
            let c = t.args()[i].at(j).unwrap_or(n(0));
            second.push(times(vec![Expr::frac(1, 2), b, plus(vec![c, times(vec![mu.args()[i].clone(), mu.args()[j].clone()])])]));
        }
    }
    v.extend(second);
    Ok(Some(cx.value(&call("Simplify", vec![plus(v)]))?))
}
fn by_count(cx: &mut Cx, f: &Expr, x: &[Expr], d: &Expr) -> R<Option<Expr>> {
    let Some(all) = counts(cx, d)? else { return Ok(None) };
    let v = all.into_iter().map(|at| times(vec![x.iter().zip(&at).fold(f.clone(), |f, (x, v)| with(&f, x, v)), multinomial(d, &list(at))])).collect();
    Ok(Some(cx.value(&plus(v))?))
}
