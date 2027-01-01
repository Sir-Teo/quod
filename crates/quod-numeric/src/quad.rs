//! Definite integrals. [`integrate`] is fast adaptive Gauss-Kronrod (Piessens et al., QUADPACK)
//! with tanh-sinh as a second opinion for endpoint singularities; [`enclose`] proves bounds
//! with interval Taylor polynomials and their exact remainder term.
use crate::iv::Iv;
use crate::prog::Program;
use crate::taylor::Series;
use crate::{bad, no, Kind, Status, R};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Clone, Debug)]
pub struct Integral {
    pub value: f64,
    /// Estimated absolute error (not a proven bound).
    pub error: f64,
    pub evals: usize,
    pub status: Status,
}
// Kronrod nodes and weights for 21 points; the odd-numbered nodes are the 10-point Gauss rule.
const XK: [f64; 11] = [
    0.995_657_163_025_808_1, 0.973_906_528_517_171_7, 0.930_157_491_355_708_2, 0.865_063_366_688_984_5, 0.780_817_726_586_416_9,
    0.679_409_568_299_024_4, 0.562_757_134_668_604_7, 0.433_395_394_129_247_2, 0.294_392_862_701_460_2, 0.148_874_338_981_631_22, 0.0,
];
const WK: [f64; 11] = [
    0.011_694_638_867_371_874, 0.032_558_162_307_964_725, 0.054_755_896_574_351_995, 0.075_039_674_810_919_96, 0.093_125_454_583_697_6,
    0.109_387_158_802_297_64, 0.123_491_976_262_065_84, 0.134_709_217_311_473_34, 0.142_775_938_577_060_09, 0.147_739_104_901_338_49,
    0.149_445_554_002_916_9,
];
const WG: [f64; 5] = [0.066_671_344_308_688_14, 0.149_451_349_150_580_6, 0.219_086_362_515_982_04, 0.269_266_719_309_996_35, 0.295_524_224_714_752_87];

