//! Sizes that people have agreed on: paper, shoes, clothes, rings, pictures.
use crate::read::*;
use crate::shop::{done, round};
use quod_area::draw::Picture;
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

// ---------- paper ----------

/// Millimetres. A0 is one square metre with sides as 1 to the root of 2, B0 has a side of 1 m, C lies between them; each next
/// one is the last cut in half, with what is less than a millimetre dropped.
fn iso(name: &str) -> Option<[i64; 2]> {
    let mut it = name.chars();
    let mut s = match it.next()? { 'a' => [841, 1189], 'b' => [1000, 1414], 'c' => [917, 1297], _ => return None };
    let n = it.as_str().parse::<usize>().ok().filter(|n| *n <= 10 && it.as_str().len() < 3)?;
    for _ in 0..n {
        s = [s[1] / 2, s[0]];
    }
    Some(s)
}
/// Sizes with a name of their own: in tenths of a millimetre, with their inches where they are defined in them.
const NAMED: &[(&str, &str, [i64; 2], Option<[(i64, i64); 2]>)] = &[
    ("letter|us letter|ansi a|american letter", "US Letter", [2159, 2794], Some([(17, 2), (11, 1)])), ("legal|us legal", "US Legal", [2159, 3556], Some([(17, 2), (14, 1)])),
    ("tabloid|ledger|11x17|ansi b", "Tabloid (Ledger)", [2794, 4318], Some([(11, 1), (17, 1)])), ("half letter|statement|invoice", "Half Letter", [1397, 2159], Some([(11, 2), (17, 2)])),
    ("ansi c", "ANSI C", [4318, 5588], Some([(17, 1), (22, 1)])), ("ansi d", "ANSI D", [5588, 8636], Some([(22, 1), (34, 1)])), ("ansi e", "ANSI E", [8636, 11176], Some([(34, 1), (44, 1)])),
    ("dl", "DL", [1100, 2200], None),
];
pub fn read_paper(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let mut low = low.as_str();
    for w in ["a sheet of ", "an ", "a ", "envelope ", "paper ", "din ", "iso "] {
        low = low.strip_prefix(w).unwrap_or(low);
    }
    for w in [" envelopes", " envelope", " poster", " paper", " sheets", " sheet", " page", " pages", " size", " format"] {
        low = low.strip_suffix(w).unwrap_or(low);
    }
    if iso(low).is_some() {
        return Some(Expr::str(low.to_uppercase()));
    }
    // An envelope for a letter is no sheet of the size Letter
    if t.to_lowercase().contains("envelope") && low != "dl" {
        return None;
    }
    NAMED.iter().find(|n| n.0.split('|').any(|x| x == low)).map(|n| Expr::str(n.1))
}
pub fn is_paper(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| paper(t).is_some())
}
/// Tenths of a millimetre.
fn paper(t: &str) -> Option<[i64; 2]> {
    iso(&t.to_lowercase()).map(|s| s.map(|x| 10 * x)).or_else(|| NAMED.iter().find(|n| n.1 == t).map(|n| n.2))
}
const TENTH: i64 = 10;
pub fn paper_size(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    let Some(s) = paper(name) else { return cx.refuse(No::Input, "This paper is not in the list. It has A0 to A10, B0 to B10, C0 to C10, DL, Letter, Legal, Tabloid, Half Letter and ANSI C to E") };
    let mm = |x: i64| rat(Rat::frac(x, TENTH), "mm");
    let inch = |x: i64| Expr::rat(round(&(&Rat::frac(x, TENTH) / &Rat::frac(254, 10)), 2));
    match NAMED.iter().find(|n| n.1 == name) {
        Some((.., Some(_))) => cx.note("Defined in inches: US paper by ANSI/ASME Y14.1 or by custom"),
        Some(_) => cx.note("An envelope for A4 folded in three, by DIN 678"),
        None if name.starts_with('C') => cx.note("By ISO 269: C sizes are envelopes, and C4 takes an A4 sheet flat"),
        None => cx.note("By ISO 216: each size is the one before it cut in half, and all have the same shape"),
    }
    let cm = |x: i64| plain(&Expr::rat(Rat::frac(x, 10 * TENTH)));
    done(list(vec![rule("width", mm(s[0])), rule("height", mm(s[1])), rule("in centimetres", Expr::str(format!("{} x {}", cm(s[0]), cm(s[1])))), rule("in inches", Expr::str(format!("{} x {}", plain(&inch(s[0])), plain(&inch(s[1]))))), rule("area", rat(round(&Rat::frac(s[0] * s[1], 100_000_000), 4), "m^2"))]))
}
pub fn paper_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let name = a[0].as_str().unwrap_or("");
    let Some(s) = paper(name) else { return cx.refuse(No::Input, "This paper is not in the list") };
    let (other, o) = if name == "A4" { ("US Letter", [2159, 2794]) } else { ("A4", [2100, 2970]) };
    let [w, h, v, k] = [s[0], s[1], o[0], o[1]].map(|x| x as f64 / 10.0);
    let (far, up) = (w.max(v), h.max(k));
    let frame = |w: f64, h: f64| [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h], [0.0, 0.0]];
    let p = Picture::new([-0.1 * far, 1.15 * far], [-0.12 * up, 1.1 * up]).area(frame(w, h), "faint").line(frame(w, h), "series1", 3.0).line(frame(v, k), "series2", 1.5)
        .text([w / 2.0, -0.07 * up], format!("{name}: {} x {} mm", plain(&Expr::frac(s[0], 10)), plain(&Expr::frac(s[1], 10))), "ink", 0).text([v / 2.0, k + 0.03 * up], other, "series2", 0);
    done(p.say(say!("{name} beside {other}, both upright from the same corner", name, other)).done())
}
pub fn paper_weight(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(s), Some(n)) = (paper(a[0].as_str().unwrap_or("")), a[2].as_i64().filter(|n| (1..=1_000_000_000).contains(n))) else { return cx.refuse(No::Input, "Write a paper such as A4 and a whole number of sheets") };
    let g = &(&number(cx, &a[1], "g/m^2")? * &Rat::frac(s[0] * s[1], 100_000_000)) * &Rat::from(n);
    cx.note(say!("{g} for a square metre, times the area of {n} sheets. Moisture and the maker change it by some hundredths", g = &a[1], n));
    done(if g >= Rat::from(1000) { rat(round(&(&g * &Rat::frac(1, 1000)), 3), "kg") } else { rat(round(&g, 2), "g") })
}
pub fn read_grammage(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let n = ["gsm", "g/m2", "g/m^2", "g/m²", "grams", "gram", "g"].iter().find_map(|u| low.strip_suffix(u))?;
    let r = quod_area::unit::exact(n.trim())?.as_rat()?;
    Some(rat(r, "g/m^2")).filter(is_grammage)
}
pub fn is_grammage(e: &Expr) -> bool {
    is(e, "g/m^2")
}

