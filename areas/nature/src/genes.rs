//! Heredity as Mendel saw it: every parent hands on one of its two letters for each gene, each with the same chance.
use quod_area::draw::Picture;
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}

// ---------- crosses ----------

/// `Bb`, `aa`, `AaBb`: two letters for each gene, the large one first.
pub fn genotype(t: &str) -> Option<Expr> {
    let c: Vec<char> = t.trim().chars().collect();
    if ![2, 4, 6].contains(&c.len()) || !c.iter().all(char::is_ascii_alphabetic) {
        return None;
    }
    let pair = |p: &[char]| p[0].eq_ignore_ascii_case(&p[1]);
    let same: Vec<char> = c.chunks(2).map(|p| p[0].to_ascii_lowercase()).collect();
    if !c.chunks(2).all(pair) || (1..same.len()).any(|k| same[..k].contains(&same[k])) {
        return None;
    }
    let out: String = c.chunks(2).flat_map(|p| if p[0].is_ascii_lowercase() { [p[1], p[0]] } else { [p[0], p[1]] }).collect();
    Some(Expr::str(&out))
}
pub fn is_genotype(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| genotype(t).is_some_and(|g| g == *e))
}
/// What a parent can hand on: one letter of each gene, in the order of the genes.
fn gametes(g: &str) -> Vec<String> {
    g.as_bytes().chunks(2).fold(vec![String::new()], |all, p| all.iter().flat_map(|s| p.iter().map(move |b| format!("{s}{}", *b as char))).collect())
}
fn child(a: &str, b: &str) -> String {
    a.chars().zip(b.chars()).flat_map(|(x, y)| if x.is_ascii_lowercase() { [y, x] } else { [x, y] }).collect()
}
fn parents<'a>(cx: &Cx, a: &'a [Expr]) -> R<(&'a str, &'a str)> {
    let (x, y) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
    let genes = |g: &str| g.bytes().step_by(2).map(|b| b.to_ascii_lowercase()).collect::<Vec<_>>();
    if genes(x) != genes(y) {
        return cx.refuse(No::Input, "Both parents need the same genes in the same order, such as AaBb and Aabb");
    }
    Ok((x, y))
}
/// Every kind of child with how many of the squares it fills, in the order of the square.
fn children(x: &str, y: &str) -> Vec<(String, i64)> {
    let mut out: Vec<(String, i64)> = vec![];
    for a in gametes(x) {
        for b in gametes(y) {
            let c = child(&a, &b);
            match out.iter_mut().find(|o| o.0 == c) { Some(o) => o.1 += 1, None => out.push((c, 1)) }
        }
    }
    out.sort();
    out
}
/// The large letters that show, `A-bb`, with the number of squares.
fn looks(x: &str, y: &str) -> Vec<(String, i64)> {
    let mut out: Vec<(String, i64)> = vec![];
    for (c, n) in children(x, y) {
        let l: String = c.as_bytes().chunks(2).map(|p| if p[0].is_ascii_uppercase() { format!("{}-", p[0] as char) } else { format!("{0}{0}", p[0] as char) }).collect();
        match out.iter_mut().find(|o| o.0 == l) { Some(o) => o.1 += n, None => out.push((l, n)) }
    }
    out
}
const MENDEL: &str = "If each gene has one pair of letters where the large one hides the small one, and the genes are handed on independently. These are chances for each child: a real family can turn out otherwise";
pub fn cross(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = parents(cx, a)?;
    let all = 1i64 << x.len();
    let l = looks(x, y);
    let part = |n: i64| Expr::frac(n, all);
    if x.len() == 2 {
        let shown = l.iter().filter(|p| p.0.ends_with('-')).map(|p| p.1).sum::<i64>();
        cx.note(say!("The large letter shows in {p} of the children, the small one alone in {q}", p = part(shown), q = part(all - shown)));
    }
    cx.note(MENDEL);
    done(Expr::list(children(x, y).iter().map(|(c, n)| rule(c, part(*n))).collect()))
}
pub fn appearances(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = parents(cx, a)?;
    let l = looks(x, y);
    let g = l.iter().fold(0, |g, p| { let (mut a, mut b) = (g, p.1); while b > 0 { (a, b) = (b, a % b) } a });
    let ratio = l.iter().map(|p| (p.1 / g).to_string()).collect::<Vec<_>>().join(" : ");
    cx.note(say!("As a ratio {ratio}. A dash stands for either letter", ratio = &*ratio));
    cx.note(MENDEL);
    done(Expr::list(l.iter().map(|(c, n)| rule(c, Expr::frac(*n, 1i64 << x.len()))).collect()))
}
/// The square itself: one parent on top, the other at the side.
pub fn square(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = parents(cx, a)?;
    let (top, side) = (gametes(x), gametes(y));
    let n = top.len();
    let w = n as f64;
    let mut p = Picture::new([-1.0, w], [-w, 1.0]);
    for k in 0..=n {
        let k = k as f64;
        p = p.line([[k, 1.0], [k, -w]], "dim", 1.0).line([[-1.0, -k], [w, -k]], "dim", 1.0);
    }
    for (i, g) in top.iter().enumerate() {
        p = p.text([i as f64 + 0.5, 0.5], g.as_str(), "series1", 0).text([-0.5, -(i as f64) - 0.5], side[i].as_str(), "series2", 0);
        for (j, h) in side.iter().enumerate() {
            p = p.text([i as f64 + 0.5, -(j as f64) - 0.5], child(g, h), "ink", 0);
        }
    }
    done(p.say(say!("What {x} hands on stands above, what {y} hands on at the side", x, y)).done())
}

