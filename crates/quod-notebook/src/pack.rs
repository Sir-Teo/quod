//! One HTML file that carries a notebook, its editor and the engine, and that can save
//! itself again. It opens from disk with no network and nothing installed.
//!
//! The WebAssembly modules are compressed with DEFLATE (quod_data::flate) and written in base64.
//! web/notebook.js holds a matching decoder, so the file depends on nothing but a browser that
//! runs WebAssembly.
use crate::format::{write, Outputs};
use crate::model::Notebook;
use crate::typeset::escape;

pub use quod_data::flate::{deflate, inflate};

// ---------- base64 ----------
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
pub fn base64(src: &[u8]) -> String {
    let mut o = String::with_capacity(src.len() * 4 / 3 + 4);
    for c in src.chunks(3) {
        let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            o.push(if k <= c.len() { B64[(v >> (18 - 6 * k) & 63) as usize] as char } else { '=' });
        }
    }
    o
}
pub fn unbase64(t: &str) -> Result<Vec<u8>, String> {
    let (mut o, mut acc, mut n) = (Vec::with_capacity(t.len() * 3 / 4), 0u32, 0);
    for b in t.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b'=') {
        let v = B64.iter().position(|x| *x == b).ok_or("This is not base64")? as u32;
        acc = acc << 6 | v;
        n += 6;
        if n >= 8 {
            n -= 8;
            o.push((acc >> n) as u8);
        }
    }
    Ok(o)
}
/// Compressed and written as text.
pub fn squeeze(b: &[u8]) -> String {
    base64(&deflate(b))
}

// ---------- the file ----------
pub(crate) const DOCUMENT: &str = "<script type=\"application/quod-notebook\" id=\"quod-document\">";
/// What the page loads, in this order. In a single file each list is one part.
pub const STYLES: [&str; 2] = ["cards.css", "notebook.css"];
pub const SCRIPTS: [&str; 4] = ["plot.js", "plot3d.js", "cards.js", "notebook.js"];
const STYLE_TAG: &str = "<link rel=\"stylesheet\" href=\"cards.css\">\n<link rel=\"stylesheet\" href=\"notebook.css\">";
const APP_TAG: &str = "<script src=\"plot.js\"></script>\n<script src=\"plot3d.js\"></script>\n<script src=\"cards.js\"></script>\n<script src=\"notebook.js\"></script>";
const POLICY: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src blob:; style-src 'self' 'unsafe-inline'; img-src 'self' data:";
/// Nothing may be fetched from anywhere: the file cannot report on its reader.
const SEALED: &str = "default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; worker-src blob:; style-src 'unsafe-inline'; img-src data:";

