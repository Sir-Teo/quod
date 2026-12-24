//! Exercises that stand in every schoolbook in the same words: percentages one after the other, a price that is reduced,
//! maps, polygons, a point that is turned, the five letters of a steady motion.
use crate::read::number;
use crate::tool::*;
use quod_area::{say, unit, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

// ---------- what people write ----------
fn rule(n: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(n), v])
}
fn get(e: &Expr, n: &str) -> Option<Expr> {
    e.args().iter().find(|r| r.args().first().and_then(Expr::as_str) == Some(n)).map(|r| r.args()[1].clone())
}
fn are_rules(e: &Expr, names: &[&str], many: usize) -> bool {
    let name = |r: &Expr| r.args_of("Rule").filter(|r| r[1].variables().is_empty() && r[1].as_str().is_none() && !r[1].is_list()).and_then(|r| r[0].as_str().map(str::to_string));
    let v: Option<Vec<String>> = e.args().iter().map(name).collect();
    e.is_list() && e.len() == many && v.is_some_and(|v| (0..many).all(|k| names.contains(&&v[k][..]) && !v[..k].contains(&v[k])))
}
/// `a=1 b=-5 c=6`, `a = 1, b = -5 and c = 6`, `a is 1`
fn assigned(t: &str) -> Option<Expr> {
    let t = t.trim().replace(" and ", " ").replace(',', " ").replace(" is ", "=").replace(" = ", "=").replace("= ", "=").replace(" =", "=");
    t.split_whitespace().map(|p| p.split_once('=').and_then(|(n, v)| Some(rule(n, number(v)?)))).collect::<Option<Vec<_>>>().map(Expr::list)
}
pub fn said_rules(e: &Expr) -> String {
    e.args().iter().filter_map(|r| Some(format!("{} = {}", r.args().first()?.as_str()?, r.args().get(1)?))).collect::<Vec<_>>().join(", ")
}
macro_rules! letters {
    ($($is:ident $read:ident $many:literal $names:expr;)*) => { $(
        pub fn $is(e: &Expr) -> bool { are_rules(e, &$names, $many) }
        pub fn $read(t: &str) -> Option<Expr> { assigned(t).filter($is) }
    )* };
}
letters! {
    is_abc abc 3 ["a", "b", "c"];
    is_suvat suvat 3 ["s", "u", "v", "a", "t"];
    is_adn adn 3 ["a", "d", "n"];
    is_arn arn 3 ["a", "r", "n"];
}
/// `opposite is 3 and adjacent is 4`
pub fn ratio_sides(t: &str) -> Option<Expr> {
    let t = t.to_lowercase().replace("the ", "").replace(" side", "").replace(',', " ").replace(" and ", " ").replace(" is ", " ").replace('=', " ");
    let w: Vec<&str> = t.split_whitespace().collect();
    let [n, v, m, u] = w[..] else { return None };
    let full = |n: &str| ["opposite", "adjacent", "hypotenuse"].into_iter().find(|w| *w == n || *w == "opposite" && n == "opp" || *w == "adjacent" && n == "adj" || *w == "hypotenuse" && n == "hyp");
    Some(Expr::list(vec![rule(full(n)?, number(v)?), rule(full(m)?, number(u)?)])).filter(is_ratio_sides)
}
pub fn is_ratio_sides(e: &Expr) -> bool {
    are_rules(e, &["opposite", "adjacent", "hypotenuse"], 2)
}
/// `£40` or `40`
pub fn price(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(',');
    unit::read(t).or_else(|| unit::typed(t)).filter(is_price)
}
pub fn is_price(e: &Expr) -> bool {
    e.as_rat().is_some() || unit::is(e) && e.args()[0].as_rat().is_some() && unit::of(e).is_some_and(|u| u.zero.is_zero())
}
/// `rises 10% then falls 10%`, `25% off`: each as a part of the whole, below 0 for less.
pub fn changes(t: &str) -> Option<Expr> {
    const UP: &[&str] = &["rises", "rise", "rose", "risen", "increases", "increase", "increased", "up", "grows", "grew", "raised", "gains"];
    const DOWN: &[&str] = &["falls", "fall", "fell", "fallen", "decreases", "decrease", "decreased", "down", "drops", "drop", "dropped", "reduced", "reduction", "reduces", "discount", "off", "loses", "lost", "cut"];
    const FILL: &[&str] = &["by", "a", "an", "of", "is", "was", "has", "been", "it", "goes", "went", "going", "the", "another", "further", "first", "again", "and", "price", "with"];
    let mut t = format!(" {} ", t.to_lowercase().replace(" per cent", "%").replace(" percent", "%").replace(" %", "%"));
    for w in [" and then ", " followed by ", " and after that ", " then ", " and ", ","] {
        t = t.replace(w, ";");
    }
    let one = |p: &str| {
        let (mut by, mut sign) = (None, None);
        for w in p.split_whitespace() {
            if let Some(n) = w.strip_suffix('%') {
                by.replace(unit::number(n).filter(|r| !r.is_neg())?).is_none().then_some(())?;
            } else if UP.contains(&w) || DOWN.contains(&w) {
                let up = UP.contains(&w);
                (sign.replace(up).is_none_or(|s| s == up)).then_some(())?;
            } else if !FILL.contains(&w) {
                return None;
            }
        }
        let r = by? * Rat::frac(1, 100);
        Some(Expr::rat(if sign? { r } else { -r }))
    };
    t.split(';').filter(|p| !p.trim().is_empty()).map(one).collect::<Option<Vec<_>>>().map(Expr::list).filter(are_changes)
}
pub fn are_changes(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(|c| c.as_rat().is_some_and(|r| r >= Rat::from(-1)))
}
fn percent(r: &Rat) -> String {
    // Products of percentages end after a few digits
    let r = r.abs() * Rat::from(100);
    let Some(k) = (0..30u64).find(|k| (&r * &Rat::from(10).pow(*k as i64)).is_int()) else { return Expr::rat(r).to_string() };
    let t = format!("{:0>1$}", (&r * &Rat::from(10).pow(k as i64)).num().to_string(), k as usize + 1);
    let (a, b) = t.split_at(t.len() - k as usize);
    if b.is_empty() { a.into() } else { format!("{a}.{b}") }
}
pub fn said_changes(e: &Expr) -> String {
    e.args().iter().filter_map(Expr::as_rat).map(|r| format!("{} {}%", if r.is_neg() { "down" } else { "up" }, percent(&r))).collect::<Vec<_>>().join(", then ")
}
/// `7:3` or `2:3:5`
pub fn ratio(t: &str) -> Option<Expr> {
    if !t.contains(':') { return None }
    t.trim().trim_end_matches(',').split(':').map(|p| unit::exact(p.trim())).collect::<Option<Vec<_>>>().map(Expr::list).filter(is_ratio)
}
pub fn is_ratio(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && e.args().iter().all(|p| p.as_rat().is_some_and(|r| r > Rat::from(0)))
}
pub fn said_ratio(e: &Expr) -> String {
    e.args().iter().map(Expr::to_string).collect::<Vec<_>>().join(":")
}
/// `1:50000` as 50000
pub fn scale(t: &str) -> Option<Expr> {
    let (a, b) = t.trim().trim_end_matches(',').split_once(':')?;
    if a.trim() == "1" { unit::typed(b.trim()).filter(is_scale) } else { None }
}
pub fn is_scale(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r > Rat::from(0))
}
/// `070`, `70°` or `70 degrees`
pub fn bearing(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(',');
    let n = ["degrees", "degree", "deg", "°"].iter().find_map(|d| t.strip_suffix(d)).unwrap_or(t);
    unit::exact(n.trim()).filter(is_bearing)
}
pub fn is_bearing(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| !r.is_neg() && r <= Rat::from(360))
}
/// `90 degrees clockwise` as an angle below 0
pub fn turn(t: &str) -> Option<Expr> {
    let t = t.to_lowercase().replace("counter-clockwise", "anticlockwise").replace("counterclockwise", "anticlockwise").replace("anti-clockwise", "anticlockwise");
    let (rest, back) = if t.contains("anticlockwise") { (t.replace("anticlockwise", ""), false) } else { (t.replace("clockwise", ""), t.contains("clockwise")) };
    let n = ["degrees", "degree", "deg", "°"].iter().find_map(|d| rest.trim().strip_suffix(d)).unwrap_or(rest.trim());
    // Without a direction it is a question for the area of figures
    let r = unit::number(n.trim()).filter(|_| t.contains("clockwise"))?;
    Some(unit::quantity(Expr::rat(if back { -r } else { r }), "deg"))
}
pub fn is_turn(e: &Expr) -> bool {
    e.args_of("Quantity").is_some_and(|q| q.len() == 2 && q[0].as_rat().is_some() && q[1].as_str() == Some("deg"))
}
pub fn said_turn(e: &Expr) -> String {
    let r = e.args().first().and_then(Expr::as_rat).unwrap_or(Rat::from(0));
    format!("{}° {}", Expr::rat(r.abs()), if r.is_neg() { "clockwise" } else { "anticlockwise" })
}
/// `1:3, 2:5, 3:2`: each value with how often it occurs
pub fn frequencies(t: &str) -> Option<Expr> {
    let one = |p: &str| { let (v, n) = p.trim().split_once(':')?; Some(Expr::list(vec![unit::exact(v.trim())?, unit::exact(n.trim())?])) };
    t.replace(';', ",").split(',').map(one).collect::<Option<Vec<_>>>().map(Expr::list).filter(are_frequencies)
}
pub fn are_frequencies(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && e.args().iter().all(|p| p.is_list() && p.len() == 2 && p.args()[0].as_rat().is_some() && p.args()[1].as_int().is_some_and(|n| !n.is_neg()))
}
pub fn said_frequencies(e: &Expr) -> String {
    e.args().iter().map(said_ratio).collect::<Vec<_>>().join(", ")
}

