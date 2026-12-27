//! Formulas as lines of a program and back, what a line of arithmetic gives in a language, and small pieces that everybody
//! looks up.
//!
//! Typical questions: (a + b)^2/c as python code | x^2 in c | 7 // 2 in python | 1/2 in c | sum of a list in python | for loop in java
//! Truth: the languages themselves: every kind of formula was compiled or run on 1,000 points in Python, NumPy, JavaScript, Java,
//! C, C++, Go, Rust, Ruby, PHP, Perl and, as Excel, LibreOffice, and compared with mpmath; every piece was run
//! Traps: 1/2 is 0 in C; ^ is no power in Python; -2^2 is 4 in Excel; remainders of numbers below 0; numbers that run over
//! Later: whole programs, controllers and filters, formulas of Maple and Maxima
#![forbid(unsafe_code)]
use quod_area::{layout::{Boxes, Look}, Area, Basis::Sampled, Entry};
use quod_expr::Expr;
mod howto;
mod import;
mod lang;
mod parse;
mod texts;
mod value;
mod write;

const RUN: &str = "compiled or run on 1,000 points in 12 languages and compared with mpmath 1.3.0; not run: MATLAB, Fortran, R, Julia";
const LINES: &str = "the languages themselves, run on the same lines; for MATLAB, R and Julia the manuals of GNU Octave 11.3, R 4.7 and Julia 1";

/// A program as it is typed, with every space in its place.
fn source(e: &Expr) -> Option<Boxes> {
    match e.args() { [t, l] if lang::of(l).is_some() => Some(Boxes::Look(Look { mono: true, ..Look::default() }, Box::new(Boxes::Text(t.as_str()?.into())))), _ => None }
}
/// A formula with a letter in it, or with a function: 2^10 alone is arithmetic, where the language itself has something to say.
fn letter(t: &Expr) -> bool {
    t.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s))
}
fn has_letter(e: &Expr) -> bool {
    is_formula(e) && e.any(&mut |t| t.args().iter().any(letter))
}
fn is_formula(e: &Expr) -> bool {
    // The name of a function is no letter: 0.1 + 0.2 has none
    e.as_str().is_none() && !e.is_list() && (letter(e) || e.any(&mut |t| t.args().iter().any(letter) || matches!(t.head_name(), Some("Sqrt" | "Sin" | "Cos" | "Tan" | "Exp" | "Log")) || t.is_sym("Pi")))
}
/// "350 F to C" asks for a temperature and "100 m to go" for nothing: a number with letters that are units, and no sign that
/// only a formula has.
fn measured(t: &str) -> bool {
    let t = t.trim().trim_start_matches(['-', '−']);
    let strong = t.contains(['*', '(', '+', '-']) || t.contains('^') && !t.starts_with(|c: char| c.is_ascii_digit());
    !strong && t.chars().filter(|c| c.is_alphabetic()).all(|c| "mgshlLdtNJWVACFKRTHSBbcefk".contains(c))
}
fn formula(t: &str) -> Option<Expr> {
    let low = quod_area::fold(t.trim());
    let low = low.strip_prefix("the ").unwrap_or(&low);
    if let Some((f, x)) = [("absolute value of ", "Abs"), ("square root of ", "Sqrt"), ("cube root of ", "CubeRoot"), ("sine of ", "Sin"), ("cosine of ", "Cos"), ("natural logarithm of ", "Log")].iter().find_map(|(w, f)| Some((*f, t.trim().get(t.trim().len() - low.strip_prefix(w)?.len()..)?))) {
        let x = quod_expr::parse_math(x).ok().filter(|e| e.as_sym().is_some_and(|s| s.name().chars().count() == 1) || is_formula(e))?;
        // A cube root as a power is not there for numbers below 0, as the note at the line says
        return Some(if f == "CubeRoot" { Expr::call("Power", vec![x, Expr::rat(quod_num::Rat::frac(1, 3))]) } else { Expr::call(f, vec![x]) });
    }
    if measured(t) { return None }
    let e = quod_expr::parse_math(t).ok()?;
    let odd = |t: &Expr| t.as_sym().is_some_and(|s| s.name().chars().count() > 1 && !s.name().starts_with(char::is_uppercase)) || t.as_str().is_some();
    (is_formula(&e) && e.as_sym().is_none() && !e.any(&mut |t| odd(t))).then_some(e)
}
fn quoted(t: &str) -> &str {
    let t = t.trim();
    t.strip_prefix('"').and_then(|t| t.strip_suffix('"')).or(t.strip_prefix('`').and_then(|t| t.strip_suffix('`'))).unwrap_or(t)
}
/// Arithmetic alone, and not one number or a date.
fn arithmetic(t: &str) -> Option<Expr> {
    let t = quoted(t);
    value::is_arithmetic(t).then(|| Expr::str(t))
}
/// A line that some language would take as a formula.
fn line(t: &str) -> Option<Expr> {
    let q = quoted(t);
    let code = q.len() < t.trim().len() || q.contains(['*', '/', '^', '(', '+']);
    (code && lang::NAMES.iter().any(|l| parse::parse(q, l.0).is_ok())).then(|| Expr::str(q))
}

