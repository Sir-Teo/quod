//! Makes a table from raw files by a recipe that stands beside it, so that a new edition is one command and nobody types
//! figures. A recipe is text with tabs:
//!
//! ```text
//! edition <tab> 2026-12
//! source  <tab> name <tab> licence <tab> date
//! source  <tab> name <tab> licence <tab> date <tab> Density
//! wide    <tab> path               a file whose first line names its columns
//! long    <tab> path <tab> 3 <tab> 0,1,2      one figure per line: the number of the column with the figure, and those that
//!                                  together say which; the first of them is the row
//! rows    <tab> Mercury,Venus      only these, in this order; without the line all, in the order of the file
//! key     <tab> name               only for wide files
//! names   <tab> symbol,=key        columns with other names; =key is the key itself in small letters
//! without <tab> he,in            names that are words of every sentence
//! column  <tab> Density:g/cm^3:density <tab> density_a|density_b     the first that has a figure
//! ```
//!
//! Paths count from the root of the repository. Of `5.4289+-0.0007` the figure is taken, and of `1.2e24` with an error the
//! power stays. Two figures for two forms (`2.26|3.51`) are none. A state behind a figure (`0.534@solid`) is dropped, a year (`68287487@2025`) stays.
use std::collections::HashMap;

/// A figure as tables have it.
fn figure(v: &str) -> String {
    if v.contains('|') {
        return String::new();
    }
    let (v, time) = v.split_once('@').map_or((v, ""), |(a, b)| (a, b));
    let v = v.split_once("+-").map_or(v.to_string(), |(a, b)| format!("{a}{}", b.find('e').map_or("", |k| &b[k..])));
    if !v.is_empty() && !time.is_empty() && time.bytes().all(|b| b.is_ascii_digit() || b == b'-') { format!("{v}@{time}") } else { v }
}
pub fn make(recipe: &str, read: &dyn Fn(&str) -> Result<String, String>) -> Result<String, String> {
    let mut head = String::new();
    let (mut only, mut key, mut names, mut without, mut columns): (Vec<String>, _, Vec<&str>, Vec<&str>, Vec<(&str, Vec<&str>)>) = (vec![], "", vec![], vec![], vec![]);
    let mut order: Vec<String> = vec![];
    let mut cells: HashMap<(String, String), String> = HashMap::new();
    let mut put = |row: &str, name: String, v: &str| {
        if !order.iter().any(|o| o == row) { order.push(row.into()); }
        if !v.is_empty() { cells.entry((row.into(), name)).or_insert(v.into()); }
    };
    for l in recipe.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        match f[..] {
            ["edition", _] | ["source", ..] => head += &format!("#{l}\n"),
            ["rows", v] => only = v.split(',').map(str::to_string).collect(),
            ["key", k] => key = k,
            ["names", v] => names = v.split(',').collect(),
            ["without", v] => without = v.split(',').collect(),
            ["column", what, from] => columns.push((what, from.split('|').collect())),
            ["wide", path] => {
                let text = read(path)?;
                let mut lines = text.lines();
                let top: Vec<&str> = lines.next().unwrap_or("").trim_start_matches('#').split('\t').collect();
                let at = top.iter().position(|c| *c == key).ok_or(format!("{path} has no column {key}; the line with the key stands before the file"))?;
                for r in lines.map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r| r.len() == top.len()) {
                    top.iter().zip(&r).for_each(|(c, v)| put(r[at], c.to_string(), v));
                }
            }
            ["long", path, value, by] => {
                let bad = |_| format!("the numbers of columns cannot be read: {l}");
                let value: usize = value.parse().map_err(bad)?;
                let by = by.split(',').map(str::parse).collect::<Result<Vec<usize>, _>>().map_err(bad)?;
                for l in read(path)?.lines().filter(|l| !l.starts_with('#')) {
                    let r: Vec<&str> = l.split('\t').collect();
                    if by.iter().chain([&value]).any(|k| *k >= r.len()) {
                        return Err(format!("{path} has a line that is too short: {l}"));
                    }
                    put(r[by[0]], by[1..].iter().map(|k| r[*k]).collect::<Vec<_>>().join("/"), r[value]);
                }
            }
            _ => return Err(format!("this line of the recipe cannot be read: {l}")),
        }
    }
    let mut out = head + "key\tnames\t" + &columns.iter().map(|c| c.0).collect::<Vec<_>>().join("\t") + "\n";
    for (_, from) in &columns {
        if let Some(c) = from.iter().find(|c| !cells.keys().any(|k| k.1 == **c)) {
            return Err(format!("no file has anything called {c}"));
        }
    }
    for r in if only.is_empty() { &order } else { &only } {
        if !order.contains(r) {
            return Err(format!("no file has a row {r}"));
        }
        let get = |c: &str| cells.get(&(r.clone(), c.to_string())).cloned().unwrap_or_default();
        let mut other: Vec<String> = vec![];
        for n in names.iter().map(|n| if *n == "=key" { r.clone() } else { get(n) }.to_lowercase()).filter(|n| !n.is_empty() && !without.contains(&n.as_str()) && (names.contains(&"=key") || *n != r.to_lowercase())) {
            if !other.contains(&n) { other.push(n); }
        }
        let v = columns.iter().map(|(_, from)| from.iter().map(|c| figure(&get(c))).find(|v| !v.is_empty()).unwrap_or_default());
        out += &format!("{r}\t{}\t{}\n", other.join(","), v.collect::<Vec<_>>().join("\t"));
    }
    crate::parse(&out).map(|_| ()).map_err(|e| format!("the recipe gives a table with a fault: {e}"))?;
    Ok(out)
}
