//! A wish in a sentence: "a pendulum 1 m long on the Moon", "a ball thrown at 20 m/s with air resistance". The name of a world,
//! figures that fit its dials, and words that say nothing more. One word beyond that, and it is not understood.
use crate::recipe::{Dial, World};
use crate::show::{place, WORLDS};
use quod_area::unit;
use quod_expr::Expr;

/// Words that may stand around the figures. None of them changes what is wished for.
const EMPTY: &str = "a an the with of at on in from for to and is are it its that which where has having starts starting start started let go i me my us please , = by about around \
    thrown throw throwing throws launched fired shot kicked released swinging swings hanging attached charging charged discharging using initial first";
/// How people call a dial, beside its own name: in which world (or in all), the dial, the words.
const CALLED: &[(&str, &str, &str)] = &[
    ("", "length", "long l"), ("", "angle", "amplitude inclination"), ("", "friction", "damping"), ("", "gravity", "g"), ("", "speed", "velocity fast v"), ("", "height", "high tall h"),
    ("", "mass", "heavy m weight"), ("", "stiffness", "k spring constant stiff"), ("", "pull", "pulled stretched displacement displaced"), ("", "voltage", "battery"), ("", "resistance", "resistor r"), ("", "capacitance", "capacitor c"),
    ("", "distance", "away"), ("", "balls", "particles molecules atoms"), ("epidemic", "reproduction", "r0 r reproduction number"), ("epidemic", "immune", "vaccinated"), ("epidemic", "ill", "infectious contagious ill sick"), ("queue", "desks", "checkouts counters tills servers"), ("queue", "arrivals", "customers arrivals"),
];
/// Dials whose unit another figure could have as well: "throw a ball 20 m" is no height.
const NAMED: &[(&str, &str)] = &[("throw", "height"), ("waves", "length1"), ("waves", "length2"), ("heat", "left"), ("heat", "right"), ("heat", "first"), ("epidemic", "ill")];

fn called(w: &World, d: &Dial, t: &str) -> bool {
    d.name == t || CALLED.iter().any(|c| c.1 == d.name && (c.0.is_empty() || c.0 == w.name) && c.2.split(' ').any(|x| x == t))
}
/// Takes these words away wherever they stand one after the other.
fn cut(v: &mut Vec<(&str, String)>, t: &str) -> bool {
    let n = t.split(' ').count();
    let Some(k) = (0..(v.len() + 1).saturating_sub(n)).find(|k| t.split(' ').zip(&v[*k..]).all(|(a, b)| a == b.1)) else { return false };
    v.drain(k..k + n);
    true
}
/// The settings alone, behind the name of a world: "0.5 kg, k = 20 N/m". Which world it is decides whether they fit.
pub fn extras(t: &str) -> Option<Expr> {
    WORLDS.iter().any(|w| read(&format!("{} {t}", w.name)).is_some()).then(|| Expr::str(t.trim()))
}
/// `{"pendulum", {"length" -> Quantity[1, "m"]}}`, if every word has a meaning and something is set.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.', '!', ',']);
    if t.len() > 160 || t.contains(['[', '{', '"', ';']) { return None }
    // A comma between words, and none inside 1,000; k=20 is k = 20
    let t = t.replace(", ", " , ").replace('=', " = ");
    let mut v: Vec<(&str, String)> = t.split_whitespace().map(|w| (w, w.to_lowercase())).collect();
    let (w, _) = WORLDS.into_iter().flat_map(|w| std::iter::once(w.name).chain(w.also.split('|')).map(move |n| (w, n))).filter(|(_, n)| cut(&mut v.clone(), n)).max_by_key(|(_, n)| n.len())?;
    let mut names: Vec<&str> = std::iter::once(w.name).chain(w.also.split('|')).collect();
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    while names.iter().any(|n| cut(&mut v, n)) {}
    let mut set: Vec<(&str, Expr)> = vec![];
    let has = |n: &str| w.dials.iter().any(|d| d.name == n);
    for (dial, words) in [("air", ["air resistance", "air friction", "air drag", "drag", "air"]), ("friction", ["friction", "damping", "", "", ""])] {
        if !has(dial) { continue }
        for x in words.iter().filter(|x| !x.is_empty()) {
            if cut(&mut v, &format!("without {x}")) || cut(&mut v, &format!("no {x}")) { set.push((dial, Expr::from(0))); break }
            // "with friction 0.2" has its figure behind it
            let (with, mut rest) = (format!("with {x}"), v.clone());
            let bare = (0..v.len()).any(|k| with.split(' ').zip(&v[k..]).filter(|(a, b)| *a == b.1).count() == with.split(' ').count() && v.get(k + with.split(' ').count()).is_none_or(|n| !n.1.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '=' | '.')) && n.1 != "of"));
            if bare && cut(&mut rest, &with) {
                v = rest;
                set.push((dial, Expr::str("some")));
                break;
            }
        }
    }
    if has("gravity") {
        for k in 0..v.len() {
            let Some(p) = place(v[k].1.trim_end_matches(',')) else { continue };
            // on the moon, on Mars
            let from = k - (k > 0 && v[k - 1].1 == "the") as usize;
            if from == 0 || !matches!(&v[from - 1].1[..], "on" | "at") { return None }
            v.drain(from - 1..=k);
            set.push(("gravity", Expr::str(p)));
            break;
        }
    }
    while let Some(k) = v.iter().position(|w| w.0.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == '-')) {
        // The longest unit: 9.8 m/s^2, 20 metres per second
        let (n, q) = (1..=4.min(v.len() - k)).rev().find_map(|n| { let t = v[k..k + n].iter().map(|w| w.0).collect::<Vec<_>>().join(" "); unit::read(&t).or_else(|| unit::typed(&t)).map(|q| (n, q)) })?;
        let dim = unit::base(&q).filter(|_| q.args_of("Quantity").is_some()).map(|b| b.1);
        // The word before the figure, behind it, or before an "=" or "of"
        let mut b = k;
        while b > 0 && matches!(&v[b - 1].1[..], "of" | "=" | "is" | "at" | "a" | "an" | "to") { b -= 1 }
        let near = |d: &Dial| (b > 0 && called(w, d, &v[b - 1].1), v.get(k + n).is_some_and(|x| called(w, d, &x.1)));
        let free: Vec<&Dial> = w.dials[1..].iter().filter(|d| set.iter().all(|s| s.0 != d.name)).filter(|d| match dim { Some(x) => !d.unit.is_empty() && unit::unit(d.unit).is_some_and(|u| u.dim == x), None => true }).collect();
        let by = |f: &dyn Fn((bool, bool)) -> bool| { let mut m = free.iter().filter(|d| f(near(d))); m.next().filter(|_| m.next().is_none()).copied() };
        let d = by(&|n| n.0).or_else(|| by(&|n| n.1)).or_else(|| match &free[..] { [d] if dim.is_some() && !NAMED.contains(&(w.name, d.name)) => Some(*d), _ => None })?;
        let (before, behind) = near(d);
        set.push((d.name, q));
        v.drain(if before { b - 1 } else { k }..k + n + (!before && behind) as usize);
    }
    if set.is_empty() || v.iter().any(|x| !EMPTY.split_whitespace().any(|e| e == x.1) && !x.1.is_empty()) { return None }
    Some(Expr::list(vec![Expr::str(w.name), Expr::list(set.into_iter().map(|(n, x)| Expr::call("Rule", vec![Expr::str(n), x])).collect())]))
}
