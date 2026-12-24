//! Options of pictures: `PlotStyle -> Red`, `Frame -> True`. An option is used, or it is refused by its name with a sentence.
//! None is left out in silence, because a picture that looks different from what was asked says something wrong.
use crate::color::{tinted, tone, Rgb};
use crate::draw::{constant_pair as pair, items, shapes, word};
use crate::field::Levels;
use crate::prog::constant;
use crate::scene::*;
use quod_expr::{Expr, Node};

/// What a style says, and nothing about the rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Mark {
    pub paint: Option<Paint>,
    pub width: Option<f64>,
    pub dash: Option<Dash>,
    pub alpha: Option<f64>,
    /// Radius of a dot.
    pub size: Option<f64>,
}
impl Mark {
    fn over(self, o: Mark) -> Mark {
        Mark { paint: o.paint.or(self.paint), width: o.width.or(self.width), dash: o.dash.or(self.dash), alpha: o.alpha.or(self.alpha), size: o.size.or(self.size) }
    }
    pub fn put(self, s: &mut Style) {
        s.paint = self.paint.unwrap_or(s.paint);
        s.width = self.width.unwrap_or(s.width);
        s.dash = self.dash.unwrap_or(s.dash);
        s.alpha = self.alpha.unwrap_or(s.alpha);
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Stack {
    Beside,
    Above,
    /// Each stack as high as the others.
    Share,
}
#[derive(Default)]
pub(crate) struct Opts {
    pub title: String,
    pub labels: Vec<String>,
    pub names: Vec<String>,
    /// `Some(false)`: no legend.
    pub legend: Option<bool>,
    pub x: Option<(f64, f64)>,
    pub y: Option<(f64, f64)>,
    pub z: Option<(f64, f64)>,
    pub fill: Option<f64>,
    pub between: bool,
    pub fill_style: Option<Mark>,
    pub equal: Option<bool>,
    pub n: usize,
    pub joined: Option<bool>,
    pub dots: Option<bool>,
    pub dot: Option<f64>,
    pub mesh: Option<usize>,
    pub over: Option<(f64, f64)>,
    pub chart_labels: Vec<String>,
    pub log: (Option<bool>, Option<bool>),
    pub levels: Option<Levels>,
    pub axes: Option<[bool; 2]>,
    pub ticks: [Option<Vec<(f64, String)>>; 2],
    pub grid: [Option<Vec<f64>>; 2],
    pub horizontal: bool,
    pub stack: Option<Stack>,
    pub tell: bool,
    pub around_x: bool,
    pub solid: bool,
    pub styles: Vec<Mark>,
    /// The styles are one for each curve, also where there is only one.
    pub each: bool,
    pub tint: Vec<Rgb>,
    pub shading: Option<bool>,
    pub rules: Vec<(f64, Paint)>,
    pub ratio: Option<[f64; 3]>,
    pub before: Vec<Item>,
    pub after: Vec<Item>,
    pub dress: Dress,
    pub notes: Vec<String>,
}

/// Every flat picture takes these.
const FLAT: &[&str] = &["PlotLabel", "AxesLabel", "FrameLabel", "PlotRange", "AspectRatio", "ImageSize", "Axes", "AxesOrigin", "AxesStyle", "Frame", "FrameStyle", "FrameTicks", "Ticks", "GridLines", "GridLinesStyle", "Background", "LabelStyle", "BaseStyle", "Epilog", "Prolog", "PlotTheme"];
const CURVES: &[&str] = &["PlotStyle", "PlotLegends", "ScalingFunctions"];
const LISTS: &[&str] = &["Joined", "Filling", "FillingStyle", "PlotMarkers", "Mesh", "DataRange"];
const CHART: &[&str] = &["ChartStyle", "ChartLegends", "ChartLabels", "ChartLabel"];
const SOLID: &[&str] = &["PlotLabel", "AxesLabel", "PlotLegends", "PlotRange", "PlotStyle", "PlotPoints", "BoxRatios", "Axes", "Mesh", "ImageSize"];
/// These say how hard another plotter should try. Here the answer is the same whatever they say, and a note says so.
const EFFORT: &[&str] = &["PerformanceGoal", "MaxRecursion", "PlotPoints", "DisplayFunction"];
/// Options that people know and this program does not have yet.
const LATER: &[&str] = &[
    "AxesEdge", "BarSpacing", "Boxed", "BoxStyle", "BoundaryStyle", "ClippingStyle", "ColorFunctionScaling", "ColorOutput", "ColorRules", "ContourLabels", "ContourLines", "ContentSelectable", "CoordinatesToolOptions", "DateTicksFormat", "Exclusions",
    "ExclusionsStyle", "FormatType", "FrameTicksStyle", "ImageMargins", "ImagePadding", "InterpolationOrder", "IntervalMarkers", "IntervalMarkersStyle", "LabelingFunction", "LabelingSize", "Lighting", "MeshFunctions", "MeshShading", "MeshStyle", "Method", "PlotLayout", "PlotRangeClipping",
    "PlotRangePadding", "PlotRegion", "PreserveImageOptions", "RegionFunction", "RotateLabel", "SectorOrigin", "SectorSpacing", "SphericalRegion", "StreamPoints", "StreamScale", "StreamStyle", "TargetUnits", "TextureCoordinateFunction", "TicksStyle", "VectorColorFunction", "VectorPoints", "VectorScale", "VectorScaling",
    "VectorStyle", "ViewAngle", "ViewCenter", "ViewPoint", "ViewVertical", "WorkingPrecision", "ColorFunction", "Epilog", "Filling", "FillingStyle", "Joined", "Mesh", "PlotMarkers", "Contours", "ContourShading", "ContourStyle", "BarOrigin", "ChartLayout", "PlotStyle", "PlotLegends", "BoxRatios",
];
/// The options that this kind of picture uses.
pub fn known(h: &str) -> Vec<&'static str> {
    let more: &[&[&str]] = match h {
        _ if h.contains("3D") => return [SOLID, match h { "ContourPlot3D" | "Plot3D" => &[], "RevolutionPlot3D" => &["RevolutionAxis", "Capped"], _ => &[] }].concat(),
        "Plot" | "LogPlot" | "LogLogPlot" | "LogLinearPlot" => &[CURVES, &["Filling", "FillingStyle", "Joined"]],
        "ParametricPlot" | "PolarPlot" => &[&["PlotStyle", "PlotLegends"]],
        "ContourPlot" => &[&["Contours", "ContourStyle", "ContourShading", "ColorFunction", "PlotLegends"]],
        "DensityPlot" => &[&["ColorFunction", "PlotLegends"]],
        "ArrayPlot" | "MatrixPlot" => &[&["ColorFunction", "ColorRules", "PlotLegends"]],
        "RegionPlot" => &[&["PlotStyle", "PlotLegends"]],
        "ListPlot" | "ListLinePlot" | "DateListPlot" | "ListLogPlot" | "ListLogLogPlot" | "ListLogLinearPlot" => &[CURVES, LISTS],
        "DiscretePlot" => &[CURVES, &["Joined", "Filling", "FillingStyle"]],
        "BarChart" => &[CHART, &["BarOrigin", "ChartLayout", "LabelingFunction"]],
        "PieChart" | "RingChart" => &[CHART],
        "BubbleChart" => &[&["ChartStyle", "ChartLegends"]],
        "Histogram" => &[&["ChartStyle"]],
        "BoxWhiskerChart" => &[&["ChartStyle", "ChartLabels"]],
        _ => &[],
    };
    let mut v = [&[FLAT][..], more].concat().concat();
    if h == "PieChart" || h == "RingChart" {
        v.retain(|n| matches!(*n, "PlotLabel" | "ImageSize" | "Background" | "LabelStyle" | "BaseStyle" | "ChartStyle" | "ChartLegends" | "ChartLabels" | "ChartLabel"));
    }
    v
}
/// How many letters are wrong, missing or too many; two that changed places count as one.
fn slips(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i][j] = if i == 0 || j == 0 { i + j } else { (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1])) };
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] { d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1) }
        }
    }
    d[a.len()][b.len()]
}
fn refused(h: &str, key: &str) -> String {
    let own = known(h);
    if LATER.contains(&key) || FLAT.contains(&key) || CURVES.contains(&key) || LISTS.contains(&key) || CHART.contains(&key) || SOLID.contains(&key) {
        return format!("The option {key} of {h} is not supported yet. These are: {}", own.join(", "));
    }
    let near = own.iter().map(|n| (slips(&n.to_lowercase(), &key.to_lowercase()), n)).min().filter(|n| n.0 < 3).map(|n| n.1);
    format!("There is no plot option called {key}{}", near.map_or(String::new(), |n| format!(". Did you mean {n}?")))
}
fn yes(key: &str, v: &Expr) -> Result<bool, String> {
    match v.as_sym().map(|s| s.name()) { Some("True" | "Automatic" | "All" | "Full") => Ok(true), Some("False" | "None") => Ok(false), _ => Err(format!("{key} is True or False, not {v}")) }
}
fn list(e: &Expr) -> Option<&[Expr]> {
    e.args_of("List")
}
/// Some options are given for both axes at once or for each: `None`, `{None, Automatic}`.
fn both(v: &Expr) -> [Expr; 2] {
    match list(v) { Some([a, b]) => [a.clone(), b.clone()], _ => [v.clone(), v.clone()] }
}
/// The colour of a name or of `RGBColor[...]`. Named colours follow the palette where it has that hue, because its colours can
/// be told apart by people who do not see all of them.
pub(crate) fn colour(e: &Expr) -> Option<Paint> {
    if let Some(n) = e.as_sym().map(|s| s.name()) {
        let part = |r: f64, g: f64, b: f64| Paint::Rgb([r, g, b].map(|v| (v * 255.0).round() as u8));
        return Some(match n {
            "Blue" => Paint::Tone(0),
            "Orange" => Paint::Tone(1),
            "Cyan" => Paint::Tone(2),
            "Yellow" => Paint::Tone(3),
            "Pink" | "Magenta" => Paint::Tone(4),
            "Green" => Paint::Tone(5),
            "Purple" => Paint::Tone(6),
            "Red" => Paint::Tone(7),
            "Black" => Paint::Ink,
            "White" => Paint::Surface,
            "Gray" => Paint::Dim,
            "Brown" => Paint::Rgb([0x8a, 0x5a, 0x2b]),
            "LightGray" => part(0.85, 0.85, 0.85),
            "LightRed" => part(1.0, 0.85, 0.85),
            "LightGreen" => part(0.88, 1.0, 0.88),
            "LightBlue" => part(0.87, 0.94, 1.0),
            "LightYellow" => part(1.0, 1.0, 0.85),
            "LightOrange" => part(1.0, 0.9, 0.8),
            _ => return None,
        });
    }
    let v = |e: &Expr| e.args().iter().map(|a| constant(a).ok()).collect::<Option<Vec<_>>>();
    let b = |x: f64| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    let blend = |a: Rgb, c: Rgb, t: f64| Paint::Rgb(tinted(t, &[a, c]));
    match (e.head_name()?, e.args()) {
        ("RGBColor", [h]) if h.as_str().is_some() => {
            let h = h.as_str()?.strip_prefix('#').filter(|h| h.len() == 6)?;
            let n = u32::from_str_radix(h, 16).ok()?;
            Some(Paint::Rgb([(n >> 16) as u8, (n >> 8) as u8, n as u8]))
        }
        ("RGBColor", [l]) if list(l).is_some() => match v(l)?[..] { [r, g, bl] => Some(Paint::Rgb([b(r), b(g), b(bl)])), _ => None },
        ("RGBColor", _) => match v(e)?[..] { [r, g, bl] => Some(Paint::Rgb([b(r), b(g), b(bl)])), _ => None },
        ("GrayLevel", [_]) => Some(Paint::Rgb([b(v(e)?[0]); 3])),
        ("Hue", [_] | [_, _, _]) => {
            let a = v(e)?;
            let (h, s, l) = (a[0].rem_euclid(1.0) * 6.0, *a.get(1).unwrap_or(&1.0), *a.get(2).unwrap_or(&1.0));
            let f = |n: f64| { let k = (n + h) % 6.0; l - l * s * k.min(4.0 - k).clamp(0.0, 1.0) };
            Some(Paint::Rgb([b(f(5.0)), b(f(3.0)), b(f(1.0))]))
        }
        ("Darker", [c]) => Some(blend(fixed(c)?, [0; 3], 1.0 / 3.0)),
        ("Darker", [c, t]) => Some(blend(fixed(c)?, [0; 3], constant(t).ok()?)),
        ("Lighter", [c]) => Some(blend(fixed(c)?, [255; 3], 1.0 / 3.0)),
        ("Lighter", [c, t]) => Some(blend(fixed(c)?, [255; 3], constant(t).ok()?)),
        ("Blend", [c, t]) => Some(Paint::Rgb(tinted(constant(t).ok()?, &list(c)?.iter().map(fixed).collect::<Option<Vec<_>>>().filter(|v| !v.is_empty())?))),
        _ => None,
    }
}
/// A colour as numbers, for a ground or a mixture. On paper that changes with the theme it would have to be computed twice.
fn fixed(e: &Expr) -> Option<Rgb> {
    Some(match colour(e)? { Paint::Rgb(c) => c, Paint::Tone(k) => tone(k), Paint::Ink => [0; 3], Paint::Surface => [255; 3], _ => [128; 3] })
}
fn measure(e: &Expr, sizes: [f64; 4], scale: f64) -> Result<f64, String> {
    Ok(match e.as_sym().map(|s| s.name()) { Some("Tiny") => sizes[0], Some("Small") => sizes[1], Some("Medium") => sizes[2], Some("Large") => sizes[3], _ => constant(e)? * scale })
}
/// Red, Dashed, Thickness[0.01], or several of them.
pub(crate) fn mark(e: &Expr) -> Result<Option<Mark>, String> {
    if let Some(c) = colour(e) { return Ok(Some(Mark { paint: Some(c), ..Mark::default() })) }
    let m = Mark::default();
    let some = |m| Ok(Some(m));
    if let Some(n) = e.as_sym().map(|s| s.name()) {
        return some(match n {
            "Thick" => Mark { width: Some(4.0), ..m },
            "Thin" => Mark { width: Some(1.0), ..m },
            "Dashed" => Mark { dash: Some(Dash::Dashed), ..m },
            "Dotted" => Mark { dash: Some(Dash::Dotted), ..m },
            "DotDashed" => Mark { dash: Some(Dash::Both), ..m },
            _ => return Ok(None),
        });
    }
    let (h, a) = (e.head_name().unwrap_or(""), e.args());
    match (h, a) {
        ("Directive" | "List", v) => {
            let mut all = m;
            for x in v { match mark(x)? { Some(x) => all = all.over(x), None => return Err(format!("{x} is no style of a picture. A colour, Thick, Thin, Dashed, Dotted, Opacity[0.5], Thickness[0.01] or PointSize[0.02] is one")) } }
            some(all)
        }
        ("Dashing" | "AbsoluteDashing", [d]) => {
            let v = match list(d) { Some(l) => l.iter().map(|x| measure(x, [1.0, 2.0, 3.0, 4.0], 1.0)).collect::<Result<Vec<_>, _>>()?, None => vec![measure(d, [1.0, 2.0, 3.0, 4.0], 1.0)?] };
            some(Mark { dash: Some(match v[..] { [] => Dash::Solid, [a, b] if a == 0.0 && b > 0.0 => Dash::Dotted, [a] if a > 0.0 => Dash::Dashed, [a, b] if a > 0.0 && b > 0.0 => Dash::Dashed, _ => Dash::Both }), ..m })
        }
        ("AbsoluteThickness", [w]) => some(Mark { width: Some(measure(w, [0.5, 1.0, 3.0, 5.0], 1.0)?.clamp(0.1, 40.0)), ..m }),
        ("Thickness", [w]) => some(Mark { width: Some(measure(w, [0.5, 1.0, 3.0, 5.0], 500.0)?.clamp(0.1, 40.0)), ..m }),
        ("Opacity", [t]) => some(Mark { alpha: Some(constant(t)?.clamp(0.0, 1.0)), ..m }),
        ("Opacity", [t, c]) => match colour(c) { Some(p) => some(Mark { alpha: Some(constant(t)?.clamp(0.0, 1.0)), paint: Some(p), ..m }), None => Err(format!("{c} is no colour")) },
        ("AbsolutePointSize", [r]) => some(Mark { size: Some(measure(r, [2.0, 3.0, 5.0, 7.0], 0.5)?.clamp(0.5, 60.0)), ..m }),
        ("PointSize", [r]) => some(Mark { size: Some(measure(r, [2.0, 3.0, 5.0, 7.0], 300.0)?.clamp(0.5, 60.0)), ..m }),
        _ => Ok(None),
    }
}
fn style(key: &str, v: &Expr) -> Result<Mark, String> {
    mark(v)?.ok_or_else(|| format!("{key} does not know the style {v}. A colour, Thick, Thin, Dashed, Dotted, Opacity[0.5], Thickness[0.01] or PointSize[0.02] is one"))
}
/// One style for all, or one for each. `usual` stands for Automatic.
fn styles(key: &str, v: &Expr) -> Result<Vec<Mark>, String> {
    let one = |e: &Expr| if e.is_sym("Automatic") || e.is_sym("None") { Ok(Mark::default()) } else { style(key, e) };
    match list(v) { Some(l) => l.iter().map(one).collect(), None => Ok(vec![one(v)?]) }
}
fn words(key: &str, v: &Expr, w: &mut Words) -> Result<(), String> {
    let v: Vec<Expr> = match (v.head_name(), v.args()) { (Some("Directive" | "List"), a) => a.to_vec(), _ => vec![v.clone()] };
    for x in &v {
        if let Some(c) = colour(x) { w.paint = Some(c); continue }
        let (k, x) = match x.args_of("Rule") { Some([k, x]) => (k.as_sym().map_or("", |s| s.name()), x), _ => ("", x) };
        match (k, x.as_sym().map(|s| s.name())) {
            ("" | "FontWeight", Some("Bold")) => w.bold = true,
            ("", Some("Plain")) => (w.bold, w.italic) = (false, false),
            ("FontWeight", Some("Plain")) => w.bold = false,
            ("" | "FontSlant", Some("Italic")) => w.italic = true,
            ("FontSlant", Some("Plain")) => w.italic = false,
            ("FontColor", _) if colour(x).is_some() => w.paint = colour(x),
            ("FontWeight", _) if x.as_str() == Some("Bold") => w.bold = true,
            ("FontWeight", _) if x.as_str() == Some("Plain") => w.bold = false,
            ("" | "FontSize", _) if measure(x, [9.0, 10.5, 12.0, 16.0], 1.0).is_ok() => w.size = Some(measure(x, [9.0, 10.5, 12.0, 16.0], 1.0)?.clamp(6.0, 60.0)),
            _ => return Err(format!("{key} can be a colour, a size, Bold or Italic, not {x}{}", if k == "FontFamily" { ". The letters are always those of the page" } else { "" })),
        }
    }
    Ok(())
}
fn ticks(key: &str, v: &Expr) -> Result<Option<Vec<(f64, String)>>, String> {
    if v.is_sym("Automatic") || v.is_sym("True") || v.is_sym("All") { return Ok(None) }
    if v.is_sym("None") || v.is_sym("False") { return Ok(Some(vec![])) }
    let l = list(v).ok_or_else(|| format!("{key} is Automatic, None or a list of places such as {{0, 1, 2}}, not {v}"))?;
    l.iter().map(|t| match list(t) {
        Some([at, name, ..]) => Ok((constant(at)?, word(name))),
        Some(_) => Err(format!("{t} is no tick; write it as {{place, name}}")),
        None => Ok((constant(t)?, t.as_int().map(|_| crate::ticks::number(constant(t).unwrap_or(0.0), 9)).unwrap_or_else(|| word(t)))),
    }).collect::<Result<Vec<_>, _>>().map(Some)
}
/// A scale of colours from a function of 0 to 1, or from a few names whose colours follow from what they say.
fn scale(v: &Expr) -> Result<Vec<Rgb>, String> {
    let how = "ColorFunction can be GrayLevel, Hue, \"GrayTones\", or a function that gives colours, such as (Blend[{White, Red}, #] &)";
    let f = |c: &dyn Fn(f64) -> Expr| (0..=32).map(|k| fixed(&c(k as f64 / 32.0))).collect::<Option<Vec<_>>>().ok_or_else(|| format!("{how}. This one gives no colours: {v}"));
    if v.is_sym("Automatic") { return Ok(vec![]) }
    match (v.as_str(), v.as_sym().map(|s| s.name()), v.args_of("Function")) {
        (Some("GrayTones"), ..) | (_, Some("GrayLevel"), _) => f(&|t| Expr::call("GrayLevel", vec![Expr::real(t)])),
        (_, Some("Hue"), _) => f(&|t| Expr::call("Hue", vec![Expr::real(t)])),
        (_, _, Some([b])) => f(&|t| b.rebuild_with(&|x| x.args_of("Slot").filter(|n| n.is_empty() || n[0].is_int(1)).map(|_| Expr::real(t)), &mut |x| x)),
        (_, _, Some([x, b])) => { let x = list(x).and_then(|l| l.first()).unwrap_or(x).clone(); f(&|t| b.subst_raw(&x, &Expr::real(t))) }
        _ => Err(format!("{how}, not {v}")),
    }
}
/// The names of a legend, however they are wrapped up.
fn legend(key: &str, v: &Expr) -> Result<Vec<String>, String> {
    match (v.head_name(), v.args()) {
        (Some("Placed"), [n, at]) => if at.is_sym("Above") || at.is_sym("Top") || at.is_sym("Automatic") { legend(key, n) } else { Err(format!("A legend always stands above the picture, so {key} cannot place it at {at}. Write Above")) },
        (Some("LineLegend" | "PointLegend" | "SwatchLegend"), [n]) => legend(key, n),
        (Some("LineLegend" | "PointLegend" | "SwatchLegend"), _) => Err(format!("{key} takes the names only: {key} -> {{\"one\", \"two\"}}. The colours are those of the picture")),
        _ if v.is_sym("Automatic") || v.is_sym("None") || v.is_sym("True") || v.is_sym("False") || v.as_str() == Some("Expressions") => Ok(vec![]),
        _ => Ok(items(v).iter().map(word).collect()),
    }
}
/// Reads the rules after the picture itself. `h` is what is drawn.
pub(crate) fn options(h: &str, rules: &[Expr]) -> Result<Opts, String> {
    let own = known(h);
    let mut o = Opts::default();
    let mut effort = vec![];
    // Of an option that is given twice the first one counts
    let mut seen: Vec<&str> = vec![];
    let flat: Vec<Expr> = rules.iter().flat_map(|r| match list(r) { Some(l) => l.to_vec(), None => vec![r.clone()] }).collect();
    let mut axes_said = false;
    for r in &flat {
        let Some([k, v]) = r.args_of("Rule").or(r.args_of("RuleDelayed")) else { return Err(format!("{r} isn't an option; options look like PlotLabel -> \"name\"")) };
        let key = k.as_sym().map(|s| s.name()).or(k.as_str()).unwrap_or("");
        if key.is_empty() { return Err(format!("There is no plot option called {k}")) }
        if seen.contains(&key) { continue }
        seen.push(key);
        if EFFORT.contains(&key) && !own.contains(&key) { effort.push(key); continue }
        if !own.contains(&key) { return Err(refused(h, key)) }
        let auto = v.is_sym("Automatic") || v.is_sym("None") || v.is_sym("All") || v.is_sym("Full");
        let three = h.contains("3D");
        match key {
            "PlotLabel" | "ChartLabel" => if !v.is_sym("None") { o.title = word(v) },
            "AxesLabel" | "FrameLabel" => if !auto {
                let one = |l: &Expr| if l.is_sym("None") || l.is_sym("Automatic") { String::new() } else { word(l) };
                o.labels = match list(v) {
                    Some([a, b]) if list(a).is_some_and(|l| l.len() == 2) && list(b).is_some_and(|l| l.len() == 2) => {
                        let ((l, r), (d, u)) = ((&a.args()[0], &a.args()[1]), (&b.args()[0], &b.args()[1]));
                        if !(r.is_sym("None") && u.is_sym("None")) { return Err("Labels stand below and at the left, so FrameLabel has None for the other two sides: {{left, None}, {below, None}}".into()) }
                        vec![one(d), one(l)]
                    }
                    Some(l) => l.iter().map(one).collect(),
                    // One label belongs to the vertical axis, and with a frame to the one below
                    None if key == "FrameLabel" => vec![one(v), String::new()],
                    None => vec![one(v)],
                };
            },
            "PlotLegends" | "ChartLegends" => { o.names = legend(key, v)?; o.legend = Some(!(v.is_sym("None") || v.is_sym("False"))) }
            "ChartLabels" => if !auto {
                let v = if let Some([n, at]) = v.args_of("Placed") { if !(at.is_sym("Below") || at.is_sym("Axis")) { return Err(format!("The names of the parts stand at the axis, so ChartLabels cannot place them at {at}")) } n } else { v };
                o.chart_labels = items(v).iter().map(word).collect()
            },
            "PlotRange" => {
                if auto { continue }
                let day = |e: &Expr| crate::draw::date(e, h == "DateListPlot" && !e.is_list());
                let days = |e: &Expr| match list(e) { Some([a, b]) => Some((day(a)?, day(b)?)), _ => None };
                let set = |e: &Expr| -> Result<Option<(f64, f64)>, String> { if let Some(r) = days(e) { return Ok(Some(r)) } if e.is_sym("Automatic") || e.is_sym("All") || e.is_sym("Full") { Ok(None) } else { pair(e).unwrap_or_else(|| constant(e).map(|m| (-m, m))).map(Some) } };
                match pair(v) {
                    _ if days(v).is_some() => o.x = days(v),
                    Some(r) => if three { o.z = Some(r?) } else { o.y = Some(r?) },
                    None => match list(v) {
                        Some([a, b]) => { o.x = set(a)?; o.y = set(b)? }
                        Some([a, b, c]) if three => { o.x = set(a)?; o.y = set(b)?; o.z = set(c)? }
                        Some(_) => return Err("PlotRange is a pair {a, b} for the height, or {{a, b}, {c, d}} for both directions".into()),
                        _ => { let m = constant(v)?; if three { o.z = Some((-m, m)) } else { o.y = Some((-m, m)) } }
                    },
                }
                if let Some(r) = [o.x, o.y, o.z].into_iter().flatten().find(|r| !(r.0 < r.1)) { return Err(format!("PlotRange goes from a smaller number to a larger one, not from {} to {}", r.0, r.1)) }
            }
            "Filling" => match v.node() {
                Node::Sym(s) => match s.name() { "Axis" => o.fill = Some(0.0), "Bottom" => o.fill = Some(f64::NEG_INFINITY), "Top" => o.fill = Some(f64::INFINITY), "None" | "Automatic" => {} n => return Err(format!("Filling can be Axis, Bottom, Top, a height, or {{1 -> {{2}}}} for the space between two curves, not {n}")) },
                _ if list(v).is_some() => {
                    let curve = |e: &Expr| list(e).unwrap_or(std::slice::from_ref(e)).first().and_then(Expr::as_i64);
                    let two = matches!(list(v), Some([r]) if r.args_of("Rule").is_some_and(|r| matches!((r[0].as_i64(), curve(&r[1]), list(&r[1])), (Some(1), Some(2), Some(_)) | (Some(2), Some(1), Some(_)))));
                    if !two || !h.contains("Plot") || h.contains("List") || h == "DiscretePlot" { return Err("Filling can be Axis, Bottom, Top, a height, or, for functions, {1 -> {2}} for the space between the first two curves".into()) }
                    o.between = true
                }
                _ => o.fill = Some(constant(v)?),
            },
            "FillingStyle" => if !auto { o.fill_style = Some(style(key, v)?) },
            "AspectRatio" => match v.as_sym().map(|s| s.name()) {
                Some("Automatic") => o.equal = Some(true),
                Some("Full") => o.equal = Some(false),
                _ => { let a = constant(v)?; if !(0.05..=20.0).contains(&a) { return Err("AspectRatio is the height divided by the width, between 1/20 and 20".into()) } o.equal = Some(false); o.dress.aspect = Some(a) }
            },
            "BoxRatios" => match list(v) {
                Some([a, b, c]) => { let r = [constant(a)?, constant(b)?, constant(c)?]; let m = r.iter().fold(0.0, |a: f64, b| a.max(*b)); if !r.iter().all(|x| *x > 0.0) { return Err("BoxRatios are three positive numbers".into()) } o.ratio = Some(r.map(|x| x / m)) }
                _ if v.is_sym("Automatic") => o.equal = Some(true),
                _ => return Err(format!("BoxRatios are three numbers such as {{1, 1, 0.4}}, not {v}")),
            },
            "PlotPoints" => if !auto { o.n = constant(v)? as usize },
            "Joined" => o.joined = Some(yes(key, v)?),
            "PlotMarkers" => match (list(v), v.as_sym().map(|s| s.name())) {
                (_, Some("Automatic")) => o.dots = Some(true),
                (_, Some("None")) => o.dots = Some(false),
                (Some([a, s]), _) if a.is_sym("Automatic") => { o.dots = Some(true); o.dot = Some(measure(s, [2.0, 3.0, 5.0, 7.0], 0.5)?.clamp(0.5, 60.0)) }
                _ => return Err("PlotMarkers can be Automatic, None or {Automatic, 10}. Every marker is a round dot".into()),
            },
            "Mesh" if three => match v.as_sym().map(|s| s.name()) { Some("None" | "False") => o.mesh = Some(0), Some("Automatic" | "True") => {} _ => o.mesh = Some(constant(v)?.clamp(0.0, 100.0) as usize) },
            "Mesh" => match v.as_sym().map(|s| s.name()) { Some("All" | "Full" | "True") => o.dots = Some(true), Some("None" | "False") => o.dots = Some(false), Some("Automatic") => {} _ => return Err("Mesh can be All or None: a dot at every value, or none".into()) },
            "DataRange" => if !auto { o.over = Some(pair(v).ok_or("DataRange is a pair such as {0, 10}")??) },
            "Contours" => if !auto { o.levels = Some(match list(v) { Some(l) => Levels::At(l.iter().map(constant).collect::<Result<_, _>>()?), None => { let n = constant(v)?; if !(1.0..=60.0).contains(&n) { return Err("Contours takes a number from 1 to 60, or a list of levels".into()) } Levels::Count(n as usize) } }) },
            "ContourShading" => o.shading = Some(yes(key, v)?),
            "Axes" => { axes_said = true; o.axes = Some(match list(v) { Some([a, b]) if !three => [yes(key, a)?, yes(key, b)?], _ => [yes(key, v)?; 2] }) }
            "AxesOrigin" => if !auto {
                let [x, y] = list(v).ok_or("AxesOrigin is a point such as {0, 0}")? else { return Err("AxesOrigin is a point such as {0, 0}".into()) };
                let at = |e: &Expr| if e.is_sym("Automatic") { Ok(Some(0.0)) } else { constant(e).map(Some) };
                o.dress.cross = [at(y)?, at(x)?];
            },
            "Frame" => {
                let side = |e: &Expr| yes(key, e);
                o.dress.frame = match list(v) {
                    Some([a, b]) => match (list(a), list(b)) {
                        (Some([l, r]), Some([d, u])) => [side(d)?, side(l)?, side(u)?, side(r)?],
                        (None, None) => { let (x, y) = (side(b)?, side(a)?); [x, y, x, y] }
                        _ => return Err("Frame is True, False or {{left, right}, {below, above}}".into()),
                    },
                    Some([d, l, u, r]) => [side(d)?, side(l)?, side(u)?, side(r)?],
                    Some(_) => return Err("Frame is True, False or {{left, right}, {below, above}}".into()),
                    None => [side(v)?; 4],
                };
            }
            "Ticks" | "FrameTicks" => {
                let [a, b] = match list(v) {
                    Some([a, b]) if key == "FrameTicks" && list(a).is_some_and(|l| l.len() == 2 && l.iter().all(|x| x.as_sym().is_some() || list(x).is_some())) && list(b).is_some_and(|l| l.len() == 2) => {
                        if !a.args()[1].is_sym("None") || !b.args()[1].is_sym("None") { return Err("Numbers stand below and at the left, so FrameTicks has None for the other two sides: {{left, None}, {below, None}}".into()) }
                        [b.args()[0].clone(), a.args()[0].clone()]
                    }
                    _ => both(v),
                };
                o.ticks = [ticks(key, &a)?, ticks(key, &b)?];
            }
            "GridLines" => {
                // One list for both, or one for each
                let [a, b] = both(v);
                let one = |e: &Expr| -> Result<Option<Vec<f64>>, String> { Ok(if e.is_sym("Full") { None } else { ticks(key, &match list(e) { Some(l) => Expr::list(l.iter().map(|x| list(x).and_then(|x| x.first()).unwrap_or(x).clone()).collect()), None => e.clone() })?.map(|t| t.into_iter().map(|t| t.0).collect()) }) };
                o.grid = [one(&a)?, one(&b)?];
            }
            "AxesStyle" | "FrameStyle" | "GridLinesStyle" => if !auto {
                let k = ["AxesStyle", "FrameStyle", "GridLinesStyle"].iter().position(|n| *n == key).unwrap_or(0);
                let mut s = Style { paint: [Paint::Dim, Paint::Dim, Paint::Dim][k], width: 1.0, dash: Dash::Solid, alpha: 1.0 };
                style(key, v)?.put(&mut s);
                o.dress.lines[k] = Some(s);
            },
            "Background" => if !auto { o.dress.ground = Some(fixed(v).ok_or_else(|| format!("Background is a colour, not {v}"))?) },
            "LabelStyle" | "BaseStyle" => if !auto { words(key, v, &mut o.dress.words)? },
            "Epilog" => o.after = shapes(v)?,
            "Prolog" => o.before = shapes(v)?,
            "PlotTheme" => {
                let names = "PlotTheme can be \"Detailed\" (a frame, grid lines and a legend), \"Scientific\" (a frame without grid lines), \"Minimal\" (no lines behind the curve) or \"Monochrome\"";
                let none = [Some(vec![]), Some(vec![])];
                match v.as_str() {
                    Some("Detailed") => o.dress.frame = [true; 4],
                    Some("Scientific") => { o.dress.frame = [true; 4]; o.grid = none }
                    Some("Minimal") => o.grid = none,
                    Some("Monochrome") => { o.each = true; o.styles = [Dash::Solid, Dash::Dashed, Dash::Dotted, Dash::Both].map(|d| Mark { paint: Some(Paint::Ink), dash: Some(d), ..Mark::default() }).to_vec() }
                    _ if v.is_sym("Automatic") || v.is_sym("None") => {}
                    _ => return Err(format!("{names}, not {v}")),
                }
            }
            "PlotStyle" | "ChartStyle" | "ContourStyle" => o.styles = styles(key, v)?,
            "ColorFunction" => o.tint = scale(v)?,
            "ColorRules" => o.rules = list(v).unwrap_or(std::slice::from_ref(v)).iter().map(|r| match r.args_of("Rule") { Some([a, c]) => Ok((constant(a)?, colour(c).ok_or_else(|| format!("{c} is no colour"))?)), _ => Err("ColorRules look like {0 -> White, 1 -> Red}".to_string()) }).collect::<Result<_, _>>()?,
            "BarOrigin" => o.horizontal = match v.as_sym().map(|s| s.name()) { Some("Left") => true, Some("Bottom" | "Automatic") => false, _ => return Err("BarOrigin can be Bottom or Left".into()) },
            "ChartLayout" => o.stack = Some(match v.as_str() { Some("Grouped") => Stack::Beside, Some("Stacked") => Stack::Above, Some("Percentile") => Stack::Share, _ if auto => Stack::Beside, _ => return Err(format!("ChartLayout can be \"Grouped\", \"Stacked\" or \"Percentile\", not {v}")) }),
            "LabelingFunction" => o.tell = match v.as_sym().map(|s| s.name()) { Some("Above" | "Automatic") => true, Some("None") => false, _ => return Err("LabelingFunction can be Above, for the value at the end of each bar, or None".into()) },
            "ImageSize" => {
                let one = |e: &Expr| measure(e, [100.0, 180.0, 360.0, 576.0], 1.0).ok().filter(|w| (20.0..=4000.0).contains(w)).ok_or_else(|| format!("ImageSize is a width in pixels, a pair {{400, 300}}, or Small, Medium or Large, not {v}"));
                match list(v) {
                    Some([w]) => o.dress.size = Some((one(w)?, None)),
                    Some([w, k]) => o.dress.size = Some(match (w.is_sym("Automatic"), k.is_sym("Automatic")) { (true, false) => (one(k)? / 0.62, Some(one(k)?)), (_, true) => (one(w)?, None), _ => (one(w)?, Some(one(k)?)) }),
                    _ if v.is_sym("Full") || v.is_sym("Automatic") => {}
                    _ => o.dress.size = Some((one(v)?, None)),
                }
            }
            "ScalingFunctions" => {
                let l = |e: &Expr| match (e.as_str(), e.as_sym().map(|s| s.name())) { (Some("Log" | "Log10"), _) => Ok(true), (_, Some("None" | "Automatic" | "Identity")) => Ok(false), _ => Err(format!("ScalingFunctions can be \"Log\" or None for each axis, not {e}")) };
                match list(v) { Some([a, b]) => o.log = (Some(l(a)?), Some(l(b)?)), _ => o.log = (None, Some(l(v)?)) }
            }
            "RevolutionAxis" => o.around_x = match v.as_str() { Some("X") => true, Some("Z") => false, _ => return Err("RevolutionAxis can be \"X\" or \"Z\"".into()) },
            "Capped" => o.solid = yes(key, v)?,
            _ => return Err(refused(h, key)),
        }
    }
    // With a frame the lines through 0 stay away, unless they are asked for
    if o.dress.frame.contains(&true) && !axes_said { o.dress.cross = [None; 2] }
    if let (Some(a), false) = (o.axes, h.contains("3D")) {
        for k in 0..2 { if !a[k] { o.dress.cross[k] = None; if a[0] != a[1] { o.ticks[k] = Some(vec![]) } } }
    }
    if !effort.is_empty() { o.notes.push(format!("{} {} nothing to say here: every picture is drawn as fine as the screen can show it.", effort.join(" and "), if effort.len() == 1 { "has" } else { "have" })) }
    Ok(o)
}
/// What `one` cannot give to the drawing itself is put on the finished picture.
pub(crate) fn dressed(h: &str, s: &mut Scene, o: &mut Opts) -> Result<(), String> {
    let View::Flat(f) = &mut s.view else { return Ok(()) };
    if let Some(l) = o.labels.first() { if o.labels.len() == 1 { f.y.label = l.clone() } else { f.x.label = l.clone(); f.y.label = o.labels[1].clone() } }
    // Without axes there may still be a frame with its numbers
    if o.axes == Some([false; 2]) && !o.dress.frame.contains(&true) { f.axes = false } else if o.axes.is_some_and(|a| a[0] || a[1]) || o.dress.frame.contains(&true) { f.axes = true }
    let [x, y] = std::mem::take(&mut o.ticks);
    let [gx, gy] = std::mem::take(&mut o.grid);
    // For names on an axis a list of ticks takes their place
    for (a, t, g) in [(&mut f.x, x, gx), (&mut f.y, y, gy)] {
        if let Some(t) = t { a.names.clear(); a.ticks = Some(t) }
        if g.is_some() { a.grid = g }
    }
    let count = f.items.iter().flat_map(series).max().map_or(0, |k| k + 1);
    let mut given = std::mem::take(&mut o.styles);
    // PlotStyle -> {Red, Thick} is one style for one curve, and a style for each of several
    let bars = h == "BubbleChart" || f.items.iter().any(|i| matches!(i, Item::Bars { .. } | Item::Pie { .. }));
    if count == 1 && given.len() > 1 && !bars && !o.each { given = vec![given.into_iter().fold(Mark::default(), Mark::over)] }
    if bars && given.iter().any(|m| m.width.is_some() || m.dash.is_some() || m.alpha.is_some() || m.size.is_some()) { return Err("ChartStyle takes colours only".into()) }
    if !given.is_empty() {
        for k in 0..count.max(1) { if let Some(c) = given[k % given.len()].paint { f.dress_pen(k, c, &mut o.dress) } }
        for i in &mut f.items {
            let Some(k) = series(i).next() else { continue };
            let m = Mark { paint: None, ..given[k % given.len()] };
            match i {
                Item::Lines { style, .. } | Item::Arrow { style, .. } => { let dash = style.dash; m.put(style); if dash != Dash::Solid { style.dash = dash } }
                Item::Area { style, .. } => if h == "RegionPlot" { style.alpha = m.alpha.unwrap_or(style.alpha) },
                Item::Dots { style, size, .. } => { style.alpha = m.alpha.unwrap_or(style.alpha); *size = m.size.unwrap_or(*size) }
                _ => {}
            }
        }
    }
    if let Some(m) = o.fill_style { for i in &mut f.items { if let Item::Area { style, .. } = i {
        // LightRed is as light as it is meant to be; the colours of the palette would hide what is below them
        if let (Some(Paint::Rgb(_)), None) = (m.paint, m.alpha) { style.alpha = 1.0 }
        m.put(style)
    } } }
    if let Some(r) = o.dot { for i in &mut f.items { if let Item::Dots { size, .. } = i { *size = r } } }
    // A single curve gets a legend where somebody gave it a name
    if o.legend == Some(true) && f.legend.is_empty() && o.names.len() == 1 && count == 1 { f.legend = vec![(0, o.names[0].clone())] }
    if o.legend == Some(false) { f.legend.clear(); o.dress.scale = false }
    let mut all = std::mem::take(&mut o.before);
    all.append(&mut f.items);
    all.append(&mut o.after);
    f.items = all;
    f.dress = std::mem::take(&mut o.dress);
    Ok(())
}
/// The series that a part of a picture belongs to.
pub(crate) fn series(i: &Item) -> Box<dyn Iterator<Item = usize> + '_> {
    let of = |s: &Style| if let Paint::Series(k) = s.paint { Some(k) } else { None };
    match i {
        Item::Lines { style, .. } | Item::Area { style, .. } | Item::Dots { style, .. } | Item::Arrow { style, .. } => Box::new(of(style).into_iter()),
        Item::Dense { series, .. } | Item::Unresolved { series, .. } => Box::new(std::iter::once(*series)),
        Item::Bars { bars, .. } => Box::new(bars.iter().map(|b| b.1)),
        Item::Pie { parts, .. } => Box::new(parts.iter().map(|p| p.series)),
        _ => Box::new(std::iter::empty()),
    }
}
impl Scene2 {
    fn dress_pen(&self, k: usize, c: Paint, d: &mut Dress) {
        if !d.pens.iter().any(|p| p.0 == k) { d.pens.push((k, c)) }
    }
}
