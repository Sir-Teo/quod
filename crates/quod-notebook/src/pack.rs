//! One HTML file that carries a notebook, its editor and the engine, and that can save
//! itself again. It opens from disk with no network and nothing installed.
//!
//! The WebAssembly modules are compressed with DEFLATE (RFC 1951) and written in base64.
//! Both directions are implemented here; web/notebook.js holds a matching decoder, so the
//! file depends on nothing but a browser that runs WebAssembly.
use crate::format::{write, Outputs};
use crate::model::Notebook;
use crate::typeset::escape;

// ---------- DEFLATE ----------
const LEN_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const DIST_EXTRA: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const CODE_ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    acc: u64,
    n: u32,
}
impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.acc |= (v as u64) << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
}
/// Huffman code lengths of at most `max` bits.
fn lengths(freq: &[u32], max: u8) -> Vec<u8> {
    let mut f: Vec<u32> = freq.to_vec();
    loop {
        let mut l = vec![0u8; f.len()];
        // Two-queue construction over the symbols in order of frequency
        let mut leaf: Vec<(u32, usize)> = f.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, x)| (*x, i)).collect();
        leaf.sort();
        let n = leaf.len();
        if n == 0 {
            return l;
        }
        if n == 1 {
            l[leaf[0].1] = 1;
            return l;
        }
        let mut node: Vec<(u64, usize, usize)> = vec![]; // weight and the two children
        let (mut i, mut j) = (0, 0);
        let mut pick = |node: &Vec<(u64, usize, usize)>| -> (u64, usize) {
            if i < n && (j >= node.len() || leaf[i].0 as u64 <= node[j].0) {
                i += 1;
                (leaf[i - 1].0 as u64, i - 1)
            } else {
                j += 1;
                (node[j - 1].0, n + j - 1)
            }
        };
        for _ in 0..n - 1 {
            let (a, b) = (pick(&node), pick(&node));
            node.push((a.0 + b.0, a.1, b.1));
        }
        let mut depth = vec![0u32; n + node.len()];
        for k in (0..node.len()).rev() {
            for c in [node[k].1, node[k].2] {
                depth[c] = depth[n + k] + 1;
            }
        }
        if depth[..n].iter().all(|d| *d <= max as u32) {
            leaf.iter().zip(&depth).for_each(|(s, d)| l[s.1] = *d as u8);
            return l;
        }
        // Too deep: flatten the frequencies and try again
        f.iter_mut().filter(|x| **x > 0).for_each(|x| *x = *x / 2 + 1);
    }
}
/// Canonical codes, bit-reversed as DEFLATE sends them.
fn codes(l: &[u8]) -> Vec<u32> {
    let mut count = [0u32; 16];
    l.iter().for_each(|x| count[*x as usize] += 1);
    count[0] = 0;
    let mut next = [0u32; 16];
    for b in 1..16 {
        next[b] = (next[b - 1] + count[b - 1]) << 1;
    }
    l.iter().map(|&x| {
        let c = next[x as usize];
        next[x as usize] += 1;
        if x == 0 { 0 } else { c.reverse_bits() >> (32 - x as u32) }
    }).collect()
}
fn slot(base: &[u16], v: usize) -> usize {
    base.partition_point(|b| *b as usize <= v) - 1
}
const WINDOW: usize = 32768;
const HASH: usize = 1 << 15;

