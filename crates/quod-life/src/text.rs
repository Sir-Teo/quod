//! Reading English. The text becomes a list of tokens; each question type takes the tokens it
//! understands, and anything left over that carries meaning stops the answer.
use crate::date::{holiday, Date, HOLIDAYS, MONTHS, WEEKDAYS};
use crate::num::{fr, r};
use quod_num::{Int, Rat};

#[derive(Clone, Debug)]
pub struct Tok {
    /// Lower case; a number keeps its spelling
    pub raw: String,
    pub num: Option<Rat>,
    /// No space before it
    pub tight: bool,
    pub ord: bool,
    pub pct: bool,
    pub cur: Option<char>,
    /// Written with a capital: N and n are different quantities
    pub cap: bool,
}
#[derive(Clone)]
pub struct Q {
    pub t: Vec<Tok>,
    pub used: Vec<bool>,
    pub today: Option<Date>,
    /// The first currency sign in the text
    pub cur: Option<char>,
    /// Set once the question type is certain; used to explain a word that was not understood
    pub topic: Option<String>,
    pub notes: Vec<String>,
    /// The mean and variance of N(a, b) when b is taken as the variance
    pub by_variance: Option<(Rat, Rat)>,
}
/// Words that never change the meaning of a question.
const FILLER: &[&str] = &[
    "a", "an", "the", "of", "is", "are", "was", "were", "be", "what", "whats", "which", "how", "many", "much", "please", "find", "calculate", "compute", "determine", "evaluate", "tell", "show", "give", "get", "getting", "me", "i",
    "im", "ill", "we", "you", "he", "she", "they", "do", "does", "did", "if", "it", "its", "that", "there", "this", "these", "for", "to", "in", "at", "by", "from", "on", "with", "using", "when", "will", "would", "could", "can",
    "should", "my", "your", "our", "his", "her", "their", "us", "so", "whose", "who", "has", "have", "had", "got", "hey", "hi", "hello", "quod", "thanks", "just", "being", "as", "work", "out", "need", "want", "know", "quick", "question", "help",
];
/// Texts that belong to the algebra engine, whatever numbers they contain.
pub fn foreign(text: &str) -> bool {
    let lo = text.to_lowercase();
    let b: Vec<char> = lo.chars().collect();
    if b.windows(2).any(|w| w[0].is_alphanumeric() && w[1] == '[') || ["\\", "==", ":=", "->", "∫", "∑", "√", "!"].iter().any(|s| lo.trim_end_matches('!').contains(s)) {
        return true;
    }
    // Powers appear in no everyday question except N(100, 15^2)
    if lo.contains('^') && !lo.contains("n(") {
        return true;
    }
    const MATH: &[&str] = &[
        "integrate", "integral", "derivative", "differentiate", "antiderivative", "sin", "cos", "tan", "cot", "csc", "sinh", "cosh", "tanh", "arcsin", "arccos", "arctan", "log", "ln", "exp", "sqrt", "matrix", "determinant", "eigenvalues", "eigenvalue", "eigenvectors",
        "factor", "factorise", "factorize", "factorization", "expand", "polynomial", "taylor", "plot", "equation", "equations", "gcd", "lcm", "laplace", "fourier", "theorem", "converge", "roots", "dx", "dy", "modulo", "theta",
    ];
    let words: Vec<&str> = lo.split(|c: char| !c.is_alphanumeric()).collect();
    words.iter().any(|w| MATH.contains(w))
}
fn unit_word(w: &str) -> Option<i64> {
    const ONES: [&str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    ONES.iter().position(|x| *x == w).map(|k| k as i64).or_else(|| TENS.iter().position(|x| *x == w).map(|k| 10 * k as i64 + 20))
}
fn big_word(w: &str) -> Option<i64> {
    Some(match w {
        "hundred" => 100,
        "thousand" | "k" => 1000,
        "million" => 1_000_000,
        "billion" | "bn" => 1_000_000_000,
        "trillion" => 1_000_000_000_000,
        "dozen" => 12,
        _ => return None,
    })
}
const CURRENCY: &str = "$£€₹¥";

/// In a list, commas separate. Tight groups of three digits (1,234) join only when something else
/// in the list shows how items are separated, or when a group such as 000 could not be an item.
fn commas_join(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    let digit = |i: usize| c.get(i).is_some_and(|x| x.is_ascii_digit());
    let mut leading_zero = false;
    let mut other = false;
    let mut groups = false;
    for i in 0..c.len() {
        if c[i] == ',' && i > 0 && digit(i - 1) && digit(i + 1) {
            let run = (i + 1..c.len()).take_while(|&j| digit(j)).count();
            if run != 3 {
                return false;
            }
            groups = true;
            leading_zero |= c[i + 1] == '0';
        } else if c[i] == ',' || c[i] == ';' {
            other = true;
        }
    }
    groups && (leading_zero || other)
}
fn lex(text: &str, list: bool) -> Vec<Tok> {
    let mut s = String::new();
    let all: Vec<char> = text.chars().collect();
    let digit_at = |i: usize| all.get(i).is_some_and(|x| x.is_ascii_digit());
    let mut feet = false;
    for (i, &ch) in all.iter().enumerate() {
        let after_digit = i > 0 && digit_at(i - 1);
        match ch {
            // 5'10" is a height or an angle, not 510; 1'000 is a Swiss thousand
            '’' | '\'' | '′' if after_digit && !(digit_at(i + 1) && digit_at(i + 2) && digit_at(i + 3) && !digit_at(i + 4)) && digit_at(i + 1) => {
                feet = true;
                s += " ′ ";
            }
            '"' | '”' | '″' if after_digit && feet => s += " ″ ",
            // 1..10 and 1, 2, ..., 10
            '…' => s += " … ",
            '.' if all.get(i + 1) == Some(&'.') || i > 0 && all[i - 1] == '.' => {
                if i == 0 || all[i - 1] != '.' {
                    s += " … ";
                }
            }
            '–' | '—' | '−' | '‐' | '‑' => s.push('-'),
            '×' | '·' => s.push('*'),
            '÷' => s.push('/'),
            '≤' => s += "≤",
            '≥' => s += "≥",
            '½' => s += " 1/2",
            '¼' => s += " 1/4",
            '¾' => s += " 3/4",
            '’' | '\'' | '‘' | '`' | '"' | '“' | '”' => {}
            // 1 000 is a thousand: a group never starts a number of its own with a 0, and the narrow
            // and unbreakable spaces exist to hold groups together
            c if c.is_whitespace() => {
                let run = all[..i].iter().rev().take_while(|x| x.is_ascii_digit()).count();
                let group = digit_at(i + 1) && digit_at(i + 2) && digit_at(i + 3) && !digit_at(i + 4) && (1..=3).contains(&run) && !(i > run && all[i - run - 1] == '.');
                if !group || !(matches!(c, '\u{a0}' | '\u{202f}' | '\u{2009}') || all[i + 1] == '0') {
                    s.push(' ');
                }
            }
            c => s.push(c),
        }
    }
    for (a, b) in [("<=", "≤"), (">=", "≥"), ("=<", "≤"), ("=>", "≥"), ("+/-", " ± "), ("a.m.", "am"), ("p.m.", "pm"), ("A.M.", "am"), ("P.M.", "pm"), ("e.g.", " "), ("vs.", "vs "), ("St.", "St "), ("st. ", "st ")] {
        s = s.replace(a, b);
    }
    let join = !list || commas_join(&s);
    let c: Vec<char> = s.chars().collect();
    let digit = |i: usize| c.get(i).is_some_and(|x| x.is_ascii_digit());
    let mut out: Vec<Tok> = vec![];
    let mut i = 0;
    let mut space = true;
    while i < c.len() {
        if c[i].is_whitespace() {
            space = true;
            i += 1;
            continue;
        }
        let mut tok = Tok { raw: String::new(), num: None, tight: !space, ord: false, pct: false, cur: None, cap: false };
        let sign = matches!(c[i], '-' | '+') && {
            let next = if c.get(i + 1).is_some_and(|x| CURRENCY.contains(*x)) { i + 2 } else { i + 1 };
            // A sign belongs to the number when nothing stands directly before it
            (digit(next) || (c.get(next) == Some(&'.') && digit(next + 1))) && c[i] == '-' && (space || i == 0 || "(,;[{=<>≤≥:±|".contains(c[i - 1]))
        };
        let mut j = i + sign as usize;
        if c.get(j).is_some_and(|x| CURRENCY.contains(*x)) {
            tok.cur = Some(c[j]);
            j += 1;
            while c.get(j) == Some(&' ') {
                j += 1;
            }
        }
        if digit(j) || (c.get(j) == Some(&'.') && digit(j + 1)) {
            let mut d = String::new();
            // 300,000: a short first group, then groups of exactly three
            let first = (j..c.len()).take_while(|&k| digit(k)).count();
            let group = |k: usize| join && first <= 3 && c.get(k) == Some(&',') && (1..4).all(|n| digit(k + n)) && !digit(k + 4);
            while digit(j) || group(j) {
                if c[j] != ',' {
                    d.push(c[j]);
                }
                j += 1;
            }
            if c.get(j) == Some(&'.') && digit(j + 1) {
                d.push('.');
                j += 1;
                while digit(j) {
                    d.push(c[j]);
                    j += 1;
                }
            }
            if d.starts_with('.') {
                d.insert(0, '0');
            }
            let mut v = Rat::parse(&d).unwrap_or_else(Rat::zero);
            tok.raw = d;
            // Scientific notation
            if c.get(j) == Some(&'e') {
                let k = j + 1 + matches!(c.get(j + 1), Some('-' | '+')) as usize;
                let end = (k..c.len()).take_while(|&x| digit(x)).count() + k;
                if end > k && end - k < 4 && !c.get(end).is_some_and(|x| x.is_alphanumeric()) {
                    let e: i64 = c[k..end].iter().collect::<String>().parse().unwrap_or(0);
                    v = v * r(10).pow(if c[j + 1] == '-' { -e } else { e });
                    j = end;
                }
            }
            let rest: String = c[j..].iter().take(3).collect::<String>().to_lowercase();
            let ends = |n: usize| !c.get(j + n).is_some_and(|x| x.is_alphanumeric());
            if ["st", "nd", "rd", "th"].iter().any(|t| rest.starts_with(t)) && (ends(2) || rest.ends_with('s') && ends(3)) {
                tok.ord = true;
                j += if ends(2) { 2 } else { 3 };
            } else if rest.starts_with('k') && ends(1) {
                v = v * r(1000);
                j += 1;
            } else if rest.starts_with('m') && ends(1) && tok.cur.is_some() {
                v = v * r(1_000_000);
                j += 1;
            }
            tok.num = Some(if sign { -v } else { v });
            i = j;
        } else if tok.cur.is_some() {
            // A lone currency sign
            tok.raw = tok.cur.take().map(String::from).unwrap_or_default();
            i = j;
        } else if c[i].is_alphabetic() || c[i] == 'μ' || c[i] == 'σ' {
            let mut j = i;
            tok.cap = c[i].is_uppercase();
            while j < c.len() && c[j].is_alphabetic() {
                tok.raw.extend(c[j].to_lowercase());
                j += 1;
            }
            i = j;
            if let Some(v) = unit_word(&tok.raw) {
                tok.num = Some(r(v));
            }
        } else {
            tok.raw = c[i].to_string();
            i += 1;
            // A hyphen joining words is only a space: chi-square, 30-year, six-sided
            if tok.raw == "-" && tok.tight && c.get(i).is_some_and(|x| x.is_alphabetic()) && i >= 2 && (c[i - 2].is_alphabetic() || digit(i - 2)) && !clock_like(&out, &c, i) {
                space = true;
                continue;
            }
        }
        space = false;
        out.push(tok);
    }
    merge(out, list)
}
/// `9am-noon` keeps its dash.
fn clock_like(out: &[Tok], c: &[char], i: usize) -> bool {
    let next: String = c[i..].iter().take_while(|x| x.is_alphabetic()).collect();
    out.last().is_some_and(|t| matches!(t.raw.as_str(), "am" | "pm" | "noon" | "midnight")) || matches!(next.to_lowercase().as_str(), "noon" | "midnight")
}
fn merge(t: Vec<Tok>, list: bool) -> Vec<Tok> {
    let mut out: Vec<Tok> = vec![];
    let mut i = 0;
    let slash = |k: usize| t.get(k).is_some_and(|x| x.raw == "/" && x.tight);
    let plain = |x: &Tok| x.num.is_some() && !x.pct && !x.ord;
    while i < t.len() {
        let mut x = t[i].clone();
        i += 1;
        let worded = |x: &Tok| x.num.is_some() && x.raw.starts_with(|c: char| c.is_alphabetic());
        // twenty five; two hundred and fifty; 1.5 million
        if worded(&x) || (x.num.is_some() && t.get(i).is_some_and(|n| big_word(&n.raw).is_some() && (n.raw != "k"))) || (big_word(&x.raw).is_some_and(|b| b >= 100) && x.raw != "k" && x.raw != "bn") {
            let mut total = r(0);
            let mut cur = match big_word(&x.raw) {
                Some(b) if x.num.is_none() => r(b),
                _ => x.num.clone().unwrap_or_else(|| r(1)),
            };
            let mut raw = x.raw.clone();
            let was_word = worded(&x) || x.num.is_none();
            while let Some(n) = t.get(i) {
                if let Some(b) = big_word(&n.raw).filter(|_| n.num.is_none()) {
                    cur = cur * r(b);
                    if b >= 1000 {
                        total = total + cur;
                        cur = r(0);
                    }
                } else if was_word && worded(n) && {
                    let (u, v) = (cur.to_i64().unwrap_or(-1), n.num.as_ref().and_then(|v| v.to_i64()).unwrap_or(0));
                    v > 0 && (u % 100 == 0 && u > 0 && v < 100 || u == 0 && !total.is_zero() || u % 100 >= 20 && u % 10 == 0 && v < 10)
                } {
                    cur = cur + n.num.clone().unwrap_or_else(Rat::zero);
                } else if was_word && n.raw == "and" && cur.to_i64().is_some_and(|u| u > 0 && u % 100 == 0) && t.get(i + 1).is_some_and(|m| worded(m) && m.num.as_ref().is_some_and(|v| v < &r(100))) {
                    // only inside a spelled-out number such as two hundred and five
                } else {
                    break;
                }
                raw = format!("{raw} {}", n.raw);
                i += 1;
            }
            x.num = Some(total + cur);
            x.raw = raw;
        }
        // 3/8, but not 3/8/2024
        if plain(&x) && slash(i) && t.get(i + 1).is_some_and(|d| plain(d) && d.tight && d.cur.is_none()) && !slash(i + 2) && !(i >= 2 && t[i - 2].raw == "/" && t[i - 2].tight) {
            let (n, d) = (x.num.clone().unwrap_or_else(Rat::zero), t[i + 1].num.clone().unwrap_or_else(Rat::one));
            if !d.is_zero() {
                x.raw = format!("{}/{}", x.raw, t[i + 1].raw);
                x.num = Some(n / d);
                i += 2;
                // 2 1/2
                if let Some(w) = out.last_mut().filter(|w| !list && !x.tight && plain(w) && w.num.as_ref().is_some_and(|v| v.is_int()) && w.raw.bytes().all(|c| c.is_ascii_digit()) && x.num.as_ref().is_some_and(|v| v < &r(1) && v > &r(0))) {
                    w.num = Some(w.num.clone().unwrap_or_else(Rat::zero) + x.num.unwrap_or_else(Rat::zero));
                    w.raw = format!("{} {}", w.raw, x.raw);
                    continue;
                }
            }
        }
        if x.num.is_some() {
            let w = |k: usize| t.get(k).map_or("", |n| n.raw.as_str());
            if w(i) == "%" || w(i) == "percent" || w(i) == "pct" {
                x.pct = true;
                i += 1;
            } else if w(i) == "per" && w(i + 1) == "cent" {
                x.pct = true;
                i += 2;
            } else if x.cur.is_none() {
                let c = match w(i) {
                    "dollars" | "dollar" | "usd" | "bucks" | "$" => Some('$'),
                    "euros" | "euro" | "eur" | "€" => Some('€'),
                    "pounds" | "quid" | "gbp" | "£" => Some('£'),
                    "rupees" | "inr" => Some('₹'),
                    "yen" | "jpy" => Some('¥'),
                    "cents" | "cent" => {
                        x.num = x.num.map(|v| v / r(100));
                        Some('$')
                    }
                    _ => None,
                };
                if c.is_some() {
                    x.cur = c;
                    i += 1;
                }
            } else if matches!(w(i), "dollars" | "usd" | "euros" | "eur" | "pounds" | "gbp") {
                i += 1;
            }
        }
        out.push(x);
    }
    out
}

/// Calendar and clock lengths, kept apart because months have no fixed length.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub months: Rat,
    pub days: Rat,
    pub secs: Rat,
}
impl Span {
    pub fn zero() -> Span {
        Span { months: r(0), days: r(0), secs: r(0) }
    }
    fn add(&mut self, u: &Span, k: &Rat) {
        self.months = &self.months + &u.months * k;
        self.days = &self.days + &u.days * k;
        self.secs = &self.secs + &u.secs * k;
    }
    pub fn months_only(&self) -> bool {
        self.days.is_zero() && self.secs.is_zero()
    }
    /// Seconds, when no months are involved.
    pub fn seconds(&self) -> Option<Rat> {
        self.months.is_zero().then(|| &self.days * r(86400) + &self.secs)
    }
    pub fn words(&self) -> String {
        let mut v = vec![];
        let y = (&self.months / r(12)).floor();
        let (y, m) = if self.months.is_int() { (Rat::from(y.clone()), &self.months - Rat::from(y) * r(12)) } else if (&self.months / r(12) * r(100)).is_int() { (&self.months / r(12), r(0)) } else { (r(0), self.months.clone()) };
        let weeks = &self.days / r(7);
        let days = if weeks.is_int() && self.secs.is_zero() { (&weeks, "week") } else { (&self.days, "day") };
        for (k, u) in [(&y, "year"), (&m, "month"), days] {
            if !k.is_zero() {
                v.push(crate::num::plural(k, u));
            }
        }
        if !self.secs.is_zero() || v.is_empty() {
            v.push(duration(&self.secs));
        }
        crate::num::join(&v)
    }
}
/// `2 hours 45 minutes`
pub fn duration(secs: &Rat) -> String {
    let s = secs.abs();
    let h = (&s / r(3600)).floor();
    let m = ((&s - Rat::from(&h * &Int::from(3600))) / r(60)).floor();
    let left = &s - Rat::from(&h * &Int::from(3600)) - Rat::from(&m * &Int::from(60));
    let left = if left.is_int() { left } else { crate::num::round_to(&left, 2) };
    let v: Vec<String> = [(Rat::from(h), "hour"), (Rat::from(m), "minute"), (left, "second")].iter().filter(|p| !p.0.is_zero()).map(|p| crate::num::plural(&p.0, p.1)).collect();
    if v.is_empty() { "0 minutes".into() } else { format!("{}{}", if secs.is_neg() { "minus " } else { "" }, v.join(" ")) }
}
pub fn span_unit(w: &str) -> Option<Span> {
    let (m, d, s) = match w {
        "year" | "years" | "yr" | "yrs" | "y" => (12, 0, 0),
        "decade" | "decades" => (120, 0, 0),
        "century" | "centuries" => (1200, 0, 0),
        "month" | "months" | "mo" | "mos" | "mth" | "mths" => (1, 0, 0),
        "week" | "weeks" | "wk" | "wks" => (0, 7, 0),
        "fortnight" | "fortnights" => (0, 14, 0),
        "day" | "days" | "d" => (0, 1, 0),
        "hour" | "hours" | "hr" | "hrs" | "h" => (0, 0, 3600),
        "minute" | "minutes" | "min" | "mins" | "m" => (0, 0, 60),
        "second" | "seconds" | "sec" | "secs" | "s" => (0, 0, 1),
        _ => return None,
    };
    Some(Span { months: r(m), days: r(d), secs: r(s) })
}
/// How a time of day was written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clock {
    /// With am or pm, or as noon or midnight
    Said,
    /// Can only be 24-hour time
    Day24,
    /// 9:30 with nothing to say which half of the day
    Bare,
}
/// A date as written. The year may be missing.
#[derive(Clone, Debug)]
pub enum When {
    Fixed(Date),
    /// Month and day without a year
    Yearless(u8, u8),
    Holiday(&'static str),
    /// 0 = Monday, with the word in front of it: "next", "last", "this" or ""
    Weekday(usize, &'static str),
    /// Numbers that name no real date
    Bad(String),
}
fn month_word(w: &str) -> Option<u8> {
    if w.len() < 3 {
        return None;
    }
    MONTHS.iter().position(|m| {
        let m = m.to_lowercase();
        m == w || &m[..3] == w || (w == "sept" && m == "september")
    }).map(|k| k as u8 + 1)
}
fn weekday_word(w: &str) -> Option<usize> {
    WEEKDAYS.iter().position(|d| {
        let d = d.to_lowercase();
        d == w || (w.len() >= 3 && w.len() < 6 && d.starts_with(w))
    })
}

impl Q {
    pub fn new(text: &str, list: bool, today: Option<Date>) -> Q {
        let t = lex(text, list);
        let cur = t.iter().find_map(|t| t.cur);
        Q { used: vec![false; t.len()], t, today, cur, topic: None, notes: vec![], by_variance: None }
    }
    pub fn claim(&mut self, s: &str) {
        self.topic = Some(s.into());
    }
    pub fn len(&self) -> usize {
        self.t.len()
    }
    pub fn raw(&self, i: usize) -> &str {
        match self.t.get(i) {
            Some(t) if !self.used[i] => &t.raw,
            _ => "",
        }
    }
    /// Length in tokens of a phrase found at `i`, or 0.
    pub fn at(&self, i: usize, phrase: &str) -> usize {
        let mut n = 0;
        for w in phrase.split(' ') {
            if self.raw(i + n) != w {
                return 0;
            }
            n += 1;
        }
        n
    }
    pub fn mark(&mut self, i: usize, n: usize) {
        for k in i..(i + n).min(self.used.len()) {
            self.used[k] = true;
        }
    }
    pub fn find(&self, phrase: &str) -> Option<usize> {
        (0..self.len()).find(|&i| self.at(i, phrase) > 0)
    }
    pub fn has(&self, ps: &[&str]) -> bool {
        ps.iter().any(|p| self.find(p).is_some())
    }
    /// Takes the longest of the phrases that occurs.
    pub fn take(&mut self, ps: &[&str]) -> Option<usize> {
        let (i, n) = ps.iter().filter_map(|p| self.find(p).map(|i| (i, self.at(i, p)))).max_by_key(|m| (m.1, usize::MAX - m.0))?;
        self.mark(i, n);
        Some(i)
    }
    pub fn takes(&mut self, ps: &[&str]) -> bool {
        self.take(ps).is_some()
    }
    /// Takes the word that names the things counted by the number at `i`, as in "5 books". A word
    /// that changes the question, as in "5 except", stays and is reported.
    pub fn noun(&mut self, i: usize) {
        const TELLING: &[&str] = &[
            "except", "excluding", "without", "not", "no", "never", "only", "first", "second", "third", "last", "next", "other", "same", "identical", "alike", "indistinguishable", "different", "distinct", "twice", "once", "times", "each", "every", "either", "neither", "both", "all", "least", "most", "more",
            "less", "fewer", "than", "exactly", "must", "cannot", "together", "apart", "adjacent", "between", "before", "after", "and", "or", "plus", "minus", "half", "double", "even", "odd", "again", "repeated", "from", "ways", "with", "such", "where", "that", "probability", "out", "taken", "how", "many", "what", "when", "are", "is", "at", "among", "into",
        ];
        let w = self.raw(i + 1);
        if w.len() > 2 && w.chars().all(char::is_alphabetic) && !TELLING.contains(&w) {
            self.mark(i + 1, 1);
        }
    }
    /// Words that are fine in this kind of question and change nothing.
    pub fn allow(&mut self, ws: &[&str]) {
        for i in 0..self.len() {
            let t = &self.t[i];
            // "52" may be harmless, but -52, 52% and 52nd are not
            let odd = t.pct || t.ord || t.cur.is_some() || t.num.as_ref().is_some_and(Rat::is_neg);
            if !self.used[i] && !odd && ws.contains(&t.raw.as_str()) {
                self.used[i] = true;
            }
        }
    }
    pub fn is_num(&self, i: usize) -> bool {
        i < self.len() && !self.used[i] && self.t[i].num.is_some()
    }
    pub fn val(&self, i: usize) -> Rat {
        self.t[i].num.clone().unwrap_or_else(Rat::zero)
    }
    /// The value with a percent sign applied: 15% is 3/20.
    pub fn frac(&self, i: usize) -> Rat {
        if self.t[i].pct { self.val(i) / r(100) } else { self.val(i) }
    }
    pub fn nums(&self) -> Vec<usize> {
        (0..self.len()).filter(|&i| self.is_num(i)).collect()
    }
    /// Takes the next unused number that is not a percentage.
    pub fn number(&mut self) -> Option<Rat> {
        let i = self.nums().into_iter().find(|&i| !self.t[i].pct)?;
        self.used[i] = true;
        Some(self.val(i))
    }
    /// An amount of money: marked with a currency if there is one, otherwise the next plain number.
    pub fn amount(&mut self) -> Option<Rat> {
        let n = self.nums();
        let i = n.iter().copied().find(|&i| self.t[i].cur.is_some()).or_else(|| n.iter().copied().find(|&i| !self.t[i].pct && !self.t[i].ord))?;
        self.used[i] = true;
        Some(self.val(i))
    }
    /// The next percentage, as a fraction.
    pub fn percent(&mut self) -> Option<Rat> {
        let i = self.nums().into_iter().find(|&i| self.t[i].pct)?;
        self.used[i] = true;
        Some(self.val(i) / r(100))
    }
    /// The number after one of the phrases: "mean 70", "mean of 70", "mean = 70".
    pub fn after(&mut self, ps: &[&str]) -> Option<Rat> {
        self.after_at(ps).map(|i| self.frac(i))
    }
    pub fn after_at(&mut self, ps: &[&str]) -> Option<usize> {
        const LINK: &[&str] = &["of", "is", "=", "was", ":", "a", "an", "the", "to", "equal", "equals", "are", "about", "(", "at"];
        let mut best: Option<(usize, usize, usize)> = None;
        for p in ps {
            for i in 0..self.len() {
                let n = self.at(i, p);
                if n == 0 {
                    continue;
                }
                let mut j = i + n;
                // "P(2 < X)" does not say that p is 2
                while j < self.len() && j < i + n + 3 && LINK.contains(&self.raw(j)) && !(p.len() == 1 && self.raw(j) == "(") {
                    j += 1;
                }
                if self.is_num(j) && best.is_none_or(|b| n > b.1) {
                    best = Some((i, n, j));
                }
            }
        }
        let (i, _, j) = best?;
        self.mark(i, j - i + 1);
        Some(j)
    }
    /// The number directly before one of the phrases: "5 flips".
    pub fn before(&mut self, ps: &[&str]) -> Option<Rat> {
        let mut best: Option<(usize, usize)> = None;
        for p in ps {
            for i in 0..self.len() {
                let n = if self.is_num(i) { self.at(i + 1, p) } else { 0 };
                if n > best.map_or(0, |b| b.1) {
                    best = Some((i, n));
                }
            }
        }
        let (i, n) = best?;
        self.mark(i, n + 1);
        Some(self.frac(i))
    }
    /// The words that were not understood.
    pub fn leftover(&self) -> Vec<&str> {
        (0..self.len()).filter(|&i| {
            let t = &self.t[i];
            !self.used[i] && (t.num.is_some() || !(FILLER.contains(&t.raw.as_str()) || [",", "?", ".", "!", ";", ":", "(", ")"].contains(&t.raw.as_str()) || (t.raw == "=" && i + 1 >= self.len() - self.t.iter().rev().take_while(|t| t.raw == "?").count())))
        }).map(|i| self.t[i].raw.as_str()).collect()
    }
    /// A length of time starting at token `i`, and how many tokens it covers.
    pub fn span_at(&self, i: usize) -> Option<(Span, usize)> {
        let mut out = Span::zero();
        let mut j = i;
        let unit = |k: usize, chained: bool| -> Option<Span> {
            let w = self.raw(k);
            let ok = match w {
                "m" => chained && self.t[k].tight,
                "d" | "y" => self.t[k].tight,
                _ => true,
            };
            if ok { span_unit(w) } else { None }
        };
        loop {
            let first = j == i;
            let mut k = j;
            if !first {
                // "and" or a comma may join parts
                while matches!(self.raw(k), "and" | ",") && k < j + 2 {
                    k += 1;
                }
            }
            let (amount, u, end) = if self.is_num(k) && !self.t[k].pct && self.t[k].cur.is_none() {
                if self.at(k + 1, "and a half") > 0 && unit(k + 4, false).is_some() {
                    (self.val(k) + fr(1, 2), unit(k + 4, false)?, k + 5)
                } else if let Some(u) = unit(k + 1, !first) {
                    let n = if self.at(k + 2, "and a half") > 0 { (self.val(k) + fr(1, 2), k + 5) } else { (self.val(k), k + 2) };
                    (n.0, u, n.1)
                } else {
                    break;
                }
            } else if first && matches!(self.raw(k), "a" | "an") && span_unit(self.raw(k + 1)).is_some() && self.raw(k + 1).len() > 1 {
                let u = span_unit(self.raw(k + 1))?;
                if self.at(k + 2, "and a half") > 0 { (fr(3, 2), u, k + 5) } else { (r(1), u, k + 2) }
            } else if self.raw(k) == "half" {
                let a = k + 1 + matches!(self.raw(k + 1), "a" | "an") as usize;
                match unit(a, false) {
                    Some(u) => (fr(1, 2), u, a + 1),
                    None => break,
                }
            } else if self.at(k, "quarter of an hour") > 0 {
                (fr(1, 4), span_unit("hour")?, k + 4)
            } else {
                break;
            };
            out.add(&u, &amount);
            j = end;
        }
        (j > i).then_some((out, j - i))
    }
    /// Takes the first length of time that satisfies `ok`.
    pub fn span_if(&mut self, ok: impl Fn(&Span) -> bool) -> Option<Span> {
        for i in 0..self.len() {
            if let Some((s, n)) = self.span_at(i) {
                if ok(&s) {
                    self.mark(i, n);
                    return Some(s);
                }
            }
        }
        None
    }
    pub fn span(&mut self) -> Option<Span> {
        self.span_if(|_| true)
    }
    /// A time of day at token `i`: seconds after midnight, how it was written, tokens used.
    pub fn clock_at(&self, i: usize) -> Option<(i64, Clock, usize)> {
        match self.raw(i) {
            "noon" | "midday" => return Some((43200, Clock::Said, 1)),
            "midnight" => return Some((0, Clock::Said, 1)),
            _ => {}
        }
        if self.at(i, "12 noon") > 0 {
            return Some((43200, Clock::Said, 2));
        }
        if self.at(i, "12 midnight") > 0 {
            return Some((0, Clock::Said, 2));
        }
        if !self.is_num(i) || self.t[i].pct || self.t[i].cur.is_some() || self.t[i].ord {
            return None;
        }
        let two = |k: usize| self.is_num(k) && self.t[k].tight && self.t[k].raw.len() == 2 && self.t[k].num.as_ref().is_some_and(|v| v.is_int() && v < &r(60));
        let (mut h, mut m, mut s, mut n) = (self.val(i), 0, 0, 1);
        let mut colon = false;
        if self.raw(i + 1) == ":" && self.t[i + 1].tight && two(i + 2) {
            m = self.val(i + 2).to_i64()?;
            n = 3;
            colon = true;
            if self.raw(i + 3) == ":" && self.t[i + 3].tight && two(i + 4) {
                s = self.val(i + 4).to_i64()?;
                n = 5;
            }
        } else if let Some((a, b)) = self.t[i].raw.split_once('.') {
            // 3.30pm
            if b.len() == 2 && matches!(self.raw(i + 1), "am" | "pm") {
                h = Rat::parse(a)?;
                m = b.parse().ok().filter(|m| *m < 60)?;
            }
        }
        let mut h = h.to_i64()?;
        let mut said = false;
        let w = self.raw(i + n).to_string();
        if w == "am" || w == "pm" {
            if !(1..=12).contains(&h) {
                return None;
            }
            h = h % 12 + if w == "pm" { 12 } else { 0 };
            n += 1;
            said = true;
        } else if w == "oclock" {
            n += 1;
        } else if !colon {
            return None;
        }
        if !(0..24).contains(&h) {
            return None;
        }
        // Hours of 13 and up, or a leading zero, can only be 24-hour time
        let kind = if said { Clock::Said } else if h > 12 || h == 0 || self.t[i].raw.starts_with('0') { Clock::Day24 } else { Clock::Bare };
        Some((h * 3600 + m * 60 + s, kind, n))
    }
    /// A date at token `i` and how many tokens it covers.
    pub fn date_at(&mut self, i: usize) -> Option<(When, usize)> {
        let w = self.raw(i).to_string();
        let year = |q: &Q, k: usize| -> Option<i64> {
            if !q.is_num(k) || q.t[k].ord || q.t[k].pct || q.t[k].cur.is_some() || !q.t[k].raw.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            // A number that counts something ("12 25 days") is not a year
            let v = q.val(k).to_i64()?;
            (q.t[k].raw.len() == 4 || (q.t[k].raw.len() == 3)).then_some(v).filter(|_| span_unit(q.raw(k + 1)).is_none())
        };
        let make = |y: i64, m: i64, d: i64| match Date::new(y.clamp(-1, 99_999) as i32, m.clamp(0, 99) as u8, d.clamp(0, 99) as u8) {
            Ok(d) => When::Fixed(d),
            Err(e) => When::Bad(e),
        };
        let small = |q: &Q, k: usize| if q.is_num(k) && !q.t[k].pct && q.t[k].cur.is_none() && q.t[k].raw.len() <= 2 { q.val(k).to_i64() } else { None };
        if let (Some(t), true) = (self.today, matches!(w.as_str(), "today" | "now" | "tomorrow" | "yesterday")) {
            let k = match w.as_str() { "tomorrow" => 1, "yesterday" => -1, _ => 0 };
            return Some((t.add_days(k).map_or_else(When::Bad, When::Fixed), 1));
        }
        if matches!(w.as_str(), "today" | "now" | "tomorrow" | "yesterday") {
            return Some((When::Bad(NO_TODAY.into()), 1));
        }
        // Holidays, optionally with a year
        for h in HOLIDAYS {
            let n = self.at(i, h);
            if n > 0 {
                let k = i + n + (self.raw(i + n) == "in" || self.raw(i + n) == "of" || self.raw(i + n) == ",") as usize;
                if let Some(y) = year(self, k) {
                    return Some((holiday_date(h, y), k + 1 - i));
                }
                if self.raw(i + n) == "day" {
                    return Some((When::Holiday(h), n + 1));
                }
                return Some((When::Holiday(h), n));
            }
        }
        if self.at(i, "4 of july") > 0 || self.at(i, "4 july") > 0 && year(self, i + 2).is_none() {
            let n = if self.raw(i + 1) == "of" { 3 } else { 2 };
            if year(self, i + n).is_none() && self.raw(i + n) != "," {
                return Some((When::Yearless(7, 4), n));
            }
        }
        // 2024-03-05
        let sep = |q: &Q, k: usize, s: &str| q.raw(k) == s && q.t[k].tight;
        for s in ["-", "/", "."] {
            if self.is_num(i) && sep(self, i + 1, s) && self.is_num(i + 2) && sep(self, i + 3, s) && self.is_num(i + 4) && !self.t[i].ord {
                let (a, b, c) = (self.val(i).to_i64()?, self.val(i + 2).abs().to_i64()?, self.val(i + 4).abs().to_i64()?);
                if self.t[i].raw.len() == 4 {
                    return Some((make(a, b, c), 5));
                }
                let y = match self.t[i + 4].raw.len() {
                    4 => c,
                    2 => {
                        let y = if c < 70 { 2000 + c } else { 1900 + c };
                        self.notes.push(format!("The year {:02} was read as {y}", c));
                        y
                    }
                    _ => return None,
                };
                return Some((self.slashed(a, b, y, s), 5));
            }
        }
        // 5.3.2024 is lexed as 5.3 . 2024
        // Friday, 5 March 2024
        if let Some(k) = weekday_word(&w) {
            let skip = 1 + (self.raw(i + 1) == ",") as usize + matches!(self.raw(i + 1), "the") as usize;
            if self.is_num(i + skip) || month_word(self.raw(i + skip)).is_some() {
                if let Some((d, n)) = self.date_at(i + skip) {
                    if let When::Fixed(x) = d {
                        if x.weekday() != k {
                            return Some((When::Bad(format!("{x} is a {}, not a {}, so please check which one you mean", x.weekday_name(), WEEKDAYS[k])), n + skip));
                        }
                    }
                    if !matches!(d, When::Weekday(..)) {
                        return Some((d, n + skip));
                    }
                }
            }
            return Some((When::Weekday(k, ""), 1));
        }
        if let (word @ ("next" | "last" | "this" | "coming"), Some(k)) = (w.as_str(), weekday_word(self.raw(i + 1))) {
            return Some((When::Weekday(k, match word { "next" => "next", "last" => "last", _ => "this" }), 2));
        }
        // March 5, 2024; March 5
        if let Some(m) = month_word(&w) {
            let j = i + 1 + (self.raw(i + 1) == "the") as usize;
            if let Some(d) = small(self, j).filter(|_| span_unit(self.raw(j + 1)).is_none() && self.raw(j + 1) != ":") {
                let k = j + 1 + (self.raw(j + 1) == "," || self.raw(j + 1) == "of" || self.raw(j + 1) == "in") as usize;
                return Some(match year(self, k) {
                    Some(y) => (make(y, m as i64, d), k + 1 - i),
                    None => (yearless(m, d), j + 1 - i),
                });
            }
            return None;
        }
        // 5 March 2024; the 5th of March
        if let Some(d) = small(self, i) {
            let j = i + 1 + (self.raw(i + 1) == "of") as usize;
            if let Some(m) = month_word(self.raw(j)) {
                let k = j + 1 + (self.raw(j + 1) == "," || self.raw(j + 1) == "in") as usize;
                return Some(match year(self, k) {
                    Some(y) => (make(y, m as i64, d), k + 1 - i),
                    None => (yearless(m, d), j + 1 - i),
                });
            }
        }
        None
    }
    /// Whether another date in the text, such as 25/12/2024, can only have been written day first
    /// (true) or month first (false).
    fn day_first(&self) -> Option<bool> {
        let n = |k: usize| self.t.get(k).filter(|t| t.raw.len() <= 2).and_then(|t| t.num.as_ref()).and_then(|v| v.to_i64());
        let mut seen = None;
        for i in 0..self.len().saturating_sub(4) {
            let sep = &self.t[i + 1].raw;
            if !matches!(sep.as_str(), "/" | "-" | ".") || &self.t[i + 3].raw != sep || self.t[i + 4].num.is_none() {
                continue;
            }
            match (n(i), n(i + 2)) {
                (Some(a), Some(b)) if a > 12 && b <= 12 => seen = seen.or(Some(true)),
                (Some(a), Some(b)) if b > 12 && a <= 12 => seen = seen.or(Some(false)),
                _ => {}
            }
        }
        seen
    }
    /// 3/4/2024 is 4 March in the United States and 3 April in most other places.
    fn slashed(&mut self, a: i64, b: i64, y: i64, sep: &str) -> When {
        let dayfirst = self.day_first();
        let us = sep != "." && dayfirst != Some(true);
        let mk = |m: i64, d: i64| Date::new(y as i32, m.clamp(0, 99) as u8, d.clamp(0, 99) as u8);
        let (first, second) = if us { (mk(a, b), mk(b, a)) } else { (mk(b, a), mk(a, b)) };
        match (first, second) {
            (Ok(d), Ok(e)) if d != e && dayfirst.is_some() => {
                self.notes.push(format!("{a}{sep}{b}{sep}{y} was read as {d}, in the same order as the other date"));
                When::Fixed(d)
            }
            (Ok(d), Ok(e)) if d != e => {
                self.notes.push(format!("{a}{sep}{b}{sep}{y} was read as {d}, the {} order; written {} it would be {e}. Use {} to avoid doubt", if us { "month-first United States" } else { "day-first" }, if us { "day first" } else { "month first" }, d.iso()));
                When::Fixed(d)
            }
            (Ok(d), _) => When::Fixed(d),
            (_, Ok(d)) => When::Fixed(d),
            (Err(e), _) => When::Bad(e),
        }
    }
    /// Every date in the text, in order.
    pub fn dates(&mut self) -> Vec<When> {
        let mut out = vec![];
        let mut i = 0;
        while i < self.len() {
            if self.used[i] {
                i += 1;
                continue;
            }
            match self.date_at(i) {
                Some((d, n)) => {
                    self.mark(i, n);
                    out.push(d);
                    i += n;
                }
                None => i += 1,
            }
        }
        out
    }
}
pub const NO_TODAY: &str = "I need to know today's date for this, and it was not given to me";
fn yearless(m: u8, d: i64) -> When {
    // 2024 is a leap year, so 29 February is accepted here
    match Date::new(2024, m, d.clamp(0, 99) as u8) {
        Ok(_) => When::Yearless(m, d as u8),
        Err(_) => When::Bad(format!("{} never has a day {d}", MONTHS[m as usize - 1])),
    }
}
pub fn holiday_date(h: &str, y: i64) -> When {
    match holiday(h, y.clamp(0, 99_999) as i32) {
        Some(h) => h.date.map_or_else(|| When::Bad(format!("There is no {} in {y}", h.name)), When::Fixed),
        None => When::Bad("I don't know that holiday".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn show(s: &str, list: bool) -> String {
        lex(s, list).iter().map(|t| match &t.num {
            Some(n) => format!("{}{n}{}{}", t.cur.map(String::from).unwrap_or_default(), if t.pct { "%" } else { "" }, if t.ord { "th" } else { "" }),
            None => t.raw.clone(),
        }).collect::<Vec<_>>().join(" ")
    }
    #[test]
    fn tokens() {
        for (s, list, want) in [
            ("mortgage 300,000 at 6.5%", false, "mortgage 300000 at 13/2%"),
            ("mean of 1,2,3", true, "mean of 1 , 2 , 3"),
            ("mean of 100,200,300", true, "mean of 100 , 200 , 300"),
            ("mean of 1,000, 2,000, 3,500", true, "mean of 1000 , 2000 , 3500"),
            ("mean of 1,000 and 2,000", true, "mean of 1000 and 2000"),
            ("mean of -1, -2.5 and 3", true, "mean of -1 , -5/2 and 3"),
            ("5-3", false, "5 - 3"),
            ("2024-03-05", false, "2024 - 3 - 5"),
            ("$1.5 million, $2m, 300k, 2 dozen", false, "$1500000 , $2000000 , 300000 , 24"),
            ("twenty five and two hundred and six thousand", false, "25 and 206000"),
            ("one two three", false, "1 2 3"),
            ("3/4 and 2 1/2 but 3/4/2024", false, "3/4 and 5/2 but 3 / 4 / 2024"),
            ("chi-square two-sided 30-year 3d6 d20", false, "chi square 2 sided 30 year 3 d 6 d 20"),
            ("9am-5pm, 5:30 p.m.", false, "9 am - 5 pm , 5 : 30 pm"),
            ("95th 1e-3 fifteen percent 50 cents 80 dollars", false, "95th 1/1000 15% $1/2 $80"),
            ("P(-1<Z<=1)", true, "p ( -1 < z ≤ 1 )"),
            ("a hundred", false, "a 100"),
        ] {
            assert_eq!(show(s, list), want, "{s}");
        }
    }
    #[test]
    fn spans_and_clocks() {
        use Clock::*;
        let span = |s: &str| Q::new(s, false, None).span().map(|s| s.words()).unwrap_or_default();
        for (s, want) in [
            ("2 hours 45 minutes", "2 hours 45 minutes"), ("2h45m", "2 hours 45 minutes"), ("an hour and a half", "1 hour 30 minutes"), ("half an hour", "30 minutes"), ("2 and a half hours", "2 hours 30 minutes"),
            ("2 1/2 hours", "2 hours 30 minutes"), ("30 years", "30 years"), ("1 year and 6 months", "1 year and 6 months"), ("3 weeks", "3 weeks"), ("8 days", "8 days"), ("a day", "1 day"), ("5 m", ""), ("90 secs", "1 minute 30 seconds"), ("18 months", "1 year and 6 months"),
        ] {
            assert_eq!(span(s), want, "{s}");
        }
        let clock = |s: &str| Q::new(s, false, None).clock_at(0).map(|c| (c.0, c.1));
        for (s, want) in [("3pm", Some((54000, Said))), ("12am", Some((0, Said))), ("12:15 pm", Some((44100, Said))), ("17:05", Some((61500, Day24))), ("9:05", Some((32700, Bare))), ("13pm", None), ("5:75pm", None), ("25:00", None), ("3.30pm", Some((55800, Said))), ("noon", Some((43200, Said))), ("5", None)] {
            assert_eq!(clock(s), want, "{s}");
        }
    }
    #[test]
    fn dates() {
        let t = Date::parse_iso("2026-12-23").ok();
        let f = |s: &str| match Q::new(s, false, t).dates().as_slice() {
            [When::Fixed(d)] => d.iso(),
            [When::Yearless(m, d)] => format!("{m}-{d}"),
            [When::Holiday(h)] => h.to_string(),
            [When::Weekday(k, w)] => format!("{w} {k}"),
            [When::Bad(e)] => format!("bad: {e}"),
            v => format!("{} dates", v.len()),
        };
        for (s, want) in [
            ("March 5, 2024", "2024-03-05"), ("5th of march 2024", "2024-03-05"), ("5 Mar 2024", "2024-03-05"), ("2024-03-05", "2024-03-05"), ("2024/3/5", "2024-03-05"), ("3/5/2024", "2024-03-05"), ("25/12/2024", "2024-12-25"),
            ("3/5/24", "2024-03-05"), ("the 5th of march", "3-5"), ("dec 25", "12-25"), ("christmas 2027", "2027-12-25"), ("christmas", "christmas"), ("valentine's day", "valentines day"), ("tomorrow", "2026-12-24"),
            ("Tuesday, March 5, 2024", "2024-03-05"), ("next friday", "next 4"), ("july 4th 1776", "1776-07-04"), ("4th of july", "7-4"), ("4 july 1776", "1776-07-04"), ("nothing here", "0 dates"), ("may i ask", "0 dates"),
        ] {
            assert_eq!(f(s), want, "{s}");
        }
        assert!(f("Friday, March 5 2024").contains("is a Tuesday"));
        assert!(f("february 30 2024").contains("29 days"));
        assert!(f("30 february").contains("never"));
    }
}