// ---------- percentages, ratios and maps ----------
/// All changes as one factor, with a line for each.
fn factor(cx: &mut Cx, e: &Expr) -> R<Expr> {
    let mut f = Expr::from(1);
    for c in e.args() {
        let to = ask(cx, "ff (1 + cc)", &[("ff", &f), ("cc", c)])?;
        cx.step("Multiplier", put("ff (1 + cc)", &[("ff", &f), ("cc", c)]), to.clone());
        f = to;
    }
    Ok(f)
}
pub fn overall(cx: &mut Cx, a: &[Expr]) -> R {
    let f = factor(cx, &a[0])?;
    let r = f.as_rat().unwrap_or(Rat::from(1)) - Rat::from(1);
    if a[0].len() > 1 {
        cx.note("Each percentage is taken of what there was just before it, so they may not simply be added");
    }
    let text = if r.is_zero() { "no change".into() } else { format!("{}% {}", percent(&r), if r.is_neg() { "less" } else { "more" }) };
    Ok(Out::Done(rules(vec![("Overall change", Expr::str(text)), ("Multiplier", f)])))
}
pub fn after_changes(cx: &mut Cx, a: &[Expr]) -> R {
    let f = factor(cx, &a[1])?;
    let (v, u) = match a[0].args_of("Quantity") { Some([v, u]) => (v.clone(), u.as_str().unwrap_or("").to_string()), _ => (a[0].clone(), String::new()) };
    let r = ask(cx, "vv ff", &[("vv", &v), ("ff", &f)])?;
    let less = ask(cx, "rr - vv", &[("rr", &r), ("vv", &v)])?;
    cx.note(say!("The change is {d}", d = unit::quantity(less, &u)));
    Ok(Out::Done(unit::quantity(r, &u)))
}
pub fn yearly_loss(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[2].as_i64().filter(|n| (0..=1000).contains(n)) else { return cx.refuse(No::Input, "Ask for 0 to 1000 years") };
    let (v, u) = match a[0].args_of("Quantity") { Some([v, u]) => (v.clone(), u.as_str().unwrap_or("").to_string()), _ => (a[0].clone(), String::new()) };
    let with = [("vv", &v), ("pp", &a[1]), ("nn", &Expr::from(n))];
    let r = ask(cx, "vv (1 - pp)^nn", &with)?;
    cx.step("WorkedOut", put("vv (1 - pp)^nn", &with), r.clone());
    cx.note("Each year the same percentage of what is left is taken off");
    Ok(Out::Done(unit::quantity(r, &u)))
}
pub fn shared(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, u) = match a[0].args_of("Quantity") { Some([v, u]) => (v.clone(), u.as_str().unwrap_or("").to_string()), _ => (a[0].clone(), String::new()) };
    let all = ask(cx, "Total[pp]", &[("pp", &a[1])])?;
    let one = ask(cx, "vv/nn", &[("vv", &v), ("nn", &all)])?;
    cx.note(say!("One part of {n} is {p}", n = all, p = unit::quantity(one.clone(), &u)));
    let parts = a[1].args().iter().map(|p| Ok(unit::quantity(ask(cx, "pp oo", &[("pp", p), ("oo", &one)])?, &u))).collect::<R<Vec<_>>>()?;
    Ok(Out::Done(Expr::list(parts)))
}
pub fn scale_factor(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((p, d)), Some((q, e))) = (unit::base(&a[0]), unit::base(&a[1])) else { return cx.refuse(No::Input, "Give two lengths, such as 4 cm and 10 cm") };
    if d != e {
        return cx.refuse(No::Input, "Both have to be of the same kind: two lengths, or two plain numbers");
    }
    if !yes(cx, "pp > 0 && qq > 0", &[("pp", &p), ("qq", &q)]) {
        return cx.refuse(No::Undefined, "Both have to be larger than 0");
    }
    cx.note("Areas grow with the square of the scale factor, and volumes with its cube");
    ask(cx, "qq/pp", &[("pp", &p), ("qq", &q)]).map(Out::Done)
}
/// A length in the unit that people would take: km, m or cm.
fn told(cx: &mut Cx, metres: Expr) -> R {
    let s = size(cx, &metres)?.unwrap_or(0.0);
    let (f, u) = if s >= 1000.0 { (Expr::frac(1, 1000), "km") } else if s >= 1.0 { (Expr::from(1), "m") } else { (Expr::from(100), "cm") };
    Ok(Out::Done(unit::quantity(ask(cx, "mm ff", &[("mm", &metres), ("ff", &f)])?, u)))
}
pub fn real_distance(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((m, _)) = unit::base(&a[0]) else { return cx.refuse(No::Input, "Give a length on the map, such as 4 cm") };
    let r = ask(cx, "mm kk", &[("mm", &m), ("kk", &a[1])])?;
    told(cx, r)
}
pub fn map_distance(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((m, _)) = unit::base(&a[0]) else { return cx.refuse(No::Input, "Give a real distance, such as 5 km") };
    let r = ask(cx, "mm/kk", &[("mm", &m), ("kk", &a[1])])?;
    told(cx, r)
}
pub fn frequency_mean(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, n) = (Expr::list(a[0].args().iter().map(|p| p.args()[0].clone()).collect()), Expr::list(a[0].args().iter().map(|p| p.args()[1].clone()).collect()));
    let (sum, all) = (ask(cx, "vv . nn", &[("vv", &v), ("nn", &n)])?, ask(cx, "Total[nn]", &[("nn", &n)])?);
    if all.is_int(0) {
        return cx.refuse(No::Undefined, "All frequencies are 0, so there is nothing to take the mean of");
    }
    cx.note(say!("The values with their frequencies come to {sum}, and there are {all} of them", sum, all));
    ask(cx, "ss/nn", &[("ss", &sum), ("nn", &all)]).map(Out::Done)
}

