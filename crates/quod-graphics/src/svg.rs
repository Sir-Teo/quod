//! Static SVG: flat pictures directly, solid ones by projection, with surfaces painted by `soft`.
use crate::color::{css, diverging, sequential, Rgb, SERIES};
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
}
impl Default for Options {
    fn default() -> Options {
        Options { width: 720.0, height: 460.0, theme: Theme::Auto, features: true, id: "qg".into() }
    }
}
const LIGHT: &str = "--bg:#ffffff;--ink:#191919;--dim:#5f5f5f;--grid:#e7e7e7;--axis:#a8a8a8";
const DARK: &str = "--bg:#191919;--ink:#efefef;--dim:#a3a3a3;--grid:#303030;--axis:#6a6a6a";

pub fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
fn wide(s: &str, size: f64) -> f64 {
    s.chars().map(|c| match c { 'i' | 'l' | '.' | ',' | '\'' | 'j' | '|' | ' ' | '(' | ')' => 0.31, 'm' | 'w' | 'M' | 'W' => 0.88, '⁰'..='⁹' | '¹' | '²' | '³' | '⁻' => 0.38, c if c.is_uppercase() => 0.68, _ => 0.56 }).sum::<f64>() * size
}
fn paint(p: Paint, dark: bool) -> String {
    match p {
        Paint::Series(i) => format!("var(--s{})", i % 8),
        Paint::Ink => "var(--ink)".into(),
        Paint::Dim => "var(--dim)".into(),
        Paint::Surface => "var(--bg)".into(),
        Paint::Rgb(c) => css(c),
        Paint::Scale(t) => css(sequential(if dark { 0.25 + 0.75 * t } else { 0.2 + 0.8 * t }, dark)),
    }
}
struct Doc {
    o: String,
    id: String,
    theme: Theme,
}
impl Doc {
    fn new(s: &Scene, w: f64, h: f64, o: &Options) -> Doc {
        let id: String = o.id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
        let vars = |dark: bool| format!("{};{}", if dark { DARK } else { LIGHT }, SERIES.iter().enumerate().map(|(i, c)| format!("--s{i}:{}", if dark { c.1 } else { c.0 })).collect::<Vec<_>>().join(";"));
        let mut d = Doc { o: String::new(), id, theme: o.theme };
        let what = if s.title.is_empty() { s.source.as_str() } else { s.title.as_str() };
        let _ = write!(d.o, "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"{}\" viewBox=\"0 0 {w:.0} {h:.0}\" width=\"{w:.0}\" height=\"{h:.0}\" role=\"img\"><title>{}</title><desc>{}</desc><style>", d.id, xml(if what.is_empty() { "Graph" } else { what }), xml(&std::iter::once(s.status.reason.clone()).chain(s.table()).take(40).collect::<Vec<_>>().join(". ")));
        let _ = write!(d.o, ".{}{{{};background:var(--bg)}}", d.id, vars(o.theme == Theme::Dark));
        if o.theme == Theme::Auto { let _ = write!(d.o, "@media(prefers-color-scheme:dark){{.{}{{{}}}.{0} .lt{{display:none}}}}@media not (prefers-color-scheme:dark){{.{0} .dk{{display:none}}}}", d.id, vars(true)); }
        let _ = write!(d.o, ".{} text{{font:12px system-ui,-apple-system,'Segoe UI',Roboto,sans-serif;fill:var(--dim);font-variant-numeric:tabular-nums}}.{0} .t{{fill:var(--ink);font-size:14px;font-weight:600}}.{0} .n{{fill:var(--ink);paint-order:stroke;stroke:var(--bg);stroke-width:3px;stroke-linejoin:round}}</style>", d.id);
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
    fn head(&mut self, title: &str, legend: &[(usize, String)], fill: bool, left: f64, w: f64) -> f64 {
        let mut y = 10.0;
        if !title.is_empty() { self.text(left, y + 13.0, "start", "t", title); y += 26.0 }
        if legend.len() > 1 {
            let mut x = left;
            for (i, n) in legend {
                let l = wide(n, 12.0) + 42.0;
                if x + l > w && x > left { x = left; y += 19.0 }
                let c = format!("var(--s{})", i % 8);
                if fill { let _ = write!(self.o, "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"12\" height=\"12\" rx=\"3\" fill=\"{c}\"/>", y + 1.0); }
                else { self.line((x, y + 7.0), (x + 16.0, y + 7.0), &format!("stroke=\"{c}\" stroke-width=\"3\" stroke-linecap=\"round\"")) }
                self.text(x + 22.0, y + 11.0, "start", "", n);
                x += l;
            }
            y += 24.0;
        }
        y
    }
    fn done(mut self) -> String {
        self.o.push_str("</svg>");
        self.o
    }
}
fn ticks_for(a: &AxisSpec, px: f64, each: f64) -> Vec<Tick> {
    if !a.names.is_empty() { return a.names.iter().map(|(x, n)| Tick { at: *x, label: n.clone() }).collect() }
    let n = (px / each).max(2.0);
    if a.log { ticks::log(a.lo, a.hi, n) } else if a.pi { ticks::pi(a.lo, a.hi, n) } else { ticks::linear(a.lo, a.hi, n) }
}

pub fn flat(s: &Scene, f: &Scene2, o: &Options) -> String {
    let (w, h) = (o.width.clamp(160.0, 4000.0), o.height.clamp(120.0, 4000.0));
    let mut d = Doc::new(s, w, h, o);
    let bar = f.items.iter().find_map(|i| if let Item::Raster { lo, hi, diverging, levels, .. } = i { Some((*lo, *hi, *diverging, levels.clone())) } else { None });
    let right = if bar.is_some() { 78.0 } else { 16.0 };
    let filled = f.items.iter().any(|i| matches!(i, Item::Bars { .. })) || !f.items.iter().any(|i| matches!(i, Item::Lines { .. }));
    let probe = if f.axes { ticks_for(&f.y, h - 60.0, 44.0) } else { vec![] };
    let mut left = if f.axes { probe.iter().map(|t| wide(&t.label, 12.0)).fold(0.0, f64::max).min(w * 0.35) + 16.0 } else { 10.0 };
    let top = d.head(&s.title, &f.legend, filled, left, w - 10.0) + if f.axes && !f.y.label.is_empty() { 16.0 } else { 0.0 };
    let bottom = if f.axes { 26.0 + if f.x.label.is_empty() { 0.0 } else { 16.0 } } else { 10.0 };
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
    let ax = Axis { lo: f.x.lo, hi: f.x.hi, log: f.x.log, px: pw };
    let ay = Axis { lo: f.y.lo, hi: f.y.hi, log: f.y.log, px: ph };
    let far = 1e5;
    let px = |v: f64| left + ax.pos(v).clamp(-far, far);
    let py = |v: f64| y0 + ph - ay.pos(v).clamp(-far, far);
    let clip = format!("{}-c", d.id);
    let _ = write!(d.o, "<clipPath id=\"{clip}\"><rect x=\"{left:.1}\" y=\"{y0:.1}\" width=\"{pw:.1}\" height=\"{ph:.1}\"/></clipPath>");
    let (tx, ty) = if f.axes { (ticks_for(&f.x, pw, if f.x.pi { 62.0 } else { 74.0 }), ticks_for(&f.y, ph, 44.0)) } else { (vec![], vec![]) };
    let grid = bar.is_none();
    if f.axes {
        if grid {
            let mut p = String::new();
            for t in tx.iter().filter(|t| f.x.names.is_empty() && !t.label.is_empty() && t.at >= f.x.lo && t.at <= f.x.hi) { let _ = write!(p, "M{:.1} {:.1}V{:.1}", px(t.at), y0, y0 + ph); }
            for t in ty.iter().filter(|t| f.y.names.is_empty() && !t.label.is_empty() && t.at >= f.y.lo && t.at <= f.y.hi) { let _ = write!(p, "M{:.1} {:.1}H{:.1}", left, py(t.at), left + pw); }
            let _ = write!(d.o, "<path d=\"{p}\" stroke=\"var(--grid)\" fill=\"none\"/>");
        }
        // numbers, dropping any that would touch
        let mut end = f64::NEG_INFINITY;
        for t in &tx {
            let x = px(t.at);
            if x < left - 0.5 || x > left + pw + 0.5 || t.label.is_empty() { continue }
            let l = wide(&t.label, 12.0);
            if x - l / 2.0 < end + 6.0 { continue }
            end = x + l / 2.0;
            d.text(x, y0 + ph + 17.0, "middle", "", &t.label);
        }
        for t in &ty {
            let y = py(t.at);
            if y < y0 - 0.5 || y > y0 + ph + 0.5 || t.label.is_empty() { continue }
            d.text(left - 7.0, y + 4.0, "end", "", &t.label);
        }
        if !f.x.label.is_empty() { d.text(left + pw, y0 + ph + 33.0, "end", "", &f.x.label) }
        if !f.y.label.is_empty() { d.text(left - 7.0, y0 - 7.0, "start", "", &f.y.label) }
    }
    let _ = write!(d.o, "<g clip-path=\"url(#{clip})\">");
    let mut busy: Vec<(f64, f64)> = vec![];
    let zero = |d: &mut Doc| if f.axes && grid {
        let a = "stroke=\"var(--axis)\"";
        if !f.y.log && f.y.lo <= 0.0 && f.y.hi >= 0.0 && f.y.names.is_empty() { d.line((left, py(0.0)), (left + pw, py(0.0)), a) }
        if !f.x.log && f.x.lo <= 0.0 && f.x.hi >= 0.0 && f.x.names.is_empty() { d.line((px(0.0), y0), (px(0.0), y0 + ph), a) }
    };
    zero(&mut d);
    let path = |ps: &[Vec<P2>], close: bool, busy: &mut Vec<(f64, f64)>| {
        let mut o = String::new();
        for p in ps {
            let mut last = (f64::NAN, f64::NAN);
            for (i, q) in p.iter().enumerate() {
                let c = (px(q[0]), py(q[1]));
                if i > 0 && i + 1 < p.len() && (c.0 - last.0).abs() < 0.05 && (c.1 - last.1).abs() < 0.05 { continue }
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
    let stroke = |s: &Style| format!("stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"{}\"{}{}", paint(s.paint, false), s.width, if s.dash { "butt" } else { "round" }, if s.dash { " stroke-dasharray=\"6 5\"" } else { "" }, if s.alpha < 1.0 { format!(" stroke-opacity=\"{}\"", s.alpha) } else { String::new() });
    let mut hatch = false;
    for it in &f.items {
        match it {
            Item::Lines { style, paths } => { let p = path(paths, false, &mut busy); if !p.is_empty() { let _ = write!(d.o, "<path d=\"{p}\" fill=\"none\" {}/>", stroke(style)); } }
            Item::Area { style, loops } => { let p = path(loops, true, &mut busy); if !p.is_empty() { let _ = write!(d.o, "<path d=\"{p}\" fill=\"{}\" fill-opacity=\"{}\" fill-rule=\"evenodd\"/>", paint(style.paint, false), style.alpha); } }
            Item::Dots { style, pts, open, size, .. } => {
                if !open && *size < 3.0 {
                    // a big cloud is one path of round dots, at most one for every pixel
                    let (mut seen, mut p) = (std::collections::HashSet::new(), String::new());
                    for q in pts {
                        let (x, y) = (px(q[0]), py(q[1]));
                        if x.abs() < 1e5 && y.abs() < 1e5 && seen.insert((x.round() as i32, y.round() as i32)) { let _ = write!(p, "M{x:.1} {y:.1}h0"); busy.push((x, y)) }
                    }
                    let _ = write!(d.o, "<path d=\"{p}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>", paint(style.paint, false), 2.0 * size);
                    continue;
                }
                for p in pts {
                    let (x, y) = (px(p[0]), py(p[1]));
                    let c = paint(style.paint, false);
                    let a = if *open { format!("fill=\"var(--bg)\" stroke=\"{c}\" stroke-width=\"2\"") } else { format!("fill=\"{c}\" stroke=\"var(--bg)\" stroke-width=\"1.5\"") };
                    let _ = write!(d.o, "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{size}\" {a}/>");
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
            Item::Raster { nx, ny, rect, v, lo, hi, diverging, levels } => {
                for dark in [false, true] {
                    if (dark && d.theme == Theme::Light) || (!dark && d.theme == Theme::Dark) { continue }
                    let img = raster(*nx, *ny, v, *lo, *hi, *diverging, levels, dark);
                    let (x, y) = (px(rect[0]), py(rect[3]));
                    let _ = write!(d.o, "<image class=\"{}\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,{}\"/>", if dark { "dk" } else { "lt" }, px(rect[1]) - x, py(rect[2]) - y, base64(&img));
                }
            }
            Item::Arrows { pts, cell } => {
                for p in pts {
                    let (x, y) = (px(p[0]), py(p[1]));
                    if *cell == 0.0 {
                        let (dx, dy) = (p[2], -p[3]);
                        let _ = write!(d.o, "<path d=\"M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z\" fill=\"var(--s0)\"/>", x + 6.0 * dx, y + 6.0 * dy, x - 4.0 * dx - 4.0 * dy, y - 4.0 * dy + 4.0 * dx, x - 4.0 * dx + 4.0 * dy, y - 4.0 * dy - 4.0 * dx);
                        continue;
                    }
                    let (dx, dy) = (p[2] * cell * 0.46, -p[3] * cell * 0.46);
                    let l = dx.hypot(dy).max(1e-9);
                    let (ux, uy, k) = (dx / l, dy / l, (0.42 * l).clamp(3.0, 7.0));
                    for dark in [false, true] {
                        if (dark && d.theme == Theme::Light) || (!dark && d.theme == Theme::Dark) { continue }
                        let c = paint(Paint::Scale(p[4]), dark);
                        let (hx, hy) = (x + dx, y + dy);
                        let _ = write!(d.o, "<path class=\"{}\" d=\"M{:.1} {:.1}L{hx:.1} {hy:.1}M{:.1} {:.1}L{hx:.1} {hy:.1}L{:.1} {:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>", if dark { "dk" } else { "lt" }, x - dx, y - dy, hx - k * (ux + 0.55 * uy), hy - k * (uy - 0.55 * ux), hx - k * (ux - 0.55 * uy), hy - k * (uy + 0.55 * ux));
                    }
                }
            }
            Item::Bars { bars, horizontal, .. } => {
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
                }
            }
            Item::Text { at, text, anchor, paint: p } => {
                let a = ["end", "middle", "start"][(*anchor + 1) as usize];
                let _ = write!(d.o, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{a}\" style=\"fill:{};font-size:14px\">{}</text>", px(at[0]), py(at[1]) + 5.0, paint(*p, false), xml(text));
            }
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
    if o.features { marks(&mut d, f, (left, y0, pw, ph), &px, &py, &busy) }
    if let Some((lo, hi, div, levels)) = bar {
        let (x, n) = (left + pw + 14.0, 48);
        let col = |t: f64, dark: bool| if div { let m = lo.abs().max(hi.abs()); diverging((lo + (hi - lo) * t) / m, dark) } else { sequential(t, dark) };
        for dark in [false, true] {
            if (dark && o.theme == Theme::Light) || (!dark && o.theme == Theme::Dark) { continue }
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
fn raster(nx: usize, ny: usize, v: &[f32], lo: f64, hi: f64, div: bool, levels: &[f64], dark: bool) -> Vec<u8> {
    let up = if levels.is_empty() { 1 } else { 4 };
    let (w, h) = (nx * up, ny * up);
    let m = lo.abs().max(hi.abs());
    let col = |x: f64| if div { diverging(x / m, dark) } else { sequential((x - lo) / (hi - lo), dark) };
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
        let mut x = at(a, c) * (1.0 - s) * (1.0 - t) + at(b, c) * s * (1.0 - t) + at(a, e) * (1.0 - s) * t + at(b, e) * s * t;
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
    let top = d.head(&s.title, &f.legend, !f.surfaces.is_empty(), 14.0, w - 10.0);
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
    let _ = write!(d.o, "<image x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,{}\"/>", pw as f64 / out, ph as f64 / out, base64(&png::rgba(pw, ph, &px)));
    d.done()
}
