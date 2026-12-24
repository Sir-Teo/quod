//! Small things that every part needs: numbers, units, masses.
use crate::formula::{elements, symbol, Formula, DEUTERIUM};
use quod_area::draw::Picture;
use quod_area::unit::{self, number, quantity};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(name: impl Into<String>, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
pub fn int(n: i64) -> Rat {
    Rat::from(n)
}
pub fn is_text(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.is_empty())
}
pub fn text(e: &Expr) -> &str {
    e.as_str().unwrap_or("")
}
pub fn f64_of(e: &Expr) -> Option<f64> {
    quod_area::draw::num(e)
}
/// To so many figures, halves away from 0 as they are printed.
pub fn figures(x: f64, n: usize) -> Rat {
    number(&format!("{:.*e}", n - 1, x)).unwrap_or_else(Rat::zero)
}
pub fn places(x: f64, n: usize) -> Rat {
    number(&format!("{x:.n$}")).unwrap_or_else(Rat::zero)
}
/// Four figures are what the masses of the elements and a balance in a school lab are good for.
pub fn quant(x: f64, u: &str) -> Expr {
    quantity(Expr::rat(figures(x, 4)), u)
}
/// The number of a quantity in another unit.
pub fn size(cx: &Cx, e: &Expr, to: &str) -> R<Rat> {
    match size_in(e, to) { Some(r) => Ok(r), None => cx.refuse(No::Input, say!("This needs a number with a unit such as {u}", u = to.to_string())) }
}
pub fn size_in(e: &Expr, to: &str) -> Option<Rat> {
    let (v, u, t) = (e.args_of("Quantity")?.first()?.clone(), unit::of(e)?, unit::unit(to)?);
    let v = v.as_rat().or_else(|| v.as_real().and_then(Rat::from_f64))?;
    (u.dim == t.dim && u.pi == t.pi && u.zero.is_zero()).then(|| &(&v * &u.factor) * &t.factor.recip())
}
pub fn unit_of(e: &Expr) -> &str {
    e.args_of("Quantity").and_then(|a| a.get(1)?.as_str()).unwrap_or("")
}
/// A quantity above 0 of the same kind as `like`.
pub fn is(e: &Expr, like: &str) -> bool {
    unit::is(e) && size_in(e, like).is_some_and(|r| r > Rat::zero())
}
/// A mass in grams or milligrams, kilograms or tonnes when the question was in them.
pub fn grams(g: f64, like: &str) -> Expr {
    let (n, u) = match like {
        "kg" | "t" | "lb" | "oz" | "mg" => (size_in(&quantity(Expr::rat(figures(g, 12)), "g"), like).map_or(g, |r| r.to_f64()), like),
        _ if g < 0.01 && g > 0.0 => (g * 1000.0, "mg"),
        _ if g >= 100_000.0 => (g / 1000.0, "kg"),
        _ => (g, "g"),
    };
    quant(n, u)
}
pub fn litres(l: f64) -> Expr {
    if l < 1.0 { quant(l * 1000.0, "mL") } else { quant(l, "L") }
}

/// mol/L of something that is given in mol/L or in g/L.
pub fn strength_in(cx: &mut Cx, s: &Expr, f: &Formula) -> R<f64> {
    if is(s, "g/L") { return Ok(size(cx, s, "g/L")?.to_f64() / molar(cx, f)?); }
    Ok(size(cx, s, "mol/L")?.to_f64())
}
/// Grams in one mole, from the weights of the elements that the table of elements has.
pub fn molar(cx: &mut Cx, f: &Formula) -> R<f64> {
    let mut m = 0.0;
    for (z, n) in &f.atoms {
        if *z >= DEUTERIUM {
            return cx.refuse(No::Unsupported, "The masses here are those of the normal mixture of isotopes; heavy hydrogen alone is not in this table");
        }
        let name = elements()[*z as usize - 1].1;
        let e = cx.value(&Expr::call("AtomicMass", vec![Expr::call("Entity", vec![Expr::str("ChemicalElement"), Expr::str(name)])]))?;
        let Some(w) = size_in(&e, "g/mol") else {
            return cx.refuse(No::Undefined, say!("{e} has no standard atomic mass: it is radioactive and has no normal mixture of isotopes", e = symbol(*z).to_string()));
        };
        m += w.to_f64() * n.to_f64();
    }
    Ok(m)
}
/// Numbers along both axes, which lie at 0 or at the edge.
pub fn numbered(mut p: Picture, x: [f64; 2], y: [f64; 2]) -> Picture {
    let (w, h) = (x[1] - x[0], y[1] - y[0]);
    let step = |w: f64| { let t = 10f64.powf((w / 7.0).log10().floor()); [1.0, 2.0, 5.0, 10.0].iter().map(|k| k * t).find(|s| w / s < 7.5).unwrap_or(w) };
    let places = |r: [f64; 2], s: f64| { let k = (r[0] / s).ceil() as i64; (k..k + 9).map(move |k| k as f64 * s).filter(move |v| *v > r[0] + 0.04 * (r[1] - r[0]) && *v < r[1] - 0.04 * (r[1] - r[0])) };
    let (ox, oy) = (0f64.clamp(x[0], x[1]), 0f64.clamp(y[0], y[1]));
    let write = |v: f64, s: f64| format!("{:.*}", (-s.log10().floor()).max(0.0) as usize, v);
    let (sx, sy) = (step(w), step(h));
    let below = if oy - y[0] > 0.08 * h { oy - 0.05 * h } else { oy + 0.025 * h };
    for v in places(x, sx).filter(|v| v.abs() > sx / 2.0) { p = p.line([[v, oy - 0.008 * h], [v, oy + 0.008 * h]], "dim", 1.0).text([v, below], write(v, sx), "dim", 0); }
    for v in places(y, sy).filter(|v| v.abs() > sy / 2.0) { p = p.line([[ox - 0.005 * w, v], [ox + 0.005 * w, v]], "dim", 1.0).text([ox + 0.012 * w, v - 0.015 * h], write(v, sy), "dim", 1); }
    p
}
