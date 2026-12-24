//! Triangles by any three of their measures: how they are typed, and all that follows.
use crate::plot;
use quod_area::draw::Picture;
use quod_area::{say, unit, Cx, No, Out, R};
use quod_expr::{parse, Expr};

/// Three sides, and the angles opposite to them.
pub const LETTERS: [&str; 6] = ["a", "b", "c", "alpha", "beta", "gamma"];
/// What can be asked for, the words for it, and what it is called in an answer.
const PARTS: &[(&str, &str)] = &[
    ("area", "area|surface area|size"), ("perimeter", "perimeter|circumference"), ("angles", "angles|angle|missing angles|other angles|remaining angles|interior angles"),
    ("sides", "sides|side|third side|missing side|other side|remaining side|other sides|missing sides"), ("heights", "heights|height|altitudes|altitude"), ("medians", "medians|median"),
    ("inradius", "inradius|incircle radius|radius of the incircle|radius of the inscribed circle|inscribed circle"), ("circumradius", "circumradius|circumcircle radius|radius of the circumcircle|radius of the circumscribed circle|circumscribed circle"),
    ("kind", "kind|type"),
];
pub fn is_part(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| PARTS.iter().any(|p| p.0 == t))
}
pub fn part(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    PARTS.iter().find(|p| p.1.split('|').any(|w| w == t)).map(|p| Expr::str(p.0))
}
fn deg(x: Expr) -> Expr {
    unit::quantity(x, "deg")
}
/// An angle, where a number alone means degrees.
pub fn is_angle(e: &Expr) -> bool {
    e.args_of("Quantity").is_some() && unit::of(e).is_some_and(|u| Some(u.dim) == unit::unit("deg").map(|d| d.dim))
}
pub fn angle(t: &str) -> Option<Expr> {
    unit::exact(t.trim()).filter(|_| !t.trim().starts_with('-')).map(deg).or_else(|| unit::read(t).filter(is_angle))
}
fn is_length(e: &Expr) -> bool {
    let u = unit::of(e);
    u.is_some_and(|u| if e.args_of("Quantity").is_some() { Some(u.dim) == unit::unit("m").map(|m| m.dim) } else { u.dim == unit::NONE })
}
fn rules(e: &Expr) -> Option<Vec<(usize, Expr)>> {
    let [l] = e.args_of("TriangleFrom")? else { return None };
    l.is_list().then(|| l.args().iter().map(|r| r.args_of("Rule").and_then(|r| Some((LETTERS.iter().position(|n| r[0].as_str() == Some(n))?, r[1].clone())))).collect())?
}
/// Three different measures, each a length or an angle as its letter says.
pub fn formed(e: &Expr) -> bool {
    rules(e).is_some_and(|v| v.len() == 3 && (0..3).all(|k| (k + 1..3).all(|j| v[j].0 != v[k].0) && if v[k].0 < 3 { is_length(&v[k].1) } else { is_angle(&v[k].1) }))
}

pub fn short(e: &Expr) -> String {
    let one = |x: &Expr| match x.args_of("Quantity") { Some([n, u]) => format!("{n} {}", u.as_str().unwrap_or("")), _ => x.to_string() };
    rules(e).unwrap_or_default().iter().map(|(k, x)| format!("{} = {}", LETTERS[*k], one(x))).collect::<Vec<_>>().join(", ")
}