/// The pieces of the editor. The modules are given as `squeeze` returns them.
#[derive(Clone, Copy, Debug)]
pub struct Parts<'a> {
    /// web/notebook.html
    pub shell: &'a str,
    /// The [`STYLES`] of web/
    pub style: &'a str,
    /// The [`SCRIPTS`] of web/
    pub app: &'a str,
    /// web/notebook.wasm, this crate with the feature "host"
    pub core: &'a str,
    /// web/core.wasm, the half of the engine that everyday questions need
    pub engine: &'a str,
    /// web/rest.wasm, the other half
    pub rest: &'a str,
    /// The tables that the notebook has used, a line for each: the name of the pack, a space, and the content as `squeeze`
    /// gives it.
    pub packs: &'a str,
}
/// Write a notebook as one self-contained page.
pub fn single_file(n: &Notebook, p: &Parts) -> Result<String, String> {
    for (t, end) in [(p.style, "</style"), (p.app, "</script"), (p.core, "<"), (p.engine, "<"), (p.rest, "<"), (p.packs, "<")] {
        if t.to_ascii_lowercase().contains(end) {
            return Err(format!("A part of the page contains “{end}”, which would cut it short"));
        }
    }
    if p.core.is_empty() || p.engine.is_empty() || p.rest.is_empty() {
        return Err("The engine is missing. Build it with scripts/build-web.sh".into());
    }
    let data = |id: &str, t: &str| format!("<script type=\"text/plain\" id=\"{id}\">{t}</script>\n");
    let mut o = p.shell.to_string();
    let title = format!("<title>{}</title>", escape(&n.name()));
    let app = format!(
        "{DOCUMENT}\n{}</script>\n{}{}{}{}{}<script>{}</script>",
        hide(&write(n, Outputs::Keep)), data("quod-shell", &hide(p.shell)), data("quod-core", p.core), data("quod-engine", p.engine), data("quod-rest", p.rest), data("quod-packs", p.packs), p.app
    );
    for (from, to) in [(POLICY, SEALED.to_string()), (STYLE_TAG, format!("<style id=\"quod-style\">{}</style>", p.style)), (APP_TAG, app), ("<title>Quod notebook</title>", title)] {
        let k = o.find(from).ok_or_else(|| format!("notebook.html has changed: “{from}” is not in it"))?;
        o.replace_range(k..k + from.len(), &to);
    }
    Ok(o)
}
/// Keep text from ending the script element it is stored in.
fn hide(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;")
}
fn unhide(t: &str) -> String {
    t.replace("&lt;", "<").replace("&amp;", "&")
}
/// The .quod text inside a single-file page.
pub fn document(html: &str) -> Result<String, String> {
    let t = html.split_once(DOCUMENT).ok_or("This web page does not contain a Quod notebook")?.1;
    let t = t.split_once("</script>").ok_or("This page ends too early")?.0;
    Ok(unhide(t.strip_prefix('\n').unwrap_or(t)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base64_there_and_back() {
        for n in 0..70 {
            let b: Vec<u8> = (0..n).map(|k| (k * 37 + 5) as u8).collect();
            assert_eq!(unbase64(&base64(&b)).unwrap(), b);
        }
        assert!(unbase64("a*b").is_err());
    }
    #[test]
    fn the_page_loads_what_is_packed() {
        let tag = |v: &[&str], a: &str, z: &str| v.iter().map(|f| format!("{a}{f}{z}")).collect::<Vec<_>>().join("\n");
        assert_eq!(STYLE_TAG, tag(&STYLES, "<link rel=\"stylesheet\" href=\"", "\">"));
        assert_eq!(APP_TAG, tag(&SCRIPTS, "<script src=\"", "\"></script>"));
        let shell = include_str!("../../../web/notebook.html");
        assert!(shell.contains(STYLE_TAG) && shell.contains(APP_TAG) && shell.matches("<script src").count() == SCRIPTS.len());
        assert!(!SCRIPTS.iter().any(|f| std::fs::read_to_string(format!("{}/../../web/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap().to_lowercase().contains("</script")));
    }
    #[test]
    fn page_keeps_the_notebook() {
        let shell = format!("<title>Quod notebook</title><meta content=\"{POLICY}\">{STYLE_TAG}<body>{APP_TAG}");
        let mut n = Notebook::new("A < B & \"C\"");
        n.push(crate::Kind::Text, "</script><script>alert(1)</script> &lt; &amp;lt;");
        let p = Parts { shell: &shell, style: "b{}", app: "let a = 1", core: "AAAA", engine: "BBBB", rest: "CCCC", packs: "a AAAA" };
        let h = single_file(&n, &p).unwrap();
        assert_eq!(crate::parse(&document(&h).unwrap()).unwrap(), n);
        assert_eq!(h.matches("</script>").count(), 7);
        assert!(h.contains(SEALED) && !h.contains(STYLE_TAG) && h.contains("<title>A &lt; B &amp; &quot;C&quot;</title>"));
        assert!(single_file(&n, &Parts { app: "'</SCRIPT>'", ..p }).is_err());
        assert!(single_file(&n, &Parts { shell: "", ..p }).is_err());
    }
}
