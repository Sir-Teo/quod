//! "For every" and "there is" in one sentence. Which comes first makes the difference, so nothing here is guessed: a letter that
//! nobody spoke of, a letter that is bound twice and an order that the words leave open make the sentence unread or a question.
use super::*;
use crate::quant::{Form, Nested};

const ALL: &[&str] = &["for all ", "for every ", "for each ", "for any ", "given any "];
const THERE: &[&str] = &["there is always ", "there is ", "there are ", "there exists ", "there exist ", "we can find ", "one can find ", "you can find ", "we find "];
const WITH: &[&str] = &[" such that ", " so that ", " for which ", " with ", " where "];

/// Letters whose kind nobody said, in the order of the sentence
struct Scope { bound: Vec<Arc<str>>, unsaid: Vec<Arc<str>> }

pub fn read(text: &str) -> Option<Result<Nested, String>> {
    let (text, back) = greek(&phrases(&ordered(text)));
    let mut r = Reader { letters: vec![], given: vec![], asked: true, fresh: vec![], any: vec![], every: false, same: None, there: false, stronger: None, unless: false };
    let mut forms = vec![];
    let mut scope = Scope { bound: vec![], unsaid: vec![] };
    // `there is y with x + y = 0 for every x`: for each x its own y, or one for all
    let low = text.to_ascii_lowercase();
    let after = THERE.iter().filter_map(|w| low.find(w)).min();
    let behind = after.and_then(|a| [" for every ", " for all ", " for each ", " for any "].iter().filter_map(|w| low.rfind(w).filter(|k| *k > a).map(|k| (k, *w))).max());
    let one_way = |r: &mut Reader, s: &mut Scope, t: &str| match form(r, t, s, true) { Ok(f) => Some(Ok(f)), Err(Stop::Word(w)) => Some(Err(w)), Err(_) => None };
    if let Some((k, w)) = behind.filter(|(k, w)| !low[*k + w.len()..].contains([',', ':']) && THERE.iter().all(|w| !low[*k..].contains(w)) && !low[..*k].ends_with(',') && !low[..*k].ends_with("such that")) {
        let (what, whose) = (text[..k].trim(), text[k + w.len()..].trim());
        let cut = WITH.iter().filter_map(|w| what.to_ascii_lowercase().find(w).filter(|k| Some(*k) > after).map(|k| (k, *w))).min()?;
        let one = format!("{}{}for every {whose}: {}", &what[..cut.0], " such that ", &what[cut.0 + cut.1.len()..]);
        let each = format!("for every {whose}: {what}");
        for t in [&one, &each] { match one_way(&mut r, &mut scope, t)? { Ok(f) => forms.push(f), Err(w) => return Some(Err(w)) } (r.letters, r.given, scope.bound) = (vec![], vec![], vec![]); }
    } else {
        match one_way(&mut r, &mut scope, &text)? { Ok(f) => forms.push(f), Err(w) => return Some(Err(w)) }
    }
    scope.unsaid.sort();
    scope.unsaid.dedup();
    let two = forms.len() > 1;
    let mut out = vec![];
    for f in &forms { for v in sorts(f, &scope.unsaid) { if !out.contains(&v) { out.push(v); } } }
    let mut out: Vec<Form> = out.iter().map(|f| f.renamed(&back)).collect();
    if two { out.truncate(4); }
    out.iter().all(Form::nested).then_some(Ok(Nested { forms: out }))
}
/// Kinds for the letters without one: the first choice, and the other one if the answer may depend on it
fn sorts(f: &Form, unsaid: &[Arc<str>]) -> Vec<Form> {
    let (mut kinds, mut whole) = (vec![], vec![]);
    f.letters(&mut kinds);
    f.each(&mut |c| match c {
        Claim::Rest { of: e, .. } | Claim::Prime(e) => whole.extend(symbols(e)),
        Claim::Divides(a, b) => { whole.extend(symbols(a)); whole.extend(symbols(b)) }
        _ => {}
    });
    let mut up = vec![];
    f.each(&mut |c| for e in c.formulas() { e.any(&mut |t| { match (t.head_name(), t.args()) { (Some(FACTORIAL), [n]) => up.extend(symbols(n)), (Some("Power"), [_, n]) => up.extend(symbols(n)), _ => {} } false }); });
    let said = |s: Sort| kinds.iter().any(|l| l.sort == s && !unsaid.contains(&l.name));
    let (wholes, naturals) = (said(Sort::Whole) || whole.iter().any(|x| kinds.iter().any(|l| l.name == *x && l.sort != Sort::Natural)), said(Sort::Natural));
    let choice = |x: &Arc<str>| -> [Sort; 2] {
        let counted = matches!(x.as_bytes(), [b'i'..=b'n', ..] | [b'N']);
        // From some N on: which side of 0 the numbers begin on makes no difference there
        if up.contains(x) || counted && !wholes && kinds.iter().any(|l| *l.name == *"N") { [Sort::Natural; 2] }
            else if whole.contains(x) || counted && wholes { [Sort::Whole; 2] }
            else if counted { [Sort::Natural, Sort::Whole] }
            else if (wholes || naturals) && !matches!(x.as_bytes(), [b'e' | b'r'..=b'z', ..]) { [Sort::Whole, Sort::Real] }
            else { [Sort::Real; 2] }
    };
    let mut v: Vec<Form> = (0..2).map(|k| f.with_sorts(&|x| unsaid.contains(x).then(|| choice(x)[k]))).collect();
    v.dedup();
    v
}
/// Sentences without letters get some
fn phrases(t: &str) -> String {
    let low = t.to_ascii_lowercase();
    let many = |n: &str| noun(n).is_ok() && n.contains(|c: char| c == ' ' || c.is_alphabetic());
    // `between any two different real numbers there is another one`
    for w in ["between any two ", "between every two ", "between two "] {
        let Some((n, more)) = low.strip_prefix(w).and_then(|r| r.split_once(" there is ")) else { continue };
        let n = ["different ", "distinct ", "unequal "].iter().find_map(|w| n.strip_prefix(w)).unwrap_or(n);
        let more = ["always another ", "always a ", "another ", "a third ", "a "].iter().find_map(|w| more.strip_prefix(w)).unwrap_or(more);
        let m = if more == "one" || more == "number" { n } else { more };
        if many(n) && many(m) { return format!("for all {n} a, b with a < b there is a {} c with a < c and c < b", m.trim_end_matches('s')) }
    }
    // `for every whole number there is a larger one`
    for w in ["for every ", "for any ", "for each ", "to every "] {
        let Some((n, more)) = low.strip_prefix(w).and_then(|r| r.split_once(" there is ")) else { continue };
        let more = ["always a ", "an ", "a "].iter().find_map(|w| more.strip_prefix(w)).unwrap_or(more);
        let Some((sign, m)) = [("larger ", ">"), ("greater ", ">"), ("bigger ", ">"), ("smaller ", "<"), ("lesser ", "<")].iter().find_map(|(w, s)| Some((*s, more.strip_prefix(w)?))) else { continue };
        let m = if m == "one" || m == "number" { n } else { m };
        if many(n) && many(m) { return format!("for every {n} a there is a {m} b with b {sign} a") }
    }
    // `every odd number n is 2k + 1 for some whole k`
    if let Some(r) = strip(t, "every ").filter(|_| low.contains(" for some ")) {
        if let Some(k) = r.match_indices(" is ").map(|m| m.0).find(|k| letters_of(&r[..*k]).is_some()) { let n = r[..k].rsplit(' ').next().unwrap_or(""); return format!("for every {}, {n}{}", &r[..k], &r[k..]) }
    }
    // `for every n divisible by 6`
    let mut t = t.to_string();
    for w in ["for every ", "for all ", "for each ", "for any "] {
        let Some(k) = low.strip_prefix(w).and_then(|r| r.split_once(" divisible by ")).map(|p| w.len() + p.0.len()) else { continue };
        let n = t[..k].rsplit(' ').next().unwrap_or("").to_string();
        if n.len() == 1 { t.replace_range(k..k + 1, &format!(" such that {n} is ")); }
    }
    t.replace("two different ", "different ").replace(" one has ", " ").replace(" we have ", " ")
}
/// ε and δ are longer than the names that a sentence takes, so they get short ones while it is read
fn greek(t: &str) -> (String, Vec<(Arc<str>, Arc<str>)>) {
    let mut t = t.replace('ε', "epsilon").replace('δ', "delta").replace('ϵ', "epsilon");
    if !t.contains("epsilon") { t = t.split_inclusive(|c: char| !c.is_alphanumeric()).map(|w| if w.strip_prefix("eps").is_some_and(|r| !r.starts_with(char::is_alphanumeric)) { w.replacen("eps", "epsilon", 1) } else { w.into() }).collect(); }
    let mut back = vec![];
    // `for every e > 0`: this e is a letter and not 2.718...
    let alone = |t: &str| t.char_indices().filter(|(k, c)| *c == 'e' && !t[..*k].ends_with(|c: char| c.is_alphanumeric()) && !t[k + 1..].starts_with(|c: char| c.is_alphanumeric() || c == '^')).map(|c| c.0).collect::<Vec<_>>();
    if !t.contains("e^") && !t.contains("exp") && ["every ", "all ", "each ", "any ", "is ", "exists ", "number ", "numbers ", "real "].iter().any(|w| t.contains(&format!("{w}e >")) || t.contains(&format!("{w}e ")) && !w.starts_with("is")) {
        for k in alone(&t).into_iter().rev() { t.replace_range(k..k + 1, "epsilon"); }
        back.push(("epsilon".into(), "e".into()));
    }
    for w in ["epsilon", "delta"] {
        if !t.contains(w) { continue }
        let single = |l: char| t.char_indices().any(|(k, c)| c == l && !t[..k].ends_with(|c: char| c.is_alphabetic()) && !t[k + 1..].starts_with(|c: char| c.is_alphabetic()));
        let Some(l) = ['r', 's', 'u', 'v', 'w', 't', 'z'].into_iter().find(|l| !single(*l)) else { continue };
        t = t.replace(w, &l.to_string());
        match back.iter_mut().find(|b: &&mut (Arc<str>, Arc<str>)| *b.0 == *w) { Some(b) => b.0 = l.to_string().as_str().into(), None => back.push((l.to_string().as_str().into(), w.into())) }
    }
    (t, back)
}
fn starts<'w>(t: &str, v: &[&'w str]) -> Option<&'w str> { let low = t.to_ascii_lowercase(); v.iter().copied().find(|w| low.starts_with(w)) }
/// Does another quantifier or condition begin here?
fn begins(t: &str) -> bool { starts(t, THERE).is_some() || starts(t, ALL).is_some() || starts(t, &["if "]).is_some() }

