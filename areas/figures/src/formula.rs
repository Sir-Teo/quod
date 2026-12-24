//! The formula itself, for whoever asks how something is worked out: "formula for the area of a circle". It is read off the
//! equations of the systems, so that there is one of each.
use quod_area::{say, Body, Cx, Entry, No, Out, R};
use quod_expr::{parse, Expr};

fn systems() -> impl Iterator<Item = (&'static Entry, &'static [(&'static str, &'static str, &'static str)], &'static [&'static str])> {
    crate::AREA.entries.iter().filter_map(|e| if let Body::System(l, q) = e.body { Some((e, l, q)) } else { None })
}
/// The system of `circle` or `circles`.
fn system(t: &str) -> Option<(&'static Entry, &'static [(&'static str, &'static str, &'static str)], &'static [&'static str])> {
    systems().find(|(e, ..)| e.ask.iter().flat_map(|a| a.split('|')).any(|w| w == t || t.strip_suffix('s') == Some(w)))
}
pub fn is_figure(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| system(t).is_some())
}
pub fn read_figure(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = ["a ", "an ", "the ", "any "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(&t).trim();
    system(t).map(|_| Expr::str(t))
}
/// The letter of a figure that is called so. The area of a solid is its surface area.
fn letter(figure: &str, word: &str) -> Option<&'static str> {
    let l = system(figure)?.1;
    let named = |w: &str| l.iter().find(|l| l.1.split('|').any(|x| x == w)).map(|l| l.0);
    named(word).or_else(|| named("surface area").filter(|_| word == "area"))
}
pub fn is_measure(e: &Expr) -> bool {
    matches!(e.args_of("MeasureOf"), Some([f, m]) if is_figure(f) && m.as_str().is_some())
}
/// `area of a circle`, `circle area`
pub fn read_measure(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = t.strip_prefix("the ").unwrap_or(&t);
    let of = |m: &str, f: &str| { let f = read_figure(f)?; letter(f.as_str()?, m.trim())?; Some(Expr::call("MeasureOf", vec![f, Expr::str(m.trim())])) };
    if let Some((m, f)) = t.split_once(" of ") {
        return of(m, f);
    }
    (1..t.len()).filter(|k| t.as_bytes()[*k] == b' ').find_map(|k| of(&t[k + 1..], &t[..k]))
}
pub fn short(e: &Expr) -> String {
    let t = |k| e.at(k).and_then(|x| x.as_str().map(str::to_string)).unwrap_or_default();
    format!("{} of {}", t(1), t(0))
}
/// The letters that schools use: A for an area, V for a volume.
fn school(letter: &str, words: &str, figure: &str) -> &'static str {
    match letter {
        "s" if words.starts_with("area") => "A",
        "s" => "S",
        "m" if words.starts_with("curved") => "M",
        "v" => "V",
        "u" if figure == "Circle" => "C",
        "u" => "P",
        "g" if words.starts_with("base area") => "B",
        _ => "",
    }
}
/// `MeasureFormula[MeasureOf["circle", "area"]]` is `A == Pi r^2`.
pub fn formula(cx: &mut Cx, a: &[Expr]) -> R {
    let text = |k| a[0].at(k).and_then(|x| x.as_str().map(str::to_string)).unwrap_or_default();
    let (figure, word) = (text(0), text(1));
    let (Some((e, letters, equations)), Some(want)) = (system(&figure), letter(&figure, &word)) else { return cx.refuse(No::Unsupported, say!("There is no formula here for the {word} of this figure: {figure}", word, figure)) };
    let read: Vec<Expr> = equations.iter().filter_map(|q| parse(q).ok()).collect();
    let x = Expr::sym(want);
    let left = |q: &&Expr| q.args()[0] == x;
    let square = |q: &&Expr| q.args()[0].args_of("Power").is_some_and(|p| p[0] == x);
    let Some(q) = read.iter().find(left).or_else(|| read.iter().find(square)).or_else(|| read.iter().find(|q| q.contains(&x))) else { return cx.refuse(No::Unsupported, "There is no formula for this here") };
    let there: Vec<_> = letters.iter().filter(|l| q.contains(&Expr::sym(l.0))).collect();
    let name = |l: &str, w: &str| { let s = school(l, w, e.signature()); if s.is_empty() { l.to_string() } else { s.to_string() } };
    let shown = there.iter().fold(q.clone(), |q, l| q.subst_raw(&Expr::sym(l.0), &Expr::sym(&name(l.0, l.1))));
    let radians = there.iter().any(|l| l.2 == "Angle");
    let said = there.iter().map(|l| format!("{} is the {}", name(l.0, l.1), l.1.split('|').next().unwrap_or(""))).collect::<Vec<_>>().join(", ");
    cx.note(if radians { say!("For {thing}: {said}, with angles in radians", thing = e.usage, said) } else { say!("For {thing}: {said}", thing = e.usage, said) });
    if !e.taken.is_empty() {
        cx.note(e.taken);
    }
    Ok(Out::Eval(shown))
}
/// The picture that comes with a figure, with the measures of its example.
pub fn draw(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((e, ..)) = a[0].as_str().and_then(system) else { return cx.refuse(No::Unsupported, "There is no such figure here") };
    cx.note("The measures are an example. Drag the round handles, or type your own measures");
    // Base and height leave the shape of a triangle open
    let card = e.cards.iter().find(|c| c.0 == "Picture").map_or("TrianglePlot[4, 5, 6]", |c| c.1);
    let read = |t: &str| parse(t).expect("a formula of this file");
    Ok(Out::Eval(e.case.iter().fold(read(card), |p, (l, v)| p.subst_raw(&Expr::sym(l), &read(v)))))
}
const THEOREMS: &[(&str, &str, &str, &str)] = &[
    ("Pythagoras", "pythagoras|pythagorean|pythagoras'|pythagoras's", "c^2 == a^2 + b^2", "In a right triangle, c is the hypotenuse, the side opposite the right angle, and a and b are the two legs"),
    ("Cosines", "cosines|cosine", "c^2 == a^2 + b^2 - 2 a b Cos[gamma]", "In any triangle, gamma is the angle between the sides a and b, and c is the side opposite to it"),
    ("Sines", "sines|sine", "a/Sin[alpha] == b/Sin[beta] == c/Sin[gamma]", "In any triangle, alpha is the angle opposite the side a, beta opposite b, and gamma opposite c"),
    ("Heron", "heron|heron's|herons|hero", "A == Sqrt[p (p - a) (p - b) (p - c)]", "A is the area of a triangle with the sides a, b and c, and p = (a + b + c)/2 is half its perimeter"),
];
pub fn is_theorem(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| THEOREMS.iter().any(|x| x.0 == t))
}
pub fn read_theorem(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace('\u{2019}', "'");
    THEOREMS.iter().find(|x| x.1.split('|').any(|w| w == t)).map(|x| Expr::str(x.0))
}
pub fn theorem(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = THEOREMS.iter().find(|x| a[0].as_str() == Some(x.0)) else { return cx.refuse(No::Input, "Name one of Pythagoras, Cosines, Sines and Heron") };
    cx.note(t.3);
    Ok(Out::Eval(parse(t.2).expect("a formula of this file")))
}
