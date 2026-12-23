//! The questions of `tests/ask` and `tests/trust`, answered by this crate alone.
use quod_ask::{open, Asked, Context};
use quod_kernel::Kernel;
use quod_bridge::session as brain;
mod judge;
fn ask(q: &str, cx: &Context, en: &mut Kernel) -> Option<Asked> {
    Some(open(q, cx, en))
}
