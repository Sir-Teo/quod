//! From what was typed to a statement. The formulas stay as they were typed. A word that is not known here makes the whole
//! sentence unread; it is never taken apart into letters.
use crate::statement::*;
use quod_expr::{Expr, Node};
use quod_num::Rat;
use std::sync::Arc;

#[derive(Clone, PartialEq, Debug)]
pub enum Reading {
    /// The statement, and whether words like `prove` or `if` say that it is one
    Claim(Statement, bool),
    /// The word that has no meaning here, and as in a claim
    Unread(String, bool),
    /// It can be read in two ways: the two sentences
    Two(String, String),
}
/// Why a piece could not be read
#[derive(Debug)]
enum Stop { Word(String), No }
type Got<T> = Result<T, Stop>;

/// None if this is no statement
pub fn read(text: &str) -> Option<Reading> {
    let mut t = tidy(text);
    let mut asked = false;
    for w in ["prove that ", "prove: ", "prove ", "show that ", "show: ", "is it true that ", "is it right that ", "is it correct that ", "true or false: ", "true or false, ", "can you prove that ", "does it hold that ", "proof that ", "verify that "] {
        if let Some(r) = strip(&t, w) { t = r; asked = true; break }
    }
    if let Some(r) = strip(&t, "is ").filter(|r| relation(r).is_some() || r.contains(" for all ") || r.contains(" for every ")) { t = r; asked = true; }
    if let Some(r) = strip_end(&t, &[" is true", " true"]) { t = r; }
    if let Some(k) = t.find(" true for ") { t.replace_range(k..k + 5, ""); }
    // P = NP is no statement about N times P, and AB = BA may speak of matrices
    if let Some(w) = t.split(|c: char| !c.is_alphanumeric()).find(|w| w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase())) { return asked.then(|| Reading::Unread(w.into(), true)) }
    let mut r = Reader { letters: vec![], given: vec![], asked, fresh: vec!["n", "m", "k", "j"], numbers: false };
    match r.sentence(&t) {
        Ok(claim) => {
            if let Some((a, b)) = two_ways(&t) { return Some(Reading::Two(a, b)) }
            let given = std::mem::take(&mut r.given);
            match r.finish(claim, given) { Ok(s) => Some(Reading::Claim(s, r.asked)), Err(Stop::Word(w)) if r.asked => Some(Reading::Unread(w, true)), Err(_) => None }
        }
        Err(Stop::Word(w)) if r.asked || known_function(&w) => Some(Reading::Unread(w, r.asked)),
        _ => None,
    }
}
fn known_function(w: &str) -> bool { ["sin", "cos", "tan", "log", "exp", "abs"].contains(&w) }

