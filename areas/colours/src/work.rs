//! What is done with colours: codes, names, contrast, mixing, palettes.
use quod_area::{Cx, No, Out, R, draw::num, say, unit};
use quod_expr::Expr;
use crate::read::{Rgb, bytes, colour, name, names, out, web};
use crate::space;

pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(k), v])
}
pub fn get(e: &Expr) -> Rgb {
    colour(e).unwrap_or([0.0; 3])
}
pub fn many(e: &Expr) -> Vec<Rgb> {
    e.args().iter().map(get).collect()
}
fn share(e: &Expr) -> f64 {
    num(e).unwrap_or(0.0)
}
fn done(c: Rgb) -> R {
    Ok(Out::Done(out(c)))
}
fn text(t: &str) -> R {
    Ok(Out::Done(Expr::str(t)))
}
fn colours(v: Vec<Rgb>) -> R {
    Ok(Out::Done(list(v.into_iter().map(out).collect())))
}
fn pc(x: f64) -> i64 {
    (x * 100.0).round() as i64
}
fn turn(h: f64) -> i64 {
    h.round() as i64 % 360
}
/// A name for a hue, for whoever cannot read `#005aff`.
fn hue_word(c: Rgb) -> &'static str {
    let (h, hi, lo) = space::hue(c);
    if hi - lo < 0.1 * hi.max(0.004) { return if hi > 0.9 { "white" } else if hi < 0.1 { "black" } else { "grey" } }
    match h as u32 { 0..=14 | 345.. => "red", 15..=44 => "orange", 45..=69 => "yellow", 70..=164 => "green", 165..=194 => "cyan", 195..=254 => "blue", 255..=289 => "violet", _ => "magenta" }
}

// ---------- codes ----------

