//! Tables that lie beside the program for the browser. Whoever opens the page waits until the program is there, so what
//! few questions need is not in it:
//!
//! ```text
//! static FIGURES: Pack = pack!("figures.txt");       // the one line
//! FIGURES.text()                                     // the whole file, wherever it is
//! ```
//!
//! The terminal program has all of them inside. In the browser the first question that reads one waits for it, the page
//! keeps it for the time without a connection, and a notebook that used it has it inside when it is saved. A pack is called
//! by a number made of its content, so a page never meets a table that belongs to another version of the program.
use crate::flate;
use std::sync::OnceLock;

/// "quod-data 4", as quod-data packs tables of facts, or 2 in an older one.
const TABLE: &[u8] = b"quod-data 4\n";
/// A file, made by [`pack!`](crate::pack).
pub struct Pack {
    crate_name: &'static str,
    file: &'static str,
    mark: u64,
    /// What a program has to know of a packed table of facts before anybody asks for a row. Empty for other files.
    pub head: &'static [u8],
    inside: Option<&'static [u8]>,
    come: OnceLock<&'static [u8]>,
}
/// Where a pack comes from that is not inside, by its name: the bytes of [`Pack::made`].
static FETCH: OnceLock<fn(&str) -> Vec<u8>> = OnceLock::new();
/// The host says once how it gets a pack.
pub fn set_fetch(f: fn(&str) -> Vec<u8>) {
    _ = FETCH.set(f);
}
impl Pack {
    #[doc(hidden)]
    pub const fn new(crate_name: &'static str, file: &'static str, mark: u64, head: &'static [u8], inside: Option<&'static [u8]>) -> Pack {
        Pack { crate_name, file, mark, head, inside, come: OnceLock::new() }
    }
    /// What the file is called that the page fetches.
    pub fn name(&self) -> String {
        name(self.crate_name, self.file, self.mark)
    }
    pub fn bytes(&self) -> &'static [u8] {
        self.inside.unwrap_or_else(|| self.come.get_or_init(|| {
            let name = self.name();
            let b = FETCH.get().map_or(vec![], |f| f(&name));
            Vec::leak(opened(&b).filter(|b| mark(b) == self.mark).unwrap_or_else(|| panic!("the table {name} is not here")))
        }))
    }
    /// The same for a file of text. It looks at all of it, so keep what you make of it.
    pub fn text(&self) -> &'static str {
        std::str::from_utf8(self.bytes()).expect("a table that is no text")
    }
}
fn name(crate_name: &str, file: &str, mark: u64) -> String {
    let file = file.rsplit('/').next().unwrap_or(file);
    format!("{crate_name}-{}-{mark:016x}", file.split('.').next().unwrap_or(file))
}
/// The file that lies beside the page: the length, and the content compressed.
pub fn made(b: &[u8]) -> Vec<u8> {
    [&(b.len() as u32).to_le_bytes()[..], &flate::deflate(b)].concat()
}
fn opened(b: &[u8]) -> Option<Vec<u8>> {
    let (n, b) = b.split_first_chunk::<4>()?;
    flate::inflate(b, u32::from_le_bytes(*n) as usize).ok()
}
/// A number made of the content, worked out while the program is built.
pub const fn mark(b: &[u8]) -> u64 {
    let (mut h, mut k) = (0xcbf2_9ce4_8422_2325u64 ^ b.len() as u64, 0);
    while k < b.len() {
        let mut x = 0;
        let mut j = 0;
        while j < 8 && k < b.len() {
            x = x << 8 | b[k] as u64;
            j += 1;
            k += 1;
        }
        h = (h ^ x).wrapping_mul(0x100_0000_01b3);
        h ^= h >> 29;
    }
    h
}
/// How much of a packed table of facts is its head, with the numbers in front of it and the marks behind it.
pub const fn head(b: &[u8]) -> usize {
    let n = TABLE.len();
    let mut k = 0;
    while k < n {
        if b.len() < n + 12 || b[k] != TABLE[k] && !(k == n - 2 && b[k] == b'2') {
            return 0;
        }
        k += 1;
    }
    n + 12 + number(b, n + 4) + number(b, n + 8)
}
const fn number(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize
}
pub const fn first<const N: usize>(b: &[u8]) -> [u8; N] {
    let (mut v, mut k) = ([0; N], 0);
    while k < N {
        v[k] = b[k];
        k += 1;
    }
    v
}
/// "This table is a pack": `static FIGURES: Pack = pack!("figures.txt");`. The path counts from the file it stands in, and
/// `scripts/build-web.sh` finds it by this line, so the path is written out. See [`Pack`](crate::pack::Pack).
///
/// The compiler needs half a minute for the number of four million bytes. For such a file it is written behind the name,
/// `pack!("figures.txt", 0x1234)`, and [`find`](crate::pack::find) says so if it is another one.
#[macro_export]
macro_rules! pack {
    ($file:literal) => {{
        #[allow(long_running_const_eval)]
        const MARK: u64 = $crate::pack::mark(include_bytes!($file));
        $crate::pack!($file, MARK)
    }};
    ($file:literal, $mark:expr) => {{
        const LONG: usize = $crate::pack::head(include_bytes!($file));
        const HEAD: [u8; LONG] = $crate::pack::first(include_bytes!($file));
        #[cfg(target_family = "wasm")]
        const INSIDE: Option<&[u8]> = None;
        #[cfg(not(target_family = "wasm"))]
        const INSIDE: Option<&[u8]> = Some(include_bytes!($file));
        $crate::pack::Pack::new(env!("CARGO_PKG_NAME"), $file, $mark, &HEAD, INSIDE)
    }};
}
/// Every file that a source under these folders calls a pack: its name and what lies beside the page.
pub fn find(folders: &[std::path::PathBuf]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let read = |p: &std::path::Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let mut out = vec![];
    for f in folders {
        let toml = String::from_utf8(read(&f.join("Cargo.toml"))?).map_err(|e| e.to_string())?;
        let own = toml.lines().find_map(|l| l.strip_prefix("name = \"")?.strip_suffix('"')).unwrap_or("");
        let mut open = vec![f.join("src")];
        while let Some(d) = open.pop() {
            for e in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?.flatten() {
                let p = e.path();
                if p.is_dir() {
                    open.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let text = String::from_utf8(read(&p)?).map_err(|e| e.to_string())?;
                    for l in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
                        let Some((file, rest)) = l.split_once("pack!(\"").and_then(|x| x.1.split_once('"')) else { continue };
                        let said = rest.strip_prefix(", ").and_then(|r| r.split_once(')')).map(|r| r.0);
                        if said.is_none() && !rest.starts_with(')') { continue }
                        let b = read(&d.join(file))?;
                        let number = format!("{:#018x}", mark(&b));
                        if said.is_some_and(|s| s != number) {
                            return Err(format!("{}: the number of {file} is {number}", p.display()));
                        }
                        out.push((name(own, file, mark(&b)), made(&b)));
                    }
                }
            }
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    static LICENCE: Pack = pack!("../../../LICENSE");
    #[test]
    fn a_pack_and_what_lies_beside_the_page() {
        let b = LICENCE.bytes();
        assert!(LICENCE.text().contains("MIT") && LICENCE.head.is_empty());
        assert_eq!(LICENCE.name(), format!("quod-area-LICENSE-{:016x}", mark(b)));
        let all = find(&[std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))]).unwrap();
        let one = all.iter().find(|p| p.0 == LICENCE.name()).unwrap();
        assert_eq!(opened(&one.1).unwrap(), b);
        // The numbers that are written behind a name
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let folders: Vec<_> = std::fs::read_dir(root.join("areas")).unwrap().flatten().map(|d| d.path()).chain(["facts", "prove"].map(|c| root.join(format!("crates/quod-{c}")))).collect();
        assert!(find(&folders).map_err(|e| panic!("{e}")).unwrap().len() > 9);
        // One sign more or less, or another one, is another pack
        assert!(mark(&b[1..]) != mark(b) && mark(&[b, b"\0"].concat()) != mark(b) && mark(&[&b[..9], b"#", &b[10..]].concat()) != mark(b));
    }
}
