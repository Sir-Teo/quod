//! `quod` from the outside: what a script prints, and where.
use std::io::Write;
use std::process::{Command, Stdio};

/// Exit code, output and errors of a script.
fn script(name: &str, src: &str) -> (i32, String, String) {
    let folder = std::env::temp_dir().join(format!("quod-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("a.m"), src).unwrap();
    std::fs::write(folder.join("Fruit.wl"), "BeginPackage[\"Fruit`\"]\npeel::usage=\"peels\"\nBegin[\"`Private`\"]\nknife=3\npeel[x_]:=\n  {x,knife}\nEnd[]\nEndPackage[]\n").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_quod")).args(["--file"]).arg(folder.join("a.m")).output().unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
}
#[test]
fn a_script_says_what_its_answers_need() {
    let ok = |name: &str, src: &str, out: &str, err: &str| assert_eq!(script(name, src), (0, out.to_string(), err.to_string()), "{src}");
    // An exact value without conditions needs no remark, so that the output of a script can go on to another program.
    ok("plain", "1+1\n\nExpand[(a+b)^2]", "2\na^2 + 2*a*b + b^2\n", "");
    ok("graded", "N[Sqrt[2.]]", "1.4142135623730951\n", "  [checked]\n");
    ok("needs", "g[x_]:=1/x;g[x]*x", "1\n", "  valid when  x != 0\n");
    ok("undecided", "f[x_]:=1/;x>3;g[f[x_]]:=held;g[f[u]]", "held\n", "  valid when  !u > 3\n");
    // An integral over a range on which the first rule holds in part: never 0 without a word.
    let (code, out, err) = script("range", "f[x_]:=x/;x>0;f[x_]:=0;Integrate[f[x],{x,-1,1}]");
    assert!((code == 1 && out.is_empty() && !err.is_empty()) || out == "1/2\n", "{out}{err}");
}
#[test]
fn a_script_reads_packages_beside_it() {
    let (code, out, err) = script("package", "Needs[\"Fruit`\"]\n\npeel[7]\n\nFruit`Private`knife");
    assert_eq!((code, &out[..], &err[..]), (0, "{7, 3}\n3\n", ""));
    let (code, _, err) = script("missing", "Needs[\"Vegetable`\"]");
    assert!(code == 1 && err.contains("Vegetable"), "{err}");
}
/// A hundred lines with a package and a file of tests: messages, options, scopes, loops, patterns, associations, texts,
/// failures, and the code with which it ends.
#[test]
fn a_whole_script_runs() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/script/main.m");
    let o = Command::new(env!("CARGO_BIN_EXE_quod")).args(["--file", file, "x", "y"]).output().unwrap();
    let (out, err) = (String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap());
    assert_eq!(out, include_str!("script/main.out"), "{err}");
    assert_eq!(o.status.code(), Some(3), "{err}");
    assert!(err.contains("The length -2 in Circle2[-2] is negative."), "{err}");
}
/// Lines that come from somebody else, one answer each: no files, no clock, and the same every time.
#[test]
fn lines_from_others_get_nothing_from_outside() {
    let ask = |input: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_quod")).args(["--batch"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        c.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        String::from_utf8(c.wait_with_output().unwrap().stdout).unwrap()
    };
    let out = ask("?EvenQ\n$Context\n{$Failed}\n");
    assert!(out.contains("Is it an even number?") && out.contains("Global`") && out.contains("{$Failed}"), "{out}");
    let out = ask("Get[\"/etc/hostname\"]\nTiming[1]\nRandomInteger[10^20]\n");
    assert!(out.contains("Files cannot be read here") && out.contains("There is no clock here"), "{out}");
    assert_eq!(out, ask("Get[\"/etc/hostname\"]\nTiming[1]\nRandomInteger[10^20]\n"));
}
/// A question in words shows its working and its tables here too, and knows the day.
#[test]
fn questions_in_words_show_everything() {
    let ask = |args: &[&str]| String::from_utf8(Command::new(env!("CARGO_BIN_EXE_quod")).args(args).output().unwrap().stdout).unwrap();
    let out = ask(&["--today", "2026-12-23", "DateDifference[Today, DateObject[{2027, 1, 1}]]"]);
    assert!(out.contains("  9 d") && out.contains("Today is Wednesday, 23 December 2026"), "{out}");
    let out = ask(&["--today", "2026-12-23", "days until christmas"]);
    assert!(out.contains("2 days") && out.contains("23 December 2026") && out.contains("Working"), "{out}");
    let out = ask(&["truth table for p and q"]);
    assert!(out.contains("│ p │ q │ p ∧ q │") && out.contains("true in 1 of 4 cases"), "{out}");
    let out = ask(&["steps of sqrt(x+3) = x-3"]);
    assert!(out.contains("This is no solution") && out.contains("x == 1 => 4 != 0"), "{out}");
}
/// The program opens nothing outside of the folder it was started in, whatever leads there.
#[test]
fn a_script_draws_what_has_a_value_only_at_numbers() {
    let (code, out, err) = script("fib", "fib[0]=0;fib[1]=1;fib[n_]:=fib[n]=fib[n-1]+fib[n-2];\nPlot[fib[Floor[x]],{x,0,5}]");
    assert!(code == 0 && out.contains("Graphics[") && out.contains("{5., 5.}"), "{err}");
}
#[test]
fn a_refuted_statement_says_so_first() {
    let o = Command::new(env!("CARGO_BIN_EXE_quod")).arg("(a+b)^2 = a^2 + b^2").output().unwrap();
    let o = String::from_utf8(o.stdout).unwrap();
    assert!(o.trim_start().starts_with("False. For a = 1"), "{o}");
}
#[test]
fn files_stay_in_their_folder() {
    let top = std::env::temp_dir().join(format!("quod-rights-{}", std::process::id()));
    let here = top.join("here");
    std::fs::create_dir_all(here.join("in")).unwrap();
    for (f, t) in [("secret.m", "\"secret\""), ("here/a.m", "\"open\""), ("here/in/b.m", "\"deep\"")] {
        std::fs::write(top.join(f), t).unwrap();
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink("../secret.m", here.join("link.m")).unwrap();
    let ask = |more: &[&str], q: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_quod")).args(more).arg(q).current_dir(&here).output().unwrap();
        String::from_utf8(o.stdout).unwrap() + &String::from_utf8(o.stderr).unwrap()
    };
    assert!(ask(&[], "Get[\"a.m\"]").contains("open") && ask(&[], "Get[\"in/../in/b.m\"]").contains("deep"));
    let secret = format!("Get[\"{}\"]", top.join("secret.m").display());
    for q in ["Get[\"../secret.m\"]", "Get[\"in/../../secret.m\"]", &secret].into_iter().chain(cfg!(unix).then_some("Get[\"link.m\"]")) {
        let out = ask(&[], q);
        assert!(!out.contains("\"secret\"") && out.contains("--allow-read"), "{q}: {out}");
        assert!(ask(&["--allow-read", ".."], q).contains("secret"), "{q}");
    }
    assert!(ask(&["--allow-read", "nowhere"], "1 + 1").contains("nowhere cannot be opened"));
    std::fs::remove_dir_all(&top).unwrap();
}
#[test]
fn help_for_a_name() {
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_quod")).args(args).output().unwrap();
        (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap() + &String::from_utf8(o.stderr).unwrap())
    };
    let (code, out) = run(&["help", "Simplify"]);
    assert!(code == 0 && out.starts_with("Simplify\n"), "{out}");
    let (code, out) = run(&["help", "Simplfy"]);
    assert!(code == 1 && out.contains("Simplify"), "{out}");
    assert!(run(&["help"]).1.contains("quod help Sort"));
}
