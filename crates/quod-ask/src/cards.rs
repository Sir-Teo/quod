//! Cards that take longer than the answer itself, computed one at a time.
use crate::found::*;
use crate::page::*;
use crate::{graph, study, Brain, Context};
use quod_check as check;
use quod_engine::{eval, simplify as sp};
use quod_expr::Expr;
use quod_num::Rat;
use std::collections::VecDeque;

#[derive(Debug)]
pub enum Task {
    Graph(Expr, Expr),
    Picture(Expr),
    Properties(Expr, Expr),
    Shape(Expr, Expr),
    Calculus(Expr, Expr),
    Forms(Expr),
    Number(Expr),
    Related(Vec<String>),
}
pub fn plan(f: &mut Found) -> VecDeque<Task> {
    let mut out = VecDeque::new();
    for s in std::mem::take(&mut f.subjects) {
        match s {
            Subject::Function(g, x) => {
                // Tidied, unless that would add points where the formula as typed has no value
                let g = if study::lost(&g, &x).is_empty() { quod_engine::arith::canon(&g) } else { g };
                // The answer to "plot x^2" is the picture itself
                if !f.cards.iter().any(|c| c.id == "plot") {
                    out.push_back(Task::Graph(g.clone(), x.clone()));
                }
                out.extend([Task::Properties(g.clone(), x.clone()), Task::Shape(g.clone(), x.clone()), Task::Calculus(g, x)]);
            }
            Subject::Picture(e) => out.push_back(Task::Picture(e)),
            Subject::Number(e) => out.push_back(Task::Number(e)),
            Subject::Formula(e) => out.push_back(Task::Forms(e)),
        }
    }
    if !f.related.is_empty() {
        out.push_back(Task::Related(std::mem::take(&mut f.related)));
    }
    out
}
impl Task {
    pub fn run(self, cx: &Context, brain: &mut dyn Brain) -> Option<Card> {
        let rows = |id, title: &str, v: Vec<Row>| (!v.is_empty()).then(|| Card::new(id, title, Body::Rows(v)));
        match self {
            Task::Graph(f, x) => crate::hand::lend(brain.kernel(), || graph::of_function(&f, &x)).map(|s| Card::new("plot", "Graph", Body::Plot(Box::new(s)))),
            Task::Picture(e) => crate::hand::lend(brain.kernel(), || graph::scene(&e)).ok().map(|s| Card::new("plot", "Graph", Body::Plot(Box::new(s)))),
            Task::Properties(f, x) => rows("properties", "Properties", study::properties(&f, &x, brain)),
            Task::Shape(f, x) => rows("shape", "Shape of the graph", study::shape(&f, &x, brain)),
            Task::Calculus(f, x) => rows("calculus", "Calculus", study::calculus(&f, &x, brain)),
            Task::Forms(e) => rows("forms", "Other forms", forms(&e, brain)),
            Task::Number(e) => rows("forms", "Other forms", number_forms(&e)),
            Task::Related(v) => {
                let v: Vec<Link> = v.into_iter().filter(|q| crate::read::works(q, cx, brain)).take(4).map(|q| Link::new(q.clone(), q)).collect();
                (!v.is_empty()).then(|| Card::new("related", "Related questions", Body::Links(v)))
            }
        }
    }
}
/// The same formula written differently. Only forms that the checker could prove equal are shown.
fn forms(e: &Expr, brain: &mut dyn Brain) -> Vec<Row> {
    let mut seen = vec![e.clone()];
    let mut out = vec![];
    let mut heads = vec![("Expanded", "Expand"), ("Factored", "Factor"), ("Simplified", "Simplify"), ("One fraction", "Together")];
    if e.variables().len() == 1 {
        heads.push(("Partial fractions", "Apart"));
    }
    for (label, h) in heads {
        let Ok(v) = brain.run(&call(h, &[e])) else { continue };
        if eval::is_unevaluated(&v) || v.leaves() > 200 || seen.contains(&v) {
            continue;
        }
        if let Some(p) = check::equal(e, &v) {
            seen.push(v.clone());
            out.push(Row::new(label, &v, Grade::exact_or_proved(&p)));
        }
    }
    out
}
fn number_forms(e: &Expr) -> Vec<Row> {
    let mut out = vec![];
    let Some(r) = e.as_rat() else {
        let d = short(e, 30);
        if !d.is_empty() {
            out.push(Row::new("Decimal", d, Grade::CERTIFIED));
        }
        let s = sp::radsimp(e);
        if s != *e && check::prove_equal(e, &s) {
            out.push(Row::new("Without a root below the line", &s, Grade::EXACT));
        }
        return out;
    };
    if r.is_int() {
        let n = r.num();
        let len = n.to_string().trim_start_matches('-').len();
        if (2..=40).contains(&len) || n.to_i64().is_some_and(|n| n > 3) {
            let (f, done) = quod_num::prime::factor_with(&n.abs(), 20_000_000);
            if done && (f.len() > 1 || f.first().is_some_and(|f| f.1 > 1)) && !n.is_neg() {
                let t = f.iter().map(|(p, k)| if *k == 1 { p.to_string() } else { format!("{p}^{k}") }).collect::<Vec<_>>().join(" * ");
                let g = check::factorization(n, &f).map_or(Grade::EXACT, |p| Grade::proved(&p));
                out.push(Row::new("Prime factors", t, g).ask(format!("factor {n}")));
            }
        }
        if len > 12 {
            out.push(Row::new("Digits", len.to_string(), Grade::EXACT));
            out.push(Row::new("Scientific notation", crate::numbers::scientific(&r, 6), if n.to_string().trim_end_matches('0').len() <= 6 { Grade::EXACT } else { Grade::CERTIFIED }));
        }
        return out;
    }
    if matches!(e.node(), quod_expr::Node::Dec(..)) || crate::numbers::finite(&r) {
        out.push(Row::new("Fraction", &Expr::rat(r.clone()), Grade::EXACT));
    }
    if r.abs() > Rat::one() {
        let w = r.abs().floor();
        let rest = r.abs() - Rat::from(w.clone());
        out.push(Row::new("Mixed number", format!("{}{w} {rest}", if r.is_neg() { "-" } else { "" }), Grade::EXACT));
    }
    let pct = &r * &Rat::from(100);
    if crate::numbers::finite(&pct) {
        out.push(Row::new("Percentage", format!("{}%", crate::numbers::plain(&pct)), Grade::EXACT));
    }
    if let Some(t) = crate::numbers::repeating(&r) {
        out.push(Row::new("Decimal", t, Grade::EXACT));
    }
    out.retain(|w| w.value.text != e.to_string());
    out
}
