//! DEFLATE (RFC 1951), both ways.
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
/// Most codes are found with one look at the next bits; the few that are longer, one bit at a time.
const LOOK: u32 = 9;
/// Symbols by code length, for canonical decoding.
struct Tree {
    count: [u16; 16],
    symbol: Vec<u16>,
    /// For each value of the next bits, the symbol and the length of its code. A length of 0: longer, or no code.
    fast: Vec<(u16, u8)>,
}
impl Tree {
    fn new(l: &[u8]) -> Tree {
        let mut count = [0u16; 16];
        l.iter().filter(|x| **x > 0).for_each(|x| count[*x as usize] += 1);
        let mut v: Vec<(u8, u16)> = l.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, x)| (*x, i as u16)).collect();
        v.sort();
        let mut fast = vec![(0u16, 0u8); 1 << LOOK];
        let (mut code, mut before) = (0u32, 0u8);
        for (n, s) in &v {
            code <<= n - before;
            before = *n;
            if *n as u32 > LOOK || code >> n != 0 {
                break;
            }
            // The first bit of a code is the lowest of the next bits
            let low = (code.reverse_bits() >> (32 - *n as u32)) as usize;
            fast.iter_mut().skip(low).step_by(1 << n).for_each(|f| *f = (*s, *n));
            code += 1;
        }
        Tree { count, symbol: v.into_iter().map(|x| x.1).collect(), fast }
    }
    fn read(&self, r: &mut In) -> Result<usize, String> {
        while r.n < LOOK && r.i < r.s.len() {
            r.acc |= (r.s[r.i] as u32) << r.n;
            r.i += 1;
            r.n += 8;
        }
        let (s, n) = self.fast[(r.acc & ((1 << LOOK) - 1)) as usize];
        if n > 0 && n as u32 <= r.n {
            r.acc >>= n;
            r.n -= n as u32;
            return Ok(s as usize);
        }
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
            // The rest of the byte is skipped, and whole bytes that were looked at are given back
            r.i -= r.n as usize / 8;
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

/// The sums of check of PNG, ZIP and gzip, and of zlib.
pub fn crc32(b: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let (mut t, mut k) = ([0u32; 256], 0);
        while k < 256 {
            let (mut c, mut j) = (k as u32, 0);
            while j < 8 {
                c = if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
                j += 1;
            }
            t[k] = c;
            k += 1;
        }
        t
    };
    !b.iter().fold(!0u32, |c, x| TABLE[((c ^ *x as u32) & 255) as usize] ^ (c >> 8))
}
pub fn adler32(b: &[u8]) -> u32 {
    let (mut x, mut y) = (1u32, 0u32);
    for c in b.chunks(5000) {
        for v in c {
            x += *v as u32;
            y += x;
        }
        (x, y) = (x % 65521, y % 65521);
    }
    y << 16 | x
}
/// DEFLATE in the wrapping of zlib (RFC 1950).
pub fn zlib(b: &[u8]) -> Vec<u8> {
    [&[0x78, 0x9c], &deflate(b)[..], &adler32(b).to_be_bytes()].concat()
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
        vec![vec![], vec![7], b"abcabcabcabcabcabcabcabcabcabc".to_vec(), vec![0; 100_000], include_bytes!("flate.rs").to_vec(), noise, mixed, skew]
    }
    #[test]
    fn there_and_back() {
        for s in samples() {
            let d = deflate(&s);
            assert_eq!(inflate(&d, s.len()).unwrap(), s, "{} bytes", s.len());
        }
        let me = include_bytes!("flate.rs");
        assert!(deflate(me).len() * 5 < me.len() * 2);
    }
    #[test]
    fn damaged_data_is_an_error() {
        let d = deflate(include_bytes!("flate.rs"));
        for k in 0..400 {
            let mut e = d.clone();
            let i = k * 31 % e.len();
            e[i] ^= 1 << (k % 8);
            e.truncate(e.len() - k % 50);
            let _ = inflate(&e, 1 << 20);
        }
        assert!(inflate(&d[..100], 1 << 20).is_err() && inflate(&d, 10).is_err() && inflate(&[], 10).is_err());
    }
    #[test]
    fn fixed_and_stored_blocks() {
        // Stored blocks between compressed ones, by zlib with a flush after each part
        let text = "stored between two others, ".repeat(3);
        assert_eq!(inflate(b"\x2a\x2e\xc9\x2f\x4a\x4d\x51\x48\x4a\x2d\x29\x4f\x4d\xcd\x53\x28\x29\xcf\x57\xc8\x2f\xc9\x48\x2d\x2a\xd6\x51\x28\x26\x4b\x0a\x00\x00\x00\xff\xff\xa2\xba\x14\x00\x00\x00\xff\xff\x4b\xcd\x4b\x01\x00", 200).unwrap(), [&text, &text[..], "end"].concat().as_bytes());
        // Written by zlib with strategy Z_FIXED, and with level 0
        assert_eq!(inflate(&[0x4b, 0x4c, 0x4a, 0x4e, 0x49, 0x4d, 0x4b, 0xcf, 0x48, 0x84, 0xd2, 0x00], 99).unwrap(), b"abcdefghabcdefgh");
        assert_eq!(inflate(&[1, 3, 0, 252, 255, b'a', b'b', b'c'], 99).unwrap(), b"abc");
    }
}
