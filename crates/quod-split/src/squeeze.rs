//! Packs a module for `quod-unpack`, which says how it is done: a third smaller than a server's gzip, which is a second of waiting
//! on a phone. Here the ways to write something down are weighed against each other.
use quod_unpack::{learn, Lengths, Model, Place, Track, Unpack, AFTER, BLOCK, P};

/// The longest piece that is pointed at.
const LONG: usize = 273;
/// A piece as long as this is taken without looking for something better.
const ENOUGH: usize = 128;
/// So many candidates are looked at for a place.
const DEPTH: usize = 200;
/// So far ahead the cheapest way is looked for, before it is written down.
const AHEAD: usize = 2048;
const NONE: u32 = !0;

/// Where the bits go: into the file, or only to be counted.
trait Bits {
    fn bit(&mut self, p: &mut P, b: bool);
    fn even(&mut self, v: u32, n: u32);
    /// A number of `n` bits, the highest first; each bit has a context made of those before it.
    fn tree(&mut self, p: &mut [P], n: u32, v: u32) {
        let mut m = 1;
        for k in (0..n).rev() {
            let b = v >> k & 1;
            self.bit(&mut p[m], b == 1);
            m = m * 2 + b as usize;
        }
    }
    /// The same with the lowest bit first.
    fn low(&mut self, p: &mut [P], n: u32, v: u32) {
        let mut m = 1;
        for k in 0..n {
            let b = v >> k & 1;
            self.bit(&mut p[m], b == 1);
            m = m * 2 + b as usize;
        }
    }
}
struct Coder {
    low: u64,
    range: u32,
    first: u8,
    held: u64,
    out: Vec<u8>,
}
impl Coder {
    fn new() -> Coder {
        Coder { low: 0, range: !0, first: 0, held: 1, out: vec![] }
    }
    fn shift(&mut self) {
        if self.low < 0xff00_0000 || self.low > 0xffff_ffff {
            let more = (self.low >> 32) as u8;
            self.out.push(self.first.wrapping_add(more));
            (1..self.held).for_each(|_| self.out.push(0xffu8.wrapping_add(more)));
            (self.held, self.first) = (0, (self.low >> 24) as u8);
        }
        self.held += 1;
        self.low = (self.low & 0xff_ffff) << 8;
    }
    fn room(&mut self) {
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.shift();
        }
    }
    fn end(mut self) -> Vec<u8> {
        (0..5).for_each(|_| self.shift());
        // The first byte is always 0
        self.out.split_off(1)
    }
}
impl Bits for Coder {
    fn bit(&mut self, p: &mut P, b: bool) {
        let to = (self.range >> 12) * *p as u32;
        if b {
            self.low += to as u64;
            self.range -= to;
        } else {
            self.range = to;
        }
        learn(p, b);
        self.room();
    }
    fn even(&mut self, v: u32, n: u32) {
        for k in (0..n).rev() {
            self.range >>= 1;
            self.low += if v >> k & 1 == 1 { self.range as u64 } else { 0 };
            self.room();
        }
    }
}
/// What something would cost, in 64ths of a bit.
struct Count<'a>(u32, &'a [u32]);
impl Bits for Count<'_> {
    fn bit(&mut self, p: &mut P, b: bool) {
        self.0 += self.1[if b { 4096 - *p } else { *p } as usize >> 2];
    }
    fn even(&mut self, _: u32, n: u32) {
        self.0 += 64 * n;
    }
}

