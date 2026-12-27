//! What people type: a picture by its file or as "this picture", a new size, a turn, a part of the picture.
use quod_area::{fold, pixels, unit};
use quod_expr::Expr;
use quod_num::Rat;

pub const ENDINGS: &[&str] = &["png", "bmp", "jpg", "jpeg", "gif", "webp", "tif", "tiff", "heic", "avif", "ico"];
pub const THIS: &str = "this picture";
pub const EXAMPLE: &str = "the example picture";

pub fn ending(t: &str) -> bool {
    t.rsplit_once('.').is_some_and(|(n, e)| !n.is_empty() && ENDINGS.contains(&e.to_lowercase().as_str()))
}
pub fn is_file(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == THIS || t == EXAMPLE || ending(t))
}
pub fn file(t: &str) -> Option<Expr> {
    const THINGS: &[&str] = &["picture", "image", "photo", "pic", "photograph", "screenshot", "img", "picture file", "image file", "drawing", "scan"];
    let t = t.trim();
    if let Some(i) = t.strip_prefix('"').and_then(|t| t.strip_suffix('"')) { return ending(i).then(|| Expr::str(i)) }
    let low = fold(t);
    let mut w: &str = &low;
    for p in ["the ", "this ", "my ", "that ", "an ", "a ", "our ", "opened ", "uploaded "] { w = w.strip_prefix(p).unwrap_or(w) }
    if let Some(r) = w.strip_prefix("example ").or(w.strip_prefix("test ")).or(w.strip_prefix("sample ")) { return THINGS.contains(&r).then(|| Expr::str(EXAMPLE)) }
    if THINGS.contains(&w) || w == "photo of mine" { return Some(Expr::str(THIS)) }
    let last = t.split(' ').next_back()?;
    let before = low.strip_suffix(&fold(last)).unwrap_or("").trim();
    let before = before.strip_prefix("the ").or(before.strip_prefix("my ")).unwrap_or(before);
    (ending(last) && (matches!(before, "" | "the" | "my" | "file") || THINGS.contains(&before)) && !last.contains(['*', '?', '[', ',', '='])).then(|| Expr::str(last))
}
pub fn said_file(e: &Expr) -> String {
    e.as_str().unwrap_or("").into()
}

