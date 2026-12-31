//! What people say about data: numbers, names with numbers, points. And the pictures that are made of them.
use quod_area::{say, unit, Cx, No, Out, R};
use quod_expr::Expr;

/// The number in `900`, `40%`, `$900` or `3 kg`.
fn amount(t: &str) -> Option<Expr> {
    let t = t.trim();
    // Berlin 3.7 million
    for (w, k) in [(" thousand", 1000), (" million", 1_000_000), (" billion", 1_000_000_000)] {
        if let Some(n) = t.strip_suffix(w).and_then(unit::exact).and_then(|n| n.as_rat()) {
            return Some(Expr::rat(&n * &k.into()));
        }
    }
    if let Some(p) = t.strip_suffix('%') {
        return Some(unit::quantity(unit::exact(p.trim())?, "%"));
    }
    // 1,200 is one number and not two
    let plain = |t: &str| unit::exact(t).or_else(|| Some(unit::exact(&t.replace(',', "")).filter(|_| t.split(',').skip(1).all(|g| g.len() == 3))?));
    plain(t).or_else(|| t.starts_with(|c: char| c.is_ascii_digit() || "$€£-.".contains(c)).then(|| unit::read(t)).flatten())
}
fn name(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches([':', '=']).trim();
    if day(t) { return Some(Expr::str(t)) }
    let t = t.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(t);
    let fits = !t.is_empty() && t.chars().count() <= 40 && t.split_whitespace().count() <= 5 && t.chars().all(|c| c.is_alphanumeric() || " -_&/'.()+".contains(c)) && (t.chars().any(char::is_alphabetic) || year(t));
    // "sin 3" and "x^2" are formulas, and "of 3" is no name
    // "food minus 400" is a sum in words, and "visualize 3, 5" has no name in it
    let doing = t.to_lowercase().split(' ').any(|w| DOING.contains(&w));
    (fits && !doing && !SMALL.contains(&t.to_lowercase().as_str())).then(|| Expr::str(t))
}
const SMALL: &[&str] = &["of", "for", "the", "with", "from", "to", "in", "on", "at", "by", "sin", "cos", "tan", "log", "ln", "exp", "sqrt", "between", "and", "is", "are"];
const DOING: &[&str] = &["minus", "plus", "times", "over", "divided", "visualize", "visualise", "plot", "draw", "show", "make", "create", "compare", "graph", "chart", "display", "sketch", "want", "need", "versus", "vs"];
fn year(t: &str) -> bool {
    t.len() == 4 && (t.starts_with("19") || t.starts_with("20")) && t.chars().all(|c| c.is_ascii_digit())
}
/// `2024-03-05` or `2024-03`; whether there is such a day is said where the picture is drawn.
fn day(t: &str) -> bool {
    let p: Vec<&str> = t.split('-').collect();
    matches!(p[..], [y, _] | [y, _, _] if y.len() == 4) && p[1..].iter().all(|x| x.len() == 2) && p.iter().all(|x| x.bytes().all(|b| b.is_ascii_digit()))
}
fn rule(n: Expr, v: Expr) -> Expr {
    Expr::call("Rule", vec![n, v])
}
/// `rent 900`, `rent: 900`, `900 rent`, `2019: 5`.
fn pair(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Some((n, v)) = t.split_once([':', '=']) {
        return Some(rule(name(n)?, amount(v)?));
    }
    let places = || t.char_indices().filter(|(_, c)| *c == ' ').map(|(k, _)| (&t[..k], &t[k + 1..]));
    let after = |(n, v): (&str, &str)| Some(rule(name(n).filter(|_| !n.trim().ends_with(|c: char| c.is_ascii_digit()) || n.contains(char::is_alphabetic) || day(n.trim()))?, amount(v)?));
    places().find_map(after).or_else(|| places().find_map(|(v, n)| Some(rule(name(n)?, amount(v)?))))
}
/// `3 5 2` or `1, 4, 9`, without names and units.
pub fn read_numbers(t: &str) -> Option<Expr> {
    read(t).filter(is_numbers)
}
pub fn is_numbers(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| l.len() > 1 && l.iter().all(|x| x.is_number() && number(x)))
}
/// Numbers, or names with a number each. What stands before them, `sales: 3, 5, 2` or `heights 160 170 165`, is their title.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['.', '?']);
    let titled = |n: &str, v: &str| Some(rule(name(n.trim().trim_start_matches("the "))?, rows(v)?));
    rows(t).or_else(|| t.split_once(':').and_then(|(n, v)| titled(n, v))).or_else(|| {
        let k = t.char_indices().find(|(k, c)| c.is_ascii_digit() && t[..*k].ends_with(' '))?.0;
        titled(&t[..k], &t[k..]).filter(|e| values(&e.args()[1]).1.is_empty() && e.args()[1].len() > 2)
    })
}
fn rows(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.starts_with('{') || t.starts_with("<|") {
        return quod_expr::parse(t).ok().filter(is_data);
    }
    if t.contains(['{', '[', '^', '*']) { return None }
    let line = t.replace(", and ", ", ").replace(" and ", ", ").replace([';', '\n'], ", ");
    // A comma with a space behind it stands between two; without one it may belong to a number
    let parts: Vec<&str> = if line.contains(", ") { line.split(", ") } else { line.split(",") }.map(str::trim).filter(|p| !p.is_empty()).collect();
    let all = |f: &dyn Fn(&str) -> Option<Expr>| parts.iter().map(|p| f(p)).collect::<Option<Vec<_>>>();
    let one = |p: &str| amount(p).filter(|_| !p.contains(' ') || !p.split(' ').all(|w| unit::exact(w).is_some()));
    let v = if let [p] = parts[..] { in_turn(p) } else { all(&one).or_else(|| all(&pair)) }?;
    Some(Expr::list(v)).filter(is_data)
}
/// Without commas: `3 5 2` and `jan 3 feb 5`, or `3 apples 5 pears`.
fn in_turn(t: &str) -> Option<Vec<Expr>> {
    let w: Vec<&str> = t.split_whitespace().collect();
    let isn = |w: &str| amount(w).is_some();
    if w.iter().all(|w| isn(w)) { return w.iter().map(|w| amount(w)).collect() }
    let first = isn(w[0]);
    let mut groups: Vec<Vec<&str>> = vec![];
    for (k, x) in w.iter().enumerate() {
        // A new one begins at a number if numbers lead, and behind a number otherwise
        if k == 0 || if first { isn(x) } else { isn(w[k - 1]) } { groups.push(vec![]) }
        groups.last_mut()?.push(x);
    }
    groups.iter().map(|g| {
        let (n, v) = if first { (g.get(1..)?.join(" "), g[0]) } else { (g[..g.len() - 1].join(" "), *g.last()?) };
        Some(rule(name(&n)?, amount(v)?))
    }).collect()
}
fn number(e: &Expr) -> bool {
    e.is_number() && e.as_real().is_none_or(f64::is_finite) || unit::is(e)
}
/// Numbers, or names with numbers.
pub fn is_data(e: &Expr) -> bool {
    let v: Vec<Expr> = values(e).0;
    v.len() > 1 && v.len() <= 10_000 && v.iter().all(number)
}
fn title(e: &Expr) -> Option<&str> {
    e.args_of("Rule")?.first()?.as_str()
}
/// The numbers and their names, if they have some.
fn values(e: &Expr) -> (Vec<Expr>, Vec<Expr>) {
    let e = match e.args_of("Rule") { Some([_, v]) => v, _ => e };
    if let Some(t) = e.as_assoc() {
        return (t.iter().map(|x| x.1.clone()).collect(), t.iter().map(|x| x.0.clone()).collect());
    }
    let l = e.args_of("List").unwrap_or(&[]);
    let rules: Vec<&[Expr]> = l.iter().filter_map(|x| x.args_of("Rule").filter(|r| r.len() == 2)).collect();
    if !rules.is_empty() && rules.len() == l.len() { (rules.iter().map(|r| r[1].clone()).collect(), rules.iter().map(|r| r[0].clone()).collect()) } else { (l.to_vec(), vec![]) }
}
pub fn said(e: &Expr) -> String {
    let (v, n) = values(e);
    let one = |e: &Expr| e.args_of("Quantity").map_or(e.as_rat().and_then(|r| (!r.is_int()).then(|| r.to_f64().to_string())).unwrap_or_else(|| e.to_string()), |q| format!("{}{}{}", q[0], if q[1].as_str() == Some("%") { "" } else { " " }, q[1].as_str().unwrap_or("")));
    let all: Vec<String> = v.iter().enumerate().map(|(k, x)| match n.get(k) { Some(n) => format!("{} {}", n.as_str().map_or_else(|| n.to_string(), String::from), one(x)), None => one(x) }).collect();
    title(e).map_or(String::new(), |t| format!("{t}: ")) + &if all.len() > 12 { format!("{} and {} more", all[..12].join(", "), all.len() - 12) } else { all.join(", ") }
}
/// The numbers without their unit, which is one for all, the names, and the unit.
fn split(cx: &mut Cx, e: &Expr) -> Result<(Vec<Expr>, Vec<Expr>, String), quod_area::Stop> {
    let (v, n) = values(e);
    cx.spend(20 * v.len() as u64)?;
    let units: Vec<&str> = v.iter().map(|x| x.args_of("Quantity").and_then(|q| q[1].as_str()).unwrap_or("")).collect();
    if units.iter().all(|u| *u == units[0]) {
        return Ok((v.iter().map(|x| x.args_of("Quantity").map_or(x.clone(), |q| q[0].clone())).collect(), n, units[0].into()));
    }
    if units.contains(&"") { return cx.refuse(No::Input, "Some of these have a unit and some have none, so they cannot be compared") }
    // 500 g beside 2 kg: all in the unit of the first
    let mut out = vec![];
    for x in &v {
        let c = cx.value(&Expr::call("UnitConvert", vec![x.clone(), Expr::str(units[0])]))?;
        match c.args_of("Quantity") { Some([q, u]) if u.as_str() == Some(units[0]) => out.push(q.clone()), _ => return cx.refuse(No::Input, say!("{a} and {b} cannot stand in one picture", a = v[0], b = *x)) }
    }
    Ok((out, n, units[0].into()))
}
fn opt(k: &str, v: Expr) -> Expr {
    rule(Expr::sym(k), v)
}
/// The title and the colour, if they were given.
fn looks(a: &[Expr], key: &str) -> Vec<Expr> {
    let t = a.get(1).and_then(Expr::as_str).or(title(&a[0])).map(|t| opt("PlotLabel", Expr::str(t)));
    t.into_iter().chain(a.get(2).filter(|c| c.as_sym().is_some_and(|c| c.name() != "Automatic")).map(|c| opt(key, c.clone()))).collect()
}
fn picture(h: &str, data: Expr, o: Vec<Expr>) -> R {
    Ok(Out::Done(Expr::call(h, [data].into_iter().chain(o).collect())))
}
fn bars(cx: &mut Cx, a: &[Expr], lying: bool) -> R {
    let (v, n, u) = split(cx, &a[0])?;
    let mut o = looks(a, "ChartStyle");
    if !n.is_empty() { o.insert(0, opt("ChartLabels", Expr::list(n))) }
    if !u.is_empty() { o.push(opt("AxesLabel", Expr::list(if lying { vec![Expr::str(u), Expr::sym("None")] } else { vec![Expr::sym("None"), Expr::str(u)] }))) }
    if v.len() <= 12 { o.push(opt("LabelingFunction", Expr::sym("Above"))) }
    if lying { o.push(opt("BarOrigin", Expr::sym("Left"))) }
    picture("BarChart", Expr::list(v), o)
}
pub fn standing(cx: &mut Cx, a: &[Expr]) -> R {
    bars(cx, a, false)
}
pub fn lying(cx: &mut Cx, a: &[Expr]) -> R {
    bars(cx, a, true)
}
pub fn pie(cx: &mut Cx, a: &[Expr]) -> R {
    shares(cx, a, "PieChart")
}
pub fn ring(cx: &mut Cx, a: &[Expr]) -> R {
    shares(cx, a, "RingChart")
}
fn shares(cx: &mut Cx, a: &[Expr], h: &str) -> R {
    let (v, n, u) = split(cx, &a[0])?;
    let sign = |x: &Expr| x.as_rat().map(|r| r.to_f64()).or(x.as_real()).unwrap_or(0.0);
    if v.iter().any(|x| sign(x) < 0.0) { return cx.refuse(No::Input, "The parts of a circle cannot be negative. A bar chart shows such values: bar chart of 3, -1") }
    let all: f64 = v.iter().map(sign).sum();
    if all <= 0.0 { return cx.refuse(No::Input, "All parts are 0, so there is nothing to share out") }
    let mut o = looks(a, "ChartStyle");
    if !n.is_empty() { o.insert(0, opt("ChartLabels", Expr::list(n))) }
    if u == "%" && (all - 100.0).abs() > 1e-9 { cx.note(say!("These add up to {all} % and not to 100 %. The circle shows them as parts of that sum", all = Expr::real((all * 1e6).round() / 1e6))) }
    if !u.is_empty() && !o.iter().any(|o| o.args()[0].is_sym("PlotLabel")) { o.push(opt("PlotLabel", Expr::str(format!("in {u}")))) }
    picture(h, Expr::list(v), o)
}
/// Numbers whose names are all days.
pub fn is_dated(e: &Expr) -> bool {
    let n = values(e).1;
    is_data(e) && !n.is_empty() && n.iter().all(|n| n.as_str().is_some_and(day))
}
pub fn read_dated(t: &str) -> Option<Expr> {
    // "temperature 2024-01-01 5, ..." says what the numbers are, as "temperature: 2024-01-01 5, ..." does
    let k = t.find(|c: char| c.is_ascii_digit())?;
    let name = t[..k].trim();
    let named = || (!name.is_empty() && name.chars().all(|c| c.is_alphabetic() || c == ' ')).then(|| read(&format!("{name}: {}", &t[k..])))?;
    read(t).filter(is_dated).or_else(|| named().filter(is_dated))
}
pub fn line(cx: &mut Cx, a: &[Expr]) -> R {
    let dated = is_dated(&a[0]);
    let (v, n, u) = split(cx, &a[0])?;
    let mut o = looks(a, "PlotStyle");
    if dated {
        if !u.is_empty() { o.push(opt("AxesLabel", Expr::list(vec![Expr::sym("None"), Expr::str(u)]))) }
        return picture("DateListPlot", Expr::list(n.into_iter().zip(v).map(|(n, v)| Expr::list(vec![n, v])).collect()), o);
    }
    // The names stand below their places
    if !n.is_empty() {
        let every = n.len().div_ceil(16);
        let at = n.iter().enumerate().filter(|(k, _)| k % every == 0).map(|(k, n)| Expr::list(vec![Expr::from(k as i64 + 1), n.clone()])).collect();
        o.push(opt("Ticks", Expr::list(vec![Expr::list(at), Expr::sym("Automatic")])));
    }
    if !u.is_empty() { o.push(opt("AxesLabel", Expr::list(vec![Expr::sym("None"), Expr::str(u)]))) }
    picture("ListLinePlot", Expr::list(v), o)
}
fn bare(cx: &mut Cx, a: &[Expr], h: &str, key: &str) -> R {
    let (v, n, u) = split(cx, &a[0])?;
    if !n.is_empty() { return cx.refuse(No::Input, "This picture is about the numbers alone, and has no place for names. A bar chart shows them: bar chart of tea 3, coffee 7") }
    let mut o = looks(a, key);
    if !u.is_empty() { o.push(opt("AxesLabel", Expr::list(vec![Expr::str(u), Expr::sym("None")]))) }
    picture(h, Expr::list(v), o)
}
pub fn histogram(cx: &mut Cx, a: &[Expr]) -> R {
    bare(cx, a, "Histogram", "ChartStyle")
}
pub fn boxes(cx: &mut Cx, a: &[Expr]) -> R {
    bare(cx, a, "BoxWhiskerChart", "ChartStyle")
}
/// `(1, 2), (3, 4)`
pub fn read_points(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['.', '?']);
    if t.starts_with('{') { return quod_expr::parse(t).ok().filter(is_points) }
    let mut v = vec![];
    for p in t.split(')') {
        let p = p.trim().trim_start_matches(',').trim().trim_start_matches("and ").trim();
        if p.is_empty() { continue }
        let (x, y) = p.strip_prefix('(')?.split_once([',', ';', '|'])?;
        v.push(Expr::list(vec![unit::exact(x.trim())?, unit::exact(y.trim())?]));
    }
    Some(Expr::list(v)).filter(is_points)
}
fn short(e: &Expr) -> String {
    e.as_rat().filter(|r| !r.is_int()).map_or_else(|| e.to_string(), |r| r.to_f64().to_string())
}
/// `(1, 2), (3, 4)`
pub fn said_points(e: &Expr) -> String {
    e.args().iter().map(|p| format!("({}, {})", short(&p.args()[0]), short(&p.args()[1]))).collect::<Vec<_>>().join(", ")
}
/// `1 2; 3 4`
pub fn said_rows(e: &Expr) -> String {
    e.args().iter().map(|r| r.args().iter().map(short).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("; ")
}
pub fn is_points(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| !l.is_empty() && l.iter().all(|p| p.args_of("List").is_some_and(|p| p.len() == 2 && p.iter().all(Expr::is_number))))
}
pub fn scatter(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(a[0].size() as u64)?;
    picture("ListPlot", a[0].clone(), looks(a, "PlotStyle"))
}
pub fn through(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(a[0].size() as u64)?;
    picture("ListLinePlot", a[0].clone(), looks(a, "PlotStyle"))
}
pub fn heat(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(a[0].size() as u64)?;
    picture("MatrixPlot", a[0].clone(), looks(a, ""))
}
pub fn bubbles(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].args().iter().any(|r| r.len() != 3) { return cx.refuse(quod_area::No::Input, "Every circle needs three numbers, x, y and its size: 1 2 3; 4 5 6") }
    cx.spend(a[0].size() as u64)?;
    picture("BubbleChart", a[0].clone(), looks(a, ""))
}
pub fn dots(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(a[0].size() as u64)?;
    // A thin line down to the axis shows where a dot belongs
    let few = a[0].len() <= 60;
    picture("ListPlot", a[0].clone(), looks(a, "PlotStyle").into_iter().chain(few.then(|| opt("Filling", Expr::sym("Axis")))).collect())
}
pub fn stacked(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(a[0].size() as u64)?;
    picture("BarChart", a[0].clone(), looks(a, "").into_iter().chain([opt("ChartLayout", Expr::str("Stacked"))]).collect())
}
pub fn grouped(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(a[0].size() as u64)?;
    picture("BarChart", a[0].clone(), looks(a, ""))
}
pub fn is_matrix(e: &Expr) -> bool {
    let n = e.args_of("List").and_then(|l| l.first()?.args_of("List")).map_or(0, <[Expr]>::len);
    n > 0 && e.args().iter().all(|r| r.args_of("List").is_some_and(|r| r.len() == n && r.iter().all(Expr::is_number)))
}
pub fn read_matrix(t: &str) -> Option<Expr> {
    let t = t.trim();
    let e = if t.starts_with(['{', '[']) { quod_expr::parse(&t.replace('[', "{").replace(']', "}")).ok()? } else if t.contains(';') { Expr::list(t.split(';').map(|r| r.split([',', ' ']).filter(|c| !c.is_empty()).map(unit::exact).collect::<Option<Vec<_>>>().map(Expr::list)).collect::<Option<_>>()?) } else { return None };
    Some(e).filter(is_matrix)
}
pub const COLOURS: &[&str] = &["Red", "Blue", "Green", "Orange", "Yellow", "Purple", "Pink", "Cyan", "Black", "Gray", "Brown"];
pub fn is_colour(e: &Expr) -> bool {
    e.is_sym("Automatic") || e.as_sym().is_some_and(|s| COLOURS.contains(&s.name()))
}
pub fn read_colour(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace("grey", "gray");
    COLOURS.iter().find(|c| c.to_lowercase() == t).map(|c| Expr::sym(c))
}
pub fn radar(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, n, u) = split(cx, &a[0])?;
    if v.len() < 3 { return cx.refuse(No::Input, "A radar chart needs at least three numbers, one for each spoke. A bar chart shows two: bar chart of 3, 5") }
    if v.len() > 24 { return cx.refuse(No::Input, "A radar chart with more than 24 spokes cannot be read. A bar chart can") }
    let mut o = looks(a, "PlotStyle");
    if !n.is_empty() { o.insert(0, opt("ChartLabels", Expr::list(n))) }
    if !u.is_empty() && !o.iter().any(|o| o.args()[0].is_sym("PlotLabel")) { o.push(opt("PlotLabel", Expr::str(format!("in {u}")))) }
    picture("RadialAxisPlot", Expr::list(v), o)
}
pub fn density(cx: &mut Cx, a: &[Expr]) -> R {
    bare(cx, a, "SmoothHistogram", "PlotStyle")
}
pub fn running(cx: &mut Cx, a: &[Expr]) -> R {
    let Out::Done(e) = bare(cx, a, "Histogram", "ChartStyle")? else { return cx.refuse(No::Input, "This is no list of numbers") };
    let mut v = e.args().to_vec();
    v.splice(1..1, [Expr::sym("Automatic"), Expr::str("CumulativeCount")]);
    Ok(Out::Done(Expr::call("Histogram", v)))
}
/// A text of some words, a list of words, or words with their weights.
pub fn is_words(e: &Expr) -> bool {
    if let Some(t) = e.as_str() { return t.split_whitespace().count() > 1 }
    let (v, n) = values(e);
    !v.is_empty() && v.len() <= 10_000 && if n.is_empty() { v.iter().all(|w| w.as_str().is_some_and(|w| !w.is_empty())) } else { v.iter().all(Expr::is_number) }
}
pub fn read_words(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['.', '?']);
    if t.starts_with(['{', '<', '"']) { return quod_expr::parse(t).ok().filter(is_words) }
    if t.contains(['[', '{', '=']) { return None }
    if let Some(e) = rows(t) { return Some(e).filter(|e| !values(e).1.is_empty() && is_words(e)) }
    let l: Vec<&str> = t.split([',', ';', '\n']).map(str::trim).filter(|w| !w.is_empty()).collect();
    // Words with commas between them are a list, and sentences are a text
    if l.len() > 1 && l.iter().all(|w| w.split_whitespace().count() <= 3) { return Some(Expr::list(l.iter().map(|w| Expr::str(w.trim_start_matches("and "))).collect())) }
    Some(Expr::str(t)).filter(|_| t.split_whitespace().count() > 3)
}
pub fn said_words(e: &Expr) -> String {
    if let Some(t) = e.as_str() { return t.into() }
    let (v, n) = values(e);
    if n.is_empty() { v.iter().filter_map(Expr::as_str).collect::<Vec<_>>().join(", ") } else { said(e) }
}
pub fn cloud(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(a[0].size() as u64)?;
    picture("WordCloud", a[0].clone(), vec![])
}
/// `1969`, `2024-03-05` or `2024-03` as a date. A year alone is its first day.
fn when(t: &str) -> Option<Expr> {
    let t = t.trim();
    let n = |p: &str| p.parse::<i64>().ok();
    let v = if day(t) { t.split('-').map(n).collect::<Option<Vec<_>>>()? } else if t.len() == 4 && t.bytes().all(|b| b.is_ascii_digit()) { vec![n(t)?, 1, 1] } else { return None };
    let fits = v.get(1).is_none_or(|m| (1..=12).contains(m)) && v.get(2).is_none_or(|d| (1..=31).contains(d));
    fits.then(|| Expr::call("DateObject", vec![Expr::list(v.into_iter().map(Expr::from).collect())]))
}
pub fn is_events(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| !l.is_empty() && l.len() <= 200 && l.iter().all(|x| x.args_of("Rule").is_some_and(|r| r.len() == 2 && r[0].as_str().is_some() && r[1].args_of("DateObject").is_some())))
}
pub fn read_events(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['.', '?']);
    if t.starts_with('{') { return quod_expr::parse(t).ok().filter(is_events) }
    let one = |p: &str| -> Option<Expr> {
        let p = p.trim().trim_start_matches("and ").trim();
        // The day stands first or last, perhaps in brackets or behind a colon
        let clean = |s: &str| s.trim().trim_matches([':', '=', '(', ')', ',']).trim().trim_start_matches("in ").trim_end_matches(" in").trim().to_string();
        let (first, rest) = p.split_once([' ', ':'])?;
        let (d, n) = match when(&clean(first)) { Some(d) => (d, clean(rest)), None => { let (n, d) = p.rsplit_once([' ', ':'])?; (when(&clean(d))?, clean(n)) } };
        (!n.is_empty() && n.chars().count() <= 60 && n.chars().any(char::is_alphabetic)).then(|| rule(Expr::str(n), d))
    };
    Some(Expr::list(t.split([',', ';', '\n']).filter(|p| !p.trim().is_empty()).map(one).collect::<Option<Vec<_>>>()?)).filter(is_events)
}
pub fn said_events(e: &Expr) -> String {
    let of = |d: &Expr| d.args().first().and_then(|l| l.args_of("List")).map_or(String::new(), |l| l.iter().map(|x| format!("{:02}", x.as_i64().unwrap_or(0))).collect::<Vec<_>>().join("-"));
    e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} {}", of(&r[1]), r[0].as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ")
}
pub fn timeline(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(a[0].size() as u64)?;
    picture("TimelinePlot", a[0].clone(), looks(a, ""))
}
