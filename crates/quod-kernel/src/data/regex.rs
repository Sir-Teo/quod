//! Patterns for text: a parser for regular expressions, and a matcher whose time grows with the text and not with the
//! number of ways in which it could be matched.
//!
//! All ways are followed side by side, one character at a time, best first, so the answer is the one a backtracking matcher
//! finds. Only a pattern that asks for the same text twice needs to go back; it is charged for every step.
use quod_num::work;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Named {
    Digit,
    Word,
    Space,
    Letter,
    Upper,
    Lower,
    Punct,
    Hex,
    Alnum,
}
impl Named {
    pub fn has(self, c: char) -> bool {
        match self {
            Named::Digit => c.is_ascii_digit(),
            Named::Word => c.is_alphanumeric() || c == '_',
            Named::Space => c.is_whitespace(),
            Named::Letter => c.is_alphabetic(),
            Named::Upper => c.is_uppercase(),
            Named::Lower => c.is_lowercase(),
            Named::Punct => c.is_ascii_punctuation() || !c.is_ascii() && !c.is_alphanumeric() && !c.is_whitespace() && !c.is_control(),
            Named::Hex => c.is_ascii_hexdigit(),
            Named::Alnum => c.is_alphanumeric(),
        }
    }
}
/// A set of characters.
#[derive(Clone, Debug, PartialEq, Default)]
pub(super) struct Set {
    pub not: bool,
    pub ranges: Vec<(char, char)>,
    /// Classes, and whether what is not in them is meant.
    pub named: Vec<(Named, bool)>,
}
impl Set {
    pub fn any() -> Set {
        Set { not: true, ..Default::default() }
    }
    pub fn one(c: char) -> Set {
        Set { ranges: vec![(c, c)], ..Default::default() }
    }
    pub fn of(n: Named) -> Set {
        Set { named: vec![(n, false)], ..Default::default() }
    }
    fn has(&self, c: char) -> bool {
        self.not != (self.ranges.iter().any(|r| r.0 <= c && c <= r.1) || self.named.iter().any(|n| n.0.has(c) != n.1))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum At {
    Start,
    End,
    LineStart,
    LineEnd,
    /// The end, or before a line break that ends the text.
    LastLine,
    Word,
    NotWord,
}
#[derive(Clone, Debug)]
pub(super) enum Re {
    Set(Set),
    At(At),
    Seq(Vec<Re>),
    /// The first that fits is preferred.
    Alt(Vec<Re>),
    /// From, to, and whether more is preferred.
    Many(Box<Re>, u32, Option<u32>, bool),
    /// Remember what matched as number `n`. A second one with the same number has to match the same text.
    Group(u32, Box<Re>),
    Same(u32),
}
impl Re {
    pub fn text(s: &str) -> Re {
        Re::Seq(s.chars().map(|c| Re::Set(Set::one(c))).collect())
    }
}

#[derive(Clone, Debug)]
enum Op {
    Set(Set),
    At(At),
    Save(u32),
    /// Both ways, the first preferred.
    Split(u32, u32),
    Jump(u32),
    /// A round of a loop begins, and ends: then back to the second number, unless the round took nothing.
    Enter(u32),
    Again(u32, u32),
    Same(u32),
    Done,
}
#[derive(Debug)]
pub(super) struct Regex {
    ops: Vec<Op>,
    pub groups: usize,
    loops: u32,
    /// If the pattern is a plain text.
    plain: Option<String>,
    fold: bool,
    goes_back: bool,
    /// What a match can begin with; `None` if it can be empty or begin with a condition.
    first: Option<Vec<Set>>,
}
/// Most steps of a compiled pattern.
const LONGEST: usize = 100_000;

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}
impl Regex {
    pub fn new(re: &Re, fold: bool) -> Result<Regex, String> {
        let mut r = Regex { ops: vec![], groups: 1, loops: 0, plain: None, fold, goes_back: false, first: None };
        if let Re::Seq(v) = re {
            let one = |r: &Re| if let Re::Set(Set { not: false, ranges, named }) = r { (named.is_empty() && ranges.len() == 1 && ranges[0].0 == ranges[0].1).then(|| ranges[0].0) } else { None };
            r.plain = v.iter().map(one).collect::<Option<String>>().filter(|_| !fold);
        }
        r.add(re, 0)?;
        r.ops.push(Op::Done);
        r.first = r.beginnings();
        Ok(r)
    }
    fn push(&mut self, op: Op) -> Result<usize, String> {
        work::spend(4);
        if self.ops.len() >= LONGEST {
            return Err("This pattern is too long".into());
        }
        self.ops.push(op);
        Ok(self.ops.len() - 1)
    }
    fn add(&mut self, re: &Re, deep: u32) -> Result<(), String> {
        if deep > 200 {
            return Err("This pattern is nested too deeply".into());
        }
        match re {
            Re::Set(s) => {
                let mut s = s.clone();
                if self.fold {
                    let more: Vec<(char, char)> = s.ranges.iter().flat_map(|r| {
                        let both = |c: char| [lower(c), c.to_uppercase().next().unwrap_or(c)];
                        if r.0 == r.1 { both(r.0).map(|c| (c, c)).to_vec() } else { [(lower(r.0), lower(r.1)), (both(r.0)[1], both(r.1)[1])].into_iter().filter(|r| r.0 <= r.1).collect() }
                    }).collect();
                    s.ranges.extend(more);
                    if s.named.iter().any(|n| matches!(n.0, Named::Upper | Named::Lower)) {
                        s.named.push((Named::Letter, false));
                    }
                }
                self.push(Op::Set(s))?;
            }
            Re::At(a) => {
                self.push(Op::At(*a))?;
            }
            Re::Seq(v) => v.iter().try_for_each(|r| self.add(r, deep + 1))?,
            // No pattern at all matches nothing, not the empty text.
            Re::Alt(v) if v.is_empty() => self.add(&Re::Set(Set::default()), deep + 1)?,
            Re::Alt(v) => {
                let mut ends = vec![];
                for (k, r) in v.iter().enumerate() {
                    if k + 1 < v.len() {
                        let s = self.push(Op::Split(0, 0))?;
                        self.add(r, deep + 1)?;
                        ends.push(self.push(Op::Jump(0))?);
                        self.ops[s] = Op::Split(s as u32 + 1, self.ops.len() as u32);
                    } else {
                        self.add(r, deep + 1)?;
                    }
                }
                let end = self.ops.len() as u32;
                ends.into_iter().for_each(|k| self.ops[k] = Op::Jump(end));
            }
            Re::Many(r, lo, hi, greedy) => {
                for _ in 0..*lo {
                    self.add(r, deep + 1)?;
                }
                let split = |a: u32, b: u32| if *greedy { Op::Split(a, b) } else { Op::Split(b, a) };
                match hi {
                    None => {
                        let s = self.push(Op::Jump(0))?;
                        let n = self.loops;
                        self.loops += 1;
                        self.push(Op::Enter(n))?;
                        self.add(r, deep + 1)?;
                        self.push(Op::Again(n, s as u32))?;
                        self.ops[s] = split(s as u32 + 1, self.ops.len() as u32);
                    }
                    Some(hi) => {
                        let mut out = vec![];
                        for _ in *lo..*hi {
                            out.push(self.push(Op::Jump(0))?);
                            self.add(r, deep + 1)?;
                        }
                        let end = self.ops.len() as u32;
                        out.into_iter().for_each(|k| self.ops[k] = split(k as u32 + 1, end));
                    }
                }
            }
            Re::Group(n, r) => {
                self.groups = self.groups.max(*n as usize + 1);
                self.push(Op::Save(2 * n))?;
                self.add(r, deep + 1)?;
                self.push(Op::Save(2 * n + 1))?;
            }
            Re::Same(n) => {
                self.goes_back = true;
                self.push(Op::Same(*n))?;
            }
        }
        Ok(())
    }
    fn beginnings(&self) -> Option<Vec<Set>> {
        let (mut seen, mut todo, mut out) = (vec![false; self.ops.len()], vec![0], vec![]);
        while let Some(k) = todo.pop() {
            if std::mem::replace(&mut seen[k], true) {
                continue;
            }
            match &self.ops[k] {
                Op::Set(s) => out.push(s.clone()),
                Op::Split(a, b) => todo.extend([*a as usize, *b as usize]),
                Op::Jump(a) | Op::Again(_, a) => todo.push(*a as usize),
                Op::Save(_) | Op::Enter(_) => todo.push(k + 1),
                Op::At(_) | Op::Same(_) | Op::Done => return None,
            }
        }
        (out.len() < 8).then_some(out)
    }
    fn holds(a: At, t: &str, k: usize) -> bool {
        let word = |c: Option<char>| c.is_some_and(|c| Named::Word.has(c));
        let (before, after) = (|| t[..k].chars().next_back(), || t[k..].chars().next());
        match a {
            At::Start => k == 0,
            At::End => k == t.len(),
            At::LineStart => k == 0 || t.as_bytes()[k - 1] == b'\n',
            At::LineEnd => k == t.len() || t.as_bytes()[k] == b'\n',
            At::LastLine => k == t.len() || &t[k..] == "\n",
            At::Word => word(before()) != word(after()),
            At::NotWord => word(before()) == word(after()),
        }
    }
    /// The first match that begins at `from` or later, or only there, as byte positions: of the whole, then of each group.
    /// Without budget there is none.
    pub fn find(&self, t: &str, from: usize, only: bool, m: &mut Machine) -> Option<Vec<Option<usize>>> {
        if let Some(p) = &self.plain {
            let k = if only { t[from..].starts_with(p.as_str()).then_some(0) } else { t[from..].find(p.as_str()) }.map(|k| k + from);
            work::spend(2 + (k.map_or(t.len(), |k| k + p.len()) - from) as u64 / 4);
            return k.map(|k| vec![Some(k), Some(k + p.len())]);
        }
        if self.goes_back {
            let mut k = from;
            loop {
                if let Some(r) = self.back(t, k) {
                    return Some(r);
                }
                if only || k >= t.len() || !work::spend(1) {
                    return None;
                }
                k += t[k..].chars().next().map_or(1, char::len_utf8);
            }
        }
        self.pike(t, from, only, m)
    }
    fn pike(&self, t: &str, from: usize, only: bool, m: &mut Machine) -> Option<Vec<Option<usize>>> {
        let slots = 2 * self.groups;
        m.reset(self.ops.len());
        let (mut now, mut next) = (std::mem::take(&mut m.now), std::mem::take(&mut m.next));
        now.clear();
        let mut best: Option<Slots> = None;
        let mut k = from;
        loop {
            let c = t[k..].chars().next();
            if now.is_empty() {
                if best.is_some() || only && k > from {
                    break;
                }
                if let Some(f) = self.first.as_ref().filter(|_| !only) {
                    // Nothing has begun: go to where something can.
                    match t[k..].char_indices().find(|x| f.iter().any(|s| s.has(x.1))) {
                        Some((j, _)) if j > 0 => {
                            work::spend(j as u64 / 4 + 1);
                            k += j;
                            continue;
                        }
                        Some(_) => {}
                        None => {
                            work::spend((t.len() - k) as u64 / 4 + 1);
                            break;
                        }
                    }
                }
            }
            if best.is_none() && (k == from || !only) && self.first.as_ref().is_none_or(|f| c.is_some_and(|c| f.iter().any(|s| s.has(c)))) {
                m.mark += 1;
                now.iter().for_each(|x| m.seen[x.0 as usize] = m.mark);
                let mut s = vec![None; slots];
                s[0] = Some(k);
                self.follow(t, k, 0, Arc::new(s), &mut now, m);
            }
            if !work::spend(2 + now.len() as u64) {
                best = None;
                break;
            }
            m.mark += 1;
            next.clear();
            for (at, s) in now.drain(..) {
                match &self.ops[at as usize] {
                    Op::Done => {
                        // Those after it are worse.
                        let mut s = s;
                        Arc::make_mut(&mut s)[1] = Some(k);
                        best = Some(s);
                        break;
                    }
                    Op::Set(set) => {
                        if let Some(c) = c.filter(|c| set.has(*c)) {
                            self.follow(t, k + c.len_utf8(), at + 1, s, &mut next, m);
                        }
                    }
                    _ => unreachable!("the others are followed at once"),
                }
            }
            std::mem::swap(&mut now, &mut next);
            match c {
                Some(c) => k += c.len_utf8(),
                None => break,
            }
        }
        (m.now, m.next) = (now, next);
        best.map(|s| s.to_vec())
    }
    /// Add the step `at` and all that can be reached from it without a character.
    fn follow(&self, t: &str, k: usize, at: u32, s: Slots, out: &mut Vec<(u32, Slots)>, m: &mut Machine) {
        m.stack.push((at, s));
        while let Some((at, mut s)) = m.stack.pop() {
            // The end of a round leads somewhere else when it is reached for the second time.
            if std::mem::replace(&mut m.seen[at as usize], m.mark) == m.mark && !matches!(self.ops[at as usize], Op::Again(..)) {
                continue;
            }
            work::spend(1);
            match &self.ops[at as usize] {
                Op::Jump(a) => m.stack.push((*a, s)),
                Op::Enter(_) => m.stack.push((at + 1, s)),
                // Back at the beginning of a round without a character in between: the loop ends.
                Op::Again(_, a) => m.stack.push((if m.seen[*a as usize] == m.mark { at + 1 } else { *a }, s)),
                Op::Split(a, b) => {
                    m.stack.push((*b, s.clone()));
                    m.stack.push((*a, s));
                }
                Op::Save(n) => {
                    Arc::make_mut(&mut s)[*n as usize] = Some(k);
                    m.stack.push((at + 1, s));
                }
                Op::At(a) => {
                    if Regex::holds(*a, t, k) {
                        m.stack.push((at + 1, s));
                    }
                }
                _ => out.push((at, s)),
            }
        }
    }
    fn back(&self, t: &str, from: usize) -> Option<Vec<Option<usize>>> {
        let mut s = vec![None; 2 * self.groups + self.loops as usize];
        s[0] = Some(from);
        // Places to go back to, and the marks as they were there.
        let mut choices = vec![(0u32, from, Arc::new(s))];
        while let Some((mut at, mut k, mut s)) = choices.pop() {
            loop {
                if !work::spend(2) {
                    return None;
                }
                match &self.ops[at as usize] {
                    Op::Done => {
                        let mut s = s[..2 * self.groups].to_vec();
                        s[1] = Some(k);
                        return Some(s);
                    }
                    Op::Set(set) => match t[k..].chars().next().filter(|c| set.has(*c)) {
                        Some(c) => {
                            k += c.len_utf8();
                            at += 1;
                        }
                        None => break,
                    },
                    Op::At(a) if Regex::holds(*a, t, k) => at += 1,
                    Op::At(_) => break,
                    Op::Jump(a) => at = *a,
                    Op::Enter(n) => {
                        Arc::make_mut(&mut s)[2 * self.groups + *n as usize] = Some(k);
                        at += 1;
                    }
                    Op::Again(n, a) => at = if s[2 * self.groups + *n as usize] == Some(k) { at + 1 } else { *a },
                    Op::Split(a, b) => {
                        choices.push((*b, k, s.clone()));
                        at = *a;
                    }
                    Op::Save(n) => {
                        Arc::make_mut(&mut s)[*n as usize] = Some(k);
                        at += 1;
                    }
                    Op::Same(n) => {
                        let (Some(a), Some(b)) = (s[2 * *n as usize], s[2 * *n as usize + 1]) else { break };
                        work::spend((b - a) as u64 / 8);
                        let x = &t[a..b];
                        let same = if self.fold { t[k..].chars().take(x.chars().count()).map(lower).eq(x.chars().map(lower)) } else { t[k..].starts_with(x) };
                        if !same {
                            break;
                        }
                        k += if self.fold { t[k..].chars().take(x.chars().count()).map(char::len_utf8).sum() } else { x.len() };
                        at += 1;
                    }
                }
            }
        }
        None
    }
}
type Slots = Arc<Vec<Option<usize>>>;
/// Memory for the matcher, used again for every match.
#[derive(Default)]
pub(super) struct Machine {
    now: Vec<(u32, Slots)>,
    next: Vec<(u32, Slots)>,
    stack: Vec<(u32, Slots)>,
    seen: Vec<u64>,
    mark: u64,
}
impl Machine {
    fn reset(&mut self, n: usize) {
        self.seen.clear();
        self.seen.resize(n, 0);
        self.mark = 0;
        self.stack.clear();
    }
}

// ---------- the notation ----------
struct Reader<'a> {
    c: std::iter::Peekable<std::str::Chars<'a>>,
    groups: u32,
    /// `(?i)`, `(?s)`, `(?m)`.
    fold: bool,
    dot: bool,
    lines: bool,
}
/// Read a regular expression. The groups get the numbers after `groups`. The second part says whether case is ignored.
pub(super) fn read(src: &str, groups: u32) -> Result<(Re, bool, u32), String> {
    let mut r = Reader { c: src.chars().peekable(), groups, fold: false, dot: false, lines: false };
    let re = r.alternatives(0)?;
    if r.c.next().is_some() {
        return Err("a ) without its (".into());
    }
    Ok((re, r.fold, r.groups))
}
impl Reader<'_> {
    fn eat(&mut self, c: char) -> bool {
        self.c.next_if_eq(&c).is_some()
    }
    fn alternatives(&mut self, deep: u32) -> Result<Re, String> {
        if deep > 100 {
            return Err("it is nested too deeply".into());
        }
        let mut all = vec![];
        loop {
            let mut seq = vec![];
            while self.c.peek().is_some_and(|c| *c != '|' && *c != ')') {
                if let Some(a) = self.atom(deep)? {
                    seq.push(self.repeated(a)?);
                }
            }
            all.push(Re::Seq(seq));
            if !self.eat('|') {
                return Ok(if all.len() == 1 { all.pop().expect("one") } else { Re::Alt(all) });
            }
        }
    }
    fn number(&mut self) -> Option<u32> {
        let mut s = String::new();
        while let Some(c) = self.c.next_if(|c| c.is_ascii_digit()) {
            s.push(c);
        }
        s.parse().ok()
    }
    fn repeated(&mut self, a: Re) -> Result<Re, String> {
        let mut a = a;
        loop {
            let (lo, hi) = match self.c.peek() {
                Some('*') => (0, None),
                Some('+') => (1, None),
                Some('?') => (0, Some(1)),
                Some('{') => {
                    // Without a number it is an ordinary character.
                    let mut ahead = self.c.clone();
                    ahead.next();
                    if !ahead.peek().is_some_and(|c| c.is_ascii_digit() || *c == ',') {
                        return Ok(a);
                    }
                    self.c.next();
                    let lo = self.number().unwrap_or(0);
                    let hi = if self.eat(',') { self.number() } else { Some(lo) };
                    if self.c.peek() != Some(&'}') || hi.is_some_and(|h| h < lo) || lo > 1000 || hi.is_some_and(|h| h > 1000) {
                        return Err("a repetition {m,n} needs numbers up to 1000, the smaller one first".into());
                    }
                    (lo, hi)
                }
                _ => return Ok(a),
            };
            if matches!(a, Re::At(_)) {
                return Err("nothing is there to be repeated".into());
            }
            self.c.next();
            if self.c.peek() == Some(&'+') {
                return Err("repetitions that never give back, like a++, are not supported".into());
            }
            let greedy = !self.eat('?');
            a = Re::Many(Box::new(a), lo, hi, greedy);
        }
    }
    fn atom(&mut self, deep: u32) -> Result<Option<Re>, String> {
        let c = self.c.next().expect("the caller looked");
        Ok(Some(match c {
            '.' => Re::Set(if self.dot { Set::any() } else { Set { not: true, ..Set::one('\n') } }),
            '^' => Re::At(if self.lines { At::LineStart } else { At::Start }),
            '$' => Re::At(if self.lines { At::LineEnd } else { At::LastLine }),
            '[' => Re::Set(self.set()?),
            '*' | '+' | '?' => return Err(format!("nothing is there to be repeated by {c}")),
            '(' => {
                let mut n = None;
                if self.eat('?') {
                    match self.c.next() {
                        Some(':') => {}
                        Some(f @ ('i' | 's' | 'm')) => {
                            let mut f = Some(f);
                            while let Some(c) = f.filter(|c| *c != ')') {
                                match c {
                                    'i' => self.fold = true,
                                    's' => self.dot = true,
                                    'm' => self.lines = true,
                                    _ => return Err("only the flags i, s and m are known".into()),
                                }
                                f = self.c.next();
                            }
                            return if f.is_some() { Ok(None) } else { Err("a ( without its )".into()) };
                        }
                        _ => return Err("conditions on what comes before or after, like (?=a), are not supported".into()),
                    }
                } else {
                    self.groups += 1;
                    n = Some(self.groups);
                }
                let r = self.alternatives(deep + 1)?;
                if !self.eat(')') {
                    return Err("a ( without its )".into());
                }
                n.map_or(r.clone(), |n| Re::Group(n, Box::new(r)))
            }
            '\\' => match self.c.next() {
                None => return Err("it ends with \\".into()),
                Some('b') => Re::At(At::Word),
                Some('B') => Re::At(At::NotWord),
                Some('A') => Re::At(At::Start),
                Some('Z') => Re::At(At::LastLine),
                Some('z') => Re::At(At::End),
                Some(d @ '1'..='9') => Re::Same(d as u32 - '0' as u32),
                Some(c) => Re::Set(self.escape(c)?),
            },
            c => Re::Set(Set::one(c)),
        }))
    }
    fn escape(&mut self, c: char) -> Result<Set, String> {
        let named = |n, not| Set { named: vec![(n, not)], ..Default::default() };
        Ok(match c {
            'd' => named(Named::Digit, false),
            'D' => named(Named::Digit, true),
            'w' => named(Named::Word, false),
            'W' => named(Named::Word, true),
            's' => named(Named::Space, false),
            'S' => named(Named::Space, true),
            'n' => Set::one('\n'),
            't' => Set::one('\t'),
            'r' => Set::one('\r'),
            'f' => Set::one('\u{c}'),
            'v' => Set::one('\u{b}'),
            'x' => {
                let hex: String = (0..2).filter_map(|_| self.c.next_if(|c| c.is_ascii_hexdigit())).collect();
                Set::one(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).ok_or("\\x needs two hexadecimal digits")?)
            }
            c if c.is_alphanumeric() => return Err(format!("\\{c} is not known")),
            c => Set::one(c),
        })
    }
    fn set(&mut self) -> Result<Set, String> {
        let mut s = Set { not: self.eat('^'), ..Default::default() };
        let open = "a [ without its ]";
        let mut first = true;
        loop {
            let c = self.c.next().ok_or(open)?;
            let one = match c {
                ']' if !first => return Ok(s),
                '[' if self.c.peek() == Some(&':') => {
                    self.c.next();
                    let not = self.eat('^');
                    let mut name = String::new();
                    while let Some(c) = self.c.next_if(|c| c.is_ascii_alphabetic()) {
                        name.push(c);
                    }
                    if !(self.eat(':') && self.eat(']')) {
                        return Err(open.into());
                    }
                    let n = match &*name {
                        "alpha" => Named::Letter,
                        "digit" => Named::Digit,
                        "alnum" => Named::Alnum,
                        "upper" => Named::Upper,
                        "lower" => Named::Lower,
                        "space" => Named::Space,
                        "punct" => Named::Punct,
                        "xdigit" => Named::Hex,
                        "word" => Named::Word,
                        _ => return Err(format!("[:{name}:] is not known")),
                    };
                    s.named.push((n, not));
                    None
                }
                '\\' => {
                    let c = self.c.next().ok_or(open)?;
                    if c == 'b' {
                        Some('\u{8}')
                    } else {
                        let e = self.escape(c)?;
                        s.named.extend(&e.named);
                        e.ranges.first().map(|r| r.0)
                    }
                }
                c => Some(c),
            };
            first = false;
            let Some(a) = one else { continue };
            let mut ahead = self.c.clone();
            if ahead.next() == Some('-') && ahead.peek().is_some_and(|c| *c != ']') {
                self.c.next();
                let mut b = self.c.next().ok_or(open)?;
                if b == '\\' {
                    let c = self.c.next().ok_or(open)?;
                    b = self.escape(c)?.ranges.first().ok_or("a range needs a character at its end")?.0;
                }
                if b < a {
                    return Err(format!("the range {a}-{b} goes backwards"));
                }
                s.ranges.push((a, b));
            } else {
                s.ranges.push((a, a));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn all(re: &str, t: &str) -> Vec<String> {
        let (r, fold, _) = read(re, 0).unwrap();
        let r = Regex::new(&r, fold).unwrap();
        let (mut m, mut k, mut out) = (Machine::default(), 0, vec![]);
        while let Some(f) = r.find(t, k, false, &mut m) {
            let (a, b) = (f[0].unwrap(), f[1].unwrap());
            out.push(t[a..b].to_string());
            if b == t.len() {
                break;
            }
            k = if b > a { b } else { b + t[b..].chars().next().unwrap().len_utf8() };
        }
        out
    }
    #[test]
    fn notation() {
        assert_eq!(all("a+b*", "aab ab b"), ["aab", "ab"]);
        assert_eq!(all("a|ab", "ab"), ["a"]);
        assert_eq!(all("(ab)+?", "abab"), ["ab", "ab"]);
        assert_eq!(all(r"\b\w+\b", "un été, 2 fois"), ["un", "été", "2", "fois"]);
        assert_eq!(all("[^a-c]{2}", "abxyzc"), ["xy"]);
        assert_eq!(all("(?i)É", "éÉe"), ["é", "É"]);
        assert_eq!(all(r"(.)\1", "abbccd"), ["bb", "cc"]);
        assert_eq!(all(r"(a*)*\1b", "aab"), ["aab"]);
        assert_eq!(all("(a*)*", "b"), ["", ""]);
        assert_eq!(all(r"(a*?)*(b)\2", "aabb"), ["aabb"]);
        // A round that takes nothing ends the loop, as in Perl and Python.
        assert_eq!(all("(?:b|2*?)*", "b2")[0], "b");
        assert_eq!(all("$", "ab"), [""]);
        for bad in ["(", ")", "a**+", "*a", "[a", "a{2,1}", r"\q", "(?=a)"] {
            assert!(read(bad, 0).is_err(), "{bad}");
        }
    }
    /// The pattern on which matchers that go back take for ever.
    #[test]
    fn time_grows_with_the_text() {
        let t = "a".repeat(20_000);
        assert_eq!(all("(a|aa)+$", &t).len(), 1);
        let (r, ..) = read("(x+x+)+y", 0).unwrap();
        let r = Regex::new(&r, false).unwrap();
        assert!(r.find(&"x".repeat(20_000), 0, true, &mut Machine::default()).is_none());
    }
}
