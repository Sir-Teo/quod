//! Unpacks `data/facts.pack`. The writer is `scripts/facts/pack.py`; both sides do the
//! same integer steps, so any change must be made in both.
//!
//! Text: context mixing (M. Mahoney, "Adaptive Weighing of Context Models for Lossless
//! Data Compression", 2005) in front of a binary arithmetic coder (Witten, Neal, Cleary,
//! 1987). Yearly histories: differences from a trend, same coder.

use std::collections::HashMap;

static PACK: &[u8] = include_bytes!("../data/facts.pack");

/// Bytes the facts add to the program.
pub fn packed_size() -> usize {
    PACK.len()
}

fn u32_at(b: &[u8], i: usize) -> usize {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize
}

fn section(k: usize) -> (&'static [u8], usize) {
    let n = PACK[6] as usize;
    let mut at = 7 + 8 * n;
    for i in 0..k {
        at += u32_at(PACK, 7 + 8 * i);
    }
    let h = 7 + 8 * k;
    (&PACK[at..at + u32_at(PACK, h)], u32_at(PACK, h + 4))
}

struct Tables {
    sq: [i64; 33],
    stretch: Vec<i32>,
}

/// round(4096 / (1 + e^(-i/2))) for i = -16..16, written out so that no floating point is involved.
const SQ: [i64; 33] = [
    1, 2, 4, 6, 10, 17, 27, 45, 74, 120, 194, 311, 488, 747, 1102, 1546, 2048, 2550, 2994, 3349, 3608, 3785, 3902, 3976, 4022, 4051,
    4069, 4079, 4086, 4090, 4092, 4094, 4095,
];

impl Tables {
    fn new() -> Tables {
        let mut t = Tables { sq: SQ, stretch: vec![2047; 4096] };
        let mut k = 0;
        for x in -2047..2048 {
            let v = t.squash(x) as usize;
            while k <= v && k < 4096 {
                t.stretch[k] = x as i32;
                k += 1;
            }
        }
        t
    }
    fn squash(&self, d: i64) -> i64 {
        let d = d.clamp(-2047, 2047) + 2048;
        let (i, f) = ((d >> 7) as usize, d & 127);
        (self.sq[i] * (128 - f) + self.sq[i + 1] * f + 64) >> 7
    }
}

struct Decoder {
    lo: u32,
    hi: u32,
    x: u32,
    b: &'static [u8],
    at: usize,
}

impl Decoder {
    fn new(b: &'static [u8]) -> Decoder {
        let mut d = Decoder { lo: 0, hi: u32::MAX, x: 0, b, at: 0 };
        for _ in 0..4 {
            d.x = d.x << 8 | d.next();
        }
        d
    }
    fn next(&mut self) -> u32 {
        self.at += 1;
        self.b.get(self.at - 1).copied().unwrap_or(0) as u32
    }
    fn bit(&mut self, p: u32) -> bool {
        let r = self.hi - self.lo;
        let m = self.lo + (r >> 16) * p + (((r & 0xFFFF) * p) >> 16);
        let bit = self.x <= m;
        if bit {
            self.hi = m;
        } else {
            self.lo = m + 1;
        }
        while (self.lo ^ self.hi) >> 24 == 0 {
            self.lo <<= 8;
            self.hi = self.hi << 8 | 255;
            self.x = self.x << 8 | self.next();
        }
        bit
    }
}

const BITS: u32 = 17;
const N: usize = 8;
const K1: u32 = 0x9E37_79B1;

