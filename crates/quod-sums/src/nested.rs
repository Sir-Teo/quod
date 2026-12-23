//! `Sum` with any number of ranges: steps, lists of values, sums inside sums. Conditions on
//! an inner sum are settled over the whole outer range, or the outer sum is written out.
use crate::facts::{discharge, evaluate, settled, simplest};
use crate::outcome::{Outcome, Status};
use crate::sums;
use crate::util::{self, n as int};
use quod_expr::Expr;
use quod_num::Rat;

#[derive(Clone, Debug)]
struct Range {
    k: Expr,
    lo: Expr,
    hi: Expr,
}
/// One range of a sum over a plain index, or the values it takes.
enum Read {
    Plain(Range),
    /// k = lo + step * j for j from 0 to count
    Step(Expr, Expr, Expr, Expr),
    Values(Expr, Vec<Expr>),
}
/// Largest whole j with j step <= hi - lo, for a symbolic hi whose multiples are whole.
fn steps(lo: &Expr, hi: &Expr, d: &Rat) -> Option<Expr> {
    if hi.is_sym("Infinity") {
        return (!d.is_neg()).then(|| hi.clone());
    }
    let q = util::expand(&util::mul(&util::sub(hi, lo), &Expr::rat(d.recip())));
    if let Some(q) = q.as_rat() {
        return Some(Expr::int(q.floor()));
    }
    let ts = q.args_of("Plus").map_or(vec![q.clone()], |v| v.to_vec());
    let ts = ts.iter().map(|t| match t.as_rat() {
        Some(r) => Some(Expr::int(r.floor())),
        None => util::coeff(t).0.is_int().then(|| t.clone()),
    });
    Some(util::sum(ts.collect::<Option<_>>()?))
}
fn read(r: &Expr) -> Result<Read, String> {
    let bad = || format!("{r} is not a range: write {{k, lo, hi}}, {{k, lo, hi, step}} or {{k, {{values}}}}");
    let a = r.args_of("List").ok_or_else(bad)?;
    let k = a.first().filter(|k| k.as_sym().is_some()).ok_or_else(bad)?.clone();
    if quod_expr::is_constant(k.as_sym().unwrap().name()) {
        return Err(format!("{k} has a fixed value, so it cannot be a summation index"));
    }
    match a {
        [_, v] if v.args_of("List").is_some() => Ok(Read::Values(k, v.args().to_vec())),
        [_, hi] => Ok(Read::Plain(Range { k, lo: int(1), hi: hi.clone() })),
        [_, lo, hi] => Ok(Read::Plain(Range { k, lo: lo.clone(), hi: hi.clone() })),
        [_, lo, hi, d] => {
            let d = util::tidy(d);
            let s = d.as_rat().filter(|d| !d.is_zero()).ok_or("the step must be a number other than 0")?;
            if s.is_one() {
                return Ok(Read::Plain(Range { k, lo: lo.clone(), hi: hi.clone() }));
            }
            let n = steps(lo, hi, &s).ok_or(format!("the number of steps from {lo} to {hi} is not a whole number for every whole value of the variables"))?;
            Ok(Read::Step(k, lo.clone(), d, n))
        }
        _ => Err(bad()),
    }
}
/// The answer to `Sum[f, r1, r2, ...]`; the last range is the innermost.
pub fn sum(f: &Expr, rs: &[Expr]) -> Outcome {
    let of: Vec<String> = rs.iter().map(|r| r.to_string()).collect();
    let text = format!("the sum of {f} over {}", of.join(", then "));
    let mut left = 20_000;
    let o = ranges(f, rs, &mut left).unwrap_or_else(Outcome::refused);
    if rs.len() == 1 && !o.read.is_empty() { o } else { o.read(text) }
}
fn ranges(f: &Expr, rs: &[Expr], left: &mut usize) -> Result<Outcome, String> {
    // a sum inside the summand joins the list of ranges
    if let Some((g, more)) = inner(f, rs) {
        let all: Vec<Expr> = rs.iter().cloned().chain(more).collect();
        return ranges(&g, &all, left);
    }
    // steps and lists of values become plain ranges or are written out
    let mut plain: Vec<Range> = vec![];
    for (i, r) in rs.iter().enumerate() {
        match read(r)? {
            Read::Plain(r) => plain.push(r),
            Read::Step(k, lo, d, n) => {
                let at = util::add(&lo, &util::mul(&d, &k));
                let to = |e: &Expr| e.subst_raw(&k, &at);
                let mut all = rs[..i].to_vec();
                all.push(Expr::list(vec![k.clone(), int(0), n]));
                all.extend(rs[i + 1..].iter().map(|r| Expr::list(r.args().iter().enumerate().map(|(i, x)| if i == 0 { x.clone() } else { to(x) }).collect())));
                return ranges(&to(f), &all, left);
            }
            Read::Values(k, v) if i == 0 => {
                return outer(&v, |x| {
                    let to = |e: &Expr| e.subst_raw(&k, x);
                    let rest: Vec<Expr> = rs[1..].iter().map(to).collect();
                    (to(f), rest)
                }, left);
            }
            Read::Values(..) => {
                let Read::Plain(r) = read(&rs[0])? else { return Err("a list of values under a stepped sum is not supported".into()) };
                return written_out(f, &r, &rs[1..], left).unwrap_or(Err("a list of values may only follow ranges between whole numbers".into()));
            }
        }
    }
    if let [r] = &plain[..] {
        return Ok(sums::sum(f, &r.k, &r.lo, &r.hi));
    }
    for (i, r) in plain.iter().enumerate() {
        if plain[..i].iter().any(|q| q.k == r.k) {
            return Err(format!("{} is used for two different ranges", r.k));
        }
        if let Some(q) = plain[i + 1..].iter().find(|q| r.lo.contains(&q.k) || r.hi.contains(&q.k)) {
            return Err(format!("the limits of {} may not depend on {}, which runs inside it", r.k, q.k));
        }
    }
    let why = match by_formula(f, &plain) {
        Ok(o) => return Ok(o),
        Err(e) => e,
    };
    written_out(f, &plain[0], &rs[1..], left).unwrap_or(Err(why))
}
/// f = c Sum[g, more] with c free of the inner indices.
fn inner(f: &Expr, rs: &[Expr]) -> Option<(Expr, Vec<Expr>)> {
    let fs = f.args_of("Times").map_or(vec![f.clone()], |v| v.to_vec());
    let i = fs.iter().position(|x| x.args_of("Sum").is_some_and(|a| a.len() > 1))?;
    let a = fs[i].args();
    let ks: Vec<&Expr> = a[1..].iter().filter_map(|r| r.args().first()).collect();
    let used = |k: &Expr| rs.iter().any(|r| r.contains(k)) || fs.iter().enumerate().any(|(j, x)| j != i && x.contains(k));
    if ks.iter().any(|k| used(k)) {
        return None;
    }
    let g = Expr::call("Times", fs.iter().enumerate().map(|(j, x)| if j == i { a[0].clone() } else { x.clone() }).collect());
    Some((if fs.len() == 1 { a[0].clone() } else { g }, a[1..].to_vec()))
}
/// Sum from the inside out with formulas that hold on every outer range.
fn by_formula(f: &Expr, rs: &[Range]) -> Result<Outcome, String> {
    let mut f = f.clone();
    let mut conds: Vec<Expr> = vec![];
    let mut notes = vec![];
    for (i, r) in rs.iter().enumerate().rev() {
        let mut o = sums::sum(&f, &r.k, &r.lo, &r.hi);
        if i > 0 && o.status != Status::Exact {
            return Err(format!("the inner sum over {} has no exact formula: {}", r.k, o.reason));
        }
        conds = discharge(&conds, &r.k, &r.lo, &r.hi).ok_or(format!("the formula for the inner sum does not hold on the whole range of {}", r.k))?;
        match &o.value {
            None => return Err(o.reason),
            Some(v) if i > 0 => {
                if v.any(&mut |x| matches!(x.head_name(), Some("DifferenceRoot"))) || [v].iter().any(|v| v.is_sym("Infinity") || v.is_sym("Indeterminate")) {
                    return Err(format!("the inner sum over {} is {v}, which cannot be summed further", r.k));
                }
                f = v.clone();
                notes.push(format!("the sum over {} is {v}", r.k));
            }
            _ => {}
        }
        let have = std::mem::take(&mut o.conditions);
        conds.extend(have.into_iter().filter(|c| !conds.contains(c)).collect::<Vec<_>>());
        if i == 0 {
            o.conditions = simplest(conds);
            notes.append(&mut o.notes);
            o.notes = notes;
            return Ok(o);
        }
    }
    Err("there is nothing to sum over".into())
}
/// Add up the outermost sum term by term.
fn written_out(f: &Expr, r: &Range, rest: &[Expr], left: &mut usize) -> Option<Result<Outcome, String>> {
    let (a, b) = (util::tidy(&r.lo).as_i64()?, util::tidy(&r.hi).as_i64()?);
    if b.checked_sub(a)? > 2000 {
        return None;
    }
    let v: Vec<Expr> = (a..=b).map(int).collect();
    Some(outer(&v, |x| (f.subst_raw(&r.k, x), rest.iter().map(|q| q.subst_raw(&r.k, x)).collect()), left))
}
fn outer(v: &[Expr], at: impl Fn(&Expr) -> (Expr, Vec<Expr>), left: &mut usize) -> Result<Outcome, String> {
    let (mut acc, mut conds): (Vec<Expr>, Vec<Expr>) = (vec![], vec![]);
    for x in v {
        *left = left.checked_sub(1).ok_or("this sum has too many terms to write out")?;
        let (f, rest) = at(x);
        if rest.is_empty() {
            acc.push(evaluate(&util::tidy(&f)).ok_or(format!("the term at {x} could not be evaluated"))?);
            continue;
        }
        let o = ranges(&f, &rest, left)?;
        let v = o.value.filter(|_| o.status == Status::Exact).ok_or(o.reason)?;
        acc.push(v);
        for c in o.conditions {
            match settled(&c) {
                Some(true) => {}
                Some(false) => return Err("a formula for an inner sum does not hold on the whole outer range".into()),
                None if conds.contains(&c) => {}
                None => conds.push(c),
            }
        }
    }
    let odd = |x: &Expr| x.any(&mut |x| ["Infinity", "Indeterminate", "ComplexInfinity"].iter().any(|s| x.is_sym(s)) || x.args_of("Power").is_some_and(|p| p[0].is_int(0)));
    if acc.iter().any(odd) {
        return Err("a term of the sum is infinite".into());
    }
    let how = match v.iter().any(|x| !at(x).1.is_empty()) {
        true => format!("the {} values of the outer index were taken one by one, each with an exact inner sum", v.len()),
        false => format!("all {} terms were added exactly", v.len()),
    };
    Ok(Outcome::exact(util::tidy(&util::sum(acc)), how).when(simplest(conds)))
}
