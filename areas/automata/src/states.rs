//! State machines: which states can be reached, which words lead to the end, and the smallest machine for a pattern.
use crate::tool::{done, film, rule, whole};
use quod_area::draw::Picture;
use quod_area::tables::{Column, Table};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// (from, sign, to); the sign is empty where a step needs none.
pub type Arrows = Vec<(String, String, String)>;
pub fn arrows(e: &Expr) -> Option<Arrows> {
    if !e.is_list() || !(1..=300).contains(&e.len()) { return None }
    let word = |e: &Expr| e.as_str().map(String::from).or_else(|| e.as_int().map(|n| n.to_string())).filter(|t| !t.is_empty() && t.len() < 40);
    (0..e.len()).map(|k| {
        let r = e.at(k)?;
        if let Some([a, b]) = r.args_of("Rule") { return Some((word(a)?, String::new(), word(b)?)) }
        match r.args() { [a, x, b] if r.is_list() => Some((word(a)?, x.as_str().map(String::from).or_else(|| word(x))?, word(b)?)), _ => None }
    }).collect()
}
pub fn is(e: &Expr) -> bool {
    arrows(e).is_some()
}
/// `a -> b, b -> c`, with signs `a -x-> b`, both ways `a <-> b`, and `a -> b, c` is not read: which is meant is not clear.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().replace('→', "->").replace('↔', "<->").replace(" and ", ", ");
    let name = |t: &str| Some(t.trim()).filter(|t| !t.is_empty() && t.len() < 40 && t.chars().all(|c| c.is_alphanumeric() || " _'".contains(c)) && t.split(' ').count() < 3).map(Expr::str);
    let mut v = vec![];
    for p in t.split([',', ';', '\n']).map(str::trim).filter(|p| !p.is_empty()) {
        if let Some((a, b)) = p.split_once("<->") { let (a, b) = (name(a)?, name(b)?); v.push(Expr::call("Rule", vec![a.clone(), b.clone()])); v.push(Expr::call("Rule", vec![b, a])); continue }
        // A chain a -> b -> c is two arrows
        let mut ends: Vec<(Expr, Option<Expr>)> = vec![];
        for part in p.split("->") {
            let (a, x) = match part.trim().trim_end_matches('-').split_once('-') { Some((a, x)) => (a, Some(name(x)?)), None => (part, None) };
            ends.push((name(a)?, x));
        }
        if ends.len() < 2 || ends[ends.len() - 1].1.is_some() { return None }
        for w in ends.windows(2) { v.push(match &w[0].1 { Some(x) => Expr::list(vec![w[0].0.clone(), x.clone(), w[1].0.clone()]), None => Expr::call("Rule", vec![w[0].0.clone(), w[1].0.clone()]) }) }
    }
    Some(Expr::list(v)).filter(is)
}
pub fn said(e: &Expr) -> String {
    arrows(e).unwrap_or_default().iter().map(|a| if a.1.is_empty() { format!("{} -> {}", a.0, a.2) } else { format!("{} -{}-> {}", a.0, a.1, a.2) }).collect::<Vec<_>>().join(", ")
}
fn given(cx: &Cx, e: &Expr) -> R<Arrows> {
    match arrows(e) { Some(v) => Ok(v), None => cx.refuse(No::Input, "Arrows are written as a -> b, b -> c, or with signs as {{\"a\", \"x\", \"b\"}}") }
}
fn states(v: &Arrows) -> Vec<&str> {
    let mut s: Vec<&str> = vec![];
    for a in v { for x in [&a.0, &a.2] { if !s.contains(&x.as_str()) { s.push(x) } } }
    s
}
fn state(cx: &Cx, v: &Arrows, e: &Expr) -> R<String> {
    let t = e.as_str().map_or_else(|| e.to_string(), String::from);
    let all = states(v);
    match all.iter().find(|s| **s == t).or_else(|| all.iter().find(|s| s.to_lowercase() == t.to_lowercase())) { Some(s) => Ok(s.to_string()), None => cx.refuse(No::Input, say!("There is no state {t}. The states are {all}", t, all = all.join(", "))) }
}
/// For every state that can be reached the arrow that led to it first; nearest first.
fn reach<'a>(v: &'a Arrows, from: &'a str) -> (Vec<&'a str>, BTreeMap<&'a str, usize>) {
    let (mut seen, mut by, mut next) = (vec![from], BTreeMap::new(), VecDeque::from([from]));
    while let Some(s) = next.pop_front() {
        for (k, a) in v.iter().enumerate().filter(|(_, a)| a.0 == s) { if !seen.contains(&a.2.as_str()) { seen.push(&a.2); by.insert(a.2.as_str(), k); next.push_back(&a.2) } }
    }
    (seen, by)
}
/// Can one get there? Either a way is shown, or a set of states that no arrow leaves.
pub fn can(cx: &mut Cx, a: &[Expr]) -> R {
    let v = given(cx, &a[0])?;
    let (from, to) = (state(cx, &v, &a[1])?, state(cx, &v, &a[2])?);
    let (seen, by) = reach(&v, &from);
    let yes = seen.contains(&to.as_str());
    if yes {
        let mut way = vec![];
        let mut s = to.as_str();
        while let Some(k) = by.get(s) { way.push(*k); s = &v[*k].0 }
        way.reverse();
        for k in &way { let a = &v[*k]; cx.step("FollowArrow", Expr::str(a.0.clone()), Expr::str(if a.1.is_empty() { a.2.clone() } else { format!("{} by {}", a.2, a.1) })) }
        if way.is_empty() { cx.note("It begins there") } else { cx.note(say!("A shortest way: {way}", way = std::iter::once(from.as_str()).chain(way.iter().map(|k| v[*k].2.as_str())).collect::<Vec<_>>().join(" → "))) }
    } else {
        cx.note(say!("From {from} only these can be reached: {all}. No arrow leads out of this group, so {to} never comes", from, to, all = seen.join(", ")));
    }
    done(Expr::bool(yes))
}
pub fn all(cx: &mut Cx, a: &[Expr]) -> R {
    let v = given(cx, &a[0])?;
    let from = state(cx, &v, &a[1])?;
    let r = reach(&v, &from).0;
    done(Expr::list(r.into_iter().map(Expr::str).collect()))
}
/// States on a circle. `now` is filled, `ends` have a second ring, an arrow from nowhere shows the first.
fn picture(v: &Arrows, first: Option<&str>, ends: &[&str], now: &[&str]) -> Picture {
    let s = states(v);
    let n = s.len();
    let big = if n < 3 { 1.4 } else { 0.55 * n as f64 };
    let place = |k: usize| -> [f64; 2] { let w = std::f64::consts::PI * (1.0 - 2.0 * k as f64 / n as f64); if n == 1 { [0.0, 0.0] } else { [big * w.cos(), big * w.sin()] } };
    let side = big + 1.9;
    let mut p = Picture::new([-side, side], if n == 2 { [-1.1, 1.1] } else { [-big - 1.6, big + 1.6] });
    // A text stands on its point, so it goes down by half of its height
    let low = 0.022 * side;
    let r = 0.42;
    let head = |p: Picture, at: [f64; 2], d: [f64; 2]| p.area([at, [at[0] - 0.24 * d[0] - 0.1 * d[1], at[1] - 0.24 * d[1] + 0.1 * d[0]], [at[0] - 0.24 * d[0] + 0.1 * d[1], at[1] - 0.24 * d[1] - 0.1 * d[0]]], "ink");
    // All signs between the same two states stand on one arrow
    let mut lines: Vec<(usize, usize, Vec<&str>)> = vec![];
    let at = |t: &str| s.iter().position(|x| *x == t).unwrap_or(0);
    for a in v { let (i, j) = (at(&a.0), at(&a.2)); match lines.iter_mut().find(|l| (l.0, l.1) == (i, j)) { Some(l) => l.2.push(&a.1), None => lines.push((i, j, vec![&a.1])) } }
    for (i, j, signs) in &lines {
        let (a, b) = (place(*i), place(*j));
        let text = signs.iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join(", ");
        if i == j {
            // A loop on the outside
            let l = a[0].hypot(a[1]).max(1e-9);
            let u = if n == 1 { [0.0, 1.0] } else { [a[0] / l, a[1] / l] };
            let c = [a[0] + 0.72 * u[0], a[1] + 0.72 * u[1]];
            let turn = u[1].atan2(u[0]) + std::f64::consts::PI;
            let q: Vec<[f64; 2]> = (0..=24).map(|k| { let w = turn + 0.75 + (std::f64::consts::TAU - 1.5) * k as f64 / 24.0; [c[0] + 0.42 * w.cos(), c[1] + 0.42 * w.sin()] }).collect();
            let d = [q[24][0] - q[23][0], q[24][1] - q[23][1]];
            let m = d[0].hypot(d[1]);
            p = head(p.line(q.iter().copied(), "ink", 1.3), q[24], [d[0] / m, d[1] / m]);
            if !text.is_empty() { p = p.text([c[0] + 0.72 * u[0], c[1] + 0.72 * u[1] - low], text, "ink", 0) }
            continue;
        }
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        let w = [-dy / l, dx / l];
        // Bent, so that an arrow and its way back lie apart
        let bend = 0.12 * l;
        let mid = [(a[0] + b[0]) / 2.0 + 2.0 * bend * w[0], (a[1] + b[1]) / 2.0 + 2.0 * bend * w[1]];
        let q = |t: f64| -> [f64; 2] { [0, 1].map(|k| (1.0 - t) * (1.0 - t) * a[k] + 2.0 * t * (1.0 - t) * mid[k] + t * t * b[k]) };
        let cut = (r + 0.03) / l;
        let v: Vec<[f64; 2]> = (0..=24).map(|k| q(cut + (1.0 - 2.0 * cut) * k as f64 / 24.0)).collect();
        let d = [v[24][0] - v[22][0], v[24][1] - v[22][1]];
        let m = d[0].hypot(d[1]).max(1e-9);
        let c = q(0.5);
        p = head(p.line(v.iter().copied(), "ink", 1.3), v[24], [d[0] / m, d[1] / m]);
        if !text.is_empty() { p = p.text([c[0] + 0.24 * w[0], c[1] + 0.24 * w[1] - low], text, "ink", 0) }
    }
    for (k, t) in s.iter().enumerate() {
        let a = place(k);
        if now.contains(t) { p = p.disc(a, r, "tint2") }
        p = p.circle(a, r, "ink", if now.contains(t) { 2.6 } else { 1.3 }).text([a[0], a[1] - low], *t, "ink", 0);
        if ends.contains(t) { p = p.circle(a, r - 0.08, "ink", 1.3) }
        if first == Some(t) { let l = if n == 1 { a[0] - 1.1 } else { a[0] - 1.0 }; p = head(p.line([[l, a[1]], [a[0] - r, a[1]]], "ink", 1.3), [a[0] - r, a[1]], [1.0, 0.0]) }
    }
    p
}
/// The machine, with everything marked that can be reached from one state.
pub fn drawn(cx: &mut Cx, a: &[Expr]) -> R {
    let v = given(cx, &a[0])?;
    if states(&v).len() > 24 { return cx.refuse(No::Unsupported, "A picture has at most 24 states") }
    if a[1].is_sym("None") { return done(picture(&v, None, &[], &[]).say(say!("{n} states and {m} arrows", n = states(&v).len(), m = v.len())).done()) }
    let from = state(cx, &v, &a[1])?;
    let r = reach(&v, &from).0;
    cx.note("Filled, with a thick ring: can be reached");
    done(picture(&v, Some(&from), &[], &r).say(say!("From {from} these states can be reached: {all}", from, all = r.join(", "))).done())
}