fn tidy(t: &str) -> String {
    let mut s = t.trim().trim_end_matches(['?', '.', '!', ' ']).replace('…', "...").replace("·", "*").replace('−', "-").replace("√(", "sqrt(");
    while let Some(k) = s.find('√') {
        let rest: String = s[k + '√'.len_utf8()..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        s = format!("{}sqrt({rest}){}", &s[..k], &s[k + '√'.len_utf8() + rest.len()..]);
    }
    if t.trim_end().ends_with("...") { s += "..."; }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn strip(t: &str, w: &str) -> Option<String> { (t.is_char_boundary(w.len()) && t.len() > w.len() && t[..w.len()].eq_ignore_ascii_case(w)).then(|| t[w.len()..].trim().to_string()) }
fn strip_end(t: &str, ws: &[&str]) -> Option<String> { ws.iter().find_map(|w| t.strip_suffix(w)).map(|t| t.trim().to_string()) }
/// Pieces of t between the word, outside of brackets
fn split<'a>(t: &'a str, w: &str) -> Vec<&'a str> {
    let (mut out, mut depth, mut from, mut k) = (vec![], 0i32, 0, 0);
    while k < t.len() {
        if !t.is_char_boundary(k) { k += 1; continue }
        match t.as_bytes()[k] { b'(' => depth += 1, b')' => depth -= 1, _ => {} }
        if depth == 0 && t[k..].starts_with(w) { out.push(t[from..k].trim()); k += w.len(); from = k; } else { k += 1; }
    }
    out.push(t[from..].trim());
    out
}
const SIGNS: [(&str, Rel); 11] = [("<=", Rel::Le), (">=", Rel::Ge), ("!=", Rel::Ne), ("=/=", Rel::Ne), ("==", Rel::Eq), ("≤", Rel::Le), ("≥", Rel::Ge), ("≠", Rel::Ne), ("=", Rel::Eq), ("<", Rel::Lt), (">", Rel::Gt)];
/// The first sign of order or equality outside of brackets
fn relation(t: &str) -> Option<(usize, &'static str, Rel)> {
    let mut depth = 0;
    for (k, c) in t.char_indices() {
        match c { '(' | '[' | '{' => depth += 1, ')' | ']' | '}' => depth -= 1, _ => {} }
        // Not the arrow of a rule or a definition
        if depth == 0 { if let Some((s, r)) = SIGNS.iter().find(|s| t[k..].starts_with(s.0)) { return if t[..k].ends_with([':', '-', '/']) { None } else { Some((k, s, *r)) } } }
    }
    None
}
/// `1/2x`: is x below the line or beside it?
fn two_ways(t: &str) -> Option<(String, String)> {
    let b: Vec<char> = t.chars().collect();
    let text = |v: &[char]| v.iter().collect::<String>();
    for k in 0..b.len() {
        if b[k] != '/' { continue }
        let skip = |mut j: usize| { while b.get(j) == Some(&' ') { j += 1 } j };
        let from = skip(k + 1);
        let mut j = from;
        let factor = |mut j: usize| {
            let start = j;
            if b.get(j) == Some(&'(') {
                let mut d = 0;
                while j < b.len() { d += match b[j] { '(' => 1, ')' => -1, _ => 0 }; j += 1; if d == 0 { break } }
            } else if b.get(j).is_some_and(char::is_ascii_digit) { while b.get(j).is_some_and(|c| c.is_ascii_digit() || *c == '.') { j += 1 } } else {
                while b.get(j).is_some_and(|c| c.is_alphabetic()) { j += 1 }
                // A function with its bracket is one factor, `xy` are two
                if j - start > 1 { if text(&b[start..j]).to_lowercase() == "sqrt" && b.get(j) == Some(&'(') { let mut d = 0; while j < b.len() { d += match b[j] { '(' => 1, ')' => -1, _ => 0 }; j += 1; if d == 0 { break } } } else { j = start + 1 } }
            }
            if j > start && b.get(j) == Some(&'^') { j += 1; let mut d = 0; while j < b.len() && (d > 0 || b[j].is_alphanumeric() || b[j] == '(') { d += match b[j] { '(' => 1, ')' => -1, _ => 0 }; j += 1; if d == 0 && !b.get(j).is_some_and(|c| c.is_ascii_digit()) { break } } }
            j
        };
        j = factor(j);
        let first = j;
        let next = skip(j);
        // Words such as `for`, `then` and `is` are no factors
        let word: String = b[next.min(b.len())..].iter().take_while(|c| c.is_alphabetic()).collect();
        if next >= b.len() || !(b[next].is_alphabetic() || b[next] == '(' || (b[next].is_ascii_digit() && next > j)) || word.len() > 2 || ["or", "is", "if"].contains(&word.as_str()) { continue }
        let end = factor(next);
        // What stands above the line
        let mut s = k;
        while s > 0 && b[s - 1] == ' ' { s -= 1 }
        let mut d = 0;
        while s > 0 { let c = b[s - 1]; if d == 0 && !(c.is_alphanumeric() || c == ')' || c == '^' || c == '.') { break } d += match c { ')' => 1, '(' => -1, _ => 0 }; if d < 0 { break } s -= 1; }
        let (above, below, beside) = (text(&b[s..k]), text(&b[from..first]), text(&b[next..end]));
        let (left, right) = (text(&b[..s]), text(&b[end..]));
        let above = above.trim();
        return Some((format!("{left}({above}/{below}) {beside}{right}"), format!("{left}{above}/({below} {beside}){right}")));
    }
    None
}

