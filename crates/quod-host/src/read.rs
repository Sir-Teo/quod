//! Plain English to a call, from the phrases in the table.
//!
//! 1. A phrase has to account for every word of the text. Every phrase of every area that shares a word is tried.
//! 2. Readings that are the same call are one reading.
//! 3. A reading loses only against one that takes all the words which an author wrote out for it, and more of them. There
//!    are no scores and there is no order of areas, so a new area cannot take a question by being longer or later.
//! 4. What is left over is settled by the public list of settled words; the page names the reading that was not taken.
//! 5. If several are still left, the page shows each with its answer. Nobody chooses in silence.
use crate::index::{flag, Part as In};
use crate::table::{Bad, Does, Fit, Form, Table};
use quod_area::{fold, unit, Body};
use quod_expr::Expr;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) enum Part {
    /// Any one of these word sequences.
    Lit(Vec<Vec<u32>>),
    Hole(usize),
}
/// What a phrase of a formula says without words: the letter that it asks for, and letters with the values they have in
/// this case, such as a speed of 0 m/s for "from rest".
#[derive(Clone, Debug, Default)]
pub(crate) struct Tail {
    want: Option<usize>,
    set: Vec<(usize, Expr)>,
}
struct Phrase {
    form: usize,
    parts: Vec<Part>,
    tail: Tail,
    lang: &'static str,
}
/// The wordings that a question may have used, each under its rarest word.
#[derive(Default)]
struct Near {
    phrases: Vec<Phrase>,
    index: HashMap<u32, Vec<u32>>,
}
#[derive(Clone, Debug)]
pub struct Reading {
    /// `None` for a bare value such as the name of an element.
    pub form: Option<usize>,
    pub gives: usize,
    pub expr: Expr,
    /// The places of the words that the author of a phrase or a table wrote out.
    pub words: u64,
    /// Words that were left out, each of them known to carry no meaning here.
    pub unused: Vec<String>,
    /// What had to be added to what was typed: "2 is taken as 2 kg".
    pub assumed: Vec<String>,
    pub lang: &'static str,
}
impl Reading {
    fn value(gives: usize, expr: Expr, words: u64) -> Reading {
        Reading { form: None, gives, expr, words, unused: vec![], assumed: vec![], lang: "" }
    }
}
#[derive(Default, Debug)]
pub struct Heard {
    /// The readings that are left: none, one, or several that are equally good.
    pub readings: Vec<Reading>,
    /// Settled in favour of another, with the reason.
    pub settled: Vec<(Reading, String)>,
}
struct Settled {
    word: String,
    win: String,
    lose: String,
    why: String,
}
pub struct Reader {
    pub table: Arc<Table>,
    settled: Vec<Settled>,
}
const FRAMES: &[&str] = &["what is", "what's", "whats", "what are", "how much is", "find", "calculate", "compute", "work out", "please", "can you", "could you", "i want", "show me", "show", "tell me", "give me", "i have", "was ist", "wie groß ist", "berechne"];
/// "R1 = 100, R2 = 220 in parallel": parts of a circuit, and no cells of a sheet
fn resistors(t: &str) -> bool {
    let part = |w: &str| w.strip_prefix(['R', 'C', 'L', 'V', 'U', 'I']).is_some_and(|r| r.split('=').next().is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())));
    let names: Vec<&str> = t.split([' ', ',', ';']).filter(|w| part(w)).collect();
    let circuit = ["parallel", "series", "resist", "ohm", "\u{3a9}", "capacit", "circuit", "divider", "current", "voltage", "uF", "nF", "kohm"].iter().any(|w| t.contains(w));
    !t.contains(['\n', '(']) && part(t.split([' ', ',', ';']).next().unwrap_or("")) && (circuit || names.len() > 1) && !t.contains("=A") && !t.contains("SUM")
}
/// These too, if no phrase begins with them: "how to calculate braking distance" asks for the formula.
const HOW: &[&str] = &["how do you find", "how do you calculate", "how do you work out", "how do i find", "how do i calculate", "how do i work out", "how to find", "how to calculate", "how to work out"];
fn after_how(raw: &str) -> Option<&str> {
    let tok = tokens(raw);
    let n = HOW.iter().map(|f| f.split(' ').collect::<Vec<_>>()).find(|f| tok.len() > f.len() && f.iter().zip(&tok).all(|(a, b)| *a == b.0))?.len();
    Some(&raw[tok[n].1..])
}
pub(crate) const SMALL: &[&str] = &["the", "a", "an", "der", "die", "das"];
/// Between the numbers of a formula question.
pub(crate) const LINKS: &[&str] = &["of", "with", "at", "is", "and", "for", "has", "having", "that", "=", ",", "in", "to", "by", "when", "if", "its", "from", "on", "are", "whose", "it", "each"];
/// "circle area 50 find the radius": words that ask for what stands behind them.
pub(crate) const ASKS: &[&str] = &["find", "what", "calculate", "determine"];
/// "30 cm high", "how high is it": the measure that such a word speaks of.
pub(crate) const AFTER: &[(&str, &str)] = &[("high", "height"), ("tall", "height"), ("long", "length"), ("wide", "width"), ("deep", "depth"), ("across", "diameter"), ("thick", "thickness")];
/// Shown as not used.
pub(crate) const THINGS: &[&str] = &["ball", "car", "object", "body", "stone", "block", "moving", "travelling", "lifted", "falling", "weight", "box", "crate", "rock", "person", "man", "woman", "child", "boy", "girl", "train", "truck", "lorry", "bus", "bike", "bicycle", "cyclist", "runner", "plane", "boat", "something", "bullet", "arrow", "cannonball", "hammer", "brick", "cart", "trolley", "sled", "load", "motorcycle", "motorbike", "airplane", "aircraft", "ship", "rocket", "satellite", "asteroid", "meteor", "skier", "skydiver", "player", "bird", "dog", "cat", "horse", "elephant"];
/// The language of a reading that was typed as a call.
pub const CODE: &str = "code";
const DEEPEST: usize = 3;
const LONGEST: usize = 60;
/// And so many if a third of them are the commas of a list: those have one place in a phrase, where words have many.
const LISTED: usize = 300;
/// So many meanings of a list of things are kept.
const MOST: usize = 32;

