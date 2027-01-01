//! Whole questions in the words of people: which call they stand for.
use crate::sets;
use crate::stmt::{self, S};
use crate::work::{rule, text};
use quod_expr::Expr;

fn call(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
fn none() -> Expr {
    Expr::list(vec![])
}
// ---------- statements ----------
/// Behind words such as "truth table", where `a + b'` and `p ^ q` cannot be sums and powers.
pub fn switches(t: &str) -> Option<Expr> {
    let r = stmt::statement(t.trim_end_matches(['?', '.']))?;
    (!matches!(r.is, S::Var(_) | S::Is(_))).then(|| r.is.expr(&r.names))
}
/// By itself or behind "simplify": what could be a sum, a power, a rule or "a divides b" is none.
pub fn statement(t: &str) -> Option<Expr> {
    let t = t.trim_end_matches(['?', '.']);
    let word = |w: &str| t.to_ascii_lowercase().split(|c: char| !c.is_alphanumeric()).any(|x| x == w);
    let sure = ["and", "or", "not", "iff", "implies", "xor", "nand", "nor", "if", "neither"].iter().any(|w| word(w)) || t.contains(['∧', '∨', '¬', '↔', '⇔', '→', '⇒', '⊕', '⊻']) || ["&&", "||", "<->", "<=>", "=>", "/\\", "\\/"].iter().any(|s| t.contains(s));
    let r = stmt::statement(t)?;
    // "1 and 1" is no statement, "true and false" is one
    if r.names.is_empty() && !word("true") && !word("false") { return None }
    // p -> q and p & q with the letters of logic; y' + x is a differential equation, a'b + c none
    let usual = r.names.iter().all(|n| matches!(n.as_str(), "p" | "q" | "r" | "s" | "P" | "Q" | "R" | "S")) && !t.contains(['+', '*', '·', '\'']) && (r.names.len() > 1 && t.contains(['&', '~', '!', '|']) || t.contains("->") && r.names.len() > 1);
    let switches = t.contains(['\'', '’']) && t.contains(['+', '(']) && r.names.len() > 1 && !r.names.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z" | "f" | "g" | "u"));
    ((sure || usual || switches) && !matches!(r.is, S::Var(_) | S::Is(_) | S::Not(_) if r.names.len() < 2)).then(|| r.is.expr(&r.names))
}
/// The same, and "not not p" as well.
pub fn sure(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['"', '“', '”']);
    statement(t).or_else(|| (t.trim_start().get(..4).is_some_and(|w| w.eq_ignore_ascii_case("not ")) || t.trim_start().starts_with(['¬', '~', '!'])).then(|| switches(t)).flatten())
}
pub fn said(e: &Expr) -> String {
    S::of(e).map_or_else(|| e.to_string(), |(s, n)| s.text(&n, false))
}
/// "p -> q, p", "p or q; not p" as a list of statements.
pub fn premises(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['"', '“', '”']);
    let of = |by: &[&str]| split(t, by).iter().filter(|p| !p.trim().is_empty()).map(|p| one(p)).collect::<Option<Vec<Expr>>>();
    // "p -> q and p" are two things that are given, and not p -> (q and p)
    of(&[", and ", "; and ", " and ", ". ", ",", ";"]).or_else(|| of(&[", and ", "; and ", ". ", ",", ";"])).filter(|v| !v.is_empty()).map(Expr::list)
}
/// A statement, also one that is a letter alone.
pub fn one(t: &str) -> Option<Expr> {
    let r = stmt::statement(t.trim().trim_end_matches(['?', '.']).trim_matches(['"', '“', '”']))?;
    Some(r.is.expr(&r.names))
}
pub fn are(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && crate::work::items(e).iter().all(crate::work::is)
}
/// `p -> q, p therefore q`, `p implies q, q implies r; so p implies r`
pub fn argument(t: &str) -> Option<Expr> {
    let t = ["is the following valid", "is the following argument valid", "is this argument valid", "is the argument valid", "is this valid", "is it valid"].iter().find_map(|w| lead(t, &[w])).map_or(t, |r| r.trim_start_matches([':', ',', '?', ' ']));
    let low = t.to_lowercase();
    let (at, w) = ["therefore", "∴", "⊢", "⊨", "|-", " hence ", ", so ", ". so ", "; so ", ", thus ", ". thus "].iter().find_map(|w| Some((low.find(w)?, w.len())))?;
    if low.len() != t.len() { return None }
    let given = t[..at].trim().trim_start_matches("if ").trim_end_matches([',', ';', '.', ' ']);
    let given = if low.starts_with("if ") && t[..at].contains("then") { t[..at].trim().trim_end_matches([',', ';', '.', ' ']) } else { given };
    let ask = t[at + w..].trim().trim_start_matches([',', ':']).trim();
    let ask = ["is it valid", "is this valid", "valid"].iter().fold(ask, |a, e| a.trim_end_matches('?').trim_end().trim_end_matches(e).trim_end_matches([',', '.', ':', ' ', '?']));
    Some(call("ArgumentCheck", vec![premises(given)?, one(ask)?]))
}
pub fn is_argument(e: &Expr) -> bool {
    e.args_of("ArgumentCheck").is_some()
}
fn split<'a>(t: &'a str, by: &[&str]) -> Vec<&'a str> {
    let (mut out, mut depth, mut from, mut k) = (vec![], 0i32, 0, 0);
    while k < t.len() {
        let rest = &t[k..];
        let Some(c) = rest.chars().next() else { break };
        depth += matches!(c, '{' | '(' | '[') as i32 - matches!(c, '}' | ')' | ']') as i32;
        match by.iter().find(|b| depth == 0 && rest.starts_with(**b)) {
            Some(b) => { out.push(&t[from..k]); k += b.len(); from = k }
            None => k += c.len_utf8(),
        }
    }
    out.push(&t[from..]);
    out
}

