//! What a line of arithmetic gives in a language: whole numbers that are cut, remainders with a sign, ^ that is no power, and
//! numbers that run over.
use crate::{lang::{self, L::{self, *}}, parse::{parse, Ast, Op::{self, *}}};
use quod_area::{say, Cx, No, Out, Say, R as Reply};
use quod_expr::Expr;
use quod_num::{Int, Rat};

#[derive(Clone, Debug)]
enum V { Whole(Int), Real(f64), /// Go keeps numbers that are written down exact until they are used; a whole power below 0 is a fraction in Ruby.
    Exact(Rat) }
use V::*;
/// The result, or how the program stops.
enum End { Stops(Say), Unknown(Say) }
type T<X> = Result<X, End>;
fn stops<X>(s: impl Into<Say>) -> T<X> { Err(End::Stops(s.into())) }
fn unknown<X>(s: impl Into<Say>) -> T<X> { Err(End::Unknown(s.into())) }

/// The bits of a whole number, and nothing where it has as many as it needs or where all numbers are decimals.
fn bits(l: L) -> Option<u32> {
    match l { C | Cpp | Java | Rust => Some(32), Go | Php | Perl | Julia => Some(64), _ => None }
}
/// All numbers are decimals there.
fn decimals_only(l: L) -> bool {
    matches!(l, JavaScript | Excel | Matlab | R)
}
fn real(v: &V) -> f64 {
    match v { Whole(n) => n.to_f64(), Real(x) => *x, Exact(r) => r.to_f64() }
}
fn fits(n: &Int, bits: u32) -> bool {
    n.abs().bits() < bits as usize || n.is_neg() && (n.abs() - &Int::ONE).bits() < bits as usize
}
/// A whole number after a calculation, as wide as the language has them.
fn kept(l: L, n: Int) -> T<V> {
    let Some(b) = bits(l) else { return Ok(Whole(n)) };
    if fits(&n, b) || l == Go { return Ok(Whole(n)) }
    let wraps = |b: u32| { let m = Int::ONE.shl(b as usize); let r = n.div_floor(&m).1; Whole(if r.bits() == b as usize { r - &m } else { r }) };
    match l {
        Java => Ok(wraps(32)),
        Julia => Ok(wraps(64)),
        Php => Ok(Real(n.to_f64())),
        // Perl also has whole numbers without a sign
        Perl => Ok(if !n.is_neg() && n.bits() <= 64 { Whole(n) } else { Real(n.to_f64()) }),
        Rust => stops("The result does not fit into an i32, which ends at 2147483647: the compiler refuses the line, or the program stops with \"attempt to ... with overflow\""),
        _ => unknown(say!("The result does not fit into an int of 32 bits, which ends at 2147483647. What then happens is not defined in {l}: use long long", l = lang::name(l))),
    }
}
fn number(t: &str, l: L) -> T<V> {
    let whole = !t.contains(['.', 'e']);
    if decimals_only(l) || !whole {
        if l == Go { return quod_num::Rat::parse(t).map(Exact).map_or_else(|| unknown("This number cannot be read"), Ok) }
        return t.parse().map(Real).or_else(|_| unknown("This number cannot be read"));
    }
    let n: Int = match Int::parse(t) { Some(n) => n, None => return unknown("This number cannot be read") };
    match l {
        C | Cpp | Java | Rust | Julia if !fits(&n, if l == Julia { 64 } else { 32 }) => unknown(say!("{n} is larger than the usual whole numbers of {l}; numbers of the longer kinds are not worked out here", n = t.to_string(), l = lang::name(l))),
        _ => kept(l, n),
    }
}
fn small(v: &V, l: L) -> T<i64> {
    match v {
        Whole(n) if n.abs().bits() < 63 => n.to_i64().map_or_else(|| unknown("This number is too large"), Ok),
        // JavaScript cuts to 32 bits first
        Real(x) if l == JavaScript => Ok(if x.is_finite() { x.trunc().rem_euclid(4294967296.0) as u32 as i32 as i64 } else { 0 }),
        Real(x) if matches!(l, Php | Perl) && x.abs() < 1e18 => Ok(x.trunc() as i64),
        Whole(_) => unknown("This number is too large to be worked out bit by bit here"),
        Real(_) if matches!(l, Php | Perl) => unknown("This number is too large to be worked out bit by bit here"),
        _ => stops(say!("{l} takes whole numbers only for this sign", l = lang::name(l))),
    }
}
fn no_zero<X>(l: L) -> T<X> {
    match l {
        Python => stops("ZeroDivisionError: Python stops with this error"),
        Ruby => stops("ZeroDivisionError (divided by 0): Ruby stops with this error"),
        Java => stops("ArithmeticException: Java stops with / by zero"),
        Php => stops("DivisionByZeroError: PHP stops with this error"),
        Perl => stops("Perl stops with \"Illegal division by zero\""),
        Excel => stops("#DIV/0! stands in the cell"),
        Go | Rust => stops(say!("The compiler of {l} refuses this line: division by zero", l = lang::name(l))),
        _ => unknown(say!("A whole number divided by 0 is not defined in {l}; most programs stop there", l = lang::name(l))),
    }
}
/// The remainder with the sign of the second number.
fn floor_mod(a: f64, b: f64) -> f64 {
    let r = a % b;
    if r != 0.0 && (r < 0.0) != (b < 0.0) { r + b } else { r }
}
/// Python gives a remainder of 0 the sign of the second number, and a cut quotient of 0 that of the whole quotient.
fn python_mod(a: f64, b: f64) -> f64 {
    let r = floor_mod(a, b);
    if r == 0.0 { r.copysign(b) } else { r }
}
fn two(op: Op, a: V, b: V, l: L) -> T<V> {
    // The compiler of Go moves the bits of 1.0 as those of 1
    let whole = |v: V| match v { Exact(r) if r.is_int() => Whole(r.num().clone()), v => v };
    let (a, b) = if matches!(op, Left | Right) { (whole(a), whole(b)) } else { (a, b) };
    if l == Rust && matches!((&a, &b), (Whole(_), Real(_)) | (Real(_), Whole(_))) { return stops("The compiler of Rust refuses this line: whole numbers and decimals do not mix there. Write 2.0 instead of 2") }
    if let (Whole(x), Whole(y)) = (&a, &b) {
        return match op {
            Add => kept(l, x + y),
            Sub => kept(l, x - y),
            Mul => kept(l, x * y),
            Div | Floor | Mod if y.is_zero() && !(l == Julia && op == Div) => no_zero(l),
            Div if matches!(l, C | Cpp | Java | Go | Rust) => kept(l, x.divrem(y).0),
            Div if l == Ruby => Ok(Whole(x.div_floor(y).0)),
            Div if matches!(l, Php | Perl) && x.divrem(y).1.is_zero() => kept(l, x.divrem(y).0),
            // 0/-3 is -0.0 in Python
            Div if x.is_zero() && y.is_neg() => Ok(Real(-0.0)),
            Div => Ok(Real(Rat::new(x.clone(), y.clone()).to_f64())),
            Floor if l == Julia => kept(l, x.divrem(y).0),
            Floor => Ok(Whole(x.div_floor(y).0)),
            Mod if matches!(l, Python | NumPy | Ruby | Perl) => Ok(Whole(x.div_floor(y).1)),
            Mod => Ok(Whole(x.divrem(y).1)),
            Pow => {
                if y.is_neg() {
                    return match l { Ruby if x.is_zero() => no_zero(l), Ruby if x.abs().is_one() => Ok(Whole(if y.divrem(&Int::from(2)).1.is_zero() { Int::ONE } else { x.clone() })), Ruby if (y.abs().to_u64().unwrap_or(u64::MAX)).saturating_mul(x.bits() as u64) > 20_000 => unknown("This number has too many digits to be shown"), Ruby => Ok(Exact(Rat::new(x.clone(), Int::ONE).pow(y.to_i64().unwrap_or(-1)))), Julia if !x.abs().is_one() => stops("DomainError: Julia stops, as a whole number has no whole power below 0. Write 2.0^-1"), Python if x.is_zero() => stops("ZeroDivisionError: Python stops with this error"), _ => Ok(Real(x.to_f64().powf(y.to_f64()))) };
                }
                let n = y.to_u64().unwrap_or(u64::MAX);
                if (x.bits() as u64).saturating_mul(n) > 20_000 { return if matches!(l, Php | Perl) { Ok(Real(x.to_f64().powf(y.to_f64()))) } else { unknown("This number has too many digits to be shown") } }
                let v = x.pow(n);
                // Perl keeps a power whole up to 63 bits only
                if l == Perl && v.bits() > 63 { Ok(Real(v.to_f64())) } else { kept(l, v) }
            }
            // Perl works bit by bit with 64 bits and without a sign: -3 | 1 is 18446744073709551613
            And | Or | Xor | Left | Right if l == Perl => {
                let (x, y) = (small(&a, l)? as u64, small(&b, l)? as u64);
                if matches!(op, Left | Right) && y > 63 { return unknown(say!("Moving bits by {n} places is not worked out for Perl here", n = text(&b, l))) }
                Ok(Whole(Int::from(match op { And => x & y, Or => x | y, Xor => x ^ y, Left => x << y, _ => x >> y })))
            }
            And | Or | Xor => { let (x, y) = (small(&a, l)?, small(&b, l)?); kept(l, Int::from(match op { And => x & y, Or => x | y, _ => x ^ y })) }
            Left | Right => {
                let (x, n) = (small(&a, l)?, small(&b, l)?);
                let most = bits(l).map_or(2000, |b| b as i64);
                if n < 0 || n >= most { return unknown(say!("Moving bits by {n} places has no plain meaning in {l}", n = n.to_string(), l = lang::name(l))) }
                if op == Left && x < 0 && matches!(l, C | Cpp) { return unknown(say!("Moving the bits of a number below 0 to the left is not defined in C and in older C++")) }
                if op == Right { return Ok(Whole(Int::from(x >> n.min(63)))) }
                let v = Int::from(x) * &Int::ONE.shl(n as usize);
                // Bits that are moved out are lost without a word
                if matches!(l, Php | Perl | Rust) && !fits(&v, bits(l).unwrap_or(64)) { return unknown("Bits are moved out of the number at its end, which is not worked out here") }
                kept(l, v)
            }
            Not | Percent => unknown("This sign stands in front of one number"),
        };
    }
    if l == Go || l == Ruby && !matches!((&a, &b), (Real(_), _) | (_, Real(_))) && !matches!(op, Mod | Pow) {
        let exact = |v: V| match v { Whole(n) => Rat::from(n), Exact(r) => r, Real(x) => Rat::from_f64(x).unwrap_or(Rat::zero()) };
        let (x, y) = (exact(a), exact(b));
        return match op { Add => Ok(Exact(&x + &y)), Sub => Ok(Exact(&x - &y)), Mul => Ok(Exact(&x * &y)), Div if y.is_zero() => no_zero(l), Div => Ok(Exact(&x / &y)), _ => stops("The compiler of Go takes whole numbers only for this sign") };
    }
    let (x, y) = (real(&a), real(&b));
    // Perl keeps the sum of 1e3 and a whole number whole, but not always
    if l == Perl && matches!(op, Add | Sub | Mul) && x.fract() == 0.0 && y.fract() == 0.0 && match op { Mul => x * y, Sub => x - y, _ => x + y }.abs() >= 1e15 { return unknown("Whether Perl prints all digits of this large number is not worked out here") }
    match op {
        Add => Ok(Real(x + y)),
        Sub => Ok(Real(x - y)),
        Mul => Ok(Real(x * y)),
        Div | Mod | Floor if y == 0.0 && (matches!(l, Python | Php | Perl | Excel) || l == Ruby && op == Mod) => no_zero(l),
        _ if l == Ruby && matches!((&a, &b), (Exact(_), _) | (_, Exact(_))) && matches!(op, Mod | Pow) => unknown("This is not worked out for fractions of Ruby here"),
        Div => Ok(Real(x / y)),
        Floor if matches!(l, Python | R | NumPy) => { let q = ((x - floor_mod(x, y)) / y).round(); Ok(Real(if q == 0.0 { q.copysign(x / y) } else { q })) }
        Floor => Ok(Real((x / y).trunc())),
        Mod => match l {
            Python | NumPy => Ok(Real(python_mod(x, y))),
            R | Ruby => Ok(Real(floor_mod(x, y))),
            Php | Perl => two(Mod, Whole(Int::from(small(&a, l)?)), Whole(Int::from(small(&b, l)?)), l),
            C | Cpp => stops("The compiler refuses this line: % takes whole numbers only. For decimals there is fmod(x, y)"),
            _ => Ok(Real(x % y)),
        },
        Pow if x < 0.0 && y.fract() != 0.0 => match l { Excel => stops("#NUM! stands in the cell"), Julia => stops("DomainError: Julia stops here"), Python | Ruby | Matlab => unknown("The result is a complex number, which is not worked out here"), _ => Ok(Real(f64::NAN)) },
        Pow if x == 0.0 && y < 0.0 && matches!(l, Python | Excel) => no_zero(l),
        Pow => { let v = x.powf(y); if l == Python && v.is_infinite() && x.is_finite() && y.is_finite() { stops("OverflowError: Python stops with this error") } else { Ok(Real(v)) } }
        _ if matches!(l, JavaScript) => {
            let (x, y) = (small(&a, l)? as i32, small(&b, l)? as i32);
            Ok(Real(match op { And => x & y, Or => x | y, Xor => x ^ y, Left => x.wrapping_shl(y as u32 & 31), _ => x >> (y as u32 & 31) } as f64))
        }
        _ if matches!(l, Php | Perl) => two(op, Whole(Int::from(small(&a, l)?)), Whole(Int::from(small(&b, l)?)), l),
        _ => stops(say!("{l} stops here: this sign takes whole numbers only", l = lang::name(l))),
    }
}
fn eval(a: &Ast, l: L) -> T<V> {
    Ok(match a {
        Ast::Num(t) => number(t, l)?,
        Ast::Name(n) => match (l, n.as_str()) { (Python, "math.pi") | (JavaScript | Java, "Math.PI") | (Ruby, "Math::PI") => Real(std::f64::consts::PI), (Python, "math.e") | (JavaScript | Java, "Math.E") => Real(std::f64::consts::E), _ => return unknown(say!("{n} has no value here", n = n.clone())) },
        // The smallest whole number is written with a minus in front of one that is too large
        Ast::One(Sub, x) if matches!(l, C | Cpp | Java | Rust) && matches!(&**x, Ast::Num(t) if t == "2147483648") => if matches!(l, Java | Rust) { Whole(Int::from(-2147483648i64)) } else { return unknown("2147483648 is larger than the usual whole numbers there; numbers of the longer kinds are not worked out here") },
        Ast::One(op, x) => {
            let x = eval(x, l)?;
            match (op, x) {
                (Add, x) => x,
                (Sub, Whole(n)) => kept(l, -n)?,
                (Sub, Real(x)) => Real(-x),
                (Sub, Exact(r)) => Exact(-r),
                (Percent, x) => Real(real(&x) / 100.0),
                (Not, x) if l == JavaScript => Real(!(small(&x, l)? as i32) as f64),
                // Without a sign, as all signs that work bit by bit in Perl
                (Not, x) if l == Perl => Whole(Int::from(!(small(&x, l)? as u64))),
                (Not, Whole(_)) if l == Rust => return unknown("This sign is not worked out for this language here"),
                (Not, x) => kept(l, -(Int::from(small(&x, l)?)) - &Int::ONE)?,
                _ => return unknown("This sign is not worked out here"),
            }
        }
        Ast::Two(op, a, b) => two(*op, eval(a, l)?, eval(b, l)?, l)?,
        Ast::Call(f, v) => { let v = v.iter().map(|x| eval(x, l)).collect::<T<Vec<_>>>()?; call(f, v, l)? }
    })
}
/// The few calls with which people try out how a language rounds.
fn call(f: &str, v: Vec<V>, l: L) -> T<V> {
    let x = v.first().map_or(f64::NAN, real);
    let whole = |x: f64| match Rat::from_f64(x) { Some(r) => Ok(Whole(r.num().clone())), None => unknown("The result is no whole number that can be shown here"), };
    let domain = || stops("ValueError: Python stops with this error");
    match (l, f, v.as_slice()) {
        (Python, "round", [Whole(n)]) => Ok(Whole(n.clone())),
        (Python, "round", [_]) => whole(x.round_ties_even()),
        (Python, "int" | "math.trunc", [_]) => whole(x.trunc()),
        (Python, "math.floor", [_]) => whole(x.floor()),
        (Python, "math.ceil", [_]) => whole(x.ceil()),
        (Python, "float", [_]) => Ok(Real(x)),
        (Python, "math.sqrt", [_]) => if x < 0.0 { domain() } else { Ok(Real(x.sqrt())) },
        (Python, "abs", [Whole(n)]) => Ok(Whole(n.abs())),
        (Python, "abs", [_]) => Ok(Real(x.abs())),
        (Python, "pow", [a, b]) => two(Pow, a.clone(), b.clone(), l),
        (JavaScript, "Math.round", [_]) => Ok(Real(if x.fract().abs() == 0.5 { (x + 0.5).floor() } else { x.round() })),
        (JavaScript, "Math.floor", [_]) => Ok(Real(x.floor())),
        (JavaScript, "Math.ceil", [_]) => Ok(Real(x.ceil())),
        (JavaScript, "Math.trunc", [_]) => Ok(Real(x.trunc())),
        (JavaScript, "Math.abs", [_]) => Ok(Real(x.abs())),
        (JavaScript, "Math.sqrt", [_]) => Ok(Real(x.sqrt())),
        (JavaScript, "Math.pow", [a, b]) => two(Pow, a.clone(), b.clone(), l),
        (Excel, "ROUND", [_, d]) if real(d) == 0.0 => Ok(Real(x.round())),
        (Excel, "INT", [_]) => Ok(Real(x.floor())),
        (Excel, "MOD", [_, d]) => if real(d) == 0.0 { no_zero(l) } else { Ok(Real(floor_mod(x, real(d)))) },
        (Excel, "SQRT", [_]) => if x < 0.0 { stops("#NUM! stands in the cell") } else { Ok(Real(x.sqrt())) },
        _ => unknown(say!("The call {f} is not worked out for {l} here", f = f.to_string(), l = lang::name(l))),
    }
}
/// Where a number lies in the middle between two shortest ones, languages take the even digit and Rust the upper one.
fn even(x: f64, t: String, places: impl Fn(usize) -> String) -> String {
    let k = t.split('e').next().and_then(|m| m.split_once('.')).map_or(0, |m| m.1.len());
    let u = if k == 0 { return t } else { places(k) };
    if u.len() == t.len() && u.parse() == Ok(x) { u } else { t }
}
/// The shortest digits from which the same number is read again, with an exponent outside `least..most`.
fn shown(x: f64, least: f64, most: f64, point: bool, e: fn(&str, i32) -> String) -> String {
    let a = x.abs();
    if a == 0.0 || a >= least && a < most { let t = even(x, format!("{x}"), |k| format!("{x:.k$}")); return if point && !t.contains('.') { t + ".0" } else { t } }
    let t = even(x, format!("{x:e}"), |k| format!("{x:.k$e}"));
    let (m, n) = t.split_once('e').unwrap_or((&t, "0"));
    e(m, n.parse().unwrap_or(0))
}
fn sign(n: i32) -> char { if n < 0 { '-' } else { '+' } }
fn dotted(m: &str) -> String { if m.contains('.') { m.into() } else { format!("{m}.0") } }
/// As the language itself prints it.
fn text(v: &V, l: L) -> String {
    let x = match v { Whole(n) => return n.to_string(), Exact(r) if l == Ruby => return format!("({}/{})", r.num(), r.den()), v => real(v) };
    if x.is_nan() { return match l { Python => "nan", Php => "NAN", _ => "NaN" }.into() }
    if x.is_infinite() {
        let t = match l { JavaScript | Java | Ruby => "Infinity", Go => "+Inf", Php => "INF", Perl | R | Julia | Matlab => "Inf", _ => "inf" };
        return if x < 0.0 { format!("-{}", t.trim_start_matches('+')) } else { t.into() };
    }
    match l {
        JavaScript => shown(if x == 0.0 { 0.0 } else { x }, 1e-6, 1e21, false, |m, n| format!("{m}e{}{}", sign(n), n.abs())),
        Java => shown(x, 1e-3, 1e7, true, |m, n| format!("{}E{n}", dotted(m))),
        Go => shown(x, 1e-4, 1e6, false, |m, n| format!("{m}e{}{:02}", sign(n), n.abs())),
        Ruby => shown(x, 1e-4, 1e16, true, |m, n| format!("{}e{}{:02}", dotted(m), sign(n), n.abs())),
        Rust => format!("{x:?}"),
        // Perl prints 15 digits
        Perl if x == 0.0 => "0".into(),
        Perl => { let r: f64 = format!("{x:.14e}").parse().unwrap_or(x); shown(r, 1e-4, 1e15, false, |m, n| format!("{m}e{}{:02}", sign(n), n.abs())) }
        // echo of PHP prints 14 digits
        Php => { let r: f64 = format!("{x:.13e}").parse().unwrap_or(x); shown(r, 1e-4, 1e14, false, |m, n| format!("{}E{}{}", dotted(m), sign(n), n.abs())) }
        Excel | Matlab | R => shown(x, 1e-4, 1e15, false, |m, n| format!("{m}e{}{:02}", sign(n), n.abs())),
        _ => shown(x, 1e-4, 1e16, true, |m, n| format!("{m}e{}{:02}", sign(n), n.abs())),
    }
}
fn has(a: &Ast, op: Op) -> bool {
    match a { Ast::One(o, x) => *o == op || has(x, op), Ast::Two(o, x, y) => *o == op || has(x, op) || has(y, op), Ast::Call(_, v) => v.iter().any(|x| has(x, op)), _ => false }
}
fn below(a: &Ast) -> bool {
    match a { Ast::One(Sub, _) => true, Ast::One(_, x) => below(x), Ast::Two(_, x, y) => below(x) || below(y), _ => false }
}
/// Is there a power of something with a minus in front, as in -2^2 of Excel?
fn turned(a: &Ast) -> bool {
    match a { Ast::Two(Pow, x, y) => matches!(**x, Ast::One(Sub, _)) || turned(x) || turned(y), Ast::Two(_, x, y) => turned(x) || turned(y), Ast::One(_, x) => turned(x), _ => false }
}
pub fn value(cx: &mut Cx, a: &[Expr]) -> Reply {
    let (Some(l), t) = (lang::of(&a[1]), a[0].as_str().unwrap_or("")) else { return cx.refuse(No::Input, "This language is not known here") };
    if matches!(l, Bash | Fortran | NumPy) { return cx.refuse(No::Unsupported, say!("Arithmetic of {l} is not worked out here", l = lang::name(l))) }
    let tree = parse(t, l).or_else(|m| cx.refuse(No::Undefined, m))?;
    cx.spend(1_000_000)?;
    let name = lang::name(l);
    let v = match eval(&tree, l) { Ok(v) => v, Err(End::Stops(m)) => return cx.refuse(No::Undefined, m), Err(End::Unknown(m)) => return cx.refuse(No::Unsupported, m) };
    if l == Go { if let Whole(n) = &v { if !fits(n, 64) { return cx.refuse(No::Undefined, "The compiler of Go refuses this line, as the result does not fit into an int") } } }
    if has(&tree, Xor) { cx.note(say!("In {name} the sign ^ is no power: it compares two whole numbers bit by bit. A power is {p}", name, p = match l { Python | JavaScript | Ruby | Php | Perl => "**", Java => "Math.pow(x, y)", Go => "math.Pow(x, y)", Rust => "x.pow(n)", Julia => "^", _ => "pow(x, y)" })) }
    if has(&tree, Div) && matches!(l, C | Cpp | Java | Go | Rust | Ruby) && matches!(v, Whole(_)) { cx.note(if l == Ruby { say!("Whole numbers give a whole number in {name}, rounded down. Write 1.0/2 for decimals", name) } else { say!("Whole numbers give a whole number in {name}: what is behind the point is cut off. Write {t} for decimals", name, t = if l == Rust { "1.0/2.0" } else { "1.0/2" }) }) }
    // Every engine has its own way to a power: 31**31 ends with 34 in Chrome and Node, and with 37 in a program in C
    if l == JavaScript && has(&tree, Pow) && matches!(&v, Real(x) if x.is_finite() && (x.fract() != 0.0 || x.abs() > 9007199254740992.0)) { cx.note("The last digit of a power can differ from one JavaScript engine to another") }
    if has(&tree, Mod) && below(&tree) { cx.note(if matches!(l, Python | Ruby | Perl | R) { say!("The remainder in {name} has the sign of the second number", name) } else { say!("The remainder in {name} has the sign of the first number", name) }) }
    if l == Excel && turned(&tree) { cx.note("In Excel a minus goes before a power: -2^2 is 4") }
    if has(&tree, Pow) && matches!(l, Excel | Matlab) && matches!(&tree, Ast::Two(Pow, b, _) if matches!(**b, Ast::Two(Pow, ..))) { cx.note(say!("Powers are worked out from the left in {name}: 2^3^2 is 64 and not 512", name)) }
    let real = matches!(v, Real(_));
    if real && matches!(l, C | Cpp | Excel | Matlab | R | Php) { cx.note(match l { Excel => say!("Excel shows 15 digits at most, and fewer in a narrow cell"), Matlab => say!("MATLAB and Octave show 5 digits until you ask for format long"), R => say!("R shows 7 digits until you ask for more, as with print(x, digits = 17)"), Php => say!("echo shows 14 digits, var_dump all of them"), _ => say!("How many digits appear is said by the format: %f shows 6 behind the point, %.17g all of them") }) }
    if matches!(l, Matlab | R | Julia) { cx.note(say!("After the manual of {name}; it was not run, as no {name} was on the machine where Quod is tested", name)) }
    Ok(Out::Done(Expr::str(text(&v, l))))
}
/// The two sides of a comparison and the sign between them, as in 0.1 + 0.2 == 0.3.
fn sides(t: &str) -> Option<(&str, &str, &str)> {
    // Of & | ^ some languages bind tighter than a comparison and some more loosely
    if t.len() > 200 || t.contains(['&', '|', '^']) || t.contains("<<") || t.contains(">>") { return None }
    let at = t.find(['=', '<', '>', '!'])?;
    let sign = ["===", "!==", "==", "!=", "<=", ">=", "<", ">"].into_iter().find(|s| t[at..].starts_with(s))?;
    let (a, b) = (t[..at].trim(), t[at + sign.len()..].trim());
    let plain = |s: &str| s.contains(|c: char| c.is_ascii_digit()) && (is_arithmetic(s) || s.parse::<f64>().is_ok());
    (plain(a) && plain(b) && (is_arithmetic(a) || is_arithmetic(b))).then_some((a, sign, b))
}
pub fn is_comparison(t: &str) -> bool {
    sides(t.trim()).is_some()
}
/// Whether a language finds two results equal, which surprises people most with decimals.
pub fn compare(cx: &mut Cx, a: &[Expr]) -> Reply {
    let (Some(l), Some((x, sign, y))) = (lang::of(&a[1]), sides(a[0].as_str().unwrap_or("").trim())) else { return cx.refuse(No::Input, "This is read here: two calculations with one of the signs == != < <= > >= between them") };
    let name = lang::name(l);
    if !matches!(l, Python | JavaScript | Java | C | Cpp | Go | Rust | Ruby) { return cx.refuse(No::Unsupported, say!("Comparisons are not worked out for {name} here", name)) }
    if sign.len() == 3 && l != JavaScript { return cx.refuse(No::Unsupported, say!("The sign {sign} is one of JavaScript. {name} writes {short}", sign, name, short = sign.trim_end_matches('=').to_string() + "=" + if sign == "===" { "=" } else { "" })) }
    cx.spend(2_000_000)?;
    let mut v = vec![];
    for t in [x, y] {
        let tree = parse(t, l).or_else(|m| cx.refuse(No::Undefined, m))?;
        v.push(match eval(&tree, l) { Ok(v) => v, Err(End::Stops(m)) => return cx.refuse(No::Undefined, m), Err(End::Unknown(m)) => return cx.refuse(No::Unsupported, m) });
    }
    let order = match (&v[0], &v[1]) {
        (Whole(a), Whole(b)) => Some(a.cmp(b)),
        (Whole(_), Real(_)) | (Real(_), Whole(_)) if l == Rust => return cx.refuse(No::Undefined, "The compiler of Rust refuses this: it does not compare a whole number with a decimal. Write 1.0 in place of 1"),
        (Whole(n), Real(x)) if n.bits() <= 53 => n.to_f64().partial_cmp(x),
        (Real(x), Whole(n)) if n.bits() <= 53 => x.partial_cmp(&n.to_f64()),
        (Real(a), Real(b)) => a.partial_cmp(b),
        (Exact(a), Exact(b)) => Some(a.cmp(b)),
        (Exact(a), Whole(b)) => Some(a.cmp(&Rat::from(b.clone()))),
        (Whole(a), Exact(b)) => Some(Rat::from(a.clone()).cmp(b)),
        _ => return cx.refuse(No::Unsupported, "These two are not compared here"),
    };
    use std::cmp::Ordering::*;
    let yes = match sign { "==" | "===" => order == Some(Equal), "!=" | "!==" => order != Some(Equal), "<" => order == Some(Less), ">" => order == Some(Greater), "<=" => matches!(order, Some(Less | Equal)), _ => matches!(order, Some(Greater | Equal)) };
    if v.iter().any(|v| matches!(v, Real(_))) {
        cx.note(say!("To {name} the two sides are {x} and {y}. Decimals are rounded to 53 binary digits, so ask whether two of them lie close together, not whether they are equal", name, x = text(&v[0], l), y = text(&v[1], l)));
    } else if v.iter().any(|v| matches!(v, Exact(_))) && l == Go { cx.note("Go works out numbers that are written down exactly. With variables of the kind float64 it can come out otherwise") }
    if matches!(l, C | Cpp) { cx.note(say!("{name} writes 1 for true and 0 for false", name)) }
    Ok(Out::Done(Expr::str(match (l, yes) { (Python, true) => "True", (Python, false) => "False", (C | Cpp, true) => "1", (C | Cpp, false) => "0", (_, true) => "true", (_, false) => "false" })))
}
/// Numbers and signs that a program can work out, with at least one sign or call.
pub fn is_arithmetic(t: &str) -> bool {
    let t = t.trim();
    let calls = ["round", "int", "float", "abs", "pow", "math.", "Math.", "ROUND", "INT", "MOD", "SQRT"];
    let mut bare = t.to_string();
    for c in ["math.floor", "math.ceil", "math.sqrt", "math.trunc", "math.pi", "math.e", "Math.round", "Math.floor", "Math.ceil", "Math.trunc", "Math.abs", "Math.sqrt", "Math.pow", "Math.PI", "Math.E", "Math::PI"].iter().chain(&calls) { bare = bare.replace(c, " ") }
    let digits = bare.replace(['e', 'E'], "0");
    t.len() < 200 && t.contains(|c: char| c.is_ascii_digit() || c == 'I' || c == 'i') && digits.chars().all(|c| c.is_ascii_digit() || " .+-*/%^&|~<>()_,÷⊻=".contains(c)) && (t.trim_start_matches(['-', '+']).contains(['+', '-', '*', '/', '%', '^', '&', '|', '~', '<', '>', '÷', '⊻']) || t.contains('('))
        && !t.contains("==") && !t.contains("<=") && !t.contains(">=") && [Python, C, Excel, Matlab, R, Julia].iter().any(|l| parse(t, *l).is_ok())
}
