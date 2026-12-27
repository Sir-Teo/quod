//! Measures that are no longer in use, each with its country and its time. A cubit is not one length: whoever asks for it
//! alone gets all of them. The figures are those of the Encyclopaedia Britannica of 1911 and as uncertain as they are there.
use crate::read::*;
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, unit, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

// Names, a star before those that need their country; country; time; size; remark
static ALL: &str = include_str!("old.txt");
struct Old {
    names: &'static str,
    land: &'static str,
    time: &'static str,
    size: &'static str,
    remark: &'static str,
}
fn all() -> impl Iterator<Item = Old> {
    ALL.lines().filter_map(|l| { let mut p = l.split('\t'); Some(Old { names: p.next()?, land: p.next()?, time: p.next()?, size: p.next()?, remark: p.next()? }) })
}
/// Other words for a country, and countries with parts.
const LANDS: &[(&str, &[&str])] = &[("greek", &["Greek", "Attic", "Aeginetan"]), ("biblical", &["Jewish", "Hebrew"]), ("hebrew", &["Jewish", "Hebrew"]), ("jewish", &["Jewish", "Hebrew"]), ("bible", &["Jewish", "Hebrew"]), ("indian", &["Indian", "Bengal", "Bombay", "Madras"]), ("scotch", &["Scottish"]), ("scots", &["Scottish"]), ("athenian", &["Attic"]), ("german", &["German", "Rhineland", "Prussian"]), ("prussian", &["Prussian"]), ("rhenish", &["Rhineland"]), ("viennese", &["Austrian"]), ("castilian", &["Castilian", "Spanish"]), ("spanish", &["Spanish", "Castilian"]), ("thai", &["Siamese"]), ("medieval english", &["Old English", "English"]), ("ottoman", &["Turkish"]), ("paris", &["French"]), ("gaulish", &["Gallic"]), ("imperial russian", &["Russian"])];
const NATIONS: &[(&str, &str)] = &[("scotland", "scottish"), ("england", "english"), ("france", "french"), ("russia", "russian"), ("rome", "roman"), ("greece", "greek"), ("egypt", "egyptian"), ("germany", "german"), ("spain", "spanish"), ("austria", "austrian"), ("prussia", "prussian"), ("turkey", "turkish"), ("china", "chinese"), ("japan", "japanese"), ("india", "indian"), ("persia", "persian"), ("athens", "attic"), ("the bible", "biblical"), ("bible", "biblical")];
fn single(t: &str) -> String {
    for (a, b) in [("feet", "foot"), ("minae", "mina"), ("minas", "mina"), ("stadia", "stadion"), ("amphorae", "amphora"), ("drachmae", "drachma"), ("librae", "libra"), ("jugera", "jugerum"), ("modii", "modius"), ("sextarii", "sextarius"), ("congii", "congius"), ("medimni", "medimnus"), ("metretae", "metretes"), ("choenices", "choenix"), ("inches", "inch"), ("toises", "toise"), ("lieues", "lieue"), ("passus", "passus"), ("pes", "pes")] {
        if let Some(x) = t.strip_suffix(a) { return format!("{x}{b}") }
    }
    // "was" is not several wa
    if t.len() < 4 || t.ends_with("us") || t.ends_with("ss") || t.ends_with("tes") { t.into() } else { t.strip_suffix('s').unwrap_or(t).into() }
}
fn found(t: &str) -> Vec<Old> {
    let v = named(t);
    // Old English is a country here, but an old French foot is a French foot
    if v.is_empty() { t.trim().to_lowercase().strip_prefix("old ").map_or(v, named) } else { v }
}
fn named(t: &str) -> Vec<Old> {
    let t = fold(t.trim()).replace('’', "'");
    let t = t.strip_prefix("a ").or(t.strip_prefix("an ")).or(t.strip_prefix("the ")).or(t.strip_prefix("one ")).unwrap_or(&t);
    let t = t.strip_prefix("ancient ").or(t.strip_prefix("historical ")).unwrap_or(t);
    // An ell in Scotland is a Scottish ell
    if let Some((n, l)) = t.split_once(" in ") {
        let l = l.trim_start_matches("ancient ");
        return NATIONS.iter().find(|x| x.0 == l).map_or(vec![], |x| found(&format!("{} {n}", x.1)));
    }
    let one = single(t);
    let is = |n: &str, t: &str| n == t || n == one || single(n) == *t;
    all().filter(|o| {
        let named = |t: &str, one: &str, land: bool| o.names.split(',').any(|n| match n.strip_prefix('*') { Some(n) => land && (n == t || n == one), None => n == t || n == one });
        if o.names.split(',').any(|n| !n.starts_with('*') && is(n, t)) { return true }
        // Roman mile, old English foot, mile of the Romans is too rare
        let land = fold(o.land);
        let mut all = LANDS.iter().filter(|l| l.1.contains(&o.land)).map(|l| l.0).chain([&*land]);
        all.any(|l| t.strip_prefix(l).and_then(|r| r.strip_prefix(' ')).is_some_and(|r| { let r = r.trim_start_matches("royal "); named(r, &single(r), true) }))
    }).collect()
}
pub fn name(t: &str) -> Option<Expr> {
    // Names are words, and most texts that come here are longer
    if t.len() > 40 || t.contains(|c: char| c.is_ascii_digit()) || found(t).is_empty() { return None }
    let t = fold(t.trim());
    // The logarithm; "hebrew log" and "ancient log" are the measure
    if t == "log" { return None }
    let t = ["a ", "an ", "the ", "one ", "ancient ", "historical "].iter().fold(t, |t, w| t.strip_prefix(w).map(String::from).unwrap_or(t));
    Some(s(single(&t)))
}
pub fn is_name(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !found(t).is_empty())
}
/// 3 versts
pub fn amount(t: &str) -> Option<Expr> {
    let (n, w) = t.trim().split_once(' ')?;
    Some(Expr::call("OldAmount", vec![name(w)?, unit::exact(n).filter(|n| num(n).is_some())?]))
}
pub fn is_amount(e: &Expr) -> bool {
    matches!(e.args(), [n, k] if is_name(n) && num(k).is_some())
}
pub fn said(e: &Expr) -> String {
    match e.args_of("OldAmount") { Some([n, k]) => format!("{k} {}", n.as_str().unwrap_or("")), _ => e.to_string() }
}
pub fn names(f: &mut dyn FnMut(&str)) {
    for o in all() {
        for n in o.names.split(',') {
            let n = n.strip_prefix('*').unwrap_or(n);
            if !o.names.starts_with('*') { f(n) }
            f(&format!("{} {n}", fold(o.land)));
            for l in LANDS.iter().filter(|l| l.1.contains(&o.land)) { f(&format!("{} {n}", l.0)) }
        }
    }
    ["feet", "stadia", "minae", "jugera"].iter().for_each(|n| f(n));
}