// ---------- blood groups ----------

/// `4 %`, `0.0001`, `1 in 10000`.
pub fn share(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(',');
    let n = |t: &str| quod_area::unit::typed(t.trim())?.as_rat();
    let v = match t.strip_suffix('%').or(t.strip_suffix(" percent")) {
        Some(p) => &n(p)? * &Rat::frac(1, 100),
        None => match t.split_once(" in ").or(t.split_once(" out of ")) { Some((a, b)) if !n(b)?.is_zero() => &n(a)? / &n(b)?, _ => n(t)? },
    };
    Some(Expr::rat(v)).filter(is_share)
}
pub fn is_share(e: &Expr) -> bool {
    e.as_rat().is_some_and(|x| x > Rat::zero() && x < Rat::one())
}
/// `a`, `AB`, `0`, `o negative`, `B+`: the group, and the sign if it was said.
pub fn blood(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches(',')).replace("type ", "").replace("group ", "").replace("blood ", "");
    let (g, sign) = [("rh positive", "+"), ("rh negative", "-"), ("positive", "+"), ("negative", "-"), ("pos", "+"), ("neg", "-"), ("+", "+"), ("-", "-")].iter().find_map(|(w, s)| Some((t.strip_suffix(w)?.trim().to_string(), *s))).unwrap_or((t.clone(), ""));
    let g = match &*g { "a" => "A", "b" => "B", "ab" => "AB", "o" | "0" | "zero" => "O", _ => return None };
    Some(Expr::str(&format!("{g}{sign}")))
}
pub fn is_blood(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| blood(t).is_some_and(|b| b == *e))
}
/// `rh negative`, `rh+`, `positive`.
pub fn rh(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches(','));
    let t = t.strip_prefix("rhesus").or(t.strip_prefix("rh")).unwrap_or(&t).trim();
    match t { "negative" | "neg" | "-" | "minus" => Some("Rh negative"), "positive" | "pos" | "+" | "plus" => Some("Rh positive"), _ => None }.map(Expr::str)
}
pub fn is_rh(e: &Expr) -> bool {
    matches!(e.as_str(), Some("Rh negative" | "Rh positive"))
}
/// `XCXc`, `X^c Y`: large X and Y, the same letter behind every X.
pub fn x_type(t: &str) -> Option<Expr> {
    let c: Vec<char> = t.chars().filter(|c| !matches!(c, '^' | ' ')).collect();
    let letter = |c: &char| c.is_ascii_alphabetic() && !matches!(c, 'x' | 'X' | 'y' | 'Y');
    match c[..] {
        ['X', a, 'Y'] | ['Y', 'X', a] if letter(&a) => Some(Expr::str(&format!("X{a}Y"))),
        ['X', a, 'X', b] if letter(&a) && a.eq_ignore_ascii_case(&b) => Some(Expr::str(&format!("X{}X{}", a.min(b), a.max(b)))),
        _ => None,
    }
}
pub fn is_x(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| x_type(t).is_some_and(|x| x == *e))
}
/// Which of the two letters a person with this group can carry; O carries neither.
fn letters(g: &str) -> &'static [(char, char)] {
    match g.trim_end_matches(['+', '-']) { "A" => &[('A', 'A'), ('A', 'O')], "B" => &[('B', 'B'), ('B', 'O')], "AB" => &[('A', 'B')], _ => &[('O', 'O')] }
}
fn possible(x: &str, y: &str) -> Vec<&'static str> {
    let mut v = vec![];
    for a in letters(x) {
        for b in letters(y) {
            for p in [a.0, a.1] {
                for q in [b.0, b.1] {
                    v.push(match (p, q) { ('O', 'O') => "O", ('A', 'B') | ('B', 'A') => "AB", ('A', _) | (_, 'A') => "A", _ => "B" });
                }
            }
        }
    }
    ["A", "B", "AB", "O"].into_iter().filter(|g| v.contains(g)).collect()
}
const RARE: &str = "By the textbook rules of heredity. There are rare exceptions, so blood groups neither prove nor rule out for certain whose child somebody is; a genetic test does";
/// All groups that children of the two can have, with the sign if it is known of both.
fn groups(x: &str, y: &str) -> Vec<String> {
    let g = possible(x, y);
    match (x.chars().last(), y.chars().last()) {
        (Some('-'), Some('-')) => g.iter().map(|g| format!("{g}-")).collect(),
        (Some('+' | '-'), Some('+' | '-')) => g.iter().flat_map(|g| [format!("{g}+"), format!("{g}-")]).collect(),
        _ => g.iter().map(|g| g.to_string()).collect(),
    }
}
pub fn child_group(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
    let v = groups(x, y);
    let none: Vec<&str> = ["A", "B", "AB", "O"].into_iter().filter(|g| !v.iter().any(|w| w.trim_end_matches(['+', '-']) == *g)).collect();
    if !none.is_empty() { cx.note(say!("Not possible: {none}", none = &*none.join(", "))) }
    if v.iter().any(|g| g.ends_with('-')) && (x.ends_with('+') || y.ends_with('+')) { cx.note("A parent who is Rh positive can carry a hidden negative and hand it on") }
    cx.note(RARE);
    done(Expr::list(v.iter().map(|g| Expr::str(g)).collect()))
}
pub fn can_be(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y, c) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""), a[2].as_str().unwrap_or(""));
    let v = groups(x, y);
    let yes = v.iter().any(|g| g == c || !g.ends_with(['+', '-']) && c.trim_end_matches(['+', '-']) == g || !c.ends_with(['+', '-']) && g.trim_end_matches(['+', '-']) == c);
    cx.note(say!("Children of the two can have {all}", all = &*v.join(", ")));
    cx.note(RARE);
    done(Expr::bool(yes))
}

