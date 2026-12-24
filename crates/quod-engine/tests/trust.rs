//! The trust gate: hostile and everyday questions with known true answers.
//!
//! Each line of `tests/trust/*.tsv` is `question <TAB> rule <TAB> truth`. `#` starts a comment.
//! A question may hold several inputs separated by ` ;;; `, run in one session; the last is judged.
//!
//! | Rule | Passes when |
//! |---|---|
//! | `text` | the words or result shown are exactly the truth (alternatives separated by ` || `) |
//! | `value` | the result equals the truth, compared numerically (at sample points if it has variables) |
//! | `roots` | the solutions of a one-variable equation are exactly the listed set, e.g. `{2, 3}` |
//! | `declines` | an error is given, or an answer with no "proved" or "checked" badge |
//! | `proved` | like `text`, and the grade must be "proved". The new kernel has more grades, and its gate (quod-bridge/tests/trust.rs) takes "exact" and "certified" as well: what the old engine calls proved is there often plain exact arithmetic |
//!
//! `?text`, `?value` and `?roots` also accept declining. What none of them ever accept is a
//! wrong answer wearing a badge. Set `TRUST=name` to run only files whose name contains it, and
//! `TRUST_DIR=path` to run another set of questions. `TRUST_DECLINED=1` with `--nocapture`
//! lists the questions that were declined although an answer exists.
#[path = "../../../tests/trust/harness.rs"]
mod harness;
use harness::{gate, Got};
use quod_engine::answer::{answer, Grade};
use quod_engine::Engine;

fn ask(inputs: &[&str]) -> Result<Got, String> {
    let mut en = Engine::new();
    let mut got = Err("no input".to_string());
    for q in inputs {
        got = answer(&mut en, q);
    }
    let a = got?;
    let shown = a.words.clone().or(a.result.as_ref().map(|r| r.to_string())).unwrap_or_default();
    Ok(Got { line: format!("{shown} [{}] {}", a.grade().name(), a.reason()), shown, badge: matches!(a.grade(), Grade::Proved | Grade::Checked), proved: a.grade() == Grade::Proved, result: a.result })
}
#[test]
fn no_wrong_answer_wears_a_badge() {
    // Programs, which only the kernel runs; crates/quod-bridge/tests/trust.rs asks them there.
    gate(ask, &["numbers.tsv:92", "numbers.tsv:96"]);
}
