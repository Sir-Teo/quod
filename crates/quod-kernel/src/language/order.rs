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
    // Most pairs have nothing to do with each other, and that is quickly seen
    let Some(o @ (Less | Equal)) = compare(&a.lhs, &b.lhs) else { return false };
    let (n, m) = (repeated(&a.lhs), repeated(&b.lhs));
    let more = |a: &Rule| a.cond.is_some();
    match o {
        // f[0, y_] is not a case of f[x_, x_].
        Less => m <= n,
        // f[x_, x_] before f[x_, y_]; with a condition before without one.
        _ => match (m.cmp(&n), more(b).cmp(&more(a))) {
            (Less, Less | Equal) | (Equal, Less) => true,
            _ => false,
        },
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
            (Some(sym::PATTERN), [_, q]) | (Some(sym::HOLD_PATTERN | sym::LONGEST | sym::SHORTEST), [q]) => q,
            (Some(sym::CONDITION | sym::PATTERN_TEST), [q, _]) => {
                tested = true;
                q
            }
            _ => return (p, tested),
        };
    }
}
/// How many arguments a pattern takes: at least none or one, whether it may be more than one, and what each of them is.
struct Run<'a> {
    none: bool,
    many: bool,
    /// `None`: anything.
    each: Option<&'a Expr>,
    head: Option<&'a Expr>,
    tested: bool,
}
fn run(p: &Expr) -> Run<'_> {
    let (q, tested) = plain(p);
    let (none, many) = match q.head_sym() {
        Some(sym::BLANK_SEQ | sym::REPEATED) => (false, true),
        Some(sym::BLANK_NULL_SEQ | sym::REPEATED_NULL | sym::OPTIONS_PATTERN) => (true, true),
        Some(sym::PATTERN_SEQ | sym::ORDERLESS_SEQ) => (true, true),
        Some(sym::OPTIONAL) => (true, false),
        _ => (false, false),
    };
    // So many times, or an order: more than can be compared here.
    let tested = tested || q.head().is(sym::REPEATED) && q.len() > 1 || q.head().is(sym::REPEATED_NULL) && q.len() > 1;
    let none = none || q.head().is(sym::REPEATED) && q.len() > 1;
    match q.head_sym() {
        Some(sym::BLANK_SEQ | sym::BLANK_NULL_SEQ) => Run { none, many, each: None, head: q.args().first(), tested },
        Some(sym::REPEATED | sym::REPEATED_NULL | sym::OPTIONAL) if !q.args().is_empty() => Run { none, many, each: Some(&q.args()[0]), head: None, tested },
        // What is tested is compared as a whole.
        _ => Run { none, many, each: Some(p), head: None, tested: many },
    }
}
/// Can `a`, which may have taken something already, take what `b` takes?
fn takes(a: &Run, b: &Run, used: bool) -> bool {
    if a.tested || b.many && !a.many || b.none && !a.none && !used {
        return false;
    }
    match (a.each, b.each) {
        (None, _) if a.head.is_none() => true,
        (None, Some(q)) => blank(plain(q).0).map_or_else(|| Some(plain(q).0.head()) == a.head, |h| h == a.head),
        (None, None) => a.head == b.head,
        (Some(p), Some(q)) => matches!(compare(q, p), Some(Less | Equal)),
        (Some(p), None) => matches!(blank(p), Some(h) if h.is_none() || h == b.head),
    }
}
/// Is every list of arguments that `b` matches one that `a` matches? `false`: not that one could see it.
fn covers(a: &[Expr], b: &[Expr]) -> bool {
    let (a, b): (Vec<Run>, Vec<Run>) = (a.iter().map(run).collect(), b.iter().map(run).collect());
    let n = b.len();
    // `rest[j]`: do the elements of `a` from number `i` on cover those of `b` from `j` on?
    let mut rest = vec![false; n + 1];
    rest[n] = true;
    for x in a.iter().rev() {
        if !work::spend(8 * n as u64 + 8) {
            return false;
        }
        // The same when `x` has taken something already and may take more.
        let mut more = rest.clone();
        let mut now = vec![false; n + 1];
        now[n] = x.none && rest[n];
        for j in (0..n).rev() {
            more[j] |= x.many && takes(x, &b[j], true) && more[j + 1];
            now[j] = x.none && rest[j] || takes(x, &b[j], false) && if x.many { more[j + 1] } else { rest[j + 1] };
        }
        rest = now;
    }
    rest[0]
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
        (o, false, false) => Some(o),
        (o, true, true) => (tests(a) == tests(b)).then_some(o),
        (Less | Equal, true, false) => Some(Less),
        (Greater | Equal, false, true) => Some(Greater),
        _ => None,
    }
}
fn tests(p: &Expr) -> Vec<Expr> {
    match (p.head_sym(), p.args()) {
        (Some(sym::PATTERN), [_, q]) | (Some(sym::HOLD_PATTERN | sym::LONGEST | sym::SHORTEST), [q]) => tests(q),
        (Some(sym::CONDITION | sym::PATTERN_TEST), [q, c]) => std::iter::once(c.clone()).chain(tests(q)).collect(),
        _ => vec![],
    }
}
fn blank(p: &Expr) -> Option<Option<&Expr>> {
    p.head().is(sym::BLANK).then(|| p.args().first())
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
        (Some(g), Some(h)) => match (g, h) {
            (None, None) => Some(Equal),
            (Some(_), None) => Some(Less),
            (None, Some(_)) => Some(Greater),
            (Some(g), Some(h)) => (g == h).then_some(Equal),
        },
        (None, Some(h)) => h.is_none_or(|h| p.head() == h).then_some(Less),
        (Some(_), None) => inner(q, p).map(Ordering::reverse),
        (None, None) => {
            if p.is_atom() || q.is_atom() || special(p) || special(q) {
                return None;
            }
            let head = compare(p.head(), q.head())?;
            let (a, b) = (p.args(), q.args());
            if a.iter().chain(b).any(|x| run(x).none || run(x).many) {
                return match (covers(a, b), covers(b, a)) {
                    (true, true) => Some(head),
                    (true, false) => both(head, Greater),
                    (false, true) => both(head, Less),
                    _ => None,
                };
            }
            if a.len() != b.len() {
                return None;
            }
            a.iter().zip(b).try_fold(head, |o, (x, y)| both(o, compare(x, y)?))
        }
    }
}
/// Patterns whose arguments are not the arguments of what they match.
fn special(p: &Expr) -> bool {
    matches!(p.head_sym(), Some(
        sym::ALTERNATIVES | sym::EXCEPT | sym::OPTIONAL | sym::REPEATED | sym::REPEATED_NULL | sym::VERBATIM | sym::BLANK_SEQ | sym::BLANK_NULL_SEQ | sym::PATTERN_SEQ | sym::ORDERLESS_SEQ | sym::OPTIONS_PATTERN | sym::KEY_VALUE_PATTERN
    ))
}
fn both(a: Ordering, b: Ordering) -> Option<Ordering> {
    match (a, b) {
        (Equal, o) | (o, Equal) => Some(o),
        _ if a == b => Some(a),
        _ => None,
    }
}
