//! Works out what the areas have, so that no start of the program has to: see `quod_host::index`. An area that does not fit
//! gives no index. Then the program puts its areas together when it starts, and says which one was left out and why.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let index = quod_host::index::make(quod_areas::AREAS, quod_areas::REVIEWED).unwrap_or_else(|b| {
        println!("cargo:warning={}: {}", b.area, b.text);
        vec![]
    });
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("index"), index).unwrap();
}