pub fn deflate(src: &[u8]) -> Vec<u8> {
    let mut w = Bits::default();
    let mut head = vec![u32::MAX; HASH];
    let mut prev = vec![u32::MAX; WINDOW];
    let key = |i: usize| ((src[i] as usize) << 10 ^ (src[i + 1] as usize) << 5 ^ src[i + 2] as usize) & (HASH - 1);
    let find = |head: &[u32], prev: &[u32], i: usize| -> (usize, usize) {
        if i + 3 > src.len() {
            return (0, 0);
        }
        let limit = (src.len() - i).min(258);
        let (mut best, mut at) = (2, 0);
        let mut c = head[key(i)];
        for _ in 0..256 {
            if c == u32::MAX || i - c as usize > WINDOW {
                break;
            }
            let p = c as usize;
            if best >= limit || src[p + best] == src[i + best] {
                let n = (0..limit).take_while(|k| src[p + k] == src[i + k]).count();
                if n > best {
                    (best, at) = (n, i - p);
                    if n == limit {
                        break;
                    }
                }
            }
            let q = prev[p % WINDOW];
            if q == u32::MAX || q >= c {
                break;
            }
            c = q;
        }
        // A far match of three bytes costs more than the bytes
        if best > 2 && !(best == 3 && at > 4096) { (best, at) } else { (0, 0) }
    };
    let mut items: Vec<(u16, u16)> = vec![]; // (byte, 0) or (length, distance)
    let mut i = 0;
    loop {
        // One block of up to 48k items
        items.clear();
        while i < src.len() && items.len() < 48_000 {
            let (mut n, mut d) = find(&head, &prev, i);
            let enter = |head: &mut [u32], prev: &mut [u32], i: usize| {
                if i + 3 <= src.len() {
                    prev[i % WINDOW] = head[key(i)];
                    head[key(i)] = i as u32;
                }
            };
            enter(&mut head, &mut prev, i);
            // Would starting one byte later match more?
            while n > 0 && n < 128 && i + 1 < src.len() {
                let (m, e) = find(&head, &prev, i + 1);
                if m <= n {
                    break;
                }
                items.push((src[i] as u16, 0));
                i += 1;
                enter(&mut head, &mut prev, i);
                (n, d) = (m, e);
            }
            if n == 0 {
                items.push((src[i] as u16, 0));
                i += 1;
            } else {
                items.push((n as u16, d as u16));
                (1..n).for_each(|k| enter(&mut head, &mut prev, i + k));
                i += n;
            }
        }
        block(&mut w, &items, i >= src.len());
        if i >= src.len() {
            break;
        }
    }
    if w.n > 0 {
        w.put(0, 8 - w.n);
    }
    w.out
}
fn block(w: &mut Bits, items: &[(u16, u16)], last: bool) {
    let (mut lf, mut df) = (vec![0u32; 286], vec![0u32; 30]);
    lf[256] = 1;
    for &(a, d) in items {
        if d == 0 {
            lf[a as usize] += 1;
        } else {
            lf[257 + slot(&LEN_BASE, a as usize)] += 1;
            df[slot(&DIST_BASE, d as usize)] += 1;
        }
    }
    if items.is_empty() {
        lf[0] = 1; // a code needs two symbols to be complete
    }
    let (ll, dl) = (lengths(&lf, 15), lengths(&df, 15));
    let nl = ll.iter().rposition(|x| *x > 0).unwrap_or(0).max(256) + 1;
    let nd = dl.iter().rposition(|x| *x > 0).unwrap_or(0) + 1;
    // The code lengths themselves, with runs shortened
    let all: Vec<u8> = ll[..nl].iter().chain(&dl[..nd]).copied().collect();
    let mut rl: Vec<(u8, u32, u32)> = vec![]; // symbol, extra value, extra bits
    let mut k = 0;
    while k < all.len() {
        let v = all[k];
        let mut n = all[k..].iter().take_while(|x| **x == v).count();
        k += n;
        if v == 0 {
            while n >= 3 {
                let m = n.min(138);
                rl.push(if m < 11 { (17, m as u32 - 3, 3) } else { (18, m as u32 - 11, 7) });
                n -= m;
            }
        } else {
            rl.push((v, 0, 0));
            n -= 1;
            while n >= 3 {
                let m = n.min(6);
                rl.push((16, m as u32 - 3, 2));
                n -= m;
            }
        }
        rl.extend(std::iter::repeat_n((v, 0, 0), n));
    }
    let mut cf = vec![0u32; 19];
    rl.iter().for_each(|x| cf[x.0 as usize] += 1);
    if cf.iter().filter(|x| **x > 0).count() == 1 {
        let z = (cf[0] > 0) as usize;
        cf[z] += 1;
    }
    let cl = lengths(&cf, 7);
    let nc = CODE_ORDER.iter().rposition(|s| cl[*s] > 0).unwrap_or(0).max(3) + 1;
    w.put(last as u32 | 2 << 1, 3);
    w.put(nl as u32 - 257, 5);
    w.put(nd as u32 - 1, 5);
    w.put(nc as u32 - 4, 4);
    CODE_ORDER[..nc].iter().for_each(|s| w.put(cl[*s] as u32, 3));
    let cc = codes(&cl);
    for (s, v, n) in rl {
        w.put(cc[s as usize], cl[s as usize] as u32);
        w.put(v, n);
    }
    let (lc, dc) = (codes(&ll), codes(&dl));
    for &(a, d) in items {
        if d == 0 {
            w.put(lc[a as usize], ll[a as usize] as u32);
        } else {
            let s = slot(&LEN_BASE, a as usize);
            w.put(lc[257 + s], ll[257 + s] as u32);
            w.put((a - LEN_BASE[s]) as u32, LEN_EXTRA[s] as u32);
            let s = slot(&DIST_BASE, d as usize);
            w.put(dc[s], dl[s] as u32);
            w.put((d - DIST_BASE[s]) as u32, DIST_EXTRA[s] as u32);
        }
    }
    w.put(lc[256], ll[256] as u32);
}

