//! The questions of `tests/ask` and `tests/trust` once more, as the web page answers them: the areas read first. Those that
//! the areas leave alone are answered as before, and `quod-ask` tests them.
use quod_all::door::{open, By};
use quod_ask::{Asked, Context};
use quod_engine::Engine;
use std::sync::LazyLock;
#[path = "../../quod-ask/tests/judge/mod.rs"]
mod judge;
static SYSTEM: LazyLock<quod_host::System> = LazyLock::new(quod_all::system);
fn ask(q: &str, cx: &Context, en: &mut Engine) -> Option<Asked> {
    if SYSTEM.ask(q).answers.is_empty() {
        return None;
    }
    let (page, by) = open(&SYSTEM, q, cx, en);
    if by == By::Areas && std::env::var("ASK_SHOW").is_ok() {
        println!("{q}  =>  {}", page.page.answer.as_ref().map_or(page.page.problem.as_ref().map_or(String::new(), |p| p.message.clone()), |a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" ; ")));
    }
    (by == By::Areas).then_some(page)
}