struct Reader {
    letters: Vec<Letter>,
    given: Vec<Claim>,
    asked: bool,
    fresh: Vec<&'static str>,
    /// Whole numbers are meant, not real ones
    numbers: bool,
}
impl Reader {
    fn letter(&mut self, n: &str, sort: Sort) { if let Some(l) = self.letters.iter_mut().find(|l| *l.name == *n) { l.sort = sort } else { self.letters.push(Letter { name: n.into(), sort }) } }
    fn sentence(&mut self, t: &str) -> Got<Claim> {
        let low = t.to_lowercase();
        for w in ["for all ", "for every ", "for any ", "for each "] {
            if !low.starts_with(w) { continue }
            self.asked = true;
            // Up to a comma or colon outside of the list of letters
            let rest = &t[w.len()..];
            let end = rest.char_indices().filter(|c| c.1 == ',' || c.1 == ':').map(|c| c.0).filter(|k| self.letters_of(&rest[..*k]).is_some()).last().ok_or(Stop::No)?;
            self.whose(&rest[..end])?;
            return self.sentence(rest[end + 1..].trim());
        }
        if low.starts_with("if ") {
            self.asked = true;
            let k = low.find(" then ").ok_or(Stop::No)?;
            let given = self.conditions(t[3..k].trim_end_matches(','))?;
            self.given.extend(given);
            return self.sentence(t[k + 6..].trim());
        }
        for w in [" for all ", " for every ", " for any ", " for each ", " whenever ", " if ", " for "] {
            let Some(k) = low.rfind(w) else { continue };
            let rest = &t[k + w.len()..];
            if w == " if " || w == " whenever " { self.asked = true; let g = self.conditions(rest)?; self.given.extend(g); } else if w == " for " {
                if relation(rest).is_none() && !rest.contains(" not ") { continue }
                self.asked = true;
                let g = self.conditions(rest)?;
                self.given.extend(g);
            } else { self.asked = true; self.whose(rest)?; }
            return self.sentence(t[..k].trim().trim_end_matches(','));
        }
        self.claim(t)
    }
    /// `real numbers a and b`, `natural n`, `a, b`
    fn letters_of(&self, t: &str) -> Option<(Option<Sort>, Vec<String>, String)> {
        let mut sort = None;
        let mut names = vec![];
        let mut rest = t.trim().to_string();
        for (w, s) in [("positive whole number", Sort::Natural), ("positive integer", Sort::Natural), ("whole number", Sort::Whole), ("integer", Sort::Whole), ("natural number", Sort::Natural), ("natural", Sort::Natural), ("real number", Sort::Real), ("real", Sort::Real), ("number", Sort::Real)] {
            if let Some(r) = strip(&rest, w) { sort = Some(s); rest = r.strip_prefix("s ").unwrap_or(&r).to_string(); if w.starts_with("positive") { names.push("+".into()); } break }
        }
        // `n above 2` and `x > 0` keep their condition
        let (list, more) = match relation(&rest) { Some((k, _, _)) => (rest[..k].trim().to_string(), rest.clone()), None => (rest.clone(), String::new()) };
        for p in list.replace(" and ", ",").split(',').map(str::trim).filter(|p| !p.is_empty()) {
            if p.chars().count() > 2 || !p.chars().next()?.is_alphabetic() { return None }
            names.push(p.to_string());
        }
        (names.iter().any(|n| n != "+")).then_some((sort, names, more))
    }
    fn whose(&mut self, t: &str) -> Got<()> {
        let (sort, names, more) = self.letters_of(t).ok_or(Stop::No)?;
        let above = names[0] == "+";
        for n in names.iter().filter(|n| *n != "+") {
            self.letter(n, sort.unwrap_or(Sort::Real));
            if above { self.given.push(Claim::Rel(Rel::Gt, Expr::sym(n), Expr::from(0))); }
            // Without a kind it is decided by what is said about it
            if sort.is_none() { self.letters.pop(); }
        }
        if !more.is_empty() { let g = self.conditions(&more)?; self.given.extend(g); }
        Ok(())
    }
    fn conditions(&mut self, t: &str) -> Got<Vec<Claim>> {
        let mut out = vec![];
        let list = t.replace(", and ", " and ").replace(", ", " and ");
        // `m and n are odd`
        for w in [" are both ", " are "] { if let Some((names, what)) = list.split_once(w) {
            for n in names.trim_start_matches("both ").split(" and ") { let c = if w.is_empty() { return Err(Stop::No) } else { self.claim(&format!("{n} is {what}"))? }; out.push(c); }
            return Ok(out);
        } }
        for p in split(&list, " and ") {
            let low = p.to_lowercase();
            if let Some((n, s)) = [(" is a natural number", Sort::Natural), (" is a whole number", Sort::Whole), (" is an integer", Sort::Whole), (" is a real number", Sort::Real), (" is real", Sort::Real)].iter().find_map(|(w, s)| Some((p.get(..low.strip_suffix(w)?.len())?, *s))).filter(|x| x.0.chars().count() == 1) { self.letter(n, s); continue }
            out.push(self.claim(p)?);
        }
        Ok(out)
    }

