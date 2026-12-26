//! What is printed on small parts: coloured bands, numbers such as 104 and 4R7, and the preferred values that can be bought.
use crate::read::{above, is, is_part, list, neat, number, rule};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// The colours of IEC 60062:2016: the name, how it looks, the digit, the power of ten, the tolerance in hundredths of a percent, and
/// the change with temperature in millionths for a degree. -1 where a colour does not have that meaning.
struct Colour(&'static str, &'static str, i32, i32, i64, i64);
const COLOURS: &[Colour] = &[
    Colour("black", "#111111", 0, 0, -1, 250), Colour("brown", "#7b3f00", 1, 1, 100, 100), Colour("red", "#d40000", 2, 2, 200, 50), Colour("orange", "#ff7f00", 3, 3, 5, 15),
    Colour("yellow", "#ffe000", 4, 4, 2, 25), Colour("green", "#008a2e", 5, 5, 50, 20), Colour("blue", "#0047c8", 6, 6, 25, 10), Colour("violet", "#8a2be2", 7, 7, 10, 5),
    Colour("grey", "#8c8c8c", 8, 8, 1, 1), Colour("white", "#ffffff", 9, 9, -1, -1), Colour("gold", "#c9a227", -1, -1, 500, -1), Colour("silver", "#c0c0c0", -1, -2, 1000, -1), Colour("pink", "#ff9ecb", -1, -3, -1, -1),
];
/// For the index: a text without one of these is none of this kind.
pub fn colour_names(f: &mut dyn FnMut(&str)) {
    COLOURS.iter().map(|c| c.0).chain(["gray", "purple"]).for_each(f)
}
fn colour(name: &str) -> Option<&'static Colour> {
    let n = match name.trim() { "gray" => "grey", "purple" => "violet", n => n };
    COLOURS.iter().find(|c| c.0 == n)
}
/// `brown black red gold`, `yellow-violet-red`, `green, blue, black, brown, brown`
pub fn bands(t: &str) -> Option<Expr> {
    let t = t.to_lowercase().replace([',', '-', '/', '|', '{', '}', '"'], " ").replace(" and ", " ");
    let v: Vec<Expr> = t.split_whitespace().map(|w| colour(w).map(|c| Expr::str(c.0))).collect::<Option<_>>()?;
    (3..=6).contains(&v.len()).then(|| list(v))
}
pub fn is_bands(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| (3..=6).contains(&v.len()) && v.iter().all(|c| c.as_str().is_some_and(|c| colour(c).is_some_and(|d| d.0 == c))))
}
pub fn said_bands(e: &Expr) -> String {
    e.args().iter().filter_map(Expr::as_str).collect::<Vec<_>>().join(" ")
}
/// The value, the tolerance and the change with temperature, or what is wrong with these bands.
fn worth(c: &[&Colour]) -> Result<(Rat, i64, Option<i64>), &'static str> {
    let digits = if c.len() < 5 { 2 } else { 3 };
    let mut n = 0;
    for d in &c[..digits] {
        if d.2 < 0 {
            return Err("Gold, silver and pink are no digits. Hold the resistor the other way round, with the band of gold or silver on the right");
        }
        n = 10 * n + d.2 as i64;
    }
    let tolerance = match c.get(digits + 1) { None => 2000, Some(t) if t.4 > 0 => t.4, _ => return Err("Black, white and pink are no tolerance. Hold the resistor the other way round, or look again at the last band") };
    let ppm = match c.get(digits + 2) { None => None, Some(t) if t.5 > 0 => Some(t.5), _ => return Err("White, gold, silver and pink say nothing about temperature. Look again at the last band") };
    Ok((&Rat::from(n) * &Rat::from(10).pow(c[digits].3 as i64), tolerance, ppm))
}
/// `± 5 %` from hundredths of a percent.
fn percent(t: i64) -> Expr {
    Expr::str(format!("± {} %", t as f64 / 100.0))
}
pub fn resistor(cx: &mut Cx, a: &[Expr]) -> R {
    let c: Vec<&Colour> = a[0].args().iter().filter_map(|c| colour(c.as_str()?)).collect();
    let (r, tolerance, ppm) = match worth(&c) { Ok(v) => v, Err(m) => return cx.refuse(No::Input, m) };
    let part = &r * &Rat::frac(tolerance, 10000);
    let mut v = vec![rule("resistance", neat(r.clone(), "ohm")), rule("tolerance", percent(tolerance)), rule("least", neat(&r - &part, "ohm")), rule("most", neat(&r + &part, "ohm"))];
    if let Some(p) = ppm {
        v.push(rule("change with temperature", Expr::str(format!("± {p} millionths for a degree"))));
    }
    if c.len() == 3 {
        cx.note("With three bands there is none for the tolerance, and that means ± 20 %");
    }
    if c.last().is_some_and(|l| matches!(l.0, "orange" | "yellow" | "grey")) && c.len() > 3 && c.len() < 6 {
        cx.note("Orange, yellow and grey as a tolerance are read by the standard of 2016. Older tables have other figures for them");
    }
    // Bands of brown and red can stand at either end
    let back: Vec<&Colour> = c.iter().rev().copied().collect();
    if let Some((x, ..)) = worth(&back).ok().filter(|w| c.len() > 4 && w.0 != r && back[0].2 > 0 && listed(&w.0) && w.1 <= 200) {
        cx.note(if listed(&r) { say!("Read from the other end it would be {x}. The band that stands a little apart is the last one", x = neat(x, "ohm")) } else { say!("There is hardly a resistor of this value. Read from the other end it would be {x}, which can be bought", x = neat(x, "ohm")) });
    } else if !r.is_zero() && !listed(&r) {
        cx.note("This is none of the usual values. Look at the colours again in good light: red, orange and brown are easily taken for each other");
    }
    Ok(Out::Done(list(v)))
}
pub fn colours_of(cx: &mut Cx, a: &[Expr]) -> R {
    let r = above(cx, &a[0], "ohm")?;
    let last = match a.get(1).map(|t| t.as_rat().map(|t| &t * &Rat::from(10_000))) {
        None => None,
        Some(t) => match COLOURS.iter().find(|c| c.4 > 0 && t == Some(Rat::from(c.4))) { Some(c) => Some(c.0), None => return cx.refuse(No::Input, "There is no colour for this tolerance. Usual are 1 %, 2 %, 5 % and 10 %, and finer ones of 0.5, 0.25 and 0.1 %") },
    };
    let mut rows = vec![];
    for digits in [2u32, 3] {
        let Some((n, k)) = split(&r, digits).filter(|x| (-3..=9).contains(&x.1)) else { continue };
        let ten = |p: i32| COLOURS.iter().find(|c| c.3 == p).map_or("", |c| c.0);
        let ds = (0..digits).rev().map(|p| COLOURS[(n / 10i64.pow(p) % 10) as usize].0);
        rows.push(rule(if digits == 2 { "four bands" } else { "five bands" }, Expr::str(ds.chain([ten(k)]).chain(last).collect::<Vec<_>>().join(" "))));
    }
    if rows.is_empty() {
        return cx.refuse(No::Input, "The bands have room for two or three digits and powers of ten from a thousandth to a thousand million. This value does not fit");
    }
    if last.is_none() { cx.note("One more band follows for the tolerance: gold for 5 %, brown for 1 %") }
    Ok(Out::Done(list(rows)))
}
/// `r` as a whole number of so many digits times a power of ten.
fn split(r: &Rat, digits: u32) -> Option<(i64, i32)> {
    let k = r.to_f64().log10().floor() as i32 + 1 - digits as i32;
    [k - 1, k, k + 1].into_iter().find_map(|k| {
        let n = r * &Rat::from(10).pow(-k as i64);
        let n = n.is_int().then(|| Expr::rat(n).as_i64())??;
        (10i64.pow(digits - 1)..10i64.pow(digits)).contains(&n).then_some((n, k))
    })
}

