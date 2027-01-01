//! Short codes that change when a text or a file does. MD5 is RFC 1321, SHA-1 and SHA-512 are FIPS 180-4, SHA-256 is the one
//! of `quod-num`; SHA-3 is FIPS 202; CRC-32 and Adler-32 are those of archives.
use crate::bytes;
use quod_area::flate::{adler32, crc32};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{sha::sha256, Int};
use std::sync::OnceLock;

pub const METHODS: &[(&str, &[&str])] = &[("MD5", &[]), ("SHA", &["sha1"]), ("SHA256", &["sha2"]), ("SHA384", &[]), ("SHA512", &[]), ("SHA3-224", &[]), ("SHA3-256", &["sha3"]), ("SHA3-384", &[]), ("SHA3-512", &[]), ("CRC32", &["crc"]), ("Adler32", &[])];
/// `sha-256`, `SHA 256` and `sha256` are one.
pub fn named(t: &str) -> Option<&'static str> {
    let t: String = t.trim().chars().filter(|c| !matches!(c, '-' | ' ' | '_')).collect::<String>().to_lowercase();
    METHODS.iter().find(|m| m.0.replace('-', "").to_lowercase() == t || m.1.contains(&&t[..])).map(|m| m.0)
}
/// The bytes in blocks of `n`, filled up with a 1, zeros and the number of bits.
fn padded(b: &[u8], n: usize, little: bool) -> Vec<u8> {
    let whole = b.len() / n * n;
    let mut end = b[whole..].to_vec();
    end.push(0x80);
    end.resize((end.len() + n / 8).div_ceil(n) * n - 8, 0);
    let bits = b.len() as u64 * 8;
    end.extend(if little { bits.to_le_bytes() } else { bits.to_be_bytes() });
    end
}
fn md5(b: &[u8]) -> Vec<u8> {
    const TURNS: [[u32; 4]; 4] = [[7, 12, 17, 22], [5, 9, 14, 20], [4, 11, 16, 23], [6, 10, 15, 21]];
    // RFC 1321 defines these numbers by the sine, and 32 of its bits are far from the last that a machine number has
    let k: [u32; 64] = std::array::from_fn(|i| ((i as f64 + 1.0).sin().abs() * 4294967296.0) as u32);
    let mut h = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476];
    let end = padded(b, 64, true);
    for block in b.chunks_exact(64).chain(end.chunks_exact(64)) {
        let w: [u32; 16] = std::array::from_fn(|i| u32::from_le_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]));
        let [mut a, mut b, mut c, mut d] = h;
        for i in 0..64 {
            let (f, g) = match i / 16 { 0 => (b & c | !b & d, i), 1 => (d & b | !d & c, (5 * i + 1) % 16), 2 => (b ^ c ^ d, (3 * i + 5) % 16), _ => (c ^ (b | !d), 7 * i % 16) };
            let t = a.wrapping_add(f).wrapping_add(k[i]).wrapping_add(w[g]).rotate_left(TURNS[i / 16][i % 4]);
            (a, d, c, b) = (d, c, b, b.wrapping_add(t));
        }
        h = [h[0].wrapping_add(a), h[1].wrapping_add(b), h[2].wrapping_add(c), h[3].wrapping_add(d)];
    }
    h.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn sha1(b: &[u8]) -> Vec<u8> {
    let mut h = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let end = padded(b, 64, false);
    for block in b.chunks_exact(64).chain(end.chunks_exact(64)) {
        let mut w = [0u32; 80];
        block.chunks_exact(4).zip(&mut w).for_each(|(b, w)| *w = u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
        for i in 16..80 { w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1) }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, w) in w.iter().enumerate() {
            let (f, k) = match i / 20 { 0 => (b & c | !b & d, 0x5a827999), 1 => (b ^ c ^ d, 0x6ed9eba1), 2 => (b & c | b & d | c & d, 0x8f1bbcdc), _ => (b ^ c ^ d, 0xca62c1d6u32) };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*w);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, t);
        }
        h.iter_mut().zip([a, b, c, d, e]).for_each(|(h, s)| *h = h.wrapping_add(s));
    }
    h.iter().flat_map(|x| x.to_be_bytes()).collect()
}
/// The first 64 bits of the fractional parts of the roots of the first primes: 80 cube roots, and the square roots with which
/// SHA-512 (the first eight) and SHA-384 (the next eight) begin.
fn roots() -> &'static (Vec<u64>, Vec<u64>) {
    static ROOTS: OnceLock<(Vec<u64>, Vec<u64>)> = OnceLock::new();
    ROOTS.get_or_init(|| {
        let primes: Vec<i64> = (2i64..).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0)).take(80).collect();
        let part = |p: i64, k: u64| {
            let r = Int::from(p).shl(64 * k as usize).root(k);
            r.divrem(&Int::ONE.shl(64)).1.to_string().parse().unwrap_or(0)
        };
        (primes.iter().map(|p| part(*p, 3)).collect(), primes[..16].iter().map(|p| part(*p, 2)).collect())
    })
}
fn sha512(b: &[u8], from: usize) -> Vec<u8> {
    let (k, first) = roots();
    let mut h: [u64; 8] = std::array::from_fn(|i| first[from + i]);
    let end = padded(b, 128, false);
    for block in b.chunks_exact(128).chain(end.chunks_exact(128)) {
        let mut w = [0u64; 80];
        block.chunks_exact(8).zip(&mut w).for_each(|(b, w)| *w = b.iter().fold(0, |n, b| n << 8 | *b as u64));
        for i in 16..80 {
            let (a, e) = (w[i - 15], w[i - 2]);
            let (a, e) = (a.rotate_right(1) ^ a.rotate_right(8) ^ a >> 7, e.rotate_right(19) ^ e.rotate_right(61) ^ e >> 6);
            w[i] = w[i - 16].wrapping_add(a).wrapping_add(w[i - 7]).wrapping_add(e);
        }
        let mut s = h;
        for i in 0..80 {
            let e = s[4].rotate_right(14) ^ s[4].rotate_right(18) ^ s[4].rotate_right(41);
            let t = s[7].wrapping_add(e).wrapping_add(s[4] & s[5] ^ !s[4] & s[6]).wrapping_add(k[i]).wrapping_add(w[i]);
            let a = s[0].rotate_right(28) ^ s[0].rotate_right(34) ^ s[0].rotate_right(39);
            let u = a.wrapping_add(s[0] & s[1] ^ s[0] & s[2] ^ s[1] & s[2]);
            s = [t.wrapping_add(u), s[0], s[1], s[2], s[3].wrapping_add(t), s[4], s[5], s[6]];
        }
        h.iter_mut().zip(s).for_each(|(h, s)| *h = h.wrapping_add(s));
    }
    h.iter().flat_map(|x| x.to_be_bytes()).collect()
}
/// FIPS 202: 1600 bits as 25 words, stirred 24 times for each block of the bytes. `n` is the number of bits of the code.
fn sha3(b: &[u8], n: usize) -> Vec<u8> {
    let mut s = [0u64; 25];
    let rate = 200 - n / 4;
    let whole = b.len() / rate * rate;
    let mut end = b[whole..].to_vec();
    end.push(6);
    end.resize(rate, 0);
    end[rate - 1] |= 0x80;
    for block in b[..whole].chunks_exact(rate).chain([&end[..]]) {
        for (s, w) in s.iter_mut().zip(block.chunks_exact(8)) { *s ^= w.iter().rev().fold(0, |n, b| n << 8 | *b as u64) }
        // The constants of the rounds come out of a register of eight bits
        let mut r = 1u8;
        for _ in 0..24 {
            let c: [u64; 5] = std::array::from_fn(|x| (0..5).fold(0, |n, y| n ^ s[x + 5 * y]));
            for x in 0..5 { let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1); (0..5).for_each(|y| s[x + 5 * y] ^= d) }
            let (mut x, mut y, mut held) = (1, 0, s[1]);
            for t in 0..24u32 {
                (x, y) = (y, (2 * x + 3 * y) % 5);
                held = std::mem::replace(&mut s[x + 5 * y], held.rotate_left((t + 1) * (t + 2) / 2 % 64));
            }
            for y in 0..5 {
                let row: [u64; 5] = std::array::from_fn(|x| s[x + 5 * y]);
                (0..5).for_each(|x| s[x + 5 * y] = row[x] ^ !row[(x + 1) % 5] & row[(x + 2) % 5]);
            }
            for j in 0..7 {
                if r & 1 == 1 { s[0] ^= 1 << ((1 << j) - 1) }
                r = r << 1 ^ if r & 0x80 != 0 { 0x71 } else { 0 };
            }
        }
    }
    s.iter().flat_map(|x| x.to_le_bytes()).take(n / 8).collect()
}
/// `Hash[text or bytes, method, format]`
pub fn hash(cx: &mut Cx, a: &[Expr]) -> R {
    let said = |e: &Expr| e.as_str().map_or_else(|| e.to_string(), String::from);
    let Some(m) = a[1].as_str().and_then(named) else { return cx.refuse(No::Unsupported, say!("{m} is no method that is known here. These are: {all}", m = said(&a[1]), all = METHODS.iter().map(|m| m.0).collect::<Vec<_>>().join(", "))) };
    let b = bytes::of(cx, &a[0])?;
    cx.spend(200_000 + 40 * b.len() as u64)?;
    let h = match m {
        "MD5" => md5(&b),
        "SHA" => sha1(&b),
        "SHA256" => sha256(&b).to_vec(),
        "SHA384" => sha512(&b, 8)[..48].to_vec(),
        "SHA512" => sha512(&b, 0),
        "SHA3-224" => sha3(&b, 224),
        "SHA3-256" => sha3(&b, 256),
        "SHA3-384" => sha3(&b, 384),
        "SHA3-512" => sha3(&b, 512),
        "CRC32" => crc32(&b).to_be_bytes().to_vec(),
        _ => adler32(&b).to_be_bytes().to_vec(),
    };
    let number = || h.iter().fold(Int::ZERO, |n, b| n.shl(8) + Int::from(*b as i64));
    Ok(Out::Done(match a[2].as_str() {
        Some("Integer") => Expr::int(number()),
        Some("DecimalString") => Expr::str(number().to_string()),
        Some("HexString") => Expr::str(bytes::encode(&h, "Base16")),
        Some("Base64Encoding") => Expr::str(bytes::encode(&h, "Base64")),
        Some("ByteArray") => bytes::made(&h),
        _ => return cx.refuse(No::Unsupported, say!("A hash can be written as Integer, HexString, DecimalString, Base64Encoding or ByteArray, and not as {f}", f = said(&a[2]))),
    }))
}
