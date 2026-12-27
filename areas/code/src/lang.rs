//! The languages: how they are called and how they spell numbers, powers and functions.
use quod_area::fold;
use quod_expr::Expr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum L { Python, NumPy, JavaScript, Java, C, Cpp, Go, Rust, Ruby, Php, Perl, Bash, Excel, Matlab, Fortran, R, Julia }
use L::*;
/// The names that people use, the first of them for sentences.
pub const NAMES: &[(L, &[&str])] = &[
    (Python, &["Python", "python3", "py", "sympy"]),
    (NumPy, &["NumPy", "np"]),
    (JavaScript, &["JavaScript", "js", "java script", "node", "nodejs", "node.js", "typescript", "ts"]),
    (Java, &["Java"]),
    (C, &["C", "ansi c", "c99"]),
    (Cpp, &["C++", "cpp", "c plus plus"]),
    (Go, &["Go", "golang"]),
    (Rust, &["Rust"]),
    (Ruby, &["Ruby"]),
    (Php, &["PHP"]),
    (Perl, &["Perl"]),
    (Bash, &["Bash", "shell", "sh", "linux shell", "the shell", "terminal"]),
    (Excel, &["Excel", "google sheets", "sheets", "libreoffice calc", "a spreadsheet", "spreadsheet"]),
    (Matlab, &["MATLAB", "octave"]),
    (Fortran, &["Fortran"]),
    (R, &["R", "r language"]),
    (Julia, &["Julia"]),
];
pub fn name(l: L) -> &'static str {
    NAMES.iter().find(|n| n.0 == l).map_or("", |n| n.1[0])
}
pub fn of(e: &Expr) -> Option<L> {
    let t = e.as_str()?;
    NAMES.iter().find(|n| n.1[0] == t).map(|n| n.0)
}
pub fn read(t: &str) -> Option<Expr> {
    let t = fold(t);
    let t = t.trim();
    NAMES.iter().find(|n| n.1.iter().any(|x| fold(x) == t)).map(|n| Expr::str(n.1[0]))
}
/// Every name of a language, for the index.
pub fn names(f: &mut dyn FnMut(&str)) {
    NAMES.iter().flat_map(|n| n.1).for_each(|n| f(n));
}
/// A formula cannot be written in the shell, which has no decimals.
pub fn is_formula_language(e: &Expr) -> bool {
    of(e).is_some_and(|l| l != Bash)
}

