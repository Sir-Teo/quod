//! The rules of `data/scenes`: how a sentence of one kind of story is put together, and what it says as sums. The files explain
//! the signs themselves.
use crate::words::{book, verb_forms, Form};
use quod_num::Rat;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub enum Node {
    Word(Vec<String>),
    /// Every form of these verbs that can stand behind a subject
    Verb(HashSet<String>),
    Choice(Vec<Vec<Node>>, bool),
    Slot { name: String, kind: String, lax: bool },
}
#[derive(Clone, Debug)]
pub enum Expr {
    Num(Rat),
    /// A quantity, or one of many: `price[A]`
    Name(String, Option<String>),
    Bin(char, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}
#[derive(Clone, Debug)]
pub enum Act {
    /// `x = 3`: it is so. `x := x + 3`: from now on it is so
    Set(String, Option<String>, bool, Expr),
    /// Two sums that are the same
    Same(Expr, Expr),
    /// Two sides that have to be so, or this is not what the sentence says
    Test(String, Expr, Expr),
    New(String, Option<String>),
    Known(String, Option<String>),
    Differ(String, String),
    /// The first is one of the second: roses are flowers
    Kin(String, String),
    /// Whose things these are: `by A` is the owner or somebody who takes from a place, `self A` the owner and no other,
    /// `self last` the one who did the last thing
    By(bool, String),
    /// `some K`: these are among the things that are counted; `all F`: the counted things are F
    Some(String),
    All(String),
    /// `then W`: the time of what changed last, `then at W`: the question is about that time
    Then(bool, String),
    /// None of these, by the word: `never K brush ladder`
    Never(String, Vec<String>),
    /// One of these and nothing else: `just K red green blue`
    Only(String, Vec<String>),
    /// A man or a boy, or a woman or a girl
    Sex(&'static str, String),
    Assume(String),
    /// Whoever plays this part is the same all through the story
    Role(String, String),
    /// Something has changed since it was told first
    Moved(String, Option<String>),
    /// Something about the story that is no number: said now, or said before
    Mark(String),
    Marked(String),
    Without(String),
    /// Told, and nothing has changed it
    Still(String, Option<String>),
    /// Needed for nothing, and shown as that
    Aside,
}
#[derive(Clone, Debug, Default)]
pub struct Rule { pub nodes: Vec<Node>, pub acts: Vec<Act>, pub out: Vec<Expr>, pub form: String, pub line: String, pub slots: Vec<String>,
    /// A sentence without one word of each of these cannot be read by it
    pub must: Vec<HashSet<String>> }
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub say: Vec<Rule>,
    pub ask: Vec<Rule>,
    pub parts: HashMap<String, Vec<Rule>>,
    pub whole: Vec<String>,
    /// Numbers may be less than nothing here: all, or these
    pub signed: Option<Vec<String>>,
    pub names: HashMap<String, String>,
    /// What can be told and be of no use, and is shown as that
    pub loose: Vec<String>,
}

struct Lex<'a> { t: Vec<&'a str>, i: usize }
impl<'a> Lex<'a> {
    fn new(s: &'a str) -> Self {
        let mut t = vec![];
        let mut at = 0;
        let b = s.as_bytes();
        while at < s.len() {
            let c = b[at] as char;
            if c == ' ' { at += 1; continue }
            let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '\'';
            let end = if word(c) { s[at..].find(|c| !word(c)).map_or(s.len(), |k| at + k) } else if [":=", "!=", "<=", ">="].contains(&s.get(at..at + 2).unwrap_or("")) { at + 2 } else { at + c.len_utf8() };
            t.push(&s[at..end]);
            at = end;
        }
        Lex { t, i: 0 }
    }
    fn peek(&self) -> &'a str { self.t.get(self.i).copied().unwrap_or("") }
    fn next(&mut self) -> &'a str { self.i += 1; self.t.get(self.i - 1).copied().unwrap_or("") }
    fn take(&mut self, s: &str) -> bool { let y = self.peek() == s; if y { self.i += 1 } y }
    fn need(&mut self, s: &str) { assert!(self.take(s), "{s} is missing in {:?} at {}", self.t, self.i) }
    fn sum(&mut self) -> Expr {
        let mut a = self.product();
        while ["+", "-"].contains(&self.peek()) { let c = self.next().chars().next().unwrap(); let b = self.product(); a = Expr::Bin(c, a.into(), b.into()) }
        a
    }
    fn product(&mut self) -> Expr {
        let mut a = self.atom();
        while ["*", "/"].contains(&self.peek()) { let c = self.next().chars().next().unwrap(); let b = self.atom(); a = Expr::Bin(c, a.into(), b.into()) }
        a
    }
    fn atom(&mut self) -> Expr {
        if self.take("(") { let e = self.sum(); self.need(")"); return e }
        let w = self.next();
        assert!(w.starts_with(|c: char| c.is_ascii_alphanumeric()), "no quantity: {w} in {:?}", self.t);
        if w.starts_with(|c: char| c.is_ascii_digit()) { return Expr::Num(Rat::parse(w).expect("a number")) }
        if self.take("(") {
            let mut v = vec![self.sum()];
            while self.take(",") { v.push(self.sum()) }
            self.need(")");
            return Expr::Call(w.into(), v)
        }
        let of = self.index();
        Expr::Name(w.into(), of)
    }
    fn index(&mut self) -> Option<String> {
        if !self.take("[") { return None }
        // `[^K]`: the other of a pair, boys for girls
        let w = if self.take("^") { format!("^{}", self.next()) } else { self.next().to_string() };
        self.need("]");
        Some(w)
    }
}
fn act(s: &str) -> Act {
    if let Some(t) = s.strip_prefix("assume ") { return Act::Assume(t.trim().into()) }
    let mut l = Lex::new(s);
    if l.take("new") { let n = l.next().into(); return Act::New(n, l.index()) }
    if l.take("known") { let n = l.next().into(); return Act::Known(n, l.index()) }
    if l.take("moved") { let n = l.next().into(); return Act::Moved(n, l.index()) }
    if l.take("mark") { return Act::Mark(l.next().into()) }
    if l.take("without") { return Act::Without(l.next().into()) }
    if l.take("marked") { return Act::Marked(l.next().into()) }
    if l.take("still") { let n = l.next().into(); return Act::Still(n, l.index()) }
    if l.take("aside") { return Act::Aside }
    if l.take("role") { return Act::Role(l.next().into(), l.next().into()) }
    if l.take("by") { return Act::By(false, l.next().into()) }
    if l.take("self") { return Act::By(true, l.next().into()) }
    if l.take("then") { let at = l.take("at"); return Act::Then(at, l.next().into()) }
    if l.take("just") { let n = l.next().to_string(); let mut v = vec![]; while l.i < l.t.len() { v.push(l.next().to_string()) } return Act::Only(n, v) }
    if l.take("never") { let n = l.next().to_string(); let mut v = vec![]; while l.i < l.t.len() { v.push(l.next().to_string()) } return Act::Never(n, v) }
    if l.take("some") { return Act::Some(l.next().into()) }
    if l.take("all") { return Act::All(l.next().into()) }
    if l.take("male") { return Act::Sex("he", l.next().into()) }
    if l.take("female") { return Act::Sex("she", l.next().into()) }
    if l.take("kin") { return Act::Kin(l.next().into(), l.next().into()) }
    if l.take("differ") { return Act::Differ(l.next().into(), l.next().into()) }
    if l.take("test") { let a = l.sum(); let op = l.next().to_string(); return Act::Test(op, a, l.sum()) }
    let a = l.sum();
    let up = match l.next() { "=" => false, ":=" => true, x => panic!("{x} in {s}") };
    let e = l.sum();
    assert!(l.i == l.t.len(), "too much in {s}");
    match a { Expr::Name(n, of) => Act::Set(n, of, up, e), a => { assert!(!up, "only one quantity can change: {s}"); Act::Same(a, e) } }
}
/// The words of a pattern: brackets stand for themselves
fn split(p: &str) -> Vec<String> {
    let mut v = vec![];
    let mut now = String::new();
    let mut deep = 0;
    for c in p.chars() {
        if c == '{' { deep += 1 }
        if c == '}' { deep -= 1 }
        if deep == 0 && "()[]".contains(c) || c == ' ' || deep == 0 && c == '/' && now.is_empty() {
            if !now.is_empty() { v.push(std::mem::take(&mut now)) }
            if c != ' ' { v.push(c.to_string()) }
        } else { now.push(c) }
    }
    if !now.is_empty() { v.push(now) }
    v
}
type Lists = HashMap<String, String>;
fn nodes(t: &[String], i: &mut usize, end: &str, sets: &Lists) -> Vec<Vec<Node>> {
    let mut all = vec![vec![]];
    while *i < t.len() {
        let w = t[*i].as_str();
        *i += 1;
        if w == end { return all }
        let here = all.last_mut().unwrap();
        match w {
            "/" => all.push(vec![]),
            "(" => { let x = nodes(t, i, ")", sets); here.push(Node::Choice(x, true)) }
            "[" => { let x = nodes(t, i, "]", sets); here.push(Node::Choice(x, false)) }
            // "they|{K:kind}": each of them by itself
            _ if w.contains('|') && w.split('|').any(|x| x.starts_with(['<', '{'])) => here.push(Node::Choice(w.split('|').flat_map(|x| nodes(&[x.to_string()], &mut 0, "", sets)).collect(), false)),
            _ if w.starts_with('<') => {
                let p = split(sets.get(w.trim_matches(['<', '>'])).unwrap_or_else(|| panic!("no {w}")));
                let x = nodes(&p, &mut 0, "", sets);
                here.push(Node::Choice(x, false))
            }
            _ if w.starts_with('{') => {
                let (n, k) = w.trim_matches(['{', '}']).split_once(':').unwrap_or_else(|| panic!("no kind: {w}"));
                here.push(Node::Slot { name: n.into(), kind: k.trim_end_matches('?').into(), lax: k.ends_with('?') })
            }
            _ if w.starts_with('~') => {
                let mut s = HashSet::new();
                for v in w[1..].split('|') {
                    let told: Vec<&str> = v.split('/').collect();
                    let known = book().forms_of(told[0]);
                    if told.len() == 1 && !known.is_empty() { s.extend(known); continue }
                    s.extend(verb_forms(told[0], &told[1..]).into_iter().filter(|x| x.1 != Form::Ing).map(|x| x.0));
                }
                here.push(Node::Verb(s))
            }
            _ => {
                let words: Vec<&str> = w.split('|').flat_map(|x| match x.strip_prefix('@') { Some(n) => sets.get(n).unwrap_or_else(|| panic!("no {x}")).split([' ', '|']).collect(), None => vec![x] }).collect();
                assert!(!words.iter().any(|x| x.contains(['{', '<', '~'])), "only words can stand between bars: {w}");
                if words.iter().any(|x| x.contains('_')) { here.push(Node::Choice(words.iter().map(|x| x.split('_').map(|y| Node::Word(vec![y.into()])).collect()).collect(), false)) }
                else { here.push(Node::Word(words.iter().map(|x| x.to_string()).collect())) }
            }
        }
    }
    assert!(end.is_empty(), "{end} is missing: {t:?}");
    all
}
fn pattern(p: &str, sets: &Lists) -> Vec<Vec<Node>> {
    nodes(&split(p), &mut 0, "", sets)
}
fn rules(line: &str, sets: &Lists, say: bool) -> Vec<Rule> {
    let (p, rest) = line.split_once(" => ").unwrap_or_else(|| panic!("no meaning: {line}"));
    let mut r = Rule { line: line.into(), ..Rule::default() };
    let mut parts: Vec<&str> = rest.split(';').map(str::trim).filter(|x| !x.is_empty()).collect();
    if !say {
        let last = parts.pop().expect("a value");
        let (e, form) = last.split_once(" as ").unwrap_or((last, ""));
        r.form = form.trim().into();
        let mut l = Lex::new(e);
        r.out.push(l.sum());
        while l.take(",") { r.out.push(l.sum()) }
        assert!(l.i == l.t.len(), "too much in {line}");
    }
    r.acts = parts.into_iter().map(act).collect();
    pattern(p, sets).into_iter().map(|nodes| { let mut v = vec![]; slots(&nodes, &mut v); Rule { slots: v.into_iter().map(|x| x.0).collect(), must: must(&nodes), nodes, ..r.clone() } }).collect()
}
/// The words of which a pattern needs one, for every place that cannot be left out
fn must(n: &[Node]) -> Vec<HashSet<String>> {
    let first = |n: &Node| match n { Node::Word(v) => Some(v.iter().flat_map(|x| if x == "a" { vec!["a".to_string(), "an".into()] } else { vec![x.clone()] }).collect::<HashSet<_>>()), Node::Verb(v) => Some(v.clone()), _ => None };
    n.iter().filter_map(|x| match x {
        // One of these ways: whichever it is, one of its words has to be there
        Node::Choice(ways, false) => ways.iter().map(|w| w.iter().find_map(first)).collect::<Option<Vec<_>>>().map(|v| v.into_iter().flatten().collect()),
        x => first(x),
    }).collect()
}
/// The names of the slots, and those of the numbers among them
pub fn slots(n: &[Node], v: &mut Vec<(String, String)>) {
    for n in n { match n { Node::Slot { name, kind, .. } => v.push((name.clone(), kind.clone())), Node::Choice(w, _) => w.iter().for_each(|w| slots(w, v)), _ => {} } }
}
pub fn names(e: &Expr, v: &mut Vec<String>) {
    match e { Expr::Name(n, i) => { v.push(n.clone()); v.extend(i.iter().map(|i| i.trim_start_matches('^').to_string())) } Expr::Bin(_, a, b) => { names(a, v); names(b, v) } Expr::Call(_, x) => x.iter().for_each(|x| names(x, v)), Expr::Num(_) => {} }
}
/// The names a sum cannot do without: `or(a[B], l)` can be worked out when nobody was named as B
pub fn needs(e: &Expr, v: &mut Vec<String>) {
    match e { Expr::Bin(_, a, b) => { needs(a, v); needs(b, v) } Expr::Call(f, x) if f == "or" => needs(&x[x.len() - 1], v), Expr::Call(_, x) => x.iter().for_each(|x| needs(x, v)), _ => names(e, v) }
}
/// A number that a pattern takes and its meaning leaves out would be lost without a word
fn check(r: &Rule) -> Vec<String> {
    let mut all = vec![];
    slots(&r.nodes, &mut all);
    let mut used = vec![r.form.clone()];
    // "3 boxes, and each box": the name that comes twice has to be the same one
    let parts: Vec<Vec<(String, String)>> = r.nodes.iter().map(|n| { let mut v = vec![]; slots(std::slice::from_ref(n), &mut v); v }).collect();
    used.extend(all.iter().map(|x| x.0.clone()).filter(|n| parts.iter().filter(|p| p.iter().any(|x| x.0 == *n)).count() > 1));
    r.out.iter().for_each(|e| names(e, &mut used));
    for a in &r.acts { match a {
        Act::Set(n, i, _, e) => { used.push(n.clone()); used.extend(i.iter().map(|i| i.trim_start_matches('^').to_string())); names(e, &mut used) }
        Act::Same(a, b) | Act::Test(_, a, b) => { names(a, &mut used); names(b, &mut used) }
        Act::Role(_, i) => used.push(i.clone()),
        Act::New(_, i) | Act::Known(_, i) | Act::Moved(_, i) | Act::Still(_, i) => used.extend(i.clone()),
        Act::Then(_, a) | Act::Never(a, _) | Act::Only(a, _) | Act::Sex(_, a) | Act::By(_, a) | Act::Some(a) | Act::All(a) => used.push(a.clone()),
        Act::Differ(a, b) | Act::Kin(a, b) => used.extend([a.clone(), b.clone()]),
        Act::Assume(_) | Act::Aside | Act::Mark(_) | Act::Marked(_) | Act::Without(_) => {}
    } }
    all.into_iter().filter(|(n, k)| !(k == "unit" || n == "_" && ["thing", "kind", "who", "period"].contains(&k.as_str()) || used.contains(n))).map(|(n, _)| format!("{n} is lost: {}", r.line)).collect()
}
/// A scene as it stands in the table: its rules are read when a story needs them, for a story has the words of a few scenes only
pub struct Sheet {
    pub name: &'static str,
    /// One of these words is in every such story
    pub about: Vec<Vec<&'static str>>,
    /// Doubts of the great grammar that the words of this scene settle
    pub settles: Vec<&'static str>,
    /// Only for stories with a sentence that the great grammar could not read; one that it found open stays open
    pub unread: bool,
    lines: &'static str,
    made: OnceLock<Scene>,
}
impl Sheet {
    fn new(block: &'static str) -> Sheet {
        let (name, lines) = block.split_once('\n').unwrap_or((block, ""));
        let (mut about, mut settles, mut unread) = (vec![], vec![], false);
        for l in lines.lines() {
            if let Some(v) = l.strip_prefix("about ") { about.push(v.split_whitespace().collect()) }
            if let Some(v) = l.strip_prefix("settles ") { settles.push(v.trim()) }
            unread |= l == "unread";
        }
        Sheet { name: name.trim(), about, settles, unread, lines, made: OnceLock::new() }
    }
    pub fn scene(&self) -> &Scene {
        self.made.get_or_init(|| {
            let (sets, parts) = &tables().1;
            scene(self, sets.clone(), parts.clone()).0
        })
    }
}
fn scene(sheet: &Sheet, mut sets: Lists, parts: HashMap<String, Vec<Rule>>) -> (Scene, Lists) {
    let mut s = Scene { name: sheet.name.into(), parts, ..Scene::default() };
    for l in sheet.lines.lines() {
        let (k, rest) = l.split_once(' ').unwrap_or((l, ""));
        let rest = rest.trim();
        match k {
            "set" => { let (n, v) = rest.split_once(" = ").expect("a list"); sets.insert(n.trim().into(), v.trim().into()); }
            "about" | "settles" | "unread" => {}
            "whole" => s.whole.extend(rest.split_whitespace().map(String::from)),
            "loose" => s.loose.extend(rest.split_whitespace().map(String::from)),
            "signed" => s.signed = Some(rest.split_whitespace().map(String::from).collect()),
            "name" => { let (n, v) = rest.split_once(" = ").expect("a name"); s.names.insert(n.trim().into(), v.trim().into()); }
            "say" => s.say.extend(rules(rest, &sets, true)),
            "ask" => s.ask.extend(rules(rest, &sets, false)),
            _ => { let (n, r) = l.split_once(": ").unwrap_or_else(|| panic!("what is this: {l}")); s.parts.entry(n.trim().into()).or_default().extend(rules(r, &sets, false)) }
        }
    }
    // Every scene has its specimens, so the tests see each of these
    let mut lost: Vec<String> = s.names.iter().filter(|(_, v)| v.rsplit_once(" : ").is_some_and(|(_, k)| k.trim() != "any" && super::find::dims_of(k.trim()).is_none())).map(|(n, v)| format!("no kind for {n}: {v}")).collect();
    lost.extend(s.say.iter().chain(&s.ask).chain(s.parts.values().flatten()).flat_map(check));
    lost.dedup();
    assert!(lost.is_empty(), "{}", lost.join("\n"));
    (s, sets)
}
type Shared = (Lists, HashMap<String, Vec<Rule>>);
fn tables() -> &'static (Vec<Sheet>, Shared) {
    static S: OnceLock<(Vec<Sheet>, Shared)> = OnceLock::new();
    S.get_or_init(|| {
        let blocks = include_str!(concat!(env!("OUT_DIR"), "/scenes.txt")).split("\nscene ").map(|b| b.trim_start_matches("scene "));
        // What all scenes share comes first, whatever its file is called
        let (shared, rest): (Vec<&str>, Vec<&str>) = blocks.partition(|b| b.starts_with("all\n"));
        let mut common = (Lists::new(), HashMap::new());
        for b in shared { let (s, sets) = scene(&Sheet::new(b), common.0, common.1); common = (sets, s.parts) }
        (rest.into_iter().map(Sheet::new).collect(), common)
    })
}
pub fn sheets() -> &'static [Sheet] {
    &tables().0
}
