//! What a page needs from an evaluator. The readers see no more of the kernel than this.
use quod_bridge::reply::{expression, limits, reply, Reply};
use quod_expr::Expr;
use quod_kernel::{Kernel, Outside};
use std::sync::Arc;

pub trait Brain {
    /// Evaluate. Nothing is claimed about the result.
    fn run(&mut self, e: &Expr) -> Result<Expr, String>;
    /// Evaluate, and say everything that is known about the result.
    fn answer(&mut self, e: &Expr) -> Result<Reply, String>;
    /// Answer a line of the language or a question in school notation. Definitions stay for the next one.
    fn answer_text(&mut self, text: &str) -> Result<Reply, String>;
    /// The kernel with the definitions of this session, for the pictures.
    fn kernel(&self) -> Kernel;
    /// A new evaluator without definitions or history, to try questions out with.
    fn fresh(&self) -> Box<dyn Brain>;
    /// The files that whoever asks has opened to calculations. A question in words has the same leave as a line of the language.
    fn outside(&self) -> Option<Arc<dyn Outside>> {
        None
    }
}
impl Brain for Kernel {
    fn run(&mut self, e: &Expr) -> Result<Expr, String> {
        Kernel::answer(self, e, limits()).value().cloned().map_err(|r| r.text.clone())
    }
    fn answer(&mut self, e: &Expr) -> Result<Reply, String> {
        self.explain(true);
        expression(self, e)
    }
    fn answer_text(&mut self, text: &str) -> Result<Reply, String> {
        self.explain(true);
        reply(self, text)
    }
    fn kernel(&self) -> Kernel {
        self.fork()
    }
    fn fresh(&self) -> Box<dyn Brain> {
        Box::new(Kernel::fresh(self))
    }
    fn outside(&self) -> Option<Arc<dyn Outside>> {
        Some(Kernel::outside(self))
    }
}
