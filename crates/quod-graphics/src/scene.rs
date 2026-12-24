//! The picture as data: everything a renderer needs, and how far to trust it.
use crate::mesh::Scene3;

/// How strongly something is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    /// A quick look while something is moving; the full picture follows.
    Draft,
    /// From sampling; plausible, not proved.
    Estimate,
    /// Enclosed by interval arithmetic.
    Rigorous,
    /// An exact value, or data drawn as given.
    Exact,
}
impl Grade {
    pub fn name(self) -> &'static str {
        match self { Grade::Draft => "draft", Grade::Estimate => "estimate", Grade::Rigorous => "rigorous", Grade::Exact => "exact" }
    }
}
#[derive(Clone, Debug)]
pub struct Status {
    pub grade: Grade,
    /// One sentence for the reader.
    pub reason: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Root, Max, Min, Pole, Asymptote, Jump, Hole, Edge, Crossing, Singular, Intercept,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Root => "root", Kind::Max => "maximum", Kind::Min => "minimum", Kind::Pole => "vertical asymptote", Kind::Asymptote => "asymptote",
            Kind::Jump => "jump", Kind::Hole => "hole", Kind::Edge => "edge of domain", Kind::Crossing => "intersection", Kind::Singular => "singular point", Kind::Intercept => "y-intercept",
        }
    }
}
/// A point worth marking.
#[derive(Clone, Debug)]
pub struct Feature {
    pub kind: Kind,
    /// Which series it belongs to.
    pub series: usize,
    pub x: f64,
    pub y: f64,
    /// Bounds on x.
    pub lo: f64,
    pub hi: f64,
    pub grade: Grade,
    /// A sentence such as "Root at x = 3/2 (exact)".
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    Series(usize),
    Ink,
    Dim,
    Surface,
    Rgb([u8; 3]),
    /// Position 0..1 on the sequential scale.
    Scale(f64),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub paint: Paint,
    pub width: f64,
    pub dash: bool,
    pub alpha: f64,
}
impl Style {
    pub fn series(i: usize) -> Style {
        Style { paint: Paint::Series(i), width: 2.0, dash: false, alpha: 1.0 }
    }
    pub fn alpha(self, alpha: f64) -> Style {
        Style { alpha, ..self }
    }
}
pub type P2 = [f64; 2];

/// One layer of a 2D picture, in data coordinates.
#[derive(Clone, Debug)]
pub enum Item {
    Lines { style: Style, paths: Vec<Vec<P2>> },
    /// Filled loops, even-odd rule.
    Area { style: Style, loops: Vec<Vec<P2>> },
    /// `rows`: which row of the table each stands for, counted from 1; empty if there is none.
    Dots { style: Style, pts: Vec<P2>, open: bool, size: f64, labels: Vec<String>, rows: Vec<usize> },
    /// The curve oscillates below pixel size but provably stays in these [x0, x1, y0, y1].
    Dense { series: usize, boxes: Vec<[f64; 4]> },
    /// Could not be settled; shown hatched.
    Unresolved { series: usize, boxes: Vec<[f64; 4]> },
    /// A dashed guide line at x (or y).
    Rule { vertical: bool, at: f64 },
    /// Row-major from the bottom left. NaN is undefined.
    Raster { nx: usize, ny: usize, rect: [f64; 4], v: Vec<f32>, lo: f64, hi: f64, diverging: bool, levels: Vec<f64> },
    /// Arrows from (x, y) along (dx, dy), coloured by the last value in 0..1. Lengths are in pixels
    /// relative to a cell, so the picture stays readable; the magnitude is in the colour.
    Arrows { pts: Vec<[f64; 5]>, cell: f64 },
    /// Position range, value range, series, label.
    Bars { bars: Vec<([f64; 4], usize, String)>, horizontal: bool, rows: Vec<usize> },
    /// Anchor -1 (text ends here), 0 (centred), 1 (text starts here).
    Text { at: P2, text: String, anchor: i8, paint: Paint },
    Arrow { style: Style, path: Vec<P2> },
}

#[derive(Clone, Debug)]
pub struct AxisSpec {
    pub lo: f64,
    pub hi: f64,
    pub log: bool,
    pub pi: bool,
    pub label: String,
    /// Named positions instead of numbers.
    pub names: Vec<(f64, String)>,
}
impl AxisSpec {
    pub fn new(lo: f64, hi: f64) -> AxisSpec {
        AxisSpec { lo, hi, log: false, pi: false, label: String::new(), names: vec![] }
    }
}
#[derive(Clone, Debug)]
pub enum Control {
    Slider { name: String, label: String, lo: f64, hi: f64, step: f64, init: f64 },
    Choice { name: String, label: String, options: Vec<String>, init: usize },
}
#[derive(Clone, Debug)]
pub struct Scene2 {
    pub x: AxisSpec,
    pub y: AxisSpec,
    /// One unit is as long on both axes.
    pub equal: bool,
    pub axes: bool,
    pub items: Vec<Item>,
    pub features: Vec<Feature>,
    /// Legend entries: series number and name. Drawn when there are at least two.
    pub legend: Vec<(usize, String)>,
    /// Can the picture be computed again for another view?
    pub live: bool,
}
#[derive(Clone, Debug)]
pub enum View {
    Flat(Scene2),
    Solid(Scene3),
}
#[derive(Clone, Debug)]
pub struct Scene {
    pub title: String,
    pub view: View,
    pub status: Status,
    pub notes: Vec<String>,
    pub controls: Vec<Control>,
    /// The Wolfram-style input that draws this picture.
    pub source: String,
}

