//! Requests that the engine would answer wrongly unless they are put differently.
//!
//! - Its answers evaluate the arguments of a request a second time, for the check. That is
//!   harmless for `a + 1` and wrong for `next[] + 1`, which counts twice, and for
//!   `If[c, y = 1, y = 2]`, which runs both branches.
//! - `Solve[x^2 == 9, x]` where x is already 2 is evaluated to `Solve[False, 2]`.
//! - `f[y_] := ...` does not replace an earlier `f[x_] := ...`, although both say the same.
use crate::analyse::Names;
use quod_expr::{Expr, Node};

const CHANGES: &[&str] = &[
    "Set", "SetDelayed", "AddTo", "SubtractFrom", "TimesBy", "DivideBy", "ApplyTo", "Increment", "Decrement", "PreIncrement", "PreDecrement", "Clear", "ClearAll", "Unset", "Remove", "AppendTo", "PrependTo",
    "SeedRandom",
];
/// Would evaluating the arguments of e once more change anything? `changers` are functions
/// that set names when they are used.
pub fn repeats(e: &Expr, changers: &Names) -> bool {
    if matches!(e.head_name(), Some("SetDelayed" | "Clear" | "ClearAll" | "Do" | "While" | "For" | "Print")) {
        return false; // no result, so there is nothing to check
    }
    e.args().iter().any(|a| {
        a.any(&mut |t| {
            t.as_sym().is_some_and(|s| changers.contains(s.name())) || t.head_name().is_some_and(|h| CHANGES.contains(&h) || h.starts_with("Random"))
        })
    })
}

/// A name used as a variable, as x in `Solve[x^2 == 9, x]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Variable {
    pub name: &'static str,
    /// The function that uses it.
    pub of: &'static str,
    /// The function gives x its own values, so an outer value has to be out of the way but
    /// is no contradiction, as in `Plot[x^2, {x, 0, 1}]`.
    pub local: bool,
}
/// Variables in e, except names that are bound inside e.
pub fn variables(e: &Expr) -> Vec<Variable> {
    let mut v = vec![];
    walk(e, &mut vec![], &mut v);
    v
}
fn walk(e: &Expr, bound: &mut Vec<&'static str>, out: &mut Vec<Variable>) {
    let Node::Fn(head, a) = e.node() else { return };
    let h = head.as_sym().map_or("", |s| s.name());
    let n = bound.len();
    let name = |x: &Expr| x.as_sym().map(|s| s.name()).filter(|n| !quod_expr::is_constant(n));
    // {x, 0, 1} and {{x, y}} stand for their first names
    let first = |x: &Expr| name(x).or_else(|| name(x.args_of("List")?.first()?));
    let used: Vec<&'static str> = match (h, &a[..]) {
        ("Integrate" | "D" | "Dt" | "Series" | "FindRoot" | "Residue" | "Plot" | "NIntegrate" | "Plot3D" | "ContourPlot" | "ParametricPlot" | "PolarPlot", [_, r @ ..]) => r.iter().filter_map(first).collect(),
        ("Solve" | "NSolve" | "Reduce" | "Minimize" | "Maximize" | "NMinimize" | "NMaximize" | "FindMinimum" | "FindMaximum" | "Eliminate", [_, x, ..]) => match x.args_of("List") {
            Some(l) => l.iter().filter_map(first).collect(),
            None => name(x).into_iter().collect(),
        },
        ("DSolve" | "NDSolve" | "RSolve", [_, r @ ..]) => r.iter().filter_map(first).collect(),
        ("Apart" | "Collect" | "Coefficient" | "CoefficientList" | "Exponent" | "TangentLine" | "FunctionDomain" | "FunctionRange" | "LaplaceTransform" | "Resultant" | "Discriminant", [_, x, ..]) => first(x).into_iter().collect(),
        ("PolynomialQuotient" | "PolynomialRemainder", [_, _, x]) => name(x).into_iter().collect(),
        ("GroebnerBasis", [_, x, ..]) => x.args_of("List").unwrap_or(std::slice::from_ref(x)).iter().filter_map(name).collect(),
        ("Limit", [_, r, ..]) => r.args_of("Rule").and_then(|r| name(&r[0])).into_iter().collect(),
        ("ReplaceAll" | "ReplaceRepeated", [_, r]) => r.args_of("List").unwrap_or(std::slice::from_ref(r)).iter().filter_map(|r| name(&r.args_of("Rule")?[0])).collect(),
        ("Module" | "With" | "Block", [l, ..]) => {
            bound.extend(l.args().iter().filter_map(|v| name(v.args_of("Set").map_or(v, |s| &s[0]))));
            vec![]
        }
        ("Table" | "Do" | "Sum" | "Product", [_, r @ ..]) => {
            bound.extend(r.iter().filter_map(|s| name(s.args_of("List")?.first()?)));
            vec![]
        }
        ("Function", [p, _, ..]) => {
            bound.extend(p.args_of("List").unwrap_or(std::slice::from_ref(p)).iter().filter_map(name));
            vec![]
        }
        ("SetDelayed" | "Set" | "RuleDelayed", [l, _]) => {
            bound.extend(crate::analyse::pattern_names(l));
            vec![]
        }
        _ => vec![],
    };
    let of = head.as_sym().map_or("", |s| s.name());
    for x in used {
        let u = Variable { name: x, of, local: matches!(h, "Plot" | "NIntegrate" | "Plot3D" | "ContourPlot" | "ParametricPlot" | "PolarPlot") };
        if !bound.contains(&x) && !out.contains(&u) {
            out.push(u);
        }
    }
    a.iter().for_each(|x| walk(x, bound, out));
    bound.truncate(n);
}

