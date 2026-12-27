//! A formula written in a language. Every division is one of decimals, every power is one that the language has, and what is
//! not certain gets brackets.
use crate::lang::{self, function, letters, L};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::{sym, Expr, Node};
use quod_num::Rat;
use L::*;

/// How tightly a piece holds together.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Hold { Choice, Order, Sum, Product, Minus, Power, Whole }
use Hold::*;
struct Piece(String, Hold);
impl Piece {
    fn at(&self, least: Hold) -> String {
        if self.1 < least { format!("({})", self.0) } else { self.0.clone() }
    }
}
struct Writer<'a> {
    l: L,
    vars: &'a [String],
    names: &'a [String],
    /// Things to say about the result.
    notes: Vec<quod_area::Say>,
}
type W = Result<Piece, quod_area::Say>;
/// Every number is a decimal there, as 1/2 of two whole numbers would be 0.
fn typed(l: L) -> bool {
    matches!(l, C | Cpp | Java | Go | Rust | Ruby | Fortran | Julia)
}
fn number(l: L, r: &Rat) -> String {
    let whole = r.is_int();
    let x = r.to_f64();
    let t = if whole && x.abs() < 1e16 { format!("{x:.0}") } else if (1e-5..1e16).contains(&x.abs()) { format!("{x}") } else { format!("{x:e}") };
    // Rust writes 1e20, which Ruby and Fortran want as 1.0e20
    let t = match t.split_once('e') {
        Some((m, e)) => format!("{m}{}e{e}", if m.contains('.') { "" } else { ".0" }),
        None if typed(l) && !t.contains('.') => t + ".0",
        None => t,
    };
    match l { Fortran => if t.contains('e') { t.replace('e', "d") } else { t + "d0" }, Excel => t.replace('e', "E"), _ => t }
}
impl Writer<'_> {
    fn num(&mut self, r: &Rat) -> Piece {
        if r.is_neg() { return Piece(format!("-{}", number(self.l, &r.abs())), Minus) }
        if r.is_int() && r.to_f64() > 9007199254740992.0 { self.say("A whole number above 2^53 is not exact any more in decimals of the machine") }
        Piece(number(self.l, r), Whole)
    }
    fn say(&mut self, s: impl Into<quod_area::Say>) {
        let s = s.into();
        if !self.notes.contains(&s) { self.notes.push(s) }
    }
    fn call(&mut self, f: &str, x: &Expr) -> W {
        let t = function(self.l, f).ok_or_else(|| say!("{l} has no {f} of its own; it needs a library", l = lang::name(self.l), f))?;
        let x = self.write(x)?;
        // A call of a method on a number needs brackets only around what falls apart
        Ok(Piece(if t.starts_with('(') && x.1 == Whole { t.replacen("(#)", &x.0, 1) } else { t.replacen('#', &x.0, 1) }, Whole))
    }
    /// A call of two numbers under its own name.
    fn two(&mut self, f: &str, a: &Expr, b: &Expr) -> W {
        let (a, b) = (self.write(a)?.0, self.write(b)?.0);
        Ok(Piece(format!("{f}({a}, {b})"), Whole))
    }
    fn power(&mut self, b: &Expr, n: &Expr) -> W {
        let l = self.l;
        if b.is(sym::E) { return self.call("Exp", n) }
        if n.as_rat().is_some_and(|r| r == Rat::frac(1, 2)) { return self.call("Sqrt", b) }
        let whole = n.as_int().and_then(|n| n.to_i64());
        let x = self.write(b)?;
        // Two or three equal factors are faster and more exact than a power
        if let (C | Cpp | Java | Go | JavaScript, Some(k @ 2..=3), true) = (l, whole, x.1 == Whole && !x.0.contains('(') && b.as_sym().is_some()) {
            return Ok(Piece(vec![x.0; k as usize].join("*"), Product));
        }
        if n.as_rat().is_some_and(|r| !r.is_int()) && !b.is_number() { self.say("A root of a number below 0 gives no number there, while Quod goes on with complex numbers") }
        Ok(match l {
            Python | Ruby | Php | Perl | Fortran | NumPy | JavaScript => {
                // Whole powers stay whole numbers: a decimal power of a number below 0 has no value in some languages
                let n = match whole { Some(n) if n >= 0 => n.to_string(), Some(n) => format!("({n})"), None => { let n = self.write(n)?; n.at(Whole) } };
                Piece(format!("{}**{n}", x.at(Whole)), Power)
            }
            Rust => match whole.filter(|n| n.abs() < 1 << 30) { Some(n) => Piece(format!("f64::powi({}, {n})", x.0), Whole), None => { let n = self.write(n)?; Piece(format!("f64::powf({}, {})", x.0, n.0), Whole) } },
            C | Cpp | Java | Go => { let n = self.write(n)?; Piece(format!("{}({}, {})", match l { C => "pow", Cpp => "std::pow", Java => "Math.pow", _ => "math.Pow" }, x.0, n.0), Whole) }
            _ => {
                let n = match whole { Some(n) if n >= 0 => n.to_string(), Some(n) => format!("({n})"), None => { let n = self.write(n)?; n.at(Whole) } };
                Piece(format!("{}{}{n}", x.at(Whole), if l == Matlab { ".^" } else { "^" }), Power)
            }
        })
    }
    fn product(&mut self, a: &[Expr]) -> W {
        // log(1000)/log(10) is 2.9999999999999996 where log10(1000) is 3
        let log = |x: &Expr| match x.args_of("Log") { Some([x]) => Some(x.clone()), _ => None };
        for (base, f) in [(10, "Log10"), (2, "Log2")] {
            let below = |x: &Expr| matches!(x.args_of("Power"), Some([b, n]) if n.is_int(-1) && log(b).is_some_and(|b| b.is_int(base)));
            if let (Some(i), Some(j), true) = (a.iter().position(below), a.iter().position(|x| log(x).is_some()), function(self.l, f).is_some()) {
                let v: Vec<Expr> = a.iter().enumerate().filter(|x| x.0 != i).map(|(k, x)| match log(x) { Some(y) if k == j => Expr::call(f, vec![y]), _ => x.clone() }).collect();
                return self.product(&v);
            }
        }
        let (mut minus, mut up, mut down) = (false, vec![], vec![]);
        for x in a {
            if let Some(r) = x.as_rat() {
                minus ^= r.is_neg();
                let r = r.abs();
                if !Rat::from(r.num().clone()).is_one() { up.push(self.num(&Rat::from(r.num().clone())).at(Product)) }
                if !r.is_int() { down.push(self.num(&Rat::from(r.den().clone())).at(Power)) }
                continue;
            }
            match x.args_of("Power") {
                Some([b, n]) if n.as_rat().is_some_and(|r| r.is_neg()) => {
                    let n = Expr::rat(n.as_rat().map_or(Rat::one(), |r| r.abs()));
                    let d = if n.is_int(1) { self.write(b)? } else { self.power(b, &n)? };
                    // Behind a stroke x*x would mean something else
                    down.push(d.at(Power));
                }
                _ => { let p = self.write(x)?; up.push(p.at(if up.is_empty() { Product } else { Power })) }
            }
        }
        let (times, over) = if self.l == Matlab { (".*", "./") } else { ("*", "/") };
        let mut t = if up.is_empty() { number(self.l, &Rat::one()) } else { up.join(times) };
        let hold = if up.len() + down.len() > 1 || !down.is_empty() { Product } else { Whole };
        match down.len() { 0 => {} 1 => t += &format!("{over}{}", down[0]), _ => t += &format!("{over}({})", down.join(times)) }
        // With the minus in brackets nobody has to know what goes first: in Excel -2^2 is 4
        Ok(if minus { if self.l == Excel && up.first().is_some_and(|u| u.contains('^')) { Piece(format!("-({t})"), Minus) } else { Piece(format!("-{t}"), Minus) } } else { Piece(t, hold) })
    }
    fn sum(&mut self, a: &[Expr]) -> W {
        let mut t = String::new();
        // A leading minus reads badly, so something without one goes first if there is any, and best no bare number: people
        // write x^2 + 1. The order of the rest stays
        let first = a.iter().position(|x| !starts_minus(x) && !x.is_number()).or_else(|| a.iter().position(|x| !starts_minus(x))).unwrap_or(0);
        for x in std::iter::once(&a[first]).chain(a.iter().enumerate().filter(|(k, _)| *k != first).map(|(_, x)| x)) {
            let p = self.write(x)?.at(Product);
            t = if t.is_empty() { p } else if let Some(rest) = p.strip_prefix('-') { format!("{t} - {rest}") } else { format!("{t} + {p}") };
        }
        Ok(Piece(t, Sum))
    }
    fn truth(&mut self, e: &Expr) -> W {
        let l = self.l;
        let list = |w: &mut Self, a: &[Expr], word: &str, f: &str| -> W {
            let v = a.iter().map(|x| w.truth(x)).collect::<Result<Vec<_>, _>>()?;
            Ok(if l == Excel { Piece(format!("{f}({})", v.iter().map(|p| p.0.clone()).collect::<Vec<_>>().join(", ")), Whole) } else { Piece(v.iter().map(|p| format!("({})", p.0)).collect::<Vec<_>>().join(word), Choice) })
        };
        let (and, or, not) = match l { Python => (" and ", " or ", "not "), NumPy | Matlab => (" & ", " | ", "~"), Fortran => (" .and. ", " .or. ", ".not. "), _ => (" && ", " || ", "!") };
        let words = match e.head_name() { Some("Less") => "<", Some("LessEqual") => "<=", Some("Greater") => ">", Some("GreaterEqual") => ">=", Some("Equal") => match l { Excel => "=", _ => "==" }, Some("Unequal") => match l { Excel => "<>", Matlab => "~=", Fortran => "/=", _ => "!=" }, _ => "" };
        match (e.head_name().unwrap_or(""), e.args()) {
            (_, [a, b]) if !words.is_empty() => { let (a, b) = (self.write(a)?.at(Sum), self.write(b)?.at(Sum)); Ok(Piece(format!("{a} {words} {b}"), Order)) }
            (h, a) if !words.is_empty() && a.len() > 2 => { let v: Vec<Expr> = a.windows(2).map(|w| Expr::call(h, w.to_vec())).collect(); list(self, &v, and, "AND") }
            ("And", a) => list(self, a, and, "AND"),
            ("Or", a) => list(self, a, or, "OR"),
            ("Not", [a]) => { let a = self.truth(a)?; Ok(Piece(if l == Excel { format!("NOT({})", a.0) } else { format!("{not}({})", a.0) }, Whole)) }
            _ => Err(say!("{e} is no comparison that can be written in {l}", e = e.clone(), l = lang::name(l))),
        }
    }
    fn choice(&mut self, c: &Expr, a: &Expr, b: &Expr) -> W {
        let (c, a, b) = (self.truth(c)?, self.write(a)?, self.write(b)?);
        Ok(match self.l {
            Python => Piece(format!("{} if {} else {}", a.at(Sum), c.0, b.at(Choice)), Choice),
            NumPy => Piece(format!("np.where({}, {}, {})", c.0, a.0, b.0), Whole),
            Rust | Julia => Piece(if self.l == Rust { format!("(if {} {{ {} }} else {{ {} }})", c.0, a.0, b.0) } else { format!("(({}) ? {} : {})", c.0, a.at(Sum), b.at(Sum)) }, Whole),
            Excel => Piece(format!("IF({}, {}, {})", c.0, a.0, b.0), Whole),
            R => Piece(format!("ifelse({}, {}, {})", c.0, a.0, b.0), Whole),
            Fortran => Piece(format!("merge({}, {}, {})", a.0, b.0, c.0), Whole),
            Go | Matlab => return Err(say!("{l} cannot choose between two values inside a formula: write an if around two formulas", l = lang::name(self.l))),
            _ => Piece(format!("(({}) ? {} : {})", c.0, a.at(Sum), b.at(Sum)), Whole),
        })
    }
    /// The larger or the smaller of several numbers.
    fn extreme(&mut self, a: &[Expr], large: bool) -> W {
        let v = a.iter().map(|x| Ok(self.write(x)?.0)).collect::<Result<Vec<_>, quod_area::Say>>()?;
        let n = if large { "max" } else { "min" };
        let nest = |f: &str| v[1..].iter().fold(v[0].clone(), |t, x| format!("{f}({t}, {x})"));
        Ok(Piece(match self.l {
            Python | Php | R | Julia | Fortran => format!("{n}({})", v.join(", ")),
            JavaScript => format!("Math.{n}({})", v.join(", ")),
            Excel => format!("{}({})", n.to_uppercase(), v.join(", ")),
            Ruby => format!("[{}].{n}", v.join(", ")),
            NumPy => nest(if large { "np.maximum" } else { "np.minimum" }),
            Java => nest(if large { "Math.max" } else { "Math.min" }),
            Go => nest(if large { "math.Max" } else { "math.Min" }),
            Rust => nest(if large { "f64::max" } else { "f64::min" }),
            C => nest(if large { "fmax" } else { "fmin" }),
            Cpp => nest(if large { "std::fmax" } else { "std::fmin" }),
            Matlab => nest(n),
            Perl | Bash => return Err(say!("{l} has no {n} of its own; it needs a library", l = lang::name(self.l), n)),
        }, Whole))
    }
    /// To the nearest whole number, and at a half to the even one, as Quod does.
    fn round(&mut self, x: &Expr) -> W {
        let t = self.write(x)?;
        self.say("At a half this goes to the even neighbour, as Quod does: 2.5 becomes 2");
        let f = match self.l { Python => "round(#)", NumPy => "np.rint(#)", Java => "Math.rint(#)", C => "nearbyint(#)", Cpp => "std::nearbyint(#)", Go => "math.RoundToEven(#)", Rust => "f64::round_ties_even(#)", Ruby => "(#).round(half: :even)", Php => "round(#, 0, PHP_ROUND_HALF_EVEN)", R | Julia => "round(#)", l => return Err(say!("{l} rounds a half in another way than Quod: use Floor[x + 1/2] and look at the halves", l = lang::name(l))) };
        Ok(Piece(f.replacen('#', &t.0, 1), Whole))
    }
    fn write(&mut self, e: &Expr) -> W {
        let l = self.l;
        if let Some(r) = e.as_rat() {
            if r.is_int() { return Ok(self.num(&r)) }
            return self.product(std::slice::from_ref(e));
        }
        if let Some(x) = e.as_real() {
            let Some(r) = Rat::from_f64(x) else { return Err("Infinity and what is no number cannot stand in a formula".into()) };
            return Ok(self.num(&r));
        }
        match e.node() {
            Node::Dec(r, _) => return Ok(self.num(r)),
            Node::Sym(s) => {
                if let Some(k) = self.vars.iter().position(|v| v == s.name()) { return Ok(Piece(self.names[k].clone(), Whole)) }
                let own = match (*s, l) {
                    (sym::PI, Python) => "math.pi", (sym::PI, NumPy) => "np.pi", (sym::PI, JavaScript | Java) => "Math.PI", (sym::PI, Go) => "math.Pi", (sym::PI, Rust) => "std::f64::consts::PI",
                    (sym::PI, Ruby) => "Math::PI", (sym::PI, Php) => "M_PI", (sym::PI, Excel) => "PI()", (sym::PI, Matlab | R | Julia) => "pi",
                    _ => "",
                };
                if !own.is_empty() { return Ok(Piece(own.into(), Whole)) }
                // C, Perl and Fortran have no name for it, so its digits stand there
                let x = match *s { sym::PI => std::f64::consts::PI, sym::E => std::f64::consts::E, sym::GOLDEN_RATIO => 1.618_033_988_749_895, sym::DEGREE => std::f64::consts::PI / 180.0, sym::EULER_GAMMA => 0.577_215_664_901_532_9, sym::I => return Err("Complex numbers cannot be written in a program here yet".into()), _ => return Err(say!("{e} has no value of its own that could be written", e = e.clone())) };
                return Ok(Piece(match l { Fortran => format!("{x}d0"), _ => format!("{x}") }, Whole));
            }
            _ => {}
        }
        let below = |w: &mut Self, f: &str, e: &Expr| -> W { let x = w.call(f, e)?; let one = number(l, &Rat::one()); Ok(Piece(format!("{one}{}{}", if l == Matlab { "./" } else { "/" }, x.at(Power)), Product)) };
        match (e.head_name().unwrap_or(""), e.args()) {
            ("Plus", a) if !a.is_empty() => self.sum(a),
            ("Times", a) if !a.is_empty() => self.product(a),
            ("Power", [_, n]) if n.as_rat().is_some_and(|r| r.is_neg()) => self.product(std::slice::from_ref(e)),
            ("Power", [b, n]) => self.power(b, n),
            ("Sec", [x]) => below(self, "Cos", x),
            ("Csc", [x]) => below(self, "Sin", x),
            ("Cot", [x]) => below(self, "Tan", x),
            ("Sech", [x]) => below(self, "Cosh", x),
            ("Csch", [x]) => below(self, "Sinh", x),
            ("Coth", [x]) => below(self, "Tanh", x),
            ("ArcTan", [x, y]) => match l { Excel => self.two("ATAN2", x, y), Fortran | Matlab | R | C | Php | Perl => self.two("atan2", y, x), Python => self.two("math.atan2", y, x), NumPy => self.two("np.arctan2", y, x), JavaScript | Java | Ruby => self.two("Math.atan2", y, x), Cpp => self.two("std::atan2", y, x), Go => self.two("math.Atan2", y, x), Rust => self.two("f64::atan2", y, x), _ => self.two("atan", y, x) },
            ("Max", a) if !a.is_empty() && !a[0].is_list() => self.extreme(a, true),
            ("Min", a) if !a.is_empty() && !a[0].is_list() => self.extreme(a, false),
            ("Round", [x]) => self.round(x),
            // The remainder has the sign of the second number here, and of the first one in most languages
            ("Mod", [x, y]) => { let q = Expr::call("Floor", vec![Expr::call("Times", vec![x.clone(), Expr::call("Power", vec![y.clone(), Expr::from(-1)])])]); self.say("The remainder is written with floor, as % has another sign in some languages when a number is below 0"); self.write(&Expr::call("Plus", vec![x.clone(), Expr::call("Times", vec![Expr::from(-1), y.clone(), q])])) }
            ("If", [c, a, b]) => self.choice(c, a, b),
            ("Piecewise", [v, rest @ ..]) if v.is_list() && rest.len() < 2 => {
                let last = rest.first().cloned().unwrap_or(Expr::from(0));
                let e = v.args().iter().rev().try_fold(last, |t, p| match p.args() { [x, c] => Some(Expr::call("If", vec![c.clone(), x.clone(), t])), _ => None });
                e.map_or(Err("These cases cannot be read".into()), |e| self.write(&e))
            }
            ("Sign", [x]) => { let zero = Expr::from(0); let e = Expr::call("If", vec![Expr::call("Greater", vec![x.clone(), zero.clone()]), Expr::from(1), Expr::call("If", vec![Expr::call("Less", vec![x.clone(), zero.clone()]), Expr::from(-1), zero])]); self.write(&e) }
            (f, [x]) if lang::FUNCTIONS.lines().any(|t| t.split_whitespace().next() == Some(f)) => {
                if matches!(f, "Sqrt" | "Log" | "Log10" | "Log2" | "ArcSin" | "ArcCos" | "ArcCosh" | "ArcTanh") && !x.is_number() {
                    let l = lang::name(l);
                    self.say(if matches!(self.l, Python | Ruby | Perl | Julia) { say!("Outside the numbers for which it is defined, {f} stops {l} with an error, while Quod goes on with complex numbers", f = f.to_lowercase(), l) } else if self.l == Excel { say!("Outside the numbers for which it is defined, {f} gives #NUM! in {l}, while Quod goes on with complex numbers", f = f.to_lowercase(), l) } else { say!("Outside the numbers for which it is defined, {f} gives NaN in {l}, no number, while Quod goes on with complex numbers", f = f.to_lowercase(), l) });
                }
                self.call(f, x)
            }
            (h, _) => Err(say!("{h} cannot be written in {l} yet. What can be written: + - * / and powers, roots, exp, log, the trigonometric and hyperbolic functions, abs, floor, max, min and If", h = if h.is_empty() { e.to_string() } else { h.to_string() }, l = lang::name(l))),
        }
    }
}
fn starts_minus(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r.is_neg()) || e.args_of("Times").and_then(|a| a.first()).is_some_and(starts_minus)
}
/// The letters of a formula in the order of the alphabet.
fn vars(e: &Expr, out: &mut Vec<String>) {
    if let Some(s) = e.as_sym() { if !quod_expr::is_constant_sym(s) && !e.is_sym("True") && !e.is_sym("False") && !out.iter().any(|v| v == s.name()) { out.push(s.name().into()) } }
    e.args().iter().for_each(|x| vars(x, out));
}
struct Written { line: String, vars: Vec<String>, names: Vec<String> }
fn written(cx: &mut Cx, f: &Expr, l: L) -> R<Written> {
    if f.leaves() > 3000 || f.depth() > 200 { return cx.refuse(No::Unsupported, "This formula is too long to be written in a program") }
    let mut v = vec![];
    vars(f, &mut v);
    v.sort_by_key(|n| (n.to_lowercase(), n.clone()));
    if l == Excel && v.len() > 26 { return cx.refuse(No::Unsupported, "More than 26 letters do not fit into one row of cells") }
    let go = |names: &[String]| { let mut w = Writer { l, vars: &v, names, notes: vec![] }; w.write(f).map(|p| (p.0, w.notes)) };
    // The first round shows which functions are called, whose names a letter may not have
    let names = letters(l, &v, "");
    let line = go(&names).or_else(|m| cx.refuse(No::Unsupported, m))?.0;
    let names = letters(l, &v, &line);
    let (line, notes) = go(&names).or_else(|m| cx.refuse(No::Unsupported, m))?;
    notes.into_iter().for_each(|n| cx.note(n));
    if l == Excel {
        for (v, n) in v.iter().zip(&names) { cx.note(say!("{v} stands in the cell {n}", v, n)) }
        cx.note("In an Excel of another language the functions have other names, and ; may stand where a comma stands here");
    } else {
        for (v, n) in v.iter().zip(&names).filter(|(v, n)| n.trim_start_matches('$') != v.as_str()) { cx.note(say!("{v} is called {n} there, as the name is taken or cannot be written", v, n)) }
    }
    Ok(Written { line, vars: v, names })
}
fn unrun(cx: &mut Cx, l: L) {
    if matches!(l, Matlab | Fortran | R | Julia) { cx.note(say!("Such lines were written after the manual and were not run, as no {l} was on the machine where Quod is tested", l = lang::name(l))) }
}
pub fn line(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(l) = lang::of(&a[1]) else { return cx.refuse(No::Input, "This language is not known here") };
    let w = written(cx, &a[0], l)?;
    let need = match l { Python if w.line.contains("math.") => "It needs import math", NumPy if w.line.contains("np.") => "It needs import numpy as np", C if w.line.contains('(') && calls(&w.line) => "It needs #include <math.h>", Cpp if w.line.contains("std::") => "It needs #include <cmath>", Go if w.line.contains("math.") => "It needs import \"math\"", Perl if w.line.contains("POSIX::") => "It needs use POSIX ();", _ => "" };
    if !need.is_empty() { cx.note(need) }
    if matches!(l, C | Cpp | Java | Go | Rust | Fortran | Ruby) && !w.vars.is_empty() { cx.note(say!("The letters stand for decimals ({kind}). With whole numbers {l} would leave out what is behind the point in a division", kind = match l { Go => "float64", Rust => "f64", Fortran => "double precision", Ruby => "Float", _ => "double" }, l = lang::name(l))) }
    unrun(cx, l);
    Ok(Out::Done(Expr::str(if l == Excel { format!("={}", w.line) } else { w.line })))
}
/// Is a function called?
fn calls(t: &str) -> bool {
    t.match_indices('(').any(|(k, _)| t[..k].ends_with(|c: char| c.is_ascii_alphanumeric()))
}
pub fn function_source(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(l) = lang::of(&a[1]) else { return cx.refuse(No::Input, "This language is not known here") };
    let w = written(cx, &a[0], l)?;
    let (e, n, all) = (&w.line, &w.names, w.names.join(", "));
    let each = |f: fn(&String) -> String| n.iter().map(f).collect::<Vec<_>>().join(", ");
    let math = |t: &str, used: &str| if e.contains(used) { format!("{t}\n\n") } else { String::new() };
    let t = match l {
        Python => format!("{}def f({all}):\n    return {e}\n", math("import math", "math.")),
        NumPy => format!("import numpy as np\n\ndef f({all}):\n    return {e}\n"),
        JavaScript => format!("function f({all}) {{\n  return {e};\n}}\n"),
        Java => format!("static double f({}) {{\n    return {e};\n}}\n", each(|x| format!("double {x}"))),
        C => format!("{}double f({}) {{\n    return {e};\n}}\n", if calls(e) { "#include <math.h>\n\n" } else { "" }, if n.is_empty() { "void".into() } else { each(|x| format!("double {x}")) }),
        Cpp => format!("{}double f({}) {{\n    return {e};\n}}\n", math("#include <cmath>", "std::"), each(|x| format!("double {x}"))),
        Go => format!("{}func f({}) float64 {{\n\treturn {e}\n}}\n", math("import \"math\"", "math."), if n.is_empty() { String::new() } else { format!("{all} float64") }),
        Rust => format!("fn f({}) -> f64 {{\n    {e}\n}}\n", each(|x| format!("{x}: f64"))),
        Ruby => format!("def f({all})\n{}  {e}\nend\n", n.iter().map(|x| format!("  {x} = {x}.to_f\n")).collect::<String>()),
        Php => format!("function f({all}) {{\n    return {e};\n}}\n"),
        Perl => format!("{}sub f {{\n    my ({all}) = @_;\n    return {e};\n}}\n", math("use POSIX ();", "POSIX::")),
        Excel if n.is_empty() => format!("={e}"),
        Excel => {
            // Names such as c, r and a1 are cells
            let names: Vec<String> = w.vars.iter().enumerate().map(|(k, v)| if v.len() == 1 && v.is_ascii() && !"cCrR".contains(v.as_str()) { v.clone() } else { format!("arg{}_", k + 1) }).collect();
            let mut own = Writer { l, vars: &w.vars, names: &names, notes: vec![] };
            let e = own.write(&a[0]).or_else(|m| cx.refuse(No::Unsupported, m))?.0;
            format!("=LAMBDA({}, {e})", names.join(", "))
        }
        Matlab => format!("function value = f({all})\n    value = {e};\nend\n"),
        R => format!("f <- function({all}) {{\n  {e}\n}}\n"),
        Julia => format!("function f({all})\n    return {e}\nend\n"),
        Fortran => {
            // A line of Fortran has 132 places
            let mut out = String::new();
            let mut wide = 12;
            for (k, p) in e.split(' ').enumerate() {
                if wide + p.len() > 110 { out += " &\n      "; wide = 6 } else if k > 0 { out.push(' ') }
                out += p;
                wide += p.len() + 1;
            }
            if out.lines().any(|l| l.len() > 130) { return cx.refuse(No::Unsupported, "A piece of this formula is longer than a line of Fortran may be") }
            format!("pure function f({all}) result(value)\n  implicit none\n{}  double precision :: value\n  value = {out}\nend function f\n", if n.is_empty() { String::new() } else { format!("  double precision, intent(in) :: {all}\n") })
        }
        Bash => return cx.refuse(No::Unsupported, "The shell has no decimals, so no formula can be written in it"),
    };
    unrun(cx, l);
    if l == Excel { cx.note("An older Excel does not know LAMBDA, and this line was not run, only the formula without it. Give it a name in the manager of names, and then call it like any function") }
    Ok(Out::Done(Expr::call("SourceCode", vec![Expr::str(t.trim_end()), a[1].clone()])))
}