/// The functions of one number that every language has under some name; `-` where it has none. The order of the columns is
/// that of [`column`]; a name with `#` is a pattern.
pub const FUNCTIONS: &str = "
Sqrt    sqrt   sqrt   sqrt  Sqrt  sqrt    sqrt  sqrt  SQRT   sqrt
Exp     exp    exp    exp   Exp   exp     exp   exp   EXP    exp
Log     log    log    log   Log   ln      log   log   LN     log
Log10   log10  log10  log10 Log10 log10   log10 log10 LOG10  log10
Log2    log2   log2   log2  Log2  log2    log2  -     -      log2
Abs     abs    abs    fabs  Abs   abs     abs   abs   ABS    abs
Sin     sin    sin    sin   Sin   sin     sin   sin   SIN    sin
Cos     cos    cos    cos   Cos   cos     cos   cos   COS    cos
Tan     tan    tan    tan   Tan   tan     tan   tan   TAN    tan
ArcSin  asin   arcsin asin  Asin  asin    asin  asin  ASIN   asin
ArcCos  acos   arccos acos  Acos  acos    acos  acos  ACOS   acos
ArcTan  atan   arctan atan  Atan  atan    atan  atan  ATAN   atan
Sinh    sinh   sinh   sinh  Sinh  sinh    sinh  sinh  SINH   sinh
Cosh    cosh   cosh   cosh  Cosh  cosh    cosh  cosh  COSH   cosh
Tanh    tanh   tanh   tanh  Tanh  tanh    tanh  tanh  TANH   tanh
ArcSinh asinh  arcsinh asinh Asinh asinh  asinh asinh ASINH  asinh
ArcCosh acosh  arccosh acosh Acosh acosh  acosh acosh ACOSH  acosh
ArcTanh atanh  arctanh atanh Atanh atanh  atanh atanh ATANH  atanh
Floor   floor  floor  floor Floor floor   floor floor INT    floor
Ceiling ceil   ceil   ceil  Ceil  ceil    ceil  ceil  CEILING ceil
Gamma   gamma  -      tgamma Gamma -      gamma tgamma GAMMA gamma
Erf     erf    -      erf   Erf   -       erf   erf   ERF    -
";
/// Which column of [`FUNCTIONS`]: Python and JavaScript, NumPy, C, Go, Rust, Ruby, PHP and Perl, Excel, and those for numbers.
fn column(l: L) -> usize {
    match l { Python | JavaScript | Java => 1, NumPy => 2, C | Cpp => 3, Go => 4, Rust => 5, Ruby => 6, Php | Perl => 7, Excel => 8, _ => 9 }
}
/// The call of a function of one number, `#` where the number goes.
pub fn function(l: L, f: &str) -> Option<String> {
    let line = FUNCTIONS.lines().map(|t| t.split_whitespace().collect::<Vec<_>>()).find(|t| t.first() == Some(&f))?;
    let n = line[column(l)];
    match (l, f) {
        (_, _) if n == "-" => None,
        (JavaScript | Java, "Gamma" | "Erf") | (Java, "ArcSinh" | "ArcCosh" | "ArcTanh" | "Log2") | (Fortran, "Log2") | (Php, "Gamma" | "Erf") => None,
        // CEILING of Excel wants a second number and treats those below 0 in its own way
        (Excel, "Ceiling") => Some("(-INT(-(#)))".into()),
        (Python, "Abs") => Some("abs(#)".into()),
        (Python, _) => Some(format!("math.{n}(#)")),
        (NumPy, _) => Some(format!("np.{n}(#)")),
        (JavaScript | Java | Go, _) => Some(format!("{}.{n}(#)", if l == Go { "math" } else { "Math" })),
        (Cpp, _) => Some(format!("std::{n}(#)")),
        (Rust, _) => Some(format!("f64::{n}(#)")),
        (Ruby, "Abs" | "Floor" | "Ceiling") => Some(format!("(#).{n}")),
        (Ruby, _) => Some(format!("Math.{n}(#)")),
        (Perl, "Sqrt" | "Exp" | "Log" | "Abs" | "Sin" | "Cos") => Some(format!("{n}(#)")),
        (Perl, "Floor" | "Ceiling" | "Log10" | "Tan" | "ArcSin" | "ArcCos" | "ArcTan" | "Sinh" | "Cosh" | "Tanh" | "ArcSinh" | "ArcCosh" | "ArcTanh" | "Gamma" | "Erf") => Some(format!("POSIX::{n}(#)")),
        // In Fortran and MATLAB these give whole numbers of a kind of their own, or are missing
        (Fortran, "Floor" | "Ceiling") => Some(format!("dble({}(#))", if n == "ceil" { "ceiling" } else { n })),
        (R, "Ceiling") => Some("ceiling(#)".into()),
        (Matlab, "Erf") | (Fortran, "Erf") => Some("erf(#)".into()),
        _ => Some(format!("{n}(#)")),
    }
}
/// A name may not be one of these. The words of all languages together: what is awkward in one is awkward to move to it.
const TAKEN: &str = " abstract and and_eq as asm assert async auto await begin bool boolean break byte case cast catch chan char class clone cmp const constexpr continue crate data declare def default defer defined del delete die do double dyn echo elif else elseif elsif end endif enum ensure enum eq eval except exec exit export extends extern fallthrough false final finally float fn for foreach friend from func function ge global go goto gt if impl implements import in include inline instanceof int interface is isset lambda le let lib list local long loop lt map match maybe mod module move mut my namespace native ne new next nil no nonlocal not null operator or our override package pass print private proc program protected protocol pub public qw raise range readonly redo register require rescue result retry return self short signed sizeof static strictfp struct sub subroutine super switch synchronized template then this throw throws transient trait true try type typedef typeof union unless unsafe unset unsigned until use using value var virtual void volatile when where while with xor xnor y_eq yield math np posix std main integer real complex logical dimension parameter intent implicit none call contains double precision None True False NaN Inf inf nan pi ";
const EXCEL_LETTERS: usize = 26;
/// The letters of a formula as names of a language, and what had to be changed.
pub fn letters(l: L, vars: &[String], used: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for (k, v) in vars.iter().enumerate() {
        if l == Excel { out.push(format!("{}2", (b'A' + (k % EXCEL_LETTERS) as u8) as char)); continue }
        let greek = |c: char| match c { 'α' => "alpha", 'β' => "beta", 'γ' => "gamma", 'δ' => "delta", 'ε' => "epsilon", 'θ' => "theta", 'λ' => "lambda", 'μ' => "mu", 'ν' => "nu", 'ρ' => "rho", 'σ' => "sigma", 'τ' => "tau", 'φ' => "phi", 'ω' => "omega", 'Δ' => "Delta", 'Ω' => "Omega", _ => "v" };
        let mut n: String = v.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c.to_string() } else { greek(c).into() }).collect();
        let bad = |n: &str, out: &[String]| {
            let call = used.match_indices(n).any(|(k, _)| used[k + n.len()..].starts_with('(') && !used[..k].ends_with(|c: char| c.is_alphanumeric() || c == '.' || c == ':'));
            TAKEN.contains(&format!(" {n} ")) || call || out.iter().any(|o| o == n || l == Fortran && o.eq_ignore_ascii_case(n)) || l == Fortran && n.eq_ignore_ascii_case("f") || n == "f" || matches!(l, R | Julia | Matlab) && matches!(n, "T" | "F" | "e" | "i" | "j" | "ans")
        };
        while bad(&n, &out) { n += "1" }
        if n.starts_with(|c: char| c.is_ascii_digit() || c == '_') { n.insert(0, 'v') }
        out.push(n);
    }
    if matches!(l, Php | Perl) { out.iter_mut().for_each(|n| n.insert(0, '$')) }
    out
}
