//! `quod-data make`, `check` and `pack` for the tables of the areas, and `packs <folder> <crate>...`, which puts what these
//! crates call a pack beside the page. Run it in the root of the repository.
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
/// What belongs to an older version goes, so that the folder has what this version asks for and nothing else.
fn packs(to: &Path, from: &[PathBuf]) -> Result<(), String> {
    let all = quod_area::pack::find(from)?;
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for old in std::fs::read_dir(to).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "pack")) {
        if !all.iter().any(|(n, _)| old.file_stem().is_some_and(|s| s == n.as_str())) {
            std::fs::remove_file(&old).map_err(|e| format!("{}: {e}", old.display()))?;
        }
    }
    // What every subject may need is kept for the time without a connection before anybody asks for it: see web/sw.js
    let kept: String = all.iter().filter(|(n, _)| n.starts_with("quod-prove-")).map(|(n, _)| format!("{n}.pack\n")).collect();
    write(to.join("kept.txt"), kept.as_bytes())?;
    all.iter().try_for_each(|(n, b)| write(to.join(format!("{n}.pack")), b))
}
fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let files: Vec<PathBuf> = a.iter().skip(1).map(PathBuf::from).collect();
    if let ("packs", [to, from @ ..]) = (a.first().map_or("", String::as_str), &files[..]) {
        return packs(to, from);
    }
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
                write(f.with_extension("pack"), &quod_data::pack(&t).map_err(|e| format!("{}: {e}", f.display()))?)?;
            }
            _ => return Err("make <recipe>, check <table> or pack <table>".into()),
        }
    }
    if files.is_empty() { Err("make <recipe>, check <table> or pack <table>".into()) } else { Ok(()) }
}
