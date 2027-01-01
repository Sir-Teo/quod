//! Text as people write it: alphabets, the stems of words, values read from text, addresses of the web, and LaTeX.
use super::seq::*;
use super::strings::written;
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::Kind;
use quod_expr::{sym, Expr};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Alphabet", "the letters from a to z; Alphabet[\"Greek\"] those of another alphabet").args(0, 1).run(Exact, |cx, a| {
        let name = match a.first() {
            None => "English",
            Some(n) => match n.as_str() {
                Some(n) => n,
                None => return if n.bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Input, "Alphabet needs the name of a language, such as \"Greek\"") },
            },
        };
        match ALPHABETS.iter().find(|x| x.0.split(' ').any(|x| x.eq_ignore_ascii_case(name))) {
            Some((_, l)) => Ok(Out::Done(Expr::list(l.chars().map(|c| Expr::str(c.to_string())).collect()))),
            None => cx.refuse(Kind::Unsupported, format!("The alphabet \"{name}\" is not known here. These are: {}", ALPHABETS.iter().map(|x| x.0.replace(' ', ", ")).collect::<Vec<_>>().join(", "))),
        }
    }).examples(&[("Length[Alphabet[]]", "26"), ("Alphabet[\"Greek\"][[3]]", "\"γ\"")]),
    f("TextString", "TextString[e] is e as text that people read; TextString[l, ListFormat -> {\"\", \", \", \"\"}] says what stands before, between and after the elements").args(1, 4).run(Exact, |cx, a| {
        let mut list = None;
        for o in &a[1..] {
            match o.args_if(sym::RULE) {
                Some([k, v]) if k.is_sym("ListFormat") && v.is_list() && v.len() == 3 && v.args().iter().all(|x| x.as_str().is_some()) => list = Some(v.clone()),
                _ => return cx.refuse(Kind::Unsupported, format!("TextString knows ListFormat -> {{\"begin\", \"between\", \"end\"}} here, and not {}", o.text(60).0)),
            }
        }
        match list {
            Some(f) if a[0].is_list() => Ok(said("StringJoin[a2[[1]],Riffle[Map[TextString,a1],a2[[2]]],a2[[3]]]", &[a[0].clone(), f])),
            _ => Ok(Out::Done(Expr::str(written(cx, &a[0], false)?))),
        }
    }).examples(&[("TextString[{1/2,\"ok\"}]", "\"{1/2, ok}\""), ("TextString[{1,2},ListFormat->{\"\",\"; \",\"\"}]", "\"1; 2\"")]),
    f("WordStem", "WordStem[w] is what the forms of an English word have in common, by the rules of Porter: \"hous\" for \"houses\"").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| {
        let Some(s) = a[0].as_str() else { return if a[0].bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Input, "WordStem needs a word in quotes") } };
        if !s.chars().all(|c| c.is_ascii_alphabetic() || c == '\'') {
            return cx.refuse(Kind::Input, "WordStem takes one English word, written with the letters from a to z");
        }
        cx.spend(16 * s.len() as u64)?;
        Ok(Out::Done(Expr::str(stem(&s.to_lowercase()))))
    }).examples(&[("WordStem[\"houses\"]", "\"hous\""), ("WordStem[{\"running\",\"relational\"}]", "{\"run\",\"relat\"}")]),
    f("Interpreter", "Interpreter[\"Number\"][s] reads the text s as a number. It knows Integer, Number, Real, String, Boolean, Expression, Color, Date and Quantity").args(1, 1).on_head(|cx, h, a| {
        let ([kind], [t]) = (h.args(), a) else { return Ok(Out::Same) };
        if t.is_list() {
            return Ok(said("Map[Interpreter[a1],a2]", &[kind.clone(), t.clone()]));
        }
        let (Some(kind), Some(s)) = (kind.as_str(), t.as_str()) else {
            return if kind.bloom() != 0 || t.bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Input, "Interpreter needs the name of a kind and a text, such as Interpreter[\"Number\"][\"2,350.5\"]") };
        };
        cx.spend(8 * s.len() as u64)?;
        let s = s.trim();
        let r = match kind {
            "String" => Some(t.clone()),
            "Integer" => match number(s) { Some(e) => Some(cx.value(&e)?).filter(|e| e.as_int().is_some()), None => None },
            "Number" | "Real" => match number(s) { Some(e) => Some(cx.value(&e)?), None => None },
            "Boolean" => match &*s.to_lowercase() {
                "true" | "yes" | "on" | "1" => Some(Expr::bool(true)),
                "false" | "no" | "off" | "0" => Some(Expr::bool(false)),
                _ => None,
            },
            "Expression" => quod_expr::parse(s).ok().map(|e| Expr::call("HoldComplete", vec![e])),
            "Date" => return Ok(said("DateObject[a1]", &[Expr::str(s)])),
            "Quantity" => return Ok(said("Quantity[a1]", &[Expr::str(s)])),
            "Color" => return Ok(said("RGBColor[a1]", &[Expr::str(s)])),
            _ => return cx.refuse(Kind::Unsupported, format!("Interpreter does not know \"{kind}\" here. It knows Integer, Number, Real, String, Boolean, Expression, Color, Date and Quantity")),
        };
        Ok(match r {
            Some(e) if kind == "Expression" => Out::Eval(e.args()[0].clone()),
            Some(e) => Out::Done(e),
            None => said("Failure[\"InterpretationFailure\",<|\"MessageTemplate\"->\"The text cannot be read as `Kind`\",\"MessageParameters\"-><|\"Kind\"->a1|>,\"Input\"->a2|>]", &[Expr::str(kind), t.clone()]),
        })
    }).examples(&[("Interpreter[\"Integer\"][\"1204\"]", "1204"), ("Interpreter[\"Boolean\"][\"yes\"]", "True")]),
    f("URLParse", "URLParse[u] are the parts of the address u as an association; URLParse[u, \"Port\"] is one of them").args(1, 2).run(Exact, |cx, a| {
        let Some(s) = a[0].as_str() else { return if a[0].bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Input, "URLParse needs an address in quotes") } };
        cx.spend(8 * s.len() as u64)?;
        let parts = address(s).or_else(|e| cx.refuse(Kind::Input, e))?;
        let one = |n: &str| parts.iter().find(|p| p.0 == n).map(|p| p.1.clone());
        let all: Vec<Expr> = parts.iter().map(|p| Expr::fn2(sym::RULE, Expr::str(p.0), p.1.clone())).collect();
        match a.get(1) {
            None => Ok(Out::Eval(Expr::of(sym::ASSOCIATION, all))),
            Some(n) => {
                let names: Option<Vec<Expr>> = if n.is_list() { (0..n.len()).map(|k| one(n.at(k)?.as_str()?)).collect() } else { n.as_str().and_then(one).map(|e| vec![e]) };
                match names {
                    Some(v) if n.is_list() => Ok(Out::Eval(Expr::list(v))),
                    Some(mut v) => Ok(Out::Eval(v.pop().expect("one"))),
                    None => cx.refuse(Kind::Input, format!("The parts of an address are {}", parts.iter().map(|p| p.0).collect::<Vec<_>>().join(", "))),
                }
            }
        }
    }).examples(&[("URLParse[\"https://a.org:81/x?k=2\",\"Port\"]", "81"), ("URLParse[\"https://a.org/x?k=2\",\"Query\"]", "{\"k\"->\"2\"}")]),
    f("URLBuild", "URLBuild[{\"https://a.org\", \"b\"}, {\"q\" -> \"1 2\"}] is the address with these steps and this query; it also puts together what URLParse took apart").args(1, 2).run(Exact, |cx, a| {
        if a[0].as_assoc().is_some() {
            return put_together(cx, a);
        }
        let steps: Option<Vec<String>> = match a[0].as_str() {
            Some(s) => Some(vec![s.to_string()]),
            None if a[0].is_list() => (0..a[0].len()).map(|k| a[0].at(k)?.as_str().map(str::to_string)).collect(),
            None => None,
        };
        let Some(steps) = steps.filter(|s| !s.is_empty()) else { return if cx.is_open(&a[0]) { Ok(Out::Same) } else { cx.refuse(Kind::Input, "URLBuild needs an address, or a list that begins with one") } };
        cx.spend(8 * steps.iter().map(|s| s.len() as u64 + 1).sum::<u64>())?;
        let mut out = steps[0].trim_end_matches('/').to_string();
        for s in &steps[1..] {
            out.push('/');
            out.push_str(&percent(s.trim_matches('/'), true));
        }
        if steps.len() == 1 {
            out.clone_from(&steps[0]);
        }
        if let Some(q) = a.get(1) {
            let rules = match q.as_assoc() {
                Some(m) => m.iter().map(|p| Some((p.0.clone(), p.1.clone()))).collect(),
                None if q.is_list() => q.args().iter().map(|r| r.args_if(sym::RULE).map(|r| (r[0].clone(), r[1].clone()))).collect(),
                None => q.args_if(sym::RULE).map(|r| vec![(r[0].clone(), r[1].clone())]),
            };
            let Some(rules): Option<Vec<(Expr, Expr)>> = rules else { return cx.refuse(Kind::Input, "The query has to be rules such as \"q\" -> \"value\"") };
            for (k, (name, v)) in rules.iter().enumerate() {
                out.push(if k > 0 || out.contains('?') { '&' } else { '?' });
                let (name, v) = (written(cx, name, false)?, written(cx, v, false)?);
                cx.spend(8 * (name.len() + v.len()) as u64)?;
                out.push_str(&(percent(&name, false) + "=" + &percent(&v, false)));
            }
        }
        Ok(Out::Done(Expr::str(out)))
    }).examples(&[("URLBuild[{\"https://a.org\",\"b\"},{\"q\"->\"1 2\"}]", "\"https://a.org/b?q=1%202\"")]),
];
const ALPHABETS: &[(&str, &str)] = &[
    ("English Latin", "abcdefghijklmnopqrstuvwxyz"),
    ("Greek", "αβγδεζηθικλμνξοπρστυφχψω"),
    ("Russian Cyrillic", "абвгдеёжзийклмнопрстуфхцчшщъыьэюя"),
    ("Ukrainian", "абвгґдеєжзиіїйклмнопрстуфхцчшщьюя"),
    ("Hebrew", "אבגדהוזחטיכלמנסעפצקרשת"),
    ("Spanish", "abcdefghijklmnñopqrstuvwxyz"),
    ("Swedish", "abcdefghijklmnopqrstuvwxyzåäö"),
    ("Danish Norwegian", "abcdefghijklmnopqrstuvwxyzæøå"),
    ("Turkish", "abcçdefgğhıijklmnoöprsştuüvyz"),
    ("Polish", "aąbcćdeęfghijklłmnńoóprsśtuwyzźż"),
];
/// A number as people write it: `2,350.5`, `-7`, `3/4`, `1.2e3`, `45%`. A comma stands only between groups of three digits.
fn number(s: &str) -> Option<Expr> {
    let (neg, t) = match s.strip_prefix(['-', '\u{2212}']) {
        Some(t) => (true, t),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let (t, percent) = t.strip_suffix('%').map_or((t, false), |t| (t.trim_end(), true));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    let whole = |s: &str| {
        let mut g = s.split(',');
        let first = g.next()?;
        let rest: Vec<&str> = g.collect();
        (digits(first) && (rest.is_empty() || first.len() <= 3) && rest.iter().all(|x| x.len() == 3 && digits(x))).then(|| s.replace(',', ""))
    };
    let text = if let Some((a, b)) = t.split_once('/') {
        let b = whole(b.trim())?;
        if b.bytes().all(|c| c == b'0') {
            return None;
        }
        format!("{}/{b}", whole(a.trim())?)
    } else {
        let (m, e) = t.split_once(['e', 'E']).map_or((t, None), |(m, e)| (m, Some(e)));
        let m = match m.split_once('.') {
            Some((a, b)) if digits(b) && !a.is_empty() => format!("{}.{b}", whole(a)?),
            Some((a, b)) if digits(b) && a.is_empty() => format!("0.{b}"),
            Some(_) => return None,
            None => whole(m)?,
        };
        match e {
            Some(e) if digits(e.trim_start_matches(['-', '+'])) && e.len() < 6 && !e[1..].contains(['-', '+']) => format!("{m}*10^({})", e.trim_start_matches('+')),
            Some(_) => return None,
            None => m,
        }
    };
    quod_expr::parse(&format!("{}({text}){}", if neg { "-" } else { "" }, if percent { "/100" } else { "" })).ok()
}
/// Is it a character that an address has as it is?
fn plain(c: u8, path: bool) -> bool {
    c.is_ascii_alphanumeric() || b"-_.~".contains(&c) || path && b"/:@!$'()*,;=+&".contains(&c)
}
fn percent(s: &str, path: bool) -> String {
    s.bytes().map(|c| if plain(c, path) { (c as char).to_string() } else { format!("%{c:02X}") }).collect()
}
fn unpercent(s: &str) -> Option<String> {
    let (b, mut out, mut k) = (s.as_bytes(), vec![], 0);
    while k < b.len() {
        if b[k] == b'%' {
            out.push(u8::from_str_radix(s.get(k + 1..k + 3)?, 16).ok()?);
            k += 2;
        } else {
            out.push(if b[k] == b'+' { b' ' } else { b[k] });
        }
        k += 1;
    }
    String::from_utf8(out).ok()
}
fn address(s: &str) -> Result<Vec<(&'static str, Expr)>, String> {
    let none = Expr::sym("None");
    let or = |x: Option<&str>| x.map_or(none.clone(), Expr::str);
    let (s, fragment) = s.split_once('#').map_or((s, None), |(a, b)| (a, Some(b)));
    let (s, query) = s.split_once('?').map_or((s, None), |(a, b)| (a, Some(b)));
    let scheme = s.split_once(':').filter(|(a, _)| a.starts_with(|c: char| c.is_ascii_alphabetic()) && a.bytes().all(|c| c.is_ascii_alphanumeric() || b"+-.".contains(&c)));
    let (scheme, s) = scheme.map_or((None, s), |(a, b)| (Some(a), b));
    let (host, path) = match s.strip_prefix("//") {
        Some(s) => s.find('/').map_or((Some(s), ""), |k| (Some(&s[..k]), &s[k..])),
        None => (None, s),
    };
    let (user, host) = host.map_or((None, None), |h| h.rsplit_once('@').map_or((None, Some(h)), |(u, h)| (Some(u), Some(h))));
    let (host, port) = match host.map(|h| (h, h.rsplit_once(':').filter(|(a, _)| !a.contains('[') || a.ends_with(']')))) {
        Some((_, Some((h, p)))) => (Some(h), if p.is_empty() { None } else { Some(p.parse::<u16>().map_err(|_| format!("{p} is no port: it is a number up to 65535"))?) }),
        Some((h, None)) => (Some(h), None),
        None => (None, None),
    };
    let clear = |s: &str| unpercent(s).ok_or_else(|| format!("{s} has a % that is not followed by two hexadecimal digits of a character"));
    let steps: Result<Vec<Expr>, String> = path.split('/').filter(|_| !path.is_empty()).map(|p| clear(&p.replace('+', "%2B")).map(Expr::str)).collect();
    let pairs: Result<Vec<Expr>, String> = query.unwrap_or("").split('&').filter(|q| !q.is_empty()).map(|q| {
        let (k, v) = q.split_once('=').unwrap_or((q, ""));
        Ok(Expr::fn2(sym::RULE, Expr::str(clear(k)?), Expr::str(clear(v)?)))
    }).collect();
    Ok(vec![
        ("Scheme", or(scheme)),
        ("User", or(user)),
        ("Domain", or(host)),
        ("Port", port.map_or(none.clone(), |p| Expr::from(p as i64))),
        ("Path", Expr::list(steps?)),
        ("PathString", Expr::str(path)),
        ("Query", Expr::list(pairs?)),
        ("QueryString", or(query)),
        ("Fragment", or(fragment)),
    ])
}
/// The other way round, from what `address` gives.
fn put_together(cx: &mut crate::Cx, a: &[Expr]) -> super::R {
    const KNOWN: [&str; 9] = ["Scheme", "User", "Domain", "Port", "Path", "PathString", "Query", "QueryString", "Fragment"];
    let parts = a[0].as_assoc().expect("an association");
    if let Some((k, _)) = parts.iter().find(|p| p.0.as_str().is_none_or(|k| !KNOWN.contains(&k))) {
        return cx.refuse(Kind::Input, format!("{k} is no part of an address. The parts are {}", KNOWN.join(", ")));
    }
    let get = |k: &str| parts.iter().find(|p| p.0.as_str() == Some(k)).map(|p| p.1.clone()).filter(|v| !v.is_sym("None"));
    let text = |k: &str| get(k).map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string));
    let mut out = text("Scheme").map_or(String::new(), |s| s + ":");
    if let Some(d) = text("Domain") {
        out.push_str("//");
        if let Some(u) = text("User") {
            out.push_str(&(u + "@"));
        }
        out.push_str(&d);
        if let Some(p) = text("Port") {
            out.push_str(&(String::from(":") + &p));
        }
    }
    match get("Path") {
        Some(v) if v.is_list() => {
            let steps: Option<Vec<String>> = (0..v.len()).map(|k| Some(percent(v.at(k)?.as_str()?, true))).collect();
            let Some(steps) = steps else { return cx.refuse(Kind::Input, "The path of an address is a list of texts") };
            let path = steps.join("/");
            // A path behind a domain begins with a stroke
            if get("Domain").is_some() && !path.is_empty() && !path.starts_with('/') {
                out.push('/');
            }
            out.push_str(&path);
        }
        _ => out.push_str(&text("PathString").unwrap_or_default()),
    }
    let query = get("Query").filter(|q| q.len() > 0);
    if let (None, Some(q)) = (&query, text("QueryString")) {
        out.push_str(&(String::from("?") + &q));
    }
    cx.spend(8 * out.len() as u64)?;
    let end = text("Fragment").map_or(String::new(), |f| String::from("#") + &percent(&f, false));
    let more = query.into_iter().chain(a.get(1).cloned()).collect::<Vec<_>>();
    let mut v = Expr::str(out);
    for q in more {
        v = cx.value(&Expr::call("URLBuild", vec![v, q]))?;
    }
    Ok(Out::Done(Expr::str(v.as_str().unwrap_or("").to_string() + &end)))
}