/// `p -> q and not q -> not p`: cut where both sides have the same letters.
pub fn pair(t: &str) -> Option<Expr> {
    let low = t.to_lowercase();
    if low.len() != t.len() || t.len() > 300 { return None }
    let cuts: Vec<(Expr, Expr, bool)> = low.match_indices(" and ").filter_map(|(k, w)| {
        let (a, b) = (&t[..k], &t[k + w.len()..]);
        // "x + x and x" are sums
        statement(a).or_else(|| statement(b))?;
        let (a, b) = (stmt::statement(a)?, stmt::statement(b)?);
        Some((a.is.expr(&a.names), b.is.expr(&b.names), a.names == b.names))
    }).collect();
    let mut same = cuts.iter().filter(|c| c.2);
    let one = same.next().filter(|_| same.next().is_none()).or(cuts.first().filter(|_| cuts.len() == 1))?;
    Some(Expr::list(vec![one.0.clone(), one.1.clone()]))
}
pub fn is_pair(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args().iter().all(crate::work::is)
}
// ---------- if this, then that, in English ----------
/// `if it rains, then the ground is wet` as the two sentences `{"it rains", "the ground is wet"}`, and a statement of letters as it is.
pub fn conditional(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['.', '?', '!']).trim_matches('"');
    if let Some(r) = stmt::statement(t) { return matches!(r.is, S::Then(..)).then(|| r.is.expr(&r.names)) }
    let low = t.to_lowercase();
    if low.len() != t.len() || t.len() > 200 { return None }
    let inner = if low.starts_with("if ") { &t[3..] } else { return None };
    let low = inner.to_lowercase();
    let (a, b) = [", then ", " then ", ", "].iter().find_map(|w| low.find(w).map(|k| (&inner[..k], &inner[k + w.len()..])))?;
    (a.trim().contains(' ') || a.contains(['=', '>', '<'])).then_some(())?;
    Some(Expr::list(vec![text(a.trim()), text(b.trim())]))
}
pub fn is_conditional(e: &Expr) -> bool {
    e.args_of("Implies").is_some() && crate::work::is(e) || e.len() == 2 && e.is_list() && e.args().iter().all(|x| x.as_str().is_some_and(|t| !t.is_empty()))
}
/// The opposite of a clause. Where it is not plain which word to change, "it is not true that" says it.
pub fn opposite(t: &str) -> String {
    let w: Vec<&str> = t.split_whitespace().collect();
    let low: Vec<String> = w.iter().map(|w| w.to_lowercase()).collect();
    const PAIRS: &[(&str, &str)] = &[("≠", "="), ("≤", ">"), ("≥", "<"), ("<=", ">"), (">=", "<"), ("!=", "="), ("=", "≠"), (">", "≤"), ("<", "≥")];
    if let Some((k, p)) = PAIRS.iter().find_map(|p| t.find(p.0).map(|k| (k, p))) {
        if t.matches(['=', '<', '>', '≠', '≤', '≥']).count() == p.0.chars().filter(|c| *c != '!').count() && !low.iter().any(|w| matches!(w.as_str(), "and" | "or")) { return format!("{}{}{}", &t[..k], p.1, &t[k + p.0.len()..]) }
    }
    let every = low.iter().any(|w| matches!(w.as_str(), "all" | "every" | "each" | "some" | "any" | "no" | "nobody" | "everybody" | "everyone" | "someone" | "always" | "never" | "or" | "and" | "both" | "either" | "neither" | "nothing" | "everything" | "something" | "only"));
    if let Some(k) = low.iter().position(|w| w == "not").filter(|_| !every) {
        // "does not rain" would need the verb again
        if k > 0 && matches!(low[k - 1].as_str(), "is" | "are" | "was" | "were" | "am" | "can" | "will" | "has" | "have" | "must" | "should") { return w.iter().enumerate().filter(|x| x.0 != k).map(|x| *x.1).collect::<Vec<_>>().join(" ") }
    }
    if !every && !low.iter().any(|w| w == "not" || w.ends_with("n't")) {
        if let Some(k) = low.iter().position(|w| matches!(w.as_str(), "is" | "are" | "was" | "were" | "am" | "can" | "will" | "must" | "should")).filter(|k| *k > 0) {
            return format!("{} not {}", w[..=k].join(" "), w[k + 1..].join(" ")).trim().into();
        }
        match (low.first().map(String::as_str), w.get(1)) {
            (Some("it" | "he" | "she"), Some(v)) if v.ends_with('s') && !v.ends_with("ss") && v.len() > 3 => {
                let v = if ["shes", "ches", "oes", "sses", "xes"].iter().any(|e| v.ends_with(e)) { &v[..v.len() - 2] } else { &v[..v.len() - 1] };
                if !v.ends_with("ie") { return [&[w[0], "does not", v][..], &w[2..]].concat().join(" ") }
            }
            (Some("i" | "you" | "we" | "they"), Some(v)) if !v.ends_with("ed") && !matches!(*v, "had" | "went" | "did" | "got" | "saw" | "came" | "took" | "made" | "ate" | "ran") => return [&[w[0], "do not"][..], &w[1..]].concat().join(" "),
            _ => {}
        }
    }
    format!("it is not true that {t}")
}

/// What can be said the other way round: a statement, "if ... then ...", "all cats are grey", "the door is open"
pub fn claimed(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['.', '?', '!']).trim_matches(['"', '“', '”']);
    // "x + y" has another opposite, and so has x, but p is a statement by its name
    let own = |e: &Expr| !t.contains(['+', '*', '·']) && (e.as_sym().is_none() || t.len() == 1 && "pqrsPQRS".contains(t));
    statement(t).or_else(|| one(t).filter(own)).or_else(|| conditional(t)).or_else(|| {
        let low = format!(" {} ", t.to_lowercase());
        let verb = [" is ", " are ", " was ", " were ", " can ", " will ", " must ", " has ", " have "].iter().any(|w| low.contains(w)) || ["for all ", "for every ", "there ", "all ", "every ", "some ", "no ", "it ", "i ", "he ", "she ", "we ", "they ", "∀", "∃"].iter().any(|w| low.trim_start().starts_with(w)) && low.split_whitespace().count() > 2;
        (verb && t.len() < 200 && !t.contains(['{', '['])).then(|| text(t))
    })
}
pub fn is_claimed(e: &Expr) -> bool {
    crate::work::is(e) || is_conditional(e) || e.as_str().is_some_and(|t| !t.trim().is_empty())
}
/// The opposite of a whole sentence.
pub fn negated(t: &str) -> String {
    let after = |w: &str| (t.len() > w.len() && t.is_char_boundary(w.len()) && t[..w.len()].eq_ignore_ascii_case(w)).then(|| &t[w.len()..]);
    // For all x something, there is an x with something
    for w in ["for all ", "for every ", "for each ", "∀ ", "∀"] {
        // "for all x there is a y with ..." has no comma
        if let Some((x, p)) = after(w).and_then(|r| r.find(" there ").map(|k| (&r[..k], &r[k + 1..])).filter(|x| !x.0.contains([',', ':'])).or_else(|| r.split_once([',', ':']))) {
            let no = negated(p.trim());
            return format!("there is {} {} {} {no}", if x.trim().starts_with(|c: char| "aeioux".contains(c)) { "an" } else { "a" }, x.trim(), if no.starts_with("for all ") || no.starts_with("there ") { "such that" } else { "with" });
        }
    }
    for w in ["there is an ", "there is a ", "there exists an ", "there exists a ", "there exists ", "for some ", "∃ ", "∃"] {
        if let Some((x, p)) = after(w).and_then(|r| [" such that ", " with ", " so that ", ": ", ", "].iter().find_map(|s| r.split_once(s))) { return format!("for all {}, {}", x.trim(), negated(p.trim())) }
    }
    let part = |r: &str, verb: &str| r.split_once(&format!(" {verb} ")).map(|(a, b)| (a.trim().to_string(), b.trim().to_string()));
    for v in ["are", "can", "have"] {
        let no = |a: &str, b: &str| if v == "have" { format!("some {a} do not have {b}") } else { format!("some {a} {v} not {b}") };
        if let Some((a, b)) = after("all ").and_then(|r| part(r, v)).filter(|(_, b)| !b.starts_with("not ")) { return no(&a, &b) }
        if let Some((a, b)) = after("some ").and_then(|r| part(r, v)) { return match b.strip_prefix("not ") { Some(b) => format!("all {a} {v} {b}"), None => format!("no {a} {v} {b}") } }
        if let Some((a, b)) = after("no ").and_then(|r| part(r, v)) { return format!("some {a} {v} {b}") }
    }
    for v in ["is", "can", "has"] {
        if let Some((a, b)) = after("every ").and_then(|r| part(r, v)).filter(|(_, b)| !b.starts_with("not ")) { return if v == "has" { format!("some {a} does not have {b}") } else { format!("some {a} {v} not {b}") } }
    }
    // "Some students like maths": where the subject is one word in the plural, the verb is the next one
    let doing = |r: &str| { let (a, b) = r.split_once(' ')?; (a.len() > 3 && a.ends_with('s') && !a.ends_with("ss") && !b.starts_with(|c: char| !c.is_alphabetic()) && !matches!(b.split(' ').next()?, "of" | "in" | "with" | "who" | "that" | "from" | "and" | "or" | "do" | "will" | "must" | "on" | "at" | "were" | "never" | "always" | "often" | "had" | "did") && !b.split(' ').any(|w| matches!(w, "and" | "or" | "who" | "that")) && !b.split(' ').next()?.ends_with("ed")).then(|| (a.to_string(), b.to_string())) };
    if let Some((a, b)) = after("all ").and_then(&doing) { return format!("some {a} do not {b}") }
    if let Some((a, b)) = after("some ").and_then(&doing) { return format!("no {a} {b}") }
    if let Some((a, b)) = after("no ").and_then(&doing) { return format!("some {a} {b}") }
    opposite(t)
}

