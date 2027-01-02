//! The questions of `tests/ask` and `tests/trust`, answered by this crate alone. Those of `figures.tsv`, `electricity.tsv`, `nuclei.tsv` and `joined.tsv` belong to areas,
//! and `crates/quod-all` asks them.
use quod_ask::{open, Asked, Context};
use quod_kernel::Kernel;
use quod_bridge::session as brain;
mod judge;
fn ask(q: &str, cx: &Context, en: &mut Kernel) -> Option<Asked> {
    let figure = concat!(include_str!("../../../tests/ask/figures.tsv"), include_str!("../../../tests/ask/electricity.tsv"), include_str!("../../../tests/ask/nuclei.tsv"), include_str!("../../../tests/ask/joined.tsv"), include_str!("../../../tests/ask/programs.tsv")).lines().any(|l| l.split('\t').next().is_some_and(|l| l.replace("\\n", "\n") == q));
    // The areas `tensors`, `numberfields` and `links` read these, and the older readers no longer do
    let moved = ["curvature of x^2 at 1", "integer solutions of 12x + 18y = 30", "20 dB as a power ratio"].contains(&q);
    (!figure && !moved).then(|| open(q, cx, en))
}