pub const AREA: Area = Area::new("code", "Program code", &[
    Entry::layout("SourceCode", "lines of a program, with the language in which they are written", source)
        .samples(&[("SourceCode[\"print(1)\", \"Python\"]", "SourceCode[\"print(1)\", \"Python\"]")]),
    Entry::kind("ProgramLanguage", "Python, NumPy, JavaScript, Java, C, C++, Go, Rust, Ruby, PHP, Perl, Bash, Excel, MATLAB, Fortran, R or Julia", |e| lang::of(e).is_some()).read(lang::read).names(lang::names)
        .samples(&[("python", "\"Python\""), ("c++", "\"C++\""), ("js", "\"JavaScript\""), ("c", "\"C\"")]),
    Entry::kind("FormulaLanguage", "a language that has decimals: all but Bash", lang::is_formula_language).read(|t| lang::read(t).filter(lang::is_formula_language)).names(lang::names).samples(&[("python", "\"Python\""), ("matlab", "\"MATLAB\""), ("excel", "\"Excel\"")]),
    Entry::kind("LetterFormula", "a formula with letters or functions", is_formula).read(formula).samples(&[("x^2/3", "x^2/3"), ("sin(x) + 1", "Sin[x] + 1")]),
    Entry::kind("CodeArithmetic", "numbers with signs between them, as they stand in a program", |e| e.as_str().is_some()).read(arithmetic).samples(&[("7 // 2", "\"7 // 2\""), ("-7 % 3", "\"-7 % 3\"")]),
    Entry::kind("CodeFormula", "a formula as it stands in a program", |e| e.as_str().is_some()).read(line).samples(&[("x**2 + math.sin(x)", "\"x**2 + math.sin(x)\""), ("pow(x, 2)/2", "\"pow(x, 2)/2\"")]),
    Entry::kind("CodeTask", "a small thing that programs do often, such as the sum of a list or reading a file", howto::is_task).read(howto::read).names(howto::names).samples(&[("sum of a list", "\"the sum of a list\""), ("read a file", "\"reading a file\""), ("for loop", "\"a loop that counts\"")]),

    Entry::run("CodeLine[f: LetterFormula, language: FormulaLanguage] -> Text", "a formula as one line of a program", Sampled, write::line).cite(RUN)
        .ask(&["{f} (as|in|to|into|for) {language} [(code|syntax|notation|form|formula)]", "(write|convert|show|give|put|turn|translate|print|express) [me] {f} (in|as|to|into) {language} [(code|syntax|notation|formula)]", "{language} (code|formula|expression|syntax) (for|of) {f}", "how (do i|to|do you) write {f} (in|as) {language}", "[the] [excel] formula {f} (in|for|as) {language}"])
        .cards(&[("As a function", "CodeExport[f, language]")])
        .examples(&[("(a + b)^2/c as python code", "\"(a + b)**2/c\""), ("x^2 in c", "\"x*x\""), ("CodeLine[x/3, \"C\"]", "\"x/3.0\""), ("write log10(x) in python", "\"math.log10(x)\""), ("CodeLine[3 Log[10, x + 1]/y, \"C\"]", "\"3.0*log10(x + 1.0)/y\""), ("CodeLine[Log[2, x], \"Java\"]", "\"Math.log(x)/Math.log(2.0)\""), ("how to write absolute value of x in excel", "\"=ABS(A2)\""), ("CodeLine[Sin[x]^2 + 1/2, \"C\"]", "\"pow(sin(x), 2.0) + 1.0/2.0\""), ("CodeLine[Sqrt[x^2 + y^2], \"JavaScript\"]", "\"Math.sqrt(x*x + y*y)\""), ("CodeLine[-x^2, \"Excel\"]", "\"=-(A2^2)\""), ("CodeLine[E^(-x/2), \"Rust\"]", "\"f64::exp(-x/2.0)\""), ("CodeLine[f[x], \"C\"]", "refused cannot be written"), ("CodeLine[x + I, \"C\"]", "refused Complex numbers"), ("CodeLine[x^2, \"Bash\"]", "refused")]),
    Entry::run("CodeExport[f: LetterFormula, language: FormulaLanguage] -> SourceCode", "a formula as a function of a program, ready to be copied", Sampled, write::function_source).cite(RUN)
        .ask(&["{f} as [a] {language} (function|method)", "[a] {language} function (for|of|that computes|that calculates) {f}", "(write|make|give|create) [me] [a] {language} function (for|of|that computes|that calculates) {f}", "(write|convert|turn) {f} (as|to|into) [a] {language} function"])
        .examples(&[("x^2 + 1 as a python function", "SourceCode[\"def f(x):\\n    return x**2 + 1\", \"Python\"]"), ("CodeExport[x/3, \"C\"]", "SourceCode[\"double f(double x) {\\n    return x/3.0;\\n}\", \"C\"]"), ("CodeExport[Sin[x], \"Go\"]", "SourceCode[\"import \\\"math\\\"\\n\\nfunc f(x float64) float64 {\\n\\treturn math.Sin(x)\\n}\", \"Go\"]"), ("CodeExport[x^2, \"Bash\"]", "refused")]),
    Entry::means("CForm[f: LetterFormula] -> Text", "a formula as C writes it", "CodeLine[f, \"C\"]").examples(&[("CForm[x/3]", "\"x/3.0\"")]),
    Entry::means("FortranForm[f: LetterFormula] -> Text", "a formula as Fortran writes it", "CodeLine[f, \"Fortran\"]").examples(&[("FortranForm[x^2/3]", "\"x**2/3.0d0\"")]),
    Entry::run("CodeValue[line: CodeArithmetic, language: ProgramLanguage] -> Text", "what a line of arithmetic gives in a language, as the language prints it", Sampled, value::value).cite(LINES)
        .ask(&["{line} (in|as) {language} [(code|syntax)]", "[(what is|what's)] [the] (result|value|output) of {line} in {language}", "what does {line} (give|return|print|do|mean|equal|evaluate to) in {language}", "what (does|would) {language} (print|give|return|make) (for|of|out of) {line}", "evaluate {line} in {language}", "why is {line} [(0|zero|one|not|wrong)] in {language}"])
        .examples(&[("7 // 2 in python", "\"3\""), ("1/2 in c", "\"0\""), ("2^10 in python", "\"8\""), ("-7 % 3 in python", "\"2\""), ("-7 % 3 in java", "\"-1\""), ("0.1 + 0.2 in javascript", "\"0.30000000000000004\""), ("CodeValue[\"0.1 + 0.2\", \"Go\"]", "\"0.3\""), ("CodeValue[\"-(1.0 << 3)\", \"Go\"]", "\"-8\""), ("CodeValue[\"0.1 + 0.2\", \"PHP\"]", "\"0.3\""), ("CodeValue[\"2**3**2\", \"Python\"]", "\"512\""), ("CodeValue[\"-3 | 1\", \"Perl\"]", "\"18446744073709551613\""), ("CodeValue[\"2147483647 + 1\", \"Java\"]", "\"-2147483648\""), ("CodeValue[\"2147483647 + 1\", \"C\"]", "refused not defined"), ("CodeValue[\"-2^2\", \"Excel\"]", "\"4\""), ("CodeValue[\"-(3^2) - 1\", \"Excel\"]", "\"-10\""), ("CodeValue[\"-2**(2)\", \"JavaScript\"]", "refused brackets"), ("CodeValue[\"2^3^2\", \"MATLAB\"]", "\"64\""), ("CodeValue[\"1/0\", \"Python\"]", "refused ZeroDivisionError"), ("CodeValue[\"1/0\", \"JavaScript\"]", "\"Infinity\""), ("CodeValue[\"round(2.5)\", \"Python\"]", "\"2\""), ("7 // 2 in c", "refused begin a comment"),
            // Found by running random lines in the languages themselves
            ("CodeValue[\"0 // -3.0\", \"Python\"]", "\"-0.0\""), ("CodeValue[\"0 % -3.0\", \"Python\"]", "\"-0.0\""), ("CodeValue[\"17/65536 + 31\", \"Python\"]", "\"31.000259399414062\""), ("CodeValue[\"2**~1\", \"Python\"]", "\"0.25\""), ("CodeValue[\"1 ** -1 ** 2\", \"JavaScript\"]", "refused brackets"), ("CodeValue[\"~2 ** 2\", \"Ruby\"]", "\"9\""), ("CodeValue[\"5 % 0.0\", \"Ruby\"]", "refused ZeroDivisionError"), ("CodeValue[\"~5\", \"Perl\"]", "\"18446744073709551610\"")]),
    Entry::kind("CodeComparison", "two calculations with a sign such as == or < between them: 0.1 + 0.2 == 0.3", |e| e.as_str().is_some()).read(|t| value::is_comparison(quoted(t)).then(|| Expr::str(quoted(t)))).only("=|<|>").samples(&[("0.1 + 0.2 == 0.3", "\"0.1 + 0.2 == 0.3\"")]),
    Entry::run("CodeCompare[line: CodeComparison, language: ProgramLanguage] -> Text", "whether a comparison of numbers is true in a language", Sampled, value::compare).cite(LINES)
        .ask(&["{line} (in|as) {language} [(code|syntax)]", "(is|why is|what is) {line} [(true|false|not true|wrong)] in {language}", "what does {line} (give|return|print|do|mean) in {language}"])
        .examples(&[("0.1 + 0.2 == 0.3 in python", "\"False\""), ("CodeCompare[\"0.1 + 0.2 == 0.3\", \"Go\"]", "\"true\""), ("CodeCompare[\"0.5 + 0.25 == 0.75\", \"C\"]", "\"1\""), ("CodeCompare[\"0.1*3 > 0.3\", \"JavaScript\"]", "\"true\""), ("CodeCompare[\"7/2 == 3\", \"Java\"]", "\"true\""), ("CodeCompare[\"7/2 == 3\", \"Python\"]", "\"False\""), ("CodeCompare[\"1 + 1 == 2.0\", \"Rust\"]", "refused refuses this")]),
    Entry::means("PythonValue[line: CodeArithmetic] -> Text", "what a line of arithmetic gives in Python", "CodeValue[line, \"Python\"]").ask(&["(python|python3) {line}", "{line} (python|python3)"]).examples(&[("python 7/2", "CodeValue[\"7/2\", \"Python\"]"), ("PythonValue[\"7 // -2\"]", "\"-4\"")]),
    Entry::means("JavaScriptValue[line: CodeArithmetic] -> Text", "what a line of arithmetic gives in JavaScript", "CodeValue[line, \"JavaScript\"]").ask(&["(javascript|js) {line}", "{line} (javascript|js)"]).examples(&[("javascript 7 % -3", "CodeValue[\"7 % -3\", \"JavaScript\"]")]),
    Entry::means("JavaValue[line: CodeArithmetic] -> Text", "what a line of arithmetic gives in Java", "CodeValue[line, \"Java\"]").ask(&["(java) {line}", "{line} (java)"]).examples(&[("10%3 java", "CodeValue[\"10%3\", \"Java\"]")]),
    Entry::means("PythonLine[f: LetterFormula] -> Text", "a formula as one line of Python", "CodeLine[f, \"Python\"]").ask(&["(python) {f}", "{f} (python)"]).examples(&[("python x^2/3", "CodeLine[x^2/3, \"Python\"]")]),
    Entry::means("JavaScriptLine[f: LetterFormula] -> Text", "a formula as one line of JavaScript", "CodeLine[f, \"JavaScript\"]").ask(&["(javascript|js) {f}", "{f} (javascript|js)"]).examples(&[("javascript sqrt(x)", "CodeLine[Sqrt[x], \"JavaScript\"]")]),
    Entry::means("JavaLine[f: LetterFormula] -> Text", "a formula as one line of Java", "CodeLine[f, \"Java\"]").ask(&["(java) {f}", "{f} (java)"]).examples(&[("java x^2", "CodeLine[x^2, \"Java\"]")]),
    Entry::means("ExcelLine[f: LetterFormula] -> Text", "a formula as one line of Excel", "CodeLine[f, \"Excel\"]").ask(&["(excel) {f}", "{f} (excel)"]).examples(&[("excel x^3", "CodeLine[x^3, \"Excel\"]")]),
    Entry::kind("OpenFormula", "a formula with a letter in it, so that no program could work it out", has_letter).read(|t| formula(t).filter(has_letter)).samples(&[("e^x", "E^x")]),
    Entry::means("MatlabLine[f: OpenFormula] -> Text", "a formula as one line of MATLAB", "CodeLine[f, \"MATLAB\"]").ask(&["(matlab) {f}", "{f} (matlab)"]).examples(&[("matlab e^x", "CodeLine[E^x, \"MATLAB\"]")]),
    Entry::kind("CodeTexts", "a text in quotes and a text or a number with a sign between them: \"a\" + 1", |e| e.as_str().is_some()).read(|t| texts::is_line(t).then(|| Expr::str(t.trim()))).only("\"|'").samples(&[("\"a\" + 1", "\"\\\"a\\\" + 1\"")]),
    Entry::run("CodeTextValue[line: CodeTexts, language: ProgramLanguage] -> Text", "what a line with texts in quotes gives in Python, JavaScript or Java", Sampled, texts::value).cite("the languages themselves, run on the same lines")
        .ask(&["{line} (in|as) {language}", "[(what is|what's)] [the] (result|value|output) of {line} in {language}", "what does {line} (give|return|print|do|equal) in {language}", "why is {line} [not] [(an error|wrong)] in {language}"])
        .examples(&[("\"a\"+1 in JavaScript", "\"a1\""), ("\"3\"*3 in python", "\"333\""), ("CodeTextValue[\"\\\"3\\\"*3\", \"JavaScript\"]", "\"9\""), ("CodeTextValue[\"'5' - 7\", \"JavaScript\"]", "\"-2\""), ("CodeTextValue[\"'x' * 2\", \"JavaScript\"]", "\"NaN\""), ("CodeTextValue[\"\\\"a\\\" + 1\", \"Python\"]", "refused TypeError"), ("CodeTextValue[\"'a' + 1\", \"Java\"]", "refused 98"), ("CodeTextValue[\"\\\"a\\\" * 2\", \"Java\"]", "refused refuses this"), ("CodeTextValue[\"\\\"a\\\" + 12345678.5\", \"Java\"]", "refused another way")]),
    Entry::means("PythonTextValue[line: CodeTexts] -> Text", "what a line with texts in quotes gives in Python", "CodeTextValue[line, \"Python\"]").ask(&["(python|python3) {line}", "{line} (python|python3)"]).examples(&[("python \"3\"*3", "CodeTextValue[\"\\\"3\\\"*3\", \"Python\"]")]),
    Entry::means("JavaScriptTextValue[line: CodeTexts] -> Text", "what a line with texts in quotes gives in JavaScript", "CodeTextValue[line, \"JavaScript\"]").ask(&["(javascript|js) {line}", "{line} (javascript|js)"]).examples(&[("js \"3\"+3", "CodeTextValue[\"\\\"3\\\"+3\", \"JavaScript\"]")]),
    Entry::run("CodeImport[line: CodeFormula, language: FormulaLanguage] -> Formula", "a formula of a program as mathematics, with the meaning that it has there", Sampled, import::formula).cite(LINES)
        .ask(&["(read|convert|translate|import|turn|write) [the] [(formula|line|expression|code)] {line} from {language} [(to|into|as) (math|maths|mathematics|a formula|quod)]", "[the] {language} (formula|line|expression|code) {line} (as|to|into|in) (math|maths|mathematics|a formula|quod)", "what does [the] {language} (formula|line|expression|code) {line} mean"])
        .examples(&[("convert x**2 + math.sin(x) from python", "x^2 + Sin[x]"), ("CodeImport[\"1/2*x\", \"C\"]", "0"), ("CodeImport[\"1/2*x\", \"Python\"]", "x/2"), ("CodeImport[\"-x^2\", \"Excel\"]", "x^2"), ("CodeImport[\"x^2\", \"Python\"]", "refused is no power"), ("CodeImport[\"LOG(x)\", \"Excel\"]", "Log[x]/Log[10]"), ("CodeImport[\"atan2(y, x)\", \"C\"]", "ArcTan[x, y]"), ("CodeImport[\"foo(x)\", \"C\"]", "refused foo")]),
    Entry::run("CodeTranslate[line: CodeFormula, from: FormulaLanguage, to: FormulaLanguage] -> Text", "a formula of one language in another", Sampled, import::translate).cite(RUN)
        .ask(&["(translate|convert|turn|rewrite) {line} from {from} (to|into) {to}"])
        .examples(&[("translate x**2/3 from python to c", "CodeLine[x^2/3, \"C\"]"), ("CodeTranslate[\"x^2\", \"C\", \"Python\"]", "refused is no power")]),
    Entry::run("CodeHowTo[task: CodeTask, language: ProgramLanguage] -> SourceCode", "a short tested piece of a program for something that everybody looks up", Sampled, howto::piece_of).cite("run with Python 3.13, Node 22, Java, GCC and G++, Go 1.27, Rust 1.97, Ruby 3.3, PHP 8.3 and Bash; those of Excel with LibreOffice")
        .ask(&["{task} (in|with|using) {language}", "how (do i|to|do you|can i|would i|does one) [(write|make|do|code|get|calculate|find)] {task} (in|with|using) {language}", "{language} (code|program|example|snippet|script|function|syntax) (for|to|of|that does) {task}", "(show|give|write) [me] {task} (in|with|using) {language}", "in {language} how (do i|to|do you|can i) {task}", "{task} (code|example|syntax|program) (in|for|with|using) {language}"])
        .examples(&[("sum of a list in python", "CodeHowTo[\"the sum of a list\", \"Python\"]"), ("CodeHowTo[\"capital letters\", \"Python\"]", "SourceCode[\"print(\\\"hello\\\".upper())\", \"Python\"]"), ("how do i read a file in java", "CodeHowTo[\"reading a file\", \"Java\"]"), ("CodeHowTo[\"a random whole number\", \"Rust\"]", "refused no tested piece")]),
    // "python for loop": a phrase needs a word of its own, and here that is the language
    Entry::means("PythonHowTo[task: CodeTask] -> SourceCode", "a short tested piece of Python for something that everybody looks up", "CodeHowTo[task, \"Python\"]").ask(&["python {task}", "{task} python"]).examples(&[("python for loop", "CodeHowTo[\"a loop that counts\", \"Python\"]")]),
    Entry::means("JavaScriptHowTo[task: CodeTask] -> SourceCode", "a short tested piece of JavaScript for something that everybody looks up", "CodeHowTo[task, \"JavaScript\"]").ask(&["javascript {task}", "{task} javascript"]).examples(&[("javascript random number", "CodeHowTo[\"a random whole number\", \"JavaScript\"]")]),
    Entry::means("JavaHowTo[task: CodeTask] -> SourceCode", "a short tested piece of Java for something that everybody looks up", "CodeHowTo[task, \"Java\"]").ask(&["java {task}", "{task} java"]).examples(&[("java random number", "CodeHowTo[\"a random whole number\", \"Java\"]")]),
    Entry::means("CppHowTo[task: CodeTask] -> SourceCode", "a short tested piece of C++ for something that everybody looks up", "CodeHowTo[task, \"C++\"]").ask(&["(c++|cpp) {task}", "{task} (c++|cpp)"]).examples(&[("cpp random number", "CodeHowTo[\"a random whole number\", \"C++\"]")]),
    Entry::means("PhpHowTo[task: CodeTask] -> SourceCode", "a short tested piece of PHP for something that everybody looks up", "CodeHowTo[task, \"PHP\"]").ask(&["php {task}", "{task} php"]).examples(&[("php reverse string", "CodeHowTo[\"reversing a text\", \"PHP\"]")]),
    Entry::means("BashHowTo[task: CodeTask] -> SourceCode", "a short tested piece of Bash for something that everybody looks up", "CodeHowTo[task, \"Bash\"]").ask(&["bash {task}", "{task} bash"]).examples(&[("bash for loop", "CodeHowTo[\"a loop that counts\", \"Bash\"]")]),
    Entry::means("ExcelHowTo[task: CodeTask] -> SourceCode", "a short tested piece of Excel for something that everybody looks up", "CodeHowTo[task, \"Excel\"]").ask(&["excel {task}", "{task} excel"]).examples(&[("excel random number", "CodeHowTo[\"a random whole number\", \"Excel\"]")]),
    // ---------- not there yet ----------
    Entry::planned("CodeRun[program: Text, language: ProgramLanguage] -> Text", "what a whole program prints").ask(&["(run|execute) [this] [the] {language} (code|program|script) {program}"]),
    Entry::planned("CodeProgram[wish: Words, language: ProgramLanguage] -> SourceCode", "a program for a wish of your own").ask(&["write [me] [a] {language} (program|script|game|app) (that|for|to|which) {wish}"]),
    Entry::planned("FilterCode[system: Any, language: FormulaLanguage] -> SourceCode", "a filter or a controller as a function of a program"),
]);
