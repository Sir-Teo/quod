//! The files in `proof/`, the counting of section 11, and files made to break the program
use quod_proof::{check, Limits, Reason};
use std::path::{Path, PathBuf};

fn files(folder: &str) -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../proof").join(folder);
    let mut all: Vec<_> = std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()).collect();
    all.retain(|f| f.extension().is_some_and(|e| e == "proof"));
    all.sort();
    assert!(all.len() >= 9, "files are missing");
    all
}

fn said(text: impl AsRef<[u8]>) -> String {
    match check(text, &Limits::default()) {
        Ok(shown) => shown.iter().map(|s| s.to_string()).collect::<Vec<_>>().join("\n"),
        Err(fault) => fault.to_string(),
    }
}

fn read(path: &Path) -> String { std::fs::read_to_string(path).unwrap() }

#[test]
fn good_files_are_said_back_letter_by_letter() {
    for file in files("good").into_iter().chain(files("told")) {
        assert_eq!(said(read(&file)), read(&file.with_extension("said")), "{}", file.display());
    }
}

#[test]
fn false_files_are_refused_in_the_right_line_for_the_right_reason() {
    for file in files("false") {
        let text = String::from_utf8_lossy(&std::fs::read(&file).unwrap()).into_owned();
        let remark = text.lines().find_map(|l| l.split_once("REFUSED in line ")).expect("a remark says what is wrong").1;
        let wanted = remark.split('.').next().unwrap();
        let answer = said(std::fs::read(&file).unwrap());
        assert!(answer.starts_with(&format!("REFUSED in line {wanted} ")), "{}: {answer}", file.display());
    }
}

/// The table in section 11: with one less of either, the file is refused
#[test]
fn work_and_units_are_counted_as_the_text_says() {
    let text = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../proof/FORMAT.md"));
    let mut seen = 0;
    for row in text.lines().filter(|l| l.starts_with("| ")) {
        let cells: Vec<String> = row.split('|').map(|c| c.trim().replace(',', "")).collect();
        for three in cells.windows(3) {
            let (Ok(work), Ok(units)) = (three[1].parse::<u64>(), three[2].parse::<u64>()) else { continue };
            let Some(file) = files("good").into_iter().find(|f| f.file_stem().is_some_and(|n| *n == *three[0])) else { continue };
            let (text, all) = (read(&file), Limits::default());
            assert!(check(&text, &Limits { work, units, ..all.clone() }).is_ok(), "{}", three[0]);
            for less in [Limits { work: work - 1, ..all.clone() }, Limits { units: units - 1, ..all }] {
                assert_eq!(check(&text, &less).unwrap_err().reason, Reason::Limit, "{}", three[0]);
            }
            seen += 1;
        }
    }
    assert_eq!(seen, files("good").len());
}

/// What the statement of a file with these lines is, or its refusal
fn lines(lines: &str) -> String { said(format!("quod proof 1\n{lines}\nend\n")) }

#[test]
fn letters_are_never_caught() {
    // Putting y into fun y (x + y) must not make y + y of it
    let caught = lines("letter x\nletter y\na1b rf (fun x (fun y (+ x y)))\na2b rf ((fun x (fun y (+ x y))) y)\nshow a2b");
    assert!(caught.starts_with("PROVED  (x -> y + x) = (x -> y + x)\nANY     y: number\n"), "{caught}");
    // The same through a function that is put in and applied inside
    let inner = lines("letter x\nletter y\nletter f (-> num (-> num num))\na1b rf ((fun f (fun y (f y))) (fun x (fun y (* x y))))\nshow a1b");
    assert!(inner.starts_with("PROVED  (x -> y -> x * y) = "), "{inner}");
    // From (all x (all y (x = 2 y))) with y and then x comes y = 2 x
    let swapped = lines("letter x\nletter y\nletter z\na1b as (all x (all y (= x (* 2 y))))\na2b sp a1b y\na3b sp a2b x\nshow a3b");
    assert!(swapped.contains("THEN    y = 2 * x\n"), "{swapped}");
}