// ---------- shoes ----------

const MAKERS: &str = "Sizes are agreements and differ between makers and even between two models, so look at the table of the maker and compare the length of the foot in centimetres";
/// `eu`, `us men's`, `women's us`, `uk kids`
pub fn read_shoe(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace(['\'', '\u{2019}'], "");
    let (mut land, mut who) = ("", "");
    for w in low.split_whitespace() {
        match w {
            "eu" | "european" | "europe" | "eur" | "continental" | "german" | "french" if land.is_empty() => land = "EU",
            "us" | "usa" | "american" | "america" | "u.s." if land.is_empty() => land = "US",
            "uk" | "british" | "english" | "u.k." | "britain" if land.is_empty() => land = "UK",
            "cm" | "mondopoint" | "japan" | "japanese" | "jp" if land.is_empty() => land = "cm",
            "men" | "mens" | "man" | "male" if who.is_empty() => who = "men",
            "women" | "womens" | "woman" | "ladies" | "female" | "lady" if who.is_empty() => who = "women",
            "kids" | "kid" | "children" | "childrens" | "childs" | "child" | "toddler" if who.is_empty() => who = "children",
            "size" | "sizes" | "sizing" => {}
            _ => return None,
        }
    }
    Some(Expr::str(match (land, who) { ("", "") => return None, ("", w) => w.to_string(), (l, "") => l.into(), (l, w) => format!("{l} {w}") }))
}
pub fn is_shoe(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == "any" || read_shoe(t).is_some_and(|x| x == *e))
}
/// Millimetres of the last inside a shoe, by the two rules in use: the size counts the last, or it counts the foot with the
/// room that ISO/TS 19407 takes, two sizes.
#[derive(Clone, Copy)]
struct Scale {
    /// Millimetres of one size, and the size that a length of 0 would have.
    step: f64,
    zero: f64,
}
const EU: Scale = Scale { step: 20.0 / 3.0, zero: 0.0 };
const fn corn(zero: f64) -> Scale {
    Scale { step: 25.4 / 3.0, zero }
}
/// The scales of a name. American women have two, half a size apart.
fn scales(land: &str, who: &str) -> Vec<Scale> {
    match (land, who) {
        ("EU", _) => vec![EU],
        ("UK", "children") => vec![corn(12.0)],
        ("UK", _) => vec![corn(25.0)],
        ("US", "children") => vec![corn(11.75)],
        ("US", "women") => vec![corn(23.0), corn(22.5)],
        _ => vec![corn(24.0)],
    }
}
fn half(x: f64) -> f64 {
    (x * 2.0).round() / 2.0
}
fn range(v: &[f64]) -> Expr {
    let (a, b) = (v.iter().copied().fold(f64::MAX, f64::min), v.iter().copied().fold(f64::MIN, f64::max));
    let t = |x: f64| plain(&Expr::real(x));
    Expr::str(if a == b { t(a) } else { format!("{} to {}", t(a), t(b)) })
}
pub fn shoe(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = quod_area::draw::num(&a[0]).filter(|n| *n > 0.0) else { return cx.refuse(No::Input, "The size is a number above 0") };
    let (from, to) = (a[1].as_str().unwrap_or("any"), a[2].as_str().unwrap_or("any"));
    let cut = |t: &str| -> (String, String) { let (l, w) = t.split_once(' ').unwrap_or((t, "")); if ["men", "women", "children"].contains(&l) { (String::new(), l.into()) } else { (l.into(), w.into()) } };
    let ((mut land, mut who), (goal, other)) = (cut(from), cut(to));
    if land == "any" { land.clear() }
    if who.is_empty() { who = other.clone() }
    if land.is_empty() {
        if !(33.0..=52.0).contains(&n) && !(who == "children" && (16.0..33.0).contains(&n)) {
            return cx.refuse(No::Input, "Say which size this is: EU, UK, US men's or US women's");
        }
        land = "EU".into();
        cx.note("Read as a European size");
    }
    if land == "EU" && n < 33.0 && who.is_empty() { who = "children".into() }
    let fits = match (land.as_str(), who.as_str()) { ("EU", _) => (15.0..=52.0).contains(&n), ("cm", _) => (9.0..=35.0).contains(&n), (_, "children") => (0.0..=14.0).contains(&n), _ => (1.0..=18.0).contains(&n) };
    if !fits {
        return cx.refuse(No::Input, "There is no such shoe size. European sizes go from 15 to 52, British and American ones for adults from 1 to 18");
    }
    let sexes: Vec<&str> = if who.is_empty() { vec!["men", "women"] } else { vec![who.as_str()] };
    if land == "US" && who.is_empty() {
        cx.note("Read as an American men's size. For women it is another: write US women's");
    }
    let given = scales(&land, if land == "US" && who.is_empty() { "men" } else { &who });
    // The same last, and the same foot: the two ways differ by what is left free in front of the toes
    let lasts: Vec<f64> = if land == "cm" { vec![] } else { given.iter().map(|s| (n + s.zero) * s.step).collect() };
    let foot: Vec<f64> = if land == "cm" { vec![n * 10.0] } else { given.iter().zip(&lasts).map(|(s, l)| l - 2.0 * s.step).collect() };
    let size = |land: &str, who: &str| -> Vec<f64> {
        scales(land, who).iter().flat_map(|s| lasts.iter().copied().chain(foot.iter().map(|f| f + 2.0 * s.step)).map(|l| half(l / s.step - s.zero)).collect::<Vec<_>>()).collect()
    };
    let mut out = vec![];
    let mut put = |l: &str, w: &str| if !(l == land && (l != "US" || who == w || sexes.len() == 2 && w == "men")) {
        let name = match (l, w) { ("US", "men") => "US men's".to_string(), ("US", "women") => "US women's".into(), ("US", _) => "US children's".into(), ("UK", "children") => "UK children's".into(), (l, _) => l.into() };
        out.push(rule(name, range(&size(l, w))));
    };
    let one = |l: &str| goal.is_empty() || goal == "any" || goal == l;
    if one("EU") { put("EU", "") }
    if one("UK") { put("UK", sexes[0]) }
    if one("US") { sexes.iter().for_each(|w| put("US", w)) }
    let cm: Vec<f64> = foot.iter().map(|f| (f / 5.0).round() / 2.0).collect();
    if land != "cm" { out.push(rule("length of the foot in cm", range(&cm))) }
    if out.is_empty() { return cx.refuse(No::Input, "This is the same system twice") }
    if out.len() > 1 || land == "cm" {
        cx.note("Two rules are in use, and where they differ both are shown: a size counts the length of the last (EU: 2/3 cm, UK and US: 1/3 inch), or it starts from the foot as ISO/TS 19407 does");
    }
    cx.note(MAKERS);
    done(list(out))
}
pub fn foot(cx: &mut Cx, a: &[Expr]) -> R {
    let cm = number(cx, &a[0], "cm")?;
    if !(8.0..=36.0).contains(&cm.to_f64()) {
        return cx.refuse(No::Input, "A foot is between 8 and 36 cm long");
    }
    let mm = cm.to_f64() * 10.0;
    let at = |l: &str, w: &str| range(&scales(l, w).iter().map(|s| half((mm + 2.0 * s.step) / s.step - s.zero)).collect::<Vec<_>>());
    let small = mm < 208.0;
    cx.note("By ISO/TS 19407: the foot from heel to toe, plus two sizes of room");
    cx.note(MAKERS);
    done(list(if small { vec![rule("EU", at("EU", "")), rule("UK children's", at("UK", "children")), rule("US children's", at("US", "children"))] } else { vec![rule("EU", at("EU", "")), rule("UK", at("UK", "")), rule("US men's", at("US", "men")), rule("US women's", at("US", "women"))] }))
}

