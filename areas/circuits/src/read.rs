//! Circuits as people type them: `V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k`, a netlist of SPICE, `10k from in to out`, and
//! `12 V across 4 ohm + (6 ohm || 3 ohm)`.
use crate::net::{is_ground, kind};
use quod_area::unit::{self, exact, quantity};
use quod_area::{say, Say};
use quod_expr::Expr;

pub struct Read {
    pub parts: Vec<Expr>,
    /// Lines of a netlist that say nothing about the parts
    pub left: Vec<String>,
}
fn part(name: &str, at: &[&str], v: Expr) -> Expr {
    Expr::list(vec![Expr::str(name), Expr::list(at.iter().map(|a| Expr::str(*a)).collect()), v])
}
/// `10k`, `4k7`, `100n`, `12 V`, `1 meg`, a number in the unit itself, or a letter: `R`, `2R`, `R/2`.
fn value(t: &str, of: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches('=').trim().replace('\u{2126}', "Ω").replace('μ', "µ");
    if of.is_empty() { return exact(&t).filter(Expr::is_number).or_else(|| letter(&t)) }
    if let Some(e) = unit::read_as(&t, of).filter(|e| unit::of(e).map(|u| u.dim) == unit::unit(of).map(|u| u.dim)) { return Some(e) }
    let words: &[&str] = match of { "ohm" => &["ohms", "ohm", "ω"], "F" => &["farad", "f"], "H" => &["henry", "h"], "V" => &["volts", "volt", "v"], "A" => &["amps", "amp", "a"], _ => &["s"] };
    let low = t.to_lowercase();
    let cut = words.iter().find(|w| low.ends_with(**w)).map_or(0, |w| w.len());
    let bare = t.get(..t.len().checked_sub(cut)?).unwrap_or(&t).trim();
    let k = bare.find(|c: char| c.is_alphabetic()).unwrap_or(bare.len());
    let (n, more) = bare.split_at(k);
    let name: String = more.chars().take_while(|c| c.is_alphabetic()).collect();
    let tail = &more[name.len()..];
    let p = match name.as_str() {
        "" => Some(""),
        "R" | "r" if of == "ohm" && cut == 0 => Some(""),
        "k" | "K" | "kilo" => Some("k"),
        // In SPICE itself an m is always a thousandth; beside ohms nobody knows
        "M" | "meg" | "Meg" | "MEG" | "mega" => (of == "ohm").then_some("M"),
        "m" if of != "ohm" => Some("m"),
        "m" if n.trim().parse::<f64>().is_ok() => return None,
        "u" | "U" | "µ" => Some("µ"),
        "n" | "N" => Some("n"),
        "p" | "P" => Some("p"),
        _ => None,
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let n = n.trim();
    let n = if tail.is_empty() { n.to_string() } else if digits(n) && digits(tail) && !name.is_empty() { format!("{n}.{tail}") } else { return letter(&t) };
    match p.zip(exact(&n).filter(Expr::is_number)) { Some((p, x)) => Some(quantity(x, &format!("{p}{of}"))), None => letter(&t) }
}
fn letter(t: &str) -> Option<Expr> {
    let word = |w: &str| w.len() < 8 && w.starts_with(|c: char| c.is_ascii_alphabetic()) && w.chars().all(|c| c.is_ascii_alphanumeric()) && !matches!(w, "s" | "I" | "E" | "Pi" | "D" | "N" | "a" | "and" | "to" | "from" | "ac" | "dc" | "AC" | "DC");
    // One letter that means something else in the language gets a 1 behind it
    let named = |w: &str| if matches!(w, "E" | "I" | "D" | "N") { Some(Expr::sym(&format!("{w}1"))) } else { word(w).then(|| Expr::sym(w)) };
    let k = t.find(|c: char| c.is_ascii_alphabetic())?;
    let (n, rest) = (t[..k].trim_end_matches(['*', ' ']), &t[k..]);
    let (w, d) = rest.split_once('/').unwrap_or((rest, "1"));
    let (n, d) = (if n.is_empty() { Expr::from(1) } else { exact(n)? }, exact(d)?);
    let (n, d) = (n.as_rat()?, d.as_rat().filter(|d| !d.is_zero())?);
    let k = &n * &d.recip();
    if k.is_neg() || k.is_zero() { return None }
    named(w.trim()).map(|w| if k.is_one() { w } else { Expr::call("Times", vec![Expr::rat(k), w]) })
}
/// A word such as "equations" is no controlled source E: only the common parts have names without a digit, Rload and Vsupply.
fn named(t: &str) -> bool {
    // In small letters only the usual ones do: "load" is no coil and "current" no capacitor
    let own = t.starts_with(|c: char| "VIRCLDQ".contains(c)) || t.starts_with(|c: char| "virclqd".contains(c)) && ["load", "supply", "source", "batt", "sense", "gate", "base", "bias", "coil", "shunt"].contains(&t.get(1..).unwrap_or(""));
    let word = t.len() > 3 && t.bytes().all(|b| b.is_ascii_alphabetic()) && !own;
    kind(t).is_some() && !word && t.len() < 12 && t.chars().skip(1).all(|c| c.is_ascii_alphanumeric() || c == '_') && !matches!(t.to_lowercase().as_str(), "is" | "in" | "if" | "how" | "for" | "from" | "circuit" | "of" | "find" | "draw" | "solve" | "from:" | "values" | "gnd" | "ground" | "do" | "does" | "given" | "graph" | "drop")
}
fn node(t: &str) -> bool {
    !t.is_empty() && t.len() < 16 && t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-' | '\''))
}
/// `R1 in out 10k`: the name, its nodes and a value. Without a value the name itself is a letter.
fn spice(t: &str) -> Option<Expr> {
    let w: Vec<&str> = t.split_whitespace().collect();
    let (name, k) = (*w.first()?, kind(w.first()?)?);
    if !named(name) || w.len() <= k.1 || !w[1..=k.1].iter().all(|n| node(n)) { return None }
    let (at, rest) = (&w[1..=k.1], &w[k.1 + 1..]);
    let text = rest.join(" ");
    let low = text.to_lowercase();
    let own = || letter(name);
    let v = match k.0 {
        'V' | 'I' => {
            let t = ["dc ", "ac "].iter().find(|p| low.starts_with(**p)).map_or(text.as_str(), |p| &text[p.len()..]);
            if low.is_empty() || low == "dc" || low == "ac" { own()? } else { value(t, k.2)? }
        }
        'R' | 'C' | 'L' => if low.is_empty() { own()? } else { value(&text, k.2)? },
        'G' | 'E' => value(&text, k.2)?,
        'D' => {
            let v = low.trim_start_matches("led").trim_start_matches("diode").trim();
            if let Some(z) = v.strip_prefix("zener") { return Some(part(&format!("Z{}", &name[1..]), at, value(z, "V")?)) }
            if v.is_empty() || !v.starts_with(|c: char| c.is_ascii_digit() || c == '.') { if v.contains(' ') { return None } quantity(Expr::frac(7, 10), "V") } else { value(v, "V")? }
        }
        'Z' => value(low.trim_start_matches("zener"), "V")?,
        'Q' => {
            let pnp = low.contains("pnp");
            let n: String = low.replace("npn", " ").replace("pnp", " ").replace("beta", " ").replace("bf", " ").replace("hfe", " ").replace("gain", " ").replace(['=', '(', ')'], " ");
            let v: Vec<&str> = n.split_whitespace().collect();
            let beta = match v[..] { [] => Expr::from(100), [b] => exact(b).filter(Expr::is_number).or_else(|| (b.starts_with(char::is_alphabetic) || b.starts_with("2n")).then(|| Expr::from(100)))?, [m, b] if m.starts_with(char::is_alphanumeric) => exact(b)?, _ => return None };
            Expr::list(vec![Expr::str(if pnp { "pnp" } else { "npn" }), beta])
        }
        'U' => if low.is_empty() || matches!(low.as_str(), "opamp" | "op amp" | "op-amp" | "ideal") { Expr::sym("None") } else { return None },
        'S' => Expr::str(match low.as_str() { "open" | "off" => "open", "closed" | "on" | "close" => "closed", _ => return None }),
        _ => { let [by, gain] = rest[..] else { return None }; Expr::list(vec![Expr::str(by), value(gain, k.2)?]) }
    };
    Some(part(&capital(name), at, v))
}
fn capital(n: &str) -> String {
    let mut c = n.chars();
    c.next().map_or(String::new(), |f| f.to_ascii_uppercase().to_string() + c.as_str())
}
/// The words for a kind of part, longest first.
const WORDS: &[(&str, char)] = &[("light-emitting diode", 'D'), ("voltage source", 'V'), ("current source", 'I'), ("power supply", 'V'), ("zener diode", 'Z'), ("capacitor", 'C'), ("inductor", 'L'), ("resistor", 'R'), ("battery", 'V'), ("supply", 'V'), ("source", 'V'), ("diode", 'D'), ("zener", 'Z'), ("load", 'R'), ("lamp", 'R'), ("bulb", 'R'), ("cell", 'V'), ("coil", 'L'), ("led", 'D'), ("cap", 'C')];
/// `R1 = 4 ohm`, `4 ohm resistor R1`, `the 10 uF capacitor`, `12 V battery`: a name if there is one, the kind and the value.
fn thing(t: &str) -> Option<(Option<String>, char, Expr)> {
    let mut t = t.trim().trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("the ").replace(['(', ')', '=', ':'], " ").replace(" of ", " ").replace(" is ", " ");
    let mut k = None;
    for (w, c) in WORDS {
        let low = t.to_lowercase();
        let Some(p) = low.find(w).filter(|p| low.len() == t.len() && !low[..*p].ends_with(char::is_alphanumeric)) else { continue };
        let end = p + w.len() + usize::from(low[p + w.len()..].starts_with('s'));
        if low[end..].starts_with(char::is_alphanumeric) { continue }
        t = format!("{} {}", &t[..p], &t[end..]);
        k = Some(*c);
        break;
    }
    let mut w: Vec<&str> = t.split_whitespace().collect();
    let unit = |c: char| match c { 'R' => "ohm", 'C' => "F", 'L' => "H", 'I' => "A", _ => "V" };
    let label = |n: &str| named(n) && n.len() > 1 && n[1..].starts_with(|c: char| c.is_ascii_digit() || c == 'x' || c == 'L' || c == 's');
    let name = if w.len() > 1 && label(w[0]) { Some(w.remove(0)) } else if w.len() > 1 && label(w[w.len() - 1]) { w.pop() } else { None };
    let k = name.and_then(kind).map(|k| k.0).or(k);
    let rest = w.join(" ");
    // An arrow for a letter: "R1 + R2" are resistors with their own names for values
    if rest.is_empty() { return None }
    if w.len() == 1 && name.is_none() && k.is_none() && named(w[0]) { return Some((Some(capital(w[0])), kind(w[0]).filter(|k| k.1 == 2 && !k.2.is_empty())?.0, letter(w[0])?)) }
    if !rest.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-')) && name.is_none() && k.is_none() { return None }
    match k {
        Some(c) => value(&rest, unit(c)).map(|v| (name.map(capital), c, v)),
        None => {
            // Which unit was it? A number alone and 10k are ohms
            let low = rest.to_lowercase();
            ['V', 'A', 'C', 'L'].into_iter().find_map(|c| {
                let (c, end): (char, &[&str]) = match c { 'V' => ('V', &["v", "volt", "volts"]), 'A' => ('I', &["a", "amp", "amps"]), 'C' => ('C', &["f", "farad"]), _ => ('L', &["h", "henry"]) };
                end.iter().any(|e| low.ends_with(e)).then(|| value(&rest, unit(c))).flatten().map(|v| (None, c, v))
            }).or_else(|| value(&rest, "ohm").filter(|v| v.args_of("Quantity").is_some()).map(|v| (None, 'R', v)))
        }
    }
}
/// `10k from in to out`, `R1 = 10k between a and b`
fn between(t: &str) -> Option<(Option<String>, char, Expr, [String; 2])> {
    let low = t.to_lowercase();
    let (k, a, mid) = [(" from ", " to "), (" between ", " and ")].iter().find_map(|(a, m)| low.rfind(a).filter(|_| low.len() == t.len()).map(|k| (k, *a, *m)))?;
    let rest = &t[k + a.len()..];
    let m = rest.to_lowercase().find(mid)?;
    let clean = |n: &str| { let n = n.trim().trim_start_matches("the ").trim_start_matches("node ").trim_start_matches("nodes ").trim(); node(n).then(|| if is_ground(n) { "0".to_string() } else { n.to_string() }) };
    let ends = [clean(&rest[..m])?, clean(&rest[m + mid.len()..])?];
    let (n, c, v) = thing(&t[..k])?;
    Some((n, c, v, ends))
}
/// Takes names for parts that have none.
#[derive(Default)]
struct Names(Vec<String>);
impl Names {
    fn give(&mut self, name: Option<String>, c: char) -> String {
        let n = name.unwrap_or_else(|| (1..).map(|k| format!("{c}{k}")).find(|n| !self.0.contains(&n.to_lowercase())).unwrap_or_default());
        self.0.push(n.to_lowercase());
        n
    }
}
/// Parts with their nodes, one behind the other.
fn listed(t: &str) -> Option<Read> {
    let lines = t.contains('\n');
    let cut: Vec<String> = t.split(['\n', ';']).flat_map(|l| {
        let l = l.trim();
        if lines && l.starts_with(['*', '.']) { vec![l.to_string()] } else { l.split(',').map(|p| p.trim().trim_start_matches("and ").to_string()).collect() }
    }).filter(|l| !l.is_empty()).collect();
    // All on one line without any sign between: a new part begins with its name
    let cut = if cut.len() > 1 { cut } else {
        let mut v: Vec<String> = vec![];
        for w in t.split_whitespace() {
            let starts = named(w) && w[1..].starts_with(|c: char| c.is_ascii_digit()) && !w.to_lowercase().ends_with(['v', 'a', 'k', 'n', 'u']);
            if starts || v.is_empty() { v.push(w.into()) } else if let Some(l) = v.last_mut() { l.push(' '); l.push_str(w) }
        }
        v
    };
    let (mut parts, mut left, mut names, mut sweep) = (vec![], vec![], Names::default(), vec![]);
    // Names that are given come first, so that no other part gets one of them
    cut.iter().filter_map(|l| l.split_whitespace().next()).filter(|w| named(w)).for_each(|w| names.0.push(w.to_lowercase()));
    for (k, l) in cut.iter().enumerate() {
        let low = l.to_lowercase();
        if lines && low.starts_with(['*', '.']) {
            // .dc v1 28 28 1 gives the source a value
            let w: Vec<&str> = l.split_whitespace().collect();
            if let [_, n, a, b, ..] = w[..] { if low.starts_with(".dc") && a == b { sweep.push((n.to_lowercase(), a.to_string())); continue } }
            if !low.starts_with(".end") && !low.starts_with('*') && !low.starts_with(".op") { left.push(l.clone()) }
        } else if let Some(p) = spice(l) {
            parts.push(p);
        } else if let Some((n, c, v, ends)) = between(l) {
            let n = names.give(n, c);
            parts.push(part(&n, &[&ends[0], &ends[1]], v));
        } else if lines && k == 0 {
            // The first line of a netlist is its title
        } else {
            return None;
        }
    }
    for (n, v) in sweep {
        for p in &mut parts {
            let a = p.args();
            if a[0].as_str().is_some_and(|x| x.eq_ignore_ascii_case(&n)) { *p = Expr::list(vec![a[0].clone(), a[1].clone(), value(&v, "V")?]) }
        }
    }
    (parts.len() > 1).then_some(Read { parts, left })
}

