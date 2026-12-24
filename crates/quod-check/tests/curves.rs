//! Which solutions of differential equations are certainly all of them.
use quod_check::Curves;
use quod_expr::{parse, Expr};

fn p(s: &str) -> Expr {
    parse(s).unwrap()
}
/// `y0`, `y1`... stand for y, y'... The conditions, if it is proved that there are no other solutions.
fn only(e: &str, order: usize, starts: &[(usize, &str, &str)], sol: &str) -> Option<Vec<String>> {
    let ys: Vec<Expr> = (0..=order).map(|k| p(&format!("y{k}"))).collect();
    let starts: Vec<(usize, Expr, Expr)> = starts.iter().map(|s| (s.0, p(s.1), p(s.2))).collect();
    let c = Curves { equation: &p(e), ys: &ys, x: &p("x"), starts: &starts };
    let r = c.only(&p(sol))?;
    assert_eq!(*r.claim(), c.claim(&p(sol)));
    Some(r.conditions().iter().map(|c| c.to_string()).collect())
}

#[test]
fn all_of_them() {
    let none = Some(vec![]);
    assert_eq!(only("y1-y0", 1, &[], "C[1]E^x"), none);
    assert_eq!(only("y2+y0", 2, &[], "C[1]Cos[x]+C[2]Sin[x]"), none);
    assert_eq!(only("y2-3y1+2y0-x", 2, &[], "C[1]E^x+C[2]E^(2x)+x/2+3/4"), none);
    assert_eq!(only("y3", 3, &[], "C[1]+C[2]x+C[3]x^2"), none);
    assert_eq!(only("x y1-y0", 1, &[], "C[1]x"), Some(vec!["x != 0".to_string()]));
    assert_eq!(only("y2+y0", 2, &[(0, "0", "0"), (1, "0", "1")], "Sin[x]"), none);
    assert_eq!(only("y1-y0^2", 1, &[(0, "0", "1")], "1/(1-x)"), none);
    assert_eq!(only("y1-y0^2", 1, &[(0, "0", "0")], "0"), none);
}
#[test]
fn not_all_of_them() {
    // One constant too few, or two that are one
    assert_eq!(only("y2+y0", 2, &[], "C[1]Cos[x]"), None);
    assert_eq!(only("y2+y0", 2, &[], "(C[1]+C[2])Cos[x]"), None);
    assert_eq!(only("y2-y0", 2, &[], "C[1]E^x+C[2]E^(x+1)"), None);
    // y = 0 is a solution too, and nothing here says so
    assert_eq!(only("y1-y0^2", 1, &[], "-1/(x+C[1])"), None);
    assert_eq!(only("y1^2-y0", 1, &[], "(x+C[1])^2/4"), None);
    // Several through one point
    assert_eq!(only("y1-3y0^(2/3)", 1, &[(0, "0", "0")], "0"), None);
    assert_eq!(only("y1^2-1", 1, &[(0, "0", "0")], "x"), None);
    assert_eq!(only("x y1-y0", 1, &[(0, "0", "0")], "x"), None);
    assert_eq!(only("y1-y0/x", 1, &[(0, "0", "0")], "x"), None);
    assert_eq!(only("y1-Abs[y0]", 1, &[], "C[1]E^x"), None);
    // Values at two points may leave more, or an order too few
    assert_eq!(only("y2+y0", 2, &[(0, "0", "0"), (0, "Pi", "0")], "Sin[x]"), None);
    assert_eq!(only("y2+y0", 2, &[(0, "0", "0")], "Sin[x]"), None);
    // No solution at all
    assert_eq!(only("y1-y0", 1, &[], "C[1]E^(2x)"), None);
    assert_eq!(only("y1-y0", 1, &[(0, "0", "1")], "2E^x"), None);
}
