//! The kernel with all areas as an evaluator, and the reader for plain-English cells.
use crate::json::Json;
use crate::session::{Evaluator, Reply};
use quod_engine::natural::{interpret, Request};
use quod_expr::Expr;
use quod_kernel::Kernel;

/// The kernel, and who asks: the date, for questions such as "days until Christmas".
pub struct Quod {
    pub kernel: Kernel,
    pub cx: quod_ask::Context,
}
impl Default for Quod {
    fn default() -> Quod {
        Quod { kernel: quod_all::system().kernel(), cx: Default::default() }
    }
}

impl Evaluator for Quod {
    fn ask(&mut self, text: &str) -> Reply {
        self.kernel.explain(true);
        let a = quod_all::reply(&mut self.kernel, text, &self.cx);
        match Json::parse(&quod_all::json(text, &self.kernel, a)) {
            Ok(j) => Reply::from_json(j),
            Err(m) => crate::Output::error(format!("The answer could not be read: {m}")).into(),
        }
    }
    fn reset(&mut self) {
        self.kernel = self.kernel.fresh();
    }
}
/// The expression that a question in plain words stands for.
pub fn reader(t: &str) -> Option<Expr> {
    match interpret(t) {
        Ok(Request::Math(e)) => Some(e),
        _ => None,
    }
}