// ---------- angles ----------
fn degrees(e: &Expr) -> Expr {
    e.args_of("Quantity").map_or(e.clone(), |q| q[0].clone())
}
pub fn third_angle(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (degrees(&a[0]), degrees(&a[1]));
    let with = [("pp", &p), ("qq", &q)];
    if !yes(cx, "pp > 0 && qq > 0", &with) {
        return cx.refuse(No::Input, "An angle of a triangle is larger than 0");
    }
    let r = ask(cx, "180 - pp - qq", &with)?;
    if !yes(cx, "rr > 0", &[("rr", &r)]) {
        return cx.refuse(No::Undefined, "These two angles are together 180 degrees or more, so there is no such triangle");
    }
    cx.step("ThirdAngle", put("180 - pp - qq", &with), r.clone());
    Ok(Out::Done(unit::quantity(r, "deg")))
}
fn sides(cx: &mut Cx, outer: Expr, given: &Expr) -> R {
    if !yes(cx, "0 < ee < 180", &[("ee", &outer)]) {
        return cx.refuse(No::Input, "This angle of a polygon lies between 0 and 180 degrees");
    }
    let n = ask(cx, "360/ee", &[("ee", &outer)])?;
    cx.step("WorkedOut", put("360/ee", &[("ee", &outer)]), n.clone());
    if n.as_i64().is_none_or(|n| n < 3) {
        return cx.refuse(No::Undefined, say!("No regular polygon has an angle of {g} degrees there: the exterior angles make 360 degrees together, and 360/{outer} is no whole number", g = degrees(given), outer));
    }
    cx.note("The exterior angles of a polygon make 360 degrees together");
    Ok(Out::Done(n))
}
pub fn sides_from_outer(cx: &mut Cx, a: &[Expr]) -> R {
    sides(cx, degrees(&a[0]), &a[0])
}
pub fn sides_from_inner(cx: &mut Cx, a: &[Expr]) -> R {
    let outer = ask(cx, "180 - ii", &[("ii", &degrees(&a[0]))])?;
    sides(cx, outer, &a[0])
}
pub fn right_angle_side(cx: &mut Cx, a: &[Expr]) -> R {
    let get = |n| get(&a[0], n);
    let (o, d, h) = (get("opposite"), get("adjacent"), get("hypotenuse"));
    let (text, p, q, with) = match (&o, &d, &h) {
        (Some(o), Some(d), _) => ("ArcTan[pp/qq]", o, d, "tan = opposite/adjacent"),
        (Some(o), _, Some(h)) => ("ArcSin[pp/qq]", o, h, "sin = opposite/hypotenuse"),
        (_, Some(d), Some(h)) => ("ArcCos[pp/qq]", d, h, "cos = adjacent/hypotenuse"),
        _ => return cx.refuse(No::Input, "Give two of the opposite side, the adjacent side and the hypotenuse"),
    };
    let sides = [("pp", p), ("qq", q)];
    if !yes(cx, "pp > 0 && qq > 0", &sides) {
        return cx.refuse(No::Input, "A side is longer than 0");
    }
    if h.is_some() && !yes(cx, "pp < qq", &sides) {
        return cx.refuse(No::Undefined, "The hypotenuse is the longest side of a right triangle, so there is no such triangle");
    }
    cx.note(say!("{with}, and the other acute angle is 90 degrees less this one", with = with));
    let v = in_degrees(cx, &put(text, &sides))?;
    Ok(Out::Done(unit::quantity(v, "deg")))
}
pub fn back_bearing(cx: &mut Cx, a: &[Expr]) -> R {
    let r = ask(cx, "Mod[bb + 180, 360]", &[("bb", &a[0])])?;
    cx.note("180 degrees more, or less if that is above 360. Bearings are written with three digits");
    let t = r.to_string();
    let whole = t.split(['.', '/']).next().unwrap_or("").len();
    Ok(Out::Done(Expr::str(format!("{}{t}°", "0".repeat(3usize.saturating_sub(whole))))))
}

