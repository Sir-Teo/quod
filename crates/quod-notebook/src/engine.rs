//! The kernel with all areas as an evaluator, and the reader for plain-English cells.
use crate::json::Json;
use crate::session::{Evaluator, Reply};
use quod_bridge::beside;
use quod_engine::natural::{interpret, Request};
use quod_expr::Expr;
use quod_kernel::Kernel;

pub struct Quod(pub Kernel);
impl Default for Quod {
    fn default() -> Quod {
        Quod(quod_all::system().kernel())
    }
}

impl Evaluator for Quod {
    fn ask(&mut self, text: &str) -> Reply {
        self.0.explain(true);
        let a = quod_all::reply(&mut self.0, text);
        match Json::parse(&beside::to_json(text, &self.0, &a)) {
            Ok(j) => Reply::from_json(j),
            Err(m) => crate::Output::error(format!("The answer could not be read: {m}")).into(),
        }
    }
    fn reset(&mut self) {
        self.0 = self.0.fresh();
    }
}
/// The expression that a question in plain words stands for.
pub fn reader(t: &str) -> Option<Expr> {
    match interpret(t) {
        Ok(Request::Math(e)) => Some(e),
        _ => None,
    }
}
