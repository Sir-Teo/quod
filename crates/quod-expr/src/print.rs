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
        return format!("{m}*^{e}");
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
fn write(e: &Expr, min: u32, out: &mut String) {
    let wrap = |p: u32, out: &mut String, f: &mut dyn FnMut(&mut String)| {
        if p < min {
            out.push('(');
            f(out);
            out.push(')');
        } else {
            f(out)
        }
    };
    let seq = |a: &[Expr], out: &mut String| {
        for (i, x) in a.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            write(x, 0, out);
        }
    };
    let (h, a) = match e.node() {
        Node::Int(n) => return wrap(if n.is_neg() { 310 } else { 1000 }, out, &mut |o| *o += &n.to_string()),
        Node::Rat(r) => return wrap(if r.is_neg() { 310 } else { 400 }, out, &mut |o| *o += &r.to_string()),
        Node::Real(x) => return wrap(if *x < 0.0 { 310 } else { 1000 }, out, &mut |o| *o += &real_text(*x)),
        Node::Dec(r, d) => return wrap(if r.is_neg() { 310 } else { 1000 }, out, &mut |o| *o += &dec_text(r, *d)),
        Node::Str(s) => return *out += &format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        Node::Sym(s) => return *out += &s.to_string(),
        Node::Fn(h, a) => (h, a),
    };
    let name = h.as_sym().map_or("", |s| s.name());
    match (name, a.len()) {
        ("List", _) => {
            out.push('{');
            seq(a, out);
            out.push('}');
        }
        ("Plus", 2..) => wrap(310, out, &mut |o| {
            for (i, t) in display_terms(a).iter().enumerate() {
                let neg = is_negative(t);
                if i > 0 {
                    *o += if neg { " - " } else { " + " };
                } else if neg {
                    o.push('-');
                }
                write(&abs_term(t), 311, o);
            }
        }),
        ("Times", 2..) => {
            let (neg, n, d) = fraction_parts(e);
            wrap(if neg { 310 } else { 400 }, out, &mut |o| {
                if neg {
                    o.push('-');
                }
                if n.is_empty() {
                    o.push('1');
                }
                for (i, f) in n.iter().enumerate() {
                    if i > 0 {
                        o.push('*');
                    }
                    write(f, 401, o);
                }
                if !d.is_empty() {
                    o.push('/');
                    if d.len() > 1 {
                        o.push('(');
                    }
                    for (i, f) in d.iter().enumerate() {
                        if i > 0 {
                            o.push('*');
                        }
                        write(f, 401, o);
                    }
                    if d.len() > 1 {
                        o.push(')');
                    }
                }
            })
        }
        ("Power", 2) => match a[1].as_rat() {
            Some(r) if r == Rat::frac(1, 2) => {
                *out += "Sqrt[";
                write(&a[0], 0, out);
                out.push(']');
            }
            Some(r) if r.is_neg() => wrap(400, out, &mut |o| {
                *o += "1/";
                write(&fraction_parts(e).2[0], 401, o)
            }),
            _ => wrap(590, out, &mut |o| {
                write(&a[0], 591, o);
                o.push('^');
                write(&a[1], 590, o)
            }),
        },
        ("Factorial", 1) => {
            write(&a[0], 611, out);
            out.push('!');
        }
        ("Not", 1) => {
            out.push('!');
            write(&a[0], 230, out);
        }
        ("Slot", 1) => {
            out.push('#');
            if !a[0].is_int(1) {
                write(&a[0], 0, out);
            }
        }
        ("Function", 1) => wrap(90, out, &mut |o| {
            write(&a[0], 91, o);
            *o += " & ";
        }),
        ("Part", 2..) => {
            write(&a[0], 700, out);
            *out += "[[";
            seq(&a[1..], out);
            *out += "]]";
        }
        ("Blank" | "BlankSequence" | "BlankNullSequence", 0 | 1) => {
            *out += &"_".repeat(match name {
                "Blank" => 1,
                "BlankSequence" => 2,
                _ => 3,
            });
            seq(a, out);
        }
        ("Pattern", 2) if matches!(a[1].head_name(), Some("Blank" | "BlankSequence" | "BlankNullSequence")) => {
            write(&a[0], 0, out);
            write(&a[1], 0, out);
        }
        _ => {
            if let (Some((op, p)), 2..) = (prec(name), a.len()) {
                return wrap(p, out, &mut |o| {
                    for (i, x) in a.iter().enumerate() {
                        if i > 0 {
                            *o += op;
                        }
                        write(x, p + 1, o);
                    }
                });
            }
            write(h, 700, out);
            out.push('[');
            seq(a, out);
            out.push(']');
        }
    }
}
/// Plain `head[args]` text with an explicit stack, for expressions too deep to lay out nicely.
fn write_deep(e: &Expr, f: &mut fmt::Formatter) -> fmt::Result {
    let mut todo = vec![(e, 0usize)];
    while let Some((e, k)) = todo.pop() {
        if e.depth() < 100 {
            write!(f, "{e}")?;
            continue;
        }
        let Node::Fn(h, a) = e.node() else { continue };
        match k {
            0 => {
                todo.push((e, 1));
                todo.push((h, 0));
            }
            k if k <= a.len() => {
                f.write_str(if k == 1 { "[" } else { ", " })?;
                todo.push((e, k + 1));
                todo.push((&a[k - 1], 0));
            }
            _ => f.write_str("]")?,
        }
    }
    Ok(())
}
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.depth() > 1500 {
            return write_deep(self, f);
        }
        let mut s = String::new();
        write(self, 0, &mut s);
        f.write_str(s.trim_end())
    }
}
