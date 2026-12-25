//! The questions of `tests/ask` and `tests/trust`, answered by this crate alone. Those of `figures.tsv` and `electricity.tsv` belong to areas,
//! and `crates/quod-all` asks them.
use quod_ask::{open, Asked, Context};
use quod_kernel::Kernel;
use quod_bridge::session as brain;
mod judge;
fn ask(q: &str, cx: &Context, en: &mut Kernel) -> Option<Asked> {
    let figure = concat!(include_str!("../../../tests/ask/figures.tsv"), include_str!("../../../tests/ask/electricity.tsv"), include_str!("../../../tests/ask/nuclei.tsv")).lines().any(|l| l.split('\t').next() == Some(q));
    (!figure).then(|| open(q, cx, en))
}
