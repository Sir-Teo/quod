//! `Query[a, b, ...]` and `Dataset`: a path into a table, level by level. What picks or orders rows works on the way down,
//! before the deeper levels are looked at; every other function works on the way back, on what the deeper levels gave.
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Query", "Query[a, b, ...][table] goes into a table level by level: All, a number, a key or Select[...] says which rows, and functions such as Total work on what the deeper levels gave").on_head(|cx, h, a| {
        let [d] = a else { return Ok(Out::Same) };
        let Some(e) = built(cx, h.args(), data(d), 0)? else { return Ok(Out::Same) };
        Ok(Out::Eval(if d.head_name() == Some("Dataset") { wrapped(e) } else { e }))
    }).examples(&[("Query[All,\"v\"][{<|\"v\"->2|>,<|\"v\"->5|>}]", "{2,5}"), ("Query[Select[#a>1&],\"b\"][{<|\"a\"->1,\"b\"->x|>,<|\"a\"->2,\"b\"->y|>}]", "{y}")]),
    f("Dataset", "Dataset[rows] is a table that can be asked: Dataset[rows][All, \"name\"] is one column of it, and Normal takes the rows out again").attrs(FORM).on_head(|cx, h, a| {
        let [d] = h.args() else { return Ok(Out::Same) };
        Ok(built(cx, a, d.clone(), 0)?.map_or(Out::Same, |e| Out::Eval(wrapped(e))))
    }).examples(&[("Normal[Dataset[{<|\"n\"->1|>,<|\"n\"->2|>}][All,\"n\"]]", "{1,2}")]),
];
/// The rows of a `Dataset`, and everything else as it is.
fn data(e: &Expr) -> Expr {
    e.args_of("Dataset").filter(|a| a.len() == 1).map_or_else(|| e.clone(), |a| a[0].clone())
}
/// A table again if it is one; a number or a text needs no frame.
fn wrapped(e: Expr) -> Expr {
    Expr::apply(quod_expr::parse("If[ListQ[#]||AssociationQ[#],Dataset[#],#]&").expect("a sound formula"), vec![e])
}
/// Functions that pick, order or group rows.
const DOWN: &[&str] = &["Select", "SelectFirst", "KeySelect", "KeyTake", "KeyDrop", "KeySort", "KeySortBy", "SortBy", "ReverseSortBy", "GroupBy", "TakeLargestBy", "TakeSmallestBy", "MaximalBy", "MinimalBy", "DeleteDuplicatesBy", "DeleteMissing"];

/// The key `"a"` among the arguments of `SortBy` and its relatives stands for the value that a row has there.
fn column(e: &Expr) -> Expr {
    match e.args_if(sym::LIST) {
        Some(v) => Expr::list(v.iter().map(column).collect()),
        None if e.as_str().is_some() => Expr::fn1(sym::FUNCTION, Expr::apply(Expr::fn1(sym::SLOT, Expr::from(1)), vec![e.clone()])),
        None => e.clone(),
    }
}
fn built(cx: &mut Cx, ops: &[Expr], d: Expr, deep: u32) -> Result<Option<Expr>, Stop> {
    let Some((op, rest)) = ops.split_first() else { return Ok(Some(d)) };
    cx.spend(16)?;
    if deep > 60 {
        return cx.refuse(Kind::Budget, "This path goes too deep");
    }
    // The deeper levels for each part
    let each = |cx: &mut Cx, d: Expr| -> Result<Option<Expr>, Stop> {
        if rest.is_empty() {
            return Ok(Some(d));
        }
        let x = Expr::sym(&format!("$q{deep}"));
        Ok(built(cx, rest, x.clone(), deep + 1)?.map(|e| Expr::fn2(sym::MAP, Expr::fn2(sym::FUNCTION, x, e), d)))
    };
    let single = |e: &Expr| e.as_i64().is_some() || e.as_str().is_some() || e.head_sym() == Some(sym::KEY);
    if op.is(sym::ALL) {
        return each(cx, d);
    }
    if single(op) {
        let part = if op.as_i64().is_some() { Expr::fn2(sym::PART, d, op.clone()) } else { Expr::apply(d, vec![op.clone()]) };
        return built(cx, rest, part, deep + 1);
    }
    if op.is_list() && op.len() > 0 {
        let v: Vec<Expr> = (0..op.len()).filter_map(|k| op.at(k)).collect();
        if v.iter().all(single) {
            let keys = v.iter().map(|k| if k.as_str().is_some() { Expr::fn1(sym::KEY, k.clone()) } else { k.clone() }).collect();
            return each(cx, Expr::fn2(sym::PART, d, Expr::list(keys)));
        }
        let v: Option<Vec<Expr>> = v.iter().map(|o| built(cx, &[std::slice::from_ref(o), rest].concat(), d.clone(), deep + 1)).collect::<Result<_, _>>()?;
        return Ok(v.map(Expr::list));
    }
    if let Some(m) = op.as_assoc() {
        let pairs: Vec<(Expr, Expr)> = m.iter().map(|p| (p.0.clone(), p.1.clone())).collect();
        let mut out = vec![];
        for (k, o) in pairs {
            let Some(e) = built(cx, &[&[o][..], rest].concat(), d.clone(), deep + 1)? else { return Ok(None) };
            out.push(Expr::fn2(sym::RULE, k, e));
        }
        return Ok(Some(Expr::of(sym::ASSOCIATION, out)));
    }
    match (op.head_name(), op.args()) {
        (Some("Span"), _) => return each(cx, Expr::fn2(sym::PART, d, op.clone())),
        // First the one, with all deeper levels, then the other
        (Some("RightComposition"), [first, then @ ..]) => {
            let e = built(cx, &[std::slice::from_ref(first), rest].concat(), d, deep + 1)?;
            return Ok(e.map(|e| then.iter().fold(e, |e, f| Expr::apply(f.clone(), vec![e]))));
        }
        (Some(h), a) if DOWN.contains(&h) => {
            let by = !matches!(h, "KeyTake" | "KeyDrop");
            let e = Expr::apply(op.head().clone(), std::iter::once(d).chain(a.iter().map(|x| if by { column(x) } else { x.clone() })).collect());
            return if h == "SelectFirst" { built(cx, rest, e, deep + 1) } else { each(cx, e) };
        }
        (None, _) if op.is_number() => return cx.refuse(Kind::Input, format!("{op} says neither which rows are meant nor what to do with them")),
        _ => {}
    }
    Ok(each(cx, d)?.map(|e| Expr::apply(op.clone(), vec![e])))
}
