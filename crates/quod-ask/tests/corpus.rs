//! The questions of `tests/ask` and `tests/trust`, answered by this crate alone. Those of `figures.tsv` belong to an area,
//! and `crates/quod-all` asks them.
use quod_ask::{open, Asked, Context};
use quod_kernel::Kernel;
use quod_bridge::session as brain;
mod judge;
fn ask(q: &str, cx: &Context, en: &mut Kernel) -> Option<Asked> {
    let figure = include_str!("../../../tests/ask/figures.tsv").lines().any(|l| l.split('\t').next() == Some(q));
    (!figure).then(|| open(q, cx, en))
}
