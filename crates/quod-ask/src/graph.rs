//! Pictures: which one to draw, and the phrases that ask for one.
use crate::found::*;
use crate::hand::request;
use crate::page::*;
use crate::words::*;
use quod_engine::arith::{i, s};
use quod_engine::natural;
use quod_expr::Expr;
use quod_kernel::Kernel;
use quod_graphics::{draw, overview, Request, Scene, View};

pub fn of_function(k: &Kernel, f: &Expr, x: &Expr) -> Option<Scene> {
    overview(f, x, &request(k)).ok()?.into_iter().next()
}
/// A picture that quod-graphics draws, or two of our own: `Pair[f, g, x]` shows two functions in a window that suits
/// where they meet, `Curves[{equations}, x, y]` the curves of a system.
pub fn scene(k: &Kernel, e: &Expr) -> Result<Scene, String> {
    match (e.head_name(), e.args()) {
        (Some("Pair"), [f, g, x]) => {
            let both = Expr::list(vec![f.clone(), g.clone()]);
            let flat = |e: &Expr| e.variables().is_empty();
            let look = if flat(g) { f.clone() } else if flat(f) { g.clone() } else { quod_engine::arith::sub(f, g) };
            let w = of_function(k, &look, x).or_else(|| of_function(k, f, x)).ok_or("There is nothing to draw")?;
            let View::Flat(v) = &w.view else { return Err("There is nothing to draw".into()) };
            draw(&Expr::call("Plot", vec![both, Expr::list(vec![x.clone(), Expr::real(v.x.lo), Expr::real(v.x.hi)])]), &request(k))
        }
        (Some("Curves"), [eqs, x, y, w @ ..]) => {
            // As far as the solutions are from the middle, and a little more
            let far = w.first().and_then(Expr::as_i64).unwrap_or(10);
            let r = |v: &Expr| Expr::list(vec![v.clone(), i(-far), i(far)]);
            draw(&Expr::call("ContourPlot", vec![eqs.clone(), r(x), r(y)]), &request(k))
        }
        // Without a window: where something happens
        (Some("Plot"), [f, x]) if x.as_sym().is_some() => of_function(k, f, x).ok_or("There is nothing to draw".into()),
        _ => draw(e, &request(k)),
    }
}
/// A card with this graph, for the areas: they say what is to be drawn, `Plot[f, x]` or with a window, and draw nothing.
pub fn card(k: &Kernel, title: &str, e: &Expr) -> Option<Card> {
    scene(k, e).ok().map(|s| Card::new("plot", title, Body::Plot(Box::new(s))))
}
/// The card of a `Chart`, or the sentence why there is none.
pub fn chart(k: &Kernel, title: &str, e: &Expr, draft: bool) -> Result<Card, String> {
    draw(e, &Request { draft, ..request(k) }).map(|s| Card::new("plot", title, Body::Plot(Box::new(s))))
}
/// The same as SVG in an image, for a place inside a layout. An image follows the colours of the system by itself.
pub fn image(k: &Kernel, e: &Expr) -> Result<String, String> {
    let s = draw(e, &Request { width: 420.0, height: 270.0, ..request(k) })?;
    let (w, h) = s.size(420.0, 270.0);
    let svg = s.svg(&quod_graphics::Options { width: 420.0, height: 270.0, ..Default::default() });
    Ok(format!("<img src=\"data:image/svg+xml;base64,{}\" width=\"{w:.0}\" height=\"{h:.0}\" alt=\"{}\">", quod_graphics::scene::base64(svg.as_bytes()), quod_graphics::svg::xml(s.name())))
}
/// A chart or a graph as an SVG file.
pub fn svg(k: &Kernel, e: &Expr) -> Result<String, String> {
    let e = e.args_of("Hold").and_then(|a| a.first()).unwrap_or(e);
    if !e.head_name().is_some_and(|h| matches!(h, "Graphics" | "Graphics3D" | "Show" | "Histogram") || ["Chart", "Plot", "Plot3D"].iter().any(|n| h.ends_with(n))) {
        return Err("Only a drawing, a chart or a graph can become an SVG file".into());
    }
    // Plot has become lines by the time it is saved, and lines without axes say little
    let lines = |e: &Expr| matches!(e.args_of("Graphics"), Some([v]) if v.args_of("List").unwrap_or(std::slice::from_ref(v)).iter().all(|l| l.head_name() == Some("Line")));
    let e = if lines(e) { Expr::call("Graphics", vec![e.args()[0].clone(), Expr::call("Rule", vec![Expr::sym("Axes"), Expr::bool(true)])]) } else { e.clone() };
    let mut s = scene(k, &e)?;
    // Whoever cannot see the picture is not helped by the numbers of eight hundred points
    if s.source.len() > 200 {
        s.source = "Drawing".into();
    }
    // A file goes into papers and other programs, and those have a white ground
    Ok(s.svg(&quod_graphics::Options { theme: quod_graphics::Theme::Light, ..Default::default() }))
}
/// A picture of a session. What it has defined is put in, so that the picture says the same when it is drawn again.
pub fn known(e: &Expr, brain: &dyn crate::Brain) -> Result<Found, String> {
    let k = brain.kernel();
    picture(&k, &settled(&k, e), crate::adapt::in_words(e))
}
/// Pictures inside a picture stand as they were typed, and so do their variables.
pub fn settled(k: &Kernel, e: &Expr) -> Expr {
    let draws = |x: &Expr| x.any(&mut |t| quod_graphics::is_graphic(t));
    if !draws(e) {
        return e.clone();
    }
    let v = quod_bridge::beside::arguments(k, e);
    Expr::apply(e.head().clone(), e.args().iter().zip(v).map(|(t, v)| if draws(t) { settled(k, t) } else { v }).collect())
}
/// A page that is a picture.
pub fn picture(k: &Kernel, e: &Expr, read_as: String) -> Result<Found, String> {
    let sc = scene(k, e)?;
    let grade = match sc.status.grade {
        quod_graphics::Grade::Exact => Grade::EXACT,
        quod_graphics::Grade::Rigorous => Grade::CERTIFIED,
        quod_graphics::Grade::Estimate | quod_graphics::Grade::Draft => Grade::NO_CLAIM,
    };
    let features: Vec<Row> = match &sc.view {
        View::Flat(v) => v.features.iter().take(16).map(|f| Row::new(f.kind.name(), f.text.clone(), if f.grade == quod_graphics::Grade::Estimate { Grade::ESTIMATE } else if f.grade == quod_graphics::Grade::Exact { Grade::EXACT } else { Grade::CERTIFIED })).collect(),
        View::Solid(_) => vec![],
    };
    let mut p = Found::new("plots", read_as).answer("Plot", vec![], grade, sc.status.reason.clone()).code(sc.source.clone());
    p.reading.math = Some(e.clone());
    p.cards.push(Card::new("plot", "Plot", Body::Plot(Box::new(sc))));
    Ok(p.rows("features", "Points of interest", features))
}
fn span(v: &Expr, r: &Option<(Expr, Expr)>, w: i64) -> Expr {
    let (a, b) = r.clone().unwrap_or((i(-w), i(w)));
    Expr::list(vec![v.clone(), a, b])
}
/// "... from x = 0 to 5 and y = -1 to 1": the ranges by variable, and what stands before them.
fn ranges(t: &str) -> (String, Vec<(Option<String>, Expr, Expr)>) {
    for w in ["from *", "for *", "over *", "between *", "on *"] {
        for f in fits(t, &format!("* {w}")) {
            let mut out = vec![];
            let ok = parts(f[1]).iter().all(|p| {
                let r = one_range(p);
                out.extend(r.clone());
                r.is_some()
            });
            let whole = one_range(f[1]);
            if ok && !out.is_empty() {
                return (f[0].into(), out);
            }
            if let Some(r) = whole {
                return (f[0].into(), vec![r]);
            }
        }
    }
    (t.into(), vec![])
}
fn one_range(t: &str) -> Option<(Option<String>, Expr, Expr)> {
    let t = t.trim().trim_start_matches("from ").trim();
    let (var, r) = match t.split_once('=').filter(|(v, _)| v.trim().chars().count() <= 5 && v.trim().chars().all(char::is_alphabetic)) {
        Some((v, r)) => (Some(v.trim().to_string()), r.trim()),
        None => match fits(t, "* from * to *").into_iter().chain(fits(t, "* in * to *")).find(|f| f[0].chars().all(char::is_alphabetic)) {
            Some(f) => return Some((Some(f[0].into()), constant(f[1])?, constant(f[2])?)),
            None => (None, t),
        },
    };
    if let Some(r) = r.strip_prefix('[').or(r.strip_prefix('(')).and_then(|r| r.strip_suffix([']', ')'])) {
        let (a, b) = r.split_once(',')?;
        return Some((var, constant(a)?, constant(b)?));
    }
    // -2 < x < 3
    let c: Vec<&str> = r.split(['<', '≤']).map(|p| p.trim_start_matches('=').trim()).collect();
    if let [a, v, b] = c[..] {
        if v.chars().all(char::is_alphabetic) {
            return Some((Some(v.into()), constant(a)?, constant(b)?));
        }
    }
    fits(r, "* to|and *").iter().find_map(|f| Some((var.clone(), constant(f[0])?, constant(f[1])?)))
}
/// "... with a grid", "... in red", "... with title Growth": the looks that a picture is asked to have, and the question
/// without them.
fn looks(t: &str) -> (String, Vec<(&'static str, Expr)>) {
    let (mut t, mut out) = (t.trim().trim_end_matches(['?', '.']).to_string(), vec![]);
    // A title is all that follows its word
    for w in [" with the title ", " with title ", " with a title ", " titled ", " entitled "] {
        if let Some(k) = t.to_ascii_lowercase().find(w) {
            out.push(("PlotLabel", Expr::str(t[k + w.len()..].trim().trim_matches('"'))));
            t.truncate(k);
        }
    }
    for w in [" with axes labelled ", " with axes labeled ", " with labels ", " with axis labels "] {
        if let Some((k, v)) = t.to_ascii_lowercase().find(w).and_then(|k| Some((k, t[k + w.len()..].split_once(" and ").or_else(|| t[k + w.len()..].split_once(", "))?))) {
            out.push(("AxesLabel", Expr::list(vec![Expr::str(v.0.trim()), Expr::str(v.1.trim())])));
            t.truncate(k);
        }
    }
    let on = || s("Automatic");
    let mut words: Vec<(String, &'static str, Expr)> = vec![];
    for (names, key, v) in [
        (&["with a grid", "with grid", "with grid lines", "with gridlines", "with a grid on", "with grid on"][..], "GridLines", on()),
        (&["without a grid", "without grid", "without grid lines", "without gridlines", "with no grid"], "GridLines", s("None")),
        (&["with a frame", "with frame", "in a frame", "with a border"], "Frame", s("True")),
        (&["without axes", "with no axes", "without the axes"], "Axes", s("False")),
        (&["with a legend", "with legend", "with the legend"], "PlotLegends", Expr::str("Expressions")),
        (&["shaded to the axis", "with the area shaded", "with area shaded", "with shading", "with filling"], "Filling", s("Axis")),
    ] {
        words.extend(names.iter().map(|n| (n.to_string(), key, v.clone())));
    }
    words.sort_by_key(|w| std::cmp::Reverse(w.0.len()));
    'more: loop {
        let low = t.to_ascii_lowercase();
        for (w, key, v) in &words {
            // At the end, or before the window: "plot sin x with a grid from 0 to 5"
            let Some(k) = low.find(&format!(" {w}")) else { continue };
            let rest = &low[k + 1 + w.len()..];
            if rest.is_empty() || [" from ", " for ", " between ", " and with ", " with ", " and in ", " in ", ","].iter().any(|n| rest.starts_with(n)) {
                let rest = t[k + 1 + w.len()..].trim_start_matches(" and").trim_start_matches(',').to_string();
                t.truncate(k);
                t += &rest;
                out.push((key, v.clone()));
                continue 'more;
            }
        }
        let Some((from, to, v)) = pens(&low) else { return (t, out) };
        t = format!("{}{}", t[..from].trim_end_matches([' ', ',']), &t[to..]);
        out.extend(v.into_iter().map(|v| ("PlotStyle", v)));
    }
}
/// "red dashed", "in red", "with a thick red line": where it stands in the question, and the styles.
fn pens(low: &str) -> Option<(usize, usize, Vec<Expr>)> {
    const PENS: &[&str] = &["Red", "Blue", "Green", "Orange", "Yellow", "Purple", "Pink", "Cyan", "Black", "Gray", "Brown", "Dashed", "Dotted", "Thick", "Thin"];
    let pen = |w: &str| PENS.iter().find(|p| p.eq_ignore_ascii_case(if w == "grey" { "gray" } else { w })).map(|p| s(p));
    let at: Vec<(usize, &str)> = low.split(' ').scan(0, |k, w| { let from = *k; *k += w.len() + 1; Some((from, w)) }).collect();
    let bare = |k: usize| at.get(k).map_or("", |w| w.1.trim_end_matches(','));
    // The verb and what is drawn stand in front of it
    let mut k = (2..at.len()).find(|k| pen(bare(*k)).is_some())?;
    let mut end = k;
    let mut v = vec![];
    while let Some(p) = pen(bare(end)) {
        v.push(p);
        end += if bare(end + 1) == "and" && pen(bare(end + 2)).is_some() { 2 } else { 1 };
    }
    if ["line", "lines", "curve"].contains(&bare(end)) { end += 1 }
    if ["a", "the"].contains(&bare(k - 1)) { k -= 1 }
    if ["in", "with", "as", "and"].contains(&bare(k - 1)) { k -= 1 }
    // At the end, or before the window: "plot sin x red from 0 to 5"
    let next = bare(end);
    if k < 2 || !(next.is_empty() || ["from", "for", "between", "with", "without", "in", "and", "over", "on"].contains(&next)) { return None }
    let to = at.get(end).map_or(low.len(), |w| w.0 - 1);
    Some((at[k].0, to, v))
}
/// The picture again, with these looks. A look that this kind of picture does not have is refused with a sentence.
fn dressed(k: &Kernel, f: Found, looks: &[(&'static str, Expr)]) -> Result<Found, String> {
    let e = f.code.as_deref().and_then(|c| quod_expr::parse(c).ok()).or(f.reading.math.clone()).ok_or("There is nothing to draw")?;
    let h = e.head_name().unwrap_or("").to_string();
    let mut a = e.args().to_vec();
    let mut style = vec![];
    for (k, v) in looks {
        match *k {
            "PlotStyle" => style.push(v.clone()),
            k => a.push(Expr::call("Rule", vec![s(k), v.clone()])),
        }
    }
    let key = match &h[..] { "ContourPlot" => "ContourStyle", "BarChart" | "Histogram" => "ChartStyle", _ => "PlotStyle" };
    if !style.is_empty() {
        let v = if let [one] = &style[..] { one.clone() } else { Expr::call("Directive", style) };
        a.push(Expr::call("Rule", vec![s(key), v]));
    }
    let mut p = picture(k, &Expr::call(&h, a), f.reading.text.clone())?;
    p.subjects = f.subjects;
    p.related = f.related;
    Ok(p)
}
/// plot ..., graph ..., draw ..., in two and three dimensions.
pub fn read(t: &str, brain: &dyn crate::Brain) -> Reply {
    let (body, looks) = looks(t);
    if looks.is_empty() {
        return undressed(t, brain);
    }
    undressed(&body, brain).map(|r| r.and_then(|f| dressed(&brain.kernel(), f, &looks)))
}
fn undressed(t: &str, brain: &dyn crate::Brain) -> Reply {
    let kinds: &[(&str, &str)] = &[
        ("polar", "polar (plot|graph|curve) (of) *"),
        ("polar", "plot|graph|draw|sketch|show (the) polar (curve|plot|graph|function) (of) *"),
        ("parametric", "parametric (plot|graph|curve) (of) *"),
        ("parametric", "plot|graph|draw|sketch|show (the) parametric (curve|curves|equations|plot|graph) (of) *"),
        ("contour", "contour|level (plot|lines|curves|map) (of) *"),
        ("contour", "plot|draw|show (the) contour|level lines|curves|plot|map of *"),
        ("vector", "vector (field|plot|field-plot) (of) *"),
        ("vector", "plot|graph|draw|sketch|show (the) vector field (of) *"),
        ("stream", "streamlines|stream (plot|lines) (of) *"),
        ("slope", "slope|direction field (of|for) *"),
        ("slope", "plot|draw|sketch|show (the) slope|direction field (of|for) *"),
        ("revolution", "surface of revolution of *"),
        ("revolution", "revolve|rotate * about|around (the) x-axis"),
        ("bars", "bar chart|graph|plot (of|for) *"),
        ("histogram", "histogram (of|for) *"),
        ("list", "scatter plot|graph|diagram (of|for) *"),
        ("list", "plot|graph|draw (the) points *"),
        ("solid", "3d (plot|graph) (of) *"),
        ("solid", "plot|graph|draw|show (the) surface (of) *"),
        ("solid", "plot|graph|draw * in 3d"),
        ("any", "(please) plot|graph|draw|sketch|visualise|visualize|show (me) (the|a) (graph|plot|curve|curves|region|inequality|function|equation|line|parabola|circle|ellipse|hyperbola) (of) *"),
        ("any", "graph|plot|sketch|picture of *"),
        ("any", "* graph|plot"),
    ];
    let mut why = None;
    for (kind, p) in kinds {
        for f in fits(t, p) {
            match by_kind(kind, f[0], brain) {
                Some(Ok(f)) => return Some(Ok(f)),
                Some(Err(m)) => why = why.or(Some(m)),
                None => {}
            }
        }
    }
    why.map(Err)
}
fn by_kind(kind: &str, t: &str, brain: &dyn crate::Brain) -> Reply {
    let (body, given) = ranges(t);
    let of = |v: &str| given.iter().find(|r| r.0.as_deref().is_some_and(|n| n == v || n == "theta" && v == "t")).map(|r| (r.1.clone(), r.2.clone()));
    let free = given.iter().filter(|r| r.0.is_none()).map(|r| (r.1.clone(), r.2.clone())).next();
    let range = |v: &Expr, w: i64| span(v, &of(&v.to_string()).or(if given.len() == 1 { free.clone() } else { None }), w);
    let turn = |v: &Expr| {
        let r = of(&v.to_string()).or(free.clone()).unwrap_or((i(0), Expr::call("Times", vec![i(2), pi()])));
        Expr::list(vec![v.clone(), r.0, r.1])
    };
    let b = body.trim();
    let done = |e: Expr, words: String| Some(picture(&brain.kernel(), &e, words));
    let numbers = |t: &str| -> Option<Vec<Expr>> { parts(t.trim_matches(['{', '}', '[', ']'])).iter().map(|p| constant(p).filter(|e| quod_engine::numeric::real(e).is_some())).collect() };
    match kind {
        "bars" | "histogram" => {
            let v = numbers(b)?;
            let (h, w) = if kind == "bars" { ("BarChart", "bar chart") } else { ("Histogram", "histogram") };
            done(Expr::call(h, vec![Expr::list(v)]), format!("{w} of {b}"))
        }
        "list" => {
            let v: Vec<Expr> = crate::lines::points(b)?.into_iter().map(|p| Expr::list(p.to_vec())).collect();
            done(Expr::call("ListPlot", vec![Expr::list(v)]), format!("the points {b}"))
        }
        "polar" => {
            let f = function(b.strip_prefix("r =").or(b.strip_prefix("r=")).unwrap_or(b))?;
            let v = f.variables();
            let v = match &v[..] {
                [] => s("t"),
                [v] => v.clone(),
                _ => return None,
            };
            done(Expr::call("PolarPlot", vec![f.clone(), turn(&v)]), format!("polar curve r = {f}"))
        }
        "parametric" => {
            let b = b.trim();
            let inner = if b.starts_with('(') && natural::group(b) == Some(b.len()) { &b[1..b.len() - 1] } else { b.trim_matches(['{', '}']) };
            let v: Vec<Expr> = parts(inner).iter().map(|p| function(p.split_once('=').map_or(p.as_str(), |p| p.1))).collect::<Option<_>>()?;
            let all = Expr::list(v.clone());
            let [u] = &all.variables()[..] else { return None };
            let h = match v.len() {
                2 => "ParametricPlot",
                3 => "ParametricPlot3D",
                _ => return None,
            };
            done(Expr::call(h, vec![all.clone(), turn(u)]), format!("parametric curve {}", point(&v)))
        }
        "vector" | "stream" => {
            let b = b.trim_matches(['(', ')', '{', '}', '<', '>', '[', ']']);
            let v: Vec<Expr> = parts(b).iter().map(|p| function(p)).collect::<Option<_>>()?;
            if v.len() != 2 || v.iter().any(|f| f.variables().iter().any(|v| !v.is_sym("x") && !v.is_sym("y"))) {
                return None;
            }
            done(Expr::call(if kind == "vector" { "VectorPlot" } else { "StreamPlot" }, vec![Expr::list(v.clone()), range(&s("x"), 3), range(&s("y"), 3)]), format!("vector field {}", point(&v)))
        }
        "slope" => {
            let f = function(b.split_once('=').map_or(b, |p| p.1))?;
            if f.variables().iter().any(|v| !v.is_sym("x") && !v.is_sym("y")) {
                return None;
            }
            done(Expr::call("VectorPlot", vec![Expr::list(vec![i(1), f.clone()]), range(&s("x"), 3), range(&s("y"), 3)]), format!("direction field of y' = {f}"))
        }
        "revolution" => {
            let f = function(b)?;
            let [x] = &f.variables()[..] else { return None };
            // Around the horizontal axis: a tube of radius |f|
            let r = range(x, 2);
            let t = s("theta");
            let part = |h: &str| Expr::call("Times", vec![f.clone(), Expr::call(h, vec![t.clone()])]);
            done(Expr::call("ParametricPlot3D", vec![Expr::list(vec![x.clone(), part("Cos"), part("Sin")]), r, Expr::list(vec![t.clone(), i(0), Expr::call("Times", vec![i(2), pi()])])]), format!("{f} turned about the {x}-axis"))
        }
        _ => {
            // Several curves, an equation, an inequality, or a formula in one or two variables
            let e = math(b).or_else(|| {
                let v: Vec<Expr> = parts(b).iter().map(|p| math(p)).collect::<Option<_>>()?;
                (v.len() > 1).then(|| Expr::list(v))
            })?;
            let items = e.args_of("List").map_or(vec![e.clone()], |v| v.to_vec());
            // y = f(x) and z = f(x, y) are graphs
            let explicit = |t: &Expr| match t.args_of("Equal") {
                Some([l, r]) if (l.is_sym("y") || l.is_sym("z")) && !r.contains(l) => Some(r.clone()),
                Some([l, r]) if matches!(l.args(), [v] if v.as_sym().is_some()) && l.head_name().is_some_and(|h| h.len() == 1) => Some(r.clone()),
                _ => (!t.any(&mut |t| matches!(t.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual")))).then(|| t.clone()),
            };
            let fs: Option<Vec<Expr>> = items.iter().map(explicit).collect();
            let vars = |v: &[Expr]| Expr::list(v.to_vec()).variables();
            if let Some(fs) = fs.filter(|fs| vars(fs).len() <= 2) {
                let v = vars(&fs);
                let depth = items.iter().any(|t| t.args_of("Equal").is_some_and(|a| a[0].is_sym("z")));
                let body = if let [f] = &fs[..] { f.clone() } else { Expr::list(fs.clone()) };
                match (&v[..], kind) {
                    ([] | [_], "any") if !depth => {
                        let x = v.first().cloned().unwrap_or(s("x"));
                        let words = format!("graph of {}", fs.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(" and "));
                        let r = of(&x.to_string()).or(free.clone());
                        let e = match (&r, &fs[..]) {
                            (None, [f]) => {
                                let sc = of_function(&brain.kernel(), f, &x)?;
                                return Some(quod_expr::parse(&sc.source).map_err(|e| e.msg).and_then(|e| picture(&brain.kernel(), &e, words)).map(|p| p.about(Subject::Function(f.clone(), x))));
                            }
                            (None, [f, g]) => Expr::call("Pair", vec![f.clone(), g.clone(), x.clone()]),
                            _ => Expr::call("Plot", vec![body.clone(), span(&x, &r, 10)]),
                        };
                        done(e, words)
                    }
                    (_, "contour") if v.len() == 2 => done(Expr::call("ContourPlot", vec![body.clone(), range(&v[0], 3), range(&v[1], 3)]), format!("contour lines of {body}")),
                    _ if kind != "contour" => {
                        let (x, y) = match &v[..] {
                            [x, y] => (x.clone(), y.clone()),
                            [x] if x.is_sym("y") => (s("x"), x.clone()),
                            [x] => (x.clone(), s("y")),
                            _ => (s("x"), s("y")),
                        };
                        done(Expr::call("Plot3D", vec![body.clone(), range(&x, 3), range(&y, 3)]), format!("surface z = {body}"))
                    }
                    _ => None,
                }
            } else {
                let v = vars(&items);
                let body = if let [f] = &items[..] { f.clone() } else { Expr::list(items.clone()) };
                let equations = items.iter().all(|t| t.head_name() == Some("Equal"));
                let (x, y) = match &v[..] {
                    [x] if x.is_sym("y") => (s("x"), x.clone()),
                    [x] => (x.clone(), s("y")),
                    [x, y] => (x.clone(), y.clone()),
                    [x, y, z] if equations => {
                        return done(Expr::call("ContourPlot3D", vec![body.clone(), range(x, 3), range(y, 3), range(z, 3)]), format!("surface {body}"));
                    }
                    _ => return None,
                };
                let w = reach(&items, &x, &y);
                let h = if equations { "ContourPlot" } else { "RegionPlot" };
                let body = if equations || items.len() == 1 { body } else { Expr::call("And", items.clone()) };
                done(Expr::call(h, vec![body.clone(), range(&x, w), range(&y, w)]), format!("{} {}", if equations { "curve" } else { "region" }, items.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(" and ")))
            }
        }
    }
}
/// A window that holds a circle or an ellipse whole: a little more than where the curve meets the axes.
fn reach(items: &[Expr], x: &Expr, y: &Expr) -> i64 {
    let mut far = 0.0f64;
    for t in items {
        let [l, r] = t.args() else { continue };
        let d = quod_engine::arith::sub(l, r);
        for (a, b) in [(x, y), (y, x)] {
            for z in crate::study::zeros(&quod_engine::arith::subst(&d, b, &i(0)), a).unwrap_or_default() {
                far = far.max(quod_engine::numeric::real(&z).unwrap_or(0.0).abs());
            }
        }
    }
    if far > 0.0 && far < 1e6 { (far * 1.4).ceil() as i64 } else { 5 }
}
