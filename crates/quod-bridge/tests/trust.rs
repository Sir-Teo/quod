//! The trust gate, asked of the kernel with the functions of this crate behind it. The rules are in tests/trust/harness.rs.
#[path = "../../../tests/trust/harness.rs"]
mod harness;
use harness::{gate, Got};
use quod_bridge::reply::{name, reply};
use quod_kernel::{Grade, Kernel, Registry};
use std::sync::{Arc, LazyLock};

static TABLE: LazyLock<Arc<Registry>> = LazyLock::new(|| quod_bridge::registry(&[]).unwrap());

fn ask(inputs: &[&str]) -> Result<Got, String> {
    let mut k = Kernel::new(TABLE.clone());
    let mut got = Err("no input".to_string());
    for q in inputs {
        got = reply(&mut k, q);
    }
    let r = got?;
    let shown = r.shown();
    let proved = matches!(r.grade, Grade::Proved | Grade::Exact | Grade::Certified);
    // The harness has no numbers for Zeta and its like; the kernel has.
    let number = r.result.as_ref().filter(|v| v.variables().is_empty() && !v.is_list() && quod_engine::numeric::eval(v, &[]).is_none());
    let number = number.and_then(|v| k.answer(&quod_expr::Expr::call("N", vec![v.clone()]), quod_bridge::reply::limits()).value().ok().filter(|v| v.is_number()).cloned());
    Ok(Got { line: format!("{shown} [{}] {}", name(r.grade), r.notes.join(" ")), shown, badge: proved || matches!(r.grade, Grade::Sourced | Grade::Checked), proved, result: number.or(r.result) })
}
#[test]
fn no_wrong_answer_wears_a_badge() {
    gate(ask);
}
