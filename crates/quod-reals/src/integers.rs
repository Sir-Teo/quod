use crate::answer::Answer;
use quod_expr::Expr;
pub fn reduce_integers(_e: &Expr, _vars: &[Expr]) -> Answer { Answer::refused("Integer statements are not handled yet.") }