// ---------- the smallest machine for a pattern ----------
/// A pattern made of signs, `|`, `*`, `+`, `?` and brackets.
#[derive(Debug)]
enum Tree { Nothing, Sign(usize), Both(Box<Tree>, Box<Tree>), Either(Box<Tree>, Box<Tree>), Many(Box<Tree>) }
struct Reader { t: Vec<char>, k: usize, signs: Vec<char> }
impl Reader {
    fn either(&mut self, deep: usize) -> Option<Tree> {
        if deep > 40 { return None }
        let mut a = self.row(deep)?;
        while self.t.get(self.k) == Some(&'|') { self.k += 1; a = Tree::Either(Box::new(a), Box::new(self.row(deep)?)) }
        Some(a)
    }
    fn row(&mut self, deep: usize) -> Option<Tree> {
        let mut a = Tree::Nothing;
        while let Some(c) = self.t.get(self.k).copied().filter(|c| !matches!(c, '|' | ')')) {
            self.k += 1;
            let from = self.signs.len();
            let mut b = match c {
                '(' => { let b = self.either(deep + 1)?; if self.t.get(self.k) != Some(&')') { return None } self.k += 1; b }
                'ε' => Tree::Nothing,
                c if c.is_alphanumeric() => { self.signs.push(c); Tree::Sign(self.signs.len() - 1) }
                _ => return None,
            };
            while let Some(c) = self.t.get(self.k).copied().filter(|c| matches!(c, '*' | '+' | '?')) {
                self.k += 1;
                b = match c {
                    '*' => Tree::Many(Box::new(b)),
                    '?' => Tree::Either(Box::new(b), Box::new(Tree::Nothing)),
                    // a+ is a a*, with new places for the signs of the second a
                    _ => { let shift = self.signs.len() - from; let again: Vec<char> = self.signs[from..].to_vec(); self.signs.extend(again); let c = copy(&b, shift); Tree::Both(Box::new(b), Box::new(Tree::Many(Box::new(c)))) }
                };
                if self.signs.len() > 200 { return None }
            }
            a = if matches!(a, Tree::Nothing) { b } else { Tree::Both(Box::new(a), Box::new(b)) };
        }
        Some(a)
    }
}
fn copy(t: &Tree, by: usize) -> Tree {
    match t { Tree::Nothing => Tree::Nothing, Tree::Sign(k) => Tree::Sign(k + by), Tree::Both(a, b) => Tree::Both(Box::new(copy(a, by)), Box::new(copy(b, by))), Tree::Either(a, b) => Tree::Either(Box::new(copy(a, by)), Box::new(copy(b, by))), Tree::Many(a) => Tree::Many(Box::new(copy(a, by))) }
}
/// Can it be empty; the signs it can begin and end with. `after` collects what may follow what.
fn joined(t: &Tree, after: &mut BTreeSet<(usize, usize)>) -> (bool, BTreeSet<usize>, BTreeSet<usize>) {
    match t {
        Tree::Nothing => (true, BTreeSet::new(), BTreeSet::new()),
        Tree::Sign(k) => (false, [*k].into(), [*k].into()),
        Tree::Either(a, b) => { let (a, b) = (joined(a, after), joined(b, after)); (a.0 || b.0, &a.1 | &b.1, &a.2 | &b.2) }
        Tree::Both(a, b) => {
            let (a, b) = (joined(a, after), joined(b, after));
            for x in &a.2 { for y in &b.1 { after.insert((*x, *y)); } }
            (a.0 && b.0, if a.0 { &a.1 | &b.1 } else { a.1.clone() }, if b.0 { &a.2 | &b.2 } else { b.2.clone() })
        }
        Tree::Many(a) => { let a = joined(a, after); for x in &a.2 { for y in &a.1 { after.insert((*x, *y)); } } (true, a.1, a.2) }
    }
}
/// Every state has a next one for every sign; state 0 is the first.
#[derive(Clone, Debug, PartialEq)]
pub struct Automaton { pub signs: Vec<char>, pub next: Vec<Vec<usize>>, pub good: Vec<bool> }
/// The smallest machine: of a pattern; of `not` and a pattern, all other words of its signs; of `binary multiples of 6`.
pub fn smallest(t: &str, more: &[char]) -> Option<Automaton> {
    if let Some(t) = t.strip_prefix("not ") {
        let mut a = smallest(t, more)?;
        a.good.iter_mut().for_each(|g| *g = !*g);
        return Some(least(a.signs, &a.next, &a.good));
    }
    if let Some(n) = t.strip_prefix("binary multiples of ") {
        let n: usize = n.trim().parse().ok().filter(|n| (1..=200).contains(n))?;
        // The state is what is left over. One more sign doubles it and adds the sign; any other sign leads out
        let mut signs: Vec<char> = "01".chars().chain(more.iter().copied()).collect();
        signs.sort_unstable();
        signs.dedup();
        let step = |k: usize| signs.iter().map(|c| c.to_digit(2).filter(|_| k < n).map_or(n, |d| (2 * k + d as usize) % n)).collect();
        return Some(least(signs.clone(), &(0..=n).map(step).collect::<Vec<Vec<usize>>>(), &(0..=n).map(|k| k == 0).collect::<Vec<_>>()));
    }
    let mut r = Reader { t: t.chars().filter(|c| !c.is_whitespace()).collect(), k: 0, signs: vec![] };
    let tree = r.either(0)?;
    if r.k < r.t.len() { return None }
    let mut signs: Vec<char> = r.signs.iter().chain(more).copied().collect();
    signs.sort_unstable();
    signs.dedup();
    if signs.is_empty() { return None }
    let mut after = BTreeSet::new();
    let (empty, first, last) = joined(&tree, &mut after);
    // States are sets of places in the pattern: those that may have been read last. The beginning is a place of its own
    let begin = r.signs.len();
    let mut sets: Vec<BTreeSet<usize>> = vec![[begin].into()];
    let mut next: Vec<Vec<usize>> = vec![];
    while next.len() < sets.len() {
        let s = sets[next.len()].clone();
        next.push(signs.iter().map(|c| {
            let to: BTreeSet<usize> = s.iter().flat_map(|k| if *k == begin { first.iter().copied().collect::<Vec<_>>() } else { after.range((*k, 0)..(*k + 1, 0)).map(|p| p.1).collect() }).filter(|k| r.signs[*k] == *c).collect();
            sets.iter().position(|x| *x == to).unwrap_or_else(|| { sets.push(to); sets.len() - 1 })
        }).collect());
        if sets.len() > 300 { return None }
    }
    let good: Vec<bool> = sets.iter().map(|s| s.iter().any(|k| if *k == begin { empty } else { last.contains(k) })).collect();
    Some(least(signs, &next, &good))
}
/// States that no word tells apart become one, those that are never reached go.
fn least(signs: Vec<char>, next: &[Vec<usize>], good: &[bool]) -> Automaton {
    let mut class: Vec<usize> = good.iter().map(|g| usize::from(*g)).collect();
    loop {
        let mut kinds: Vec<(usize, Vec<usize>)> = vec![];
        let new: Vec<usize> = (0..next.len()).map(|k| { let kind = (class[k], next[k].iter().map(|j| class[*j]).collect::<Vec<_>>()); kinds.iter().position(|x| *x == kind).unwrap_or_else(|| { kinds.push(kind); kinds.len() - 1 }) }).collect();
        let same = new.iter().max() == class.iter().max() && new.iter().collect::<BTreeSet<_>>().len() == class.iter().collect::<BTreeSet<_>>().len();
        class = new;
        if same { break }
    }
    // Numbered as they are met, the first one 0
    let mut order = vec![class[0]];
    let mut k = 0;
    let of = |c: usize| class.iter().position(|x| *x == c).unwrap_or(0);
    while k < order.len() { for j in &next[of(order[k])] { if !order.contains(&class[*j]) { order.push(class[*j]) } } k += 1 }
    // The state from which no word fits any more goes to the end
    if let Some(k) = (1..order.len()).find(|k| { let s = of(order[*k]); !good[s] && next[s].iter().all(|j| class[*j] == order[*k]) }) { let c = order.remove(k); order.push(c) }
    let number = |c: usize| order.iter().position(|x| *x == c).unwrap_or(0);
    Automaton { next: order.iter().map(|c| next[of(*c)].iter().map(|j| number(class[*j])).collect()).collect(), good: order.iter().map(|c| good[of(*c)]).collect(), signs }
}
impl Automaton {
    /// The state from which nothing leads to the end any more.
    pub fn lost(&self) -> Option<usize> {
        (0..self.next.len()).find(|k| !self.good[*k] && self.next[*k].iter().all(|j| j == k))
    }
    fn arrows(&self) -> Arrows {
        let lost = self.lost();
        self.next.iter().enumerate().flat_map(|(k, r)| r.iter().zip(&self.signs).filter(move |(j, _)| Some(k) != lost && Some(**j) != lost).map(move |(j, c)| (k.to_string(), c.to_string(), j.to_string()))).collect()
    }
}
pub fn is_pattern(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.len() < 120 && smallest(t, &[]).is_some())
}
pub fn read_pattern(t: &str) -> Option<Expr> {
    // "strings ending in 01": these words are no pattern themselves
    let w: Vec<&str> = t.trim().split(' ').collect();
    if w.len() > 1 {
        let of = |x: &str| if x.bytes().all(|b| matches!(b, b'0' | b'1')) { Some("(0|1)*") } else if x.bytes().all(|b| matches!(b, b'a' | b'b')) { Some("(a|b)*") } else { None };
        let w: Vec<&str> = w.into_iter().filter(|x| !matches!(*x, "all" | "the" | "binary" | "bit" | "that" | "which" | "are" | "exactly")).collect();
        if let ["strings" | "words", "of" | "with", what @ ("even" | "odd"), "length", ref rest @ ..] = w[..] {
            // Over {0,1}, unless the letters a and b are named
            let one = match *rest { [] => "(0|1)", ["over", ref x @ ..] => match x.concat().replace(['{', '}', ','], "").as_str() { "01" => "(0|1)", "ab" => "(a|b)", _ => return None }, _ => return None };
            return Some(Expr::str(&if what == "even" { format!("({one}{one})*") } else { format!("{one}({one}{one})*") }));
        }
        if let ["strings" | "words" | "numbers" | "multiples", "divisible" | "of", .., n] = w[..] { return Some(Expr::str(&format!("binary multiples of {n}"))).filter(is_pattern) }
        let last = *w.last()?;
        // "an even number of 1s": pairs of them, and anything else between
        if let ["strings" | "words" | "numbers", "with" | "having" | "containing" | "contain" | "have", "an" | "a", what @ ("even" | "odd"), "number", "of", x] = w[..] {
            let x = x.trim_end_matches('s').trim_end_matches(['\'', '’']);
            let o = match x { "0" | "zeroe" | "zero" => ('0', '1'), "1" | "one" => ('1', '0'), "a" => ('a', 'b'), "b" => ('b', 'a'), _ => return None };
            let (x, o) = o;
            return Some(Expr::str(&if what == "even" { format!("({o}|{x}{o}*{x})*") } else { format!("({o}|{x}{o}*{x})*{x}{o}*") }));
        }
        let any = of(last)?;
        return match w[..] {
            ["strings" | "words" | "numbers", "not" | "never", "containing" | "contain", x] | ["strings" | "words" | "numbers", "without", x] | ["strings" | "words" | "numbers", "do", "not", "contain", x] => Some(Expr::str(&format!("not {any}{x}{any}"))),
            ["strings" | "words" | "numbers", "not", "ending", "in" | "with", x] => Some(Expr::str(&format!("not {any}{x}"))),
            ["strings" | "words" | "numbers", "ending" | "end", "in" | "with", x] => Some(Expr::str(&format!("{any}{x}"))),
            ["strings" | "words" | "numbers", "beginning" | "begin" | "starting" | "start", "with" | "in", x] => Some(Expr::str(&format!("{x}{any}"))),
            ["strings" | "words" | "numbers", "containing" | "contain" | "with", x] => Some(Expr::str(&format!("{any}{x}{any}"))),
            _ => None,
        };
    }
    Some(Expr::str(t.trim().trim_matches(['/', '"', '^', '$']))).filter(is_pattern)
}
fn pattern(cx: &Cx, e: &Expr) -> R<Automaton> {
    cx.spend(3_000_000)?;
    match e.as_str().and_then(|t| smallest(t, &[])) { Some(a) => Ok(a), None => cx.refuse(No::Input, "A pattern is made of letters and digits, ( ), | for or, * for any number of times, + for at least once and ? for perhaps. Machines with more than 300 states are too large here") }
}
fn shown(cx: &mut Cx, a: &Automaton, now: &[&str], said: impl Into<quod_area::Say>) -> R {
    let mut v = a.arrows();
    // A machine without any arrow still has its first state
    if v.is_empty() { v = a.signs.iter().map(|c| ("0".into(), c.to_string(), "0".into())).collect() }
    if states(&v).len() > 24 { return cx.refuse(No::Unsupported, "A picture has at most 24 states. The table shows them all") }
    let ends: Vec<String> = (0..a.good.len()).filter(|k| a.good[*k]).map(|k| k.to_string()).collect();
    done(picture(&v, Some("0"), &ends.iter().map(String::as_str).collect::<Vec<_>>(), now).say(said).done())
}
pub fn machine(cx: &mut Cx, a: &[Expr]) -> R {
    let m = pattern(cx, &a[0])?;
    let n = m.next.len() - usize::from(m.lost().is_some());
    cx.note("It begins in state 0 and reads one sign after the other. A word fits if it ends in a state with two rings");
    if m.lost().is_some() { cx.note("Where there is no arrow for a sign, the word does not fit. Books that want an arrow for every sign count one state more") }
    if a[0].as_str().is_some_and(|t| t.starts_with("binary")) { cx.note("The first sign is the highest one. Zeros in front are allowed, and the empty word counts as 0") }
    let ends = (0..m.good.len()).filter(|k| m.good[*k]).map(|k| k.to_string()).collect::<Vec<_>>().join(", ");
    shown(cx, &m, &[], say!("The smallest machine for {t} has {n} states. It begins in 0 and ends in {ends}", t = a[0], n, ends))
}
pub fn size(cx: &mut Cx, a: &[Expr]) -> R {
    let m = pattern(cx, &a[0])?;
    let n = m.next.len();
    if m.lost().is_some() { cx.note(say!("One of them is the state for words that cannot fit any more. The picture leaves it out and has {n}", n = n - 1)) }
    done(Expr::from(n as i64))
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let m = pattern(cx, &a[0])?;
    let lost = m.lost();
    let own = |k: usize| if Some(k) == lost { Expr::str("lost") } else { Expr::str(k.to_string()) };
    let mut c = vec![Column::of(cx, "state", &Expr::list((0..m.next.len()).map(own).collect()))?];
    for (j, s) in m.signs.iter().enumerate() { c.push(Column::of(cx, &format!("reads {s}"), &Expr::list(m.next.iter().map(|r| own(r[j])).collect()))?) }
    c.push(Column::of(cx, "word may end here", &Expr::list(m.good.iter().map(|g| Expr::str(if *g { "yes" } else { "no" })).collect()))?);
    let e = Table::new(c).expr(cx)?;
    done(e)
}
fn word(cx: &Cx, e: &Expr) -> R<Vec<char>> {
    let t = e.as_str().map_or_else(|| e.to_string(), String::from);
    if t.chars().count() > 200 { return cx.refuse(No::Unsupported, "At most 200 signs, please") }
    Ok(t.chars().collect())
}
/// Does a word fit? State by state.
pub fn fits(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, w) = (pattern(cx, &a[0])?, word(cx, &a[1])?);
    let mut s = 0;
    for c in &w {
        let Some(j) = m.signs.iter().position(|x| x == c) else { cx.note(say!("The pattern has no {c}", c = c.to_string())); return done(Expr::bool(false)) };
        let to = m.next[s][j];
        cx.step("ReadSign", Expr::str(format!("state {s} reads {c}")), Expr::str(if Some(to) == m.lost() { "no way on".into() } else { format!("state {to}") }));
        s = to;
        if Some(to) == m.lost() { break }
    }
    done(Expr::bool(m.good[s]))
}
pub fn play(cx: &mut Cx, a: &[Expr]) -> R {
    pattern(cx, &a[0])?;
    let w = word(cx, &a[1])?;
    film(cx, Expr::call("MachineAt", vec![a[0].clone(), a[1].clone(), Expr::sym("k")]), "k", "signs read", (0, w.len().max(1) as i64), vec![])
}
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, w) = (pattern(cx, &a[0])?, word(cx, &a[1])?);
    let k = whole(cx, &a[2], 0, 200, "How many signs are read")? as usize;
    let k = k.min(w.len());
    let s = w[..k].iter().try_fold(0usize, |s, c| m.signs.iter().position(|x| x == c).map(|j| m.next[s][j])).filter(|s| Some(*s) != m.lost());
    let (now, left): (String, String) = (w[..k].iter().collect(), w[k..].iter().collect());
    let name = s.map(|s| s.to_string());
    let more = match s { None => "no state is left, the word does not fit", Some(s) if k == w.len() => if m.good[s] { "the word is over, and it fits" } else { "the word is over too early, it does not fit" }, _ => "it goes on" };
    cx.note(say!("Read: {now}. Still to come: {left}. Now {more}", now = if now.is_empty() { "nothing".into() } else { now }, left = if left.is_empty() { "nothing".into() } else { left }, more));
    shown(cx, &m, &name.iter().map(String::as_str).collect::<Vec<_>>(), say!("After {k} signs: state {s}, {more}", k, s = name.clone().unwrap_or("none".into()), more))
}
/// Languages that no machine with so many states can tell: (names, how it is said, a beginning, its end). The beginning with k
/// signs and the end with m of them make a word of the language only if k is m, so any two beginnings need states of their own.
/// Wikipedia, "Regular language" and "Pumping lemma for regular languages", read on 28 December 2026, name all four.
type Lang = (&'static str, &'static str, fn(usize, usize) -> String);
pub const ENDLESS: &[Lang] = &[
    ("a^n b^n|a^nb^n|anbn|{a^n b^n}|0^n 1^n|0^n1^n", "a^k with b^m behind it", |k, m| "a".repeat(k) + &"b".repeat(m)),
    ("palindromes|all palindromes|palindrome", "a^k b with a^m behind it", |k, m| "a".repeat(k) + "b" + &"a".repeat(m)),
    ("as many a as b|equal number of a and b|words with as many a as b|strings with as many a as b|strings with equal number of a and b|strings with the same number of a and b|words with the same number of a and b", "a^k with b^m behind it", |k, m| "a".repeat(k) + &"b".repeat(m)),
    ("balanced brackets|balanced parentheses|matching brackets|nested brackets|well formed brackets", "k opening brackets with m closing ones behind them", |k, m| "(".repeat(k) + &")".repeat(m)),
];
fn language(t: &str) -> Option<(&'static Lang, &'static str)> {
    crate::tool::named(ENDLESS, |l| l.0, t)
}
pub fn languages(f: &mut dyn FnMut(&str)) {
    for l in ENDLESS { l.0.split('|').for_each(&mut *f) }
}
pub fn is_language(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| language(t).is_some()) || is_pattern(e)
}
pub fn read_language(t: &str) -> Option<Expr> {
    if let Some((_, n)) = language(t) { return Some(Expr::str(n)) }
    // A single word such as "zebra" is no language to anybody
    read_pattern(t).filter(|e| e.as_str().is_some_and(|t| t.contains(['(', '*', '+', '|', ' '])))
}
/// Is there a machine with so many states that accepts just these words?
pub fn regular(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some((l, _)) = a[0].as_str().and_then(language) {
        cx.note(say!("Take {what}. It is in the language only if k = m. So after two beginnings of different length the same end must give different answers, and a machine has to be in different states. There are endlessly many beginnings, and it has only so many states", what = l.1));
        cx.note("A machine with a stack can tell these words, a machine with states alone cannot");
        return done(Expr::bool(false));
    }
    let m = pattern(cx, &a[0])?;
    cx.note(say!("A machine with {n} states tells these words from all others", n = m.next.len()));
    done(Expr::bool(true))
}
/// Do two patterns fit the same words? If not, a shortest word tells them apart.
pub fn same(cx: &mut Cx, a: &[Expr]) -> R {
    let (one, two) = (pattern(cx, &a[0])?, pattern(cx, &a[1])?);
    let all: Vec<char> = one.signs.iter().chain(&two.signs).copied().collect();
    let (Some(x), Some(y)) = (a[0].as_str().and_then(|t| smallest(t, &all)), a[1].as_str().and_then(|t| smallest(t, &all))) else { return cx.refuse(No::Unsupported, "Together these are too large here") };
    let mut seen = vec![(0, 0)];
    let mut next = VecDeque::from([((0, 0), String::new())]);
    while let Some(((p, q), w)) = next.pop_front() {
        if x.good[p] != y.good[q] {
            cx.note(say!("{w} fits only {t}", w = if w.is_empty() { "The empty word".into() } else { format!("The word {w}") }, t = if x.good[p] { &a[0] } else { &a[1] }));
            return done(Expr::bool(false));
        }
        for (j, c) in x.signs.iter().enumerate() { let to = (x.next[p][j], y.next[q][j]); if !seen.contains(&to) { cx.spend(10 * seen.len() as u64)?; seen.push(to); next.push_back((to, format!("{w}{c}"))) } }
    }
    cx.note(say!("Both have the same smallest machine, with {n} states. So they fit the same words, however long these are", n = x.next.len()));
    done(Expr::bool(true))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let v = given(cx, &a[0])?;
    let s = states(&v);
    let ends: Vec<&str> = s.iter().filter(|x| !v.iter().any(|a| a.0 == **x)).copied().collect();
    done(Expr::list(vec![rule("states", Expr::from(s.len() as i64)), rule("arrows", Expr::from(v.len() as i64)), rule("states without a way out", Expr::list(ends.into_iter().map(Expr::str).collect()))]))
}
