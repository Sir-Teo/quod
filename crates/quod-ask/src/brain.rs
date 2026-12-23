//! The one place where the evaluator is called, so that another one can take over.
use quod_engine::answer::{self, Answer};
use quod_engine::Engine;
use quod_expr::Expr;

pub trait Brain {
    /// Evaluate. Nothing is claimed about the result.
    fn run(&mut self, e: &Expr) -> Result<Expr, String>;
    /// Evaluate and have the result tested.
    fn answer(&mut self, e: &Expr) -> Result<Answer, String>;
    /// Answer a line of the language or a question in school notation. Definitions stay for the next one.
    fn answer_text(&mut self, text: &str) -> Result<Answer, String>;
    /// A new evaluator without definitions or history, to try questions out with.
    fn fresh(&self) -> Box<dyn Brain>;
}
impl Brain for Engine<'_> {
    fn run(&mut self, e: &Expr) -> Result<Expr, String> {
        Engine::run(self, e)
    }
    fn answer(&mut self, e: &Expr) -> Result<Answer, String> {
        answer::answer_expr(self, e, false)
    }
    fn answer_text(&mut self, text: &str) -> Result<Answer, String> {
        answer::answer_with(self, text, false)
    }
    fn fresh(&self) -> Box<dyn Brain> {
        Box::new(Engine::new())
    }
}