/// The left side of a definition with its pattern names replaced by numbers, so that
/// `f[x_]` and `f[y_]` agree, and those names in order.
pub fn clause(l: &Expr) -> (String, Vec<&'static str>) {
    let mut names = crate::analyse::pattern_names(l);
    let mut seen = Names::new();
    names.retain(|n| seen.insert(n));
    let t = names.iter().enumerate().fold(l.clone(), |e, (k, n)| e.subst_raw(&Expr::sym(n), &Expr::sym(&format!("${k}"))));
    (t.to_string(), names)
}
/// The definition `e` with its pattern names `from` changed into `to`. None: that would
/// catch a name that means something else.
pub fn rename(e: &Expr, from: &[&'static str], to: &[&'static str]) -> Option<Expr> {
    if to.iter().any(|t| !from.contains(t) && e.contains(&Expr::sym(t))) {
        return None;
    }
    let pass = |e: Expr, f: &dyn Fn(usize) -> (Expr, Expr)| (0..from.len()).fold(e, |e, k| { let (a, b) = f(k); e.subst_raw(&a, &b) });
    let e = pass(e.clone(), &|k| (Expr::sym(from[k]), Expr::sym(&format!("${k}"))));
    Some(pass(e, &|k| (Expr::sym(&format!("${k}")), Expr::sym(to[k]))))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(s: &str) -> Expr {
        quod_expr::parse(s).unwrap()
    }
    #[test]
    fn what_must_not_run_twice() {
        let c = Names::from(["next"]);
        for s in ["next[] + 1", "If[a, y = 1, y = 2]", "Module[{x = 2}, x]", "Hold[q = 3]", "{i++}", "Expand[RandomInteger[9] x]", "b = next[]", "next /@ l"] {
            assert!(repeats(&p(s), &c), "{s}");
        }
        for s in ["next[]", "a = b + 1", "n++", "f[x_] := (y = x)", "Do[s = s + k, {k, 3}]", "Sum[k, {k, 3}]", "x == 2"] {
            assert!(!repeats(&p(s), &c), "{s}");
        }
    }
    #[test]
    fn variables_of_a_question() {
        let v = |s: &str| variables(&p(s)).iter().map(|v| format!("{}{}", v.name, if v.local { "*" } else { "" })).collect::<Vec<_>>().join(" ");
        for (s, w) in [
            ("Solve[x^2 == a, x]", "x"),
            ("Solve[{x == y}, {x, y}]", "x y"),
            ("Integrate[x y, {x, 0, 1}, {y, 0, 1}]", "x y"),
            ("D[f, {x, 2}] + Limit[g, t -> 0]", "x t"),
            ("Plot[x t, {x, 0, 1}]", "x*"),
            ("Table[D[x^n, x], {n, 3}]", "x"),
            ("Module[{x}, Solve[x == 1, x]]", ""),
            ("Function[x, D[x, x]]", ""),
            ("f[x_] := D[x^2 + t, t]", "t"),
            ("x^2 /. x -> 3", "x"),
            ("x^2 /. {x -> 3, y :> 2}", "x"),
            ("DSolve[y'[x] == y[x], y, x]", "y x"),
            ("Sum[k, {k, 3}] + k", ""),
            ("Limit[1/x, x -> Infinity]", "x"),
        ] {
            assert_eq!(v(s), w, "{s}");
        }
    }
    #[test]
    fn clauses_that_say_the_same() {
        assert_eq!(clause(&p("f[x_, y_]")), ("f[$0_, $1_]".into(), vec!["x", "y"]));
        assert_eq!(clause(&p("f[a_ /; a > 0]")).0, clause(&p("f[b_ /; b > 0]")).0);
        assert_ne!(clause(&p("f[x_, x_]")).0, clause(&p("f[x_, y_]")).0);
        let r = |s: &str, from: &[&'static str], to: &[&'static str]| rename(&p(s), from, to).map(|e| e.to_string());
        assert_eq!(r("f[y_, x_] := y - x", &["y", "x"], &["x", "y"]).unwrap(), "f[x_, y_] := x - y");
        assert_eq!(r("f[y_] := y + x", &["y"], &["x"]), None);
    }
}
