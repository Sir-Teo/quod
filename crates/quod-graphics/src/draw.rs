//! From Wolfram-style input to a scene: `Plot[Sin[x], {x, 0, 2 Pi}]`, `Graphics[...]`,
//! `Show[...]` and `Manipulate[...]`.
use crate::data::{self, Bins, Chart, Height};
use crate::field::{density, equations, regions, vectors, Levels};
use crate::options::{dressed, known, mark, options, series, Mark, Opts, Stack};
use crate::place::{along, place, Tag};
use crate::sets::{self, Sets};
use crate::terrain::{self, Terrain};
use crate::{charts, paint};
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
    "RevolutionPlot3D", "SphericalPlot3D", "ListPointPlot3D", "DateListPlot", "BubbleChart", "RingChart", "NumberLinePlot", "TimelinePlot", "RadialAxisPlot", "SmoothHistogram", "WordCloud", "AngularGauge", "PairedBarChart", "SankeyDiagram", "SectorChart", "StackedListPlot",
    "ListPlot3D", "ListContourPlot", "ListDensityPlot", "Spectrogram", "Legended", "Graphics", "Graphics3D", "Show", "Manipulate", "Chart",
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
        // A list of numbers with a name is one set, however few they are
        let apart = list && !names.is_empty() && body.len() == 1 && o.over.is_none();
        body[0] = if apart { Expr::list(e_list(&f).iter().map(|s| pair(s).unwrap_or_else(|| s.clone())).collect()) } else { f };
        if o.names.is_empty() && !names.is_empty() && o.legend.is_none() { (o.names, o.legend) = (names, Some(true)) }
    }
    // Names of curves, and of single values and sets
    let mut tags: Vec<(usize, String, bool, Option<[i8; 2]>)> = vec![];
    if let (true, Some(f)) = (matches!(h, "Plot" | "LogPlot" | "LogLogPlot" | "LogLinearPlot" | "ParametricPlot" | "PolarPlot"), body.first()) { if let Some(f) = spoken(f, &mut tags, &mut o.styles, &mut o.each)? { body[0] = f } }
    let mut said = Sets::default();
    let sets_too = list || h == "StackedListPlot" || h == "SmoothHistogram";
    if let (true, Some(f)) = (sets_too && body.first().is_some_and(sets::wrapped), body.first()) { said = sets::unwrap(f, h == "DateListPlot")?; body[0] = said.plain.take().unwrap_or_else(|| f.clone()) }
    let Some(f) = body.first() else { return Err(format!("{h} needs something to draw")) };
    let data = matches!(h, "SmoothHistogram" | "PairedBarChart" | "StackedListPlot" | "RadialAxisPlot" | "Spectrogram") || h.starts_with("List") || matches!(h, "BarChart" | "PieChart" | "Histogram" | "BoxWhiskerChart" | "ArrayPlot" | "MatrixPlot" | "DiscretePlot");
    // By itself this crate has machine numbers only, and what came through them is as good as they are
    let rounded = data && q.help.is_none() && (h == "DiscretePlot" || worked(f));
    let aid = q.aid();
    let own = matches!(h, "NumberLinePlot" | "TimelinePlot" | "WordCloud" | "AngularGauge" | "SankeyDiagram");
    // What stands around a number is no work for the evaluator
    let kept = matches!(h, "BarChart" | "PieChart" | "RingChart" | "RadialAxisPlot") && sets::wrapped(f);
    let f = &if h == "DiscretePlot" || own { f.clone() } else if kept { leaves(f, &aid)? } else if data { exact(f, &aid)? } else { opened(f, &body[1..], &aid) };
    // A Table of labelled values is a list of them only now
    let again = if sets_too && worked(f) && sets::wrapped(f) { said = sets::unwrap(f, h == "DateListPlot")?; said.plain.take() } else { None };
    let f = again.as_ref().unwrap_or(f);
    if !said.legend.is_empty() && o.names.is_empty() && o.legend.is_none() { o.names = said.legend.clone(); if said.legend.len() == 1 { o.legend = Some(true) } }
    let (dw, dh) = o.dress.size.map_or((640.0, 400.0), |(w, h)| (w, h.unwrap_or(0.62 * w)));
    let pick = |r: f64, d: f64| if r > 0.0 { r } else { d }.clamp(60.0, 4000.0);
    let mut w = Want { w: pick(q.width, dw), h: pick(q.height, dh), x: q.x.or(o.x), y: q.y.or(o.y), names: o.names.clone(), fill: o.fill, between: o.between, equal: o.equal.unwrap_or(false), ..Want::default() };
    let w3 = Want3 { n: if o.n > 0 { o.n.clamp(4, 200) } else if q.detail > 0 { q.detail.clamp(4, 200) } else { 48 }, x: o.x, y: o.y, z: o.z, names: o.names.clone(), labels: std::array::from_fn(|k| o.labels.get(k).cloned().unwrap_or_default()), equal: o.equal == Some(true), ..Want3::default() };
    let ch = Chart { names: o.names.clone(), labels: o.chart_labels.clone(), x: q.x.or(o.x), y: q.y.or(o.y), log: (o.log.0.unwrap_or(false), o.log.1.unwrap_or(false)), horizontal: o.horizontal, dots: o.dots, stack: o.stack.unwrap_or(Stack::Beside), tell: o.tell, each: o.styles.len().max(usize::from(!o.names.is_empty()) * o.names.len()), date: false, also: vec![] };
    let mut held: Vec<Vec<P2>> = vec![];
    let mut levels: Vec<(f64, Vec<P2>)> = vec![];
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
        "ParametricPlot" if body.len() == 3 => {
            let (Some([x, y]), (u, r), (v, s)) = (f.args_of("List").filter(|l| !l.iter().any(Expr::is_list)), full_spec(&body[1])?, full_spec(&body[2])?) else { return Err("A region needs one pair of coordinates and two ranges: ParametricPlot[{r Cos[t], r Sin[t]}, {t, 0, Pi}, {r, 1, 2}]".into()) };
            different(&[&u, &v])?;
            w.equal = o.equal.unwrap_or(true);
            paint::sheet(x, y, &[u, v], [r, s], &w, ext)?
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
            let mut s = parametric(&cs, &t, r, &w, ext)?;
            if let (true, View::Flat(f)) = (o.polar, &mut s.view) { paint::polar(f) }
            s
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
                if o.tell_levels { return Err("ContourLabels are for the lines of a function. A curve given by an equation has no level to write on it; PlotLegends names it".into()) }
                let mut s = equations(&fs, &v, &w, ext)?;
                if let (Some(c), View::Flat(f)) = (&o.region, &mut s.view) {
                    paint::cut1(f, c, ext)?;
                    f.features.clear();
                    s.notes.push("Only the part of the curve is drawn that satisfies the RegionFunction.".into());
                }
                s
            } else {
                if fs.len() != 1 { return Err(format!("{h} draws one function at a time")) }
                let value = f;
                let mut s = density(f, &v, &w, if h == "ContourPlot" { Some(o.levels.take().unwrap_or(Levels::Auto)) } else { None }, ext)?;
                if let View::Flat(f) = &mut s.view {
                    if let Some(c) = &o.region { paint::cut2(f, c, value, &v, ext)? }
                    heights(h, f, &o)?;
                    levels = lined(f, &mut o);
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
            vectors(&[u.clone(), v.clone()], &vs, &w, h == "StreamPlot", o.many, ext)?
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
            let joined = o.joined.unwrap_or(h == "ListLinePlot" || h == "DateListPlot");
            if !said.ticks.is_empty() && dates.is_none() { c.x = c.x.or(Some((0.4, said.ticks.len() as f64 + 0.6))) }
            if !joined && c.dots == Some(false) { c.dots = None; o.notes.push("Without a line the points are all there is, so they are drawn whatever PlotMarkers and Mesh say.".into()) }
            c.also = said.off.iter().filter_map(|(s, i, e)| { let p = sets.get(*s)?.get(*i)?; Some([[p[0] - e[0], p[1] - e[2]], [p[0] + e[1], p[1] + e[3]]]) }).flatten().collect();
            held = sets.clone();
            let bent = o.order.filter(|k| *k != 1);
            if let (Some(_), false) = (bent, joined) { return Err("InterpolationOrder says how the line between the points runs. Add Joined -> True, or use ListLinePlot".into()) }
            let mut s = match bent {
                None => data::points(sets, joined, o.fill, &c)?,
                Some(k) => {
                    // The line bends between the values, and the dots stand at the values themselves
                    let bent = sets.iter().map(|s| { let parts: Vec<Vec<P2>> = s.split(|p| !p.iter().all(|x| x.is_finite())).map(|p| sets::smooth(p, k)).collect::<Result<_, _>>()?; Ok(parts.join(&[f64::NAN; 2])) }).collect::<Result<Vec<_>, String>>()?;
                    let mut s = data::points(bent, true, o.fill, &Chart { dots: Some(false), ..c.clone() })?;
                    if c.dots.unwrap_or(sets.iter().all(|s| s.len() <= 40)) { if let (View::Flat(f), View::Flat(d)) = (&mut s.view, data::points(sets, false, None, &c)?.view) { f.items.extend(d.items) } }
                    s
                }
            };
            if let View::Flat(f) = &mut s.view {
                f.items.extend(whiskers(&said, &held, (f.x.hi - f.x.lo) * 0.009, (f.y.hi - f.y.lo) * 0.014, c.log));
                if !said.ticks.is_empty() && dates.is_none() { f.x.names = said.ticks.iter().enumerate().map(|(k, n)| (k as f64 + 1.0, n.clone())).collect() }
                labels_of_dots(f, &said, &held);
                for (k, i, m) in &said.looks { if let Some(p) = held.get(*k).and_then(|s| s.get(*i)) { let mut st = Style::series(*k); m.put(&mut st); f.items.push(Item::Dots { style: st, pts: vec![*p], open: false, size: m.size.unwrap_or(4.0), labels: vec![], rows: vec![] }) } }
            }
            for (k, m) in &said.looks_of_sets { o.each = true; while o.styles.len() <= *k { o.styles.push(Mark::default()) } o.styles[*k] = o.styles[*k].over(*m) }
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
            held = sets.iter().map(|s| s.iter().map(|p| [p[0], p[1]]).collect()).collect();
            // One name for each circle, or for each set where there are as many sets
            let names = &o.chart_labels;
            if !names.is_empty() {
                let all: usize = held.iter().map(Vec::len).sum();
                if names.len() == all { let mut n = names.iter(); for (k, s) in held.iter().enumerate() { for i in 0..s.len() { said.names.push((k, i, n.next().cloned().unwrap_or_default(), false, None)) } } }
                else { return Err(format!("There are {} names in ChartLabels for {all} circles", names.len())) }
            }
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
            let b = Bars::read(f)?;
            let most = b.v.iter().map(Vec::len).max().unwrap_or(0);
            let (mut labels, mut bars) = (ch.labels.clone(), std::mem::take(&mut o.bar_names));
            // A single row of names for bars in groups belongs to the groups if there are as many, and else to the bars
            if bars.is_empty() && most > 1 && labels.len() != b.v.len() && labels.len() == most { std::mem::swap(&mut labels, &mut bars) }
            else if bars.is_empty() && most > 1 && !labels.is_empty() && labels.len() == most { o.notes.push("The names are those of the groups. For the bars in each group write ChartLabels -> {None, {...}}.".into()) }
            if most <= 1 && labels.is_empty() { labels = std::mem::take(&mut bars) }
            let bars = if bars.is_empty() { b.bars.clone() } else { if bars.len() != most { return Err(format!("There are {} names for {most} bars in each group", bars.len())) } bars };
            if !bars.is_empty() && most > 1 && o.legend != Some(false) {
                o.names = if o.names.is_empty() { bars } else { bars.iter().enumerate().map(|(k, n)| o.names.get(k).filter(|m| *m != n).map_or(n.clone(), |m| format!("{n}: {m}"))).collect() };
                o.legend = Some(true);
            }
            let ch = Chart { labels: if labels.is_empty() { b.groups.clone() } else { labels }, names: o.names.clone(), also: b.off.iter().flat_map(|o| [[0.0, o.2], [0.0, o.3]]).collect(), ..ch };
            let mut s = data::bars(b.v.clone(), &ch)?;
            if !b.off.is_empty() || !b.looks.is_empty() { b.finish(&mut s, &ch)? }
            s
        }
        "PieChart" | "RingChart" => {
            only(1, &format!("{h}[{{3, 5, 2}}]"))?;
            let (v, named) = labelled(f)?;
            let mut l = v.args_of("List").and_then(|l| l.iter().map(num).collect::<Option<Vec<_>>>()).ok_or_else(|| format!("{h} takes one list of numbers, such as {{3, 5, 2}}"))?;
            // Names stand beside the parts. Only where there are two for each does one go into a legend
            let (names, legend) = if ch.labels.is_empty() { (if ch.names.is_empty() { named } else { ch.names.clone() }, vec![]) } else { (ch.labels.clone(), ch.names.clone()) };
            let (mut names, mut legend) = (names, legend);
            if o.backwards { l.reverse(); names.reverse(); legend.reverse() }
            data::pie(if h == "RingChart" { 0.55 } else { 0.0 }, l, names, legend, o.styles.len())?
        }
        "ArrayPlot" | "MatrixPlot" => {
            only(1, &format!("{h}[{{{{1, 0}}, {{0, 1}}}}]"))?;
            let v = values(f)?;
            let rows = v.args_of("List").and_then(|l| l.iter().map(|r| r.args_of("List")?.iter().map(num).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>()).ok_or("Give the numbers in rows: {{1, 0}, {0, 1}}")?;
            let (nx, ny) = (rows.iter().map(Vec::len).max().unwrap_or(0), rows.len());
            let mut s = data::cells(rows, std::mem::take(&mut o.tint), &std::mem::take(&mut o.rules), h == "MatrixPlot")?;
            if let (Some(on), View::Flat(f)) = (o.lines, &mut s.view) {
                if on && nx * ny > 40_000 { return Err("So many squares are smaller than the lines between them. Leave Mesh out".into()) }
                let (w, h) = (nx as f64 + 0.5, ny as f64 + 0.5);
                if on { f.items.push(Item::Lines { style: Style { paint: Paint::Dim, width: 1.0, dash: Dash::Solid, alpha: 0.8 }, paths: (0..=nx).map(|i| { let x = i as f64 + 0.5; vec![[x, 0.5], [x, h]] }).chain((0..=ny).map(|j| { let y = j as f64 + 0.5; vec![[0.5, y], [w, y]] })).collect() }) }
            }
            s
        }
        "Histogram" => {
            let how = "Write it as Histogram[data], Histogram[data, bins] or Histogram[data, bins, \"Probability\"]";
            let kind = |e: &Expr| match e.as_str() { Some(n) => Height::named(n).ok_or_else(|| format!("The height of a histogram can be \"Count\", \"Probability\", \"PDF\", \"Intensity\", \"CumulativeCount\", \"CDF\", \"SurvivalCount\" or \"SF\", not {e}")), None => Err(how.to_string()) };
            let bins = |b: &Expr| -> Result<Bins, String> { Ok(match (b.args_of("List"), b.as_str()) {
                _ if b.is_sym("Automatic") => Bins::Auto,
                (Some([d]), _) => match d.args_of("List") { Some(e) => Bins::Edges(e.iter().map(constant).collect::<Result<_, _>>()?), None => Bins::Width(constant(d)?) },
                (Some([a, b, d]), _) => Bins::Range(constant(a)?, constant(b)?, constant(d)?),
                (Some(_), _) => return Err("Bins are a number of them, a width {d}, a range {a, b, d}, or a list of edges {{e1, e2, e3}}".into()),
                (_, Some("Sturges")) => Bins::Sturges, (_, Some("Scott")) => Bins::Scott, (_, Some("FreedmanDiaconis")) => Bins::Freedman,
                (_, Some(_)) => return Err(format!("The rule for the bins can be \"Sturges\", \"Scott\" or \"FreedmanDiaconis\", not {b}")),
                _ => Bins::Count(constant(b)?.max(0.0) as usize),
            }) };
            let (b, t) = match &body[1..] { [] => (Bins::Auto, Height::Count), [b] => match b.as_str().and_then(Height::named) { Some(t) => (Bins::Auto, t), None => (bins(b)?, Height::Count) }, [b, t] => (bins(b)?, kind(t)?), _ => return Err(how.into()) };
            let (s, names) = named_sets(f)?;
            if o.names.is_empty() && o.legend.is_none() { o.names = names }
            data::histograms(s, &b, t, &Chart { names: o.names.clone(), ..ch })?
        }
        "SmoothHistogram" => {
            let how = "Write it as SmoothHistogram[data], SmoothHistogram[data, width] or SmoothHistogram[data, width, \"CDF\"]";
            let sum = match body.get(2) { None => false, Some(e) => match e.as_str() { Some("PDF") => false, Some("CDF") => true, _ => return Err(format!("The third part can be \"PDF\" or \"CDF\", not {e}")) } };
            if body.len() > 3 { return Err(how.into()) }
            let (mut v, names) = named_sets(f)?;
            if o.names.is_empty() && o.legend.is_none() { o.names = names }
            for s in &mut v { s.retain(|x| x.is_finite()); s.sort_by(f64::total_cmp) }
            if v.iter().any(|s| s.len() < 2) { return Err("A smooth density needs at least two values".into()) }
            data::limits(v.iter().map(Vec::len).sum())?;
            let width = |s: &Vec<f64>| -> Result<f64, String> { Ok(match body.get(1) {
                None => terrain::silverman(s, 0.9),
                Some(e) if e.is_sym("Automatic") || e.as_str() == Some("Silverman") => terrain::silverman(s, 0.9),
                Some(e) if e.as_str() == Some("Scott") => terrain::silverman(s, 1.06),
                Some(e) => constant(e).ok().filter(|w| *w > 0.0 && w.is_finite()).ok_or_else(|| format!("The width of the curve at each value is a number above 0, \"Silverman\" or \"Scott\", not {e}"))?,
            }) };
            let ws = v.iter().map(width).collect::<Result<Vec<_>, _>>()?;
            let x = ch.x.map_or_else(|| terrain::reach(&v.iter().collect::<Vec<_>>(), ws.iter().copied().fold(0.0, f64::max)), Ok)?;
            // So many values that each would take too long lie closer than the picture can show
            let few = |s: &[f64]| -> Vec<f64> { if s.len() <= 4000 { s.to_vec() } else { (0..4000).map(|k| data::quantile(s, (k as f64 + 0.5) / 4000.0)).collect() } };
            if v.iter().any(|s| s.len() > 4000) { o.notes.push("The curve is drawn from 4000 quantiles of the data.".into()) }
            let sets: Vec<Vec<P2>> = v.iter().zip(&ws).map(|(s, w)| terrain::kernel(&few(s), *w, x, sum)).collect();
            let mut s = data::points(sets, true, Some(o.fill.unwrap_or(0.0)), &Chart { dots: Some(false), x: Some(x), names: o.names.clone(), ..ch })?;
            s.status = Status { grade: Grade::Estimate, reason: "An estimate of the density: a normal curve is laid over every value, and all are added".into() };
            s.notes.push(format!("The curve at each value has the standard deviation {}{}.", ws.iter().map(|w| ticks::number(*w, 4)).collect::<Vec<_>>().join(" and "), if body.len() < 2 { ", after Silverman's rule of thumb" } else { "" }));
            s
        }
        "BoxWhiskerChart" => {
            let how = match &body[1..] {
                [] => data::Whiskers::default(),
                [e] => { let l = e.args_of("List").unwrap_or(std::slice::from_ref(e)); let mut w = data::Whiskers::default(); for e in l { match e.as_str() { Some("Outliers") => {} Some("Basic" | "Median") => w.ends = true, Some("Mean") => w.mean = true, _ if e.is_sym("Automatic") || e.is_sym("None") => {} _ => return Err(format!("The marks of a box can be \"Outliers\", \"Basic\" (whiskers to the ends) or \"Mean\", not {e}")) } } w }
                _ => return Err("Write it as BoxWhiskerChart[{{1, 2, 5}, {2, 3, 4}}]".into()),
            };
            let (v, names) = named_sets(f)?;
            data::boxes(v, how, &Chart { labels: if ch.labels.is_empty() { names } else { ch.labels.clone() }, ..ch })?
        }
        "StackedListPlot" => {
            only(1, "StackedListPlot[{{1, 2, 3}, {2, 2, 1}}]")?;
            let sets = point_sets(f, None)?;
            let n = sets.iter().map(Vec::len).max().unwrap_or(0);
            if n < 2 || sets.iter().any(|s| s.len() != n || (0..n).any(|i| s[i][0] != sets[0][i][0])) { return Err("Lists that are put on top of each other need the same places from left to right".into()) }
            if sets.iter().flatten().any(|p| !p[1].is_finite()) { return Err("Every value must be a finite number, because the next list stands on it".into()) }
            let mut up: Vec<Vec<P2>> = vec![];
            for s in sets { let t = s.iter().enumerate().map(|(i, p)| [p[0], p[1] + up.last().map_or(0.0, |u| u[i][1])]).collect(); up.push(t) }
            let mut s = data::points(up.clone(), true, None, &Chart { dots: Some(false), also: vec![[up[0][0][0], 0.0]], ..ch })?;
            if let View::Flat(f) = &mut s.view { for k in (0..up.len()).rev() { let mut l = up[k].clone(); l.extend(if k > 0 { up[k - 1].iter().rev().copied().collect() } else { vec![[l[n - 1][0], 0.0], [l[0][0], 0.0]] }); f.items.insert(0, Item::Area { style: Style::series(k).alpha(0.35), loops: vec![l] }) } }
            held = up;
            s
        }
        "RadialAxisPlot" => {
            only(1, "RadialAxisPlot[{4, 2, 5, 3}]")?;
            let b = Bars::read(f)?;
            // One list is one set, whose values are the spokes
            let (v, sets, spokes) = if b.v.iter().all(|g| g.len() == 1) && b.bars.is_empty() { (vec![b.v.concat()], vec![], b.groups.clone()) } else { (b.v.clone(), b.groups.clone(), b.bars.clone()) };
            if o.names.is_empty() && o.legend.is_none() { o.names = sets }
            charts::radial(v, if ch.labels.is_empty() { &spokes } else { &ch.labels }, &Chart { names: o.names.clone(), ..ch.clone() })?
        }
        "PairedBarChart" => {
            only(2, "PairedBarChart[{1, 2}, {3, 4}]")?;
            let (a, b) = (Bars::read(f)?, Bars::read(&if sets::wrapped(&body[1]) { leaves(&body[1], &aid)? } else { exact(&body[1], &aid)? })?);
            if a.v.iter().chain(&b.v).any(|g| g.len() != 1) { return Err("PairedBarChart takes two lists of numbers: PairedBarChart[{1, 2}, {3, 4}]".into()) }
            charts::paired(a.v.concat(), b.v.concat(), &Chart { labels: if ch.labels.is_empty() { a.groups.clone() } else { ch.labels.clone() }, ..ch })?
        }
        "SectorChart" => {
            only(1, "SectorChart[{{1, 2}, {2, 1}}], with angle and radius")?;
            let (v, named) = labelled(&exact(f, &aid)?)?;
            let v = v.args_of("List").and_then(|l| l.iter().map(|p| match p.args_of("List")? { [a, r] => Some([num(a)?, num(r)?]), _ => None }).collect::<Option<Vec<_>>>()).ok_or("Every sector needs two numbers, its angle and its radius: SectorChart[{{1, 2}, {2, 1}}]")?;
            charts::sectors(v, if ch.labels.is_empty() { &named } else { &ch.labels })?
        }
        "AngularGauge" => {
            let r = match &body[1..] { [] => None, [r] => Some(constant_pair(r).ok_or("Write it as AngularGauge[35, {0, 50}]")??), _ => return Err("Write it as AngularGauge[35, {0, 50}]".into()) };
            charts::gauge(constant(&exact(f, &aid)?)?, r, "")?
        }
        "WordCloud" => { only(1, "WordCloud[{\"rain\", \"sun\", \"rain\"}]")?; charts::cloud(weighed(&exact(f, &aid).unwrap_or_else(|_| f.clone()))?)? }
        "SankeyDiagram" => {
            only(1, "SankeyDiagram[{\"gas\" -> \"heat\", \"gas\" -> \"loss\"}]")?;
            let how = || "Every flow is \"gas\" -> \"heat\", {\"gas\" -> \"heat\", 3} or {\"gas\", \"heat\", 3}".to_string();
            let l = f.args_of("List").ok_or_else(how)?;
            let one = |e: &Expr| -> Result<(String, String, f64), String> { Ok(match (e.args_of("Rule"), e.args_of("List")) {
                (Some([a, b]), _) => if let Some([x, y]) = a.args_of("Rule") { (word(x), word(y), constant(b)?) } else { (word(a), word(b), 1.0) },
                (_, Some([r, w])) => match r.args_of("Rule") { Some([a, b]) => (word(a), word(b), constant(w)?), _ => return Err(how()) },
                (_, Some([a, b, w])) => (word(a), word(b), constant(w)?),
                _ => return Err(how()),
            }) };
            charts::sankey(l.iter().map(one).collect::<Result<_, _>>()?)?
        }
        "TimelinePlot" => {
            only(1, "TimelinePlot[{DateObject[{1969, 7, 20}] -> \"moon\"}]")?;
            charts::timeline(events(f, &aid)?, &ch)?
        }
        "NumberLinePlot" => {
            let mut rows = vec![];
            let mut spec_x: Option<(Expr, Option<(f64, f64)>)> = match &body[1..] { [] => None, [r] => Some(spec(r)?), _ => return Err("Write it as NumberLinePlot[x^2 < 9, x] or NumberLinePlot[{1, 2, 5}]".into()) };
            let l: Vec<Expr> = match f.args_of("List") { Some(l) if l.iter().all(|x| condition(x) || x.args_of("Interval").is_some() || x.is_list()) && !l.is_empty() => l.to_vec(), _ => vec![f.clone()] };
            let said = |e: &Expr| condition(e) || matches!(e.head_name(), Some("Equal" | "Inequality" | "Between"));
            if spec_x.is_none() && l.iter().any(said) { match &free(&l)[..] { [x] => spec_x = Some((x.clone(), None)), _ => return Err("Say which variable the conditions are about: NumberLinePlot[x^2 < a, x]".into()) } }
            if let Some((x, _)) = &spec_x { if !f.any(&mut |y| y == x) { return Err(format!("Nothing here depends on {x}. For numbers alone write NumberLinePlot[{{1, 2, 5}}]")) } }
            let window = q.x.or(o.x).or(spec_x.as_ref().and_then(|s| s.1));
            let mut ends: Option<(f64, f64)> = window;
            let (mut sure, mut names, mut endless) = (true, vec![], false);
            // Twice, because all rows share one window
            for round in 0..2 {
                rows.clear();
                names.clear();
                let mut seen: Option<(f64, f64)> = None;
                for e in &l {
                    let mut row = match (e.args_of("Interval"), &spec_x) {
                        (Some(v), _) => { let mut r = charts::Row::default(); for p in v { let (a, b) = constant_pair(p).ok_or("Write it as Interval[{1, 3}]")??; r.parts.push((a.min(b), a.max(b), true, true)) } r }
                        (_, Some((x, _))) if said(e) => {
                            let (r, w, ok, n) = charts::holds(e, x, if round == 0 { window } else { ends }, ext)?;
                            sure &= ok;
                            endless |= window.is_none();
                            names.extend(n);
                            seen = Some(seen.map_or(w, |s: (f64, f64)| (s.0.min(w.0), s.1.max(w.1))));
                            r
                        }
                        _ => charts::Row { points: number_sets(&exact(&if e.is_list() { e.clone() } else { Expr::list(vec![e.clone()]) }, &aid)?)?.concat(), ..Default::default() },
                    };
                    if row.points.iter().any(|p| !p.is_finite()) { return Err("A number line shows finite numbers only".into()) }
                    row.name = pretty(e);
                    rows.push(row);
                }
                if window.is_none() {
                    let v: Vec<f64> = l.iter().zip(&rows).filter(|(e, _)| !said(e)).flat_map(|(_, r)| r.points.iter().copied().chain(r.parts.iter().flat_map(|p| [p.0, p.1]))).collect();
                    if !v.is_empty() { let s = data::span(v.into_iter(), false, false)?; seen = Some(seen.map_or(s, |t| (s.0.min(t.0), s.1.max(t.1)))) }
                    ends = seen;
                }
                if window.is_some() || !l.iter().any(said) || l.len() == 1 { break }
            }
            let w = ends.ok_or("There is nothing to draw")?;
            charts::number_line(rows, w, sure, &names, &ch, endless)?
        }
        "ListPlot3D" | "ListContourPlot" | "ListDensityPlot" => {
            only(1, &format!("{h}[{{{{1, 2, 1}}, {{2, 5, 2}}}}] with rows of heights, or {h}[{{{{x, y, z}}, ...}}]"))?;
            let v = values(f)?;
            let rows = v.args_of("List").and_then(|l| l.iter().map(|r| r.args_of("List")?.iter().map(num).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>()).filter(|r| !r.is_empty()).ok_or("Give rows of heights, {{1, 2, 1}, {2, 5, 2}}, or points {{x, y, z}, ...}")?;
            // Three rows of three may be either; they are heights, as a table is
            let loose = rows.len() != 3 && rows.iter().all(|r| r.len() == 3) && !(rows.len() < 6 && rows.iter().map(|r| r[0]).collect::<Vec<_>>().windows(2).all(|w| w[0] == w[1]));
            let t = if loose { o.notes.push("Three numbers each are points {x, y, z}.".into()); if o.box_over.is_some() { return Err("DataRange is for rows of heights. These are points with places of their own".into()) } Terrain::scattered(rows.into_iter().map(|r| [r[0], r[1], r[2]]).collect())? } else { Terrain::table(&rows, o.box_over)? };
            if h == "ListPlot3D" { mesh::terrain(&t, &w3)? } else {
                let (mut s, l) = t.flat(if h == "ListContourPlot" { Some(o.levels.take().unwrap_or(Levels::Auto)) } else { None }, vec![], &ch)?;
                if let View::Flat(f) = &mut s.view {
                    // One item for each height, as for a function
                    f.items.truncate(1);
                    let ink = Style { paint: Paint::Ink, width: 1.0, dash: Dash::Solid, alpha: 0.55 };
                    f.items.extend(l.into_iter().map(|(_, paths)| Item::Lines { style: ink, paths }));
                    heights(h, f, &o)?;
                    levels = lined(f, &mut o);
                    if !t.table { f.items.push(Item::Dots { style: Style { paint: Paint::Ink, ..ink }, pts: t.pts.iter().map(|p| [p[0], p[1]]).collect(), open: false, size: 2.0, labels: vec![], rows: vec![] }) }
                }
                s
            }
        }
        "Spectrogram" => {
            only(1, "Spectrogram[{0.1, 0.5, 0.2, ...}]")?;
            let v = number_sets(f)?;
            if v.len() != 1 { return Err("Spectrogram takes one list of numbers".into()) }
            charts::spectrogram(&v[0], o.rate, std::mem::take(&mut o.tint))?
        }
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
    if let View::Flat(f) = &mut s.view { ranged(h, f, &o)? }
    if h.starts_with("Log") && o.log.0.or(o.log.1) == Some(false) { o.notes.push(format!("{h} is logarithmic by its name, so ScalingFunctions -> None changes nothing. Plot has equal steps.")) }
    if h.contains("3D") && o.given.iter().any(|g| g == "ImageSize") { o.notes.push("A picture in space takes the room that the page gives it, so ImageSize changes nothing.".into()) }
    if h.starts_with("List") && h.contains("3D") && o.n > 0 { o.notes.push("The data say how fine this picture is, so PlotPoints changes nothing.".into()) }
    s.title = std::mem::take(&mut o.title);
    s.notes.append(&mut o.notes);
    let legend = match &s.view { View::Flat(f) => f.legend.len().max(usize::from(f.items.iter().flat_map(series).next().is_some())), View::Solid(f) => f.legend.len() };
    if legend == 0 && !o.names.is_empty() { s.notes.push("There are no several curves or parts here that a legend could name.".into()) }
    if crate::options::coloured(h) && !o.names.is_empty() { s.notes.push("The legend of this picture is a scale of colours, which has numbers and no names.".into()) }
    if h != "PieChart" && h != "RingChart" && legend > 0 && !o.names.is_empty() && o.names.len() != legend { s.notes.push(format!("PlotLegends has {} name{} for {legend} curve{} or sets.", o.names.len(), if o.names.len() == 1 { "" } else { "s" }, if legend == 1 { "" } else { "s" })) }
    if o.paint.is_some() && o.styles.iter().any(|m| m.paint.is_some()) && h.contains("3D") { s.notes.push("ColorFunction decides the colours, so the colour in PlotStyle changes nothing.".into()) }
    if let View::Solid(f) = &mut s.view { if let Some(c) = &o.region { paint::cut3(f, c, ext)? } solid(f, &o)?; paint::surfaces(f, &o)? }
    dressed(h, &mut s, &mut o)?;
    if let View::Flat(f) = &mut s.view {
        paint::curves(f, &o)?;
        // Names go where there is room when everything else has its place
        if o.curve_names.len() == 1 && o.curve_names[0] == "\u{1}" { o.curve_names = if f.legend.is_empty() { items(&body[0]).iter().map(pretty).collect() } else { f.legend.iter().map(|l| l.1.clone()).collect() } }
        let count = f.items.iter().flat_map(series).max().map_or(0, |k| k + 1);
        if o.curve_names.len() > count { return Err(format!("There are {} names in PlotLabels for {count} curve{} or sets", o.curve_names.len(), if count == 1 { "" } else { "s" })) }
        tags.extend(std::mem::take(&mut o.curve_names).into_iter().enumerate().filter(|n| !n.1.is_empty()).map(|(k, n)| (k, n, false, None)));
        tags.extend(said.sets.iter().map(|(k, n, far, side)| (*k, n.clone(), *far, *side)));
        // Curves with their names beside them need no legend, unless somebody wants one
        if o.legend.is_none() && !f.legend.is_empty() && f.legend.iter().all(|l| tags.iter().any(|t| t.0 == l.0)) { f.legend.clear() }
        let mut all: Vec<Tag> = tags.into_iter().map(|(k, n, far, side)| Tag { far, side, must: true, ..Tag::new(n, along(f, k)) }).collect();
        all.extend(said.names.iter().filter_map(|(s, i, n, far, side)| { let p = *held.get(*s)?.get(*i)?;
            // The name of a large dot stands beside it, or in the middle if it fits
            let r = if h == "BubbleChart" { f.items.iter().find_map(|i| if let Item::Dots { pts, size, .. } = i { (pts.len() == 1 && pts[0] == p).then_some(*size) } else { None }) } else { None };
            Some(Tag { far: *far, side: *side, must: said.names.len() == 1, radius: r.unwrap_or(0.0), ..Tag::new(n.clone(), vec![p]) }) }));
        let points = said.names.len();
        for (l, p) in &levels { let n = p.len(); all.push(Tag::new(ticks::number(*l, 5), [0.5, 0.3, 0.7, 0.15, 0.85, 0.4, 0.6].iter().map(|t| p[((n - 1) as f64 * t) as usize]).collect())) }
        if !all.is_empty() {
            let lost = place(f, all);
            if !lost.is_empty() { s.notes.push(if points > 0 { format!("{} of the names found no room beside the points. They appear when you point at them.", lost.len()) } else { format!("{} of the contour lines are too short or too close for a number.", lost.len()) }) }
        }
    }
    if rounded { s.status = Status { grade: Grade::Estimate, reason: "The data was worked out in machine numbers, which have about 15 digits".into() } }
    Ok(s)
}
/// Names and styles that stand around single curves: `{Callout[x^2, "parabola"], Style[x, Red]}`.
#[allow(clippy::type_complexity)]
fn spoken(f: &Expr, tags: &mut Vec<(usize, String, bool, Option<[i8; 2]>)>, styles: &mut Vec<Mark>, each: &mut bool) -> Result<Option<Expr>, String> {
    let is = |e: &Expr| matches!(e.head_name(), Some("Labeled" | "Callout" | "Style"));
    // {x, y} of a parametric curve is one curve, and what stands around its parts has no meaning
    if !e_list(f).iter().any(is) { return Ok(None) }
    let mut looks: Vec<(usize, Mark)> = vec![];
    let mut one = |k: usize, e: &Expr| -> Result<Expr, String> {
        let mut e = e.clone();
        loop {
            if let Some((x, n, far, side)) = sets::named(&e)? { tags.push((k, n, far, side)); e = x; continue }
            if let Some([x, st @ ..]) = e.args_of("Style") { for m in st { looks.push((k, mark(m)?.ok_or_else(|| format!("{m} is no style of a picture"))?)) } e = x.clone(); continue }
            return Ok(e);
        }
    };
    let out = if f.is_list() { Expr::list(f.args().iter().enumerate().map(|(k, e)| one(k, e)).collect::<Result<_, _>>()?) } else { one(0, f)? };
    for (k, m) in looks { *each = true; while styles.len() <= k { styles.push(Mark::default()) } styles[k] = styles[k].over(m) }
    Ok(Some(out))
}
/// The colours and the lines of a contour picture in the styles that were chosen. Returns a line for each height that is to have
/// its number, the longest one.
fn lined(f: &mut Scene2, o: &mut Opts) -> Vec<(f64, Vec<P2>)> {
    let at: Vec<f64> = f.items.iter().find_map(|i| if let Item::Raster { levels, .. } = i { Some(levels.clone()) } else { None }).unwrap_or_default();
    if o.shading == Some(false) { f.items.retain(|i| !matches!(i, Item::Raster { .. })) }
    let styles = std::mem::take(&mut o.styles);
    let mut tint = std::mem::take(&mut o.tint);
    let mut k = 0;
    let mut out = vec![];
    let (w, h) = (f.x.hi - f.x.lo, f.y.hi - f.y.lo);
    for i in &mut f.items {
        match i {
            Item::Raster { tint: t, diverging, .. } => { *diverging &= tint.is_empty(); *t = std::mem::take(&mut tint) }
            Item::Lines { style, paths } => {
                if !styles.is_empty() { styles[k % styles.len()].put(style) }
                let long = |p: &Vec<P2>| p.windows(2).map(|q| ((q[1][0] - q[0][0]) / w).hypot((q[1][1] - q[0][1]) / h)).sum::<f64>();
                if let (true, Some(l), Some(p)) = (o.tell_levels, at.get(k), paths.iter().max_by(|a, b| long(a).total_cmp(&long(b)))) { out.push((*l, p.clone())) }
                k += 1;
            }
            _ => {}
        }
    }
    out
}
/// PlotRange in pictures of two variables: a part of the plane, and the heights that get a colour.
fn ranged(h: &str, f: &mut Scene2, o: &Opts) -> Result<(), String> {
    let two = matches!(h, "ContourPlot" | "DensityPlot" | "RegionPlot" | "StreamPlot" | "VectorPlot");
    if two || crate::options::coloured(h) {
        if let Some(r) = o.x { (f.x.lo, f.x.hi) = r }
        // The rows of a table are counted from above
        if let Some(r) = o.y { (f.y.lo, f.y.hi) = r }
    }
    heights(h, f, o)
}
/// Only these heights have a colour and a line.
fn heights(h: &str, f: &mut Scene2, o: &Opts) -> Result<(), String> {
    let Some((a, b)) = o.z else { return Ok(()) };
    let mut keep = None;
    for i in &mut f.items {
        if let Item::Raster { v, lo, hi, levels, diverging, .. } = i {
            for x in v.iter_mut() { if f64::from(*x) < a || f64::from(*x) > b { *x = f32::NAN } }
            if h != "ArrayPlot" && h != "MatrixPlot" && v.iter().all(|x| !x.is_finite()) { return Err(format!("No height lies between {a} and {b}")) }
            (*lo, *hi) = (a, b);
            *diverging &= a < 0.0 && b > 0.0;
            if !levels.is_empty() { keep = Some(levels.iter().map(|l| *l >= a && *l <= b).collect::<Vec<_>>()); levels.retain(|l| *l >= a && *l <= b) }
        }
    }
    // There is one item for each height
    if let Some(k) = keep { let mut n = k.into_iter(); f.items.retain(|i| !matches!(i, Item::Lines { .. }) || n.next().unwrap_or(true)) }
    Ok(())
}
/// Lines that show how far a value may be off, with a short bar at each end.
fn whiskers(said: &Sets, held: &[Vec<P2>], cx: f64, cy: f64, log: (bool, bool)) -> Vec<Item> {
    let mut by: Vec<Vec<Vec<P2>>> = vec![vec![]; held.len()];
    for (s, i, e) in &said.off {
        let Some(p) = held.get(*s).and_then(|v| v.get(*i)) else { continue };
        let v = &mut by[*s];
        if e[2] + e[3] > 0.0 { let (a, b) = (p[1] - e[2], p[1] + e[3]); v.push(vec![[p[0], a], [p[0], b]]); if !log.0 { for y in [a, b] { v.push(vec![[p[0] - cx, y], [p[0] + cx, y]]) } } }
        if e[0] + e[1] > 0.0 { let (a, b) = (p[0] - e[0], p[0] + e[1]); v.push(vec![[a, p[1]], [b, p[1]]]); if !log.1 { for x in [a, b] { v.push(vec![[x, p[1] - cy], [x, p[1] + cy]]) } } }
    }
    by.into_iter().enumerate().filter(|b| !b.1.is_empty()).map(|(k, paths)| Item::Lines { style: Style { width: 1.5, ..Style::series(k) }, paths }).collect()
}
/// What appears when somebody points at a value with a name or an uncertainty.
fn labels_of_dots(f: &mut Scene2, said: &Sets, held: &[Vec<P2>]) {
    for i in &mut f.items {
        let Item::Dots { style: Style { paint: Paint::Series(k), .. }, pts, labels, .. } = i else { continue };
        let k = *k;
        if held.get(k).is_none_or(|h| h.len() != pts.len()) || said.names.iter().all(|n| n.0 != k) && said.off.iter().all(|n| n.0 != k) { continue }
        *labels = (0..pts.len()).map(|j| {
            let name = said.names.iter().find(|n| n.0 == k && n.1 == j).map(|n| n.2.clone());
            let off = said.off.iter().find(|n| n.0 == k && n.1 == j).map(|n| { let (v, e) = (ticks::number(pts[j][1], 6), n.2); if e[2] == e[3] { format!("{v} \u{b1} {}", ticks::number(e[2], 4)) } else { format!("{v} (+{}, \u{2212}{})", ticks::number(e[3], 4), ticks::number(e[2], 4)) } });
            [name, off].into_iter().flatten().collect::<Vec<_>>().join(": ")
        }).collect();
    }
}
/// Several lists of numbers and their names, if they have some.
fn named_sets(f: &Expr) -> Result<(Vec<Vec<f64>>, Vec<String>), String> {
    let (v, n) = labelled(f)?;
    Ok((number_sets(&v)?, n))
}
/// The numbers inside of wrappers such as `Labeled` and `Around`, worked out one by one.
fn leaves(e: &Expr, aid: &Aid) -> Result<Expr, String> {
    if let Some(t) = e.as_assoc() { return Ok(Expr::association(t.iter().map(|(k, v)| Ok((k.clone(), leaves(v, aid)?))).collect::<Result<Vec<_>, String>>()?)) }
    match (e.head_name(), e.args()) {
        (Some(h @ ("List" | "Association")), a) => Ok(Expr::call(h, a.iter().map(|x| leaves(x, aid)).collect::<Result<_, _>>()?)),
        (Some("Rule"), [k, v]) => if v.as_str().is_some() { Ok(Expr::call("Rule", vec![leaves(k, aid)?, v.clone()])) } else { Ok(Expr::call("Rule", vec![k.clone(), leaves(v, aid)?])) },
        (Some(h @ ("Labeled" | "Callout" | "Style" | "Legended" | "Tooltip")), [x, more @ ..]) => Ok(Expr::call(h, [&[leaves(x, aid)?], more].concat())),
        (Some("Around" | "PlusMinus" | "Interval" | "Missing"), _) => Ok(e.clone()),
        _ if e.as_str().is_some() => Ok(e.clone()),
        _ => exact(e, aid),
    }
}
/// The bars of a chart: values in groups, the names of both, how far a value may be off, and colours of single bars.
#[derive(Default)]
struct Bars {
    v: Vec<Vec<f64>>,
    groups: Vec<String>,
    bars: Vec<String>,
    /// Group, bar, and the two ends.
    off: Vec<(usize, usize, f64, f64)>,
    looks: Vec<(usize, usize, Mark)>,
}
impl Bars {
    fn read(e: &Expr) -> Result<Bars, String> {
        let mut o = Bars::default();
        // The entries of a list or an association with the names that stand at them
        fn entries(e: &Expr) -> Option<Vec<(Expr, String)>> {
            if let Some(t) = e.as_assoc() { return Some(t.iter().map(|(k, v)| (v.clone(), word(k))).collect()) }
            Some(e.args_of("List").or(e.args_of("Association"))?.iter().map(|x| match x.args_of("Rule") { Some([k, v]) => if v.as_str().is_some() { (k.clone(), word(v)) } else { (v.clone(), word(k)) }, _ => (x.clone(), String::new()) }).collect())
        }
        fn open(mut e: Expr, name: &mut String) -> Result<(Expr, Vec<Mark>), String> {
            let mut m = vec![];
            loop {
                if let Some((x, n, ..)) = sets::named(&e)? { *name = n; e = x; continue }
                if let Some([x, st @ ..]) = e.args_of("Style") { for s in st { m.push(mark(s)?.ok_or_else(|| format!("{s} is no style of a picture"))?) } e = x.clone(); continue }
                return Ok((e, m));
            }
        }
        let e = &if matches!(e.head_name(), Some("Table" | "Range")) { values(e)? } else { e.clone() };
        for (g, (x, mut name)) in entries(e).ok_or("Give the bar heights as a list, such as {3, 5, 2}")?.into_iter().enumerate() {
            let (x, own) = open(x, &mut name)?;
            let list = if x.head_name() == Some("Table") { Some(e_list(&values(&x)?).iter().map(|v| (v.clone(), String::new())).collect()) } else { entries(&x) };
            let inner = list.unwrap_or_else(|| vec![(x.clone(), String::new())]);
            let mut row = vec![];
            for (k, (y, mut n)) in inner.into_iter().enumerate() {
                let (y, mut m) = open(y, &mut n)?;
                m.splice(0..0, own.iter().copied());
                o.looks.extend(m.into_iter().map(|m| (g, k, m)));
                let v = match sets::around(&y)? { Some((v, a, b)) => { o.off.push((g, k, v - a, v + b)); v } None => num(&values(&y)?).ok_or("Every bar needs a number")? };
                if !n.is_empty() { while o.bars.len() <= k { o.bars.push(String::new()) } o.bars[k] = n }
                row.push(v);
            }
            if !name.is_empty() || !o.groups.is_empty() { while o.groups.len() < g { o.groups.push(String::new()) } o.groups.push(name) }
            o.v.push(row);
        }
        Ok(o)
    }
    /// Whiskers and colours on the finished bars.
    fn finish(&self, s: &mut Scene, c: &Chart) -> Result<(), String> {
        let View::Flat(f) = &mut s.view else { return Ok(()) };
        let Some(Item::Bars { bars, horizontal, .. }) = f.items.first() else { return Ok(()) };
        let (n, sizes): (usize, Vec<usize>) = (self.v.len(), self.v.iter().map(Vec::len).collect());
        let at = |g: usize, k: usize| bars[sizes[..g].iter().sum::<usize>() + k].0;
        let _ = n;
        let mut more = vec![];
        let turn = |p: P2| if *horizontal { [p[1], p[0]] } else { p };
        for (g, k, m) in &self.looks {
            let Some(p) = m.paint else { return Err("The style of a bar is a colour".into()) };
            let b = at(*g, *k);
            more.push(Item::Area { style: Style { paint: p, width: 1.0, dash: Dash::Solid, alpha: m.alpha.unwrap_or(1.0) }, loops: vec![[[b[0], b[2]], [b[1], b[2]], [b[1], b[3]], [b[0], b[3]]].map(turn).to_vec()] });
        }
        if !self.off.is_empty() && c.stack != Stack::Beside { return Err("Values with an uncertainty are drawn side by side only, because a stack would hide what belongs to which".into()) }
        let mut l = vec![];
        for (g, k, lo, hi) in &self.off {
            let b = at(*g, *k);
            let (x, w) = (0.5 * (b[0] + b[1]), 0.12 * (b[1] - b[0]));
            for p in [vec![[x, *lo], [x, *hi]], vec![[x - w, *lo], [x + w, *lo]], vec![[x - w, *hi], [x + w, *hi]]] { l.push(p.into_iter().map(turn).collect()) }
        }
        if !l.is_empty() { more.push(Item::Lines { style: Style { paint: Paint::Ink, width: 1.5, dash: Dash::Solid, alpha: 1.0 }, paths: l }) }
        f.items.append(&mut more);
        Ok(())
    }
}
/// The words of a list or a text, and how much each weighs.
fn weighed(f: &Expr) -> Result<Vec<(String, f64)>, String> {
    let mut v: Vec<(String, f64)> = vec![];
    let mut put = |n: String, w: f64| match v.iter_mut().find(|x| x.0 == n) { Some(x) => x.1 += w, None => v.push((n, w)) };
    if let Some(t) = f.as_str() {
        // Words that hold a text together say nothing about it
        const SMALL: &str = " a an and are as at be been but by can could did do does for from had has have he her him his how i if in into is it its me my no nor not of on or our out she so than that the their them then there these they this those to too up us was we were what when which while who why will with would you your ";
        for w in t.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-' && c != '\u{2019}').map(|w| w.trim_matches(['\'', '-', '\u{2019}'])).filter(|w| !w.is_empty()) { let l = w.to_lowercase(); if !SMALL.contains(&format!(" {l} ")) { put(l, 1.0) } }
        if v.is_empty() { return Err("There is no word in this text that says something about it".into()) }
        return Ok(v);
    }
    let how = "WordCloud takes a list of words, a text, or words with their weights: {\"rain\" -> 3, \"sun\" -> 1}";
    if let Some(t) = f.as_assoc() { for (k, x) in t.iter() { put(word(k), constant(x)?) } return Ok(v) }
    if let Some([n, w]) = f.args_of("Rule") { if let (Some(n), Some(w)) = (n.args_of("List"), w.args_of("List")) { if n.len() == w.len() { for (n, w) in n.iter().zip(w) { put(word(n), constant(w)?) } return Ok(v) } } }
    for e in f.args_of("List").or(f.args_of("Association")).ok_or(how)? {
        match (e.args_of("Rule"), e.args_of("List")) { (Some([k, x]), _) | (_, Some([k, x])) => put(word(k), constant(x)?), (None, None) => put(word(e), 1.0), _ => return Err(how.into()) }
    }
    if v.is_empty() { return Err("There is no word to draw".into()) }
    Ok(v)
}
/// The events of a timeline, however days and names stand together.
fn events(f: &Expr, aid: &Aid) -> Result<Vec<charts::Event>, String> {
    let how = |e: &Expr| format!("{e} is no event with a day. Write DateObject[{{1969, 7, 20}}] -> \"moon\", or \"moon\" -> \"1969-07-20\"");
    let day = |e: &Expr| -> Option<(f64, f64)> {
        if let Some(d) = date(e, true) { return Some((d, d)) }
        // A year alone, and a stretch from one day to another
        if let Some(y) = e.as_i64().filter(|y| (-9999..=9999).contains(y)) { let d = ticks::day(y, 1, 1) as f64; return Some((d, d)) }
        if let Some([r]) = e.args_of("Interval").or(e.args_of("DateInterval")) { if let Some([a, b]) = r.args_of("List") { return Some((date(a, true)?, date(b, true)?)).filter(|r| r.0 <= r.1) } }
        if let Some([a, b]) = e.args_of("List") { return Some((date(a, true)?, date(b, true)?)).filter(|r| r.0 <= r.1) }
        None
    };
    let one = |e: &Expr| -> Result<charts::Event, String> {
        let make = |d: (f64, f64), n: String| charts::Event { from: d.0, to: d.1, name: n };
        match (e.head_name(), e.args()) {
            (Some("Rule" | "Labeled" | "Tooltip" | "Callout"), [a, b]) => match (day(a), day(b)) { (Some(d), None) => Ok(make(d, word(b))), (None, Some(d)) => Ok(make(d, word(a))), (Some(d), Some(_)) if b.as_str().is_some() || a.as_i64().is_none() => Ok(make(d, word(b))), (Some(_), Some(d)) => Ok(make(d, word(a))), _ => Err(how(e)) },
            _ => day(e).map(|d| make(d, ticks::moment(d.0))).ok_or_else(|| how(e)),
        }
    };
    if let Some(t) = f.as_assoc() { return t.iter().map(|(k, v)| one(&Expr::call("Rule", vec![k.clone(), v.clone()]))).collect() }
    if let Some([a, b]) = f.args_of("Rule") { if let (Some(a), Some(b)) = (a.args_of("List"), b.args_of("List")) { if a.len() == b.len() && day(&f.args()[0]).is_none() { return a.iter().zip(b).map(|(a, b)| one(&Expr::call("Rule", vec![a.clone(), b.clone()]))).collect() } } }
    let l = f.args_of("List").or(f.args_of("Association"));
    match l { Some(l) if day(f).is_none() || l.iter().all(|x| day(x).is_some() && !x.as_i64().is_some_and(|n| n < 32)) => l.iter().map(|e| one(e).or_else(|m| aid.help.as_ref().and_then(|h| h.value(e).ok()).filter(|v| v != e).map_or(Err(m), |v| one(&v)))).collect(), _ => Ok(vec![one(f)?]) }
}
/// The colour of a thing in space, where light falls on it: a number of the palette or a fixed one.
fn in_space(p: Paint) -> Paint {
    match p { Paint::Tone(k) => Paint::Series(k), Paint::Ink => Paint::Rgb([40; 3]), Paint::Surface => Paint::Rgb([245; 3]), Paint::Dim => Paint::Rgb([128; 3]), p => p }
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
    // For one surface a list is one style, as it is for one curve
    let one = f.surfaces.len() + f.curves.len() + f.points.len() == 1;
    let of = |k: usize| if one { &o.styles[..] } else { &o.styles[k % n..k % n + 1] };
    for (k, s) in f.surfaces.iter_mut().enumerate() { for m in of(k) { if let Some(c) = m.paint { s.paint = Some(in_space(c)) } if let Some(a) = m.alpha { s.alpha = a } } }
    let lines = f.curves.iter_mut().map(|c| &mut c.1).enumerate().chain(f.points.iter_mut().map(|c| &mut c.1).enumerate());
    for (k, c) in lines { for m in of(k) { if let Some(p) = m.paint { *c = in_space(p) } if m.alpha.is_some() { return Err("Lines and points in space cannot be seen through yet, so PlotStyle takes only a colour for them".into()) } } }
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
    far: Far,
}
/// What the whole picture has to know: lines without an end (style, point, direction, and whether it begins at the point), and
/// styles that nobody will see.
#[derive(Clone, Default)]
struct Far(std::rc::Rc<std::cell::RefCell<Vec<(Style, P2, P2, bool)>>>, std::rc::Rc<std::cell::Cell<bool>>);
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
/// The size of letters in a style: a number, `FontSize -> 20`, or a word such as `Large`.
fn letters(e: &Expr) -> Result<Option<f64>, String> {
    let v = match e.args_of("Rule") { Some([k, v]) if k.is_sym("FontSize") => v, Some(_) => return Err(format!("{e} is no style of a text here. It takes a colour and a size")), None => e };
    if let Some(s) = v.as_sym() { return Ok(match s.name() { "Tiny" => Some(9.0), "Small" => Some(11.0), "Medium" => Some(14.0), "Large" => Some(20.0), _ => None }) }
    match constant(v).ok() { Some(k) if (4.0..=200.0).contains(&k) => Ok(Some(k)), Some(_) => Err("Letters are between 4 and 200 points large".into()), None => Ok(None) }
}
/// Left, right, bottom and top of some shapes.
fn bounds(v: &[Item]) -> Option<[f64; 4]> {
    let mut e = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    let mut see = |p: &P2| e = [e[0].min(p[0]), e[1].max(p[0]), e[2].min(p[1]), e[3].max(p[1])];
    for i in v { match i { Item::Lines { paths: l, .. } | Item::Area { loops: l, .. } => l.iter().flatten().for_each(&mut see), Item::Dots { pts: l, .. } | Item::Arrow { path: l, .. } => l.iter().for_each(&mut see), Item::Text { at, .. } => see(at), _ => {} } }
    (e[0] <= e[1]).then_some(e)
}
/// A shape after a motion of the plane.
fn moved(mut i: Item, f: &dyn Fn(P2) -> P2) -> Item {
    match &mut i { Item::Lines { paths: l, .. } | Item::Area { loops: l, .. } => l.iter_mut().flatten().for_each(|p| *p = f(*p)), Item::Dots { pts: l, .. } | Item::Arrow { path: l, .. } => l.iter_mut().for_each(|p| *p = f(*p)), Item::Text { at, .. } => *at = f(*at), _ => {} }
    i
}
/// A line without an end is drawn as far as the picture goes: `half` for one that begins at `p`.
fn endless(p: P2, d: P2, half: bool, e: &[f64; 4]) -> Option<Vec<P2>> {
    let (mut lo, mut hi) = (if half { 0.0 } else { f64::NEG_INFINITY }, f64::INFINITY);
    for k in 0..2 {
        let (a, b) = (e[2 * k], e[2 * k + 1]);
        if d[k] == 0.0 { if p[k] < a || p[k] > b { return None } } else { let (s, t) = ((a - p[k]) / d[k], (b - p[k]) / d[k]); lo = lo.max(s.min(t)); hi = hi.min(s.max(t)) }
    }
    (lo < hi).then(|| [lo, hi].map(|t| [p[0] + d[0] * t, p[1] + d[1] * t]).to_vec())
}
/// Shapes that are put over or under a picture.
pub(crate) fn shapes(e: &Expr) -> Result<Vec<Item>, String> {
    let e = if let Some([x, ..]) = e.args_of("Graphics") { x } else { e };
    let mut v = vec![];
    if e.is_sym("None") || e.is_sym("Automatic") { return Ok(v) }
    let far = Far::default();
    walk(e, &mut Pen { s: Style { paint: Paint::Ink, width: 1.5, dash: Dash::Solid, alpha: 1.0 }, size: 3.5, set: false, edge: None, hollow: false, far: far.clone() }, &mut v)?;
    if !far.0.borrow().is_empty() { return Err("A line without an end can stand in Graphics only. Over a plot use GridLines, or a Line between two points".into()) }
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
        // How far such a line is seen follows from the other shapes, so its end comes when they are all there
        (Some(h @ ("InfiniteLine" | "HalfLine")), _) => {
            let how = || need(&format!("{h}[{{{{0, 0}}, {{1, 2}}}}], or {h}[{{0, 0}}, {{1, 2}}] with a point and a direction"));
            let (p, d) = match a { [l] => match many(l, p2)?[..] { [p, q] => (p, [q[0] - p[0], q[1] - p[1]]), _ => return Err(how()) }, [p, d] => (p2(p)?, p2(d)?), _ => return Err(how()) };
            if d == [0.0; 2] { return Err("A line needs two different points, or a direction that is not {0, 0}".into()) }
            pen.far.0.borrow_mut().push((s, p, d, h == "HalfLine"));
        }
        (Some("Annulus"), _) => {
            let c = centre(a.first())?;
            let r = match a.get(1) { None => [0.5, 1.0], Some(r) => p2(r).map_err(|_| need("Annulus[{x, y}, {inner, outer}]"))? };
            if !(0.0 <= r[0] && r[0] < r[1]) { return Err("The inner radius of an annulus is not below 0, and less than the outer one".into()) }
            match a.get(2).map(p2).transpose()? {
                None => out.push(area(vec![arc(c, [r[1]; 2], 0.0, 2.0 * PI), { let mut p = arc(c, [r[0]; 2], 0.0, 2.0 * PI); p.reverse(); p }])),
                Some(t) => { let mut p = arc(c, [r[1]; 2], t[0], t[1]); p.extend(arc(c, [r[0]; 2], t[1], t[0])); out.push(area(vec![p])) }
            }
        }
        (Some("DiskSegment"), [c, r, t]) => { let t = p2(t)?; out.push(area(vec![arc(p2(c)?, radii(Some(r))?, t[0], t[1])])) }
        (Some("Parallelogram"), _) => {
            let p = centre(a.first())?;
            let v = a.get(1).map_or(Ok(vec![[1.0, 0.0], [0.0, 1.0]]), |v| many(v, p2))?;
            let [u, v] = v[..] else { return Err(need("Parallelogram[{x, y}, {{a, b}, {c, d}}]")) };
            out.push(area(vec![vec![p, [p[0] + u[0], p[1] + u[1]], [p[0] + u[0] + v[0], p[1] + u[1] + v[1]], [p[0] + v[0], p[1] + v[1]]]]));
        }
        (Some("StadiumShape"), _) => {
            let (l, r) = match a { [l, r] => (many(l, p2)?, constant(r)?), _ => return Err(need("StadiumShape[{{x1, y1}, {x2, y2}}, r]")) };
            let ([p, q], true) = (&l[..], r > 0.0) else { return Err(need("StadiumShape[{{x1, y1}, {x2, y2}}, r]")) };
            let t = (q[1] - p[1]).atan2(q[0] - p[0]);
            let mut v = arc(*q, [r; 2], t - PI / 2.0, t + PI / 2.0);
            v.extend(arc(*p, [r; 2], t + PI / 2.0, t + 1.5 * PI));
            out.push(area(vec![v]));
        }
        (Some(h @ ("Rotate" | "Translate" | "Scale")), [g, how, more @ ..]) => {
            let mut v = vec![];
            let far = std::mem::take(&mut *pen.far.0.borrow_mut());
            walk(g, &mut pen.clone(), &mut v)?;
            if std::mem::replace(&mut *pen.far.0.borrow_mut(), far).len() > 0 { return Err(format!("{h} takes shapes with an end, and an infinite line has none")) }
            let e = bounds(&v).ok_or_else(|| format!("There is nothing in {h} that could be moved"))?;
            let mid = match more { [] => [0.5 * (e[0] + e[1]), 0.5 * (e[2] + e[3])], [p] if h != "Translate" => p2(p)?, _ => return Err(need(match h { "Rotate" => "Rotate[shape, angle, {x, y}]", "Scale" => "Scale[shape, 2, {x, y}]", _ => "Translate[shape, {x, y}]" })) };
            match h {
                "Rotate" => { let (s, c) = constant(how)?.sin_cos(); out.extend(v.into_iter().map(|i| moved(i, &|p| { let d = [p[0] - mid[0], p[1] - mid[1]]; [mid[0] + c * d[0] - s * d[1], mid[1] + s * d[0] + c * d[1]] }))) }
                "Scale" => { let k = radii(Some(how))?; if k.contains(&0.0) { return Err("Scale by 0 leaves nothing of the shape".into()) } out.extend(v.into_iter().map(|i| moved(i, &|p| std::array::from_fn(|j| mid[j] + k[j] * (p[j] - mid[j]))))) }
                // Several vectors make as many copies
                _ => for d in if nested(how) { many(how, p2)? } else { vec![p2(how)?] } { out.extend(v.iter().cloned().map(|i| moved(i, &|p| [p[0] + d[0], p[1] + d[1]]))) },
            }
            return Ok(());
        }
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
            let (mut t, mut paint, mut size) = (t, if pen.set { s.paint } else { Paint::Ink }, 0.0);
            while let Some([x, st @ ..]) = t.args_of("Style") {
                for m in st {
                    if let Some(k) = letters(m)? { size = k; continue }
                    if matches!(m.as_sym().map(|s| s.name()), Some("Bold" | "Italic" | "Plain")) { pen.far.1.set(pen.far.1.get() || !m.is_sym("Plain")); continue }
                    match mark(m)?.and_then(|m| m.paint) { Some(p) => paint = p, None => return Err(format!("{m} is no style of a text here. It takes a colour and a size: Style[\"A\", 20, Red]")) }
                }
                t = x;
            }
            out.push(Item::Text { at, text: word(t), anchor, paint, look: Look { size, ..Look::default() } });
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
    let mut pen = Pen { s: Style { paint: Paint::Ink, width: 1.5, dash: Dash::Solid, alpha: 1.0 }, size: 3.5, set: false, edge: None, hollow: false, far: Far::default() };
    if let Err(why) = walk(b, &mut pen, &mut it) {
        // Shapes may be the value of a formula, such as Map[Disk, points]
        let b = q.help.as_ref().and_then(|h| h.value(b).ok()).filter(|v| v != b).ok_or(&why)?;
        it.clear();
        walk(&b, &mut pen, &mut it).map_err(|_| why)?;
    }
    let mut r = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for i in &it {
        let p: Vec<P2> = match i { Item::Lines { paths, .. } => paths.concat(), Item::Area { loops, .. } => loops.concat(), Item::Dots { pts, .. } => pts.clone(), Item::Arrow { path, .. } => path.clone(), Item::Text { at, .. } => vec![*at], _ => vec![] };
        for p in p {
            if !p.iter().all(|x| x.is_finite()) { return Err("A shape has a coordinate that isn't a finite number".into()) }
            r = [r[0].min(p[0]), r[1].max(p[0]), r[2].min(p[1]), r[3].max(p[1])];
        }
    }
    let far = pen.far.0.take();
    for (_, p, ..) in &far { r = [r[0].min(p[0]), r[1].max(p[0]), r[2].min(p[1]), r[3].max(p[1])] }
    if r[0] > r[1] { return Err("There is nothing to draw".into()) }
    let m = 0.05 * (r[1] - r[0]).max(r[3] - r[2]);
    let m = if m > 0.0 { m } else { 1.0 };
    let w = Want { w: if q.width > 0.0 { q.width } else { 640.0 }, h: if q.height > 0.0 { q.height } else { 400.0 }, ..Want::default() };
    let (mut x, mut y) = (q.x.or(o.x).unwrap_or((r[0] - m, r[1] + m)), q.y.or(o.y).unwrap_or((r[2] - m, r[3] + m)));
    if o.equal != Some(false) && o.axes.is_some_and(|a| a[0] || a[1]) { equalize(&mut x, &mut y, &w, (q.x.is_some(), q.y.is_some())) }
    if !(x.0 < x.1 && y.0 < y.1) { return Err("The plot range must go from a smaller number to a larger one".into()) }
    it.splice(0..0, far.into_iter().filter_map(|(style, p, d, half)| Some(Item::Lines { style, paths: vec![endless(p, d, half, &[x.0, x.1, y.0, y.1])?] })));
    if pen.far.1.get() { o.notes.push("Letters are drawn upright and with their usual thickness; Bold and Italic change nothing here.".into()) }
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
    let Args { body, mut o } = split("Graphics3D", a)?;
    let [b] = &body[..] else { return Err("Write it as Graphics3D[{shapes}]".into()) };
    let mut sc = Scene3 { lo: [f64::INFINITY; 3], hi: [f64::NEG_INFINITY; 3], ratio: [1.0; 3], labels: std::array::from_fn(|k| o.labels.get(k).cloned().unwrap_or_default()), surfaces: vec![], curves: vec![], points: vec![], legend: vec![], axes: o.axes.is_some_and(|a| a[0]) };
    let pen = Pen { s: Style { paint: Paint::Series(0), width: 2.0, dash: Dash::Solid, alpha: 1.0 }, size: 4.0, set: false, edge: None, hollow: false, far: Far::default() };
    let fine = if o.n > 0 { o.n.clamp(4, 200) } else if q.detail > 0 { q.detail } else { 40 };
    let mut empty = sc.clone();
    if let Err(why) = walk3(b, &mut pen.clone(), &mut sc, fine) {
        let b = q.help.as_ref().and_then(|h| h.value(b).ok()).filter(|v| v != b).ok_or(&why)?;
        walk3(&b, &mut pen.clone(), &mut empty, fine).map_err(|_| why)?;
        sc = empty;
    }
    let pts = sc.surfaces.iter().flat_map(|s| s.mesh.pos.iter()).chain(sc.curves.iter().flat_map(|c| c.0.iter().flatten())).chain(sc.points.iter().flat_map(|p| p.0.iter()));
    let (mut lo, mut hi) = (sc.lo, sc.hi);
    for p in pts { for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]) } }
    if !(0..3).all(|k| lo[k].is_finite() && hi[k].is_finite() && lo[k] <= hi[k]) { return Err("There is nothing to draw".into()) }
    let big = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max).max(1e-9);
    for k in 0..3 { let m = 0.03 * big; lo[k] -= m; hi[k] += m }
    for (k, r) in [o.x, o.y, o.z].into_iter().enumerate() {
        let Some(r) = r else { continue };
        for s in &mut sc.surfaces { mesh::clip(&mut s.mesh, k, r.1, 1.0); mesh::clip(&mut s.mesh, k, r.0, -1.0); }
        let inside = |p: &P3| p[k] >= r.0 && p[k] <= r.1;
        for c in &mut sc.curves { c.0 = c.0.iter().flat_map(|l| l.split(|p| !inside(p)).filter(|p| p.len() > 1).map(<[P3]>::to_vec).collect::<Vec<_>>()).collect() }
        for p in &mut sc.points { p.0.retain(inside) }
        (lo[k], hi[k]) = r;
    }
    let big = (0..3).map(|k| (hi[k] - lo[k]) / 1.06).fold(1e-9, f64::max);
    // normals were given in true shape; the renderer expects them in the box
    if !o.styles.is_empty() || o.mesh.is_some() || !o.names.is_empty() { return Err("Graphics3D has no curves of its own; put the colour before the shape: Graphics3D[{Red, Sphere[]}]".into()) }
    sc.ratio = std::array::from_fn(|k| (hi[k] - lo[k]) / (1.06 * big));
    let r = sc.ratio;
    for s in &mut sc.surfaces { for n in &mut s.mesh.nor { *n = mesh::unit(std::array::from_fn(|k| n[k] * r[k])) } }
    (sc.lo, sc.hi) = (lo, hi);
    if let Some(r) = o.ratio { sc.ratio = r }
    if o.given.iter().any(|g| g == "ImageSize") { o.notes.push("A picture in space takes the room that the page gives it, so ImageSize changes nothing.".into()) }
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
    let c = in_space(pen.s.paint);
    let mut add = |m: Mesh| sc.surfaces.push(Surface { mesh: m, paint: Some(c), lines: [0, 0], alpha: pen.s.alpha });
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
