//! The saved form of an expression.
//!
//! Two forms exist. The text form is `to_string()`, which people can read and `parse` reads back.
//! The binary form here is for links and large notebooks: compact, keeps sharing (a value used a
//! million times is stored once) and is checked against damage.
//!
//! What makes it last: names are stored as text, never as numbers from some table in the program;
//! only the seven shapes of `Node` and packed arrays exist, so values added by other crates are
//! saved as the ordinary expressions they stand for; and the version byte is only ever raised, with
//! every old reader kept. `tests/wire_v1.hex` and `wire_v2.hex` were written by these versions and must read forever.
//!
//! Version 2 adds arrays of bytes and of short machine numbers (objects 11 and 12). The writer says 2 only where the
//! value has one, so everything else can still be opened by a program that knows version 1.
//!
//! ```text
//! file  := "QX" version:u8 names:n (len utf8)* objects:n object* crc32:u32le
//! object:= 0 zigzag | 1 sign:u8 bytes | 2 num den | 3 f64le | 4 num den digits | 5 utf8
//!        | 6 name serial | 7 head n arg* | 8 dims i64* | 9 dims f64le* | 10 dims (f64le f64le)*
//!        | 11 dims u8* | 12 dims f32le*
//! ```
//! Numbers are LEB128 varints; `head` and `arg` are indices of earlier objects; the last object is the value.
use crate::expr::{MOST_DIGITS, MOST_DIMENSIONS};
use crate::{Data, Expr, Node, Packed, Sym};
use std::collections::HashMap;
use std::sync::LazyLock;
use quod_num::{Int, Rat};

pub const VERSION: u8 = 2;

fn uint(mut x: u64, out: &mut Vec<u8>) {
    while x >= 128 {
        out.push(x as u8 | 128);
        x >>= 7;
    }
    out.push(x as u8);
}
fn zig(x: i64, out: &mut Vec<u8>) {
    uint((x << 1 ^ x >> 63) as u64, out)
}
/// Made when it is first needed: 8 kB of numbers that no compression makes smaller would be fetched by every visitor.
static CRC: LazyLock<Box<[[u32; 256]; 8]>> = LazyLock::new(|| {
    let mut t = Box::new([[0u32; 256]; 8]);
    let mut i = 0;
    while i < 256 {
        let (mut c, mut k) = (i as u32, 0);
        while k < 8 {
            c = c >> 1 ^ (0xEDB8_8320 & (c & 1).wrapping_neg());
            k += 1;
        }
        t[0][i] = c;
        i += 1;
    }
    let mut i = 256;
    while i < 2048 {
        let c = t[i / 256 - 1][i % 256];
        t[i / 256][i % 256] = c >> 8 ^ t[0][c as usize & 255];
        i += 1;
    }
    t
});
/// CRC-32 (as in zip files), eight bytes at a time.
fn crc32(b: &[u8]) -> u32 {
    let (mut c, crc) = (!0u32, &**CRC);
    let (chunks, rest) = b.as_chunks::<8>();
    for x in chunks {
        let lo = c ^ u32::from_le_bytes([x[0], x[1], x[2], x[3]]);
        c = crc[7][lo as usize & 255] ^ crc[6][lo as usize >> 8 & 255] ^ crc[5][lo as usize >> 16 & 255] ^ crc[4][lo as usize >> 24]
            ^ crc[3][x[4] as usize] ^ crc[2][x[5] as usize] ^ crc[1][x[6] as usize] ^ crc[0][x[7] as usize];
    }
    for &x in rest {
        c = c >> 8 ^ crc[0][(c as u8 ^ x) as usize];
    }
    !c
}
fn int_bytes(n: &Int, out: &mut Vec<u8>) {
    let b = n.to_le_bytes();
    out.push(b[0]);
    uint(b.len() as u64 - 1, out);
    out.extend(&b[1..]);
}

