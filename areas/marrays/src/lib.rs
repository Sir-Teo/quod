//! Programs in the array notation that engineers know from MATLAB and GNU Octave: matrices in square brackets, columns first,
//! places counted from 1, `end`, masks, loops, functions, plots.
//!
//! Typical questions: x = [1 2; 3 4]; x' * x (as a text of several lines, or behind the words matlab code) | what does repmat do
//! in matlab | matlab zeros
//! Truth: NumPy for every function that means the same there (tests/cases.tsv); the behaviour that the public descriptions name
//! Traps: `sum` of one row goes along the row; `length` is the longest side; a 1 x 0 array is empty and still has a size;
//! `a(3) = 5` makes an array; whole-number classes round and stop at their limits; `mod` and `rem` differ in the sign;
//! a function that is missing stops the program at a line that is named; no result is better than a machine number
//! Later: complex numbers, lists of structures, tables, regular expressions, files, classes, 3D plots, differential equations
#![forbid(unsafe_code)]
use quod_area::layout::{Boxes, Look, Side};
use quod_area::tables::{Column, Table};
use quod_area::{say, Area, Basis::Exact, Basis::Machine, Cx, Entry, No, Out, R};
use quod_expr::Expr;
mod algebra;
mod draw;
mod library;
mod run;
mod syntax;
mod text;
mod value;
use run::{Run, Shown};
use value::{Class, V};

/// The most numbers that one array may have.
pub(crate) const MOST: usize = 4_000_000;
pub(crate) const BIG: &str = "This array would have more than 4,000,000 numbers";