/// The same for women, whose American sizes are others than those of men.
pub fn womens_shoe(cx: &mut Cx, a: &[Expr]) -> R {
    let of = |e: &Expr| format!("{} women", e.as_str().and_then(|t| t.split(' ').next()).unwrap_or("any"));
    let from = if a[1].as_str() != Some("any") { of(&a[1]) } else if quod_area::draw::num(&a[0]).is_some_and(|n| n < 20.0) {
        cx.note("Read as an American size. A British 6 is about an American 8 for women: write uk if it is one");
        "US women".into()
    } else { "EU women".into() };
    shoe(cx, &[a[0].clone(), Expr::str(from), Expr::str(of(&a[2]))])
}
/// "eu 38 in us women's" is said of shoes and of clothes.
pub fn womens_38(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Read as a shoe size. For clothes ask for the dress size, which is another number");
    womens_shoe(cx, a)
}

// ---------- clothes ----------

/// Jeans are named in inches; what a waistband really measures is up to the maker.
pub fn jeans(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args().iter().zip(["waist", "leg, inside"]).filter_map(|(n, w)| Some(rule(w, rat(quod_num::Rat::from((n.as_i64()? * 254 + 50) / 100), "cm")))).collect();
    cx.note("The numbers are inches, 2.54 cm each. Many makers cut the waist some centimetres wider than the number says");
    done(list(v))
}
/// `us`, `uk`, `de`, `fr`, `it`; "eu" means the German numbers in most shops
pub fn read_land(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let low = ["sizes", "size", "sizing"].iter().fold(low.as_str(), |s, w| s.trim_end_matches(w).trim());
    Some(Expr::str(match low {
        "us" | "usa" | "american" | "america" => "US", "uk" | "british" | "britain" | "english" => "UK", "eu" | "european" | "europe" => "EU", "de" | "german" | "germany" => "DE",
        "fr" | "french" | "france" => "FR", "it" | "italian" | "italy" => "IT", _ => return None,
    }))
}
pub fn is_land(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| ["US", "UK", "EU", "DE", "FR", "IT", "all"].contains(&t))
}
const SHOPS: &str = "A rule that shops use, and no standard: makers differ by a size or two. Measure bust, waist and hips and look at the table of the shop";
pub fn dress(cx: &mut Cx, a: &[Expr]) -> R {
    // What is added to the American number
    const MORE: [(&str, i64); 5] = [("US", 0), ("UK", 4), ("DE", 30), ("FR", 32), ("IT", 36)];
    let of = |l: &str| MORE.iter().find(|m| m.0 == if l == "EU" { "DE" } else { l }).map(|m| m.1);
    let (Some(n), Some(more)) = (a[0].as_i64().filter(|n| (0..1000).contains(n)), of(a[1].as_str().unwrap_or(""))) else { return cx.refuse(No::Input, "The size is a whole number, and its country is US, UK, DE, FR or IT") };
    let us = n - more;
    if !(0..=30).contains(&us) || us % 2 != 0 {
        return cx.refuse(No::Input, "There is no such size. American ones for women are even numbers from 0 to 30, British ones from 4, German from 30, French from 32 and Italian from 36");
    }
    if a[1..].iter().any(|x| x.as_str() == Some("EU")) {
        cx.note("EU is taken as the German number, which most shops mean; France counts 2 more and Italy 6 more");
    }
    cx.note(SHOPS);
    let name = |l: &str| match l { "DE" => "EU (Germany)", "FR" => "France", "IT" => "Italy", l => if l == "US" { "US" } else { "UK" } }.to_string();
    let to = a[2].as_str().unwrap_or("all");
    if let Some(m) = of(to) {
        return done(Expr::from(us + m));
    }
    done(list(MORE.iter().filter(|m| m.1 != more).map(|m| rule(name(m.0), Expr::from(us + m.1))).collect()))
}
pub fn suit(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), from) = (a[0].as_i64().filter(|n| (0..1000).contains(n)), a[1].as_str().unwrap_or("")) else { return cx.refuse(No::Input, "The size is a whole number") };
    let island = matches!(from, "US" | "UK");
    let (chest, eu) = if island { (n, n + 10) } else { (n - 10, n) };
    if !(30..=60).contains(&chest) || from == "FR" || from == "all" {
        return cx.refuse(No::Input, "Men's jackets go from 30 to 60 in the US and the UK, and from 40 to 70 in Germany and Italy");
    }
    cx.note("The British and American number is the chest in inches; the European one is half the chest in centimetres, about 10 more");
    cx.note("A rule that shops use: makers and cuts differ by a size");
    let to = a[2].as_str().unwrap_or("all");
    done(match to { "US" | "UK" => Expr::from(chest), "all" => list(if island { vec![rule("EU", Expr::from(eu)), rule("chest in cm, about", Expr::from((chest * 254 + 50) / 100))] } else { vec![rule("UK and US", Expr::from(chest)), rule("chest in cm, about", Expr::from(2 * eu))] }), _ => Expr::from(eu) })
}
pub fn collar(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_rat().filter(|n| *n > Rat::from(0)) else { return cx.refuse(No::Input, "The size is a number above 0") };
    let inch = Rat::frac(254, 100);
    cx.note("Shirt sizes of men are the length of the collar: in centimetres in Europe, in inches in the US and the UK");
    done(if n < Rat::from(25) {
        if n < Rat::from(11) { return cx.refuse(No::Input, "Collars go from 11 to 22 inches, or from 28 to 56 cm") }
        list(vec![rule("EU", Expr::rat(round(&(&n * &inch), 0))), rule("collar", rat(round(&(&n * &inch), 1), "cm"))])
    } else {
        if n > Rat::from(56) || n < Rat::from(28) { return cx.refuse(No::Input, "Collars go from 11 to 22 inches, or from 28 to 56 cm") }
        // Makers count half inches
        list(vec![rule("US and UK", Expr::rat(&round(&(&(&n / &inch) * &Rat::from(2)), 0) * &Rat::frac(1, 2))), rule("collar", rat(round(&(&n / &inch), 2), "in"))])
    })
}
/// `us 7`, `uk n 1/2`, `eu 54`
pub fn read_ring(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace("ring", " ").replace("size", " ");
    let v: Vec<&str> = low.split_whitespace().collect();
    let land = |w: &str| match w { "us" | "american" | "usa" => Some("US"), "uk" | "british" => Some("UK"), "eu" | "european" | "iso" | "french" => Some("EU"), _ => None };
    let k = v.iter().position(|w| land(w).is_some())?;
    let rest: Vec<&str> = v.iter().enumerate().filter(|x| x.0 != k).map(|x| *x.1).collect();
    let (l, r) = (land(v[k])?, rest.join(" "));
    let value = if l == "UK" {
        let r = r.replace("½", " 1/2").replace("1/2", " 1/2");
        let mut w = r.split_whitespace();
        let c = w.next().filter(|c| c.len() == 1 && c.starts_with(|c: char| c.is_ascii_lowercase()))?.to_uppercase();
        match (w.next(), w.next()) { (None, _) => Expr::str(c), (Some("1/2"), None) => Expr::str(format!("{c} 1/2")), _ => return None }
    } else {
        let (a, b) = r.split_once(' ').unwrap_or((&r, ""));
        let n = quod_area::unit::exact(a)?.as_rat()?;
        if b.is_empty() { Expr::rat(n) } else { Expr::rat(&n + &quod_area::unit::exact(b)?.as_rat()?) }
    };
    Some(list(vec![Expr::str(l), value])).filter(is_ring)
}
/// Millimetres round the inside.
fn inside(e: &Expr) -> Option<f64> {
    let [l, v] = e.args_of("List")? else { return None };
    let c = match l.as_str()? {
        "EU" => quod_area::draw::num(v)?,
        "US" => std::f64::consts::PI * (11.63 + 0.8128 * quod_area::draw::num(v)?),
        "UK" => { let t = v.as_str()?; 37.5 + 1.25 * (t.bytes().next()?.wrapping_sub(b'A') as f64 + if t.ends_with("1/2") { 0.5 } else { 0.0 }) }
        _ => return None,
    };
    Some(c).filter(|c| (36.0..=80.0).contains(c))
}
pub fn is_ring(e: &Expr) -> bool {
    inside(e).is_some()
}
pub fn said_ring(e: &Expr) -> String {
    match e.args_of("List") { Some([l, v]) => format!("{} {}", l.as_str().unwrap_or(""), v.as_str().map_or_else(|| plain(v), String::from)), _ => e.to_string() }
}
fn rings(cx: &mut Cx, c: f64, but: &str) -> R {
    let d = c / std::f64::consts::PI;
    let us = ((d - 11.63) / 0.8128 * 4.0).round() / 4.0;
    let k = ((c - 37.5) / 1.25 * 2.0).round() as i64;
    let uk = if (0..52).contains(&k) { format!("{}{}", (b'A' + (k / 2) as u8) as char, if k % 2 == 1 { " 1/2" } else { "" }) } else { "none".into() };
    let mut v = vec![("EU", Expr::rat(Rat::frac((c * 2.0).round() as i64, 2))), ("US", Expr::rat(Rat::frac((us * 4.0) as i64, 4))), ("UK", Expr::str(uk)), ("inner diameter in mm", Expr::rat(Rat::frac((d * 10.0).round() as i64, 10)))];
    v.retain(|x| x.0 != but && !(x.0 == "US" && us < 0.0));
    cx.note("EU sizes are the length round the inside in millimetres (ISO 8653), American ones count 0.032 inch of diameter, British ones 1.25 mm of length for a letter (BS 6820). Each is rounded to its nearest step");
    cx.note("A wide ring sits tighter, and fingers are thicker when it is warm");
    done(list(v.into_iter().map(|(n, x)| rule(n, x)).collect()))
}
pub fn ring(cx: &mut Cx, a: &[Expr]) -> R {
    match inside(&a[0]) { Some(c) => rings(cx, c, a[0].args()[0].as_str().unwrap_or("")), None => cx.refuse(No::Input, "Write the ring as {\"US\", 7}, {\"UK\", \"N 1/2\"} or {\"EU\", 54}") }
}
pub fn ring_inside(cx: &mut Cx, a: &[Expr]) -> R {
    let d = number(cx, &a[0], "mm")?.to_f64();
    // No finger is 40 mm thick: that is the length round it
    let round = d >= 36.0;
    let c = if round { cx.note("Read as the length round the finger, which is the size in Europe"); d } else { d * std::f64::consts::PI };
    if (36.0..=80.0).contains(&c) { rings(cx, c, if round { "EU" } else { "inner diameter in mm" }) } else { cx.refuse(No::Input, "The inside of a ring is 11.5 to 25 mm across, or 36 to 80 mm round") }
}