#[derive(Default)]
struct Writer {
    names: HashMap<Sym, u64>,
    text: Vec<&'static str>,
    objs: Vec<u8>,
    n: u64,
    /// Has it something that version 1 did not know?
    second: bool,
    by_address: HashMap<usize, u64>,
    atoms: HashMap<Expr, u64>,
    /// Everything whose address is in `by_address`, so that no address is used twice.
    alive: Vec<Expr>,
}
impl Writer {
    fn atom(&mut self, e: &Expr) -> u64 {
        if let Some(k) = self.atoms.get(e) {
            return *k;
        }
        let o = &mut self.objs;
        match e.node() {
            Node::Int(n) => match n.to_i64() {
                Some(x) => {
                    o.push(0);
                    zig(x, o)
                }
                None => {
                    o.push(1);
                    int_bytes(n, o)
                }
            },
            Node::Rat(r) => {
                o.push(2);
                int_bytes(r.num(), o);
                int_bytes(r.den(), o)
            }
            Node::Real(x) => {
                o.push(3);
                o.extend(x.to_le_bytes())
            }
            Node::Dec(r, d) => {
                o.push(4);
                int_bytes(r.num(), o);
                int_bytes(r.den(), o);
                uint(*d as u64, o)
            }
            Node::Str(s) => {
                o.push(5);
                uint(s.len() as u64, o);
                o.extend(s.as_bytes())
            }
            Node::Sym(s) => {
                let base = Sym::new(s.name());
                let next = self.text.len() as u64;
                let k = *self.names.entry(base).or_insert(next);
                if k == next {
                    self.text.push(s.name());
                }
                o.push(6);
                uint(k, o);
                uint(s.serial() as u64, o)
            }
            Node::Fn(..) => unreachable!("not an atom"),
        }
        self.n += 1;
        self.atoms.insert(e.clone(), self.n - 1);
        self.n - 1
    }
    fn packed(&mut self, p: &Packed) -> u64 {
        self.second |= matches!(p.data(), Data::U8(_) | Data::F32(_));
        let o = &mut self.objs;
        o.push(match p.data() {
            Data::I64(_) => 8,
            Data::F64(_) => 9,
            Data::C64(_) => 10,
            Data::Exact(_) => unreachable!("saved as a list"),
            Data::U8(_) => 11,
            Data::F32(_) => 12,
        });
        uint(p.shape().len() as u64, o);
        p.shape().iter().for_each(|&d| uint(d as u64, o));
        match p.data() {
            Data::I64(v) => v.iter().for_each(|&x| zig(x, o)),
            Data::F64(v) => v.iter().for_each(|x| o.extend(x.to_le_bytes())),
            Data::C64(v) => v.iter().flatten().for_each(|x| o.extend(x.to_le_bytes())),
            Data::Exact(_) => {}
            Data::U8(v) => o.extend(v),
            Data::F32(v) => v.iter().for_each(|x| o.extend(x.to_le_bytes())),
        }
        self.n += 1;
        self.n - 1
    }
}