fn one(x: f64) -> String {
    let t = format!("{x:.1}");
    if t == "-0.0" { "0.0".into() } else { t }
}
pub fn written(c: Rgb, system: &str) -> String {
    match system {
        "hex" => web(c),
        "hsl" => { let [h, s, l] = space::hsl(c); format!("hsl({}, {}%, {}%)", turn(h), pc(s), pc(l)) }
        "hsv" => { let [h, s, v] = space::hsv(c); format!("hsv({}, {}%, {}%)", turn(h), pc(s), pc(v)) }
        "cmyk" => { let v = space::cmyk(c).map(pc); format!("cmyk({}%, {}%, {}%, {}%)", v[0], v[1], v[2], v[3]) }
        "lab" => { let v = space::lab(c).map(one); format!("lab({}, {}, {})", v[0], v[1], v[2]) }
        "lch" => { let [l, r, h] = space::polar(space::lab(c)); format!("lch({}, {}, {})", one(l), one(r), if r < 0.05 { "0.0".into() } else { one(h) }) }
        "oklab" => { let v = space::oklab(c).map(|x| format!("{x:.3}").replace("-0.000", "0.000")); format!("oklab({} {} {})", v[0], v[1], v[2]) }
        "oklch" => { let [l, r, h] = space::polar(space::oklab(c)); format!("oklch({l:.3} {r:.3} {})", if r < 5e-4 { "0.0".into() } else { one(h) }) }
        "xyz" => { let v = space::xyz(c); format!("xyz({:.4}, {:.4}, {:.4})", v[0], v[1], v[2]) }
        _ => { let [r, g, b] = bytes(c); format!("rgb({r}, {g}, {b})") }
    }
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let c = get(&a[0]);
    let (near, d) = nearest(c);
    let mut v = vec![rule("red, green, blue", list(bytes(c).map(|x| Expr::from(x as i64)).to_vec()))];
    v.extend(["hex", "hsl", "hsv", "cmyk"].map(|s| rule(s, Expr::str(&written(c, s)))));
    v.push(rule(if d < 0.5 { "name" } else { "nearest name" }, Expr::str(near)));
    cx.note("The four numbers for ink are only the plain sum; what a printer needs depends on ink and paper");
    Ok(Out::Done(list(v)))
}
pub fn to_hex(_: &mut Cx, a: &[Expr]) -> R {
    text(&web(get(&a[0])))
}
pub fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, s) = (get(&a[0]), a[1].as_str().unwrap_or("rgb"));
    match s {
        "cmyk" => cx.note("The plain sum without a colour profile. What a printer needs depends on ink and paper"),
        "lab" => { let v = space::paper_lab(c).map(one); cx.note(say!("With the white of a screen, D65. CSS and most programs for print count from the white of paper, D50, and there it is lab({l} {a} {b})", l = &*v[0], a = &*v[1], b = &*v[2])) }
        "lch" | "xyz" => cx.note("With the white of a screen, D65. Programs that count with the white of paper, D50, give other numbers"),
        "oklab" | "oklch" => cx.note("As CSS writes it: lightness from 0 to 1; equal steps look about equally large, which HSL does not do"),
        "grey" => { let y = space::bright(c); cx.note("The grey that is as bright for the eye"); return done(space::curved([y; 3])) }
        "rgb" => return done(c),
        // As a colour of the language, with numbers from 0 to 1, where a word for people has degrees and percents
        "hue" => {
            let [h, s, v] = space::hsv(c);
            let n = |x: f64| if (x - x.round()).abs() < 1e-12 { Expr::from(x.round() as i64) } else { Expr::real(x) };
            return Ok(Out::Done(Expr::call("Hue", vec![n(h / 360.0), n(s), n(v)])));
        }
        _ => {}
    }
    text(&written(c, s))
}
/// Two whites are in use for Lab, so one code is two colours.
pub fn from_lab(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = a[0].as_str().and_then(crate::read::lab) else { return cx.refuse(No::Input, "Say the three numbers, such as lab(50 40 20)") };
    let on = |c: Rgb| space::on_screen(c).map_or_else(|| Expr::str("no usual screen shows it"), out);
    cx.note("The two agree in the greys. A code out of a style sheet or a program for print is meant with D50, one from a converter mostly with D65");
    Ok(Out::Done(list(vec![rule("in CSS, with the white of paper, D50", on(space::from_paper_lab(v))), rule("with the white of a screen, D65", on(space::from_lab(v)))])))
}
/// A colour with a part of its ground shining through.
pub fn clear(cx: &mut Cx, a: &[Expr]) -> R {
    let [c, o] = a[0].args() else { return cx.refuse(No::Input, "Say a colour with its opacity, such as #ff000080") };
    let (c, o) = (get(c), share(o));
    let [r, g, b] = bytes(c);
    cx.note("The last number says how much of the colour itself is seen: 1 covers the ground, 0 leaves only the ground");
    Ok(Out::Done(list(vec![rule("red, green, blue", list(bytes(c).map(|x| Expr::from(x as i64)).to_vec())), rule("opacity", Expr::str(format!("{} %", (o * 1000.0).round() / 10.0))), rule("in CSS", Expr::str(format!("rgba({r}, {g}, {b}, {o})"))), rule("hex", Expr::str(format!("{}{:02x}", web(c), (o * 255.0).round() as u8))), rule("on white", out(space::between([1.0; 3], c, o)))])))
}
pub fn broken(_: &mut Cx, a: &[Expr]) -> R {
    text(&a[0].as_str().and_then(crate::read::fault).unwrap_or("This is no colour".into()))
}
const PARTS: &[(&str, &[&str])] = &[("hue", &["hue", "hue angle"]), ("saturation", &["saturation"]), ("lightness", &["lightness"])];
pub fn part(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    PARTS.iter().find(|s| s.1.contains(&&*low)).map(|s| Expr::str(s.0))
}
pub fn is_part(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| PARTS.iter().any(|p| p.0 == t))
}
pub fn part_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, k) = (get(&a[1]), a[0].as_str().unwrap_or("hue"));
    let [h, s, l] = space::hsl(c);
    if k == "hue" && bytes(c).iter().all(|x| *x == bytes(c)[0]) { return cx.refuse(No::Undefined, "Black, white and the greys have no hue: red, green and blue are equal in them. Programs write 0 for it") }
    if k == "saturation" { cx.note(say!("In HSL. In HSV, which many drawing programs use, it is {v} %", v = pc(space::hsv(c)[1]))) } else if k == "lightness" { cx.note(say!("In HSL. In Lab, which follows the eye, the lightness is {v} of 100", v = quod_area::forms::figure(space::lab(c)[0]))) } else { cx.note(say!("On the wheel of the screen, where red is at 0, green at 120 and blue at 240 degrees. That is a kind of {w}", w = hue_word(c))) }
    text(&if k == "hue" { format!("{}°", turn(h)) } else { format!("{} %", pc(if k == "lightness" { l } else { s })) })
}
/// Colours without a place in the rainbow.
const MIXED: &[&str] = &["magenta", "pink", "purple", "brown", "white", "grey", "gray", "black", "beige"];
pub fn mixed(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    MIXED.iter().find(|m| **m == low).map(|m| Expr::str(*m))
}
pub fn is_mixed(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| MIXED.contains(&t))
}
pub fn no_wave(_: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let why = match t { "white" => "it is a mixture of many wavelengths at once", "black" => "it is the absence of light", "grey" | "gray" => "it is weak white, a mixture of many wavelengths", "brown" | "beige" => "it is weak orange light beside something brighter", _ => "the eye sees it when red and blue light arrive together and green is missing" };
    text(&format!("There is no wavelength of {t}: {why}. The colours with a wavelength of their own are those of the rainbow, from violet near 400 nm to red near 700 nm"))
}
const SYSTEMS: &[(&str, &[&str])] = &[("rgb", &["rgb"]), ("hex", &["hex", "html", "hexadecimal"]), ("hsl", &["hsl"]), ("hsv", &["hsv", "hsb"]), ("hue", &["hue"]), ("cmyk", &["cmyk"]), ("lab", &["lab", "cielab", "cie lab"]), ("lch", &["lch", "hcl", "cielch"]), ("xyz", &["xyz", "ciexyz"]), ("oklab", &["oklab"]), ("oklch", &["oklch"]), ("grey", &["grey", "gray", "grayscale", "greyscale", "black and white"])];
pub fn system(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    SYSTEMS.iter().find(|s| s.1.contains(&&*low)).map(|s| Expr::str(s.0))
}
pub fn is_system(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SYSTEMS.iter().any(|s| s.0 == t))
}
/// The name that looks most alike, and how far from it the colour is.
fn nearest(c: Rgb) -> (&'static str, f64) {
    if let Some(n) = name(c) { return (n, 0.0) }
    let l = space::lab(c);
    names(true).chain(names(false)).map(|n| (n.0, space::differ(l, space::lab(n.1)))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or(("black", 0.0))
}
pub fn name_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, d) = nearest(get(&a[0]));
    cx.note(if d == 0.0 { "The name that browsers know" } else if d < 1.0 { "To the eye the same. The name comes from a survey, no standard has it" } else if d < 5.0 { "The nearest name: side by side one sees a small difference" } else { "The nearest name, but clearly another colour" });
    text(n)
}

