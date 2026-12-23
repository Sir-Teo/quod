//! The questions of `tests/ask` and `tests/trust`, answered by this crate alone.
use quod_ask::{open, Asked, Context};
use quod_engine::Engine;
mod judge;
fn ask(q: &str, cx: &Context, en: &mut Engine) -> Option<Asked> {
    Some(open(q, cx, en))
}
