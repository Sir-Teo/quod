//! Matching outside definitions: `MatchQ`, `Cases`, `Switch`, the rules of `ReplaceAll`.
//!
//! What the pattern matched is put into its tests and into the right side of the rule as text, and whoever asked
//! evaluates that. Definitions use the slots of the evaluator instead: see `eval/rules.rs`.
use crate::language::defs::{Rule, Serials};
use crate::language::lower::close;
use crate::language::pat::{Ev, Matcher, Prog};
use crate::{Kind, Refusal, Stop};
use quod_expr::Expr;
use quod_num::work;
use std::sync::Arc;

#[derive(Default)]
pub(crate) struct Fit {
    pub m: Matcher,
}
pub(crate) enum Now {
    Yes,
    No,
    /// Evaluate this and call `answer`.
    Ask(Expr),
}
fn no_names<T>() -> Result<T, Stop> {
    Err(Stop::Refuse(Refusal { kind: Kind::Budget, text: "This session has used up its local variables".into(), at: None }))
}
impl Fit {
    /// Does `e` match? `part`: see `Matcher::start`.
    pub fn start(&mut self, prog: &Arc<Prog>, e: &Expr, part: bool, serials: &Serials) -> Result<Now, Stop> {
        self.m.start(prog, e, part);
        let ev = self.m.run();
        self.now(ev, serials)
    }
    pub fn answer(&mut self, ok: bool, serials: &Serials) -> Result<Now, Stop> {
        let ev = self.m.answer(ok);
        self.now(ev, serials)
    }
    /// Another match after a successful one.
    pub fn more(&mut self, serials: &Serials) -> Result<Now, Stop> {
        let ev = self.m.back();
        self.now(ev, serials)
    }
    fn now(&self, ev: Ev, serials: &Serials) -> Result<Now, Stop> {
        Ok(match ev {
            Ev::Match => Now::Yes,
            Ev::Fail => Now::No,
            Ev::Ask(t) => Now::Ask(self.put(&t, false, serials)?),
        })
    }
    fn put(&self, e: &Expr, end: bool, serials: &Serials) -> Result<Expr, Stop> {
        work::spend(e.size());
        let env: Vec<Expr> = (0..self.m.binds.len()).map(|i| self.m.bound(i, end)).collect();
        close(e, &env, serials).map_or_else(no_names, Ok)
    }
    /// The right side of the rule for the present match, with the arguments that a `Flat` function had besides.
    pub fn result(&mut self, r: &Rule, head: &Expr, serials: &Serials) -> Result<Expr, Stop> {
        let v = self.put(&r.rhs, true, serials)?;
        Ok(match self.m.outside.take() {
            Some((mut a, b)) if !a.is_empty() || !b.is_empty() => {
                a.push(v);
                a.extend(b);
                Expr::apply(head.clone(), a)
            }
            _ => v,
        })
    }
}