// ---------- the stem of a word ----------
/// M. F. Porter, An algorithm for suffix stripping, Program 14 (1980).
fn stem(word: &str) -> String {
    let mut w = word.trim_end_matches("'s").trim_matches('\'').as_bytes().to_vec();
    if w.len() < 3 {
        return String::from_utf8(w).expect("letters");
    }
    fn consonant(w: &[u8], k: usize) -> bool {
        match w[k] {
            b'a' | b'e' | b'i' | b'o' | b'u' => false,
            b'y' => k == 0 || !consonant(w, k - 1),
            _ => true,
        }
    }
    // How often a vowel is followed by a consonant
    let measure = |w: &[u8]| (1..w.len()).filter(|k| consonant(w, *k) && !consonant(w, *k - 1)).count();
    let vowel = |w: &[u8]| (0..w.len()).any(|k| !consonant(w, k));
    let double = |w: &[u8]| w.len() > 1 && w[w.len() - 1] == w[w.len() - 2] && consonant(w, w.len() - 1);
    let short = |w: &[u8]| {
        let n = w.len();
        n > 2 && consonant(w, n - 1) && !consonant(w, n - 2) && consonant(w, n - 3) && !b"wxy".contains(&w[n - 1])
    };
    let cut = |w: &[u8], s: &str| w.strip_suffix(s.as_bytes()).map(<[u8]>::to_vec);
    // The first of the endings that is there decides, whether its condition holds or not
    let swap = |w: Vec<u8>, table: &[(&str, &str)], least: usize| match table.iter().find_map(|(a, b)| cut(&w, a).map(|r| (r, b))) {
        Some((r, b)) if measure(&r) > least => [&r, b.as_bytes()].concat(),
        _ => w,
    };
    w = if let Some(r) = cut(&w, "sses") { [&r[..], b"ss"].concat() } else if let Some(r) = cut(&w, "ies") { [&r[..], b"i"].concat() } else if w.ends_with(b"ss") { w } else { cut(&w, "s").unwrap_or(w) };
    if let Some(r) = cut(&w, "eed") {
        if measure(&r) > 0 {
            w.pop();
        }
    } else if let Some(mut r) = cut(&w, "ed").or_else(|| cut(&w, "ing")).filter(|r| vowel(r)) {
        if [&b"at"[..], b"bl", b"iz"].iter().any(|e| r.ends_with(e)) || !double(&r) && measure(&r) == 1 && short(&r) {
            r.push(b'e');
        } else if double(&r) && !b"lsz".contains(&r[r.len() - 1]) {
            r.pop();
        }
        w = r;
    }
    if let Some(r) = cut(&w, "y").filter(|r| vowel(r)) {
        w = [&r[..], b"i"].concat();
    }
    w = swap(w, &[("ational", "ate"), ("tional", "tion"), ("enci", "ence"), ("anci", "ance"), ("izer", "ize"), ("abli", "able"), ("alli", "al"), ("entli", "ent"), ("eli", "e"), ("ousli", "ous"), ("ization", "ize"), ("ation", "ate"), ("ator", "ate"), ("alism", "al"), ("iveness", "ive"), ("fulness", "ful"), ("ousness", "ous"), ("aliti", "al"), ("iviti", "ive"), ("biliti", "ble")], 0);
    w = swap(w, &[("icate", "ic"), ("ative", ""), ("alize", "al"), ("iciti", "ic"), ("ical", "ic"), ("ful", ""), ("ness", "")], 0);
    let ends = ["al", "ance", "ence", "er", "ic", "able", "ible", "ant", "ement", "ment", "ent", "ion", "ou", "ism", "ate", "iti", "ous", "ive", "ize"];
    if let Some((e, r)) = ends.iter().find_map(|e| cut(&w, e).map(|r| (e, r))) {
        if measure(&r) > 1 && (*e != "ion" || r.ends_with(b"s") || r.ends_with(b"t")) {
            w = r;
        }
    }
    if let Some(r) = cut(&w, "e") {
        if measure(&r) > 1 || measure(&r) == 1 && !short(&r) {
            w = r;
        }
    }
    if w.ends_with(b"ll") && measure(&w) > 1 {
        w.pop();
    }
    String::from_utf8(w).expect("letters")
}

