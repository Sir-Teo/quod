//! Plain-text output that can be typed back in.
use crate::{Expr, Node};
use quod_num::Rat;
use std::fmt;

/// Splits a product into (negative?, numerator factors, denominator factors).
pub(crate) fn fraction_parts(e: &Expr) -> (bool, Vec<Expr>, Vec<Expr>) {
    let fs = match e.args_of("Times") {
        Some(v) => v.to_vec(),
        None => vec![e.clone()],
    };
    let (mut neg, mut n, mut d) = (false, vec![], vec![]);
    let nf = fs.len();
    let mut fs = fs;
    fs.sort_by_key(|f| {
        let (b, _) = f.base_exp();
        match b.node() {
            Node::Fn(h, _) if h.is_sym("Plus") => 3,
            Node::Fn(h, _) if h.is_sym("C") => 0,
            Node::Fn(..) => 5,
            Node::Sym(s) if s.name() == "E" => 4,
            Node::Sym(s) if s.name() == "I" => 2,
            Node::Sym(_) => 1,
            _ => 0,
        }
    });
    for f in fs {
        if let Some(r) = f.as_rat() {
            if r.is_neg() {
                neg = !neg;
            }
            let r = r.abs();
            if !r.num().is_one() || (nf == 1 && r.is_int()) {
                n.push(Expr::int(r.num().clone()));
            }
            if !r.is_int() {
                d.push(Expr::int(r.den().clone()));
            }
            continue;
        }
        if let Some([b, x]) = f.args_of("Power") {
            if let Some(r) = x.as_rat() {
                if r.is_neg() {
                    let r = -r;
                    d.push(if r.is_one() { b.clone() } else { Expr::call("Power", vec![b.clone(), Expr::rat(r)]) });
                    continue;
                }
            }
        }
        n.push(f);
    }
    (neg, n, d)
}
fn degree(e: &Expr) -> f64 {
    match e.head_name() {
        Some("Times") => e.args().iter().map(degree).sum(),
        Some("Power") if e.args().len() == 2 && !e.args()[0].is_number() && !e.args()[0].variables().is_empty() => {
            e.args()[1].as_rat().map_or(0.5, |r| r.to_f64() * degree(&e.args()[0]))
        }
        Some("O") => -1e9,
        _ if e.variables().is_empty() => 0.0,
        None => 1.0,
        _ => 0.5,
    }
}
/// Terms of a sum in the order a person would write them.
pub(crate) fn display_terms(ts: &[Expr]) -> Vec<Expr> {
    if ts.iter().any(|t| t.head_name() == Some("O")) {
        let mut v = ts.to_vec();
        v.sort_by(|a, b| {
            let k = |e: &Expr| if e.head_name() == Some("O") { 1e9 } else { degree(e) };
            k(a).total_cmp(&k(b))
        });
        return v;
    }
    let mut v = ts.to_vec();
    v.sort_by(|a, b| degree(b).total_cmp(&degree(a)));
    if v.first().is_some_and(is_negative) {
        if let Some(i) = v.iter().position(|t| !is_negative(t)) {
            let t = v.remove(i);
            v.insert(0, t);
        }
    }
    v
}
pub(crate) fn is_negative(e: &Expr) -> bool {
    match e.node() {
        Node::Real(x) => *x < 0.0,
        Node::Dec(r, _) => r.is_neg(),
        _ if e.head_name() == Some("Times") => e.args().first().is_some_and(|a| a.is_number() && is_negative(a)),
        _ => e.as_rat().is_some_and(|r| r.is_neg()),
    }
}
pub(crate) fn abs_term(e: &Expr) -> Expr {
    if !is_negative(e) {
        return e.clone();
    }
    match e.node() {
        Node::Real(x) => Expr::real(-x),
        Node::Dec(r, d) => Expr::dec(-r, *d),
        Node::Fn(_, a) => {
            let c = abs_term(&a[0]);
            let mut v = a[1..].to_vec();
            if !c.is_int(1) {
                v.insert(0, c);
            }
            if v.len() == 1 { v.pop().unwrap() } else { Expr::call("Times", v) }
        }
        _ => Expr::rat(e.as_rat().unwrap().abs()),
    }
}
pub(crate) fn real_text(x: f64) -> String {
    if x.is_nan() {
        return "Indeterminate".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x != 0.0 && !(1e-5..1e15).contains(&x.abs()) {
        let s = format!("{x:e}");
        let (m, e) = s.split_once('e').unwrap();
        // The point says that this is a machine number and not a whole one.
        return format!("{m}{}*^{e}", if m.contains('.') { "" } else { "." });
    }
    let s = format!("{x}");
    if s.contains('.') { s } else { s + "." }
}
pub(crate) fn dec_text(r: &Rat, digits: u32) -> String {
    if r.is_zero() {
        return "0.".into();
    }
    let ten = Rat::from(10);
    let a = r.abs();
    let mut e = ((a.num().bits() as f64 - a.den().bits() as f64) * 0.30103) as i64;
    while a >= ten.pow(e + 1) {
        e += 1;
    }
    while a < ten.pow(e) {
        e -= 1;
    }
    let m = (&a * &ten.pow(digits as i64 - 1 - e) + Rat::frac(1, 2)).floor();
    let mut s = m.to_string();
    if s.len() > digits as usize {
        s.pop();
        e += 1;
    }
    let sign = if r.is_neg() { "-" } else { "" };
    let body = if (0..digits as i64).contains(&e) {
        format!("{}.{}", &s[..e as usize + 1], &s[e as usize + 1..])
    } else if (-6..0).contains(&e) {
        format!("0.{}{}", "0".repeat(-e as usize - 1), s)
    } else {
        format!("{}.{}*^{}", &s[..1], &s[1..], e)
    };
    format!("{sign}{body}")
}

fn prec(h: &str) -> Option<(&'static str, u32)> {
    Some(match h {
        "CompoundExpression" => ("; ", 10),
        "Set" => (" = ", 40),
        "SetDelayed" => (" := ", 40),
        "UpSet" => (" ^= ", 40),
        "UpSetDelayed" => (" ^:= ", 40),
        "AddTo" => (" += ", 100),
        "SubtractFrom" => (" -= ", 100),
        "TimesBy" => (" *= ", 100),
        "DivideBy" => (" /= ", 100),
        "ApplyTo" => (" //= ", 100),
        "ReplaceAll" => (" /. ", 110),
        "ReplaceRepeated" => (" //. ", 110),
        "Rule" => (" -> ", 120),
        "RuleDelayed" => (" :> ", 120),
        "Condition" => (" /; ", 130),
        "Alternatives" => (" | ", 160),
        "Or" => (" || ", 215),
        "And" => (" && ", 220),
        "Equal" => (" == ", 290),
        "Unequal" => (" != ", 290),
        "Less" => (" < ", 290),
        "Greater" => (" > ", 290),
        "LessEqual" => (" <= ", 290),
        "GreaterEqual" => (" >= ", 290),
        "SameQ" => (" === ", 290),
        "UnsameQ" => (" =!= ", 290),
        "Dot" => (" . ", 490),
        _ => return None,
    })
}
/// What is still to be written: an expression in a place that needs at least this precedence, or text.
enum Job {
    Expr(Expr, u32),
    Text(String),
}
fn text(s: impl Into<String>) -> Job {
    Job::Text(s.into())
}
/// Append `e` to `out`, giving up once there are more than `most` bytes. An explicit stack of jobs stands in for
/// recursion, so the depth of the expression does not matter.
fn write(e: &Expr, min: u32, out: &mut String, most: usize) {
    let mut todo = vec![Job::Expr(e.clone(), min)];
    let mut now = vec![];
    while let Some(j) = todo.pop() {
        if out.len() > most {
            return;
        }
        match j {
            Job::Text(t) => out.push_str(&t),
            Job::Expr(e, min) => {
                let p = parts(&e, &mut now, most);
                if p < min {
                    out.push('(');
                    todo.push(text(")"));
                }
                todo.extend(now.drain(..).rev());
            }
        }
    }
}
/// Split one level of `e` into jobs; of numbers longer than `most` only the beginning. The result is its precedence: below what its place needs, it goes in brackets.
fn parts(e: &Expr, o: &mut Vec<Job>, most: usize) -> u32 {
    const ATOM: u32 = 1000;
    let seq = |a: &[Expr], o: &mut Vec<Job>| {
        for (i, x) in a.iter().enumerate() {
            if i > 0 {
                o.push(text(", "));
            }
            o.push(Job::Expr(x.clone(), 0));
        }
    };
    let (h, a) = match e.node() {
        Node::Int(n) => {
            o.push(text(n.leading_text(most + 1)));
            return if n.is_neg() { 310 } else { ATOM };
        }
        Node::Rat(r) => {
            o.push(text(if r.is_int() { r.num().leading_text(most + 1) } else { format!("{}/{}", r.num().leading_text(most + 1), r.den().leading_text(most + 1)) }));
            return if r.is_neg() { 310 } else { 400 };
        }
        Node::Real(x) => {
            o.push(text(real_text(*x)));
            return if *x < 0.0 { 310 } else { ATOM };
        }
        Node::Dec(r, d) => {
            o.push(text(dec_text(r, *d)));
            return if r.is_neg() { 310 } else { ATOM };
        }
        Node::Str(s) => {
            o.push(text(format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))));
            return ATOM;
        }
        Node::Sym(s) => {
            o.push(text(s.to_string()));
            return ATOM;
        }
        Node::Fn(h, a) => (h, a),
    };
    let name = h.as_sym().map_or("", |s| s.name());
    match (name, a.len()) {
        ("List", _) => {
            o.push(text("{"));
            seq(a, o);
            o.push(text("}"));
        }
        ("Plus", 2..) => {
            for (i, t) in display_terms(a).iter().enumerate() {
                let neg = is_negative(t);
                if i > 0 {
                    o.push(text(if neg { " - " } else { " + " }));
                } else if neg {
                    o.push(text("-"));
                }
                o.push(Job::Expr(abs_term(t), 311));
            }
            return 310;
        }
        ("Times", 2..) => {
            let (neg, n, d) = fraction_parts(e);
            if neg {
                o.push(text("-"));
            }
            if n.is_empty() {
                o.push(text("1"));
            }
            let product = |f: Vec<Expr>, o: &mut Vec<Job>| {
                for (i, f) in f.into_iter().enumerate() {
                    if i > 0 {
                        o.push(text("*"));
                    }
                    o.push(Job::Expr(f, 401));
                }
            };
            product(n, o);
            if !d.is_empty() {
                let many = d.len() > 1;
                o.push(text(if many { "/(" } else { "/" }));
                product(d, o);
                if many {
                    o.push(text(")"));
                }
            }
            return if neg { 310 } else { 400 };
        }
        ("Power", 2) => match a[1].as_rat() {
            Some(r) if r == Rat::frac(1, 2) => {
                o.push(text("Sqrt["));
                o.push(Job::Expr(a[0].clone(), 0));
                o.push(text("]"));
            }
            Some(r) if r.is_neg() => {
                o.push(text("1/"));
                o.push(Job::Expr(fraction_parts(e).2.remove(0), 401));
                return 400;
            }
            _ => {
                o.push(Job::Expr(a[0].clone(), 591));
                o.push(text("^"));
                o.push(Job::Expr(a[1].clone(), 590));
                return 590;
            }
        },
        ("Factorial", 1) => {
            // `3!!` is one operator, not two, so 3! needs brackets here.
            o.push(Job::Expr(a[0].clone(), 611));
            o.push(text("!"));
            return 610;
        }
        ("Not", 1) => {
            o.push(text("!"));
            o.push(Job::Expr(a[0].clone(), 230));
            return 230;
        }
        ("Slot", 1) if a[0].as_str().is_some_and(plain_name) => o.push(text(format!("#{}", a[0].as_str().unwrap()))),
        ("Slot" | "SlotSequence", 1) if a[0].as_int().is_some_and(|n| !n.is_neg()) => {
            o.push(text(if name == "Slot" { "#" } else { "##" }));
            if !a[0].is_int(1) {
                o.push(Job::Expr(a[0].clone(), 0));
            }
        }
        ("Function", 1) => {
            o.push(Job::Expr(a[0].clone(), 91));
            o.push(text(" & "));
            return 90;
        }
        ("MessageName", 2) if a[0].as_sym().is_some() && a[1].as_str().is_some_and(plain_name) => {
            o.push(Job::Expr(a[0].clone(), 0));
            o.push(text(format!("::{}", a[1].as_str().unwrap())));
        }
        ("Part", 2..) => {
            o.push(Job::Expr(a[0].clone(), 700));
            o.push(text("[["));
            seq(&a[1..], o);
            o.push(text("]]"));
        }
        ("Blank" | "BlankSequence" | "BlankNullSequence", 0 | 1) => {
            let n = ["Blank", "BlankSequence", "BlankNullSequence"].iter().position(|x| *x == name).unwrap_or(0);
            o.push(text(&"___"[..n + 1]));
            seq(a, o);
        }
        ("Association", _) => {
            o.push(text("<|"));
            seq(a, o);
            o.push(text("|>"));
        }
        ("Span", 2 | 3) => {
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    o.push(text(" ;; "));
                }
                o.push(Job::Expr(x.clone(), 306));
            }
            return 305;
        }
        ("Repeated" | "RepeatedNull", 1) => {
            o.push(Job::Expr(a[0].clone(), 171));
            // The space keeps `1 ..` and `x_. ..` apart from the numbers and patterns they would otherwise become.
            o.push(text(if name == "Repeated" { " .." } else { " ..." }));
            return 170;
        }
        ("Optional", 1) if bare(&a[0]) => {
            o.push(Job::Expr(a[0].clone(), 0));
            o.push(text("."));
        }
        ("Optional", 2) if a[0].as_sym().is_none() => {
            o.push(Job::Expr(a[0].clone(), 151));
            o.push(text(":"));
            o.push(Job::Expr(a[1].clone(), 151));
            return 150;
        }
        ("PatternTest", 2) => {
            o.push(Job::Expr(a[0].clone(), 681));
            // A call needs brackets here: x_?f[y] is something else.
            let own = a[1].as_sym().is_some();
            o.push(text(if own { "?" } else { "?(" }));
            o.push(Job::Expr(a[1].clone(), 0));
            if !own {
                o.push(text(")"));
            }
            return 680;
        }
        ("Unset", 1) => {
            o.push(Job::Expr(a[0].clone(), 41));
            o.push(text(" =. "));
            return 40;
        }
        ("Increment" | "Decrement", 1) => {
            o.push(Job::Expr(a[0].clone(), 661));
            o.push(text(if name == "Increment" { "++" } else { "--" }));
            return 660;
        }
        ("PreIncrement" | "PreDecrement", 1) => {
            o.push(text(if name == "PreIncrement" { "++" } else { "--" }));
            o.push(Job::Expr(a[0].clone(), 661));
            return 659;
        }
        ("TagSet" | "TagSetDelayed", 3) if a[0].as_sym().is_some() => {
            o.push(Job::Expr(a[0].clone(), 1000));
            o.push(text(" /: "));
            o.push(Job::Expr(a[1].clone(), 41));
            o.push(text(if name == "TagSet" { " = " } else { " := " }));
            o.push(Job::Expr(a[2].clone(), 40));
            return 40;
        }
        ("Pattern", 2) if a[0].as_sym().is_some() && !matches!(a[1].head_name(), Some("Blank" | "BlankSequence" | "BlankNullSequence")) => {
            o.push(Job::Expr(a[0].clone(), 1000));
            o.push(text(":"));
            o.push(Job::Expr(a[1].clone(), 151));
            return 150;
        }
        ("Pattern", 2) if a[0].as_sym().is_some() && matches!(a[1].head_name(), Some("Blank" | "BlankSequence" | "BlankNullSequence")) => {
            o.push(Job::Expr(a[0].clone(), 0));
            o.push(Job::Expr(a[1].clone(), 0));
        }
        _ => {
            if let (Some((op, p)), 2..) = (prec(name), a.len()) {
                for (i, x) in a.iter().enumerate() {
                    if i > 0 {
                        o.push(text(op));
                    }
                    o.push(Job::Expr(x.clone(), p + 1));
                }
                return p;
            }
            o.push(Job::Expr(h.clone(), 700));
            o.push(text("["));
            seq(a, o);
            o.push(text("]"));
        }
    }
    ATOM
}
/// Can this be written after `#`?
fn plain_name(s: &str) -> bool {
    s.starts_with(char::is_alphabetic) && s.chars().all(|c| c.is_ascii_alphanumeric())
}
/// `_` or `x_`, after which a dot says that it may be left out.
fn bare(p: &Expr) -> bool {
    let blank = |p: &Expr| p.args_of("Blank").is_some_and(|a| a.is_empty());
    blank(p) || p.args_of("Pattern").is_some_and(|a| a.len() == 2 && a[0].as_sym().is_some() && blank(&a[1]))
}
/// Plain `head[args]` text for expressions so deep that finding the nicest order of their terms at every level would
/// take too long.
fn write_deep(e: &Expr, out: &mut String, most: usize) {
    let mut todo = vec![(e, 0usize)];
    while let Some((e, k)) = todo.pop() {
        if out.len() > most {
            return;
        }
        if e.depth() < 100 {
            write(e, 0, out, most);
            continue;
        }
        let Node::Fn(h, a) = e.node() else { continue };
        match k {
            0 => {
                todo.push((e, 1));
                todo.push((h, 0));
            }
            k if k <= a.len() => {
                out.push_str(if k == 1 { "[" } else { ", " });
                todo.push((e, k + 1));
                todo.push((&a[k - 1], 0));
            }
            _ => out.push(']'),
        }
    }
}
/// Longer texts than this are cut by `Display`. Nobody can read so much, and a small expression that uses its parts many
/// times may stand for more text than there is memory.
pub const LONGEST_TEXT: usize = 1 << 26;
impl Expr {
    /// The text, or if it is longer than `most` bytes its beginning, and whether it was cut. A cut text ends with `…`,
    /// which cannot be read back in, so it is never mistaken for the whole.
    pub fn text(&self, most: usize) -> (String, bool) {
        let mut s = String::new();
        if self.depth() > 1500 { write_deep(self, &mut s, most) } else { write(self, 0, &mut s, most) }
        let cut = s.len() > most;
        if cut {
            let end = (0..=most).rev().find(|k| s.is_char_boundary(*k)).unwrap_or(0);
            s.truncate(end);
            s.push('…');
        }
        s.truncate(s.trim_end().len());
        (s, cut)
    }
}
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.text(LONGEST_TEXT).0)
    }
}
