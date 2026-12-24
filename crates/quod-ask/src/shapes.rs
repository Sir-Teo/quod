//! Plane shapes, solids and triangles. A shape is a list of equations between its measures; whatever is given is put in
//! and the equations are used one after another until the measure that was asked for is known.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use quod_engine::arith::{canon, i, subst};
use quod_engine::{numeric, solve};
use quod_expr::Expr;

struct Shape {
    names: &'static [&'static str],
    /// symbol, the words for it, dimension: 0 angle or number, 1 length, 2 area, 3 volume
    vars: &'static [(&'static str, &'static str, u32)],
    /// left side is a single symbol or a square; the order is the order of use
    eqs: &'static [(&'static str, &'static str)],
    /// values without a name are for these, in this order
    order: &'static str,
}
const S: &[Shape] = &[
    Shape { names: &["circle", "disk", "disc"], vars: &[("r", "radius|r", 1), ("d", "diameter|d", 1), ("C", "circumference|perimeter", 1), ("A", "area|surface area", 2)], eqs: &[("d", "2 r"), ("C", "2 Pi r"), ("A", "Pi r^2")], order: "r" },
    Shape { names: &["semicircle", "semi-circle", "half circle"], vars: &[("r", "radius|r", 1), ("d", "diameter|d", 1), ("P", "perimeter", 1), ("A", "area", 2)], eqs: &[("d", "2 r"), ("P", "Pi r + 2 r"), ("A", "Pi r^2/2")], order: "r" },
    Shape { names: &["sector of a circle", "circular sector", "circle sector", "sector", "arc of a circle", "circular arc", "arc"], vars: &[("r", "radius|r", 1), ("t", "central angle|angle|theta", 0), ("L", "arc length|length|arc", 1), ("P", "perimeter", 1), ("c", "chord length|chord", 1), ("A", "area", 2)], eqs: &[("L", "r t"), ("A", "r^2 t/2"), ("P", "2 r + r t"), ("c", "2 r Sin[t/2]")], order: "rt" },
    Shape { names: &["annulus", "ring"], vars: &[("R", "outer radius|larger radius|R", 1), ("r", "inner radius|smaller radius|r", 1), ("A", "area", 2), ("P", "perimeter", 1)], eqs: &[("A", "Pi (R^2 - r^2)"), ("P", "2 Pi (R + r)")], order: "Rr" },
    Shape { names: &["ellipse"], vars: &[("a", "semi-major axis|semimajor axis|semi-axes|semi axes|semiaxes|a", 1), ("b", "semi-minor axis|semiminor axis|b", 1), ("M", "major axis|axes", 1), ("m", "minor axis", 1), ("A", "area", 2)], eqs: &[("M", "2 a"), ("m", "2 b"), ("A", "Pi a b")], order: "ab" },
    Shape { names: &["square"], vars: &[("s", "side length|sides|side|length|s", 1), ("d", "diagonal|d", 1), ("P", "perimeter", 1), ("A", "area", 2)], eqs: &[("P", "4 s"), ("A", "s^2"), ("d", "Sqrt[2] s")], order: "s" },
    Shape { names: &["rectangle", "rectangular field", "rectangular room"], vars: &[("l", "length|sides|l", 1), ("w", "width|breadth|height|w", 1), ("d", "diagonal|d", 1), ("P", "perimeter", 1), ("A", "area", 2)], eqs: &[("A", "l w"), ("P", "2 (l + w)"), ("d^2", "l^2 + w^2")], order: "lw" },
    Shape { names: &["equilateral triangle"], vars: &[("s", "side length|sides|side|s", 1), ("h", "height|altitude|h", 1), ("P", "perimeter", 1), ("A", "area", 2)], eqs: &[("P", "3 s"), ("h", "Sqrt[3]/2 s"), ("A", "Sqrt[3]/4 s^2")], order: "s" },
    Shape { names: &["right triangle", "right-angled triangle", "right angled triangle", "right angle triangle"], vars: &[("a", "shorter leg|one leg|legs|leg|base|sides|a", 1), ("b", "longer leg|other leg|height|b", 1), ("c", "hypotenuse|c", 1), ("P", "perimeter", 1), ("A", "area", 2)], eqs: &[("c^2", "a^2 + b^2"), ("A", "a b/2"), ("P", "a + b + c")], order: "ab" },
    Shape { names: &["parallelogram"], vars: &[("b", "base|b", 1), ("h", "height|altitude|h", 1), ("a", "side", 1), ("P", "perimeter", 1), ("A", "area", 2)], eqs: &[("A", "b h"), ("P", "2 (a + b)")], order: "bh" },
    Shape { names: &["trapezoid", "trapezium"], vars: &[("a", "parallel sides|bases|base 1|top|sides|a", 1), ("b", "base 2|bottom|b", 1), ("h", "height|altitude|h", 1), ("A", "area", 2)], eqs: &[("A", "(a + b)/2 h")], order: "abh" },
    Shape { names: &["rhombus"], vars: &[("p", "diagonals|diagonal|p", 1), ("q", "other diagonal|q", 1), ("s", "side length|sides|side", 1), ("P", "perimeter", 1), ("A", "area", 2)], eqs: &[("A", "p q/2"), ("s^2", "(p/2)^2 + (q/2)^2"), ("P", "4 s")], order: "pq" },
    Shape { names: &["kite"], vars: &[("p", "diagonals|diagonal|p", 1), ("q", "other diagonal|q", 1), ("A", "area", 2)], eqs: &[("A", "p q/2")], order: "pq" },
    Shape { names: &["cube"], vars: &[("s", "side length|edge length|edges|edge|sides|side|s", 1), ("D", "space diagonal|diagonal", 1), ("S", "total surface area|surface area|surface|area", 2), ("V", "volume", 3)], eqs: &[("V", "s^3"), ("S", "6 s^2"), ("D", "Sqrt[3] s")], order: "s" },
    Shape { names: &["cuboid", "rectangular prism", "rectangular box", "box", "rectangular solid"], vars: &[("l", "length|sides|dimensions|edges|l", 1), ("w", "width|breadth|depth|w", 1), ("h", "height|h", 1), ("D", "space diagonal|diagonal", 1), ("S", "total surface area|surface area|surface", 2), ("V", "volume", 3)], eqs: &[("V", "l w h"), ("S", "2 (l w + l h + w h)"), ("D^2", "l^2 + w^2 + h^2")], order: "lwh" },
    Shape { names: &["sphere", "ball"], vars: &[("r", "radius|r", 1), ("d", "diameter|d", 1), ("S", "surface area|surface|area", 2), ("V", "volume", 3)], eqs: &[("d", "2 r"), ("V", "4/3 Pi r^3"), ("S", "4 Pi r^2")], order: "r" },
    Shape { names: &["hemisphere"], vars: &[("r", "radius|r", 1), ("d", "diameter|d", 1), ("K", "curved surface area|curved surface", 2), ("S", "total surface area|surface area|surface", 2), ("V", "volume", 3)], eqs: &[("d", "2 r"), ("V", "2/3 Pi r^3"), ("K", "2 Pi r^2"), ("S", "3 Pi r^2")], order: "r" },
    Shape { names: &["cylinder"], vars: &[("r", "radius|r", 1), ("d", "diameter|d", 1), ("h", "height|length|h", 1), ("K", "curved surface area|lateral surface area|lateral area", 2), ("S", "total surface area|surface area|surface", 2), ("V", "volume", 3)], eqs: &[("d", "2 r"), ("V", "Pi r^2 h"), ("K", "2 Pi r h"), ("S", "2 Pi r h + 2 Pi r^2")], order: "rh" },
    Shape { names: &["cone"], vars: &[("r", "radius|r", 1), ("d", "diameter|d", 1), ("h", "height|h", 1), ("l", "slant height|slant|l", 1), ("K", "curved surface area|lateral surface area|lateral area", 2), ("S", "total surface area|surface area|surface", 2), ("V", "volume", 3)], eqs: &[("d", "2 r"), ("l^2", "r^2 + h^2"), ("V", "1/3 Pi r^2 h"), ("K", "Pi r l"), ("S", "Pi r l + Pi r^2")], order: "rh" },
    Shape { names: &["frustum", "truncated cone"], vars: &[("R", "larger radius|bottom radius|radii|R", 1), ("r", "smaller radius|top radius|r", 1), ("h", "height|h", 1), ("V", "volume", 3)], eqs: &[("V", "1/3 Pi h (R^2 + R r + r^2)")], order: "Rrh" },
    Shape { names: &["square pyramid", "square-based pyramid", "pyramid with a square base"], vars: &[("s", "base side|base length|base edge|side length|side|base|s", 1), ("h", "height|h", 1), ("l", "slant height|slant", 1), ("S", "total surface area|surface area|surface", 2), ("V", "volume", 3)], eqs: &[("V", "1/3 s^2 h"), ("l^2", "h^2 + (s/2)^2"), ("S", "s^2 + 2 s l")], order: "sh" },
    Shape { names: &["pyramid"], vars: &[("B", "base area|area of the base", 2), ("h", "height|h", 1), ("V", "volume", 3)], eqs: &[("V", "1/3 B h")], order: "Bh" },
    Shape { names: &["prism", "triangular prism"], vars: &[("B", "base area|area of the base|cross section", 2), ("h", "height|length|h", 1), ("V", "volume", 3)], eqs: &[("V", "B h")], order: "Bh" },
    Shape { names: &["regular tetrahedron", "tetrahedron"], vars: &[("s", "side length|edge length|edges|edge|sides|side|s", 1), ("h", "height", 1), ("S", "surface area|surface", 2), ("V", "volume", 3)], eqs: &[("V", "s^3/(6 Sqrt[2])"), ("S", "Sqrt[3] s^2"), ("h", "Sqrt[2/3] s")], order: "s" },
    Shape { names: &["regular octahedron", "octahedron"], vars: &[("s", "side length|edge length|edges|edge|sides|side|s", 1), ("S", "surface area|surface", 2), ("V", "volume", 3)], eqs: &[("V", "Sqrt[2]/3 s^3"), ("S", "2 Sqrt[3] s^2")], order: "s" },
    Shape { names: &["torus", "donut", "doughnut"], vars: &[("R", "major radius|radii|R", 1), ("r", "minor radius|r", 1), ("S", "surface area|surface", 2), ("V", "volume", 3)], eqs: &[("V", "2 Pi^2 R r^2"), ("S", "4 Pi^2 R r")], order: "Rr" },
    // The number of sides n is put in by name
    Shape { names: &["regular polygon", "polygon"], vars: &[("n", "number of sides", 0), ("s", "side length|side|s", 1), ("P", "perimeter", 1), ("A", "area", 2), ("a", "apothem|inradius", 1), ("R", "circumradius", 1), ("w", "each interior angle|interior angle|interior angles|internal angle|angle", 0), ("e", "exterior angle|external angle", 0), ("T", "sum of interior angles|sum of the interior angles|angle sum|sum of angles|sum of the angles", 0), ("D", "number of diagonals|diagonals", 0)], eqs: &[("P", "n s"), ("A", "n s^2/(4 Tan[Pi/n])"), ("a", "s/(2 Tan[Pi/n])"), ("R", "s/(2 Sin[Pi/n])"), ("w", "(n - 2) Pi/n"), ("e", "2 Pi/n"), ("T", "(n - 2) Pi"), ("D", "n (n - 3)/2")], order: "s" },
];
const SIDES: &[(&str, i64)] = &[("triangle", 3), ("quadrilateral", 4), ("pentagon", 5), ("hexagon", 6), ("heptagon", 7), ("octagon", 8), ("nonagon", 9), ("decagon", 10), ("hendecagon", 11), ("dodecagon", 12), ("icosagon", 20)];

