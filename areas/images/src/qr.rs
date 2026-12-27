//! QR codes after ISO/IEC 18004: written as bytes, and read from a picture.
use crate::done;
use quod_area::{pixels::Pixels, Cx, No, Out, R, say};
use quod_expr::Expr;

pub const LEVELS: [(&str, &str); 4] = [("L", "7"), ("M", "15"), ("Q", "25"), ("H", "30")];
/// Of the levels L, M, Q and H and the versions 1 to 40: check bytes in each block, and blocks. ISO/IEC 18004, table 9,
/// compared with python-qrcode 8.3.1.
const BLOCKS: [[(usize, usize); 40]; 4] = [
    [(7, 1), (10, 1), (15, 1), (20, 1), (26, 1), (18, 2), (20, 2), (24, 2), (30, 2), (18, 4), (20, 4), (24, 4), (26, 4), (30, 4), (22, 6), (24, 6), (28, 6), (30, 6), (28, 7), (28, 8), (28, 8), (28, 9), (30, 9), (30, 10), (26, 12), (28, 12), (30, 12), (30, 13), (30, 14), (30, 15), (30, 16), (30, 17), (30, 18), (30, 19), (30, 19), (30, 20), (30, 21), (30, 22), (30, 24), (30, 25)],
    [(10, 1), (16, 1), (26, 1), (18, 2), (24, 2), (16, 4), (18, 4), (22, 4), (22, 5), (26, 5), (30, 5), (22, 8), (22, 9), (24, 9), (24, 10), (28, 10), (28, 11), (26, 13), (26, 14), (26, 16), (26, 17), (28, 17), (28, 18), (28, 20), (28, 21), (28, 23), (28, 25), (28, 26), (28, 28), (28, 29), (28, 31), (28, 33), (28, 35), (28, 37), (28, 38), (28, 40), (28, 43), (28, 45), (28, 47), (28, 49)],
    [(13, 1), (22, 1), (18, 2), (26, 2), (18, 4), (24, 4), (18, 6), (22, 6), (20, 8), (24, 8), (28, 8), (26, 10), (24, 12), (20, 16), (30, 12), (24, 17), (28, 16), (28, 18), (26, 21), (30, 20), (28, 23), (30, 23), (30, 25), (30, 27), (30, 29), (28, 34), (30, 34), (30, 35), (30, 38), (30, 40), (30, 43), (30, 45), (30, 48), (30, 51), (30, 53), (30, 56), (30, 59), (30, 62), (30, 65), (30, 68)],
    [(17, 1), (28, 1), (22, 2), (16, 4), (22, 4), (28, 4), (26, 5), (26, 6), (24, 8), (28, 8), (24, 11), (28, 11), (22, 16), (24, 16), (24, 18), (30, 16), (28, 19), (28, 21), (26, 25), (28, 25), (30, 25), (24, 34), (30, 30), (30, 32), (30, 35), (30, 37), (30, 40), (30, 42), (30, 45), (30, 48), (30, 51), (30, 54), (30, 57), (30, 60), (30, 63), (30, 66), (30, 70), (30, 74), (30, 77), (30, 81)],
];

