//! How errors go through a formula: the slope in each letter times its error, put together by their squares (JCGM 100, 5.1 and
//! 5.2). Where the formula bends within the errors, the next term says so, and a simulation stands in for the slope.
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{say, unit, Basis, Cx, No, Out, R};
use quod_expr::Expr;

/// `62.8 ± 6.3 cm^3`: the error with two figures, the value to the same place.
pub fn pm(v: f64, e: f64, u: &str) -> String {
    // Beyond ten million the zeros say nothing: (8.988 ± 0.090) × 10^16
    let ten = v.abs().max(e).log10().floor();
    if e > 0.0 && !(-6.0..7.0).contains(&ten) && ten.is_finite() { return format!("({}) × 10^{ten}{}{u}", unit::math::around_text(&Expr::call("Around", vec![Expr::real(v / 10f64.powf(ten)), Expr::real(e / 10f64.powf(ten))])), if u.is_empty() { "" } else { " " }) }
    let t = unit::math::around_text(&Expr::call("Around", vec![Expr::real(v), Expr::real(e)]));
    let t = if e == 0.0 { figure(v) } else { t };
    if u.is_empty() { t } else if t.contains('±') { format!("({t}) {u}") } else { format!("{t} {u}") }
}
/// The size alone, with its two figures.
pub fn small(e: f64, u: &str) -> String {
    let t = if e == 0.0 { "0".into() } else { let p = 1 - e.abs().log10().floor() as i32; if !(-9..9).contains(&p) { figure(e) } else if p > 0 { format!("{e:.*}", p as usize) } else { let k = 10f64.powi(-p); format!("{:.0}", (e / k).round() * k) } };
    if u.is_empty() { t } else { format!("{t} {u}") }
}
pub fn percent(x: f64) -> String {
    let p = 100.0 * x;
    format!("{}%", if p != 0.0 && p.abs() < 1.0 { figure((p * 1e4).round() / 1e4) } else if p.abs() < 10.0 { figure((p * 100.0).round() / 100.0) } else { figure((p * 10.0).round() / 10.0) })
}
pub fn findings(name: &str, a: &[Expr], rows: Vec<Expr>) -> R {
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(name, a.to_vec())]), Expr::list(rows)])))
}
pub fn around(v: f64, e: f64, u: &str) -> Expr {
    unit::quantity(Expr::call("Around", vec![Expr::real(v), Expr::real(e)]), u)
}
/// A measured value: its number, its error and where that comes from, all in its own unit.
#[derive(Clone)]
pub struct Value {
    pub v: f64,
    pub e: f64,
    pub unit: String,
    pub from: Vec<(String, f64)>,
}
pub fn open(cx: &mut Cx, e: &Expr) -> R<Value> {
    let (x, u) = (inner(e), unit_of(e).to_string());
    if let Some([v, s, from @ ..]) = x.args_of("Around") {
        if let (Some(v), Some(e)) = (num(v), num(s)) {
            let from = match from.first() {
                // One that nobody has evaluated is a measurement of its own
                None => vec![(cx.fresh()?.as_str().unwrap_or("").to_string(), e)],
                Some(n) if n.as_str().is_some() => vec![(n.as_str().unwrap_or("").to_string(), e)],
                Some(l) => l.args().iter().filter_map(|p| Some((p.args().first()?.as_str()?.to_string(), num(p.args().get(1)?)?))).collect(),
            };
            return Ok(Value { v, e, unit: u, from });
        }
    }
    let v = num(x).map_or_else(|| cx.value(&Expr::call("N", vec![x.clone()])).map(|n| num(&n)), |v| Ok(Some(v)))?;
    match v { Some(v) => Ok(Value { v, e: 0.0, unit: u, from: vec![] }), None => cx.refuse(No::Input, say!("{x} is no number", x = x.clone())) }
}
/// So many base units is one of this, and where its zero lies.
pub fn scale(cx: &Cx, u: &str) -> R<(f64, f64)> {
    match unit::unit(u) { Some(x) => Ok(((x.factor.to_f64() * std::f64::consts::PI.powi(x.pi)).powf(1.0 / x.root as f64), x.zero.to_f64())), None => cx.refuse(No::Input, say!("{u} is not a unit that is known here", u = u.to_string())) }
}
/// The second of two values in the unit of the first.
pub fn same_unit(cx: &Cx, a: &Value, b: &Value) -> R<Value> {
    if a.unit == b.unit { return Ok(b.clone()) }
    let (Some(p), Some(q)) = (unit::unit(&a.unit), unit::unit(&b.unit)) else { return cx.refuse(No::Input, "One of these units is not known here") };
    if p.dim != q.dim || p.coin != q.coin { return cx.refuse(No::Input, say!("{a} and {b} are different things and cannot be compared", a = if a.unit.is_empty() { "a plain number".into() } else { a.unit.clone() }, b = if b.unit.is_empty() { "a plain number".into() } else { b.unit.clone() })) }
    let ((f, z), (g, w)) = (scale(cx, &a.unit)?, scale(cx, &b.unit)?);
    Ok(Value { v: (b.v * g + w - z) / f, e: b.e * g / f, unit: a.unit.clone(), from: b.from.iter().map(|x| (x.0.clone(), x.1 * g / f)).collect() })
}
/// The difference of two values and its error: what both were measured from cancels.
pub fn apart(a: &Value, b: &Value) -> (f64, f64, Vec<(String, f64)>) {
    let other = |n: &str| b.from.iter().find(|x| x.0 == n).map_or(0.0, |x| x.1);
    let from: Vec<(String, f64)> = a.from.iter().map(|x| (x.0.clone(), x.1 - other(&x.0))).chain(b.from.iter().filter(|x| !a.from.iter().any(|y| y.0 == x.0)).map(|x| (x.0.clone(), -x.1))).collect();
    (a.v - b.v, from.iter().map(|x| x.1 * x.1).sum::<f64>().sqrt(), from)
}
/// kg*m^2/s^2 has the name J.
fn short(u: &str) -> &str {
    let Some(x) = unit::unit(u).filter(|_| u.contains(['*', '/', '^'])) else { return u };
    ["J", "N", "W", "V", "Pa", "ohm", "C", "F"].into_iter().find(|n| unit::unit(n).is_some_and(|y| y.dim == x.dim && y.factor == x.factor && y.pi == x.pi && y.root == x.root)).unwrap_or(u)
}
pub struct Budget {
    names: Vec<String>,
    values: Vec<Value>,
    pub v: f64,
    pub e: f64,
    pub unit: String,
    /// Slope times error, for each letter, in the unit of the result.
    parts: Vec<f64>,
    slopes: Vec<Expr>,
    /// How much the next term of the series adds to the square of the error, and to the value.
    bend: Option<(f64, f64)>,
    /// Two of three values lie between these, by simulation, if the formula bends.
    pub middle: Option<(f64, f64, f64)>,
    pub from: Vec<(String, f64)>,
}
const DRAWS: usize = 20_000;
pub fn budget(cx: &mut Cx, a: &[Expr]) -> R<Budget> {
    let text = a[0].as_str().unwrap_or("");
    let mut names: Vec<String> = vec![];
    let mut values = vec![];
    for r in a[1].args() {
        let Some([n, v]) = r.args_of("Rule") else { return cx.refuse(No::Input, "The values are written as {\"r\" -> Around[2, 1/10], \"h\" -> 5}") };
        let n = n.as_str().unwrap_or("").to_string();
        if names.contains(&n) { return cx.refuse(No::Input, say!("{n} has two values", n)) }
        names.push(n);
        values.push(open(cx, v)?);
    }
    if names.len() > 12 { return cx.refuse(No::Unsupported, "Up to 12 letters are taken at once") }
    let f = match parsed(text, &names) { Ok(f) => f, Err(w) => return cx.refuse(No::Input, if w == text { say!("“{w}” is no formula that can be read. Write it as pi*r^2*h", w) } else { say!("{w} in the formula has no value. Give one for each letter, exact ones too, as in {w} = 5", w) }) };
    if let Some(k) = (0..names.len()).find(|k| !f.any(&mut |t| t.is_sym(&format!("qq{k}")))) { return cx.refuse(No::Input, say!("{n} does not occur in the formula {f}", n = names[k].clone(), f = text.to_string())) }
    let letter = |k: usize| Expr::sym(&format!("qq{k}"));
    let vars: Vec<Expr> = (0..names.len()).map(letter).collect();
    // The unit of the result, and whether the units fit at all
    let put = |x: &dyn Fn(usize) -> Expr| Expr::call("ReplaceAll", vec![f.clone(), Expr::list((0..names.len()).map(|k| Expr::call("Rule", vec![letter(k), x(k)])).collect())]);
    let whole = cx.value(&Expr::call("N", vec![put(&|k| { let x = &a[1].args()[k].args()[1]; let v = inner(x); unit::quantity(v.args_of("Around").map_or(v.clone(), |v| v[0].clone()), &values[k].unit) })]))?;
    let u = short(unit_of(&whole)).to_string();
    let scales = values.iter().map(|v| scale(cx, &v.unit)).collect::<R<Vec<_>>>()?;
    let own = scale(cx, &u)?.0;
    let at: Vec<f64> = values.iter().zip(&scales).map(|(v, s)| v.v * s.0 + s.1).collect();
    let errors: Vec<f64> = values.iter().zip(&scales).map(|(v, s)| v.e * s.0).collect();
    let bad = |cx: &Cx| cx.refuse(No::Undefined, say!("The formula {f} has no value or no slope at these values", f = text.to_string()));
    let n = names.len();
    // Where a slope has no value shows when it is run at these values, so the conditions of the letters stay out of the answer
    let slope = |cx: &mut Cx, e: &Expr, k: usize| cx.quietly(&Expr::call("D", vec![e.clone(), letter(k)]), 1_000_000);
    let mut slopes = vec![];
    for k in 0..n { match slope(cx, &f, k)? { Some(d) => slopes.push(d), None => return bad(cx) } }
    let run = |cx: &Cx, es: &[Expr]| -> Option<Vec<f64>> { cx.compile(es, &vars).ok()?.run::<f64>(&at) };
    let Some(y) = run(cx, std::slice::from_ref(&f)).map(|v| v[0]).filter(|y| y.is_finite()) else { return bad(cx) };
    // 20 degC squared is not what it looks like in kelvin
    if num(inner(&whole)).is_none_or(|p| (p * own - y).abs() > 1e-9 * y.abs().max(at.iter().fold(0.0, |a: f64, b| a.max(b.abs())) * 1e-6)) && scales.iter().any(|s| s.1 != 0.0) { return cx.refuse(No::Input, "Write temperatures in K here: degrees Celsius and Fahrenheit begin at a zero of their own, and in a formula that is seldom what is meant") }
    let steep: Option<Vec<f64>> = slopes.iter().map(|d| run(cx, std::slice::from_ref(d)).map(|v| v[0]).filter(|d| d.is_finite())).collect();
    let Some(steep) = steep else { return bad(cx) };
    let parts: Vec<f64> = steep.iter().zip(&errors).map(|(d, e)| d * e / own).collect();
    // What two letters were measured from together counts once
    let mut from: Vec<(String, f64)> = vec![];
    for (p, v) in parts.iter().zip(&values) { for (o, x) in &v.from { let x = x / v.e * p; match from.iter_mut().find(|f| f.0 == *o) { Some(f) => f.1 += x, None => from.push((o.clone(), x)) } } }
    let mut square: f64 = from.iter().map(|f| f.1 * f.1).sum();
    if let Some(c) = a.get(2) {
        for r in c.args() {
            let find = |k: usize| r.args().get(k).and_then(Expr::as_str).and_then(|n| names.iter().position(|m| m == n));
            let (Some(i), Some(j), Some(r)) = (find(0), find(1), r.args().get(2).and_then(num).filter(|r| r.abs() <= 1.0)) else { return cx.refuse(No::Input, "Correlations are written as {{\"V\", \"I\", -0.36}, ...}, each between -1 and 1 and with two letters of the formula") };
            square += 2.0 * r * parts[i] * parts[j];
        }
        if square < -1e-12 { return cx.refuse(No::Input, "These correlations cannot all be true at once") }
    }
    let mut b = Budget { v: y / own, e: square.max(0.0).sqrt(), unit: u, parts, slopes: vec![], bend: None, middle: None, from, names, values };
    // The next term, JCGM 100, 5.1.2, note
    let off = a.get(2).is_some_and(|c| !c.is_empty());
    if n <= 6 && !off {
        let (mut more, mut shift, mut ok) = (0.0, 0.0, true);
        for i in 0..n {
            if errors[i] == 0.0 { continue }
            for j in 0..n {
                if errors[j] == 0.0 { continue }
                let Some(second) = slope(cx, &slopes[i], j)? else { ok = false; continue };
                if second.as_rat().is_some_and(|r| r.is_zero()) { continue }
                let Some(third) = slope(cx, &second, j)? else { ok = false; continue };
                let (Some(d2), Some(d3)) = (run(cx, &[second]).map(|v| v[0]), run(cx, &[third]).map(|v| v[0])) else { ok = false; continue };
                more += (0.5 * d2 * d2 + steep[i] * d3) * (errors[i] * errors[j]).powi(2);
                if i == j { shift += 0.5 * d2 * errors[i] * errors[i] }
            }
        }
        if ok && more.is_finite() { b.bend = Some((more / (own * own), shift / own)) }
        // Changes the error by more than a twentieth, or moves the value by a third of it
        if !ok || more.abs() / (own * own) > 0.1 * b.e * b.e || shift.abs() / own > 0.33 * b.e {
            let run = cx.compile(std::slice::from_ref(&f), &vars).ok();
            cx.spend((DRAWS * (40 + 10 * n)) as u64)?;
            let mut r = cx.random("measuring")?;
            let mut v: Vec<f64> = vec![];
            for _ in 0..DRAWS {
                let x: Vec<f64> = (0..n).map(|k| at[k] + errors[k] * (-2.0 * (1.0 - r.unit()).ln()).sqrt() * (std::f64::consts::TAU * r.unit()).cos()).collect();
                if let Some(y) = run.as_ref().and_then(|p| p.run::<f64>(&x)).map(|v| v[0]).filter(|y| y.is_finite()) { v.push(y / own) }
            }
            if v.len() > DRAWS / 2 {
                v.sort_by(f64::total_cmp);
                let q = |p: f64| v[((v.len() - 1) as f64 * p) as usize];
                b.middle = Some((q(0.5), q(0.1587), q(0.8413)));
                if v.len() < DRAWS { cx.note(say!("In {p} of the draws the formula had no value: the errors reach beyond where it is defined", p = percent(1.0 - v.len() as f64 / DRAWS as f64))) }
                cx.rests_on(Basis::Sampled);
            }
        }
    }
    // The slopes in the names of the letters, for the working
    let back = |e: &Expr| e.rebuild_with(&|t| { let k = t.as_sym()?.name().strip_prefix("qq")?.parse::<usize>().ok()?; Some(Expr::sym(b.names.get(k)?)) }, &mut |t| t);
    b.slopes = slopes.iter().map(back).collect();
    cx.rests_on(Basis::Machine);
    Ok(b)
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let b = budget(cx, a)?;
    let mut order: Vec<usize> = (0..b.names.len()).filter(|k| b.values[*k].e > 0.0).collect();
    order.sort_by(|i, j| b.parts[*j].abs().total_cmp(&b.parts[*i].abs()));
    let all: f64 = b.parts.iter().map(|p| p * p).sum();
    if cx.explains() {
        for k in &order { cx.step("SlopeStep", s(format!("by {}: {} × {}", b.names[*k], b.slopes[*k], small(b.values[*k].e, &b.values[*k].unit))), s(small(b.parts[*k].abs(), &b.unit))) }
        cx.step("RootOfSquaresStep", s(format!("√({})", order.iter().map(|k| format!("({})²", small(b.parts[*k].abs(), ""))).collect::<Vec<_>>().join(" + "))), s(small(b.e, &b.unit)));
    }
    let mut says = pm(b.v, b.e, &b.unit);
    let mut rows = vec![];
    if let Some((m, lo, hi)) = b.middle {
        // Near a minimum the slope is 0, and the first order says that there is no error at all
        says = format!("about {}, and two of three values lie between {} and {}", figure4(m, hi - lo), figure4(lo, hi - lo), figure4(hi, hi - lo));
        rows.push(rule("by the slopes alone, which is too simple here", s(pm(b.v, b.e, &b.unit))));
        cx.note("The formula bends within these errors, so the slopes alone do not tell the error. The range comes from a simulation with 20 000 draws of a bell curve for each value");
        if !b.unit.is_empty() { says += &format!(" {}", b.unit) }
    }
    let mut out = vec![rule("Says", s(says)), rule("result", carried(&b)), rule("Names", Expr::list(vec![rule("result", s(""))]))];
    out.append(&mut rows);
    if b.v != 0.0 && b.middle.is_none() { out.push(rule("relative uncertainty", s(percent((b.e / b.v).abs())))) }
    if b.middle.is_none() && b.e > 0.0 { out.push(rule("about 95% lie between", s(format!("{} and {}", figure4(b.v - 2.0 * b.e, b.e), figure4(b.v + 2.0 * b.e, b.e))))) }
    if let Some((more, _)) = b.bend.filter(|_| b.middle.is_some()) { if b.e * b.e + more > 0.0 { out.push(rule("with the next term of the series (JCGM 100, 5.1.2)", s(small((b.e * b.e + more).sqrt(), &b.unit)))) } }
    for k in &order {
        out.push(rule(&format!("from {}", label(&b, *k)), s(format!("{}{}", small(b.parts[*k].abs(), &b.unit), if all > 0.0 { format!(", {} of the square of the error", percent(b.parts[*k].powi(2) / all)) } else { String::new() }))));
    }
    if b.middle.is_some() {
        for k in &order { let v = &b.values[*k]; let z = v.v.abs() / v.e; if z > 0.0 && z < 2.0 { cx.note(say!("{name} is not clearly different from 0: about {p} of its values lie on the other side. Dividing by it, or a root or logarithm of it, can then give nearly anything", name = label(&b, *k), p = percent(quod_area::tails::normal(z)))) } }
    }
    let shared = b.values.iter().enumerate().any(|(i, v)| b.values[..i].iter().any(|w| v.from.iter().any(|x| w.from.iter().any(|y| x.0 == y.0))));
    if order.is_empty() { cx.note("None of the values has an error, so the result has none") }
    else {
        cx.note("Each ± is taken as one standard uncertainty: about two of three values lie within it. If yours is a limit that is never passed, divide it by √3 first");
        if shared { cx.note("Some of the values were measured from the same thing. What they have in common counts once") }
        else if order.len() > 1 && a.get(2).is_none_or(Expr::is_empty) { cx.note("The errors are taken as independent of each other") }
        let twins = order.iter().any(|i| order.iter().any(|j| i < j && b.values[*i].v == b.values[*j].v && b.values[*i].e == b.values[*j].e));
        if twins && !shared { cx.note("Equal values count as separate measurements. If it is the same one twice, write it as one letter, such as x*x with x = 3 ± 0.1: then the errors do not cancel by chance") }
    }
    findings("UncertaintyBudget", a, out)
}
fn label(b: &Budget, k: usize) -> String {
    format!("{} = {}", b.names[k], pm(b.values[k].v, b.values[k].e, &b.values[k].unit))
}
/// As many figures as an error of this size leaves.
pub fn figure4(x: f64, e: f64) -> String {
    if e <= 0.0 || !e.is_finite() { return figure(x) }
    let p = 1 - e.abs().log10().floor() as i32;
    if !(-9..13).contains(&p) { return figure(x) }
    let t = if p > 0 { let k = 10f64.powi(p); format!("{:.*}", p as usize, (x * k).round() / k) } else { let k = 10f64.powi(-p); format!("{:.0}", (x / k).round() * k) };
    if t.trim_start_matches('-').bytes().all(|b| matches!(b, b'0' | b'.')) { t.trim_start_matches('-').into() } else { t }
}
/// The result with the values that its error comes from, so that it can be calculated with further. Correlations that were
/// given as numbers have no such origin: with them it is a measurement of its own.
fn carried(b: &Budget) -> Expr {
    let e = b.from.iter().map(|f| f.1 * f.1).sum::<f64>().sqrt();
    if b.e == 0.0 || (e - b.e).abs() > 1e-9 * b.e { return around(b.v, b.e, &b.unit) }
    from_all(b.v, e, &b.from, &b.unit)
}
/// A value with its error and with what that comes from.
pub fn from_all(v: f64, e: f64, from: &[(String, f64)], u: &str) -> Expr {
    let from = Expr::list(from.iter().filter(|f| f.1 != 0.0).map(|f| Expr::list(vec![s(&*f.0), Expr::real(f.1)])).collect());
    unit::quantity(Expr::call("Around", vec![Expr::real(v), Expr::real(e), from]), u)
}
/// The result alone, as a value.
pub fn replace(cx: &mut Cx, a: &[Expr]) -> R {
    let b = budget(cx, a)?;
    if b.middle.is_some() { cx.note("The formula bends within these errors, so this error by the slopes is too simple. UncertaintyBudget says what is wrong with it") }
    Ok(Out::Done(carried(&b)))
}
/// Bars for the share of each value in the square of the error.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let call = a[0].args().first().and_then(|h| h.args_of("Hold")).and_then(|h| h.first()?.args_of("UncertaintyBudget")).map(<[Expr]>::to_vec);
    let Some(call) = call else { return cx.refuse(No::Input, "This picture belongs to a result of UncertaintyBudget") };
    let b = budget(cx, &call)?;
    let mut order: Vec<usize> = (0..b.names.len()).filter(|k| b.values[*k].e > 0.0).collect();
    order.sort_by(|i, j| b.parts[*j].abs().total_cmp(&b.parts[*i].abs()));
    let all: f64 = b.parts.iter().map(|p| p * p).sum();
    if order.len() < 2 || all == 0.0 { return cx.refuse(No::Undefined, "There is only one error, so there are no shares to show") }
    bars(&order.iter().map(|k| (label(&b, *k), b.parts[*k].powi(2) / all)).collect::<Vec<_>>(), "How much each value adds to the square of the error")
}
pub fn bars(v: &[(String, f64)], title: &str) -> R {
    let n = v.len() as f64;
    let mut p = Picture::new([-0.02, 1.25], [-n - 0.1, 0.6]).option("stretch", Expr::bool(true));
    for (k, (t, x)) in v.iter().enumerate() {
        let y = -(k as f64);
        p = p.area([[0.0, y - 0.62], [x.max(0.002), y - 0.62], [x.max(0.002), y - 0.22], [0.0, y - 0.22]], "series1").text([0.0, y - 0.05], t.clone(), "ink", 1).text([x.max(0.002) + 0.02, y - 0.42], percent(*x), "ink", 1);
    }
    let all = v.iter().map(|x| format!("{}: {}", x.0, percent(x.1))).collect::<Vec<_>>().join("; ");
    Ok(Out::Done(p.say(say!("{title}. {all}", title = title.to_string(), all)).done()))
}
