//! SHA-256, FIPS 180-4: the name of a file by its content, so that a result can say which one it was made from.

/// The first 32 bits of the fractional parts of the square or cube roots of the first primes. Worked out here, exactly, by
/// taking the root of the prime times a power of two.
fn roots<const N: usize>(third: bool) -> [u32; N] {
    let mut p = (2u64..).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0));
    std::array::from_fn(|_| {
        let n = p.next().unwrap_or(2) as u128;
        let (want, power) = if third { (n << 96, 3) } else { (n << 64, 2) };
        // The largest r with r^power <= want; it has fewer than 40 bits
        let r = (0..40).rev().fold(0u128, |r, b| { let t = r | 1 << b; if t.pow(power) <= want { t } else { r } });
        r as u32
    })
}
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let (mut h, k): ([u32; 8], [u32; 64]) = (roots(false), roots(true));
    let mut block = |b: &[u8]| {
        let mut w = [0u32; 64];
        b.chunks_exact(4).zip(&mut w).for_each(|(b, w)| *w = u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
        for i in 16..64 {
            let (a, e) = (w[i - 15], w[i - 2]);
            let (a, e) = (a.rotate_right(7) ^ a.rotate_right(18) ^ a >> 3, e.rotate_right(17) ^ e.rotate_right(19) ^ e >> 10);
            w[i] = w[i - 16].wrapping_add(a).wrapping_add(w[i - 7]).wrapping_add(e);
        }
        let mut s = h;
        for i in 0..64 {
            let e = s[4].rotate_right(6) ^ s[4].rotate_right(11) ^ s[4].rotate_right(25);
            let t = s[7].wrapping_add(e).wrapping_add(s[4] & s[5] ^ !s[4] & s[6]).wrapping_add(k[i]).wrapping_add(w[i]);
            let a = s[0].rotate_right(2) ^ s[0].rotate_right(13) ^ s[0].rotate_right(22);
            let u = a.wrapping_add(s[0] & s[1] ^ s[0] & s[2] ^ s[1] & s[2]);
            s = [t.wrapping_add(u), s[0], s[1], s[2], s[3].wrapping_add(t), s[4], s[5], s[6]];
        }
        h.iter_mut().zip(s).for_each(|(h, s)| *h = h.wrapping_add(s));
    };
    let whole = data.chunks_exact(64);
    let mut end = whole.remainder().to_vec();
    whole.for_each(&mut block);
    end.push(0x80);
    end.resize(if end.len() > 56 { 120 } else { 56 }, 0);
    end.extend((data.len() as u64 * 8).to_be_bytes());
    end.chunks_exact(64).for_each(&mut block);
    let mut out = [0; 32];
    out.chunks_exact_mut(4).zip(h).for_each(|(o, h)| o.copy_from_slice(&h.to_be_bytes()));
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn as_the_standard_has_it() {
        let hex = |t: &[u8]| sha256(t).iter().map(|b| format!("{b:02x}")).collect::<String>();
        // The examples of NIST for no, one and two blocks, and a million times a
        assert_eq!(hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        assert_eq!(hex(&vec![b'a'; 1_000_000]), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }
}