/// A resistor with its bands in their colours.
pub fn picture(_: &mut Cx, a: &[Expr]) -> R {
    let xy = |x: f64, y: f64| list(vec![Expr::real(x), Expr::real(y)]);
    let paint = |h: &str| Expr::call("RGBColor", vec![Expr::str(h)]);
    let bar = |x: f64, y: f64, w: f64, h: f64| Expr::call("Rectangle", vec![xy(x, y), xy(x + w, y + h)]);
    let c = a[0].args();
    let mut v = vec![paint("#9a9a9a"), bar(-1.5, 0.9, 13.0, 0.2), paint("#e3c9a0"), bar(0.0, 0.0, 10.0, 2.0)];
    // The last band, for the tolerance, stands apart
    let step = 7.0 / c.len() as f64;
    for (k, name) in c.iter().filter_map(Expr::as_str).enumerate() {
        let x = 0.7 + k as f64 * step + if k + 1 == c.len() && c.len() > 3 { 1.0 } else { 0.0 };
        v.extend([paint(colour(name).map_or("#000000", |c| c.1)), bar(x, 0.0, 0.8, 2.0)]);
        v.extend([Expr::sym("Black"), Expr::call("Text", vec![Expr::str(name), xy(x + 0.4, if k % 2 == 0 { -0.5 } else { 2.5 })])]);
    }
    let range = list(vec![xy(-1.5, 11.5), xy(-1.2, 3.2)]);
    Ok(Out::Done(Expr::call("Graphics", vec![list(v), Expr::call("Rule", vec![Expr::sym("PlotRange"), range]), Expr::call("Rule", vec![Expr::sym("AspectRatio"), Expr::rat(Rat::frac(34, 100))])])))
}

