// Who has read what. Included by build.rs and by the tests.
//
// A line in `reviewed.tsv` of an area is `signature <tab> hash <tab> reader <tab> date`. The hash is over the text of that
// entry in the source and, if the entry has code, over all code of the crate outside the list. So a changed law sends one
// entry back to a reader, a changed function all entries with code, and a corrected figure in a table none. What it does
// not see is a change in a crate that the area uses.
//
// A reader that starts with `program:` is one: it compared the entry with other programs, and no person has read it. That is
// worth writing down, and it is no review.
use std::path::Path;

pub struct Read {
    pub area: String,
    pub sig: String,
    pub hash: String,
    /// "exact" in the list, machine numbers in the code: the reader should look there first.
    pub look: bool,
    /// Reader and date, if this very text was read.
    pub by: Option<(String, String)>,
}
impl Read {
    /// Has a person read it?
    pub fn signed(&self) -> bool {
        self.by.as_ref().is_some_and(|b| !b.0.starts_with("program:"))
    }
}
fn hash(parts: &[&str]) -> String {
    let h = parts.iter().flat_map(|p| p.bytes().chain([0])).fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!("{h:016x}")
}
/// The first text in quotes.
fn quoted(s: &str) -> Option<String> {
    let s = s.split_once('"')?.1;
    let mut end = 0;
    while s.as_bytes().get(end)? != &b'"' {
        end += if s.as_bytes()[end] == b'\\' { 2 } else { 1 };
    }
    Some(s[..end].replace("\\\"", "\""))
}
/// All entries with a claim of their own in the crate at `dir`; kinds and tables of facts have none.
pub fn read(dir: &Path) -> Vec<Read> {
    let mut files: Vec<_> = std::fs::read_dir(dir.join("src")).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "rs")).collect();
    files.sort();
    let (mut code, mut list): (String, Vec<(String, String)>) = Default::default();
    for f in files {
        let text = std::fs::read_to_string(f).unwrap();
        let (mut area, mut inside) = (String::new(), false);
        for l in text.lines().filter(|l| !l.trim_start().starts_with("//") && !l.trim().is_empty()) {
            if l.contains("Area::new(") {
                area = quoted(l).unwrap_or_default();
            }
            if l.starts_with("    Entry::") && !area.is_empty() {
                inside = true;
                list.push((area.clone(), String::new()));
            } else if !l.starts_with("     ") {
                inside = false;
            }
            let to = if inside { &mut list.last_mut().unwrap().1 } else { &mut code };
            to.push_str(l.trim());
            to.push('\n');
        }
    }
    let lines = std::fs::read_to_string(dir.join("reviewed.tsv")).unwrap_or_default();
    let done: Vec<Vec<&str>> = lines.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
    list.iter().filter_map(|(area, text)| {
        let made = text["Entry::".len()..].split(['(', ':', '<']).next()?;
        let coded = ["run", "search"].contains(&made);
        if !coded && !["means", "relation", "system"].contains(&made) {
            return None;
        }
        let sig = quoted(text)?;
        let hash = hash(&[text, if coded { &code } else { "" }]);
        let by = done.iter().find(|d| d.len() == 4 && d[0] == sig && d[1] == hash && !d[2].is_empty()).map(|d| (d[2].to_string(), d[3].to_string()));
        Some(Read { area: area.clone(), look: coded && text.contains("Exact") && code.contains("f64"), sig, hash, by })
    }).collect()
}
