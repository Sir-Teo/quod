//! What each area and each crate costs the first download of the page: `quod-split` writes down whose the functions and
//! tables in it are, and here each of them is compressed by itself. Together they compress a little better than that.
use quod_area::flate::deflate;

/// Bytes on the way, bytes of code and of data, and whose they are; the largest first.
pub fn parts(costs: &str) -> Vec<(usize, usize, usize, String)> {
    let mut v: Vec<_> = costs.lines().filter_map(|l| {
        let mut p = l.split('\t');
        let (name, code, data, hex) = (p.next()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?);
        let bytes: Vec<u8> = (0..hex.len() / 2).filter_map(|k| u8::from_str_radix(hex.get(2 * k..2 * k + 2)?, 16).ok()).collect();
        Some((deflate(&bytes).len(), code, data, name.to_string()))
    }).collect();
    v.sort_by(|a, b| b.cmp(a));
    v
}
/// The table of it, and whether the whole stays within the limit; `core` is the first part as it is fetched.
pub fn report(costs: &str, core: &[u8], limit: usize) -> (String, bool) {
    let v = parts(costs);
    let row = |p: &(usize, usize, usize, String)| format!("{:9}{:9}{:9}  {}\n", p.0, p.1, p.2, p.3);
    let (areas, rest): (Vec<_>, Vec<_>) = v.iter().partition(|p| !p.3.starts_with("quod_") && !matches!(&p.3[..], "rust" | "several"));
    let sum = |v: &[&(usize, usize, usize, String)]| v.iter().map(|p| p.0).sum::<usize>();
    let whole = core.len();
    let mut t = format!("{:>9}{:>9}{:>9}  of the first download, compressed, code and data\n", "bytes", "code", "data");
    rest.iter().chain(&areas).for_each(|p| t += &row(p));
    t += &format!("{} areas together {}, {} on average; everything else {}\n", areas.len(), sum(&areas), sum(&areas) / areas.len().max(1), sum(&rest));
    t += &format!("the first download has {whole} bytes, and the limit is {limit}\n");
    (t, whole <= limit)
}
/// By so many bytes a part may grow between two joins without a word.
pub const GROWS: usize = 25_000;
/// The parts that are heavier than `sizes` allows, a sentence for each. `sizes` is what the last join left: part, bytes, and a
/// reason if somebody meant the part to grow. A part without a line is new and had 0 bytes.
pub fn grown(costs: &str, sizes: &str) -> Vec<String> {
    let lines = || sizes.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty());
    let mut bad: Vec<String> = lines().filter(|l| l.split('\t').nth(1).is_none_or(|n| n.parse::<usize>().is_err())).map(|l| format!("cannot be read: {l}")).collect();
    bad.extend(parts(costs).into_iter().filter_map(|(now, .., name)| {
        let line: Vec<&str> = lines().map(|l| l.split('\t').collect::<Vec<_>>()).find(|l| l[0] == name).unwrap_or_default();
        let old = line.get(1).and_then(|n| n.parse().ok()).unwrap_or(0);
        let meant = line.get(2).is_some_and(|r| !r.trim().is_empty());
        (now > old + GROWS && !meant).then(|| if line.is_empty() { format!("{name} is new and has {now} bytes") } else { format!("{name} had {old} bytes and has {now}") })
    }));
    bad
}
/// `scripts/sizes.tsv` as it is after a join: what each part has now, and no reasons, because they were for the growth before.
pub fn sizes(costs: &str) -> String {
    let mut v = parts(costs);
    v.sort_by(|a, b| a.3.cmp(&b.3));
    let head = format!("# What each crate and each area costs the first download, compressed, as the last join left it. A part that has grown by more\n# than {GROWS} bytes since then, or a new one above that, fails the build unless its line has a reason: docs/AREAS.md, \"What an area costs\"\n# part\tbytes\treason\n");
    head + &v.iter().map(|p| format!("{}\t{}\n", p.3, p.0)).collect::<String>()
}
#[test]
fn a_part_too_much_is_noticed() {
    let costs = "food\t2\t3\t0001020304\nquod_expr\t1\t0\tff\n";
    let (t, fits) = report(costs, &[7; 50], 20);
    assert!(!fits && t.contains("  food") && t.contains("1 areas together"), "{t}");
    assert!(report(costs, &[7; 50], 200).1);
}
#[test]
fn a_part_that_grows_is_noticed() {
    // Bytes that no compression makes smaller
    let part = |name: &str, n: usize| {
        let mut x = 1u32;
        format!("{name}\t{n}\t0\t{}\n", (0..n).map(|_| { x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); format!("{:02x}", x >> 24) }).collect::<String>())
    };
    let before = sizes(&(part("food", 3000) + &part("quod_ask", 40_000)));
    assert_eq!(before.lines().filter(|l| !l.starts_with('#')).count(), 2);
    let now = part("food", 4000) + &part("quod_ask", 66_000);
    let bad = grown(&now, &before);
    assert!(matches!(&bad[..], [m] if m.starts_with("quod_ask had 4") && m.contains("and has 6")), "{bad:?}");
    // With a reason in its line it may, and a new part as well
    let why = |t: &str| t.lines().map(|l| if l.starts_with("quod_ask") { format!("{l}\tstories\n") } else { format!("{l}\n") }).collect::<String>();
    assert_eq!(grown(&now, &why(&before)), Vec::<String>::new());
    let new = part("links", 26_000);
    assert!(matches!(&grown(&new, &before)[..], [m] if m.starts_with("links is new")));
    assert_eq!(grown(&new, &format!("{before}links\t0\tits table is asked for by everybody\n")), Vec::<String>::new());
    assert_eq!(grown(&part("links", 20_000), &before), Vec::<String>::new());
    assert_eq!(grown(&now, &sizes(&now)), Vec::<String>::new());
    assert_eq!(grown("", "food 3000\n"), ["cannot be read: food 3000"]);
}