// ---------- sets ----------
/// `{1, 2, 3}`, `{1, ..., 10}`, `{a, b}`, `1 to 10`, `∅`
pub fn set(t: &str) -> Option<Expr> {
    let t = t.trim();
    if matches!(t, "∅" | "{}" | "{ }") || t.eq_ignore_ascii_case("the empty set") { return Some(none()) }
    let whole = |t: &str| t.trim().parse::<i64>().ok();
    let row = |a: i64, b: i64| (a <= b && b - a < 20_000).then(|| Expr::list((a..=b).map(Expr::from).collect()));
    let Some(inner) = t.strip_prefix('{').and_then(|t| t.strip_suffix('}')) else {
        let (a, b) = [" to ", "..", "–"].iter().find_map(|w| t.split_once(w))?;
        return row(whole(a.trim_start_matches("from "))?, whole(b.trim_start_matches('.'))?);
    };
    let parts: Vec<&str> = split(inner, &[",", ";"]).into_iter().map(str::trim).collect();
    if let Some(k) = parts.iter().position(|p| matches!(*p, "..." | "…" | "..")) {
        let v: Vec<i64> = parts.iter().filter(|p| !matches!(**p, "..." | "…" | "..")).map(|p| whole(p)).collect::<Option<_>>()?;
        // 2, 4, ..., 10: the steps before the dots go on
        if k == 0 || k + 2 != parts.len() { return None }
        let step = if k > 1 { v[1] - v[0] } else { 1 };
        if step <= 0 || !v[..k].windows(2).all(|w| w[1] - w[0] == step) || (v[k] - v[0]) % step != 0 || v[k] < v[k - 1] || v[k] - v[0] > 20_000 { return None }
        return Some(Expr::list((v[0]..=v[k]).step_by(step as usize).map(Expr::from).collect()));
    }
    parts.iter().map(|p| if p.starts_with('{') { set(p) } else { member(p) }).collect::<Option<Vec<_>>>().map(Expr::list)
}
fn member(t: &str) -> Option<Expr> {
    let t = t.trim_matches(['"', '\'']);
    if t.is_empty() || t.len() > 40 || t.contains(['{', '}', '=', '|', '∈', ':']) { return None }
    match quod_expr::parse(t) {
        Ok(e) if e.as_rat().is_some() => Some(e),
        // Words and letters as texts, pairs and formulas not
        _ => (t.chars().all(|c| c.is_alphanumeric() || " -_".contains(c)) && t.starts_with(|c: char| c.is_alphabetic())).then(|| text(t)),
    }
}
const ASKING: &[&str] = &["what is ", "what's ", "find ", "calculate ", "compute ", "determine ", "work out ", "give ", "list ", "show ", "draw ", "the ", "a ", "elements of ", "set ", "of ", "for ", "if ", "let ", "with ", "where ", "given "];
fn bare(t: &str) -> &str {
    let mut t = t.trim().trim_matches(['.', '?', ':', ',', ';', ' ']).trim();
    // "a set", but A is a name
    while let Some(w) = ASKING.iter().find(|w| t.starts_with(**w) || w.len() > 2 && t.len() >= w.len() && t.is_char_boundary(w.len()) && t[..w.len()].eq_ignore_ascii_case(w)) { t = t[w.len()..].trim() }
    t
}
fn capital(n: &str) -> bool {
    let mut c = n.chars();
    c.next().is_some_and(|c| c.is_ascii_uppercase()) && c.as_str().chars().all(|c| c.is_ascii_digit())
}
/// `{5, 2} - {1, 1}` and `{{5, 2}, {3, 4}} - {{1, 1}, {1, 1}}`: two lists of one length take away entry by entry, as in every
/// calculation with vectors and matrices. Sets of different sizes, or the word "set", make it a difference of sets.
fn entry_by_entry(t: &str) -> bool {
    let low = t.to_lowercase();
    if ["set", "venn", "∪", "∩", "union", "intersect", "element"].iter().any(|w| low.contains(w)) { return false }
    t.match_indices(['-', '−']).any(|(k, sign)| {
        let (a, b) = (t[..k].trim_end(), t[k + sign.len()..].trim_start());
        if !a.ends_with('}') || !b.starts_with('{') { return false }
        let count = |it: &mut dyn Iterator<Item = char>| -> Option<usize> {
            let (mut deep, mut n) = (0i32, 1);
            for c in it {
                match c { '{' => deep += 1, '}' => deep -= 1, ',' if deep.abs() == 1 => n += 1, _ => {} }
                if deep == 0 { return Some(n) }
            }
            None
        };
        count(&mut a.chars().rev()).is_some_and(|n| n > 1 && count(&mut b.chars()) == Some(n))
    })
}
/// `A = {1, 2}, B = {2, 3}: A ∪ B`, `({1,2} ∪ {3}) ∩ {2,3}`, with "Venn diagram" for the picture.
pub fn sets(t: &str) -> Option<Expr> {
    if t.len() > 3000 || !t.contains('{') && !t.contains('∅') { return None }
    if entry_by_entry(t) { return None }
    let mut t = apart(&t.replace('\n', ", "));
    // "is {1, 2} equal to {2, 1}"
    let low = t.to_ascii_lowercase();
    if let Some((a, b)) = low.strip_prefix("is ").and_then(|r| r.trim_end_matches('?').split_once(" equal to ").or_else(|| r.trim_end_matches('?').split_once(" the same set as "))).or_else(|| low.strip_prefix("are ").and_then(|r| ["equal", "the same", "the same set"].iter().find_map(|e| r.trim_end_matches('?').trim_end().strip_suffix(e)?.split_once("} and {")))) {
        if a.contains('{') && (b.contains('}')) { t = if low.starts_with("is ") { format!("{a}, {b}") } else { format!("{a}}}, {{{b}") }; let (a, b) = split_two(&t)?; return Some(call("CompareSets", vec![sets::given(&[("A".into(), a), ("B".into(), b)])])) }
    }
    if let Some(k) = ["universal set {", "universe {"].iter().find_map(|w| low.find(w).map(|k| k + w.len() - 1)) { t.insert_str(k, "U = ") }
    let mut picture = false;
    for w in ["venn diagram showing", "venn diagram of", "venn diagram for", "venn diagram", "as a venn diagram"] { if let Some(k) = t.to_ascii_lowercase().find(w) { t.replace_range(k..k + w.len(), " "); picture = true } }
    let (mut named, mut rest, mut whole): (Vec<(String, Expr)>, Vec<String>, Option<Expr>) = (vec![], vec![], None);
    for p in split(&t, &[", and ", " and ", ",", ";", ": ", ". ", "?", " find ", " what is ", " where ", " with ", " if ", " for "]) {
        let p = p.trim().trim_start_matches("and ");
        let b = bare(p);
        let def = b.split_once('=').or_else(|| b.split_once(" is ")).or_else(|| b.split_once(" be ")).filter(|(_, s)| s.trim().starts_with(['{', '∅']));
        match def {
            Some((n, s)) => {
                // "the universal set U = {1, 2, 3}"
                let n = n.trim().split(' ').next_back()?;
                let v = set(s)?;
                if matches!(n, "U" | "Ω" | "S" | "ξ" | "Ξ") && whole.is_none() && (n != "S" || p.to_lowercase().contains("univers")) || n == "set" && p.to_lowercase().contains("univers") { whole = Some(v) } else if capital(n) && !named.iter().any(|x| x.0 == n) { named.push((n.into(), v)) } else { return None }
            }
            None if !b.is_empty() => rest.push(b.into()),
            None => {}
        }
    }
    // Of the written sets that have no name the first is A
    let asked = rest.join(" ");
    let asked = bare(&asked).to_string();
    let formula = if asked.is_empty() { None } else { Some(formula(&asked, &mut named)?) };
    if named.is_empty() || named.len() > 6 || !picture && formula.as_deref().is_some_and(capital) { return None }
    let given = || sets::given(&named);
    let universe = whole.clone().unwrap_or_else(none);
    let own = |k: usize| named[k].0.clone();
    Some(match (formula, picture) {
        (Some(f), false) => call("CombineSets", vec![text(f), given(), universe]),
        (Some(f), true) => call("VennDiagram", vec![text(f), given(), universe]),
        (None, true) if named.len() < 4 => call("VennDiagram", vec![text((0..named.len()).map(own).collect::<Vec<_>>().join(" ∩ ")), given(), universe]),
        (None, false) if named.len() == 2 => call("CompareSets", vec![given()]),
        (None, false) if named.len() == 1 && whole.is_some() => call("CombineSets", vec![text(format!("{}'", own(0))), given(), universe]),
        _ => return None,
    })
}
fn split_two(t: &str) -> Option<(Expr, Expr)> {
    match split(t, &[","])[..] { [a, b] => Some((set(a)?, set(b)?)), _ => None }
}
/// `A = {1, 2} B = {2, 3} A ∩ B`: a name behind a set begins something new, but `{1, 2} U {3}` is a union.
fn apart(t: &str) -> String {
    let mut out = String::new();
    for (k, c) in t.char_indices() {
        out.push(c);
        let mut r = t[k + c.len_utf8()..].trim_start().chars();
        if c == '}' && r.next().is_some_and(|n| n.is_ascii_uppercase() && (n != 'U' || r.as_str().trim_start().starts_with('='))) && match r.next() { Some('u' | 'U' | 'n') => r.next().is_some_and(|c| c.is_ascii_uppercase()), c => !c.is_some_and(char::is_alphabetic) } { out.push(',') }
    }
    out
}
/// The formula that is asked for, or one word such as "union" for the sets that there are.
fn formula(t: &str, named: &mut Vec<(String, Expr)>) -> Option<String> {
    let low = t.to_lowercase();
    let names: Vec<String> = named.iter().map(|n| n.0.clone()).collect();
    let word = match low.trim_end_matches(" them").trim_end_matches(" both").trim() { "union" | "the union" | "their union" => " ∪ ", "intersection" | "their intersection" | "common elements" => " ∩ ", "difference" => " \\ ", "symmetric difference" | "their symmetric difference" => " Δ ", _ => "" };
    if !word.is_empty() { return (names.len() > 1).then(|| names.join(word)) }
    if low == "complement" { return (names.len() == 1).then(|| format!("{}'", names[0])) }
    let mut free = ["A", "B", "C", "D", "F", "G"].iter().filter(|n| !names.contains(&n.to_string()));
    let r = stmt::sets(t, &mut |s| {
        let v = set(s)?;
        if let Some(old) = named.iter().find(|n| n.1 == v) { return Some(old.0.clone()) }
        let n = free.next()?.to_string();
        named.push((n.clone(), v));
        Some(n)
    })?;
    (!r.names.is_empty() && r.names.iter().all(|n| named.iter().any(|x| x.0 == *n))).then(|| r.is.text(&r.names, true))
}
fn as_said(named: &Expr) -> String {
    named.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} = {}", r[0].as_str().unwrap_or(""), r[1])).collect::<Vec<_>>().join(", ")
}
pub fn said_sets(e: &Expr) -> String {
    let a = e.args();
    let Some(f) = a[0].as_str() else { return format!("compare the sets {}", as_said(&a[0])) };
    let all = a.get(2).filter(|u| !u.is_empty()).map_or(String::new(), |u| format!(" in {u}"));
    format!("{f} where {}{all}", as_said(&a[1]))
}
pub fn said_counts(e: &Expr) -> String {
    let a = e.args();
    let (given, names) = (&a[0], a.last().filter(|n| sets::are_labels(n)));
    let name = |f: &str| names.and_then(|n| n.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(f))).and_then(|r| r[1].as_str()).map_or(String::new(), |n| format!(" ({n})"));
    let v: Vec<String> = given.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| { let f = r[0].as_str().unwrap_or(""); format!("{} in {}{}", r[1], if f == "U" { "all" } else { f }, name(f)) }).collect();
    match e.args_of("CountSets").and_then(|a| a[1].as_str()) { Some(f) => format!("how many are in {f}, with {}", v.join(", ")), None => format!("how many are in each part, with {}", v.join(", ")) }
}
pub fn said_quantified(e: &Expr) -> String {
    let [q, c] = e.args() else { return e.to_string() };
    let one = |b: &Expr| match b.args() { [k, x, s] => { let s = if s.len() > 12 { format!("{{{}, ..., {}}}", s.at(0).map_or(String::new(), |x| x.to_string()), s.at(s.len() - 1).map_or(String::new(), |x| x.to_string())) } else { s.to_string() }; format!("{} {} in {s}", if k.as_str() == Some("all") { "for all" } else if x.as_str().is_some_and(|x| "aefhilmnorsx".contains(x)) { "there is an" } else { "there is a" }, x.as_str().unwrap_or("")) } _ => b.to_string() };
    format!("{}: {}", q.args().iter().map(one).collect::<Vec<_>>().join(", "), c.to_string().replace(" == ", " = "))
}
pub fn said_conditional(e: &Expr) -> String {
    match e.args() { [a, b] if e.is_list() => format!("if {}, then {}", a.as_str().unwrap_or(""), b.as_str().unwrap_or("")), _ => said(e) }
}
pub fn is_sets(e: &Expr) -> bool {
    ["CombineSets", "VennDiagram", "CompareSets"].iter().any(|h| e.args_of(h).is_some())
}
/// "A union B" for a picture without any elements, and "two sets"
pub fn shaded(t: &str) -> Option<Expr> {
    match t.trim().to_lowercase().as_str() {
        "two sets" | "2 sets" => return Some(text("A ∩ B")),
        "three sets" | "3 sets" => return Some(text("A ∩ B ∩ C")),
        _ => {}
    }
    sets::read_formula(t)
}

