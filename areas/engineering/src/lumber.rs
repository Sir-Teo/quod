//! Sawn wood is sold by the name it had before it was planed: a 2x4 is 1 1/2 by 3 1/2 inches.
use crate::read::*;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Named thickness or width and what is left of it when dry, in inches: Wood Handbook, table 6-6. Boards and dimension
/// lumber; from 5 inches of thickness on they are timbers, for which the table gives how much is taken off.
const THICK: &str = "1 3/4|1.25 1|1.5 1.25|2 1.5|2.5 2|3 2.5|3.5 3|4 3.5|4.5 4";
const WIDE: &str = "2 1.5|3 2.5|4 3.5|5 4.5|6 5.5|7 6.5|8 7.25|9 8.25|10 9.25|11 10.25|12 11.25|14 13.25|16 15.25";
fn find(t: &str, n: &Rat) -> Option<Rat> {
    t.split('|').filter_map(|r| r.split_once(' ')).find(|r| Rat::parse(r.0).as_ref() == Some(n)).and_then(|r| Rat::parse(r.1))
}
fn timber(n: &Rat) -> Option<Rat> {
    if !n.is_int() || *n < int(5) || *n > int(24) { return None }
    Some(n - &if *n < int(7) { Rat::frac(1, 2) } else if *n < int(16) { Rat::frac(3, 4) } else { Rat::one() })
}
/// What a board of this name measures, dry and planed.
pub fn true_size(a: &Rat, b: &Rat) -> Option<(Rat, Rat)> {
    let (a, b) = if a <= b { (a, b) } else { (b, a) };
    if *a >= int(5) { return Some((timber(a)?, timber(b)?)) }
    Some((find(THICK, a)?, find(WIDE, b)?))
}
/// `2x4`, `2 by 4`: the two numbers of a name, without any unit.
pub fn name(t: &str) -> Option<(Rat, Rat)> {
    let t = t.replace(" by ", "x").replace(['×', '*'], "x").replace(" x ", "x");
    let (a, b) = t.trim().split_once('x')?;
    let n = |t: &str| -> Option<Rat> {
        let t = t.trim();
        match t.split_once(['-', ' ']) { Some((w, f)) if f.contains('/') => Some(&Rat::parse(w)? + &Rat::parse(f)?), Some(_) => None, None => Rat::parse(t) }
    };
    Some((n(a)?, n(b)?))
}
fn pair(e: &Expr) -> Option<(Rat, Rat)> {
    match e.args() { [a, b] if e.is_list() => Some((a.as_rat()?, b.as_rat()?)), _ => None }
}
pub fn is_board(e: &Expr) -> bool {
    pair(e).is_some_and(|(a, b)| true_size(&a, &b).is_some())
}
pub fn read(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim());
    let (a, b) = name(t.trim_end_matches(" lumber").trim_end_matches(" board").trim_end_matches(" stud"))?;
    Some(Expr::list(vec![Expr::rat(a), Expr::rat(b)])).filter(is_board)
}
pub fn said(e: &Expr) -> String {
    pair(e).map_or(String::new(), |(a, b)| format!("{}x{}", decimal(&a), decimal(&b)))
}
pub fn size(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, y)) = pair(&a[0]).and_then(|(a, b)| true_size(&a, &b)) else { return cx.refuse(No::Input, "This is no usual size of lumber. Usual ones are 1x4, 2x4, 2x6, 2x8, 4x4 and 6x6") };
    let mm = |r: &Rat| (&(r * &Rat::frac(254, 10)) + &Rat::frac(1, 2)).floor().to_string();
    cx.note(say!("The name is that of the rough wood; drying and planing take the rest. That is {a} x {b} mm", a = mm(&x), b = mm(&y)));
    cx.note("The smallest size of American softwood when dry; sold green it is a little larger. Hardwood and other countries have their own sizes, so measure the piece where it matters");
    Ok(Out::Done(Expr::list(vec![rule("thickness", rat(x, "in")), rule("width", rat(y, "in"))])))
}
