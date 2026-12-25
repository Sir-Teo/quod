//! JSON (RFC 8259), just enough for .ipynb files and the browser. Object order is kept,
//! numbers keep their spelling, and nesting is limited so that hostile files cannot
//! exhaust the stack.
use std::fmt::Write;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// The number exactly as written.
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}
use Json::*;

const DEPTH: usize = 200;

impl Json {
    pub fn get(&self, k: &str) -> &Json {
        if let Obj(v) = self {
            if let Some((_, x)) = v.iter().find(|(n, _)| n == k) {
                return x;
            }
        }
        &Null
    }
    pub fn str(&self) -> Option<&str> {
        if let Str(s) = self { Some(s) } else { None }
    }
    /// The string under k, or "".
    pub fn text(&self, k: &str) -> &str {
        self.get(k).str().unwrap_or("")
    }
    pub fn arr(&self) -> &[Json] {
        if let Arr(v) = self { v } else { &[] }
    }
    pub fn num(&self) -> Option<f64> {
        if let Num(s) = self { s.parse().ok() } else { None }
    }
    pub fn is_true(&self) -> bool {
        *self == Bool(true)
    }
    pub fn is_null(&self) -> bool {
        *self == Null
    }
    pub fn s(t: impl Into<String>) -> Json {
        Str(t.into())
    }
    pub fn n(n: usize) -> Json {
        Num(n.to_string())
    }
    pub fn obj(v: Vec<(&str, Json)>) -> Json {
        Obj(v.into_iter().map(|(k, x)| (k.to_string(), x)).collect())
    }
    pub fn list<T: Into<String>>(v: impl IntoIterator<Item = T>) -> Json {
        Arr(v.into_iter().map(|x| Str(x.into())).collect())
    }

