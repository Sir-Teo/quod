//! The expression tree shared by every part of Quod, plus parsing and typesetting.
//!
//! As in the Wolfram Language, everything is either an atom or `head[args...]`.
#![forbid(unsafe_code)]
mod assoc;
mod expr;
mod layout;
mod parse;
mod print;
mod shown;
#[path = "sym.rs"]
mod symbol;
pub mod wire;
mod wish;
pub use assoc::Assoc;
pub use expr::{call_hash, cmp, flag, into_args, symbol_bit, Data, Expr, Leaf, Node, Packed, Source, MOST_DIGITS, MOST_DIMENSIONS};
pub use layout::{layout, to_mathml, to_tex, MBox};
pub use parse::{characters, foreign, parse, parse_all, parse_lines, parse_math, parse_words, ParseError};
pub use print::LONGEST_TEXT;
pub use shown::{dressed, full_form, plain, powers};
pub use symbol::{sym, Sym};
pub use wish::{Got, Named, Wish};

use quod_num::Int;

/// As `is_constant_sym`, for code written against the old API.
pub fn is_constant(s: &str) -> bool {
    is_constant_sym(Sym::new(s))
}
pub fn is_constant_sym(s: Sym) -> bool {
    CONSTANTS.contains(&s)
}
/// Names with a fixed meaning that no table of functions has.
pub const CONSTANTS: &[Sym] = {
    use sym::*;
    &[
        PI, E, I, EULER_GAMMA, GOLDEN_RATIO, CATALAN, DEGREE, INFINITY, COMPLEX_INFINITY, INDETERMINATE, TRUE, FALSE, NULL, INTEGERS, REALS, COMPLEXES,
    ]
};
pub(crate) fn mix(a: u64, b: u64) -> u64 {
    let x = (a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    x ^ (x >> 32)
}
fn hash_bytes(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, x| mix(h, *x as u64 + 1))
}
fn hash_int(n: &Int) -> u64 {
    match n.to_i64() {
        Some(x) => mix(1, x as u64),
        None => hash_bytes(&n.to_le_bytes()),
    }
}
