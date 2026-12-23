//! What `cx.solve` does with a `Model`: units are checked and taken out, the kernel solves the equations, and every answer
//! is put into every relation before it is given out. There is no second solver.
use crate::gate::dims;
use crate::table::Table;
use quod_area::{forms, unit, Solved};
use quod_expr::Expr;
use quod_kernel::{Cx, Kind, Stop};

struct Letter {
    name: Expr,
    unit: unit::Unit,
    text: String,
    range: [Expr; 2],
}
/// Refuses with a sentence if it cannot say. The answers are lists of rules with the units of the letters.
pub fn solve(cx: &mut Cx, t: &Table, m: &Expr, units: u64) -> Result<Solved, Stop> {
    let Some([letters, relations, wanted]) = m.args_of("Model") else { return cx.refuse(Kind::Input, "This is no model") };
    if let Some(r) = wanted.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() != Some("find")) {
        return cx.refuse(Kind::Unsupported, format!("A model with {} cannot be worked out yet", r[0]));
    }
    let (mut open, mut known): (Vec<Letter>, Vec<(Expr, Expr, unit::Dim)>) = (vec![], vec![]);
    for l in letters.args() {
        let [name, range, about] = l.args() else { return cx.refuse(Kind::Input, "A letter of a model has a name, a range and what is known of it") };
        let text = forms::said(about, "unit").and_then(Expr::as_str).unwrap_or("").to_string();
        let Some(u) = unit::unit(&text) else { return cx.refuse(Kind::Input, format!("The unit {text} is not known here")) };
        let name = Expr::sym(name.as_str().unwrap_or(""));
        match forms::said(about, "given") {
            Some(v) => {
                let Some((v, d)) = unit::base(v).filter(|b| b.1 == u.dim) else { return cx.refuse(Kind::Input, format!("{} is not given in {}", t.say(&name), if text.is_empty() { "a plain number" } else { &text })) };
                known.push((name, v, d));
            }
            None => {
                let end = |e: &Expr| if e.args_of("Quantity").is_some() { unit::base(e).map(|b| b.0).unwrap_or(e.clone()) } else if e.is_number() { u.base(e.clone()) } else { e.clone() };
                open.push(Letter { name, text, range: [end(&range.args()[0]), end(&range.args()[1])], unit: u });
            }
        }
    }
    let of = |n: &str| open.iter().find(|l| l.name.is_sym(n)).map(|l| l.unit.dim).or(known.iter().find(|k| k.0.is_sym(n)).map(|k| k.2)).map(unit::si);
    let mut all = vec![];
    for r in relations.args() {
        if r.any(&mut |t| t.head_name().is_some_and(|h| forms::RESERVED.contains(&h))) {
            return cx.refuse(Kind::Unsupported, format!("{} is a relation that cannot be worked out yet", t.say(r)));
        }
        if let Some(x) = r.variables().into_iter().find(|x| x.as_sym().is_some_and(|s| of(s.name()).is_none())) {
            return cx.refuse(Kind::Input, format!("{x} is not among the letters of the model"));
        }
        let d: Vec<_> = r.args().iter().map(|a| dims(a, &of)).collect();
        // 0 is 0 of everything
        let same = d.iter().zip(r.args()).all(|(x, a)| x.is_some() && (*x == d[0] || a.is_int(0) || r.args()[0].is_int(0)));
        if !same {
            return cx.refuse(Kind::Input, format!("In {} there are units of different things", t.say(r)));
        }
        all.push(known.iter().fold(unit::plain(r), |r, k| r.subst_raw(&k.0, &k.1)));
    }
    let names: Vec<Expr> = open.iter().map(|l| l.name.clone()).collect();
    let has = |e: &Expr| names.iter().any(|n| e.contains(n));
    // What has no letter left is true or not
    for (k, r) in all.iter().enumerate().filter(|x| !has(x.1)) {
        match cx.decide(r) {
            Some(true) => {}
            Some(false) => return Ok(Solved::Contradiction(vec![k])),
            None => return cx.refuse(Kind::Unsupported, format!("It cannot be decided here whether {} holds", t.say(&relations.args()[k]))),
        }
    }
    let equations: Vec<Expr> = all.iter().filter(|r| r.head_name() == Some("Equal") && has(r)).cloned().collect();
    let first = |v: &[Expr]| Expr::list(v.to_vec());
    if equations.is_empty() {
        return if names.is_empty() { Ok(Solved::All(vec![first(&[])])) } else { Ok(Solved::Free(first(&[]), names)) };
    }
    // Of polynomials with fractions every solution is found, and several other equations are not asked for at once
    let whole = |e: &Expr| !e.any(&mut |t| t.as_real().is_some() || t.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times" | "Power" | "Equal" | "Rational")) || t.args_of("Power").is_some_and(|a| a[1].as_i64().is_none()));
    let sure = equations.iter().all(whole);
    if !sure && names.len() > 1 {
        return cx.refuse(Kind::Unsupported, "Several equations that are not all polynomials with exact numbers cannot be solved together yet");
    }
    let found = cx.attempt(&Expr::call("Solve", vec![first(&equations), first(&names)]), units)?;
    let found = match found {
        Err(m) => return cx.refuse(Kind::Unsupported, m.text),
        Ok(v) if v.is_list() && v.args().iter().all(|s| s.is_list() && s.args().iter().all(|r| r.args_of("Rule").is_some())) => v,
        Ok(_) => return cx.refuse(Kind::Unsupported, "These equations cannot be solved here"),
    };
    if found.is_empty() {
        return Ok(if sure { Solved::Contradiction((0..all.len()).collect()) } else { Solved::Some(vec![]) });
    }
    let (mut out, mut sure) = (vec![], sure);
    for s in found.args() {
        let value = |l: &Letter| s.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0] == l.name).map(|r| r[1].clone());
        let free: Vec<Expr> = open.iter().filter(|l| value(l).is_none()).map(|l| l.name.clone()).collect();
        if !free.is_empty() || s.args().iter().any(|r| r.args_of("Rule").is_some_and(|r| !r[1].variables().is_empty())) {
            return Ok(Solved::Free(s.clone(), free));
        }
        let v: Vec<Expr> = open.iter().filter_map(value).collect();
        if v.iter().any(|v| v.any(&mut |t| t.head_name() == Some("Complex") || t.is_sym("I"))) {
            continue;
        }
        let mut tests: Vec<Expr> = all.iter().map(|r| names.iter().zip(&v).fold(r.clone(), |r, (n, v)| r.subst_raw(n, v))).collect();
        tests.extend(open.iter().zip(&v).flat_map(|(l, v)| [(&l.range[0], v), (v, &l.range[1])]).filter(|(a, b)| !a.any(&mut |t| t.is_sym("Infinity")) && !b.any(&mut |t| t.is_sym("Infinity"))).map(|(a, b)| Expr::call("LessEqual", vec![a.clone(), b.clone()])));
        let held: Vec<Option<bool>> = tests.iter().map(|t| cx.decide(t)).collect();
        if held.contains(&Some(false)) {
            continue;
        }
        sure &= !held.contains(&None);
        let mut rules = vec![];
        for (l, v) in open.iter().zip(v) {
            let v = unit::quantity(cx.value(&l.unit.show(v))?, &l.text);
            rules.push(Expr::call("Rule", vec![Expr::str(l.name.to_string()), v]));
        }
        out.push(Expr::list(rules));
    }
    Ok(if sure { Solved::All(out) } else { Solved::Some(out) })
}