fn form(r: &mut Reader, t: &str, s: &mut Scope, outside: bool) -> Got<Form> {
    let t = t.trim().trim_start_matches([',', ':']).trim();
    let t = starts(t, &["that ", "then "]).map_or(t, |w| &t[w.len()..]);
    if let Some(w) = starts(t, ALL) {
        let rest = &t[w.len()..];
        let (at, body) = head(rest).ok_or(Stop::No)?;
        let (names, given) = bind(r, &rest[..at], s, true)?;
        let f = form(r, &rest[body..], s, false)?;
        return Ok(Form::All(names, given, Box::new(f)));
    }
    if let Some(w) = starts(t, THERE) {
        let rest = t[w.len()..].trim();
        if starts(rest, &["no ", "not "]).is_some() { return Err(Stop::No) }
        let low = rest.to_ascii_lowercase();
        let (who, what) = WITH.iter().filter_map(|w| Some((low.find(w)?, w.len()))).min().map_or((rest, ""), |(k, n)| (&rest[..k], &rest[k + n..]));
        let who = article(who);
        let who = ["always ", "one ", "another "].iter().find_map(|w| who.strip_prefix(w)).unwrap_or(who);
        let (names, mut given) = bind(r, who, s, false)?;
        if what.is_empty() { let last = given.pop().ok_or(Stop::No)?; return Ok(Form::Some(names, given, Box::new(Form::Say(last)))) }
        // `such that N > 0 and for every n > N ...`
        let low = what.to_ascii_lowercase();
        let cut = ["for all ", "for every ", "for each ", "for any ", "there is ", "if "].iter().filter_map(|w| low.match_indices(w).map(|m| m.0).find(|k| *k == 0 || low[..*k].ends_with(' ') && !low[..*k].ends_with(" for some "))).min();
        let f = match cut {
            Some(0) => form(r, what, s, false)?,
            Some(k) if low[..k].ends_with(" and ") => { given.extend(leaf(r, &what[..k - 5], s, false)?.0); form(r, &what[k..], s, false)? }
            _ => { let (mut v, free) = leaf(r, what, s, true)?; let last = v.pop().ok_or(Stop::No)?; let last = if v.is_empty() { last } else { v.push(last); Claim::And(v) }; around(free, Form::Say(last)) }
        };
        return Ok(Form::Some(names, given, Box::new(f)));
    }
    let low = t.to_ascii_lowercase();
    let when = if low.starts_with("if ") { low.find(" then ").map(|k| (&t[3..k], &t[k + 6..])).or_else(|| low.find(", ").map(|k| (&t[3..k], &t[k + 2..]))) } else { low.find(" implies ").map(|k| (&t[..k], &t[k + 9..])) };
    if let Some((p, q)) = when {
        if begins(p) { return Err(Stop::No) }
        let (given, free) = leaf(r, p.trim_end_matches(','), s, true)?;
        let f = form(r, q, s, outside)?;
        return Ok(Form::All(free, given, Box::new(f)));
    }
    // `n = 2 k for some whole number k`
    if let Some((c, who)) = low.rfind(" for some ").map(|k| (&t[..k], &t[k + 10..])) {
        let (names, given) = bind(r, who, s, false)?;
        let f = form(r, c, s, outside)?;
        return Ok(Form::Some(names, given, Box::new(f)));
    }
    let (mut v, free) = leaf(r, t, s, true)?;
    let c = if v.len() == 1 { v.remove(0) } else { Claim::And(v) };
    if !outside && !free.is_empty() { return Err(Stop::No) }
    Ok(around(free, Form::Say(c)))
}
fn around(free: Vec<Letter>, f: Form) -> Form { if free.is_empty() { f } else { Form::All(free, vec![], Box::new(f)) } }
/// Where the letters of a `for every` end, and where what is said of them begins
fn head(t: &str) -> Option<(usize, usize)> {
    let low = t.to_ascii_lowercase();
    // The next quantifier ends it, unless a comma does before
    let next = THERE.iter().chain(ALL).chain(&["if "]).filter_map(|w| low.match_indices(w).map(|m| m.0).find(|k| *k > 0 && low[..*k].ends_with(' '))).min();
    let fits = |k: usize| groups(t[..k].trim().trim_end_matches([',', ':'])).is_some();
    if let Some(k) = next.filter(|k| fits(*k)) { return Some((t[..k].trim_end().trim_end_matches([',', ':']).len(), k)) }
    let commas: Vec<usize> = t.char_indices().filter(|c| (c.1 == ',' || c.1 == ':') && next.is_none_or(|n| c.0 < n)).map(|c| c.0).filter(|k| fits(*k)).collect();
    if let Some(k) = commas.last() { return Some((*k, *k + 1)) }
    // `for every real number y x + y = 0`: a claim follows without a sign between
    let words: Vec<(usize, &str)> = t.match_indices(' ').map(|(k, _)| (k, t[k + 1..].split(' ').next().unwrap_or(""))).collect();
    words.iter().filter(|(_, w)| w.starts_with(['(', '|', '-']) || w.starts_with(|c: char| c.is_ascii_digit()) || w.chars().next().is_some_and(char::is_alphabetic) && !w.chars().nth(1).is_some_and(char::is_alphabetic)).map(|w| w.0).find(|k| fits(*k)).map(|k| (k, k + 1))
}
/// Takes the letters of a head: their kinds, and what is said of them. `every`: in `for all a < b` both letters are meant
fn bind(r: &mut Reader, t: &str, s: &mut Scope, every: bool) -> Got<(Vec<Letter>, Vec<Claim>)> {
    let t = t.trim().replace("different ", "distinct ");
    let (t, apart) = match t.split_once("distinct ") { Some((a, b)) => (format!("{a}{b}"), true), None => (t, false) };
    let v = groups(&t).ok_or_else(|| Stop::Word(t.split_once(' ').and_then(|_| noun(&t).err()).unwrap_or(t.clone())))?;
    let mut names: Vec<Arc<str>> = v.iter().flat_map(|g| g.names.iter().map(|n| n.as_str().into())).collect();
    if names.iter().any(|n: &Arc<str>| s.bound.contains(n) || !may_be_letter(n)) { return Err(Stop::No) }
    s.bound.extend(names.iter().cloned());
    r.whose(&t)?;
    let mut given = std::mem::take(&mut r.given);
    if apart { let [a, b] = &names[..] else { return Err(Stop::No) }; given.insert(0, Claim::Rel(Rel::Ne, Expr::sym(a), Expr::sym(b))); }
    if let (true, [g]) = (every, &v[..]) { for x in loose(&given, s) { if !may_be_letter(&x) { return Err(Stop::No) } if let Some(k) = g.sort { r.letter(&x, k); } s.bound.push(x.clone()); names.push(x); } }
    let letters = names.into_iter().map(|name| match r.letters.iter().find(|l| l.name == name) { Some(l) => l.clone(), None => { s.unsaid.push(name.clone()); Letter { name, sort: Sort::Real } } }).collect();
    if !loose(&given, s).is_empty() || given.iter().flat_map(Claim::formulas).any(|e| check(e).is_err()) { return Err(Stop::No) }
    Ok((letters, given))
}
fn loose(v: &[Claim], s: &Scope) -> Vec<Arc<str>> {
    let mut out = vec![];
    for x in v.iter().flat_map(Claim::formulas).flat_map(symbols) { if !s.bound.contains(&x) && !out.contains(&x) { out.push(x); } }
    out
}
/// Claims without a quantifier. `free`: letters that nobody spoke of may stand for all numbers here, as after an `if`
fn leaf(r: &mut Reader, t: &str, s: &mut Scope, free: bool) -> Got<(Vec<Claim>, Vec<Letter>)> {
    let low = format!(" {} ", t.to_ascii_lowercase());
    if [" every ", " all ", " each ", " any ", " there ", " some ", " unless ", " if ", " then ", " implies ", " either "].iter().any(|w| low.contains(w)) { return Err(Stop::No) }
    if two_ways(t).is_some() { return Err(Stop::No) }
    let before = r.letters.len();
    let v = r.conditions(t.trim().trim_end_matches(','))?;
    // A noun without a letter would be a number of its own
    if !r.given.is_empty() || r.stronger.is_some() || v.is_empty() { return Err(Stop::No) }
    for e in v.iter().flat_map(Claim::formulas) { check(e)?; }
    let new = loose(&v, s);
    if r.letters.len() > before && r.letters[before..].iter().any(|l| !new.contains(&l.name)) || !new.is_empty() && !free { return Err(Stop::No) }
    s.bound.extend(new.iter().cloned());
    let letters = new.into_iter().map(|name| match r.letters.iter().find(|l| l.name == name) { Some(l) => l.clone(), None => { s.unsaid.push(name.clone()); Letter { name, sort: Sort::Real } } }).collect();
    Ok((v, letters))
}
