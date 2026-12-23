//! Which definition is tried first: the more specific one, and of two that cannot be compared the older one.
use crate::language::defs::Rule;
use quod_expr::{flag, sym, Expr, Sym};
use quod_num::work;
use std::cmp::Ordering::{self, *};
use std::sync::Arc;

/// Put a rule where it belongs. When the budget runs out on the way the result is worthless, and the caller has to look.
pub(crate) fn insert(down: &mut Vec<Arc<Rule>>, r: Arc<Rule>) {
    let first = down.iter().position(|o| before(&r, o)).unwrap_or(down.len());
    let last = down.iter().rposition(|o| before(o, &r)).map_or(0, |k| k + 1);
    down.insert(first, r);
    if last > first {
        // Something more specific stands behind something less specific that has nothing to do with it. Sort again:
        // always the oldest of those that no other one has to precede.
        let mut old = std::mem::take(down);
        old.sort_by_key(|r| r.age);
        while !old.is_empty() {
            if !work::spend(old.len() as u64) {
                return;
            }
            let k = (0..old.len()).find(|k| !old.iter().any(|o| before(o, &old[*k]))).unwrap_or(0);
            down.push(old.remove(k));
        }
    }
}
fn before(a: &Rule, b: &Rule) -> bool {
    let (n, m) = (repeated(&a.lhs), repeated(&b.lhs));
    let more = |a: &Rule| a.cond.is_some();
    match compare(&a.lhs, &b.lhs) {
        Some(Less) => true,
        // f[x_, x_] before f[x_, y_]; with a condition before without one.
        Some(Equal) => match (m.cmp(&n), more(b).cmp(&more(a))) {
            (Less, Less | Equal) | (Equal, Less) => true,
            _ => false,
        },
        _ => false,
    }
}
/// How many pattern variables stand where another one of the same name stood before.
fn repeated(p: &Expr) -> usize {
    let mut v: Vec<Sym> = vec![];
    p.visit(&mut |t| {
        v.extend(t.args_if(sym::PATTERN).and_then(|a| a.first()?.as_sym()));
        t.flags() & flag::PATTERN != 0
    });
    let n = v.len();
    v.sort_by_key(|s| (s.id(), s.serial()));
    v.dedup();
    n - v.len()
}
/// The pattern without names, and whether something has to be true of it.
fn plain(mut p: &Expr) -> (&Expr, bool) {
    let mut tested = false;
    loop {
        p = match (p.head_sym(), p.args()) {
            (Some(sym::PATTERN), [_, q]) | (Some(sym::HOLD_PATTERN), [q]) => q,
            (Some(sym::CONDITION | sym::PATTERN_TEST), [q, _]) => {
                tested = true;
                q
            }
            _ => return (p, tested),
        };
    }
}
/// How many expressions a pattern takes at most, roughly: one, some, any number.
fn width(p: &Expr) -> u8 {
    match plain(p).0.head_sym() {
        Some(sym::BLANK_SEQ | sym::REPEATED) => 1,
        Some(sym::BLANK_NULL_SEQ) => 2,
        _ => 0,
    }
}
/// `Less`: whatever `a` matches, `b` matches too. `None`: neither is known to be more specific.
fn compare(a: &Expr, b: &Expr) -> Option<Ordering> {
    let ((p, s), (q, t)) = (plain(a), plain(b));
    let o = match inner(p, q)? {
        Equal if s && t && a != b => {
            // Two different tests say nothing about each other.
            return if tests(a) == tests(b) { Some(Equal) } else { None };
        }
        o => o,
    };
    match (o, s, t) {
        (o, false, false) | (o, true, true) => Some(o),
        (Less | Equal, true, false) => Some(Less),
        (Greater | Equal, false, true) => Some(Greater),
        _ => None,
    }
}
fn tests(p: &Expr) -> Vec<Expr> {
    match (p.head_sym(), p.args()) {
        (Some(sym::PATTERN), [_, q]) | (Some(sym::HOLD_PATTERN), [q]) => tests(q),
        (Some(sym::CONDITION | sym::PATTERN_TEST), [q, c]) => std::iter::once(c.clone()).chain(tests(q)).collect(),
        _ => vec![],
    }
}
fn blank(p: &Expr) -> Option<Option<&Expr>> {
    matches!(p.head_sym(), Some(sym::BLANK | sym::BLANK_SEQ | sym::BLANK_NULL_SEQ)).then(|| p.args().first())
}
fn inner(p: &Expr, q: &Expr) -> Option<Ordering> {
    work::spend(8);
    if p == q {
        return Some(Equal);
    }
    if p.depth().max(q.depth()) > 200 {
        return None;
    }
    match (blank(p), blank(q)) {
        (Some(g), Some(h)) => {
            let head = match (g, h) {
                (None, None) => Equal,
                (Some(_), None) => Less,
                (None, Some(_)) => Greater,
                (Some(g), Some(h)) => if g == h { Equal } else { return None },
            };
            both(head, width(p).cmp(&width(q)))
        }
        (None, Some(h)) => h.is_none_or(|h| p.head() == h).then_some(Less),
        (Some(_), None) => inner(q, p).map(Ordering::reverse),
        (None, None) => {
            if p.is_atom() || q.is_atom() || special(p) || special(q) {
                return None;
            }
            let head = compare(p.head(), q.head())?;
            let (a, b) = (p.args(), q.args());
            if a.len() != b.len() || a.iter().chain(b).any(|x| width(x) > 0) && a.iter().zip(b).any(|(x, y)| width(x) != width(y)) {
                // One of them takes any number of arguments.
                let wide = |v: &[Expr]| v.iter().map(width).max().unwrap_or(0);
                return if wide(a) == wide(b) { None } else { both(head, wide(a).cmp(&wide(b))) };
            }
            a.iter().zip(b).try_fold(head, |o, (x, y)| both(o, compare(x, y)?))
        }
    }
}
/// Patterns whose arguments are not the arguments of what they match.
fn special(p: &Expr) -> bool {
    matches!(p.head_sym(), Some(sym::ALTERNATIVES | sym::EXCEPT | sym::OPTIONAL | sym::REPEATED | sym::VERBATIM))
}
fn both(a: Ordering, b: Ordering) -> Option<Ordering> {
    match (a, b) {
        (Equal, o) | (o, Equal) => Some(o),
        _ if a == b => Some(a),
        _ => None,
    }
}