    // ---------- one claim ----------
    fn claim(&mut self, t: &str) -> Got<Claim> {
        let v = split(t, " or ");
        if v.len() > 1 { return Ok(Claim::Or(v.into_iter().map(|p| self.claim(p)).collect::<Got<_>>()?)) }
        let v = split(t, " and ");
        if v.len() > 1 && !t.starts_with("the ") && !t.starts_with("The ") { return Ok(Claim::And(v.into_iter().map(|p| self.claim(p)).collect::<Got<_>>()?)) }
        let low = t.to_lowercase();
        if let Some((s, never, what)) = [(" is never ", true), (" is not ", true), (" never ", true), (" is always ", false), (" is ", false), (" leaves ", false)].iter().find_map(|(w, n)| { let k = low.find(w)?; Some((t.get(..k)?, *n, if w.contains("leaves") || *w == " never " { format!("leaves {}", low[k + w.len()..].trim_start_matches("leaves ")) } else { low[k + w.len()..].to_string() })) }) {
            let c = self.is_a(s.trim(), never, what.trim())?;
            self.asked = true;
            return Ok(c);
        }
        if let Some((n, z)) = t.split_once(" not ") { let (a, b) = (self.formula(n)?, self.formula(z)?); return Ok(Claim::Rel(Rel::Ne, a, b)) }
        // a < b <= c
        let mut list = vec![];
        let mut rest = t;
        while let Some((k, s, r)) = relation(rest) { list.push((self.formula(&rest[..k])?, Some(r))); rest = &rest[k + s.len()..]; }
        if list.is_empty() || list.len() > 3 { return Err(Stop::No) }
        list.push((self.formula(rest)?, None));
        let mut v: Vec<Claim> = list.windows(2).map(|w| Claim::Rel(w[0].1.unwrap(), w[0].0.clone(), w[1].0.clone())).collect();
        Ok(if v.len() == 1 { v.remove(0) } else { Claim::And(v) })
    }
    fn is_a(&mut self, s: &str, never: bool, what: &str) -> Got<Claim> {
        let num = |t: &str| t.trim().parse::<i64>().ok().filter(|n| (1..1000).contains(n)).ok_or(Stop::No);
        if let Some(r) = what.strip_prefix("above ").or(what.strip_prefix("greater than ")).or(what.strip_prefix("larger than ")).filter(|_| !never) { return Ok(Claim::Rel(Rel::Gt, self.formula(s)?, self.formula(r)?)) }
        if let Some(r) = what.strip_prefix("below ").or(what.strip_prefix("less than ")).filter(|_| !never) { return Ok(Claim::Rel(Rel::Lt, self.formula(s)?, self.formula(r)?)) }
        match what { "positive" if !never => return Ok(Claim::Rel(Rel::Gt, self.formula(s)?, Expr::from(0))), "negative" if !never => return Ok(Claim::Rel(Rel::Lt, self.formula(s)?, Expr::from(0))), "zero" | "0" => return Ok(Claim::Rel(if never { Rel::Ne } else { Rel::Eq }, self.formula(s)?, Expr::from(0))), _ => {} }
        if (what == "irrational" && !never) || (what == "rational" && never) || what == "an irrational number" {
            let k = s.to_lowercase();
            let k = ["sqrt(", "sqrt ", "the square root of ", "square root of ", "root of "].iter().find_map(|w| k.strip_prefix(w)).ok_or(Stop::Word("irrational".into()))?;
            return Ok(Claim::NoRoot(k.trim_end_matches(')').trim().parse().ok().filter(|k| (0..1_000_000).contains(k)).ok_or(Stop::Word("irrational".into()))?));
        }
        let e = self.subject(s)?;
        let rest = |of, by, rest| Ok(Claim::Rest { of, by, rest, never });
        self.numbers = true;
        if let Some(r) = what.strip_prefix("leaves remainder ") {
            let (r, m) = r.split_once(" when divided by ").ok_or(Stop::No)?;
            let (r, m) = (r.trim().parse::<i64>().map_err(|_| Stop::No)?, num(m)?);
            return if (0..m).contains(&r) { rest(e, m, r) } else { Err(Stop::No) };
        }
        if let Some(m) = what.strip_prefix("divisible by ").or(what.strip_prefix("a multiple of ")) { let m = num(m)?; return rest(e, m, 0) }
        match what {
            "even" | "an even number" => rest(e, 2, 0),
            "odd" | "an odd number" => rest(e, 2, 1),
            "prime" | "a prime" | "a prime number" if !never => Ok(Claim::Prime(e)),
            "a whole number" | "an integer" if !never => Ok(Claim::Whole(e)),
            "a sum of two primes" | "the sum of two primes" | "the sum of two prime numbers" if !never => Ok(Claim::TwoPrimes(e)),
            // `the sum of the first n odd numbers is n^2`
            w if !never && !w.contains(char::is_alphabetic) || w.split(|c: char| !c.is_alphabetic()).all(|w| w.len() < 2) => { self.numbers = false; Ok(Claim::Rel(Rel::Eq, e, self.formula(w)?)) }
            _ => Err(Stop::Word(what.split(' ').rfind(|w| !w.is_empty()).unwrap_or(what).into())),
        }
    }
    fn new_letter(&mut self, sort: Sort) -> Got<Expr> {
        let n = self.fresh.iter().find(|n| !self.letters.iter().any(|l| *l.name == ***n)).ok_or(Stop::No)?.to_string();
        self.letter(&n, sort);
        Ok(Expr::sym(&n))
    }
    /// What a sentence speaks about: a formula, or `the sum of two odd numbers`
    fn subject(&mut self, s: &str) -> Got<Expr> {
        let low = s.to_lowercase();
        let t = low.trim_start_matches("the ");
        let call = |h: &str, v: Vec<Expr>| Expr::call(h, v);
        let kind = |me: &mut Self, w: &str| -> Got<Expr> {
            let w = w.trim().trim_start_matches("an ").trim_start_matches("a ").trim_end_matches('s').trim_end_matches(" number").trim_end_matches(" whole").trim();
            let x = me.new_letter(Sort::Whole)?;
            match w {
                "even" => me.given.push(Claim::Rest { of: x.clone(), by: 2, rest: 0, never: false }),
                "odd" => me.given.push(Claim::Rest { of: x.clone(), by: 2, rest: 1, never: false }),
                "whole" | "integer" | "number" | "" => {}
                w => if let Some(m) = w.strip_prefix("multiple of ").and_then(|m| m.parse().ok()) { me.given.push(Claim::Rest { of: x.clone(), by: m, rest: 0, never: false }) } else { return Err(Stop::Word(w.into())) },
            }
            Ok(x)
        };
        for (w, op) in [("sum of ", "Plus"), ("product of ", "Times"), ("difference of ", "Minus"), ("square of ", "Square")] {
            let Some(r) = t.strip_prefix(w).filter(|r| !r.starts_with("the first ")) else { continue };
            if op == "Square" { let x = kind(self, r)?; return Ok(call("Power", vec![x, 2.into()])) }
            let count = |w: &str| match w { "two" => Some(2), "three" => Some(3), "four" => Some(4), "five" => Some(5), _ => None };
            let mut v = vec![];
            if let Some((n, what)) = r.split_once(' ').and_then(|(n, w)| Some((count(n)?, w))) {
                if let Some(what) = what.strip_prefix("consecutive ") {
                    let x = kind(self, what)?;
                    let step = if what.starts_with("even") || what.starts_with("odd") { 2 } else { 1 };
                    v.push(x.clone());
                    for k in 1..n { v.push(call("Plus", vec![x.clone(), (k * step).into()])); }
                } else { for _ in 0..n { v.push(kind(self, what)?); } }
            } else {
                let (a, b) = r.split_once(" and ").ok_or(Stop::No)?;
                v = vec![kind(self, a)?, kind(self, b)?];
            }
            return Ok(if op == "Minus" { call("Plus", vec![v[0].clone(), call("Times", vec![(-1).into(), v[1].clone()])]) } else { call(op, v) });
        }
        if let Some(r) = low.strip_prefix("every ").or(low.strip_prefix("each ")) {
            self.asked = true;
            let (r, above) = match r.split_once(" above ").or(r.split_once(" greater than ")) { Some((r, n)) => (r, Some(n.trim().parse::<i64>().map_err(|_| Stop::No)?)), None => (r, None) };
            let x = if r == "prime number" || r == "prime" { let x = self.new_letter(Sort::Whole)?; self.given.push(Claim::Prime(x.clone())); x } else { kind(self, r)? };
            if let Some(n) = above { self.given.push(Claim::Rel(Rel::Gt, x.clone(), n.into())); }
            return Ok(x);
        }
        self.formula(s)
    }
    fn formula(&mut self, t: &str) -> Got<Expr> {
        let t = t.trim();
        let low = t.to_lowercase();
        let low = low.trim_start_matches("the ");
        if let Some(r) = low.strip_prefix("sum of the first ") {
            let (n, what) = r.split_once(' ').ok_or(Stop::No)?;
            let k = Expr::sym("k#");
            let two = |a: i64| Expr::call("Plus", vec![Expr::call("Times", vec![2.into(), k.clone()]), a.into()]);
            let term = match what { "odd numbers" | "odd natural numbers" => two(-1), "even numbers" => Expr::call("Times", vec![2.into(), k.clone()]), "whole numbers" | "natural numbers" | "numbers" => k.clone(), _ => return Err(Stop::Word(what.into())) };
            let n = self.formula(n)?;
            self.asked = true;
            return Ok(Expr::call(DOTS, vec![term, Expr::call("List", vec![k, 1.into(), n]), Expr::str(t)]));
        }
        if let Some((what, r)) = low.strip_prefix("sum of ").or(low.strip_prefix("sum ")).and_then(|r| r.split_once(" from ")) {
            let (from, to) = r.split_once(" to ").ok_or(Stop::No)?;
            let term = self.formula(what)?;
            let (from, to) = (self.formula(from)?, self.formula(to)?);
            let v: Vec<Arc<str>> = symbols(&term).into_iter().filter(|x| !symbols(&to).contains(x)).collect();
            let [k] = &v[..] else { return Err(Stop::No) };
            let term = term.subst_raw(&Expr::sym(k), &Expr::sym("k#"));
            return Ok(Expr::call(DOTS, vec![term, Expr::call("List", vec![Expr::sym("k#"), from, to]), Expr::str(t)]));
        }
        if t.contains("...") { return self.dots(t) }
        let e = quod_expr::parse_math(t).map_err(|e| {
            let w = e.msg.split(['“', '”']).nth(1).unwrap_or("").to_string();
            if w.is_empty() { Stop::No } else { Stop::Word(w) }
        })?;
        check(&e)?;
        Ok(e)
    }
    /// 1 + 3 + 5 + ... + (2n - 1): the last term is the rule, and the first terms have to fit it
    fn dots(&mut self, t: &str) -> Got<Expr> {
        let v = split(t, "+");
        let k = v.iter().position(|p| *p == "...").filter(|k| *k > 0 && k + 2 == v.len()).ok_or(Stop::No)?;
        let last = self.formula(v[k + 1])?;
        let first: Vec<Expr> = v[..k].iter().map(|p| self.formula(p)).collect::<Got<_>>()?;
        let names = symbols(&last);
        let [n] = &names[..] else { return Err(Stop::No) };
        let at = |k: i64| value(&last, &Values::from([(n.clone(), Rat::from(k))]));
        let from = (0..=1).find(|s| first.iter().enumerate().all(|(j, e)| at(s + j as i64).is_some_and(|v| Some(v) == value(e, &Values::new())))).ok_or(Stop::No)?;
        let term = last.subst_raw(&Expr::sym(n), &Expr::sym("k#"));
        self.letter(n, Sort::Natural);
        Ok(Expr::call(DOTS, vec![term, Expr::call("List", vec![Expr::sym("k#"), from.into(), Expr::sym(n)]), Expr::str(t)]))
    }