/// The product in the field of 256 elements with x^8 + x^4 + x^3 + x^2 + 1.
fn times(a: u8, b: u8) -> u8 {
    (0..8).rev().fold(0u8, |z, k| (z << 1) ^ (if z & 0x80 != 0 { 0x1d } else { 0 }) ^ (if b >> k & 1 == 1 { a } else { 0 }))
}
/// The check bytes of Reed and Solomon.
fn checks(data: &[u8], n: usize) -> Vec<u8> {
    let mut g = vec![0u8; n];
    g[n - 1] = 1;
    let mut root = 1;
    for _ in 0..n {
        for j in 0..n {
            g[j] = times(g[j], root) ^ g.get(j + 1).copied().unwrap_or(0);
        }
        root = times(root, 2);
    }
    let mut r = vec![0u8; n];
    for b in data {
        let f = b ^ r.remove(0);
        r.push(0);
        r.iter_mut().zip(&g).for_each(|(x, c)| *x ^= times(*c, f));
    }
    r
}
/// Where the small targets stand, along each side.
fn targets(version: usize) -> Vec<usize> {
    if version == 1 {
        return vec![];
    }
    let (n, last) = (version / 7 + 2, 4 * version + 10);
    let step = if version == 32 { 26 } else { (last - 6).div_ceil(2 * (n - 1)) * 2 };
    let mut v: Vec<usize> = (0..n - 1).map(|k| last - k * step).chain([6]).collect();
    v.reverse();
    v
}
/// Level and mask, with what repairs them.
fn format_bits(level: usize, mask: u32) -> u32 {
    let v = [1, 0, 3, 2][level] << 3 | mask;
    let rest = (0..10).fold(v, |r, _| (r << 1) ^ ((r >> 9) * 0x537));
    (v << 10 | rest) ^ 0x5412
}
/// They stand twice.
fn format_places(n: usize, k: usize) -> [(usize, usize); 2] {
    [match k { 0..=5 => (8, k), 6 | 7 => (8, k + 1), 8 => (7, 8), _ => (14 - k, 8) }, if k < 8 { (n - 1 - k, 8) } else { (8, n - 15 + k) }]
}
/// Does this mask turn this square?
fn turned(m: u32, x: usize, y: usize) -> bool {
    (match m { 0 => (x + y) % 2, 1 => y % 2, 2 => x % 3, 3 => (x + y) % 3, 4 => (x / 3 + y / 2) % 2, 5 => x * y % 2 + x * y % 3, 6 => (x * y % 2 + x * y % 3) % 2, _ => ((x + y) % 2 + x * y % 3) % 2 }) == 0
}
struct Grid {
    n: usize,
    dark: Vec<bool>,
    fixed: Vec<bool>,
}
impl Grid {
    fn set(&mut self, x: usize, y: usize, on: bool) {
        self.dark[y * self.n + x] = on;
        self.fixed[y * self.n + x] = true;
    }
    fn at(&self, x: usize, y: usize) -> bool {
        self.dark[y * self.n + x]
    }
    fn format(&mut self, level: usize, mask: u32) {
        let bits = format_bits(level, mask);
        for k in 0..15 {
            for (x, y) in format_places(self.n, k) { self.set(x, y, bits >> k & 1 == 1) }
        }
        self.set(8, self.n - 8, true);
    }
    fn frame(version: usize) -> Grid {
        let n = 4 * version + 17;
        let mut g = Grid { n, dark: vec![false; n * n], fixed: vec![false; n * n] };
        for k in 0..n {
            g.set(6, k, k % 2 == 0);
            g.set(k, 6, k % 2 == 0);
        }
        for (cx, cy) in [(3i32, 3i32), (n as i32 - 4, 3), (3, n as i32 - 4)] {
            for (dx, dy) in (-4i32..=4).flat_map(|x| (-4i32..=4).map(move |y| (x, y))) {
                let (x, y, far) = (cx + dx, cy + dy, dx.abs().max(dy.abs()));
                if (0..n as i32).contains(&x) && (0..n as i32).contains(&y) {
                    g.set(x as usize, y as usize, far != 2 && far != 4);
                }
            }
        }
        let t = targets(version);
        for (i, x) in t.iter().enumerate() {
            for (j, y) in t.iter().enumerate() {
                let last = t.len() - 1;
                if ![(0, 0), (0, last), (last, 0)].contains(&(i, j)) {
                    for (dx, dy) in (0..5usize).flat_map(|a| (0..5usize).map(move |b| (a, b))) {
                        g.set(x + dx - 2, y + dy - 2, dx.abs_diff(2).max(dy.abs_diff(2)) != 1);
                    }
                }
            }
        }
        g.format(0, 0);
        if version >= 7 {
            let v = version as u32;
            let bits = v << 12 | (0..12).fold(v, |r, _| (r << 1) ^ ((r >> 11) * 0x1f25));
            for k in 0..18 {
                let (a, b) = (n - 11 + k % 3, k / 3);
                g.set(a, b, bits >> k & 1 == 1);
                g.set(b, a, bits >> k & 1 == 1);
            }
        }
        g
    }
    /// The squares that hold data, in their order: up and down in strips of two, from the right.
    fn way(&self) -> Vec<usize> {
        let n = self.n;
        let strips = (0..n / 2).map(|k| { let right = n - 1 - 2 * k; (k % 2 == 0, if right > 6 { right } else { right - 1 }) });
        strips.flat_map(|(up, right)| (0..n).flat_map(move |v| { let y = if up { n - 1 - v } else { v }; [y * n + right, y * n + right - 1] })).filter(|k| !self.fixed[*k]).collect()
    }
    fn fill(&mut self, bytes: &[u8]) {
        for (k, at) in self.way().into_iter().enumerate().take(8 * bytes.len()) { self.dark[at] = bytes[k / 8] >> (7 - k % 8) & 1 == 1 }
    }
    fn mask(&mut self, level: usize, m: u32) {
        for (x, y) in (0..self.n).flat_map(|x| (0..self.n).map(move |y| (x, y))) {
            let k = y * self.n + x;
            self.dark[k] ^= turned(m, x, y) && !self.fixed[k];
        }
        self.format(level, m);
    }
    /// How hard it is to read: long runs, blocks of four, what looks like a corner, too much of one colour.
    fn penalty(&self) -> usize {
        const CORNER: [bool; 11] = [true, false, true, true, true, false, true, false, false, false, false];
        let (n, mut sum) = (self.n, 0);
        for across in [true, false] {
            for a in 0..n {
                let line: Vec<bool> = (0..n).map(|b| if across { self.at(b, a) } else { self.at(a, b) }).collect();
                sum += line.chunk_by(|a, b| a == b).filter(|r| r.len() >= 5).map(|r| r.len() - 2).sum::<usize>();
                sum += 40 * line.windows(11).filter(|w| w.iter().eq(&CORNER) || w.iter().rev().eq(&CORNER)).count();
            }
        }
        sum += 3 * (0..n - 1).flat_map(|x| (0..n - 1).map(move |y| (x, y))).filter(|&(x, y)| { let c = self.at(x, y); c == self.at(x + 1, y) && c == self.at(x, y + 1) && c == self.at(x + 1, y + 1) }).count();
        let dark = self.dark.iter().filter(|d| **d).count();
        sum + 10 * ((20 * dark).abs_diff(10 * n * n) / (n * n))
    }
}
/// What is left for data and check bytes when the fixed patterns are gone.
fn whole(v: usize) -> usize {
    let t = v / 7 + 2;
    ((16 * v + 128) * v + 64 - if v >= 2 { (25 * t - 10) * t - 55 } else { 0 } - if v >= 7 { 36 } else { 0 }) / 8
}
/// Nothing if the text is too long.
fn code(text: &[u8], level: usize) -> Option<Grid> {
    let (version, whole, (ec, blocks)) = (1..=40).find_map(|v| {
        let (whole, m) = (whole(v), BLOCKS[level][v - 1]);
        let head = if v < 10 { 12 } else { 20 };
        (head + 8 * text.len() <= 8 * (whole - m.0 * m.1)).then_some((v, whole, m))
    })?;
    let room = whole - ec * blocks;
    let mut bits: Vec<bool> = vec![];
    let mut put = |v: usize, n: usize| bits.extend((0..n).rev().map(|k| v >> k & 1 == 1));
    put(4, 4);
    put(text.len(), if version < 10 { 8 } else { 16 });
    text.iter().for_each(|b| put(*b as usize, 8));
    put(0, 4);
    let mut data: Vec<u8> = bits.chunks(8).map(|c| c.iter().enumerate().fold(0, |b, (k, on)| b | (*on as u8) << (7 - k))).collect();
    data.truncate(room);
    data.extend([0xec, 0x11].into_iter().cycle().take(room - data.len()));
    // The last blocks are one byte longer if it does not divide
    let (short, long) = (room / blocks, room % blocks);
    let mut rest = &data[..];
    let parts: Vec<(&[u8], Vec<u8>)> = (0..blocks).map(|k| { let (a, b) = rest.split_at(short + (k >= blocks - long) as usize); rest = b; (a, checks(a, ec)) }).collect();
    let mut out: Vec<u8> = (0..=short).flat_map(|k| parts.iter().filter_map(move |p| p.0.get(k).copied())).collect();
    out.extend((0..ec).flat_map(|k| parts.iter().map(move |p| p.1[k])));
    (0..8).map(|m| { let mut g = Grid::frame(version); g.fill(&out); g.mask(level, m); g }).min_by_key(Grid::penalty)
}
fn asked(cx: &mut Cx, a: &[Expr]) -> R<Grid> {
    let (text, level) = (a[0].as_str().unwrap_or(""), LEVELS.iter().position(|l| a[1].as_str() == Some(l.0)).unwrap_or(1));
    cx.spend(20_000_000)?;
    match code(text.as_bytes(), level) { Some(g) => Ok(g), None => cx.refuse(No::Unsupported, say!("This text is too long: at the level {l} a QR code holds {n} bytes at most", l = LEVELS[level].0, n = whole(40) - BLOCKS[level][39].0 * BLOCKS[level][39].1 - 3)) }
}
/// The same as points, `size` for each square.
pub fn points(cx: &mut Cx, a: &[Expr], size: usize) -> R {
    let g = asked(cx, a)?;
    let w = (g.n + 8) * size;
    let dark = |x: usize, y: usize| { let (x, y) = ((x / size).wrapping_sub(4), (y / size).wrapping_sub(4)); x < g.n && y < g.n && g.at(x, y) };
    done(Pixels::new(w, w, 1, (0..w).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| if dark(x, y) { 0 } else { 255 }).collect()))
}
/// "WIFI:S:name;T:WPA;P:password;;", as telephones read it.
pub fn wifi(cx: &mut Cx, a: &[Expr]) -> R {
    // Wikipedia, Wi-Fi Protected Access, read on 27 December 2026: 8 to 63 printable signs of ASCII, or 64 hexadecimal digits
    let key = a[1].as_str().unwrap_or("");
    if !key.is_empty() && !(key.bytes().all(|b| (32..127).contains(&b)) && (8..=63).contains(&key.len()) || key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit())) {
        cx.note("A password of WPA or WPA2 has 8 to 63 plain signs, or 64 hexadecimal digits. This one has not, so look at it again before you print the code");
    }
    let own = |e: &Expr| e.as_str().unwrap_or("").chars().fold(String::new(), |mut s, c| { if matches!(c, '\\' | ';' | ',' | ':' | '"') { s.push('\\') } s.push(c); s });
    let (name, word) = (own(&a[0]), own(&a[1]));
    if name.is_empty() { return cx.refuse(No::Input, "A wireless network has a name") }
    cx.note(if word.is_empty() { "Whoever reads this code joins the network, which has no password" } else { "Whoever reads this code joins the network and can also read its password. It is for WPA, WPA2 and WPA3; nothing of it leaves this device" });
    let t = if word.is_empty() { format!("WIFI:S:{name};T:nopass;;") } else { format!("WIFI:S:{name};T:WPA;P:{word};;") };
    Ok(Out::Eval(Expr::call("QRCode", vec![Expr::str(t)])))
}
/// How many digits, how many capital letters and digits, and how many bytes.
fn holds(level: usize, v: usize) -> [usize; 3] {
    let (ec, blocks) = BLOCKS[level][v - 1];
    let bits = 8 * (whole(v) - ec * blocks) - 4;
    // The numbers of bits that say how long the text is: ISO/IEC 18004, table 3
    let k = if v < 10 { 0 } else if v < 27 { 1 } else { 2 };
    let (d, c, b) = (bits - [10, 12, 14][k], bits - [9, 11, 13][k], bits - [8, 16, 16][k]);
    [d / 10 * 3 + match d % 10 { 7.. => 2, 4.. => 1, _ => 0 }, c / 11 * 2 + usize::from(c % 11 >= 6), b / 8]
}
fn level(e: &Expr) -> usize {
    LEVELS.iter().position(|l| e.as_str() == Some(l.0)).unwrap_or(0)
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = a[0].as_i64().filter(|v| (1..=40).contains(v)) else { return cx.refuse(No::Input, "QR codes have the versions 1 to 40") };
    let (l, v) = (level(&a[1]), v as usize);
    let [d, c, b] = holds(l, v);
    let rule = |n: &str, e: Expr| Expr::call("Rule", vec![Expr::str(n), e]);
    let whole = |n: usize| Expr::from(n as i64);
    let n = 4 * v + 17;
    cx.note(if l == 0 { say!("At the level L, which holds most. At the level H, of which about 30 % may be damaged, it is {n} bytes", n = holds(3, v)[2] as i64) } else { say!("At the level {l}. At the level L, which holds most, it is {n} bytes", l = LEVELS[l].0, n = holds(0, v)[2] as i64) });
    cx.note("A plain letter or sign takes one byte, letters such as ä two, most Chinese signs three and most pictures of faces four. Quod writes every text as bytes");
    Ok(Out::Done(Expr::list(vec![rule("version", whole(v)), rule("squares on each side", whole(n)), rule("with the white edge", whole(n + 8)), rule("digits, if there is nothing else", whole(d)), rule("capital letters and digits", whole(c)), rule("bytes, for any text", whole(b))])))
}
/// The smallest version for so many bytes.
pub fn version_for(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), l) = (a[0].as_i64().filter(|n| *n > 0), level(&a[1])) else { return cx.refuse(No::Input, "Say how many characters it is to hold") };
    let [d, c, b] = holds(l, 40).map(|x| x as i64);
    let fits = |k: usize| (1..=40).find(|v| holds(l, *v)[k] as i64 >= n);
    let Some(v) = fits(2) else {
        return cx.refuse(No::Undefined, if n > d { say!("No. Even the largest QR code holds {b} bytes or {d} digits at the level {l}, and no more", b, d, l = LEVELS[l].0) } else if n > c { say!("Only if they are all digits, of which the largest QR code holds {d} at the level {l}. Of any text it holds {b} bytes", d, b, l = LEVELS[l].0) } else { say!("Only if they are all digits or capital letters, of which the largest QR code holds {c} at the level {l}. Of any text it holds {b} bytes", c, b, l = LEVELS[l].0) });
    };
    cx.note(say!("Yes: the version {v}, with {n} squares on each side, is the smallest at the level {l}. It is counted in bytes: a plain letter takes one, letters such as ä take two", v = v as i64, n = 4 * v as i64 + 17, l = LEVELS[l].0));
    if let Some(w) = fits(0).filter(|w| *w < v) { cx.note(say!("For digits alone the version {w} is enough", w = w as i64)) }
    Ok(Out::Done(Expr::from(v as i64)))
}
pub fn repairs(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("Of the bytes of the code, about, and only if the three large corners can still be seen. The levels are L for 7 %, M for 15 %, Q for 25 % and H for 30 %");
    let p = [7, 15, 25, 30][level(&a[0])];
    Ok(Out::Done(Expr::from(quod_num::Rat::frac(p, 100))))
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (text, g) = (a[0].as_str().unwrap_or(""), asked(cx, a)?);
    let list = Expr::list;
    let n = g.n as i64;
    let at = |x: i64, y: i64| list(vec![Expr::from(x), Expr::from(y)]);
    let block = |x0: i64, y0: i64, x1: i64, y1: i64| Expr::call("Rectangle", vec![at(x0, y0), at(x1, y1)]);
    // The white edge of four squares belongs to the code
    let mut v = vec![Expr::sym("White"), block(-4, -4, n + 4, n + 4), Expr::sym("Black")];
    for y in 0..g.n {
        let mut x = 0;
        for run in (0..g.n).map(|x| g.at(x, y)).collect::<Vec<_>>().chunk_by(|a, b| a == b) {
            if run[0] {
                v.push(block(x, n - 1 - y as i64, x + run.len() as i64, n - y as i64));
            }
            x += run.len() as i64;
        }
    }
    cx.note(say!("It holds exactly this text: {text}. Try it with a telephone before you print it. It is {n} squares wide, and some {p} % of it may be dirty or torn", text, n = n, p = LEVELS.iter().find(|l| a[1].as_str() == Some(l.0)).map_or("15", |l| l.1)));
    cx.note("Everything is inside the picture itself: it goes through no server, it cannot expire and nobody counts who reads it");
    let edge = || list(vec![Expr::from(-4), Expr::from(n + 4)]);
    Ok(Out::Done(Expr::call("Graphics", vec![list(v), Expr::call("Rule", vec![Expr::sym("PlotRange"), list(vec![edge(), edge()])])])))
}
// ---------- reading ----------
/// Black and white points, true for dark.
pub struct Ink<'a> {
    pub wide: usize,
    pub high: usize,
    pub dark: &'a [bool],
}
impl Ink<'_> {
    pub fn at(&self, x: f64, y: f64) -> bool {
        x >= 0.0 && y >= 0.0 && x < self.wide as f64 && y < self.high as f64 && self.dark[y as usize * self.wide + x as usize]
    }
}
type P = [f64; 2];
/// The logarithms in the field, for reading: powers of 2, and which power a byte is.
struct Field { exp: [u8; 512], log: [u8; 256] }
impl Field {
    fn new() -> Field {
        let mut f = Field { exp: [0; 512], log: [0; 256] };
        let mut x = 1u8;
        for k in 0..255 {
            (f.exp[k], f.exp[k + 255], f.log[x as usize]) = (x, x, k as u8);
            x = times(x, 2);
        }
        f
    }
    fn mul(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 { 0 } else { self.exp[self.log[a as usize] as usize + self.log[b as usize] as usize] }
    }
    fn over(&self, a: u8, b: u8) -> u8 {
        if a == 0 { 0 } else { self.exp[self.log[a as usize] as usize + 255 - self.log[b as usize] as usize] }
    }
    /// The value at 2^k of a polynomial with the lowest power first.
    fn value(&self, p: &[u8], k: usize) -> u8 {
        p.iter().rev().fold(0, |s, c| self.mul(s, self.exp[k % 255]) ^ c)
    }
    /// Repairs a block with `ec` check bytes, after Berlekamp and Massey, Chien and Forney. Says how many bytes were wrong.
    fn repair(&self, b: &mut [u8], ec: usize) -> Option<usize> {
        let wrong = |b: &[u8]| -> Vec<u8> { (0..ec).map(|k| b.iter().fold(0, |s, c| self.mul(s, self.exp[k]) ^ c)).collect() };
        let s = wrong(b);
        if s.iter().all(|x| *x == 0) { return Some(0) }
        let (mut c, mut old, mut len, mut gap, mut was) = (vec![1u8], vec![1u8], 0usize, 1usize, 1u8);
        for n in 0..ec {
            let d = (0..c.len().min(n + 1)).fold(0, |d, k| d ^ self.mul(c[k], s[n - k]));
            if d == 0 { gap += 1; continue }
            let f = self.over(d, was);
            let before = c.clone();
            c.resize(c.len().max(old.len() + gap), 0);
            old.iter().enumerate().for_each(|(k, x)| c[k + gap] ^= self.mul(f, *x));
            if 2 * len <= n { (len, old, was, gap) = (n + 1 - len, before, d, 1) } else { gap += 1 }
        }
        while c.last() == Some(&0) { c.pop(); }
        if c.len() != len + 1 || 2 * len > ec { return None }
        let mut o: Vec<u8> = (0..ec).map(|n| (0..=n.min(len)).fold(0, |x, k| x ^ self.mul(c[k], s[n - k]))).collect();
        o.truncate(len);
        let mut found = 0;
        for k in 0..b.len() {
            // The byte k from the end stands for the power k
            let at = (255 - k % 255) % 255;
            if self.value(&c, at) != 0 { continue }
            let slope = c.iter().enumerate().skip(1).step_by(2).fold(0, |x, (j, c)| x ^ self.mul(*c, self.exp[at * (j - 1) % 255]));
            if slope == 0 { return None }
            let i = b.len() - 1 - k;
            b[i] ^= self.mul(self.exp[k % 255], self.over(self.value(&o, at), slope));
            found += 1;
        }
        (found == len && wrong(b).iter().all(|x| *x == 0)).then_some(found)
    }
}
/// The place of a square in the picture: three numbers for x, three for y and three to divide by.
type Map = [f64; 9];
fn placed(m: &Map, x: f64, y: f64) -> P {
    let d = m[6] * x + m[7] * y + m[8];
    [(m[0] * x + m[1] * y + m[2]) / d, (m[3] * x + m[4] * y + m[5]) / d]
}
/// The map that takes four points to four others.
fn four(from: [P; 4], to: [P; 4]) -> Option<Map> {
    let mut m = [[0.0; 9]; 8];
    for k in 0..4 {
        let ([x, y], [u, v]) = (from[k], to[k]);
        m[2 * k] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        m[2 * k + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    for c in 0..8 {
        let p = (c..8).max_by(|a, b| m[*a][c].abs().total_cmp(&m[*b][c].abs()))?;
        if m[p][c].abs() < 1e-12 { return None }
        m.swap(c, p);
        let row = m[c].map(|x| x / m[c][c]);
        m[c] = row;
        for r in (0..8).filter(|r| *r != c) { let f = m[r][c]; (0..9).for_each(|k| m[r][k] -= f * row[k]) }
    }
    let mut out = [1.0; 9];
    (0..8).for_each(|k| out[k] = m[k][8]);
    Some(out)
}
/// Do five runs, dark and light in turn, look like the way through a corner: 1, 1, 3, 1, 1? Then the size of one square.
fn corner(r: [f64; 5]) -> Option<f64> {
    let one = r.iter().sum::<f64>() / 7.0;
    ((r[2] - 3.0 * one).abs() < 1.5 * one + 0.5 && [0, 1, 3, 4].iter().all(|k| (r[*k] - one).abs() < 0.5 * one + 0.5)).then_some(one)
}
/// The middles of what can be a corner of a code, with the size of a square and how many lines say so.
fn corners(p: &Ink) -> Vec<(P, f64, usize)> {
    let mut v: Vec<(P, f64, usize)> = vec![];
    // The five runs around a dark point, along one direction, and their middle
    let around = |x: f64, y: f64, dx: f64, dy: f64| -> Option<(f64, f64)> {
        let run = |from: f64, step: f64, dark: bool| {
            let mut n = 0.0;
            while n < 4000.0 { let t = from + step * n; if p.at(x + dx * t, y + dy * t) != dark || x + dx * t < 0.0 || y + dy * t < 0.0 || x + dx * t >= p.wide as f64 || y + dy * t >= p.high as f64 { break } n += 1.0 }
            n
        };
        let (a, b) = (run(0.0, -1.0, true), run(1.0, 1.0, true));
        let (c, d) = (run(-a, -1.0, false), run(1.0 + b, 1.0, false));
        let (e, f) = (run(-a - c, -1.0, true), run(1.0 + b + d, 1.0, true));
        corner([e, c, a + b, d, f]).map(|one| ((b - a) / 2.0 + 0.5, one))
    };
    let step = (p.high / 1000).max(1);
    for y in (0..p.high).step_by(step) {
        let row = &p.dark[y * p.wide..(y + 1) * p.wide];
        let runs: Vec<(usize, usize, bool)> = row.chunk_by(|a, b| a == b).scan(0, |x, r| { let from = *x; *x += r.len(); Some((from, r.len(), r[0])) }).collect();
        for w in runs.windows(5).filter(|w| w[0].2) {
            if corner([w[0].1, w[1].1, w[2].1, w[3].1, w[4].1].map(|n| n as f64)).is_none() { continue }
            let (x, y) = (w[2].0 as f64 + w[2].1 as f64 / 2.0, y as f64 + 0.5);
            let Some((up, _)) = around(x, y, 0.0, 1.0) else { continue };
            let y = y + up - 0.5;
            let Some((side, one)) = around(x.floor() + 0.5, y, 1.0, 0.0) else { continue };
            let x = x.floor() + side;
            match v.iter_mut().find(|(q, s, _)| (q[0] - x).hypot(q[1] - y) < 2.0 * s) {
                Some((q, s, n)) => {
                    let m = *n as f64;
                    *q = [(q[0] * m + x) / (m + 1.0), (q[1] * m + y) / (m + 1.0)];
                    *s = (*s * m + one) / (m + 1.0);
                    *n += 1;
                }
                None => v.push(([x, y], one, 1)),
            }
        }
    }
    // The same text again and again can look like a corner in a row and in a column, but hardly along the diagonals too, where
    // squares inside squares show the same widths as everywhere else
    v.sort_by_cached_key(|c| std::cmp::Reverse(([1.0, -1.0].iter().filter(|d| around(c.0[0].floor() + 0.5, c.0[1].floor() + 0.5, 1.0, **d).is_some()).count(), c.2)));
    v.truncate(12);
    v
}
/// The squares of a code as they lie in the picture, if this map fits: the two dotted lines say so.
fn squares(p: &Ink, m: &Map, n: usize) -> Option<Vec<bool>> {
    let at = |x: usize, y: usize| { let q = placed(m, x as f64 + 0.5, y as f64 + 0.5); p.at(q[0], q[1]) };
    let good = (8..n - 8).filter(|k| at(*k, 6) == (k % 2 == 0)).count() + (8..n - 8).filter(|k| at(6, *k) == (k % 2 == 0)).count();
    if 5 * good < 4 * 2 * (n - 16) { return None }
    Some((0..n * n).map(|k| at(k % n, k / n)).collect())
}
pub enum Read { Text(String, usize, &'static str), Unknown(&'static str) }
fn decoded(f: &Field, dark: &[bool], n: usize) -> Option<Read> {
    let version = (n - 17) / 4;
    let bits = |j: usize| (0..15).fold(0u32, |b, k| { let (x, y) = format_places(n, k)[j]; b | (dark[y * n + x] as u32) << k });
    let all = (0..4).flat_map(|l| (0..8).map(move |m| (l, m)));
    let (far, level, mask) = all.flat_map(|(l, m)| [0, 1].map(|j| ((format_bits(l, m) ^ bits(j)).count_ones(), l, m))).min()?;
    if far > 3 { return None }
    let g = Grid::frame(version);
    let stream: Vec<bool> = g.way().into_iter().map(|k| dark[k] ^ turned(mask, k % n, k / n)).collect();
    let bytes: Vec<u8> = stream.chunks_exact(8).map(|c| c.iter().fold(0, |b, on| b << 1 | *on as u8)).take(whole(version)).collect();
    let (ec, blocks) = BLOCKS[level][version - 1];
    let room = bytes.len() - ec * blocks;
    let (short, long) = (room / blocks, room % blocks);
    let size = |k: usize| short + (k >= blocks - long) as usize;
    let mut parts = vec![vec![]; blocks];
    let mut from = bytes.iter();
    for j in 0..=short { for (k, p) in parts.iter_mut().enumerate() { if j < size(k) { p.push(*from.next()?) } } }
    for _ in 0..ec { for p in parts.iter_mut() { p.push(*from.next()?) } }
    let (mut data, mut wrong) = (vec![], 0);
    for (k, p) in parts.iter_mut().enumerate() { wrong += f.repair(p, ec)?; data.extend(&p[..size(k)]) }
    Some(said(&data, version, wrong, LEVELS[level].0))
}
/// What the repaired bytes say, part by part.
fn said(data: &[u8], version: usize, wrong: usize, level: &'static str) -> Read {
    const SIGNS: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    let mut at = 0;
    let mut take = |n: usize| -> Option<usize> {
        let v = (at + n <= 8 * data.len()).then(|| (at..at + n).fold(0, |v, k| v << 1 | (data[k / 8] >> (7 - k % 8) & 1) as usize));
        at += n;
        v
    };
    let wide = |a: [usize; 3]| a[(version > 9) as usize + (version > 26) as usize];
    let (mut out, mut latin) = (String::new(), false);
    let ends = "This code is damaged in what it says about itself";
    loop {
        let part = (|| -> Option<Result<bool, &'static str>> {
            match take(4).unwrap_or(0) {
                0 => return Some(Ok(false)),
                1 => {
                    let mut n = take(wide([10, 12, 14]))?;
                    while n > 0 { let k = n.min(3); let v = take([4, 7, 10][k - 1])?; out += &format!("{v:0k$}"); n -= k }
                }
                2 => {
                    let mut n = take(wide([9, 11, 13]))?;
                    while n > 1 { let v = take(11)?; out.push(*SIGNS.get(v / 45)? as char); out.push(SIGNS[v % 45] as char); n -= 2 }
                    if n == 1 { out.push(*SIGNS.get(take(6)?)? as char) }
                }
                4 => {
                    let n = take(wide([8, 16, 16]))?;
                    let b: Vec<u8> = (0..n).map(|_| take(8).map(|v| v as u8)).collect::<Option<_>>()?;
                    match String::from_utf8(b) { Ok(t) if !latin => out += &t, Ok(t) => out.extend(t.bytes().map(|b| b as char)), Err(e) => out.extend(e.into_bytes().iter().map(|b| *b as char)) }
                }
                7 => {
                    let v = take(8)?;
                    let v = if v < 128 { v } else if v < 192 { (v & 63) << 8 | take(8)? } else { (v & 31) << 16 | take(16)? };
                    match v { 1 | 3 => latin = true, 26 | 27 | 170 => latin = false, _ => return Some(Err("This code is written with letters of another code than UTF-8, which cannot be read here yet")) }
                }
                5 => {}
                9 => { take(8)?; }
                3 => return Some(Err("This is one of several codes that hold one text together. They cannot be put together here yet")),
                8 => return Some(Err("This code holds Japanese signs in Shift JIS, which cannot be read here yet")),
                _ => return None,
            }
            Some(Ok(true))
        })();
        match part { None => return Read::Unknown(ends), Some(Err(m)) => return Read::Unknown(m), Some(Ok(false)) => return Read::Text(out, wrong, level), Some(Ok(true)) => {} }
    }
}
/// The first code in the picture that can be read.
pub fn read(p: &Ink) -> Option<Read> {
    let (f, c) = (Field::new(), corners(p));
    let mut trios = vec![];
    for i in 0..c.len() { for j in 0..c.len() { for k in 0..c.len() {
        if i == j || i == k || j == k { continue }
        let (a, b, d) = (c[i], c[j], c[k]);
        let (u, v) = ([b.0[0] - a.0[0], b.0[1] - a.0[1]], [d.0[0] - a.0[0], d.0[1] - a.0[1]]);
        let (lu, lv) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
        // Three corners of a square, the first at the right angle, the second to its right
        if u[0] * v[1] - u[1] * v[0] <= 0.0 || lu.min(lv) < 10.0 * a.1 { continue }
        let odd = ((u[0] * v[0] + u[1] * v[1]) / (lu * lv)).abs() + (lu / lv).ln().abs() + (a.1 / b.1).ln().abs() / 2.0 + (a.1 / d.1).ln().abs() / 2.0;
        if odd < 0.9 { trios.push((odd, a, b, d, u, lu)) }
    } } }
    trios.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut unknown = None;
    for (_, a, b, d, u, lu) in trios.into_iter().take(12) {
        // Across a turned corner a straight line is longer
        let lean = (u[0].abs().max(u[1].abs())) / lu;
        let guess = lu / ((a.1 + b.1) / 2.0 * lean) + 7.0;
        let mut sizes: Vec<usize> = (1..=40).map(|v| 4 * v + 17).filter(|n| (*n as f64 / guess).ln().abs() < 0.35).collect();
        sizes.sort_by(|x, y| (*x as f64 - guess).abs().total_cmp(&(*y as f64 - guess).abs()));
        for n in sizes {
            let (lo, hi) = (3.5, n as f64 - 3.5);
            let far = [b.0[0] + d.0[0] - a.0[0], b.0[1] + d.0[1] - a.0[1]];
            let Some(m) = four([[lo, lo], [hi, lo], [lo, hi], [hi, hi]], [a.0, b.0, d.0, far]) else { continue };
            // Seen from the side, the fourth corner is elsewhere: the small target near it shows where
            let tries = std::iter::once(Some(m)).chain([4.0f64, 9.0].map(|reach| {
                if n < 25 { return None }
                let t = n as f64 - 6.5;
                let score = |dx: f64, dy: f64| (-2i32..=2).flat_map(|i| (-2i32..=2).map(move |j| (i, j))).filter(|(i, j)| { let q = placed(&m, t + dx + *i as f64, t + dy + *j as f64); p.at(q[0], q[1]) == (i.abs().max(j.abs()) != 1) }).count();
                let k = (reach * 4.0) as i32;
                let all = (-k..=k).flat_map(|i| (-k..=k).map(move |j| (i as f64 / 4.0, j as f64 / 4.0))).map(|(x, y)| (score(x, y), x, y));
                let best = all.clone().map(|s| s.0).max().filter(|s| *s >= 23)?;
                // The middle of all places that fit equally well, near the one that lies closest
                let near = all.clone().filter(|s| s.0 == best).min_by(|a, b| a.1.hypot(a.2).total_cmp(&b.1.hypot(b.2)))?;
                let same: Vec<_> = all.filter(|s| s.0 == best && (s.1 - near.1).abs() <= 1.0 && (s.2 - near.2).abs() <= 1.0).collect();
                let mid = |f: fn(&(usize, f64, f64)) -> f64| same.iter().map(f).sum::<f64>() / same.len() as f64;
                let q = placed(&m, t + mid(|s| s.1), t + mid(|s| s.2));
                four([[lo, lo], [hi, lo], [lo, hi], [t, t]], [a.0, b.0, d.0, q])
            }));
            for m in tries.flatten() {
                let Some(s) = squares(p, &m, n) else { continue };
                let mirrored = (0..n * n).map(|k| s[k % n * n + k / n]).collect::<Vec<_>>();
                for s in [&s, &mirrored] {
                    match decoded(&f, s, n) { Some(Read::Unknown(m)) => unknown = Some(Read::Unknown(m)), Some(r) => return Some(r), None => {} }
                }
            }
        }
    }
    unknown
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_known_check_bytes() {
        // The example of ISO/IEC 18004, annex I: 01234567 in version 1-M
        let mut data = vec![0x10, 0x20, 0x0c, 0x56, 0x61, 0x80, 0xec, 0x11, 0xec, 0x11, 0xec, 0x11, 0xec, 0x11, 0xec, 0x11];
        let c = checks(&data, 10);
        assert_eq!(c, [0xa5, 0x24, 0xd4, 0xc1, 0xed, 0x36, 0xc7, 0x87, 0x2c, 0x55]);
        data.extend(c);
        let (good, f) = (data.clone(), Field::new());
        for k in [0, 3, 9, 15, 25] { data[k] ^= 0x5a + k as u8 }
        assert_eq!(f.repair(&mut data, 10), Some(5));
        assert_eq!(data, good);
        (0..6).for_each(|k| data[4 * k] ^= 1 + k as u8);
        assert!(f.repair(&mut data, 10).is_none() || data != good);
        assert!(matches!(said(&good[..16], 1, 0, "M"), Read::Text(t, 0, "M") if t == "01234567"));
    }
    #[test]
    fn every_size_and_level_is_read_back() {
        let f = Field::new();
        for version in 1..=40 {
            for level in 0..4 {
                let (ec, blocks) = BLOCKS[level][version - 1];
                let most = whole(version) - ec * blocks - 3;
                let text: Vec<u8> = (0..most).map(|k| b'a' + ((k * k + version + level) % 26) as u8).collect();
                let g = code(&text, level).unwrap();
                assert_eq!(g.n, 4 * version + 17, "{version} {level}");
                assert!(matches!(decoded(&f, &g.dark, g.n), Some(Read::Text(t, 0, l)) if t.as_bytes() == text && l == LEVELS[level].0), "{version} {level}");
            }
        }
    }
}
