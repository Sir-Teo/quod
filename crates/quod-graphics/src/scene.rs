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
    /// This colour of the palette, whichever series it is in: what somebody means who writes Red.
    Tone(usize),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dash {
    #[default]
    Solid,
    Dashed,
    Dotted,
    Both,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub paint: Paint,
    pub width: f64,
    pub dash: Dash,
    pub alpha: f64,
}
impl Style {
    pub fn series(i: usize) -> Style {
        Style { paint: Paint::Series(i), width: 2.0, dash: Dash::Solid, alpha: 1.0 }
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
    /// Row-major from the bottom left. NaN is undefined. `tint` is a scale of colours somebody chose. `cells`: every value is
    /// one entry of a table, with nothing between it and the next.
    Raster { nx: usize, ny: usize, rect: [f64; 4], v: Vec<f32>, lo: f64, hi: f64, diverging: bool, levels: Vec<f64>, tint: Vec<crate::color::Rgb>, cells: bool },
    /// Arrows from (x, y) along (dx, dy), coloured by the last value in 0..1. Lengths are in pixels
    /// relative to a cell, so the picture stays readable; the magnitude is in the colour.
    Arrows { pts: Vec<[f64; 5]>, cell: f64 },
    /// Position range, value range, series, label.
    Bars { bars: Vec<([f64; 4], usize, String)>, horizontal: bool, rows: Vec<usize>, tell: bool },
    /// Anchor -1 (text ends here), 0 (centred), 1 (text starts here).
    Text { at: P2, text: String, anchor: i8, paint: Paint, look: Look },
    Arrow { style: Style, path: Vec<P2> },
    /// A circle cut into parts, clockwise from the top, with a hole of so much of its radius.
    Pie { parts: Vec<Part>, hole: f64 },
}
/// How a text stands: so many pixels away from its place, to the right and down, and how large it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub shift: P2,
    /// Pixels; 0 means 14.
    pub size: f64,
    /// Units of the vertical axis, for words that grow with the picture; 0 means that `size` counts.
    pub tall: f64,
}
impl Look {
    /// The size on a picture where one unit of the vertical axis has so many pixels.
    pub fn px(&self, unit: f64) -> f64 {
        if self.tall > 0.0 { self.tall * unit } else if self.size > 0.0 { self.size } else { 14.0 }
    }
}
#[derive(Clone, Debug)]
pub struct Part {
    /// Of the whole circle, between 0 and 1.
    pub share: f64,
    pub series: usize,
    /// Beside the part, and under that in smaller words.
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct AxisSpec {
    pub lo: f64,
    pub hi: f64,
    pub log: bool,
    pub pi: bool,
    /// The numbers are days since the beginning of 1970, and people read them as dates.
    pub date: bool,
    pub label: String,
    /// Named positions instead of numbers.
    pub names: Vec<(f64, String)>,
    /// The ticks that somebody chose, perhaps none.
    pub ticks: Option<Vec<(f64, String)>>,
    /// Places of the grid lines, where they are not to be those of the ticks.
    pub grid: Option<Vec<f64>>,
}
impl AxisSpec {
    pub fn new(lo: f64, hi: f64) -> AxisSpec {
        AxisSpec { lo, hi, log: false, pi: false, date: false, label: String::new(), names: vec![], ticks: None, grid: None }
    }
}
impl AxisSpec {
    /// Both ends in words, with so many digits that they can be told apart.
    pub fn ends(&self) -> [String; 2] {
        let apart = (self.lo.abs().max(self.hi.abs()) / (self.hi - self.lo)).log10().ceil().clamp(0.0, 12.0) as usize;
        [self.lo, self.hi].map(|v| if self.date { crate::ticks::moment(if self.hi - self.lo > 2.0 { v.round() } else { v }) } else { crate::ticks::number(v, 3 + apart) })
    }
}
/// How text in a picture is to look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Words {
    pub paint: Option<Paint>,
    pub size: Option<f64>,
    pub bold: bool,
    pub italic: bool,
}
/// How a flat picture is to look, where somebody said so.
#[derive(Clone, Debug, PartialEq)]
pub struct Dress {
    /// Colours of series, in place of those of the palette.
    pub pens: Vec<(usize, Paint)>,
    pub ground: Option<crate::color::Rgb>,
    /// Which sides have a frame: below, left, above, right.
    pub frame: [bool; 4],
    /// Where the lines of the axes run: the first at this height, the second at this place.
    pub cross: [Option<f64>; 2],
    /// Height of the drawing divided by its width.
    pub aspect: Option<f64>,
    /// Pixels; the height follows if it isn't given.
    pub size: Option<(f64, Option<f64>)>,
    pub words: Words,
    /// Lines of the axes, the frame and the grid.
    pub lines: [Option<Style>; 3],
    /// Is there a scale beside a picture whose colours are numbers?
    pub scale: bool,
}
impl Default for Dress {
    fn default() -> Dress {
        Dress { pens: vec![], ground: None, frame: [false; 4], cross: [Some(0.0); 2], aspect: None, size: None, words: Words::default(), lines: [None; 3], scale: true }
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
    pub dress: Dress,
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
        // A second is a hundred-thousandth of a day
        let d = if a.date { d.max(5.0) } else { d };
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
        Paint::Tone(k) => format!("\"s{}\"", k % 8),
    }
}
fn style(s: &Style) -> String {
    let mut o = format!("\"c\":{}", paint(s.paint));
    if s.width != 2.0 { o += &format!(",\"w\":{}", full(s.width)) }
    if s.dash != Dash::Solid { o += &format!(",\"dash\":{}", s.dash as u8) }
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
            Item::Raster { nx, ny, rect, v, lo, hi, diverging, levels, tint, cells } => format!(
                "{{\"k\":\"raster\",\"nx\":{nx},\"ny\":{ny},\"rect\":{},\"lo\":{},\"hi\":{},\"div\":{diverging},\"levels\":{}{}{},\"f32\":\"{}\"}}",
                list(rect, |x| full(*x)), full(*lo), full(*hi), list(levels, |x| full(*x)), if tint.is_empty() { String::new() } else { format!(",\"tint\":{}", list(&if tint.len() == 1 { [tint[0]; 2].to_vec() } else { tint.clone() }, |c| format!("\"{}\"", crate::color::css(*c)))) }, if *cells { ",\"cells\":1" } else { "" }, floats(v.iter().copied())
            ),
            Item::Arrows { pts, cell } => format!("{{\"k\":\"arrows\",\"cell\":{},\"p\":{}}}", full(*cell), list(pts, |p| list(p, |x| full((x * 1e6).round() / 1e6)))),
            Item::Bars { bars, horizontal, rows, tell } => format!("{{\"k\":\"bars\",\"h\":{horizontal},\"b\":{}{}{}}}", list(bars, |(b, s, l)| format!("[{},{},{},{},{s},{}]", full(b[0]), full(b[1]), full(b[2]), full(b[3]), esc(l))), of(rows), if *tell { ",\"tell\":1" } else { "" }),
            Item::Text { at, text, anchor, paint: p, look } => {
                let more: String = [("dx", look.shift[0]), ("dy", look.shift[1]), ("s", look.size), ("tall", look.tall)].iter().filter(|v| v.1 != 0.0).map(|(n, v)| format!(",\"{n}\":{}", full((v * 1e6).round() / 1e6))).collect();
                format!("{{\"k\":\"text\",\"at\":{},\"t\":{},\"anchor\":{anchor},\"c\":{}{more}}}", flat(&[*at]), esc(text), paint(*p))
            }
            Item::Arrow { style: s, path } => format!("{{\"k\":\"arrow\",{},\"p\":{}}}", style(s), flat(path)),
            Item::Pie { parts, hole } => format!("{{\"k\":\"pie\",\"hole\":{},\"p\":{}}}", full(*hole), list(parts, |p| format!("[{},{},{},{}]", full(p.share), p.series, esc(&p.name), esc(&p.text)))),
        };
        let places = |v: &Vec<(f64, String)>| list(v, |(x, n)| format!("[{},{}]", full(*x), esc(n)));
        let axis = |a: &AxisSpec| format!(
            "{{\"lo\":{},\"hi\":{},\"log\":{},\"pi\":{},\"label\":{},\"names\":{}{}{}{}}}",
            full(a.lo), full(a.hi), a.log, a.pi, esc(&a.label), places(&a.names), if a.date { ",\"date\":true" } else { "" },
            a.ticks.as_ref().map_or(String::new(), |t| format!(",\"ticks\":{}", places(t))), a.grid.as_ref().map_or(String::new(), |g| format!(",\"grid\":{}", list(g, |x| full(*x))))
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
        ) + &self.dress.json()
    }
}
impl Dress {
    /// Only what somebody chose.
    fn json(&self) -> String {
        let usual = Dress::default();
        let mut v = vec![];
        let some = |x: &Option<f64>| x.map_or("null".into(), full);
        if !self.pens.is_empty() { v.push(format!("\"pens\":{{{}}}", self.pens.iter().map(|(k, p)| format!("\"{k}\":{}", paint(*p))).collect::<Vec<_>>().join(","))) }
        if let Some(c) = self.ground { v.push(format!("\"ground\":\"{}\",\"dark\":{}", crate::color::css(c), crate::color::is_dark(c))) }
        if self.frame != usual.frame { v.push(format!("\"frame\":{}", list(&self.frame, |b| (*b as u8).to_string()))) }
        if self.cross != usual.cross { v.push(format!("\"cross\":{}", list(&self.cross, some))) }
        if let Some(a) = self.aspect { v.push(format!("\"aspect\":{}", full(a))) }
        if let Some((w, h)) = &self.size { v.push(format!("\"size\":[{},{}]", full(*w), some(h))) }
        if self.words != usual.words {
            let w = &self.words;
            v.push(format!("\"words\":{{\"c\":{},\"size\":{},\"bold\":{},\"italic\":{}}}", w.paint.map_or("null".into(), paint), some(&w.size), w.bold, w.italic));
        }
        if self.lines != usual.lines { v.push(format!("\"lines\":{}", list(&self.lines, |s| s.as_ref().map_or("null".into(), |s| format!("{{{}}}", style(s)))))) }
        if !self.scale { v.push("\"scale\":false".into()) }
        if v.is_empty() { String::new() } else { format!(",\"dress\":{{{}}}", v.join(",")) }
    }
}
impl Scene {
    /// What to call it: its title, or the call that draws it. A call with hundreds of points in it is nothing to read.
    pub fn name(&self) -> &str {
        if !self.title.is_empty() { &self.title } else if self.source.len() < 300 { &self.source } else { "A picture" }
    }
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