struct In<'a> {
    s: &'a [u8],
    i: usize,
    acc: u32,
    n: u32,
}
impl In<'_> {
    fn bits(&mut self, n: u32) -> Result<u32, String> {
        while self.n < n {
            let b = *self.s.get(self.i).ok_or("The compressed data ends too early")?;
            self.acc |= (b as u32) << self.n;
            self.i += 1;
            self.n += 8;
        }
        let v = self.acc & ((1u32 << n) - 1);
        self.acc >>= n;
        self.n -= n;
        Ok(v)
    }
}
/// Symbols by code length, for canonical decoding one bit at a time.
struct Tree {
    count: [u16; 16],
    symbol: Vec<u16>,
}
impl Tree {
    fn new(l: &[u8]) -> Tree {
        let mut count = [0u16; 16];
        l.iter().filter(|x| **x > 0).for_each(|x| count[*x as usize] += 1);
        let mut v: Vec<(u8, u16)> = l.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, x)| (*x, i as u16)).collect();
        v.sort();
        Tree { count, symbol: v.into_iter().map(|x| x.1).collect() }
    }
    fn read(&self, r: &mut In) -> Result<usize, String> {
        let (mut code, mut first, mut at) = (0i32, 0i32, 0i32);
        for n in 1..16 {
            code |= r.bits(1)? as i32;
            let c = self.count[n] as i32;
            if code - c < first {
                return usize::try_from(at + code - first).ok().and_then(|k| self.symbol.get(k)).map(|s| *s as usize).ok_or("The compressed data is damaged".into());
            }
            at += c;
            first = (first + c) << 1;
            code <<= 1;
        }
        Err("The compressed data is damaged".into())
    }
}
/// Decompress, refusing to produce more than `max` bytes.
pub fn inflate(src: &[u8], max: usize) -> Result<Vec<u8>, String> {
    let bad = || "The compressed data is damaged".to_string();
    let mut r = In { s: src, i: 0, acc: 0, n: 0 };
    let mut o: Vec<u8> = vec![];
    loop {
        let last = r.bits(1)? == 1;
        let kind = r.bits(2)?;
        if kind == 0 {
            (r.acc, r.n) = (0, 0);
            let h = src.get(r.i..r.i + 4).ok_or_else(bad)?;
            let n = u16::from_le_bytes([h[0], h[1]]) as usize;
            o.extend(src.get(r.i + 4..r.i + 4 + n).ok_or_else(bad)?);
            r.i += 4 + n;
        } else {
            let (lt, dt) = match kind {
                1 => {
                    let l: Vec<u8> = (0..288).map(|k| match k { 0..=143 => 8, 144..=255 => 9, 256..=279 => 7, _ => 8 }).collect();
                    (Tree::new(&l), Tree::new(&[5; 30]))
                }
                2 => {
                    let (nl, nd, nc) = (r.bits(5)? as usize + 257, r.bits(5)? as usize + 1, r.bits(4)? as usize + 4);
                    let mut cl = [0u8; 19];
                    for s in &CODE_ORDER[..nc] {
                        cl[*s] = r.bits(3)? as u8;
                    }
                    let ct = Tree::new(&cl);
                    let mut l: Vec<u8> = vec![];
                    while l.len() < nl + nd {
                        let (v, n) = match ct.read(&mut r)? {
                            16 => (*l.last().ok_or_else(bad)?, 3 + r.bits(2)?),
                            17 => (0, 3 + r.bits(3)?),
                            18 => (0, 11 + r.bits(7)?),
                            s => (s as u8, 1),
                        };
                        l.extend(std::iter::repeat_n(v, n as usize));
                    }
                    if l.len() > nl + nd {
                        return Err(bad());
                    }
                    (Tree::new(&l[..nl]), Tree::new(&l[nl..]))
                }
                _ => return Err(bad()),
            };
            loop {
                let s = lt.read(&mut r)?;
                if s < 256 {
                    o.push(s as u8);
                } else if s == 256 {
                    break;
                } else {
                    let s = s - 257;
                    let n = *LEN_BASE.get(s).ok_or_else(bad)? as usize + r.bits(LEN_EXTRA[s] as u32)? as usize;
                    let s = dt.read(&mut r)?;
                    let d = *DIST_BASE.get(s).ok_or_else(bad)? as usize + r.bits(DIST_EXTRA[s] as u32)? as usize;
                    let st = o.len().checked_sub(d).ok_or_else(bad)?;
                    (0..n).for_each(|k| o.push(o[st + k]));
                }
                if o.len() > max {
                    return Err("The compressed data is larger than allowed".into());
                }
            }
        }
        if o.len() > max {
            return Err("The compressed data is larger than allowed".into());
        }
        if last {
            return Ok(o);
        }
    }
}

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
const STYLE_TAG: &str = "<link rel=\"stylesheet\" href=\"notebook.css\">";
const APP_TAG: &str = "<script src=\"notebook.js\"></script>";
const POLICY: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src blob:; style-src 'self' 'unsafe-inline'; img-src 'self' data:";
/// Nothing may be fetched from anywhere: the file cannot report on its reader.
const SEALED: &str = "default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; worker-src blob:; style-src 'unsafe-inline'; img-src data:";