// ---------- to read and to tell apart ----------

fn enough(c: f64) -> &'static str {
    if c >= 7.0 { "Enough for every text, also after the stricter rule (AAA)" } else if c >= 4.5 { "Enough for text of any size (AA). The stricter rule (AAA) asks for 7 to 1, and for 4.5 to 1 in large letters" } else if c >= 3.0 { "Too little for usual text (AA asks for 4.5 to 1). Enough only for large text, from 24 pixels or 19 pixels in bold" } else { "Too little for text: WCAG asks for 4.5 to 1, and for 3 to 1 in large letters" }
}
/// 4.499 does not read as 4.5, the line it stays below.
fn ratio(c: f64) -> String {
    let short = [3.0, 4.5, 7.0].iter().any(|l| c < *l && c >= l - 0.005);
    format!("{:.2} to 1", if short { (c * 100.0).floor() / 100.0 } else { c })
}
pub fn contrast(cx: &mut Cx, a: &[Expr]) -> R {
    let c = space::contrast(get(&a[0]), get(&a[1]));
    cx.note(enough(c));
    text(&ratio(c))
}
pub fn luminance(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("How bright a colour is for the eye, from 0 for black to 1 for white, as WCAG counts it for the contrast");
    Ok(Out::Done(Expr::real((space::bright(get(&a[0])) * 1e4).round() / 1e4)))
}
/// A contrast needs two colours; with one, those with white and with black are told.
pub fn ends(cx: &mut Cx, a: &[Expr]) -> R {
    let g = get(&a[0]);
    cx.note("A contrast is one between two colours. Only one was given, so here are those with white and with black; for another one ask: contrast of ... on ...");
    Ok(Out::Done(list([("with white", [1.0; 3]), ("with black", [0.0; 3])].map(|(t, c)| rule(t, Expr::str(ratio(space::contrast(g, c))))).to_vec())))
}
const LEVELS: &[(&str, &[&str], f64)] = &[("AA", &["aa", "wcag aa", "wcag", "level aa"], 4.5), ("AAA", &["aaa", "wcag aaa", "level aaa"], 7.0), ("AA large", &["aa large", "aa for large text", "aa large text"], 3.0)];
pub fn level(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    LEVELS.iter().find(|s| s.1.contains(&&*low)).map(|s| Expr::str(s.0))
}
pub fn is_level(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| LEVELS.iter().any(|s| s.0 == t))
}
/// The grey nearest to the ground that a text may still have: every one was tried.
pub fn last_grey(cx: &mut Cx, a: &[Expr]) -> R {
    let (g, need) = (get(&a[0]), LEVELS.iter().find(|l| a[1].as_str() == Some(l.0)).map_or(4.5, |l| l.2));
    let grey = |k: u8| [k as f64 / 255.0; 3];
    let dark = space::contrast(g, [0.0; 3]) >= space::contrast(g, [1.0; 3]);
    let good = |k: &u8| space::contrast(grey(*k), g) >= need && (space::bright(grey(*k)) < space::bright(g)) == dark;
    let k = if dark { (0..=255u8).rev().find(good) } else { (0..=255u8).find(good) };
    let Some(k) = k else { return cx.refuse(No::Undefined, say!("No grey reaches {need} to 1 on this ground: the best is {best} with {side}", need, best = ratio(space::contrast(g, if dark { [0.0; 3] } else { [1.0; 3] })), side = if dark { "black" } else { "white" })) };
    let next = grey(if dark { k + 1 } else { k.saturating_sub(1) });
    cx.note(say!("{way} grey with a contrast of at least {need} to 1: it has {c}, and the next one, {n}, only {d}", way = if dark { "The lightest" } else { "The darkest" }, need, c = ratio(space::contrast(grey(k), g)), n = web(next), d = ratio(space::contrast(next, g))));
    done(grey(k))
}
pub fn ink(cx: &mut Cx, a: &[Expr]) -> R {
    let g = get(&a[0]);
    let (b, w) = (space::contrast(g, [0.0; 3]), space::contrast(g, [1.0; 3]));
    cx.note(say!("Black on it has a contrast of {b}, white one of {w}", b = ratio(b), w = ratio(w)));
    cx.note(enough(b.max(w)));
    text(if b >= w { "black" } else { "white" })
}
pub fn distance(_: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (space::lab(get(&a[0])), space::lab(get(&a[1])));
    Ok(Out::Done(Expr::real((0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>().sqrt() / 100.0)))
}
pub fn difference(cx: &mut Cx, a: &[Expr]) -> R {
    let d = space::differ(space::lab(get(&a[0])), space::lab(get(&a[1])));
    cx.note(if d < 1.0 { "Below 1 hardly anybody sees a difference" } else if d < 2.3 { "Between 1 and 2 only a trained eye sees it, side by side" } else if d < 10.0 { "One sees the difference at a glance" } else { "Clearly two colours" });
    Ok(Out::Done(Expr::real((d * 100.0).round() / 100.0)))
}
pub fn blind(cx: &mut Cx, a: &[Expr]) -> R {
    let c = get(&a[0]);
    cx.note("A model of how it looks when one kind of cones is missing altogether. Most colour-blind people have all three, and see something between this and the colour itself");
    Ok(Out::Done(list([("without red cones", "red"), ("without green cones", "green"), ("without blue cones", "blue")].map(|(t, k)| rule(t, out(space::without(k, c)))).to_vec())))
}

// ---------- between colours ----------

pub fn opposite(cx: &mut Cx, a: &[Expr]) -> R {
    let c = get(&a[0]);
    // The hue turned by half a circle: largest and smallest number change places, and the one between moves along
    let sum = c[0].max(c[1]).max(c[2]) + c[0].min(c[1]).min(c[2]);
    let o = c.map(|x| sum - x);
    if bytes(o) == bytes(c) { cx.note("A grey has no opposite hue, so it stays as it is") } else { cx.note(say!("That is a kind of {hue}. It holds for light on a screen; among paints red is opposite green, yellow opposite purple, and blue opposite orange", hue = hue_word(o))) }
    done(o)
}
pub fn negate(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Each of the three numbers taken from 255, as on the negative of a film");
    done(get(&a[0]).map(|x| 1.0 - x))
}
pub fn middle(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Half of each number for red, green and blue. Paints mix in another way: they swallow light");
    done(space::between(get(&a[0]), get(&a[1]), 0.5))
}
/// Style sheets mean another thing by it, so both are told.
fn by_lightness(cx: &mut Cx, a: &[Expr], up: f64) {
    let [h, s, l] = space::hsl(get(&a[0]));
    let other = space::from_hsl([h, s, (l + up * share(&a[1])).clamp(0.0, 1.0)]);
    cx.note(say!("Part of the way to {end}, as by mixing. Sass and some drawing programs change the lightness of HSL by so much instead, which gives {o}", end = if up > 0.0 { "white" } else { "black" }, o = web(other)));
}
pub fn lighter(cx: &mut Cx, a: &[Expr]) -> R {
    by_lightness(cx, a, 1.0);
    done(space::between(get(&a[0]), [1.0; 3], share(&a[1])))
}
pub fn darker(cx: &mut Cx, a: &[Expr]) -> R {
    by_lightness(cx, a, -1.0);
    done(space::between(get(&a[0]), [0.0; 3], share(&a[1])))
}
/// The colour at `t` of the way through a row of colours.
pub fn along(v: &[Rgb], t: f64) -> Rgb {
    let x = t.clamp(0.0, 1.0) * (v.len() - 1) as f64;
    let k = (x as usize).min(v.len().saturating_sub(2));
    if v.len() < 2 { v[0] } else { space::between(v[k], v[k + 1], x - k as f64) }
}
pub fn blend(_: &mut Cx, a: &[Expr]) -> R {
    done(along(&many(&a[0]), share(&a[1])))
}
pub fn steps(_: &mut Cx, a: &[Expr]) -> R {
    let (v, n) = ([get(&a[0]), get(&a[1])], a[2].as_i64().unwrap_or(5));
    colours((0..n).map(|k| along(&v, k as f64 / (n - 1) as f64)).collect())
}
pub fn over(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("What a screen shows when the upper colour lets the rest of the ground through");
    done(space::between(get(&a[2]), get(&a[0]), share(&a[1])))
}
pub fn random(cx: &mut Cx, a: &[Expr]) -> R {
    let mut r = cx.random("RandomColor")?;
    let mut one = || [0; 3].map(|_| r.below(256) as f64 / 255.0);
    match a.first().and_then(Expr::as_i64) { None => { let c = one(); done(c) } Some(n) => { let v = (0..n).map(|_| one()).collect(); colours(v) } }
}

// ---------- paint ----------

const RED: &str = "red";
/// Names that mixing knows, each with its codes on a screen.
const PLAIN: &[(&str, &str)] = &[(RED, "#ff0000"), ("yellow", "#ffff00"), ("blue", "#0000ff"), ("green", "#008000"), ("green", "#00ff00"), ("orange", "#ffa500"), ("orange", "#ff8000"), ("purple", "#800080"), ("purple", "#ee82ee"), ("white", "#ffffff"), ("black", "#000000"), ("grey", "#808080"), ("brown", "#a52a2a"), ("brown", "#996633"), ("pink", "#ffc0cb"), ("pink", "#ff8080"), ("cyan", "#00ffff"), ("magenta", "#ff00ff")];
const PAINT: &[(&str, &str, &str)] = &[(RED, "yellow", "orange"), (RED, "blue", "purple"), ("blue", "yellow", "green"), (RED, "white", "pink"), ("blue", "white", "light blue"), ("green", "white", "light green"), ("yellow", "white", "pale yellow"), ("orange", "white", "peach"), ("purple", "white", "lilac"), ("brown", "white", "beige"), ("black", "white", "grey"),
    (RED, "green", "brown"), ("blue", "orange", "brown"), ("yellow", "purple", "brown"), (RED, "black", "dark red"), ("blue", "black", "dark blue"), ("green", "black", "dark green"), ("yellow", "black", "olive green"), ("orange", "black", "brown"), ("purple", "black", "dark purple"), (RED, "purple", "red-violet"), ("blue", "purple", "blue-violet"), (RED, "orange", "red-orange"), ("yellow", "orange", "yellow-orange"), ("yellow", "green", "yellow-green"), ("blue", "green", "blue-green"),
    ("cyan", "magenta", "blue"), ("cyan", "yellow", "green"), ("magenta", "yellow", RED), ("grey", "white", "light grey"), ("grey", "black", "dark grey"), ("pink", "white", "pale pink"), ("pink", "blue", "lilac")];
const LIGHT: &[(&str, &str, &str)] = &[(RED, "green", "yellow"), (RED, "blue", "magenta"), ("green", "blue", "cyan"), (RED, "cyan", "white"), ("green", "magenta", "white"), ("blue", "yellow", "white")];
fn pair(t: &[(&'static str, &'static str, &'static str)], a: &str, b: &str) -> Option<&'static str> {
    if a == b { return PLAIN.iter().find(|p| p.0 == a).map(|p| p.0) }
    t.iter().find(|p| (p.0, p.1) == (a, b) || (p.1, p.0) == (a, b)).map(|p| p.2)
}
pub fn mix(cx: &mut Cx, a: &[Expr]) -> R {
    let v = many(&a[0]);
    let n: Vec<&str> = v.iter().filter_map(|c| { let h = web(*c); PLAIN.iter().find(|p| p.1 == h).map(|p| p.0) }).collect();
    let has = |w: &[&str]| n.len() == v.len() && w.iter().all(|x| n.contains(x));
    let (paint, light) = match n[..] {
        [x, y] if v.len() == 2 => (pair(PAINT, x, y), pair(LIGHT, x, y)),
        _ if v.len() > 2 && has(&[RED, "yellow", "blue"]) => (Some("dark brown"), None),
        _ if v.len() == 3 && has(&["cyan", "magenta", "yellow"]) => (Some("nearly black"), None),
        _ if v.len() == 3 && has(&[RED, "green", "blue"]) => (Some("dark brown"), Some("white")),
        _ => (None, None),
    };
    let mut r = Vec::new();
    r.extend(paint.map(|p| rule("as paint", Expr::str(p))));
    r.extend(light.map(|p| rule("as light", Expr::str(p))));
    let w = 1.0 / v.len() as f64;
    r.push(rule("middle of the codes", out(std::array::from_fn(|k| v.iter().map(|c| c[k] * w).sum()))));
    cx.note(if paint.is_some() { "Paints swallow light and get darker, light adds up and gets brighter. Real paints differ: with a yellowish red and a greenish blue purple turns brown" } else { "How these mix as paints is not in the table here; the middle of the codes is what a screen shows between them" });
    Ok(Out::Done(list(r)))
}
/// How a colour is made: of paints, and of light on a screen.
const MADE: &[(&str, &str, &str, &str)] = &[
    ("purple", "red and blue", "#800080", ""), ("violet", "blue with a little red", "#7f00ff", ""), ("green", "blue and yellow", "#008000", ""), ("orange", "red and yellow", "#ffa500", ""),
    ("brown", "red, yellow and blue together, or orange with a little blue", "#8b4513", ""), ("pink", "red with much white", "#ffc0cb", ""), ("grey", "black and white", "#808080", "Two opposite colours, such as orange and blue, with white give a softer grey."),
    ("black", "blue, red and yellow in equal parts, which gives a very dark brown and not a deep black", "#000000", "Artists take dark blue and dark brown."), ("white", "none: no mixture of paints gives white, it has to be bought", "#ffffff", ""),
    ("red", "none of the school's three; with the inks of a printer magenta and yellow", "#ff0000", ""), ("blue", "none of the school's three; with the inks of a printer cyan and magenta", "#0000ff", ""), ("yellow", "none: it is a first colour of paint and of ink", "#ffff00", ""),
    ("turquoise", "blue with a little green and white", "#40e0d0", ""), ("teal", "blue with some green, and a little black", "#008080", ""), ("navy", "blue with a little black", "#000080", ""), ("light blue", "white with a little blue", "#add8e6", ""), ("dark green", "green with a little black or red", "#006400", ""), ("light green", "white with a little green", "#90ee90", ""), ("lime", "yellow with a little green", "#00ff00", ""), ("olive", "yellow with a little black", "#808000", ""),
    ("beige", "white with a little brown", "#f5f5dc", ""), ("tan", "brown with white and a little yellow", "#d2b48c", ""), ("cream", "white with a little yellow", "#ffffc2", ""), ("peach", "white with a little orange", "#ffb07c", ""), ("coral", "pink with orange", "#ff7f50", ""), ("maroon", "red with a little blue and black", "#800000", ""), ("burgundy", "red with a little blue and black", "#610023", ""),
    ("lavender", "white with a little purple", "#e6e6fa", ""), ("lilac", "white with purple", "#cea2fd", ""), ("magenta", "none of the school's three: it is a first colour of ink", "#ff00ff", ""), ("cyan", "none of the school's three: it is a first colour of ink", "#00ffff", ""), ("indigo", "blue with a little purple", "#4b0082", ""), ("gold", "yellow with a little brown; the shine of metal cannot be mixed", "#ffd700", ""), ("mint", "white with a little green and a drop of blue", "#9ffeb0", "")];
pub fn made(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase().replace("gray", "grey");
    let low = low.trim_end_matches(" colour").trim_end_matches(" color").trim_end_matches(" paint");
    let low = match low { "navy blue" => "navy", "lime green" => "lime", "olive green" => "olive", "mint green" => "mint", "light purple" => "lilac", "dark blue" => "navy", "dark red" => "maroon", "light pink" => "pink", o => o };
    MADE.iter().find(|m| m.0 == low).map(|m| Expr::str(m.0))
}
pub fn is_made(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| MADE.iter().any(|m| m.0 == t))
}
pub fn recipe(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = MADE.iter().find(|m| a[0].as_str() == Some(m.0)) else { return cx.refuse(No::Input, "This colour is not in the list of recipes") };
    if !m.3.is_empty() { cx.note(m.3) }
    cx.note("Begin with the lighter paint and add the darker one in drops: a dark paint is much stronger. How it comes out depends on the paints");
    let c = crate::read::text(m.2).unwrap_or([0.0; 3]);
    let [r, g, b] = bytes(c);
    Ok(Out::Done(list(vec![rule("of paint", Expr::str(m.1)), rule("on a screen", out(c)), rule("light", Expr::str(&format!("red {r}, green {g}, blue {b} of 255")))])))
}

// ---------- rows of colours ----------

/// Names, the turn of the hue for each colour.
const SCHEMES: &[(&str, &[&str], &[f64])] = &[("complementary", &["complementary", "opposite", "contrasting"], &[0., 180.]), ("analogous", &["analogous", "neighbouring", "neighboring", "similar"], &[-30., 0., 30.]), ("triadic", &["triadic", "triad", "triangle"], &[0., 120., 240.]), ("split complementary", &["split complementary", "split-complementary", "split complement"], &[0., 150., 210.]),
    ("square", &["square", "tetradic", "four", "tetrad"], &[0., 90., 180., 270.]), ("monochromatic", &["monochromatic", "monochrome", "one hue", "tonal"], &[])];
pub fn scheme(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    SCHEMES.iter().find(|s| s.1.contains(&&*low)).map(|s| Expr::str(s.0))
}
pub fn is_scheme(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SCHEMES.iter().any(|s| s.0 == t))
}
fn harmony(c: Rgb, s: &str) -> Vec<Rgb> {
    let [h, sat, l] = space::hsl(c);
    match SCHEMES.iter().find(|x| x.0 == s) {
        Some(x) if !x.2.is_empty() => x.2.iter().map(|t| if *t == 0.0 { c } else { space::from_hsl([(h + t).rem_euclid(360.0), sat, l]) }).collect(),
        _ => tones(c),
    }
}
/// From nearly black through the colour to nearly white.
fn tones(c: Rgb) -> Vec<Rgb> {
    let t = |to: Rgb, k: i32| space::between(c, to, k as f64 / 5.0);
    (1..5).rev().map(|k| t([0.0; 3], k)).chain([c]).chain((1..5).map(|k| t([1.0; 3], k))).collect()
}
pub fn palette(cx: &mut Cx, a: &[Expr]) -> R {
    let c = get(&a[0]);
    if space::hsl(c)[1] < 0.02 { cx.note("A grey has no hue to turn, so all of them come out alike. Greys go with every colour") }
    cx.note("The hue is turned on the wheel of the screen; strength and lightness stay. Which colours please is a matter of taste");
    colours(harmony(c, a[1].as_str().unwrap_or("")))
}
pub fn matches(cx: &mut Cx, a: &[Expr]) -> R {
    let c = get(&a[0]);
    cx.note("Geometry on the wheel of colours, and no judgement of taste. White, grey, black and beige go with nearly everything");
    Ok(Out::Done(list(["complementary", "analogous", "triadic"].map(|s| rule(s, list(harmony(c, s).into_iter().filter(|x| bytes(*x) != bytes(c)).map(out).collect()))).to_vec())))
}
pub fn shades(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("In fifths of the way to black and to white");
    colours(tones(get(&a[0])))
}
const FAMILIES: &[(&str, &str)] = &[
    ("red", "darkred red firebrick crimson indianred lightcoral salmon darksalmon lightsalmon"), ("orange", "orangered tomato darkorange coral orange"), ("yellow", "darkkhaki gold khaki peachpuff yellow palegoldenrod moccasin papayawhip lightgoldenrodyellow lemonchiffon lightyellow"),
    ("pink", "mediumvioletred deeppink palevioletred hotpink lightpink pink"), ("brown", "maroon brown saddlebrown sienna chocolate darkgoldenrod peru rosybrown goldenrod sandybrown tan burlywood wheat navajowhite bisque blanchedalmond cornsilk"),
    ("green", "darkgreen green darkolivegreen forestgreen seagreen olive olivedrab mediumseagreen limegreen lime springgreen mediumspringgreen darkseagreen mediumaquamarine yellowgreen lawngreen chartreuse lightgreen greenyellow palegreen"),
    ("cyan", "teal darkcyan lightseagreen cadetblue darkturquoise mediumturquoise turquoise aqua aquamarine paleturquoise lightcyan"), ("blue", "midnightblue navy darkblue mediumblue blue royalblue steelblue dodgerblue deepskyblue cornflowerblue skyblue lightskyblue lightsteelblue lightblue powderblue"),
    ("purple", "indigo purple darkmagenta darkviolet darkslateblue blueviolet darkorchid fuchsia slateblue mediumslateblue mediumorchid mediumpurple orchid violet plum thistle lavender"), ("white", "mistyrose antiquewhite linen beige whitesmoke lavenderblush oldlace aliceblue seashell ghostwhite honeydew floralwhite azure mintcream snow ivory white"),
    ("grey", "black darkslategray dimgray slategray gray lightslategray darkgray silver lightgray gainsboro")];
pub fn family(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    let low = match &*low { "gray" | "greys" | "grays" => "grey", "violet" => "purple", "turquoise" | "teal" => "cyan", o => o };
    FAMILIES.iter().find(|f| f.0 == low).map(|f| Expr::str(f.0))
}
pub fn is_family(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| FAMILIES.iter().any(|s| s.0 == t))
}
pub fn named(cx: &mut Cx, a: &[Expr]) -> R {
    let f = FAMILIES.iter().find(|f| a[0].as_str() == Some(f.0)).map_or("", |f| f.1);
    cx.note("The names that browsers know, from dark to light. People have many more words");
    Ok(Out::Done(list(f.split(' ').filter_map(|n| Some(rule(n, out(crate::read::text(n)?)))).collect())))
}
pub fn rainbow(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("From the outer edge inwards. Newton chose seven to match the notes of a scale; the bow itself has no borders, and indigo is hard to tell from blue");
    Ok(Out::Done(list(["red", "orange", "yellow", "green", "blue", "indigo", "violet"].map(Expr::str).to_vec())))
}
const FIRST: &[(&str, &str, [&str; 3], &str)] = &[
    ("primary", "paint", ["red", "yellow", "blue"], ""), ("primary", "light", ["red", "green", "blue"], ""), ("primary", "ink", ["cyan", "magenta", "yellow"], ""),
    ("secondary", "paint", ["orange", "green", "purple"], ""), ("secondary", "light", ["yellow", "cyan", "magenta"], ""), ("secondary", "ink", ["red", "green", "blue"], "")];
pub fn first(cx: &mut Cx, a: &[Expr]) -> R {
    let k = a[0].as_str().unwrap_or("primary");
    if k == "tertiary" {
        cx.note("Each is a first colour mixed with its neighbour on the wheel of paints");
        return Ok(Out::Done(list(["red-orange", "yellow-orange", "yellow-green", "blue-green", "blue-violet", "red-violet"].map(Expr::str).to_vec())));
    }
    cx.note(if k == "primary" { "The others are mixed from these. Which three they are depends on what is mixed; schools teach those of paint" } else { "Each is mixed of two first colours" });
    Ok(Out::Done(list(FIRST.iter().filter(|f| f.0 == k).map(|f| rule(f.1, list(f.2.map(Expr::str).to_vec()))).collect())))
}
pub fn rank(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    ["primary", "secondary", "tertiary"].into_iter().find(|r| *r == low).map(Expr::str)
}

// ---------- light ----------

/// A quantity as a number of the base unit of its kind, if it is of the kind of `like`.
pub fn si(e: &Expr, like: &str) -> Option<f64> {
    let u = unit::of(e)?;
    (u.dim == unit::unit(like)?.dim).then(|| Some(num(e.args().first()?)? * u.factor.to_f64() + u.zero.to_f64())).flatten()
}
/// "5000 K", "2700k", "3000 kelvin", "1500 °C"
pub fn read_glow(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase();
    let n = low.strip_suffix("kelvin").or_else(|| low.strip_suffix('k')).and_then(|n| unit::typed(&n.trim().replace(',', "")));
    n.filter(Expr::is_number).map(|n| unit::quantity(n, "K")).or_else(|| unit::read(t.trim())).filter(|e| si(e, "K").is_some_and(|t| t > 0.0))
}
pub fn glow(cx: &mut Cx, a: &[Expr]) -> R {
    let t = si(&a[0], "K").unwrap_or(0.0);
    if t < 1000.0 { return cx.refuse(No::Input, "Below 1000 K a body glows only dark red, below about 800 K not at all, and no colour of a screen says that") }
    if t > 40000.0 { return cx.refuse(No::Input, "Above 40,000 K the light stays the same pale blue; give a temperature from 1000 K to 40,000 K") }
    let (c, cut) = space::brightest(space::glow(t));
    cx.note(if t < 3500.0 { "Warm, reddish light" } else if t < 5000.0 { "Between warm and cool white" } else if t < 7000.0 { "White, as by day" } else { "Bluish white" });
    if cut { cx.note("The true colour lies outside of what a screen can show; this is the nearest one") }
    cx.note("The light of a glowing body, by Planck and the CIE observer of 1931, as bright as the screen can show it");
    done(c)
}
pub fn spectral(cx: &mut Cx, a: &[Expr]) -> R {
    let w = si(&a[0], "m").map(|w| w * 1e9).or_else(|| si(&a[0], "Hz").filter(|f| *f > 0.0).map(|f| 299_792_458e9 / f));
    let Some(w) = w.filter(|w| (380.0..=750.0).contains(w)) else { return cx.refuse(No::Input, "Only light from 380 nm to 750 nm has a colour; the eye does not see the rest") };
    cx.note("Light of one single wavelength is stronger in colour than any screen can show. This is the nearest that it can, by the CIE observer of 1931");
    done(space::brightest(space::seen(w)).0)
}
/// Kinds of white light: the words, from and to in kelvin.
const LAMPS: &[(&str, &[&str], i64, i64)] = &[("candle", &["candle", "candlelight", "candle light", "a candle"], 1800, 1900), ("warm white", &["warm white", "soft white", "warm light", "incandescent", "incandescent bulb", "light bulb"], 2700, 3000), ("cool white", &["cool white", "neutral white", "bright white"], 3500, 4100), ("daylight", &["daylight", "daylight white", "natural light", "daylight bulb"], 5000, 6500)];
pub fn lamp(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    LAMPS.iter().find(|s| s.1.contains(&&*low)).map(|s| Expr::str(s.0))
}
pub fn is_lamp(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| LAMPS.iter().any(|s| s.0 == t))
}
pub fn lamp_white(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(l) = LAMPS.iter().find(|l| a[0].as_str() == Some(l.0)) else { return cx.refuse(No::Input, "Known are candle, warm white, cool white and daylight") };
    cx.note("The lower the number, the warmer and redder the light. The names on packages are not the same everywhere, the number is");
    let q = |n: i64| Expr::call("Quantity", vec![Expr::from(n), Expr::str("K")]);
    Ok(Out::Done(list(vec![rule("from", q(l.2)), rule("to", q(l.3))])))
}

