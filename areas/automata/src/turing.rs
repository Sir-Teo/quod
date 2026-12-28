//! Turing machines: a tape without ends, a head that reads one sign at a time, and rules.
use crate::tool::{cells, done, film, named, rule, whole};
use quod_area::draw::Picture;
use quod_area::tables::{Column, Table};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// (state, sign that is read) -> (sign that is written, -1, 0 or 1, next state). A state without a rule stops.
pub struct Machine { rules: Vec<(String, char, char, i8, String)>, pub blank: char }
/// The busy beavers for 2, 3, 4 and 5 states are the tables of the article "Busy beaver" of Wikipedia, read on 27 December
/// 2026; the others are written for this program.
pub const NAMED: &[(&str, &str, &str, &str)] = &[
    ("busy beaver 1|1 state busy beaver", "1RH---", "", "The best with one state: one 1 in one step"),
    ("busy beaver 2|busy beaver|2 state busy beaver", "1RB1LB_1LA1RH", "", "The best with two states: four 1s in 6 steps"),
    ("busy beaver 3|3 state busy beaver", "1RB1RH_0RC1RB_1LC1LA", "", "The best with three states: six 1s, in 14 steps. Another machine with three states runs for 21 steps but writes only five"),
    ("busy beaver 4|4 state busy beaver", "1RB1LB_1LA0LC_1RH1LD_1RD0RA", "", "The best with four states: thirteen 1s in 107 steps"),
    ("busy beaver 5|5 state busy beaver", "1RB1LC_1RC1RB_1RD0LE_1LA1LD_1RH0LA", "", "The best with five states: 4098 ones in 47,176,870 steps. It was found in 1989, and only in 2024 proved to be the best"),
    ("binary increment|binary counter|add one|increment|adding one|adds one|that adds one", "go 0 -> 0 R go; go 1 -> 1 R go; go _ -> _ L add; add 1 -> 0 L add; add 0 -> 1 S H; add _ -> 1 S H", "1011", "It goes to the end of the number and adds 1 there, carrying to the left"),
    ("unary addition|addition|add|adds two numbers|that adds two numbers|adding two numbers", "a 1 -> 1 R a; a + -> 1 R b; b 1 -> 1 R b; b _ -> _ L c; c 1 -> _ S H", "111+11", "It joins two rows of 1s and takes one 1 away at the end"),
    ("palindrome|palindromes|palindrome checker|checks palindromes|that checks palindromes|that recognizes palindromes", "s 0 -> _ R a0; s 1 -> _ R a1; s _ -> Y S H; a0 0 -> 0 R a0; a0 1 -> 1 R a0; a0 _ -> _ L b0; a1 0 -> 0 R a1; a1 1 -> 1 R a1; a1 _ -> _ L b1; b0 0 -> _ L back; b0 1 -> N S H; b0 _ -> Y S H; b1 1 -> _ L back; b1 0 -> N S H; b1 _ -> Y S H; back 0 -> 0 L back; back 1 -> 1 L back; back _ -> _ R s", "10101", "It compares the first sign with the last one and rubs both out, until nothing is left. Y stands for yes, N for no"),
];
fn name(m: &(&'static str, &'static str, &'static str, &'static str)) -> &'static str {
    m.0
}
pub fn names(f: &mut dyn FnMut(&str)) {
    NAMED.iter().flat_map(|m| m.0.split('|')).for_each(f);
}
/// `1RB1LB_1LA1RH`, or rules such as `A 0 -> 1 R B`, one behind the other.
pub fn machine(t: &str) -> Option<Machine> {
    let t = named(NAMED, name, t).map_or(t, |m| m.0.1).trim();
    let mut rules = vec![];
    if t.contains("->") {
        for r in t.split([';', '\n']).map(str::trim).filter(|r| !r.is_empty()) {
            let (a, b) = r.split_once("->")?;
            let (a, b): (Vec<&str>, Vec<&str>) = (a.split([' ', ',']).filter(|w| !w.is_empty()).collect(), b.split([' ', ',']).filter(|w| !w.is_empty()).collect());
            let one = |w: &str| { let mut c = w.chars(); c.next().filter(|_| c.next().is_none()) };
            let ([s, x], [y, m, n]) = (&a[..], &b[..]) else { return None };
            rules.push((s.to_string(), one(x)?, one(y)?, match m.to_uppercase().as_str() { "R" => 1, "L" => -1, "S" | "N" => 0, _ => return None }, n.to_string()));
        }
    } else {
        for (k, s) in t.split(['_', ' ']).filter(|s| !s.is_empty()).enumerate() {
            if s.len() != 6 || !s.is_ascii() || k > 25 { return None }
            for j in 0..2 {
                let b = &s.as_bytes()[3 * j..3 * j + 3];
                if b == b"---" { continue }
                let (y, m, n) = (b[0] as char, b[1], b[2] as char);
                if !matches!(y, '0' | '1') || !matches!(m, b'L' | b'R') || !n.is_ascii_uppercase() { return None }
                rules.push((((b'A' + k as u8) as char).to_string(), if j == 0 { '0' } else { '1' }, y, if m == b'R' { 1 } else { -1 }, if n == 'Z' { "H".into() } else { n.to_string() }));
            }
        }
    }
    // Two rules for the same case would let it do two things at once
    if rules.is_empty() || rules.len() > 200 || (1..rules.len()).any(|k| rules[..k].iter().any(|r| (&r.0, r.1) == (&rules[k].0, rules[k].1))) { return None }
    let blank = if rules.iter().any(|r| r.1 == '_' || r.2 == '_') { '_' } else { '0' };
    Some(Machine { rules, blank })
}
pub fn read(t: &str) -> Option<Expr> {
    match named(NAMED, name, t) { Some((_, n)) => Some(Expr::str(n)), None => machine(t).map(|_| Expr::str(t.trim())) }
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| machine(t).is_some())
}
/// Tape, place of the head, state. Signs and states are numbers, so that millions of steps take no time.
pub struct Run<'m> { m: &'m Machine, signs: Vec<char>, states: Vec<&'m str>, next: Vec<Option<(u8, i8, u8)>>, pub tape: Vec<u8>, pub zero: usize, pub head: usize, state: u8, pub steps: u64, pub over: bool, /// Why it never stops, if that was seen.
    pub never: Option<&'static str> }