/// The pieces of the editor. The modules are given as `squeeze` returns them.
#[derive(Clone, Copy, Debug)]
pub struct Parts<'a> {
    /// web/notebook.html
    pub shell: &'a str,
    /// web/notebook.css
    pub style: &'a str,
    /// web/notebook.js
    pub app: &'a str,
    /// web/notebook.wasm, this crate with the feature "host"
    pub core: &'a str,
    /// web/quod.wasm, the engine
    pub engine: &'a str,
}
/// Write a notebook as one self-contained page.
pub fn single_file(n: &Notebook, p: &Parts) -> Result<String, String> {
    for (t, end) in [(p.style, "</style"), (p.app, "</script"), (p.core, "<"), (p.engine, "<")] {
        if t.to_ascii_lowercase().contains(end) {
            return Err(format!("A part of the page contains “{end}”, which would cut it short"));
        }
    }
    if p.core.is_empty() || p.engine.is_empty() {
        return Err("The engine is missing. Build it with crates/quod-notebook/build-web.sh".into());
    }
    let data = |id: &str, t: &str| format!("<script type=\"text/plain\" id=\"{id}\">{t}</script>\n");
    let mut o = p.shell.to_string();
    let title = format!("<title>{}</title>", escape(&n.name()));
    let app = format!(
        "{DOCUMENT}\n{}</script>\n{}{}{}<script>{}</script>",
        hide(&write(n, Outputs::Keep)), data("quod-shell", &hide(p.shell)), data("quod-core", p.core), data("quod-engine", p.engine), p.app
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
    fn samples() -> Vec<Vec<u8>> {
        let mut x = 1u32;
        let mut rnd = || {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            x >> 24
        };
        let noise: Vec<u8> = (0..70_000).map(|_| rnd() as u8).collect();
        let mixed: Vec<u8> = (0..200_000).map(|k| if k / 5000 % 2 == 0 { (rnd() % 7) as u8 } else { (k % 251) as u8 }).collect();
        // Fibonacci frequencies force long codes
        let mut skew = vec![];
        let (mut a, mut b) = (1usize, 1usize);
        for s in 0..24u8 {
            skew.extend(std::iter::repeat_n(s, a));
            (a, b) = (b, a + b);
        }
        for k in (1..skew.len()).rev() {
            skew.swap(k, (rnd() as usize * 256 + rnd() as usize) % (k + 1));
        }
        vec![vec![], vec![7], b"abcabcabcabcabcabcabcabcabcabc".to_vec(), vec![0; 100_000], include_bytes!("pack.rs").to_vec(), noise, mixed, skew]
    }
    #[test]
    fn there_and_back() {
        for s in samples() {
            let d = deflate(&s);
            assert_eq!(inflate(&d, s.len()).unwrap(), s, "{} bytes", s.len());
            assert_eq!(unbase64(&base64(&s)).unwrap(), s);
        }
        let me = include_bytes!("pack.rs");
        assert!(deflate(me).len() * 5 < me.len() * 2);
    }
    #[test]
    fn damaged_data_is_an_error() {
        let d = deflate(include_bytes!("pack.rs"));
        for k in 0..400 {
            let mut e = d.clone();
            let i = k * 31 % e.len();
            e[i] ^= 1 << (k % 8);
            e.truncate(e.len() - k % 50);
            let _ = inflate(&e, 1 << 20);
        }
        assert!(inflate(&d[..100], 1 << 20).is_err() && inflate(&d, 10).is_err() && inflate(&[], 10).is_err());
        assert!(unbase64("a*b").is_err());
    }
    #[test]
    fn fixed_and_stored_blocks() {
        // Written by zlib with strategy Z_FIXED, and with level 0
        assert_eq!(inflate(&[0x4b, 0x4c, 0x4a, 0x4e, 0x49, 0x4d, 0x4b, 0xcf, 0x48, 0x84, 0xd2, 0x00], 99).unwrap(), b"abcdefghabcdefgh");
        assert_eq!(inflate(&[1, 3, 0, 252, 255, b'a', b'b', b'c'], 99).unwrap(), b"abc");
    }
    #[test]
    fn page_keeps_the_notebook() {
        let shell = format!("<title>Quod notebook</title><meta content=\"{POLICY}\">{STYLE_TAG}<body>{APP_TAG}");
        let mut n = Notebook::new("A < B & \"C\"");
        n.push(crate::Kind::Text, "</script><script>alert(1)</script> &lt; &amp;lt;");
        let p = Parts { shell: &shell, style: "b{}", app: "let a = 1", core: "AAAA", engine: "BBBB" };
        let h = single_file(&n, &p).unwrap();
        assert_eq!(crate::parse(&document(&h).unwrap()).unwrap(), n);
        assert_eq!(h.matches("</script>").count(), 5);
        assert!(h.contains(SEALED) && !h.contains(STYLE_TAG) && h.contains("<title>A &lt; B &amp; &quot;C&quot;</title>"));
        assert!(single_file(&n, &Parts { app: "'</SCRIPT>'", ..p }).is_err());
        assert!(single_file(&n, &Parts { shell: "", ..p }).is_err());
    }
}