// ---------- LaTeX ----------
/// A formula in LaTeX as it is typed here. Letters side by side are factors, as in print.
pub(super) fn from_tex(s: &str) -> Result<String, String> {
    let s = s.trim().trim_start_matches("\\(").trim_end_matches("\\)").trim_matches('$');
    let mut r = Tex { c: s.chars().collect(), k: 0 };
    let e = r.sum(None, 0)?;
    if e.is_empty() { Err("there is no formula in it".into()) } else { Ok(e) }
}
struct Tex {
    c: Vec<char>,
    k: usize,
}
impl Tex {
    fn space(&mut self) {
        while self.c.get(self.k).is_some_and(|c| c.is_whitespace() || *c == '~') {
            self.k += 1;
        }
    }
    fn peek(&mut self) -> Option<char> {
        self.space();
        self.c.get(self.k).copied()
    }
    fn eat(&mut self, c: char) -> bool {
        let yes = self.peek() == Some(c);
        self.k += yes as usize;
        yes
    }
    fn command(&mut self) -> String {
        let from = self.k;
        while self.c.get(self.k).is_some_and(|c| c.is_ascii_alphabetic()) {
            self.k += 1;
        }
        if self.k == from {
            self.k += 1;
        }
        self.c[from..self.k.min(self.c.len())].iter().collect()
    }
    /// `{...}`, or one letter or digit.
    fn group(&mut self, deep: u32) -> Result<String, String> {
        if self.eat('{') {
            let r = self.sum(Some("}"), deep + 1)?;
            return Ok(format!("({r})"));
        }
        match self.peek() {
            Some(c) if c.is_alphanumeric() => {
                self.k += 1;
                Ok(c.to_string())
            }
            Some('\\') => self.factor(deep + 1)?.ok_or_else(|| "something is missing after a sign".into()),
            _ => Err("a { is missing".into()),
        }
    }
    /// Until `end`, which is a character, or the closing bracket after `\right`.
    fn sum(&mut self, end: Option<&str>, deep: u32) -> Result<String, String> {
        if deep > 60 {
            return Err("it is nested too deeply".into());
        }
        let mut out = String::new();
        loop {
            let Some(c) = self.peek() else { return if end.is_none() { Ok(out) } else { Err(format!("a {} is missing", end.unwrap_or(""))) } };
            if end == Some(&*c.to_string()) {
                self.k += 1;
                return Ok(out);
            }
            if c == '\\' {
                let from = self.k;
                self.k += 1;
                let name = self.command();
                if name == "right" && end.is_some_and(|e| e.starts_with("right")) {
                    self.space();
                    self.eat('\\');
                    let close = self.c.get(self.k).copied();
                    self.k += 1;
                    return if close.map(|c| format!("right{c}")).as_deref() == end { Ok(out) } else { Err("the brackets after \\left and \\right do not belong together".into()) };
                }
                let sign = match &*name {
                    "cdot" | "times" | "ast" => "*",
                    "div" => "/",
                    "pm" | "mp" => return Err("\\pm says two things at once: write one of them".into()),
                    "le" | "leq" | "leqslant" => "<=",
                    "ge" | "geq" | "geqslant" => ">=",
                    "ne" | "neq" => "!=",
                    "lt" => "<",
                    "gt" => ">",
                    "," | ";" | ":" | "!" | " " | "quad" | "qquad" | "displaystyle" | "textstyle" | "limits" => " ",
                    "to" | "rightarrow" => "->",
                    _ => {
                        self.k = from;
                        ""
                    }
                };
                if !sign.is_empty() {
                    out.push_str(sign);
                    continue;
                }
            }
            let sign = match c {
                '+' | '*' | '/' | '<' | '>' | ',' => Some(c.to_string()),
                '-' | '\u{2212}' => Some("-".into()),
                '=' => Some("==".into()),
                _ => None,
            };
            if let Some(s) = sign {
                self.k += 1;
                out.push_str(&s);
                continue;
            }
            match self.factor(deep)? {
                Some(f) => {
                    out.push(' ');
                    out.push_str(&f);
                }
                None => return Err(format!("I do not know what {c} means here")),
            }
        }
    }
    /// One factor with its powers.
    fn factor(&mut self, deep: u32) -> Result<Option<String>, String> {
        if deep > 60 {
            return Err("it is nested too deeply".into());
        }
        let Some(c) = self.peek() else { return Ok(None) };
        let mut base = if c.is_ascii_digit() || c == '.' {
            let from = self.k;
            while self.c.get(self.k).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
                self.k += 1;
            }
            self.c[from..self.k].iter().collect::<String>()
        } else if c.is_alphabetic() {
            self.k += 1;
            match c {
                'e' => "E".into(),
                'i' => "I".into(),
                'π' => "Pi".into(),
                c => c.to_string(),
            }
        } else if c == '(' {
            self.k += 1;
            format!("({})", self.sum(Some(")"), deep + 1)?)
        } else if c == '[' {
            self.k += 1;
            format!("({})", self.sum(Some("]"), deep + 1)?)
        } else if c == '{' {
            self.group(deep)?
        } else if c == '|' {
            self.k += 1;
            format!("Abs[{}]", self.sum(Some("|"), deep + 1)?)
        } else if c == '\\' {
            self.k += 1;
            let name = self.command();
            match &*name {
                "frac" | "dfrac" | "tfrac" => {
                    let (a, b) = (self.group(deep)?, self.group(deep)?);
                    format!("({a}/{b})")
                }
                "sqrt" => {
                    let n = if self.eat('[') { Some(self.sum(Some("]"), deep + 1)?) } else { None };
                    let x = self.group(deep)?;
                    n.map_or(format!("Sqrt[{x}]"), |n| format!("({x}^(1/({n})))"))
                }
                "binom" | "dbinom" | "tbinom" => format!("Binomial[{},{}]", self.group(deep)?, self.group(deep)?),
                "left" => {
                    self.space();
                    self.eat('\\');
                    let open = self.c.get(self.k).copied().ok_or("something is missing after \\left")?;
                    self.k += 1;
                    match open {
                        '(' => format!("({})", self.sum(Some("right)"), deep + 1)?),
                        '[' => format!("({})", self.sum(Some("right]"), deep + 1)?),
                        '{' => format!("({})", self.sum(Some("right}"), deep + 1)?),
                        '|' => format!("Abs[{}]", self.sum(Some("right|"), deep + 1)?),
                        _ => return Err(format!("I do not know the bracket {open} here")),
                    }
                }
                "infty" => "Infinity".into(),
                "pi" => "Pi".into(),
                "mathrm" | "text" | "operatorname" | "mathit" | "mathbf" => {
                    if !self.eat('{') {
                        return Err("a { is missing".into());
                    }
                    let name = self.command();
                    if !self.eat('}') {
                        return Err(format!("I do not know \\{name} here"));
                    }
                    match &*name {
                        "e" => "E".into(),
                        "i" => "I".into(),
                        n => match FUNCTIONS_TEX.iter().find(|x| x.0 == n) {
                            Some(f) => self.of(f.1, deep)?,
                            None => return Err(format!("I do not know the name {n} here")),
                        },
                    }
                }
                n if GREEK.contains(&n) => n.to_string(),
                n => match FUNCTIONS_TEX.iter().find(|x| x.0 == n) {
                    Some(f) => self.of(f.1, deep)?,
                    None => return Err(format!("I do not know \\{n}")),
                },
            }
        } else {
            return Ok(None);
        };
        loop {
            if self.eat('^') {
                let p = self.group(deep)?;
                base = format!("({base}^{p})");
            } else if self.eat('!') {
                base = format!("({base}!)");
            } else if self.peek() == Some('_') {
                return Err("names with an index, like x_1, are not read here".into());
            } else {
                return Ok(Some(base));
            }
        }
    }
    /// The argument of a function: a bracket, or what stands next to it up to a sign, as in `\sin 2x`.
    fn of(&mut self, f: &str, deep: u32) -> Result<String, String> {
        let base = if self.eat('_') {
            if f != "Log" {
                return Err("an index is read only at \\log here".into());
            }
            Some(self.group(deep)?)
        } else {
            None
        };
        let power = if self.eat('^') { Some(self.group(deep)?) } else { None };
        if power.as_deref().is_some_and(|p| p.contains('-')) {
            return Err("a negative power at the name of a function can mean its inverse or 1 divided by it: write what is meant".into());
        }
        let bracket = self.peek().is_some_and(|c| "({[|".contains(c)) || self.c[self.k.min(self.c.len())..].starts_with(&['\\', 'l', 'e', 'f', 't']);
        let mut x = String::new();
        if bracket {
            x = self.factor(deep + 1)?.unwrap_or_default();
        } else {
            while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '\\') {
                let from = self.k;
                if self.c[self.k] == '\\' {
                    self.k += 1;
                    let n = self.command();
                    self.k = from;
                    if !(GREEK.contains(&&*n) || ["pi", "frac", "dfrac", "tfrac", "sqrt"].contains(&&*n)) {
                        break;
                    }
                }
                x += " ";
                x += &self.factor(deep + 1)?.unwrap_or_default();
            }
        }
        if x.trim().is_empty() {
            return Err("a function has nothing it is taken of".into());
        }
        let r = base.map_or(format!("{f}[{x}]"), |b| format!("{f}[{b},{x}]"));
        Ok(power.map_or(r.clone(), |p| format!("({r}^{p})")))
    }
}
const FUNCTIONS_TEX: &[(&str, &str)] = &[("sin", "Sin"), ("cos", "Cos"), ("tan", "Tan"), ("cot", "Cot"), ("sec", "Sec"), ("csc", "Csc"), ("arcsin", "ArcSin"), ("arccos", "ArcCos"), ("arctan", "ArcTan"), ("sinh", "Sinh"), ("cosh", "Cosh"), ("tanh", "Tanh"), ("coth", "Coth"), ("exp", "Exp"), ("ln", "Log"), ("log", "Log"), ("max", "Max"), ("min", "Min"), ("gcd", "GCD"), ("det", "Det")];
const GREEK: &[&str] = &["alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "zeta", "eta", "theta", "vartheta", "iota", "kappa", "lambda", "mu", "nu", "xi", "rho", "sigma", "tau", "upsilon", "phi", "varphi", "chi", "psi", "omega", "Theta", "Lambda", "Xi", "Sigma", "Phi", "Psi", "Omega"];
