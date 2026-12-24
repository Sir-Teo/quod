//! Writes data/cities.marks anew, after the table of cities was changed: cargo run -p quod-facts --example marks
fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/cities.marks");
    let marks = quod_data::marks(&quod_facts::city_names());
    std::fs::write(path, &marks).expect("the folder of the tables");
    println!("{} bytes", marks.len());
}