/// Whether some other parent makes it possible. The Rh sign rules nothing out: it also depends on the parent nobody names.
pub fn parent_can(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, p) = (a[0].as_str().unwrap_or("").trim_end_matches(['+', '-']), a[1].as_str().unwrap_or(""));
    let yes = ["A", "B", "AB", "O"].iter().any(|q| possible(p, q).contains(&c));
    let all: Vec<&str> = ["A", "B", "AB", "O"].into_iter().filter(|g| ["A", "B", "AB", "O"].iter().any(|q| possible(p, q).contains(g))).collect();
    cx.note(say!("With a parent of this group children can have {all}", all = &*all.join(", ")));
    cx.note(RARE);
    done(Expr::bool(yes))
}
pub fn rh_child(cx: &mut Cx, a: &[Expr]) -> R {
    let neg = |e: &Expr| e.as_str() == Some("Rh negative");
    if neg(&a[0]) && neg(&a[1]) {
        cx.note(RARE);
        return done(Expr::list(vec![Expr::str("Rh negative")]));
    }
    cx.note("A parent who is Rh positive can carry a hidden negative and hand it on. If that parent has two positive copies, all children are positive");
    if neg(&a[0]) { cx.note("In a pregnancy an Rh negative mother with an Rh positive child is usually offered an injection that prevents trouble for later children. Tell the doctor or the midwife about both blood groups") }
    done(Expr::list(vec![Expr::str("Rh positive"), Expr::str("Rh negative")]))
}