// ---------- numbers on parts ----------

const LETTERS: &[(char, &str)] = &[('B', "± 0.1 pF"), ('C', "± 0.25 pF"), ('D', "± 0.5 pF"), ('F', "± 1 %"), ('G', "± 2 %"), ('J', "± 5 %"), ('K', "± 10 %"), ('M', "± 20 %"), ('Z', "- 20 % to + 80 %")];
/// `103`, `4R7`, `1002`, `01C`, `104K`, `4n7`
pub fn mark(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"').to_uppercase();
    ((1..=5).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_alphanumeric()) && t.bytes().any(|b| b.is_ascii_digit()) && t.bytes().filter(u8::is_ascii_alphabetic).count() < 3).then(|| Expr::str(t))
}
fn digits(t: &str) -> Option<i64> {
    if !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()) { t.parse().ok() } else { None }
}
/// `4R7` is 4.7: the letter stands where the point would be.
fn pointed(t: &str, c: char) -> Option<Rat> {
    let (a, b) = t.split_once(c)?;
    let n = digits(&format!("{a}{b}"))?;
    Some(&Rat::from(n) * &Rat::from(10).pow(-(b.len() as i64)))
}
pub fn smd(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let ten = |n: i64, k: i64| &Rat::from(n) * &Rat::from(10).pow(k);
    let plain = |t: &str| digits(t).map(|n| ten(n / 10, n % 10));
    let e96 = |t: &str| {
        let (n, m) = (digits(t.get(..2)?)?, t.get(2..)?);
        let k = match m { "Z" => -3, "Y" | "R" => -2, "X" | "S" => -1, "A" => 0, "B" | "H" => 1, "C" => 2, "D" => 3, "E" => 4, "F" => 5, _ => return None };
        Some(ten(*series(96)?.get(usize::try_from(n - 1).ok()?)?, k))
    };
    let (r, how) = if t.bytes().all(|b| b == b'0') {
        (Rat::zero(), "Only zeros: a bridge without resistance")
    } else if let Some(r) = pointed(t, 'R').filter(|_| t.len() > 1 && t.len() < 5) {
        (r, "The R stands where the point is")
    } else if let Some(r) = [('K', 3), ('M', 6)].iter().find_map(|(c, k)| Some(&pointed(t, *c)? * &ten(1, *k))).filter(|_| !t.ends_with(['K', 'M']) && !t.starts_with(['K', 'M'])) {
        (r, "The K for thousand or the M for million stands where the point is")
    } else if let Some(r) = plain(t).filter(|_| t.len() == 3) {
        (r, "Two digits, and the third says how many zeros follow; such parts have mostly 5 %")
    } else if let Some(r) = plain(t).filter(|_| t.len() == 4) {
        (r, "Three digits, and the fourth says how many zeros follow; such parts have mostly 1 %")
    } else if let Some(r) = e96(t).filter(|_| t.len() == 3) {
        (r, "By EIA-96: the two digits are a place in the list of E96 values, the letter is a power of ten, and the part has 1 %")
    } else {
        return cx.refuse(No::Input, "This is no code of a resistor that is known here. These are: 103, 1002, 4R7, 4K7, 01C");
    };
    cx.note(how);
    if t.len() == 3 && digits(t).is_some_and(|n| n % 10 == 0 && n > 0) {
        cx.note("The 0 at the end means that no zero follows");
    }
    Ok(Out::Done(neat(r, "ohm")))
}
pub fn capacitor(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let last = t.chars().last().filter(|c| c.is_ascii_alphabetic());
    let sure = last.and_then(|c| LETTERS.iter().find(|l| l.0 == c)).map(|l| l.1);
    let body = if sure.is_some() { &t[..t.len() - 1] } else { t };
    let pico = |n: i64, k: i64| &Rat::from(n) * &Rat::from(10).pow(k - 12);
    let c = if let Some(n) = digits(body).filter(|_| body.len() == 3) {
        match n % 10 { 7 => None, 8 => Some(pico(n / 10, -2)), 9 => Some(pico(n / 10, -1)), k => Some(pico(n / 10, k)) }
    } else if let Some(n) = digits(body).filter(|_| body.len() < 3) {
        Some(pico(n, 0))
    } else {
        [('R', -12), ('P', -12), ('N', -9), ('U', -6)].iter().find_map(|(c, k)| Some(&pointed(body, *c)? * &Rat::from(10).pow(*k)))
    };
    let Some(c) = c.filter(|c| *c > Rat::zero()) else { return cx.refuse(No::Input, "This is no code of a capacitor that is known here. These are: 104, 104K, 47, 4R7, 4n7") };
    if body.len() == 3 && digits(body).is_some() {
        cx.note("Two digits, and the third says how many zeros follow, all in picofarads");
    }
    match sure { Some(s) => cx.note(say!("The letter at the end is the tolerance: {s}", s)), None => cx.note("In picofarads, as on small ceramic and film capacitors. Large ones have their value and unit printed on them") }
    Ok(Out::Done(neat(c, "F")))
}
/// The three digits that stand on a small capacitor.
pub fn capacitor_mark(cx: &mut Cx, a: &[Expr]) -> R {
    let p = &above(cx, &a[0], "F")? * &Rat::from(10).pow(12);
    match split(&p, 2) {
        Some((n, k)) if (0..=6).contains(&k) => Ok(Out::Done(Expr::str(format!("{n}{k}")))),
        Some((n, -1)) => Ok(Out::Done(Expr::str(format!("{}R{}", n / 10, n % 10)))),
        _ => cx.refuse(No::Input, "Such a code has two digits and the number of zeros, in picofarads. This value does not fit"),
    }
}