#[test]
fn a_supposition_is_kept_until_it_is_taken_away() {
    let kept = lines("letter p bool\nletter q bool\na1b as p\na2b as q\na3b im q a1b\nshow a3b");
    assert!(kept.contains("IF      p\nTHEN    if q then p\n"), "{kept}");
    let both = lines("letter p bool\nletter q bool\na1b as p\na2b im p a1b\nshow a2b");
    assert!(both.contains("PROVED  if p then p\n"), "{both}");
}

/// Whatever stands in a file, the program answers. The deepest things that the format allows, one after the other
#[test]
fn deep_and_wide_files_get_an_answer() {
    let nested = |open: &str, middle: &str, close: &str, n: usize| format!("{}{middle}{}", open.repeat(n), close.repeat(n));
    for n in [1_990, 1_999, 2_000, 2_001, 5_000] {
        for e in [nested("(+ 1 ", "x", ")", n), nested("(inv ", "x", ")", n), nested("(f ", "x", ")", n), nested("(g (fun x ", "x", "))", n / 2)] {
            let answer = lines(&format!("letter x\nletter f (-> num num)\nletter g (-> (-> num num) num)\na1b rf {e}\na2b ri {e} {e}\na3b as (= x {e})\na4b ge x a2b\nshow a2b\nshow a3b"));
            assert!(answer.starts_with("REFUSED") || answer.starts_with("PROVED"), "{answer}");
        }
        for e in [nested("(=> p ", "p", ")", n), nested("(~ ", "p", ")", n), nested("(| p ", "p", ")", n), nested("(all q (h ", "p", "))", n / 2)] {
            let answer = lines(&format!("letter p bool\nletter q bool\nletter h (-> bool bool)\na1b as {e}\nshow a1b"));
            assert!(answer.starts_with("REFUSED") || answer.starts_with("IF"), "{answer}");
        }
    }
}

/// Putting in that leads to putting in, three times and each time deep inside
#[test]
fn deep_functions_in_deep_functions() {
    let deep = |inner: &str, n: usize| format!("{}{inner}{}", "(+ 1 ".repeat(n), ")".repeat(n));
    let outer = deep(&format!("(g (fun x {}))", deep("(* x x)", 990)), 990);
    let file = format!("letter x\nletter f (-> num num)\nletter g (-> (-> num num) num)\na1b rf ((fun g {outer}) (fun f {}))\nshow a1b", deep("(f 1)", 1_985));
    assert!(lines(&file).starts_with("REFUSED in line 5: LIMIT"));
}

/// Functions that are put into functions many times over: each line applies the one before to itself
#[test]
fn functions_put_into_functions_end() {
    let mut text = String::from("letter x\nletter f (-> num num)\nletter g (-> num num)\nlet t0b (fun f (fun x (f (f x))))\n");
    for n in 1..40 {
        text += &format!("let t{n}b (fun f (t{0}b (t{0}b f)))\n", n - 1);
    }
    let answer = lines(&(text + "a1b rf (t9b g x)\nshow a1b"));
    assert!(answer.starts_with("REFUSED") || answer.starts_with("NO ANSWER"), "{answer}");
}

#[test]
fn giving_up_is_no_refusal() {
    let text = read(&files("good")[0]);
    let fault = check(&text, &Limits { own: 10, ..Limits::default() }).unwrap_err();
    assert_eq!(fault.reason, Reason::Stopped);
    assert!(fault.to_string().starts_with("NO ANSWER"));
}

/// Another checker's reader could count otherwise: any bytes at all are a file
#[test]
fn bytes_that_are_no_text() {
    assert!(said([]).starts_with("REFUSED in line 1: FIRST"));
    assert!(said(b"quod proof 1\n\xff\xfe\nend").starts_with("REFUSED in line 2: SIGN"));
    assert!(said(b"quod proof 1").starts_with("REFUSED in line 1: END"));
    assert!(said(b"quod proof 1\n\n\n").starts_with("REFUSED in line 3: END"));
    assert!(said(vec![b' '; 4_000_001]).starts_with("REFUSED in line 1: LIMIT"));
}
