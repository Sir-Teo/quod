//! From Wolfram-style input to a scene: `Plot[Sin[x], {x, 0, 2 Pi}]`, `Graphics[...]`,
//! `Show[...]` and `Manipulate[...]`.
use crate::data::{self, Bins, Chart};
use crate::field::{density, equations, regions, vectors, Levels};
use crate::options::{dressed, known, mark, options, series, Opts, Stack};
use crate::mesh::{self, clip, Mesh, Scene3, Surface, Want3, P3};
use crate::plot::{equalize, parametric, plot, pretty, Want};
use crate::prog::{constant, Aid, Ext, Help, Prog};
use crate::scene::*;
use crate::ticks;
use quod_expr::{Expr, Node};
use quod_num::Int;
use std::f64::consts::PI;
use std::sync::Arc;

/// How the picture will be shown, and overrides from an interactive view.
#[derive(Clone, Default)]
pub struct Request {
    /// Drawing area in pixels; 0 means the default 640 by 400.
    pub width: f64,
    pub height: f64,
    /// The visible window, when the reader has panned or zoomed.
    pub x: Option<(f64, f64)>,
    pub y: Option<(f64, f64)>,
    /// Current values of `Manipulate` controls.
    pub params: Vec<(String, f64)>,
    /// Patches per side for surfaces; 0 means 48. Use about 34 for a printed SVG.
    pub detail: usize,
    /// Extra functions known to the caller.
    pub ext: Vec<Ext>,
    /// Whoever works out data and the functions that are not known here.
    pub help: Option<Arc<dyn Help>>,
    /// A quick look with less in it while something is being dragged. The scene says that it is a draft.
    pub draft: bool,
}
impl Request {
    fn aid(&self) -> Aid { Aid { ext: self.ext.clone(), help: self.help.clone() } }
}

const HEADS: &[&str] = &[
    "Plot", "LogPlot", "LogLogPlot", "LogLinearPlot", "ParametricPlot", "PolarPlot", "ContourPlot", "DensityPlot", "RegionPlot", "VectorPlot", "StreamPlot",
    "ListPlot", "ListLinePlot", "ListLogPlot", "ListLogLogPlot", "ListLogLinearPlot", "DiscretePlot", "BarChart", "PieChart", "Histogram", "BoxWhiskerChart", "ArrayPlot", "MatrixPlot", "Plot3D", "ParametricPlot3D", "ContourPlot3D",
    "RevolutionPlot3D", "SphericalPlot3D", "ListPointPlot3D", "DateListPlot", "BubbleChart", "RingChart", "Legended", "Graphics", "Graphics3D", "Show", "Manipulate", "Chart",
];
/// Is this a picture this crate can draw?
pub fn is_graphic(e: &Expr) -> bool {
    e.head_name().is_some_and(|h| HEADS.contains(&h))
}

pub(crate) fn items(e: &Expr) -> Vec<Expr> {
    match (e.head_name(), e.args()) {
        (Some("List"), v) => v.to_vec(),
        (Some("Evaluate" | "Tooltip"), [x, ..]) => items(x),
        (Some(h @ ("ReIm" | "AbsArg")), [x]) => if h == "ReIm" { ["Re", "Im"] } else { ["Abs", "Arg"] }.map(|h| Expr::call(h, vec![x.clone()])).to_vec(),
        // a family of curves
        (Some("Table"), _) => table(e, &mut 100).ok().flatten().unwrap_or_else(|| vec![e.clone()]),
        _ => vec![e.clone()],
    }
}
pub(crate) fn word(e: &Expr) -> String {
    match e.node() {
        Node::Str(s) => s.to_string(),
        _ if e.args_of("Style").is_some() => word(&e.args()[0]),
        _ => pretty(e),
    }
}
pub(crate) fn constant_pair(e: &Expr) -> Option<Result<(f64, f64), String>> {
    let [a, b] = e.args_of("List")? else { return None };
    if a.args_of("List").is_some() { return None }
    Some(constant(a).and_then(|a| Ok((a, constant(b)?))))
}
struct Args {
    body: Vec<Expr>,
    o: Opts,
}
/// The picture and its options: rules, or a list of rules, at the end.
fn split(h: &str, a: &[Expr]) -> Result<Args, String> {
    let n = rules_from(a);
    Ok(Args { body: a[..n].to_vec(), o: options(h, &a[n..])? })
}
fn rules_from(a: &[Expr]) -> usize {
    let rule = |x: &Expr| matches!(x.head_name(), Some("Rule" | "RuleDelayed"));
    // Data may be rules too, so the first argument is never an option
    a.iter().skip(1).position(|x| rule(x) || x.args_of("List").is_some_and(|l| !l.is_empty() && l.iter().all(rule))).map_or(a.len(), |k| k + 1)
}
/// `{x, a, b}`, or a bare variable for an automatic range.
fn spec(e: &Expr) -> Result<(Expr, Option<(f64, f64)>), String> {
    let bad = || format!("{e} isn't a range; write it as {{x, 0, 5}}");
    let v = e.args_of("List").and_then(|l| l.first()).unwrap_or(e);
    if v.as_sym().is_some_and(|s| quod_expr::is_constant(s.name())) { return Err(format!("{v} is a fixed number, so it can't be the variable of a plot")) }
    match e.args_of("List") {
        Some([v, a, b]) if v.as_sym().is_some() => {
            let r = (constant(a)?, constant(b)?);
            if r.0 >= r.1 { return Err(format!("The range for {v} must go from a smaller number to a larger one")) }
            Ok((v.clone(), Some(r)))
        }
        Some([v]) if v.as_sym().is_some() => Ok((v.clone(), None)),
        None if e.as_sym().is_some() => Ok((e.clone(), None)),
        _ => Err(bad()),
    }
}
fn full_spec(e: &Expr) -> Result<(Expr, (f64, f64)), String> {
    let (v, r) = spec(e)?;
    Ok((v.clone(), r.ok_or(format!("Give a range for {v}, such as {{{v}, 0, 5}}"))?))
}
fn different(v: &[&Expr]) -> Result<(), String> {
    if (0..v.len()).any(|i| v[..i].contains(&v[i])) { Err("The ranges must use different variables".into()) } else { Ok(()) }
}
/// Two ranges, or the free variables themselves if none are given.
fn two(body: &[Expr], vars: &[Expr], usual: &str) -> Result<([Expr; 2], Option<(f64, f64)>, Option<(f64, f64)>), String> {
    match body {
        [a, b] => { let ((u, r), (v, s)) = (spec(a)?, spec(b)?); different(&[&u, &v])?; Ok(([u, v], r, s)) }
        [] => match vars {
            [u, v] => Ok(([u.clone(), v.clone()], None, None)),
            [u] => { let o = Expr::sym(if u.is_sym("y") { "x" } else { "y" }); Ok((if u.is_sym("y") { [o, u.clone()] } else { [u.clone(), o] }, None, None)) }
            _ => Err(usual.to_string()),
        },
        _ => Err(usual.to_string()),
    }
}
/// The most numbers one picture reads.
const MOST: usize = 200_000;
/// Is there something to work out in this data?
fn worked(e: &Expr) -> bool {
    e.any(&mut |t| t.head_name().is_some_and(|h| !matches!(h, "List" | "Rule" | "Labeled" | "Style" | "Missing" | "Association" | "Quantity")))
        || e.variables().iter().any(|v| !matches!(v.as_sym().map(|s| s.name()), Some("Null" | "Indeterminate" | "Missing" | "Automatic" | "None" | "True" | "False")))
}
/// Data as the evaluator has it, if there is one: in machine numbers `Mod[Binomial[60, 30], 2]` is noise.
fn exact(e: &Expr, aid: &Aid) -> Result<Expr, String> {
    match &aid.help { Some(by) if worked(e) => by.value(e), _ => Ok(e.clone()) }
}
/// `f[x]` where the evaluator says that it is a list of formulas.
fn opened(f: &Expr, ranges: &[Expr], aid: &Aid) -> Expr {
    let f = match (f.head_name(), f.args()) { (Some("Evaluate" | "Tooltip"), [x, ..]) => x, _ => f };
    let vars: Vec<Expr> = ranges.iter().map(|r| r.args_of("List").and_then(|l| l.first()).unwrap_or(r)).filter(|v| v.as_sym().is_some()).cloned().collect();
    let by = aid.help.as_ref().filter(|_| !f.is_list() && f.head_name() != Some("Table") && Prog::new(f, &vars, &[]).is_err());
    by.and_then(|by| by.formula(f, &vars)).filter(Expr::is_list).unwrap_or(f.clone())
}
/// `Table` and `Range` with numbers, so data can be written without the full engine.
fn values(e: &Expr) -> Result<Expr, String> {
    fn go(e: &Expr, left: &mut usize) -> Result<Expr, String> {
        if let Some(l) = table(e, left)? { return l.iter().map(|x| go(x, left)).collect::<Result<_, _>>().map(Expr::list) }
        // What is missing leaves a gap
        if e.head_name() == Some("Missing") || e.is_sym("Null") || e.is_sym("Indeterminate") { return Ok(Expr::real(f64::NAN)) }
        match e.args_of("List") { Some(a) => Ok(Expr::list(a.iter().map(|x| go(x, left)).collect::<Result<_, _>>()?)), None => whole(e).map(|n| n.to_f64()).map_or_else(|| constant(e), Ok).map(Expr::real) }
    }
    go(e, &mut (4 * MOST))
}
/// A whole number worked out exactly: in machine numbers `Mod[Binomial[60, 30], 2]` is noise.
fn whole(e: &Expr) -> Option<Int> {
    if let Some(n) = e.as_int() { return Some(n.clone()) }
    let a: Vec<Int> = e.args().iter().map(whole).collect::<Option<_>>()?;
    let small = |n: &Int, most: i64| n.to_i64().filter(|n| (0..=most).contains(n));
    let fold = |unit: i64, f: fn(&Int, &Int) -> Int| a.iter().fold(Int::from(unit), |s, x| f(&s, x));
    let v = match (e.head_name()?, &a[..]) {
        ("Plus", _) => fold(0, |s, x| s + x),
        ("Times", _) => fold(1, |s, x| s * x),
        ("Power", [x, k]) => { let k = small(k, 4000)?; if x.bits() as i64 * k > 40_000 { return None } x.pow(k as u64) }
        ("Mod", [x, m]) if !m.is_zero() => x.div_floor(m).1,
        ("Binomial", [n, k]) => {
            let (n, k) = (small(n, 4000)?, small(k, 4000)?);
            if k > n { return Some(Int::from(0)) }
            (1..=k.min(n - k)).fold(Int::from(1), |s, j| (&s * &Int::from(n + 1 - j)).divrem(&Int::from(j)).0)
        }
        ("Factorial", [n]) => Int::factorial(small(n, 1000)? as u64),
        _ => return None,
    };
    (v.bits() <= 80_000).then_some(v)
}
/// The entries of a `Table` or `Range`, not yet evaluated. `left` limits how many are made in all.
fn table(e: &Expr, left: &mut usize) -> Result<Option<Vec<Expr>>, String> {
    let mut run = |lo: f64, hi: f64, st: f64| -> Result<Vec<Expr>, String> {
        let v = steps(lo, hi, st)?;
        *left = left.checked_sub(v.len()).ok_or(TOO_MUCH)?;
        // whole numbers stay whole, so (-1)^i works
        Ok(v.into_iter().map(tidy).collect())
    };
    match (e.head_name(), e.args()) {
        (Some("Range"), a) if (1..=3).contains(&a.len()) => {
            let v = a.iter().map(constant).collect::<Result<Vec<_>, _>>()?;
            let (lo, hi, st) = match v[..] { [n] => (1.0, n, 1.0), [a, b] => (a, b, 1.0), _ => (v[0], v[1], v[2]) };
            run(lo, hi, st).map(Some)
        }
        (Some("Table"), [f, r, more @ ..]) => {
            let bad = "Write Table[f, {i, a, b}]";
            let l = r.args_of("List").ok_or(bad)?;
            // the first range is the outermost; the others are worked out inside it
            let f = if more.is_empty() { f.clone() } else { Expr::call("Table", [&[f.clone()], more].concat()) };
            if let [v, list] = l { if let Some(l) = list.args_of("List") { return Ok(Some(l.iter().map(|x| f.subst_raw(v, x)).collect())) } }
            let (v, lo, hi, st) = match l { [v, n] => (v, 1.0, constant(n)?, 1.0), [v, a, b] => (v, constant(a)?, constant(b)?, 1.0), [v, a, b, s] => (v, constant(a)?, constant(b)?, constant(s)?), _ => return Err(bad.into()) };
            Ok(Some(run(lo, hi, st)?.iter().map(|x| f.subst_raw(v, x)).collect()))
        }
        _ => Ok(None),
    }
}
const TOO_MUCH: &str = "That is too much data for one picture; at most 200,000 values can be drawn";
fn steps(lo: f64, hi: f64, st: f64) -> Result<Vec<f64>, String> {
    if st == 0.0 { return Err("The step can't be 0".into()) }
    let n = ((hi - lo) / st + 1e-9).floor();
    if n > MOST as f64 { return Err(TOO_MUCH.into()) }
    Ok((0..=n as i64).map(|k| lo + st * k as f64).collect())
}
fn num(e: &Expr) -> Option<f64> {
    if let Node::Real(x) = e.node() { Some(*x) } else { None }
}
/// `<|"a" -> 3, "b" -> 5|>`, `{"a" -> 3, "b" -> 5}` or `{Labeled[3, "a"], 5}` as numbers and their names; none for plain numbers.
fn labelled(e: &Expr) -> Result<(Expr, Vec<String>), String> {
    if let Some(t) = e.as_assoc() { return Ok((values(&Expr::list(t.iter().map(|(_, v)| v.clone()).collect()))?, t.iter().map(|(k, _)| word(k)).collect())) }
    let pair = |x: &Expr| match (x.head_name(), x.args()) { (Some("Rule"), [k, v]) | (Some("Labeled"), [v, k]) => Some((v.clone(), word(k))), _ => None };
    match e.args_of("List").or(e.args_of("Association")) {
        Some(l) if l.iter().any(|x| pair(x).is_some()) => {
            let (v, n): (Vec<_>, Vec<_>) = l.iter().map(|x| pair(x).unwrap_or((x.clone(), String::new()))).unzip();
            Ok((values(&Expr::list(v))?, n))
        }
        _ => Ok((values(e)?, vec![])),
    }
}
/// `over`: where the first and the last value stand, if they are only heights.
fn point_sets(e: &Expr, over: Option<(f64, f64)>) -> Result<Vec<Vec<P2>>, String> {
    let v = values(e)?;
    let l = v.args_of("List").ok_or("Give the data as a list, such as {1, 4, 9}")?;
    let one = |l: &[Expr]| -> Option<Vec<P2>> {
        if let Some(y) = l.iter().map(num).collect::<Option<Vec<_>>>() { let n = y.len().max(2) - 1; return Some(y.into_iter().enumerate().map(|(i, y)| [over.map_or(i as f64 + 1.0, |(a, b)| a + (b - a) * i as f64 / n as f64), y]).collect()) }
        l.iter().map(|p| match p.args_of("List")? { [a, b] => Some([num(a)?, num(b)?]), _ => None }).collect()
    };
    if l.is_empty() { return Err("There is no data to draw".into()) }
    if let Some(s) = one(l) { return Ok(vec![s]) }
    l.iter().map(|s| s.args_of("List").and_then(one)).collect::<Option<Vec<_>>>().ok_or("Every data set must be a list of numbers or of {x, y} pairs".into())
}
fn number_sets(e: &Expr) -> Result<Vec<Vec<f64>>, String> {
    let v = values(e)?;
    let l = v.args_of("List").ok_or("Give the data as a list, such as {1, 4, 9}")?;
    if let Some(y) = l.iter().map(num).collect::<Option<Vec<_>>>() { return Ok(vec![y]) }
    l.iter().map(|s| s.args_of("List")?.iter().map(num).collect()).collect::<Option<Vec<_>>>().ok_or("Every data set must be a list of numbers".into())
}

