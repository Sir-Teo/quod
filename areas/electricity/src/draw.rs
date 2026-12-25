//! Circuits as pictures: any arrangement of parts in series and in parallel, with a source below it if there is one.
use crate::read::{above, is, number};
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, Out, Say, R};
use quod_expr::Expr;

/// The room that a part of a circuit takes: width, and height above and below the wire.
fn size(e: &Expr) -> [f64; 2] {
    let Some([k, parts @ ..]) = e.args_of("List") else { return [3.0, 1.6] };
    let v: Vec<[f64; 2]> = parts.iter().map(size).collect();
    let sum = |k: usize| v.iter().map(|s| s[k]).sum::<f64>();
    let most = |k: usize| v.iter().map(|s| s[k]).fold(0.0, f64::max);
    if k.as_str() == Some("series") { [sum(0), most(1)] } else { [most(0) + 1.0, sum(1)] }
}
/// Draws it with its left end at `(x, y)`, `w` wide.
fn part(mut p: Picture, e: &Expr, x: f64, y: f64, w: f64) -> Picture {
    let wire = |p: Picture, a: [f64; 2], b: [f64; 2]| p.line([a, b], "ink", 1.5);
    if let Some([k, parts @ ..]) = e.args_of("List") {
        let [own, tall] = size(e);
        if k.as_str() == Some("series") {
            let mut x = x;
            for q in parts {
                let one = size(q)[0] * w / own;
                p = part(p, q, x, y, one);
                x += one;
            }
            return p;
        }
        let mut top = y + tall / 2.0;
        let (mut first, mut last) = (y, y);
        for (k, q) in parts.iter().enumerate() {
            let h = size(q)[1];
            let at = top - h / 2.0;
            p = part(p, q, x + 0.5, at, w - 1.0);
            if k == 0 { first = at }
            last = at;
            top -= h;
        }
        p = wire(p, [x + 0.5, first], [x + 0.5, last]);
        p = wire(p, [x + w - 0.5, first], [x + w - 0.5, last]);
        p = wire(p, [x, y], [x + 0.5, y]);
        return wire(p, [x + w - 0.5, y], [x + w, y]).disc([x + 0.5, y], 0.08, "ink").disc([x + w - 0.5, y], 0.08, "ink");
    }
    let (mid, half) = (x + w / 2.0, 0.8);
    let up = |k: f64| [[mid + k, y - 0.45], [mid + k, y + 0.45]];
    if is(e, "F") {
        p = wire(wire(p, [x, y], [mid - 0.12, y]), [mid + 0.12, y], [x + w, y]).line(up(-0.12), "ink", 2.5).line(up(0.12), "ink", 2.5);
    } else if is(e, "H") {
        p = wire(wire(p, [x, y], [mid - half, y]), [mid + half, y], [x + w, y]);
        let bow = (0..=48).map(|k| { let t = k as f64 / 48.0; [mid - half + 2.0 * half * t, y + 0.35 * (4.0 * std::f64::consts::PI * t).sin().abs()] });
        p = p.line(bow, "ink", 2.0);
    } else if e.as_str().is_some() {
        // A diode points the way of the current
        p = wire(wire(p, [x, y], [mid - 0.35, y]), [mid + 0.35, y], [x + w, y]);
        p = p.area([[mid - 0.35, y + 0.4], [mid - 0.35, y - 0.4], [mid + 0.35, y]], "series2").line(up(0.35), "ink", 2.5);
    } else {
        p = wire(wire(p, [x, y], [mid - half, y]), [mid + half, y], [x + w, y]);
        p = p.line([[mid - half, y - 0.3], [mid + half, y - 0.3], [mid + half, y + 0.3], [mid - half, y + 0.3], [mid - half, y - 0.3]], "ink", 2.0);
    }
    p.text([mid, y + 0.65], e.as_str().map_or_else(|| short(e), String::from), "ink", 0)
}
/// `470 Ω`, with four digits at most.
fn short(e: &Expr) -> String {
    let Some([v, u]) = e.args_of("Quantity") else { return e.to_string() };
    let x = quod_area::draw::num(v).unwrap_or(0.0);
    let k = 10f64.powi(3 - x.abs().max(1e-12).log10().floor() as i32);
    format!("{} {}", (x * k).round() / k, u.as_str().unwrap_or("").replace("ohm", "Ω"))
}
fn count(e: &Expr) -> usize {
    if let Some([_, parts @ ..]) = e.args_of("List") { parts.iter().map(count).sum() } else { 1 }
}
fn fits(e: &Expr) -> bool {
    match e.args_of("List") {
        Some([k, parts @ ..]) => matches!(k.as_str(), Some("series" | "parallel")) && parts.len() > 1 && parts.iter().all(fits),
        _ => e.as_str().is_some() || ["ohm", "F", "H"].iter().any(|u| is(e, u)),
    }
}
/// `CircuitDrawing[circuit, Source -> 12 V]`
pub fn circuit(cx: &mut Cx, a: &[Expr]) -> R {
    if !fits(&a[0]) {
        return cx.refuse(No::Input, "A circuit is one part, or {\"series\", a, b} and {\"parallel\", a, b} with parts or circuits in it. A part is a value in ohm, F or H, or a name for a diode");
    }
    if count(&a[0]) > 24 {
        return cx.refuse(No::Unsupported, "A picture has room for 24 parts");
    }
    let source = if a[1].is_sym("None") { None } else { number(cx, &a[1], "V")?; Some(&a[1]) };
    let [w, h] = size(&a[0]);
    let (left, right, low) = (-1.0, w + 1.0, -h / 2.0 - if source.is_some() { 2.2 } else { 0.4 });
    let mut p = Picture::new([left - 0.8, right + 0.8], [low - if source.is_some() { 0.9 } else { 0.0 }, h / 2.0 + 0.5]);
    p = part(p, &a[0], 0.0, 0.0, w).line([[left, 0.0], [0.0, 0.0]], "ink", 1.5).line([[w, 0.0], [right, 0.0]], "ink", 1.5);
    let parts = count(&a[0]);
    let say: Say = if let Some(u) = source {
        // The long stroke of a battery is its plus pole, on the left, where the current begins
        let mid = w / 2.0;
        p = p.line([[left, 0.0], [left, low], [mid - 0.12, low]], "ink", 1.5).line([[right, 0.0], [right, low], [mid + 0.12, low]], "ink", 1.5);
        p = p.line([[mid - 0.12, low - 0.5], [mid - 0.12, low + 0.5]], "ink", 1.5).line([[mid + 0.12, low - 0.25], [mid + 0.12, low + 0.25]], "ink", 4.0);
        p = p.text([mid - 0.5, low + 0.45], "+", "ink", 0).text([mid, low - 0.75], short(u), "ink", 0);
        say!("A circuit with a source of {u} and {n} parts", u = u, n = parts)
    } else {
        p = p.circle([left, 0.0], 0.1, "ink", 1.5).circle([right, 0.0], 0.1, "ink", 1.5);
        say!("A circuit with {n} parts between two ends", n = parts)
    };
    Ok(Out::Done(p.say(say).done()))
}
/// How a capacitor fills and empties: the share of the voltage against the time, for five time constants.
pub fn charging(cx: &mut Cx, a: &[Expr]) -> R {
    let tau = above(cx, &a[0], "s")?.to_f64();
    let n = cx.fine(200);
    let curve = |f: fn(f64) -> f64| (0..=n).map(move |k| { let t = 5.0 * k as f64 / n as f64; [t, f(t)] });
    let mut p = Picture::new([-0.75, 5.6], [-0.16, 1.16]).option("stretch", Expr::sym("True"));
    for k in 0..=5 {
        let x = k as f64;
        p = p.line([[x, 0.0], [x, 1.0]], "faint", 1.0).text([x, -0.09], short(&crate::read::neat(quod_num::Rat::from_f64(k as f64 * tau).unwrap_or_else(quod_num::Rat::zero), "s")), "dim", 0);
    }
    for k in 0..=4 {
        let y = k as f64 / 4.0;
        p = p.line([[0.0, y], [5.0, y]], "faint", 1.0).text([-0.1, y], format!("{} %", 25 * k), "dim", -1);
    }
    p = p.line(curve(|t| 1.0 - (-t).exp()), "series1", 2.5).line(curve(|t| (-t).exp()), "series2", 2.5);
    p = p.text([2.1, 0.96], "charging", "series1", 1).text([2.1, 0.2], "emptying", "series2", 1).disc([1.0, 1.0 - (-1f64).exp()], 0.05, "series1");
    Ok(Out::Done(p.say(say!("The voltage of a capacitor while it is charged and while it empties. After one time constant, {t}, it has 63 %, after five more than 99 %", t = &a[0])).done()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn room_for_every_part() {
        let list = Expr::list;
        let r = |n: i64| quod_area::unit::quantity(Expr::from(n), "ohm");
        let both = list(vec![Expr::str("parallel"), r(1), r(2)]);
        assert_eq!(size(&both), [4.0, 3.2]);
        assert_eq!(size(&list(vec![Expr::str("series"), r(1), both])), [7.0, 3.2]);
        assert_eq!(short(&quod_area::unit::quantity(Expr::rat(quod_num::Rat::frac(4700, 1000)), "kohm")), "4.7 kΩ");
    }
}
