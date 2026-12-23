//! The innermost loop of the matrix product with wide registers, for processors that have them. Multiply and add stay
//! separate operations, so the results are bit-for-bit those of the portable version in `dense`.
//!
//! This is the only file of the mathematics with `unsafe` in it. It is used from outside through safe functions only, and
//! docs/FOUNDATION.md says why it is here.
#![allow(unsafe_code)]
use std::arch::x86_64::*;
macro_rules! kernel {
    ($ty:ident, $name:ident, $feature:tt, $mr:literal, $nr:literal, $w:literal, $zero:ident, $set:ident, $load:ident, $store:ident, $add:ident, $mul:ident) => {
        /// Having one means that this processor has the instructions.
        #[derive(Clone, Copy)]
        pub struct $ty(());
        impl $ty {
            pub fn new() -> Option<$ty> {
                is_x86_feature_detected!($feature).then_some($ty(()))
            }
            #[inline]
            pub fn tile(self, k: usize, a: &[f64], b: &[f64]) -> [[f64; $nr]; $mr] {
                // SAFETY: `new` asked the processor.
                unsafe { $name(k, a, b) }
            }
        }
        #[target_feature(enable = $feature)]
        fn $name(k: usize, a: &[f64], b: &[f64]) -> [[f64; $nr]; $mr] {
            assert!(a.len() >= k * $mr && b.len() >= k * $nr);
            let mut t = [[$zero(); $nr / $w]; $mr];
            for l in 0..k {
                // SAFETY: the assertion above bounds every index.
                unsafe {
                    let p = b.as_ptr().add(l * $nr);
                    let v = [$load(p), $load(p.add($w)), $load(p.add(2 * $w))];
                    for i in 0..$mr {
                        let x = $set(*a.get_unchecked(l * $mr + i));
                        for j in 0..$nr / $w {
                            t[i][j] = $add(t[i][j], $mul(x, v[j]));
                        }
                    }
                }
            }
            let mut o = [[0.0; $nr]; $mr];
            for i in 0..$mr {
                for j in 0..$nr / $w {
                    // SAFETY: j * w + w <= nr
                    unsafe { $store(o[i].as_mut_ptr().add(j * $w), t[i][j]) };
                }
            }
            o
        }
    };
}
kernel!(Avx2, avx2, "avx2", 4, 12, 4, _mm256_setzero_pd, _mm256_set1_pd, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_add_pd, _mm256_mul_pd);
kernel!(Avx512, avx512, "avx512f", 8, 24, 8, _mm512_setzero_pd, _mm512_set1_pd, _mm512_loadu_pd, _mm512_storeu_pd, _mm512_add_pd, _mm512_mul_pd);