/// Draw a picture. `Err` is a sentence for the reader: what was refused and why.
pub fn draw(e: &Expr, q: &Request) -> Result<Scene, String> {
    let s = drawn(e, q)?;
    if q.help.as_ref().is_some_and(|h| h.late()) { return Err("This takes too long to draw point by point. A shorter range may do".into()) }
    Ok(s)
}
fn drawn(e: &Expr, q: &Request) -> Result<Scene, String> {
    let h = e.head_name().filter(|h| HEADS.contains(h)).ok_or_else(|| format!("{e} isn't a picture this plotter knows"))?;
    let mut e1 = e.clone();
    for (n, v) in &q.params { if h != "Manipulate" { e1 = e1.subst_raw(&Expr::sym(n), &tidy(*v)) } }
    let a = e1.args();
    // The curves of a draft are looked at for less than a second, so they are worked out for a small picture
    let small = |have: f64, usual: f64| if have > 0.0 { (have / 3.0).max(usual) } else { usual };
    let rough = Request { width: small(q.width, 210.0), height: small(q.height, 130.0), detail: if q.detail > 0 { q.detail / 3 } else { 16 }, ..q.clone() };
    let q = if q.draft && h != "Manipulate" { &rough } else { q };
    let mut s = match h {
        "Manipulate" => return manipulate(e, q),
        "Chart" => crate::chart::chart(a, q)?,
        "Show" => show(a, q)?,
        "Legended" => legended(a, q)?,
        "Graphics" => graphics(a, q)?,
        "Graphics3D" => graphics3(a, q)?,
        _ => one(h, a, q)?,
    };
    // The table of a chart may have a million rows. Half of it would draw something else, so it is all or nothing
    s.source = match e.text(LONGEST) { (t, false) => t, _ => String::new() };
    if q.draft {
        s.status = Status { grade: Grade::Draft, reason: format!("{}. The full picture follows as soon as nothing moves", s.status.reason) };
    }
    Ok(s)
}
/// Bytes of input that a picture carries with it.
const LONGEST: usize = 1 << 20;
fn tidy(v: f64) -> Expr {
    if v.fract() == 0.0 && v.abs() < 1e15 { return Expr::from(v as i64) }
    // slider positions are decimals; keep them exact so 0.5 means one half
    match quod_num::Rat::parse(&format!("{v}")) { Some(r) => Expr::rat(r), None => Expr::real(v) }
}
/// `Legended[picture, {"one", "two"}]` is the picture with these names in its legend.
fn legended(a: &[Expr], q: &Request) -> Result<Scene, String> {
    let how = "Write it as Legended[Plot[...], {\"one\", \"two\"}]";
    let [p, names] = a else { return Err(how.into()) };
    let h = p.head_name().ok_or(how)?;
    let own = known(h);
    let key = ["PlotLegends", "ChartLegends"].into_iter().find(|k| own.contains(k)).ok_or_else(|| format!("{h} has no series that a legend could name"))?;
    let mut v = p.args().to_vec();
    // Of an option that is given twice the first one counts
    v.insert(rules_from(&v), Expr::call("Rule", vec![Expr::sym(key), names.clone()]));
    draw(&Expr::call(h, v), q)
}
/// `Legended[f, "name"]` and `Tooltip[f, "name"]` among the curves give them their names.
fn named(f: &Expr) -> Option<(Expr, Vec<String>)> {
    let name = |e: &Expr| matches!(e.head_name(), Some("Legended" | "Tooltip")).then_some(e.args()).and_then(|a| Some((a.first()?.clone(), a.get(1).map(word))));
    let l = e_list(f);
    if !l.iter().any(|e| name(e).is_some()) { return None }
    let (v, n): (Vec<Expr>, Vec<(bool, String)>) = l.iter().map(|e| match name(e) { Some((x, Some(n))) => (x, (true, n)), Some((x, None)) => { let n = word(&x); (x, (false, n)) } None => (e.clone(), (false, word(e))) }).unzip();
    let some = n.iter().any(|n| n.0);
    Some((if f.is_list() { Expr::list(v) } else { v[0].clone() }, if some { n.into_iter().map(|n| n.1).collect() } else { vec![] }))
}
fn e_list(f: &Expr) -> &[Expr] {
    f.args_of("List").unwrap_or(std::slice::from_ref(f))
}
/// Data in which single points have names that appear when somebody points at them. The names, set by set.
fn hinted(f: &Expr) -> Option<(Expr, Vec<Vec<String>>)> {
    fn point(e: &Expr) -> Option<&[Expr]> {
        e.args_of("Tooltip").filter(|a| a.len() == 2 && a[0].args_of("List").is_none_or(|p| p.len() == 2 && !p[1].is_list()))
    }
    let set = |s: &Expr| -> (Expr, Vec<String>) {
        let l = s.args_of("List").unwrap_or(&[]);
        if !l.iter().any(|e| point(e).is_some()) { return (s.clone(), vec![]) }
        (Expr::list(l.iter().map(|e| point(e).map_or(e, |a| &a[0]).clone()).collect()), l.iter().map(|e| point(e).map_or(String::new(), |a| word(&a[1]))).collect())
    };
    let l = f.args_of("List")?;
    let (v, n): (Vec<Expr>, Vec<Vec<String>>) = if l.iter().any(|e| point(e).is_some()) { [set(f)].into_iter().unzip() } else { l.iter().map(set).unzip() };
    if n.iter().all(Vec::is_empty) { return None }
    Some((if l.iter().any(|e| point(e).is_some()) { v[0].clone() } else { Expr::list(v) }, n))
}
/// `DateObject[{2024, 3, 5}]` as days since the beginning of 1970; `loose` also for `{2024, 3, 5}` and `"2024-03-05"`.
pub(crate) fn date(e: &Expr, loose: bool) -> Option<f64> {
    let whole = |v: &[Expr]| v.iter().map(|x| constant(x).ok()).collect::<Option<Vec<f64>>>();
    let v = match (e.args_of("DateObject"), e.args_of("List"), e.as_str()) {
        (Some([v, ..]), _, _) => whole(v.args_of("List")?)?,
        (_, Some(v), _) if loose && v.first().is_some_and(|y| y.as_i64().is_some()) => whole(v)?,
        (_, _, Some(t)) if loose => {
            let (d, h) = t.trim().split_once(['T', ' ']).unwrap_or((t.trim(), ""));
            let part = |t: &str, by: char| t.split(by).map(|p| p.parse::<u32>().ok().map(f64::from)).collect::<Option<Vec<f64>>>();
            let mut v = part(d, '-').filter(|v| d.len() > 4 && v.len() < 4)?;
            if !h.is_empty() { v.resize(3, 1.0); v.extend(part(h, ':')?) }
            v
        }
        _ => return None,
    };
    let at = |k: usize, other: f64| v.get(k).copied().unwrap_or(other);
    let [y, m, d] = [at(0, 0.0), at(1, 1.0), at(2, 1.0)];
    if v.is_empty() || v.len() > 6 || [y, m, d].iter().any(|x| x.fract() != 0.0) || y.abs() > 200_000.0 || !(1.0..=12.0).contains(&m) || !(0.0..24.0).contains(&at(3, 0.0)) || !(0.0..60.0).contains(&at(4, 0.0)) || !(0.0..61.0).contains(&at(5, 0.0)) { return None }
    let n = ticks::day(y as i64, m as i64, d as i64);
    // 30 February would be a day in March
    (ticks::civil(n) == (y as i64, m as i64, d as i64)).then_some(n as f64 + (at(3, 0.0) * 3600.0 + at(4, 0.0) * 60.0 + at(5, 0.0)) / 86400.0)
}
/// Data whose first numbers are dates, with days in their place, and nothing if they are none.
fn days(f: &Expr, loose: bool) -> Result<Option<Expr>, String> {
    if let Some([t, v, ..]) = f.args_of("TimeSeries") {
        let pairs = |t: &[Expr], v: &[Expr]| Expr::list(t.iter().zip(v).map(|(t, v)| Expr::list(vec![t.clone(), v.clone()])).collect());
        return match (t.args_of("List"), v.args_of("List")) { (Some(t), Some(v)) if t.len() == v.len() => days(&pairs(t, v), loose), _ => Ok(None) };
    }
    let Some(l) = f.args_of("List") else { return Ok(None) };
    let is = |p: &Expr| matches!(p.args_of("List"), Some([t, v]) if date(t, loose).is_some() && !(loose && v.is_list()));
    if !l.iter().any(is) {
        if !l.iter().any(|s| s.args_of("List").is_some_and(|s| s.iter().any(is)) || s.args_of("TimeSeries").is_some()) { return Ok(None) }
        return l.iter().map(|s| days(s, loose)?.ok_or("Some of these sets have dates and some have none".to_string())).collect::<Result<_, _>>().map(Expr::list).map(Some);
    }
    l.iter().map(|p| match p.args_of("List") {
        Some([t, v]) => date(t, loose).map(|t| Expr::list(vec![Expr::real(t), v.clone()])).ok_or_else(|| format!("{t} is no date, and others here are")),
        _ => Err(format!("{p} has no date, and others here have one")),
    }).collect::<Result<_, _>>().map(Expr::list).map(Some)
}
/// Values that follow each other from a day on: `{2024, 1, 1}` for every day, or `{{2024, 1, 1}, Automatic, "Month"}`.
fn following(f: &Expr, from: &Expr) -> Result<Expr, String> {
    let how = || "Say from which day on the values are: DateListPlot[{3, 5, 4}, {2024, 1, 1}], or DateListPlot[{3, 5, 4}, {{2024, 1, 1}, Automatic, \"Month\"}]".to_string();
    let (start, step) = match (date(from, true), from.args_of("List")) { (Some(d), _) => (d, "Day"), (_, Some([s, a, w])) if a.is_sym("Automatic") => (date(s, true).ok_or_else(how)?, w.as_str().ok_or_else(how)?), _ => return Err(how()) };
    let (y, m, d) = ticks::civil(start.floor() as i64);
    let months = |n: i64| if d > 28 { Err("Not every month has this day. Begin with one from 1 to 28".to_string()) } else { Ok(ticks::day(y, m + n, d) as f64 + start.fract()) };
    let at = |k: usize| -> Result<f64, String> {
        let k = k as i64;
        Ok(match step { "Hour" => start + k as f64 / 24.0, "Day" => start + k as f64, "Week" => start + 7.0 * k as f64, "Month" => months(k)?, "Quarter" => months(3 * k)?, "Year" => months(12 * k)?, _ => return Err(format!("The steps can be \"Hour\", \"Day\", \"Week\", \"Month\", \"Quarter\" or \"Year\", and not \"{step}\"")) })
    };
    let one = |s: &[Expr]| s.iter().enumerate().map(|(k, v)| Ok(Expr::list(vec![Expr::real(at(k)?), v.clone()]))).collect::<Result<Vec<_>, String>>().map(Expr::list);
    let l = f.args_of("List").ok_or("Give the data as a list, such as {1, 4, 9}")?;
    if l.iter().all(Expr::is_list) { l.iter().map(|s| one(s.args())).collect::<Result<_, _>>().map(Expr::list) } else { one(l) }
}
/// `{date, y, size}` with days in place of the dates.
fn dated_bubbles(f: &Expr) -> Result<Option<Expr>, String> {
    let is = |p: &Expr| matches!(p.args_of("List"), Some([t, _, _]) if date(t, false).is_some());
    let one = |p: &Expr| match p.args_of("List") { Some([t, y, z]) => date(t, false).map(|t| Expr::list(vec![Expr::real(t), y.clone(), z.clone()])).ok_or_else(|| format!("{t} is no date, and others here are")), _ => Err(format!("{p} has no date, and others here have one")) };
    let all = |l: &[Expr]| l.iter().map(one).collect::<Result<_, _>>().map(Expr::list);
    let Some(l) = f.args_of("List") else { return Ok(None) };
    if l.iter().any(is) { return all(l).map(Some) }
    if !l.iter().any(|s| s.args().iter().any(is)) { return Ok(None) }
    l.iter().map(|s| all(s.args())).collect::<Result<_, _>>().map(Expr::list).map(Some)
}
fn one(h: &str, a: &[Expr], q: &Request) -> Result<Scene, String> {
    let Args { mut body, mut o } = split(h, a)?;
    let list = matches!(h, "ListPlot" | "ListLinePlot" | "ListLogPlot" | "ListLogLogPlot" | "ListLogLinearPlot" | "DateListPlot");
    let hints = if list { body.first().and_then(hinted) } else { None };
    let hints = hints.map(|(f, n)| { body[0] = f; n });
    if let (Some((f, names)), true) = (body.first().and_then(named), known(h).contains(&"PlotLegends")) {
        // {1, 2} with a name of its own is a set of two values, and no point
        let pair = |s: &Expr| s.args_of("List").filter(|s| s.len() == 2 && !s.iter().any(Expr::is_list)).map(|s| Expr::list(s.iter().enumerate().map(|(k, y)| Expr::list(vec![Expr::from(k as i64 + 1), y.clone()])).collect()));
        let apart = list && !names.is_empty() && body.len() == 1 && o.over.is_none();
        body[0] = if apart { Expr::list(e_list(&f).iter().map(|s| pair(s).unwrap_or_else(|| s.clone())).collect()) } else { f };
        if o.names.is_empty() && !names.is_empty() && o.legend.is_none() { (o.names, o.legend) = (names, Some(true)) }
    }
    let Some(f) = body.first() else { return Err(format!("{h} needs something to draw")) };
    let data = h.starts_with("List") || matches!(h, "BarChart" | "PieChart" | "Histogram" | "BoxWhiskerChart" | "ArrayPlot" | "MatrixPlot" | "DiscretePlot");
    // By itself this crate has machine numbers only, and what came through them is as good as they are
    let rounded = data && q.help.is_none() && (h == "DiscretePlot" || worked(f));
    let aid = q.aid();
    let f = &if h == "DiscretePlot" { f.clone() } else if data { exact(f, &aid)? } else { opened(f, &body[1..], &aid) };
    let (dw, dh) = o.dress.size.map_or((640.0, 400.0), |(w, h)| (w, h.unwrap_or(0.62 * w)));
    let pick = |r: f64, d: f64| if r > 0.0 { r } else { d }.clamp(60.0, 4000.0);
    let mut w = Want { w: pick(q.width, dw), h: pick(q.height, dh), x: q.x.or(o.x), y: q.y.or(o.y), names: o.names.clone(), fill: o.fill, between: o.between, equal: o.equal.unwrap_or(false), ..Want::default() };
    let w3 = Want3 { n: if o.n > 0 { o.n.clamp(4, 200) } else if q.detail > 0 { q.detail.clamp(4, 200) } else { 48 }, x: o.x, y: o.y, z: o.z, names: o.names.clone(), labels: std::array::from_fn(|k| o.labels.get(k).cloned().unwrap_or_default()), equal: o.equal == Some(true), ..Want3::default() };
    let ch = Chart { names: o.names.clone(), labels: o.chart_labels.clone(), x: q.x.or(o.x), y: q.y.or(o.y), log: (o.log.0.unwrap_or(false), o.log.1.unwrap_or(false)), horizontal: o.horizontal, dots: o.dots, stack: o.stack.unwrap_or(Stack::Beside), tell: o.tell, each: o.styles.len().max(usize::from(!o.names.is_empty()) * o.names.len()), date: false };
    let free = |fs: &[Expr]| Expr::list(fs.to_vec()).variables();
    let ext = &aid;
    let only = |n: usize, how: &str| if body.len() == n { Ok(()) } else { Err(format!("Write it as {how}")) };
    let mut s = match h {
        "Plot" | "LogPlot" | "LogLogPlot" | "LogLinearPlot" => {
            // Rules give their results in lists of lists, as x[t] /. {{x -> f}, {x -> g}} does
            let fs: Vec<Expr> = items(f).iter().flat_map(|f| if f.is_list() { items(f) } else { vec![f.clone()] }).collect();
            let (x, r) = match &body[1..] {
                [r] => spec(r)?,
                [] => match &free(&fs)[..] { [x] => (x.clone(), None), [] => (Expr::sym("x"), None), v => return Err(format!("Say which variable to plot against: {}", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" or "))) },
                _ => return Err(format!("Write it as {h}[f, {{x, a, b}}]; for two variables use Plot3D or ContourPlot")),
            };
            w.x = q.x.or(r).or(o.x);
            w.log = (h.starts_with("LogL") || o.log.0 == Some(true), h == "LogPlot" || h == "LogLogPlot" || o.log.1 == Some(true));
            if fs.iter().any(|f| f.args_of("Equal").is_some()) { return Err("Plot draws a function; use ContourPlot for an equation".into()) }
            if let Some(f) = fs.iter().find(|f| condition(f)) { return Err(format!("{} is true or false, not a number. Use RegionPlot to shade where it holds, or Boole[...] to plot it as 1 and 0", pretty(f))) }
            if h != "Plot" && o.joined.is_some() { return Err(format!("{h} always joins its points")) }
            let mut s = if o.joined == Some(false) { return Err("Plot always joins its points; DiscretePlot draws single ones".into()) } else { plot(&fs, &x, &w, ext)? };
            // The curve in its range, and a wider or narrower window around it
            if let (None, Some(_), Some(p), View::Flat(f)) = (q.x, r, o.x, &mut s.view) { (f.x.lo, f.x.hi) = p }
            s
        }
        "ParametricPlot" | "PolarPlot" => {
            only(2, if h == "PolarPlot" { "PolarPlot[r, {t, a, b}]" } else { "ParametricPlot[{x, y}, {t, a, b}]" })?;
            let (t, r) = full_spec(&body[1])?;
            let cs: Vec<(Expr, Expr)> = if h == "PolarPlot" {
                items(f).into_iter().map(|r| { let m = |g: &str| Expr::call("Times", vec![r.clone(), Expr::call(g, vec![t.clone()])]); (m("Cos"), m("Sin")) }).collect()
            } else {
                let l = items(f);
                let c = |e: &Expr| match e.args_of("List") { Some([x, y]) => Some((x.clone(), y.clone())), _ => None };
                if l.iter().all(|e| e.args_of("List").is_some()) { l.iter().map(c).collect::<Option<Vec<_>>>() } else { c(f).map(|p| vec![p]) }.ok_or("A curve needs two coordinates: {x, y}")?
            };
            if h == "PolarPlot" && w.names.is_empty() { w.names = items(f).iter().map(|r| format!("r = {}", pretty(r))).collect() }
            w.equal = o.equal.unwrap_or(true);
            parametric(&cs, &t, r, &w, ext)?
        }
        "ContourPlot" | "DensityPlot" | "RegionPlot" => {
            let fs = items(f);
            let how = format!("Write it as {h}[f, {{x, a, b}}, {{y, c, d}}]");
            let (v, x, y) = two(&body[1..], &free(&fs), &how)?;
            w.x = q.x.or(x).or(o.x);
            w.y = q.y.or(y).or(o.y);
            // an inequality describes a region, whatever the picture is called
            let h = if h == "ContourPlot" && fs.iter().all(condition) { "RegionPlot" } else { h };
            let eq = fs.iter().any(|f| f.args_of("Equal").is_some());
            let square = |r: Option<(f64, f64)>, s: Option<(f64, f64)>| match (r, s) { (Some(a), Some(b)) => { let k = (a.1 - a.0) / (b.1 - b.0); (0.3..3.4).contains(&k) } _ => true };
            if h == "RegionPlot" { w.equal = o.equal.unwrap_or(square(x, y)); regions(&fs, &v, &w, ext)? }
            else if h == "ContourPlot" && eq {
                if !fs.iter().all(|f| f.args_of("Equal").is_some_and(|a| a.len() == 2)) { return Err("Give either equations or functions, not a mixture".into()) }
                w.equal = o.equal.unwrap_or(square(x, y));
                equations(&fs, &v, &w, ext)?
            } else {
                if fs.len() != 1 { return Err(format!("{h} draws one function at a time")) }
                let mut s = density(f, &v, &w, if h == "ContourPlot" { Some(o.levels.take().unwrap_or(Levels::Auto)) } else { None }, ext)?;
                if let View::Flat(f) = &mut s.view {
                    if o.shading == Some(false) { f.items.retain(|i| !matches!(i, Item::Raster { .. })) }
                    for i in &mut f.items {
                        match i {
                            Item::Raster { tint, .. } => *tint = std::mem::take(&mut o.tint),
                            Item::Lines { style, .. } => match &std::mem::take(&mut o.styles)[..] { [] => {} [m] => m.put(style), v => v.iter().for_each(|m| m.put(style)) },
                            _ => {}
                        }
                    }
                }
                s
            }
        }
        "VectorPlot" | "StreamPlot" => {
            only(3, &format!("{h}[{{u, v}}, {{x, a, b}}, {{y, c, d}}]"))?;
            let Some([u, v]) = f.args_of("List") else { return Err("A vector field needs two components: {u, v}".into()) };
            let (vs, x, y) = two(&body[1..], &[], "")?;
            w.x = q.x.or(x);
            w.y = q.y.or(y);
            vectors(&[u.clone(), v.clone()], &vs, &w, h == "StreamPlot", ext)?
        }
        "ListPlot" | "ListLinePlot" | "ListLogPlot" | "ListLogLogPlot" | "ListLogLinearPlot" | "DateListPlot" => {
            let mut c = ch;
            if h.starts_with("ListLog") { c.log = (h != "ListLogPlot", h != "ListLogLinearPlot") }
            let dates = match &body[1..] {
                [from] if h == "DateListPlot" => Some(following(f, from)?),
                [] => days(f, h == "DateListPlot")?,
                _ => return Err(format!("Write it as {h}[{{1, 4, 9}}]")),
            };
            if h == "DateListPlot" && dates.is_none() { return Err("DateListPlot needs a day for each value: DateListPlot[{{{2024, 1, 1}, 5}, {{2024, 1, 2}, 7}}], or the day of the first: DateListPlot[{5, 7}, {2024, 1, 1}]".into()) }
            c.date = dates.is_some() && !c.log.0;
            if dates.is_some() && c.log.0 { return Err("Dates have no logarithmic scale".into()) }
            let mut sets = point_sets(dates.as_ref().unwrap_or(f), o.over)?;
            // Time goes one way, so a line through it does as well
            if h == "DateListPlot" && hints.is_none() { sets.iter_mut().for_each(|s| s.sort_by(|a, b| a[0].total_cmp(&b[0]))) }
            let mut s = data::points(sets, o.joined.unwrap_or(h == "ListLinePlot" || h == "DateListPlot"), o.fill, &c)?;
            if let (Some(n), View::Flat(f)) = (hints, &mut s.view) {
                let mut lost = n.iter().filter(|n| !n.is_empty()).count();
                for i in &mut f.items { if let Item::Dots { style: Style { paint: Paint::Series(k), .. }, pts, labels, .. } = i { if let Some(n) = n.get(*k).filter(|n| !n.is_empty() && n.len() == pts.len()) { *labels = n.clone(); lost -= 1 } } }
                if lost > 0 { s.notes.push("The texts of Tooltip have no dots here at which they could appear.".into()) }
            }
            s
        }
        "BubbleChart" => {
            only(1, "BubbleChart[{{1, 2, 3}, {4, 5, 6}}], with x, y and size")?;
            let dates = dated_bubbles(f)?;
            let v = values(dates.as_ref().unwrap_or(f))?;
            let point = |p: &Expr| match p.args_of("List")? { [a, b, c] => Some([num(a)?, num(b)?, num(c)?]), _ => None };
            let set = |s: &Expr| s.args_of("List").filter(|s| !s.is_empty())?.iter().map(point).collect::<Option<Vec<_>>>();
            let sets = set(&v).map(|s| vec![s]).or_else(|| v.args_of("List").filter(|l| !l.is_empty())?.iter().map(set).collect()).ok_or("Every circle needs three numbers, x, y and its size: BubbleChart[{{1, 2, 3}, {4, 5, 6}}]")?;
            data::bubbles(sets, (w.w, w.h), &Chart { date: dates.is_some(), ..ch })?
        }
        "DiscretePlot" => {
            only(2, "DiscretePlot[f, {n, 1, 10}]")?;
            if body[1].args_of("List").is_none_or(|l| !(2..=4).contains(&l.len())) { return Err("Write it as DiscretePlot[f, {n, 1, 10}]".into()) }
            let l = body[1].args();
            let n = &l[0];
            let sets = items(f).iter().map(|f| exact(&Expr::call("Table", vec![Expr::list(vec![n.clone(), f.clone()]), body[1].clone()]), &aid).and_then(|t| point_sets(&t, None)).map(|s| s.concat())).collect::<Result<Vec<_>, _>>()?;
            let mut s = data::points(sets, o.joined.unwrap_or(false), Some(o.fill.unwrap_or(0.0)), &Chart { names: if o.names.is_empty() { items(f).iter().map(pretty).collect() } else { o.names.clone() }, ..ch })?;
            if let View::Flat(f) = &mut s.view { f.x.label = n.to_string() }
            s
        }
        "BarChart" => {
            only(1, "BarChart[{3, 5, 2}]")?;
            let (v, named) = labelled(f)?;
            let ch = Chart { labels: if ch.labels.is_empty() { named } else { ch.labels }, ..ch };
            let l = v.args_of("List").ok_or("Give the bar heights as a list, such as {3, 5, 2}")?;
            let g = l.iter().map(|x| match x.args_of("List") { Some(g) => g.iter().map(num).collect::<Option<Vec<_>>>(), None => num(x).map(|x| vec![x]) }).collect::<Option<Vec<_>>>().ok_or("Every bar needs a number")?;
            data::bars(g, &ch)?
        }
        "PieChart" | "RingChart" => {
            only(1, &format!("{h}[{{3, 5, 2}}]"))?;
            let (v, named) = labelled(f)?;
            let l = v.args_of("List").and_then(|l| l.iter().map(num).collect::<Option<Vec<_>>>()).ok_or_else(|| format!("{h} takes one list of numbers, such as {{3, 5, 2}}"))?;
            // Names stand beside the parts. Only where there are two for each does one go into a legend
            let (names, legend) = if ch.labels.is_empty() { (if ch.names.is_empty() { named } else { ch.names.clone() }, vec![]) } else { (ch.labels.clone(), ch.names.clone()) };
            data::pie(if h == "RingChart" { 0.55 } else { 0.0 }, l, names, legend, o.styles.len())?
        }
        "ArrayPlot" | "MatrixPlot" => {
            only(1, &format!("{h}[{{{{1, 0}}, {{0, 1}}}}]"))?;
            let v = values(f)?;
            let rows = v.args_of("List").and_then(|l| l.iter().map(|r| r.args_of("List")?.iter().map(num).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>()).ok_or("Give the numbers in rows: {{1, 0}, {0, 1}}")?;
            data::cells(rows, std::mem::take(&mut o.tint), &std::mem::take(&mut o.rules), h == "MatrixPlot")?
        }
        "Histogram" => {
            let bins = match &body[1..] { [] => Bins::Auto, [b] => match b.args_of("List") { Some([d]) => Bins::Width(constant(d)?), _ => Bins::Count(constant(b)?.max(0.0) as usize) }, _ => return Err("Write it as Histogram[data] or Histogram[data, bins]".into()) };
            let s = number_sets(f)?;
            if s.len() > 1 { return Err("Histogram takes one list of numbers; use BoxWhiskerChart to compare several".into()) }
            data::histogram(s.into_iter().next().unwrap(), bins, &ch)?
        }
        "BoxWhiskerChart" => { only(1, "BoxWhiskerChart[{{1, 2, 5}, {2, 3, 4}}]")?; data::boxes(number_sets(f)?, &ch)? }
        "Plot3D" => {
            only(3, "Plot3D[f, {x, a, b}, {y, c, d}]")?;
            let ((u, r), (v, s)) = (full_spec(&body[1])?, full_spec(&body[2])?);
            different(&[&u, &v])?;
            mesh::plot3(&items(f), &[u, v], r, s, &w3, ext)?
        }
        "ParametricPlot3D" => {
            let l = items(f);
            let c = |e: &Expr| match e.args_of("List") { Some([x, y, z]) => Some([x.clone(), y.clone(), z.clone()]), _ => None };
            let es = if l.iter().all(|e| e.args_of("List").is_some()) { l.iter().map(c).collect::<Option<Vec<_>>>() } else { c(f).map(|p| vec![p]) }.ok_or("A point in space needs three coordinates: {x, y, z}")?;
            match &body[1..] {
                [t] => { let (t, r) = full_spec(t)?; mesh::curves3(&es, &t, r, &w3, ext)? }
                [u, v] => { let ((u, r), (v, s)) = (full_spec(u)?, full_spec(v)?); different(&[&u, &v])?; mesh::surfaces(&es, &[u, v], r, s, &w3, ext)? }
                _ => return Err("Write it as ParametricPlot3D[{x, y, z}, {u, a, b}, {v, c, d}]".into()),
            }
        }
        "RevolutionPlot3D" => {
            let (t, r) = full_spec(body.get(1).ok_or("Write it as RevolutionPlot3D[f, {x, a, b}]")?)?;
            let turn = match body.get(2) { Some(s) => full_spec(s)?.1, None => (0.0, 2.0 * PI) };
            let w3 = Want3 { equal: o.equal.unwrap_or(true), ..w3 };
            match f.args_of("List") {
                Some([a, b]) => mesh::revolve(a, b, &t, r, turn, false, o.solid, &w3, ext)?,
                Some(_) => return Err("Give a height f(x) or a curve {r, z}".into()),
                None if o.around_x => mesh::revolve(f, &t, &t, r, turn, true, o.solid, &w3, ext)?,
                None => mesh::revolve(&t, f, &t, r, turn, false, o.solid, &w3, ext)?,
            }
        }
        "SphericalPlot3D" => {
            only(3, "SphericalPlot3D[r, {t, 0, Pi}, {p, 0, 2 Pi}]")?;
            let ((t, r), (p, s)) = (full_spec(&body[1])?, full_spec(&body[2])?);
            different(&[&t, &p])?;
            let g = |h: &str, x: &Expr| Expr::call(h, vec![x.clone()]);
            let m = |v: Vec<Expr>| Expr::call("Times", v);
            let es: Vec<[Expr; 3]> = items(f).iter().map(|f| [m(vec![f.clone(), g("Sin", &t), g("Cos", &p)]), m(vec![f.clone(), g("Sin", &t), g("Sin", &p)]), m(vec![f.clone(), g("Cos", &t)])]).collect();
            mesh::surfaces(&es, &[t, p], r, s, &Want3 { equal: o.equal.unwrap_or(true), ..w3 }, ext)?
        }
        "ContourPlot3D" => {
            only(4, "ContourPlot3D[f == g, {x, a, b}, {y, c, d}, {z, e, f}]")?;
            let v = body[1..].iter().map(full_spec).collect::<Result<Vec<_>, _>>()?;
            different(&[&v[0].0, &v[1].0, &v[2].0])?;
            if condition(f) { return Err("ContourPlot3D draws surfaces; give an equation such as x^2 + y^2 + z^2 == 1".into()) }
            let g = match f.args_of("Equal") { Some([a, b]) => Expr::call("Subtract", vec![a.clone(), b.clone()]), Some(_) => return Err("Give one equation".into()), None => f.clone() };
            mesh::implicit3(&g, &[v[0].0.clone(), v[1].0.clone(), v[2].0.clone()], [v[0].1, v[1].1, v[2].1], &w3, ext)?
        }
        "ListPointPlot3D" => {
            let v = values(f)?;
            let one = |e: &Expr| -> Option<Vec<P3>> { e.args_of("List")?.iter().map(|p| match p.args_of("List")? { [a, b, c] => Some([num(a)?, num(b)?, num(c)?]), _ => None }).collect() };
            let sets = match one(&v) { Some(s) => Some(vec![s]), None => v.args_of("List").and_then(|l| l.iter().map(one).collect()) }.ok_or("Give the points as {{x, y, z}, ...}")?;
            mesh::points3(sets, &w3)?
        }
        _ => return Err(format!("{h} isn't supported")),
    };
    s.title = std::mem::take(&mut o.title);
    s.notes.append(&mut o.notes);
    let legend = match &s.view { View::Flat(f) => f.legend.len().max(usize::from(f.items.iter().flat_map(series).next().is_some())), View::Solid(f) => f.legend.len() };
    if h != "PieChart" && h != "RingChart" && legend > 0 && !o.names.is_empty() && o.names.len() != legend { s.notes.push(format!("PlotLegends has {} name{} for {legend} curve{} or sets.", o.names.len(), if o.names.len() == 1 { "" } else { "s" }, if legend == 1 { "" } else { "s" })) }
    if let View::Solid(f) = &mut s.view { solid(f, &o)? }
    dressed(h, &mut s, &mut o)?;
    if rounded { s.status = Status { grade: Grade::Estimate, reason: "The data was worked out in machine numbers, which have about 15 digits".into() } }
    Ok(s)
}
/// Colours, lines and proportions of a solid picture.
fn solid(f: &mut Scene3, o: &Opts) -> Result<(), String> {
    if let Some(a) = o.axes { f.axes = a[0] }
    if let Some(r) = o.ratio { f.ratio = r }
    if let Some(n) = o.mesh { for s in &mut f.surfaces { s.lines = [n as u32; 2] } }
    if o.legend == Some(false) { f.legend.clear() }
    let n = o.styles.len();
    if n == 0 { return Ok(()) }
    if o.styles.iter().any(|m| m.width.is_some() || m.dash.is_some() || m.size.is_some()) { return Err("PlotStyle in space takes a colour and Opacity[0.5] only".into()) }
    let paint = |p: Paint| match p { Paint::Tone(k) => Paint::Series(k), Paint::Ink => Paint::Rgb([40; 3]), Paint::Surface => Paint::Rgb([245; 3]), Paint::Dim => Paint::Rgb([128; 3]), p => p };
    // For one surface a list is one style, as it is for one curve
    let one = f.surfaces.len() + f.curves.len() + f.points.len() == 1;
    let of = |k: usize| if one { &o.styles[..] } else { &o.styles[k % n..k % n + 1] };
    for (k, s) in f.surfaces.iter_mut().enumerate() { for m in of(k) { if let Some(c) = m.paint { s.paint = Some(paint(c)) } if let Some(a) = m.alpha { s.alpha = a } } }
    let lines = f.curves.iter_mut().map(|c| &mut c.1).enumerate().chain(f.points.iter_mut().map(|c| &mut c.1).enumerate());
    for (k, c) in lines { for m in of(k) { if let Some(p) = m.paint { *c = paint(p) } if m.alpha.is_some() { return Err("Lines and points in space cannot be seen through yet, so PlotStyle takes only a colour for them".into()) } } }
    Ok(())
}