    fn finish(&mut self, claim: Claim, given: Vec<Claim>) -> Got<Statement> {
        let said = self.letters.clone();
        let whole = self.numbers;
        let mut letters: Vec<Letter> = vec![];
        for c in given.iter().chain([&claim]) {
            if let Claim::NoRoot(_) = c { continue }
            for e in c.formulas() {
                check(e)?;
                for x in symbols(e) {
                    if letters.iter().any(|l| l.name == x) { continue }
                    let sort = said.iter().find(|l| l.name == x).map(|l| l.sort).unwrap_or(if whole { Sort::Whole } else { Sort::Real });
                    letters.push(Letter { name: x, sort });
                }
            }
        }
        // Exponents and the ends of sums are counted
        for c in given.iter().chain([&claim]) { for e in c.formulas() { e.any(&mut |t| {
            let n = match (t.head_name(), t.args()) { (Some("Power"), [_, n]) => Some(n.clone()), (Some(DOTS), [_, r, _]) => r.args().get(2).cloned(), _ => None };
            if let Some(n) = n { for x in symbols(&n) { if let Some(l) = letters.iter_mut().find(|l| l.name == x) { l.sort = Sort::Natural } } }
            false
        }); } }
        Ok(Statement { letters, given, added: 0, claim })
    }
}
/// The letters of a formula, in the order in which they are written
pub fn symbols(e: &Expr) -> Vec<Arc<str>> {
    let mut out: Vec<Arc<str>> = vec![];
    fn go(e: &Expr, out: &mut Vec<Arc<str>>) {
        if let Some(s) = e.as_sym() { let n: Arc<str> = s.name().into(); if !n.ends_with('#') && !out.contains(&n) { out.push(n); } }
        if let Node::Fn(..) = e.node() { e.args().iter().for_each(|a| go(a, out)); }
    }
    go(e, &mut out);
    out
}
/// Only what has a meaning here
fn check(e: &Expr) -> Got<()> {
    if e.as_rat().is_some() { return Ok(()) }
    if let Some(s) = e.as_sym() { return match s.name() { "E" => Err(Stop::Word("e".into())), "Pi" => Err(Stop::Word("pi".into())), n if n.ends_with('#') || may_be_letter(n) => Ok(()), n => Err(Stop::Word(n.to_string())) } }
    match (e.head_name(), e.args()) {
        (Some("Plus" | "Times"), a) => a.iter().try_for_each(check),
        (Some("Power"), [b, n]) => { check(b)?; if n.as_rat().is_some_and(|r| !r.is_int()) { return Err(Stop::Word(quod_expr::powers(&e.to_string()))) } check(n) }
        (Some("Sqrt"), [a]) => check(a),
        (Some(DOTS), [t, r, _]) => { check(t)?; r.args().iter().try_for_each(check) }
        (Some(h), _) => Err(Stop::Word(h.to_lowercase())),
        _ => Err(Stop::Word(e.to_string())),
    }
}