fn put(x: &mut Lengths, o: &mut impl Bits, l: usize, at: usize) {
    let l = l as u32 - 2;
    o.bit(&mut x.how[0], l > 7);
    if l < 8 { return o.tree(&mut x.short[at], 3, l); }
    o.bit(&mut x.how[1], l > 15);
    if l < 16 { o.tree(&mut x.middle[at], 3, l - 8) } else { o.tree(&mut x.long, 8, l - 16) }
}
#[derive(Clone, Copy)]
enum Act {
    Byte,
    /// A piece of this length from this distance, less one.
    Piece(u32, u32),
    /// A piece from the distance that was used last, or before that.
    Old(u32, u32),
    /// One byte from the last distance.
    One,
}
fn after(state: usize, a: Act) -> usize {
    match a { Act::Byte => AFTER[state], Act::Piece(..) => 3, Act::Old(..) => 4, Act::One => 5 }
}
/// The highest two bits of a distance and how many follow them.
fn slot(d: u32) -> u32 {
    if d < 4 { d } else { let n = 31 - d.leading_zeros(); 2 * n + (d >> (n - 1) & 1) }
}
/// The same model as the reader's, on the writing side.
trait Write {
    fn write_byte(&mut self, o: &mut impl Bits, d: &[u8], i: usize, state: usize, last: u32, t: Place);
    fn distance(&mut self, o: &mut impl Bits, l: usize, d: u32);
    fn rest(&mut self, o: &mut impl Bits, s: u32, d: u32);
    /// That a piece comes and from which distance, without its length.
    fn kind(&mut self, o: &mut impl Bits, state: usize, a: Act, t: Place);
}
impl Write for Model {
    fn write_byte(&mut self, o: &mut impl Bits, d: &[u8], i: usize, state: usize, last: u32, t: Place) {
        o.bit(&mut self.piece[state * 256 + t.choice()], false);
        let p = &mut self.byte[t.byte(if i > 0 { d[i - 1] } else { 0 })];
        if state < 3 { return o.tree(p, 8, d[i] as u32); }
        // The byte that would have gone on with the last piece is not this one: it says something as long as the bits agree
        let (not, mut same, mut m) = (d[i - 1 - last as usize] as usize, true, 1);
        for k in (0..8).rev() {
            let (b, n) = ((d[i] >> k & 1) as usize, not >> k & 1);
            o.bit(&mut p[if same { 0x100 + 0x100 * n } else { 0 } + m], b == 1);
            same &= b == n;
            m = 2 * m + b;
        }
    }
    fn distance(&mut self, o: &mut impl Bits, l: usize, d: u32) {
        let s = slot(d);
        o.tree(&mut self.slot[(l - 2).min(3)], 6, s);
        self.rest(o, s, d);
    }
    fn rest(&mut self, o: &mut impl Bits, s: u32, d: u32) {
        if s < 4 { return; }
        let n = s / 2 - 1;
        let r = d - ((2 | s & 1) << n);
        if s < 14 { return o.low(&mut self.middle[s as usize], n, r); }
        o.even(r >> 4, n - 4);
        o.low(&mut self.low, 4, r & 15);
    }
    fn kind(&mut self, o: &mut impl Bits, state: usize, a: Act, t: Place) {
        let at = state * 256 + t.choice();
        o.bit(&mut self.piece[at], true);
        o.bit(&mut self.old[at], !matches!(a, Act::Piece(..)));
        let which = match a { Act::Old(k, _) => k, Act::One => 0, _ => return };
        o.bit(&mut self.newest[state], which > 0);
        if which == 0 { return o.bit(&mut self.one[at], !matches!(a, Act::One)); }
        o.bit(&mut self.second[state], which > 1);
        if which > 1 { o.bit(&mut self.third[state], which > 2); }
    }
}