// ---------- points of the plane ----------
pub fn rotated(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, t, c) = (a[0].args(), degrees(&a[1]), a[2].args());
    let with = [("aa", &p[0]), ("bb", &p[1]), ("tt", &t), ("cc", &c[0]), ("dd", &c[1])];
    let x = ask(cx, "Simplify[cc + (aa - cc) Cos[tt Pi/180] - (bb - dd) Sin[tt Pi/180]]", &with)?;
    let y = ask(cx, "Simplify[dd + (aa - cc) Sin[tt Pi/180] + (bb - dd) Cos[tt Pi/180]]", &with)?;
    let back = yes(cx, "tt < 0", &with[2..3]);
    cx.note(if back { "Turned clockwise" } else { "Turned anticlockwise, against the clock" });
    Ok(Out::Done(spot(x, y)))
}
pub fn enlarged(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, c) = (a[0].args(), a[2].args());
    let by = |cx: &mut Cx, k: usize| ask(cx, "cc + kk (pp - cc)", &[("cc", &c[k]), ("kk", &a[1]), ("pp", &p[k])]);
    Ok(Out::Done(spot(by(cx, 0)?, by(cx, 1)?)))
}
/// The slope of a straight line, however it is written.
fn slope_of(cx: &mut Cx, f: &Expr) -> R<Option<Expr>> {
    let (x, y) = (Expr::sym("x"), Expr::sym("y"));
    let g = match (side(f), f.args_of("Equal")) { (Some(g), _) => put("gg - yy", &[("gg", &g), ("yy", &y)]), (_, Some([l, r])) => put("ll - rr", &[("ll", l), ("rr", r)]), _ => put("gg - yy", &[("gg", f), ("yy", &y)]) };
    let (p, q) = (ask(cx, "D[gg, xx]", &[("gg", &g), ("xx", &x)])?, ask(cx, "D[gg, yy]", &[("gg", &g), ("yy", &y)])?);
    if !p.variables().is_empty() || !q.variables().is_empty() || p.is_int(0) && q.is_int(0) {
        return cx.refuse(No::Input, say!("{f} is no straight line", f = f));
    }
    if q.is_int(0) { Ok(None) } else { ask(cx, "-pp/qq", &[("pp", &p), ("qq", &q)]).map(Some) }
}
pub fn upright_slope(cx: &mut Cx, a: &[Expr]) -> R {
    match slope_of(cx, &a[0])? {
        None => Ok(Out::Done(Expr::from(0))),
        Some(m) if m.is_int(0) => cx.refuse(No::Undefined, "This line is level, so a line at a right angle to it goes straight up and has no gradient"),
        Some(m) => {
            let r = ask(cx, "-1/mm", &[("mm", &m)])?;
            cx.step("RightAngle", m, r.clone());
            Ok(Out::Done(r))
        }
    }
}
pub fn pythagoras(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((p, d)), Some((q, e))) = (unit::base(&a[0]), unit::base(&a[1])) else { return cx.refuse(No::Input, "Give two sides, such as 5 and 12") };
    if d != e || !yes(cx, "pp > 0 && qq > 0", &[("pp", &p), ("qq", &q)]) {
        return cx.refuse(No::Input, "Both sides have to be lengths larger than 0, with units or without");
    }
    let (low, high) = if yes(cx, "pp <= qq", &[("pp", &p), ("qq", &q)]) { (&a[0], &a[1]) } else { (&a[1], &a[0]) };
    let with = [("pp", low), ("qq", high)];
    let mut v = vec![(String::from("Hypotenuse, if these are the two short sides"), put("Sqrt[pp^2 + qq^2]", &with))];
    if p != q {
        v.push((format!("Short side, if {} is the hypotenuse", short(high)), put("Sqrt[qq^2 - pp^2]", &with)));
    }
    cx.note("a^2 + b^2 = c^2, where c is the hypotenuse, the side opposite to the right angle");
    Ok(Out::Eval(rules(v.iter().map(|(n, e)| (&n[..], e.clone())).collect())))
}
fn short(e: &Expr) -> String {
    match e.args_of("Quantity") { Some([v, u]) => format!("{v} {}", u.as_str().unwrap_or("")), _ => e.to_string() }
}

