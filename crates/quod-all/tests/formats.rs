//! Files from strangers: whatever stands in them, the answer is a value or a sentence, and neither time nor room beyond what
//! a page has. The damaged files are made from sound ones by a machine, the same ones in every run.
use quod_all::door;
use quod_area::flate;
use quod_ask::Context;
use quod_expr::Expr;
use quod_host::page::limits;
use std::time::{Duration, Instant};

/// Numbers without a pattern, after Marsaglia.
struct Dice(u64);
impl Dice {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}
fn bytes(b: &[u8]) -> Expr {
    Expr::call("ByteArray", vec![Expr::ints(b.iter().map(|b| *b as i64).collect())])
}
/// What a page would get, and how long it took.
fn ask(e: &Expr) -> (Result<Expr, String>, Duration) {
    let (mut k, now) = (quod_all::shared().kernel(), Instant::now());
    let r = k.answer(e, limits(100_000_000));
    (r.value().cloned().map_err(|e| e.text.clone()), now.elapsed())
}
fn made(t: &str) -> Vec<u8> {
    let (r, _) = ask(&Expr::call("Normal", vec![quod_expr::parse(t).unwrap()]));
    let r = r.unwrap_or_else(|m| panic!("{t}: {m}"));
    (0..r.len()).map(|k| r.at(k).unwrap().as_i64().unwrap() as u8).collect()
}
fn import(b: &[u8], format: &str) -> Expr {
    Expr::call("ImportByteArray", vec![bytes(b), quod_expr::parse(format).unwrap()])
}
#[test]
fn damaged_files_are_refused_or_read_and_never_cost_more_than_a_page() {
    let table = "{{\"name\", \"n\", \"when\"}, {\"Ann\", 1, DateObject[{2024, 2, 29}]}, {\"é, \\\"b\\\"\", 2.5, DateObject[{1999, 12, 31}]}, {\"\", -3, \"\"}}";
    let sound: Vec<(Vec<u8>, &str)> = vec![
        (made(&format!("ExportByteArray[{table}, \"XLSX\"]")), "{\"XLSX\", \"Tabular\"}"),
        (made(&format!("ExportByteArray[{table}, \"XLSX\"]")), "\"XLSX\""),
        (made("ExportByteArray[{\"a.txt\" -> \"hello hello hello hello\", \"b\" -> \"x\"}, \"ZIP\"]"), "{\"ZIP\", \"a.txt\"}"),
        (made("ExportByteArray[\"hello hello hello hello hello\", \"GZIP\"]"), "Automatic"),
        (made("ExportByteArray[Table[Mod[7 j k, 256], {j, 9}, {k, 9}], \"PNG\"]"), "{\"PNG\", \"Data\"}"),
        (made("ExportByteArray[Table[Mod[7 j k, 256], {j, 9}, {k, 9}], \"BMP\"]"), "{\"BMP\", \"Data\"}"),
        (made("ExportByteArray[{\"SampleRate\" -> 8000, \"Data\" -> {Table[Sin[k/3.], {k, 60}]}}, \"WAV\"]"), "{\"WAV\", \"Data\"}"),
        (made(&format!("ExportByteArray[{table}, \"CSV\"]")), "{\"CSV\", \"Tabular\"}"),
        (b"[{\"a\": 1, \"b\": \"\\u00e9\"}, {\"a\": -2.5e3, \"b\": null}]".to_vec(), "{\"JSON\", \"Tabular\"}"),
        (b"{\"a\": [1, 2.5, {\"c\": [true, null]}], \"b\": \"x\\n\"}".to_vec(), "\"RawJSON\""),
        (b"<?xml version=\"1.0\"?><a x=\"1\"><b>t &amp; u</b><![CDATA[<c>]]><!-- d --></a>".to_vec(), "\"XML\""),
        (b"| a | b |\n|---|--:|\n| 1 | 2 |\n| x | 3.5 |\n".to_vec(), "Automatic"),
    ];
    let mut dice = Dice(20_241_224);
    let (mut read, mut refused, mut slowest) = (0, 0, Duration::ZERO);
    for (b, f) in &sound {
        assert!(ask(&import(b, f)).0.is_ok(), "{f}: {:?}", ask(&import(b, f)).0);
        for _ in 0..300 {
            let mut d = b.clone();
            for _ in 0..1 + dice.next(4) {
                let (k, n) = (dice.next(d.len()), d.len());
                match dice.next(6) {
                    _ if n < 2 => {}
                    0 => d[k] = dice.next(256) as u8,
                    1 => d[k] ^= 1 << dice.next(8),
                    2 => d.truncate(k),
                    3 => _ = d.remove(k),
                    // Sizes that are as large as they can be
                    4 => d[k..(k + 4).min(n)].fill(255),
                    _ => { let part = d[k..(k + 9).min(n)].to_vec(); d.splice(k..k, part); }
                }
            }
            let (r, t) = ask(&import(&d, f));
            match r { Ok(_) => read += 1, Err(m) => { refused += 1; assert!(!m.is_empty()) } }
            slowest = slowest.max(t);
        }
    }
    println!("{read} read, {refused} refused, slowest {slowest:?}");
    assert!(refused > read / 4 && slowest < Duration::from_secs(5), "{read} read, {refused} refused, slowest {slowest:?}");
}
#[test]
fn data_that_grows_without_end_stops() {
    let nothing = vec![0u8; 80 << 20];
    let bomb = flate::deflate(&nothing);
    assert!(bomb.len() < 1 << 20);
    let gz = [&[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255], &bomb[..], &[0; 8]].concat();
    let deep = |open: &str, n: usize| open.repeat(n);
    let all = [
        ("an archive of nothing", import(&gz, "\"GZIP\"")),
        ("brackets", Expr::call("ImportString", vec![Expr::str(deep("[", 1_000_000)), Expr::str("JSON")])),
        ("objects", Expr::call("ImportString", vec![Expr::str(deep("{\"a\":", 200_000)), Expr::str("JSON")])),
        ("elements", Expr::call("ImportString", vec![Expr::str(deep("<a>", 300_000)), Expr::str("XML")])),
        ("entities", Expr::call("ImportString", vec![Expr::str("<!DOCTYPE a [<!ENTITY b \"bbbbbbbb\"><!ENTITY c \"&b;&b;&b;\">]><a>&c;</a>"), Expr::str("XML")])),
        ("an open quote", Expr::call("SemanticImportString", vec![Expr::str(format!("a,b\n\"{}", "1,2\n".repeat(500_000)))])),
        ("a wide row", Expr::call("SemanticImportString", vec![Expr::str(format!("a{}\n1{}", ",b".repeat(300_000), ",2".repeat(300_000)))])),
    ];
    for (name, e) in all {
        let (r, t) = ask(&e);
        let m = r.expect_err(name);
        println!("{name}: {m} {t:?}");
        assert!(t < Duration::from_secs(5), "{name}: {t:?}");
    }
}
/// What is pasted belongs to a table only if it is one.
#[test]
fn texts_that_are_no_table_are_left_alone() {
    let reader = &quod_all::shared().reader;
    for t in ["x = 1, y = 2\nx + y", "1.234,5\n6.789,1", "1,2,3\n4,5,6\n= 7", "{1, 2}\n{3, 4}", "(1, 2)\n(3, 4)", "I bought apples, pears\nand bread, milk", "2x + 3 = 7\n2x = 4\nx = 2", "3\n5\n8", "[1, 2, 3]", "[[1, 2], [3, 4]]", "derivative of x^2,\nplease", "1,234\n5,678", "f[x_] := x^2\nf[3]", "hello, world"] {
        assert!(reader.pasted(t).is_none(), "{t:?} is taken for a table: {}", reader.pasted(t).unwrap().expr);
    }
    // A line that means nothing beside a table is said to be so
    let p = door::open(quod_all::shared(), "paint it blue\na,b\n1,2", &Context::default(), &mut quod_all::shared().kernel()).0.page;
    assert!(p.problem.is_some_and(|p| p.message.contains("does not say what to do")));
}
