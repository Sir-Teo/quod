//! Wolfram-style pattern matching with backtracking.
use crate::eval::Engine;
use quod_expr::{Expr, Node, Sym};

pub type Binds = Vec<(Sym, Expr)>;
type K<'a> = &'a mut dyn FnMut(&mut Engine, &Binds) -> bool;

fn default_for(h: &str) -> Option<i64> {
    match h {
        "Plus" => Some(0),
        "Times" | "Power" => Some(1),
        _ => None,
    }
}
fn orderless(h: &str) -> bool {
    matches!(h, "Plus" | "Times" | "Max" | "Min" | "GCD" | "LCM")
}
fn flat(h: &str) -> bool {
    matches!(h, "Plus" | "Times")
}
/// (minimum, maximum) number of elements a pattern can consume in a sequence.
fn arity(p: &Expr) -> (usize, usize) {
    match (p.head_name(), p.args()) {
        (Some("BlankSequence"), _) => (1, usize::MAX),
        (Some("BlankNullSequence"), _) => (0, usize::MAX),
        (Some("Pattern"), [_, q]) | (Some("Condition" | "PatternTest"), [q, _]) => arity(q),
        (Some("Optional"), _) => (0, 1),
        _ => (1, 1),
    }
}
fn has_pattern(p: &Expr) -> bool {
    p.any(&mut |t| matches!(t.head_name(), Some("Blank" | "BlankSequence" | "BlankNullSequence" | "Pattern" | "Alternatives" | "Except")))
}
pub fn head_of(e: &Expr) -> Expr {
    match &**e {
        Node::Int(_) => Expr::sym("Integer"),
        Node::Rat(_) => Expr::sym("Rational"),
        Node::Real(_) | Node::Dec(..) => Expr::sym("Real"),
        Node::Str(_) => Expr::sym("String"),
        Node::Sym(_) => Expr::sym("Symbol"),
        Node::Fn(h, _) => h.clone(),
    }
}
fn bind(b: &Binds, name: Sym, v: &Expr) -> Option<Binds> {
    if let Some((_, w)) = b.iter().find(|(n, _)| *n == name) {
        return if w == v { Some(b.clone()) } else { None };
    }
    let mut b = b.clone();
    b.push((name, v.clone()));
    Some(b)
}
pub fn fill(e: &Expr, b: &Binds) -> Expr {
    match &**e {
        Node::Sym(s) => b.iter().find(|(n, _)| n == s).map_or_else(|| e.clone(), |x| x.1.clone()),
        Node::Fn(h, a) => Expr::apply(fill(h, b), a.iter().map(|x| fill(x, b)).collect()),
        _ => e.clone(),
    }
}
/// Match e against p; calls k on each way to match until it returns true.
pub fn match_one(en: &mut Engine, p: &Expr, e: &Expr, b: &Binds, k: K) -> bool {
    en.ops += 1;
    match (p.head_name(), p.args()) {
        (Some("Blank" | "BlankSequence" | "BlankNullSequence"), a) => {
            let ok = a.is_empty() || (e.args_of("Sequence").map_or(head_of(e) == a[0], |v| v.iter().all(|x| head_of(x) == a[0])));
            return ok && k(en, b);
        }
        (Some("Pattern"), [n, q]) => {
            let Some(n) = n.as_sym() else { return false };
            return match_one(en, q, e, b, &mut |en, b| bind(b, n, e).is_some_and(|b| k(en, &b)));
        }
        (Some("Condition"), [q, t]) => {
            return match_one(en, q, e, b, &mut |en, b| en.eval(&fill(t, b)).is_ok_and(|v| v.is_sym("True")) && k(en, b));
        }
        (Some("PatternTest"), [q, t]) => {
            return match_one(en, q, e, b, &mut |en, b| {
                let items = e.args_of("Sequence").map_or(vec![e.clone()], |v| v.to_vec());
                items.iter().all(|x| en.eval(&Expr::apply(t.clone(), vec![x.clone()])).is_ok_and(|v| v.is_sym("True"))) && k(en, b)
            });
        }
        (Some("Alternatives"), a) => return a.iter().any(|q| match_one(en, q, e, b, k)),
        (Some("Except"), [q]) => return !match_one(en, q, e, b, &mut |_, _| true) && k(en, b),
        (Some("HoldPattern"), [q]) => return match_one(en, q, e, b, k),
        (Some("Verbatim"), [q]) => return q == e && k(en, b),
        (Some("Optional"), a) => return match_one(en, &a[0], e, b, k),
        _ => {}
    }
    let Node::Fn(h, ps) = &**p else {
        return p == e && k(en, b);
    };
    if !has_pattern(p) {
        return p == e && k(en, b);
    }
    let name = h.as_sym().map_or("", |s| s.name());
    if let Node::Fn(eh, es) = &**e {
        if name.is_empty() || eh.as_sym().is_none() {
            let (ps, es) = (ps.clone(), es.clone());
            return match_one(en, h, eh, b, &mut |en, b| match_seq(en, "", &ps, &es, b, k));
        }
        if h == eh {
            let hit = if orderless(name) { match_bag(en, name, &order(ps), es, b, k) } else { match_seq(en, name, ps, es, b, k) };
            if hit {
                return true;
            }
        }
    }
    // x matches a_. x^n_. through the default values
    if default_for(name).is_some() && ps.iter().any(|q| q.head_name() == Some("Optional")) && head_of(e) != *h {
        let one = [e.clone()];
        return if orderless(name) { match_bag(en, name, &order(ps), &one, b, k) } else { match_seq(en, name, ps, &one, b, k) };
    }
    false
}
/// Try the most specific patterns first.
fn order(ps: &[Expr]) -> Vec<Expr> {
    let mut v = ps.to_vec();
    v.sort_by_key(|p| {
        if !has_pattern(p) {
            0
        } else if p.head_name() == Some("Optional") {
            3
        } else if arity(p).1 > 1 {
            4
        } else if matches!(p.head_name(), Some("Pattern" | "Blank" | "Condition" | "PatternTest")) {
            2
        } else {
            1
        }
    });
    v
}
fn seq(v: &[Expr]) -> Expr {
    if v.len() == 1 { v[0].clone() } else { Expr::call("Sequence", v.to_vec()) }
}
fn opt_default(p: &Expr, h: &str) -> Option<Expr> {
    match p.args() {
        [_, d] => Some(d.clone()),
        _ => default_for(h).map(Expr::from),
    }
}
fn match_seq(en: &mut Engine, h: &str, ps: &[Expr], es: &[Expr], b: &Binds, k: K) -> bool {
    let Some(p) = ps.first() else { return es.is_empty() && k(en, b) };
    let (lo, hi) = arity(p);
    let rest_min: usize = ps[1..].iter().map(|q| arity(q).0).sum();
    if es.len() < lo + rest_min {
        return false;
    }
    let top = hi.min(es.len() - rest_min);
    if p.head_name() == Some("Optional") {
        if top >= 1 && match_one(en, p, &es[0], b, &mut |en, b| match_seq(en, h, &ps[1..], &es[1..], b, k)) {
            return true;
        }
        let Some(d) = opt_default(p, h) else { return false };
        return match_one(en, &p.args()[0], &d, b, &mut |en, b| match_seq(en, h, &ps[1..], es, b, k));
    }
    for n in lo..=top {
        let item = if hi == 1 { es[0].clone() } else { seq(&es[..n]) };
        if match_one(en, p, &item, b, &mut |en, b| match_seq(en, h, &ps[1..], &es[n..], b, k)) {
            return true;
        }
    }
    false
}
/// Orderless matching; in flat functions a lone last pattern takes everything left.
fn match_bag(en: &mut Engine, h: &str, ps: &[Expr], es: &[Expr], b: &Binds, k: K) -> bool {
    let Some(p) = ps.first() else { return es.is_empty() && k(en, b) };
    let (lo, hi) = arity(p);
    if ps.len() == 1 {
        if es.is_empty() {
            if p.head_name() == Some("Optional") {
                return opt_default(p, h).is_some_and(|d| match_one(en, &p.args()[0], &d, b, k));
            }
            return lo == 0 && match_one(en, p, &seq(&[]), b, k);
        }
        let item = if es.len() == 1 {
            es[0].clone()
        } else if hi > 1 {
            seq(es)
        } else if flat(h) {
            Expr::call(h, es.to_vec())
        } else {
            return false;
        };
        return match_one(en, p, &item, b, k);
    }
    for i in 0..es.len() {
        let mut rest = es.to_vec();
        let x = rest.remove(i);
        if match_one(en, p, &x, b, &mut |en, b| match_bag(en, h, &ps[1..], &rest, b, k)) {
            return true;
        }
    }
    if p.head_name() == Some("Optional") {
        if let Some(d) = opt_default(p, h) {
            return match_one(en, &p.args()[0], &d, b, &mut |en, b| match_bag(en, h, &ps[1..], es, b, k));
        }
    }
    lo == 0 && match_one(en, p, &seq(&[]), b, &mut |en, b| match_bag(en, h, &ps[1..], es, b, k))
}
pub fn first_match(en: &mut Engine, p: &Expr, e: &Expr) -> Option<Binds> {
    let mut out = None;
    match_one(en, p, e, &vec![], &mut |_, b| {
        out = Some(b.clone());
        true
    });
    out
}