// ---------- reading ----------
#[derive(Clone, Debug)]
enum Token {
    /// index into the words of a shape
    Name(usize),
    Value(Length),
    Angle(Expr),
}
const FILL: &[&str] = &["with", "whose", "having", "has", "of", "and", "is", "are", "a", "an", "the", "equal", "to", "=", "that", "by", "given", "if", "its", "where", "when", "*", "×", "x", "each", "long", "measuring", "both", ","];
/// The part after the shape, as names and values. None if a word is left over.
fn tokens(t: &str, names: &[(&'static str, u32)]) -> Option<Vec<Token>> {
    // Brackets hold together, commas and equals signs stand alone
    let mut u = String::new();
    let mut depth = 0;
    for c in t.replace('°', " degrees").chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        match c {
            ' ' if depth > 0 => {}
            ',' | '=' | ';' if depth == 0 => u += &format!(" {} ", if c == '=' { '=' } else { ',' }),
            c => u.push(c),
        }
    }
    let w: Vec<&str> = u.split_whitespace().collect();
    let mut out: Vec<Token> = vec![];
    let mut k = 0;
    'next: while k < w.len() {
        // The longest name wins: slant height before height
        let mut best: Option<(usize, usize)> = None;
        for (j, (n, _)) in names.iter().enumerate() {
            for alt in n.split('|') {
                let p: Vec<&str> = alt.split(' ').collect();
                let fits = p.len() <= w.len() - k && p.iter().zip(&w[k..]).all(|(a, b)| if a.len() == 1 { a == b } else { a.eq_ignore_ascii_case(b.trim_end_matches(':')) });
                if fits && best.is_none_or(|b| p.len() > b.1) {
                    best = Some((j, p.len()));
                }
            }
        }
        if let Some((j, n)) = best {
            // "a" is a side only when a value follows
            if n > 1 || w[k] != "a" || matches!(w.get(k + 1), Some(&"=")) {
                out.push(Token::Name(j));
                k += n;
                continue;
            }
        }
        for n in (1..=(w.len() - k).min(3)).rev() {
            let p = &w[k..k + n];
            if p.contains(&",") || p.contains(&"=") || !p[0].starts_with(|c: char| c.is_ascii_digit() || matches!(c, '(' | '.' | '-')) && !matches!(p[0], "sqrt" | "pi") && !p[0].starts_with("sqrt(") || p[1..].iter().any(|t| t.starts_with(|c: char| c.is_ascii_digit()) && p[0] != "sqrt") {
                continue;
            }
            let s = p.join(" ");
            if ["degrees", "degree", "deg", "radians", "rad"].iter().any(|u| s.ends_with(u)) {
                if let Some(a) = angle(&s) {
                    out.push(Token::Angle(a));
                    k += n;
                    continue 'next;
                }
            }
            if n > 1 && FILL.contains(&p[n - 1]) || n > 1 && names.iter().any(|m| m.0.split('|').any(|a| a.split(' ').next() == Some(p[n - 1]))) {
                continue;
            }
            // Square units measure areas; the figure is what counts
            let s = s.replace("square ", "").replace("cubic ", "").replace(['²', '³'], "").replace("^2", "").replace("^3", "");
            if let Some(l) = length(&s) {
                out.push(Token::Value(l));
                k += n;
                continue 'next;
            }
        }
        if !FILL.contains(&w[k]) {
            return None;
        }
        k += 1;
    }
    Some(out)
}
/// Names with their values, and values without a name. "radius 3 height 5" and "3 cm radius" both work.
fn pairs(t: Vec<Token>) -> Option<(Vec<(usize, Token)>, Vec<Token>)> {
    let mut named: Vec<(usize, Token)> = vec![];
    let mut bare = vec![];
    let name_first = matches!(t.first(), Some(Token::Name(_)));
    let mut open: Option<usize> = None;
    let mut fresh = false;
    for x in t {
        match x {
            Token::Name(n) if name_first || bare.is_empty() => {
                if fresh {
                    return None;
                }
                (open, fresh) = (Some(n), true);
            }
            Token::Name(n) => named.push((n, bare.pop()?)),
            v => match open {
                Some(n) => {
                    named.push((n, v));
                    fresh = false;
                }
                None => bare.push(v),
            },
        }
    }
    (!fresh).then_some((named, bare))
}
struct Asked<'a> {
    want: Option<&'a str>,
    rest: String,
}
/// Cut the question into what is wanted and the shape with its measures.
fn questions(t: &str) -> Vec<Asked<'_>> {
    let mut out = vec![];
    for p in ["(what|find|calculate|work|give) (is|are) (out) (the) * of|for|in (a|an|the) *", "(what|find|calculate) (is|are) (the) * (a|an) *", "how big is (the) * of (a|an|the) *"] {
        for c in fits(t, p) {
            out.push(Asked { want: Some(c[0]), rest: c[1].into() });
        }
    }
    for c in fits(t, "(solve|a|an|the) *") {
        out.push(Asked { want: None, rest: c[0].into() });
    }
    out
}

