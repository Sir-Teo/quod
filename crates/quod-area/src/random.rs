//! The one generator of random numbers: xoshiro256++ of Blackman and Vigna, started by SplitMix64. It is frozen: a sheet of
//! exercises has the same numbers in ten years as today, so whoever wants another one gives it another name.

pub struct Random([u64; 4]);
impl Random {
    /// The same seed and stream give the same numbers on every machine. Streams with other names have nothing in common.
    pub fn new(seed: u64, stream: &str) -> Random {
        // FNV-1a, so that the name takes part in the start
        let mut x = stream.bytes().fold(seed ^ 0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        Random([0; 4].map(|_| {
            x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let z = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }))
    }
    pub fn bits(&mut self) -> u64 {
        let s = &mut self.0;
        let r = s[0].wrapping_add(s[3]).rotate_left(23).wrapping_add(s[0]);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        r
    }
    /// 53 bits: from 0 on and below 1.
    pub fn unit(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// From 0 on and below `n`, all equally likely.
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n > 0, "there is no number below 0");
        // What does not fill a whole round of n is thrown again
        let most = u64::MAX - (u64::MAX % n + 1) % n;
        loop {
            let b = self.bits();
            if b <= most {
                return b % n;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The first numbers of the program of the inventors for this start, worked out a second time in Python.
    #[test]
    fn is_the_known_generator() {
        let mut r = Random([1, 2, 3, 4]);
        let v: Vec<u64> = (0..6).map(|_| r.bits()).collect();
        assert_eq!(v, [41943041, 58720359, 3588806011781223, 3591011842654386, 9228616714210784205, 9973669472204895162]);
    }
    #[test]
    fn stays_as_it_is_and_in_its_range() {
        let mut r = Random::new(7, "dice");
        assert_eq!([r.below(6), r.below(6), r.below(6), r.below(6), r.below(6), r.below(6)], FROZEN);
        assert!((0..1000).all(|_| { let x = r.unit(); (0.0..1.0).contains(&x) && r.below(3) < 3 }));
        assert_ne!(Random::new(7, "dice").bits(), Random::new(7, "cards").bits());
        assert_ne!(Random::new(7, "dice").bits(), Random::new(8, "dice").bits());
    }
    const FROZEN: [u64; 6] = [3, 4, 4, 1, 2, 4];
}
