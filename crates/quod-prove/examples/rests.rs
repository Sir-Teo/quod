//! Tries lines for `.rests(...)`: NAME, tab, formulas with ` && ` between them, tab, the line. Lines whose name begins with - are
//! formulas of a relation, which have no left side.
fn main() {
    for l in std::io::read_to_string(std::io::stdin()).expect("lines").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        let start = std::time::Instant::now();
        let relation = f[0].starts_with('-').then_some(&f[0][1..]);
        let r = quod_prove::rests::rests(relation, &f[1].split(" && ").collect::<Vec<_>>(), f[2]);
        let time = start.elapsed().as_millis();
        match r {
            Ok(r) => { println!("ok {time:>5} ms  {}: {} steps, {} characters; {}  {:?} {:?}", f[0], r.file.steps, r.file.text.len(), r.says.iter().map(|c| c.say()).collect::<Vec<_>>().join(" and "), r.constants, r.given.iter().filter(|g| g.kind == "condition").map(|g| &g.name).collect::<Vec<_>>()); if let Some(d) = std::env::args().nth(1) { std::fs::write(format!("{d}/{}.proof", f[0].trim_start_matches('-')), &r.file.text).expect("a file"); } }
            Err(e) => println!("XX {time:>5} ms  {}: {e}", f[0]),
        }
    }
}