pub fn encode(e: &Expr) -> Vec<u8> {
    let mut w = Writer::default();
    let mut st: Vec<(Expr, usize)> = vec![(e.clone(), 0)];
    let mut ids: Vec<u64> = vec![]; // finished children, waiting for their parents
    while let Some((e, k)) = st.pop() {
        // A leaf is saved as the expression it stands for
        if k == 0 && e.leaf_dyn().is_some() {
            if let Node::Fn(h, a) = e.node() {
                st.push((Expr::apply(h.clone(), a.to_vec()), 0));
                continue;
            }
        }
        if let Some(p) = e.as_packed().filter(|p| !matches!(p.data(), Data::Exact(_))) {
            let id = w.packed(p);
            ids.push(id);
            continue;
        }
        let Node::Fn(h, a) = e.node() else {
            let id = w.atom(&e);
            ids.push(id);
            continue;
        };
        // A compound expression is identified by the address of its head, which lives in the shared node.
        let at = std::ptr::from_ref(h) as usize;
        if k == 0 {
            if let Some(id) = w.by_address.get(&at) {
                ids.push(*id);
                continue;
            }
        }
        if k <= a.len() {
            let child = if k == 0 { h.clone() } else { a[k - 1].clone() };
            st.push((e, k + 1));
            st.push((child, 0));
            continue;
        }
        let n = a.len();
        let kids = ids.split_off(ids.len() - n - 1);
        w.objs.push(7);
        uint(kids[0], &mut w.objs);
        uint(n as u64, &mut w.objs);
        kids[1..].iter().for_each(|&i| uint(w.n - i, &mut w.objs)); // distance back: small when local
        ids.push(w.n);
        w.by_address.insert(at, w.n);
        w.alive.push(e);
        w.n += 1;
    }
    let mut out = vec![b'Q', b'X', if w.second { VERSION } else { 1 }];
    uint(w.text.len() as u64, &mut out);
    for t in &w.text {
        uint(t.len() as u64, &mut out);
        out.extend(t.as_bytes());
    }
    uint(w.n, &mut out);
    out.append(&mut w.objs);
    let c = crc32(&out);
    out.extend(c.to_le_bytes());
    out
}

