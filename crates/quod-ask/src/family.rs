//! Curves with letters in them, y = a x^2 + b x + c: what there is to say about every one of them at once, and a picture
//! with a slider for each letter. Whoever types such a formula wants to see the curve; solving it for x is offered beside it.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use quod_check as check;
use quod_engine::arith::{add, canon, div, f, i, mul, neg, powi, sqrt, sub, subst};
use quod_engine::{natural, simplify as sp};
use quod_expr::Expr;

const AREA: &str = "curves";
/// More letters than this are no picture that anybody can hold in mind.
const MOST: usize = 5;
fn x() -> Expr {
    Expr::sym("x")
}
fn y() -> Expr {
    Expr::sym("y")
}
/// `v` is not 0, unless that is plain to see.
fn nonzero(v: &Expr) -> Option<Piece> {
    (!v.variables().is_empty()).then(|| Piece::from(call("Unequal", &[&neat(&div(v, &front(v))), &i(0)])))
}
/// The number before the letters, or 1.
fn front(v: &Expr) -> Expr {
    v.args_of("Times").and_then(|a| a.iter().find(|p| p.as_rat().is_some())).cloned().unwrap_or(i(1))
}
/// "up if m > 0, down if m < 0", or only the word that is true.
fn by_sign(v: &Expr, above: &str, below: &str) -> String {
    let n = front(v);
    if !n.is_int(1) && !v.variables().is_empty() {
        let (a, b) = if is_negative(&n) { (below, above) } else { (above, below) };
        return by_sign(&neat(&div(v, &n)), a, b);
    }
    match (is_positive(v), is_negative(v)) {
        (true, _) => above.into(),
        (_, true) => below.into(),
        _ => format!("{above} if {v} > 0, {below} if {v} < 0"),
    }
}
pub fn read(t: &str) -> Reply {
    let t = t.trim_end_matches(['?', '.', '!']).trim();
    if t.len() > 200 || t.contains(['<', '>', '\'', ',', '[']) {
        return None;
    }
    let asked = try_fit(t, &["(please) plot|graph|draw|sketch|show (me) (the|a) (graph|plot|curve|function|parabola|line|circle|wave) (of) *", "graph|plot|sketch|picture of *"], |c| Some(c[0]));
    let body = asked.unwrap_or(t);
    let e = math(body)?;
    let parameters = |of: &Expr, own: &[Expr]| {
        let l: Vec<Expr> = of.variables().into_iter().filter(|v| !own.contains(v)).collect();
        (1..=MOST).contains(&l.len()).then_some(l).filter(|l| l.iter().all(|v| v.as_sym().is_some_and(|s| s.name().chars().count() == 1)))
    };
    if let (Some([l, r]), true) = (e.args_of("Equal"), body.contains('^')) {
        // x^2 + y^2 = r^2, with x and y on the same side or not
        let g = sub(l, r);
        let plane = [x(), y()];
        if plane.iter().all(|v| g.contains(v)) && !l.is_sym("y") && !r.is_sym("y") {
            return circle(body, &e, &g, &parameters(&g, &plane)?).map(Ok);
        }
    }
    let named = e.args_of("Equal").and_then(|v| v[0].args().first().cloned());
    if named.is_none() && !e.args_of("Equal").is_some_and(|v| v[0].is_sym("y")) && asked.is_none() {
        return None;
    }
    let g = natural::formula(body).ok().filter(|g| !g.any(&mut |t| matches!(t.head_name(), Some("Equal" | "List"))))?;
    let v = named.filter(|v| v.as_sym().is_some()).unwrap_or(x());
    let l = parameters(&g, &[v.clone(), y()]).filter(|l| g.contains(&v) && !g.contains(&y()) && (v == x() || !l.contains(&x())))?;
    let g = subst(&g, &v, &x());
    let found = line(&g).or_else(|| parabola(&g)).or_else(|| wave(&g)).unwrap_or_else(|| other(&g));
    let whole = Expr::call("Equal", vec![y(), g.clone()]);
    // 1^x and x^1 would show nothing of what the letter does
    let powers: Vec<Expr> = l.iter().filter(|l| g.any(&mut |t| matches!(t.args_of("Power"), Some([b, n]) if b == *l && n.contains(&x()) || n == *l && b.contains(&x())))).cloned().collect();
    let start = |n: &str| if powers.iter().any(|p| p.is_sym(n)) { 2 } else if found.kind == Kind::Parabola { match n { "b" | "p" | "k" => -2, "c" | "q" => -3, _ => 1 } } else if found.kind == Kind::Wave && matches!(n, "a" | "A") { 2 } else { 1 };
    Some(Ok(dress(found.page, body, &whole, &l, &start, (v != x()).then(|| v.to_string()))))
}
#[derive(PartialEq)]
enum Kind {
    Parabola,
    Wave,
    Other,
}
struct Family {
    kind: Kind,
    page: Found,
}
/// The picture, how the letters were taken, and the other reading.
fn dress(mut page: Found, typed: &str, curve: &Expr, letters: &[Expr], start: &dyn Fn(&str) -> i64, own: Option<String>) -> Found {
    let names: Vec<String> = letters.iter().map(|l| l.to_string()).collect();
    let given = letters.iter().zip(&names).map(|(_, n)| Expr::call("Rule", vec![Expr::str(&**n), i(start(n))])).collect();
    let picture = Card::new("picture", "Picture", Body::Call(Expr::call("CurvePlot", vec![curve.clone(), Expr::list(given)])));
    page.cards.insert(0, picture);
    let list = match &names[..] { [a] => a.clone(), [a @ .., b] => format!("{} and {b}", a.join(", ")), [] => String::new() };
    page.reading.text = format!("the curve {}", plain(&curve.to_string()));
    page = page.as_usual(if names.len() > 1 { format!("{list} stand for numbers that stay the same along the curve") } else { format!("{list} stands for a number that stays the same along the curve") });
    if let Some(v) = &own {
        page = page.as_usual(format!("{v} is called x here"));
    }
    if typed.contains('=') && own.is_none() && typed.contains('y') {
        page = page.or("solve for x", format!("solve {typed} for x"));
    }
    page
}
fn line(g: &Expr) -> Option<Family> {
    let (m, b) = sp::linear(g, &x())?;
    let (m, b) = (neat(&m), neat(&b));
    let cross = neat(&neg(&div(&b, &m)));
    let mut rows = vec![Row::new("Slope", &m, Grade::EXACT), Row::new("Crosses the vertical axis at", &Expr::call("Equal", vec![y(), b.clone()]), Grade::EXACT)];
    rows.push(Row::new(if m.variables().is_empty() { "Crosses the horizontal axis at".into() } else { format!("Crosses the horizontal axis, if {m} is not 0, at") }, &Expr::call("Equal", vec![x(), cross]), Grade::EXACT));
    rows.push(Row::new("Direction", by_sign(&m, "up to the right", "down to the right"), Grade::EXACT));
    let page = Found::new(AREA, "").answer("Straight line", vec![format!("slope {m}, through the point (0, {b})").into()], Grade::EXACT, "Both can be read off the formula: at x = 0 the first part is 0, and one step to the right adds the slope").rows("facts", "In terms of the letters", rows);
    Some(Family { kind: Kind::Other, page })
}
fn parabola(g: &Expr) -> Option<Family> {
    let c = sp::coeffs(g, &x()).filter(|c| c.len() == 3)?;
    let [c, b, a] = <[Expr; 3]>::try_from(c.iter().map(neat).collect::<Vec<_>>()).ok()?;
    let h = neat(&neg(&div(&b, &mul(&i(2), &a))));
    let k = neat(&sub(&c, &div(&powi(&b, 2), &mul(&i(4), &a))));
    let square = canon(&mul(&a, &powi(&sub(&x(), &h), 2)));
    let vertex = canon(&add(&square, &k));
    // The whole page rests on this one identity, so it is given to the checker
    let proof = check::equal(g, &vertex);
    let grade = proof.as_ref().map_or(Grade::EXACT, Grade::exact_or_proved);
    let d = neat(&sub(&powi(&b, 2), &mul(&i(4), &mul(&a, &c))));
    let root = |s: i64| canon(&div(&add(&neg(&b), &mul(&i(s), &sqrt(&d))), &mul(&i(2), &a)));
    let at = |v: &Expr| Expr::call("Equal", vec![x(), v.clone()]);
    let mut rows = vec![
        Row::new("Vertex", point(&[h.clone(), k.clone()]), grade),
        Row::new("Axis of symmetry", &Expr::call("Equal", vec![x(), h.clone()]), grade),
        Row::new("Opens", by_sign(&a, "upwards", "downwards"), Grade::EXACT),
        Row::new("Crosses the vertical axis at", &Expr::call("Equal", vec![y(), c.clone()]), Grade::EXACT),
    ];
    if d.variables().is_empty() && is_negative(&d) {
        rows.push(Row::new("Roots", "none: the curve does not meet the horizontal axis", Grade::EXACT));
    } else if b.is_int(0) && c.is_int(0) {
        rows.push(Row::new("Root", &at(&i(0)), grade));
    } else {
        // Without c one factor is x itself, and no square root is needed
        let two = if c.is_int(0) { [i(0), neat(&neg(&div(&b, &a)))] } else { [root(-1), root(1)] };
        rows.push(Row::new("Roots", &at(&two[0]), grade));
        rows.push(Row::new("and", &at(&two[1]), grade));
        if !c.is_int(0) && !d.variables().is_empty() {
            rows.push(Row::new("There are", format!("two roots if {d} > 0, one if it is 0, none if it is less"), Grade::EXACT));
        }
    }
    let inner = neat(&div(&b, &a));
    let steps = if b.is_int(0) { vec![] } else { vec![
        Step::new("Take ⟦a⟧ out of the two parts with x".replace("⟦a⟧", &format!("⟦{a}⟧")), canon(&add(&Expr::call("Times", vec![a.clone(), add(&powi(&x(), 2), &mul(&inner, &x()))]), &c))),
        Step::new("Complete the square, and put what was added outside again", &vertex),
        Step::new("The square is never less than 0 and is 0 at the axis, so the vertex is there", Expr::call("Equal", vec![x(), h])),
        Step::new("At the roots the square makes up for the rest", Expr::call("Equal", vec![powi(&sub(&x(), &neat(&neg(&div(&b, &mul(&i(2), &a))))), 2), neat(&div(&d, &mul(&i(4), &powi(&a, 2))))])),
    ] };
    let page = Found::new(AREA, "").answer("Parabola", vec![Piece::from(Expr::call("Equal", vec![y(), vertex]))], grade, if b.is_int(0) { "The square is never less than 0, so the vertex can be read off the formula" } else { "Multiplied out, this is the formula that was given, and the vertex can be read off it" }).when(nonzero(&a)).rows("facts", "In terms of the letters", rows);
    let page = if steps.is_empty() { page } else { page.steps(steps) };
    Some(Family { kind: Kind::Parabola, page })
}
/// a sin(b x + c) + d
fn wave(g: &Expr) -> Option<Family> {
    let parts = g.args_of("Plus").map_or(vec![g.clone()], |v| v.to_vec());
    let (moving, still): (Vec<Expr>, Vec<Expr>) = parts.into_iter().partition(|p| p.contains(&x()));
    let [m] = &moving[..] else { return None };
    let factors = m.args_of("Times").map_or(vec![m.clone()], |v| v.to_vec());
    let (turning, size): (Vec<Expr>, Vec<Expr>) = factors.into_iter().partition(|p| p.contains(&x()));
    let [w] = &turning[..] else { return None };
    let is_sine = match w.head_name()? { "Sin" => true, "Cos" => false, _ => return None };
    let (b, c) = sp::linear(w.args().first()?, &x())?;
    let (a, b, c, d) = (neat(&size.iter().fold(i(1), |p, q| mul(&p, q))), neat(&b), neat(&c), neat(&still.iter().fold(i(0), |p, q| add(&p, q))));
    let size_of = |v: &Expr| if is_positive(v) { v.clone() } else if is_negative(v) { neg(v) } else { f("Abs", v) };
    let (high, period) = (size_of(&a), canon(&div(&mul(&i(2), &pi()), &size_of(&b))));
    let mut rows = vec![
        Row::new("Amplitude", &high, Grade::EXACT),
        Row::new("Period", &period, Grade::EXACT),
        Row::new("Moved to the right by", &neat(&neg(&div(&c, &b))), Grade::EXACT),
        Row::new("Middle line", &Expr::call("Equal", vec![y(), d.clone()]), Grade::EXACT),
        Row::new("Crosses the vertical axis at", &Expr::call("Equal", vec![y(), canon(&subst(g, &x(), &i(0)))]), Grade::EXACT),
    ];
    if d.is_int(0) && !g.contains(&Expr::sym("n")) {
        let turn = if is_sine { mul(&Expr::sym("n"), &pi()) } else { mul(&add(&Expr::sym("n"), &half()), &pi()) };
        rows.push(Row::new("Roots, for every whole number n", &Expr::call("Equal", vec![x(), canon(&div(&sub(&turn, &c), &b))]), Grade::EXACT));
    }
    let between = if d.is_int(0) { format!("between {} and {high}", neat(&neg(&high))) } else { format!("between {} and {}", canon(&sub(&d, &high)), canon(&add(&d, &high))) };
    let page = Found::new(AREA, "").answer("Wave", vec![format!("{between}, the same again after {period}").into()], Grade::EXACT, "A sine lies between -1 and 1 and repeats after 2π; the letters stretch and move it")
        .when(nonzero(&a).into_iter().chain(nonzero(&b))).rows("facts", "In terms of the letters", rows);
    Some(Family { kind: Kind::Wave, page })
}
/// Nothing particular is known: the picture is the answer.
fn other(g: &Expr) -> Family {
    let at = canon(&subst(g, &x(), &i(0)));
    let mut page = Found::new(AREA, "");
    if !at.any(&mut |t| t.args_of("Power").is_some_and(|p| p[0].is_int(0)) || t.as_sym().is_some_and(|s| matches!(s.name(), "Indeterminate" | "Infinity" | "ComplexInfinity"))) && quod_engine::conditions::conditions(&[&subst(g, &x(), &i(0))]).is_empty() {
        page = page.rows("facts", "In terms of the letters", vec![Row::new("Crosses the vertical axis at", &Expr::call("Equal", vec![y(), at]), Grade::EXACT)]);
    }
    Family { kind: Kind::Other, page }
}
fn circle(typed: &str, e: &Expr, g: &Expr, letters: &[Expr]) -> Option<Found> {
    let cx = sp::coeffs(g, &x()).filter(|c| c.len() == 3)?;
    let cy = sp::coeffs(&cx[0], &y()).filter(|c| c.len() == 3)?;
    let s = neat(&cx[2]);
    // No x y, the same number before both squares, and that number no letter
    if s.as_rat().is_none_or(|s| s.is_zero()) || neat(&cy[2]) != s || cx[1].contains(&y()) {
        return None;
    }
    let half = |v: &Expr| neat(&neg(&div(v, &mul(&i(2), &s))));
    let (h, k) = (half(&cx[1]), half(&cy[1]));
    let square = neat(&sub(&add(&powi(&h, 2), &powi(&k, 2)), &div(&cy[0], &s)));
    let proof = check::equal(g, &mul(&s, &sub(&add(&powi(&sub(&x(), &h), 2), &powi(&sub(&y(), &k), 2)), &square)));
    let grade = proof.as_ref().map_or(Grade::EXACT, Grade::exact_or_proved);
    let positive = is_positive(&square);
    if is_negative(&square) {
        return None;
    }
    // The square root of r^2 is the size of r, whatever its sign
    let (r, when) = match square.args_of("Power") {
        Some([b, n]) if n.is_int(2) => (f("Abs", b), nonzero(b)),
        _ => (neat(&sqrt(&square)), (!positive).then(|| Piece::from(call("Greater", &[&square, &i(0)])))),
    };
    let rows = vec![
        Row::new("Centre", point(&[h.clone(), k.clone()]), grade),
        Row::new("Radius", &r, grade),
        Row::new("Circumference", &canon(&mul(&mul(&i(2), &pi()), &r)), Grade::EXACT),
        Row::new("Area", &canon(&mul(&pi(), &square)), Grade::EXACT),
        Row::new("Upper half", &Expr::call("Equal", vec![y(), canon(&add(&k, &sqrt(&sub(&square, &powi(&sub(&x(), &h), 2)))))]), Grade::EXACT),
    ];
    let page = Found::new(AREA, "").answer("Circle", vec![format!("centre {}, radius {r}", point(&[h, k])).into()], grade, "Every point of it has the same distance from the centre").when(when).rows("facts", "In terms of the letters", rows);
    let start = |n: &str| if matches!(n, "r" | "R") { 3 } else { 1 };
    Some(dress(page, typed, e, letters, &start, None).or("solve for y", format!("solve {typed} for y")))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t) {
            Some(Ok(f)) => {
                let a = f.answer.as_ref().map_or(String::new(), |a| format!("{} [{}] if {}", a.lines[0].text, a.grade.name(), a.conditions.iter().map(|c| c.text.clone()).collect::<Vec<_>>().join(", ")));
                let rows = f.cards.iter().filter_map(|c| if let Body::Rows(v) = &c.body { Some(v) } else { None }).flatten().map(|r| format!("{}: {}", r.label, r.value.text)).collect::<Vec<_>>().join("; ");
                format!("{a} | {rows}")
            }
            Some(Err(m)) => m,
            None => "-".into(),
        }
    }
    #[test]
    fn curves_with_letters() {
        for (q, want) in [
            ("y = a x^2 + b x + c", &["[proved] if a != 0", "Vertex: (-b/(2*a), c - b^2/(4*a))", "Axis of symmetry: x = -b/(2*a)", "Sqrt[b^2 - 4*a*c]", "two roots if b^2 - 4*a*c > 0"][..]),
            ("y = a(x-h)^2 + k", &["Vertex: (h, k)"]),
            ("y = x^2 + c", &["Vertex: (0, c)", "Opens: upwards;"]),
            ("y = m x + b", &["slope m, through the point (0, b)", "x = -b/m"]),
            ("f(x) = a sin(b x + c)", &["between -Abs[a] and Abs[a]", "if a != 0, b != 0", "Period: 2*Pi/Abs[b]", "Moved to the right by: -c/b"]),
            ("f(t) = 2 cos(w t) + d", &["between d - 2 and d + 2", "Middle line: y = d"]),
            ("x^2 + y^2 = r^2", &["centre (0, 0), radius Abs[r]", "if r != 0", "Area: Pi*r^2"]),
            ("(x-h)^2 + (y-k)^2 = r^2", &["centre (h, k), radius Abs[r]"]),
            ("plot a x^2 + b x + c", &["Vertex"]),
            ("y = a e^(b x)", &["Crosses the vertical axis at: y = a"]),
        ] {
            let got = say(q);
            want.iter().for_each(|w| assert!(got.contains(w), "{q}: {w} is not in {got}"));
        }
        for q in ["y = x^2 + 1", "a x^2 + b x + c = 0", "y = 3", "x^2 + y^2 = 25", "a x^2 + b x + c", "PV = nRT", "y' = a y", "E = m c^2", "x^2 + 2 y^2 = r^2", "x y = k"] {
            assert_eq!(say(q), "-", "{q}");
        }
    }
}
