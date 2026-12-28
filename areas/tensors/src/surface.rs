//! How surfaces are curved: the two fundamental forms, the curvatures of Gauss, and the largest and smallest one.
use crate::{metric::greek, read::plain, tool::*};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// {{x, y, z}, {u, v}}: a point of space for every pair of letters
pub fn is(e: &Expr) -> bool {
    let v = part(e);
    let letters = |e: &Expr| e.is_list() && e.len() == 2 && part(e).iter().all(|x| x.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s))) && e.at(0) != e.at(1);
    v.len() == 2 && e.is_list() && v[0].is_list() && v[0].len() == 3 && letters(&v[1]) && part(&v[0]).iter().all(plain)
}
pub fn said(e: &Expr) -> String {
    let v = part(e);
    let (p, x) = (part(&v[0]), part(&v[1]));
    if p[0] == x[0] && p[1] == x[1] { return format!("the surface z = {}", p[2]) }
    format!("the surface ({})", p.iter().map(greek).collect::<Vec<_>>().join(", "))
}
/// E, F, G and L, M, N with the normal that is the cross product of the two directions. The length of the normal is a root
/// of squares, and it is written without bars: that holds where what is in `up` is positive.
struct Forms { one: [Expr; 3], two: [Expr; 3], up: Vec<Expr> }
fn forms(cx: &mut Cx, e: &Expr) -> R<Forms> {
    rough(cx, e);
    let (r, x) = (e.at(0).unwrap_or_else(Expr::null), part(&e.at(1).unwrap_or_else(Expr::null)));
    let (p, q) = (slope(cx, &r, &x[0])?, slope(cx, &r, &x[1])?);
    let (a, b, c) = (slope(cx, &p, &x[0])?, slope(cx, &p, &x[1])?, slope(cx, &q, &x[1])?);
    let dot = |cx: &mut Cx, u: &Expr, v: &Expr| ask(cx, "Simplify[uu.vv]", &[("uu", u), ("vv", v)]);
    let one = [dot(cx, &p, &p)?, dot(cx, &p, &q)?, dot(cx, &q, &q)?];
    let w = ask(cx, "Simplify[Cross[pp, qq]]", &[("pp", &p), ("qq", &q)])?;
    if part(&w).iter().all(zero) { return cx.refuse(No::Undefined, "This is no surface: its two directions are the same everywhere") }
    // The length of the normal is the root of E G - F^2
    let l = ask(cx, "Simplify[Sqrt[Simplify[ee gg - ff^2]]]", &[("ee", &one[0]), ("ff", &one[1]), ("gg", &one[2])])?;
    let mut up = vec![];
    let l = l.rebuild_with(&|_| None, &mut |t| match t.args_of("Abs") { Some([f]) => { if f.args_of("Cosh").is_none() { up.push(f.clone()) } f.clone() } _ => t });
    let mut two = vec![];
    for v in [&a, &b, &c] { two.push(ask(cx, "Simplify[(uu.vv)/ll]", &[("uu", v), ("vv", &w), ("ll", &l)])?) }
    let two = [two[0].clone(), two[1].clone(), two[2].clone()];
    Ok(Forms { one, two, up })
}
impl Forms {
    fn with(&self) -> [(&'static str, &Expr); 6] {
        [("ee", &self.one[0]), ("ff", &self.one[1]), ("gg", &self.one[2]), ("ll", &self.two[0]), ("mm", &self.two[1]), ("nn", &self.two[2])]
    }
    fn gauss(&self, cx: &mut Cx) -> R<Expr> {
        ask(cx, "Simplify[(ll nn - mm^2)/(ee gg - ff^2)]", &self.with())
    }
    /// The curvature of Gauss is the same with either normal; what hangs on the normal says where it holds.
    fn side(&self, cx: &mut Cx) {
        for f in &self.up { cx.note(say!("Worked out where {f} > 0. Where it is negative, the normal and with it the signs of the mean and the principal curvatures turn round", f = greek(f))) }
    }
    fn mean(&self, cx: &mut Cx) -> R<Expr> {
        self.side(cx);
        ask(cx, "Simplify[(ee nn - 2 ff mm + gg ll)/(2 (ee gg - ff^2))]", &self.with())
    }
}
fn there(cx: &mut Cx, f: Expr, e: &Expr, p: &Expr) -> R<Expr> {
    if p.is_sym("Automatic") { return Ok(f) }
    let (x, p) = (part(&e.at(1).unwrap_or_else(Expr::null)), part(p));
    let g = put("Simplify[ff]", &[("ff", &f)]).rebuild_with(&|t| x.iter().position(|x| x == t).map(|k| p[k].clone()), &mut |t| t);
    let v = cx.quietly(&g, 20_000_000)?;
    match v { Some(v) if !v.any(&mut |t| ["Indeterminate", "ComplexInfinity"].iter().any(|n| t.is_sym(n)) || t.head_name() == Some("DirectedInfinity")) => { rough(cx, &v); Ok(v) }, _ => cx.refuse(No::Undefined, "This has no value at that point of the surface") }
}
pub fn gaussian(cx: &mut Cx, a: &[Expr]) -> R {
    let k = forms(cx, &a[0])?.gauss(cx)?;
    cx.note("The product of the largest and the smallest curvature: positive as on a ball, negative as on a saddle, 0 for what can be unrolled into a plane");
    there(cx, k, &a[0], &a[1]).and_then(done)
}
pub fn mean(cx: &mut Cx, a: &[Expr]) -> R {
    let k = forms(cx, &a[0])?.mean(cx)?;
    let k = there(cx, k, &a[0], &a[1])?;
    if zero(&k) { cx.note("The largest and the smallest curvature are opposite here, so the side of the normal does not matter") } else {
        let other = ask(cx, "Simplify[-kk]", &[("kk", &k)])?;
        cx.note(say!("Half the sum of the largest and the smallest curvature. The sign hangs on the side of the normal: it is the cross product of the two directions in the order of their letters, and with the other one the mean curvature is {o}. Some books leave out the half", o = greek(&other)));
    }
    done(k)
}
fn both(cx: &mut Cx, f: &Forms, e: &Expr, p: &Expr) -> R<(Expr, Expr, [Expr; 2])> {
    let (k, h) = (f.gauss(cx)?, f.mean(cx)?);
    let (k, h) = (there(cx, k, e, p)?, there(cx, h, e, p)?);
    let r = ask(cx, "Simplify[Sqrt[Simplify[hh^2 - kk]]]", &[("hh", &h), ("kk", &k)])?;
    let r = r.rebuild_with(&|_| None, &mut |t| match t.args_of("Abs") { Some([f]) => f.clone(), _ => t });
    let mut v = [ask(cx, "Simplify[hh + rr]", &[("hh", &h), ("rr", &r)])?, ask(cx, "Simplify[hh - rr]", &[("hh", &h), ("rr", &r)])?];
    if let (Some(a), Some(b)) = (value(cx, &v[0]), value(cx, &v[1])) { if a < b { v.swap(0, 1) } }
    Ok((k, h, v))
}
pub fn principal(cx: &mut Cx, a: &[Expr]) -> R {
    let f = forms(cx, &a[0])?;
    let (_, _, v) = both(cx, &f, &a[0], &a[1])?;
    cx.note("The curvatures in the two directions in which the surface bends most and least. The normal is the cross product of the two directions in the order of their letters; with the other one both signs change");
    done(Expr::list(v.to_vec()))
}
pub fn first(cx: &mut Cx, a: &[Expr]) -> R {
    let [e, f, g] = forms(cx, &a[0])?.one;
    cx.note("The rows are (E, F) and (F, G): products of the two directions with each other. This is the metric of the surface");
    done(Expr::list(vec![Expr::list(vec![e, f.clone()]), Expr::list(vec![f, g])]))
}
pub fn second(cx: &mut Cx, a: &[Expr]) -> R {
    let f = forms(cx, &a[0])?;
    f.side(cx);
    let [e, f, g] = f.two;
    cx.note("The rows are (L, M) and (M, N). The normal is the cross product of the two directions in the order of their letters; with the other one all signs change");
    done(Expr::list(vec![Expr::list(vec![e, f.clone()]), Expr::list(vec![f, g])]))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let f = forms(cx, &a[0])?;
    let (k, h, v) = both(cx, &f, &a[0], &a[1])?;
    let kind = match value(cx, &k) {
        Some(x) if x.abs() < 1e-12 && zero(&h) => ". It is flat like a plane",
        Some(x) if x.abs() < 1e-12 => ". It can be unrolled into a plane without stretching",
        Some(x) if x > 0.0 => ". It is bent like a ball",
        Some(_) => ". It is bent like a saddle",
        None if zero(&h) => ". Its mean curvature is 0, as for a soap film",
        None => "",
    };
    let place = if a[1].is_sym("Automatic") { String::new() } else { format!(" at {}", part(&a[0].at(1).unwrap_or_else(Expr::null)).iter().zip(part(&a[1])).map(|(x, p)| format!("{} = {p}", greek(x))).collect::<Vec<_>>().join(", ")) };
    let says = format!("The Gaussian curvature of {}{place} is {}{kind}", said(&a[0]), greek(&k));
    if !zero(&h) { let other = ask(cx, "Simplify[-hh]", &[("hh", &h)])?; cx.note(say!("The signs of the mean and the principal curvatures and of the second form hang on the side of the normal. It is the cross product of the two directions in the order of their letters; with the other one the mean curvature is {o}", o = greek(&other))) }
    let form = |v: &[Expr; 3]| Expr::list(vec![Expr::list(vec![v[0].clone(), v[1].clone()]), Expr::list(vec![v[1].clone(), v[2].clone()])]);
    let mut rest = vec![("Gaussian curvature", k), ("Mean curvature", h), ("Principal curvatures", Expr::list(v.to_vec()))];
    if a[1].is_sym("Automatic") { rest.push(("First fundamental form", form(&f.one))); rest.push(("Second fundamental form", form(&f.two))) }
    findings("SurfaceCurvatures", a, says, rest)
}
pub fn metric(cx: &mut Cx, a: &[Expr]) -> R {
    let [e, f, g] = forms(cx, &a[0])?.one;
    done(Expr::call("Metric", vec![Expr::list(vec![Expr::list(vec![e, f.clone()]), Expr::list(vec![f, g])]), a[0].at(1).unwrap_or_else(Expr::null)]))
}
