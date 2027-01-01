//! Unpacks the modules that the page loads. `quod-split` packs them (`crates/quod-split/src/squeeze.rs`), a third smaller than
//! a server's gzip does, and this crate by itself is a module of a few kilobytes that the page has before the large ones.
//!
//! The method is the one of LZMA: what was there before is pointed at, and every choice is one bit for an arithmetic coder that has
//! learned how likely it is. What is added is that both sides follow the instructions of the module ([`Track`]). So a byte is
//! guessed from what it stands for, as an opcode after another one, the number of a variable, or an address in front of it, and
//! not only from the byte before.
//!
//! The file: the length of the module in four bytes, the lowest first, and eight that are made from its content, by which a copy
//! that was unpacked before is known; then for every [`BLOCK`] bytes of it the length of their
//! packed form in four bytes, and that form. What was learned is kept from block to block. So whatever has come in can be
//! unpacked and compiled while the rest is on its way.
#![deny(unsafe_code)]
#[cfg(feature = "wire")]
mod wire;

/// So many bytes of a module are packed together.
pub const BLOCK: usize = 1 << 17;

/// What the next byte of a module is. The numbers are part of the format.
#[derive(Clone, Copy, Default)]
pub struct Place {
    /// 1 an opcode; 2 the number of a variable, 3 an alignment, 4 a distance, 5 a constant, 6 a function, 7 how far to jump, 8 the
    /// type of a block, 9 the head of a function, 10 something else, 11 a type and a table, 13 a global, 14 a long constant,
    /// 15 bytes of a decimal number; 16 more for a byte that goes on with such a number; 12 texts and tables, 0 all else
    pub kind: u8,
    /// The opcode before, or the one that this belongs to.
    pub op: u8,
}
/// Follows a module byte by byte.
#[derive(Clone, Default)]
pub struct Track {
    pub now: Place,
    /// What follows after this, four bits each.
    queue: u32,
    value: u32,
    shift: u32,
    left: u32,
    /// What is being read outside of instructions: 0 the name of a section, 1 its length, 2 how many functions, 3 the length of one,
    /// 4 how many groups of variables, 5 how many of a group, 6 their type, 7 instructions, 8 bytes that are passed over.
    step: u8,
    section: u8,
    groups: u32,
    functions: u32,
}
/// The kinds of numbers behind an opcode, the first in the lowest bits.
fn operands(op: u8) -> u32 {
    match op {
        0x02..=0x04 => 8,
        0x0c | 0x0d => 7,
        0x0e | 0x3f | 0x40 | 0xfc => 10,
        0x10 | 0x12 => 6,
        0x11 | 0x13 => 0xbb,
        0x20..=0x22 => 2,
        0x23 | 0x24 => 13,
        0x28..=0x3e => 0x43,
        0x41 => 5,
        0x42 => 14,
        0x43 | 0x44 => 15,
        _ => 0,
    }
}
impl Track {
    pub fn new() -> Track {
        Track { step: 8, left: 8, ..Track::default() }
    }
    fn code(&mut self) {
        self.now.kind = if self.left == 0 { self.head() } else if self.queue > 0 { (self.queue & 15) as u8 } else { 1 };
    }
    /// The next function, or the next section.
    fn head(&mut self) -> u8 {
        self.step = if self.functions > 0 { 3 } else { 0 };
        (self.queue, self.value, self.shift) = (0, 0, 0);
        if self.functions > 0 { 9 } else { 0 }
    }
    pub fn next(&mut self, b: u8) {
        if self.step == 7 {
            self.left -= 1;
            if self.now.kind == 1 {
                self.now.op = b;
                self.queue = operands(b);
                self.value = if b == 0x43 { 4 } else { 8 };
                self.shift = 0;
                return self.code();
            }
            if self.now.kind == 15 {
                self.value -= 1;
                if self.value == 0 { self.queue = 0; }
                return self.code();
            }
            if self.shift == 0 { self.value = 0; }
            self.value |= if self.shift < 32 { ((b & 127) as u32) << self.shift } else { 0 };
            self.shift += 7;
            if b > 127 {
                self.now.kind = self.now.kind & 15 | 16;
                if self.left == 0 { self.code(); }
                return;
            }
            self.shift = 0;
            self.queue >>= 4;
            match self.now.op {
                // So many targets and one more
                0x0e => {
                    if self.now.kind & 15 == 10 { self.groups = self.value.wrapping_add(1); } else { self.groups = self.groups.wrapping_sub(1); }
                    self.queue = if self.groups > 0 { 7 } else { 0 };
                }
                0xfc if self.now.kind & 15 == 10 && self.groups == 0 => {
                    self.groups = match self.value { 8 | 10 | 12 | 14 => 2, 9 | 11 | 13 | 15..=17 => 1, _ => 0 };
                    self.queue = if self.groups > 0 { 10 } else { 0 };
                }
                0xfc => {
                    self.groups -= 1;
                    self.queue = if self.groups > 0 { 10 } else { 0 };
                }
                _ => {}
            }
            return self.code();
        }
        match self.step {
            0 => (self.section, self.step, self.value, self.shift) = (b, 1, 0, 0),
            6 => {
                self.left = self.left.saturating_sub(1);
                self.groups -= 1;
                (self.step, self.value, self.shift) = (if self.groups > 0 { 5 } else { 7 }, 0, 0);
                if self.step == 7 { self.code(); }
            }
            8 => {
                self.left -= 1;
                if self.left == 0 { (self.step, self.now.kind) = (0, 0); }
            }
            _ => {
                self.value |= if self.shift < 32 { ((b & 127) as u32) << self.shift } else { 0 };
                self.shift += 7;
                if self.step > 3 { self.left = self.left.saturating_sub(1); }
                if b > 127 { return; }
                let v = std::mem::take(&mut self.value);
                self.shift = 0;
                match self.step {
                    1 if self.section == 10 => self.step = 2,
                    1 => {
                        (self.left, self.step) = (v, if v > 0 { 8 } else { 0 });
                        self.now.kind = if self.section == 11 && v > 0 { 12 } else { 0 };
                    }
                    2 => {
                        self.functions = v;
                        self.now.kind = self.head();
                    }
                    3 => (self.left, self.step, self.functions) = (v, 4, self.functions - 1),
                    4 => {
                        self.groups = v;
                        self.step = if v > 0 { 5 } else { 7 };
                        self.now.op = 0;
                        if v == 0 { self.code(); }
                    }
                    _ => self.step = 6,
                }
            }
        }
    }
}
impl Place {
    /// The context of a choice between a byte and a piece.
    pub fn choice(&self) -> usize {
        match self.kind { 1 => self.op as usize, 0 => 255, 12 => 254, k => 216 + k as usize }
    }
    pub fn length(&self) -> usize {
        match self.kind { 0 => 0, 1 => 1, 12 => 2, _ => 3 }
    }
    /// The context of a byte, after the byte `before` it.
    pub fn byte(&self, before: u8) -> usize {
        match self.kind {
            1 => 256 + self.op as usize,
            0 | 9 | 15 => before as usize >> 4,
            12 => 16 + (before as usize >> 3),
            2 | 18 => 512 + self.op as usize,
            4 | 20 => 768 + self.op as usize,
            k => 64 + k as usize,
        }
    }
}