// ---------- JSON ----------
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '<' => o.push_str("\\u003c"),
            c if (c as u32) < 0x20 || c == '\u{2028}' || c == '\u{2029}' => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
/// Full precision, valid JSON; null for anything not finite.
pub fn full(v: f64) -> String {
    if !v.is_finite() { "null".into() } else if v == 0.0 { "0".into() } else if (1e-5..1e15).contains(&v.abs()) { format!("{v}") } else { format!("{v:e}") }
}
/// Rounded to what the picture needs: a hundred-thousandth of the axis.
struct Round {
    dec: Option<usize>,
}
impl Round {
    fn new(a: &AxisSpec) -> Round {
        let d = 5.0 - (a.hi - a.lo).abs().log10().ceil();
        Round { dec: if a.log || !(0.0..=14.0).contains(&d) { None } else { Some(d as usize) } }
    }
    fn put(&self, o: &mut String, v: f64) {
        use std::fmt::Write;
        if !v.is_finite() { o.push_str("null"); return }
        let st = o.len();
        match self.dec {
            Some(d) if v.abs() < 1e12 => { let _ = write!(o, "{v:.d$}"); }
            _ => { let r: f64 = format!("{v:.7e}").parse().unwrap(); o.push_str(&full(r)); return }
        }
        if o[st..].contains('.') {
            while o.ends_with('0') { o.pop(); }
            if o.ends_with('.') { o.pop(); }
        }
        if &o[st..] == "-0" { o.truncate(st); o.push('0') }
    }
}
pub fn list<T>(v: impl IntoIterator<Item = T>, f: impl Fn(T) -> String) -> String {
    format!("[{}]", v.into_iter().map(f).collect::<Vec<_>>().join(","))
}
pub fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(b.len() * 4 / 3 + 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            o.push(if k <= c.len() { T[(n >> (18 - 6 * k)) as usize & 63] as char } else { '=' });
        }
    }
    o
}
pub fn floats(v: impl IntoIterator<Item = f32>) -> String {
    base64(&v.into_iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn paint(p: Paint) -> String {
    match p {
        Paint::Series(i) => i.to_string(),
        Paint::Ink => "\"ink\"".into(),
        Paint::Dim => "\"dim\"".into(),
        Paint::Surface => "\"surface\"".into(),
        Paint::Rgb(c) => format!("\"{}\"", crate::color::css(c)),
        Paint::Scale(t) => format!("{{\"t\":{t:.3}}}"),
    }
}
fn style(s: &Style) -> String {
    let mut o = format!("\"c\":{}", paint(s.paint));
    if s.width != 2.0 { o += &format!(",\"w\":{}", full(s.width)) }
    if s.dash { o += ",\"dash\":1" }
    if s.alpha != 1.0 { o += &format!(",\"a\":{}", full(s.alpha)) }
    o
}

impl Scene2 {
    fn json(&self) -> String {
        let (rx, ry) = (Round::new(&self.x), Round::new(&self.y));
        let flat = |p: &[P2]| { let mut o = String::from("["); for (i, q) in p.iter().enumerate() { if i > 0 { o.push(',') } rx.put(&mut o, q[0]); o.push(','); ry.put(&mut o, q[1]) } o.push(']'); o };
        let boxes = |b: &Vec<[f64; 4]>| list(b, |b| { let mut o = String::from("["); rx.put(&mut o, b[0]); o.push(','); rx.put(&mut o, b[1]); o.push(','); ry.put(&mut o, b[2]); o.push(','); ry.put(&mut o, b[3]); o.push(']'); o });
        let of = |rows: &[usize]| if rows.is_empty() { String::new() } else { format!(",\"rows\":{}", list(rows, |r| r.to_string())) };
        let item = |i: &Item| match i {
            Item::Lines { style: s, paths } => format!("{{\"k\":\"line\",{},\"p\":{}}}", style(s), list(paths, |p| flat(p))),
            Item::Area { style: s, loops } => format!("{{\"k\":\"area\",{},\"p\":{}}}", style(s), list(loops, |p| flat(p))),
            Item::Dots { style: s, pts, open, size, labels, rows } => format!("{{\"k\":\"dots\",{},\"p\":{},\"open\":{open},\"r\":{},\"labels\":{}{}}}", style(s), flat(pts), full(*size), list(labels, |l| esc(l)), of(rows)),
            Item::Dense { series, boxes: b } => format!("{{\"k\":\"dense\",\"c\":{series},\"b\":{}}}", boxes(b)),
            Item::Unresolved { series, boxes: b } => format!("{{\"k\":\"unresolved\",\"c\":{series},\"b\":{}}}", boxes(b)),
            Item::Rule { vertical, at } => format!("{{\"k\":\"rule\",\"v\":{vertical},\"at\":{}}}", full(*at)),
            Item::Raster { nx, ny, rect, v, lo, hi, diverging, levels } => format!(
                "{{\"k\":\"raster\",\"nx\":{nx},\"ny\":{ny},\"rect\":{},\"lo\":{},\"hi\":{},\"div\":{diverging},\"levels\":{},\"f32\":\"{}\"}}",
                list(rect, |x| full(*x)), full(*lo), full(*hi), list(levels, |x| full(*x)), floats(v.iter().copied())
            ),
            Item::Arrows { pts, cell } => format!("{{\"k\":\"arrows\",\"cell\":{},\"p\":{}}}", full(*cell), list(pts, |p| list(p, |x| full((x * 1e6).round() / 1e6)))),
            Item::Bars { bars, horizontal, rows } => format!("{{\"k\":\"bars\",\"h\":{horizontal},\"b\":{}{}}}", list(bars, |(b, s, l)| format!("[{},{},{},{},{s},{}]", full(b[0]), full(b[1]), full(b[2]), full(b[3]), esc(l))), of(rows)),
            Item::Text { at, text, anchor, paint: p } => format!("{{\"k\":\"text\",\"at\":{},\"t\":{},\"anchor\":{anchor},\"c\":{}}}", flat(&[*at]), esc(text), paint(*p)),
            Item::Arrow { style: s, path } => format!("{{\"k\":\"arrow\",{},\"p\":{}}}", style(s), flat(path)),
        };
        let axis = |a: &AxisSpec| format!(
            "{{\"lo\":{},\"hi\":{},\"log\":{},\"pi\":{},\"label\":{},\"names\":{}}}",
            full(a.lo), full(a.hi), a.log, a.pi, esc(&a.label), list(&a.names, |(x, n)| format!("[{},{}]", full(*x), esc(n)))
        );
        format!(
            "\"dim\":2,\"x\":{},\"y\":{},\"equal\":{},\"axes\":{},\"live\":{},\"legend\":{},\"features\":{},\"items\":{}",
            axis(&self.x), axis(&self.y), self.equal, self.axes, self.live,
            list(&self.legend, |(i, n)| format!("[{i},{}]", esc(n))),
            list(&self.features, |f| format!(
                "{{\"k\":\"{}\",\"s\":{},\"x\":{},\"y\":{},\"lo\":{},\"hi\":{},\"grade\":\"{}\",\"text\":{}}}",
                f.kind.name(), f.series, full(f.x), full(f.y), full(f.lo), full(f.hi), f.grade.name(), esc(&f.text)
            )),
            list(&self.items, item)
        )
    }
}
impl Scene {
    /// Compact JSON for `web/plot.js` and `web/plot3d.js`. Large arrays are base64 of
    /// little-endian 32-bit floats or integers.
    pub fn json(&self) -> String {
        let body = match &self.view { View::Flat(s) => s.json(), View::Solid(s) => s.json() };
        let ctl = list(&self.controls, |c| match c {
            Control::Slider { name, label, lo, hi, step, init } => format!(
                "{{\"k\":\"slider\",\"name\":{},\"label\":{},\"lo\":{},\"hi\":{},\"step\":{},\"init\":{}}}", esc(name), esc(label), full(*lo), full(*hi), full(*step), full(*init)
            ),
            Control::Choice { name, label, options, init } => format!("{{\"k\":\"choice\",\"name\":{},\"label\":{},\"options\":{},\"init\":{init}}}", esc(name), esc(label), list(options, |o| esc(o))),
        });
        format!(
            "{{\"quod\":\"scene/1\",\"title\":{},\"source\":{},\"grade\":\"{}\",\"reason\":{},\"notes\":{},\"controls\":{ctl},{body}}}",
            esc(&self.title), esc(&self.source), self.status.grade.name(), esc(&self.status.reason), list(&self.notes, |n| esc(n))
        )
    }
    pub fn svg(&self, o: &crate::svg::Options) -> String {
        match &self.view { View::Flat(s) => crate::svg::flat(self, s, o), View::Solid(s) => crate::svg::solid(self, s, o) }
    }
    /// The features as rows of text, for the terminal and for screen readers.
    pub fn table(&self) -> Vec<String> {
        match &self.view { View::Flat(s) => s.features.iter().map(|f| f.text.clone()).collect(), View::Solid(_) => vec![] }
    }
}