/// The places where what stands at a place stood before: for each length the nearest one. A tree of places for each beginning of
/// three bytes, sorted by what follows.
struct Places {
    two: Vec<u32>,
    three: Vec<u32>,
    tree: Vec<u32>,
}
impl Places {
    fn look(&mut self, d: &[u8], i: usize, found: &mut Vec<(u32, u32)>) {
        found.clear();
        let most = (d.len() - i).min(LONG);
        if most < 3 { return; }
        let mut best = 1;
        let near = std::mem::replace(&mut self.two[(d[i] as usize) << 8 | d[i + 1] as usize], i as u32);
        if near != NONE {
            best = (0..most).take_while(|k| d[near as usize + k] == d[i + k]).count();
            found.push((best as u32, i as u32 - near - 1));
        }
        let h = ((d[i] as u32 | (d[i + 1] as u32) << 8 | (d[i + 2] as u32) << 16).wrapping_mul(0x9e37_79b1) >> 12) as usize;
        let mut at = std::mem::replace(&mut self.three[h], i as u32);
        let (mut more, mut less, mut a, mut b) = (2 * i, 2 * i + 1, 0, 0);
        for n in 0.. {
            if at == NONE || n == DEPTH {
                (self.tree[more], self.tree[less]) = (NONE, NONE);
                return;
            }
            let q = at as usize;
            let mut l = a.min(b);
            while l < most && d[q + l] == d[i + l] { l += 1; }
            if l > best {
                best = l;
                found.push((l as u32, (i - q - 1) as u32));
            }
            if l >= most.min(ENOUGH) {
                (self.tree[more], self.tree[less]) = (self.tree[2 * q], self.tree[2 * q + 1]);
                return;
            }
            if d[q + l] < d[i + l] {
                self.tree[more] = at;
                (more, a) = (2 * q + 1, l);
                at = self.tree[more];
            } else {
                self.tree[less] = at;
                (less, b) = (2 * q, l);
                at = self.tree[less];
            }
        }
    }
}
/// The cheapest way to a place, as far as it is known.
#[derive(Clone, Copy)]
struct Way {
    cost: u32,
    from: usize,
    act: Act,
    old: [u32; 4],
    state: usize,
}
/// The packed form. It is unpacked again here, and what does not come back is an error and no file.
pub fn squeeze(d: &[u8]) -> Vec<u8> {
    let out = pack(d);
    let mut u = Unpack::default();
    u.held.clone_from(&out);
    while u.block().is_some() {}
    assert!(u.is_done() && u.out == d, "a module of {} bytes does not come back from its packed form", d.len());
    out
}
fn pack(d: &[u8]) -> Vec<u8> {
    let price: Vec<u32> = (0..=1024).map(|p| ((1024.0 / f64::max(p as f64, 0.5)).log2() * 64.0).round() as u32).collect();
    let mut t = Track::new();
    let tracks: Vec<Place> = d.iter().map(|b| { let now = t.now; t.next(*b); now }).collect();
    let mut places = Places { two: vec![NONE; 1 << 16], three: vec![NONE; 1 << 20], tree: vec![NONE; 2 * d.len()] };
    let mut m = Model::default();
    let mut out = [&(d.len() as u32).to_le_bytes()[..], &crate::number(d).to_be_bytes()].concat();
    let (mut old, mut state, mut found) = ([0u32; 4], 0, vec![]);
    for (n, block) in d.chunks(BLOCK).enumerate() {
        let (mut i, end) = (n * BLOCK, n * BLOCK + block.len());
        let mut o = Coder::new();
        while i < end {
            let mut stop = (end - i).min(AHEAD);
            let mut ways = vec![Way { cost: NONE, from: 0, act: Act::Byte, old, state }; stop + LONG + 1];
            ways[0].cost = 0;
            let slots: Vec<u32> = (0..256).map(|k| { let mut c = Count(0, &price); c.tree(&mut m.slot[k / 64], 6, k as u32 % 64); c.0 }).collect();
            let mut j = 0;
            while j < stop {
                let (p, from, t) = (i + j, ways[j], tracks[i + j]);
                places.look(d, p, &mut found);
                let mut try_ = |l: usize, cost: u32, act: Act, old: [u32; 4]| {
                    if from.cost + cost < ways[j + l].cost { ways[j + l] = Way { cost: from.cost + cost, from: j, act, old, state: after(from.state, act) }; }
                };
                let count = |f: &mut dyn FnMut(&mut Count)| { let mut c = Count(0, &price); f(&mut c); c.0 };
                try_(1, count(&mut |c| m.write_byte(c, d, p, from.state, from.old[0], t)), Act::Byte, from.old);
                let most = (end - p).min(LONG);
                let mut long = 0;
                for (k, &o) in from.old.iter().enumerate().filter(|o| (*o.1 as usize) < p) {
                    let l = (0..most).take_while(|l| d[p + l] == d[p + l - 1 - o as usize]).count();
                    if k == 0 && l > 0 { try_(1, count(&mut |c| m.kind(c, from.state, Act::One, t)), Act::One, from.old); }
                    if l < 2 { continue; }
                    let (base, mut now) = (count(&mut |c| m.kind(c, from.state, Act::Old(k as u32, 2), t)), from.old);
                    now[..=k].rotate_right(1);
                    for l in 2..=l { try_(l, base + count(&mut |c| put(&mut m.lengths[1], c, l, t.length())), Act::Old(k as u32, l as u32), now); }
                    long = long.max(l);
                }
                let base = count(&mut |c| m.kind(c, from.state, Act::Piece(0, 0), t));
                let mut l = 2;
                for &(to, dist) in &found {
                    // The tree looks beyond the end of a block, a piece does not go there
                    let to = (to as usize).min(most);
                    let s = slot(dist);
                    let far = base + count(&mut |c| m.rest(c, s, dist));
                    while l <= to {
                        try_(l, far + slots[(l - 2).min(3) * 64 + s as usize] + count(&mut |c| put(&mut m.lengths[0], c, l, t.length())), Act::Piece(l as u32, dist), [dist, from.old[0], from.old[1], from.old[2]]);
                        l += 1;
                    }
                    long = long.max(to);
                }
                j += 1;
                if long >= ENOUGH {
                    (j..j - 1 + long).for_each(|z| places.look(d, i + z, &mut found));
                    (stop, j) = (j - 1 + long, usize::MAX);
                }
            }
            let (mut way, mut k) = (vec![], stop);
            while k > 0 {
                way.push((ways[k].from, ways[k].act));
                k = ways[k].from;
            }
            for &(from, a) in way.iter().rev() {
                let (p, t) = (i + from, tracks[i + from]);
                if !matches!(a, Act::Byte) { m.kind(&mut o, state, a, t); }
                match a {
                    Act::Byte => m.write_byte(&mut o, d, p, state, old[0], t),
                    Act::Piece(l, dist) => {
                        put(&mut m.lengths[0], &mut o, l as usize, t.length());
                        m.distance(&mut o, l as usize, dist);
                        old = [dist, old[0], old[1], old[2]];
                    }
                    Act::Old(k, l) => {
                        put(&mut m.lengths[1], &mut o, l as usize, t.length());
                        old[..=k as usize].rotate_right(1);
                    }
                    Act::One => {}
                }
                state = after(state, a);
            }
            i += stop;
        }
        let b = o.end();
        out.extend((b.len() as u32).to_le_bytes());
        out.extend(b);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A module that has an instruction of every kind, many times with other numbers.
    fn module() -> Vec<u8> {
        let (mut code, mut x) = (vec![], 7u32);
        for _ in 0..3000 {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let n = (x >> 16) as u8;
            let body: &[u8] = match x >> 28 {
                0 => &[0x41, 0x80 | n, n & 127], 1 => &[0x28, 2, n & 127], 2 => &[0x10, 0x80 | n, 1], 3 => &[0x0e, 2, 0, 1, 0], 4 => &[0x44, n, 0, 0x41, 0, 0, 0, 0, n],
                5 => &[0xfc, 10, 0, 0], 6 => &[0xfc, 11, 0], 7 => &[0x42, 0xff, 0x80 | n, 0], 8 => &[0x11, n & 7, 0], 9 => &[0x43, 1, 2, 3, n], 10 => &[0x02, 0x40, 0x0c, 0, 0x0b], 11 => &[0xfc, 2], _ => &[0x20, n & 15, 0x6a],
            };
            code.extend(body);
        }
        code.push(0x0b);
        let mut one = vec![];
        crate::u(&mut one, code.len() as u64 + 3);
        one.extend([1, 2, 0x7f]);
        one.extend(&code);
        let mut all = b"\0asm\x01\0\0\0".to_vec();
        crate::section(&mut all, 1, &[1, 0x60, 0, 0]);
        crate::section(&mut all, 10, &[&[5][..], &one, &[2, 0, 0x0b], &one, &[5, 0, 0x41, 0x80, 1, 0x0b], &one].concat());
        crate::section(&mut all, 11, "a text and another text and ".repeat(9000).as_bytes());
        crate::section(&mut all, 0, b"name");
        all
    }
    #[test]
    fn there_and_back() {
        let m = module();
        let s = squeeze(&m);
        assert!(s.len() * 9 < m.len() && m.len() > 2 * BLOCK, "{} of {}", s.len(), m.len());
        // It is there as soon as it can be, however the file comes in
        let (mut u, mut got) = (Unpack::default(), vec![]);
        for b in s.chunks(1000) {
            u.held.extend(b);
            while let Some(n) = u.block() { got.push(n); }
        }
        assert!(u.is_done() && u.out == m && got[..2] == [BLOCK, BLOCK] && got.iter().sum::<usize>() == m.len());
        // What is no module is packed as well, only not as small
        let noise: Vec<u8> = (0..70_000u32).map(|k| (k.wrapping_mul(2_654_435_761) >> 21) as u8).collect();
        for b in [&b""[..], b"a", b"ab", b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaa", &noise, &m[..m.len() / 3], &m[5..]] {
            squeeze(b); // which looks whether it comes back
        }
    }
    #[test]
    fn instructions_are_followed() {
        let mut t = Track::new();
        let all = module();
        let mut seen = vec![];
        for b in &all[..60] { seen.push((t.now.kind, t.now.op, *b)); t.next(*b); }
        // Header and types, then the section of functions: two of them, the length of the first, its one group of variables
        assert!(seen[..14].iter().all(|k| k.0 == 0));
        let first = seen.iter().position(|k| k.0 == 1).unwrap();
        assert!(seen[first - 4..first].iter().all(|k| k.0 == 9) && seen[first].1 == 0);
        // After all of it the next section begins where it should
        all[60..].iter().chain(&[11, 2]).for_each(|b| t.next(*b));
        assert_eq!(t.now.kind, 12);
    }
}