// ---------- reading ----------
/// `sides 3, 4 and 5`, `a = 5 b = 7 A = 30`, `two sides 5 cm and 7 cm and an angle of 30 degrees between them`. Two sides and
/// an angle without a name: the angle lies between them. Two angles and a side: the side lies between them. The answer says
/// so. A word that says nothing here makes the text not understood.
pub fn read(t: &str) -> Option<Expr> {
    const FILL: &[&str] = &["with", "whose", "having", "has", "where", "when", "if", "that", "of", "and", "are", "is", "an", "the", "equal", "to", "by", "its", "each", "long", "lengths", "length", "measuring", "measures", "two", "three", "one", "both", "given", ",", "=", "in", "it", "them", "degrees", "x"];
    let spaced: String = t.chars().flat_map(|c| match c { ',' | ';' => vec![' ', ',', ' '], '=' => vec![' ', '=', ' '], ':' => vec![' '], 'α' => " alpha ".chars().collect(), 'β' => " beta ".chars().collect(), 'γ' => " gamma ".chars().collect(), c => vec![c] }).collect();
    // 3-4-5
    let dashed = |w: &str| { let v: Vec<&str> = w.split('-').collect(); if v.len() == 3 && v.iter().all(|p| unit::is_number(p)) { v.join(" ") } else { w.to_string() } };
    let spaced = spaced.split_whitespace().map(dashed).collect::<Vec<_>>().join(" ");
    let w: Vec<&str> = spaced.split(' ').collect();
    // The letter of the next value, or only whether it is an angle
    let (mut slot, mut angular): (Option<usize>, Option<bool>) = (None, None);
    let mut have: Vec<(Option<usize>, bool, Expr)> = vec![];
    let (mut opposite, mut i): (Option<usize>, usize) = (None, 0);
    let mut facing: Option<Expr> = None;
    while i < w.len() {
        let low = w[i].to_lowercase();
        let next = w.get(i + 1).copied().unwrap_or("");
        let follows = matches!(next, "=" | "is") || next.starts_with(|c: char| c.is_ascii_digit() || c == '.');
        let letter = match w[i] {
            "a" if next == "=" || angular == Some(false) && follows => Some(0),
            "b" | "c" if follows => Some(if w[i] == "b" { 1 } else { 2 }),
            "A" | "B" | "C" if follows || angular == Some(true) => Some(3 + (w[i].as_bytes()[0] - b'A') as usize),
            _ if follows => LETTERS[3..].iter().position(|l| *l == low).map(|k| k + 3),
            _ => None,
        };
        if let Some(k) = letter {
            (slot, angular) = (Some(k), Some(k > 2));
        } else if matches!(&*low, "side" | "sides" | "edges") {
            (slot, angular) = (None, Some(false));
        } else if matches!(&*low, "angle" | "angles" | "included") {
            (slot, angular) = (None, Some(true));
        } else if low == "between" || low == "enclosed" {
            // That is how it is taken anyway
        } else if low == "opposite" {
            opposite = Some(have.len());
        } else if let Some((n, angle, q)) = (1..=3).rev().filter(|n| i + n <= w.len()).find_map(|n| value(&w[i..i + n]).map(|v| (n, v.0, v.1))) {
            let plain = q.is_number() || q.args_of("Quantity").is_none();
            let is = angle || plain && angular == Some(true);
            if angle && slot.is_some_and(|k| k < 3) || !plain && !angle && slot.is_some_and(|k| k > 2) {
                return None;
            }
            let q = if is && plain { deg(q) } else { q };
            // "an angle of 30 degrees opposite the side of 5 cm": that side has been named already, or it is one more
            match (opposite, is) {
                (Some(_), false) => { facing = Some(q.clone()); if !have.iter().any(|h| h.2 == q) { have.push((None, false, q)); } }
                (Some(k), true) => { facing = Some(have.get(k.checked_sub(1)?).filter(|h| !h.1)?.2.clone()); have.push((None, true, q)); }
                _ => have.push((slot, is, q)),
            }
            (slot, opposite) = (None, None);
            i += n;
            continue;
        } else if !FILL.contains(&&*low) && low != "a" {
            return None;
        }
        i += 1;
    }
    if have.len() != 3 || opposite.is_some() {
        return None;
    }
    let mut out: [Option<Expr>; 6] = Default::default();
    let mut loose = vec![];
    for (slot, is, q) in have {
        match slot {
            Some(k) if out[k].is_none() => out[k] = Some(q),
            Some(_) => return None,
            None => loose.push((is, q)),
        }
    }
    let named = out.iter().flatten().count();
    let (mut sides, angles): (Vec<Expr>, Vec<Expr>) = { let (g, s): (Vec<_>, Vec<_>) = loose.into_iter().partition(|x| x.0); (s.into_iter().map(|x| x.1).collect(), g.into_iter().map(|x| x.1).collect()) };
    match (named, sides.len(), angles.len(), facing) {
        (3, ..) => {}
        (0, 1 | 2, 1 | 2, Some(q)) => {
            let first = sides.remove(sides.iter().position(|s| *s == q)?);
            (out[0], out[1], out[3], out[4]) = (Some(first), sides.pop(), angles.first().cloned(), angles.get(1).cloned());
        }
        (_, _, _, Some(_)) => return None,
        (0, 3, 0, _) => sides.into_iter().enumerate().for_each(|(k, s)| out[k] = Some(s)),
        (0, 0, 3, _) => angles.into_iter().enumerate().for_each(|(k, s)| out[k + 3] = Some(s)),
        (0, 2, 1, _) => (out[1], out[0], out[5]) = (sides.pop(), sides.pop(), angles.into_iter().next()),
        (0, 1, 2, _) => { out[2] = sides.pop(); angles.into_iter().enumerate().for_each(|(k, s)| out[k + 3] = Some(s)) }
        // a = 5, b = 7 and an angle of 30 degrees
        (2, 0, 1, _) if out[..3].iter().flatten().count() == 2 => { let k = out[..3].iter().position(Option::is_none)?; out[k + 3] = angles.into_iter().next() }
        _ => return None,
    }
    let v = out.into_iter().enumerate().filter_map(|(k, x)| Some(Expr::call("Rule", vec![Expr::str(LETTERS[k]), x?]))).collect();
    Some(Expr::call("TriangleFrom", vec![Expr::list(v)])).filter(formed)
}
/// A number, a length or an angle, and whether it is the last.
fn value(w: &[&str]) -> Option<(bool, Expr)> {
    let t = w.join(" ").replace("Sqrt", "sqrt");
    if !t.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '(')) && !t.starts_with("sqrt") {
        return None;
    }
    let root = || quod_expr::parse_math(&t).ok().filter(|e| t.contains("sqrt") && !e.any(&mut |x| x.as_sym().is_some_and(|s| !matches!(s.name(), "Sqrt" | "Times" | "Plus" | "Power"))));
    let q = unit::exact(&t).filter(|_| w.len() == 1).or_else(root).or_else(|| unit::read(&t))?;
    if is_angle(&q) { Some((true, q)) } else { is_length(&q).then_some((false, q)) }
}

