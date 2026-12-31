//! Static SVG: flat pictures directly, solid ones by projection, with surfaces painted by `soft`.
use crate::color::{css, diverging, sequential, tinted, Rgb, SERIES};
use crate::curve::Axis;
use crate::mesh::{unit, Scene3, P3};
use crate::png;
use crate::scene::*;
use crate::soft::{Canvas, Ink, Vert};
use crate::ticks::{self, Tick};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
    /// Follow the reader's system setting.
    Auto,
}
#[derive(Clone, Debug)]
pub struct Options {
    pub width: f64,
    pub height: f64,
    pub theme: Theme,
    /// Mark and name roots, turning points and the like.
    pub features: bool,
    /// Prefix for ids, to keep several pictures in one page apart.
    pub id: String,
    /// For a page that must load fast: surfaces with a few hundred colours, and lines without the points that nobody sees.
    pub small: bool,
}
impl Default for Options {
    fn default() -> Options {
        Options { width: 720.0, height: 460.0, theme: Theme::Auto, features: true, id: "qg".into(), small: false }
    }
}
const LIGHT: &str = "--bg:#ffffff;--ink:#191919;--dim:#5f5f5f;--grid:#e7e7e7;--axis:#a8a8a8";
const DARK: &str = "--bg:#191919;--ink:#efefef;--dim:#a3a3a3;--grid:#303030;--axis:#6a6a6a";