// ---------- how many ----------
/// `n(A) = 20, n(B) = 15, n(A ∩ B) = 5, n(A ∪ B)`, `|A| = 5, ...`, and the stories of schools: "30 students, 18 play football,
/// 15 play tennis and 10 play both: how many play neither?"
pub fn counts(t: &str) -> Option<Expr> {
    if t.len() > 1500 { return None }
    // "venn diagram: 20 students, 12 french, 10 spanish, 5 both" asks for the picture
    if let Some(r) = lead(t.trim(), &["draw a ", "make a ", "a "]).or(Some(t.trim())).and_then(|t| lead(t, &["venn diagram for ", "venn diagram: ", "venn diagram of ", "venn diagram with ", "venn diagram ", "venn: ", "venn "])) {
        let e = story(&format!("{}, how many people are in the group", r.trim_end_matches(['.', '?'])))?;
        let a = e.args();
        return Some(call("VennCounts", vec![a[0].clone(), a[2].clone()]));
    }
    symbols(t).or_else(|| story(t))
}
fn symbols(t: &str) -> Option<Expr> {
    if !t.contains('=') { return None }
    let inside = |p: &str| -> Option<(String, String)> {
        let p = p.trim();
        let at = ["n(", "N(", "#(", "|"].iter().find_map(|o| p.find(o).map(|k| (k, o.len(), *o)))?;
        // Only words of asking before it
        if !bare(&format!("{} ", &p[..at.0])).is_empty() { return None }
        let mut rest = &p[at.0 + at.1..];
        let mut depth = 1;
        let end = if at.2 == "|" { rest.find('|')? } else { rest.char_indices().find(|(_, c)| { depth += (*c == '(') as i32 - (*c == ')') as i32; depth == 0 })?.0 };
        let f = rest[..end].trim().to_string();
        rest = &rest[end..];
        let r = stmt::sets(&f, &mut |_| None)?;
        let f = if f == "U" { f } else { r.names.iter().all(|n| capital(n)).then(|| r.is.text(&r.names, true))? };
        Some((f, rest.trim_start_matches([')', '|']).trim().into()))
    };
    let (mut given, mut ask) = (vec![], None);
    for p in split(t, &[", and ", " and ", ",", ";", ". ", ": ", "?", " find ", " what is "]).into_iter().filter(|p| !bare(p).is_empty()) {
        let (f, rest) = inside(p)?;
        match rest.strip_prefix('=').map(|n| n.trim()) {
            Some(n) if n != "?" && !n.is_empty() => given.push(rule(&f, Expr::from(n.trim_end_matches('.').parse::<i64>().ok()?))),
            _ if ask.is_none() && rest.trim_matches(['=', '?', ' ', '.']).is_empty() => ask = Some(f),
            _ => return None,
        }
    }
    if given.is_empty() { return None }
    Some(match ask { Some(f) => call("CountSets", vec![Expr::list(given), text(f), none()]), None if given.len() > 1 => call("SetParts", vec![Expr::list(given), none()]), None => return None })
}
/// What people do is told apart by its last word that says something: "play football", "like tea".
fn story(t: &str) -> Option<Expr> {
    let low = t.to_lowercase().replace('\n', " ").replace("how many ", "? how many ");
    if low.contains(['$', '€', '%', '£', '=', '/']) || !low.contains("both") && !low.contains("neither") && !low.contains("all three") { return None }
    let (told, asked) = low.split_once("? how many ").map(|(a, b)| (a.to_string(), b.to_string()))?;
    // A new clause begins at every number
    let mut clauses: Vec<String> = vec![];
    for w in told.replace(['.', ',', ';', ':', '?'], " ").split_whitespace() {
        let w = match w { "none" | "nobody" => "0", "one" if clauses.is_empty() => "one", "two" | "three" if clauses.is_empty() => w, w => w };
        if w.bytes().all(|b| b.is_ascii_digit()) { clauses.push(w.into()) } else if let Some(c) = clauses.last_mut() { c.push(' '); c.push_str(w) }
    }
    const EMPTY: &[&str] = &["and", "the", "of", "a", "an", "in", "class", "group", "are", "is", "them", "while", "but", "who", "also", "that", "said", "they", "to", "at", "on", "for", "school", "were", "asked", "there", "if", "as", "well", "have", "has", "had", "take", "takes", "play", "plays", "like", "likes", "study", "speak", "own", "do", "survey", "surveyed", "only", "just", "exactly", "people", "students", "children", "pupils", "with", "it", "was", "found", "out", "some", "these", "those", "know", "learn", "read", "watch", "drink", "eat", "enjoy", "prefer", "belong", "club", "team"];
    const PEOPLE: &[&str] = &["students", "people", "children", "pupils", "persons", "members", "adults", "customers", "employees", "kids", "guests", "players", "tourists", "workers", "families", "households", "teenagers", "boys", "girls", "friends", "patients", "passengers", "voters", "women", "men"];
    if !low.split(|c: char| !c.is_alphabetic()).any(|w| PEOPLE.contains(&w) || matches!(w, "class" | "group" | "survey" | "surveyed" | "school")) { return None }
    let word = |c: &str| c.split(' ').skip(1).filter(|w| !EMPTY.contains(w) && !PEOPLE.contains(w)).map(String::from).collect::<Vec<_>>();
    let (mut given, mut labels): (Vec<(String, i64)>, Vec<String>) = (vec![], vec![]);
    let letter = |labels: &mut Vec<String>, w: &str| -> Option<String> {
        let k = labels.iter().position(|l| l == w).or_else(|| { labels.push(w.into()); (labels.len() <= 3).then(|| labels.len() - 1) })?;
        Some(["A", "B", "C"][k].into())
    };
    let mut both = None;
    for (k, c) in clauses.iter().enumerate() {
        let n: i64 = c.split(' ').next()?.parse().ok()?;
        let has = |w: &str| c.split(' ').any(|x| x == w);
        let own = word(c);
        if has("neither") || has("none") { given.push(("neither".into(), n)); continue }
        if has("both") && !own.iter().any(|w| labels.len() > 1 && !labels.contains(w)) || has("both") && own.len() < 2 { both = Some(n); continue }
        if has("three") && has("all") { given.push(("A ∩ B ∩ C".into(), n)); continue }
        let first = c.split(' ').nth(1).unwrap_or("");
        if k == 0 && (own.is_empty() || PEOPLE.contains(&first)) && !given.iter().any(|g| g.0 == "U") && clauses.len() > 2 && own.iter().all(|w| matches!(w.as_str(), "year" | "math" | "maths" | "altogether" | "total")) { given.push(("U".into(), n)); continue }
        if own.is_empty() || c.split(' ').any(|w| matches!(w, "not" | "or" | "more" | "less" | "fewer" | "times" | "each" | "every" | "don't" | "than")) { return None }
        // "10 play football and tennis"; "18 play table tennis" is one
        let joined = c.split(" and ").collect::<Vec<_>>();
        let several = joined.len() > 1 && joined[1..].iter().all(|p| !word(&format!("x {p}")).is_empty());
        let mut f = if several {
            joined.iter().enumerate().map(|(j, p)| letter(&mut labels, word(&if j == 0 { p.to_string() } else { format!("x {p}") }).last()?)).collect::<Option<Vec<_>>>()?.join(" ∩ ")
        } else {
            letter(&mut labels, own.last()?)?
        };
        if has("only") || has("just") { f = format!("only {f}") }
        given.push((f, n));
    }
    let n = labels.len();
    if !(2..=3).contains(&n) { return None }
    let names = &["A", "B", "C"][..n];
    if let Some(b) = both { if n != 2 { return None } given.push(("A ∩ B".into(), b)) }
    let none_of = format!("({})'", names.join(" ∪ "));
    let only = |f: &str| {
        let others: Vec<&str> = names.iter().copied().filter(|x| !f.contains(x)).collect();
        if others.is_empty() { f.to_string() } else if f.contains('∩') { format!("({f}) \\ {}", others[0]) } else if others.len() == 1 { format!("{f} \\ {}", others[0]) } else { format!("{f} \\ ({})", others.join(" ∪ ")) }
    };
    let given: Vec<Expr> = given.iter().map(|(f, n)| rule(&match f.as_str() { "neither" => none_of.clone(), f => f.strip_prefix("only ").map_or(f.to_string(), &only) }, Expr::from(*n))).collect();
    // The question
    let asked = asked.replace(['?', '.', ','], " ");
    let w: Vec<&str> = asked.split_whitespace().collect();
    let has = |x: &str| w.contains(&x);
    let mine: Vec<&str> = labels.iter().enumerate().filter(|(_, l)| has(l)).map(|(k, _)| names[k]).collect();
    if has("not") || has("don't") || has("percent") || has("fraction") || has("probability") { return None }
    let ask = if has("neither") || has("none") || has("no") { none_of }
        else if has("only") || has("just") { match mine[..] { [a] => only(a), [a, b] if n == 3 => only(&format!("{a} ∩ {b}")), [] if has("one") => exactly(names), _ => return None } }
        else if has("exactly") && has("one") { exactly(names) }
        else if has("least") && has("one") || has("either") { names.join(" ∪ ") }
        else if has("both") || has("all") && has("three") { names.join(" ∩ ") }
        else if mine.len() == 1 { mine[0].into() } else if mine.len() == 2 { mine.join(if has("or") { " ∪ " } else { " ∩ " }) }
        else if has("total") || has("altogether") || w.iter().any(|x| PEOPLE.contains(x)) && (has("there") || has("class") || has("group")) { "U".into() }
        else { return None };
    let called = labels.iter().zip(names).map(|(l, n)| rule(n, text(l.as_str()))).collect();
    Some(call("CountSets", vec![Expr::list(given), text(ask), Expr::list(called)]))
}
fn exactly(names: &[&str]) -> String {
    match names { [a, b] => format!("{a} Δ {b}"), [a, b, c] => format!("({a} \\ ({b} ∪ {c})) ∪ ({b} \\ ({a} ∪ {c})) ∪ ({c} \\ ({a} ∪ {b}))"), _ => names.concat() }
}
pub fn is_count(e: &Expr) -> bool {
    ["CountSets", "SetParts", "VennCounts"].iter().any(|h| e.args_of(h).is_some())
}