/// How likely a 0 is, of 4096.
pub type P = u16;
const HALF: P = 2048;
#[inline]
pub fn learn(p: &mut P, b: bool) {
    if b { *p -= *p >> 5 } else { *p += (4096 - *p) >> 5 }
}
/// What is learned about the lengths of pieces: whether one is short, middling or long, and then which.
pub struct Lengths {
    pub how: [P; 2],
    pub short: [[P; 8]; 4],
    pub middle: [[P; 8]; 4],
    pub long: [P; 256],
}
/// Everything that is learned. The state says what came last: 0 to 2 a byte (after a byte, after a piece, after a piece at an old
/// distance), 3 a piece, 4 a piece at an old distance, 5 one byte from there.
pub struct Model {
    /// The bits of a byte, for each context: alone, or beside the byte that the last piece would have gone on with.
    pub byte: Vec<[P; 0x300]>,
    /// Is it a byte or a piece, and is that from an old distance? For each state and [`Place::choice`].
    pub piece: Box<[P; 6 * 256]>,
    pub old: Box<[P; 6 * 256]>,
    /// Is it the newest distance, and then only one byte of it; or the second, or the third?
    pub newest: [P; 6],
    pub one: Box<[P; 6 * 256]>,
    pub second: [P; 6],
    pub third: [P; 6],
    /// For new distances and for old ones.
    pub lengths: [Lengths; 2],
    /// The highest two bits of a distance and how many follow them, for each of the shortest lengths.
    pub slot: [[P; 64]; 4],
    /// The bits below, of short distances, and the lowest four of the others.
    pub middle: [[P; 32]; 14],
    pub low: [P; 16],
}
impl Default for Model {
    fn default() -> Model {
        let lengths = || Lengths { how: [HALF; 2], short: [[HALF; 8]; 4], middle: [[HALF; 8]; 4], long: [HALF; 256] };
        let all = || Box::new([HALF; 6 * 256]);
        Model { byte: vec![[HALF; 0x300]; 1024], piece: all(), old: all(), newest: [HALF; 6], one: all(), second: [HALF; 6], third: [HALF; 6], lengths: [lengths(), lengths()], slot: [[HALF; 64]; 4], middle: [[HALF; 32]; 14], low: [HALF; 16] }
    }
}
/// The state after a byte.
pub const AFTER: [usize; 6] = [0, 0, 0, 1, 2, 2];