    pub fn parse(src: &str) -> Result<Json, String> {
        let mut p = P { s: src.as_bytes(), t: src, i: 0 };
        let v = p.value(0)?;
        p.ws();
        if p.i < p.s.len() { p.err("Unexpected text after the end of the data") } else { Ok(v) }
    }
    /// Indented by one space, as Jupyter writes it.
    pub fn pretty(&self) -> String {
        let mut o = String::new();
        self.put(&mut o, Some(0));
        o
    }
    fn put(&self, o: &mut String, ind: Option<usize>) {
        let nl = |o: &mut String, d: usize| {
            if ind.is_some() {
                o.push('\n');
                o.push_str(&" ".repeat(d));
            }
        };
        let deeper = ind.map(|d| d + 1);
        let d = ind.unwrap_or(0);
        match self {
            Null => o.push_str("null"),
            Bool(b) => o.push_str(if *b { "true" } else { "false" }),
            Num(n) => o.push_str(n),
            Str(s) => quote(s, o),
            Arr(v) if v.is_empty() => o.push_str("[]"),
            Obj(v) if v.is_empty() => o.push_str("{}"),
            Arr(v) => {
                o.push('[');
                for (k, x) in v.iter().enumerate() {
                    if k > 0 {
                        o.push(',');
                    }
                    nl(o, d + 1);
                    x.put(o, deeper);
                }
                nl(o, d);
                o.push(']');
            }
            Obj(v) => {
                o.push('{');
                for (k, (n, x)) in v.iter().enumerate() {
                    if k > 0 {
                        o.push(',');
                    }
                    nl(o, d + 1);
                    quote(n, o);
                    o.push_str(if ind.is_some() { ": " } else { ":" });
                    x.put(o, deeper);
                }
                nl(o, d);
                o.push('}');
            }
        }
    }
}
impl std::fmt::Display for Json {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut o = String::new();
        self.put(&mut o, None);
        f.write_str(&o)
    }
}
fn quote(s: &str, o: &mut String) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            '\r' => o.push_str("\\r"),
            c if (c as u32) < 32 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
}
struct P<'a> {
    s: &'a [u8],
    t: &'a str,
    i: usize,
}
impl P<'_> {
    fn err<T>(&self, m: &str) -> Result<T, String> {
        let line = 1 + self.s[..self.i.min(self.s.len())].iter().filter(|b| **b == b'\n').count();
        Err(format!("{m} (line {line})"))
    }
    fn ws(&mut self) {
        while matches!(self.s.get(self.i), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.i += 1;
        }
    }
    fn value(&mut self, d: usize) -> Result<Json, String> {
        if d > DEPTH {
            return self.err("The data is nested too deeply");
        }
        self.ws();
        match self.s.get(self.i) {
            None => self.err("The file ends too early"),
            Some(b'"') => Ok(Str(self.string()?)),
            Some(b'[') => {
                self.i += 1;
                let mut v = vec![];
                self.ws();
                if self.s.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Arr(v));
                }
                loop {
                    v.push(self.value(d + 1)?);
                    if !self.more(b']')? {
                        return Ok(Arr(v));
                    }
                }
            }
            Some(b'{') => {
                self.i += 1;
                let mut v = vec![];
                self.ws();
                if self.s.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Obj(v));
                }
                loop {
                    self.ws();
                    if self.s.get(self.i) != Some(&b'"') {
                        return self.err("Expected a name in quotes");
                    }
                    let k = self.string()?;
                    self.ws();
                    if self.s.get(self.i) != Some(&b':') {
                        return self.err("Expected a colon");
                    }
                    self.i += 1;
                    v.push((k, self.value(d + 1)?));
                    if !self.more(b'}')? {
                        return Ok(Obj(v));
                    }
                }
            }
            Some(_) => {
                let st = self.i;
                while matches!(self.s.get(self.i), Some(c) if c.is_ascii_alphanumeric() || matches!(c, b'+' | b'-' | b'.')) {
                    self.i += 1;
                }
                match &self.t[st..self.i] {
                    "null" => Ok(Null),
                    "true" => Ok(Bool(true)),
                    "false" => Ok(Bool(false)),
                    w if w.starts_with(|c: char| c == '-' || c.is_ascii_digit()) && w.parse::<f64>().is_ok() => Ok(Num(w.into())),
                    _ => self.err("This is not valid JSON"),
                }
            }
        }
    }
    fn more(&mut self, close: u8) -> Result<bool, String> {
        self.ws();
        let c = self.s.get(self.i).copied();
        self.i += 1;
        match c {
            Some(b',') => Ok(true),
            Some(c) if c == close => Ok(false),
            _ => {
                self.i -= 1;
                self.err("Expected a comma")
            }
        }
    }
    fn hex(&mut self) -> Result<u32, String> {
        let h = self.s.get(self.i..self.i + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok());
        self.i += 4;
        h.map_or_else(|| self.err("Unreadable \\u escape"), Ok)
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut o = String::new();
        loop {
            let st = self.i;
            while !matches!(self.s.get(self.i), None | Some(b'"' | b'\\')) {
                self.i += 1;
            }
            o.push_str(&self.t[st..self.i]);
            match self.s.get(self.i) {
                None => return self.err("A string is never closed"),
                Some(b'"') => {
                    self.i += 1;
                    return Ok(o);
                }
                _ => {}
            }
            let e = self.s.get(self.i + 1).copied();
            self.i += 2;
            o.push(match e {
                Some(b'n') => '\n',
                Some(b't') => '\t',
                Some(b'r') => '\r',
                Some(b'b') => '\u{8}',
                Some(b'f') => '\u{c}',
                Some(c @ (b'"' | b'\\' | b'/')) => c as char,
                Some(b'u') => {
                    let a = self.hex()?;
                    let v = if (0xd800..0xdc00).contains(&a) && self.s.get(self.i) == Some(&b'\\') && self.s.get(self.i + 1) == Some(&b'u') {
                        self.i += 2;
                        let b = self.hex()?;
                        if (0xdc00..0xe000).contains(&b) { 0x10000 + ((a - 0xd800) << 10) + (b - 0xdc00) } else { 0xfffd }
                    } else {
                        a
                    };
                    char::from_u32(v).unwrap_or('\u{fffd}')
                }
                _ => return self.err("Unknown escape in a string"),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let t = "{\"a\":[1,-2.5e3,true,null,\"x\\n\\\"\\\\\\u0001é😀\"],\"b\":{}}";
        let j = Json::parse(t).unwrap();
        assert_eq!(j.to_string(), t);
        assert_eq!(Json::parse(&j.pretty()).unwrap(), j);
        assert_eq!(Json::parse("\"\\ud83d\\ude00\"").unwrap(), Json::s("😀"));
        assert_eq!(j.get("a").arr()[1].num(), Some(-2500.0));
    }
    #[test]
    fn bad_input_is_an_error() {
        for t in ["", "{", "[1,", "{\"a\"}", "\"abc", "nul", "[1 2]", "1 2", "\"\\u12\"", "\"\\q\"", "{1:2}", "é", "\"\\"] {
            assert!(Json::parse(t).is_err(), "{t}");
        }
        assert!(Json::parse(&"[".repeat(100_000)).is_err());
    }
}