// ---------- sizes ----------
fn whole(e: &Expr) -> Option<i64> {
    e.as_i64().filter(|n| *n > 0)
}
/// `{800, 600}`, `{800, Automatic}`, `{Automatic, 600}`, or a share such as 1/2.
pub fn is_new_size(e: &Expr) -> bool {
    if e.is_list() {
        let a: Vec<Expr> = (0..e.len()).filter_map(|k| e.at(k)).collect();
        return a.len() == 2 && a.iter().all(|x| whole(x).is_some() || x.is_sym("Automatic")) && a.iter().any(|x| whole(x).is_some());
    }
    e.as_rat().is_some_and(|r| !r.is_zero() && !r.is_neg())
}
pub fn is_size(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && (0..2).all(|k| e.at(k).is_some_and(|x| whole(&x).is_some()))
}
fn count(t: &str) -> Option<i64> {
    let t = t.trim();
    let t = ["pixels", "pixel", "points", "px"].iter().find_map(|u| t.strip_suffix(u)).unwrap_or(t).trim();
    t.parse::<i64>().ok().filter(|n| (1..=1_000_000).contains(n))
}
fn pair(t: &str) -> Option<(i64, i64)> {
    let t = fold(t).replace('×', "x").replace(" by ", "x").replace('*', "x");
    let (a, b) = t.split_once('x')?;
    Some((count(a)?, count(b)?))
}
pub fn size(t: &str) -> Option<Expr> {
    pair(t).map(|(a, b)| Expr::ints(vec![a, b]))
}
pub fn new_size(t: &str) -> Option<Expr> {
    let low = fold(t);
    let t = low.trim();
    if let Some(p) = pair(t) { return Some(Expr::ints(vec![p.0, p.1])) }
    if let Some(n) = [("half", (1, 2)), ("half size", (1, 2)), ("half its size", (1, 2)), ("half the size", (1, 2)), ("half as big", (1, 2)), ("half as large", (1, 2)), ("twice as big", (2, 1)), ("twice as large", (2, 1)), ("a quarter", (1, 4)), ("a third", (1, 3)), ("double", (2, 1)), ("double size", (2, 1)), ("double the size", (2, 1)), ("twice the size", (2, 1)), ("twice its size", (2, 1))].iter().find(|x| x.0 == t) { return Some(Expr::frac(n.1.0, n.1.1)) }
    let cut = |ends: &[&str]| ends.iter().find_map(|e| t.strip_suffix(e)).or_else(|| ends.iter().find_map(|e| t.strip_prefix(&e.trim_start().to_string()))).and_then(count);
    if let Some(p) = t.strip_suffix('%').or(t.strip_suffix("percent")) {
        let r = p.trim().parse::<f64>().ok().filter(|x| *x > 0.0 && *x <= 1000.0)?;
        return Some(Expr::frac((r * 100.0).round() as i64, 10_000));
    }
    if let Some(n) = cut(&[" wide", " in width", " width", " across"]) { return Some(Expr::list(vec![Expr::from(n), Expr::sym("Automatic")])) }
    if let Some(n) = cut(&[" high", " tall", " in height", " height"]) { return Some(Expr::list(vec![Expr::sym("Automatic"), Expr::from(n)])) }
    // "to 800 px": a width, as programs for pictures ask first
    ["px", "pixels"].iter().find_map(|u| t.strip_suffix(u)).and_then(count).map(|n| Expr::list(vec![Expr::from(n), Expr::sym("Automatic")]))
}
pub fn said_size(e: &Expr) -> String {
    let n = |k: usize| e.at(k).and_then(|x| x.as_i64());
    if !e.is_list() { return e.as_rat().map_or(String::new(), |r| format!("{} %", quod_area::draw::num(&Expr::rat(r * Rat::from(100))).unwrap_or(0.0))) }
    match (n(0), n(1)) { (Some(w), Some(h)) => format!("{w} by {h}"), (Some(w), _) => format!("{w} wide"), (_, Some(h)) => format!("{h} high"), _ => String::new() }
}

pub fn said_place(e: &Expr) -> String {
    let n = |k: usize| e.at(k).unwrap_or_else(|| Expr::from(0));
    if n(0).is_list() { format!("{} to {}", said_place(&n(0)), said_place(&n(1))) } else { format!("({}, {})", n(0), n(1)) }
}

// ---------- turning and mirroring ----------
/// Degrees, to the left as in mathematics.
pub fn is_turn(e: &Expr) -> bool {
    unit::of(e).is_some() && degrees(e).is_some()
}
pub fn degrees(e: &Expr) -> Option<f64> {
    let [n, u] = e.args_of("Quantity")? else { return None };
    let n = quod_area::draw::num(n)?;
    match u.as_str()? { "deg" => Some(n), "rad" => Some(n.to_degrees()), _ => None }
}
pub fn turn(t: &str) -> Option<Expr> {
    let low = fold(t);
    let mut t = low.trim();
    let quantity = |d: i64| Expr::call("Quantity", vec![Expr::from(d), Expr::str("deg")]);
    if matches!(t, "upside down" | "around" | "round" | "on its head" | "180") { return Some(quantity(180)) }
    // With no direction to the right, as programs for photographs do
    let mut left = false;
    for (w, l) in [("counterclockwise", true), ("counter clockwise", true), ("counter-clockwise", true), ("anticlockwise", true), ("anti-clockwise", true), ("anti clockwise", true), ("to the left", true), ("left", true), ("clockwise", false), ("to the right", false), ("right", false)] {
        if let Some(r) = t.strip_suffix(w).or(t.strip_prefix(w)) {
            (t, left) = (r.trim(), l);
            break;
        }
    }
    let n = ["degrees", "degree", "deg", "°"].iter().find_map(|u| t.strip_suffix(u)).unwrap_or(t).trim();
    let d = if t.is_empty() { 90 } else { n.parse::<i64>().ok().filter(|d| d.abs() <= 3600)? };
    Some(quantity(if left { d } else { -d }))
}
pub fn said_turn(e: &Expr) -> String {
    let d = degrees(e).unwrap_or(0.0);
    if d.abs() == 180.0 { "180°".into() } else { format!("{}° to the {}", d.abs(), if d < 0.0 { "right" } else { "left" }) }
}
pub fn is_mirror(e: &Expr) -> bool {
    matches!(e.as_str(), Some("left to right" | "top to bottom"))
}
pub fn mirror(t: &str) -> Option<Expr> {
    Some(Expr::str(match fold(t).trim() {
        "left to right" | "horizontally" | "horizontal" | "sideways" | "left and right" | "left-right" => "left to right",
        "top to bottom" | "vertically" | "vertical" | "upside down" | "top and bottom" | "top-bottom" => "top to bottom",
        _ => return None,
    }))
}

