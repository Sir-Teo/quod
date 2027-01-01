//! What stands for a colour: `RGBColor["#ff8800"]`, `Red`, "navy", "hsl(210, 50%, 40%)", and the names that people use.
use quod_area::draw::num;
use quod_expr::Expr;
use crate::space;

/// Red, green and blue from 0 to 1, as a screen takes them.
pub type Rgb = [f64; 3];
static WEB: &str = include_str!("../data/names.txt");
static SURVEY: &str = include_str!("../data/survey.txt");
fn rows(t: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    t.lines().filter_map(|l| l.split_once('\t'))
}
/// The names of CSS, and behind them those of a survey among many thousand people.
pub fn names(web: bool) -> impl Iterator<Item = (&'static str, Rgb)> {
    rows(if web { WEB } else { SURVEY }).filter_map(|(n, h)| Some((n, hex(h)?)))
}
/// For the index: a text without one of these is none of this kind.
pub fn called_so(f: &mut dyn FnMut(&str)) {
    names(true).chain(names(false)).for_each(|n| { let n = plain(n.0); f(&n); f(&n.replace("gray", "grey")) })
}
/// The colours of the language, as the Wolfram Language documents them.
const SYMBOLS: &[(&str, Rgb)] = &[("Red", [1., 0., 0.]), ("Green", [0., 1., 0.]), ("Blue", [0., 0., 1.]), ("Black", [0.; 3]), ("White", [1.; 3]), ("Gray", [0.5; 3]), ("Cyan", [0., 1., 1.]), ("Magenta", [1., 0., 1.]), ("Yellow", [1., 1., 0.]), ("Brown", [0.6, 0.4, 0.2]), ("Orange", [1., 0.5, 0.]), ("Pink", [1., 0.5, 0.5]), ("Purple", [0.5, 0., 0.5]),
    ("LightRed", [1., 0.85, 0.85]), ("LightGreen", [0.88, 1., 0.88]), ("LightBlue", [0.87, 0.94, 1.]), ("LightGray", [0.85; 3]), ("LightCyan", [0.9, 1., 1.]), ("LightMagenta", [1., 0.9, 1.]), ("LightYellow", [1., 1., 0.85]), ("LightBrown", [0.94, 0.91, 0.88]), ("LightOrange", [1., 0.9, 0.8]), ("LightPink", [1., 0.925, 0.925]), ("LightPurple", [0.94, 0.88, 0.94])];