// ---------- equations and motion ----------
pub fn formula(cx: &mut Cx, a: &[Expr]) -> R {
    let [Some(p), Some(q), Some(r)] = ["a", "b", "c"].map(|n| get(&a[0], n)) else { return cx.refuse(No::Input, "Give a, b and c") };
    if p.is_int(0) {
        return cx.refuse(No::Input, "With a = 0 there is no square, so the equation is not quadratic");
    }
    let with = [("aa", &p), ("bb", &q), ("cc", &r), ("xx", &Expr::sym("x"))];
    let d = ask(cx, "bb^2 - 4 aa cc", &with)?;
    cx.step("Discriminant", put("bb^2 - 4 aa cc", &with), d.clone());
    let whole = ask(cx, "aa xx^2 + bb xx + cc", &with)?;
    cx.note(say!("{e} = 0, by x = (-b ± Sqrt[b^2 - 4 a c])/(2 a)", e = whole));
    if yes(cx, "dd < 0", &[("dd", &d)]) {
        cx.note(say!("The discriminant b^2 - 4 a c is {d}, below 0, so there is no real solution. The two that are shown are complex", d = d.clone()));
    }
    let one = |cx: &mut Cx, s: &str| Ok(Expr::list(vec![Expr::call("Rule", vec![Expr::sym("x"), ask(cx, &format!("Simplify[(-bb {s} Sqrt[dd])/(2 aa)]"), &[with[0], with[1], ("dd", &d)])?])]));
    // The smaller solution first
    let [first, second] = if yes(cx, "aa > 0", &with[..1]) { ["-", "+"] } else { ["+", "-"] };
    let low = one(cx, first)?;
    if d.is_int(0) {
        return Ok(Out::Done(Expr::list(vec![low])));
    }
    let high = one(cx, second)?;
    Ok(Out::Done(Expr::list(vec![low, high])))
}
/// Steady acceleration: three of s, u, v, a and t give the other two. Known letters, then the unknown ones by formulas.
const MOTION: &[(&str, [(&str, &str); 2])] = &[
    ("uat", [("v", "uu + aa tt"), ("s", "uu tt + aa tt^2/2")]), ("vat", [("u", "vv - aa tt"), ("s", "vv tt - aa tt^2/2")]),
    ("uvt", [("a", "(vv - uu)/tt"), ("s", "(uu + vv) tt/2")]), ("uva", [("t", "(vv - uu)/aa"), ("s", "(vv^2 - uu^2)/(2 aa)")]),
    ("sut", [("v", "2 ss/tt - uu"), ("a", "2 (ss - uu tt)/tt^2")]), ("svt", [("u", "2 ss/tt - vv"), ("a", "2 (vv tt - ss)/tt^2")]),
    ("suv", [("t", "2 ss/(uu + vv)"), ("a", "(vv^2 - uu^2)/(2 ss)")]), ("sat", [("u", "ss/tt - aa tt/2"), ("v", "ss/tt + aa tt/2")]),
    ("sua", [("v", "Sqrt[uu^2 + 2 aa ss]"), ("t", "(vv - uu)/aa")]), ("sva", [("u", "Sqrt[vv^2 - 2 aa ss]"), ("t", "(vv - uu)/aa")]),
];
pub fn steady(cx: &mut Cx, a: &[Expr]) -> R {
    let names = ["s", "u", "v", "a", "t"];
    let known = names.map(|n| get(&a[0], n));
    let Some((which, find)) = MOTION.iter().find(|m| names.iter().zip(&known).all(|(n, k)| m.0.contains(n) == k.is_some())) else { return cx.refuse(No::Input, "Give three of s, u, v, a and t") };
    if known[4].as_ref().is_some_and(|t| !yes(cx, "tt > 0", &[("tt", t)])) {
        return cx.refuse(No::Input, "The time has to be larger than 0");
    }
    let still = known[3].as_ref().is_some_and(|a| a.is_int(0));
    let blank = Expr::from(0);
    let mut out: Vec<[(String, Expr); 2]> = vec![];
    // A root has two signs, and the body may come by twice
    for sign in if which.ends_with('a') && which.starts_with('s') { &["", "-"][..] } else { &[""] } {
        let mut now = known.clone();
        for (n, f) in find {
            let f = if *n == "t" && still && known[0].is_some() { "2 ss/(uu + vv)" } else { f };
            let with: Vec<(&str, &Expr)> = ["ss", "uu", "vv", "aa", "tt"].into_iter().zip(now.iter().map(|k| k.as_ref().unwrap_or(&blank))).collect();
            let f = put(&if f.starts_with("Sqrt") { format!("{sign}{f}") } else { f.to_string() }, &with);
            let v = cx.value(&f)?;
            if *sign == "-" && v.any(&mut |t| t.is_sym("ComplexInfinity") || t.is_sym("Indeterminate")) {
                break;
            }
            if v.any(&mut |t| t.is_sym("ComplexInfinity") || t.is_sym("Indeterminate") || t.is_sym("Infinity")) {
                return cx.refuse(No::Undefined, "These three values do not settle the motion: one of the formulas would divide by 0");
            }
            if v.any(&mut |t| t.is_sym("I")) {
                return cx.refuse(No::Undefined, "With this acceleration the body never gets there: the square of the speed would be below 0");
            }
            cx.step("WorkedOut", f, v.clone());
            now[names.iter().position(|m| m == n).unwrap_or(0)] = Some(v);
        }
        let Some(t) = now[4].clone() else { continue };
        if yes(cx, "tt >= 0", &[("tt", &t)]) {
            let pair = find.map(|(n, _)| (n.to_string(), now[names.iter().position(|m| *m == n).unwrap_or(0)].clone().unwrap_or(blank.clone())));
            if !out.contains(&pair) { out.push(pair) }
        }
    }
    if out.is_empty() {
        return cx.refuse(No::Undefined, "The time would be below 0, so no such motion begins with these values");
    }
    if out.len() > 1 {
        cx.note("Two answers fit: the body comes by on its way there and on its way back");
    }
    cx.note("For a steady acceleration, in units that fit together, such as metres and seconds");
    let v: Vec<(String, Expr)> = out.into_iter().enumerate().flat_map(|(k, p)| p.map(|(n, e)| (if k > 0 { format!("or {n}") } else { n }, e))).collect();
    Ok(Out::Done(rules(v.iter().map(|(n, e)| (&n[..], e.clone())).collect())))
}
fn law(cx: &mut Cx, e: &Expr) -> R<Expr> {
    let t = Expr::sym("t");
    match e.args_of("Equal") {
        Some([s, f]) if s.is_sym("s") => { let v = ask(cx, "D[ff, tt]", &[("ff", f), ("tt", &t)])?; cx.step("DifferentiateByTime", f.clone(), v.clone()); Ok(v) }
        Some([v, f]) if v.is_sym("v") => Ok(f.clone()),
        _ => cx.refuse(No::Input, "This needs the place s = ... or the velocity v = ... by the time t"),
    }
}
pub fn at_rest(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, t) = (law(cx, &a[0])?, Expr::sym("t"));
    if v.is_int(0) {
        return cx.refuse(No::Undefined, "The velocity is always 0, so it is at rest all the time");
    }
    let e = Expr::call("Equal", vec![v, Expr::from(0)]);
    let r = roots(cx, &e, &t)?;
    if r.iter().any(|r| !r.variables().is_empty() || r.contains(&put("C[1]", &[]))) {
        return cx.refuse(No::Unsupported, "It comes to rest again and again without an end. Ask for the solutions in a range");
    }
    let late: Vec<Expr> = r.into_iter().filter(|r| yes(cx, "rr >= 0", &[("rr", r)])).map(|r| Expr::call("Equal", vec![t.clone(), r])).collect();
    cx.step("SolveThis", e, Expr::list(late.clone()));
    cx.note(if late.is_empty() { "The velocity is 0 at no time from t = 0 on" } else { "The velocity is 0 there. Times before t = 0 are left out" });
    Ok(Out::Done(Expr::list(late)))
}
pub fn velocity_then(cx: &mut Cx, a: &[Expr]) -> R {
    let v = law(cx, &a[0])?;
    let e = at(&v, &Expr::sym("t"), &a[1]);
    let r = cx.value(&e)?;
    cx.step("PutIn", v, e);
    Ok(Out::Done(r))
}
/// The derivative, and the points where it is 0: one exercise in two parts.
pub fn slope_and_turns(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    let d = ask(cx, "D[ff, xx]", &[("ff", &f), ("xx", &x)])?;
    let Out::Eval(points) = crate::curves::stationary(cx, a)? else { return Ok(Out::Same) };
    let mut v = vec![rule("Derivative", d)];
    v.extend(points.args().iter().cloned());
    Ok(Out::Eval(Expr::list(v)))
}