// ---------- amounts ----------
/// "a little", "20 %", "a lot": a share from 0 to 1.
pub fn amount(t: &str) -> Option<Expr> {
    let low = fold(t);
    let t = low.trim();
    match t { "a little" | "slightly" | "a bit" => return Some(Expr::frac(1, 10)), "a lot" | "much" | "strongly" => return Some(Expr::frac(2, 5)), _ => {} }
    let n = t.strip_suffix('%').or(t.strip_suffix("percent"))?.trim().parse::<i64>().ok()?;
    (0..=100).contains(&n).then(|| Expr::frac(n, 100))
}
pub fn is_amount(e: &Expr) -> bool {
    quod_area::draw::num(e).is_some_and(|x| (-1.0..=1.0).contains(&x))
}
/// A distance in points: "5 pixels", or 5.
pub fn is_radius(e: &Expr) -> bool {
    quod_area::draw::num(e).is_some_and(|x| x > 0.0)
}
pub fn radius(t: &str) -> Option<Expr> {
    let low = fold(t);
    count(&low).map(Expr::from)
}
pub fn is_place(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && (0..2).all(|k| e.at(k).and_then(|x| x.as_i64()).is_some_and(|n| n > 0))
}
pub fn place(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches(['(', '{']).trim_end_matches([')', '}']);
    let (a, b) = t.split_once(',')?;
    Some(Expr::ints(vec![count(a)?, count(b)?]))
}
pub fn is_corners(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && (0..2).all(|k| e.at(k).is_some_and(|p| is_place(&p)))
}
pub fn corners(t: &str) -> Option<Expr> {
    let (a, b) = fold(t).split_once(" to ").map(|(a, b)| (a.to_string(), b.to_string()))?;
    Some(Expr::list(vec![place(&a)?, place(&b)?]))
}
/// Rows of pictures, or one row of them.
pub fn is_pictures(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().len() == e.len() && e.args().iter().all(pixels::is)
}
pub fn is_wall(e: &Expr) -> bool {
    is_pictures(e) || e.is_list() && !e.is_empty() && e.args().len() == e.len() && e.args().iter().all(is_pictures)
}
pub fn is_kernel(e: &Expr) -> bool {
    kernel(e).is_some()
}
pub fn kernel(e: &Expr) -> Option<(usize, usize, Vec<f64>)> {
    let rows: Vec<Expr> = if e.is_list() { (0..e.len()).map(|k| e.at(k)).collect::<Option<_>>()? } else { return None };
    let wide = rows.first().filter(|r| r.is_list())?.len();
    let v: Vec<f64> = rows.iter().filter(|r| r.is_list() && r.len() == wide).flat_map(|r| (0..wide).map(|k| r.at(k).and_then(|x| quod_area::draw::num(&x)))).collect::<Option<_>>()?;
    (wide > 0 && v.len() == wide * rows.len() && wide <= 101 && rows.len() <= 101).then(|| (wide, rows.len(), v))
}