// ---------- sizes ----------
/// Metres, square metres, litres and grams, and how many of them a unit of the table has.
const UNITS: &[(&str, char, &str)] = &[("in", 'm', "0.0254"), ("ft", 'm', "0.3048"), ("yd", 'm', "0.9144"), ("mi", 'm', "1609.344"), ("m", 'm', "1"), ("acre", 'a', "4046.8564224"), ("yd^2", 'a', "0.83612736"), ("m^2", 'a', "1"), ("in^3", 'l', "0.016387064"), ("L", 'l', "1"), ("cm^3", 'l', "0.001"), ("gal_imp", 'l', "4.54609"), ("bu", 'l', "36.36872"), ("gr", 'g', "0.06479891"), ("lb", 'g', "453.59237"), ("oz", 'g', "28.349523125"), ("kg", 'g', "1000"), ("g", 'g', "1")];
struct Size {
    kind: char,
    /// One figure, or two where the source gives a range.
    of: Vec<Rat>,
    /// So many digits the source gives, and no answer has more.
    digits: usize,
    /// The source in its own unit.
    source: String,
}
fn size(o: &Old) -> Option<Size> {
    let (n, u) = o.size.rsplit_once(' ')?;
    let u = UNITS.iter().find(|x| x.0 == u)?;
    let f = unit::number(u.2)?;
    let of = n.split(" to ").map(|x| Some(&unit::number(x)? * &f)).collect::<Option<Vec<_>>>()?;
    let digits = n.split(" to ").next()?.trim_start_matches(['0', '.']).chars().filter(char::is_ascii_digit).count();
    let long = match u.0 { "in" => "inches", "ft" => "feet", "yd" => "yards", "mi" => "miles", "gr" => "grains", "lb" => "pounds", "oz" => "ounces", "acre" => "acres", "in^3" => "cubic inches", "yd^2" => "square yards", "gal_imp" => "imperial gallons", "bu" => "imperial bushels", "L" => "litres", "cm^3" => "cubic centimetres", "m^2" => "square metres", "m" => "metres", x => x };
    Some(Size { kind: u.1, of, digits: digits.clamp(2, 6), source: format!("{n} {long}") })
}
/// With so many digits as there are in the source, but never fewer than three.
fn rounded(x: f64, digits: usize) -> Expr {
    let d = digits.max(3) as i32 - 1 - if x == 0.0 { 0 } else { x.abs().log10().floor() as i32 };
    unit::exact(&format!("{:.*}", d.max(0) as usize, if d < 0 { let t = 10f64.powi(-d); (x / t).round() * t } else { x })).unwrap_or_else(|| real(x))
}
/// Metres, grams, ... in the unit that reads best, or in the one that somebody wants.
fn shown(x: f64, kind: char, digits: usize, to: Option<&unit::Unit>, name: &str) -> Expr {
    if let Some(u) = to {
        // The base of a unit is m, m^2, m^3 and kg
        let base = if matches!(kind, 'l' | 'g') { x / 1000.0 } else { x };
        return unit::quantity(rounded(base / u.factor.to_f64(), digits), name);
    }
    let (f, u) = match kind { 'm' if x >= 1000.0 => (1000.0, "km"), 'm' if x < 1.0 => (0.01, "cm"), 'm' => (1.0, "m"), 'a' if x >= 100_000.0 => (1e6, "km^2"), 'a' => (1.0, "m^2"), 'g' if x >= 1000.0 => (1000.0, "kg"), 'g' => (1.0, "g"), _ => (1.0, "L") };
    unit::quantity(rounded(x / f, digits), u)
}
fn range(x: &[Expr]) -> String {
    let u = x[0].args().get(1).and_then(Expr::as_str).unwrap_or("").to_string();
    format!("{} {u}", x.iter().map(|x| num(&x.args()[0]).map_or(String::new(), |v| v.to_string())).collect::<Vec<_>>().join(" to "))
}
/// One figure, or for a name with several sizes the range and each of them; `old_table` has their times and sources.
pub fn old(cx: &mut Cx, a: &[Expr]) -> R {
    told(cx, a, false)
}
pub fn old_table(cx: &mut Cx, a: &[Expr]) -> R {
    told(cx, a, true)
}
fn told(cx: &mut Cx, a: &[Expr], table: bool) -> R {
    let t = a[0].as_str().unwrap_or("");
    cx.spend(200_000)?;
    let mut l = found(t);
    let Some(n) = num(&a[1]).filter(|n| *n > 0.0 && *n < 1e12) else { return cx.refuse(No::Input, "Say how many of them, as a number above 0") };
    let name = a[2].as_str().unwrap_or("");
    let to = if name.is_empty() { None } else {
        let Some(u) = unit::unit(name) else { return cx.refuse(No::Input, say!("The unit {name} is not known", name)) };
        let own = |k: char| unit::unit(match k { 'm' => "m", 'a' => "m^2", 'l' => "m^3", _ => "kg" }).is_some_and(|x| x.dim == u.dim);
        l.retain(|o| size(o).is_some_and(|s| own(s.kind)));
        if l.is_empty() { return cx.refuse(No::Input, say!("{t} does not measure the same thing as {name}, so one cannot be told in the other", t, name)) }
        Some(u)
    };
    cx.note(say!("From {source}, article Weights and Measures. Such figures come from old rules, buildings and weights that differ among each other, so they are not sure to the last digit", source = "the Encyclopaedia Britannica of 1911"));
    let each: Vec<(Vec<Expr>, Size)> = l.iter().filter_map(size).map(|z| (z.of.iter().map(|x| shown(x.to_f64() * n, z.kind, z.digits, to.as_ref(), name)).collect(), z)).collect();
    if let (false, [o], [(x, z)]) = (table, &l[..], &each[..]) {
        cx.note(say!("{land}, {time}: {size}{remark}", land = o.land, time = o.time, size = z.source.clone(), remark = if o.remark.is_empty() { String::new() } else { format!(". {}", o.remark) }));
        if let [x] = &x[..] { return Ok(Out::Done(x.clone())) }
        return Ok(Out::Done(s(range(x))));
    }
    if l.len() > 1 { cx.note("The same name stood for different sizes, so the country and the time decide") }
    if !table {
        let middle = |k: &usize| each[*k].1.of.iter().map(Rat::to_f64).sum::<f64>() / each[*k].1.of.len() as f64;
        // A name can be a length here and a weight there
        let mut order: Vec<usize> = (0..l.len()).collect();
        order.sort_by(|a, b| each[*a].1.kind.cmp(&each[*b].1.kind).then(middle(a).total_cmp(&middle(b))));
        let one = |k: usize| format!("{} ({})", range(&each[k].0), l[k].land);
        let (first, last) = (order[0], order[order.len() - 1]);
        let says = format!("There was not one {t} but {}, {} {} {}", l.len(), if each[first].1.kind == each[last].1.kind { "from" } else { "such as" }, one(first), if each[first].1.kind == each[last].1.kind { format!("to {}", one(last)) } else { format!("and {}", one(last)) });
        let rows = std::iter::once(rule("Says", s(says))).chain(order.iter().map(|k| rule(&format!("{}, {}", l[*k].land, l[*k].time), s(range(&each[*k].0)))));
        return crate::trend::result("Findings", "OldUnit", a, rows.collect());
    }
    let list = |f: &dyn Fn(usize) -> Expr| Expr::list((0..l.len()).map(f).collect());
    let many = if n == 1.0 { "size".to_string() } else { format!("{} of them", quod_area::forms::figure(n)) };
    let (land, time) = (list(&|k| s(l[k].land)), list(&|k| s(l[k].time)));
    let amount = list(&|k| s(range(&each[k].0)));
    let (source, remark) = (list(&|k| s(each[k].1.source.clone())), list(&|k| s(l[k].remark)));
    let mut c = vec![Column::of(cx, "country", &land)?, Column::of(cx, "time", &time)?, Column::of(cx, &many, &amount)?, Column::of(cx, "in the source", &source)?];
    if l.iter().any(|o| !o.remark.is_empty()) { c.push(Column::of(cx, "remark", &remark)?) }
    Ok(Out::Done(Table::new(c).expr(cx)?))
}
#[cfg(test)]
mod tests {
    #[test]
    fn every_line_of_the_table_can_be_read() {
        assert_eq!(super::all().count(), super::ALL.lines().count());
        for o in super::all() {
            assert!(super::size(&o).is_some(), "{} {}", o.names, o.size);
            let n = o.names.split(',').next().unwrap_or("").trim_start_matches('*');
            assert!(super::found(&format!("{} {n}", o.land)).iter().any(|x| x.size == o.size), "{} {n}", o.land);
        }
    }
}