struct Panel {
    a: f64,
    b: f64,
    v: f64,
    e: f64,
    /// Rounding alone may cause this much of `e`.
    floor: f64,
}
impl PartialEq for Panel {
    fn eq(&self, o: &Panel) -> bool {
        self.e == o.e
    }
}
impl Eq for Panel {}
impl PartialOrd for Panel {
    fn partial_cmp(&self, o: &Panel) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Panel {
    fn cmp(&self, o: &Panel) -> Ordering {
        self.e.total_cmp(&o.e)
    }
}
fn gk21(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> Panel {
    let (m, h) = (0.5 * (a + b), 0.5 * (b - a));
    let fm = f(m);
    let (mut k, mut g, mut abs) = (WK[10] * fm, 0.0, WK[10] * fm.abs());
    let mut vals = [(0.0, 0.0); 10];
    for i in 0..10 {
        let (x, y) = (f(m - h * XK[i]), f(m + h * XK[i]));
        vals[i] = (x, y);
        k += WK[i] * (x + y);
        abs += WK[i] * (x.abs() + y.abs());
        if i % 2 == 1 {
            g += WG[i / 2] * (x + y);
        }
    }
    let mean = 0.5 * k;
    let asc = vals.iter().enumerate().fold(WK[10] * (fm - mean).abs(), |s, (i, (x, y))| s + WK[i] * ((x - mean).abs() + (y - mean).abs())) * h.abs();
    let mut e = ((k - g) * h).abs();
    if asc != 0.0 && e != 0.0 {
        e = asc * (200.0 * e / asc).powf(1.5).min(1.0);
    }
    let floor = 50.0 * f64::EPSILON * abs * h.abs();
    Panel { a, b, v: k * h, e: e.max(floor), floor }
}
/// Ranges with infinite ends are mapped to a finite one.
fn finite_range<'a>(f: &'a dyn Fn(f64) -> f64, a: f64, b: f64) -> (Box<dyn Fn(f64) -> f64 + 'a>, f64, f64) {
    match (a.is_finite(), b.is_finite()) {
        (true, true) => (Box::new(f), a, b),
        // x = a + (1-t)/t keeps full resolution next to infinity
        (true, false) => (Box::new(move |t| f(a + (1.0 - t) / t) / (t * t)), 0.0, 1.0),
        (false, true) => (Box::new(move |t| f(b - (1.0 - t) / t) / (t * t)), 0.0, 1.0),
        _ => (Box::new(move |t| (f((1.0 - t) / t) + f((t - 1.0) / t)) / (t * t)), 0.0, 1.0),
    }
}
/// Integrate f from a to b (infinite ends allowed) to the given relative/absolute tolerance.
pub fn integrate(f: &dyn Fn(f64) -> f64, a: f64, b: f64, rtol: f64, atol: f64) -> R<Integral> {
    integrate_noisy(f, None, a, b, rtol, atol)
}
/// The same, with a bound for the rounding error in each value of f added to the error estimate.
pub(crate) fn integrate_noisy(f: &dyn Fn(f64) -> f64, noise: Option<&dyn Fn(f64) -> f64>, a: f64, b: f64, rtol: f64, atol: f64) -> R<Integral> {
    if a.is_nan() || b.is_nan() || !(rtol >= 0.0 && atol >= 0.0) {
        return bad("The limits of the integral must be numbers.");
    }
    if a == b && a.is_infinite() {
        return bad("Both limits are the same infinity, which is not a range.");
    }
    if a == b {
        return Ok(Integral { value: 0.0, error: 0.0, evals: 0, status: Status::exact("The range is empty.") });
    }
    if a > b {
        let mut r = integrate_noisy(f, noise, b, a, rtol, atol)?;
        r.value = -r.value;
        return Ok(r);
    }
    let rtol = rtol.max(1e-14);
    let (g, lo, hi) = finite_range(f, a, b);
    let g: &dyn Fn(f64) -> f64 = &*g;
    let mut heap = BinaryHeap::new();
    // Uneven starting panels so that periodic functions cannot fool every node at once.
    let cuts = [0.0, 0.127, 0.3711, 0.6173, 0.8429, 1.0];
    for w in cuts.windows(2) {
        heap.push(gk21(g, lo + (hi - lo) * w[0], if w[1] == 1.0 { hi } else { lo + (hi - lo) * w[1] }));
    }
    let mut evals = 21 * 5;
    // Overflow can turn a value into a silent zero, so an unlimited rounding error is a refusal.
    const TOO_LARGE: &str = "Rounding inside the formula swamps its values on this range, so they cannot be trusted.";
    let rounding = |ps: &mut dyn Iterator<Item = (f64, f64)>| {
        noise.map_or(0.0, |n| {
            let (n, ..) = finite_range(n, a, b);
            ps.map(|(x, y)| gk21(&*n, x, y).v).map(|v| if v.is_nan() { f64::INFINITY } else { v }).sum::<f64>()
        })
    };
    let (mut v, mut e, mut floor) = (0.0, f64::INFINITY, 0.0);
    let mut broken = false;
    for i in 0..2000 {
        crate::go_on()?;
        if i % 50 == 0 || i < 20 {
            (v, e, floor) = heap.iter().fold((0.0, 0.0, 0.0), |(v, e, f), p| (v + p.v, e + p.e, f + p.floor));
        }
        if !v.is_finite() || !e.is_finite() {
            broken = true;
            break;
        }
        if e <= atol.max(rtol * v.abs()).max(1.5 * floor) {
            break;
        }
        let p = heap.pop().unwrap();
        let m = 0.5 * (p.a + p.b);
        if p.b - p.a < 1e-13 * (hi - lo) || m <= p.a || m >= p.b {
            heap.push(p);
            broken = true;
            break;
        }
        let (l, r) = (gk21(g, p.a, m), gk21(g, m, p.b));
        evals += 42;
        (v, e) = (v + l.v + r.v - p.v, e + l.e + r.e - p.e);
        heap.push(l);
        heap.push(r);
    }
    let goal = atol.max(rtol * v.abs()).max(1.5 * floor);
    if !broken && e <= goal {
        let r = rounding(&mut heap.iter().map(|p| (p.a, p.b)));
        // `floor` is 50 eps times the integral of |f|: rounding may cost digits, not all of them.
        if !(r <= atol.max(1e-6 / f64::EPSILON * floor)) {
            return no(Kind::NotConverged, TOO_LARGE);
        }
        let e = e + r;
        return Ok(Integral { value: v, error: e, evals, status: Status::estimate(format!("Two rules of different accuracy agree; the estimated error is {e:.0e}.")) });
    }
    // Singular somewhere: a rule that is immune to singular endpoints, split at the bad spots.
    let mut spots = vec![lo, hi];
    let mut ps: Vec<Panel> = heap.into_vec();
    ps.sort_by(|a, b| if b.e.is_nan() { Ordering::Greater } else { b.e.total_cmp(&a.e) });
    for p in ps.iter().take(4).filter(|p| !p.e.is_finite() || p.e > 1e-3 * goal) {
        // Locate an interior singularity by the steepest growth inside the panel.
        let s = worst(g, p.a, p.b);
        if s > lo + 1e-9 * (hi - lo) && s < hi - 1e-9 * (hi - lo) && !spots.iter().any(|x| (x - s).abs() < 1e-6 * (hi - lo)) {
            spots.push(s);
        }
    }
    spots.sort_by(|a, b| a.total_cmp(b));
    let (mut sv, mut se) = (0.0, 0.0);
    for w in spots.windows(2) {
        let (x, y, n) = tanh_sinh(g, w[0], w[1]);
        evals += n;
        sv += x;
        se += y;
    }
    if spots.windows(2).any(|w| (1..20).any(|k| g(w[0] + (w[1] - w[0]) * k as f64 / 20.0).is_nan())) {
        return no(Kind::Undefined, "The function has no real value, or one too large for ordinary decimals, on part of the range.");
    }
    if !rounding(&mut spots.windows(2).map(|w| (w[0], w[1]))).is_finite() {
        return no(Kind::NotConverged, TOO_LARGE);
    }
    let loose = atol.max(rtol.max(1e-10) * sv.abs());
    // The two methods must agree unless Gauss-Kronrod broke down completely.
    let agree = !v.is_finite() || !e.is_finite() || (v - sv).abs() <= 10.0 * (e + se) + loose;
    if sv.is_finite() && se <= loose.max(1e-7 * sv.abs()) && agree {
        return Ok(Integral { value: sv, error: se.max((sv * 1e-15).abs()), evals, status: Status::estimate(format!("The function is singular or very steep somewhere; a rule made for that gives an estimated error of {se:.0e}.")) });
    }
    no(Kind::NotConverged, "The integral did not settle: it may be infinite, or the function may oscillate or jump too wildly.")
}
/// Where |f| peaks inside a short panel, by repeated zooming.
fn worst(f: &dyn Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    for _ in 0..60 {
        let h = (b - a) / 16.0;
        let score = |x: f64| {
            let v = f(x).abs();
            if v.is_nan() { f64::INFINITY } else { v }
        };
        let k = (0..=16).fold(0, |k, i| if score(a + h * i as f64) > score(a + h * k as f64) { i } else { k });
        let c = a + h * k as f64;
        if !(h > 0.0) || c - h == c {
            break;
        }
        (a, b) = ((c - h).max(a), (c + h).min(b));
    }
    let m = 0.5 * (a + b);
    // Snap to a neat number such as 0 or 1/2 when it is within reach.
    let r = (m * 1e6).round() / 1e6;
    if (r - m).abs() < 1e-7 * (1.0 + m.abs()) { r } else { m }
}
/// Double-exponential rule on (a, b) (Takahasi & Mori 1974): (value, error estimate, evaluations).
pub fn tanh_sinh(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> (f64, f64, usize) {
    let half = std::f64::consts::FRAC_PI_2;
    let w = b - a;
    let mut n = 0;
    // Outermost evaluated point on each side and the size of its term: what lies beyond is lost.
    let mut edge = [(0.0f64, 0.0f64); 2];
    let mut lost = 0;
    // Distance from the nearer end is computed directly, so singular ends keep full precision.
    let mut term = |t: f64| -> f64 {
        let u = half * t.sinh();
        let q = 1.0 / (1.0 + (2.0 * u.abs()).exp()); // fraction of the range from the nearer end
        let x = if t < 0.0 { a + w * q } else { b - w * q };
        if x <= a || x >= b {
            return 0.0;
        }
        n += 1;
        let c = u.cosh();
        let v = f(x) * half * t.cosh() / (c * c) * 0.5 * w;
        let side = &mut edge[(t > 0.0) as usize];
        if t.abs() > side.0 {
            *side = (t.abs(), v.abs());
        }
        if v.is_finite() {
            return v;
        }
        lost += 1;
        0.0
    };
    let mut h = 0.5;
    let mut s: f64 = (-13..=13).map(|k| term(k as f64 * h)).sum();
    let (mut old, mut d_old) = (s * h, f64::INFINITY);
    let mut err = f64::INFINITY;
    for _ in 0..8 {
        h *= 0.5;
        let m = (6.6 / h) as i64;
        s += (-m..=m).filter(|k| k % 2 != 0).map(|k| term(k as f64 * h)).sum::<f64>();
        let v = s * h;
        let d = (v - old).abs();
        // Errors roughly square at each halving; be more careful than that.
        err = (d * 0.1).max(1e-15 * v.abs()).max(if d_old > 0.0 { d * (d / d_old).min(1.0) } else { 0.0 });
        (old, d_old) = (v, d);
        if d <= 1e-14 * v.abs() {
            break;
        }
    }
    // One bad point may be a removable gap; several mean the function is not there.
    (old, if lost > 2 { f64::INFINITY } else { err + edge[0].1 + edge[1].1 }, n)
}

#[derive(Clone, Debug)]
pub struct Enclosure {
    pub value: Iv,
    pub panels: usize,
    /// Where the range was cut: finely where the function is hard, coarsely elsewhere.
    pub cuts: Vec<f64>,
    pub status: Status,
}
/// Proven bounds for the integral of the first output of `p` (one variable) over [a, b].
///
/// On each panel the function is expanded about the centre; the remainder is the next Taylor
/// coefficient over the whole panel, so the bound is exact mathematics, not an estimate.
pub fn enclose(p: &Program, a: Iv, b: Iv, tol: f64, max_panels: usize) -> R<Enclosure> {
    if p.n_vars() != 1 {
        return bad("The integrand must depend on exactly one variable.");
    }
    if !(a.is_bounded() && b.is_bounded()) || a.is_empty() || b.is_empty() {
        return bad("Proven bounds need finite limits.");
    }
    if a.lo() > b.hi() {
        let mut r = enclose(p, b, a, tol, max_panels)?;
        r.value = r.value.neg();
        return Ok(r);
    }
    const K: usize = 16;
    let low = p.lowered().ok();
    // A bounded jump does no harm to an integral; it only needs more, cheaper panels.
    let jumpy = p.jumps_allowed();
    let max_panels = if jumpy.is_some() { max_panels * 20 } else { max_panels };
    let p = jumpy.as_ref().unwrap_or(p);
    let (lo, hi) = (a.mid(), b.mid());
    if lo > hi {
        return bad("The limits are too close together to tell which is larger.");
    }
    let range = |x: Iv| p.eval_iv(&[x])[0];
    let panel = |l: f64, h: f64| -> Option<Iv> {
        let x = Iv::new(l, h);
        let w = Iv::from(h).sub(Iv::from(l));
        let v = range(x);
        if v.is_empty() || !v.is_ok() || !v.is_bounded() {
            return None;
        }
        let crude = v.mul(w);
        let Some(q) = &low else { return Some(crude) };
        let m = x.mid();
        let coeffs = |t: Iv, k: usize| {
            let mut s = Series::<Iv>::new(q);
            (0..=k).for_each(|k| s.step(k, |_| if k == 0 { t } else { Iv::from((k == 1) as u8 as f64) }));
            (0..=k).map(|k| s.out(0, k)).collect::<Vec<_>>()
        };
        let (c, r) = (coeffs(Iv::from(m), K - 1), coeffs(x, K)[K]);
        let (u, d) = (Iv::from(h).sub(Iv::from(m)), Iv::from(l).sub(Iv::from(m)));
        let mut s = Iv::ZERO;
        for k in (0..=K).rev() {
            let ck = if k == K { r } else { c[k] };
            if !ck.is_ok() || !ck.is_bounded() {
                return Some(crude);
            }
            if k == K {
                // K is even, so (x-m)^K >= 0 and the remainder coefficient may be pulled out.
                s = s.add(r.mul(u.powi(K as i32 + 1).sub(d.powi(K as i32 + 1))).div(Iv::from(K as f64 + 1.0)));
            } else {
                s = s.add(ck.mul(u.powi(k as i32 + 1).sub(d.powi(k as i32 + 1))).div(Iv::from(k as f64 + 1.0)));
            }
        }
        let t = s.meet(&crude);
        Some(if t.is_empty() { crude } else { t })
    };
    struct P(f64, f64, f64, Option<Iv>);
    impl PartialEq for P {
        fn eq(&self, o: &P) -> bool {
            self.2 == o.2
        }
    }
    impl Eq for P {}
    impl PartialOrd for P {
        fn partial_cmp(&self, o: &P) -> Option<Ordering> {
            Some(self.cmp(o))
        }
    }
    impl Ord for P {
        fn cmp(&self, o: &P) -> Ordering {
            self.2.total_cmp(&o.2)
        }
    }
    let mk = |l: f64, h: f64| {
        let v = panel(l, h);
        P(l, h, v.map_or(f64::INFINITY, |v| v.width()), v)
    };
    let mut heap = BinaryHeap::from([mk(lo, hi)]);
    let mut n = 1;
    let sum = |h: &BinaryHeap<P>| h.iter().fold(Iv::ZERO, |s, p| s.add(p.3.unwrap_or(Iv::ALL)));
    while n < max_panels {
        crate::go_on()?;
        if n % 16 == 0 || n < 16 {
            let total = sum(&heap);
            if total.is_bounded() && total.width() <= tol * (1.0 + total.mag()) {
                break;
            }
        }
        let p = heap.pop().unwrap();
        let m = 0.5 * (p.0 + p.1);
        if m <= p.0 || m >= p.1 || p.1 - p.0 < 1e-12 * (hi - lo) {
            let at = p.0;
            heap.push(p);
            if !sum(&heap).is_bounded() {
                return no(Kind::Undefined, format!("The function is not (provably) finite and continuous near {at:?}, so no bounds can be proved."));
            }
            break;
        }
        heap.push(mk(p.0, m));
        heap.push(mk(m, p.1));
        n += 1;
    }
    let mut total = sum(&heap);
    // Limits such as pi are themselves tiny intervals.
    for (e, c) in [(a, lo), (b, hi)] {
        let w = e.sub(Iv::from(c)).abs();
        if w.hi() > 0.0 {
            let v = range(e);
            if !v.is_ok() || !v.is_bounded() {
                return no(Kind::Undefined, "The function is not defined around one of the limits.");
            }
            total = total.add(v.mul(Iv::new(-w.hi(), w.hi())));
        }
    }
    if !total.is_bounded() {
        return no(Kind::Budget, "The work limit was reached before any finite bounds could be proved.");
    }
    let mut cuts: Vec<f64> = heap.iter().map(|p| p.0).chain([hi]).collect();
    cuts.sort_by(f64::total_cmp);
    Ok(Enclosure { value: total, panels: n, cuts, status: Status::enclosed(format!("The exact integral provably lies inside these limits (width {:.0e}).", total.width().abs())) })
}