/// Is this a statement rather than a number?
fn condition(e: &Expr) -> bool {
    matches!(e.head_name(), Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Unequal" | "And" | "Or" | "Not" | "Xor" | "Nand" | "Nor" | "Implies"))
}
fn shift(p: &mut Paint, by: usize) {
    if let Paint::Series(i) = p { *i += by }
}
/// Show: several pictures on one set of axes.
fn show(a: &[Expr], q: &Request) -> Result<Scene, String> {
    let n = rules_from(a);
    let parts: Vec<Expr> = a[..n].iter().flat_map(items).collect();
    if parts.is_empty() { return Err("Show needs at least one picture".into()) }
    if parts.iter().any(|p| p.args_of("Manipulate").is_some()) { return Err("Put Manipulate outside Show: Manipulate[Show[...], {a, 0, 5}]".into()) }
    let mut o = options("Show", &a[n..])?;
    let q = Request { x: q.x.or(o.x), y: q.y.or(o.y), ..q.clone() };
    let mut out: Option<Scene> = None;
    let mut series = 0;
    for p in &parts {
        let mut s = draw(p, &q)?;
        let mut used = 1;
        match &mut s.view {
            View::Flat(f) => {
                for i in &mut f.items {
                    match i {
                        Item::Lines { style, .. } | Item::Area { style, .. } | Item::Dots { style, .. } | Item::Arrow { style, .. } => { if let Paint::Series(k) = style.paint { used = used.max(k + 1) } shift(&mut style.paint, series) }
                        Item::Dense { series: k, .. } | Item::Unresolved { series: k, .. } => *k += series,
                        Item::Bars { bars, .. } => for b in bars { used = used.max(b.1 + 1); b.1 += series },
                        Item::Pie { .. } => return Err("A pie chart has no axes to share with another picture. GraphicsRow puts pictures side by side".into()),
                        _ => {}
                    }
                }
                for l in &mut f.legend { l.0 += series }
                for p in &mut f.dress.pens { p.0 += series }
                for x in &mut f.features { x.series += series }
            }
            View::Solid(f) => {
                for s in &mut f.surfaces { if let Some(p) = &mut s.paint { used = used.max(if let Paint::Series(k) = p { *k + 1 } else { 1 }); shift(p, series) } }
                for c in &mut f.curves { shift(&mut c.1, series) }
                for c in &mut f.points { shift(&mut c.1, series) }
                for l in &mut f.legend { l.0 += series }
            }
        }
        series += used;
        out = Some(match out {
            None => s,
            Some(mut t) => {
                if s.status.grade < t.status.grade { t.status = s.status }
                for n in s.notes { if !t.notes.contains(&n) { t.notes.push(n) } }
                match (&mut t.view, s.view) {
                    (View::Flat(a), View::Flat(mut b)) => {
                        if a.x.log != b.x.log || a.y.log != b.y.log { return Err("These pictures use different kinds of axes, so they can't be shown together".into()) }
                        a.items.append(&mut b.items);
                        a.features.append(&mut b.features);
                        a.legend.append(&mut b.legend);
                        // The first picture says how all of it looks, and each keeps its colours
                        a.dress.pens.append(&mut b.dress.pens);
                        if q.x.is_none() { a.x.lo = a.x.lo.min(b.x.lo); a.x.hi = a.x.hi.max(b.x.hi) }
                        if q.y.is_none() { a.y.lo = a.y.lo.min(b.y.lo); a.y.hi = a.y.hi.max(b.y.hi) }
                        a.x.pi |= b.x.pi;
                        if a.x.date != b.x.date { return Err("One of these pictures has dates below it and the other has numbers, so they can't be shown together".into()) }
                        a.axes |= b.axes;
                        a.live |= b.live;
                        a.equal &= b.equal;
                    }
                    (View::Solid(a), View::Solid(mut b)) => {
                        a.surfaces.append(&mut b.surfaces);
                        a.curves.append(&mut b.curves);
                        a.points.append(&mut b.points);
                        a.legend.append(&mut b.legend);
                        for k in 0..3 { a.lo[k] = a.lo[k].min(b.lo[k]); a.hi[k] = a.hi[k].max(b.hi[k]); a.ratio[k] = a.ratio[k].max(b.ratio[k]) }
                        a.axes |= b.axes;
                    }
                    _ => return Err("A flat picture and a solid one can't share the same axes".into()),
                }
                t
            }
        });
    }
    let mut s = out.unwrap();
    // each part was drawn for its own window; redraw them all for the common one
    if let View::Flat(f) = &s.view {
        if parts.len() > 1 && (q.x.is_none() || q.y.is_none()) && f.live {
            let r = Request { x: Some((f.x.lo, f.x.hi)), y: Some((f.y.lo, f.y.hi)), ..q };
            let rules: Vec<Expr> = a[n..].iter().filter(|r| !r.args().first().is_some_and(|k| k.is_sym("PlotRange"))).cloned().collect();
            let mut again = parts.clone();
            again.extend(rules);
            return show(&again, &r);
        }
    }
    if !o.title.is_empty() { s.title = std::mem::take(&mut o.title) }
    s.notes.append(&mut o.notes);
    let own = if let View::Flat(f) = &mut s.view { std::mem::take(&mut f.dress) } else { Dress::default() };
    dressed("Show", &mut s, &mut o)?;
    if let View::Flat(f) = &mut s.view {
        let (new, usual) = (std::mem::take(&mut f.dress), Dress::default());
        f.dress = Dress {
            pens: own.pens, ground: new.ground.or(own.ground), frame: if new.frame != usual.frame { new.frame } else { own.frame }, cross: if new.cross != usual.cross { new.cross } else { own.cross },
            aspect: new.aspect.or(own.aspect), size: new.size.or(own.size), words: if new.words != usual.words { new.words } else { own.words }, lines: std::array::from_fn(|k| new.lines[k].or(own.lines[k])), scale: own.scale,
        };
        if let Some(e) = o.equal { f.equal = e }
        // A curve among pictures has the colour of its place in the palette; with more than eight it would come again
        if series > 8 && f.legend.len() > 8 { return Err("At most eight curves can be told apart in one picture".into()) }
    }
    if let (View::Solid(f), Some(z)) = (&mut s.view, o.z) { f.lo[2] = z.0; f.hi[2] = z.1; for s in &mut f.surfaces { clip(&mut s.mesh, 2, z.1, 1.0); clip(&mut s.mesh, 2, z.0, -1.0); } }
    Ok(s)
}

// ---------- drawing primitives ----------
#[derive(Clone)]
struct Pen {
    s: Style,
    size: f64,
    set: bool,
    edge: Option<Style>,
    hollow: bool,
}
fn p2(e: &Expr) -> Result<P2, String> {
    match e.args_of("List") { Some([a, b]) => Ok([constant(a)?, constant(b)?]), _ => Err(format!("{e} isn't a point; write it as {{x, y}}")) }
}
fn p3(e: &Expr) -> Result<P3, String> {
    match e.args_of("List") { Some([a, b, c]) => Ok([constant(a)?, constant(b)?, constant(c)?]), _ => Err(format!("{e} isn't a point in space; write it as {{x, y, z}}")) }
}
fn nested(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| l.first().is_some_and(|x| x.args_of("List").is_some()))
}
fn many<T>(e: &Expr, f: impl Fn(&Expr) -> Result<T, String> + Copy) -> Result<Vec<T>, String> {
    if nested(e) { e.args().iter().map(f).collect() } else { Ok(vec![f(e)?]) }
}
fn pen_change(e: &Expr, p: &mut Pen) -> Result<bool, String> {
    match (e.head_name(), e.args()) {
        // The line around a filled shape, and the colour inside it
        (Some("EdgeForm"), a) => {
            let mut s = Style { paint: Paint::Ink, width: 1.0, dash: Dash::Solid, alpha: 1.0 };
            let none = match a { [] => true, [x] => x.is_sym("None"), _ => return Err(format!("{e} takes one style")) };
            if let ([x], false) = (a, none) { mark(x)?.ok_or_else(|| format!("{x} is no style of a line"))?.put(&mut s) }
            p.edge = (!none).then_some(s);
            return Ok(true);
        }
        (Some("FaceForm"), [x]) if x.is_sym("None") => { p.hollow = true; return Ok(true) }
        (Some("FaceForm"), [x]) => return pen_change(x, p),
        (Some("Arrowheads"), _) => return Err("Arrowheads cannot be changed yet: every arrow has one head at its end, as large as its line is thick".into()),
        (Some("List"), _) => return Ok(false),
        _ => {}
    }
    let Some(m) = mark(e)? else { return Ok(false) };
    p.set |= m.paint.is_some();
    p.size = m.size.unwrap_or(p.size);
    m.put(&mut p.s);
    Ok(true)
}
fn arc(c: P2, r: P2, a: f64, b: f64) -> Vec<P2> {
    let n = (((b - a).abs() / (2.0 * PI) * 180.0).ceil() as usize).clamp(8, 720);
    (0..=n).map(|i| { let t = a + (b - a) * i as f64 / n as f64; [c[0] + r[0] * t.cos(), c[1] + r[1] * t.sin()] }).collect()
}
/// Shapes that are put over or under a picture.
pub(crate) fn shapes(e: &Expr) -> Result<Vec<Item>, String> {
    let e = if let Some([x, ..]) = e.args_of("Graphics") { x } else { e };
    let mut v = vec![];
    if e.is_sym("None") || e.is_sym("Automatic") { return Ok(v) }
    walk(e, &mut Pen { s: Style { paint: Paint::Ink, width: 1.5, dash: Dash::Solid, alpha: 1.0 }, size: 3.5, set: false, edge: None, hollow: false }, &mut v)?;
    Ok(v)
}
/// Walk nested lists; directives last until the end of the list they are in.
fn walk(e: &Expr, pen: &mut Pen, out: &mut Vec<Item>) -> Result<(), String> {
    if let Some(l) = e.args_of("List") {
        let mut inner = pen.clone();
        return l.iter().try_for_each(|x| walk(x, &mut inner, out));
    }
    if let Some([x, st @ ..]) = e.args_of("Style") {
        let mut inner = pen.clone();
        for s in st { if !pen_change(s, &mut inner)? { return Err(format!("{s} is no style of a picture")) } }
        return walk(x, &mut inner, out);
    }
    if pen_change(e, pen)? { return Ok(()) }
    if let Some(l) = table(e, &mut 20_000)? { return walk(&Expr::list(l), pen, out) }
    let a = e.args();
    let s = pen.s;
    let need = |w: &str| format!("Write it as {w}");
    let radii = |e: Option<&Expr>| -> Result<P2, String> { match e { None => Ok([1.0; 2]), Some(e) => if e.args_of("List").is_some() { p2(e) } else { let r = constant(e)?; Ok([r, r]) } } };
    let centre = |e: Option<&Expr>| e.map_or(Ok([0.0; 2]), p2);
    let area = |loops| Item::Area { style: s, loops };
    let line = |paths| Item::Lines { style: s, paths };
    let from = out.len();
    match (e.head_name(), a) {
        (Some("Point"), [p]) => out.push(Item::Dots { style: s, pts: many(p, p2)?, open: false, size: pen.size, labels: vec![], rows: vec![] }),
        (Some("Line"), [p]) => {
            let deep = p.args_of("List").is_some_and(|l| l.first().is_some_and(nested));
            let ls = if deep { p.args().iter().map(|l| many(l, p2)).collect::<Result<Vec<_>, _>>()? } else { vec![many(p, p2)?] };
            out.push(line(ls));
        }
        (Some("InfiniteLine" | "HalfLine"), _) => return Err("Infinite lines aren't supported yet; use Line with two far points".into()),
        (Some("Arrow"), [p, ..]) => out.push(Item::Arrow { style: s, path: many(p, p2)? }),
        (Some("Polygon" | "Triangle"), [p]) => {
            let deep = p.args_of("List").is_some_and(|l| l.first().is_some_and(nested));
            out.push(area(if deep { p.args().iter().map(|l| many(l, p2)).collect::<Result<Vec<_>, _>>()? } else { vec![many(p, p2)?] }));
        }
        (Some("Rectangle"), _) => {
            let a0 = centre(a.first())?;
            let b = a.get(1).map_or(Ok([a0[0] + 1.0, a0[1] + 1.0]), p2)?;
            out.push(area(vec![vec![a0, [b[0], a0[1]], b, [a0[0], b[1]]]]));
        }
        (Some(h @ ("Circle" | "Disk")), _) => {
            let (c, r) = (centre(a.first())?, radii(a.get(1))?);
            if r[0] <= 0.0 || r[1] <= 0.0 { return Err("A circle needs a positive radius".into()) }
            let t = a.get(2).map(p2).transpose()?;
            let mut p = arc(c, r, t.map_or(0.0, |t| t[0]), t.map_or(2.0 * PI, |t| t[1]));
            out.push(if h == "Circle" { line(vec![p]) } else { if t.is_some() { p.push(c) } area(vec![p]) });
        }
        (Some("RegularPolygon"), _) => {
            let (c, r, n) = match a { [n] => ([0.0; 2], 1.0, n), [r, n] => ([0.0; 2], constant(r)?, n), [c, r, n] => (p2(c)?, constant(r)?, n), _ => return Err(need("RegularPolygon[{x, y}, r, n]")) };
            let n = n.as_i64().filter(|n| (3..=1000).contains(n)).ok_or("A regular polygon needs 3 or more sides")?;
            let off = -PI / 2.0 + PI / n as f64;
            out.push(area(vec![(0..n).map(|k| { let t = off + 2.0 * PI * k as f64 / n as f64; [c[0] + r * t.cos(), c[1] + r * t.sin()] }).collect()]));
        }
        (Some("BezierCurve"), [p]) => {
            let p = many(p, p2)?;
            // de Casteljau
            out.push(line(vec![(0..=100).map(|i| { let t = i as f64 / 100.0; let mut q = p.clone(); while q.len() > 1 { q = q.windows(2).map(|w| [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]).collect() } q[0] }).collect()]));
        }
        (Some("Text" | "Inset"), [t, rest @ ..]) => {
            let at = rest.first().map_or(Ok([0.0; 2]), p2)?;
            let anchor = match rest.get(1).map(p2).transpose()? { Some(o) if o[0] < -0.4 => 1, Some(o) if o[0] > 0.4 => -1, _ => 0 };
            out.push(Item::Text { at, text: word(t), anchor, paint: if pen.set { s.paint } else { Paint::Ink } });
        }
        _ => return Err(format!("{e} isn't a shape this plotter knows")),
    }
    // A filled shape has its line on top, and may be nothing but a line
    if let Some(Item::Area { loops, .. }) = out.get(from) {
        let round = |l: &Vec<P2>| l.iter().chain(l.first()).copied().collect();
        let edge = pen.edge.map(|style| Item::Lines { style, paths: loops.iter().map(round).collect() });
        if pen.hollow { out.truncate(from) }
        out.extend(edge);
    }
    Ok(())
}
fn graphics(a: &[Expr], q: &Request) -> Result<Scene, String> {
    let Args { body, mut o } = split("Graphics", a)?;
    let [b] = &body[..] else { return Err("Write it as Graphics[{shapes}]".into()) };
    let mut it = vec![];
    let mut pen = Pen { s: Style { paint: Paint::Ink, width: 1.5, dash: Dash::Solid, alpha: 1.0 }, size: 3.5, set: false, edge: None, hollow: false };
    walk(b, &mut pen, &mut it)?;
    let mut r = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for i in &it {
        let p: Vec<P2> = match i { Item::Lines { paths, .. } => paths.concat(), Item::Area { loops, .. } => loops.concat(), Item::Dots { pts, .. } => pts.clone(), Item::Arrow { path, .. } => path.clone(), Item::Text { at, .. } => vec![*at], _ => vec![] };
        for p in p {
            if !p.iter().all(|x| x.is_finite()) { return Err("A shape has a coordinate that isn't a finite number".into()) }
            r = [r[0].min(p[0]), r[1].max(p[0]), r[2].min(p[1]), r[3].max(p[1])];
        }
    }
    if r[0] > r[1] { return Err("There is nothing to draw".into()) }
    let m = 0.05 * (r[1] - r[0]).max(r[3] - r[2]);
    let m = if m > 0.0 { m } else { 1.0 };
    let w = Want { w: if q.width > 0.0 { q.width } else { 640.0 }, h: if q.height > 0.0 { q.height } else { 400.0 }, ..Want::default() };
    let (mut x, mut y) = (q.x.or(o.x).unwrap_or((r[0] - m, r[1] + m)), q.y.or(o.y).unwrap_or((r[2] - m, r[3] + m)));
    if o.equal != Some(false) && o.axes.is_some_and(|a| a[0] || a[1]) { equalize(&mut x, &mut y, &w, (q.x.is_some(), q.y.is_some())) }
    if !(x.0 < x.1 && y.0 < y.1) { return Err("The plot range must go from a smaller number to a larger one".into()) }
    let mut s = Scene {
        title: std::mem::take(&mut o.title),
        view: View::Flat(Scene2 { x: AxisSpec::new(x.0, x.1), y: AxisSpec::new(y.0, y.1), equal: o.equal != Some(false), axes: false, items: it, features: vec![], legend: vec![], live: false, dress: Dress::default() }),
        status: Status { grade: Grade::Exact, reason: "Every shape is drawn where its coordinates put it".into() },
        notes: std::mem::take(&mut o.notes), controls: vec![], source: String::new(),
    };
    dressed("Graphics", &mut s, &mut o)?;
    Ok(s)
}
fn graphics3(a: &[Expr], q: &Request) -> Result<Scene, String> {
    let Args { body, o } = split("Graphics3D", a)?;
    let [b] = &body[..] else { return Err("Write it as Graphics3D[{shapes}]".into()) };
    let mut sc = Scene3 { lo: [f64::INFINITY; 3], hi: [f64::NEG_INFINITY; 3], ratio: [1.0; 3], labels: std::array::from_fn(|k| o.labels.get(k).cloned().unwrap_or_default()), surfaces: vec![], curves: vec![], points: vec![], legend: vec![], axes: o.axes.is_some_and(|a| a[0]) };
    let pen = Pen { s: Style { paint: Paint::Series(0), width: 2.0, dash: Dash::Solid, alpha: 1.0 }, size: 4.0, set: false, edge: None, hollow: false };
    walk3(b, &mut pen.clone(), &mut sc, if q.detail > 0 { q.detail } else { 40 })?;
    let pts = sc.surfaces.iter().flat_map(|s| s.mesh.pos.iter()).chain(sc.curves.iter().flat_map(|c| c.0.iter().flatten())).chain(sc.points.iter().flat_map(|p| p.0.iter()));
    let (mut lo, mut hi) = (sc.lo, sc.hi);
    for p in pts { for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]) } }
    if !(0..3).all(|k| lo[k].is_finite() && hi[k].is_finite() && lo[k] <= hi[k]) { return Err("There is nothing to draw".into()) }
    let big = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max).max(1e-9);
    for k in 0..3 { let m = 0.03 * big; lo[k] -= m; hi[k] += m }
    // normals were given in true shape; the renderer expects them in the box
    if !o.styles.is_empty() || o.mesh.is_some() || !o.names.is_empty() { return Err("Graphics3D has no curves of its own; put the colour before the shape: Graphics3D[{Red, Sphere[]}]".into()) }
    sc.ratio = std::array::from_fn(|k| (hi[k] - lo[k]) / (1.06 * big));
    let r = sc.ratio;
    for s in &mut sc.surfaces { for n in &mut s.mesh.nor { *n = mesh::unit(std::array::from_fn(|k| n[k] * r[k])) } }
    (sc.lo, sc.hi) = (lo, hi);
    if let Some(r) = o.ratio { sc.ratio = r }
    Ok(Scene { title: o.title, view: View::Solid(sc), status: Status { grade: Grade::Exact, reason: "Every shape is drawn where its coordinates put it".into() }, notes: o.notes, controls: vec![], source: String::new() })
}
fn walk3(e: &Expr, pen: &mut Pen, sc: &mut Scene3, n: usize) -> Result<(), String> {
    if let Some(l) = e.args_of("List") {
        let mut inner = pen.clone();
        return l.iter().try_for_each(|x| walk3(x, &mut inner, sc, n));
    }
    if pen_change(e, pen)? { return Ok(()) }
    if let Some(l) = table(e, &mut 2000)? { return walk3(&Expr::list(l), pen, sc, n) }
    let a = e.args();
    let c = pen.s.paint;
    let mut add = |m: Mesh| sc.surfaces.push(Surface { mesh: m, paint: Some(match c { Paint::Rgb(_) | Paint::Series(_) => c, _ => Paint::Rgb([150; 3]) }), lines: [0, 0], alpha: pen.s.alpha });
    let grid = |nu: usize, nv: usize, f: &dyn Fn(f64, f64) -> (P3, P3)| {
        let mut m = Mesh::default();
        for j in 0..=nv { for i in 0..=nu { let (p, q) = f(i as f64 / nu as f64, j as f64 / nv as f64); m.pos.push(p); m.nor.push(q); m.uv.push([0.0; 2]) } }
        for j in 0..nv { for i in 0..nu { let a = (j * (nu + 1) + i) as u32; let b = a + nu as u32 + 1; m.tri.extend([[a, a + 1, b + 1], [a, b + 1, b]]) } }
        m
    };
    let flat = |p: &[P3]| {
        let mut m = Mesh::default();
        let (u, v) = (std::array::from_fn(|k| p[1][k] - p[0][k]), std::array::from_fn(|k| p[2][k] - p[0][k]));
        let (u, v): (P3, P3) = (u, v);
        let nr = mesh::unit([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]);
        for q in p { m.pos.push(*q); m.nor.push(nr); m.uv.push([0.0; 2]) }
        for i in 1..p.len() as u32 - 1 { m.tri.push([0, i, i + 1]) }
        m
    };
    match (e.head_name(), a) {
        (Some("Point"), [p]) => sc.points.push((many(p, p3)?, c)),
        (Some("Line" | "Arrow"), [p]) => sc.curves.push((vec![many(p, p3)?], c)),
        (Some("Polygon" | "Triangle"), [p]) => { let v = many(p, p3)?; if v.len() < 3 { return Err("A polygon needs at least three corners".into()) } add(flat(&v)) }
        (Some("Sphere" | "Ball"), _) => {
            let ps = a.first().map_or(Ok(vec![[0.0; 3]]), |p| many(p, p3))?;
            let r = a.get(1).map_or(Ok(1.0), constant)?;
            if r <= 0.0 { return Err("A sphere needs a positive radius".into()) }
            for o in ps { add(grid(n, n / 2, &|u, v| { let (t, f) = (u * 2.0 * PI, v * PI); let q = [f.sin() * t.cos(), f.sin() * t.sin(), f.cos()]; (std::array::from_fn(|k| o[k] + r * q[k]), q) })) }
        }
        (Some("Cuboid" | "Cube"), _) => {
            let l = a.first().map_or(Ok([0.0; 3]), p3)?;
            let h = a.get(1).map_or(Ok(l.map(|x| x + 1.0)), p3)?;
            for k in 0..3 { for hi in [false, true] {
                let (i, j) = ((k + 1) % 3, (k + 2) % 3);
                let q = [(false, false), (true, false), (true, true), (false, true)].map(|(s, t)| { let mut p = l; p[k] = if hi { h[k] } else { l[k] }; if s { p[i] = h[i] } if t { p[j] = h[j] } p });
                add(flat(&q));
            } }
        }
        (Some(kind @ ("Cylinder" | "Cone")), _) => {
            let ends = a.first().map_or(Ok(vec![[0.0, 0.0, -1.0], [0.0, 0.0, 1.0]]), |p| many(p, p3))?;
            let r = a.get(1).map_or(Ok(1.0), constant)?;
            let [p, q] = ends[..] else { return Err(format!("Write it as {kind}[{{{{x1, y1, z1}}, {{x2, y2, z2}}}}, r]")) };
            let d: P3 = std::array::from_fn(|k| q[k] - p[k]);
            let w = mesh::unit(d);
            let len = d.iter().map(|x| x * x).sum::<f64>().sqrt();
            if !(len > 0.0 && r > 0.0) { return Err(format!("A {} needs a positive length and radius", kind.to_lowercase())) }
            let t = if w[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
            let u = mesh::unit([t[1] * w[2] - t[2] * w[1], t[2] * w[0] - t[0] * w[2], t[0] * w[1] - t[1] * w[0]]);
            let v = [w[1] * u[2] - w[2] * u[1], w[2] * u[0] - w[0] * u[2], w[0] * u[1] - w[1] * u[0]];
            let cone = kind == "Cone";
            let ring = |t: f64, s: f64, h: f64| -> P3 { std::array::from_fn(|k| p[k] + d[k] * h + r * s * (t.cos() * u[k] + t.sin() * v[k])) };
            add(grid(n, 8, &|x, y| { let t = x * 2.0 * PI; let s = if cone { 1.0 - y } else { 1.0 }; (ring(t, s, y), mesh::unit(std::array::from_fn(|k| t.cos() * u[k] + t.sin() * v[k] + if cone { w[k] * r / len } else { 0.0 }))) }));
            let caps: &[f64] = if cone { &[0.0] } else { &[0.0, 1.0] };
            for &h in caps { let mut m = flat(&(0..n * 2).map(|i| ring(i as f64 / (n * 2) as f64 * 2.0 * PI, 1.0, h)).collect::<Vec<_>>()); let s = if h == 0.0 { -1.0 } else { 1.0 }; m.nor.iter_mut().for_each(|q| *q = w.map(|x| x * s)); add(m) }
        }
        _ => return Err(format!("{e} isn't a solid shape this plotter knows")),
    }
    Ok(())
}

// ---------- controls ----------
/// The sliders and choices of a `Manipulate`.
pub fn controls(specs: &[Expr]) -> Result<Vec<Control>, String> {
    specs.iter().map(|s| {
        let bad = || format!("{s} isn't a control; write {{a, 0, 5}} or {{a, {{1, 2, 3}}}}");
        let l = s.args_of("List").ok_or_else(bad)?;
        let (head, rest) = l.split_first().ok_or_else(bad)?;
        let (name, init, label) = match head.args_of("List") {
            Some([n]) => (n, None, None),
            Some([n, i]) => (n, Some(i), None),
            Some([n, i, t]) => (n, Some(i), Some(word(t))),
            _ => (head, None, None),
        };
        let n = name.as_sym().ok_or_else(bad)?.name().to_string();
        let label = label.unwrap_or_else(|| n.clone());
        if let [o] = rest {
            if let Some(o) = o.args_of("List") {
                if o.is_empty() { return Err(bad()) }
                let init = init.and_then(|i| o.iter().position(|x| x == i)).unwrap_or(0);
                return Ok(Control::Choice { name: n, label, options: o.iter().map(|x| x.to_string()).collect(), init });
            }
        }
        let v = rest.iter().map(constant).collect::<Result<Vec<_>, _>>()?;
        let (lo, hi, step) = match v[..] { [a, b] => (a, b, (b - a) / 100.0), [a, b, s] if s > 0.0 => (a, b, s), _ => return Err(bad()) };
        if lo >= hi { return Err(format!("The range for {n} must go from a smaller number to a larger one")) }
        Ok(Control::Slider { name: n, label, lo, hi, step, init: init.map(constant).transpose()?.unwrap_or(lo).clamp(lo, hi) })
    }).collect()
}
/// Draw the body with the given values; choices take their position in the list as value.
fn manipulate(e: &Expr, q: &Request) -> Result<Scene, String> {
    let a = e.args();
    let n = a.iter().position(|x| matches!(x.head_name(), Some("Rule"))).unwrap_or(a.len());
    let [body, specs @ ..] = &a[..n] else { return Err("Write it as Manipulate[picture, {a, 0, 5}]".into()) };
    if specs.is_empty() { return Err("Manipulate needs at least one control, such as {a, 0, 5}".into()) }
    let mut c = controls(specs)?;
    let mut b = body.clone();
    for (k, s) in c.iter_mut().zip(specs) {
        let given = |n: &str| q.params.iter().find(|p| p.0 == n).map(|p| p.1);
        match k {
            Control::Slider { name, lo, hi, init, .. } => { if let Some(v) = given(name).filter(|v| v.is_finite()) { *init = v.clamp(*lo, *hi) } b = b.subst_raw(&Expr::sym(name), &tidy(*init)) }
            Control::Choice { name, options, init, .. } => {
                if let Some(v) = given(name) { *init = (v.max(0.0) as usize).min(options.len() - 1) }
                b = b.subst_raw(&Expr::sym(name), &s.args()[1].args()[*init]);
            }
        }
    }
    if b.any(&mut |s| s.args_of("Manipulate").is_some()) { return Err("Put all the controls in one Manipulate: Manipulate[picture, {a, 0, 5}, {b, 0, 5}]".into()) }
    if !is_graphic(&b) { return Err("Manipulate needs a picture inside, such as Plot[Sin[a x], {x, 0, 10}]".into()) }
    let mut s = draw(&b, &Request { params: vec![], ..q.clone() })?;
    s.controls = c;
    s.source = e.to_string();
    Ok(s)
}

/// Check that a formula can be plotted at all, without drawing it.
pub fn plottable(e: &Expr, vars: &[Expr], ext: &[Ext]) -> Result<(), String> {
    Prog::new(e, vars, ext).map(|_| ())
}
/// The WolframAlpha-style picture for a formula in one variable: a near view chosen to show
/// what is interesting, then a wider one.
pub fn overview(e: &Expr, x: &Expr, q: &Request) -> Result<Vec<Scene>, String> {
    let f = crate::study::Func::new(e, x, &q.aid())?;
    let mut out = vec![];
    let mut last = String::new();
    for w in crate::study::windows(&[f]) {
        let p = Expr::call("Plot", vec![e.clone(), Expr::list(vec![x.clone(), Expr::real(w.lo), Expr::real(w.hi)])]);
        match draw(&p, q) { Ok(mut s) => { s.notes.insert(0, format!("{}.", w.why)); out.push(s) } Err(m) => last = m }
    }
    if out.is_empty() { Err(last) } else { Ok(out) }
}
