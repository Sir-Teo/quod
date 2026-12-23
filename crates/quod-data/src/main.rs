//! `quod-data make`, `check` and `pack` for the tables of the areas. Run it in the root of the repository.
#![forbid(unsafe_code)]
use std::path::{Path, PathBuf};

fn read(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}
fn write(p: PathBuf, b: &[u8]) -> Result<(), String> {
    if std::fs::read(&p).is_ok_and(|old| old == b) {
        println!("{}: as it was", p.display());
        return Ok(());
    }
    println!("{}: {} bytes", p.display(), b.len());
    std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))
}
fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let files: Vec<PathBuf> = a.iter().skip(1).map(PathBuf::from).collect();
    for f in &files {
        match a[0].as_str() {
            "make" => write(f.with_extension("tsv"), quod_data::make::make(&read(f)?, &|p| read(Path::new(p)))?.as_bytes())?,
            "check" => {
                let t = read(f)?;
                let s = quod_data::parse(&t).map_err(|e| format!("{}: {e}", f.display()))?;
                println!("{}: {} rows, edition {}", f.display(), s.rows.len(), if s.edition.is_empty() { "not said" } else { s.edition });
                for (k, c) in s.columns.iter().enumerate() {
                    let empty = s.rows.iter().filter(|r| r[k + 2].is_empty()).count();
                    println!("    {:<24} {:>5} without a figure, from {}", c.0, empty, s.sources[s.from[k]].name);
                }
            }
            "pack" => {
                let t = read(f)?;
                quod_data::parse(&t).map_err(|e| format!("{}: {e}", f.display()))?;
                write(f.with_extension("pack"), &quod_data::pack(&t))?;
            }
            _ => return Err("make <recipe>, check <table> or pack <table>".into()),
        }
    }
    if files.is_empty() { Err("make <recipe>, check <table> or pack <table>".into()) } else { Ok(()) }
}
