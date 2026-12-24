use quod_data::{make::make, pack, parse, unpack, Packed};

const TABLE: &str = "#edition\t2026-12\n#source\tA\tCC0\t2026\n#source\tB\tfree\t2025\tSize\nkey\tnames\tAge:Integer:age\tSize:m:size,length\nx\tex\t3\t2.5@2024\ny\t\t\t1e3\n";
#[test]
fn a_table_keeps_sources_and_times() {
    let s = parse(TABLE).unwrap();
    assert_eq!((s.edition, s.rows.len(), &s.from[..]), ("2026-12", 2, &[0, 1][..]));
    assert_eq!((s.rows[0][3], s.times[&(0, 1)], s.times.len()), ("2.5", "2024", 1));
}
#[test]
fn faults_are_named() {
    for (from, to, what) in [("#source\tA\tCC0\t2026\n", "", "names its columns"), ("\tSize\nkey", "\tWeight\nkey", "Weight"), ("y\t\t\t1e3", "x\t\t\t1e3", "twice"), ("y\t\t\t1e3", "y\t\t1e3", "3 fields"), ("Age:Integer:age", "Age", "Age"),
        ("2.5@2024", "2.5@", "time"), ("CC0", "", "licence"), ("#edition", "#date", "cannot be read")] {
        assert!(TABLE.contains(from));
        let e = parse(&TABLE.replacen(from, to, 1)).err().unwrap_or_default();
        assert!(e.contains(what), "{to:?}: {e}");
    }
}
#[test]
fn packed_and_back() {
    let rows: String = (0..5000).map(|k| format!("row {k}\tNumber {k}|n{k}\t{}\n", k * k)).collect();
    let long = format!("#source\tA\tCC0\t2026\nkey\tnames\tSquare:Integer:square\n{rows}");
    for t in [TABLE, TABLE.trim_end(), &long] {
        assert_eq!(unpack(&pack(t).unwrap()).unwrap(), t);
    }
    assert!(pack("").is_err() && pack(&rows).is_err());
    let p = pack(&long).unwrap();
    assert!(p.len() * 5 < long.len() * 3, "{} {}", p.len(), long.len());
    assert!(unpack(&p[..p.len() / 2]).is_err() && unpack(b"other").is_err() && unpack(&[]).is_err());
    (0..200).for_each(|k| drop(unpack(&p[..k])));
    // The names are known before the rows are unpacked, and few others are taken for one
    let p = Packed::new(&p).unwrap();
    assert!(p.head.ends_with(":square") && (0..5000).all(|k| p.may_have(&format!("row {k}")) && p.may_have(&format!("number {k}")) && p.may_have(&format!("n{k}"))));
    let wrong = (0..20_000).filter(|k| p.may_have(&format!("word {k}"))).count();
    assert!(wrong < 100, "{wrong}");
}
#[test]
fn a_recipe_makes_a_table() {
    let read = |p: &str| match p {
        "w" => Ok("#n\tsym\ta\tb\nIron\tFe\t\t7.8@solid\nGold\tAu\t19.3+-0.1\t19\n".to_string()),
        "l" => Ok("Iron\tmass\tq\t3.3+-0.2e24\nGold\tmass\tq\t5@2020\nGold\tform\tq\t1|2\n".to_string()),
        _ => Err("no such file".to_string()),
    };
    let r = "edition\t1\nsource\tS\tCC0\t2026\nkey\tn\nnames\tsym\nwide\tw\nlong\tl\t3\t0,1,2\ncolumn\tDensity:g/cm^3:density\ta|b\ncolumn\tMass:kg:mass\tform/q|mass/q\nwithout\tau\n";
    assert_eq!(make(r, &read).unwrap(), "#edition\t1\n#source\tS\tCC0\t2026\nkey\tnames\tDensity:g/cm^3:density\tMass:kg:mass\nIron\tfe\t7.8\t3.3e24\nGold\t\t19.3\t5@2020\n");
    assert!(make(&r.replace("a|b", "a|c"), &read).unwrap_err().contains('c'));
    assert!(make(&(r.to_string() + "rows\tTin\n"), &read).unwrap_err().contains("Tin"));
}
/// As the browser has it: the columns and the marks are there, and the rows come when somebody wants one.
#[test]
fn a_table_that_is_fetched() {
    use quod_area::{pack::head, Pack};
    let all: &'static [u8] = Vec::leak(pack(TABLE).unwrap());
    let p: &'static Pack = Box::leak(Box::new(Pack::new("quod-data", "t.pack", 1, &all[..head(all)], Some(all))));
    let (one, whole) = (Packed::later(p).unwrap(), Packed::new(all).unwrap());
    assert!(one.head == whole.head && one.may_have("ex") && one.rows().unwrap() == whole.rows().unwrap());
    assert!(head(b"another file") == 0 && Packed::new(p.head).is_err());
}