struct Reader<'a> {
    b: &'a [u8],
}
type R<T> = Result<T, String>;
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> R<&'a [u8]> {
        if n > self.b.len() {
            return Err("The saved expression is cut short".into());
        }
        let (a, b) = self.b.split_at(n);
        self.b = b;
        Ok(a)
    }
    fn uint(&mut self) -> R<u64> {
        let mut x = 0u64;
        for k in 0..10 {
            let c = self.take(1)?[0];
            x |= ((c & 127) as u64).checked_shl(7 * k).unwrap_or(0);
            if c < 128 {
                return Ok(x);
            }
        }
        Err("The saved expression contains an impossible number".into())
    }
    /// A count of things that take at least `each` bytes, so a lie cannot reserve memory.
    fn count(&mut self, each: usize) -> R<usize> {
        let n = self.uint()?;
        if n.saturating_mul(each as u64) > self.b.len() as u64 {
            return Err("The saved expression is cut short".into());
        }
        Ok(n as usize)
    }
    fn zig(&mut self) -> R<i64> {
        self.uint().map(|x| (x >> 1) as i64 ^ -((x & 1) as i64))
    }
    fn f64(&mut self) -> R<f64> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().map_err(|_| "bad real")?))
    }
    fn text(&mut self) -> R<&'a str> {
        let n = self.count(1)?;
        std::str::from_utf8(self.take(n)?).map_err(|_| "The saved text is not valid UTF-8".into())
    }
    fn int(&mut self) -> R<Int> {
        let mut v = vec![self.take(1)?[0]];
        let n = self.count(1)?;
        v.extend(self.take(n)?);
        Int::from_le_bytes(&v).ok_or_else(|| "The saved expression contains an impossible number".into())
    }
}
pub fn decode(b: &[u8]) -> R<Expr> {
    if b.len() < 8 || &b[..2] != b"QX" {
        return Err("This is not a saved Quod expression".into());
    }
    if !(1..=VERSION).contains(&b[2]) {
        return Err(format!("This was saved by a newer Quod (format {}); this one reads up to {VERSION}", b[2]));
    }
    let (body, sum) = b.split_at(b.len() - 4);
    if crc32(body).to_le_bytes() != sum {
        return Err("The saved expression is damaged".into());
    }
    let mut r = Reader { b: &body[3..] };
    let n = r.count(1)?;
    let names: Vec<Sym> = (0..n).map(|_| r.text().map(Sym::new)).collect::<R<_>>()?;
    let n = r.count(2)?;
    let mut o: Vec<Expr> = Vec::with_capacity(n);
    let back = |o: &[Expr], k: u64| o.get(k as usize).cloned().ok_or_else(|| String::from("The saved expression refers to a missing part"));
    for _ in 0..n {
        let tag = r.take(1)?[0];
        let e = match tag {
            0 => Expr::from(r.zig()?),
            1 => Expr::int(r.int()?),
            2 | 4 => {
                let (a, d) = (r.int()?, r.int()?);
                if d.is_zero() {
                    return Err("The saved expression divides by zero".into());
                }
                let q = Rat::new(a, d);
                if tag == 2 {
                    Expr::rat(q)
                } else {
                    let d = u32::try_from(r.uint()?).ok().filter(|d| (1..=MOST_DIGITS).contains(d));
                    Expr::dec(q, d.ok_or("The saved expression contains an impossible number")?)
                }
            }
            3 => Expr::real(r.f64()?),
            5 => Expr::str(r.text()?),
            6 => {
                let k = r.uint()? as usize;
                let s = *names.get(k).ok_or("The saved expression uses a name it does not list")?;
                let n = u32::try_from(r.uint()?).map_err(|_| "The saved expression contains an impossible number")?;
                let s = s.temporary(n);
                // Slots of the evaluator are never saved, so a file that contains one was made to confuse it.
                if s.as_local().is_some() {
                    return Err("The saved expression uses a reserved name".into());
                }
                Expr::symbol(s)
            }
            7 => {
                let h = r.uint()?;
                let h = back(&o, h)?;
                let k = r.count(1)?;
                let here = o.len() as u64;
                let args = (0..k).map(|_| r.uint().and_then(|d| back(&o, here.wrapping_sub(d)))).collect::<R<Vec<_>>>()?;
                let pair = |r: &Expr| r.args_if(crate::sym::RULE).is_some_and(|v| v.len() == 2);
                if h.is(crate::sym::ASSOCIATION) && args.iter().all(pair) {
                    Expr::association(args.iter().map(|r| (r.args()[0].clone(), r.args()[1].clone())))
                } else {
                    Expr::apply(h, args)
                }
            }
            8..=12 if tag < 11 || b[2] > 1 => {
                let k = r.count(1)?;
                let dims = (0..k).map(|_| r.uint().map(|d| d as usize)).collect::<R<Vec<_>>>()?;
                let len = dims.iter().try_fold(1usize, |a, &d| a.checked_mul(d)).filter(|&l| l <= r.b.len()).ok_or("The saved array has an impossible size")?;
                let data = match tag {
                    8 => Data::I64((0..len).map(|_| r.zig()).collect::<R<_>>()?),
                    9 => Data::F64((0..len).map(|_| r.f64()).collect::<R<_>>()?),
                    10 => Data::C64((0..len).map(|_| Ok([r.f64()?, r.f64()?])).collect::<R<_>>()?),
                    11 => Data::U8(r.take(len)?.to_vec()),
                    _ => Data::F32(r.take(len.checked_mul(4).ok_or("The saved array has an impossible size")?)?.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()),
                };
                if !(1..=MOST_DIMENSIONS).contains(&dims.len()) || len == 0 && dims != [0] {
                    return Err("The saved array has an impossible size".into());
                }
                Expr::packed(dims, data)
            }
            t => return Err(format!("Unknown kind of object ({t})")),
        };
        o.push(e);
    }
    o.pop().ok_or_else(|| "The saved expression is empty".into())
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
/// Text safe inside a web address.
pub fn to_link(e: &Expr) -> String {
    let mut s = String::new();
    for c in encode(e).chunks(3) {
        let w = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        (0..=c.len()).for_each(|k| s.push(B64[(w >> (18 - 6 * k) & 63) as usize] as char));
    }
    s
}
pub fn from_link(s: &str) -> R<Expr> {
    let mut out = vec![];
    for c in s.trim().as_bytes().chunks(4) {
        let mut w = 0u32;
        for (k, b) in c.iter().enumerate() {
            let v = B64.iter().position(|x| x == b).ok_or("This link contains a character that cannot occur in one")?;
            w |= (v as u32) << (18 - 6 * k);
        }
        out.extend_from_slice(&w.to_be_bytes()[1..c.len().max(1)]);
    }
    decode(&out)
}
