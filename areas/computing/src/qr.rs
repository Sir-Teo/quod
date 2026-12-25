//! QR codes after ISO/IEC 18004: bytes, level M (some 15 % of it may be dirty), up to 57 squares a side.
use crate::list;
use quod_area::{Cx, No, Out, R, say};
use quod_expr::Expr;

/// Of the versions 1 to 15 at level M: check bytes in each block, and blocks.
const LEVEL_M: [(usize, usize); 15] = [(10, 1), (16, 1), (26, 1), (18, 2), (24, 2), (16, 4), (18, 4), (22, 4), (22, 5), (26, 5), (30, 5), (22, 8), (22, 9), (24, 9), (24, 10)];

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
    let step = (last - 6).div_ceil(2 * (n - 1)) * 2;
    let mut v: Vec<usize> = (0..n - 1).map(|k| last - k * step).chain([6]).collect();
    v.reverse();
    v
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
    fn format(&mut self, mask: u32) {
        // Level M has the bits 00, so only the mask is written
        let rest = (0..10).fold(mask, |r, _| (r << 1) ^ ((r >> 9) * 0x537));
        let bits = (mask << 10 | rest) ^ 0x5412;
        let (n, bit) = (self.n, |k: usize| bits >> k & 1 == 1);
        for k in 0..15 {
            let (x, y) = match k { 0..=5 => (8, k), 6 | 7 => (8, k + 1), 8 => (7, 8), _ => (14 - k, 8) };
            self.set(x, y, bit(k));
            let (x, y) = if k < 8 { (n - 1 - k, 8) } else { (8, n - 15 + k) };
            self.set(x, y, bit(k));
        }
        self.set(8, n - 8, true);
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
        g.format(0);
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
    fn fill(&mut self, bytes: &[u8]) {
        let n = self.n;
        let (mut k, mut right, mut up) = (0, n - 1, true);
        while right >= 1 {
            if right == 6 {
                right = 5;
            }
            for v in 0..n {
                let y = if up { n - 1 - v } else { v };
                for x in [right, right - 1] {
                    if !self.fixed[y * n + x] && k < 8 * bytes.len() {
                        self.dark[y * n + x] = bytes[k / 8] >> (7 - k % 8) & 1 == 1;
                        k += 1;
                    }
                }
            }
            up = !up;
            if right < 2 { break }
            right -= 2;
        }
    }
    fn mask(&mut self, m: u32) {
        for (x, y) in (0..self.n).flat_map(|x| (0..self.n).map(move |y| (x, y))) {
            let turn = match m { 0 => (x + y) % 2, 1 => y % 2, 2 => x % 3, 3 => (x + y) % 3, 4 => (x / 3 + y / 2) % 2, 5 => x * y % 2 + x * y % 3, 6 => (x * y % 2 + x * y % 3) % 2, _ => ((x + y) % 2 + x * y % 3) % 2 } == 0;
            let k = y * self.n + x;
            self.dark[k] ^= turn && !self.fixed[k];
        }
        self.format(m);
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
/// Nothing if the text is too long.
fn code(text: &[u8]) -> Option<Grid> {
    let (version, whole, (ec, blocks)) = (1..=15).find_map(|v| {
        // What is left when the fixed patterns are gone, in bytes
        let t = v / 7 + 2;
        let bits = (16 * v + 128) * v + 64 - if v >= 2 { (25 * t - 10) * t - 55 } else { 0 } - if v >= 7 { 36 } else { 0 };
        let (whole, m) = (bits / 8, LEVEL_M[v - 1]);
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
    (0..8).map(|m| { let mut g = Grid::frame(version); g.fill(&out); g.mask(m); g }).min_by_key(Grid::penalty)
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let text = a[0].as_str().unwrap_or("");
    let Some(g) = code(text.as_bytes()) else { return cx.refuse(No::Unsupported, "This text is too long: a code of the largest size drawn here holds 412 bytes") };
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
    cx.note(say!("It holds exactly this text: {text}. Try it with a telephone before you print it. It is {n} squares wide, and some 15 % of it may be dirty or torn", text, n = n));
    cx.note("Everything is inside the picture itself: it goes through no server, it cannot expire and nobody counts who reads it");
    let edge = || list(vec![Expr::from(-4), Expr::from(n + 4)]);
    Ok(Out::Done(Expr::call("Graphics", vec![list(v), Expr::call("Rule", vec![Expr::sym("PlotRange"), list(vec![edge(), edge()])])])))
}
/// The text as it was typed, with or without quotes.
pub fn text(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = t.strip_prefix(['"', '“']).and_then(|t| t.strip_suffix(['"', '”'])).unwrap_or(t);
    (!t.is_empty() && !t.starts_with("for ")).then(|| Expr::str(t))
}
#[cfg(test)]
mod tests {
    #[test]
    fn the_known_check_bytes() {
        // The example of ISO/IEC 18004, annex I: 01234567 in version 1-M
        let data = [0x10, 0x20, 0x0c, 0x56, 0x61, 0x80, 0xec, 0x11, 0xec, 0x11, 0xec, 0x11, 0xec, 0x11, 0xec, 0x11];
        assert_eq!(super::checks(&data, 10), [0xa5, 0x24, 0xd4, 0xc1, 0xed, 0x36, 0xc7, 0x87, 0x2c, 0x55]);
    }
}