fn hex(t: &str) -> Option<Rgb> {
    let t = if t.len() == 3 { t.chars().flat_map(|c| [c, c]).collect() } else { t.to_string() };
    if t.len() != 6 || !t.bytes().all(|c| c.is_ascii_hexdigit()) { return None }
    let n = u32::from_str_radix(&t, 16).ok()?;
    Some([n >> 16, n >> 8 & 255, n & 255].map(|x| x as f64 / 255.0))
}
/// `50%`, `210°`, `0.5`: the number, and whether it is in per cent.
fn figure(t: &str) -> Option<(f64, bool)> {
    let p = t.ends_with('%');
    let n: f64 = t.trim_end_matches(['%', '°']).trim_end_matches("deg").parse().ok()?;
    n.is_finite().then_some((n, p))
}
/// `name(1, 2, 3)` or the same without brackets, with every kind of sign between the numbers.
fn called(t: &str) -> Option<(&str, Vec<(f64, bool)>)> {
    let end = t.find(|c: char| !c.is_ascii_alphabetic())?;
    let (name, rest) = t.split_at(end);
    let rest = rest.trim().trim_start_matches([':', '=']).trim();
    let rest = rest.strip_prefix('(').map_or(Some(rest), |r| r.strip_suffix(')'))?;
    Some((name, rest.split([',', ' ', '/', ';']).filter(|p| !p.is_empty()).map(figure).collect::<Option<_>>()?))
}
/// Shares are typed as 50 or 50 %. From 0 to 1 they stand in programs, and then all of them do.
fn shares(v: &[(f64, bool)]) -> Option<Vec<f64>> {
    let small = v.iter().all(|x| !x.1 && x.0 <= 1.0) && v.iter().any(|x| x.0.fract() != 0.0);
    v.iter().map(|x| if small { x.0 } else { x.0 / 100.0 }).map(|x| (0.0..=1.0).contains(&x).then_some(x)).collect()
}
/// What has a sign of its own: `#ff8800`, `rgb(...)`, `hsl(...)`, `cmyk 0 50 100 0`.
fn written(low: &str) -> Option<Rgb> {
    if let Some(h) = low.strip_prefix('#').or_else(|| low.strip_prefix("0x").filter(|h| h.len() > 5)) { return hex(h) }
    let (name, v) = called(low)?;
    let first = v.first()?.0;
    match (name, v.len()) {
        ("rgb" | "rgba", 3) => {
            let whole = v.iter().all(|x| !x.1 && x.0.fract() == 0.0);
            let c = if whole { v.iter().map(|x| x.0 / 255.0).collect() } else { shares(&v)? };
            c.iter().all(|x| (0.0..=1.0).contains(x)).then(|| [c[0], c[1], c[2]])
        }
        // A hue of 400 degrees is one of 40, as in CSS
        ("hsl" | "hsla" | "hsv" | "hsb", 3) => {
            let s = shares(&v[1..])?;
            Some(if name.starts_with("hsl") { space::from_hsl([first, s[0], s[1]]) } else { space::from_hsv([first, s[0], s[1]]) })
        }
        ("cmyk", 4) => shares(&v).map(|c| space::from_cmyk([c[0], c[1], c[2], c[3]])),
        ("lab", 3) => space::on_screen(space::from_lab([v[0].0, v[1].0, v[2].0])),
        ("lch", 3) => space::on_screen(space::from_lab(space::square([v[0].0, v[1].0, v[2].0]))),
        ("oklab" | "oklch", 3) => {
            // 100 % of a, b or the strength is 0.4
            let part = |x: (f64, bool)| if x.1 { x.0 * 0.004 } else { x.0 };
            let l = if v[0].1 { first / 100.0 } else { first };
            let c = [l, part(v[1]), if name == "oklch" { v[2].0 } else { part(v[2]) }];
            space::on_screen(space::from_oklab(if name == "oklch" { space::square(c) } else { c }))
        }
        _ => None,
    }
}
/// A colour that lets part of its ground through, and how much of itself it keeps: `#ff000080`, `rgba(255, 0, 0, 0.5)`.
fn clear(low: &str) -> Option<(Rgb, f64)> {
    if let Some(h) = low.strip_prefix('#').filter(|h| h.is_ascii() && matches!(h.len(), 4 | 8)) {
        let (c, a) = h.split_at(h.len() / 4 * 3);
        let a = if a.len() == 1 { a.repeat(2) } else { a.to_string() };
        return Some((hex(c)?, u8::from_str_radix(&a, 16).ok()? as f64 / 255.0));
    }
    let (name, v) = called(low)?;
    if v.len() != 4 || !["rgb", "rgba", "hsl", "hsla", "oklch", "oklab", "lab", "lch"].contains(&name) { return None }
    let a = if v[3].1 { v[3].0 / 100.0 } else { v[3].0 };
    let cut = low.trim_end_matches(')').trim_end().rfind([',', ' ', '/'])?;
    let front = low[..cut].trim_end_matches([',', ' ', '/']);
    Some((written(&format!("{front}{}", if low.contains('(') { ")" } else { "" }))?, (0.0..=1.0).contains(&a).then_some(a)?))
}
pub fn read_clear(t: &str) -> Option<Expr> {
    clear(&t.trim().to_lowercase()).map(|(c, a)| Expr::list(vec![out(c), Expr::real((a * 1000.0).round() / 1000.0)]))
}
pub fn is_clear(e: &Expr) -> bool {
    matches!(e.args_of("List"), Some([c, a]) if is_call(c) && num(a).is_some_and(|a| (0.0..=1.0).contains(&a)))
}
/// Why something that is written like a colour is none, for whoever mistyped it.
pub fn fault(t: &str) -> Option<String> {
    let low = t.trim().to_lowercase();
    if written(&low).is_some() || clear(&low).is_some() || lab(&low).is_some() { return None }
    if let Some(h) = low.strip_prefix('#') {
        if h.is_empty() || h.len() > 12 || !h.bytes().all(|c| c.is_ascii_alphanumeric()) || !h.bytes().any(|c| c.is_ascii_hexdigit()) { return None }
        if let Some(c) = h.chars().find(|c| !c.is_ascii_hexdigit()) { return Some(format!("#{h} is no colour code: it is made of 0 to 9 and a to f, and {c} is neither")) }
        return Some(format!("#{h} has {} digits. A colour code has 6, or 3 in the short form; with 8 or 4 the last ones say how much shines through", h.len()));
    }
    let (name, v) = called(&low).filter(|_| low.contains('('))?;
    let beyond = |v: &[(f64, bool)], top: f64| v.iter().map(|x| x.0).find(|x| !(0.0..=top).contains(x));
    let need = match name { "rgb" | "rgba" | "hsl" | "hsla" | "hsv" | "hsb" | "lab" | "lch" | "oklab" | "oklch" => 3, "cmyk" => 4, _ => return None };
    if v.len() < need || v.len() > need + 1 { return Some(format!("{name} takes {need} numbers, and here are {}", v.len())) }
    Some(match (name, beyond(&v[..need], if name.starts_with("rgb") && !v[0].1 { 255.0 } else { 100.0 }), beyond(&v[1..need], 100.0)) {
        ("rgb" | "rgba", Some(x), _) => format!("In rgb each number goes from 0 to 255, and {x} does not. A program that is given it mostly cuts it off there"),
        ("cmyk", Some(x), _) => format!("In cmyk each share goes from 0 to 100 %, and {x} does not"),
        ("hsl" | "hsla" | "hsv" | "hsb", _, Some(x)) => format!("In {name} the last two numbers go from 0 to 100 %, and {x} does not"),
        ("lab" | "lch" | "oklab" | "oklch", _, _) => format!("{name} can name colours that no usual screen shows, and this is one of them. A weaker colour of the same hue has a code"),
        _ => return None,
    })
}
fn plain(t: &str) -> String {
    t.chars().filter(|c| !matches!(c, ' ' | '-' | '\'')).collect::<String>().replace("grey", "gray")
}
/// Three letters without # are taken for a word, and three numbers for red, green and blue.
pub fn text(t: &str) -> Option<Rgb> {
    let low = t.trim().trim_matches('"').to_lowercase();
    let low = ["hex code ", "hex ", "the colour ", "the color ", "colour ", "color "].iter().find_map(|p| low.strip_prefix(p)).unwrap_or(&low).trim();
    if low.is_empty() || low.len() > 60 { return None }
    if let Some(c) = written(low) { return Some(c) }
    // "dark grey text #555555": the code says it
    if let Some((w, h)) = low.split_once('#') { return hex(h).filter(|_| text(w.trim().trim_end_matches(" text")).is_some()) }
    if let Some(c) = hex(low).filter(|_| low.len() == 6 && low.bytes().any(|b| b.is_ascii_digit())) { return Some(c) }
    // (1 1 2) in brackets without commas is a cycle of a permutation, mistyped, and no colour
    if low.starts_with('(') && !low.contains(',') { return None }
    if low.starts_with(|c: char| c.is_ascii_digit() || c == '(') {
        let v: Vec<u8> = low.trim_start_matches('(').trim_end_matches(')').split([',', ' ']).filter(|p| !p.is_empty()).map(|p| p.parse().ok()).collect::<Option<_>>()?;
        return <[u8; 3]>::try_from(v).ok().map(|c| c.map(|x| x as f64 / 255.0));
    }
    // The web's navy is what people mean, not the much darker one of the survey
    let key = match plain(low) { k if k == "navyblue" => "navy".into(), k => k };
    names(true).chain(names(false)).find(|n| plain(n.0) == key).map(|n| n.1).or_else(|| hex(low).filter(|_| low.len() == 6))
}
/// Every form that a colour has in the language.
pub fn colour(e: &Expr) -> Option<Rgb> {
    let ok = |v: Vec<f64>| -> Option<Vec<f64>> { v.iter().all(|x| (0.0..=1.0).contains(x)).then_some(v) };
    let all = |a: &[Expr]| a.iter().map(num).collect::<Option<Vec<_>>>().and_then(ok);
    if let Some(s) = e.as_sym() { return SYMBOLS.iter().find(|c| c.0 == s.name()).map(|c| c.1) }
    if let Some(t) = e.as_str() { return text(t) }
    let bytes = |a: &[Expr]| a.iter().map(|x| x.as_i64().and_then(|n| u8::try_from(n).ok()).map(|n| n as f64 / 255.0)).collect::<Option<Vec<_>>>();
    let three = |v: Vec<f64>| <[f64; 3]>::try_from(v).ok();
    match (e.head_name()?, e.args()) {
        ("RGBColor", [h]) if h.as_str().is_some() => h.as_str()?.strip_prefix('#').and_then(hex),
        ("RGBColor", [l]) if l.is_list() => three(all(l.args())?),
        ("RGBColor", a) => three(all(a)?),
        ("GrayLevel", [g]) => all(std::slice::from_ref(g)).map(|g| [g[0]; 3]),
        ("Hue", [h]) => num(h).map(|h| space::from_hsv([h * 360.0, 1.0, 1.0])),
        ("Hue", [h, s, b]) => all(&[s.clone(), b.clone()]).and_then(|v| Some(space::from_hsv([num(h)? * 360.0, v[0], v[1]]))),
        ("WebColor", [l]) if l.is_list() => three(bytes(l.args())?),
        ("List", a) => three(bytes(a)?),
        _ => None,
    }
}
pub fn is(e: &Expr) -> bool {
    colour(e).is_some()
}
/// A call of one of the forms, and neither a list nor a text.
pub fn is_call(e: &Expr) -> bool {
    !e.is_list() && e.as_str().is_none() && is(e)
}
pub fn bytes(c: Rgb) -> [u8; 3] {
    c.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
}
pub fn web(c: Rgb) -> String {
    let [r, g, b] = bytes(c);
    format!("#{r:02x}{g:02x}{b:02x}")
}
pub fn out(c: Rgb) -> Expr {
    Expr::call("RGBColor", vec![Expr::str(&web(c))])
}
pub fn read(t: &str) -> Option<Expr> {
    // Lab says different colours to different programs, and `read_lab` tells both
    if lab(t).is_some() { return None }
    text(t).map(out)
}
/// The three numbers of `lab(50 40 20)` or `lch(50 45 27)`, the latter turned into the former.
pub fn lab(t: &str) -> Option<[f64; 3]> {
    let low = t.trim().to_lowercase();
    let (name, v) = called(&low).filter(|x| matches!(x.0, "lab" | "lch"))?;
    let [l, a, b] = v[..] else { return None };
    let v = [l.0, a.0, b.0];
    (!a.1 && !b.1 && (0.0..=100.0).contains(&l.0) && a.0.abs() <= 200.0).then(|| if name == "lch" { space::square(v) } else { v })
}
pub fn read_lab(t: &str) -> Option<Expr> {
    lab(t).map(|_| Expr::str(t.trim()))
}
/// A colour by its code or a rarer name: for `blue` there is a whole family of names.
pub fn code(t: &str) -> Option<Expr> {
    read(t).filter(|_| crate::work::family(t).is_none())
}
/// Alone, only what can be nothing else: a word may be a fruit or a flower.
pub fn bare(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    (low.starts_with('#') || low.ends_with(')') && ["rgb(", "hsl(", "hsv(", "hsb(", "cmyk(", "oklab(", "oklch("].iter().any(|p| low.starts_with(p))).then(|| written(&low).map(out)).flatten()
}
/// The name that CSS has for exactly this colour.
pub fn name(c: Rgb) -> Option<&'static str> {
    names(true).find(|n| bytes(n.1) == bytes(c)).map(|n| n.0)
}
pub fn said(e: &Expr) -> String {
    colour(e).map_or(String::new(), |c| match name(c) { Some(n) => format!("{n} ({})", web(c)), None => web(c) })
}
pub fn short(e: &Expr) -> String {
    // A colour in the numbers of the wheel was asked for in them, so they stand first
    let wheel = e.args_of("Hue").map_or(String::new(), |a| format!("Hue[{}] = ", a.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")));
    colour(e).map_or(String::new(), |c| { let [r, g, b] = bytes(c); format!("{wheel}{} = rgb({r}, {g}, {b})", web(c)) })
}