pub(crate) fn text(k: usize) -> String {
    let (b, len) = section(k);
    let t = Tables::new();
    let mut d = Decoder::new(b);
    let mut p = vec![32768u16; 1 << BITS];
    let mut n = vec![0u8; 1 << BITS];
    let mut w = vec![[19660i64; N]; 256];
    let mut out: Vec<u8> = Vec::with_capacity(len);
    let (mut last, mut word, mut col) = (0u32, 0u32, 0u32);
    let (mut above, mut line) = (0..0usize, 0usize);
    while out.len() < len {
        let at = above.start + out.len() - line;
        let up = if at < above.end { out[at] as u32 } else { 0 };
        let ctx = [
            0,
            last & 0xFF,
            last & 0xFFFF,
            last & 0xFF_FFFF,
            last,
            word,
            col.wrapping_mul(256).wrapping_add(last & 0xFF),
            up.wrapping_mul(65536).wrapping_add((last & 0xFF) * 256).wrapping_add(col),
        ];
        let mut h = [0u32; N];
        for i in 0..N {
            h[i] = ctx[i].wrapping_mul(K1).wrapping_add((i as u32).wrapping_mul(0x632B_E5AB));
        }
        let mut c0 = 1usize;
        for _ in 0..8 {
            let mut idx = [0usize; N];
            let mut st = [0i64; N];
            let mut dot = 0i64;
            for i in 0..N {
                idx[i] = ((h[i] ^ (c0 as u32).wrapping_mul(0x2545_F491)).wrapping_mul(K1) >> (32 - BITS)) as usize;
                st[i] = if n[idx[i]] > 0 { t.stretch[(p[idx[i]] >> 4) as usize] as i64 } else { 0 };
                dot += st[i] * w[c0][i];
            }
            let pr = t.squash(dot >> 16);
            let bit = d.bit((pr * 16 + 8).clamp(16, 65520) as u32);
            let err = ((bit as i64) << 12) - pr;
            for i in 0..N {
                w[c0][i] += (st[i] * err * 6 + 512) >> 10;
            }
            for &i in &idx {
                let r = n[i] as u16 + 2;
                if bit {
                    p[i] += (65535 - p[i]) / r;
                } else {
                    p[i] -= p[i] / r;
                }
                if n[i] < 40 {
                    n[i] += 1;
                }
            }
            c0 = c0 * 2 + bit as usize;
        }
        let byte = (c0 & 255) as u32;
        last = last << 8 | byte;
        word = if byte > 47 { word.wrapping_mul(0x2F0B_4C47).wrapping_add(byte + 1) } else { 0 };
        if byte == 9 {
            col += 1;
        }
        out.push(byte as u8);
        if byte == 10 {
            col = 0;
            above = line..out.len() - 1;
            line = out.len();
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

struct Numbers {
    d: Decoder,
    m: HashMap<u32, u32>,
}

impl Numbers {
    fn b(&mut self, ctx: u32) -> bool {
        let p = self.m.entry(ctx).or_insert(32768);
        let bit = self.d.bit((*p).clamp(64, 65472));
        if bit {
            *p += (65535 - *p) >> 5;
        } else {
            *p -= *p >> 5;
        }
        bit
    }
    fn uint(&mut self, ctx: u32) -> (i64, u32) {
        let mut k = 0;
        while k < 62 && self.b(ctx * 4096 + k) {
            k += 1;
        }
        if k == 0 {
            return (0, 0);
        }
        let mut v = 1i64;
        for i in (0..k - 1).rev() {
            let c = if i + 3 >= k { ctx * 4096 + 64 + k * 64 + i } else { 1 << 30 };
            v = v << 1 | self.b(c) as i64;
        }
        (v, k)
    }
}

/// One yearly series: value = m * 10^q, known to half a unit of the last digit.
pub(crate) struct Series {
    pub first: i32,
    pub values: Vec<Option<(i64, i32)>>,
}

/// indicator code -> one entry per country, in table order
pub(crate) fn history(countries: usize) -> HashMap<String, Vec<Option<Series>>> {
    let mut c = Numbers { d: Decoder::new(section(7).0), m: HashMap::new() };
    let n = c.uint(0).0;
    let mut out = HashMap::new();
    for _ in 0..n {
        let l = c.uint(0).0;
        let code: String = (0..l).map(|_| c.uint(0).0 as u8 as char).collect();
        let sig = c.uint(0).0 as i32;
        let emin = -(c.uint(0).0 as i32);
        let trend = c.uint(0).0;
        let base = 1000 * (1 + sig as u32 * 10 + trend as u32);
        let mut all = Vec::with_capacity(countries);
        for _ in 0..countries {
            if !c.b(1) {
                all.push(None);
                continue;
            }
            let first = 1960 + c.uint(2).0 as i32;
            let len = c.uint(2).0;
            let (mut p1, mut p2) = (None::<i64>, None::<i64>);
            let (mut lastk, mut q, mut had) = (0, emin, 1);
            let mut values = Vec::new();
            for _ in 0..len {
                let here = c.b(10 + had);
                had = here as u32;
                if !here {
                    values.push(None);
                    continue;
                }
                if c.b(20) {
                    let up = c.b(21);
                    let by = c.uint(22).0 as i32 + 1;
                    q += if up { by } else { -by };
                }
                let u = 10i64.pow((q + 2) as u32);
                let pred = match (p1, p2) {
                    (None, _) => 0,
                    (Some(a), Some(b)) if trend > 0 => a + ((a - b) * trend).div_euclid(2),
                    (Some(a), _) => a,
                };
                let (mag, k) = c.uint(base + u32::min(lastk, 12));
                let neg = mag != 0 && c.b(base + 20);
                let m = (2 * pred + u).div_euclid(2 * u) + if neg { -mag } else { mag };
                lastk = if p1.is_some() { k } else { 3 };
                p2 = p1;
                p1 = Some(m * u);
                values.push(Some((m, q)));
            }
            all.push(Some(Series { first, values }));
        }
        out.insert(code, all);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn table(name: &str) -> Vec<String> {
        let p = format!("{}/data/{name}.tsv", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(p).unwrap().lines().filter(|l| !l.starts_with('#')).map(str::to_string).collect()
    }

    #[test]
    fn text_sections_equal_the_tables() {
        for (k, n) in ["constants", "elements", "substances", "planets", "countries", "cities"].iter().enumerate() {
            let t = Instant::now();
            let got = text(k);
            println!("{n}: {:?}", t.elapsed());
            let want = table(n);
            assert_eq!(got.lines().count(), want.len(), "{n}");
            for (g, w) in got.lines().zip(&want) {
                assert_eq!(g, w, "{n}");
            }
        }
    }

    #[test]
    fn history_equals_the_table() {
        let isos: Vec<String> = table("countries").iter().map(|l| l.split('\t').next().unwrap().to_string()).collect();
        let t = Instant::now();
        let h = history(isos.len());
        println!("history: {:?}", t.elapsed());
        let mut n = 0;
        for l in table("history") {
            let f: Vec<&str> = l.split('\t').collect();
            let s = h[f[0]][isos.iter().position(|i| i == f[1]).unwrap()].as_ref().unwrap();
            assert_eq!(s.first, f[2].parse::<i32>().unwrap());
            let want: Vec<&str> = f[3].split(' ').collect();
            assert_eq!(want.len(), s.values.len());
            for (w, g) in want.iter().zip(&s.values) {
                match g {
                    None => assert_eq!(*w, "."),
                    Some((m, q)) => {
                        n += 1;
                        // compare as hundredths, exactly
                        let (i, frac) = w.split_once('.').unwrap_or((w, ""));
                        let neg = i.starts_with('-');
                        let v: i64 = i.trim_start_matches('-').parse::<i64>().unwrap() * 100 + format!("{frac:0<2}").parse::<i64>().unwrap();
                        assert_eq!(m * 10i64.pow((q + 2) as u32), if neg { -v } else { v }, "{l}");
                    }
                }
            }
        }
        assert!(n > 100_000, "{n}");
    }
}