// ---------- texts for codes ----------
/// What a code is to hold. Words without quotes are taken as they are, but not if they look like the rest of the question:
/// a code with the wrong text in it is worse than none.
pub fn contents(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Some(q) = t.strip_prefix(['"', '“']).and_then(|t| t.strip_suffix(['"', '”'])) { return (!q.is_empty()).then(|| Expr::str(q)) }
    if t.is_empty() || t.contains(['"', '“', '”']) { return None }
    let words: Vec<&str> = t.split_whitespace().collect();
    let address = |w: &&str| w.contains("://") || w.starts_with("www.");
    if let (Some(a), true) = (words.iter().find(|w| address(w)), words.len() > 1) {
        // "my website https://example.org"
        const AROUND: &[&str] = &["my", "our", "the", "this", "website", "web", "site", "page", "homepage", "shop", "link", "url", "address", "to", "at"];
        return words.iter().all(|w| address(w) && w == a || AROUND.contains(&fold(w).trim_end_matches(':'))).then(|| Expr::str(*a));
    }
    // "my phone number +49 30 1234567"
    let small = fold(t);
    let small = ["my ", "the ", "our "].iter().find_map(|p| small.strip_prefix(p)).unwrap_or(&small);
    if let Some(n) = ["phone number ", "telephone number ", "mobile number ", "number "].iter().find_map(|p| small.strip_prefix(p)) { if n.len() > 5 && n.chars().all(|c| c.is_ascii_digit() || " +-/()".contains(c)) { return Some(Expr::str(n)) } }
    let low: Vec<String> = words.iter().map(|w| fold(w)).collect();
    // "the isbn 978-0-306-40615-7"
    let from = low.iter().position(|w| !matches!(w.trim_end_matches(':'), "the" | "isbn" | "ean" | "upc" | "gtin" | "number")).unwrap_or(0);
    let digits: String = words[from..].concat().replace('-', "");
    let all = digits.bytes().all(|c| c.is_ascii_digit());
    // The dashes of a telephone number or a date belong to the text, those of a number for goods or books do not
    if all && (from > 0 && digits.len() >= 8 && digits.len() != 10 || digits.len() == 13 && (digits.starts_with("978") || digits.starts_with("979"))) { return Some(Expr::str(digits)) }
    if from > 0 && digits.len() == 10 { return Some(Expr::str(format!("ISBN {}", words[from..].concat().to_uppercase()))) }
    const FIRST: &[&str] = &["to", "with", "for", "from", "of", "that", "which", "who", "is", "are", "does", "do", "big", "large", "small", "valid", "containing", "saying", "in", "into", "on", "and", "or", "a", "an", "my"];
    const ANY: &[&str] = &["how", "what", "why", "hold", "holds", "qr", "code", "codes", "barcode", "password", "phone", "telephone", "picture", "photo", "image", "version", "level", "size", "capacity", "characters", "correction", "wifi", "wi-fi", "wlan", "scanner", "reader", "generator", "work", "works", "damaged"];
    (!FIRST.contains(&low[0].as_str()) && !low.iter().any(|w| ANY.contains(&w.as_str()))).then(|| Expr::str(t))
}
/// `H`, `level q`, `high`
pub fn qr_level(t: &str) -> Option<Expr> {
    let t = fold(t);
    Some(Expr::str(match t.trim().trim_matches('"').trim_start_matches("level ").trim_end_matches(" level") { "l" | "low" | "lowest" => "L", "m" | "medium" => "M", "q" | "quartile" => "Q", "h" | "high" | "highest" => "H", _ => return None }))
}
/// The name of a wireless network or its password, as it is typed: large and small letters matter.
pub fn network(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Some(q) = t.strip_prefix(['"', '“']).and_then(|t| t.strip_suffix(['"', '”'])) { return (!q.is_empty()).then(|| Expr::str(q)) }
    // "for network HomeNet": a name that begins with this word needs quotes
    let t = t.strip_prefix("network ").unwrap_or(t);
    (!t.is_empty() && !t.contains(['"', '“', '”'])).then(|| Expr::str(t))
}