// ---------- on the X chromosome, and in a whole population ----------

pub fn on_x(cx: &mut Cx, a: &[Expr]) -> R {
    let mother = match a[0].as_str().unwrap_or("") { "healthy" => 0, "carrier" => 1, _ => 2 };
    let father = i64::from(a[1].as_str() == Some("affected"));
    let half = |n: i64| Expr::frac(n, 2);
    cx.note("For a trait that lies on the X chromosome and is hidden by a healthy copy, as red-green colour blindness and haemophilia mostly are. Sons get their only X from the mother, daughters one from each parent");
    cx.note("These are school rules for each child and no advice; a family with a question should ask a genetic counsellor");
    done(Expr::list(vec![rule("sons affected", half(mother)), rule("daughters affected", half(mother * father)), rule("daughters who carry it unseen", half(if father == 1 { 2 - mother } else { mother }))]))
}
pub fn x_cross(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
    let (m, f) = match (x.ends_with('Y'), y.ends_with('Y')) { (false, true) => (x, y), (true, false) => (y, x), _ => return cx.refuse(No::Input, "This needs one mother with two X and one father with X and Y") };
    let small = |t: &str| t.chars().filter(char::is_ascii_lowercase).count();
    if !m[1..2].eq_ignore_ascii_case(&f[1..2]) {
        return cx.refuse(No::Input, "Both parents need the same letter for the trait, such as XCXc and XcY");
    }
    let state = |n: usize, all: usize| Expr::str(if n == 0 { "healthy" } else if n == all { "affected" } else { "carrier" });
    on_x(cx, &[state(small(m), 2), state(small(f), 1)])
}
pub fn two_carriers(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("For a disease that shows only when both copies of a gene carry it. The chances are the same for every child, whatever the ones before had");
    cx.note("These are school rules and no advice; a family with a question should ask a genetic counsellor");
    done(Expr::list(vec![rule("affected", Expr::frac(1, 4)), rule("carrier, healthy", Expr::frac(1, 2)), rule("neither", Expr::frac(1, 4))]))
}
pub fn pairs(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(p) = a[0].as_rat().filter(|p| *p > Rat::zero() && *p < Rat::one()) else { return cx.refuse(No::Input, "How common a letter is lies between 0 and 1, such as 0.6 or 60 %") };
    let q = &Rat::one() - &p;
    cx.note("For a large population without selection: p^2 + 2 p q + q^2 = 1, where p is how common this letter is among all copies of the gene");
    done(Expr::list(vec![rule("both this letter, p^2", Expr::rat(&p * &p)), rule("one of each, 2 p q", Expr::rat(&(&p * &q) * &Rat::from(2))), rule("both the other, q^2", Expr::rat(&q * &q))]))
}
pub fn hardy(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(q2) = a[0].as_rat().filter(|q| *q > Rat::zero() && *q < Rat::one()) else { return cx.refuse(No::Input, "The part of the population has to lie between 0 and 1, such as 1 in 2500 or 4 %") };
    cx.note("For a large population without selection, with a trait that shows only when both copies carry it: p^2 + 2 p q + q^2 = 1");
    Ok(Out::Eval(quod_expr::parse(&format!("With[{{q = Sqrt[{q2}]}}, {{\"q, the hidden letter\" -> q, \"p, the other letter\" -> 1 - q, \"carriers, 2 p q\" -> 2 q (1 - q)}}]")).unwrap_or(Expr::null())))
}
