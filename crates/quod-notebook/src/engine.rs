//! quod-engine as an evaluator, and its reader for plain-English cells.
use crate::json::Json;
use crate::session::{Evaluator, Reply};
use quod_engine::natural::{interpret, Request};
use quod_engine::{answer, Engine};
use quod_expr::Expr;

pub struct QuodEngine(pub Engine<'static>);
impl Default for QuodEngine {
    fn default() -> QuodEngine {
        QuodEngine(Engine::new())
    }
}

impl Evaluator for QuodEngine {
    fn ask(&mut self, text: &str) -> Reply {
        let a = answer::answer(&mut self.0, text);
        match Json::parse(&answer::to_json(text, &a)) {
            Ok(j) => Reply::from_json(j),
            Err(m) => crate::Output::error(format!("The engine's answer could not be read: {m}")).into(),
        }
    }
    fn reset(&mut self) {
        self.0 = Engine::new();
    }
}
/// The expression that a question in plain words stands for.
pub fn reader(t: &str) -> Option<Expr> {
    match interpret(t) {
        Ok(Request::Math(e)) => Some(e),
        _ => None,
    }
}