/// The bits of a block.
struct Bits<'a> {
    code: u32,
    range: u32,
    src: &'a [u8],
}
impl Bits<'_> {
    fn of(src: &[u8]) -> Bits<'_> {
        let (first, src) = src.split_at(src.len().min(4));
        Bits { code: first.iter().fold(0, |c, b| c << 8 | *b as u32), range: !0, src }
    }
    /// A probability is never so near to 0 or 1 that more than one byte is used up at once.
    #[inline]
    fn room(&mut self) {
        if self.range < 1 << 24 {
            self.range <<= 8;
            self.code <<= 8;
            if let [b, more @ ..] = self.src {
                self.code |= *b as u32;
                self.src = more;
            }
        }
    }
    #[inline]
    fn bit(&mut self, p: &mut P) -> usize {
        let to = (self.range >> 12) * *p as u32;
        let b = self.code >= to;
        if b {
            self.code -= to;
            self.range -= to;
        } else {
            self.range = to;
        }
        learn(p, b);
        self.room();
        b as usize
    }
    fn tree<const N: usize>(&mut self, p: &mut [P; N]) -> usize {
        let mut m = 1;
        while m < N { m = 2 * m + self.bit(&mut p[m]); }
        m - N
    }
    fn low<const N: usize>(&mut self, p: &mut [P; N], n: u32) -> usize {
        let (mut m, mut v) = (1, 0);
        for k in 0..n {
            let b = self.bit(&mut p[m & (N - 1)]);
            m = 2 * m + b;
            v |= b << k;
        }
        v
    }
}
/// Gives a module back while its packed form comes in.
#[derive(Default)]
pub struct Unpack {
    model: Model,
    track: Option<Track>,
    /// What has come and is not unpacked, from `at` on.
    pub held: Vec<u8>,
    at: usize,
    all: usize,
    /// The module as far as it is there.
    pub out: Vec<u8>,
    old: [usize; 4],
    state: usize,
}
impl Unpack {
    fn four(&mut self) -> Option<usize> {
        let b = self.held.get(self.at..self.at + 4)?;
        Some(u32::from_le_bytes(b.try_into().ok()?) as usize)
    }
    /// Unpacks the next block if all of it is there, and says how many bytes of the module it has.
    pub fn block(&mut self) -> Option<usize> {
        if self.track.is_none() {
            if self.held.len() < 12 { return None; }
            self.all = self.four()?;
            self.at += 12;
            self.out.reserve_exact(self.all);
            self.track = Some(Track::new());
        }
        if self.out.len() == self.all { return None; }
        let n = self.four()?;
        let from = self.at + 4;
        if self.held.len() < from + n { return None; }
        let held = std::mem::take(&mut self.held);
        let had = self.out.len();
        self.take(&held[from..from + n], self.all.min(had + BLOCK));
        self.held = held;
        self.at = from + n;
        // What is done with goes, now and then
        if self.at > 1 << 20 || self.at == self.held.len() {
            self.held.drain(..self.at);
            self.at = 0;
        }
        Some(self.out.len() - had)
    }
    pub fn is_done(&self) -> bool {
        self.track.is_some() && self.out.len() == self.all
    }
    fn take(&mut self, src: &[u8], end: usize) {
        let (m, mut r, d) = (&mut self.model, Bits::of(src), &mut self.out);
        let Some(t) = &mut self.track else { return };
        let (mut old, mut state) = (self.old, self.state);
        while d.len() < end {
            let c = (state << 8 | t.now.choice()) % (6 * 256);
            if r.bit(&mut m.piece[c]) == 0 {
                let p = &mut m.byte[t.now.byte(*d.last().unwrap_or(&0))];
                let mut v = 1;
                if state > 2 {
                    let not = d[d.len() - 1 - old[0]] as usize | 0x100;
                    for k in (0..8).rev() {
                        let n = not >> k & 1;
                        let b = r.bit(&mut p[0x100 + 0x100 * n + v]);
                        v = 2 * v + b;
                        if b != n || v > 255 { break; }
                    }
                }
                while v < 256 { v = 2 * v + r.bit(&mut p[v]); }
                d.push(v as u8);
                t.next(v as u8);
                state = AFTER[state];
                continue;
            }
            let again = r.bit(&mut m.old[c]);
            let mut l = 0;
            if again == 1 {
                let mut k = 0;
                if r.bit(&mut m.newest[state]) == 1 {
                    k = 1;
                    if r.bit(&mut m.second[state]) == 1 { k = 2 + r.bit(&mut m.third[state]); }
                } else if r.bit(&mut m.one[c]) == 0 {
                    l = 1;
                }
                old[..=k].rotate_right(1);
                state = if l == 1 { 5 } else { 4 };
            } else {
                state = 3;
            }
            if l == 0 {
                let (x, a) = (&mut m.lengths[again], t.now.length() & 3);
                l = 2 + if r.bit(&mut x.how[0]) == 0 { r.tree(&mut x.short[a]) } else if r.bit(&mut x.how[1]) == 0 { 8 + r.tree(&mut x.middle[a]) } else { 16 + r.tree(&mut x.long) };
            }
            if again == 0 {
                let s = r.tree(&mut m.slot[(l - 2).min(3)]);
                let mut v = s;
                if s > 3 {
                    let n = s as u32 / 2 - 1;
                    v = (2 | s & 1) << n;
                    if s < 14 {
                        v += r.low(&mut m.middle[s], n);
                    } else {
                        for k in (4..n).rev() {
                            r.range >>= 1;
                            if r.code >= r.range {
                                r.code -= r.range;
                                v += 1 << k;
                            }
                            r.room();
                        }
                        v += r.low(&mut m.low, 4);
                    }
                }
                old = [v, old[0], old[1], old[2]];
            }
            let from = d.len() - 1 - old[0];
            for k in from..from + l {
                let b = d[k];
                d.push(b);
                t.next(b);
            }
        }
        (self.old, self.state) = (old, state);
    }
}
