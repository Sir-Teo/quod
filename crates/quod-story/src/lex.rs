//! From letters to words, numbers and times of day.
use quod_num::{Int, Rat};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Word,
    Num(Rat),
    /// Minutes after midnight. `half` is false if it can also be twelve hours later
    Time(i64, bool),
    Ordinal(i64),
    Ratio(Vec<Rat>),
    Mark,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub w: String,
    pub raw: String,
    pub k: Kind,
    /// Written with a capital letter
    pub cap: bool,
    /// The first word of its sentence
    pub first: bool,
}
impl Token {
    pub fn num(&self) -> Option<&Rat> {
        match &self.k { Kind::Num(r) => Some(r), _ => None }
    }
    pub fn mark(&self) -> bool {
        self.k == Kind::Mark
    }
}
#[derive(Clone, Debug)]
pub struct Sentence {
    pub toks: Vec<Token>,
    pub text: String,
    pub asks: bool,
}
const SMALL: &str = "zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen";
const TENS: &str = "twenty thirty forty fifty sixty seventy eighty ninety";
const ORDS: &str = "zeroth first second third fourth fifth sixth seventh eighth ninth tenth eleventh twelfth";
pub const ORDINALS: [&str; 13] = ["zeroth", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];
fn place(w: &str, list: &str) -> Option<i64> {
    list.split(' ').position(|x| x == w).map(|i| i as i64)
}
pub fn small(w: &str) -> Option<i64> {
    place(w, SMALL).or_else(|| place(w, TENS).map(|i| 10 * i + 20))
}
pub fn int(n: i64) -> Rat {
    Rat::from(n)
}
/// "1,250.50" and "3/4"
fn figures(s: &str) -> Option<Rat> {
    if let Some((a, b)) = s.split_once('/') {
        let (a, b) = (figures(a)?, figures(b)?);
        return (!b.is_zero()).then(|| &a / &b);
    }
    if !s.starts_with(|c: char| c.is_ascii_digit()) || !s.ends_with(|c: char| c.is_ascii_digit()) { return None }
    let (a, b) = s.split_once('.').unwrap_or((s, ""));
    let parts: Vec<&str> = a.split(',').collect();
    if parts.len() > 1 && (parts[0].len() > 3 || parts[1..].iter().any(|p| p.len() != 3)) { return None }
    let digits = parts.concat() + b;
    if digits.len() > 30 || !digits.bytes().all(|c| c.is_ascii_digit()) { return None }
    let ten = Int::from(10).pow(b.len() as u64);
    Some(Rat::new(Int::parse(&digits)?, ten))
}
fn word(raw: &str) -> Token {
    let w = raw.to_lowercase();
    let cap = raw.starts_with(|c: char| c.is_uppercase());
    Token { w, raw: raw.into(), k: Kind::Word, cap, first: false }
}
fn made(raw: &str, w: &str, k: Kind) -> Token {
    Token { w: w.into(), raw: raw.into(), k, cap: false, first: false }
}
fn clock(s: &str) -> Option<(i64, bool)> {
    let (h, m) = s.split_once(':')?;
    if m.len() != 2 || h.is_empty() || h.len() > 2 { return None }
    let (hh, mm) = (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?);
    (hh < 25 && mm < 60).then_some((hh * 60 + mm, hh > 12 || hh == 0 || h.starts_with('0')))
}
/// One written word into one or several
fn piece(raw: &str, out: &mut Vec<Token>) {
    let low = raw.to_lowercase();
    if raw.is_empty() { return }
    if let Some((t, sure)) = clock(raw) { return out.push(made(raw, raw, Kind::Time(t, sure))) }
    if raw.contains(':') {
        let ps: Option<Vec<Rat>> = raw.split(':').map(figures).collect();
        if let Some(ps) = ps { return out.push(made(raw, raw, Kind::Ratio(ps))) }
    }
    for (sign, name) in [('$', "dollars"), ('€', "euros"), ('£', "pounds")] {
        if let Some(r) = raw.strip_prefix(sign).or_else(|| raw.strip_suffix(sign)) {
            if let Some(n) = figures(r) {
                out.push(made(raw, r, Kind::Num(n)));
                return out.push(made(raw, name, Kind::Word));
            }
        }
    }
    if let Some(r) = raw.strip_suffix('%') {
        if !r.is_empty() { piece(r, out) }
        return out.push(made(raw, "percent", Kind::Word));
    }
    if let Some(n) = figures(raw) { return out.push(made(raw, raw, Kind::Num(n))) }
    for e in ["st", "nd", "rd", "th"] {
        if let Some(n) = low.strip_suffix(e).and_then(|r| r.parse::<i64>().ok()) { return out.push(made(raw, &low, Kind::Ordinal(n))) }
    }
    // 30cm, 5pm
    let cut = raw.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(0);
    if cut > 0 && raw[cut..].chars().all(|c| c.is_alphabetic() || c == '/') && raw.len() - cut > 1 || cut > 0 && ["m", "g", "l"].contains(&&low[cut.min(low.len())..]) {
        if let Some(n) = figures(&raw[..cut]) {
            out.push(made(&raw[..cut], &raw[..cut], Kind::Num(n)));
            return out.push(word(&raw[cut..]));
        }
    }
    if let Some((a, b)) = raw.split_once('-') {
        if let (Some(x), Some(y)) = (small(&a.to_lowercase()).filter(|x| *x >= 20), small(&b.to_lowercase()).filter(|y| (1..10).contains(y))) {
            return out.push(made(raw, &low, Kind::Num(int(x + y))));
        }
        if figures(a).is_some() || small(&a.to_lowercase()).is_some() {
            piece(a, out);
            return b.split('-').for_each(|b| piece(b, out));
        }
        if matches!(b.to_lowercase().as_str(), "fifths" | "eighths" | "quarters" | "thirds" | "third" | "half") {
            piece(a, out);
            return piece(b, out);
        }
    }
    if let Some(n) = small(&low) { return out.push(made(raw, &low, Kind::Num(int(n)))) }
    if let Some(r) = low.strip_suffix("n't") {
        let r = match r { "wo" => "will", "ca" => "can", r => r };
        out.push(word(r));
        return out.push(word("not"));
    }
    for (e, f) in [("'s", "'s"), ("'re", "are"), ("'ve", "have"), ("'ll", "will"), ("'m", "am"), ("'d", "would"), ("s'", "'s")] {
        if low.ends_with(e) && low.len() > e.len() {
            out.push(word(&raw[..raw.len() - e.len() + usize::from(e == "s'")]));
            return out.push(word(f));
        }
    }
    out.push(word(raw))
}
/// The story in sentences. None: a letter or sign that has no meaning here
pub fn sentences(text: &str) -> Vec<Sentence> {
    let text = text.replace(['\u{2019}', '\u{2018}'], "'").replace(['\u{201c}', '\u{201d}', '"'], "").replace(['\u{2013}', '\u{2014}'], " - ");
    let mut all = vec![];
    let mut toks: Vec<Token> = vec![];
    let mut said = String::new();
    for raw in text.split_whitespace() {
        said.push_str(raw);
        said.push(' ');
        let mut r = raw;
        while let Some(x) = r.strip_prefix('(') { r = x; toks.push(made("(", "(", Kind::Mark)) }
        let mut tail = vec![];
        let short = ["Mr.", "Mrs.", "Ms.", "Dr.", "St."].contains(&r);
        while !short && r.len() > 1 && r.ends_with(['.', ',', '?', '!', ';', ':', ')']) && !r.ends_with(".m.") {
            tail.push(&r[r.len() - 1..]);
            r = &r[..r.len() - 1];
        }
        if r == "-" { toks.push(made("-", ",", Kind::Mark)) } else { piece(r.trim_end_matches(if short { '.' } else { '\0' }), &mut toks) }
        for m in tail.into_iter().rev() {
            if m == "." || m == "?" || m == "!" {
                if !toks.is_empty() { all.push(Sentence { toks: std::mem::take(&mut toks), text: said.trim().into(), asks: m == "?" }) }
                said.clear();
            } else { toks.push(made(m, if m == ":" || m == ";" { ";" } else { m }, Kind::Mark)) }
        }
    }
    if !toks.is_empty() { all.push(Sentence { toks, text: said.trim().into(), asks: false }) }
    for s in &mut all {
        s.toks = numbers(std::mem::take(&mut s.toks));
        if let Some(t) = s.toks.first_mut() { t.first = true }
    }
    all
}
/// "two hundred and five", "a dozen", "two and a half", "3 pm", "half past eight"
fn numbers(t: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = vec![];
    let mut i = 0;
    let w = |i: usize| t.get(i).map_or("", |x: &Token| x.w.as_str());
    let n = |i: usize| t.get(i).and_then(|x| x.num().cloned());
    let raw = |a: usize, b: usize| t[a..b].iter().map(|x| x.raw.as_str()).collect::<Vec<_>>().join(" ");
    while i < t.len() {
        // "exactly 8 weeks", "only 18": the number is the same
        if ["exactly", "only", "just", "precisely"].contains(&w(i)) && (n(i + 1).is_some() || matches!(t.get(i + 1).map(|x| &x.k), Some(Kind::Time(..)))) { i += 1; continue }
        // Times of day
        if w(i) == "half" && w(i + 1) == "past" {
            if let Some(h) = n(i + 2).and_then(|h| h.to_i64()).filter(|h| (1..13).contains(h)) {
                out.push(made(&raw(i, i + 3), "half past", Kind::Time(h * 60 + 30, false)));
                i += 3;
                continue;
            }
        }
        if w(i) == "quarter" && ["past", "to"].contains(&w(i + 1)) {
            if let Some(h) = n(i + 2).and_then(|h| h.to_i64()).filter(|h| (1..13).contains(h)) {
                if w(i.wrapping_sub(1)) == "a" { out.pop(); }
                out.push(made(&raw(i, i + 3), "quarter", Kind::Time(h * 60 + if w(i + 1) == "to" { -15 } else { 15 }, false)));
                i += 3;
                continue;
            }
        }
        if w(i) == "noon" || w(i) == "midday" || w(i) == "midnight" {
            out.push(made(&t[i].raw, w(i), Kind::Time(if w(i) != "midnight" { 720 } else { 0 }, true)));
            i += 1;
            continue;
        }
        let hour = match &t[i].k { Kind::Time(m, _) => Some(*m), Kind::Num(r) => r.to_i64().filter(|h| (0..25).contains(h)).map(|h| h * 60), _ => None };
        if let Some(m) = hour {
            let next = w(i + 1).replace('.', "");
            if (next == "am" || next == "pm") && (60..780).contains(&m) {
                let m = m % 720 + if next == "pm" { 720 } else { 0 };
                out.push(made(&raw(i, i + 2), "time", Kind::Time(m, true)));
                i += 2;
                continue;
            }
            if next == "o'clock" {
                let long = match w(i + 2) { "in" if w(i + 4) == "morning" => Some(0), "in" if w(i + 4) == "evening" || w(i + 4) == "afternoon" => Some(720), "at" if w(i + 3) == "night" => Some(720), _ => None };
                let sure = long.is_some() || m > 720;
                out.push(made(&raw(i, i + 2), "time", Kind::Time(if sure && m <= 720 { m % 720 + long.unwrap_or(0) } else { m }, sure)));
                i += 2;
                continue;
            }
        }
        // Numbers in words
        let art = ["a", "an"].contains(&w(i));
        let start = i;
        let at = if art && ["hundred", "thousand", "million", "dozen"].contains(&w(i + 1)) { i + 1 } else { i };
        let mut v = if at > i { Some(int(1)) } else { n(i) };
        if v.is_none() && ["hundred", "thousand", "dozen"].contains(&w(i)) && i > 0 && w(i - 1) == "the" { v = None }
        if let Some(mut x) = v.take() {
            let mut j = if at > i { at } else { i + 1 };
            let mut total = int(0);
            let mut words = at > i;
            loop {
                let by = match w(j) { "hundred" => 100, "thousand" => 1000, "million" => 1_000_000, "dozen" => 12, _ => 0 };
                if by == 0 { break }
                words = true;
                x = &x * &int(by);
                if by >= 1000 { total = &total + &x; x = int(0) }
                j += 1;
                let k = if w(j) == "and" { j + 1 } else { j };
                if by == 12 { break }
                match (n(k), small(w(k))) { (Some(y), Some(_)) if y < int(100) => { x = &x + &y; j = k + 1 } _ => break }
            }
            x = &x + &total;
            if w(j) == "and" && w(j + 1) == "a" && ["half", "quarter"].contains(&w(j + 2)) {
                x = &x + &Rat::frac(1, if w(j + 2) == "half" { 2 } else { 4 });
                j += 3;
                words = true;
            }
            if words {
                let r = raw(start, j);
                out.push(made(&r, &r.to_lowercase(), Kind::Num(x)));
            } else { out.push(t[i].clone()) }
            i = j;
            continue;
        }
        out.push(match place(w(i), ORDS) { Some(k) if k > 3 => Token { k: Kind::Ordinal(k), ..t[i].clone() }, _ => t[i].clone() });
        i += 1;
    }
    out
}
