//! The list of areas is the list of dependencies in Cargo.toml, and who has read them stands in each area.
include!("review.rs");
fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml\ncargo:rerun-if-changed=review.rs\ncargo:rerun-if-changed=../quod-area");
    let toml = std::fs::read_to_string("Cargo.toml").unwrap();
    let mut v: Vec<&str> = toml.lines().filter_map(|l| l.strip_prefix("area-")?.split([' ', '.', '=']).next()).collect();
    v.sort();
    v.dedup();
    let list: String = v.iter().map(|n| format!("&area_{}::AREA, ", n.replace('-', "_"))).collect();
    // For the browser: see `Area::later`
    let each: String = v.iter().map(|n| n.replace('-', "_")).map(|n| format!("    pub use area_{n}::AREA as {};\n    pub fn {n}<const K: usize>() -> &'static quod_area::Entry {{\n        const {{ &{{ area_{n}::AREA.entries[K] }} }}\n    }}\n", n.to_uppercase())).collect();
    let mut all = read(Path::new("../quod-area"));
    for n in &v {
        // The folder and not reviewed.tsv in it: a file that is not there yet would have this built at every command
        println!("cargo:rerun-if-changed=../../areas/{n}");
        all.extend(read(&Path::new("../../areas").join(n)));
    }
    let (mut done, mut due) = (String::new(), String::new());
    for r in &all {
        match &r.by {
            Some((who, date)) if r.signed() => done += &format!("{}\t{}\t{who}\t{date}\n", r.area, r.sig),
            by => {
                let seen = by.as_ref().map(|b| format!("{}, {}, and no person has read it yet", b.0, b.1));
                let hint: Vec<String> = seen.into_iter().chain(r.look.then(|| "exact, but there are machine numbers in the code".into())).collect();
                due += &format!("{}\t{}\t{}\t{}\n", r.area, r.sig, r.hash, hint.join("; "))
            }
        }
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::write(out.join("areas.rs"), format!("pub const AREAS: &[&quod_area::Area] = &[{list}];\n/// Every area, and a function for its entry with the number `K`.\npub mod each {{\n{each}}}\n/// Which person has read which entry as it is now.\npub const REVIEWED: &str = {done:?};\n/// What no person has read as it is now: area, signature, hash, hint.\npub const DUE: &str = {due:?};\n")).unwrap();
}
