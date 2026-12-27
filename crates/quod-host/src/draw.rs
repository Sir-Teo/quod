//! A picture as SVG, for doors that show one. This is the only place where a picture becomes markup: numbers are written by
//! the program, colours come from a closed list, and text is escaped.
use quod_area::draw::{mark, num, point, points, setting, Way, COLOURS};
use quod_area::Say;
use quod_expr::Expr;
use std::fmt::Write;

pub(crate) fn escaped(t: &str) -> String {
    t.chars().filter(|c| !c.is_control()).map(|c| match c { '&' => "&amp;".into(), '<' => "&lt;".into(), '>' => "&gt;".into(), '"' => "&quot;".into(), '\'' => "&#39;".into(), c => c.to_string() }).collect()
}
/// Tenths as a number: 15 is 1.5 and 3 is .3
fn short(v: i64) -> String {
    let t = format!("{}", v as f64 / 10.0);
    t.strip_prefix("0.").map_or(t.clone(), |r| format!(".{r}"))
}
fn told(e: &Expr, words: &dyn Fn(&Expr) -> String) -> Option<String> {
    Say::of(e).map(|s| s.text(words))
}
/// `None` if it is not a picture. `words` puts a value of a sentence into words. The colours are CSS variables, `--ink` and so on, so that light and dark pages work.
pub fn svg(e: &Expr, width: f64, words: &dyn Fn(&Expr) -> String) -> Option<String> {
    if !quod_area::draw::is(e) {
        return None;
    }
    let ([x0, x1], [y0, y1], sx, sy) = scale(e, width)?;
    let height = (y1 - y0) * sy;
    let at = |p: [f64; 2]| (8.0 + (p[0] - x0) * sx, 8.0 + (y1 - p[1]) * sy);
    let ink = |e: &Expr| COLOURS.iter().find(|c| e.as_str() == Some(**c)).copied().unwrap_or("ink");
    let path = |e: &Expr| -> Option<String> {
        let mut s = String::new();
        let all = points(e)?;
        // A coast has thousands of points: in tenths of a pixel, each from the one before, they take half the room
        if all.len() > 8 {
            let mut from = (0, 0);
            for (k, p) in all.into_iter().enumerate() {
                let (x, y) = at(p);
                let to = ((x * 10.0).round() as i64, (y * 10.0).round() as i64);
                let step = |v: i64| format!("{}{}", if v < 0 { "-" } else if k == 0 { "" } else { " " }, short(v.abs()));
                if k == 0 {
                    _ = write!(s, "M{}{}l", short(to.0), if to.1 < 0 { step(to.1) } else { format!(" {}", short(to.1)) });
                } else if to != from {
                    _ = write!(s, "{}{}", step(to.0 - from.0), step(to.1 - from.1));
                }
                from = to;
            }
            return Some(if s.ends_with('l') { s + "0 0" } else { s });
        }
        for (k, p) in all.into_iter().enumerate() {
            let (x, y) = at(p);
            _ = write!(s, "{}{x:.2} {y:.2}", if k == 0 { 'M' } else { 'L' });
        }
        Some(s)
    };
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.2} {:.2}\" role=\"img\">", width + 16.0, height + 16.0);
    if let Some(t) = setting(e, "say").or(setting(e, "title")).and_then(|e| told(e, words)) {
        _ = write!(s, "<title>{}</title>", escaped(&t));
    }
    if setting(e, "axes").is_some_and(|v| v.is_sym("True")) {
        let (ox, oy) = at([0f64.clamp(x0, x1), 0f64.clamp(y0, y1)]);
        _ = write!(s, "<path d=\"M8 {oy:.2}H{:.2}M{ox:.2} 8V{:.2}\" stroke=\"var(--dim)\"/>", width + 8.0, height + 8.0);
    }
    let shapes = e.args()[0].args();
    let mut done = 0;
    for (n, g) in shapes.iter().enumerate() {
        if n < done {
            continue;
        }
        let a = g.args();
        // A thousand dots of one size and colour are one line that has only round ends
        let alike = shapes[n..].iter().take_while(|d| d.args()[0].as_str() == Some("disc") && d.args()[2..4] == a[2..4] && mark(d, "say").is_none()).count();
        if alike > 7 {
            s.push_str("<path d=\"");
            for d in &shapes[n..n + alike] {
                let (x, y) = at(point(&d.args()[1])?);
                _ = write!(s, "M{x:.1} {y:.1}h0");
            }
            _ = write!(s, "\" fill=\"none\" stroke=\"var(--{})\" stroke-width=\"{:.2}\" stroke-linecap=\"round\"/>", ink(&a[3]), 2.0 * num(&a[2])? * sx);
            done = n + alike;
            continue;
        }
        // So are the coasts and borders of a map, of one width and colour
        let same = shapes[n..].iter().take_while(|d| d.args()[0].as_str() == Some("line") && d.args()[2..4] == a[2..4] && mark(d, "say").is_none()).count();
        if same > 7 {
            s.push_str("<path d=\"");
            for d in &shapes[n..n + same] {
                s += &path(&d.args()[1])?;
            }
            _ = write!(s, "\" fill=\"none\" stroke=\"var(--{})\" stroke-width=\"{:.2}\"/>", ink(&a[2]), num(&a[3])?);
            done = n + same;
            continue;
        }
        let about = mark(g, "say").and_then(|e| told(e, words));
        if let Some(t) = &about {
            _ = write!(s, "<g data-id=\"{}\"><title>{}</title>", escaped(mark(g, "id").and_then(Expr::as_str).unwrap_or("")), escaped(t));
        }
        match a[0].as_str()? {
            "line" => _ = write!(s, "<path d=\"{}\" fill=\"none\" stroke=\"var(--{})\" stroke-width=\"{:.2}\"/>", path(&a[1])?, ink(&a[2]), num(&a[3])?),
            "area" => _ = write!(s, "<path d=\"{}Z\" fill=\"var(--{})\"/>", path(&a[1])?, ink(&a[2])),
            "circle" => { let (x, y) = at(point(&a[1])?); _ = write!(s, "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"var(--{})\" stroke-width=\"{:.2}\"/>", num(&a[2])? * sx, ink(&a[3]), num(&a[4])?) }
            "disc" => { let (x, y) = at(point(&a[1])?); _ = write!(s, "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"var(--{})\"/>", num(&a[2])? * sx, ink(&a[3])) }
            // The points of a small picture are squares and no blur
            "image" => {
                let p = points(&a[1])?;
                let ((x, top), (right, y)) = (at([p[0][0], p[1][1]]), at([p[1][0], p[0][1]]));
                _ = write!(s, "<image x=\"{x:.2}\" y=\"{top:.2}\" width=\"{:.2}\" height=\"{:.2}\"{} href=\"data:image/png;base64,{}\"/>", right - x, y - top, if p[1][0] - p[0][0] <= 100.0 { " image-rendering=\"pixelated\"" } else { "" }, a[2].as_str()?);
            }
            _ => { let (x, y) = at(point(&a[1])?); _ = write!(s, "<text x=\"{x:.2}\" y=\"{y:.2}\" fill=\"var(--{})\" text-anchor=\"{}\">{}</text>", ink(&a[3]), ["end", "middle", "start"][(a[4].as_i64()? + 1) as usize], escaped(a[2].as_str()?)) }
        }
        if about.is_some() {
            s.push_str("</g>");
        }
    }
    for (k, h) in e.args()[2].args().iter().enumerate().filter(|(_, h)| !matches!(Way::of(&h.args()[1]), Some(Way::Slider(..)))) {
        let (x, y) = at(point(&h.args()[0])?);
        // The large circle that nobody sees is what a finger can hit
        let bare = mark(h, "bare").is_some();
        let (class, r, look) = if bare { ("handle bare", 16, "fill=\"transparent\" stroke=\"none\"") } else { ("handle", 7, "fill=\"var(--ground)\" stroke=\"var(--series1)\"") };
        _ = write!(s, "<g class=\"{class}\" data-handle=\"{k}\"");
        if let Some([p, q]) = quod_area::draw::step(h) {
            let one = p as f64 / q as f64;
            // In a plane the keys go so far. On a line or a curve they go to the places of the next number and of the one before
            match beside(h, one) {
                Some(b) => for (name, p) in ["prev", "next"].iter().zip(b) { let (x, y) = at(p); _ = write!(s, " data-{name}=\"{x:.2} {y:.2}\""); },
                None => _ = write!(s, " data-step=\"{:.2}\"", one * sx.min(sy)),
            }
        }
        _ = write!(s, "><title>{}</title><circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"30\" fill=\"transparent\"/><circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{r}\" {look} stroke-width=\"2\"/></g>", escaped(&mark(h, "say").and_then(|e| told(e, words)).unwrap_or("A point that can be moved".into())));
    }
    Some(s + "</svg>")
}
/// The colours of a file that stands alone, those of the light page, in the order of [`COLOURS`].
const PAPER: [&str; 18] = ["#191919", "#5f5f5f", "#f4f5f5", "#ffffff", "#006c10", "#b3261e", "#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17", "#6a4ce2", "#ec4647", "#c8def7", "#bfede4", "#fce9bf", "#fcdccb"];
/// The picture as an SVG file: with colours of its own instead of those of a page, and without places to drag.
pub fn file(e: &Expr, words: &dyn Fn(&Expr) -> String) -> Option<String> {
    let [marks, about, _] = e.args_of("Drawing")? else { return None };
    let own: String = COLOURS.iter().zip(PAPER).map(|(n, c)| format!("--{n}:{c};")).collect();
    let style = format!("<style>:root{{{own}}}text{{font:15px serif}}</style>");
    let s = svg(&Expr::call("Drawing", vec![marks.clone(), about.clone(), Expr::list(vec![])]), 400.0, words)?;
    Some(s.replacen('>', &format!(">{style}"), 1))
}
/// The sentence for whoever cannot see the picture.
pub fn said(e: &Expr, words: &dyn Fn(&Expr) -> String) -> String {
    setting(e, "say").or(setting(e, "title")).and_then(|e| told(e, words)).unwrap_or("A picture".into())
}
pub struct Slider {
    /// The number of its handle.
    pub handle: usize,
    pub name: String,
    pub value: f64,
    pub range: [f64; 2],
    /// How far one press of a key goes, if the number keeps to a grid.
    pub step: Option<f64>,
}
/// What is changed beside the picture. The other handles are in the markup.
pub fn sliders(e: &Expr) -> Vec<Slider> {
    let one = |(handle, h): (usize, &Expr)| match Way::of(h.args().get(1)?)? {
        Way::Slider(name, range) => Some(Slider { handle, name, value: point(&h.args()[0])?[0], range, step: quod_area::draw::step(h).map(|s| s[0] as f64 / s[1] as f64) }),
        _ => None,
    };
    e.args().get(2).map_or(vec![], |h| h.args().iter().enumerate().filter_map(one).collect())
}
/// What handle `k` is pulled to: the place in the units of the picture that has these coordinates in the markup of [`svg`],
/// or for a slider the number itself.
pub fn place(e: &Expr, k: usize, width: f64, at: [f64; 2]) -> Option<[f64; 2]> {
    if sliders(e).iter().any(|s| s.handle == k) {
        return Some(at);
    }
    let ([x0, x1], [y0, y1], sx, sy) = scale(e, width)?;
    let p = [x0 + (at[0] - 8.0) / sx, y1 - (at[1] - 8.0) / sy];
    (p.iter().all(|x| x.is_finite()) && x1 > x0 && y1 > y0).then_some(p)
}
type Scale = ([f64; 2], [f64; 2], f64, f64);
/// Both ranges, and how large a unit is drawn.
fn scale(e: &Expr, width: f64) -> Option<Scale> {
    let r = points(setting(e, "range")?)?;
    let ([x0, x1], [y0, y1]) = (*r.first()?, *r.get(1)?);
    let sx = width / (x1 - x0);
    Some(([x0, x1], [y0, y1], sx, if setting(e, "stretch").is_some_and(|v| v.is_sym("True")) { 0.62 * width / (y1 - y0) } else { sx }))
}
/// Handle `k` pulled to the place `to`, in the units of the picture: what the program is to change, as a list of rules. The
/// place counts as the nearest one that the handle can have, and its numbers are rounded to its step, or to a thousandth of
/// their range, so that what stands in the notebook is a number that a person can read.
pub fn pulled(e: &Expr, k: usize, to: [f64; 2]) -> Option<Expr> {
    let h = e.args_of("Drawing")?.get(2)?.args().get(k)?.args();
    let round = |x: f64, r: [f64; 2]| {
        let places = (3.0 - (r[1] - r[0]).log10().floor()).clamp(0.0, 12.0) as i32;
        let ten = 10i64.pow(places as u32);
        Expr::frac((x.clamp(r[0], r[1]) * ten as f64).round() as i64, ten)
    };
    // The nearest multiple of the step that is still inside
    let step = h.get(3).and(quod_area::draw::step(&e.args()[2].args()[k]));
    let round = |x: f64, r: [f64; 2]| match step {
        Some([p, q]) => {
            let one = p as f64 / q as f64;
            let n = (x / one).round().clamp((r[0] / one - 1e-9).ceil(), (r[1] / one + 1e-9).floor());
            if n.is_finite() && n.abs() < 1e12 { Expr::frac(n as i64 * p, q) } else { round(x, r) }
        }
        None => round(x, r),
    };
    let along = |p: &[[f64; 2]], r: [f64; 2]| round(r[0] + part(p, to) * (r[1] - r[0]), r);
    let v = match Way::of(&h[1])? {
        Way::Line(p, r) => vec![along(&p, r)],
        Way::Path(p, r) => vec![along(&p, r)],
        Way::Slider(_, r) => vec![round(to[0], r)],
        Way::Plane([x, y]) => vec![round(to[0], x), round(to[1], y)],
    };
    Some(Expr::apply(h[2].clone(), v))
}
/// The places on a line or a curve one step before and behind the one where the handle stands, `None` for one in a plane. A
/// curve that closes has no end.
fn beside(h: &Expr, one: f64) -> Option<[[f64; 2]; 2]> {
    let (p, r) = match Way::of(&h.args()[1])? { Way::Line(p, r) => (p.to_vec(), r), Way::Path(p, r) => (p, r), _ => return None };
    let v = r[0] + part(&p, point(&h.args()[0])?) * (r[1] - r[0]);
    let round = p.first() == p.last();
    Some([-one, one].map(|d| {
        let to = if round { r[0] + (v + d - r[0]).rem_euclid(r[1] - r[0]) } else { (v + d).clamp(r[0], r[1]) };
        along(&p, (to - r[0]) / (r[1] - r[0]))
    }))
}
/// The place that is this part of the way along these lines.
fn along(p: &[[f64; 2]], part: f64) -> [f64; 2] {
    let long = |w: &[[f64; 2]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
    let mut left = part * p.windows(2).map(long).sum::<f64>();
    for w in p.windows(2) {
        let l = long(w);
        if left <= l && l > 0.0 { return [0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * left / l) }
        left -= l;
    }
    p.last().copied().unwrap_or_default()
}
/// How far along these lines the nearest place to `to` is, as a part of the whole length.
fn part(p: &[[f64; 2]], to: [f64; 2]) -> f64 {
    let (mut gone, mut best) = (0.0, (f64::INFINITY, 0.0));
    for w in p.windows(2) {
        let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
        let long = d[0].hypot(d[1]);
        let t = if long > 0.0 { (((to[0] - w[0][0]) * d[0] + (to[1] - w[0][1]) * d[1]) / (long * long)).clamp(0.0, 1.0) } else { 0.0 };
        let off = (to[0] - w[0][0] - t * d[0]).hypot(to[1] - w[0][1] - t * d[1]);
        if off < best.0 {
            best = (off, gone + t * long);
        }
        gone += long;
    }
    if gone > 0.0 { best.1 / gone } else { 0.0 }
}
/// The question whose page tells everything about what the picture shows now, if the area names one: `"about" -> Hold[...]`.
pub fn about(rules: &Expr) -> Option<&Expr> {
    held(rules, "about")
}
fn held<'e>(rules: &'e Expr, name: &str) -> Option<&'e Expr> {
    rules.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(name))?[1].args_of("Hold")?.first()
}
/// The call that draws the picture again after a change: `"#"` is its first argument, `"#2"` the second and so on, and a
/// name is one of its options. `"about"` is no part of it: see [`about`]. `"call" -> Hold[...]` names the call that all of this
/// is meant for, where a picture was asked for with a call that only hands it on. `None` if the rules name nothing to change.
pub fn redraw(call: &Expr, rules: &Expr) -> Option<Expr> {
    let own = held(rules, "call");
    let call = own.unwrap_or(call);
    let (mut a, mut changed) = (call.args().to_vec(), own.is_some());
    for r in rules.args().iter().filter_map(|r| r.args_of("Rule")) {
        match r[0].as_str()?.strip_prefix('#') {
            Some(k) => {
                *a.get_mut(if k.is_empty() { 0 } else { k.parse::<usize>().ok()?.checked_sub(1)? })? = r[1].clone();
                changed = true;
            }
            None if matches!(r[0].as_str(), Some("about" | "call")) => {}
            None => {
                let option = Expr::call("Rule", vec![Expr::sym(r[0].as_str()?), r[1].clone()]);
                match a.iter_mut().find(|x| x.args_of("Rule").is_some_and(|x| x[0] == option.args()[0])) { Some(x) => *x = option, None => a.push(option) }
                changed = true;
            }
        }
    }
    changed.then(|| Expr::apply(call.head().clone(), a))
}