/// A program that has run: what it showed, and its names at the end.
struct Ran {
    shown: Vec<Shown>,
    names: run::Names,
}
fn go(cx: &mut Cx, code: &str, given: run::Names) -> R<Ran> {
    let p = match syntax::program(code) {
        Ok(p) => p,
        Err(syntax::Bad(l, s)) => return cx.refuse(No::Input, say!("Line {l} cannot be read: {s}", l = l as i64, s = s)),
    };
    let mut r = Run::new(cx, p.funs.clone(), given);
    let end = r.all(&p);
    if let Some(s) = r.host.take() { return Err(s) }
    let (shown, notes) = (std::mem::take(&mut r.shown), std::mem::take(&mut r.notes));
    match end {
        Ok(names) => { notes.into_iter().for_each(|n| cx.note(n)); Ok(Ran { shown, names }) }
        Err((l, s)) => cx.refuse(No::Input, say!("The program stops at line {l}. {s}", l = l as i64, s = s)),
    }
}
const SAYS: &str = "Numbers are machine numbers with about 16 digits; 5 of them are shown unless the program says format long. The layout is that of Quod";
fn program(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(code) = a[0].as_str() else { return cx.refuse(No::Input, "A program is a text in quotes") };
    let r = go(cx, code, run::Names::new())?;
    cx.note(SAYS);
    if r.shown.is_empty() { cx.note("Nothing was shown: every line ends with a semicolon. Leave one out, or use disp"); }
    let v = r.shown.into_iter().map(|s| match s { Shown::Text(t) => Expr::str(&t), Shown::Chart(c) => c }).collect();
    Ok(Out::Done(Expr::call("ArrayOutput", v)))
}
/// The text and the charts, one below the other.
fn output(e: &Expr) -> Option<Boxes> {
    let one = |a: &Expr| match a.as_str() {
        // Lines of the same width, and spaces that stay; a sentence may go on in the next line
        Some(t) => Boxes::Column(t.trim_end_matches('\n').split('\n').map(|l| Boxes::Look(Look { mono: true, ..Look::default() }, Box::new(Boxes::Text(if l.is_empty() { "\u{a0}".into() } else if l.contains("  ") { l.replace(' ', "\u{a0}") } else { l.into() })))).collect(), Side::Left),
        None => Boxes::Of(a.clone()),
    };
    if e.args().is_empty() { return Some(Boxes::Text("Nothing was shown".into())) }
    Some(Boxes::Column(e.args().iter().map(one).collect(), Side::Left))
}
fn outward(v: &V) -> Result<Expr, &'static str> {
    Ok(match v {
        V::Arr(a) if a.class == Class::Char => if a.rows() <= 1 { Expr::str(&v.string().map_err(|_| "This text cannot be handed over")?) } else { Expr::list(a.lines().iter().map(|l| Expr::str(l)).collect()) },
        V::Arr(a) => {
            if a.v.iter().any(|x| !x.is_finite()) { return Err("There is NaN or Inf in the value, for which a list has no place") }
            let one = |x: f64| if a.class == Class::Logical { Expr::sym(if x != 0.0 { "True" } else { "False" }) } else if matches!(a.class, Class::Int(..)) { Expr::from(x as i64) } else { Expr::real(x) };
            if a.v.len() == 1 { return Ok(one(a.v[0])) }
            if a.dims.len() > 2 { return Err("An array with more than two dimensions cannot be handed over yet") }
            if a.dims[0] == 1 { Expr::list(a.v.iter().map(|x| one(*x)).collect()) } else { Expr::list((0..a.rows()).map(|i| Expr::list((0..a.cols()).map(|j| one(a.at(i, j))).collect())).collect()) }
        }
        V::Cell(_, c) => Expr::list(c.iter().map(outward).collect::<Result<_, _>>()?),
        V::Struct(f) => Expr::list(f.iter().map(|(n, v)| Ok(Expr::call("Rule", vec![Expr::str(n), outward(v)?]))).collect::<Result<_, &str>>()?),
        V::Fun(_) => return Err("A function cannot be handed over"),
    })
}
fn inward(cx: &mut Cx, e: &Expr) -> R<V> {
    if let Some(t) = e.as_str() { return Ok(V::text(t)) }
    if e.is_sym("True") || e.is_sym("False") { return Ok(V::truth(e.is_sym("True"))) }
    if let Some(l) = e.args_of("List") {
        let v = l.iter().map(|x| inward(cx, x)).collect::<R<Vec<_>>>()?;
        // A list is a row, a list of lists a matrix, anything else a cell
        let nested = !l.is_empty() && l.iter().all(Expr::is_list);
        if v.iter().all(|x| matches!(x, V::Arr(a) if a.class != Class::Char)) { if let Ok(a) = library::beside(!nested as usize, v.clone()) { return Ok(a) } }
        return Ok(V::Cell(vec![1, v.len()], v));
    }
    let n = cx.value(&Expr::call("N", vec![e.clone()]))?;
    match quod_area::draw::num(&n) { Some(x) => Ok(V::num(x)), None => cx.refuse(No::Input, say!("{e} is no number, text or list, and a program can take only those", e = e.clone())) }
}
fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(code) = a[0].as_str() else { return cx.refuse(No::Input, "A program is a text in quotes") };
    let mut given = run::Names::new();
    for r in a[2].args() {
        let Some([n, v]) = r.args_of("Rule") else { return cx.refuse(No::Input, "Give names and values as {\"x\" -> {1, 2, 3}}") };
        let Some(n) = n.as_str().filter(|n| n.starts_with(|c: char| c.is_ascii_alphabetic()) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) else { return cx.refuse(No::Input, "A name in the program begins with a letter and has only letters, digits and _") };
        let v = inward(cx, v)?;
        given.insert(n.into(), v);
    }
    let r = go(cx, code, given)?;
    let n = a[1].as_str().unwrap_or("ans");
    let Some(v) = r.names.get(n) else { return cx.refuse(No::Input, if n == "ans" { say!("The program leaves no value without a name. Say which one you want, as in ArrayValue[..., \"x\"]") } else { say!("The program leaves no value with the name {n}", n = n) }) };
    match outward(v) { Ok(e) => Ok(Out::Done(e)), Err(s) => cx.refuse(No::Unsupported, s) }
}
fn function(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_str().unwrap_or("");
    let Some([name, group, does, example]) = library::rows().find(|r| r[0].split(' ').any(|x| x == n)) else {
        return match library::missing(n) { Some(why) => cx.refuse(No::Unsupported, say!("The function {n} is not here yet: {why}", n = n, why = why)), None => cx.refuse(No::Input, say!("There is no function {n} here. ArrayFunctions[] lists those that there are", n = n)) };
    };
    let r = go(cx, example, run::Names::new())?;
    let _ = name;
    cx.note(say!("It belongs to: {group}", group = group));
    let mut v = vec![Expr::str(&format!("{n}: {does}\n\n{example}\n"))];
    v.extend(r.shown.into_iter().map(|s| match s { Shown::Text(t) => Expr::str(&t), Shown::Chart(c) => c }));
    Ok(Out::Done(Expr::call("ArrayOutput", v)))
}
/// Rows of the list of functions as a table with some of its columns.
fn listed(cx: &mut Cx, rows: &[[&'static str; 4]], columns: &[(&str, usize)]) -> R {
    let col = |k: usize| Expr::list(rows.iter().map(|r| Expr::str(if k == 0 { r[0].split(' ').next().unwrap_or("") } else { r[k] })).collect());
    let v = columns.iter().map(|(n, k)| Column::of(cx, n, &col(*k))).collect::<R<_>>()?;
    Ok(Out::Done(Table::new(v).expr(cx)?))
}
fn functions(cx: &mut Cx, a: &[Expr]) -> R {
    let g = a[0].as_str().unwrap_or("all");
    // The name of a function stands for all of its group
    let g = library::rows().find(|r| r[0].split(' ').any(|n| n == g)).map_or(g, |r| r[1]);
    let rows: Vec<_> = library::rows().filter(|r| g == "all" || r[1] == g).collect();
    listed(cx, &rows, if g == "all" { &[("name", 0), ("belongs to", 1), ("what it does", 2), ("example", 3)] } else { &[("name", 0), ("what it does", 2), ("example", 3)] })
}
/// The functions whose name or sentence has all words of a wish, apart from those that say nothing.
fn finds(t: &str) -> Vec<[&'static str; 4]> {
    let t = t.to_lowercase();
    let words: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).map(|w| w.strip_suffix('s').filter(|w| w.len() > 3).unwrap_or(w)).filter(|w| w.len() > 2 && !["the", "for", "and", "with", "from", "find", "get", "make", "calculate", "compute", "list", "matrix", "matrice", "vector", "array"].contains(w)).collect();
    if words.is_empty() { return vec![] }
    library::rows().filter(|r| words.iter().all(|w| r[0].contains(w) || r[2].contains(w))).collect()
}
fn wish(t: &str) -> Option<Expr> {
    let n = finds(t).len();
    (n > 0 && n < 30).then(|| Expr::str(t.trim()))
}
fn search(cx: &mut Cx, a: &[Expr]) -> R {
    listed(cx, &finds(a[0].as_str().unwrap_or("")), &[("name", 0), ("what it does", 2), ("example", 3)])
}
fn group(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = match t.as_str() { "statistic" | "statistical" => "statistics", "matrix" | "linear algebra" => "matrices", "string" | "strings" | "text" => "texts", "plot" | "plotting" | "drawing" => "plots", "cell" | "struct" | "cells" => "cells and structures", "math" | "arithmetic" => "calculating", "polynomial" | "curve" => "curves", t => t };
    library::rows().map(|r| r[1]).find(|g| *g == t).map(Expr::str)
}
/// Are there rows in square brackets, 2 1; 1 3? A list with commas belongs to other languages too.
fn rows(t: &str) -> bool {
    t.split('[').skip(1).filter_map(|r| r.split(']').next()).any(|r| r.contains(';') || r.split_whitespace().collect::<Vec<_>>().windows(2).any(|w| (w[0].ends_with(|c: char| c.is_ascii_digit()) || matches!(w[0], "NaN" | "Inf")) && (w[1].starts_with(|c: char| c.is_ascii_digit() || c == '-') || matches!(w[1], "NaN" | "Inf")) && w[1] != "-"))
}
/// A text that can be nothing else: it can be read as a program, and has signs that only this notation has.
fn pasted(t: &str) -> Option<Expr> {
    if t.len() > 200_000 { return None }
    let t = t.trim();
    // "matlab code:" on a line of its own above a program. One with a slip is refused as a program, and not read as a pupil's working
    let named = t.split_once('\n').filter(|(a, _)| matches!(&*a.trim().trim_end_matches(':').to_lowercase(), "matlab" | "octave" | "matlab code" | "octave code" | "matlab program" | "run this matlab code" | "run this in matlab" | "in matlab")).map(|(_, p)| p.trim());
    if let Some(p) = named { return Some(Expr::call("ArrayProgram", vec![Expr::str(p)])) }
    // Quod's own language, C and Python have these; a table has no =
    if t.contains("[[") || t.contains(":=") || t.contains("->") || t.contains("//") || t.contains("def ") || t.contains("import ") || t.contains("#include") || !t.contains(['=', '(']) { return None }
    // Of the texts on one line only those with a table in square brackets come here
    let line = !t.contains('\n') && rows(t) && t.starts_with('[') && t.ends_with("]'");
    if !t.contains('\n') && !rows(t) { return None }
    let p = syntax::program(t).ok()?;
    if line && !p.main.is_empty() { return Some(Expr::call("ArrayProgram", vec![Expr::str(t)])) }
    let sure = rows(t) || t.lines().any(|l| { let l = l.trim(); l.starts_with('%') || matches!(l.trim_end_matches([';', ',']), "end" | "hold on" | "close all" | "clear all" | "clc" | "clear") || l.contains(".*") || l.contains("./") || l.contains(".^") || l.contains(".'") || l.contains("(:") || l.contains(":)") || l.contains("@(") })
        || t.contains('[') && t.contains("];") || library::rows().any(|r| r[0].split(' ').any(|n| n.len() > 2 && t.match_indices(&format!("{n}(")).any(|(k, _)| k == 0 || !t[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.'))));
    let sets = p.main.iter().any(|l| !matches!(l.what, syntax::S::Expr(..) | syntax::S::Command(..))) || !p.funs.is_empty() || p.main.len() > 1;
    (sure && sets).then(|| Expr::call("ArrayProgram", vec![Expr::str(t)]))
}
/// Names that nothing else than this notation has in front of a bracket, for a program on one line. `det(` and `mean(` belong
/// to everybody, `rand(1, 6)` is a die elsewhere.
const OWN: &str = "zeros|ones|eye|linspace|logspace|magic|repmat|reshape|numel|cumsum|cumprod|polyfit|polyval|fprintf|sprintf|disp|isempty|isnan|randi|randperm|meshgrid|fliplr|flipud|circshift|nnz|unique|strrep|strsplit|num2str|mat2str|idivide|fix|rem|int8|int16|int32|int64|uint8|uint16|uint32|uint64|ismember|sortrows|trapz|interp1|nchoosek|corrcoef|intmax|intmin|deal|upper|lower";
/// The same with the bracket, and what else can be nothing but this notation, for the index.
const SIGNS: &str = "zeros(|ones(|eye(|space(|magic(|repmat(|reshape(|numel(|cumsum(|cumprod(|polyfit(|polyval(|printf(|disp(|isempty(|isnan(|randi(|randperm(|meshgrid(|fliplr(|flipud(|circshift(|nnz(|unique(|strrep(|strsplit(|num2str(|mat2str(|idivide(|fix(|rem(|int8(|int16(|int32(|int64(|ismember(|sortrows(|trapz(|interp1(|nchoosek(|corrcoef(|intmax(|intmin(|deal(|upper(|lower(|([|= rand(|(end|]&;|=&:|[&[&]&]|[&=";
/// A program on one line: x = linspace(0, 1, 5), det([1 2; 3 4]), s = 'hello'; s(end:-1:1).
fn line(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.contains('\n') || t.len() > 2000 || t.contains("[[") || t.contains(":=") || t.contains("->") || t.contains('{') && !t.contains('\'') || t.contains("//") || t.contains('$') { return None }
    let own = OWN.split('|').any(|n| t.match_indices(&format!("{n}(")).any(|(k, _)| !t[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.')));
    let row = rows(t);
    // x = 0:0.1:1 has two colons, and with one it could be a ratio: another line has to follow
    let step = t.split('=').skip(1).any(|r| { let mut p = r.split([';', ',']).next().unwrap_or("").split(':').map(|x| x.trim().parse::<f64>().is_ok()); p.next() == Some(true) && p.next() == Some(true) && (p.next() == Some(true) || t.contains(';')) });
    if !own && !step && !(row && (t.contains("([") || t.starts_with('['))) && !t.contains("= rand(") && !(t.contains(';') && t.contains("(end")) { return None }
    let p = syntax::program(t).ok()?;
    // What stands alone in brackets is a matrix for everybody, and data in brackets belong to the statistics
    let alone = p.main.len() == 1 && !own && !t.contains('=') && !(t.contains("([") && t.contains(';')) && !["find(", "any(", "all(", "size(", "length(", "diff("].iter().any(|n| t.starts_with(n)) && !(t.starts_with('[') && t.contains("] + [") | t.contains("] * [") | t.contains("].*[") | t.contains("]*["));
    (!p.main.is_empty() && !alone).then(|| Expr::call("ArrayProgram", vec![Expr::str(t)]))
}
/// The functions that a program calls, for somebody who reads it.
fn used(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let calls = |n: &str| t.match_indices(&format!("{n}(")).any(|(k, _)| !t[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.'));
    let rows: Vec<_> = library::rows().filter(|r| r[0].split(' ').any(calls)).collect();
    if rows.is_empty() { return cx.refuse(No::Input, "This program calls no function by its name") }
    listed(cx, &rows, &[("name", 0), ("what it does", 2), ("example", 3)])
}
fn code(t: &str) -> Option<Expr> {
    let t = t.trim();
    let p = syntax::program(t).ok()?;
    // The name of a function alone is a question about it
    (!p.main.is_empty() && !library::is(t) && library::missing(t).is_none()).then(|| Expr::str(t))
}
fn name(t: &str) -> Option<Expr> {
    let t = t.trim();
    (library::is(t) || library::missing(t).is_some()).then(|| Expr::str(t))
}

const CITE: &str = "Written from the public descriptions of the notation and from its use; compared with NumPy where both mean the same. Not compared with MATLAB or GNU Octave, which were not at hand";

pub const AREA: Area = Area::new("marrays", "Programs with arrays", &[
    Entry::kind("ArrayCode", "a program in the notation of MATLAB and Octave: x = [1 2; 3 4]; x'", |e| e.as_str().is_some_and(|t| !t.trim().is_empty())).read(code).samples(&[("x = [1 2; 3 4]", "\"x = [1 2; 3 4]\""), ("sum([1 2 3])", "\"sum([1 2 3])\"")]),
    Entry::kind("ArrayFunctionName", "the name of a function of that notation: repmat, zeros, linspace", |e| e.as_str().is_some_and(|t| name(t).is_some())).read(name).names(library::known).samples(&[("repmat", "\"repmat\""), ("linspace", "\"linspace\"")]),
    Entry::kind("ArrayFunctionGroup", "a group of functions: matrices, texts, plots, statistics", |e| e.as_str().is_some_and(|t| t == "all" || library::is(t) || library::rows().any(|r| r[1] == t))).read(group).samples(&[("plots", "\"plots\""), ("statistics", "\"statistics\"")]),
    Entry::kind("ArrayWish", "what a function should do: inverse of a matrix, spaced numbers", |e| e.as_str().is_some_and(|t| wish(t).is_some())).read(wish).samples(&[("the inverse of a matrix", "\"the inverse of a matrix\""), ("evenly spaced numbers", "\"evenly spaced numbers\"")]),
    // The card of the program itself has the same title and goes first. Without a card a kind is not asked about texts that stand alone
    Entry::kind("ArrayLine", "a program on one line that is typed alone: x = linspace(0, 1, 5)", |e| e.args_of("ArrayOutput").is_some()).read(line).only(SIGNS).samples(&[("x = linspace(0, 1, 5)", "ArrayProgram[\"x = linspace(0, 1, 5)\"]"), ("x = 0:0.1:0.3; length(x)", "ArrayProgram[\"x = 0:0.1:0.3; length(x)\"]")]).cards(&[("What the functions do", "ArrayFunctions[]")]),
    Entry::layout("ArrayOutput", "what a program with arrays has printed and drawn", output).examples(&[("ArrayOutput[\"x = 5\\n\"]", "ArrayOutput[\"x = 5\\n\"]")]),
    Entry::run("ArrayProgram[code: ArrayCode] -> ArrayOutput", "runs a program with arrays in the notation of MATLAB and Octave, and shows what it prints and draws", Machine, program).cite(CITE).pasted(pasted).cards(&[("What the functions do", "ArrayFunctionsUsed[code]")])
        .ask(&["(matlab|octave|matlab code|octave code|run matlab|run this matlab code|run matlab code|run octave code|matlab program|array program|in matlab|run this in matlab|matlab online) (:|) {code}"])
        .examples(&[("x = linspace(0,1,5)", "ArrayOutput[\"x =\\n        0   0.2500   0.5000   0.7500   1.0000\\n\"]"), ("s = 'hello'; s(end:-1:1)", "ArrayOutput[\"ans = 'olleh'\\n\"]"), ("x = 5:-2:0", "ArrayOutput[\"x =\\n   5   3   1\\n\"]"), ("x = uint8(200) + 100", "ArrayOutput[\"x = 255\\n\"]"), ("switch 3\n case {1,2}\n  disp('low')\n case 3\n  disp('three')\nend", "ArrayOutput[\"three\\n\"]"), ("matlab x = linspace(0, 1, 5)", "ArrayOutput[\"x =\\n        0   0.2500   0.5000   0.7500   1.0000\\n\"]"), ("octave sum(1:10)", "ArrayOutput[\"ans = 55\\n\"]"), ("matlab code a = magic(3); a(2, :)", "ArrayOutput[\"ans =\\n   3   5   7\\n\"]"), ("ArrayProgram[\"x = [1 2; 3 4]; y = x'\"]", "ArrayOutput[\"y =\\n   1   3\\n   2   4\\n\"]"), ("ArrayProgram[\"a = [4 8 15 16 23 42];\\nb = a(a > 10)\\nmean(b)\"]", "ArrayOutput[\"b =\\n   15   16   23   42\\nans = 24\\n\"]"), ("A = [2 1; 1 3]; b = [3; 5]; A\\b", "ArrayOutput[\"ans =\\n   0.8000\\n   1.4000\\n\"]"), ("matlab code\nx = [1 2; 3 4];\ny = x' * x", "ArrayOutput[\"y =\\n   10   14\\n   14   20\\n\"]"), ("ArrayProgram[\"for k = 1:3\\n  fprintf('%d squared is %d\\\\n', k, k^2);\\nend\"]", "ArrayOutput[\"1 squared is 1\\n2 squared is 4\\n3 squared is 9\\n\"]"), ("ArrayProgram[\"A = [4 -2; 1 1];\\nb = [2; 3];\\nx = A \\\\ b\"]", "ArrayOutput[\"x =\\n   1.3333\\n   1.6667\\n\"]"), ("ArrayProgram[\"function r = fac(n)\\n  if n <= 1\\n    r = 1;\\n  else\\n    r = n * fac(n - 1);\\n  end\\nend\\ndisp(fac(5))\"]", "ArrayOutput[\"120\\n\"]"), ("ArrayProgram[\"s.name = 'Ann';\\ns.age = 30;\\nfprintf('%s is %d\\\\n', s.name, s.age)\"]", "ArrayOutput[\"Ann is 30\\n\"]"), ("ArrayProgram[\"n = 0; x = 1;\\nwhile x < 100\\n  x = x * 2; n = n + 1;\\nend\\nn\"]", "ArrayOutput[\"n = 7\\n\"]"), ("ArrayProgram[\"words = strsplit('one,two,three', ',');\\ncellfun(@numel, words)\"]", "ArrayOutput[\"ans =\\n   3   3   5\\n\"]"), ("ArrayProgram[\"uint8(200) + 100\"]", "ArrayOutput[\"ans = 255\\n\"]"), ("ArrayProgram[\"x = -2:2;\\ny = x.^2;\\nplot(x, y, 'o-')\\ntitle('Parabola')\\nxlabel('x')\"]", "ArrayOutput[ListLinePlot[{{-2., 4.}, {-1., 1.}, {0., 0.}, {1., 1.}, {2., 4.}}, PlotLabel -> \"Parabola\", AxesLabel -> {\"x\", \"\"}, PlotMarkers -> Automatic]]"), ("ArrayProgram[\"bar([3 5 2])\"]", "ArrayOutput[BarChart[{3., 5., 2.}]]"), ("ArrayProgram[\"if isempty([]), disp('nothing'), end\"]", "ArrayOutput[\"nothing\\n\"]"),
            ("ArrayProgram[\"x = 1:3;\\ny = ode45(x)\"]", "refused line 2"), ("ArrayProgram[\"x = [1 2 3];\\nx(5)\"]", "refused There is no place 5")]),
    Entry::run("ArrayValue[code: ArrayCode, name: Text = \"ans\", given: List = {}] -> Any", "the value that a program with arrays leaves, as a list that Quod goes on calculating with", Machine, value).cite(CITE)
        .examples(&[("ArrayValue[\"x = 0:0.1:0.3; x(end) == 0.3\"]", "True"), ("ArrayValue[\"mod(0.3, 0.1)\"]", "0."), ("ArrayValue[\"strrep('aaa','aa','b')\"]", "\"bb\""), ("ArrayValue[\"numel(strsplit('a,,b', ','))\"]", "2."), ("ArrayValue[\"sprintf('%d', 'ab')\"]", "\"9798\""), ("ArrayValue[\"idivide(int32(7), int32(2))\"]", "3"), ("ArrayValue[\"i = 0; do; i = i + 1; until i >= 4; i + 0\"]", "4."), ("ArrayValue[\"A = [2 1; 0 3]; [V, D] = eig(A); norm(A*V - V*D) < 1e-12\"]", "True"), ("ArrayValue[\"columns(zeros(2, 5))\"]", "5."), ("ArrayValue[\"[1 2; 3 4] * [5; 6]\"]", "{{17.}, {39.}}"), ("ArrayValue[\"y = x.^2;\", \"y\", {\"x\" -> {1, 2, 3}}]", "{1., 4., 9.}"), ("ArrayValue[\"a = zeros(1, 2); a(4) = 7;\", \"a\"]", "{0., 0., 0., 7.}"), ("ArrayValue[\"A = [4 -2 1; 3 6 -4; 2 1 8]; det(A)\"]", "263."), ("ArrayValue[\"sort([3 1 2], 'descend')\"]", "{3., 2., 1.}"), ("ArrayValue[\"cumsum([1 2 3 4])\"]", "{1., 3., 6., 10.}"), ("ArrayValue[\"polyfit([0 1 2], [1 3 5], 1)\"]", "{2., 1.}"), ("ArrayValue[\"mod(-7, 3)\"]", "2."), ("ArrayValue[\"interp1([1 2 4], [10 20 0], 3)\"]", "10."), ("ArrayValue[\"integral(@(x) x.^2, 0, 3)\"]", "9."), ("ArrayValue[\"strrep('banana', 'an', 'o')\"]", "\"booa\""), ("ArrayValue[\"any([0 0 1])\"]", "True"), ("ArrayValue[\"unique([3 1 3 2 1])\"]", "{1., 2., 3.}"), ("ArrayValue[\"std([2 4 4 4 5 5 7 9])\"]", "Sqrt[32./7]"), ("ArrayValue[\"x = 5;\"]", "refused leaves no value without a name")]),
    Entry::run("ArrayFunction[name: ArrayFunctionName] -> ArrayOutput", "what a function of that notation does, with an example that has been run", Machine, function).cite(CITE).cards(&[("What the functions do", "ArrayFunctions[name]")])
        .ask(&["(what does|what is|how does) {name} (do|mean|work|) (in matlab|in octave|matlab)", "(matlab|octave|matlab function|octave function|matlab command) {name}", "(matlab|octave) {name} (function|command)", "what does the (matlab|octave) function {name} do", "{name} (in matlab|matlab|matlab function|in octave|octave|function in matlab|matlab example)", "how to use {name} in matlab"])
        .examples(&[("what does repmat do in matlab", "ArrayOutput[\"repmat: an array put beside and below itself\\n\\nrepmat([1 2], 2, 2)\\n\", \"ans =\\n   1   2   1   2\\n   1   2   1   2\\n\"]"), ("matlab linspace", "ArrayOutput[\"linspace: evenly spaced numbers between two ends\\n\\nlinspace(0, 1, 5)\\n\", \"ans =\\n        0   0.2500   0.5000   0.7500   1.0000\\n\"]"), ("ode45 in matlab", "refused not here yet")]),
    Entry::run("ArrayFunctions[group: ArrayFunctionGroup = \"all\"] -> Tabular", "all functions that a program with arrays can use here, each with an example", Exact, functions).cite(CITE)
        .ask(&["(list of matlab functions|list of octave functions|matlab functions|which matlab functions are there|all matlab functions|supported matlab functions|matlab function list|matlab commands)", "(matlab|octave) functions for {group}", "(matlab|octave) {group} (functions|commands)", "list of matlab functions for {group}"])
        .examples(&[("ArrayFunctions[\"mean\"] === ArrayFunctions[\"statistics\"]", "True"), ("matlab functions for statistics", "Tabular[{\"name\" -> {\"mean\", \"median\", \"mode\", \"range\", \"std\", \"var\", \"cov\", \"corrcoef\", \"histcounts\"}, \"what it does\" -> {\"the average of each column, or of a row\", \"the value in the middle\", \"the most frequent value\", \"the largest minus the smallest\", \"the standard deviation, dividing by n - 1\", \"the variance, dividing by n - 1\", \"the covariance matrix\", \"the correlation matrix\", \"how many values lie between edges\"}, \"example\" -> {\"mean([1 2 3 4])\", \"median([1 5 2 8])\", \"mode([1 2 2 3])\", \"range([3 9 2])\", \"std([1 2 3 4])\", \"var([1 2 3 4])\", \"cov([1 2 3], [2 4 7])\", \"corrcoef([1 2 3], [2 4 7])\", \"histcounts([1 2 2 5], 0:2:6)\"}}]")]),
    Entry::run("ArrayFunctionsUsed[code: ArrayCode] -> Tabular", "the functions that a program with arrays calls, each with what it does", Exact, used).cite(CITE)
        .ask(&["(which functions are in|what do the functions do in|explain the functions in|explain this matlab code|explain the matlab code) (:|) {code}"])
        .examples(&[("ArrayFunctionsUsed[\"x = linspace(0, 1, 5); y = x*2\"]", "Tabular[{\"name\" -> {\"linspace\"}, \"what it does\" -> {\"evenly spaced numbers between two ends\"}, \"example\" -> {\"linspace(0, 1, 5)\"}}]"), ("ArrayFunctionsUsed[\"x = 5\"]", "refused calls no function")]),
    Entry::run("ArrayFunctionSearch[wish: ArrayWish] -> Tabular", "the functions of that notation that do something, found by the words for it", Exact, search).cite(CITE)
        .ask(&["(matlab command|matlab function|octave function|octave command|which matlab function|matlab function that|matlab command that) (for|to|gives|finds|makes|does|) {wish}", "how (do i|to|can i|do you) {wish} (in matlab|in octave|with matlab)"])
        .examples(&[("matlab command for the inverse of a matrix", "Tabular[{\"name\" -> {\"inv\", \"pinv\"}, \"what it does\" -> {\"the inverse of a matrix\", \"the inverse for matrices that have none\"}, \"example\" -> {\"inv([2 0; 0 4])\", \"pinv([1; 1])\"}}]"), ("how do i transpose a matrix in matlab", "ArrayFunctionSearch[\"transpose\"]"), ("matlab function for evenly spaced numbers", "Tabular[{\"name\" -> {\"linspace\"}, \"what it does\" -> {\"evenly spaced numbers between two ends\"}, \"example\" -> {\"linspace(0, 1, 5)\"}}]")]),
]);

#[cfg(test)]
mod tests {
    use super::*;
    use quod_area::{Host, Say, Solved, Stop};
    use quod_expr::Source;
    /// Nothing to ask and nothing to pay: programs need no more than a seed.
    struct Alone(Vec<String>);
    impl Host for Alone {
        fn value(&mut self, e: &Expr) -> R<Expr> { Ok(e.clone()) }
        fn decide(&mut self, _: &Expr) -> Option<bool> { None }
        fn need(&mut self, _: Expr) -> R<()> { Ok(()) }
        fn rests_on(&mut self, _: quod_area::Basis) {}
        fn source(&mut self, _: std::sync::Arc<Source>) {}
        fn note(&mut self, _: Say) {}
        fn fresh(&mut self) -> R<Expr> { Ok(Expr::sym("x")) }
        fn spend(&self, _: u64) -> R<()> { Ok(()) }
        fn room(&self, _: u64) -> R<quod_num::work::Reserved> { Err(Stop::raised()) }
        fn refuse(&self, _: No, s: Say) -> Stop { eprintln!("{s:?}"); Stop::raised() }
        fn solve(&mut self, _: &Expr, _: u64) -> R<Solved> { Err(Stop::raised()) }
        fn seed(&mut self) -> R<(u64, u64)> { self.0.push(String::new()); Ok((1, self.0.len() as u64)) }
    }
    fn ran(code: &str) -> Option<Ran> { go(&mut Cx::new(&mut Alone(vec![])), code, run::Names::new()).ok() }
    /// What NumPy has for the same questions (judge.py).
    #[test]
    fn as_numpy_has_it() {
        let mut bad = vec![];
        for l in include_str!("../tests/cases.tsv").lines() {
            let (code, truth) = l.split_once('\t').unwrap();
            let (size, v) = truth.split_once(' ').unwrap_or((truth, ""));
            let v: Vec<f64> = v.split_whitespace().map(|x| x.parse().unwrap()).collect();
            let last = code.rsplit("; ").next().unwrap();
            let r = ran(&code.replace("\\n", "\n")).and_then(|mut r| r.names.remove("ans").or_else(|| r.names.remove(last)));
            let ok = match &r { Some(V::Arr(a)) => value::times(&a.dims) == size && a.v.iter().zip(&v).all(|(x, y)| x == y || (x - y).abs() <= 1e-9 * y.abs().max(1.0)), _ => false };
            if !ok { bad.push(format!("{}\n   {:?}\n   {truth}", &code[code.find("6 6]; ").unwrap() + 6..], r.map(|r| r.arr().map(|a| (a.dims.clone(), a.v.clone()))))) }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// Every example in the list of functions runs.
    #[test]
    fn examples_run() {
        let bad: Vec<&str> = library::rows().filter(|r| ran(r[3]).is_none()).map(|r| r[3]).collect();
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