// ---------- for all, there is ----------
/// `for all x in {1, 2, 3}, x > 0`, `there is an x in {1, 2, 3} with x^2 = 4`, `∀x ∈ {1,2} ∃y ∈ {1,2}: x = y`
pub fn quantified(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']);
    if t.len() > 500 { return None }
    let mut rest = lead(t, &["is it true that ", "true or false: ", "true or false ", "check whether ", "check that ", "does "]).unwrap_or(t).trim();
    let mut bound = vec![];
    loop {
        rest = lead(rest, &["and ", "that "]).unwrap_or(rest).trim();
        let all = lead(rest, &["for all ", "for every ", "for each ", "for any ", "∀", "forall "]).map(|r| ("all", r));
        let some = || lead(rest, &["there is an ", "there is a ", "there is ", "there exists an ", "there exists a ", "there exists ", "is there an ", "is there a ", "is there ", "exists ", "for some ", "∃"]).map(|r| ("some", r));
        let Some((kind, r)) = all.or_else(some) else { break };
        let r = lead(r.trim(), &["numbers ", "number ", "integers ", "integer ", "values ", "value ", "elements ", "element "]).unwrap_or(r).trim();
        let end = r.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(r.len());
        // "for all x, y in {1, 2}"
        let mut names = vec![&r[..end]];
        let mut r = r[end..].trim_start();
        while let Some(s) = r.strip_prefix(',').or_else(|| lead(r, &["and "])) {
            let s = s.trim_start();
            let end = s.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(s.len());
            names.push(&s[..end]);
            r = s[end..].trim_start();
        }
        if names.len() > 4 || names.iter().any(|n| n.len() != 1 || !n.starts_with(|c: char| c.is_ascii_lowercase())) { return None }
        let r = lead(r, &["in ", "∈", "from ", "of ", "in the set "])?.trim_start();
        // The set ends at its bracket, or "1 to 10" behind its second number
        let (s, after) = if r.starts_with('{') {
            let mut depth = 0;
            let end = r.char_indices().find(|(_, c)| { depth += (*c == '{') as i32 - (*c == '}') as i32; depth == 0 })?.0 + 1;
            r.split_at(end)
        } else {
            let k = r.find(" to ").map(|k| k + 4)?;
            let end = k + r[k..].find(|c: char| !c.is_ascii_digit() && c != '-').unwrap_or(r.len() - k);
            r.split_at(end)
        };
        let s = set(s)?;
        names.iter().for_each(|n| bound.push(Expr::list(vec![text(kind), text(*n), s.clone()])));
        rest = lead(after.trim_start_matches([',', ':', ' ', '.']), &["such that ", "so that ", "with ", "where ", "for which ", "it is true that ", "we have ", "is "]).unwrap_or(after.trim_start_matches([',', ':', ' ', '.'])).trim();
    }
    if bound.is_empty() {
        // "does x^2 >= x hold for every x in {0, 1}"
        let k = [" for all ", " for every ", " for each ", " for some ", " for any "].iter().find_map(|w| rest.find(w))?;
        let what = lead(&rest[..k], &["is ", "are "]).unwrap_or(&rest[..k]).trim();
        let what = [" hold", " holds", " true"].iter().find_map(|w| what.strip_suffix(w)).unwrap_or(what);
        return if what.contains(" in {") { None } else { quantified(&format!("{}, {what}", rest[k + 1..].trim_end_matches([',', ' ']))) };
    }
    Some(call("QuantifierCheck", vec![Expr::list(bound), claim(rest)?]))
}
fn lead<'a>(t: &'a str, by: &[&str]) -> Option<&'a str> {
    by.iter().find(|w| t.len() >= w.len() && t.is_char_boundary(w.len()) && t[..w.len()].eq_ignore_ascii_case(w)).map(|w| &t[w.len()..])
}
/// `x^2 = 4`, `x is even and x > 2`, `if x is even then x^2 is even`
fn claim(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches([',', ':']).trim();
    if t.is_empty() { return None }
    if let Some(r) = lead(t, &["if "]) {
        let (a, b) = r.split_once(", then ").or_else(|| r.split_once(" then ")).or_else(|| r.split_once(", "))?;
        return Some(call("Implies", vec![claim(a)?, claim(b)?]));
    }
    for (w, h) in [(" if and only if ", "Equivalent"), (" iff ", "Equivalent"), (" implies ", "Implies"), (" or ", "Or"), (" ∨ ", "Or"), (" and ", "And"), (" ∧ ", "And")] {
        if let Some((a, b)) = t.split_once(w) { return Some(call(h, vec![claim(a)?, claim(b)?])) }
    }
    const TESTS: &[(&str, &str)] = &[("even", "EvenQ"), ("odd", "OddQ"), ("prime", "PrimeQ"), ("a prime number", "PrimeQ"), ("a prime", "PrimeQ"), ("positive", "Positive"), ("negative", "Negative"), ("an integer", "IntegerQ")];
    if let Some((a, b)) = t.split_once(" is ") {
        let (no, b) = b.trim().strip_prefix("not ").map_or((false, b.trim()), |b| (true, b.trim()));
        let (_, h) = TESTS.iter().find(|x| x.0 == b)?;
        let e = call(h, vec![formula_of(a)?]);
        return Some(if no { call("Not", vec![e]) } else { e });
    }
    if let Some((a, b)) = t.split_once(" divides ") { return Some(call("Divisible", vec![formula_of(b)?, formula_of(a)?])) }
    formula_of(t).filter(|e| ["Less", "LessEqual", "Greater", "GreaterEqual", "Equal", "Unequal", "Inequality"].iter().any(|h| e.args_of(h).is_some()))
}
fn formula_of(t: &str) -> Option<Expr> {
    let t = t.replace('≤', "<=").replace('≥', ">=").replace('≠', "!=").replace('·', "*").replace('²', "^2").replace('³', "^3");
    if t.contains(['"', ';', '[', '{', '∈']) || t.split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 1 && !matches!(w, "sqrt" | "abs" | "mod")) { return None }
    // One = is a question here
    let mut out = String::new();
    let c: Vec<char> = t.chars().collect();
    for (k, x) in c.iter().enumerate() {
        out.push(*x);
        if *x == '=' && !matches!(k.checked_sub(1).map(|k| c[k]), Some('=' | '<' | '>' | '!')) && c.get(k + 1) != Some(&'=') { out.push('=') }
    }
    let e = quod_expr::parse(&spaced(&out)).ok()?;
    (!e.any(&mut |x| x.head_name() == Some("Set"))).then_some(e)
}
/// "xy" is x times y where only letters are bound.
fn spaced(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let mut out = String::new();
    for (k, x) in c.iter().enumerate() {
        out.push(*x);
        let word = |k: usize| -> bool { let from = c[..k].iter().rposition(|c| !c.is_alphabetic()).map_or(0, |p| p + 1); let to = k + c[k..].iter().position(|c| !c.is_alphabetic()).unwrap_or(c.len() - k); matches!(c[from..to].iter().collect::<String>().as_str(), "sqrt" | "abs" | "mod") };
        if x.is_alphabetic() && c.get(k + 1).is_some_and(|n| n.is_alphabetic()) && !word(k) { out.push(' ') }
    }
    out
}
pub fn is_quantified(e: &Expr) -> bool {
    e.args_of("QuantifierCheck").is_some()
}

