//! A small PNG writer: palette and full colour images, compressed with Huffman codes (RFC 1950, 1951, 2083).
use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct Bits {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}
impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.acc |= v << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    /// Huffman codes go most significant bit first.
    fn code(&mut self, v: u32, n: u32) {
        self.put(v.reverse_bits() >> (32 - n), n);
    }
}
/// Code lengths of a Huffman code, at most `max` bits long.
fn lengths(freq: &[u32], max: u8) -> Vec<u8> {
    let mut f = freq.to_vec();
    loop {
        let mut len = vec![0u8; f.len()];
        let mut heap: BinaryHeap<Reverse<(u64, usize)>> = f.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, &n)| Reverse((n as u64, i))).collect();
        if heap.len() < 2 {
            // a code needs two symbols to be complete
            for i in 0..f.len() { if heap.len() < 2 && f[i] == 0 { heap.push(Reverse((1, i))) } }
        }
        let mut up: Vec<usize> = (0..f.len()).collect();
        while heap.len() > 1 {
            let (Reverse((a, i)), Reverse((b, j))) = (heap.pop().unwrap(), heap.pop().unwrap());
            up.push(up.len());
            let n = up.len() - 1;
            up[i] = n;
            up[j] = n;
            heap.push(Reverse((a + b, n)));
        }
        let mut deep = vec![0u32; up.len()];
        for i in (0..up.len()).rev() { if up[i] != i { deep[i] = deep[up[i]] + 1 } }
        if deep[..f.len()].iter().all(|d| *d <= max as u32) {
            for (l, d) in len.iter_mut().zip(&deep) { *l = *d as u8 }
            return len;
        }
        // too deep: flatten the counts and try again
        for x in &mut f { if *x > 0 { *x = (*x >> 1) | 1 } }
    }
}
/// The canonical code words for given lengths (RFC 1951, 3.2.2).
fn words(len: &[u8]) -> Vec<u32> {
    let mut n = [0u32; 17];
    for l in len { n[*l as usize] += 1 }
    n[0] = 0;
    let (mut c, mut next) = (0, [0u32; 17]);
    for b in 1..17 { c = (c + n[b - 1]) << 1; next[b] = c }
    len.iter().map(|&l| if l == 0 { 0 } else { next[l as usize] += 1; next[l as usize] - 1 }).collect()
}
/// Which length code covers `len`, with its extra bits.
fn len_code(len: usize) -> (usize, u32, u32) {
    if len == 258 { return (285, 0, 0) }
    let (mut c, mut base, mut extra) = (257, 3, 0);
    while len >= base + (1 << extra) {
        base += 1 << extra;
        c += 1;
        if c >= 265 && (c - 265) % 4 == 0 { extra += 1 }
    }
    (c, (len - base) as u32, extra)
}
fn dist_code(dist: usize) -> (usize, u32, u32) {
    let (mut c, mut base, mut extra) = (0, 1, 0);
    while dist >= base + (1 << extra) {
        base += 1 << extra;
        c += 1;
        if c >= 4 && c % 2 == 0 { extra += 1 }
    }
    (c, (dist - base) as u32, extra)
}
/// Compress in the zlib format, one block with its own Huffman codes per 64k tokens.
pub fn deflate(d: &[u8]) -> Vec<u8> {
    let mut b = Bits { out: vec![0x78, 0x01], acc: 0, n: 0 };
    let mut last = vec![usize::MAX; 1 << 15];
    // (0, byte) or (length, distance)
    let mut toks: Vec<(u16, u16)> = vec![];
    let mut i = 0;
    while i < d.len() {
        let (mut len, mut dist) = (0, 0);
        if i + 4 <= d.len() {
            let h = (u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]).wrapping_mul(2_654_435_761) >> 17) as usize;
            let p = last[h];
            last[h] = i;
            if p != usize::MAX && i - p <= 32_768 {
                while len < 258 && i + len < d.len() && d[p + len] == d[i + len] { len += 1 }
                dist = i - p;
            }
        }
        if len >= 4 { toks.push((len as u16, (dist - 1) as u16)); i += len } else { toks.push((0, d[i] as u16)); i += 1 }
        if toks.len() == 65_536 && i < d.len() { block(&mut b, &toks, false); toks.clear() }
    }
    block(&mut b, &toks, true);
    b.put(0, 7);
    let (mut x, mut y) = (1u32, 0u32);
    for v in d { x = (x + *v as u32) % 65_521; y = (y + x) % 65_521 }
    b.out.extend((y << 16 | x).to_be_bytes());
    b.out
}
fn block(b: &mut Bits, toks: &[(u16, u16)], end: bool) {
    let (mut fl, mut fd) = (vec![0u32; 286], vec![0u32; 30]);
    fl[256] = 1;
    for &(l, v) in toks {
        if l == 0 { fl[v as usize] += 1 } else { fl[len_code(l as usize).0] += 1; fd[dist_code(v as usize + 1).0] += 1 }
    }
    let (ll, ld) = (lengths(&fl, 15), lengths(&fd, 15));
    // the lengths themselves, with runs of zeros shortened
    let all: Vec<u8> = ll.iter().chain(&ld).copied().collect();
    let mut runs: Vec<(usize, u32, u32)> = vec![];
    let mut i = 0;
    while i < all.len() {
        let n = all[i..].iter().take_while(|x| **x == 0).count().min(138);
        if n >= 11 { runs.push((18, n as u32 - 11, 7)); i += n }
        else if n >= 3 { runs.push((17, n as u32 - 3, 3)); i += n }
        else { runs.push((all[i] as usize, 0, 0)); i += 1 }
    }
    let mut fc = vec![0u32; 19];
    for r in &runs { fc[r.0] += 1 }
    let lc = lengths(&fc, 7);
    let (wl, wd, wc) = (words(&ll), words(&ld), words(&lc));
    b.put(end as u32, 1);
    b.put(2, 2);
    b.put(286 - 257, 5);
    b.put(30 - 1, 5);
    b.put(19 - 4, 4);
    for k in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15] { b.put(lc[k] as u32, 3) }
    for (c, v, n) in runs { b.code(wc[c], lc[c] as u32); b.put(v, n) }
    for &(l, v) in toks {
        if l == 0 { b.code(wl[v as usize], ll[v as usize] as u32); continue }
        let (c, e, n) = len_code(l as usize);
        b.code(wl[c], ll[c] as u32);
        b.put(e, n);
        let (c, e, n) = dist_code(v as usize + 1);
        b.code(wd[c], ld[c] as u32);
        b.put(e, n);
    }
    b.code(wl[256], ll[256] as u32);
}
fn crc(d: impl Iterator<Item = u8>) -> u32 {
    !d.fold(!0u32, |c, b| (0..8).fold(c ^ b as u32, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }))
}
fn file(w: usize, h: usize, kind: u8, extra: &[(&[u8; 4], &[u8])], raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut chunk = |t: &[u8; 4], d: &[u8]| {
        out.extend((d.len() as u32).to_be_bytes());
        out.extend(t);
        out.extend(d);
        out.extend(crc(t.iter().chain(d).copied()).to_be_bytes());
    };
    let mut head = [(w as u32).to_be_bytes(), (h as u32).to_be_bytes()].concat();
    head.extend([8, kind, 0, 0, 0]);
    chunk(b"IHDR", &head);
    for (t, d) in extra { chunk(t, d) }
    chunk(b"IDAT", &deflate(raw));
    chunk(b"IEND", &[]);
    out
}
/// An image of palette indices, top row first. Index 0 is fully transparent.
pub fn palette(w: usize, h: usize, px: &[u8], pal: &[[u8; 3]]) -> Vec<u8> {
    let raw: Vec<u8> = px.chunks(w).flat_map(|r| std::iter::once(0).chain(r.iter().copied())).collect();
    file(w, h, 3, &[(b"PLTE", &pal.concat()), (b"tRNS", &[0])], &raw)
}
/// A full colour image with transparency, top row first.
pub fn rgba(w: usize, h: usize, px: &[[u8; 4]]) -> Vec<u8> {
    let flat = px.as_flattened();
    let none = vec![0u8; w * 4];
    let mut raw = Vec::with_capacity(flat.len() + h);
    for y in 0..h {
        let row = &flat[y * w * 4..(y + 1) * w * 4];
        let up = if y == 0 { &none[..] } else { &flat[(y - 1) * w * 4..y * w * 4] };
        // the filter whose differences are smallest in all
        let make = |f: u8| -> Vec<u8> {
            row.iter().enumerate().map(|(i, &x)| {
                let (a, b, c) = (if i < 4 { 0 } else { row[i - 4] } as i32, up[i] as i32, if i < 4 { 0 } else { up[i - 4] } as i32);
                let p = match f { 1 => a, 2 => b, 3 => (a + b) / 2, 4 => { let p = a + b - c; let (u, v, w) = ((p - a).abs(), (p - b).abs(), (p - c).abs()); if u <= v && u <= w { a } else if v <= w { b } else { c } } _ => 0 };
                x.wrapping_sub(p as u8)
            }).collect()
        };
        let best = [1u8, 2, 4].map(|f| (f, make(f))).into_iter().min_by_key(|(_, r)| r.iter().map(|x| (*x as i8).unsigned_abs() as u64).sum::<u64>()).unwrap();
        raw.push(best.0);
        raw.extend(best.1);
    }
    file(w, h, 6, &[], &raw)
}
/// The same image with at most 255 colours, the ones it has most of. A quarter to a sixth of the size.
pub fn few(w: usize, h: usize, px: &[[u8; 4]]) -> Vec<u8> {
    // Sixteen steps for the edges, 32 for every colour; what is clear has no colour at all
    let coarse = |p: &[u8; 4]| if p[3] < 8 { [0; 4] } else { [p[0] >> 3, p[1] >> 3, p[2] >> 3, p[3] >> 4] };
    let mut count = std::collections::BTreeMap::<[u8; 4], u32>::new();
    for p in px { *count.entry(coarse(p)).or_default() += 1 }
    let mut top: Vec<_> = count.iter().map(|(c, n)| (*n, *c)).collect();
    top.sort_by(|a, b| b.cmp(a));
    top.truncate(255);
    let far = |a: &[u8; 4], b: &[u8; 4]| (0..4).map(|k| (a[k] as i32 - b[k] as i32).pow(2) * if k == 3 { 4 } else { 1 }).sum::<i32>();
    for (c, n) in &mut count { *n = (0..top.len()).min_by_key(|k| far(c, &top[*k].1)).unwrap_or(0) as u32 }
    let raw: Vec<u8> = px.chunks(w).flat_map(|r| std::iter::once(0).chain(r.iter().map(|p| count[&coarse(p)] as u8))).collect();
    let pal: Vec<u8> = top.iter().flat_map(|(_, c)| [c[0], c[1], c[2]].map(|x| x << 3 | x >> 2)).collect();
    let clear: Vec<u8> = top.iter().map(|(_, c)| c[3] << 4 | c[3]).collect();
    file(w, h, 3, &[(b"PLTE", &pal), (b"tRNS", &clear)], &raw)
}
