//! Small things that everybody looks up when writing a program, each in the languages that have it. Every piece in howto.txt
//! was run with the language itself, those of Excel with LibreOffice, but for SORT and UNIQUE, which it does not have.
use crate::lang::{self, L};
use quod_area::{fold, pack, say, Cx, No, Out, Pack, R};
use quod_expr::Expr;

/// What it is called, other words for it, and what the pieces print.
const TASKS: &str = include_str!("tasks.tsv");
/// `@ name`, and below it `[language]` with its lines.
static CODE: Pack = pack!("howto.txt");

fn tasks() -> impl Iterator<Item = [&'static str; 3]> {
    TASKS.lines().filter_map(|l| { let mut c = l.split('\t'); Some([c.next()?, c.next()?, c.next()?]) })
}
const SMALL: &[&str] = &["a", "an", "the", "all", "some", "my", "of", "to", "in", "into", "from", "with", "for", "between", "and", "please", "simple", "s"];
/// Words that change nothing: "how do I read a file" is "read a file".
fn bare(t: &str) -> String {
    let t = fold(t).replace(['?', '!', '"'], "");
    let small = |w: &&str| !SMALL.contains(w);
    let same = |w: &str| match w { "array" | "arrays" | "lists" | "vector" => "list".to_string(), "strings" | "text" => "string".into(), "integer" => "int".into(), "numbers" | "values" | "value" => "number".into(), "calculate" | "compute" | "find" | "get" | "determine" => String::new(), "two" => "2".into(), "decimals" | "decimal" | "places" => "decimal".into(), "iterate" => "loop".into(), "average" => "mean".into(), "maximum" | "biggest" | "highest" | "largest" => "max".into(), _ => w.into() };
    let v: Vec<String> = t.split(|c: char| c.is_whitespace() || c == '-' || c == '\'').filter(|w| !w.is_empty()).filter(small).map(same).filter(|w| !w.is_empty()).collect();
    if v.is_empty() { t.trim().into() } else { v.join(" ") }
}
fn find(t: &str) -> Option<&'static str> {
    let t = bare(t);
    tasks().find(|c| std::iter::once(c[0]).chain(c[1].split('|')).any(|n| bare(n) == t)).map(|c| c[0])
}
/// Every word of a task that [`bare`] keeps, and those that it takes for another one, for the index.
pub fn names(f: &mut dyn FnMut(&str)) {
    const SAME: &str = "array lists vector string strings text int integer number numbers value values two 2 decimal decimals places loop iterate mean average max maximum biggest highest largest";
    tasks().flat_map(|c| std::iter::once(c[0]).chain(c[1].split(['|', ' ', '-']))).flat_map(|n| n.split(' ')).chain(SAME.split(' ')).filter(|w| !SMALL.contains(w)).for_each(f);
}
pub fn is_task(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| tasks().any(|c| c[0] == t))
}
pub fn read(t: &str) -> Option<Expr> {
    if t.len() > 80 { return None }
    find(t).map(Expr::str)
}
fn piece(task: &str, l: L) -> Option<&'static str> {
    let all = CODE.text();
    let from = if all.starts_with(&format!("@ {task}\n")) { 0 } else { all.find(&format!("\n@ {task}\n"))? + 1 };
    let part = &all[from..];
    let part = &part[..part[1..].find("\n@ ").map_or(part.len(), |k| k + 1)];
    let (_, rest) = part.split_once(&format!("\n[{}]\n", lang::name(l)))?;
    Some(rest[..rest.find("\n[").filter(|k| rest[k + 2..].starts_with(|c: char| c.is_ascii_uppercase())).unwrap_or(rest.len())].trim_end())
}
/// What stands at the top of the file or around the piece.
fn around(l: L, t: &str) -> Option<String> {
    let has = |w: &[&str]| w.iter().any(|w| t.contains(w));
    let list = |v: Vec<&str>, f: fn(&str) -> String| (!v.is_empty()).then(|| v.into_iter().map(f).collect::<Vec<_>>().join(", "));
    match l {
        L::C => {
            let all = [("<stdio.h>", &["printf", "puts", "fopen"][..]), ("<stdlib.h>", &["strtol", "qsort", "rand", "abs("]), ("<string.h>", &["strlen", "strtok"]), ("<math.h>", &["sqrt(", "pow("]), ("<time.h>", &["time(", "clock("]), ("<ctype.h>", &["toupper"]), ("<unistd.h>", &["sleep("])];
            list(all.iter().filter(|a| has(a.1)).map(|a| a.0).collect(), |h| format!("#include {h}"))
        }
        L::Cpp => {
            let all = [("<iostream>", &["std::cout"][..]), ("<vector>", &["vector"]), ("<string>", &["string"]), ("<numeric>", &["accumulate", "std::gcd"]), ("<algorithm>", &["max_element", "std::sort", "std::reverse", "std::replace", "std::find", "std::unique"]), ("<fstream>", &["fstream"]), ("<sstream>", &["stringstream"]), ("<map>", &["std::map"]), ("<cmath>", &["std::sqrt", "std::pow"]), ("<iomanip>", &["setprecision"]), ("<random>", &["mt19937"]), ("<chrono>", &["chrono"]), ("<thread>", &["this_thread"]), ("<cctype>", &["std::toupper"]), ("<stdexcept>", &["invalid_argument"]), ("<utility>", &["std::swap"])];
            list(all.iter().filter(|a| has(a.1)).map(|a| a.0).collect(), |h| format!("#include {h}"))
        }
        L::Go => {
            let all = [("fmt", "fmt."), ("slices", "slices."), ("sort", "sort."), ("strings", "strings."), ("strconv", "strconv."), ("math", "math."), ("math/big", "big."), ("math/rand", "rand."), ("os", "os."), ("log", "log."), ("time", "time."), ("bufio", "bufio.")];
            list(all.iter().filter(|a| t.contains(a.1)).map(|a| a.0).collect(), |h| format!("\"{h}\""))
        }
        _ => None,
    }
}
pub fn piece_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(l), Some(task)) = (lang::of(&a[1]), a[0].as_str()) else { return cx.refuse(No::Input, "This task or this language is not known here") };
    let name = lang::name(l);
    let l = if l == L::NumPy { L::Python } else { l };
    let Some(t) = piece(task, l) else {
        let all: Vec<&str> = lang::NAMES.iter().filter(|n| piece(task, n.0).is_some()).map(|n| n.1[0]).collect();
        return cx.refuse(No::Unsupported, say!("There is no tested piece of {name} for this here yet, but there is one in {all}", name, all = all.join(", ")));
    };
    if !t.contains("main(") && !t.contains("<?php") {
        match (l, around(l, t)) {
            (L::C | L::Cpp, Some(h)) => cx.note(say!("It needs {h} and stands inside main", h)),
            (L::Go, Some(h)) => cx.note(say!("It needs import {h} and stands inside func main", h)),
            (L::Java, _) => cx.note("It stands inside main of a class"),
            (L::Rust, _) => cx.note("It stands inside fn main"),
            (L::Php, _) => cx.note("It stands behind <?php"),
            _ => {}
        }
    }
    if l == L::Excel {
        cx.note("The values stand in the column A from the first row on. In an Excel of another language the functions have other names, and ; may stand where a comma stands here");
        if t.contains("SORT") || t.contains("UNIQUE") { cx.note("An older Excel does not know this function. This line was not run, as the LibreOffice of the test machine does not have it") }
    } else if let Some(p) = tasks().find(|c| c[0] == task).map(|c| c[2]).filter(|p| !p.is_empty() && !p.contains('|')) {
        cx.note(say!("It was run and prints {p}", p));
    }
    Ok(Out::Done(Expr::call("SourceCode", vec![Expr::str(t), Expr::str(name)])))
}