// ---------- one after the other and side by side ----------

enum Tree {
    One(Option<String>, char, Expr),
    Row(Vec<Tree>),
    Side(Vec<Tree>),
}
fn split<'a>(t: &'a str, by: &str) -> Vec<&'a str> {
    let (mut v, mut from, mut depth, b) = (vec![], 0, 0i32, t.as_bytes());
    let mut k = 0;
    while k < b.len() {
        match b[k] { b'(' => depth += 1, b')' => depth -= 1, _ => {} }
        if depth == 0 && t.is_char_boundary(k) && t[k..].starts_with(by) { v.push(&t[from..k]); k += by.len(); from = k; continue }
        k += 1;
    }
    v.push(&t[from..]);
    v
}
fn tree(t: &str, deep: usize) -> Option<Tree> {
    let t = t.trim().trim_end_matches(',').trim();
    if deep > 12 || t.is_empty() { return None }
    let many = |v: Vec<&str>, side: bool| {
        let v = v.into_iter().map(|p| tree(p, deep + 1)).collect::<Option<Vec<_>>>()?;
        Some(if side { Tree::Side(v) } else { Tree::Row(v) })
    };
    let v = split(t, "+");
    if v.len() > 1 { return many(v, false) }
    let v = split(t, "|");
    if v.len() > 1 { return many(v, true) }
    // "10 ohm in series with two 20 ohm in parallel": the last words belong to what stands behind the sign
    if let Some((a, b)) = t.split_once(" + ").filter(|x| x.1.ends_with(" in parallel") && (x.1.contains(" and ") || x.1.split(' ').next().and_then(many_of).is_some())) {
        return Some(Tree::Row(vec![tree(a, deep + 1)?, tree(b, deep + 1)?]));
    }
    // "6 and 3 ohm in parallel", "R1, R2 and R3 in series"
    for (word, side) in [(" in parallel", true), (" in series", false)] {
        let Some(l) = t.strip_suffix(word).or_else(|| t.strip_suffix(&word.replace(" in ", " all in "))) else { continue };
        let l = l.trim_end_matches(" connected").trim_end_matches(" wired").trim_end_matches(" both");
        // "two resistors of 100 ohm and 200 ohm": as many as are named
        let count = l.split_once(" resistors of ").or_else(|| l.split_once(" resistors ")).and_then(|(n, l)| Some((many_of(n.trim())?, l)));
        let l = count.map_or(l, |c| c.1);
        let v: Vec<&str> = split(l, ",").into_iter().flat_map(|p| split(p, " and ")).map(|p| p.trim().trim_start_matches("and ")).filter(|p| !p.is_empty()).collect();
        // "three resistors of 6 ohm" are three alike
        if let (Some((n, _)), [one]) = (count, &v[..]) { return several(&format!("{n} {one}")).map(|v| if side { Tree::Side(v) } else { Tree::Row(v) }) }
        if count.is_some_and(|c| c.0 != v.len()) { return None }
        if let [one] = v[..] { return several(one).map(|v| if side { Tree::Side(v) } else { Tree::Row(v) }) }
        // The unit behind the last one belongs to all: 100, 220 and 330 ohm
        let end = v.last().filter(|l| l.contains("ohm")).map_or("", |_| " ohm");
        let v: Vec<String> = v.iter().map(|p| if exact(p).is_some_and(|x| x.is_number()) { format!("{p}{end}") } else { p.to_string() }).collect();
        return many(v.iter().map(String::as_str).collect(), side);
    }
    // "two parallel 20 ohm resistors"
    if let Some((n, r)) = t.split_once(" parallel ").filter(|x| many_of(x.0).is_some()) { return tree(&format!("{n} {r} in parallel"), deep + 1) }
    if let Some(r) = t.strip_prefix('(').and_then(|r| r.strip_suffix(')')) { return tree(r, deep + 1) }
    for p in ["the parallel combination of ", "the parallel pair ", "the parallel pair of ", "parallel "] { if let Some(r) = t.strip_prefix(p) { return tree(&format!("{r} in parallel"), deep + 1) } }
    thing(t).filter(|x| !matches!(x.1, 'V' | 'I')).map(|(n, c, v)| Tree::One(n, c, v))
}
/// Resistors alone: "10 ohm in series with two 20 ohm in parallel", as a circuit between `in` and 0 with a source that asks.
pub fn network(t: &str) -> Option<Expr> {
    let low = t.to_lowercase().replace("in parallel to", "in parallel with").replace(" parallel to ", " in parallel with ");
    // The area electricity reads the signs + and ||, and resistors that are all in series or all in parallel
    if !low.contains("series") || !low.contains("parallel") || low.contains(['+', '|']) { return None }
    if !low.contains("ohm") && !low.contains('ω') && !low.split('k').rev().skip(1).any(|p| p.trim_end().ends_with(|c: char| c.is_ascii_digit())) { return None }
    let net = tree(&signs(&low), 0)?;
    let (mut names, mut parts) = (Names::default(), vec![part("I1", &["0", "in"], quantity(Expr::from(1), "A"))]);
    names_of(&net, &mut names);
    lay(net, "in", "0", &mut names, &mut 0, &mut parts);
    let e = Expr::call("Circuit", vec![Expr::list(parts)]);
    is_network(&e).then_some(e)
}
pub fn is_network(e: &Expr) -> bool {
    crate::net::formed(e) && matches!(e.args_of("Circuit"), Some([v]) if v.args().len() > 2 && v.args().iter().enumerate().all(|(k, p)| p.args().first().and_then(Expr::as_str).is_some_and(|n| n.starts_with(if k == 0 { 'I' } else { 'R' }))))
}
fn many_of(n: &str) -> Option<usize> {
    ["two", "three", "four", "five", "six", "seven", "eight"].iter().position(|w| *w == n).map(|k| k + 2).or_else(|| n.trim_end_matches('x').parse().ok()).filter(|n| (2..=20).contains(n))
}
/// `two 10 ohm resistors`
fn several(t: &str) -> Option<Vec<Tree>> {
    let (n, rest) = t.trim().split_once(' ')?;
    let n = many_of(n)?;
    // "5 V" are not five parts with the name V
    if !rest.contains(|c: char| c.is_ascii_digit()) { return None }
    let (_, c, v) = thing(rest)?;
    Some((0..n).map(|_| Tree::One(None, c, v.clone())).collect())
}
fn names_of(t: &Tree, out: &mut Names) {
    match t { Tree::One(Some(n), ..) => out.0.push(n.to_lowercase()), Tree::One(..) => {} Tree::Row(v) | Tree::Side(v) => v.iter().for_each(|t| names_of(t, out)) }
}
fn lay(t: Tree, a: &str, b: &str, names: &mut Names, next: &mut usize, out: &mut Vec<Expr>) {
    match t {
        Tree::One(n, c, v) => { let n = n.unwrap_or_else(|| names.give(None, c)); out.push(part(&n, &[a, b], v)) }
        Tree::Side(v) => v.into_iter().for_each(|t| lay(t, a, b, names, next, out)),
        Tree::Row(v) => {
            let (n, mut from) = (v.len(), a.to_string());
            for (k, t) in v.into_iter().enumerate() {
                let to = if k + 1 == n { b.to_string() } else { *next += 1; let k = *next; if k <= 26 { char::from(b'a' + (k - 1) as u8).to_string() } else { format!("n{k}") } };
                lay(t, &from, &to, names, next, out);
                from = to;
            }
        }
    }
}
/// `12 V across R1 + (R2 || R3)`, `R1 and R2 in series on 9 V`
fn chain(t: &str) -> Option<Read> {
    let low = t.to_lowercase();
    if low.len() != t.len() || t.contains(['\n', ';']) { return None }
    let source = |s: &str| {
        let s = s.trim().trim_end_matches([',', ':']).trim_end_matches(" is").trim_end_matches(" are").trim_end_matches(" connected").trim();
        // "two 1.5 V batteries", but not "9 V battery". Batteries one after the other; side by side they would only share the current
        let (n, one) = s.strip_suffix(" in series").unwrap_or(s).split_once(' ').and_then(|(n, r)| Some((many_of(n).filter(|_| r.starts_with(|c: char| c.is_ascii_digit()) && (r.contains("batter") || r.contains("cell")))?, r))).unwrap_or((1, s));
        thing(&one.replace("batteries", "battery")).filter(|x| matches!(x.1, 'V' | 'I') && (n == 1 || x.1 == 'V')).map(|x| (x, n))
    };
    const JOINS: &[&str] = &[" connected across ", " connected to ", " in series with ", " applied to ", " put across ", " powered by ", " driving ", " feeding ", " feeds ", " drives ", " across ", " over ", " with ", " into ", " from ", " and ", " at ", " on ", " to ", " of ", ": ", ", "];
    for j in JOINS {
        for (k, _) in low.match_indices(j) {
            let (a, b) = (&t[..k], &t[k + j.len()..]);
            let ((s, n), rest) = if let Some(s) = source(a) { (s, b) } else if let Some(s) = source(b) { (s, a) } else { continue };
            // "a 10 V source with a divider of 1k and 1k": what is between the two is the output
            let halves = split_divider(rest);
            let net = match &halves { Some([x, y]) => thing(x).zip(thing(y)).map(|(x, y)| Tree::Row([x, y].into_iter().map(|(n, c, v)| Tree::One(n, c, v)).collect())), None => tree(&signs(rest), 0) };
            let Some(net) = net else { continue };
            let mut names = Names::default();
            names_of(&net, &mut names);
            let name = names.give(s.0, s.1);
            // A current source pushes its current into the first part, so its arrow comes from ground
            let ends = if s.1 == 'I' { ["0", "in"] } else { ["in", "0"] };
            let mut parts = vec![];
            for k in 0..n {
                let (from, to) = (if k == 0 { ends[0].to_string() } else { format!("m{k}") }, if k + 1 == n { ends[1].to_string() } else { format!("m{}", k + 1) });
                parts.push(part(&if k == 0 { name.clone() } else { names.give(None, s.1) }, &[&from, &to], s.2.clone()));
            }
            lay(net, "in", "0", &mut names, &mut 0, &mut parts);
            if halves.is_some() { parts = parts.into_iter().map(|p| { let a = p.args(); Expr::list(vec![a[0].clone(), Expr::list(a[1].args().iter().map(|n| if n.as_str() == Some("a") { Expr::str("out") } else { n.clone() }).collect()), a[2].clone()]) }).collect() }
            return (parts.len() > 2).then_some(Read { parts, left: vec![] });
        }
    }
    None
}
fn split_divider(t: &str) -> Option<[&str; 2]> {
    let t = t.trim().trim_start_matches("a ").trim_start_matches("the ");
    let t = ["voltage divider ", "potential divider ", "resistor divider ", "resistive divider ", "divider "].iter().find_map(|p| t.strip_prefix(p))?;
    let t = ["of ", "with ", "from ", "made of "].iter().find_map(|p| t.strip_prefix(p)).unwrap_or(t);
    let (a, b) = t.split_once(" and ").or_else(|| t.split_once(','))?;
    Some([a.trim(), b.trim()])
}
fn signs(t: &str) -> String {
    let mut t = format!(" {} ", t.trim());
    // The resistance inside a battery comes before everything else
    for w in [" an internal resistance of ", " internal resistance of ", " an internal resistance ", " internal resistance ", " an inner resistance of ", " inner resistance of ", " inner resistance "] { if t.contains(w) { t = t.replacen(w, " ", 1).replacen(" and ", " + ", 1).replacen(" with ", " + ", 1).replace(" a load ", " load "); break } }
    // "two resistors of 100 ohm and 200 ohm": the number is checked later
    if let Some((a, _)) = t.split_once(" resistors ") { if a.split_whitespace().next_back().and_then(many_of).is_none() { t = t.replace(" resistors ", " ") } }
    for (a, b) in [(" connected ", " "), (" in series with ", " + "), (" and in series ", " + "), (" followed by ", " + "), (" in parallel with ", " | "), (" in parallel to ", " | "), (" parallel to ", " | "), ("||", "|"), ("//", "|"), (" plus ", " + "), (" the resistor ", " ")] { t = t.replace(a, b) }
    t.trim().to_string()
}
pub fn text(t: &str) -> Option<Read> {
    if t.len() > 8000 { return None }
    let t = t.trim().trim_end_matches(['.', '?', ';']).trim_start_matches("circuit").trim_start_matches(':').trim();
    listed(t).or_else(|| chain(t))
}
pub fn circuit(t: &str) -> Option<Expr> {
    // Most texts are something else: at least two parts take some room and a sign or a word between them
    if t.len() < 8 || !t.contains(|c: char| c.is_ascii_digit()) && !t.contains(['+', '|', ';']) { return None }
    let Some(r) = text(t) else { return almost(t).then(|| Expr::call("Circuit", vec![Expr::str(t)])) };
    let e = Expr::call("Circuit", vec![Expr::list(r.parts)]);
    if r.left.is_empty() && !crate::net::formed(&e) && almost(t) { return Some(Expr::call("Circuit", vec![Expr::str(t)])) }
    (r.left.is_empty() && crate::net::formed(&e)).then_some(e)
}
/// Is this surely meant as parts with nodes, though something in it cannot be? Then the fault is said.
fn almost(t: &str) -> bool {
    let l: Vec<Vec<&str>> = t.split([';', '\n']).map(|p| p.split_whitespace().collect::<Vec<_>>()).filter(|w| !w.is_empty()).collect();
    let looks = |w: &Vec<&str>| (4..=6).contains(&w.len()) && named(w[0]) && w[0].len() < 5 && w[0][1..].starts_with(|c: char| c.is_ascii_digit()) && kind(w[0]).is_some_and(|k| k.1 == 2) && node(w[1]) && node(w[2]) && (is_ground(w[1]) || is_ground(w[2]) || l.len() > 1);
    !l.is_empty() && l.iter().all(looks)
}
/// Why the text is no circuit.
pub fn fault(t: &str) -> Say {
    let l: Vec<&str> = t.split([';', '\n']).map(str::trim).filter(|p| !p.is_empty()).collect();
    if !almost(t) { return "This is not understood as a circuit. Write each part with its name, its nodes and its value: V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k".into() }
    for p in &l {
        let w: Vec<&str> = p.split_whitespace().collect();
        let (name, size) = (w[0].to_string(), w[3..].join(" "));
        if size.starts_with('-') { return say!("{name} has {size}. The value of this part cannot be below 0: to turn a source round, exchange its two nodes", name, size) }
        if name.starts_with(['R', 'r']) && size.ends_with('m') { return say!("{size} beside {name} can be read in two ways. Write {small} for thousandths or {large} for millions", small = format!("{size}ohm"), large = format!("{}M", size.trim_end_matches('m')), size, name) }
        if spice(p).is_none() { return say!("The value {size} of {name} is not understood. Write it as 10k, 4.7 ohm, 100nF, 10mH, 12V or 20mA", size, name) }
    }
    if l.len() == 1 { return say!("{name} alone is no circuit: nothing leads the current back. A second part has to join the same two nodes", name = l[0].split_whitespace().next().unwrap_or("").to_string()) }
    "Every part of a circuit needs a name of its own, and a capacitor, a coil or a diode needs a value above 0".into()
}
/// Several lines of which at least two are parts and the others a title, remarks and commands.
pub fn pasted(t: &str) -> Option<Expr> {
    if !t.contains('\n') || t.len() > 8000 { return None }
    let r = listed(t.trim())?;
    let grounded = r.parts.iter().any(|p| p.args()[1].args().iter().any(|n| n.as_str().is_some_and(is_ground)));
    (grounded && crate::net::formed(&Expr::call("Circuit", vec![Expr::list(r.parts)]))).then(|| Expr::call("CircuitReport", vec![Expr::call("Circuit", vec![Expr::str(t)])]))
}
/// `V1 in 0 12 V; R1 in out 10 kΩ`
pub fn said(e: &Expr) -> String {
    let shown = |v: &Expr| match v.args() {
        [n, u] if v.args_of("Quantity").is_some() => format!("{} {}", n.as_rat().map_or_else(|| n.to_string(), |r| r.to_f64().to_string()), u.as_str().unwrap_or("").replace("ohm", "Ω")),
        [a, b] if v.is_list() => format!("{} {}", a.as_str().unwrap_or(""), b.as_rat().map_or_else(|| b.to_string(), |r| r.to_f64().to_string())),
        _ => v.as_str().map_or_else(|| if v.is_sym("None") { String::new() } else { v.to_string() }, String::from),
    };
    let one = |p: &Expr| { let a = p.args(); let at: Vec<&str> = a[1].args().iter().filter_map(Expr::as_str).collect(); format!("{} {} {}", a[0].as_str().unwrap_or(""), at.join(" "), shown(&a[2])).trim_end().to_string() };
    e.args().first().map_or(String::new(), |l| if l.is_list() { l.args().iter().map(one).collect::<Vec<_>>().join("; ") } else { "a circuit".into() })
}
/// `R2`, `the 6 ohm resistor`, `the battery`, `the LED`
pub fn chosen(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("resistor ").trim_start_matches("part ").trim();
    if !t.contains(' ') && named(t) && t.len() > 1 && !WORDS.iter().any(|w| w.0 == t.to_lowercase()) { return t[1..].starts_with(|c: char| c.is_ascii_digit() || matches!(c, 'L' | 'l' | 'x' | 'X' | 's' | '_')).then(|| Expr::str(capital(t))) }
    if let Some((_, c)) = WORDS.iter().find(|w| w.0 == t.to_lowercase()) { return Some(Expr::str(c.to_string())) }
    // "a 9 V battery with" is no resistor of 9 ohm
    if !t.starts_with(|c: char| c.is_ascii_digit()) || !t.contains(|c: char| c.is_alphabetic() || c == 'Ω') { return None }
    let (n, c, v) = thing(t)?;
    (n.is_none() && !matches!(c, 'V' | 'I' | 'D' | 'Z') && v.args_of("Quantity").is_some()).then_some(v)
}
pub fn is_chosen(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| kind(t).is_some()) || ["ohm", "F", "H"].iter().any(|u| unit::of(e).map(|x| x.dim) == unit::unit(u).map(|x| x.dim) && unit::is(e))
}
/// The name of a node: `out`, `node 2`, `b`
pub fn spot(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("node ").trim_start_matches("point ").trim();
    let low = t.to_lowercase();
    if ["output", "ground"].contains(&low.as_str()) { return Some(Expr::str(if low == "output" { "out" } else { "0" })) }
    (node(t) && !matches!(low.as_str(), "of" | "the" | "an" | "if" | "for" | "with" | "all" | "each" | "node" | "point" | "it" | "is" | "there")).then(|| Expr::str(t))
}