pub fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
pub(crate) fn wide(s: &str, size: f64) -> f64 {
    s.chars().map(|c| match c { 'i' | 'l' | '.' | ',' | '\'' | 'j' | '|' | ' ' | '(' | ')' => 0.31, 'm' | 'w' | 'M' | 'W' => 0.88, '⁰'..='⁹' | '¹' | '²' | '³' | '⁻' => 0.38, c if c.is_uppercase() => 0.68, _ => 0.56 }).sum::<f64>() * size
}
fn paint(p: Paint, dark: bool) -> String {
    match p {
        Paint::Series(i) => format!("var(--s{})", i % 8),
        Paint::Ink => "var(--ink)".into(),
        Paint::Dim => "var(--dim)".into(),
        Paint::Surface => "var(--bg)".into(),
        Paint::Rgb(c) => css(c),
        Paint::Tone(k) => format!("var(--t{0},var(--s{0}))", k % 8),
        Paint::Scale(t) => css(sequential(if dark { 0.25 + 0.75 * t } else { 0.2 + 0.8 * t }, dark)),
    }
}
struct Doc {
    o: String,
    id: String,
    theme: Theme,
    /// Size of the letters.
    em: f64,
    /// The colours by their names, if the picture has the same in every theme.
    fixed: String,
}
impl Doc {
    fn new(s: &Scene, w: f64, h: f64, o: &Options) -> Doc {
        let id: String = o.id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
        let plain = Dress::default();
        let dress = if let View::Flat(f) = &s.view { &f.dress } else { &plain };
        // On a ground of its own a picture looks the same in every theme
        let theme = dress.ground.map_or(o.theme, |c| if crate::color::is_dark(c) { Theme::Dark } else { Theme::Light });
        let vars = |dark: bool| {
            let tone = |i: usize| if dark { SERIES[i].1 } else { SERIES[i].0 };
            let mut v = format!("{};{}", if dark { DARK } else { LIGHT }, (0..8).map(|i| format!("--s{i}:{}", tone(i))).collect::<Vec<_>>().join(";"));
            if !dress.pens.is_empty() {
                (0..8).for_each(|i| { let _ = write!(v, ";--t{i}:{}", tone(i)); });
                for (k, p) in dress.pens.iter().filter(|p| p.0 < 8) { let _ = write!(v, ";--s{k}:{}", match p { Paint::Tone(i) => tone(i % 8).into(), p => paint(*p, dark) }); }
            }
            if let Some(c) = dress.ground { let _ = write!(v, ";--bg:{}", css(c)); }
            if let Some(p) = dress.words.paint { let _ = write!(v, ";--word:{}", match p { Paint::Tone(i) => tone(i % 8).into(), p => paint(p, dark) }); }
            v
        };
        let w0 = dress.words;
        let em = w0.size.unwrap_or(12.0);
        let vary = theme == Theme::Auto;
        let mut d = Doc { o: String::new(), id, em, fixed: if vary { String::new() } else { vars(theme == Theme::Dark) }, theme };
        let what = s.name();
        let _ = write!(d.o, "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"{}\" viewBox=\"0 0 {w:.0} {h:.0}\" width=\"{w:.0}\" height=\"{h:.0}\" role=\"img\"><title>{}</title><desc>{}</desc><style>", d.id, xml(if what.is_empty() { "Graph" } else { what }), xml(&std::iter::once(s.status.reason.clone()).chain(s.table()).take(40).collect::<Vec<_>>().join(". ")));
        let _ = write!(d.o, ".{}{{{};background:var(--bg)}}", d.id, vars(theme == Theme::Dark));
        if theme == Theme::Auto { let _ = write!(d.o, "@media(prefers-color-scheme:dark){{.{}{{{}}}.{0} .lt{{display:none}}}}@media not (prefers-color-scheme:dark){{.{0} .dk{{display:none}}}}", d.id, vars(true)); }
        let _ = write!(d.o, ".{} text{{font:{}{}{em}px system-ui,-apple-system,'Segoe UI',Roboto,sans-serif;fill:var(--word,var(--dim));font-variant-numeric:tabular-nums}}.{0} .t{{fill:var(--word,var(--ink));font-size:{}px;font-weight:600}}.{0} .b{{fill:var(--word,var(--ink))}}.{0} .n{{fill:var(--ink);paint-order:stroke;stroke:var(--bg);stroke-width:3px;stroke-linejoin:round}}</style>", d.id, if w0.italic { "italic " } else { "" }, if w0.bold { "bold " } else { "" }, em + 2.0);
        d
    }
    fn text(&mut self, x: f64, y: f64, anchor: &str, class: &str, t: &str) {
        let c = if class.is_empty() { String::new() } else { format!(" class=\"{class}\"") };
        let _ = write!(self.o, "<text x=\"{x:.1}\" y=\"{y:.1}\" text-anchor=\"{anchor}\"{c}>{}</text>", xml(t));
    }
    fn line(&mut self, a: (f64, f64), b: (f64, f64), attr: &str) {
        let _ = write!(self.o, "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" {attr}/>", a.0, a.1, b.0, b.1);
    }
    /// Title and legend; returns the height they take.
    fn head(&mut self, title: &str, legend: &[(usize, String)], fill: bool, dash: &dyn Fn(usize) -> Dash, left: f64, w: f64) -> f64 {
        let (mut y, em) = (10.0, self.em);
        if !title.is_empty() { self.text(left, y + 1.0 + em, "start", "t", title); y += 14.0 + em }
        if !legend.is_empty() {
            let mut x = left;
            for (i, n) in legend {
                let l = wide(n, em) + 42.0;
                if x + l > w && x > left { x = left; y += 7.0 + em }
                let c = format!("var(--s{})", i % 8);
                if fill { let _ = write!(self.o, "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"12\" height=\"12\" rx=\"3\" fill=\"{c}\"/>", y + 1.0); }
                else { self.line((x, y + 7.0), (x + 16.0, y + 7.0), &format!("stroke=\"{c}\" stroke-width=\"3\"{}", dashed(dash(*i), 1.0))) }
                self.text(x + 22.0, y + em - 1.0, "start", "", n);
                x += l;
            }
            y += 12.0 + em;
        }
        y
    }
    fn done(mut self) -> String {
        self.o.push_str("</svg>");
        if self.fixed.is_empty() { self.o } else { colours(&self.o, &self.fixed) }
    }
}
/// Colours in place of their names. Browsers know variables, and most programs for pictures and papers draw black instead.
fn colours(t: &str, fixed: &str) -> String {
    let mut o = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(k) = rest.find("var(--") {
        o.push_str(&rest[..k]);
        rest = &rest[k + 4..];
        // Up to the bracket that closes this one; behind a comma stands what counts if the name has no colour
        let mut open = 1;
        let end = rest.char_indices().find(|(_, c)| { open += match c { '(' => 1, ')' => -1, _ => 0 }; open == 0 }).map_or(rest.len(), |e| e.0);
        let (name, other) = rest[..end].split_once(',').map_or((&rest[..end], None), |(n, o)| (n, Some(o)));
        let own = fixed.split(';').rev().find_map(|d| d.strip_prefix(name)?.strip_prefix(':'));
        match own.or(other) { Some(c) => o.push_str(&colours(c, fixed)), None => { o.push_str("var("); o.push_str(&rest[..end]); o.push(')') } }
        rest = rest.get(end + 1..).unwrap_or("");
    }
    o + rest
}
impl Scene {
    /// How large the picture will be if it is offered this much room.
    pub fn size(&self, w: f64, h: f64) -> (f64, f64) {
        let (w, h) = match &self.view {
            View::Flat(f) => f.dress.size.map_or((w, h), |(w, h)| (w, h.unwrap_or_else(|| f.dress.aspect.map_or(0.64 * w, |a| a * (w - 60.0) + 60.0)))),
            View::Solid(_) => (w, h),
        };
        (w.clamp(100.0, 4000.0), h.clamp(60.0, 4000.0))
    }
}
/// The attributes of a broken line, or round ends for a whole one.
fn dashed(d: Dash, k: f64) -> String {
    match d {
        Dash::Solid => " stroke-linecap=\"round\"".into(),
        Dash::Dashed => format!(" stroke-linecap=\"butt\" stroke-dasharray=\"{} {}\"", 6.0 * k, 5.0 * k),
        Dash::Dotted => format!(" stroke-linecap=\"round\" stroke-dasharray=\"0.1 {}\"", 5.0 * k),
        Dash::Both => format!(" stroke-linecap=\"butt\" stroke-dasharray=\"{} {1} {2} {1}\"", 8.0 * k, 4.0 * k, 2.0 * k),
    }
}
fn line_attr(s: &Option<Style>, usual: &str) -> String {
    s.map_or(format!("stroke=\"var(--{usual})\""), |s| format!("stroke=\"{}\" stroke-width=\"{}\" stroke-opacity=\"{}\"{}", paint(s.paint, false), s.width, s.alpha, dashed(s.dash, 1.0)))
}
fn ticks_for(a: &AxisSpec, px: f64, each: f64) -> Vec<Tick> {
    if !a.names.is_empty() { return a.names.iter().map(|(x, n)| Tick { at: *x, label: n.clone() }).collect() }
    if let Some(t) = &a.ticks { return t.iter().map(|(x, n)| Tick { at: *x, label: n.clone() }).collect() }
    let n = (px / each).max(2.0);
    if a.log { ticks::log(a.lo, a.hi, n) } else if a.date { ticks::date(a.lo, a.hi, n) } else if a.pi { ticks::pi(a.lo, a.hi, n) } else { ticks::linear(a.lo, a.hi, n) }
}

pub fn flat(s: &Scene, f: &Scene2, o: &Options) -> String {
    let look = &f.dress;
    let (w, h) = s.size(o.width, o.height);
    let mut d = Doc::new(s, w, h, o);
    let em = d.em;
    let raster_at = f.items.iter().find_map(|i| if let Item::Raster { lo, hi, diverging, levels, tint, .. } = i { Some((*lo, *hi, *diverging, levels.clone(), tint.clone())) } else { None });
    let plain = raster_at.is_none();
    let bar = raster_at.filter(|_| look.scale);
    let right = if bar.is_some() { 78.0 } else { 16.0 };
    let filled = f.items.iter().any(|i| matches!(i, Item::Bars { .. })) || !f.items.iter().any(|i| matches!(i, Item::Lines { .. }));
    let dash = |k: usize| f.items.iter().find_map(|i| match i { Item::Lines { style, .. } if style.paint == Paint::Series(k) => Some(style.dash), _ => None }).unwrap_or_default();
    let probe = if f.axes { ticks_for(&f.y, h - 60.0, 32.0 + em) } else { vec![] };
    let mut left = if f.axes { probe.iter().map(|t| wide(&t.label, em)).fold(0.0, f64::max).min(w * 0.35) + 16.0 } else { 10.0 };
    let top = d.head(&s.title, &f.legend, filled, &dash, left, w - 10.0) + if f.axes && !f.y.label.is_empty() { 4.0 + em } else { 0.0 };
    let bottom = if f.axes { 14.0 + em + if f.x.label.is_empty() { 0.0 } else { 4.0 + em } } else { 10.0 };
    let (mut pw, mut ph) = (w - left - right, h - top - bottom);
    let mut y0 = top;
    if f.equal {
        // keep circles round
        let u = (pw / (f.x.hi - f.x.lo)).min(ph / (f.y.hi - f.y.lo));
        let (nw, nh) = (u * (f.x.hi - f.x.lo), u * (f.y.hi - f.y.lo));
        left += 0.5 * (pw - nw);
        y0 += 0.5 * (ph - nh);
        pw = nw;
        ph = nh;
    }
    if let Some(Item::Pie { parts, hole }) = f.items.iter().find(|i| matches!(i, Item::Pie { .. })) {
        pie(&mut d, parts, *hole, (10.0, top, w - 20.0, h - top - 10.0));
        return d.done();
    }
    if let (Some(a), false) = (look.aspect, f.equal) {
        let nw = pw.min(ph / a);
        (left, y0) = (left + 0.5 * (pw - nw), y0 + 0.5 * (ph - a * nw));
        (pw, ph) = (nw, a * nw);
    }
    let ax = Axis { lo: f.x.lo, hi: f.x.hi, log: f.x.log, px: pw };
    let ay = Axis { lo: f.y.lo, hi: f.y.hi, log: f.y.log, px: ph };
    let far = 1e5;
    let px = |v: f64| left + ax.pos(v).clamp(-far, far);
    let py = |v: f64| y0 + ph - ay.pos(v).clamp(-far, far);
    let clip = format!("{}-c", d.id);
    let _ = write!(d.o, "<clipPath id=\"{clip}\"><rect x=\"{left:.1}\" y=\"{y0:.1}\" width=\"{pw:.1}\" height=\"{ph:.1}\"/></clipPath>");
    let (tx, ty) = if f.axes { (ticks_for(&f.x, pw, if f.x.pi { 50.0 + em } else if f.x.date { 78.0 + em } else { 62.0 + em }), ticks_for(&f.y, ph, 32.0 + em)) } else { (vec![], vec![]) };
    let grid = plain;
    if f.axes {
        let mut p = String::new();
        // Grid lines stand at the ticks if nobody said where; a picture made of colours has none then
        let places = |a: &AxisSpec, t: &[Tick]| -> Vec<f64> { a.grid.clone().unwrap_or_else(|| if grid && a.names.is_empty() { t.iter().filter(|t| !t.label.is_empty()).map(|t| t.at).collect() } else { vec![] }) };
        for x in places(&f.x, &tx) { if x >= f.x.lo && x <= f.x.hi { let _ = write!(p, "M{:.1} {:.1}V{:.1}", px(x), y0, y0 + ph); } }
        for y in places(&f.y, &ty) { if y >= f.y.lo && y <= f.y.hi { let _ = write!(p, "M{:.1} {:.1}H{:.1}", left, py(y), left + pw); } }
        if !p.is_empty() && plain { let _ = write!(d.o, "<path d=\"{p}\" {} fill=\"none\"/>", line_attr(&look.lines[2], "grid")); }
        // numbers, dropping any that would touch
        let mut end = f64::NEG_INFINITY;
        let cut = if f.x.names.is_empty() { vec![] } else { shortened(&tx, &px, em) };
        for t in if cut.is_empty() { &tx } else { &cut } {
            let x = px(t.at);
            if x < left - 0.5 || x > left + pw + 0.5 || t.label.is_empty() { continue }
            let l = wide(&t.label, em);
            if x - l / 2.0 < end + 6.0 { continue }
            end = x + l / 2.0;
            // The first and the last stay in the picture
            d.text(x.clamp((l / 2.0 + 1.0).min(w / 2.0), (w - l / 2.0 - 1.0).max(w / 2.0)), y0 + ph + 5.0 + em, "middle", "", &t.label);
        }
        for t in &ty {
            let y = py(t.at);
            if y < y0 - 0.5 || y > y0 + ph + 0.5 || t.label.is_empty() { continue }
            d.text(left - 7.0, y + 4.0, "end", "", &t.label);
        }
        if !f.x.label.is_empty() { d.text(left + pw, y0 + ph + 9.0 + 2.0 * em, "end", "", &f.x.label) }
        if !f.y.label.is_empty() { d.text(left - 7.0, y0 - 7.0, "start", "", &f.y.label) }
    }
    let _ = write!(d.o, "<g clip-path=\"url(#{clip})\">");
    let mut busy: Vec<(f64, f64)> = vec![];
    let zero = |d: &mut Doc| if f.axes && grid {
        let a = line_attr(&look.lines[0], "axis");
        if let Some(y) = look.cross[0].filter(|y| !f.y.log && f.y.lo <= *y && f.y.hi >= *y && f.y.names.is_empty()) { d.line((left, py(y)), (left + pw, py(y)), &a) }
        if let Some(x) = look.cross[1].filter(|x| !f.x.log && f.x.lo <= *x && f.x.hi >= *x && f.x.names.is_empty()) { d.line((px(x), y0), (px(x), y0 + ph), &a) }
    };
    zero(&mut d);
    let small = o.small;
    let path = |ps: &[Vec<P2>], close: bool, busy: &mut Vec<(f64, f64)>| {
        let mut o = String::new();
        for p in ps {
            let mut last = (f64::NAN, f64::NAN);
            for (i, q) in p.iter().enumerate() {
                let c = (px(q[0]), py(q[1]));
                if i > 0 && i + 1 < p.len() && (c.0 - last.0).abs() < 0.05 && (c.1 - last.1).abs() < 0.05 { continue }
                // For a small file: a point that lies on the way from the last to the next one is no loss
                if let (true, true, Some(n)) = (small, i > 0, p.get(i + 1)) {
                    let (a, b) = ((px(n[0]) - last.0, py(n[1]) - last.1), (c.0 - last.0, c.1 - last.1));
                    if a.0.hypot(a.1) < 16.0 && a.0 * b.0 + a.1 * b.1 > 0.0 && (a.0 * b.1 - a.1 * b.0).abs() < 0.12 * a.0.hypot(a.1) { continue }
                }
                let _ = write!(o, "{}{:.1} {:.1}", if i == 0 { 'M' } else { 'L' }, c.0, c.1);
                if !close && i > 0 {
                    let n = ((c.0 - last.0).hypot(c.1 - last.1) / 6.0).min(200.0) as usize;
                    for k in 0..=n { let t = k as f64 / (n + 1) as f64; busy.push((last.0 + (c.0 - last.0) * t, last.1 + (c.1 - last.1) * t)) }
                }
                last = c;
            }
            if close { o.push('Z') }
        }
        o
    };
    let stroke = |s: &Style| format!("stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\"{}{}", paint(s.paint, false), s.width, dashed(s.dash, (s.width / 2.0).max(1.0)), if s.alpha < 1.0 { format!(" stroke-opacity=\"{}\"", s.alpha) } else { String::new() });
    let mut hatch = false;
    for it in &f.items {
        match it {
            Item::Lines { style, paths } => { let p = path(paths, false, &mut busy); if !p.is_empty() { let _ = write!(d.o, "<path d=\"{p}\" fill=\"none\" {}/>", stroke(style)); } }
            Item::Area { style, loops } => { let p = path(loops, true, &mut busy); if !p.is_empty() { let _ = write!(d.o, "<path d=\"{p}\" fill=\"{}\" fill-opacity=\"{}\" fill-rule=\"evenodd\"/>", paint(style.paint, false), style.alpha); } }
            Item::Dots { style, pts, open, size, .. } => {
                let see = if style.alpha < 1.0 { format!(" opacity=\"{}\"", style.alpha) } else { String::new() };
                if !open && *size < 3.0 {
                    // a big cloud is one path of round dots, at most one for every pixel
                    let (mut seen, mut p) = (std::collections::HashSet::new(), String::new());
                    for q in pts {
                        let (x, y) = (px(q[0]), py(q[1]));
                        if x.abs() < 1e5 && y.abs() < 1e5 && seen.insert((x.round() as i32, y.round() as i32)) { let _ = write!(p, "M{x:.1} {y:.1}h0"); busy.push((x, y)) }
                    }
                    let _ = write!(d.o, "<path d=\"{p}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\"{see}/>", paint(style.paint, false), 2.0 * size);
                    continue;
                }
                for p in pts {
                    let (x, y) = (px(p[0]), py(p[1]));
                    let c = paint(style.paint, false);
                    let a = if *open { format!("fill=\"var(--bg)\" stroke=\"{c}\" stroke-width=\"2\"") } else { format!("fill=\"{c}\" stroke=\"var(--bg)\" stroke-width=\"1.5\"") };
                    let _ = write!(d.o, "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{size}\" {a}{see}/>");
                    busy.push((x, y));
                }
            }
            Item::Dense { series, boxes } | Item::Unresolved { series, boxes } => {
                let plain = matches!(it, Item::Dense { .. });
                let mut p = String::new();
                for b in boxes {
                    let (x, y) = (px(b[0]), py(b[3]));
                    let _ = write!(p, "M{x:.2} {y:.1}H{:.2}V{:.1}H{x:.2}Z", px(b[1]).max(x + 0.4), py(b[2]).max(y + 0.6));
                }
                if plain { let _ = write!(d.o, "<path d=\"{p}\" fill=\"var(--s{})\" fill-opacity=\"0.38\"/>", series % 8); }
                else {
                    if !hatch { let _ = write!(d.o, "<pattern id=\"{}-h\" width=\"6\" height=\"6\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\"><path d=\"M0 0V6\" stroke=\"var(--dim)\" stroke-width=\"2\"/></pattern>", d.id); hatch = true }
                    let _ = write!(d.o, "<path d=\"{p}\" fill=\"url(#{}-h)\" stroke=\"var(--dim)\" stroke-width=\"0.5\"/>", d.id);
                }
            }
            Item::Rule { vertical, at } => {
                let a = "stroke=\"var(--dim)\" stroke-width=\"1.25\" stroke-dasharray=\"6 4\"";
                for k in 0..200 { let t = k as f64 / 200.0; busy.push(if *vertical { (px(*at), y0 + ph * t) } else { (left + pw * t, py(*at)) }) }
                if *vertical { d.line((px(*at), y0), (px(*at), y0 + ph), a) } else { d.line((left, py(*at)), (left + pw, py(*at)), a) }
            }
            Item::Raster { nx, ny, rect, v, lo, hi, diverging, levels, tint, cells } => {
                for dark in [false, true] {
                    if (dark && d.theme == Theme::Light) || (!dark && d.theme == Theme::Dark) { continue }
                    let img = raster(*nx, *ny, v, (*lo, *hi), *diverging, levels, tint, *cells, dark);
                    let (x, y) = (px(rect[0]), py(rect[3]));
                    let _ = write!(d.o, "<image class=\"{}\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,{}\"/>", if dark { "dk" } else { "lt" }, px(rect[1]) - x, py(rect[2]) - y, base64(&img));
                }
            }
            Item::Arrows { pts, cell: 0.0 } => for p in pts {
                let (x, y, dx, dy) = (px(p[0]), py(p[1]), p[2], -p[3]);
                let _ = write!(d.o, "<path d=\"M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z\" fill=\"var(--s0)\"/>", x + 6.0 * dx, y + 6.0 * dy, x - 4.0 * dx - 4.0 * dy, y - 4.0 * dy + 4.0 * dx, x - 4.0 * dx + 4.0 * dy, y - 4.0 * dy - 4.0 * dx);
            }
            Item::Arrows { pts, cell } => {
                for dark in [false, true] {
                    if (dark && d.theme == Theme::Light) || (!dark && d.theme == Theme::Dark) { continue }
                    let _ = write!(d.o, "<g class=\"{}\" fill=\"none\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\">", if dark { "dk" } else { "lt" });
                    for p in pts {
                        let (x, y) = (px(p[0]), py(p[1]));
                        let (dx, dy) = (p[2] * cell * 0.46, -p[3] * cell * 0.46);
                        let l = dx.hypot(dy).max(1e-9);
                        let (ux, uy, k) = (dx / l, dy / l, (0.42 * l).clamp(3.0, 7.0));
                        let (hx, hy) = (x + dx, y + dy);
                        let _ = write!(d.o, "<path d=\"M{:.1} {:.1}L{hx:.1} {hy:.1}M{:.1} {:.1}L{hx:.1} {hy:.1}L{:.1} {:.1}\" stroke=\"{}\"/>", x - dx, y - dy, hx - k * (ux + 0.55 * uy), hy - k * (uy - 0.55 * ux), hx - k * (ux - 0.55 * uy), hy - k * (uy + 0.55 * ux), paint(Paint::Scale(p[4]), dark));
                    }
                    d.o.push_str("</g>");
                }
            }
            Item::Bars { bars, horizontal, tell, .. } => {
                for (b, s, name) in bars {
                    let (a, z) = if *horizontal { (py(b[1]), py(b[0])) } else { (px(b[0]), px(b[1])) };
                    let (u, v) = if *horizontal { (px(b[2]), px(b[3])) } else { (py(b[2]), py(b[3])) };
                    let gap = if z - a > 4.0 { 1.0 } else { 0.0 };
                    let (a, z) = (a + gap, z - gap);
                    // rounded at the data end only
                    let r = 4.0f64.min((z - a) / 2.0).min((v - u).abs());
                    let s1 = if v > u { 1.0 } else { -1.0 };
                    let p = if *horizontal { format!("M{u:.1} {a:.1}H{:.1}Q{v:.1} {a:.1} {v:.1} {:.1}V{:.1}Q{v:.1} {z:.1} {:.1} {z:.1}H{u:.1}Z", v - s1 * r, a + r, z - r, v - s1 * r) } else { format!("M{a:.1} {u:.1}V{:.1}Q{a:.1} {v:.1} {:.1} {v:.1}H{:.1}Q{z:.1} {v:.1} {z:.1} {:.1}V{u:.1}Z", v - s1 * r, a + r, z - r, v - s1 * r) };
                    let _ = write!(d.o, "<path d=\"{p}\" fill=\"var(--s{})\"><title>{}</title></path>", s % 8, xml(name));
                    if *tell {
                        let t = ticks::number(b[3] - b[2], 6);
                        let up = v <= u;
                        if *horizontal { d.text(v + s1 * 5.0, (a + z) / 2.0 + 0.35 * em, if v < u { "end" } else { "start" }, "b", &t) } else { d.text((a + z) / 2.0, if up { v - 5.0 } else { v + 2.0 + em }, "middle", "b", &t) }
                    }
                }
            }
            Item::Text { at, text, anchor, paint: p, look } => {
                let a = ["end", "middle", "start"][(*anchor + 1) as usize];
                let (w, y) = (wide(text, look.px(0.0)), py(at[1]) + look.shift[1]);
                let l = px(at[0]) + look.shift[0] - w * (1 - *anchor) as f64 / 2.0;
                for k in 0..=(w / 6.0) as usize { for j in -1..=1 { busy.push((l + 6.0 * k as f64, y + 6.0 * j as f64)) } }
                let size = look.px((py(f.y.lo) - py(f.y.hi)) / (f.y.hi - f.y.lo));
                let _ = write!(d.o, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{a}\" style=\"fill:{};font-size:{size:.4}px\">{}</text>", px(at[0]) + look.shift[0], py(at[1]) + 0.36 * size + look.shift[1], paint(*p, false), xml(text));
            }
            // Drawn above, alone
            Item::Pie { .. } => {}
            Item::Arrow { style, path: p } => {
                let q = path(std::slice::from_ref(p), false, &mut busy);
                let _ = write!(d.o, "<path d=\"{q}\" fill=\"none\" {}/>", stroke(style));
                if let [.., a, b] = &p[..] {
                    let (x, y) = (px(b[0]), py(b[1]));
                    let (dx, dy) = (x - px(a[0]), y - py(a[1]));
                    let l = dx.hypot(dy).max(1e-9);
                    let (ux, uy, k) = (dx / l, dy / l, 7.0 + 2.0 * style.width);
                    let _ = write!(d.o, "<path d=\"M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z\" fill=\"{}\"/>", x + ux, y + uy, x - k * (ux + 0.42 * uy), y - k * (uy - 0.42 * ux), x - k * (ux - 0.42 * uy), y - k * (uy + 0.42 * ux), paint(style.paint, false));
                }
            }
        }
    }
    d.o.push_str("</g>");
    if f.axes && look.frame.contains(&true) {
        let a = line_attr(&look.lines[1], "axis");
        let (r, b) = (left + pw, y0 + ph);
        for (_, (p, q)) in [((left, b), (r, b)), ((left, y0), (left, b)), ((left, y0), (r, y0)), ((r, y0), (r, b))].into_iter().enumerate().filter(|(k, _)| look.frame[*k]) { d.line(p, q, &a) }
        if look.frame[0] { for t in tx.iter().filter(|t| t.at > f.x.lo && t.at < f.x.hi && f.x.names.is_empty()) { d.line((px(t.at), b), (px(t.at), b - if t.label.is_empty() { 3.0 } else { 5.0 }), &a) } }
        if look.frame[1] { for t in ty.iter().filter(|t| t.at > f.y.lo && t.at < f.y.hi && f.y.names.is_empty()) { d.line((left, py(t.at)), (left + if t.label.is_empty() { 3.0 } else { 5.0 }, py(t.at)), &a) } }
    }
    if o.features { marks(&mut d, f, (left, y0, pw, ph), &px, &py, &busy) }
    if let Some((lo, hi, div, levels, tint)) = bar {
        let (x, n) = (left + pw + 14.0, 48);
        let col = |t: f64, dark: bool| if !tint.is_empty() { tinted(t, &tint) } else if div { let m = lo.abs().max(hi.abs()); diverging((lo + (hi - lo) * t) / m, dark) } else { sequential(t, dark) };
        for dark in [false, true] {
            if (dark && d.theme == Theme::Light) || (!dark && d.theme == Theme::Dark) { continue }
            let _ = write!(d.o, "<g class=\"{}\">", if dark { "dk" } else { "lt" });
            let mut edges: Vec<f64> = if levels.is_empty() { (1..n).map(|i| i as f64 / n as f64).collect() } else { levels.iter().map(|l| (l - lo) / (hi - lo)).collect() };
            edges.insert(0, 0.0);
            edges.push(1.0);
            for e in edges.windows(2) {
                let _ = write!(d.o, "<rect x=\"{x:.1}\" y=\"{:.2}\" width=\"12\" height=\"{:.2}\" fill=\"{}\"/>", y0 + ph * (1.0 - e[1]), ph * (e[1] - e[0]) + 0.4, css(col(0.5 * (e[0] + e[1]), dark)));
            }
            d.o.push_str("</g>");
        }
        for t in ticks::linear(lo, hi, (ph / 44.0).max(2.0)) { let y = y0 + ph * (1.0 - (t.at - lo) / (hi - lo)); d.text(x + 18.0, y + 4.0, "start", "", &t.label) }
    }
    d.done()
}
/// Names that would touch are cut, so that none is missing. Nothing if all fit, or if there is so little room that some are
/// left out as numbers are.
fn shortened(t: &[Tick], px: &impl Fn(f64) -> f64, em: f64) -> Vec<Tick> {
    let room = t.windows(2).map(|w| px(w[1].at) - px(w[0].at)).fold(f64::INFINITY, f64::min) - 6.0;
    let touch = t.windows(2).any(|w| px(w[1].at) - 0.5 * wide(&w[1].label, em) < px(w[0].at) + 0.5 * wide(&w[0].label, em) + 6.0);
    if room < 3.5 * em || !touch { return vec![] }
    let cut = |s: &str| {
        let mut n = s.chars().count();
        let short = |n: usize| s.chars().take(n).chain(['…']).collect::<String>();
        if wide(s, em) <= room { return s.to_string() }
        while n > 1 && wide(&short(n), em) > room { n -= 1 }
        short(n)
    };
    t.iter().map(|t| Tick { at: t.at, label: cut(&t.label) }).collect()
}
/// A circle in parts, from the top and clockwise, with the names beside them. `area` is left, top, width and height.
fn pie(d: &mut Doc, parts: &[Part], hole: f64, area: (f64, f64, f64, f64)) {
    let em = d.em;
    let say = |p: &Part| parts_lines(p).iter().map(|t| wide(t, em)).fold(0.0, f64::max);
    let room = parts.iter().map(say).fold(0.0, f64::max).min(0.32 * area.2) + 18.0;
    let tall = |p: &Part| parts_lines(p).len() as f64 * (em + 2.0) + 2.0;
    // A name above or below the circle needs its whole height there
    let r = (area.2 / 2.0 - room).min(area.3 / 2.0 - 8.0 - parts.iter().map(tall).fold(0.0, f64::max)).max(20.0);
    let (cx, cy) = (area.0 + area.2 / 2.0, area.1 + area.3 / 2.0);
    let at = |t: f64, r: f64| (cx + r * (t * std::f64::consts::TAU).sin(), cy - r * (t * std::f64::consts::TAU).cos());
    let mut from = 0.0;
    let mut names: Vec<(bool, f64, f64, &Part)> = vec![];
    for p in parts {
        let to = from + p.share;
        let (a, b, big) = (at(from, r), at(to, r), (p.share > 0.5) as u8);
        let inner = if hole > 0.0 { let (c, e) = (at(to, r * hole), at(from, r * hole)); format!("L{:.1} {:.1}A{2:.1} {2:.1} 0 {big} 0 {3:.1} {4:.1}Z", c.0, c.1, r * hole, e.0, e.1) } else { format!("L{cx:.1} {cy:.1}Z") };
        let tip = xml(&parts_lines(p).join(": "));
        let fill = format!("fill=\"var(--s{})\" stroke=\"var(--bg)\" stroke-width=\"2\"", p.series % 8);
        if p.share > 0.999_999 { let _ = write!(d.o, "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" {fill}><title>{tip}</title></circle>"); }
        else { let _ = write!(d.o, "<path d=\"M{:.1} {:.1}A{r:.1} {r:.1} 0 {big} 1 {:.1} {:.1}{inner}\" {fill} stroke-linejoin=\"round\"><title>{tip}</title></path>", a.0, a.1, b.0, b.1); }
        let mid = if parts.len() == 1 { 0.25 } else { from + p.share / 2.0 };
        let q = at(mid, r + 8.0);
        names.push((mid <= 0.5, q.0, q.1 - 0.5 * tall(p) * (mid * std::f64::consts::TAU).cos(), p));
        from = to;
    }
    // On each side from top to bottom, moved apart where they would touch, and back up if the last one falls out
    for side in [true, false] {
        let mut v: Vec<_> = names.iter().filter(|n| n.0 == side).cloned().collect();
        v.sort_by(|a, b| a.2.total_cmp(&b.2));
        for k in 1..v.len() { let need = v[k - 1].2 + (tall(v[k - 1].3) + tall(v[k].3)) / 2.0; v[k].2 = v[k].2.max(need) }
        let mut low = area.1 + area.3;
        for n in v.iter_mut().rev() { n.2 = n.2.min(low - tall(n.3) / 2.0); low = n.2 - tall(n.3) / 2.0 }
        for (_, x, y, p) in v {
            // One that was moved stays outside of the circle, with that edge too which is nearest to the middle
            let out = ((r + 8.0).powi(2) - ((y - cy).abs() - 0.5 * tall(p)).max(0.0).powi(2)).max(0.0).sqrt();
            let x = if side { x.max(cx + out) } else { x.min(cx - out) };
            let l = parts_lines(p);
            for (k, t) in l.iter().enumerate() { d.text(x, y + 0.35 * em + (k as f64 - (l.len() - 1) as f64 / 2.0) * (em + 2.0), if side { "start" } else { "end" }, if k == 0 { "b" } else { "" }, t) }
        }
    }
}
fn parts_lines(p: &Part) -> Vec<&str> {
    [p.name.as_str(), p.text.as_str()].into_iter().filter(|t| !t.is_empty()).collect()
}
/// Dots for notable points, with labels where there is room.
fn marks(d: &mut Doc, f: &Scene2, area: (f64, f64, f64, f64), px: &impl Fn(f64) -> f64, py: &impl Fn(f64) -> f64, busy: &[(f64, f64)]) {
    let pts: Vec<&Feature> = f.features.iter().filter(|f| f.x.is_finite() && f.y.is_finite() && !matches!(f.kind, Kind::Jump | Kind::Hole | Kind::Edge | Kind::Pole)).collect();
    if pts.len() > 40 { return }
    let mut used: Vec<(f64, f64, f64, f64)> = vec![];
    let mut out: Vec<(f64, f64, String)> = vec![];
    for p in &pts {
        let (x, y) = (px(p.x), py(p.y));
        if x < area.0 - 1.0 || x > area.0 + area.2 + 1.0 || y < area.1 - 1.0 || y > area.1 + area.3 + 1.0 { continue }
        if out.iter().any(|q| (q.0 - x).hypot(q.1 - y) < 3.0) { continue }
        let _ = write!(d.o, "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"4\" fill=\"var(--{})\" stroke=\"var(--bg)\" stroke-width=\"2\"><title>{}</title></circle>", if matches!(p.kind, Kind::Crossing | Kind::Singular) { "ink".to_string() } else { format!("s{}", p.series % 8) }, xml(&p.text));
        out.push((x, y, format!("({}, {})", ticks::number(p.x, 3), ticks::number(p.y, 3))));
        used.push((x - 5.0, y - 5.0, x + 5.0, y + 5.0));
    }
    if out.len() > 14 { return }
    for (x, y, t) in out {
        let w = wide(&t, 12.0);
        let spots = [(x - w / 2.0, y - 24.0), (x - w / 2.0, y + 9.0), (x + 9.0, y - 7.0), (x - 9.0 - w, y - 7.0), (x + 7.0, y - 21.0), (x - 7.0 - w, y - 21.0), (x + 7.0, y + 7.0), (x - 7.0 - w, y + 7.0)];
        // first try to keep clear of the axis lines as well
        let axis = |r: &(f64, f64, f64, f64)| { let (zx, zy) = (px(0.0), py(0.0)); (zx > r.0 && zx < r.2) || (zy > r.1 && zy < r.3) };
        let fit = [true, false].into_iter().flat_map(|k| spots.into_iter().map(move |s| (k, s))).find(|&(strict, (a, b))| {
            let r = (a - 2.0, b, a + w + 2.0, b + 14.0);
            !(strict && axis(&r)) && r.0 >= area.0 && r.2 <= area.0 + area.2 && r.1 >= area.1 && r.3 <= area.1 + area.3
                && !used.iter().any(|u| r.0 < u.2 && u.0 < r.2 && r.1 < u.3 && u.1 < r.3)
                && !busy.iter().any(|p| p.0 > r.0 && p.0 < r.2 && p.1 > r.1 && p.1 < r.3)
        });
        if let Some((_, (a, b))) = fit {
            used.push((a - 2.0, b, a + w + 2.0, b + 14.0));
            d.text(a, b + 11.0, "start", "n", &t);
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn raster(nx: usize, ny: usize, v: &[f32], (lo, hi): (f64, f64), div: bool, levels: &[f64], tint: &[Rgb], cells: bool, dark: bool) -> Vec<u8> {
    // Squares are made larger here, so that a viewer that smooths pictures leaves them square
    let up = if cells { (600 / nx.max(ny)).clamp(1, 40) } else if levels.is_empty() { 1 } else { 4 };
    let (w, h) = (nx * up, ny * up);
    let m = lo.abs().max(hi.abs());
    let col = |x: f64| if !tint.is_empty() { tinted((x - lo) / (hi - lo), tint) } else if div { diverging(x / m, dark) } else { sequential((x - lo) / (hi - lo), dark) };
    let mut pal: Vec<Rgb> = vec![[0; 3]];
    if levels.is_empty() { pal.extend((0..200).map(|i| col(lo + (hi - lo) * (i as f64 + 0.5) / 200.0))) }
    else {
        let mut e = vec![lo];
        e.extend(levels);
        e.push(hi);
        pal.extend(e.windows(2).map(|e| col(0.5 * (e[0] + e[1]))));
    }
    let mut px = vec![0u8; w * h];
    for j in 0..h { for i in 0..w {
        let g = |k: usize, n: usize| { let t = ((k as f64 + 0.5) / up as f64 - 0.5).clamp(0.0, (n - 1) as f64); (t as usize, ((t as usize) + 1).min(n - 1), t.fract()) };
        let ((a, b, s), (c, e, t)) = (g(i, nx), g(j, ny));
        let at = |i: usize, j: usize| v[j * nx + i] as f64;
        let mut x = if cells { at(i / up, j / up) } else { at(a, c) * (1.0 - s) * (1.0 - t) + at(b, c) * s * (1.0 - t) + at(a, e) * (1.0 - s) * t + at(b, e) * s * t };
        if x.is_nan() { x = at(i / up, j / up) }
        if x.is_nan() { continue }
        let k = if levels.is_empty() { (((x - lo) / (hi - lo) * 200.0) as usize).min(199) } else { levels.iter().filter(|l| **l < x).count() };
        px[(h - 1 - j) * w + i] = k as u8 + 1;
    } }
    png::palette(w, h, &px, &pal)
}

// ---------- three dimensions ----------
/// Where the picture is seen from.
pub struct Camera {
    pub d: P3,
    r: P3,
    u: P3,
    far: f64,
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
impl Camera {
    pub fn new(from: P3) -> Camera {
        let d = unit(from);
        let r = unit([-d[1], d[0], 0.0]);
        let u = [d[1] * r[2] - d[2] * r[1], d[2] * r[0] - d[0] * r[2], d[0] * r[1] - d[1] * r[0]];
        Camera { d, r, u, far: 3.4 }
    }
    /// Screen x, screen y (up), depth towards the viewer.
    fn see(&self, p: P3) -> P3 {
        let z = dot(p, self.d);
        let k = self.far / (self.far - z);
        [dot(p, self.r) * k, dot(p, self.u) * k, z]
    }
}
pub fn solid(s: &Scene, f: &Scene3, o: &Options) -> String {
    let (w, h) = (o.width.clamp(160.0, 4000.0), o.height.clamp(120.0, 4000.0));
    let mut d = Doc::new(s, w, h, o);
    let top = d.head(&s.title, &f.legend, !f.surfaces.is_empty(), &|_| Dash::Solid, 14.0, w - 10.0);
    let cam = Camera::new([1.3, -2.4, 1.7]);
    let to = |p: P3| -> P3 { std::array::from_fn(|k| ((p[k] - f.lo[k]) / (f.hi[k] - f.lo[k]) - 0.5) * f.ratio[k]) };
    let corner = |i: usize| -> P3 { std::array::from_fn(|k| if i >> k & 1 == 1 { f.hi[k] } else { f.lo[k] }) };
    let mut b = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for i in 0..8 { let q = cam.see(to(corner(i))); b = [b[0].min(q[0]), b[1].max(q[0]), b[2].min(q[1]), b[3].max(q[1])] }
    let (mx, my) = if f.axes { (56.0, 34.0) } else { (14.0, 14.0) };
    let k = ((w - 2.0 * mx) / (b[1] - b[0])).min((h - top - 2.0 * my) / (b[3] - b[2]));
    let (cx, cy) = (w / 2.0 - k * 0.5 * (b[0] + b[1]), top + (h - top) / 2.0 + k * 0.5 * (b[2] + b[3]));
    let scr = |p: P3| { let q = cam.see(to(p)); (cx + k * q[0], cy - k * q[1], q[2]) };
    let pt = |p: P3| { let q = scr(p); (q.0, q.1) };
    if f.axes {
        // the three far walls with their grids
        let mut g = String::new();
        let mut e = String::new();
        let side: [bool; 3] = std::array::from_fn(|a| cam.d[a] < 0.0); // far wall at hi?
        let tk: Vec<Vec<Tick>> = (0..3).map(|a| ticks::linear(f.lo[a], f.hi[a], if a == 2 { 4.0 } else { 5.0 })).collect();
        for a in 0..3 {
            let (p, q) = ((a + 1) % 3, (a + 2) % 3);
            let fix = if side[a] { f.hi[a] } else { f.lo[a] };
            let mk = |x: f64, y: f64| { let mut v = [0.0; 3]; v[a] = fix; v[p] = x; v[q] = y; pt(v) };
            for (t, o, first) in [(&tk[p], q, true), (&tk[q], p, false)] {
                for t in t {
                    if t.at < f.lo[if first { p } else { q }] || t.at > f.hi[if first { p } else { q }] { continue }
                    let (u, v) = if first { (mk(t.at, f.lo[o]), mk(t.at, f.hi[o])) } else { (mk(f.lo[o], t.at), mk(f.hi[o], t.at)) };
                    let _ = write!(g, "M{:.1} {:.1}L{:.1} {:.1}", u.0, u.1, v.0, v.1);
                }
            }
            let c = [mk(f.lo[p], f.lo[q]), mk(f.hi[p], f.lo[q]), mk(f.hi[p], f.hi[q]), mk(f.lo[p], f.hi[q])];
            let _ = write!(e, "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z", c[0].0, c[0].1, c[1].0, c[1].1, c[2].0, c[2].1, c[3].0, c[3].1);
        }
        let _ = write!(d.o, "<path d=\"{g}\" fill=\"none\" stroke=\"var(--grid)\"/><path d=\"{e}\" fill=\"none\" stroke=\"var(--axis)\"/>");
        let mid = pt(std::array::from_fn(|a| 0.5 * (f.lo[a] + f.hi[a])));
        for a in 0..3 {
            // the outline edge parallel to this axis: lowest for x and y, leftmost for z
            let (p, q) = ((a + 1) % 3, (a + 2) % 3);
            let edge = (0..4).map(|i| { let mut v = [0.0; 3]; v[p] = if i & 1 == 1 { f.hi[p] } else { f.lo[p] }; v[q] = if i & 2 == 2 { f.hi[q] } else { f.lo[q] }; v[a] = 0.5 * (f.lo[a] + f.hi[a]); (v, pt(v)) })
                .max_by(|x, y| if a == 2 { y.1 .0.total_cmp(&x.1 .0) } else { x.1 .1.total_cmp(&y.1 .1) }).unwrap().0;
            let m = pt(edge);
            let (mut nx, mut ny) = if a == 2 { (-1.0, 0.0) } else { let (mut u, mut v) = (edge, edge); u[a] = f.lo[a]; v[a] = f.hi[a]; let (u, v) = (pt(u), pt(v)); let l = (v.0 - u.0).hypot(v.1 - u.1).max(1e-9); (-(v.1 - u.1) / l, (v.0 - u.0) / l) };
            if nx * (m.0 - mid.0) + ny * (m.1 - mid.1) < 0.0 { nx = -nx; ny = -ny }
            let anchor = if nx < -0.35 { "end" } else if nx > 0.35 { "start" } else { "middle" };
            let mut far = 0.0f64;
            for t in &tk[a] {
                if t.at < f.lo[a] || t.at > f.hi[a] { continue }
                let mut v = edge;
                v[a] = t.at;
                let c = pt(v);
                d.line(c, (c.0 + 4.0 * nx, c.1 + 4.0 * ny), "stroke=\"var(--axis)\"");
                d.text(c.0 + 9.0 * nx, c.1 + 9.0 * ny + 4.0 + 3.0 * ny, anchor, "", &t.label);
                far = far.max(wide(&t.label, 12.0));
            }
            let l = &f.labels[a];
            if !l.is_empty() { let z = if a == 2 { far + 16.0 } else { 26.0 }; d.text(m.0 + z * nx + if a == 2 { 0.0 } else { 6.0 * nx.signum() }, m.1 + z * ny + 6.0, if a == 2 { "end" } else { anchor }, "t", l) }
        }
    }
    let dark = o.theme == Theme::Dark;
    let hexed = |c: &str| { let n = u32::from_str_radix(c.get(1..).unwrap_or(""), 16).unwrap_or(0x808080); [(n >> 16) as u8, (n >> 8) as u8, n as u8] };
    let color = |p: &Paint| match p { Paint::Rgb(c) => *c, Paint::Series(i) => hexed(if dark { SERIES[i % 8].1 } else { SERIES[i % 8].0 }), _ => if dark { [239; 3] } else { [25; 3] } };
    if f.surfaces.is_empty() {
        // lines and dots stay crisp vectors, sorted from back to front
        enum Ink { Line((f64, f64), (f64, f64), String), Dot((f64, f64), String) }
        let mut ink: Vec<(f64, Ink)> = vec![];
        for (ps, c) in &f.curves {
            for p in ps { for q in p.windows(2) { let (a, b) = (scr(q[0]), scr(q[1])); ink.push((0.5 * (a.2 + b.2), Ink::Line((a.0, a.1), (b.0, b.1), paint(*c, dark)))) } }
        }
        for (ps, c) in &f.points { for p in ps { if p.iter().all(|x| x.is_finite()) { let a = scr(*p); ink.push((a.2 + 0.01, Ink::Dot((a.0, a.1), paint(*c, dark)))) } } }
        ink.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i) in ink {
            match i {
                Ink::Line(a, b, c) => d.line(a, b, &format!("stroke=\"{c}\" stroke-width=\"2.5\" stroke-linecap=\"round\"")),
                Ink::Dot(a, c) => { let _ = write!(d.o, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3.5\" fill=\"{c}\" stroke=\"var(--bg)\"/>", a.0, a.1); }
            }
        }
        return d.done();
    }
    // surfaces are painted with a depth buffer at four times the size, then averaged to twice
    let light = unit(std::array::from_fn(|a| 0.62 * cam.d[a] + 0.62 * cam.u[a] - 0.45 * cam.r[a]));
    let (x0, y0) = ((w * 0.5 + k * (b[0] - 0.5 * (b[0] + b[1])) - 6.0).floor().max(0.0), (cy - k * b[3] - 6.0).floor().max(0.0));
    let (iw, ih) = ((k * (b[1] - b[0]) + 12.0).ceil().min(w - x0), (k * (b[3] - b[2]) + 12.0).ceil().min(h - y0));
    let (out, sup) = if iw * ih < 700_000.0 { (2.0, 2) } else { (1.0, 2) };
    let q = out * sup as f64;
    let mut cv = Canvas::new((iw * q) as usize, (ih * q) as usize, light);
    let at = |p: P3| -> P3 { let r = scr(p); [(r.0 - x0) * q, (r.1 - y0) * q, r.2] };
    let tint = |h: f64| sequential(0.12 + 0.8 * h, true);
    let mut order: Vec<_> = f.surfaces.iter().collect();
    order.sort_by_key(|s| s.alpha < 1.0);
    let (solid, clear) = order.split_at(order.iter().take_while(|s| s.alpha >= 1.0).count());
    let verts = |m: &crate::mesh::Mesh, lines: [u32; 2]| -> Vec<Vert> {
        (0..m.pos.len()).map(|i| {
            let p = to(m.pos[i]);
            Vert {
                at: at(m.pos[i]),
                nor: std::array::from_fn(|a| m.nor[i][a] / f.ratio[a]),
                eye: std::array::from_fn(|a| cam.d[a] * cam.far - p[a]),
                h: (m.pos[i][2] - f.lo[2]) / (f.hi[2] - f.lo[2]),
                uv: std::array::from_fn(|a| m.uv[i][a] as f64 * lines[a].max(1) as f64),
            }
        }).collect()
    };
    let ink = |p: &Option<Paint>| match p { None => Ink::Height(&tint), Some(p) => Ink::Flat(color(p)) };
    for s in solid {
        let v = verts(&s.mesh, s.lines);
        for t in &s.mesh.tri { cv.triangle(t.map(|i| &v[i as usize]), &ink(&s.paint), s.lines.map(|n| n > 0), 0.7 * q, 1.0) }
    }
    // a nudge forward, so that a curve lying on a surface isn't swallowed by it
    let lift = |p: P3| { let mut r = at(p); r[2] += 0.012; r };
    for (ps, c) in &f.curves { for p in ps { for w in p.windows(2) { cv.line(lift(w[0]), lift(w[1]), 1.25 * q, color(c)) } } }
    let ring = if dark { [25; 3] } else { [255; 3] };
    for (ps, c) in &f.points {
        for p in ps.iter().filter(|p| p.iter().all(|x| x.is_finite())) { let a = lift(*p); cv.line(a, a, 4.0 * q, ring); cv.line(a, a, 3.0 * q, color(c)) }
    }
    let mut far: Vec<(f64, [Vert; 3], &crate::mesh::Surface)> = vec![];
    for s in clear {
        let v = verts(&s.mesh, s.lines);
        far.extend(s.mesh.tri.iter().map(|t| { let t = t.map(|i| v[i as usize]); (t.iter().map(|v| v.at[2]).sum(), t, *s) }));
    }
    far.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, t, s) in &far { cv.triangle([&t[0], &t[1], &t[2]], &ink(&s.paint), s.lines.map(|n| n > 0), 0.7 * q, s.alpha) }
    let (pw, ph, px) = cv.shrink(sup);
    let _ = write!(d.o, "<image x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,{}\"/>", pw as f64 / out, ph as f64 / out, base64(&if o.small { png::few(pw, ph, &px) } else { png::rgba(pw, ph, &px) }));
    d.done()
}
