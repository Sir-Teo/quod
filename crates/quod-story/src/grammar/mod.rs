//! The phrases of a sentence: who and what (`Np`), size and comparison (`Adj`), what happens (`Clause`). Every way to read a
//! sentence as phrases is kept, and each has to use every word.
mod amount;
mod parts;
mod phrase;
mod sentence;
mod small;
mod verb;
mod words;
pub use parts::*;
pub use words::{has, Grammar, CLOSED, PREPS};