// ---------- preferred values ----------

const E24: [i64; 24] = [10, 11, 12, 13, 15, 16, 18, 20, 22, 24, 27, 30, 33, 36, 39, 43, 47, 51, 56, 62, 68, 75, 82, 91];
/// The values of a decade as whole numbers: 10 to 91, or 100 to 988 from E48 on.
fn series(n: usize) -> Option<Vec<i64>> {
    match n {
        3 | 6 | 12 | 24 => Some(E24.iter().step_by(24 / n).copied().collect()),
        // Rounded powers, with one exception that the standard has
        48 | 96 | 192 => Some((0..n).map(|k| (100.0 * 10f64.powf(k as f64 / n as f64)).round() as i64).map(|v| if v == 919 { 920 } else { v }).collect()),
        _ => None,
    }
}
/// E12, e24, E96
pub fn series_name(t: &str) -> Option<Expr> {
    let n = t.trim().to_lowercase().strip_prefix('e')?.trim().parse().ok()?;
    series(n).map(|_| Expr::str(format!("E{n}")))
}
pub fn is_series(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| series_name(t).as_ref() == Some(e))
}
fn values(e: &Expr) -> Vec<i64> {
    e.as_str().and_then(|t| t[1..].parse().ok()).and_then(series).unwrap_or_default()
}
/// Is this a value of E24 or E96?
fn listed(r: &Rat) -> bool {
    split(r, 2).is_some_and(|x| E24.contains(&x.0)) || split(r, 3).is_some_and(|x| series(96).is_some_and(|s| s.contains(&x.0)))
}
pub fn all_values(cx: &mut Cx, a: &[Expr]) -> R {
    let v = values(&a[0]);
    let size = if v[0] == 10 { 10 } else { 100 };
    cx.note("These times 1, 10, 100 and so on, and a tenth or a hundredth of them");
    Ok(Out::Done(list(v.into_iter().map(|n| Expr::rat(Rat::frac(n, size))).collect())))
}
/// The neighbours of a value in a series: the largest that is not above it, and the smallest that is not below.
pub fn around(r: &Rat, series: &Expr) -> (Rat, Rat) {
    let v = values(series);
    let size = if v[0] == 10 { 1 } else { 2 };
    let k = r.to_f64().log10().floor() as i64;
    let all: Vec<Rat> = (k - 1..=k + 1).flat_map(|k| v.iter().map(move |n| &Rat::from(*n) * &Rat::from(10).pow(k - size)).collect::<Vec<_>>()).collect();
    let below = all.iter().filter(|x| *x <= r).max().cloned().unwrap_or_else(|| r.clone());
    let up = all.iter().filter(|x| *x >= r).min().cloned().unwrap_or_else(|| r.clone());
    (below, up)
}
pub fn nearest(cx: &mut Cx, a: &[Expr]) -> R {
    let unit = if is_part(&a[0]) { ["ohm", "F", "H"].into_iter().find(|u| is(&a[0], u)).unwrap_or("ohm") } else { "ohm" };
    let r = number(cx, &a[0], unit)?;
    if r <= Rat::zero() {
        return cx.refuse(No::Input, "This value has to be above 0");
    }
    let (low, high) = around(&r, &a[1]);
    // By ratio, as the series is made: 4.9 is nearer to 5.1 than to 4.7
    let best = if &high * &low <= &r * &r { high.clone() } else { low.clone() };
    let off = &(&(&best - &r) * &r.recip()) * &Rat::from(100);
    let mut v = vec![rule("nearest", neat(best.clone(), unit))];
    if low == high {
        cx.note("This is itself a value of the series");
    } else {
        v.extend([rule("next below", neat(low, unit)), rule("next above", neat(high, unit)), rule("off by", Expr::str(format!("{:+.1} %", off.to_f64())))]);
    }
    Ok(Out::Done(list(v)))
}
/// For what a resistor has to be at least: the next value above.
pub fn next_up(r: &Rat) -> Expr {
    neat(around(r, &Expr::str("E24")).1, "ohm")
}
/// The bare colours without the word resistor: at least four, of which the last is a usual tolerance, so that it is no flag.
pub fn bare(t: &str) -> Option<Expr> {
    let b = bands(t).filter(|b| b.args().len() >= 4 && b.args().last().and_then(Expr::as_str).is_some_and(|c| matches!(c, "gold" | "silver" | "brown" | "red")))?;
    Some(Expr::call("BandedResistor", vec![b]))
}