// ---------- for plots ----------

/// Rows of colours for pictures of numbers. The first four are those of Matplotlib, given to the public domain (CC0).
const MAPS: &[(&str, &[&str])] = &[
    ("Viridis", &["#440154", "#482878", "#3e4989", "#31688e", "#26828e", "#1f9e89", "#35b779", "#6ece58", "#b5de2b", "#fde725"]), ("Magma", &["#000004", "#180f3d", "#440f76", "#721f81", "#9e2f7f", "#cd4071", "#f1605d", "#fd9668", "#feca8d", "#fcfdbf"]),
    ("Inferno", &["#000004", "#1b0c41", "#4a0c6b", "#781c6d", "#a52c60", "#cf4446", "#ed6925", "#fb9b06", "#f7d13d", "#fcffa4"]), ("Plasma", &["#0d0887", "#46039f", "#7201a8", "#9c179e", "#bd3786", "#d8576b", "#ed7953", "#fb9f3a", "#fdca26", "#f0f921"]),
    ("GrayTones", &["#000000", "#ffffff"]), ("BlueWhiteRed", &["#2166ac", "#ffffff", "#b2182b"]), ("Rainbow", &["#0000ff", "#00ffff", "#00ff00", "#ffff00", "#ff0000"])];
pub fn map(e: &Expr) -> Option<Vec<Rgb>> {
    let t = e.as_str()?.to_lowercase();
    MAPS.iter().find(|m| m.0.to_lowercase() == t).map(|m| m.1.iter().filter_map(|h| crate::read::text(h)).collect())
}
pub fn read_map(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"').to_lowercase();
    MAPS.iter().find(|m| m.0.to_lowercase() == t).map(|m| Expr::str(m.0))
}
pub fn data(_: &mut Cx, a: &[Expr]) -> R {
    let v = map(&a[0]).unwrap_or_default();
    let row = list(v.into_iter().map(out).collect());
    Ok(Out::Done(Expr::call("Function", vec![Expr::call("Blend", vec![row, Expr::call("Slot", vec![Expr::from(1)])])])))
}
pub fn data_at(_: &mut Cx, a: &[Expr]) -> R {
    done(along(&map(&a[0]).unwrap_or(vec![[0.0; 3]]), share(&a[1])))
}
/// Two or more colours: "red and blue", "red, yellow and blue", "rgb(1, 2, 3) + #fff".
pub fn read_many(t: &str) -> Option<Expr> {
    let mut depth = 0;
    let t: String = t.chars().map(|c| { depth += (c == '(') as i32 - (c == ')') as i32; if depth == 0 && matches!(c, ',' | '+' | '&') { '\n' } else { c } }).collect();
    let t = [" and ", " with ", " plus ", " to "].iter().fold(t, |t, w| t.replace(w, "\n"));
    let v = t.split('\n').map(str::trim).filter(|p| !p.is_empty()).map(|p| crate::read::read(p.strip_prefix("and ").unwrap_or(p))).collect::<Option<Vec<_>>>()?;
    (2..=12).contains(&v.len()).then(|| list(v))
}
pub fn is_many(e: &Expr) -> bool {
    e.is_list() && (1..=100).contains(&e.args().len()) && e.args().iter().all(crate::read::is)
}
pub fn said_many(e: &Expr) -> String {
    e.args().iter().map(crate::read::said).collect::<Vec<_>>().join(", ")
}
