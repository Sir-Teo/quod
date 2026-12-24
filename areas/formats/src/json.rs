//! JSON as RFC 8259 has it, both ways. What is no JSON is refused with the place of the first mistake.
use crate::guess::{self, Cell};
use quod_area::tables::Table;
use quod_area::{say, Cx, No, Out, Say, R};
use quod_expr::Expr;
use quod_num::Int;
use std::fmt::Write;

#[derive(Debug)]
pub enum Json {
    Null,
    Truth(bool),
    Int(Int),
    Real(f64),
    Text(String),
    List(Vec<Json>),
    /// In the order of the text. A name that comes twice has the last of its values, as in other programs.
    Object(Vec<(String, Json)>),
}
/// Lists in lists in lists ... so deep and no deeper.
const DEEP: usize = 200;
/// A whole number has at most so many digits: reading takes time that grows with their square.
const LONG: usize = 5000;
pub struct Reader<'a> {
    t: &'a str,
    i: usize,
    deep: usize,
    /// A name that stood twice in one object.
    pub twice: Option<String>,
}
type J<T = Json> = Result<T, Say>;
impl<'a> Reader<'a> {
    pub fn new(t: &'a str) -> Reader<'a> {
        Reader { t: t.strip_prefix('\u{feff}').unwrap_or(t), i: 0, deep: 0, twice: None }
    }
    fn bad<T>(&self, what: &str) -> J<T> {
        let before = &self.t[..self.i];
        let line = before.bytes().filter(|b| *b == b'\n').count() + 1;
        let place = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
        Err(say!("This is no valid JSON. In line {line} at place {place} {what}", line, place, what))
    }
    fn space(&mut self) {
        while matches!(self.t.as_bytes().get(self.i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        self.t.as_bytes().get(self.i).copied()
    }
    /// The only value of the text.
    pub fn whole(&mut self) -> J {
        let v = self.value()?;
        self.space();
        if self.i < self.t.len() { self.bad("something follows after the end") } else { Ok(v) }
    }
    fn value(&mut self) -> J {
        self.space();
        match self.peek() {
            None => self.bad("the text ends too early"),
            Some(b'"') => self.text().map(Json::Text),
            Some(b'[') => self.nested(|r| {
                let mut v = vec![];
                r.items(b']', |r| { v.push(r.value()?); Ok(()) })?;
                Ok(Json::List(v))
            }),
            Some(b'{') => self.nested(|r| {
                let mut v: Vec<(String, Json)> = vec![];
                r.items(b'}', |r| {
                    r.space();
                    if r.peek() != Some(b'"') {
                        return r.bad("a name in quotes is expected");
                    }
                    let k = r.text()?;
                    r.space();
                    if r.peek() != Some(b':') {
                        return r.bad("a colon is expected");
                    }
                    r.i += 1;
                    let x = r.value()?;
                    v.push((k, x));
                    Ok(())
                })?;
                Ok(Json::Object(r.once(v)))
            }),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => {
                for (w, v) in [("true", Json::Truth(true)), ("false", Json::Truth(false)), ("null", Json::Null)] {
                    if self.t[self.i..].starts_with(w) {
                        self.i += w.len();
                        return Ok(v);
                    }
                }
                self.bad("a value is expected")
            }
        }
    }
    fn once(&mut self, v: Vec<(String, Json)>) -> Vec<(String, Json)> {
        let mut last = std::collections::HashMap::new();
        v.iter().enumerate().for_each(|(k, x)| if last.insert(x.0.clone(), k).is_some() { self.twice.get_or_insert_with(|| x.0.clone()); });
        if last.len() == v.len() {
            return v;
        }
        v.into_iter().enumerate().filter(|(k, x)| last.get(&x.0) == Some(k)).map(|x| x.1).collect()
    }
    fn nested(&mut self, f: impl FnOnce(&mut Self) -> J) -> J {
        self.deep += 1;
        if self.deep > DEEP {
            return Err(say!("This JSON has more than {n} brackets inside of each other", n = DEEP));
        }
        self.i += 1;
        let v = f(self)?;
        self.deep -= 1;
        Ok(v)
    }
    fn items(&mut self, end: u8, mut one: impl FnMut(&mut Self) -> J<()>) -> J<()> {
        self.space();
        if self.peek() == Some(end) {
            self.i += 1;
            return Ok(());
        }
        loop {
            one(self)?;
            self.space();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(c) if c == end => { self.i += 1; return Ok(()) }
                None => return self.bad("the text ends before a bracket is closed"),
                _ => return self.bad("a comma or the closing bracket is expected"),
            }
        }
    }
    fn number(&mut self) -> J {
        let b = self.t.as_bytes();
        let from = self.i;
        let run = |i: &mut usize| { let s = *i; while b.get(*i).is_some_and(u8::is_ascii_digit) { *i += 1 } *i - s };
        let mut i = from + (b[from] == b'-') as usize;
        let first = b.get(i).copied();
        let n = run(&mut i);
        if n == 0 || n > 1 && first == Some(b'0') {
            return self.bad("a number is written wrongly");
        }
        let mut real = false;
        if b.get(i) == Some(&b'.') {
            i += 1;
            real = true;
            if run(&mut i) == 0 {
                return self.bad("a number is written wrongly");
            }
        }
        if matches!(b.get(i), Some(b'e' | b'E')) {
            i += 1 + matches!(b.get(i + 1), Some(b'+' | b'-')) as usize;
            real = true;
            if run(&mut i) == 0 {
                return self.bad("a number is written wrongly");
            }
        }
        let t = &self.t[from..i];
        if !real {
            if n > LONG {
                return self.bad("a whole number has too many digits");
            }
            self.i = i;
            return match Int::parse(t) { Some(n) => Ok(Json::Int(n)), None => self.bad("a number is written wrongly") };
        }
        match t.parse::<f64>() {
            Ok(x) if x.is_finite() => { self.i = i; Ok(Json::Real(x)) }
            _ => self.bad("a number is too large"),
        }
    }
    fn text(&mut self) -> J<String> {
        let b = self.t.as_bytes();
        self.i += 1;
        let mut s = String::new();
        loop {
            let from = self.i;
            while b.get(self.i).is_some_and(|c| !matches!(c, b'"' | b'\\') && *c >= 0x20) {
                self.i += 1;
            }
            s += &self.t[from..self.i];
            match b.get(self.i) {
                Some(b'"') => { self.i += 1; return Ok(s) }
                Some(b'\\') => {
                    let c = b.get(self.i + 1).copied();
                    self.i += 2;
                    match c {
                        Some(b'n') => s.push('\n'),
                        Some(b't') => s.push('\t'),
                        Some(b'r') => s.push('\r'),
                        Some(b'b') => s.push('\u{8}'),
                        Some(b'f') => s.push('\u{c}'),
                        Some(c @ (b'"' | b'\\' | b'/')) => s.push(c as char),
                        Some(b'u') => {
                            let a = self.hex()?;
                            // A sign beyond the first 65536 is written as two halves
                            let c = if (0xd800..0xdc00).contains(&a) && b.get(self.i..self.i + 2) == Some(b"\\u") {
                                self.i += 2;
                                let l = self.hex()?;
                                if (0xdc00..0xe000).contains(&l) { char::from_u32(0x10000 + ((a - 0xd800) << 10) + (l - 0xdc00)) } else { None }
                            } else { char::from_u32(a) };
                            match c { Some(c) => s.push(c), None => return self.bad("half of a sign stands alone") }
                        }
                        _ => { self.i -= 2; return self.bad("a backslash has no meaning") }
                    }
                }
                Some(_) => return self.bad("a line end or another control sign stands inside quotes"),
                None => return self.bad("the text ends inside quotes"),
            }
        }
    }
    fn hex(&mut self) -> J<u32> {
        match self.t.get(self.i..self.i + 4).filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|h| u32::from_str_radix(h, 16).ok()) {
            Some(v) => { self.i += 4; Ok(v) }
            None => self.bad("four hexadecimal digits are expected"),
        }
    }
}
/// The value of a text, and a remark if a name was given twice.
pub fn read(cx: &mut Cx, t: &str) -> R<Json> {
    cx.spend(30 * t.len() as u64)?;
    let _room = cx.room(8 * t.len() as u64)?;
    let mut r = Reader::new(t);
    match r.whole() {
        Err(m) => cx.refuse(No::Input, m),
        Ok(v) => {
            if let Some(n) = r.twice {
                cx.note(say!("The name {n} stands twice in the same object, and the last value counts", n = guess::shown(&n)));
            }
            Ok(v)
        }
    }
}
/// The same JSON with one value in each line. Names, numbers and their order stay as they are.
pub fn pretty(cx: &mut Cx, a: &[Expr]) -> R {
    let j = read(cx, a[0].as_str().unwrap_or(""))?;
    let mut s = String::new();
    match write(&expr(&j, true), Some(0), &mut s) { Ok(()) => Ok(Out::Done(Expr::str(s))), Err(_) => cx.refuse(No::Input, "This JSON cannot be written again") }
}
/// Whether a text is JSON, and in a remark where it fails.
pub fn valid(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    cx.spend(30 * t.len() as u64)?;
    let _room = cx.room(8 * t.len() as u64)?;
    let mut r = Reader::new(t);
    let v = r.whole();
    match (&v, r.twice) {
        (Err(m), _) => cx.note(m.clone()),
        (_, Some(n)) => cx.note(say!("The name {n} stands twice in the same object, and the last value counts", n = guess::shown(&n))),
        _ => {}
    }
    Ok(Out::Done(Expr::bool(v.is_ok())))
}
/// Objects as lists of rules, or as associations if `keys`.
pub fn expr(j: &Json, keys: bool) -> Expr {
    match j {
        Json::Null => Expr::null(),
        Json::Truth(b) => Expr::bool(*b),
        Json::Int(n) => Expr::int(n.clone()),
        Json::Real(x) => Expr::real(*x),
        Json::Text(t) => Expr::str(t.clone()),
        Json::List(v) => Expr::list(v.iter().map(|x| expr(x, keys)).collect()),
        Json::Object(v) if keys => Expr::association(v.iter().map(|(k, x)| (Expr::str(k.clone()), expr(x, keys)))),
        Json::Object(v) => Expr::list(v.iter().map(|(k, x)| Expr::call("Rule", vec![Expr::str(k.clone()), expr(x, keys)])).collect()),
    }
}

// ---------- tables ----------
fn cell(j: &Json) -> Option<Cell> {
    Some(match j {
        Json::Null => Cell::Gap,
        Json::Truth(b) => Cell::Truth(*b),
        Json::Int(n) => n.to_string().parse().map(Cell::Int).unwrap_or_else(|_| Cell::Text(n.to_string())),
        Json::Real(x) => Cell::Real(*x),
        Json::Text(t) => guess::iso_day(t).map_or_else(|| Cell::Text(t.clone()), Cell::Date),
        _ => return None,
    })
}
/// Can it be a table?
pub fn is_table(j: &Json) -> bool {
    rows(j).is_some()
}
/// Objects with the same names, rows that are lists, or one object with lists that are equally long.
fn rows(j: &Json) -> Option<(Vec<Vec<Cell>>, bool)> {
    match j {
        Json::List(v) if !v.is_empty() && v.iter().all(|x| matches!(x, Json::Object(_))) => {
            let (mut names, mut at) = (vec![], std::collections::HashMap::new());
            for (k, _) in v.iter().flat_map(|x| if let Json::Object(o) = x { &o[..] } else { &[] }) {
                at.entry(k.as_str()).or_insert_with(|| { names.push(Cell::Text(k.clone())); names.len() - 1 });
            }
            // Ten thousand objects that share no name are no table, and would be a hundred million empty places
            if v.len() as u64 * names.len() as u64 > 4_000_000.max(20 * v.iter().map(|x| if let Json::Object(o) = x { o.len() as u64 } else { 0 }).sum::<u64>()) {
                return None;
            }
            let mut out = vec![];
            for x in v {
                let Json::Object(o) = x else { return None };
                let mut row = vec![Cell::Gap; names.len()];
                for (k, x) in o {
                    row[at[k.as_str()]] = cell(x)?;
                }
                out.push(row);
            }
            (!names.is_empty()).then(|| ([vec![names], out].concat(), true))
        }
        Json::List(v) if v.len() > 1 => {
            let row = |x: &Json| if let Json::List(r) = x { r.iter().map(cell).collect::<Option<Vec<_>>>() } else { None };
            let out = v.iter().map(row).collect::<Option<Vec<_>>>()?;
            (!out[0].is_empty() && out.iter().all(|r| r.len() == out[0].len())).then_some((out, false))
        }
        Json::Object(o) => {
            let n = o.iter().map(|(_, x)| if let Json::List(l) = x { Some(l.len()) } else { None }).collect::<Option<Vec<_>>>()?;
            if n.first().is_none_or(|a| *a < 2 || n.iter().any(|b| a != b)) {
                return None;
            }
            let mut out = vec![o.iter().map(|x| Cell::Text(x.0.clone())).collect::<Vec<_>>()];
            for k in 0..n[0] {
                out.push(o.iter().map(|x| if let Json::List(l) = &x.1 { cell(&l[k]) } else { None }).collect::<Option<_>>()?);
            }
            Some((out, true))
        }
        _ => None,
    }
}
pub fn table(cx: &mut Cx, j: &Json, header: Option<bool>) -> R<Option<Table>> {
    match rows(j) { Some((v, names)) => guess::table_of(cx, v, if names { Some(true) } else { header }).map(Some), None => Ok(None) }
}

// ---------- writing ----------
pub fn quoted(t: &str) -> String {
    let mut s = String::with_capacity(t.len() + 2);
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s += "\\\"",
            '\\' => s += "\\\\",
            '\n' => s += "\\n",
            '\r' => s += "\\r",
            '\t' => s += "\\t",
            c if (c as u32) < 0x20 || c == '\u{7f}' => _ = write!(s, "\\u{:04x}", c as u32),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}
/// A value as JSON, `in_` spaces from the edge, or in one line if that is `None`. The error is what JSON has no word for.
pub fn write(e: &Expr, in_: Option<usize>, s: &mut String) -> Result<(), Expr> {
    let next = in_.map(|n| n + 2);
    let edge = |s: &mut String, n: Option<usize>| if let Some(n) = n { s.push('\n'); s.extend(std::iter::repeat_n(' ', n)) };
    let block = |s: &mut String, open: char, n: usize, close: char, one: &mut dyn FnMut(&mut String, usize) -> Result<(), Expr>| {
        s.push(open);
        for k in 0..n {
            if k > 0 {
                s.push(',');
            }
            edge(s, next);
            one(s, k)?;
        }
        if n > 0 {
            edge(s, in_);
        }
        s.push(close);
        Ok(())
    };
    let named = |s: &mut String, k: &Expr, v: &Expr| {
        *s += &quoted(k.as_str().ok_or_else(|| k.clone())?);
        *s += if in_.is_some() { ": " } else { ":" };
        write(v, next, s)
    };
    let rule = |e: &Expr| e.args_of("Rule").is_some_and(|r| r[0].as_str().is_some());
    if let Some(t) = Table::of(e) {
        return block(s, '[', t.rows, ']', &mut |s, k| {
            let row = Expr::list(t.columns.iter().map(|c| Expr::call("Rule", vec![Expr::str(guess::heading(c)), c.values.at(k).filter(|_| !c.missing(k)).unwrap_or_else(Expr::null)])).collect());
            // A row stands in one line
            write(&row, None, s)
        });
    }
    if let Some(a) = e.as_assoc() {
        let v: Vec<_> = a.iter().collect();
        return block(s, '{', v.len(), '}', &mut |s, k| named(s, v[k].0, v[k].1));
    }
    if e.is_list() {
        if !e.is_empty() && e.as_packed().is_none() && e.args().iter().all(rule) {
            return block(s, '{', e.len(), '}', &mut |s, k| named(s, &e.args()[k].args()[0], &e.args()[k].args()[1]));
        }
        return block(s, '[', e.len(), ']', &mut |s, k| write(&e.at(k).unwrap_or_default(), next, s));
    }
    match (e.as_str(), e.as_int(), e.as_real()) {
        (Some(t), ..) => *s += &quoted(t),
        (_, Some(n), _) => _ = write!(s, "{n}"),
        (.., Some(x)) if x.is_finite() => *s += &real(x),
        _ if e.is_sym("True") => *s += "true",
        _ if e.is_sym("False") => *s += "false",
        _ if e.is_sym("Null") || e.head_name() == Some("Missing") => *s += "null",
        _ => match guess::parts(e) { Some(v) => *s += &quoted(&guess::iso(&v)), None => return Err(e.clone()) },
    }
    Ok(())
}
/// The shortest decimal that gives the same machine number, with a point so that it is not taken for a whole one.
pub fn real(x: f64) -> String {
    let t = if x != 0.0 && !(1e-5..1e16).contains(&x.abs()) { format!("{x:e}") } else { format!("{x}") };
    if t.contains(['.', 'e']) { t } else { t + ".0" }
}