// ---------- relations ----------
/// "transitive", "equivalence relation"
pub fn property(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']).to_lowercase();
    let t = ["a ", "an "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    if t == "reflexive, symmetric or transitive" { return Some(text("")) }
    let t = t.trim_end_matches(" relation");
    sets::PROPERTIES.iter().find(|p| p.0 == t || p.1.trim_end_matches(" relation").trim_start_matches("a ").trim_start_matches("an ") == t).map(|p| text(p.0))
}
pub fn said_property(e: &Expr) -> String {
    sets::PROPERTIES.iter().find(|p| e.as_str() == Some(p.0)).map_or("reflexive, symmetric or transitive", |p| p.1).into()
}
pub fn said_set(e: &Expr) -> String {
    sets::write(&crate::work::items(e))
}
pub fn said_pairs(e: &Expr) -> String {
    let one = |p: &Expr| format!("({})", crate::work::items(p).iter().map(|x| x.as_str().map_or(x.to_string(), String::from)).collect::<Vec<_>>().join(", "));
    format!("{{{}}}", crate::work::items(e).iter().map(one).collect::<Vec<_>>().join(", "))
}
/// `{(1,1), (1,2)}`
pub fn pairs(t: &str) -> Option<Expr> {
    let inner = t.trim().strip_prefix('{')?.strip_suffix('}')?;
    split(inner, &[",", ";"]).iter().map(|p| {
        let p = p.trim();
        let p = p.strip_prefix('(').and_then(|p| p.strip_suffix(')'))?;
        let v: Vec<Expr> = split(p, &[","]).iter().map(|x| member(x.trim())).collect::<Option<_>>()?;
        (v.len() == 2).then(|| Expr::list(v))
    }).collect::<Option<Vec<_>>>().filter(|v| !v.is_empty()).map(Expr::list)
}
pub fn are_pairs(e: &Expr) -> bool {
    let v = crate::work::items(e);
    e.is_list() && !v.is_empty() && v.iter().all(|p| p.is_list() && p.len() == 2)
}
pub fn is_set(e: &Expr) -> bool {
    e.is_list()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn said(e: Option<Expr>) -> String { e.map_or("-".into(), |e| e.to_string()) }
    #[test]
    fn whole_questions() {
        for (q, a) in [
            ("A = {1,2,3}, B = {2,3,4}, A ∪ B", "CombineSets[\"A ∪ B\", {\"A\" -> {1, 2, 3}, \"B\" -> {2, 3, 4}}, {}]"),
            ("if A = {1,2} and B = {2,3}, what is A intersection B?", "CombineSets[\"A ∩ B\", {\"A\" -> {1, 2}, \"B\" -> {2, 3}}, {}]"),
            ("U = {1,...,5}, A = {1,2}: complement of A", "CombineSets[\"A'\", {\"A\" -> {1, 2}}, {1, 2, 3, 4, 5}]"),
            ("({1,2} ∪ {3}) ∩ {2,3}", "CombineSets[\"(A ∪ B) ∩ C\", {\"A\" -> {1, 2}, \"B\" -> {3}, \"C\" -> {2, 3}}, {}]"),
            ("A = {1,2}, B = {2}", "CompareSets[{\"A\" -> {1, 2}, \"B\" -> {2}}]"),
            ("venn diagram of A = {1,2} and B = {2,3}", "VennDiagram[\"A ∩ B\", {\"A\" -> {1, 2}, \"B\" -> {2, 3}}, {}]"),
            ("A={1,2} B={2,3} find A-B", "CombineSets[\"A \\\\ B\", {\"A\" -> {1, 2}, \"B\" -> {2, 3}}, {}]"),
            ("is {1,2} equal to {2,1}?", "CompareSets[{\"A\" -> {1, 2}, \"B\" -> {2, 1}}]"), ("are {1,2} and {2,1} equal", "CompareSets[{\"A\" -> {1, 2}, \"B\" -> {2, 1}}]"),
            ("universal set {1,2,3}, A = {2}, find A complement", "CombineSets[\"A'\", {\"A\" -> {2}}, {1, 2, 3}]"), ("A={1,2} B={2,3} AuB", "CombineSets[\"A ∪ B\", {\"A\" -> {1, 2}, \"B\" -> {2, 3}}, {}]"),
            ("{1,2} U {2,3}", "CombineSets[\"A ∪ B\", {\"A\" -> {1, 2}, \"B\" -> {2, 3}}, {}]"),
            ("A = {1,2}, x > 3", "-"), ("{1, 2}", "-"), ("solve {x + y = 1, x - y = 2}", "-"),
        ] { assert_eq!(said(sets(q)), a, "{q}") }
        for (q, a) in [
            ("n(A) = 20, n(B) = 15, n(A ∩ B) = 5, find n(A ∪ B)", "CountSets[{\"A\" -> 20, \"B\" -> 15, \"A ∩ B\" -> 5}, \"A ∪ B\", {}]"),
            ("|A| = 3, |B| = 4, |A ∩ B| = 1, |A ∪ B| = ?", "CountSets[{\"A\" -> 3, \"B\" -> 4, \"A ∩ B\" -> 1}, \"A ∪ B\", {}]"),
            ("In a class of 30 students, 18 play football, 15 play tennis and 10 play both. How many play neither?", "CountSets[{\"U\" -> 30, \"A\" -> 18, \"B\" -> 15, \"A ∩ B\" -> 10}, \"(A ∪ B)'\", {\"A\" -> \"football\", \"B\" -> \"tennis\"}]"),
            ("40 people, 25 like tea, 20 like coffee, 5 like neither. How many like both?", "CountSets[{\"U\" -> 40, \"A\" -> 25, \"B\" -> 20, \"(A ∪ B)'\" -> 5}, \"A ∩ B\", {\"A\" -> \"tea\", \"B\" -> \"coffee\"}]"),
            ("venn 20 students 12 french 10 spanish 5 both", "VennCounts[{\"U\" -> 20, \"A\" -> 12, \"B\" -> 10, \"A ∩ B\" -> 5}, {\"A\" -> \"french\", \"B\" -> \"spanish\"}]"),
            ("30 apples cost 5 dollars, how many do both buy", "-"), ("|x| = 3", "-"),
        ] { assert_eq!(said(counts(q)), a, "{q}") }
        for (q, a) in [
            ("for all x in {1,2,3}, x > 0", "QuantifierCheck[{{\"all\", \"x\", {1, 2, 3}}}, x > 0]"),
            ("∀x∈{1,2} ∃y∈{1,2}: x = y", "QuantifierCheck[{{\"all\", \"x\", {1, 2}}, {\"some\", \"y\", {1, 2}}}, x == y]"),
            ("is there an x in {1,2,3} with x^2 = 4?", "QuantifierCheck[{{\"some\", \"x\", {1, 2, 3}}}, x^2 == 4]"),
            ("for every n from 1 to 4, if n is prime then n is odd", "QuantifierCheck[{{\"all\", \"n\", {1, 2, 3, 4}}}, Implies[PrimeQ[n], OddQ[n]]]"),
            ("does x^2 >= x hold for every x in {0,1}?", "QuantifierCheck[{{\"all\", \"x\", {0, 1}}}, x^2 >= x]"),
            ("for all x, x > 0", "-"), ("x^2 > 0 for all x", "-"), ("for all people in town", "-"),
        ] { assert_eq!(said(quantified(q)), a, "{q}") }
        assert_eq!(said(argument("p -> q, p therefore q")), "ArgumentCheck[{Implies[p, q], p}, q]");
        assert_eq!(said(argument("p implies q, q implies r, so p implies r")), "ArgumentCheck[{Implies[p, q], Implies[q, r]}, Implies[p, r]]");
        assert_eq!(said(argument("is the argument valid: p -> q, not p, therefore not q")), "ArgumentCheck[{Implies[p, q], !p}, !q]");
        assert_eq!(said(argument("is the following valid: p or q, not p, so q")), "ArgumentCheck[{p || q, !p}, q]");
        assert_eq!(said(argument("I think therefore I am")), "-");
    }
    #[test]
    fn statements_leave_other_questions_alone() {
        for q in ["x + y", "x^y", "y' + y", "a | b", "x -> 0", "tea or coffee", "a", "E and I", "2 + 3", "n!", "x y + z", "a -> b", "x & y", "1 and 1", "x + x"] { assert_eq!(said(statement(q)), "-", "{q}") }
        for q in ["p and q", "p -> q", "a'b + ab'", "x implies y", "not p or q", "p & q", "¬(p ∨ q)"] { assert!(statement(q).is_some(), "{q}") }
        assert_eq!(said(switches("a + ab")), "a || a && b");
    }
    #[test]
    fn the_opposite_of_a_clause() {
        let two = |t: &str| pair(t).map_or("-".into(), |e| e.to_string());
        assert_eq!(two("p -> q and not q -> not p"), "{Implies[p, q], Implies[!q, !p]}");
        assert_eq!(two("not (p and q) and not p and not q"), "{!(p && q), !p && !q}");
        assert_eq!(two("tea and coffee"), "-");
        assert_eq!(two("x + x and x"), "-");
        assert_eq!(said(claimed("x + y")), "-");
        assert_eq!(said(claimed("a'b")), "!a && b");
        assert_eq!(said(statement("are a + b and b + a the same")), "-");
        for (a, b) in [("it rains", "it does not rain"), ("the ground is wet", "the ground is not wet"), ("x > 3", "x ≤ 3"), ("I study", "I do not study"), ("the ground is not wet", "the ground is wet"), ("dogs bark", "it is not true that dogs bark"), ("all cats are grey", "it is not true that all cats are grey"), ("n^2 is even", "n^2 is not even"), ("he goes home", "he does not go home")] { assert_eq!(opposite(a), b) }
        for (a, b) in [("all cats are grey", "some cats are not grey"), ("some cats are grey", "no cats are grey"), ("no cats are grey", "some cats are grey"), ("for all x, x > 0", "there is an x with x ≤ 0"), ("there is a number n such that n is even", "for all number n, n is not even"), ("every student has a book", "some student does not have a book"), ("the door is open", "the door is not open")] { assert_eq!(negated(a), b) }
        assert_eq!(said(conditional("if it rains, then the ground is wet")), "{\"it rains\", \"the ground is wet\"}");
    }
}
