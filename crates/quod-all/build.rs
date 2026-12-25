//! Works out what the areas have, so that no start of the program has to: see `quod_host::index`. An area that does not fit
//! gives no index. Then the program puts its areas together when it starts, and says which one was left out and why.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let index = quod_host::index::make(quod_areas::AREAS, quod_areas::REVIEWED).map(|b| {
        let index = quod_host::index::Index::new(Vec::leak(b)).unwrap();
        let small = quod_host::index::packed(&index);
        assert!(quod_host::index::Index::open(&small) == Some(index), "the packed index is another one");
        small
    }).unwrap_or_else(|b| {
        println!("cargo:warning={}: {}", b.area, b.text);
        vec![]
    });
    // The areas as the browser gets them, with a function for each entry
    let later: String = quod_areas::AREAS.iter().map(|a| {
        let n = a.name.replace('-', "_");
        let each: String = (0..a.count()).map(|k| format!("each::{n}::<{k}>, ")).collect();
        format!("    &Area::later(&each::{}, &[{each}]),\n", n.to_uppercase())
    }).collect();
    let out = std::env::var("OUT_DIR").unwrap();
    let out = std::path::Path::new(&out);
    std::fs::write(out.join("later.rs"), format!("&[\n{later}]")).unwrap();
    std::fs::write(out.join("index"), index).unwrap();
}
