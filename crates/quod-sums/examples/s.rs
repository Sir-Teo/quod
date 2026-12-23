use quod_sums::sums::sum;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let p = |s: &str| quod_expr::parse(s).unwrap();
    for c in a.chunks(3) {
        let t = std::time::Instant::now();
        let o = sum(&p(&c[0]), &p("k"), &p(&c[1]), &p(&c[2]));
        println!("{} [{},{}] {:?}\n    {} {:?} | {} | {:?} {:?}", c[0], c[1], c[2], t.elapsed(), o.value.map_or("-".into(), |v| v.to_string()), o.status, o.reason, o.conditions, o.notes);
    }
}
