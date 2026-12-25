//! Colours of the screen: #ff8800, rgb(255, 136, 0), hsl, and the names that browsers know.
use crate::{list, rule};
use quod_area::{Cx, No, Out, R};
use quod_expr::Expr;

static NAMES: &str = include_str!("../data/colors.txt");
fn names() -> impl Iterator<Item = (&'static str, &'static str)> {
    NAMES.lines().filter_map(|l| l.split_once('\t'))
}
fn hex(t: &str) -> Option<[u8; 3]> {
    let t = if t.len() == 3 { t.chars().flat_map(|c| [c, c]).collect() } else { t.to_string() };
    if t.len() != 6 || !t.is_ascii() { return None }
    let b = |k: usize| u8::from_str_radix(t.get(k..k + 2)?, 16).ok();
    t.bytes().all(|c| c.is_ascii_hexdigit()).then(|| Some([b(0)?, b(2)?, b(4)?])).flatten()
}
/// Three letters without # are taken for a word, and three numbers for red, green and blue.
fn parse(t: &str) -> Option<[u8; 3]> {
    let low = t.trim().to_lowercase();
    let low = low.strip_prefix("hex ").unwrap_or(&low).trim();
    if let Some(h) = low.strip_prefix('#').or_else(|| low.strip_prefix("0x")) {
        return hex(h);
    }
    if low.len() == 6 && hex(low).is_some() {
        return hex(low);
    }
    let plain: String = low.chars().filter(|c| !matches!(c, ' ' | '-')).collect();
    if let Some((_, h)) = names().find(|n| n.0 == plain || n.0.replace("gray", "grey") == plain) {
        return hex(h);
    }
    let inner = low.strip_prefix("rgb").unwrap_or(low).trim().trim_start_matches('(').trim_end_matches(')');
    let n: Vec<u8> = inner.split([',', ' ']).filter(|p| !p.is_empty()).map(|p| p.parse().ok()).collect::<Option<_>>()?;
    n.try_into().ok()
}
fn of(c: [u8; 3]) -> Expr {
    list(c.iter().map(|x| Expr::from(*x as i64)).collect())
}
pub fn read(t: &str) -> Option<Expr> {
    parse(t).map(of)
}
fn get(e: &Expr) -> Option<[u8; 3]> {
    if !e.is_list() { return None }
    e.args().iter().map(|x| x.as_i64().and_then(|n| u8::try_from(n).ok())).collect::<Option<Vec<_>>>()?.try_into().ok()
}
/// With # and three or six signs, or with rgb( ): a word or three numbers alone may be anything.
pub fn bare(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    read(&low).filter(|_| low.starts_with('#') || low.starts_with("rgb(")).map(|c| Expr::call("WebColor", vec![c]))
}
/// A name for a hue, for whoever cannot read `#005aff`.
fn hue(c: [u8; 3]) -> &'static str {
    let [r, g, b] = c.map(f64::from);
    let (top, low) = (r.max(g).max(b), r.min(g).min(b));
    let d = top - low;
    if d < 0.1 * top.max(1.0) { return if top > 230.0 { "white" } else if top < 26.0 { "black" } else { "grey" } }
    let h = 60.0 * if top == r { (g - b) / d + if g < b { 6.0 } else { 0.0 } } else if top == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    match h as u32 { 0..=14 | 345.. => "red", 15..=44 => "orange", 45..=69 => "yellow", 70..=164 => "green", 165..=194 => "cyan", 195..=254 => "blue", 255..=289 => "violet", _ => "magenta" }
}
/// The hue turned by half a circle: largest and smallest number change places, and the one between moves along.
pub fn opposite(cx: &mut Cx, a: &[Expr]) -> R {
    let c = three(&a[0]).map(u16::from);
    let sum = c.iter().max().unwrap_or(&0) + c.iter().min().unwrap_or(&0);
    let c = c.map(|x| (sum - x) as u8);
    cx.note(quod_area::say!("That is a kind of {hue}. It holds for light on a screen; among paints red is opposite green", hue = hue(c)));
    Ok(Out::Done(Expr::str(&web(c))))
}
pub fn is(e: &Expr) -> bool {
    get(e).is_some()
}
fn web(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
pub fn said(e: &Expr) -> String {
    get(e).map_or(String::new(), web)
}
pub fn both(e: &Expr) -> String {
    get(e).map_or(String::new(), |c| format!("{} = rgb({}, {}, {})", web(c), c[0], c[1], c[2]))
}
fn three(e: &Expr) -> [u8; 3] {
    get(e).unwrap_or([0; 3])
}
pub fn to_hex(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::str(&web(three(&a[0])))))
}
/// Hue in degrees, saturation and lightness in per cent.
fn hsl(c: [u8; 3]) -> [i64; 3] {
    let [r, g, b] = c.map(|x| x as f64 / 255.0);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((hi + lo) / 2.0, hi - lo);
    let s = if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
    let h = if d == 0.0 { 0.0 } else if hi == r { ((g - b) / d).rem_euclid(6.0) } else if hi == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    [((h * 60.0).round() as i64) % 360, (s * 100.0).round() as i64, (l * 100.0).round() as i64]
}
pub fn facts(_: &mut Cx, a: &[Expr]) -> R {
    let c = three(&a[0]);
    let mut v = vec![rule("red, green, blue", of(c)), rule("hex", Expr::str(&web(c))), rule("hsl", Expr::str(&{ let [h, s, l] = hsl(c); format!("hsl({h}, {s}%, {l}%)") }))];
    if let Some(n) = names().find(|n| hex(n.1) == Some(c)) { v.push(rule("name", Expr::str(n.0))) }
    Ok(Out::Done(list(v)))
}
/// How bright a colour is for the eye, after WCAG 2.2.
fn bright(c: [u8; 3]) -> f64 {
    let [r, g, b] = c.map(|x| { let x = x as f64 / 255.0; if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) } });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}