pub(crate) struct Text<'a> {
    pub raw: &'a str,
    /// Small letters without accents, and where it stands.
    pub tok: Vec<(String, usize, usize)>,
    pub ids: Vec<Option<u32>>,
    near: Rc<Near>,
    pub held: RefCell<HashMap<(usize, usize, usize), Vec<Reading>>>,
    /// Put `Expected[kind, words]` where nothing fits, to say what is wrong.
    loose: Cell<bool>,
    /// A list whose parts can mean too many things together.
    crowd: RefCell<Option<String>>,
    /// The formula that needs one value more, with the letters that are missing.
    lacks: RefCell<Option<String>>,
}
fn tokens(t: &str) -> Vec<(String, usize, usize)> {
    let mut v: Vec<(String, usize, usize)> = vec![];
    let (mut from, mut quoted) = (None, 0);
    for (k, c) in t.char_indices().chain([(t.len(), ' ')]) {
        if k < quoted {
            continue;
        }
        // A text in quotes is one word, whatever is in it. 27" is not one
        let close = |q: char| t[k + c.len_utf8()..].find(q).map(|j| k + c.len_utf8() + j + q.len_utf8());
        if let Some(j) = if from.is_some() { None } else { match c { '"' => close('"'), '\u{201c}' => close('\u{201d}'), _ => None } } {
            v.push((fold(&t[k..j]), k, j));
            quoted = j;
        } else if c.is_whitespace() || c == '=' {
            if let Some(f) = from.take() {
                let w = &t[f..k];
                // The question marks of "crossword ca??" are letters that are not known yet
                let gaps = w.ends_with("??") && w.starts_with(|c: char| c.is_ascii_alphabetic() || c == '?') && t[..f].contains("word");
                let cut = if gaps { w } else { w.trim_end_matches([',', '?', '!', ';']) };
                // "sort these: 3, 1", and not "2:1" or a colon by itself
                let cut = if cut.len() > 1 { cut.trim_end_matches(':') } else { cut };
                // 5! is a factorial, and "Hello!" is not
                let cut = if cut.ends_with(|c: char| c.is_ascii_digit() || c == ')') && w[cut.len()..].starts_with('!') { &w[..cut.len() + 1] } else { cut };
                // Dots and dashes alone are Morse, and one dot between two things multiplies them
                let cut = if cut.ends_with('.') && !(cut.chars().all(|c| matches!(c, '.' | '-')) && (cut.len() > 1 || f > 0 && !t[k..].trim().is_empty())) { &cut[..cut.len() - 1] } else { cut };
                // "2dp" and "3sf" are a number and a word
                let short = ["dp", "sf"].iter().filter_map(|s| cut.strip_suffix(s)).find(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
                if let Some(n) = short {
                    v.extend([(n.to_string(), f, f + n.len()), (cut[n.len()..].to_string(), f + n.len(), f + cut.len())]);
                } else if !cut.is_empty() {
                    v.push((fold(cut), f, f + cut.len()));
                }
                w[cut.len()..].char_indices().filter(|c| c.1 == ',').for_each(|(j, _)| v.push((",".into(), f + cut.len() + j, f + cut.len() + j + 1)));
            }
            if c == '=' {
                v.push(("=".into(), k, k + 1));
            }
        } else if from.is_none() {
            from = Some(k);
        }
    }
    v
}
/// `shortest path & from {a} to {b} & in {g}`: pieces that people put in any order.
fn orders(p: &str) -> Vec<String> {
    let v: Vec<&str> = p.split('&').map(str::trim).collect();
    let mut out = vec![vec![]];
    for _ in &v {
        out = out.iter().flat_map(|o: &Vec<usize>| (0..v.len()).filter(|k| !o.contains(k)).map(|k| [&o[..], &[k]].concat()).collect::<Vec<_>>()).collect();
    }
    out.iter().map(|o| o.iter().map(|k| v[*k]).collect::<Vec<_>>().join(" ")).collect()
}
/// A phrase in plain words: the first of several choices, optional parts kept, `fill` for the parameters.
pub fn wording(p: &str, params: &[&str], fill: &dyn Fn(usize) -> String) -> String {
    let (mut s, mut skip) = (String::new(), false);
    for c in asked(p).0.replace(" &", "").chars() {
        match c {
            '[' | ']' | '(' => {}
            '|' => skip = true,
            ')' => skip = false,
            c if !skip => s.push(c),
            _ => {}
        }
    }
    params.iter().enumerate().fold(s, |s, (k, p)| {
        let (hole, v) = (format!("{{{p}}}"), fill(k));
        let s = ["a", "an"].iter().fold(s, |s, a| {
            let (from, to) = (format!("{a} {hole}"), format!("{}{hole}", article(&v)));
            let s = s.replace(&format!(" {from}"), &format!(" {to}"));
            s.strip_prefix(&from).map(|r| format!("{to}{r}")).unwrap_or(s)
        });
        s.replace(&hole, &v)
    })
}
/// "a proton", "an electron", "an 8 bit number", and nothing where the text brings its own.
fn article(v: &str) -> &'static str {
    let w = v.split([' ', '-']).next().unwrap_or("").to_lowercase();
    let n: String = w.chars().take_while(char::is_ascii_digit).collect();
    if matches!(&w[..], "a" | "an" | "the") {
        ""
    } else if n.starts_with('8') || matches!(&n[..], "11" | "18") || w.starts_with(['a', 'e', 'i', 'o']) && !w.starts_with("eu") && w != "one" {
        "an "
    } else {
        "a "
    }
}
/// `how far from rest at {a} in {t} -> s, u = 0 m/s`: the words, and what stands behind the arrow.
pub(crate) fn asked(p: &str) -> (&str, &str) {
    p.split_once(" -> ").unwrap_or((p, ""))
}
/// Every way to take or leave the parts in brackets; "(the|)" is another way to write "[(the)]".
fn variants(p: &str) -> Vec<String> {
    some(p, &|_| true)
}
/// Those of them whose optional parts have only words that are there.
pub(crate) fn some(p: &str, there: &dyn Fn(&str) -> bool) -> Vec<String> {
    if let Some(b) = p.find("|)") {
        let a = p[..b].rfind('(').unwrap_or(0);
        return some(&format!("{}[{})]{}", &p[..a], &p[a..b], &p[b + 2..]), there);
    }
    if !possible(p, there) {
        return vec![];
    }
    let Some(a) = p.find('[') else { return vec![p.into()] };
    let mut depth = 0;
    let b = p[a..].char_indices().find(|(_, c)| { depth += (*c == '[') as i32 - (*c == ']') as i32; depth == 0 }).map_or(p.len() - 1, |x| a + x.0);
    let with = Some(&p[a + 1..b]).filter(|i| words(i).all(there)).map(|i| format!("{}{i}{}", &p[..a], &p[b + 1..]));
    with.into_iter().chain([format!("{}{}", &p[..a], &p[b + 1..])]).flat_map(|q| some(&q, there)).collect()
}
/// Can this phrase fit where only these words are? What may be missing is not looked at, and of a choice one is enough. Without
/// this a phrase with ten optional choices would be written out a thousand times for every question.
fn possible(p: &str, there: &dyn Fn(&str) -> bool) -> bool {
    let mut rest = p.trim_start();
    while let Some(c) = rest.chars().next() {
        let end = |close: char| { let mut depth = 0; rest.char_indices().find(|(_, x)| { depth += (*x == c) as i32 - (*x == close) as i32; depth == 0 }).map_or(rest.len(), |x| x.0 + 1) };
        let k = match c {
            '[' => end(']'),
            '{' => end('}'),
            '(' => {
                let k = end(')');
                let inner = rest[1..k].trim_end_matches(')');
                if !inner.contains(['[', '{', '(']) && !inner.split('|').any(|a| a.split_whitespace().all(there)) {
                    return false;
                }
                k
            }
            _ => {
                let k = rest.find([' ', '{', '(', '[']).unwrap_or(rest.len());
                // A word that touches a bracket is not known to be a whole one
                if &rest[..k] != "and" && !rest[k..].starts_with('[') && !there(&rest[..k]) {
                    return false;
                }
                k
            }
        };
        rest = rest[k..].trim_start();
    }
    true
}
/// The words of a phrase that stand in no bracket. One that touches a bracket is not known to be a word.
fn words(p: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0;
    p.split(' ').filter(move |w| {
        let (before, marks) = (depth, w.contains(['[', ']', '(', ')', '{', '}', '&']));
        w.chars().for_each(|c| depth += matches!(c, '[' | '(' | '{') as i32 - matches!(c, ']' | ')' | '}') as i32);
        before == 0 && !marks && !w.is_empty() && *w != "and"
    })
}
/// All of them: every order of its pieces with every choice of its optional parts.
fn wordings(p: &str) -> impl Iterator<Item = String> {
    orders(p).into_iter().flat_map(|t| variants(&t))
}
/// Splits `radius|half the diameter` into its choices and those into words.
fn choices(s: &str) -> Vec<Vec<String>> {
    s.split('|').map(|w| fold(w).split(' ').map(str::to_string).collect()).collect()
}
/// What the thing that a formula speaks of is called.
pub(crate) fn called(f: &Form) -> Vec<Vec<String>> {
    choices(f.entry.ask.first().unwrap_or(&f.name))
}
/// Which letters of a formula a word can mean.
pub(crate) fn labels(f: &Form) -> Vec<(Vec<String>, Vec<usize>)> {
    let (Does::Relation(l) | Does::System(l)) = &f.does else { return vec![] };
    let mut words: Vec<(Vec<String>, Vec<usize>)> = vec![];
    for (k, x) in l.letters.iter().enumerate() {
        for w in choices(&x.words.join("|")) {
            match words.iter_mut().find(|o| o.0 == w) { Some(o) => o.1.push(k), None => words.push((w, vec![k])) }
        }
    }
    words
}
/// A phrase, whether or not a bracket touches a word in it.
pub(crate) fn glances(p: &str) -> Glance<String> {
    let text = asked(p).0;
    let own = |g: Glance<&str>| Glance { words: g.words.into_iter().map(fold).collect(), always: g.always.into_iter().map(fold).collect(), choices: g.choices.iter().map(|c| c.iter().map(|a| a.iter().map(|w| fold(w)).collect()).collect()).collect() };
    let whole = || {
        let v: Vec<Glance<String>> = wordings(text).filter_map(|t| glance(&t).map(own)).collect();
        let always = v.first().map_or(vec![], |g| g.always.iter().filter(|w| v.iter().all(|g| g.always.contains(w))).cloned().collect());
        Glance { words: v.into_iter().flat_map(|g| g.words).collect(), always, choices: vec![] }
    };
    glance(text).map(own).unwrap_or_else(whole)
}
/// What there is to know about a phrase without writing out its wordings.
pub(crate) struct Glance<T> {
    pub words: Vec<T>,
    /// Those that are in all wordings.
    pub always: Vec<T>,
    /// The choices of which each of them has one: "(calories|energy content) in {food}" has one.
    pub choices: Vec<Vec<Vec<T>>>,
}
/// `None` where a bracket touches a word, `speed[s]`: such a phrase has to be written out.
fn glance(p: &str) -> Option<Glance<&str>> {
    // A word, whether it is in no optional part, and whether nothing can be said instead of it
    let mut found: Vec<(&str, bool, bool)> = vec![];
    let mut choices = vec![];
    let (mut deep, mut i, b) = (0usize, 0, p.as_bytes());
    while i < b.len() {
        match b[i] {
            b' ' | b'&' => i += 1,
            b'[' => {
                deep += 1;
                i += 1;
            }
            b']' => {
                deep = deep.checked_sub(1)?;
                i += 1;
                if b.get(i).is_some_and(|c| !matches!(c, b' ' | b']' | b'&')) {
                    return None;
                }
            }
            b'{' => i += p[i..].find('}')? + 1,
            b'(' => {
                let n = p[i..].find(')')?;
                let inner = &p[i + 1..i + n];
                i += n + 1;
                // "(the|)" is another way to write "[(the)]"
                let empty = inner.ends_with('|');
                if inner.contains(['[', '(', '{']) || inner.trim_end_matches('|').len() + empty as usize != inner.len() {
                    return None;
                }
                let (top, one) = (deep == 0 && !empty, !inner.contains('|'));
                if top && !one {
                    choices.push(inner.split('|').map(|a| a.split_whitespace().collect()).collect());
                }
                found.extend(inner.split('|').flat_map(str::split_whitespace).map(|w| (w, top, one)));
            }
            _ => {
                let n = p[i..].find([' ', '{', '(', '[', ']', ')', '&']).unwrap_or(p.len() - i);
                if i > 0 && b[i - 1] == b']' || matches!(b.get(i + n), Some(b'[' | b')')) {
                    return None;
                }
                let w = &p[i..i + n];
                found.push((w, deep == 0, w != "and"));
                // The last "and" of a list may as well be a comma: see `parts`
                if w == "and" { found.push((",", deep == 0, false)) }
                i += n;
            }
        }
    }
    Some(Glance { words: found.iter().map(|w| w.0).collect(), always: found.iter().filter(|w| w.1 && w.2).map(|w| w.0).collect(), choices })
}
fn bits(i: usize, j: usize) -> u64 {
    (i..j.min(64)).fold(0, |m, k| m | 1 << k)
}
/// "how many litres fit in a box ...", "how many square feet is a room ...": the volume or the area, in that unit.
fn contents(raw: &str) -> Option<String> {
    let t = raw.trim().trim_end_matches(['?', '.']).to_lowercase();
    let t = t.strip_prefix("how many ")?;
    let (unit, thing) = [" can fit in ", " fit into ", " fit in ", " go into ", " go in ", " are there in ", " are in ", " does ", " is "].iter().find_map(|l| t.split_once(l))?;
    let thing = [" hold", " have", " take", " contain"].iter().find_map(|e| thing.strip_suffix(e)).unwrap_or(thing);
    let dim = |u: &str| unit::unit(u).map(|u| u.dim);
    let what = if dim(unit)? == dim("m^3")? { "volume" } else if dim(unit)? == dim("m^2")? { "area" } else { return None };
    Some(format!("{what} of {thing} in {unit}"))
}
impl Reader {
    pub fn new(table: Arc<Table>, settled: &str) -> Result<Reader, Bad> {
        let read = |l: &str| {
            let [word, win, lose, why] = l.split('\t').collect::<Vec<_>>()[..] else { return Err(Bad { area: "settled.tsv", text: format!("this line cannot be read: {l}") }) };
            Ok(Settled { word: word.into(), win: win.into(), lose: lose.into(), why: why.into() })
        };
        let settled = settled.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(read).collect::<Result<_, _>>()?;
        Ok(Reader { table, settled })
    }
    /// The number of a word that a phrase has.
    pub(crate) fn word(&self, w: &str) -> Option<u32> {
        self.table.index.texts(In::Words).find(w).map(|k| k as u32)
    }
    /// How many phrases need it.
    fn seen(&self, w: u32) -> u32 {
        self.table.index.row(In::Seen).at(w as usize) as u32
    }
    /// The formulas and systems that have this word at the beginning of what they are called.
    fn labelled(&self, w: &str) -> impl Iterator<Item = usize> {
        let (ix, laws) = (&self.table.index, self.table.index.row(In::Laws));
        ix.texts(In::Labels).find(w).map(|k| ix.list(In::Labelled, k).iter()).into_iter().flatten().map(move |k| laws.at(k))
    }
    /// Reads every phrase and every wording of it, as the gate and every build with checks do: a mistake is the author's,
    /// and is found before anybody asks.
    pub fn check(&self) -> Result<(), Bad> {
        let ix = &self.table.index;
        for k in 0..ix.asks() {
            let (form, at) = ix.ask(k);
            let f = self.table.at(form);
            let (text, tail) = asked(&f.phrases[f.named() + at].1);
            let bad = |m: String| Bad { area: f.area, text: format!("{}: {m}", f.name) };
            // "{x} of {y}" would fit half of all questions
            let own = |w: &str| !w.is_empty() && !SMALL.contains(&w) && !LINKS.contains(&w);
            if !text.split(['{', '}']).step_by(2).flat_map(|t| t.split([' ', '(', ')', '|', '[', ']', '&'])).any(own) {
                return Err(bad(format!("the phrase \"{text}\" needs a word of its own")));
            }
            // Articles are read over anyway; other choices stand in round brackets
            let mut round = 0;
            if text.chars().any(|c| { round += (c == '(') as i32 - (c == ')') as i32; c == '|' && round == 0 }) {
                return Err(bad(format!("\"{text}\" has a choice outside of round brackets")));
            }
            let mut round = 0;
            if text.chars().any(|c| { round += (c == '(') as i32 - (c == ')') as i32; round > 1 }) {
                return Err(bad(format!("\"{text}\" has round brackets inside of round brackets")));
            }
            if text.split('&').any(|p| [('[', ']'), ('(', ')'), ('{', '}')].iter().any(|(a, b)| p.matches(*a).count() != p.matches(*b).count())) {
                return Err(bad(format!("a bracket in \"{text}\" is not closed before the piece ends")));
            }
            for v in wordings(text) {
                let (parts, _) = self.parts(f, &v, tail, None).map_err(|m| bad(format!("{text}: {m}")))?;
                let words = || parts.iter().filter_map(|p| if let Part::Lit(a) = p { Some(a) } else { None }).flatten();
                if words().next().is_none() || words().any(Vec::is_empty) {
                    return Err(bad(format!("an empty choice in \"{text}\", or no word of its own")));
                }
                // Whoever says this wording, whichever of the choices he takes, finds the phrase under one of his words
                let missing = |way: usize| {
                    let said: Vec<u32> = parts.iter().filter_map(|p| if let Part::Lit(a) = p { Some(&a[way % a.len()]) } else { None }).flatten().copied().collect();
                    !ix.can(k, |w| said.contains(&(w as u32))) || !said.iter().any(|w| ix.list(In::Asks, *w as usize).iter().any(|n| n == k))
                };
                if (0..parts.iter().map(|p| if let Part::Lit(a) = p { a.len() } else { 1 }).max().unwrap_or(1)).any(missing) {
                    return Err(bad(format!("\"{v}\" would not be found")));
                }
            }
        }
        Ok(())
    }
    /// One wording as words and holes, and what stands behind its arrow. A formula with a result needs none if one letter is
    /// missing. With the words of a question it is only what they can be: a choice that needs another word is left out.
    pub(crate) fn parts(&self, f: &Form, p: &str, tail: &str, there: Option<&HashMap<&str, u32>>) -> Result<(Vec<Part>, Tail), String> {
        let mut out = vec![];
        let id = |w: &str| match there {
            Some(t) => t.get(w).or_else(|| t.get(fold(w).as_str())).copied().ok_or_else(String::new),
            None => self.word(w).or_else(|| self.word(&fold(w))).ok_or_else(|| format!("the word {w} was not counted")),
        };
        let some = |v: Vec<Result<Vec<u32>, String>>| {
            let v: Vec<_> = if there.is_some() { v.into_iter().flatten().collect() } else { v.into_iter().collect::<Result<_, _>>()? };
            if v.is_empty() { Err(String::new()) } else { Ok(Part::Lit(v)) }
        };
        let mut rest = p.trim();
        while !rest.is_empty() {
            if let Some(r) = rest.strip_prefix('{') {
                let (n, r) = r.split_once('}').ok_or("a { is not closed")?;
                out.push(Part::Hole(f.holes().iter().position(|p| p.0 == n).ok_or_else(|| format!("there is no parameter {n}"))?));
                rest = r.trim_start();
            } else if let Some(r) = rest.strip_prefix('(') {
                let (n, r) = r.split_once(')').ok_or("a ( is not closed")?;
                out.push(some(n.split('|').map(|a| a.split_whitespace().map(id).collect()).collect())?);
                rest = r.trim_start();
            } else {
                let k = rest.find([' ', '{', '(']).unwrap_or(rest.len());
                // The last "and" of a list may as well be a comma
                out.push(some(if &rest[..k] == "and" { [&["and"][..], &[","], &[",", "and"]].iter().map(|v| v.iter().map(|w| id(w)).collect()).collect() } else { vec![id(&rest[..k]).map(|w| vec![w])] })?);
                rest = rest[k..].trim_start();
            }
        }
        let there = |k: usize| out.iter().any(|x| matches!(x, Part::Hole(j) if *j == k));
        if let Does::Relation(l) | Does::System(l) = &f.does {
            let mut to = Tail::default();
            for t in tail.split(", ").filter(|t| !t.is_empty()) {
                let (n, v) = t.split_once(" = ").map_or((t, None), |(n, v)| (n, Some(v)));
                let k = l.letters.iter().position(|x| x.name == n).filter(|k| !there(*k)).ok_or_else(|| format!("{n} is no letter that is left"))?;
                match v { Some(v) => to.set.push((k, unit::read(v).or_else(|| unit::exact(v)).ok_or_else(|| format!("{v} is no value"))?)), None => to.want = Some(k) }
            }
            let open: Vec<usize> = (0..l.letters.len()).filter(|k| !there(*k) && !to.set.iter().any(|s| s.0 == *k) && f.params.get(*k).is_none_or(|p| p.default.is_none())).collect();
            if matches!(f.does, Does::Relation(_)) {
                to.want = match (to.want, &open[..]) { (None, [k]) => Some(*k), (Some(w), v) if v.iter().all(|k| *k == w) => Some(w), _ => return Err("a phrase of a formula has all letters but one".into()) };
            }
            return Ok((out, to));
        }
        // The letter of a formula need not be named: "period of sin(3 t)"
        let letter = |k: usize| self.table.name(k) == "Variable" && f.params.iter().any(|p| self.table.name(p.kind) == "Formula");
        if let Some(p) = f.params.iter().enumerate().find(|(k, p)| p.default.is_none() && !letter(p.kind) && !there(*k)) {
            return Err(format!("{} is not mentioned and has no default", p.1.name));
        }
        Ok((out, Tail::default()))
    }
    /// The wordings that are looked up under one of these words; if they have to fit, only those with no other word that must be there.
    fn near(&self, words: impl Iterator<Item = u32> + Clone, fit: bool) -> Near {
        let ix = &self.table.index;
        let texts = ix.texts(In::Words);
        let there: HashMap<&str, u32> = words.clone().map(|w| (texts.get(w as usize), w)).collect();
        let ids: HashSet<usize> = there.values().map(|w| *w as usize).collect();
        let known = |w: &str| !fit || there.contains_key(w) || there.contains_key(fold(w).as_str());
        let rarity = |w: &u32| self.seen(*w);
        let mut asks: Vec<usize> = ids.iter().flat_map(|w| ix.list(In::Asks, *w).iter()).filter(|n| !fit || ix.can(*n, |w| ids.contains(&w))).collect();
        // In their own order, whatever was asked
        asks.sort();
        asks.dedup();
        let mut v = vec![];
        for (form, k) in asks.into_iter().map(|n| ix.ask(n)) {
            let f = self.table.at(form);
            let (lang, text) = &f.phrases[f.named() + k];
            let (text, tail) = asked(text);
            v.extend(orders(text).into_iter().flat_map(|t| some(&t, &known)).filter_map(|t| { let (parts, tail) = self.parts(f, &t, tail, Some(&there).filter(|_| fit)).ok()?; Some(Phrase { form, parts, tail, lang }) }));
        }
        let mut index: HashMap<u32, Vec<u32>> = HashMap::new();
        for (k, p) in v.iter().enumerate() {
            let rare = |alts: &Vec<Vec<u32>>| alts.iter().map(|a| a.iter().map(rarity).min().unwrap_or(u32::MAX)).max().unwrap_or(u32::MAX);
            let best = p.parts.iter().filter_map(|x| if let Part::Lit(a) = x { Some(a) } else { None }).min_by_key(|a| rare(a));
            for w in best.into_iter().flatten().filter_map(|a| a.iter().min_by_key(|w| rarity(w))) {
                let list = index.entry(*w).or_default();
                if list.last() != Some(&(k as u32)) {
                    list.push(k as u32);
                }
            }
        }
        Near { phrases: v, index }
    }
    /// How many wordings and words there are, and how many wordings the most common rarest word has.
    pub fn size(&self) -> (usize, usize, usize) {
        let words = self.table.index.row(In::Seen).len();
        let all = self.near(0..words as u32, false);
        (all.phrases.len(), words, all.index.values().map(Vec::len).max().unwrap_or(0))
    }
    pub(crate) fn text<'a>(&self, raw: &'a str) -> Text<'a> {
        let mut tok = tokens(raw);
        while let Some(n) = FRAMES.iter().map(|f| f.split(' ').collect::<Vec<_>>()).find(|f| tok.len() > f.len() && f.iter().zip(&tok).all(|(a, b)| *a == b.0)).map(|f| f.len()) {
            tok.drain(..n);
        }
        if tok.last().is_some_and(|t| t.0 == "please") {
            tok.pop();
        }
        let ids: Vec<Option<u32>> = tok.iter().map(|t| self.word(&t.0)).collect();
        let near = Rc::new(self.near(ids.iter().flatten().copied(), true));
        Text { raw, tok, ids, near, held: RefCell::default(), loose: Cell::new(false), crowd: RefCell::default(), lacks: RefCell::default() }
    }
    /// Everything that the whole text can mean, before anything is decided.
    fn all(&self, t: &Text) -> Vec<Reading> {
        let n = t.tok.len();
        let commas = || t.tok.iter().filter(|w| w.0 == ",").count();
        if n == 0 || n > LONGEST && (n > LISTED || 3 * commas() < n) {
            return vec![];
        }
        let mut v = self.span(t, 0, n, 0);
        v.extend(self.values(t, 0, n));
        v.extend(self.relation(t));
        // "... in km": the same question, and the answer in that unit
        for p in (1..n - 1).filter(|p| t.tok[*p].0 == "in") {
            let u = &t.raw[t.tok[p + 1].1..t.tok[n - 1].2];
            let Some(dim) = unit::unit(u).map(|u| u.dim) else { continue };
            let sub = Text { raw: t.raw, tok: t.tok[..p].to_vec(), ids: t.ids[..p].to_vec(), near: t.near.clone(), held: RefCell::default(), loose: Cell::new(false), crowd: RefCell::default(), lacks: RefCell::default() };
            let mut inner = self.span(&sub, 0, p, 0);
            inner.extend(self.relation(&sub));
            inner.extend(self.typed(self.table.kind("Quantity").unwrap_or(0), sub.slice(0, p)).map(|e| Reading::value(self.table.kind("Quantity").unwrap_or(0), e, 0)));
            for mut r in inner {
                let k = &self.table.kinds[r.gives];
                if k.name == "Quantity" || unit::unit(k.def.unit).is_some_and(|x| !k.def.unit.is_empty() && x.dim == dim) {
                    r.expr = Expr::call("ConvertTo", vec![r.expr, Expr::str(u)]);
                    r.words |= bits(p, n);
                    v.push(r);
                }
            }
        }
        // A formula with a value such as 5.0 ± 0.1 asks for the error of the result, and a kind that says how it comes about goes before
        let formula = |r: &Reading| r.form.is_some_and(|f| matches!(self.table.at(f).does, Does::Relation(_) | Does::System(_)));
        if v.is_empty() || ["±", "+-", "+/-"].iter().any(|w| t.raw.contains(w)) && v.iter().all(formula) {
            // A value by itself, if there is something to say about it. A kind that reads whole questions gives a call, and
            // the entry of its name has the cards.
            let form = |e: &Expr| e.head_name().and_then(|h| self.table.named(h).next());
            let whole: Vec<Reading> = self.table.flagged(flag::ALONE).filter_map(|k| { let e = self.typed(k, t.slice(0, n))?; Some(Reading { form: form(&e), ..Reading::value(k, e, 0) }) }).collect();
            if !whole.is_empty() { v = whole }
        }
        // One question for each of several, unless the same function takes them all at once: two groups for a t test are no
        // three tests against one number each
        let each = |r: &Reading| { let mut some = false; r.expr.visit(&mut |t| { some |= t.head_name() == Some("Each"); !some }); some };
        let whole: Vec<String> = v.iter().filter(|r| !each(r)).filter_map(|r| r.expr.head_name().map(String::from)).collect();
        // The same function, or one that is only another name for it: then the whole was meant and not its parts
        let same = |r: &Reading, w: &String| r.expr.head_name() == Some(w) || r.form.is_some_and(|f| matches!(&self.table.at(f).does, Does::Means(e) if e.get().head_name() == Some(w)));
        v.retain(|r| !each(r) || !whole.iter().any(|w| same(r, w)));
        v.into_iter().map(|mut r| { r.expr = spread(&r.expr); r }).collect()
    }
    /// A whole text that speaks for itself, such as the lines of a table: see `Entry::pasted`.
    pub fn pasted(&self, raw: &str) -> Option<Reading> {
        let t = raw.trim_matches(['\n', '\r']);
        // One line speaks for itself where it begins like data, like a formula of a sheet or with a cell: =SUM(1, 2), A1 = 3,
        // and where a name gets a table in square brackets: A = [2 1; 1 3]
        let cell = |t: &str| { let r = t.trim_start_matches(|c: char| c.is_ascii_uppercase()); let k = t.len() - r.len(); let u = r.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, ':' | 'A'..='Z')); (1..4).contains(&k) && r.starts_with(|c: char| c.is_ascii_digit()) && u.trim_start().starts_with('=') || (2..14).contains(&k) && r.starts_with('(') };
        if resistors(t) || !t.contains(['\n', '\r']) && !t.trim_start().starts_with(['{', '[', '<', '=']) && !cell(t.trim_start()) && !t.contains("= [") && !t.contains("=[") {
            return None;
        }
        let (n, e) = self.table.index.row(In::Pasted).iter().find_map(|n| Some((n, self.table.entry(n).1.pasted?(t)?)))?;
        // The entry that finds a question beside a table may pass it on to another, whose area and cards it then has
        let k = e.head_name().and_then(|h| self.table.named(h).next()).unwrap_or(self.table.index.row(In::First).at(n));
        Some(Reading { form: Some(k), ..Reading::value(self.table.at(k).gives, e, u64::MAX) })
    }
    /// Every reading before the rules, for measurements.
    pub fn candidates(&self, raw: &str) -> Vec<Reading> {
        self.all(&self.text(raw))
    }
    /// The kinds that read this whole text although their signs and names say that they cannot. There must be none: such a
    /// question would not be understood. Builds with checks look at every text that comes to [`Self::typed`].
    pub fn overlooked(&self, raw: &str) -> Vec<&'static str> {
        self.table.flagged(flag::ALONE).filter(|k| !self.table.index.may(*k, raw) && self.table.kinds[*k].def.read.is_some_and(|read| read(raw).is_some())).map(|k| self.table.name(k)).collect()
    }
    /// The readings that are left when everything has been compared, in an order that depends on nothing but them.
    pub fn read(&self, raw: &str) -> Heard {
        if let Some(r) = self.pasted(raw) {
            return Heard { readings: vec![r], settled: vec![] };
        }
        let mut t = self.text(raw);
        let mut v = self.all(&t);
        if let Some(rest) = after_how(raw).filter(|_| v.is_empty()) {
            t = self.text(rest);
            v = self.all(&t);
        }
        if v.is_empty() {
            v.extend(self.code(raw));
        }
        if v.is_empty() {
            v = contents(raw).map(|t| self.all(&self.text(&t))).unwrap_or_default();
        }
        v.sort_by_cached_key(|r| (std::cmp::Reverse(r.words.count_ones()), r.expr.to_string()));
        let mut seen = HashSet::new();
        v.retain(|r| seen.insert(r.expr.clone()));
        let words: Vec<u64> = v.iter().map(|r| r.words).collect();
        v.retain(|r| !words.iter().any(|w| w & r.words == r.words && *w != r.words));
        let mut settled = vec![];
        for s in &self.settled {
            if v.len() > 1 && t.tok.iter().any(|w| w.0 == s.word) && v.iter().any(|r| self.areas(r).contains(&s.win.as_str())) {
                let (lose, keep): (Vec<_>, Vec<_>) = v.into_iter().partition(|r| { let a = self.areas(r); a.contains(&s.lose.as_str()) && !a.contains(&s.win.as_str()) });
                settled.extend(lose.into_iter().map(|r| (r, s.why.clone())));
                v = keep;
            }
        }
        Heard { readings: v, settled }
    }
    /// A call typed as the language has it, if one of the names in it belongs to an area.
    fn code(&self, raw: &str) -> Option<Reading> {
        // `$ImportFormats` and `Today` have no brackets; "today" in small letters is a word and no name
        let constant = |n: &str| n.starts_with(|c: char| c.is_ascii_uppercase()) && self.table.form(n).is_some_and(|f| f.constant && matches!(f.does, Does::Means(..)) && f.area != quod_area::BASICS.name);
        let e = if raw.contains('[') || raw.starts_with('$') || constant(raw.trim()) { quod_expr::parse(raw).ok()? } else { return None };
        let own = |e: &Expr| {
            let (h, a) = (e.as_sym().map(|s| s.name()).filter(|s| s.starts_with('$') || constant(s)).or(e.head_name())?, e.args());
            // Numbers and formulas have these as well, and mean the area only with a domain or an option for one
            let over = |x: &Expr| x.args_of("Rule").is_some_and(|r| r[0].is_sym("Over") || r[0].is_sym("Modulus")) || x.head_name() == Some("Domain");
            if matches!(h, "Plus" | "Times" | "Power" | "Less" | "Greater" | "LessEqual" | "GreaterEqual") || quod_kernel::OVER.contains(&h) && !a.last().is_some_and(over) { return None }
            let k = if h == "SolveFor" { self.table.form(a.first()?.as_str()?).map(|f| f.name)? } else { h };
            self.table.named(k).find(|k| !matches!(self.table.at(*k).does, Does::Known) && self.table.at(*k).area != quod_area::BASICS.name)
        };
        // "Compress and Uncompress: ..." is a sentence with a call in it
        if e.any(&mut |t| ["and", "or", "of", "the", "is"].iter().any(|w| t.is_sym(w))) {
            return None;
        }
        // A layout is a call of its own name, and no form
        let layout = || self.table.kind(e.head_name()?).ok().filter(|k| self.table.kinds[*k].def.boxes.is_some()).map(|k| (None, k));
        let mut found = own(&e).map(|k| (Some(k), self.table.at(k).gives)).or_else(layout).or_else(|| self.table.misused(&e).and(self.table.kind("Any").ok()).map(|k| (None, k)));
        e.visit(&mut |t| { if found.is_none() && own(t).is_some() { found = Some((None, self.table.kind("Any").unwrap_or(0))) } found.is_none() });
        found.map(|(form, gives)| Reading { form, lang: CODE, ..Reading::value(gives, e, 0) })
    }
    /// The areas a reading speaks of: of its functions, and of the tables its things are in.
    fn areas(&self, r: &Reading) -> Vec<&'static str> {
        let mut v = vec![];
        if let Some(f) = r.form {
            v.push(self.table.at(f).area);
        }
        r.expr.visit(&mut |t| {
            if let Some(k) = t.args_of("Entity").and_then(|a| self.table.kind(a.first()?.as_str()?).ok()) {
                v.push(self.table.kinds[k].area);
            }
            true
        });
        v
    }
    /// Phrases that cover the words from `i` to `j`.
    fn span(&self, t: &Text, i: usize, j: usize, depth: usize) -> Vec<Reading> {
        if depth > DEEPEST || i >= j {
            return vec![];
        }
        if let Some(v) = t.held.borrow().get(&(usize::MAX, i, j)) {
            return v.clone();
        }
        let mut out = vec![];
        let mut done = HashSet::new();
        for w in t.ids[i..j].iter().flatten() {
            for p in t.near.index.get(w).into_iter().flatten().filter(|p| done.insert(**p)) {
                let p = &t.near.phrases[*p as usize];
                let there = |x: &Part| match x {
                    Part::Lit(a) => a.iter().any(|a| a.iter().all(|w| t.ids[i..j].contains(&Some(*w)))),
                    Part::Hole(_) => true,
                };
                if p.parts.len() <= j - i && p.parts.iter().all(there) {
                    let mut args = vec![None; self.table.at(p.form).holes().len()];
                    self.fit(t, p, 0, i, j, depth, &mut args, 0, &mut out);
                }
            }
        }
        if depth > 0 {
            t.held.borrow_mut().insert((usize::MAX, i, j), out.clone());
        }
        out
    }
    #[allow(clippy::too_many_arguments)]
    fn fit(&self, t: &Text, p: &Phrase, k: usize, i: usize, j: usize, depth: usize, args: &mut Vec<Option<Reading>>, words: u64, out: &mut Vec<Reading>) {
        let form = self.table.at(p.form);
        let Some(part) = p.parts.get(k) else {
            if i == j {
                out.extend(self.done(p.form, args, &p.tail, words, p.lang));
            }
            return;
        };
        if i >= j {
            return;
        }
        match part {
            Part::Lit(alts) => {
                // "in both 1, 2, 3 and 2, 3, 4": after a list a comma is its own and does not stand for "and", unless the
                // list has ended with its bracket
                let list = |h: usize| self.table.kind("List").is_ok_and(|l| self.table.is(form.holes()[h].1, l));
                let own = || t.tok[i].0 == "," && !t.tok[i - 1].0.ends_with(['}', ']', ')']) && matches!(p.parts[k - 1], Part::Hole(h) if list(h));
                for a in alts.iter().filter(|a| i + a.len() <= j && (k == 0 || !own()) && a.iter().enumerate().all(|(d, w)| t.ids[i + d] == Some(*w))) {
                    self.fit(t, p, k + 1, i + a.len(), j, depth, args, words | bits(i, i + a.len()), out);
                }
                // "in 24 bit colour, how many bytes": between two pieces of the wording a comma is only a breath
                if t.tok[i].0 == "," && k > 0 && matches!(p.parts[k - 1], Part::Lit(_)) && t.tok[i - 1].0 != "," {
                    self.fit(t, p, k, i + 1, j, depth, args, words, out);
                }
            }
            Part::Hole(h) => {
                let before = out.len();
                // What must still follow needs a word each
                for e in i + 1..=j - (p.parts.len() - k - 1).min(j - i) {
                    let next = match p.parts.get(k + 1) {
                        None => e == j,
                        Some(Part::Lit(a)) => a.iter().any(|a| t.ids.get(e) == Some(&Some(a[0]))) || t.tok.get(e).is_some_and(|w| SMALL.contains(&w.0.as_str())),
                        _ => true,
                    };
                    if next {
                        for r in self.hole(t, form.holes()[*h].1, i, e, depth) {
                            args[*h] = Some(r);
                            self.fit(t, p, k + 1, e, j, depth, args, words, out);
                            args[*h] = None;
                        }
                    }
                }
                // "a dozen", "the cat sat": an article that the place can take belongs to it, and is not left out as well
                if out.len() > before {
                    return;
                }
            }
        }
        // In "a, b, e" the a is a thing of the list
        if SMALL.contains(&t.tok[i].0.as_str()) && t.tok.get(i + 1).is_none_or(|n| n.0 != ",") {
            self.fit(t, p, k, i + 1, j, depth, args, words, out);
        }
    }
    /// What a wording says whose places are filled, if none is left open that needs a value.
    pub(crate) fn done(&self, number: usize, args: &[Option<Reading>], tail: &Tail, words: u64, lang: &'static str) -> Option<Reading> {
        let form = self.table.at(number);
        let inner = || args.iter().flatten();
        let read = |gives: usize, expr: Expr| Reading { form: Some(number), gives, expr, words: inner().fold(words, |w, r| w | r.words), unused: inner().flat_map(|r| r.unused.clone()).collect(), assumed: inner().flat_map(|r| r.assumed.clone()).collect(), lang };
        if let Some(e) = solved(form, args, tail) {
            return Some(read(tail.want.map_or(form.gives, |k| form.holes()[k].1), e));
        }
        let mut a: Vec<Expr> = vec![];
        for (x, q) in args.iter().zip(&form.params) {
            match (x, &q.default) {
                (Some(r), _) => a.push(r.expr.clone()),
                (None, Some(d)) => a.push(d.clone()),
                _ => a.push(self.letter(form, args)?),
            }
        }
        Some(read(form.gives, form.call(a)))
    }
    /// The letter that a formula is about: the only one, or x or t of several.
    fn letter(&self, form: &Form, args: &[Option<Reading>]) -> Option<Expr> {
        let mut v: Vec<Expr> = vec![];
        for r in args.iter().zip(&form.params).filter(|(_, p)| self.table.name(p.kind) == "Formula").filter_map(|(r, _)| r.as_ref()) {
            v.extend(r.expr.variables().into_iter().filter(|x| !v.contains(x)).collect::<Vec<_>>());
        }
        match &v[..] { [] => Some(Expr::sym("x")), [x] => Some(x.clone()), v => ["x", "t"].iter().find_map(|n| v.iter().find(|x| x.is_sym(n))).cloned() }
    }
    /// Values of a kind that the words from `i` to `j` name, write out or ask for.
    pub(crate) fn hole(&self, t: &Text, kind: usize, i: usize, j: usize, depth: usize) -> Vec<Reading> {
        if let Some(v) = t.held.borrow().get(&(kind, i, j)) {
            return v.clone();
        }
        let mut v = self.single(t, kind, i, j, depth);
        // Another kind that can stand in for this one
        for (k, how) in self.table.turns(kind) {
            let Ok(how) = quod_expr::parse(how) else { continue };
            v.extend(self.single(t, k, i, j, depth).into_iter().map(|mut r| { r.expr = crate::table::slot(&how, &r.expr); r.gives = kind; r }));
        }
        // "iron, copper and gold": the same question about each
        let cut: Vec<usize> = (i..j).filter(|k| matches!(t.tok[*k].0.as_str(), "and" | ",")).collect();
        if v.is_empty() && !cut.is_empty() {
            let mut each: Vec<Vec<Reading>> = vec![];
            let mut from = i;
            for k in cut.into_iter().chain([j]) {
                if k > from {
                    each.push(self.single(t, kind, from, k, DEEPEST));
                }
                from = k + 1;
            }
            // Every meaning of every part: "london and rome" can be several pairs, and the page shows them all
            let ways = each.iter().map(Vec::len).product::<usize>();
            if ways > MOST {
                let odd = each.iter().max_by_key(|v| v.len()).map_or(&[][..], |v| v);
                let names: Vec<_> = odd.iter().take(4).map(|r| self.table.say(&r.expr)).collect();
                t.crowd.replace(Some(format!("This can mean too many things together. One part can be {} ways: {} and others. Say which one is meant, or ask for one at a time.", odd.len(), names.join(", "))));
            }
            if each.len() > 1 && (1..=MOST).contains(&ways) {
                let mut all: Vec<Vec<&Reading>> = vec![vec![]];
                for part in &each {
                    all = all.iter().flat_map(|a| part.iter().map(|r| [&a[..], &[r]].concat())).collect();
                }
                v.extend(all.iter().map(|w| Reading::value(kind, Expr::call("Each", w.iter().map(|r| r.expr.clone()).collect()), w.iter().fold(0, |b, r| b | r.words))));
            }
        }
        if v.is_empty() && t.loose.get() && t.tok[j - 1].0 != "," {
            // What it is instead, if that is known; else only a few words are taken for a name
            let sure = |e: &Expr| { let mut ok = true; e.visit(&mut |x| { ok &= x.args_of("Expected").is_none(); ok }); ok };
            let other = self.span(t, i, j, DEEPEST).into_iter().filter(|r| sure(&r.expr)).map(|r| r.gives).min();
            if j - i < 4 || other.is_some() {
                let parts = [Expr::from(kind as i64), Expr::str(t.slice(i, j))].into_iter().chain(other.map(|k| Expr::from(k as i64)));
                v.push(Reading::value(kind, Expr::call("Expected", parts.collect()), 0));
            }
        }
        t.held.borrow_mut().insert((kind, i, j), v.clone());
        v
    }
    fn single(&self, t: &Text, kind: usize, i: usize, j: usize, depth: usize) -> Vec<Reading> {
        let kinds = &self.table.kinds;
        let all = self.table.stand(kind);
        let is = |k: usize| all.contains(&k);
        let mut v: Vec<Reading> = self.values(t, i, j).into_iter().filter(|r| is(r.gives) || kinds[kind].name == "Any").collect();
        for k in all.iter().copied() {
            let unit = kinds[kind].def.unit;
            // 25 C is a charge, but not where a temperature is wanted
            if let Some(e) = self.whole(t, k, i, j).or_else(|| self.typed(k, t.slice(i, j))).filter(|e| unit.is_empty() || self.table.fit(e, kind) == Fit::Yes).or_else(|| if unit.is_empty() || k != kind { None } else { unit::read_as(t.slice(i, j), unit) }).filter(|e| self.table.fit(e, kind) == Fit::Yes || kinds[kind].name == "Formula") {
                if !v.iter().any(|r| r.expr == e) {
                    v.push(Reading::value(k, e, 0));
                }
            }
        }
        if depth < DEEPEST {
            v.extend(self.span(t, i, j, depth + 1).into_iter().filter(|r| is(r.gives)));
        }
        v
    }
    /// The value that a text of one kind stands for. A kind that says what its texts have is not asked about others, and what
    /// it would have to look them up in need not be there: `quod_area::signs`.
    pub(crate) fn typed(&self, kind: usize, text: &str) -> Option<Expr> {
        let read = self.table.kinds[kind].def.read?;
        if self.table.index.may(kind, text) { return read(text) }
        debug_assert!(read(text).is_none(), "{} reads {text:?}, which has none of the signs and names that the kind says: docs/AREAS.md, \"Kinds\"", self.table.name(kind));
        None
    }
    /// `base64 of Hello, World!`: a kind that takes every text as it stands takes the sign at its end as well. A question
    /// mark stays with the question.
    fn whole(&self, t: &Text, kind: usize, i: usize, j: usize) -> Option<Expr> {
        let end = t.tok[j - 1].2;
        let n = t.raw[end..].len() - t.raw[end..].trim_start_matches('!').len();
        let text = &t.raw[t.tok[i].1..end + n];
        (n > 0).then(|| self.typed(kind, text)).flatten().filter(|e| e.as_str() == Some(text))
    }
    /// Rows of tables with this name.
    fn values(&self, t: &Text, i: usize, j: usize) -> Vec<Reading> {
        if i >= j {
            return vec![];
        }
        let low = t.tok[i..j].iter().map(|t| t.0.as_str()).collect::<Vec<_>>().join(" ");
        // "george w bush" is George W. Bush, and "king jr" King Jr.
        let short = |w: &str| w.len() == 1 && w.starts_with(char::is_alphabetic) || matches!(w, "jr" | "sr");
        let low = if j - i > 1 && t.tok[i..j].iter().any(|t| short(&t.0)) && self.table.tables_with(&low).is_empty() { low.split(' ').map(|w| if short(w) { format!("{w}.") } else { w.into() }).collect::<Vec<_>>().join(" ") } else { low };
        let mut out = vec![];
        for k in self.table.tables_with(&low) {
            let r = &self.table.kinds[k];
            let Some(f) = &r.facts else { continue };
            out.extend(f.named(&low).iter().map(|n| Reading::value(k, Expr::call("Entity", vec![Expr::str(r.name), Expr::str(f.rows().rows[*n][0])]), bits(i, j))));
        }
        out
    }
    /// Formulas and systems: numbers and names of letters in any order. A name without a number is what is asked for.
    pub(crate) fn relation(&self, t: &Text) -> Vec<Reading> {
        let mut tried = HashSet::new();
        t.tok.iter().flat_map(|w| self.labelled(&w.0)).filter(|r| tried.insert(*r)).filter_map(|r| self.law(t, r)).collect()
    }
    fn law(&self, t: &Text, number: usize) -> Option<Reading> {
        let form = self.table.at(number);
        let (Does::Relation(l) | Does::System(l)) = &form.does else { return None };
        let (names, labels) = (called(form), labels(form));
        let system = matches!(form.does, Does::System(_));
        let kind = |k: usize| &self.table.kinds[l.letters[k].kind];
        let at = |i: usize, w: &[String]| w.iter().enumerate().all(|(d, x)| t.tok.get(i + d).is_some_and(|y| y.0 == *x || d + 1 == w.len() && y.0.strip_suffix('s') == Some(x)));
        // A number, or as many times pi
        let bare = |i: usize| t.tok.get(i).and_then(|w| unit::exact(&t.raw[w.1..w.2])).map(|v| if t.tok.get(i + 1).is_some_and(|n| matches!(&*n.0, "pi" | "π")) { (2, Expr::call("Times", vec![v, Expr::sym("Pi")])) } else { (1, v) });
        // A number with its unit, which may be several words: 60 miles per hour. In "r=3 h=7" the h begins the next letter
        let read = |i: usize, unit: &str| (1..5).rev().filter(|n| *n == 1 || t.tok.get(i + n).is_none_or(|e| e.0 != "=")).find_map(|n| t.tok.get(i + n - 1).and_then(|e| unit::read_as(&t.raw[t.tok[i].1..e.2], unit).or_else(|| unit::read(&t.raw[t.tok[i].1..e.2]))).map(|q| (n, q)));
        let pure = |k: usize| self.table.pure(l.letters[k].kind);
        // What a kind of its own reads: 75 %
        let own = |i: usize, k: usize| (1..4).rev().find_map(|n| {
            let q = self.typed(l.letters[k].kind, &t.raw[t.tok.get(i)?.1..t.tok.get(i + n - 1)?.2])?;
            (self.table.fit(&q, l.letters[k].kind) == Fit::Yes).then_some((n, q))
        });
        // The longest: behind "bmi" stands 180 cm and not 180. Of two, that of the kind: 75 % is 3/4
        let value = |i: usize, near: Option<usize>| [bare(i), read(i, near.map_or("", |k| kind(k).def.unit)), near.filter(|k| pure(*k)).and_then(|k| own(i, k))].into_iter().flatten().max_by_key(|x| x.0);
        let (mut i, mut words, mut unused, mut there) = (0, 0, vec![], false);
        let mut asked: Vec<Vec<usize>> = vec![];
        // "The area of a circle is 50" gives the area and does not ask for it: where the name stands behind "of a", and where it ends
        let (mut of, mut thing) = (usize::MAX, usize::MAX);
        // The letters that the last name can mean, and whether a number has followed
        let mut last: Option<(Vec<usize>, bool)> = None;
        let mut given: Vec<(Option<usize>, Expr)> = vec![];
        // Where the last value ended
        let mut end = 0;
        let called = |w: &str| AFTER.iter().find(|x| x.0 == w).filter(|_| system).and_then(|x| labels.iter().find(|l| l.0.len() == 1 && l.0[0] == x.1)).map(|x| x.1.clone());
        // "how long is": what is asked for, if nothing else is
        let mut how: Option<Vec<usize>> = None;
        while i < t.tok.len() {
            let w = &t.tok[i];
            // r = 3
            let letter = l.letters.iter().position(|x| x.name == &t.raw[w.1..w.2] && t.tok.get(i + 1).is_some_and(|n| n.0 == "="));
            let name = names.iter().filter(|n| at(i, n)).map(Vec::len).max().unwrap_or(0);
            let label = labels.iter().filter(|(w, _)| at(i, w)).max_by_key(|(w, _)| w.len()).filter(|(w, _)| letter.is_none() && w.len() >= name);
            if letter.is_some() || label.is_some() || name > 0 {
                let n = if letter.is_some() { 1 } else { label.map_or(name, |x| x.0.len()) };
                there |= name == n || name > 0 && system;
                words |= bits(i, i + n);
                if let Some(v) = letter.map(|k| vec![k]).or(label.map(|x| x.1.clone())) {
                    // "4 ropes", "30 deg slope": the name behind its value, if no value follows that could be meant, as in "4 ropes 200 kg"
                    // and "14 teeth 42 teeth". A number that was waiting for a unit is given back: "pulley force with 4 ropes"
                    let apart = value(i + n, None).is_none_or(|(m, q)| !q.is_number() && v.iter().all(|k| pure(*k)) || (0..n).all(|d| t.tok.get(i + n + m + d).is_some_and(|w| w.0 == t.tok[i + d].0)));
                    let behind = given.last().filter(|_| i > 0 && end == i && letter.is_none() && apart).and_then(|(had, q)| {
                        let other = |k: &usize| had.is_none_or(|h| h != *k && q.is_number() && !pure(h)) && !given.iter().any(|g| g.0 == Some(*k));
                        v.iter().copied().find(|k| other(k) && (pure(*k) || !q.is_number()) && self.table.fit(q, l.letters[*k].kind) == Fit::Yes)
                    });
                    // 2.5 ropes are neither ropes nor newtons
                    if behind.is_none() && apart && end == i && letter.is_none() && v.iter().all(|k| pure(*k)) && given.last().is_some_and(|(had, q)| had.is_none_or(|h| !pure(h)) && q.is_number() && v.iter().all(|k| self.table.fit(q, l.letters[*k].kind) != Fit::Yes)) {
                        return None;
                    }
                    if let (Some(k), Some(g)) = (behind, given.last_mut()) {
                        if let (Some(_), Some(x)) = (g.0, last.as_mut()) {
                            x.1 = false;
                        }
                        g.0 = Some(k);
                        i += n;
                        continue;
                    }
                    asked.extend(last.take().filter(|x| !x.1).map(|x| x.0));
                    last = Some((v, false));
                } else if system {
                    if matches!(i.wrapping_sub(of), 1 | 2) { thing = i + n }
                    // In "area of a rectangle 5 by 8" the 5 is not the area
                    asked.extend(last.take().filter(|x| !x.1).map(|x| x.0));
                }
                i += n;
                continue;
            }
            let free = |v: &[usize]| v.iter().copied().find(|k| !given.iter().any(|g| g.0 == Some(*k)));
            if system && i > 0 && thing == i && matches!(&*w.0, "is" | "=" | "equals" | "measures" | "was") && value(i + 1, None).is_some() {
                last = asked.pop().map(|v| (v, false));
                thing = usize::MAX;
                i += 1;
                continue;
            }
            let near = last.as_ref().and_then(|x| free(&x.0));
            if let Some((n, q)) = value(i, near) {
                let named = near;
                let near = near.filter(|k| q.is_number() || q.contains(&Expr::sym("Pi")) || self.table.fit(&q, l.letters[*k].kind) == Fit::Yes);
                if let (Some(_), Some(x)) = (near, last.as_mut()) {
                    x.1 = true;
                }
                // "radius of a circle with area 20 cm": no area, and it must not become the radius
                if system && near.is_none() && named.is_some() && !asked.is_empty() {
                    return None;
                }
                given.push((near, q));
                i += n;
                end = i;
                continue;
            }
            // "width of a 55 inch tv" asks for the width, "with a width of 55 inch" gives it
            if w.0 == "of" && t.tok.get(i + 1).is_some_and(|n| matches!(&*n.0, "a" | "an" | "the")) {
                if last.as_ref().is_some_and(|x| !x.1) { of = i }
                asked.extend(last.take().filter(|x| !x.1).map(|x| x.0));
            }
            if let Some(n) = t.tok.get(i + 1).filter(|n| system && w.0 == "how" && AFTER.iter().any(|x| x.0 == n.0)) {
                how = called(&n.0);
                i += 1;
            } else if let Some(g) = given.last().filter(|_| i > 0 && end == i && AFTER.iter().any(|x| x.0 == w.0)).map(|g| g.0) {
                if g.is_none() {
                    let k = called(&w.0).and_then(|v| free(&v))?;
                    given.last_mut()?.0 = Some(k);
                    words |= bits(i, i + 1);
                }
            } else if system && i == 0 && matches!(&*w.0, "draw" | "sketch") {
                // The picture comes with the answer
            } else if THINGS.contains(&w.0.as_str()) {
                unused.push(w.0.clone());
            } else if ASKS.contains(&w.0.as_str()) {
                asked.extend(last.take().filter(|x| !x.1).map(|x| x.0));
            } else if !SMALL.contains(&w.0.as_str()) && !LINKS.contains(&w.0.as_str()) {
                return None;
            }
            i += 1;
        }
        asked.extend(last.filter(|x| !x.1).map(|x| x.0));
        if asked.is_empty() {
            asked.extend(how);
        }
        if !there || given.is_empty() {
            return None;
        }
        // "5 by 8": what has no name goes to the letters of the case, in their order. The page names them.
        let mut assumed = vec![];
        if system {
            // "5 by 8 cm"
            let unit = given.last().and_then(|g| g.1.args_of("Quantity")).and_then(|q| q[1].as_str()).unwrap_or("").to_string();
            let n = given.len() - 1;
            if !unit.is_empty() && given.iter().all(|g| g.0.is_none()) && given[..n].iter().all(|g| g.1.is_number()) {
                for g in &mut given[..n] {
                    assumed.push(format!("{} is taken as {} {unit}", self.table.say(&g.1), self.table.say(&g.1)));
                    g.1 = unit::quantity(g.1.clone(), &unit);
                }
            }
            let case: Vec<usize> = form.entry.case.iter().filter_map(|c| l.find(c.0)).collect();
            if given.iter().all(|g| g.0.is_none()) && given.len() <= case.len() {
                given.iter_mut().zip(case).for_each(|(g, k)| if g.1.is_number() || self.table.fit(&g.1, l.letters[k].kind) == Fit::Yes { g.0 = Some(k) });
            }
        }
        // A quantity without a name goes to the only letter that can take it, or to the first of several that are called alike.
        // A plain number may have lost its unit, so it goes to a coefficient only if that is all that is missing.
        let loose = |g: &usize| given[*g].0.is_none() && given[*g].1.is_number();
        let order: Vec<usize> = (0..given.len()).filter(|g| !loose(g)).chain((0..given.len()).filter(|g| loose(g))).collect();
        for g in order {
            if given[g].0.is_none() {
                let q = &given[g].1;
                let free = (0..l.letters.len()).filter(|k| !given.iter().any(|x| x.0 == Some(*k)) && !asked.iter().any(|a| a[..] == [*k]));
                let open: Vec<usize> = free.filter(|k| q.is_number() || self.table.fit(q, l.letters[*k].kind) == Fit::Yes).collect();
                if q.is_number() && !matches!(open[..], [k] if pure(k)) {
                    return None;
                }
                if open.is_empty() || open.iter().any(|k| l.letters[*k].words != l.letters[open[0]].words) {
                    return None;
                }
                given[g].0 = Some(open[0]);
            }
        }
        // What is missing from a number that was typed without a unit, if there is no doubt about it
        let mut plain = false;
        for (k, q) in given.iter_mut() {
            let u = kind((*k)?).def.unit;
            let d = unit::unit(u)?.dim;
            if !q.is_number() || d == unit::NONE {
                continue;
            }
            if unit::si(d) == unit::NONE || !l.law().bare && !matches!(u, "K" | "XXX") {
                assumed.push(format!("{} is taken as {} {u}", self.table.say(q), self.table.say(q)));
                *q = unit::quantity(q.clone(), u);
            } else {
                plain = true;
            }
        }
        let want: Vec<usize> = match &asked[..] { [v] => v.iter().copied().filter(|k| !given.iter().any(|g| g.0 == Some(*k))).collect(), _ => vec![] };
        let val = |k: usize| given.iter().find(|g| g.0 == Some(k)).map(|g| g.1.clone());
        let rules = Expr::list((0..l.letters.len()).filter_map(|k| Some(Expr::call("Rule", vec![Expr::str(l.letters[k].name), val(k)?]))).collect());
        if !system && (given.len() + 1 != l.letters.len() || want.len() != 1) {
            let left: Vec<String> = (0..l.letters.len() - 1).filter(|k| !want.contains(k) && !given.iter().any(|g| g.0 == Some(*k))).map(|k| l.letters[k].key.clone()).collect();
            if given.len() + 1 < l.letters.len() && !left.is_empty() && want.len() < 2 {
                t.lacks.replace(Some(format!("For the {} the {} is missing. Say it as well, with its unit.", names[0].join(" "), left.join(" and the "))));
            }
            return None;
        }
        let expr = match want[..] {
            [k] if !system && !plain && k + 1 == l.letters.len() => form.call((0..k).filter_map(val).collect()),
            [k] => Expr::call("SolveFor", vec![Expr::str(form.name), Expr::str(l.letters[k].name), rules]),
            _ => Expr::call("SolveFor", vec![Expr::str(form.name), rules]),
        };
        let gives = match want[..] { [k] => l.letters[k].kind, _ => form.gives };
        Some(Reading { form: Some(number), gives, expr, words, unused, assumed, lang: "en" })
    }
    /// The question back in the words of the table.
    pub fn echo(&self, e: &Expr) -> String {
        self.echoed(e).replace(" ,", ",")
    }
    fn echoed(&self, e: &Expr) -> String {
        if let Some([q, u]) = e.args_of("ConvertTo") {
            return format!("{} in {}", self.echo(q), u.as_str().unwrap_or(""));
        }
        // 100! has 158 digits
        if let Some(t) = e.as_int().map(|n| n.to_string()).filter(|t| t.len() > 60) {
            return format!("{}...{} ({} digits)", &t[..12], &t[t.len() - 6..], t.trim_start_matches('-').len());
        }
        if e.is_list() {
            let one = |(x, said): (&Expr, String)| if x.is_list() && !x.is_empty() { format!("{{{}}}", self.echo(x)) } else if x.as_rat().is_some() || x.as_str().is_some() { said } else { self.echo(x) };
            let v: Vec<String> = e.args().iter().zip(self.table.members(e)).map(one).collect();
            return match &v[..] {
                [] => "{}".into(),
                // "Read as" is for checking at a glance
                [first @ .., last] if first.len() > 24 => format!("{}; ...; {last} ({} in all)", first[..5].join("; "), v.len()),
                v => v.join("; "),
            };
        }
        let fits = |f: &&Form| f.prefix.len() + f.params.iter().filter(|p| !p.option).count() == e.args().len() && f.prefix[..] == e.args()[..f.prefix.len()] && e.args()[f.prefix.len()..].iter().zip(&f.params).all(|(a, p)| self.table.fit(a, p.kind) != Fit::No);
        // A colour may stay unsaid, and what the numbers are taken modulo may not
        if e.args().last().and_then(|a| a.args_of("Rule")).is_some_and(|r| ["Over", "Modulus", "Extension"].iter().any(|n| r[0].is_sym(n))) {
            return e.to_string();
        }
        let options = e.args().iter().filter(|a| a.args_of("Rule").is_some_and(|r| r[0].as_sym().is_some())).count();
        if options > 0 {
            return self.echo(&Expr::apply(e.head().clone(), e.args()[..e.args().len() - options].to_vec()));
        }
        let form = e.head_name().and_then(|h| self.table.named(h).map(|k| self.table.at(k)).find(fits));
        if let Some((f, Does::Relation(l))) = form.map(|f| (f, &f.does)) {
            let given: Vec<_> = e.args().iter().zip(&l.letters).map(|(a, x)| format!("{} {}", x.key, self.echo(a))).collect();
            return format!("{} where {}", f.entry.ask.first().map_or(f.name, |a| a.split('|').next().unwrap_or(a)), given.join(" and "));
        }
        // The first phrase that has room for everything that was said: "sunset in Lisbon on 3 May", and not without the day
        let said: Vec<String> = form.map_or(vec![], |f| e.args()[f.prefix.len()..].iter().zip(&f.params).filter(|(a, p)| p.default.as_ref() != Some(*a)).map(|(_, p)| format!("{{{}}}", p.name)).collect());
        let room = |p: &str| said.iter().filter(|n| asked(p).0.contains(n.as_str())).count();
        // "Automatic" is a default without words, so a phrase that has no place for it comes first
        let mute: Vec<String> = form.map_or(vec![], |f| e.args()[f.prefix.len()..].iter().zip(&f.params).filter(|(a, p)| self.table.kinds[p.kind].def.said.is_none() && (a.is_sym("Automatic") || a.is_sym("None") || a.as_str() == Some("none"))).map(|(_, p)| format!("{{{}}}", p.name)).collect());
        let quiet = |p: &str| mute.iter().filter(|n| !asked(p).0.contains(n.as_str())).count();
        let fullest = |f: &Form| f.phrases.iter().enumerate().filter(|p| p.1.0 == "en").rev().max_by_key(|p| (room(&p.1.1), quiet(&p.1.1))).map(|p| p.0);
        let Some((f, p)) = form.filter(|f| !matches!(f.does, Does::Relation(_) | Does::System(_))).and_then(|f| Some((f, &f.phrases[fullest(f)?].1))) else {
            // Sums and products of quantities as they were typed
            let measured = |t: &Expr| matches!(t.head_name(), Some("Quantity" | "Around"));
            if matches!(e.head_name(), Some("Plus" | "Times" | "Power")) && e.any(&mut |t| measured(t)) {
                let name = |t: &Expr| { let s = self.table.say(t); if s.contains(" ± ") { format!("({s})") } else { s } };
                return e.rebuild_with(&|t| measured(t).then(|| Expr::sym(&name(t))), &mut |t| t).to_string();
            }
            // A question that was read as a whole has no phrase. The kind that read it knows how to say it
            let of = |k: &usize| self.table.fit(e, *k) == Fit::Yes;
            let whole = form.and_then(|_| self.table.flagged(flag::ALONE).filter(|k| !self.table.has_flag(*k, flag::CARDS)).find(of)).and_then(|k| self.table.kinds[k].def.said);
            return whole.map_or_else(|| self.table.say(e), |said| said(e));
        };
        // What a kind has read is shown as one thing: "area of a triangle" and not "\"area\" of a triangle"
        let part = |k: usize, a: &Expr| {
            let kind = &self.table.kinds[f.params[k].kind].def;
            match (kind.said, a.as_str()) {
                (Some(said), _) if self.table.fit(a, f.params[k].kind) == Fit::Yes => said(a),
                (_, Some(t)) if kind.read.is_some() => t.into(),
                _ => self.echo(a),
            }
        };
        // The optional part stays: it names what was assumed
        wording(p, &f.names(), &|k| e.args().get(f.prefix.len() + k).map_or(String::new(), |a| part(k, a)))
    }
    /// The one place of a phrase that did not get what it needs, as a sentence. Unless the author asks, only where one value
    /// is wrong and the words around it say what is meant: `sure` is for the author.
    pub fn misfit(&self, raw: &str, sure: bool) -> Option<String> {
        let t = self.text(after_how(raw).unwrap_or(raw));
        t.loose.set(true);
        let n = t.tok.len();
        let places = |e: &Expr| { let mut v = vec![]; e.visit(&mut |x| { v.extend(x.args_of("Expected").map(<[Expr]>::to_vec)); true }); v };
        let all = self.span(&t, 0, n.min(LONGEST), 0);
        if let Some(m) = t.crowd.take() {
            return Some(m);
        }
        if let Some(m) = self.lacking(raw) {
            return Some(m);
        }
        let r = all.into_iter().filter(|r| places(&r.expr).len() == 1).max_by_key(|r| (r.words.count_ones(), std::cmp::Reverse(r.expr.to_string())))?;
        let p = places(&r.expr).pop()?;
        let (kind, text) = (p[0].as_i64()? as usize, p[1].as_str()?);
        if !sure && (text.contains(' ') || !text.starts_with(|c: char| c.is_ascii_digit() || c == '-') || r.words.count_ones() < 2) {
            return None;
        }
        let low = fold(text);
        let is = p.get(2).and_then(Expr::as_i64).map(|k| k as usize).or_else(|| { let t = self.table.tables_with(&low); self.table.flagged(flag::HEAD | flag::FACTS).find(|k| t.contains(k) || self.table.has_flag(*k, flag::READS) && self.typed(*k, text).is_some()) });
        // A bare number is read by many kinds, and to name one of them would be a guess
        let bare = text.bytes().all(|b| b.is_ascii_digit());
        Some(format!("This needs {}, and \"{text}\" is {}.", self.table.describe(kind), if bare { "only a number".into() } else { is.map_or("none that is known here".into(), |k| self.table.describe(k)) }))
    }
    /// A formula that was understood and needs one value more: "kinetic energy of a car at 100 km/h".
    pub fn lacking(&self, raw: &str) -> Option<String> {
        let t = self.text(after_how(raw).unwrap_or(raw));
        self.relation(&t);
        t.lacks.take()
    }
    /// The sentence of a formula that waits for its reader, if its name stands in the question: such a formula reads nothing.
    pub fn waiting(&self, raw: &str) -> Option<String> {
        let tok = tokens(raw);
        if !tok.iter().any(|t| self.knows(&t.0)) {
            return None;
        }
        let named = |w: &Vec<String>| tok.windows(w.len()).any(|t| t.iter().zip(w).all(|(t, w)| t.0 == *w));
        let off = self.table.waiting().filter(|f| matches!(f.entry.body, Body::Relation(_) | Body::System(..)));
        off.flat_map(|f| f.entry.ask.first().into_iter().flat_map(|a| choices(a)).filter(|w| named(w)).map(move |w| (w.len(), f))).max_by_key(|(n, _)| *n).map(|(_, f)| f.waits())
    }
    /// Is this a word of a phrase, a formula or a table, or one that is read over?
    pub fn knows(&self, w: &str) -> bool {
        self.word(w).is_some() || self.table.index.texts(In::Spoken).find(w).is_some() || SMALL.contains(&w) || LINKS.contains(&w) || THINGS.contains(&w) || w.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '=') || unit::unit(w).is_some() || FRAMES.iter().chain(HOW).any(|f| f.split(' ').any(|x| x == w)) || !self.table.tables_with(w).is_empty()
    }
    /// The words that no phrase and no table knows.
    pub fn odd(&self, raw: &str) -> Vec<String> {
        tokens(raw).iter().filter(|t| !self.knows(&t.0)).map(|t| raw[t.1..t.2].to_string()).collect()
    }
    /// Every word of a phrase or a formula, for finding a misspelt one.
    pub fn vocabulary(&self) -> impl Iterator<Item = &'static str> {
        self.table.index.texts(In::Words).iter().chain(self.table.index.texts(In::Spoken).iter())
    }
    /// The questions that show what the entries answer, without those that wait for a reader or for their code.
    pub fn examples(&self) -> impl Iterator<Item = &'static str> + '_ {
        let off: HashSet<*const quod_area::Entry> = self.table.waiting().map(|f| f.entry as *const _).collect();
        self.table.areas.iter().flat_map(|a| a.all()).filter(move |e| !matches!(e.body, Body::Planned) && !off.contains(&(*e as *const _))).map(|e| e.shown).filter(|q| !q.is_empty())
    }
}
impl<'a> Text<'a> {
    fn slice(&self, i: usize, j: usize) -> &'a str {
        &self.raw[self.tok[i].1..self.tok[j - 1].2]
    }
}
/// What a phrase of a formula asks for. If that is its result, the call itself does it.
fn solved(f: &Form, args: &[Option<Reading>], tail: &Tail) -> Option<Expr> {
    let (Does::Relation(l) | Does::System(l)) = &f.does else { return None };
    let value = |k: usize| tail.set.iter().find(|s| s.0 == k).map(|s| s.1.clone()).or_else(|| args[k].as_ref().map(|r| r.expr.clone())).or_else(|| f.params.get(k)?.default.clone());
    let given: Vec<(usize, Expr)> = (0..args.len()).filter(|k| Some(*k) != tail.want).filter_map(|k| Some((k, value(k)?))).collect();
    if tail.want == Some(f.params.len()) && matches!(f.does, Does::Relation(_)) {
        return Some(f.call(given.into_iter().map(|g| g.1).collect()));
    }
    let rules = Expr::list(given.into_iter().map(|(k, e)| Expr::call("Rule", vec![Expr::str(l.letters[k].name), e])).collect());
    Some(Expr::call("SolveFor", [Expr::str(f.name)].into_iter().chain(tail.want.map(|k| Expr::str(l.letters[k].name))).chain([rules]).collect()))
}
/// `f[Each[a, b]]` as `{f[a], f[b]}`; two of them pair up with nothing and stay, which the caller cannot answer.
fn spread(e: &Expr) -> Expr {
    let mut found = vec![];
    e.visit(&mut |t| { if t.head_name() == Some("Each") { found.push(t.clone()); } true });
    match &found[..] {
        [one] => Expr::list(one.args().iter().map(|a| e.subst_raw(one, a)).collect()),
        _ => e.clone(),
    }
}