impl<'m> Run<'m> {
    pub fn new(m: &'m Machine, tape: &str) -> Run<'m> {
        let mut signs = vec![m.blank];
        let mut sign = |c: char| { if !signs.contains(&c) { signs.push(c) } signs.iter().position(|x| *x == c).unwrap_or(0) as u8 };
        let start: Vec<u8> = tape.chars().map(&mut sign).collect();
        for r in &m.rules { sign(r.1); sign(r.2); }
        let mut states: Vec<&str> = vec![];
        for r in &m.rules { for s in [&r.0, &r.4] { if !states.contains(&s.as_str()) { states.push(s) } } }
        states.sort_by_key(|s| *s != m.rules[0].0);
        let mut next = vec![None; signs.len() * states.len()];
        let place = |s: &str| states.iter().position(|x| *x == s).unwrap_or(0);
        let code = |c: char| signs.iter().position(|x| *x == c).unwrap_or(0);
        for r in &m.rules { next[place(&r.0) * signs.len() + code(r.1)] = Some((code(r.2) as u8, r.3, place(&r.4) as u8)) }
        Run { m, next, tape: if start.is_empty() { vec![0] } else { start }, zero: 0, head: 0, state: 0, steps: 0, over: false, never: None, signs, states }
    }
    fn case(&self) -> Option<(u8, i8, u8)> {
        self.next[self.state as usize * self.signs.len() + self.tape[self.head] as usize]
    }
    /// At most so many steps more.
    pub fn go(&mut self, most: u64) {
        for _ in 0..most {
            let Some((c, way, s)) = self.case() else { self.over = true; return };
            self.tape[self.head] = c;
            self.state = s;
            self.steps += 1;
            if way > 0 { self.head += 1; if self.head == self.tape.len() { self.tape.push(0) } }
            // Room on the left is made in large pieces
            if way < 0 { if self.head == 0 { let more = self.tape.len().max(16); self.tape.splice(0..0, std::iter::repeat_n(0, more)); self.zero += more; self.head += more } self.head -= 1 }
        }
        self.over = self.case().is_none();
    }
    /// Some steps with an eye on what repeats itself. Two things settle that it never stops: tape, head and state are as they
    /// were; or it comes to a new end of the tape in a state in which it was at an earlier end, and in between it never went back
    /// behind that end, so it did not see what lies there.
    pub fn watched(&mut self, most: u64) {
        let first = self.tape.len() as i64;
        let mut seen: Vec<(Vec<u8>, usize, usize, u8)> = vec![];
        // For either side: place, state, and how far back it went since
        let mut ends: [Vec<(i64, u8, i64)>; 2] = [vec![], vec![]];
        while !self.over && self.steps < most {
            let at = self.head as i64 - self.zero as i64;
            let now = (self.tape.clone(), self.head, self.zero, self.state);
            if seen.contains(&now) { self.never = Some("tape, head and state are again as they were before"); return }
            seen.push(now);
            for (side, v) in ends.iter_mut().enumerate() {
                let p = if side == 0 { at } else { -at };
                v.iter_mut().for_each(|e| e.2 = e.2.min(p));
                // Beyond the first tape and all it has seen
                if p <= v.last().map_or(if side == 0 { first - 1 } else { 0 }, |e| e.0) { continue }
                if v.iter().any(|e| e.1 == self.state && e.2 >= e.0) { self.never = Some("it goes on along the empty tape and does the same again and again"); return }
                v.push((p, self.state, p));
            }
            self.go(1);
        }
    }
    pub fn written(&self) -> String {
        let (a, b) = match (self.tape.iter().position(|c| *c != 0), self.tape.iter().rposition(|c| *c != 0)) { (Some(a), Some(b)) => (a, b + 1), _ => (0, 0) };
        self.tape[a..b].iter().map(|c| self.signs[*c as usize]).collect()
    }
    pub fn marks(&self) -> usize {
        self.tape.iter().filter(|c| **c != 0).count()
    }
    fn state(&self) -> &str {
        self.states[self.state as usize]
    }
}
fn given(cx: &Cx, a: &Expr, t: &Expr) -> R<(Machine, String)> {
    let Some(m) = a.as_str().and_then(machine) else { return cx.refuse(No::Input, "A machine is a name such as busy beaver 3, or rules such as \"A 0 -> 1 R B; B 0 -> 1 L A\"") };
    let known = a.as_str().and_then(|a| named(NAMED, name, a)).map(|n| n.0);
    let tape = match t.as_str() { Some(t) => t.trim().to_string(), None if t.is_sym("Automatic") => known.map_or("", |k| k.2).into(), None if t.as_int().is_some() => t.to_string(), None => return cx.refuse(No::Input, "What stands on the tape is a text such as \"1011\"") };
    if tape.chars().count() > 1000 { return cx.refuse(No::Unsupported, "At most 1000 signs on the tape, please") }
    // A sign that no rule knows stops it at once, which looks like an answer
    if let Some(c) = tape.chars().find(|c| *c != m.blank && !m.rules.iter().any(|r| r.1 == *c)) { return cx.refuse(No::Input, say!("No rule of this machine reads the sign {c}", c = c.to_string())) }
    Ok((m, tape))
}
const FILM: u64 = 1000;
fn told(cx: &mut Cx, a: &Expr) {
    if let Some((n, _)) = a.as_str().and_then(|a| named(NAMED, name, a)) { cx.note(n.3) }
}
pub fn play(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, tape) = given(cx, &a[0], &a[1])?;
    let mut r = Run::new(&m, &tape);
    r.watched(FILM);
    let never = r.never;
    r.go(FILM.saturating_sub(r.steps));
    told(cx, &a[0]);
    if r.over { cx.note(say!("It stops after {n} steps. On the tape stands then: {t}", n = r.steps as i64, t = if r.written().is_empty() { "nothing".into() } else { r.written() })) } else if let Some(why) = never { cx.note(say!("It never stops: {why}. The film ends after {n} steps", why, n = FILM as i64)) } else { cx.note(say!("It is still running after {n} steps, where the film ends", n = FILM as i64)) }
    film(cx, Expr::call("TuringAt", vec![a[0].clone(), Expr::str(tape), Expr::sym("t")]), "t", "step", (0, r.steps.max(1) as i64), vec![])
}
/// Tape, head and state after so many steps, and the rule that comes next.
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, tape) = given(cx, &a[0], &a[1])?;
    let t = whole(cx, &a[2], 0, 1_000_000, "The number of steps")?;
    cx.spend(200_000 + t as u64)?;
    let mut r = Run::new(&m, &tape);
    r.go(t as u64);
    const W: i64 = 21;
    let place = r.head as i64 - r.zero as i64;
    // The tape stands still until the head leaves the picture, and then moves by half a picture
    let left = (place + 5).div_euclid(W / 2) * (W / 2) - 5 - if (place + 5).rem_euclid(W / 2) < W / 4 { 5 } else { 0 };
    let mut p = Picture::new([-0.4, W as f64 + 0.4], [-2.2, 3.4]);
    for k in 0..W {
        let j = left + k + r.zero as i64;
        let c = usize::try_from(j).ok().and_then(|j| r.tape.get(j)).map_or(m.blank, |c| r.signs[*c as usize]);
        let x = k as f64;
        let square = [[x, 0.0], [x + 1.0, 0.0], [x + 1.0, 1.0], [x, 1.0], [x, 0.0]];
        if left + k == place { p = p.area(square[..4].iter().copied(), "tint1") }
        p = p.line(square, "dim", 1.0);
        if c != '_' { p = p.text([x + 0.5, 0.24], c.to_string(), if c == m.blank { "dim" } else { "ink" }, 0) }
    }
    let x = (place - left) as f64 + 0.5;
    p = p.area([[x, 1.1], [x - 0.35, 1.7], [x + 0.35, 1.7]], "series1").text([x, 2.3], r.state(), "ink", 0);
    let read = r.signs[r.tape[r.head] as usize];
    let blank = |c: char| if c == '_' { "an empty cell".into() } else { c.to_string() };
    let rule = match r.m.rules.iter().find(|q| q.0 == r.state() && q.1 == read) {
        Some(q) => format!("reads {}, writes {}, {}, goes on in {}", blank(read), blank(q.2), match q.3 { 1 => "steps right", -1 => "steps left", _ => "stays" }, q.4),
        None => format!("no rule for {}: it stops here", blank(read)),
    };
    p = p.text([W as f64 / 2.0, -1.2], rule.clone(), "ink", 0);
    done(p.say(say!("Step {t}, state {s}: {rule}. On the tape stands {w}", t = r.steps as i64, s = r.state(), rule, w = if r.written().is_empty() { "nothing".into() } else { r.written() })).done())
}
const LONGEST: u64 = 60_000_000;
/// Runs it to its end.
pub fn result(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, tape) = given(cx, &a[0], &a[1])?;
    let mut r = Run::new(&m, &tape);
    r.watched(FILM);
    while !r.over && r.never.is_none() && r.steps < LONGEST { cx.spend(1_000_000)?; r.go(1_000_000) }
    if let Some(why) = r.never { return cx.refuse(No::Undefined, say!("It had not stopped after {n} steps, and it never will: {why}", n = r.steps as i64, why)) }
    if !r.over { return cx.refuse(No::Unsupported, say!("It had not stopped after {n} steps. Whether it ever stops is not decided by this", n = r.steps as i64)) }
    told(cx, &a[0]);
    let w = r.written();
    if w.chars().count() > 200 { cx.note("The tape is too long to be written down") }
    done(Expr::list([rule("steps", Expr::from(r.steps as i64)), rule("signs that are not empty", Expr::from(r.marks() as i64))].into_iter().chain((w.chars().count() <= 200).then(|| rule("tape", Expr::str(w)))).collect()))
}
/// All steps under each other, as rows of cells: dark is a sign that is not empty.
pub fn history(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, tape) = given(cx, &a[0], &a[1])?;
    let t = whole(cx, &a[2], 1, 400, "The number of steps")? as u64;
    cx.spend(500_000)?;
    let mut r = Run::new(&m, &tape);
    let mut rows: Vec<(usize, Vec<u8>)> = vec![(0, r.tape.clone())];
    while !r.over && r.steps < t { r.go(1); rows.push((r.zero, r.tape.clone())) }
    let ends = |f: fn(&[i64]) -> i64| f(&rows.iter().flat_map(|(z, v)| v.iter().enumerate().filter(|c| *c.1 != 0).map(|(k, _)| k as i64 - *z as i64)).collect::<Vec<_>>());
    let (lo, hi) = (ends(|v| v.iter().copied().min().unwrap_or(0)) - 1, ends(|v| v.iter().copied().max().unwrap_or(0)) + 1);
    let v: Vec<Vec<bool>> = rows.iter().map(|(z, v)| (lo..=hi).map(|k| usize::try_from(k + *z as i64).ok().and_then(|k| v.get(k)).is_some_and(|c| *c != 0)).collect()).collect();
    done(cells(&v, say!("The tape after each of {n} steps, from above to below. A dark cell has a sign on it", n = r.steps as i64)))
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, _) = given(cx, &a[0], &Expr::str(""))?;
    let own = |f: &dyn Fn(&(String, char, char, i8, String)) -> String| Expr::list(m.rules.iter().map(|r| Expr::str(f(r))).collect());
    let names: [(&str, Expr); 5] = [("in state", own(&|r| r.0.clone())), ("reads", own(&|r| r.1.to_string())), ("writes", own(&|r| r.2.to_string())), ("goes", own(&|r| match r.3 { 1 => "right", -1 => "left", _ => "nowhere" }.into())), ("next state", own(&|r| r.4.clone()))];
    let mut c = vec![];
    for (n, l) in names { c.push(Column::of(cx, n, &l)?) }
    cx.note(say!("An empty cell is written {b}. It begins in state {s}, and stops in a state without a rule", b = m.blank.to_string(), s = m.rules[0].0.clone()));
    let e = Table::new(c).expr(cx)?;
    done(e)
}
/// The values that are known. Wikipedia, "Busy beaver", read on 27 December 2026.
const BEST: [(i64, i64); 5] = [(1, 1), (4, 6), (6, 21), (13, 107), (4098, 47_176_870)];
pub fn beaver(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, 1000, "The number of states")?;
    let Some((ones, steps)) = BEST.get(n as usize - 1) else { return cx.refuse(No::Undefined, say!("Nobody knows the busy beaver for {n} states. It is known up to five, and no program can find it for every number", n)) };
    cx.note("Two records, not always of the same machine: how many 1s a machine with so many states can leave on an empty tape, and how many steps it can make before it stops");
    done(Expr::list(vec![rule("most ones", Expr::from(*ones)), rule("most steps", Expr::from(*steps))]))
}
/// "Alan Turing proved in 1937 that the halting problem is undecidable": Wikipedia, "Halting problem", read on 28 December 2026.
pub fn all_stop(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("The machine with the one rule A 0 -> 1 R A writes 1s for ever. For many machines it can be seen whether they stop, but no program can tell it for all of them, as Alan Turing proved");
    done(Expr::bool(false))
}
/// A rule for every state and sign: what is written, left or right, and one of the states or the end.
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, m) = (whole(cx, &a[0], 1, 100, "The number of states")?, whole(cx, &a[1], 2, 100, "The number of signs")?);
    cx.note(say!("In each of {k} cases a machine writes one of {m} signs, goes left or right, and then is in one of {n} states or stops: {c} ways for each case. The state in which it stops is not counted as one of the {n}", k = n * m, m, n, c = 2 * m * (n + 1)));
    done(Expr::from(quod_num::Int::from(2 * m * (n + 1)).pow((n * m) as u64)))
}