pub fn contrast(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (bright(three(&a[0])), bright(three(&a[1])));
    let c = (x.max(y) + 0.05) / (x.min(y) + 0.05);
    cx.note(if c >= 7.0 { "Enough for every text, also after the stricter rule (AAA)" } else if c >= 4.5 { "Enough for text of any size (AA)" } else if c >= 3.0 { "Enough only for large text, from 24 pixels or 19 pixels in bold (AA)" } else { "Too little for text: WCAG asks for 4.5 to 1, and for 3 to 1 in large letters" });
    // 4.499 does not read as 4.5, the line it stays below
    let short = [3.0, 4.5, 7.0].iter().any(|l| c < *l && c >= l - 0.005);
    Ok(Out::Done(Expr::str(&format!("{:.2} to 1", if short { (c * 100.0).floor() / 100.0 } else { c }))))
}
pub fn mix(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (three(&a[0]), three(&a[1]));
    cx.note("Half of each number for red, green and blue. Paints mix in another way: they swallow light");
    Ok(Out::Done(Expr::str(&web([0, 1, 2].map(|i| ((x[i] as u16 + y[i] as u16 + 1) / 2) as u8)))))
}
pub fn swatch(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = get(&a[0]) else { return cx.refuse(No::Input, "This needs a colour") };
    let call = |h: &str, v: Vec<Expr>| Expr::call(h, v);
    let at = |x: i64, y: i64| list(vec![Expr::from(x), Expr::from(y)]);
    let ink = if bright(c) > 0.18 { "#000000" } else { "#ffffff" };
    Ok(Out::Done(call("Graphics", vec![list(vec![call("RGBColor", vec![Expr::str(&web(c))]), call("Rectangle", vec![at(0, 0), at(6, 2)]), call("RGBColor", vec![Expr::str(ink)]), call("Text", vec![Expr::str(&web(c)), at(3, 1)])])])))
}
