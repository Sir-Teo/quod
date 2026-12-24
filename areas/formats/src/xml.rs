//! XML 1.0 without definitions of its own: a document that defines entities is refused, because a few lines of them can stand
//! for gigabytes. Names keep their prefixes as they are written.
use quod_area::{say, Cx, No, Say, R};
use quod_expr::Expr;
use std::borrow::Cow;

pub type Attributes<'a> = Vec<(&'a str, Cow<'a, str>)>;
pub enum Piece<'a> {
    /// The name, what stands in it, and whether it is closed at once.
    Open(&'a str, Attributes<'a>, bool),
    Close(&'a str),
    Text(Cow<'a, str>),
}
/// One piece after the other, so that a sheet of a million cells need not be a tree first.
pub struct Pieces<'a> {
    t: &'a str,
    i: usize,
}
fn is_name(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | ':' | '-' | '.') || c as u32 > 127 && !c.is_whitespace()
}
/// ` version="1.0" encoding="UTF-8" standalone="yes"`, the last two if somebody wants.
fn declared(t: &str) -> bool {
    let (mut t, mut last) = (t, 0);
    while !t.trim().is_empty() {
        let Some((n, rest)) = t.split_once('=').filter(|_| t.starts_with(char::is_whitespace)) else { return false };
        let rest = rest.trim_start();
        let Some(quote) = rest.chars().next().filter(|c| matches!(c, '"' | '\'')) else { return false };
        let Some((v, more)) = rest[1..].split_once(quote) else { return false };
        let (place, ok) = match n.trim() {
            "version" => (1, v.strip_prefix("1.").is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))),
            "encoding" => (2, v.starts_with(|c: char| c.is_ascii_alphabetic()) && v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))),
            "standalone" => (3, matches!(v, "yes" | "no")),
            _ => (0, false),
        };
        if !ok || place <= last || last == 0 && place != 1 {
            return false;
        }
        (last, t) = (place, more);
    }
    last > 0
}
/// Can this sign stand in a document at all?
fn allowed(c: char) -> bool {
    !matches!(c, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')
}
impl<'a> Pieces<'a> {
    pub fn new(t: &'a str) -> Pieces<'a> {
        Pieces { t: t.strip_prefix('\u{feff}').unwrap_or(t), i: 0 }
    }
    fn bad<T>(&self, what: &str) -> Result<T, Say> {
        Err(say!("This is no valid XML. In line {n} {what}", n = self.t[..self.i].bytes().filter(|b| *b == b'\n').count() + 1, what))
    }
    fn plain(&self, t: &'a str) -> Result<Cow<'a, str>, Say> {
        if let Some(c) = t.chars().find(|c| !allowed(*c)) {
            return self.bad(&format!("stands a sign that is not allowed, U+{:04X}", c as u32));
        }
        // A line ends in one way, whatever the file has
        let t = if t.contains('\r') { Cow::Owned(t.replace("\r\n", "\n").replace('\r', "\n")) } else { Cow::Borrowed(t) };
        if !t.contains('&') {
            return Ok(t);
        }
        let (mut s, mut rest) = (String::with_capacity(t.len()), &t[..]);
        while let Some(k) = rest.find('&') {
            s += &rest[..k];
            let Some(end) = rest[k..].find(';') else { return self.bad("an & does not begin the name of a sign") };
            let n = &rest[k + 1..k + end];
            let code = n.strip_prefix("#x").map(|h| (h, 16)).or_else(|| n.strip_prefix('#').map(|d| (d, 10)));
            let c = match (n, code) {
                ("lt", _) => Some('<'),
                ("gt", _) => Some('>'),
                ("amp", _) => Some('&'),
                ("quot", _) => Some('"'),
                ("apos", _) => Some('\''),
                (_, Some((d, base))) if !d.starts_with('+') => u32::from_str_radix(d, base).ok().and_then(char::from_u32).filter(|c| allowed(*c)),
                _ => None,
            };
            let Some(c) = c else { return self.bad(&format!("&{}; is not known", n.chars().take(20).collect::<String>())) };
            s.push(c);
            rest = &rest[k + end + 1..];
        }
        Ok(Cow::Owned(s + rest))
    }
    fn space(&mut self) -> bool {
        let n = self.t[self.i..].len() - self.t[self.i..].trim_start_matches([' ', '\t', '\r', '\n']).len();
        self.i += n;
        n > 0
    }
    fn name(&mut self) -> Result<&'a str, Say> {
        let r = &self.t[self.i..];
        let n = &r[..r.find(|c| !is_name(c)).unwrap_or(r.len())];
        if n.is_empty() || n.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '.')) {
            return self.bad("a name is expected");
        }
        self.i += n.len();
        Ok(n)
    }
    fn past(&mut self, end: &str, what: &str) -> Result<&'a str, Say> {
        let r = &self.t[self.i..];
        match r.find(end) { Some(k) => { self.i += k + end.len(); Ok(&r[..k]) } None => self.bad(what) }
    }
    pub fn next(&mut self) -> Result<Option<Piece<'a>>, Say> {
        loop {
            let r = &self.t[self.i..];
            if r.is_empty() {
                return Ok(None);
            }
            if !r.starts_with('<') {
                let n = r.find('<').unwrap_or(r.len());
                if r[..n].contains("]]>") {
                    return self.bad("]]> stands outside of its place");
                }
                let t = self.plain(&r[..n])?;
                self.i += n;
                return Ok(Some(Piece::Text(t)));
            }
            if r.starts_with("<!--") {
                self.i += 4;
                let c = self.past("-->", "a remark is never closed")?;
                if c.contains("--") || c.ends_with('-') {
                    return self.bad("a remark has -- in it");
                }
            } else if r.starts_with("<![CDATA[") {
                self.i += 9;
                let t = self.past("]]>", "a piece of plain text is never closed")?;
                return Ok(Some(Piece::Text(if t.contains('\r') { Cow::Owned(t.replace("\r\n", "\n").replace('\r', "\n")) } else { Cow::Borrowed(t) })));
            } else if r.starts_with("<?") {
                if r.starts_with("<?xml ") && self.i > 0 {
                    return self.bad("the line <?xml stands too late");
                }
                let first = r.starts_with("<?xml ");
                self.i += 2;
                let n = self.name()?;
                let x = self.past("?>", "an instruction is never closed")?;
                if first && !declared(x) || !first && (n.eq_ignore_ascii_case("xml") || !x.is_empty() && !x.starts_with(char::is_whitespace)) {
                    return self.bad("an instruction <? is written wrongly");
                }
            } else if r.starts_with("<!") {
                self.i += 2;
                let d = self.past(">", "a definition is never closed")?;
                if !d.starts_with("DOCTYPE") || d.contains(['[', '<']) {
                    return self.bad("definitions of its own stand in this document, and these are not read here");
                }
            } else if r.starts_with("</") {
                self.i += 2;
                let n = self.name()?;
                self.space();
                if !self.t[self.i..].starts_with('>') {
                    return self.bad(&format!("</{n} is not closed"));
                }
                self.i += 1;
                return Ok(Some(Piece::Close(n)));
            } else {
                self.i += 1;
                return self.open().map(Some);
            }
        }
    }
    fn open(&mut self) -> Result<Piece<'a>, Say> {
        let n = self.name()?;
        let mut v: Attributes = vec![];
        loop {
            let gap = self.space();
            let r = &self.t[self.i..];
            if r.starts_with('>') || r.starts_with("/>") {
                let end = r.starts_with('/');
                self.i += 1 + end as usize;
                return Ok(Piece::Open(n, v, end));
            }
            if !gap {
                return self.bad(&format!("<{n} is written wrongly"));
            }
            let k = self.name()?;
            self.space();
            if !self.t[self.i..].starts_with('=') {
                return self.bad(&format!("{k} has no value"));
            }
            self.i += 1;
            self.space();
            let quote = match self.t.as_bytes().get(self.i) { Some(b'"') => "\"", Some(b'\'') => "'", _ => return self.bad(&format!("the value of {k} needs quotes")) };
            self.i += 1;
            let raw = self.past(quote, "a quote is never closed")?;
            if raw.contains('<') {
                return self.bad(&format!("the value of {k} has a < in it"));
            }
            if v.iter().any(|a| a.0 == k) {
                return self.bad(&format!("{k} stands twice in <{n}"));
            }
            // Line ends inside a value count as spaces
            let x = self.plain(raw)?;
            v.push((k, if raw.contains(['\n', '\t', '\r']) { Cow::Owned(x.replace(['\n', '\t', '\r'], " ")) } else { x }));
        }
    }
}
const DEEP: usize = 300;
/// The elements that are open: each with its name, its attributes and what is in it so far.
type Open<'a> = (&'a str, Vec<Expr>, Vec<Expr>);
/// `XMLObject["Document"][{}, XMLElement[name, {"a" -> "b"}, {...}], {}]`
pub fn read(cx: &mut Cx, t: &str) -> R<Expr> {
    cx.spend(50 * t.len() as u64)?;
    let _room = cx.room(20 * t.len() as u64)?;
    tree(t).or_else(|m| cx.refuse(No::Input, m))
}
pub fn tree(t: &str) -> Result<Expr, Say> {
    let mut p = Pieces::new(t);
    let (mut open, mut root): (Vec<Open>, Option<Expr>) = (vec![], None);
    let element = |(n, a, v): Open| Expr::call("XMLElement", vec![Expr::str(n), Expr::list(a), Expr::list(v)]);
    while let Some(x) = p.next()? {
        let done = match x {
            Piece::Open(n, a, end) => {
                if open.is_empty() && root.is_some() {
                    return p.bad("a second document begins");
                }
                if open.len() >= DEEP {
                    return Err(say!("This XML has more than {n} elements inside of each other", n = DEEP));
                }
                open.push((n, a.into_iter().map(|(k, v)| Expr::call("Rule", vec![Expr::str(k), Expr::str(v)])).collect(), vec![]));
                end
            }
            Piece::Close(n) => {
                if open.last().is_none_or(|o| o.0 != n) {
                    return p.bad(&format!("</{n}> closes nothing that is open"));
                }
                true
            }
            Piece::Text(t) => {
                match open.last_mut() {
                    // Space that only sets the lines says nothing
                    Some(o) => if !t.trim().is_empty() {
                        // Text and a piece of plain text beside each other are one
                        match o.2.last().and_then(Expr::as_str) { Some(b) => { let t = Expr::str(b.to_string() + &t); let k = o.2.len() - 1; o.2[k] = t } None => o.2.push(Expr::str(t)) }
                    },
                    None => if !t.trim().is_empty() { return p.bad("text stands outside of the document") },
                }
                false
            }
        };
        if done {
            let e = open.pop().map(element).unwrap_or_default();
            match open.last_mut() { Some(o) => o.2.push(e), None => root = Some(e) }
        }
    }
    match (open.last(), root) {
        (Some(o), _) => p.bad(&format!("the text ends before <{}> is closed", o.0)),
        (_, None) => Err(say!("There is no XML in this text")),
        (_, Some(r)) => Ok(Expr::apply(Expr::call("XMLObject", vec![Expr::str("Document")]), vec![Expr::list(vec![]), r, Expr::list(vec![])])),
    }
}
pub fn escaped(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars().filter(|c| allowed(*c)) {
        match c { '&' => s += "&amp;", '<' => s += "&lt;", '>' => s += "&gt;", '"' => s += "&quot;", '\r' => s += "&#13;", c => s.push(c) }
    }
    s
}
pub fn write(cx: &mut Cx, e: &Expr) -> R<String> {
    cx.spend(50 * e.size())?;
    let root = if e.head().args_of("XMLObject").is_some() { e.args().get(1) } else { Some(e) };
    fn one(e: &Expr, s: &mut String) -> Option<()> {
        if let Some(t) = e.as_str() {
            *s += &escaped(t);
            return Some(());
        }
        let [n, a, v] = e.args_of("XMLElement")? else { return None };
        let n = n.as_str().filter(|n| !n.is_empty() && n.chars().all(is_name))?;
        *s += &format!("<{n}");
        for r in a.args() {
            let [k, v] = r.args_of("Rule")? else { return None };
            *s += &format!(" {}=\"{}\"", k.as_str().filter(|n| !n.is_empty() && n.chars().all(is_name))?, escaped(v.as_str()?).replace('\n', "&#10;").replace('\t', "&#9;"));
        }
        if v.is_empty() {
            *s += "/>";
            return Some(());
        }
        s.push('>');
        v.args().iter().try_for_each(|x| one(x, s))?;
        *s += &format!("</{n}>");
        Some(())
    }
    let mut s = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    match root.filter(|r| r.as_str().is_none()).and_then(|r| one(r, &mut s)) { Some(()) => Ok(s), None => cx.refuse(No::Input, "XML is made of XMLElement[name, {\"attribute\" -> \"value\"}, {content}]") }
}
