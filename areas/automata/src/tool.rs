//! What all parts share: whole numbers with limits, films, pictures of cells.
use quod_area::draw::Picture;
use quod_area::pixels::{base64, Pixels};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(k), v])
}
pub fn whole(cx: &Cx, e: &Expr, lo: i64, hi: i64, what: &'static str) -> R<i64> {
    match e.as_i64() { Some(n) if (lo..=hi).contains(&n) => Ok(n), _ => cx.refuse(No::Input, say!("{what} is a whole number from {lo} to {hi} here", what, lo, hi)) }
}
/// How far to the sides and up or down, in words: "4 to the left and 2 down".
pub fn away(x: i64, y: i64) -> String {
    let one = |n: i64, plus: &str, minus: &str| format!("{} {}", n.abs(), if n < 0 { minus } else { plus });
    match (x, y) { (0, 0) => "just there".into(), (x, 0) => one(x, "to the right", "to the left"), (0, y) => one(y, "up", "down"), (x, y) => format!("{} and {}", one(x, "to the right", "to the left"), one(y, "up", "down")) }
}
/// A picture that is played: `picture` has the letter in it that the slider changes. Nothing starts by itself.
pub fn film(cx: &mut Cx, picture: Expr, letter: &str, label: &str, (first, last): (i64, i64), more: Vec<Expr>) -> R {
    cx.note("The triangle beside the slider plays it, the arrow keys go one step at a time");
    let dial = Expr::list(vec![Expr::list(vec![Expr::sym(letter), Expr::from(first), Expr::str(label)]), Expr::from(0), Expr::from(last), Expr::from(1)]);
    done(Expr::call("Manipulate", [picture, dial].into_iter().chain(more).collect()))
}
/// Squares in rows from above, as a picture of points: dark is 1.
pub fn cells(rows: &[Vec<bool>], said: impl Into<quod_area::Say>) -> Expr {
    let (h, w) = (rows.len(), rows.first().map_or(1, Vec::len));
    // Small ones are enlarged, so that a browser does not have to blur them
    let k = (600 / w.max(h)).clamp(1, 12);
    let mut dots = Vec::with_capacity(w * h * k * k);
    for r in rows { for _ in 0..k { for x in r { dots.extend(std::iter::repeat_n(if *x { 25u8 } else { 250 }, k)) } } }
    let png = Pixels::new(w * k, h * k, 1, dots).png();
    let corners = Expr::list([[0.0, 0.0], [w as f64, h as f64]].map(|p| Expr::list(p.map(Expr::real).to_vec())).to_vec());
    let frame = Picture::new([0.0, w as f64], [0.0, h as f64]).say(said).done();
    let mut parts = frame.args().to_vec();
    parts[0] = Expr::list(vec![Expr::list(vec![Expr::str("image"), corners, Expr::str(base64(&png))])]);
    Expr::call("Drawing", parts)
}
/// The names in a table of names, and the one that is meant. "|" stands between names of the same thing.
pub fn named<'a, T>(all: &'a [T], names: fn(&T) -> &str, t: &str) -> Option<(&'a T, &'a str)> {
    let t = quod_area::fold(t.trim().trim_end_matches(['?', '.'])).replace(['\'', '’'], "").replace('-', " ");
    let t = t.trim().trim_start_matches("the ").trim_start_matches("a ");
    all.iter().find(|x| names(x).split('|').any(|n| n == t)).map(|x| (x, names(x).split('|').next().unwrap_or("")))
}
