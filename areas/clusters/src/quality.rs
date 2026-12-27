//! How good groups, classes and predictions are.
use crate::base::*;
use quod_area::forms::{figure, said};
use quod_area::tables::{Column, Table};
use quod_area::{draw::num, say, Cx, No, Out, R};
use quod_expr::Expr;
use std::{cmp::Ordering, collections::HashMap};

fn word(e: &Expr) -> String {
    e.as_str().map_or_else(|| num(e).map_or_else(|| e.to_string(), figure), String::from)
}
/// Labels as numbers from 0, and their names in order.
pub fn classes(e: &Expr) -> (Vec<usize>, Vec<String>) {
    let v: Vec<Expr> = (0..e.len()).filter_map(|k| e.at(k)).collect();
    // Numbers by their size, and words behind them
    let mut all: Vec<(Option<f64>, String)> = v.iter().map(|x| (num(x), word(x))).collect();
    all.sort_by(|a, b| match (a.0, b.0) { (Some(x), Some(y)) => x.total_cmp(&y).then_with(|| a.1.cmp(&b.1)), (None, None) => a.1.cmp(&b.1), (x, _) => if x.is_some() { Ordering::Less } else { Ordering::Greater } });
    let (mut names, mut at) = (vec![], HashMap::new());
    for (_, x) in all { if !at.contains_key(&x) { at.insert(x.clone(), names.len()); names.push(x) } }
    (v.iter().map(|x| at[&word(x)]).collect(), names)
}
fn frac(a: usize, b: usize) -> Expr {
    Expr::frac(a as i64, b as i64)
}
/// 5/6 = 83.33 %
fn share(a: usize, b: usize) -> Expr {
    if b == 0 { s("no value: it would divide by 0") } else { s(format!("{a}/{b} = {} %", figure(100.0 * a as f64 / b as f64))) }
}
fn same_long(cx: &Cx, a: &[Expr]) -> R<usize> {
    let (n, m) = (a[0].len(), a[1].len());
    if n != m { return cx.refuse(No::Input, say!("The first list has {n} entries and the second {m}. They belong together one by one, so they have to be equally long", n, m)) }
    if n < 2 { return cx.refuse(No::Input, "This needs at least two entries") }
    Ok(n)
}
/// How often each class of the first list stands beside each of the second. Both lists share their names.
fn cross(cx: &mut Cx, a: &[Expr]) -> R<(Vec<String>, Vec<Vec<usize>>)> {
    let n = same_long(cx, a)?;
    cx.spend(200 * n as u64)?;
    let both = Expr::list((0..n).filter_map(|k| a[0].at(k)).chain((0..n).filter_map(|k| a[1].at(k))).collect());
    let (of, names) = classes(&both);
    if names.len() > 50 { return cx.refuse(No::Input, "There are more than 50 different entries. For numbers that are measured ask for PredictionErrors") }
    let mut t = vec![vec![0; names.len()]; names.len()];
    for k in 0..n { t[of[k]][of[n + k]] += 1 }
    Ok((names, t))
}
/// `ConfusionTable[truth, said]`
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (names, t) = cross(cx, a)?;
    let mut c = vec![Column::of(cx, "in truth", &list(names.iter().map(|n| s(n.clone())).collect()))?];
    for (k, n) in names.iter().enumerate() { c.push(Column::of(cx, &format!("said {n}"), &list(t.iter().map(|r| Expr::from(r[k] as i64)).collect()))?) }
    cx.note("Each row is a class in truth, each column what was said. Some books turn it round");
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
/// `ClassifierQuality[truth, said]`
pub fn classifier(cx: &mut Cx, a: &[Expr]) -> R {
    let (names, t) = cross(cx, a)?;
    let k = names.len();
    let (n, ok): (usize, usize) = (t.iter().flatten().sum(), (0..k).map(|i| t[i][i]).sum());
    let mut rows = vec![rule("accuracy", share(ok, n))];
    let mut f = vec![];
    for (i, name) in names.iter().enumerate() {
        let (hit, really, was) = (t[i][i], t[i].iter().sum::<usize>(), t.iter().map(|r| r[i]).sum::<usize>());
        let p = |a: usize, b: usize| if b == 0 { "none".to_string() } else { format!("{} %", figure(100.0 * a as f64 / b as f64)) };
        f.push((2 * hit) as f64 / (really + was).max(1) as f64);
        rows.push(rule(name, s(format!("precision {}, recall {}, F1 {}", p(hit, was), p(hit, really), figure(f[i])))));
    }
    rows.push(rule("mean F1 over the classes", real(crate::kmeans::mean(&f))));
    // Agreement beyond chance, by Cohen
    let chance: f64 = (0..k).map(|i| t[i].iter().sum::<usize>() as f64 * t.iter().map(|r| r[i]).sum::<usize>() as f64).sum::<f64>() / (n as f64 * n as f64);
    if chance < 1.0 { rows.push(rule("kappa of Cohen", real((ok as f64 / n as f64 - chance) / (1.0 - chance)))) }
    cx.note("Precision: of those said to be in a class, how many are. Recall: of those in a class, how many were found. Where one class is rare, a high accuracy says little");
    Ok(findings("ClassifierQuality", a, format!("{ok} of {n} are right, {} %", figure(100.0 * ok as f64 / n as f64)), rows, vec![rule("Accuracy", frac(ok, n))]))
}
/// `ConfusionFigures[{"tp" -> 50, "fp" -> 10, "fn" -> 5, "tn" -> 35}]`
pub fn figures(cx: &mut Cx, a: &[Expr]) -> R {
    let get = |k: &str| said(&a[0], k).and_then(Expr::as_i64).and_then(|x| usize::try_from(x).ok());
    let (Some(tp), Some(fp), Some(miss)) = (get("tp"), get("fp"), get("fn")) else { return cx.refuse(No::Input, "This needs true positives, false positives and false negatives: tp = 50, fp = 10, fn = 5, and tn = 35 for the accuracy") };
    if [tp, fp, miss, get("tn").unwrap_or(0)].iter().any(|x| *x > 1_000_000_000) { return cx.refuse(No::Unsupported, "Counts go up to a billion") }
    let mut rows = vec![rule("precision", share(tp, tp + fp)), rule("recall (sensitivity)", share(tp, tp + miss)), rule("F1 score", share(2 * tp, 2 * tp + fp + miss))];
    let mut hidden = vec![];
    for (n, a, b) in [("Precision", tp, tp + fp), ("Recall", tp, tp + miss), ("F1", 2 * tp, 2 * tp + fp + miss)] { if b > 0 { hidden.push(rule(n, frac(a, b))) } }
    if let Some(tn) = get("tn") {
        let n = tp + fp + miss + tn;
        rows.extend([rule("accuracy", share(tp + tn, n)), rule("specificity", share(tn, tn + fp)), rule("false alarms among the negatives", share(fp, tn + fp)), rule("share of positives", share(tp + miss, n))]);
        for (k, a, b) in [("Accuracy", tp + tn, n), ("Specificity", tn, tn + fp)] { if b > 0 { hidden.push(rule(k, frac(a, b))) } }
        let below = (tp + fp) as f64 * (tp + miss) as f64 * (tn + fp) as f64 * (tn + miss) as f64;
        if below > 0.0 { rows.push(rule("correlation of Matthews", real((tp as f64 * tn as f64 - fp as f64 * miss as f64) / below.sqrt()))) }
    } else { cx.note("Accuracy and specificity also need the true negatives, tn") }
    let p = |a: usize, b: usize| if b == 0 { "without a value".to_string() } else { format!("{} %", figure(100.0 * a as f64 / b as f64)) };
    let mut says = format!("Precision {}, recall {}, F1 {}", p(tp, tp + fp), p(tp, tp + miss), p(2 * tp, 2 * tp + fp + miss));
    if let Some(tn) = get("tn") { says += &format!(", accuracy {}", p(tp + tn, tp + fp + miss + tn)) }
    Ok(findings("ConfusionFigures", a, says, rows, hidden))
}
/// `F1Score[precision, recall]`, both from 0 to 1.
pub fn f1(cx: &mut Cx, a: &[Expr]) -> R {
    let v = [num(&a[0]), num(&a[1])].map(|x| x.filter(|x| (0.0..=1.0).contains(x)));
    let [Some(p), Some(r)] = v else { return cx.refuse(No::Input, "Precision and recall lie between 0 and 1, or between 0 % and 100 %") };
    if p + r == 0.0 { return cx.refuse(No::Undefined, "With precision and recall both 0 the F1 score would divide by 0. Many programs then say 0") }
    let c = |h: &str, v: Vec<Expr>| Expr::call(h, v);
    Ok(Out::Eval(c("Times", vec![Expr::from(2), a[0].clone(), a[1].clone(), c("Power", vec![c("Plus", vec![a[0].clone(), a[1].clone()]), Expr::from(-1)])])))
}
/// `PredictionErrors[truth, predicted]`
pub fn errors(cx: &mut Cx, a: &[Expr]) -> R {
    let n = same_long(cx, a)?;
    cx.spend(20 * n as u64)?;
    let take = |e: &Expr| (0..n).map(|k| num(&e.at(k)?)).collect::<Option<Vec<f64>>>();
    let (Some(y), Some(p)) = (take(&a[0]), take(&a[1])) else { return cx.refuse(No::Input, "Both lists need numbers") };
    let m = crate::kmeans::mean(&y);
    let off: Vec<f64> = y.iter().zip(&p).map(|(y, p)| p - y).collect();
    let mean = |f: &dyn Fn(f64) -> f64| off.iter().map(|x| f(*x)).sum::<f64>() / n as f64;
    let (mae, mse) = (mean(&f64::abs), mean(&|x| x * x));
    let all = y.iter().map(|y| (y - m).powi(2)).sum::<f64>();
    let mut rows = vec![rule("mean absolute error (MAE)", real(mae)), rule("mean squared error (MSE)", real(mse)), rule("root of it (RMSE)", real(mse.sqrt())), rule("mean error", s(format!("{}: the predictions are {} on average", figure(mean(&|x| x)), if mean(&|x| x) > 0.0 { "too high" } else if mean(&|x| x) < 0.0 { "too low" } else { "neither too high nor too low" })))];
    if all > 0.0 { rows.push(rule("R squared", real(1.0 - mse * n as f64 / all))) }
    if y.iter().all(|y| *y != 0.0) { rows.push(rule("mean error in percent (MAPE)", s(format!("{} %", figure(100.0 * off.iter().zip(&y).map(|(d, y)| (d / y).abs()).sum::<f64>() / n as f64))))) }
    if all > 0.0 && mse * n as f64 > all { cx.note("R squared is below 0: whoever always says the mean of the true values is nearer") }
    let hidden = vec![rule("MAE", real(mae)), rule("MSE", real(mse)), rule("RMSE", real(mse.sqrt()))];
    Ok(findings("PredictionErrors", a, format!("The predictions are off by {} on average, RMSE {}", figure(mae), figure(mse.sqrt())), rows, hidden))
}
/// `AreaUnderROC[truth, scores]`: how often a positive one has the higher score than a negative one; equal scores count half.
pub fn auc(cx: &mut Cx, a: &[Expr]) -> R {
    let n = same_long(cx, a)?;
    cx.spend(200 * n as u64)?;
    let (of, names) = classes(&a[0]);
    if names.len() != 2 { return cx.refuse(No::Input, say!("The first list says what is true with exactly two classes, such as 0 and 1. Here there are {k}", k = names.len())) }
    let Some(score) = (0..n).map(|k| num(&a[1].at(k)?)).collect::<Option<Vec<f64>>>() else { return cx.refuse(No::Input, "The scores have to be numbers") };
    let mut v: Vec<(f64, usize)> = score.into_iter().zip(of).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Twice the pairs that are in the right order, with equal ones once
    let (mut below, mut twice, mut k) = (0u64, 0u64, 0);
    while k < n {
        let same = v[k..].iter().take_while(|x| x.0 == v[k].0).count();
        let up = v[k..k + same].iter().filter(|x| x.1 == 1).count() as u64;
        twice += up * (2 * below + same as u64 - up);
        below += same as u64 - up;
        k += same;
    }
    let pairs = 2 * below * (n as u64 - below);
    cx.note(say!("Of all pairs of one {a} and one {b}, the share in which {a} has the higher score. 1/2 is no better than chance", a = names[1], b = names[0]));
    match (i64::try_from(twice), i64::try_from(pairs)) { (Ok(a), Ok(b)) => Ok(Out::Done(Expr::frac(a, b))), _ => cx.refuse(No::Unsupported, "These lists are too long") }
}
/// Pairs: together in both, in the first, in the second, and all of them.
fn pairs(cx: &mut Cx, a: &[Expr]) -> R<[i64; 4]> {
    let n = same_long(cx, a)?;
    if n > 100_000 { return cx.refuse(No::Unsupported, "At most 100000 labels are compared") }
    let (x, y) = (classes(&a[0]), classes(&a[1]));
    cx.spend(200 * n as u64 + effort(&[x.1.len(), y.1.len()]))?;
    if effort(&[x.1.len(), y.1.len()]) > 10_000_000 { return cx.refuse(No::Unsupported, "These are nearly as many groups as entries. At most ten million pairs of groups are compared") }
    let mut t = vec![vec![0i64; y.1.len()]; x.1.len()];
    for k in 0..n { t[x.0[k]][y.0[k]] += 1 }
    let two = |n: i64| n * (n - 1) / 2;
    Ok([t.iter().flatten().map(|c| two(*c)).sum(), t.iter().map(|r| two(r.iter().sum())).sum(), (0..y.1.len()).map(|j| two(t.iter().map(|r| r[j]).sum())).sum(), two(n as i64)])
}
pub fn rand(cx: &mut Cx, a: &[Expr]) -> R {
    let [both, x, y, all] = pairs(cx, a)?;
    cx.note("The share of all pairs on which both agree: together in both, or apart in both");
    Ok(Out::Done(Expr::frac(all + 2 * both - x - y, all)))
}
pub fn adjusted(cx: &mut Cx, a: &[Expr]) -> R {
    let v = pairs(cx, a)?;
    let [both, x, y, all] = v.map(|x| Expr::from(x));
    let c = |h: &str, v: Vec<Expr>| Expr::call(h, v);
    cx.note("1 is full agreement, and 0 what chance gives on average. The names of the groups do not matter");
    if v[1] == v[2] && (v[1] == 0 || v[1] == v[3]) { return Ok(Out::Done(Expr::from(1))) }
    let minus = |e: Expr| c("Times", vec![Expr::from(-1), e]);
    let over = |a: Expr, b: Expr| c("Times", vec![a, c("Power", vec![b, Expr::from(-1)])]);
    let chance = over(c("Times", vec![x.clone(), y.clone()]), all);
    let half = over(c("Plus", vec![x, y]), Expr::from(2));
    Ok(Out::Eval(over(c("Plus", vec![both, minus(chance.clone())]), c("Plus", vec![half, minus(chance)]))))
}
fn counts(cx: &Cx, e: &Expr) -> R<Vec<usize>> {
    let v = (0..e.len()).map(|k| e.at(k)?.as_i64().and_then(|x| usize::try_from(x).ok()).filter(|x| *x <= 1_000_000_000)).collect::<Option<Vec<_>>>();
    match v { Some(v) if v.iter().any(|x| *x > 0) => Ok(v), _ => cx.refuse(No::Input, "This needs how many there are of each class: 9 yes, 5 no") }
}
/// `ClassImpurity[counts]`, by the Gini index.
pub fn gini(cx: &mut Cx, a: &[Expr]) -> R {
    let v = counts(cx, &a[0])?;
    let n = Expr::from(v.iter().map(|x| *x as i64).sum::<i64>());
    let t = v.iter().map(|x| Expr::call("Times", vec![Expr::from(-1), Expr::call("Power", vec![Expr::call("Times", vec![Expr::from(*x as i64), Expr::call("Power", vec![n.clone(), Expr::from(-1)])]), Expr::from(2)])]));
    cx.note("1 less the squares of the shares: 0 if all are of one class. The Gini coefficient of incomes is something else");
    Ok(Out::Eval(Expr::call("Plus", std::iter::once(Expr::from(1)).chain(t).collect())))
}
/// `ClassEntropy[counts]` in bits.
pub fn entropy(cx: &mut Cx, a: &[Expr]) -> R {
    let v = counts(cx, &a[0])?;
    cx.note("In bits, with logarithms to base 2: 0 if all are of one class");
    Ok(Out::Done(real(crate::forest::impurity(&v, true))))
}
/// `InformationGain[{{2, 3}, {4, 0}, {3, 2}}, Measure]`: one list of counts for each answer to the question.
pub fn gain(cx: &mut Cx, a: &[Expr]) -> R {
    let v = (0..a[0].len()).filter_map(|k| a[0].at(k)).map(|e| counts(cx, &e)).collect::<R<Vec<_>>>()?;
    if v.len() < 2 || v.iter().any(|x| x.len() != v[0].len()) { return cx.refuse(No::Input, "Each part needs the count of every class in the same order: {{2, 3}, {4, 0}, {3, 2}}") }
    let by = a[1].as_str() == Some("Entropy");
    let size = |x: &[usize]| x.iter().map(|x| *x as f64).sum::<f64>();
    if v.iter().map(|x| size(x)).sum::<f64>() > 1e9 { return cx.refuse(No::Unsupported, "At most a thousand million things are counted together") }
    let whole: Vec<usize> = (0..v[0].len()).map(|j| v.iter().map(|x| x[j]).sum()).collect();
    let n = size(&whole);
    let before = crate::forest::impurity(&whole, by);
    let after = v.iter().map(|x| size(x) / n * crate::forest::impurity(x, by)).sum::<f64>();
    cx.note(say!("The {what} is {before} before the question and {after} after it, each part by its size", what = if by { "entropy" } else { "Gini index" }, before = figure(before), after = figure(after)));
    Ok(Out::Done(real(before - after)))
}
