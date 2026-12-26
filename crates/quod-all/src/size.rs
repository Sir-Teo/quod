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
/// The table of it, and whether the whole stays within the limit.
pub fn report(costs: &str, core: &[u8], limit: usize) -> (String, bool) {
    let v = parts(costs);
    let row = |p: &(usize, usize, usize, String)| format!("{:9}{:9}{:9}  {}\n", p.0, p.1, p.2, p.3);
    let (areas, rest): (Vec<_>, Vec<_>) = v.iter().partition(|p| !p.3.starts_with("quod_") && !matches!(&p.3[..], "rust" | "several"));
    let sum = |v: &[&(usize, usize, usize, String)]| v.iter().map(|p| p.0).sum::<usize>();
    let whole = deflate(core).len();
    let mut t = format!("{:>9}{:>9}{:>9}  of the first download, compressed, code and data\n", "bytes", "code", "data");
    rest.iter().chain(&areas).for_each(|p| t += &row(p));
    t += &format!("{} areas together {}, {} on average; everything else {}\n", areas.len(), sum(&areas), sum(&areas) / areas.len().max(1), sum(&rest));
    t += &format!("the first download has {whole} bytes, and the limit is {limit}\n");
    (t, whole <= limit)
}
#[test]
fn a_part_too_much_is_noticed() {
    let costs = "food\t2\t3\t0001020304\nquod_expr\t1\t0\tff\n";
    let (t, fits) = report(costs, &[7; 5000], 20);
    assert!(!fits && t.contains("  food") && t.contains("1 areas together"), "{t}");
    assert!(report(costs, &[7; 5000], 200).1);
}
