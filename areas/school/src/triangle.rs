//! The sine rule and the cosine rule, with the angles in degrees.
use crate::read::number;
use crate::tool::*;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

const SIDES: [&str; 3] = ["a", "b", "c"];
const ANGLES: [&str; 3] = ["A", "B", "C"];
/// a = 5, A = 30, B = 45; or: sides 5 and 7 and angle 60, where the angle lies between them.
pub fn given(t: &str) -> Option<Expr> {
    let t = t.trim().replace('°', "").replace(" degrees", "").replace(" and ", ", ").replace(" = ", "=");
    let rule = |n: &str, v: &str| Some(Expr::call("Rule", vec![Expr::str(n), number(v)?]));
    if let Some(r) = t.strip_prefix("sides ") {
        let (s, angle) = r.split_once("angle ").map_or((r, None), |(s, a)| (s, Some(a.trim_start_matches("of "))));
        let v: Vec<&str> = s.split(',').map(str::trim).filter(|s| !s.is_empty() && *s != "included" && *s != "with").collect();
        let mut out = v.iter().zip(SIDES).map(|(v, n)| rule(n, v)).collect::<Option<Vec<_>>>()?;
        match (v.len(), angle) { (2, Some(a)) => out.push(rule("C", a)?), (3, None) => {} _ => return None }
        return Some(Expr::list(out));
    }
    let v = t.split([',', ' ']).filter(|s| !s.is_empty()).map(|p| p.split_once('=').and_then(|(n, v)| rule(n, v))).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(is_given)
}
pub fn is_given(e: &Expr) -> bool {
    let name = |r: &Expr| r.args_of("Rule").filter(|r| r[1].as_rat().is_some() || r[1].as_real().is_some() || r[1].variables().is_empty() && !r[1].is_list()).and_then(|r| r[0].as_str().map(str::to_string));
    let v: Option<Vec<String>> = e.args().iter().map(name).collect();
    e.is_list() && e.len() == 3 && v.is_some_and(|v| v.iter().all(|n| SIDES.contains(&&n[..]) || ANGLES.contains(&&n[..])) && (0..3).all(|k| !v[..k].contains(&v[k])))
}
pub fn said(e: &Expr) -> String {
    e.args().iter().filter_map(|r| Some(format!("{} = {}", r.args()[0].as_str()?, r.args()[1]))).collect::<Vec<_>>().join(", ")
}
/// Sides and angles by their place, with everything checked that can be wrong with one of them.
fn parts(cx: &mut Cx, e: &Expr) -> R<([Option<Expr>; 3], [Option<Expr>; 3])> {
    let get = |n: &str| e.args().iter().find(|r| r.args()[0].as_str() == Some(n)).map(|r| r.args()[1].clone());
    let (s, w) = (SIDES.map(get), ANGLES.map(get));
    for v in s.iter().flatten() {
        if !yes(cx, "vv > 0", &[("vv", v)]) {
            return cx.refuse(No::Input, "A side is longer than 0");
        }
    }
    for v in w.iter().flatten() {
        if !yes(cx, "0 < vv < 180", &[("vv", v)]) {
            return cx.refuse(No::Input, "An angle of a triangle lies between 0 and 180 degrees");
        }
    }
    Ok((s, w))
}
pub fn sine_rule(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, w) = parts(cx, &a[0])?;
    // Two angles and the side between them: the third angle is the one opposite to it
    if let ([p, q], Some(k)) = (&w.iter().flatten().collect::<Vec<_>>()[..], (0..3).find(|k| s[*k].is_some() && w[*k].is_none())) {
        let with = [("pp", *p), ("qq", *q)];
        let rest = ask(cx, "180 - pp - qq", &with)?;
        if !yes(cx, "rr > 0", &[("rr", &rest)]) {
            return cx.refuse(No::Undefined, "These two angles are together 180 degrees or more, so there is no such triangle");
        }
        cx.step("ThirdAngle", put("180 - pp - qq", &with), rest.clone());
        cx.note("The angles are in degrees, and each side lies opposite to the angle with the same letter");
        let mut out = vec![(ANGLES[k], degree(rest.clone()))];
        for j in (0..3).filter(|j| *j != k) {
            let with = [("pp", s[k].as_ref().unwrap_or(&rest)), ("uu", &rest), ("vv", w[j].as_ref().unwrap_or(&rest))];
            let r = ask(cx, "Factor[pp Sin[vv Pi/180]/Sin[uu Pi/180]]", &with)?;
            cx.step("SineRuleSide", put("pp Sin[vv Degree]/Sin[uu Degree]", &with), r.clone());
            out.push((SIDES[j], r));
        }
        return Ok(Out::Eval(rules(out)));
    }
    let Some(k) = (0..3).find(|k| s[*k].is_some() && w[*k].is_some()) else { return cx.refuse(No::Input, "The sine rule needs a side and the angle opposite to it, such as a and A. With two sides and the angle between them take the cosine rule") };
    let (p, u) = (s[k].clone().unwrap_or(Expr::from(1)), w[k].clone().unwrap_or(Expr::from(1)));
    let j = (0..3).find(|j| *j != k && (s[*j].is_some() || w[*j].is_some())).unwrap_or((k + 1) % 3);
    let last = 3 - j - k;
    cx.note("The angles are in degrees, and each side lies opposite to the angle with the same letter");
    let side_of = |cx: &mut Cx, v: &Expr| -> R<Expr> {
        let with = [("pp", &p), ("uu", &u), ("vv", v)];
        let r = ask(cx, "Factor[pp Sin[vv Pi/180]/Sin[uu Pi/180]]", &with)?;
        cx.step("SineRuleSide", put("pp Sin[vv Degree]/Sin[uu Degree]", &with), r.clone());
        Ok(r)
    };
    if let Some(v) = &w[j] {
        let rest = ask(cx, "180 - uu - vv", &[("uu", &u), ("vv", v)])?;
        if !yes(cx, "rr > 0", &[("rr", &rest)]) {
            return cx.refuse(No::Undefined, "These two angles are together 180 degrees or more, so there is no such triangle");
        }
        let q = side_of(cx, v)?;
        cx.step("ThirdAngle", put("180 - uu - vv", &[("uu", &u), ("vv", v)]), rest.clone());
        let t = side_of(cx, &rest)?;
        return Ok(Out::Eval(rules(vec![(SIDES[j], q), (ANGLES[last], degree(rest)), (SIDES[last], t)])));
    }
    let q = s[j].clone().unwrap_or(Expr::from(1));
    let with = [("pp", &p), ("uu", &u), ("qq", &q)];
    let r = ask(cx, "qq Sin[uu Pi/180]/pp", &with)?;
    cx.step("SineRuleAngle", put("qq Sin[uu Degree]/pp", &with), r.clone());
    if yes(cx, "rr > 1", &[("rr", &r)]) {
        return cx.refuse(No::Undefined, say!("The sine of {angle} would be {r}, which is more than 1, so there is no such triangle", r, angle = ANGLES[j]));
    }
    let v = in_degrees(cx, &put("ArcSin[rr]", &[("rr", &r)]))?;
    let other = ask(cx, "180 - vv", &[("vv", &v)])?;
    let mut out = vec![(ANGLES[j], degree(v.clone()))];
    // The sine is the same for 180 degrees less the angle: a second triangle, if there is room for it
    let room = |cx: &mut Cx, v: &Expr| yes(cx, "uu + vv < 180", &[("uu", &u), ("vv", v)]);
    if !room(cx, &v) {
        return cx.refuse(No::Undefined, "There is no such triangle");
    }
    const SECOND: [&str; 3] = ["or A", "or B", "or C"];
    if other != v && room(cx, &other) {
        cx.step("SecondTriangle", put("180 - vv", &[("vv", &v)]), other.clone());
        cx.note("Two triangles fit these values");
        out.push((SECOND[j], degree(other)));
    }
    Ok(Out::Eval(rules(out)))
}
pub fn cosine_rule(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, w) = parts(cx, &a[0])?;
    cx.note("The angles are in degrees, and each side lies opposite to the angle with the same letter");
    if let [Some(p), Some(q), Some(r)] = &s {
        let mut out = vec![];
        for (n, [x, y, z]) in ANGLES.into_iter().zip([[q, r, p], [p, r, q], [p, q, r]]) {
            let with = [("xx", x), ("yy", y), ("zz", z)];
            if !yes(cx, "zz < xx + yy", &with) {
                return cx.refuse(No::Undefined, "One side is as long as the two others together or longer, so there is no such triangle");
            }
            let c = ask(cx, "(xx^2 + yy^2 - zz^2)/(2 xx yy)", &with)?;
            cx.step("CosineRuleAngle", put("(xx^2 + yy^2 - zz^2)/(2 xx yy)", &with), c.clone());
            let v = in_degrees(cx, &put("ArcCos[cc]", &[("cc", &c)]))?;
            out.push((n, degree(v)));
        }
        return Ok(Out::Eval(rules(out)));
    }
    let Some(k) = (0..3).find(|k| w[*k].is_some() && s[*k].is_none() && s.iter().flatten().count() == 2) else {
        return cx.refuse(No::Input, "The cosine rule needs three sides, or two sides and the angle between them. With a side and the angle opposite to it take the sine rule");
    };
    let v: Vec<Expr> = s.iter().flatten().cloned().collect();
    let with = [("xx", &v[0]), ("yy", &v[1]), ("ww", w[k].as_ref().unwrap_or(&v[0]))];
    let square = ask(cx, "xx^2 + yy^2 - 2 xx yy Cos[ww Pi/180]", &with)?;
    cx.step("CosineRuleSide", put("xx^2 + yy^2 - 2 xx yy Cos[ww Degree]", &with), square.clone());
    let r = ask(cx, "Sqrt[ss]", &[("ss", &square)])?;
    cx.step("RootOfSquare", put("Sqrt[ss]", &[("ss", &square)]), r.clone());
    Ok(Out::Eval(rules(vec![(SIDES[k], r)])))
}
fn degree(v: Expr) -> Expr {
    quod_area::unit::quantity(v, "deg")
}