// ---------- solving ----------
fn formula(t: &str) -> Expr {
    quod_expr::parse(t).unwrap_or_else(|_| Expr::null())
}
/// Use the equations until `want` is known, with the working. All measures are positive.
fn work_out(eqs: &[(Expr, Expr)], known: &mut Vec<(Expr, Expr)>, want: Option<&Expr>) -> Vec<Step> {
    let mut steps = vec![];
    loop {
        if want.is_some_and(|w| known.iter().any(|k| k.0 == *w)) {
            return steps;
        }
        let mut found = None;
        // The equation for the measure itself comes first, then any with one unknown
        let mut order: Vec<&(Expr, Expr)> = eqs.iter().collect();
        order.sort_by_key(|q| want.is_some_and(|w| q.0.base_exp().0 != *w));
        for (l, r) in order {
            let q = equals(l, r);
            let free: Vec<Expr> = q.variables().into_iter().filter(|v| !known.iter().any(|k| k.0 == *v)).collect();
            let [x] = &free[..] else { continue };
            let put = known.iter().fold(q.clone(), |q, (n, v)| subst(&q, n, v));
            let v = if l == x {
                Some(neat(&put.args()[1]))
            } else {
                solve::exactly(&put, x).filter(|s| s.complete).and_then(|s| {
                    let mut v: Vec<Expr> = s.roots.iter().map(neat).filter(is_positive).collect();
                    v.dedup();
                    if v.len() == 1 { v.pop() } else { None }
                })
            };
            if let Some(v) = v.filter(is_positive) {
                found = Some((x.clone(), v, q));
                break;
            }
        }
        let Some((x, v, q)) = found else { return steps };
        steps.push(Step { steps: vec![], ..Step::new(format!("Use ⟦{}⟧", q), equals(&x, &v)) });
        known.push((x, v));
    }
}
fn shown(v: &Expr, unit: &str, dim: u32) -> String {
    format!("{v} {}", unit_power(unit, dim)).trim().into()
}
/// Angles are shown in degrees.
fn is_angle(shape: &Shape, sym: &str) -> bool {
    matches!((shape.names[0], sym), ("regular polygon", "w" | "e" | "T") | ("sector of a circle", "t"))
}
fn shape(t: &str) -> Option<Result<Found, String>> {
    let only_formula = fits(t, "(what) (is) (the) formula for|of (the) *").into_iter().next().or_else(|| fits(t, "* formula").into_iter().next()).map(|c| c[0].to_string());
    let text = only_formula.as_deref().unwrap_or(t);
    let mut why = None;
    for q in questions(text) {
        // "of a circle" may leave its article behind
        let rest = q.rest.trim();
        let mut polygon = None;
        let mut hit: Option<(&Shape, &str)> = None;
        let lo = rest.to_lowercase();
        let starts = |n: &str| lo.strip_prefix(n).is_some_and(|r| r.is_empty() || r.starts_with([' ', ',']));
        for s in S {
            for n in s.names {
                if starts(n) && hit.is_none_or(|h| h.1.len() < n.len()) {
                    hit = Some((s, &rest[..n.len()]));
                }
            }
        }
        for (n, k) in SIDES {
            for w in [format!("regular {n}"), n.to_string()] {
                if starts(&w) && *k > if w.starts_with("regular") { 2 } else { 4 } || *n == "triangle" && w == *n && starts(n) && q.want.is_some_and(|w| w.contains("interior angles") || w.contains("sum of")) {
                    polygon = Some(*k);
                    hit = S.last().map(|s| (s, &rest[..w.len()]));
                }
            }
        }
        // rectangle 3 by 4, and "3 by 4 rectangle"
        let (s, name, body) = match hit {
            Some((s, n)) => (s, n, rest[n.len()..].to_string()),
            None => match S.iter().flat_map(|s| s.names.iter().map(move |n| (s, *n))).filter(|(_, n)| lo.ends_with(&format!(" {n}")) && lo.starts_with(|c: char| c.is_ascii_digit())).max_by_key(|x| x.1.len()) {
                Some((s, n)) => (s, &rest[rest.len() - n.len()..], rest[..rest.len() - n.len()].to_string()),
                None => continue,
            },
        };
        let an = with_article(name);
        let mut names: Vec<(&'static str, u32)> = s.vars.iter().map(|v| (v.1, v.2)).collect();
        if s.names[0] == "regular polygon" && polygon.is_none() {
            // "with 7 sides of length 3"
            names[0].0 = "number of sides|sides";
        }
        let want = match q.want {
            Some(w) => {
                let w = w.trim().trim_start_matches("the ").to_lowercase();
                match s.vars.iter().find(|v| v.1.split('|').any(|a| a.len() > 1 && a == w)) {
                    Some(v) => Some(v),
                    None => continue,
                }
            }
            None => None,
        };
        let Some((named, bare)) = tokens(&body, &names).and_then(pairs) else { continue };
        // Put the values in place
        let mut given: Vec<(&'static str, Token)> = vec![];
        let mut free = s.order.chars().filter_map(|c| s.vars.iter().find(|v| v.0.starts_with(c)));
        let mut fine = true;
        for (n, v) in named {
            let mut slot = s.vars[n].0;
            // "legs 3 and 4": the second value goes to the next place
            while given.iter().any(|g| g.0 == slot) {
                let at = s.order.find(slot).and_then(|k| s.order[k + slot.len()..].chars().next());
                match at.and_then(|c| s.vars.iter().find(|v| v.0.starts_with(c))) {
                    Some(v) => slot = v.0,
                    None => {
                        fine = false;
                        break;
                    }
                }
            }
            given.push((slot, v));
        }
        for v in bare {
            match free.by_ref().find(|f| !given.iter().any(|g| g.0 == f.0)) {
                Some(f) => given.push((f.0, v)),
                None => fine = false,
            }
        }
        if !fine {
            continue;
        }
        let eqs: Vec<(Expr, Expr)> = s.eqs.iter().map(|e| (formula(e.0), formula(e.1))).collect();
        if given.is_empty() && polygon.is_none() || only_formula.is_some() {
            // Nothing was given: the formula itself
            let Some(w) = want else { continue };
            let Some((l, r)) = s.eqs.iter().find(|e| e.0.trim_end_matches("^2") == w.0).map(|e| (formula(e.0), formula(e.1))) else { continue };
            let letters = s.vars.iter().filter(|v| equals(&l, &r).contains(&Expr::sym(v.0))).map(|v| format!("{} is the {}", v.0, v.1.split('|').next().unwrap_or(""))).collect::<Vec<_>>().join(", ");
            let e = equals(&l, &r);
            return Some(Ok(Found::new("geometry", format!("formula for the {} of {an}", w.1.split('|').next().unwrap_or(""))).math(&e).answer("Formula", vec![Piece::from(&e)], Grade::EXACT, "The standard formula").note(format!("Here {letters}.")).ask_next([format!("{} of {an} with {}", w.1.split('|').next().unwrap_or(""), example(s))])));
        }
        // One unit for every length
        let lengths: Vec<Length> = given.iter().filter_map(|g| if let Token::Value(l) = &g.1 { Some(l.clone()) } else { None }).collect();
        let single = s.vars.iter().filter(|v| given.iter().any(|g| g.0 == v.0) && v.2 > 1).count();
        let Some((values, unit)) = (if single > 0 && lengths.iter().any(|l| l.unit.is_empty()) && lengths.iter().any(|l| !l.unit.is_empty()) { None } else { together(&lengths) }) else {
            why = Some("Give every length a unit, or none of them".to_string());
            continue;
        };
        let mut values = values.into_iter();
        let mut known: Vec<(Expr, Expr)> = vec![];
        for (n, v) in &given {
            let e = match v {
                Token::Value(l) => {
                    let v = values.next()?;
                    if is_angle(s, n) && l.unit.is_empty() { from_degrees(&l.v) } else { v }
                }
                Token::Angle(a) => a.clone(),
                Token::Name(_) => return None,
            };
            if !is_positive(&e) {
                return Some(Err(format!("A measure of {an} has to be greater than zero")));
            }
            known.push((Expr::sym(n), e));
        }
        if let Some(k) = polygon {
            known.push((Expr::sym("n"), i(k)));
        }
        let n_given = known.len();
        let w = want.map(|w| Expr::sym(w.0));
        let steps = work_out(&eqs, &mut known, w.as_ref());
        let given_text = given.iter().filter_map(|g| Some(format!("{} {}", s.vars.iter().find(|v| v.0 == g.0)?.1.split('|').next()?, match &g.1 {
            Token::Value(l) if is_angle(s, g.0) => format!("{} degrees", l.v),
            Token::Value(l) => format!("{} {}", l.v, l.unit).trim().to_string(),
            Token::Angle(a) => degrees(a),
            _ => String::new(),
        }))).collect::<Vec<_>>().join(" and ").replace(" and base 2 ", " and ");
        let with = if given_text.is_empty() { String::new() } else { format!(" with {given_text}") };
        let value = |v: &(&'static str, &'static str, u32)| known.iter().find(|k| k.0.is_sym(v.0)).map(|k| k.1.clone());
        // Everything else that follows
        let mut all = known.clone();
        let rest_steps = work_out(&eqs, &mut all, None);
        let rows: Vec<Row> = s.vars.iter().filter(|v| want.is_none_or(|w| w.0 != v.0) && !known[..n_given].iter().any(|k| k.0.is_sym(v.0))).filter_map(|v| {
            let e = &all.iter().find(|k| k.0.is_sym(v.0))?.1;
            let mut label = v.1.split('|').next()?.to_string();
            label[..1].make_ascii_uppercase();
            let text = if is_angle(s, v.0) { degrees(e) } else { shown(e, &unit, v.2) };
            let d = if is_angle(s, v.0) { None } else { decimal(e, 6) };
            Some(Row::new(label, d.map_or(text.clone(), |d| format!("{text} ≈ {d}")), Grade::EXACT))
        }).collect();
        let Some(w) = want else {
            if given.is_empty() || rows.is_empty() {
                continue;
            }
            return Some(Ok(Found::new("geometry", format!("{name}{with}")).answer(&capital(name), rows.iter().map(|r| Piece::from(format!("{}: {}", r.label, r.value.text))).collect(), Grade::EXACT, "Exact arithmetic with the standard formulas shown below").steps(rest_steps)));
        };
        let Some(v) = value(w) else {
            why = Some(format!("What is given does not settle the {} of {an}", w.1.split('|').next().unwrap_or("")));
            continue;
        };
        let label = w.1.split('|').next().unwrap_or("").to_string();
        let mut p = Found::new("geometry", format!("{label} of {an}{with}"));
        p = if is_angle(s, w.0) { p.answer(&capital(&label), vec![degrees(&v).into()], Grade::EXACT, "Exact arithmetic with the standard formula shown below").value(&v) } else { p.answer(&capital(&label), vec![Piece::from(&v)], Grade::EXACT, "Exact arithmetic with the standard formula shown below").value(&v).unit(&unit_power(&unit, w.2)) };
        return Some(Ok(p.steps(steps).rows("properties", &format!("More about this {name}"), rows).code(v.to_string())));
    }
    why.map(Err)
}
fn example(s: &Shape) -> String {
    s.order.chars().zip([3, 4, 5]).filter_map(|(c, k)| Some(format!("{} {k}", s.vars.iter().find(|v| v.0.starts_with(c))?.1.split('|').next()?))).collect::<Vec<_>>().join(" and ")
}
/// "a cube", "an arc"
fn with_article(n: &str) -> String {
    format!("{} {n}", if n.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" })
}
pub fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

// ---------- triangles ----------
const SYMBOLS: [(&str, &str); 3] = [("a", "A"), ("b", "B"), ("c", "C")];
struct Triangle {
    side: [Expr; 3],
    angle: [Expr; 3],
}
fn op(h: &str, a: Vec<Expr>) -> Expr {
    match (h, &a[..]) {
        ("Subtract", [a, b]) => quod_engine::arith::sub(a, b),
        _ => Expr::call(h, a),
    }
}
fn sq(e: &Expr) -> Expr {
    op("Power", vec![e.clone(), i(2)])
}
fn angle_from_sides(a: &Expr, b: &Expr, c: &Expr) -> Expr {
    let top = op("Plus", vec![sq(b), sq(c), op("Times", vec![i(-1), sq(a)])]);
    neat(&op("ArcCos", vec![op("Times", vec![top, op("Power", vec![op("Times", vec![i(2), b.clone(), c.clone()]), i(-1)])])]))
}
fn third_side(b: &Expr, c: &Expr, angle: &Expr) -> Expr {
    neat(&op("Sqrt", vec![op("Plus", vec![sq(b), sq(c), op("Times", vec![i(-2), b.clone(), c.clone(), op("Cos", vec![angle.clone()])])])]))
}
fn rest_of_pi(a: &Expr, b: &Expr) -> Expr {
    neat(&op("Plus", vec![pi(), op("Times", vec![i(-1), a.clone()]), op("Times", vec![i(-1), b.clone()])]))
}
fn by_sines(side: &Expr, its: &Expr, other: &Expr) -> Expr {
    neat(&op("Times", vec![side.clone(), op("Sin", vec![other.clone()]), op("Power", vec![op("Sin", vec![its.clone()]), i(-1)])]))
}
/// Every triangle with these sides and angles, and the name of the case.
fn triangles(s: &[Option<Expr>; 3], g: &[Option<Expr>; 3]) -> Option<Result<(Vec<Triangle>, &'static str), String>> {
    let (ns, ng) = (s.iter().flatten().count(), g.iter().flatten().count());
    if ns + ng != 3 {
        return None;
    }
    for v in g.iter().flatten() {
        if !is_positive(v) || !is_positive(&op("Subtract", vec![pi(), v.clone()])) {
            return Some(Err("An angle of a triangle lies between 0 and 180 degrees".into()));
        }
    }
    let get = |v: &[Option<Expr>; 3], k: usize| v[k % 3].clone();
    let put = |mut p: Vec<(usize, Expr)>| {
        p.sort_by_key(|x| x.0);
        let v: Vec<Expr> = p.into_iter().map(|x| x.1).collect();
        [v[0].clone(), v[1].clone(), v[2].clone()]
    };
    Some(match (ns, ng) {
        (3, 0) => {
            let [a, b, c] = [get(s, 0)?, get(s, 1)?, get(s, 2)?];
            for (x, y, z) in [(&a, &b, &c), (&b, &c, &a), (&c, &a, &b)] {
                if !is_positive(&op("Plus", vec![x.clone(), y.clone(), op("Times", vec![i(-1), z.clone()])])) {
                    return Some(Err("No triangle has these sides: each side must be shorter than the other two together".into()));
                }
            }
            let angle = [angle_from_sides(&a, &b, &c), angle_from_sides(&b, &c, &a), angle_from_sides(&c, &a, &b)];
            Ok((vec![Triangle { side: [a, b, c], angle }], "three sides are known, so the law of cosines gives the angles"))
        }
        (2, 1) => {
            let k = (0..3).find(|k| g[*k].is_some())?;
            let t = get(g, k)?;
            if s[k].is_none() {
                // The angle lies between the two sides
                let (b, c) = (get(s, k + 1)?, get(s, k + 2)?);
                let a = third_side(&b, &c, &t);
                let angle = put(vec![(k, t), ((k + 1) % 3, angle_from_sides(&b, &c, &a)), ((k + 2) % 3, angle_from_sides(&c, &a, &b))]);
                return Some(Ok((vec![Triangle { side: put(vec![(k, a), ((k + 1) % 3, b), ((k + 2) % 3, c)]), angle }], "two sides and the angle between them are known, so the law of cosines gives the third side")));
            }
            // The angle is opposite one of them: up to two triangles
            let a = get(s, k)?;
            let j = if s[(k + 1) % 3].is_some() { (k + 1) % 3 } else { (k + 2) % 3 };
            let b = get(s, j)?;
            let l = 3 - k - j;
            let sine = neat(&op("Times", vec![b.clone(), op("Sin", vec![t.clone()]), op("Power", vec![a.clone(), i(-1)])]));
            let first = neat(&op("ArcSin", vec![sine.clone()]));
            let mut out = vec![];
            let over = op("Subtract", vec![sine.clone(), i(1)]);
            if !is_positive(&over) {
                let one = sine.is_int(1);
                let mut tries = vec![first.clone()];
                if !one {
                    tries.push(neat(&op("Subtract", vec![pi(), first])));
                }
                for u in tries {
                    let w = rest_of_pi(&t, &u);
                    if is_positive(&w) {
                        out.push(Triangle { side: put(vec![(k, a.clone()), (j, b.clone()), (l, by_sines(&a, &t, &w))]), angle: put(vec![(k, t.clone()), (j, u), (l, w)]) });
                    }
                }
            }
            if out.is_empty() {
                return Some(Err("No triangle has these measures: the side opposite the angle is too short".into()));
            }
            Ok((out, "two sides and an angle opposite one of them are known, so the law of sines applies; there can be two such triangles"))
        }
        (1, 2) => {
            let k = (0..3).find(|k| s[*k].is_some())?;
            let mut g = g.clone();
            let m = (0..3).find(|k| g[*k].is_none())?;
            let w = rest_of_pi(&get(&g, m + 1)?, &get(&g, m + 2)?);
            if !is_positive(&w) {
                return Some(Err("These two angles already make 180 degrees or more".into()));
            }
            g[m] = Some(w);
            let (a, t) = (get(s, k)?, get(&g, k)?);
            let side = put((0..3).map(|j| (j, if j == k { a.clone() } else { by_sines(&a, &t, g[j].as_ref().unwrap()) })).collect());
            Ok((vec![Triangle { side, angle: [get(&g, 0)?, get(&g, 1)?, get(&g, 2)?] }], "one side and two angles are known: the angles add up to 180 degrees and the law of sines gives the other sides"))
        }
        _ => return Some(Err("Three angles fix the shape of a triangle but not its size. Give at least one side.".into())),
    })
}
impl Triangle {
    fn area(&self) -> Expr {
        let [a, b, c] = &self.side;
        // Heron keeps roots exact where the sides are exact
        if self.side.iter().all(|s| s.as_rat().is_some()) {
            let p = op("Times", vec![Expr::frac(1, 2), op("Plus", vec![a.clone(), b.clone(), c.clone()])]);
            let d = |x: &Expr| op("Subtract", vec![p.clone(), x.clone()]);
            return neat(&op("Sqrt", vec![op("Times", vec![p.clone(), d(a), d(b), d(c)])]));
        }
        neat(&op("Times", vec![Expr::frac(1, 2), a.clone(), b.clone(), op("Sin", vec![self.angle[2].clone()])]))
    }
    fn rows(&self, unit: &str) -> Vec<Row> {
        let both = |e: &Expr, dim| {
            let d = decimal(e, 6);
            let t = shown(e, unit, dim);
            if e.leaves() > 12 { d.map_or(t, |d| format!("≈ {d} {}", unit_power(unit, dim)).trim().to_string()) } else { d.map_or(t.clone(), |d| format!("{t} ≈ {d}")) }
        };
        let area = self.area();
        let [a, b, c] = &self.side;
        let around = neat(&op("Plus", vec![a.clone(), b.clone(), c.clone()]));
        let mut v: Vec<Row> = SYMBOLS.iter().zip(&self.side).map(|(n, s)| Row::new(format!("Side {}", n.0), both(s, 1), Grade::EXACT)).collect();
        v.extend(SYMBOLS.iter().zip(&self.angle).map(|(n, t)| Row::new(format!("Angle {}, opposite {}", n.1, n.0), degrees(t), Grade::EXACT)));
        v.push(Row::new("Area", both(&area, 2), Grade::EXACT));
        v.push(Row::new("Perimeter", both(&around, 1), Grade::EXACT));
        v.push(Row::new("Radius of the inscribed circle", both(&neat(&op("Times", vec![i(2), area.clone(), op("Power", vec![around, i(-1)])])), 1), Grade::EXACT));
        v.push(Row::new("Radius of the circle through the corners", both(&neat(&op("Times", vec![a.clone(), b.clone(), c.clone(), Expr::frac(1, 4), op("Power", vec![area, i(-1)])])), 1), Grade::EXACT));
        let n: Vec<f64> = self.angle.iter().filter_map(numeric::real).collect();
        let most = n.iter().cloned().fold(0.0, f64::max);
        let right = self.angle.iter().any(|t| *t == canon(&op("Times", vec![Expr::frac(1, 2), pi()])));
        let equal = [(a, b), (b, c), (a, c)].iter().filter(|(x, y)| x == y).count();
        let kind = format!("{}, {}", if right { "right-angled" } else if most > std::f64::consts::FRAC_PI_2 { "obtuse" } else { "acute" }, ["scalene", "isosceles", "isosceles", "equilateral"][equal]);
        v.push(Row::new("Kind", kind, Grade::EXACT));
        v
    }
}
fn triangle(t: &str) -> Option<Result<Found, String>> {
    if !has_word(t, &["triangle", "sss", "sas", "asa", "aas", "ssa"]) || has_word(t, &["equilateral", "pascal", "sum"]) {
        return None;
    }
    const NAMES: &[(&str, u32)] = &[("sides|side|side lengths", 1), ("angles|angle|included angle", 0), ("a|side a", 1), ("b|side b", 1), ("c|side c", 1), ("A|angle A", 0), ("B|angle B", 0), ("C|angle C", 0), ("base", 1), ("height|altitude", 1)];
    let mut why = None;
    for q in questions(t) {
        let rest = q.rest.trim();
        let Some(body) = ["triangle", "Triangle", "triangle ABC", "sss triangle", "sas triangle", "asa triangle", "aas triangle", "ssa triangle"].iter().rev().find_map(|p| rest.strip_prefix(p)).or_else(|| rest.strip_suffix("triangle")) else { continue };
        let want = match q.want.map(|w| w.to_lowercase()) {
            None => "",
            Some(w) => match w.trim() {
                "area" => "area",
                "perimeter" => "perimeter",
                "angles" | "angle" | "interior angles" => "angles",
                "type" | "kind" => "kind",
                "third side" | "missing side" | "other side" => "side",
                "inradius" | "radius of the inscribed circle" => "inradius",
                "circumradius" | "radius of the circumscribed circle" => "circumradius",
                _ => continue,
            },
        };
        let Some((named, bare)) = tokens(body, NAMES).and_then(pairs) else { continue };
        let lengths: Vec<Length> = named.iter().map(|n| &n.1).chain(&bare).filter_map(|v| if let Token::Value(l) = v { Some(l.clone()) } else { None }).collect();
        // base and height
        let pick = |k: usize| named.iter().find(|n| n.0 == k).and_then(|n| if let Token::Value(l) = &n.1 { Some(l.clone()) } else { None });
        if let (Some(b), Some(h), 2) = (pick(8), pick(9), named.len() + bare.len()) {
            if want != "area" && !want.is_empty() {
                return Some(Err("Base and height settle the area of a triangle, but not its sides or angles".into()));
            }
            let Some((v, u)) = together(&[b, h]) else { return Some(Err("Give both lengths a unit, or neither".into())) };
            let a = neat(&op("Times", vec![Expr::frac(1, 2), v[0].clone(), v[1].clone()]));
            return Some(Ok(Found::exact("geometry", format!("area of a triangle with base {} and height {}", v[0], v[1]), "Area", &a, "Half of base times height, worked out exactly").unit(&unit_power(&u, 2)).steps(vec![Step::new("Use ⟦A == b h/2⟧", equals(&Expr::sym("A"), &a))])));
        }
        if pick(8).is_some() || pick(9).is_some() {
            why = Some("Give base and height, or three measures among sides and angles".into());
            continue;
        }
        let mut unit = String::new();
        if let Some((_, u)) = together(&lengths) {
            unit = u;
        } else if !named.iter().any(|n| matches!(NAMES[n.0].1, 0)) {
            return Some(Err("Give every length a unit, or none of them".into()));
        }
        let scale = |l: &Length| if l.unit.is_empty() || l.unit == unit { Some(l.v.clone()) } else { together(&[Length { v: i(1), unit: unit.clone() }, l.clone()]).map(|t| t.0[1].clone()) };
        let mut s: [Option<Expr>; 3] = [None, None, None];
        let mut g: [Option<Expr>; 3] = [None, None, None];
        let mut loose: Vec<(bool, Expr)> = vec![];
        let mut fine = true;
        let all = named.iter().map(|n| (Some(n.0), &n.1)).chain(bare.iter().map(|b| (None, b)));
        for (n, v) in all {
            let is_angle = matches!(v, Token::Angle(_)) || n.is_some_and(|n| NAMES[n].1 == 0);
            let e = match v {
                Token::Angle(a) => a.clone(),
                Token::Value(l) if is_angle => from_degrees(&l.v),
                Token::Value(l) => scale(l)?,
                Token::Name(_) => return None,
            };
            match n {
                Some(k @ 2..=4) if !is_angle => s[k - 2] = Some(e),
                Some(k @ 5..=7) => g[k - 5] = Some(e),
                _ => loose.push((is_angle, e)),
            }
        }
        // Unnamed measures: in the order around the triangle that school shorthand uses
        let mut note = None;
        if !loose.is_empty() {
            if s.iter().chain(&g).any(|x| x.is_some()) {
                fine = false;
            } else {
                let kinds: String = loose.iter().map(|l| if l.0 { 'A' } else { 'S' }).collect();
                let v: Vec<Expr> = loose.into_iter().map(|l| l.1).collect();
                match kinds.as_str() {
                    "SSS" => s = [Some(v[0].clone()), Some(v[1].clone()), Some(v[2].clone())],
                    "SSA" | "SAS" | "ASS" => {
                        // Two sides and an angle: between them unless said otherwise
                        let k = kinds.find('A')?;
                        let sides: Vec<&Expr> = v.iter().enumerate().filter(|x| x.0 != k).map(|x| x.1).collect();
                        s = [Some(sides[0].clone()), Some(sides[1].clone()), None];
                        g[2] = Some(v[k].clone());
                        note = Some("The angle is taken to lie between the two sides. To place it elsewhere, name the parts: triangle a=5 b=7 A=30");
                    }
                    "ASA" | "AAS" | "SAA" => {
                        let k = kinds.find('S')?;
                        let a: Vec<&Expr> = v.iter().enumerate().filter(|x| x.0 != k).map(|x| x.1).collect();
                        s[2] = Some(v[k].clone());
                        g[0] = Some(a[0].clone());
                        g[1] = Some(a[1].clone());
                        note = Some("The side is taken to lie between the two angles. To place it elsewhere, name the parts: triangle a=5 A=30 B=70");
                    }
                    _ => fine = false,
                }
            }
        }
        if !fine {
            continue;
        }
        for v in s.iter().flatten() {
            if !is_positive(v) {
                return Some(Err("A side of a triangle has to be longer than zero".into()));
            }
        }
        let (list, how) = match triangles(&s, &g) {
            Some(Ok(l)) => l,
            Some(Err(m)) => return Some(Err(m)),
            None => {
                why = Some("A triangle needs three measures, at least one of them a side".to_string());
                continue;
            }
        };
        let words: Vec<String> = SYMBOLS.iter().zip(&s).filter_map(|(n, v)| Some(format!("{} = {}", n.0, v.as_ref()?))).chain(SYMBOLS.iter().zip(&g).filter_map(|(n, v)| Some(equal(n.1, &degrees(v.as_ref()?))))).collect();
        let mut p = Found::new("geometry", format!("{} triangle with {}", if want.is_empty() { "the".into() } else { format!("{want} of the") }, words.join(", ")));
        if let Some(n) = note {
            p = p.as_usual(n);
        }
        let first = &list[0];
        let find = |r: &[Row], l: &str| r.iter().find(|r| r.label.starts_with(l)).map(|r| r.value.clone());
        let all: Vec<Vec<Row>> = list.iter().map(|t| t.rows(&unit)).collect();
        let lines: Vec<Piece> = all.iter().map(|r| match want {
            "area" | "perimeter" | "kind" => find(r, &capital(want)),
            "inradius" => find(r, "Radius of the inscribed"),
            "circumradius" => find(r, "Radius of the circle through"),
            _ => None,
        }).collect::<Option<_>>().unwrap_or_else(|| {
            list.iter().map(|t| {
                let sides = SYMBOLS.iter().zip(&t.side).zip(&s).filter(|(_, known)| known.is_none()).map(|((n, v), _)| match decimal(v, 6) {
                    None => format!("{} = {v}", n.0),
                    Some(d) if v.leaves() < 8 => format!("{} = {v} ≈ {d}", n.0),
                    Some(d) => format!("{} ≈ {d}", n.0),
                });
                let angles = SYMBOLS.iter().zip(&t.angle).zip(&g).filter(|(_, known)| known.is_none()).map(|((n, v), _)| equal(n.1, &degrees(v)));
                Piece::from(if want == "side" { sides.collect::<Vec<_>>() } else if want == "angles" { angles.collect() } else { sides.chain(angles).collect() }.join(", "))
            }).collect()
        });
        p = p.answer(&if want.is_empty() { "Triangle".into() } else { capital(want) }, lines, Grade::EXACT, format!("Worked out exactly: {how}"));
        if list.len() == 1 && matches!(want, "area" | "perimeter") {
            let v = if want == "area" { first.area() } else { neat(&op("Plus", first.side.to_vec())) };
            let a = p.answer.as_mut().unwrap();
            a.lines = vec![Piece::from(&v)];
            p = p.value(&v).unit(&unit_power(&unit, if want == "area" { 2 } else { 1 }));
        }
        for (k, r) in all.into_iter().enumerate() {
            p = p.rows("properties", &if list.len() == 1 { "All measures".to_string() } else { format!("Triangle {}", k + 1) }, r);
        }
        return Some(Ok(p.about(Subject::Picture(drawing(first)))));
    }
    why.map(Err)
}
/// "A = 90°", but "A ≈ 36.87°" where the value is rounded
fn equal(name: &str, value: &str) -> String {
    if value.starts_with('≈') { format!("{name} {value}") } else { format!("{name} = {value}") }
}
/// The triangle to scale, with C at the origin.
fn drawing(t: &Triangle) -> Expr {
    let n = |e: &Expr| numeric::real(e).unwrap_or(0.0);
    let (side, angle) = (n(&t.side[1]), n(&t.angle[2]));
    let p = [[side * angle.cos(), side * angle.sin()], [n(&t.side[0]), 0.0], [0.0, 0.0]];
    let point = |p: [f64; 2]| Expr::list(p.map(Expr::real).to_vec());
    // The names stand outside, away from the middle
    let mid = [0, 1].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0);
    let far = 0.06 * t.side.iter().map(n).fold(0.0, f64::max);
    let name = |s: &str, p: [f64; 2]| {
        let d = [p[0] - mid[0], p[1] - mid[1]];
        let l = d[0].hypot(d[1]).max(f64::MIN_POSITIVE);
        op("Text", vec![Expr::str(s), point([0, 1].map(|k| p[k] + far * d[k] / l))])
    };
    op("Graphics", vec![Expr::list(vec![op("Line", vec![Expr::list([2, 1, 0, 2].map(|k| point(p[k])).to_vec())]), name("A", p[0]), name("B", p[1]), name("C", p[2])])])
}
/// "hypotenuse of 3 and 4", "pythagoras 3 4"
fn pythagoras(t: &str) -> Option<Found> {
    try_fit(t, &["(what|find) (is) (the) hypotenuse (of|if|when|with|for) (a|the) (right) (triangle) (with|of) (legs|sides) (are) *", "pythagoras|pythagorean (theorem) (for|with) *"], |c| {
        let v = parts(c[0]);
        let v: Vec<Length> = if v.len() == 2 { v } else { c[0].split(' ').map(str::to_string).collect() }.iter().map(|p| length(p)).collect::<Option<_>>()?;
        if v.len() != 2 {
            return None;
        }
        let (v, u) = together(&v)?;
        let c = neat(&op("Sqrt", vec![op("Plus", vec![sq(&v[0]), sq(&v[1])])]));
        Some(Found::exact("geometry", format!("hypotenuse of a right triangle with legs {} and {}", v[0], v[1]), "Hypotenuse", &c, "The theorem of Pythagoras, worked out exactly").unit(&u).steps(vec![Step::new("Use ⟦c^2 == a^2 + b^2⟧", format!("c^2 = {}^2 + {}^2 = {}", v[0], v[1], neat(&sq(&c)))), Step::new("Take the positive root", equals(&Expr::sym("c"), &c))]))
    })
}
fn is_right(t: &str) -> Option<Found> {
    try_fit(t, &["is|are|do|does|can * (be|form|make|a) (a) (sides|side) (of) (a) right|right-angled triangle|triangles", "is (a|the) triangle with (sides|side) * (a) right|right-angled|right-angled (triangle)", "is * a pythagorean triple"], |c| {
        let v: Vec<Expr> = parts(c[0].trim_start_matches("a triangle with sides ").trim_start_matches("triangle with sides ").trim_start_matches("sides ")).iter().map(|p| constant(p).map(|e| neat(&e))).collect::<Option<_>>()?;
        let [a, b, c] = &v[..] else { return None };
        if ![a, b, c].iter().all(|v| is_positive(v)) {
            return None;
        }
        let mut s = [a.clone(), b.clone(), c.clone()];
        let size = |e: &Expr| quod_engine::numeric::real(e).unwrap_or(0.0);
        s.sort_by(|a, b| size(a).total_cmp(&size(b)));
        let left = neat(&op("Plus", vec![sq(&s[0]), sq(&s[1])]));
        let right = neat(&sq(&s[2]));
        let gap = neat(&quod_engine::arith::sub(&left, &right));
        let yes = gap.is_int(0);
        if !yes && size(&gap).abs() < 1e-9 {
            return None;
        }
        Some(Found::new("geometry", format!("is the triangle with sides {}, {}, {} right-angled?", s[0], s[1], s[2])).answer("Right triangle", vec![format!("{}", if yes { "Yes" } else { "No" }).into()], Grade::EXACT, "The theorem of Pythagoras and its converse: right-angled exactly when the squares of the short sides add up to the square of the long one").steps(vec![Step::new("Short sides", format!("{}^2 + {}^2 = {left}", s[0], s[1])), Step::new("Long side", format!("{}^2 = {right}", s[2]))]))
    })
}
pub fn read(t: &str) -> Reply {
    // Formulas by name
    const NAMED: &[(&str, &str, &str, &str)] = &[
        ("(the) quadratic|abc|pq formula", "Quadratic formula", "x = (-b + Sqrt[b^2 - 4*a*c])/(2*a) or x = (-b - Sqrt[b^2 - 4*a*c])/(2*a)", "The solutions of a x^2 + b x + c = 0, where a is not zero. Try: solve 2x^2 - 3x - 2 = 0"),
        ("(the) pythagoras|pythagorean|pythagoras' (theorem)", "Theorem of Pythagoras", "c^2 = a^2 + b^2", "In a right triangle with short sides a and b and the long side c"),
        ("(the) law of cosines|cosine|cosines (rule)", "Law of cosines", "c^2 = a^2 + b^2 - 2*a*b*Cos[γ]", "In any triangle, where γ is the angle between a and b"),
        ("(the) cosine rule", "Law of cosines", "c^2 = a^2 + b^2 - 2*a*b*Cos[γ]", "In any triangle, where γ is the angle between a and b"),
        ("(the) law of sines", "Law of sines", "a/Sin[α] = b/Sin[β] = c/Sin[γ]", "In any triangle, where each angle is opposite to its side"),
        ("(the) sine rule", "Law of sines", "a/Sin[α] = b/Sin[β] = c/Sin[γ]", "In any triangle, where each angle is opposite to its side"),
        ("area of (a|the) triangle", "Formula", "A = b*h/2", "Half of base times height"),
        ("(the) heron's|herons|heron formula", "Heron's formula", "A = Sqrt[s*(s - a)*(s - b)*(s - c)]", "The area of a triangle with sides a, b, c, where s = (a + b + c)/2"),
    ];
    for (p, title, formula, about) in NAMED {
        if !fits(t.trim_end_matches('?'), &format!("(what) (is) {p}")).is_empty() {
            return Some(Ok(Found::new("geometry", title.to_lowercase()).answer(title, vec![(*formula).into()], Grade::EXACT, "A theorem of school mathematics").note(*about)));
        }
    }
    if let Some(n) = fits(t, "how many degrees (are) (there) in (a|an|the) *").first().or(fits(t, "how many sides does (a|an) * have").first()).map(|c| c[0].to_lowercase()) {
        let sides = SIDES.iter().find(|s| s.0 == n).map(|s| s.1);
        if t.contains("sides") {
            return sides.map(|k| Ok(Found::new("geometry", format!("the number of sides of a {n}")).answer("Sides", vec![k.to_string().into()], Grade::EXACT, "By definition")));
        }
        let (d, why) = match n.trim_end_matches('?') {
            "circle" | "full circle" | "full turn" => ("360°".to_string(), "By definition of the degree"),
            "straight line" | "half circle" | "semicircle" => ("180°".into(), "By definition of the degree"),
            "right angle" => ("90°".into(), "By definition of the degree"),
            _ => (format!("{}°", (sides? - 2) * 180), "The angles of a flat polygon add up to 180° for every side after the second"),
        };
        return Some(Ok(Found::new("geometry", format!("the degrees in a {n}")).answer("Degrees", vec![d.into()], Grade::EXACT, why)));
    }
    if let Some(f) = is_right(t) {
        return Some(Ok(f));
    }
    if let Some(f) = pythagoras(t) {
        return Some(Ok(f));
    }
    // A question that one reader understands but cannot answer may suit the other
    match (triangle(t), shape(t)) {
        (Some(Ok(f)), _) => Some(Ok(f)),
        (_, Some(Ok(f))) => Some(Ok(f)),
        (Some(e), _) | (None, Some(e)) => Some(e),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t) {
            Some(Ok(f)) => {
                let a = f.answer.unwrap();
                format!("{} {}", a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" | "), a.unit.unwrap_or_default()).trim().to_string()
            }
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn measures() {
        for (q, a) in [
            ("area of a circle with radius 5", "25*Pi"),
            ("area of a circle with radius 5 cm", "25*Pi cm²"),
            ("circumference of a circle of diameter 10", "10*Pi"),
            ("radius of a circle with area 9 pi", "3"),
            ("volume of a sphere with radius 3", "36*Pi"),
            ("volume of a cylinder radius 3 height 5", "45*Pi"),
            ("surface area of a cone with radius 3 and height 4", "24*Pi"),
            ("area of a rectangle 3 by 4", "12"),
            ("perimeter of a rectangle with length 3 m and width 50 cm", "7 m"),
            ("diagonal of a square with side 2", "2*Sqrt[2]"),
            ("area of a triangle with base 6 and height 4", "12"),
            ("area of a triangle with sides 3, 4, 5", "6"),
            ("hypotenuse of a right triangle with legs 5 and 12", "13"),
            ("area of a regular hexagon with side 2", "6*Sqrt[3]"),
            ("interior angle of a regular pentagon", "108°"),
            ("sum of interior angles of a hexagon", "720°"),
            ("arc length of a sector with radius 6 and angle 60 degrees", "2*Pi"),
            ("area of a trapezoid with bases 3 and 5 and height 4", "16"),
            ("volume of a cube with side 3", "27"),
            ("side of a square with area 49", "7"),
            ("area of a triangle with sides 1, 2, 5", "! No triangle has these sides: each side must be shorter than the other two together"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
    #[test]
    fn solved_triangles() {
        assert_eq!(say("triangle with sides 3, 4, 5"), "A ≈ 36.869898°, B ≈ 53.130102°, C = 90°");
        assert!(say("triangle a=5 b=7 A=30 degrees").matches(" | ").count() == 1);
        assert_eq!(say("triangle a=1 b=7 A=30"), "! No triangle has these measures: the side opposite the angle is too short");
        assert_eq!(say("area of a purple circle with radius 5"), "-");
    }
}