// ---------- what follows ----------
/// One triangle: sides without their unit, angles in radians, and which of them were given.
struct Solved {
    side: [Expr; 3],
    angle: [Expr; 3],
}
struct Given {
    unit: String,
    known: [bool; 6],
    found: Vec<Solved>,
}
/// The value of a formula with these letters.
fn calc(cx: &mut Cx, f: &str, with: &[(&str, &Expr)]) -> R<Expr> {
    let e = parse(f).expect("a formula of this file");
    cx.value(&e.rebuild_with(&|t| with.iter().find(|w| t.is_sym(w.0)).map(|w| w.1.clone()), &mut |t| t))
}
/// Below 0, 0 or above. A value that cannot be told from 0 is refused and not guessed.
fn sign(cx: &mut Cx, e: &Expr) -> R<i32> {
    let zero = Expr::from(0);
    for (h, s) in [("Greater", 1), ("Less", -1)] {
        if cx.decide(&Expr::call(h, vec![e.clone(), zero.clone()])) == Some(true) {
            return Ok(s);
        }
    }
    if cx.decide(&Expr::call("Equal", vec![e.clone(), zero])) == Some(true) {
        return Ok(0);
    }
    match plot::number(cx, e)? {
        Some(x) if x.abs() > 1e-9 => Ok(if x > 0.0 { 1 } else { -1 }),
        Some(_) => cx.refuse(No::Unsupported, "These measures are so close to a limit that it cannot be told on which side of it they lie"),
        None => cx.refuse(No::Input, "The measures of a triangle have to be numbers"),
    }
}
fn solve(cx: &mut Cx, t: &Expr) -> R<Given> {
    cx.spend(5000)?;
    let Some(v) = rules(t) else { return cx.refuse(No::Input, "Give three measures, as in TriangleFrom[{\"a\" -> 3, \"b\" -> 4, \"c\" -> 5}]") };
    let unit = v.iter().find(|x| x.0 < 3).and_then(|x| x.1.args_of("Quantity")).and_then(|q| q[1].as_str()).unwrap_or("").to_string();
    let mut m: [Option<Expr>; 6] = Default::default();
    for (k, x) in v {
        let x = match (k, x.args_of("Quantity").is_some()) {
            (3.., _) => calc(cx, "Part[ConvertTo[x, \"deg\"], 1] Pi/180", &[("x", &x)])?,
            (_, q) if q == unit.is_empty() => return cx.refuse(No::Input, "Give every length a unit, or none of them"),
            (_, true) => calc(cx, "Part[ConvertTo[x, u], 1]", &[("x", &x), ("u", &Expr::str(&*unit))])?,
            _ => x,
        };
        if k > 2 && (sign(cx, &x)? < 1 || { let left = calc(cx, "Pi - x", &[("x", &x)])?; sign(cx, &left)? < 1 }) {
            return cx.refuse(No::Undefined, "An angle of a triangle lies between 0 and 180 degrees");
        }
        if k < 3 && sign(cx, &x)? < 1 {
            return cx.refuse(No::Undefined, "A side of a triangle has to be longer than 0");
        }
        m[k] = Some(x);
    }
    let known: [bool; 6] = std::array::from_fn(|k| m[k].is_some());
    let get = |k: usize| m[k].clone().unwrap_or(Expr::null());
    let (sides, angles): (Vec<usize>, Vec<usize>) = ((0..3).filter(|k| known[*k]).collect(), (0..3).filter(|k| known[k + 3]).collect());
    let mut found = vec![];
    match (&sides[..], &angles[..]) {
        ([_, _, _], _) => {
            let s = [get(0), get(1), get(2)];
            for k in 0..3 {
                let spare = calc(cx, "a + b - c", &[("a", &s[k]), ("b", &s[(k + 1) % 3]), ("c", &s[(k + 2) % 3])])?;
                if sign(cx, &spare)? < 1 {
                    return cx.refuse(No::Undefined, "No triangle has these sides: any two of them have to be longer together than the third");
                }
            }
            let one = |cx: &mut Cx, k: usize| calc(cx, "ArcCos[(b^2 + c^2 - a^2)/(2 b c)]", &[("a", &s[k]), ("b", &s[(k + 1) % 3]), ("c", &s[(k + 2) % 3])]);
            let angle = [one(cx, 0)?, one(cx, 1)?, one(cx, 2)?];
            found.push(Solved { side: s, angle });
        }
        (&[p, q], &[k]) if k != p && k != q => {
            // The angle lies between them
            let (b, c, t) = (get(p), get(q), get(k + 3));
            let a = calc(cx, "Sqrt[b^2 + c^2 - 2 b c Cos[t]]", &[("b", &b), ("c", &c), ("t", &t)])?;
            let u = calc(cx, "ArcCos[(a^2 + c^2 - b^2)/(2 a c)]", &[("a", &a), ("b", &b), ("c", &c)])?;
            let w = calc(cx, "Pi - t - u", &[("t", &t), ("u", &u)])?;
            found.push(placed([(k, a, t), (p, b, u), (q, c, w)]));
        }
        (&[p, q], &[k]) => {
            // It lies opposite to one of them: the third side solves a quadratic equation, so there are up to two triangles
            let j = if k == p { q } else { p };
            let (a, b, t) = (get(k), get(j), get(k + 3));
            let square = calc(cx, "a^2 - b^2 Sin[t]^2", &[("a", &a), ("b", &b), ("t", &t)])?;
            // With a = b the second one is 0 long
            let roots: &[&str] = match sign(cx, &square)? { 1 if a == b => &["2 b Cos[t]"], 1 => &["b Cos[t] + Sqrt[d]", "b Cos[t] - Sqrt[d]"], 0 => &["b Cos[t]"], _ => &[] };
            for r in roots {
                let c = calc(cx, r, &[("b", &b), ("t", &t), ("d", &square)])?;
                if sign(cx, &c)? < 1 {
                    continue;
                }
                let u = calc(cx, "ArcCos[(a^2 + c^2 - b^2)/(2 a c)]", &[("a", &a), ("b", &b), ("c", &c)])?;
                let w = calc(cx, "Pi - t - u", &[("t", &t), ("u", &u)])?;
                found.push(placed([(k, a.clone(), t.clone()), (j, b.clone(), u), (3 - k - j, c, w)]));
            }
            if found.is_empty() {
                return cx.refuse(No::Undefined, "No triangle has these measures: the side opposite the angle is too short");
            }
        }
        (&[k], &[p, q]) => {
            let l = 3 - p - q;
            let third = calc(cx, "Pi - x - y", &[("x", &get(p + 3)), ("y", &get(q + 3))])?;
            if sign(cx, &third)? < 1 {
                return cx.refuse(No::Undefined, "There is no such triangle: these two angles make 180 degrees or more, and all three together have exactly 180");
            }
            let all: [Expr; 3] = std::array::from_fn(|j| if j == l { third.clone() } else { get(j + 3) });
            let mut side = [Expr::null(), Expr::null(), Expr::null()];
            for j in 0..3 {
                side[j] = if j == k { get(k) } else { calc(cx, "a Sin[u]/Sin[t]", &[("a", &get(k)), ("u", &all[j]), ("t", &all[k])])? };
            }
            found.push(Solved { side, angle: all });
        }
        (_, &[_, _, _]) if { let over = calc(cx, "x + y + z - Pi", &[("x", &get(3)), ("y", &get(4)), ("z", &get(5))])?; sign(cx, &over)? != 0 } => {
            let sum = calc(cx, "180 (x + y + z)/Pi", &[("x", &get(3)), ("y", &get(4)), ("z", &get(5))])?;
            return cx.refuse(No::Undefined, say!("There is no such triangle: these angles together have {sum} degrees, and in a triangle it is always 180", sum));
        }
        _ => return cx.refuse(No::Unsupported, "Three angles settle the shape of a triangle and not its size. Give at least one side"),
    }
    Ok(Given { unit, known, found })
}
fn placed(v: [(usize, Expr, Expr); 3]) -> Solved {
    let mut s = Solved { side: [Expr::null(), Expr::null(), Expr::null()], angle: [Expr::null(), Expr::null(), Expr::null()] };
    for (k, side, angle) in v {
        (s.side[k], s.angle[k]) = (side, angle);
    }
    s
}
impl Given {
    fn sized(&self, x: Expr, dim: i32) -> Expr {
        match (self.unit.is_empty(), dim) { (true, _) => x, (_, 1) => unit::quantity(x, &self.unit), (_, n) => unit::quantity(x, &format!("{}^{n}", self.unit)) }
    }
    fn area(&self, cx: &mut Cx, t: &Solved) -> R<Expr> {
        let [a, b, c] = &t.side;
        // By an angle that was given, or by the three sides, which keeps roots where the sides are whole numbers
        match (0..3).find(|k| self.known[k + 3]) {
            Some(k) => calc(cx, "b c Sin[t]/2", &[("b", &t.side[(k + 1) % 3]), ("c", &t.side[(k + 2) % 3]), ("t", &t.angle[k])]),
            None => calc(cx, "Sqrt[(a + b + c) (b + c - a) (a + c - b) (a + b - c)/16]", &[("a", a), ("b", b), ("c", c)]),
        }
    }
    /// One of [`PARTS`] as pairs of name and value.
    fn part(&self, cx: &mut Cx, t: &Solved, what: &str) -> R<Vec<(String, Expr)>> {
        let [a, b, c] = &t.side;
        let one = |name: &str, v: Expr| Ok(vec![(name.to_string(), v)]);
        match what {
            "sides" => Ok((0..3).filter(|k| !self.known[*k]).map(|k| (format!("side {}", LETTERS[k]), self.sized(t.side[k].clone(), 1))).collect()),
            "angles" => {
                let mut v = vec![];
                for k in (0..3).filter(|k| !self.known[k + 3]) {
                    v.push((format!("angle {}", LETTERS[k + 3]), deg(calc(cx, "180 x/Pi", &[("x", &t.angle[k])])?)));
                }
                Ok(v)
            }
            "area" => { let v = self.area(cx, t)?; one("area", self.sized(v, 2)) }
            "perimeter" => { let v = calc(cx, "a + b + c", &[("a", a), ("b", b), ("c", c)])?; one("perimeter", self.sized(v, 1)) }
            "inradius" => { let s = self.area(cx, t)?; let v = calc(cx, "2 s/(a + b + c)", &[("a", a), ("b", b), ("c", c), ("s", &s)])?; one("radius of the inscribed circle", self.sized(v, 1)) }
            "circumradius" => { let s = self.area(cx, t)?; let v = calc(cx, "a b c/(4 s)", &[("a", a), ("b", b), ("c", c), ("s", &s)])?; one("radius of the circle through the corners", self.sized(v, 1)) }
            "heights" => {
                let s = self.area(cx, t)?;
                let mut v = vec![];
                for k in 0..3 {
                    let h = calc(cx, "2 s/a", &[("a", &t.side[k]), ("s", &s)])?;
                    v.push((format!("height on {}", LETTERS[k]), self.sized(h, 1)));
                }
                Ok(v)
            }
            "medians" => {
                let mut v = vec![];
                for k in 0..3 {
                    let m = calc(cx, "Sqrt[2 b^2 + 2 c^2 - a^2]/2", &[("a", &t.side[k]), ("b", &t.side[(k + 1) % 3]), ("c", &t.side[(k + 2) % 3])])?;
                    v.push((format!("median to {}", LETTERS[k]), self.sized(m, 1)));
                }
                Ok(v)
            }
            _ => { let v = self.kind(cx, t)?; one("kind", Expr::str(v)) }
        }
    }
    fn kind(&self, cx: &mut Cx, t: &Solved) -> R<String> {
        let mut widest = 1;
        let mut equal = 0;
        for k in 0..3 {
            let (a, b, c) = (&t.side[k], &t.side[(k + 1) % 3], &t.side[(k + 2) % 3]);
            let gap = if self.known[k + 3] { calc(cx, "Pi/2 - t", &[("t", &t.angle[k])])? } else { calc(cx, "b^2 + c^2 - a^2", &[("a", a), ("b", b), ("c", c)])? };
            widest = widest.min(sign(cx, &gap)?);
            let gap = calc(cx, "b - c", &[("b", b), ("c", c)])?;
            equal += (sign(cx, &gap)? == 0) as usize;
        }
        Ok(format!("{}, {}", ["obtuse-angled", "right-angled", "acute-angled"][(widest + 1) as usize], ["with three different sides", "isosceles", "isosceles", "equilateral"][equal]))
    }
    /// Which convention was used, if the text may have meant another.
    fn say(&self, cx: &mut Cx) {
        let s: Vec<usize> = (0..6).filter(|k| self.known[*k]).collect();
        if s == [0, 1, 5] {
            cx.note("The angle gamma lies between the sides a and b. If yours lies opposite the first side, write a = 5, b = 7, A = 30 with your numbers");
        } else if s == [2, 3, 4] {
            cx.note("The side c lies between the angles alpha and beta. If yours lies opposite the first angle, write a = 5, A = 30, B = 70 with your numbers");
        } else {
            cx.note("The angle alpha lies opposite the side a, beta opposite b, gamma opposite c");
        }
        if self.found.len() > 1 {
            cx.note("Two triangles have these measures, because the angle lies opposite the shorter of the two sides. Both are given");
        }
    }
}
fn listed(v: Vec<(String, Expr)>) -> Expr {
    Expr::list(v.into_iter().map(|(n, x)| Expr::call("Rule", vec![Expr::str(n), x])).collect())
}
/// `SolveTriangle[t]`: everything that was not given.
pub fn all(cx: &mut Cx, a: &[Expr]) -> R {
    let g = solve(cx, &a[0])?;
    g.say(cx);
    let mut out = vec![];
    for (k, t) in g.found.iter().enumerate() {
        let of = if g.found.len() > 1 { ["first: ", "second: "][k] } else { "" };
        for what in ["sides", "angles", "area", "perimeter", "inradius", "circumradius"] {
            out.extend(g.part(cx, t, what)?.into_iter().map(|(n, v)| (format!("{of}{n}"), v)));
        }
    }
    Ok(Out::Done(listed(out)))
}
/// `TriangleMeasure[t, "area"]`: a value, or several with their names. For two triangles a list of both.
pub fn measure(cx: &mut Cx, a: &[Expr]) -> R {
    let (g, what) = (solve(cx, &a[0])?, a[1].as_str().unwrap_or(""));
    let mut out = vec![];
    for t in &g.found {
        let mut v = g.part(cx, t, what)?;
        if v.is_empty() {
            return cx.refuse(No::Input, say!("The {what} of this triangle are given already", what));
        }
        out.push(if v.len() == 1 { v.remove(0).1 } else { listed(v) });
    }
    g.say(cx);
    Ok(Out::Done(if out.len() == 1 { out.remove(0) } else { Expr::list(out) }))
}
/// `TrianglePlot[t]`, with the corner C to be pulled. Two triangles share the angle and one side.
pub fn draw(cx: &mut Cx, a: &[Expr]) -> R {
    let g = solve(cx, &a[0])?;
    let side = |t: &Solved| t.side.clone().map(|s| g.sized(s, 1));
    if let [t] = &g.found[..] {
        let v = side(t).into_iter().chain([a[1].clone()]).collect::<Vec<_>>();
        let change = |v: [Expr; 3]| vec![("#", Expr::call("TriangleFrom", vec![listed(LETTERS.iter().map(|n| n.to_string()).zip(v).collect())]))];
        return plot::three(cx, &v, "SolveTriangle", &change);
    }
    let k = (0..3).find(|k| g.known[k + 3]).unwrap_or(0);
    let j = (0..3).find(|j| g.known[*j] && *j != k).unwrap_or(1);
    let l = 3 - k - j;
    let s = plot::sides(cx, &[side(&g.found[0])[j].clone(), side(&g.found[0])[l].clone(), side(&g.found[1])[l].clone(), side(&g.found[0])[k].clone(), a[1].clone()], 0.0)?;
    let t = plot::number(cx, &g.found[0].angle[k])?.unwrap_or(0.5);
    let (b, f, top) = (s.size[0], if a[1].is_int(0) { plot::snug(s.size.iter().copied().fold(0.0, f64::max)) } else { s.frame }, [s.size[0] * t.cos(), s.size[0] * t.sin()]);
    let mut p = Picture::new([-0.15 * f, 1.1 * f], [-0.15 * f, (1.15 * s.size[0] * t.sin()).max(0.3 * f)]).area([[0.0, 0.0], [s.size[1], 0.0], top], "faint").line([[0.0, 0.0], [s.size[1], 0.0], top, [0.0, 0.0]], "series1", 2.0).line([[s.size[2], 0.0], top], "series2", 2.0);
    p = p.text([b * t.cos() / 2.0 - 0.03 * f, b * t.sin() / 2.0], s.text(b), "ink", -1).text([0.16 * f, 0.02 * f], format!("{:.1}°", t.to_degrees()), "ink", 0);
    for (x, colour) in [(s.size[1], "series1"), (s.size[2], "series2")] {
        p = p.text([(x + top[0]) / 2.0 + 0.02 * f, top[1] / 2.0], s.text(s.size[3]), "ink", 1).text([x, -0.07 * f], s.text(x), colour, 0);
    }
    Ok(Out::Done(p.say(say!("Two triangles with the same angle of {t} degrees, the same side {b} next to it and the same side {a} opposite to it", t = format!("{:.1}", t.to_degrees()), b = s.text(b), a = s.text(s.size[3]))).done()))
}
/// The third angle from two.
pub fn third(cx: &mut Cx, a: &[Expr]) -> R {
    let x = calc(cx, "180 - Part[ConvertTo[a, \"deg\"], 1] - Part[ConvertTo[b, \"deg\"], 1]", &[("a", &a[0]), ("b", &a[1])])?;
    for v in [&a[0], &a[1]] {
        let v = calc(cx, "Part[ConvertTo[a, \"deg\"], 1]", &[("a", v)])?;
        if sign(cx, &v)? < 1 {
            return cx.refuse(No::Undefined, "An angle of a triangle is more than 0 degrees");
        }
    }
    if sign(cx, &x)? < 1 { cx.refuse(No::Undefined, "There is no such triangle: these two angles make 180 degrees or more, and all three together have exactly 180") } else { Ok(Out::Done(deg(x))) }
}
/// Do three lengths close to a triangle, and is one of its angles a right one?
fn lengths(cx: &mut Cx, a: &[Expr]) -> R<Vec<Expr>> {
    let g = if a[..3].iter().all(|x| x.args_of("Quantity").is_some()) { a[..3].iter().map(|x| calc(cx, "Part[ConvertTo[x, \"m\"], 1]", &[("x", x)])).collect::<R<Vec<_>>>()? } else { a[..3].to_vec() };
    if g.iter().any(|x| x.args_of("Quantity").is_some()) {
        return cx.refuse(No::Input, "Give every length a unit, or none of them");
    }
    for x in &g {
        if sign(cx, x)? < 1 {
            return cx.refuse(No::Input, "A side of a triangle has to be longer than 0");
        }
    }
    Ok(g)
}
pub fn closes(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lengths(cx, a)?;
    let mut ok = true;
    for k in 0..3 {
        let spare = calc(cx, "a + b - c", &[("a", &g[k]), ("b", &g[(k + 1) % 3]), ("c", &g[(k + 2) % 3])])?;
        ok &= sign(cx, &spare)? > 0;
    }
    cx.note("Three lengths make a triangle exactly when the two shorter ones are longer together than the longest");
    Ok(Out::Done(Expr::bool(ok)))
}
pub fn right(cx: &mut Cx, a: &[Expr]) -> R {
    let g = lengths(cx, a)?;
    let mut ok = false;
    for k in 0..3 {
        let gap = calc(cx, "a^2 + b^2 - c^2", &[("a", &g[k]), ("b", &g[(k + 1) % 3]), ("c", &g[(k + 2) % 3])])?;
        ok |= sign(cx, &gap)? == 0;
    }
    cx.note("There is a right angle exactly when the squares of the two shorter sides add up to the square of the longest");
    Ok(Out::Done(Expr::bool(ok)))
}
