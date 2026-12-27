//! "For all x in {1, 2, 3} ...", "there is a y with ...": every value is tried.
use crate::work::{findings, items};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// How many values are tried at most.
const MOST: usize = 20_000;
struct Bound { all: bool, name: String, set: Vec<Expr> }

pub fn check(cx: &mut Cx, a: &[Expr]) -> R {
    let list = cx.value(&a[0])?;
    let how = "The first argument says which letters run over which sets: {{\"all\", \"x\", {1, 2, 3}}, {\"some\", \"y\", {4, 5}}}";
    let mut q = vec![];
    for x in items(&list) {
        let [all, name, set] = x.args() else { return cx.refuse(No::Input, how) };
        let (Some(all @ ("all" | "some")), Some(name), true) = (all.as_str(), name.as_str(), set.is_list()) else { return cx.refuse(No::Input, how) };
        q.push(Bound { all: all == "all", name: name.into(), set: items(set) });
    }
    if q.is_empty() { return cx.refuse(No::Input, how) }
    let total = q.iter().try_fold(1usize, |n, b| n.checked_mul(b.set.len().max(1))).unwrap_or(usize::MAX);
    if total > MOST { return cx.refuse(No::Unsupported, say!("That would be more than {most} values to try", most = MOST)) }
    let (yes, way) = run(cx, &q, a[1].clone(), &mut vec![])?;
    let shown = |v: &[(String, Expr)]| v.iter().map(|(n, x)| format!("{n} = {x}")).collect::<Vec<_>>().join(", ");
    let says = match (yes, way.is_empty()) {
        (true, true) if q.iter().any(|b| b.all && b.set.is_empty()) => "True, because there is nothing for which it could fail: the set is empty".into(),
        (true, true) => match (q.iter().all(|b| b.all), total) { (true, 1) => "True: it holds for the one value there is".into(), (true, n) => format!("True: it holds for all {n} values that there are"), _ => "True: every value was tried".into() },
        (true, false) => format!("True, for example for {}", shown(&way)),
        (false, false) => format!("False: it fails for {}", shown(&way)),
        (false, true) => match (q.iter().any(|b| b.all), total) { (false, 1) => "False: it does not hold for the one value there is".into(), (false, n) if q.iter().all(|b| !b.set.is_empty()) => format!("False: it holds for none of the {n} values that there are"), (false, _) => "False: the set is empty, so there is no such value".into(), _ => "False: every value was tried".into() },
    };
    findings("QuantifierCheck", a, says, vec![("Holds", Expr::bool(yes))])
}
pub fn are_bound(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(|b| b.len() == 3 && b.is_list() && matches!(b.at(0).and_then(|k| k.as_str().map(String::from)).as_deref(), Some("all" | "some")) && b.at(1).is_some_and(|n| n.as_str().is_some()) && b.at(2).is_some_and(|s| s.is_list()))
}
/// Whether it holds, and the values at the front that show it: a counterexample of "all", an example of "some".
fn run(cx: &mut Cx, q: &[Bound], e: Expr, so_far: &mut Vec<(String, Expr)>) -> R<(bool, Vec<(String, Expr)>)> {
    let Some((b, rest)) = q.split_first() else {
        let v = cx.value(&e)?;
        let yes = v.is_sym("True");
        if !yes && !v.is_sym("False") {
            let at = so_far.iter().map(|(n, x)| format!("{n} = {x}")).collect::<Vec<_>>().join(", ");
            return cx.refuse(No::Input, say!("For {at} this is neither true nor false but {v}", at, v));
        }
        return Ok((yes, vec![]));
    };
    for x in &b.set {
        so_far.push((b.name.clone(), x.clone()));
        let (yes, more) = run(cx, rest, e.subst_raw(&Expr::sym(&b.name), x), so_far)?;
        so_far.pop();
        if yes != b.all {
            return Ok((yes, [(b.name.clone(), x.clone())].into_iter().chain(more).collect()));
        }
    }
    Ok((b.all, vec![]))
}
