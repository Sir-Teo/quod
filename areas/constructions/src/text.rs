//! The value `Construction`: named steps, and how they are typed: `A = (0,0), B = (4,0), C = (1,3), M = midpoint B C`.
use crate::geo::pair;
use quod_area::{say, Cx, No, Out, Say, Stored, R};
use quod_expr::{parse_math, Expr, Leaf};

#[derive(Clone)]
pub struct Steps(pub Vec<(String, Expr)>);
impl Leaf for Steps {
    fn to_expr(&self) -> Expr {
        Expr::call("Construction", vec![Expr::list(self.0.iter().map(|(n, e)| Expr::call("Rule", vec![Expr::str(n), e.clone()])).collect())])
    }
}
impl Stored for Steps {
    fn from_expr(e: &Expr) -> Option<Steps> {
        match e.args() { [l] if l.is_list() => Steps::of(l.args()).ok(), _ => None }
    }
}
/// What each step takes after its name: a point P, a line L, a circle C, a line or a circle X, a line or a point M, a number N.
/// A small letter may be left out.
const KINDS: &[(&str, &[&str])] = &[
    ("midpoint", &["PP"]), ("line", &["PP"]), ("segment", &["PP"]), ("circle", &["PP", "PN", "PPP"]), ("circumcircle", &["PPP"]), ("circumcentre", &["PPP"]), ("incircle", &["PPP"]), ("incentre", &["PPP"]),
    ("centroid", &["PPP"]), ("orthocentre", &["PPP"]), ("bisector", &["PP"]), ("angle bisector", &["PPP"]), ("perpendicular", &["LP"]), ("parallel", &["LP"]), ("foot", &["PL"]), ("mirror", &["PM"]), ("turn", &["PPN"]),
    ("stretch", &["PPN"]), ("shift", &["PPP"]), ("on", &["XN"]), ("meet", &["XX", "XXs"]), ("other", &["LCP"]), ("tangent", &["CP", "CPs"]), ("polygon", &["PPP", "PPPP", "PPPPP", "PPPPPP", "PPPPPPP", "PPPPPPPP"]),
    ("distance", &["PP"]), ("area", &["PPP", "PPPP", "PPPPP", "PPPPPP"]),
];
fn sort(kind: &str) -> char {
    match kind {
        "line" | "segment" | "bisector" | "angle bisector" | "perpendicular" | "parallel" | "tangent" => 'L',
        "circle" | "circumcircle" | "incircle" => 'C',
        "polygon" => 'A',
        "distance" | "area" => 'N',
        _ => 'P',
    }
}
fn number(e: &Expr) -> bool {
    e.variables().is_empty() && !e.is_list() && e.as_str().is_none()
}
impl Steps {
    pub fn of(l: &[Expr]) -> Result<Steps, Say> {
        let mut all: Vec<(String, Expr)> = vec![];
        if l.len() > 60 {
            return Err("A construction has up to 60 steps here".into());
        }
        for r in l {
            let Some((n, e)) = r.args_of("Rule").and_then(|r| Some((r.first()?.as_str()?, r.get(1)?))) else { return Err(say!("{r} is no step. A step is a name and what it stands for, as in \"M\" -> {\"midpoint\", \"A\", \"B\"}", r)) };
            if n.is_empty() || !n.chars().all(|c| c.is_alphanumeric() || c == '\'') {
                return Err(say!("A name is made of letters and digits, and \"{n}\" is not", n));
            }
            if all.iter().any(|x| x.0 == n) {
                return Err(say!("There are two steps with the name {n}", n));
            }
            let kind = |n: &str| all.iter().find(|x| x.0 == n).map(|x| x.1.args()[0].as_str().map_or('P', sort));
            let a = e.args();
            let good = match a.first().and_then(Expr::as_str) {
                None => a.len() == 2 && e.is_list() && a.iter().all(number),
                Some(k) => {
                    let Some(want) = KINDS.iter().find(|x| x.0 == k) else { return Err(say!("There is no step called {k}", k)) };
                    let two = |n: &str| pair(n, &|n| kind(n) == Some('P')).is_some();
                    want.1.iter().any(|w| w.len() == a.len() - 1 && w.chars().zip(&a[1..]).all(|(w, x)| match (w, x.as_str()) {
                        ('N', None) => number(x),
                        ('s', Some(t)) => t == "second",
                        ('X', Some(t)) => matches!(kind(t), Some('L' | 'C')) || two(t),
                        ('M', Some(t)) => matches!(kind(t), Some('L' | 'P')) || two(t),
                        ('L', Some(t)) => kind(t) == Some('L') || two(t),
                        (w, Some(t)) => kind(t) == Some(w),
                        _ => false,
                    }))
                }
            };
            if !good {
                return Err(say!("The step {n} = {e} does not fit. A step takes points, lines and circles that stand before it", n, e));
            }
            all.push((n.to_string(), e.clone()));
        }
        Ok(Steps(all))
    }
    pub fn free(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.0.len()).filter(|k| self.0[*k].1.args()[0].as_str().is_none())
    }
}
pub fn construction(cx: &mut Cx, a: &[Expr]) -> R {
    match Steps::of(a[0].args()) {
        Ok(s) if s.free().next().is_none() => cx.refuse(No::Input, "A construction starts from a point, as in \"A\" -> {0, 0}"),
        Ok(s) => Ok(Out::Done(Expr::leaf(s))),
        Err(s) => cx.refuse(No::Input, s),
    }
}
/// The parts between commas that stand outside of brackets.
pub fn split(t: &str) -> Vec<&str> {
    let (mut out, mut deep, mut from) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c {
            '(' | '[' | '{' => deep += 1,
            ')' | ']' | '}' => deep -= 1,
            ',' | ';' | '\n' if deep == 0 => { out.push(&t[from..k]); from = k + c.len_utf8(); }
            _ => {}
        }
    }
    out.push(&t[from..]);
    out.into_iter().map(|t| { let t = t.trim(); t.strip_prefix("and ").unwrap_or(t).trim_end_matches('.') }).filter(|t| !t.is_empty()).collect()
}
pub fn spot(t: &str) -> Option<Expr> {
    let t = t.trim().strip_prefix('(')?.strip_suffix(')')?;
    let v: Vec<Expr> = split(t).into_iter().map(|t| parse_math(t).ok().filter(number)).collect::<Option<_>>()?;
    (v.len() == 2).then(|| Expr::list(v))
}
fn is_name(t: &str) -> bool {
    t.chars().next().is_some_and(char::is_alphabetic) && t.chars().count() <= 3 && t.chars().all(|c| c.is_alphanumeric() || c == '\'')
}
/// Words that say which step it is; the longer ones first.
const WORDS: &[(&str, &str)] = &[
    ("perpendicular bisector", "bisector"), ("angle bisector", "angle bisector"), ("bisector of angle", "angle bisector"), ("bisector of the angle", "angle bisector"), ("midpoint", "midpoint"), ("middle", "midpoint"), ("segment", "segment"), ("side", "segment"), ("circumcircle", "circumcircle"),
    ("circumcentre", "circumcentre"), ("circumcenter", "circumcentre"), ("incircle", "incircle"), ("incentre", "incentre"), ("incenter", "incentre"), ("centroid", "centroid"), ("orthocentre", "orthocentre"), ("orthocenter", "orthocentre"),
    ("circle", "circle"), ("perpendicular", "perpendicular"), ("altitude", "altitude"), ("median", "median"), ("parallel", "parallel"), ("foot", "foot"), ("reflection", "mirror"), ("mirror image", "mirror"), ("mirror", "mirror"), ("rotation", "turn"), ("rotate", "turn"), ("turn", "turn"), ("shift", "shift"), ("stretch", "stretch"),
    ("other", "other"), ("point on", "on"), ("intersection", "meet"), ("crossing", "meet"), ("meet", "meet"), ("tangent", "tangent"), ("triangle", "polygon"), ("quadrilateral", "polygon"), ("polygon", "polygon"), ("distance", "distance"), ("length", "distance"), ("area", "area"), ("line", "line"),
];
const SMALL: &[&str] = &["of", "and", "from", "to", "through", "around", "about", "with", "the", "at", "by", "on", "in", "a", "line", "centre", "center", "radius", "point", "points", "circle", "side", "angle", "triangle", "degrees", "deg", "between", "×", "over", "across", "both", "passing", "which", "goes", "is"];
/// `midpoint of B and C`, with the names that there are.
pub fn step(t: &str, known: &[(String, Expr)]) -> Option<Vec<(String, Expr)>> {
    let has = |n: &str| known.iter().any(|x| x.0 == n);
    let point = |n: &str| known.iter().any(|x| x.0 == n && x.1.args()[0].as_str().is_none_or(|k| sort(k) == 'P'));
    let t = t.trim().strip_prefix("the ").unwrap_or(t.trim());
    let low = t.to_lowercase();
    if low.len() != t.len() { return None }
    let (word, kind) = *WORDS.iter().find(|w| low.starts_with(w.0) && !low[w.0.len()..].starts_with(char::is_alphanumeric))?;
    let rest = t[word.len()..].replace('°', " ");
    let second = rest.trim_end().ends_with(" second");
    // Names of points that stand together, as in "triangle ABC", are taken apart
    let mut names: Vec<Expr> = vec![];
    for w in rest.trim_end().trim_end_matches(" second").split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()) {
        if has(w) {
            names.push(Expr::str(w));
        } else if SMALL.contains(&&*w.to_lowercase()) {
        } else if let Some(e) = parse_math(w).ok().filter(number) {
            names.push(e);
        } else {
            let one: Vec<String> = w.chars().map(String::from).collect();
            if !one.iter().all(|c| point(c)) { return None }
            // Two points are a line where one is wanted
            let line = one.len() == 2 && matches!(kind, "perpendicular" | "parallel" | "foot" | "mirror" | "meet" | "on");
            if line { names.push(Expr::str(w)) } else { names.extend(one.iter().map(|c| Expr::str(c))) }
        }
    }
    if second { names.push(Expr::str("second")) }
    let line = |e: &Expr| e.as_str().is_some_and(|n| !point(n));
    let kind = match kind {
        // "perpendicular through P to l"
        "perpendicular" | "parallel" if names.len() == 2 && !line(&names[0]) && line(&names[1]) => { names.swap(0, 1); kind }
        "tangent" if names.len() > 1 && !line(&names[0]) => { names.swap(0, 1); kind }
        // From the first point to the opposite side
        "median" | "altitude" => {
            let [a, b, c] = &names[..] else { return None };
            let (b, c) = (b.as_str()?, c.as_str()?);
            let foot = (1..).map(|k| format!("F{k}")).find(|n| !has(n))?;
            let on = if kind == "median" { Expr::list(vec![Expr::str("midpoint"), Expr::str(b), Expr::str(c)]) } else { Expr::list(vec![Expr::str("foot"), a.clone(), Expr::str(format!("{b}{c}"))]) };
            return Some(vec![(foot.clone(), on), (String::new(), Expr::list(vec![Expr::str("line"), a.clone(), Expr::str(foot)]))]);
        }
        k => k,
    };
    Some(vec![(String::new(), Expr::list([Expr::str(kind)].into_iter().chain(names).collect()))])
}
/// Steps one after the other. None if one of them is not understood.
pub fn steps(parts: &[&str]) -> Option<Vec<(String, Expr)>> {
    let mut all: Vec<(String, Expr)> = vec![];
    for p in parts {
        let (name, what) = match p.split_once('=') {
            Some((n, w)) => (n.trim(), w.trim()),
            // A(0,0)
            None => match p.split_once('(') { Some((n, _)) if is_name(n.trim()) => (n.trim(), &p[p.find('(')?..]), _ => ("", *p) },
        };
        let name = name.strip_prefix("point ").unwrap_or(name);
        if !name.is_empty() && !is_name(name) { return None }
        let new = match spot(what) { Some(e) if !name.is_empty() => vec![(name.to_string(), e)], Some(_) => return None, None => step(what, &all)? };
        for (n, e) in new {
            let n = if !n.is_empty() { n } else if !name.is_empty() { name.to_string() } else { (1..).map(|k| format!("s{k}")).find(|n| !all.iter().any(|x| x.0 == *n))? };
            all.push((n, e));
        }
    }
    Some(all)
}
pub fn typed(t: &str) -> Option<Expr> {
    let all = steps(&split(t.trim()))?;
    // Points alone are for the readers of points
    if all.iter().all(|s| s.1.args()[0].as_str().is_none()) { return None }
    let s = Expr::list(all.iter().map(|(n, e)| Expr::call("Rule", vec![Expr::str(n), e.clone()])).collect());
    Steps::of(s.args()).ok()?;
    Some(Expr::call("Construction", vec![s]))
}
/// With the places of the points that can be pulled: the page says this after every pull, and a hand that cannot see the picture
/// has nothing else to go by.
pub fn short(e: &Expr) -> String {
    let Some(l) = e.args().first() else { return "a construction".into() };
    // Whole numbers and short fractions as they are, anything else to two places
    let told = |x: &Expr| match quod_area::draw::num(x) { Some(v) if x.to_string().len() > 5 => format!("{}", (v * 100.0).round() / 100.0), _ => x.to_string() };
    let free: Vec<String> = l.args().iter().filter_map(|r| {
        let (n, w) = (r.args().first()?.as_str()?, r.args().get(1)?.args());
        match (w.first()?.as_str(), w) {
            (None, [x, y]) => Some(format!("{n}({}, {})", told(x), told(y))),
            // On a circle the place is an angle
            (Some("on"), [_, on, v]) => {
                let round = l.args().iter().any(|r| r.args().first() == Some(on) && r.args().get(1).and_then(|w| w.args().first()?.as_str()).is_some_and(|k| k.contains("circle")));
                Some(format!("{n} on {} at {}{}", on.as_str()?, told(v), if round { "°" } else { "" }))
            }
            _ => None,
        }
    }).collect();
    let from = if free.is_empty() || free.len() > 8 { String::new() } else { format!(" from {}", free.join(", ")) };
    format!("a construction with {} steps{from}", l.args().len())
}
