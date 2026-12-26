//! A formula of a program read back, with the meaning that it has there.
use crate::{lang::{self, L::{self, *}}, parse::{parse, Ast, Op::*}};
use quod_area::{say, Cx, No, Out, Say, R as Reply};
use quod_expr::Expr;

struct Reader { l: L, notes: Vec<Say> }
/// A formula, and whether it is a whole number there.
type T = Result<(Expr, bool), Say>;
fn call(f: &str, a: Vec<Expr>) -> Expr { Expr::call(f, a) }
impl Reader {
    fn say(&mut self, s: Say) {
        if !self.notes.contains(&s) { self.notes.push(s) }
    }
    fn read(&mut self, a: &Ast) -> T {
        let l = self.l;
        let cut = matches!(l, C | Cpp | Java | Go | Rust | Ruby | Fortran);
        Ok(match a {
            Ast::Num(t) => {
                let whole = !t.contains(['.', 'e']);
                // 2.0 is written only so that the program computes with decimals
                let t = t.strip_suffix(".0").or(t.strip_suffix('.')).unwrap_or(t);
                let e = quod_expr::parse(&match t.split_once('e') { Some((m, n)) => format!("{m}*10^({n})"), None => t.into() }).map_err(|_| Say::from("This number cannot be read"))?;
                (e, whole && !matches!(l, JavaScript | Excel | Matlab | R))
            }
            Ast::Name(n) => {
                let last = n.rsplit(['.', ':']).next().unwrap_or(n);
                let own = n.contains(['.', ':']) || matches!(l, Matlab | R | Julia | Python);
                match last {
                    "pi" | "PI" | "Pi" | "M_PI" if own || n == "M_PI" => (Expr::sym("Pi"), false),
                    "e" | "E" | "M_E" if n.contains(['.', ':']) || n == "M_E" => (Expr::sym("E"), false),
                    _ if n.contains(['.', ':']) => return Err(say!("{n} is not known here", n = n.clone())),
                    _ => (letter(n), false),
                }
            }
            Ast::One(op, x) => {
                let (x, whole) = self.read(x)?;
                match op { Add => (x, whole), Sub => (call("Times", vec![Expr::from(-1), x]), whole), Percent => (call("Times", vec![x, Expr::frac(1, 100)]), false), _ => return Err("Single bits have no formula of mathematics here".into()) }
            }
            Ast::Two(op, x, y) => {
                let ((a, i), (b, j)) = (self.read(x)?, self.read(y)?);
                let both = i && j;
                let over = |a: Expr, b: Expr| call("Times", vec![a, call("Power", vec![b, Expr::from(-1)])]);
                match op {
                    Add => (call("Plus", vec![a, b]), both),
                    Sub => (call("Plus", vec![a, call("Times", vec![Expr::from(-1), b])]), both),
                    Mul => (call("Times", vec![a, b]), both),
                    Pow => (call("Power", vec![a, b]), both),
                    Div if both && cut => {
                        self.say(say!("Between two whole numbers / cuts off what is behind the point in {l}. Was that meant? With decimals it would be 1.0/2.0", l = lang::name(l)));
                        (call(if l == Ruby { "Floor" } else { "IntegerPart" }, vec![over(a, b)]), true)
                    }
                    Div => (over(a, b), false),
                    Floor if l == Julia => (call("IntegerPart", vec![over(a, b)]), both),
                    Floor => (call("Floor", vec![over(a, b)]), both),
                    Mod if matches!(l, Python | NumPy | Ruby | R) => (call("Mod", vec![a, b]), both),
                    Mod => { self.say(say!("The remainder in {l} has the sign of the first number", l = lang::name(l))); (call("Plus", vec![a.clone(), call("Times", vec![Expr::from(-1), b.clone(), call("IntegerPart", vec![over(a, b)])])]), both) }
                    Xor => return Err(say!("In {l} the sign ^ is no power but compares single bits. A power is written {p}", l = lang::name(l), p = match l { Python | JavaScript | Ruby | Php | Perl => "x**2", Rust => "x.powi(2)", Java => "Math.pow(x, 2)", Go => "math.Pow(x, 2)", _ => "pow(x, 2)" })),
                    _ => return Err("Single bits have no formula of mathematics here".into()),
                }
            }
            Ast::Call(f, v) => {
                let last = f.rsplit(['.', ':']).next().unwrap_or(f).to_string();
                let owner = f[..f.len() - last.len()].trim_end_matches(['.', ':']).to_string();
                let mut a = v.iter().map(|x| Ok(self.read(x)?.0)).collect::<Result<Vec<_>, Say>>()?;
                // x.sin() and x.powi(2)
                if !owner.is_empty() && !["math", "Math", "np", "numpy", "sp", "sympy", "std", "cmath", "f64", "POSIX", "scipy.special"].contains(&owner.as_str()) { a.insert(0, letter(&owner)) }
                (self.function(&last, a)?, false)
            }
        })
    }
    fn function(&mut self, f: &str, a: Vec<Expr>) -> Result<Expr, Say> {
        let l = self.l;
        let low = f.to_ascii_lowercase();
        let ratio = |a: Expr, b: Expr| call("Times", vec![call("Log", vec![a]), call("Power", vec![call("Log", vec![b]), Expr::from(-1)])]);
        let one = match low.as_str() {
            "sqrt" => "Sqrt", "exp" => "Exp", "abs" | "fabs" => "Abs", "sin" => "Sin", "cos" => "Cos", "tan" => "Tan",
            "asin" | "arcsin" => "ArcSin", "acos" | "arccos" => "ArcCos", "atan" | "arctan" => "ArcTan", "sinh" => "Sinh", "cosh" => "Cosh", "tanh" => "Tanh",
            "asinh" | "arcsinh" => "ArcSinh", "acosh" | "arccosh" => "ArcCosh", "atanh" | "arctanh" => "ArcTanh", "floor" => "Floor", "ceil" | "ceiling" => "Ceiling",
            "gamma" | "tgamma" => "Gamma", "erf" => "Erf", "sign" | "signum" => "Sign", "cot" => "Cot", "sec" => "Sec", "csc" => "Csc", "ln" => "Log",
            "int" if l == Excel => "Floor", "log" if l != Excel => "Log", _ => "",
        };
        Ok(match (low.as_str(), a.as_slice()) {
            (_, [x]) if !one.is_empty() => { if low == "log" { self.say(say!("log is the natural logarithm in {l}", l = lang::name(l))) } call(one, vec![x.clone()]) }
            ("log", [x]) => { self.say("LOG of one number has the base 10 in Excel".into()); ratio(x.clone(), Expr::from(10)) }
            ("log", [x, b]) if matches!(l, Python | R | Excel | Php) => ratio(x.clone(), b.clone()),
            ("log", [b, x]) if l == Julia => ratio(x.clone(), b.clone()),
            ("log10", [x]) => ratio(x.clone(), Expr::from(10)),
            ("log2", [x]) => ratio(x.clone(), Expr::from(2)),
            ("log1p", [x]) => call("Log", vec![call("Plus", vec![Expr::from(1), x.clone()])]),
            ("expm1", [x]) => call("Plus", vec![Expr::from(-1), call("Exp", vec![x.clone()])]),
            ("cbrt", [x]) => { self.say("The cube root is written as a power, which is another number where the letter is below 0".into()); call("Power", vec![x.clone(), Expr::frac(1, 3)]) }
            ("pow" | "power" | "powi" | "powf", [x, n]) => call("Power", vec![x.clone(), n.clone()]),
            ("hypot", [x, y]) => call("Sqrt", vec![call("Plus", [x, y].map(|v| call("Power", vec![v.clone(), Expr::from(2)])).to_vec())]),
            ("atan2" | "arctan2", [y, x]) => if l == Excel { call("ArcTan", vec![y.clone(), x.clone()]) } else { call("ArcTan", vec![x.clone(), y.clone()]) },
            ("atan", [y, x]) if l == Julia => call("ArcTan", vec![x.clone(), y.clone()]),
            ("max" | "fmax" | "maximum", [_, _, ..]) => call("Max", a),
            ("min" | "fmin" | "minimum", [_, _, ..]) => call("Min", a),
            ("pi", []) if l == Excel => Expr::sym("Pi"),
            ("rational", [p, q]) if l == Python => call("Times", vec![p.clone(), call("Power", vec![q.clone(), Expr::from(-1)])]),
            ("mod", [x, y]) if matches!(l, Excel | Matlab | Julia) => call("Mod", vec![x.clone(), y.clone()]),
            _ => return Err(say!("The function {f} of {l} is not read here yet", f = f.to_string(), l = lang::name(l))),
        })
    }
}
/// A letter of the program; names of our own functions cannot stand for one.
fn letter(n: &str) -> Expr {
    if n.starts_with(|c: char| c.is_uppercase()) || n.contains('_') { Expr::sym(&n.to_lowercase().replace('_', "")) } else { Expr::sym(n) }
}
pub fn formula(cx: &mut Cx, a: &[Expr]) -> Reply {
    let (Some(l), t) = (lang::of(&a[1]), a[0].as_str().unwrap_or("")) else { return cx.refuse(No::Input, "This language is not known here") };
    let tree = parse(t, l).or_else(|m| cx.refuse(No::Input, m))?;
    let mut r = Reader { l, notes: vec![] };
    let (e, _) = r.read(&tree).or_else(|m| cx.refuse(No::Unsupported, m))?;
    r.notes.into_iter().for_each(|n| cx.note(n));
    Ok(Out::Eval(e))
}
pub fn translate(cx: &mut Cx, a: &[Expr]) -> Reply {
    let f = cx.value(&call("CodeImport", vec![a[0].clone(), a[1].clone()]))?;
    if f.head_name() == Some("CodeImport") { return Ok(Out::Same) }
    Ok(Out::Eval(call("CodeLine", vec![f, a[2].clone()])))
}