// ---------- pictures ----------

pub fn print_size(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(d) = a[1].as_rat().filter(|d| *d > Rat::from(0)) else { return cx.refuse(No::Input, "Dots per inch are a number above 0") };
    let of = |k: usize| &a[0].args()[k].as_rat().unwrap_or_else(Rat::zero) / &d;
    let cm = |r: &Rat| rat(round(&(r * &Rat::frac(254, 100)), 1), "cm");
    let (w, h) = (of(0), of(1));
    cx.note(say!("With {d} dots per inch. 300 is usual for prints held in the hand, 150 and less for posters seen from far away", d = &a[1]));
    done(list(vec![rule("width", cm(&w)), rule("height", cm(&h)), rule("in inches", Expr::str(format!("{} x {}", plain(&Expr::rat(round(&w, 2))), plain(&Expr::rat(round(&h, 2))))))]))
}
pub fn pixels(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(d) = a[1].as_rat().filter(|d| *d > Rat::from(0)) else { return cx.refuse(No::Input, "Dots per inch are a number above 0") };
    let of = |k: usize| -> R<Rat> { Ok(round(&(&number(cx, &a[0].args()[k], "in")? * &d), 0)) };
    let (w, h) = (of(0)?, of(1)?);
    let mega = round(&(&(&w * &h) * &Rat::frac(1, 1_000_000)), 1);
    cx.note(say!("With {d} dots per inch", d = &a[1]));
    done(list(vec![rule("pixels", Expr::str(format!("{} x {}", plain(&Expr::rat(w)), plain(&Expr::rat(h))))), rule("megapixels", Expr::rat(mega))]))
}
pub fn aspect(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(w), Some(h)) = (a[0].args()[0].as_i64(), a[0].args()[1].as_i64()) else { return cx.refuse(No::Input, "Width and height are whole numbers of pixels") };
    let g = { let (mut x, mut y) = (w, h); while y > 0 { (x, y) = (y, x % y) } x };
    let r = w as f64 / h as f64;
    // Screens are often a few pixels off a shape with a name
    const KNOWN: [(i64, i64); 9] = [(16, 9), (16, 10), (4, 3), (3, 2), (21, 9), (1, 1), (9, 16), (3, 4), (2, 3)];
    if let Some((p, q)) = KNOWN.iter().find(|(p, q)| (*p, *q) != (w / g, h / g) && (r * *q as f64 / *p as f64 - 1.0).abs() < 0.03) {
        cx.note(say!("Close to {p}:{q}, and sold under that name", p = *p, q = *q));
    }
    cx.note(say!("Width by height is {r} to 1", r = Expr::rat(round(&Rat::frac(w, h), 3))));
    done(Expr::str(format!("{}:{}", w / g, h / g)))
}
