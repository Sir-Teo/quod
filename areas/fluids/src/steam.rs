//! Water and steam by the industrial formulation IAPWS-IF97: from two known quantities to all others.
//!
//! Source: International Association for the Properties of Water and Steam, IAPWS R7-97(2012), read on 26 December 2026.
//! "Publication in whole or in part is allowed in all countries provided that attribution is given to the International
//! Association for the Properties of Water and Steam." The coefficients were taken from the text of the release by a program.
//! Viscosity: IAPWS R12-08, surface tension: IAPWS R1-76(2014), with the same terms.
//!
//! Only the basic equations are here. What the release gives as "backward equations" is found by halving an interval, so
//! that both ways agree to the last digits; the check values of those equations serve as tests.
//! Inside: K, Pa, m^3/kg, J/kg, J/(kg K), m/s.

type Term = (i32, i32, f64);
const ONE: [Term; 34] = [
    (0, -2, 0.14632971213167), (0, -1, -0.84548187169114), (0, 0, -3.756360367204), (0, 1, 3.3855169168385), (0, 2, -0.95791963387872), (0, 3, 0.15772038513228),
    (0, 4, -0.016616417199501), (0, 5, 0.00081214629983568), (1, -9, 0.00028319080123804), (1, -7, -0.00060706301565874), (1, -1, -0.018990068218419), (1, 0, -0.032529748770505),
    (1, 1, -0.021841717175414), (1, 3, -5.283835796993e-05), (2, -3, -0.00047184321073267), (2, 0, -0.00030001780793026), (2, 1, 4.7661393906987e-05), (2, 3, -4.4141845330846e-06),
    (2, 17, -7.2694996297594e-16), (3, -4, -3.1679644845054e-05), (3, 0, -2.8270797985312e-06), (3, 6, -8.5205128120103e-10), (4, -5, -2.2425281908e-06), (4, -2, -6.5171222895601e-07),
    (4, 10, -1.4341729937924e-13), (5, -8, -4.0516996860117e-07), (8, -11, -1.2734301741641e-09), (8, -6, -1.7424871230634e-10), (21, -29, -6.8762131295531e-19), (23, -31, 1.4478307828521e-20),
    (29, -38, 2.6335781662795e-23), (30, -39, -1.1947622640071e-23), (31, -40, 1.8228094581404e-24), (32, -41, -9.3537087292458e-26),
];
const TWO_GAS: [(i32, f64); 9] = [
    (0, -9.6927686500217), (1, 10.086655968018), (-5, -0.005608791128302), (-4, 0.071452738081455), (-3, -0.40710498223928), (-2, 1.4240819171444),
    (-1, -4.383951131945), (2, -0.28408632460772), (3, 0.021268463753307),
];
const TWO: [Term; 43] = [
    (1, 0, -0.0017731742473213), (1, 1, -0.017834862292358), (1, 2, -0.045996013696365), (1, 3, -0.057581259083432), (1, 6, -0.05032527872793), (2, 1, -3.3032641670203e-05),
    (2, 2, -0.00018948987516315), (2, 4, -0.0039392777243355), (2, 7, -0.043797295650573), (2, 36, -2.6674547914087e-05), (3, 0, 2.0481737692309e-08), (3, 1, 4.3870667284435e-07),
    (3, 3, -3.227767723857e-05), (3, 6, -0.0015033924542148), (3, 35, -0.040668253562649), (4, 1, -7.8847309559367e-10), (4, 2, 1.2790717852285e-08), (4, 3, 4.8225372718507e-07),
    (5, 7, 2.2922076337661e-06), (6, 3, -1.6714766451061e-11), (6, 16, -0.0021171472321355), (6, 35, -23.895741934104), (7, 0, -5.905956432427e-18), (7, 11, -1.2621808899101e-06),
    (7, 25, -0.038946842435739), (8, 8, 1.1256211360459e-11), (8, 36, -8.2311340897998), (9, 13, 1.9809712802088e-08), (10, 4, 1.0406965210174e-19), (10, 10, -1.0234747095929e-13),
    (10, 14, -1.0018179379511e-09), (16, 29, -8.0882908646985e-11), (16, 50, 0.10693031879409), (18, 57, -0.33662250574171), (20, 20, 8.9185845355421e-25), (20, 35, 3.0629316876232e-13),
    (20, 48, -4.2002467698208e-06), (21, 21, -5.9056029685639e-26), (22, 53, 3.7826947613457e-06), (23, 39, -1.2768608934681e-15), (24, 26, 7.3087610595061e-29), (24, 40, 5.5414715350778e-17),
    (24, 58, -9.436970724121e-07),
];
const THREE: [Term; 39] = [
    (0, 0, -15.732845290239), (0, 1, 20.944396974307), (0, 2, -7.6867707878716), (0, 7, 2.6185947787954), (0, 10, -2.808078114862), (0, 12, 1.2053369696517),
    (0, 23, -0.0084566812812502), (1, 2, -1.2654315477714), (1, 6, -1.1524407806681), (1, 15, 0.88521043984318), (1, 17, -0.64207765181607), (2, 0, 0.38493460186671),
    (2, 2, -0.85214708824206), (2, 6, 4.8972281541877), (2, 7, -3.0502617256965), (2, 22, 0.039420536879154), (2, 26, 0.12558408424308), (3, 0, -0.2799932969871),
    (3, 2, 1.389979956946), (3, 4, -2.018991502357), (3, 16, -0.0082147637173963), (3, 26, -0.47596035734923), (4, 0, 0.0439840744735), (4, 2, -0.44476435428739),
    (4, 4, 0.90572070719733), (4, 26, 0.70522450087967), (5, 1, 0.10770512626332), (5, 3, -0.32913623258954), (5, 26, -0.50871062041158), (6, 0, -0.022175400873096),
    (6, 2, 0.094260751665092), (6, 26, 0.16436278447961), (7, 2, -0.013503372241348), (8, 26, -0.014834345352472), (9, 2, 0.00057922953628084), (9, 26, 0.0032308904703711),
    (10, 0, 8.0964802996215e-05), (10, 1, -0.00016557679795037), (11, 26, -4.4923899061815e-05),
];
const THREE_LOG: f64 = 1.0658070028513;
const FOUR: [f64; 10] = [
    1167.0521452767, -724213.16703206, -17.073846940092, 12020.82470247, -3232555.0322333, 14.91510861353,
    -4823.2657361591, 405113.40542057, -0.23855557567849, 650.17534844798,
];
const FIVE_GAS: [(i32, f64); 6] = [
    (0, -13.179983674201), (1, 6.8540841634434), (-3, -0.024805148933466), (-2, 0.36901534980333), (-1, -3.1161318213925), (2, -0.32961626538917),
];
const FIVE: [Term; 6] = [
    (1, 1, 0.0015736404855259), (1, 2, 0.00090153761673944), (1, 3, -0.0050270077677648), (2, 3, 2.2440037409485e-06), (2, 9, -4.1163275453471e-06), (3, 7, 3.7919454822955e-08),
];
const R: f64 = 461.526;
pub const TC: f64 = 647.096;
pub const PC: f64 = 22.064e6;
/// The pressure where water, ice and steam meet, and 0 °C, where the formulation begins.
pub const LEAST: f64 = 273.15;
pub const MOST: f64 = 2273.15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Liquid,
    Vapour,
    /// Both together, with the share of steam.
    Wet(f64),
    /// Above the critical point, where the two are the same.
    Dense,
}
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub t: f64,
    pub p: f64,
    pub v: f64,
    pub h: f64,
    pub s: f64,
    /// Heat capacities and the speed of sound have no meaning for a mixture of water and steam: NaN.
    pub cp: f64,
    pub cv: f64,
    pub w: f64,
    pub phase: Phase,
}

// ---------- the five regions ----------

/// The line between water and steam, region 4.
pub fn boils_under(t: f64) -> f64 {
    let n = &FOUR;
    let x = t + n[8] / (t - n[9]);
    let (a, b, c) = (x * x + n[0] * x + n[1], n[2] * x * x + n[3] * x + n[4], n[5] * x * x + n[6] * x + n[7]);
    (2.0 * c / (-b + (b * b - 4.0 * a * c).sqrt())).powi(4) * 1e6
}
pub fn boils_at(p: f64) -> f64 {
    let (n, b) = (&FOUR, (p / 1e6).powf(0.25));
    let (e, f, g) = (b * b + n[2] * b + n[5], n[0] * b * b + n[3] * b + n[6], n[1] * b * b + n[4] * b + n[7]);
    let d = 2.0 * g / (-f - (f * f - 4.0 * e * g).sqrt());
    (n[9] + d - ((n[9] + d).powi(2) - 4.0 * (n[8] + n[9] * d)).sqrt()) / 2.0
}
/// The edge between steam and the dense fluid of region 3.
fn edge(t: f64) -> f64 {
    (348.05185628969 - 1.1671859879975 * t + 0.0010192970039326 * t * t) * 1e6
}
/// Of a sum of terms n x^i y^j: the value and its derivatives by x, xx, y, yy and xy.
fn sum(terms: &[Term], x: f64, y: f64, inner: f64) -> [f64; 6] {
    let mut g = [0.0; 6];
    for &(i, j, n) in terms {
        let (a, b, i, j) = (n * x.powi(i), y.powi(j), i as f64, j as f64);
        g[0] += a * b;
        g[1] += a * b * i / x * inner;
        g[2] += a * b * i * (i - 1.0) / (x * x);
        g[3] += a * b * j / y;
        g[4] += a * b * j * (j - 1.0) / (y * y);
        g[5] += a * b * i * j / (x * y) * inner;
    }
    g
}
/// From the Gibbs energy as a function of pressure and temperature: `g` holds it and its derivatives, `x` and `y` are the
/// reduced pressure and the reduced inverse temperature.
fn gibbs(g: [f64; 6], x: f64, y: f64, p: f64, t: f64, phase: Phase) -> State {
    let q = g[1] - y * g[5];
    State {
        t, p, phase,
        v: x * g[1] * R * t / p, h: y * g[3] * R * t, s: (y * g[3] - g[0]) * R, cp: -y * y * g[4] * R,
        cv: (-y * y * g[4] + q * q / g[2]) * R,
        w: (R * t * g[1] * g[1] / (q * q / (y * y * g[4]) - g[2])).sqrt(),
    }
}
fn one(p: f64, t: f64) -> State {
    let (x, y) = (p / 16.53e6, 1386.0 / t);
    // 7.1 - x falls when x grows
    gibbs(sum(&ONE, 7.1 - x, y - 1.222, -1.0), x, y, p, t, Phase::Liquid)
}
fn gas(ideal: &[(i32, f64)], terms: &[Term], star: f64, shift: f64, p: f64, t: f64) -> State {
    let (x, y) = (p / 1e6, star / t);
    let mut g = sum(terms, x, y - shift, 1.0);
    g[0] += x.ln();
    g[1] += 1.0 / x;
    g[2] -= 1.0 / (x * x);
    for &(j, n) in ideal {
        let (b, j) = (n * y.powi(j), j as f64);
        g[0] += b;
        g[3] += b * j / y;
        g[4] += b * j * (j - 1.0) / (y * y);
    }
    gibbs(g, x, y, p, t, if t > TC && p > PC { Phase::Dense } else { Phase::Vapour })
}
/// The dense fluid around the critical point, from its density.
fn three(d: f64, t: f64) -> State {
    let (x, y) = (d / 322.0, TC / t);
    let mut g = sum(&THREE, x, y, 1.0);
    g[0] += THREE_LOG * x.ln();
    g[1] += THREE_LOG / x;
    g[2] -= THREE_LOG / (x * x);
    let q = x * g[1] - x * y * g[5];
    let (cv, r) = (-y * y * g[4], 2.0 * x * g[1] + x * x * g[2]);
    State {
        t, p: x * g[1] * d * R * t, v: 1.0 / d, h: (y * g[3] + x * g[1]) * R * t, s: (y * g[3] - g[0]) * R, cv: cv * R, cp: (cv + q * q / r) * R,
        w: (R * t * (r + q * q / cv)).sqrt(), phase: if t > TC { Phase::Dense } else if d > 322.0 { Phase::Liquid } else { Phase::Vapour },
    }
}
/// The density in region 3. Below the critical temperature a pressure belongs to two of them, and a third between them that
/// does not last: the water is met first from the dense side, the steam from the thin one.
fn dense(p: f64, t: f64, liquid: bool) -> State {
    let more = |d: f64| three(d, t).p > p;
    let (mut a, step) = if liquid { (765.0, -2.0) } else { (100.0, 2.0) };
    while more(a + step) == liquid && (100.0..=770.0).contains(&(a + step)) { a += step }
    let (mut a, mut b) = (a, a + step);
    for _ in 0..50 {
        let m = (a + b) / 2.0;
        if more(m) == liquid { a = m } else { b = m }
    }
    three((a + b) / 2.0, t)
}

// ---------- any state ----------

/// Water or steam at a pressure and a temperature; `liquid` decides on the line between them and near it.
fn single(p: f64, t: f64, liquid: bool) -> State {
    let mut s = if t > 1073.15 { gas(&FIVE_GAS, &FIVE, 1000.0, 0.0, p, t) }
        else if t <= 623.15 { if liquid { one(p, t) } else { gas(&TWO_GAS, &TWO, 540.0, 0.5, p, t) } }
        else if t > 863.15 || p <= edge(t) { gas(&TWO_GAS, &TWO, 540.0, 0.5, p, t) }
        else { dense(p, t, liquid) };
    s.p = p;
    s
}
/// Steam of little pressure, as it is in air. Its equation goes on a little below 0 °C, where it is nearly an ideal gas.
pub fn thin(p: f64, t: f64) -> State {
    gas(&TWO_GAS, &TWO, 540.0, 0.5, p, t)
}
/// Why there is no answer.
#[derive(Debug, PartialEq)]
pub enum Out {
    /// Too cold, too hot or too much pressure for the formulation.
    Range,
    /// The two values do not go together: nothing in the range has them.
    Never,
}
fn within(p: f64, t: f64) -> Result<(), Out> {
    let top = if t > 1073.15 { 50e6 } else { 100e6 };
    if (LEAST..=MOST).contains(&t) && p > 0.0 && p <= top { Ok(()) } else { Err(Out::Range) }
}
pub fn at(p: f64, t: f64) -> Result<State, Out> {
    within(p, t)?;
    Ok(single(p, t, t < TC && p >= boils_under(t)))
}
/// Water and steam side by side at a pressure below the critical one.
pub fn pair(p: f64) -> [State; 2] {
    let t = boils_at(p);
    [single(p, t, true), single(p, t, false)]
}
pub fn wet(p: f64, x: f64) -> State {
    let [a, b] = pair(p);
    let mix = |a: f64, b: f64| a + x * (b - a);
    if x == 0.0 { a } else if x == 1.0 { b } else { State { v: mix(a.v, b.v), h: mix(a.h, b.h), s: mix(a.s, b.s), cp: f64::NAN, cv: f64::NAN, w: f64::NAN, phase: Phase::Wet(x), ..a } }
}
/// The state at a pressure where `of` has this value. `of` grows with the temperature: enthalpy, entropy, volume.
pub fn with(p: f64, of: fn(&State) -> f64, value: f64) -> Result<State, Out> {
    within(p, LEAST)?;
    let top = if p > 50e6 { 1073.15 } else { MOST };
    let (mut lo, mut hi, mut liquid) = (LEAST, top, true);
    if (611.213..PC).contains(&p) {
        let [a, b] = pair(p);
        let x = (value - of(&a)) / (of(&b) - of(&a));
        if (0.0..=1.0).contains(&x) { return Ok(wet(p, x)) }
        if x < 0.0 { hi = a.t } else { (lo, liquid) = (a.t, false) }
    } else if p < PC { liquid = false }
    let find = |t: f64| single(p, t, liquid && t < TC);
    if value < of(&find(lo)) || value > of(&find(hi)) { return Err(Out::Never) }
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        if of(&find(m)) < value { lo = m } else { hi = m }
    }
    Ok(find((lo + hi) / 2.0))
}
/// The state at a temperature where `of` has this value, which falls when the pressure grows: volume, entropy, and the
/// enthalpy as long as it is steam.
pub fn at_with(t: f64, of: fn(&State) -> f64, value: f64) -> Result<State, Out> {
    within(1.0, t)?;
    let (mut lo, mut hi, mut liquid) = (1.0_f64, if t > 1073.15 { 50e6 } else { 100e6_f64 }, false);
    if t < TC {
        let p = boils_under(t);
        let [a, b] = [single(p, t, true), single(p, t, false)];
        let x = (value - of(&a)) / (of(&b) - of(&a));
        if (0.0..=1.0).contains(&x) { return Ok(wet(p, x)) }
        if x < 0.0 { (lo, liquid) = (p, true) } else { hi = p }
    }
    if value > of(&single(lo, t, liquid)) || value < of(&single(hi, t, liquid)) { return Err(Out::Never) }
    for _ in 0..70 {
        let m = (lo * hi).sqrt();
        if of(&single(m, t, liquid)) > value { lo = m } else { hi = m }
    }
    Ok(single((lo * hi).sqrt(), t, liquid))
}
/// The state with this enthalpy and entropy: along a line of the same entropy the enthalpy grows with the pressure.
pub fn hs(h: f64, s: f64) -> Result<State, Out> {
    let (mut lo, mut hi) = (611.213_f64, 100e6_f64);
    let find = |p: f64| with(p, |s| s.s, s);
    // The highest pressure at which this entropy lies in the range
    for _ in 0..60 {
        if find(hi).is_ok() { break }
        hi *= 0.8;
    }
    let ends = (find(lo)?, find(hi)?);
    if h < ends.0.h || h > ends.1.h { return Err(Out::Never) }
    for _ in 0..60 {
        let m = (lo * hi).sqrt();
        if find(m)?.h < h { lo = m } else { hi = m }
    }
    find((lo * hi).sqrt())
}

// ---------- what goes with it ----------

/// IAPWS R12-08 without the enhancement close to the critical point, where it stays below 2 % outside 645.91 to 650.77 K.
pub fn viscosity(d: f64, t: f64) -> f64 {
    const THIN: [f64; 4] = [1.67752, 2.20462, 0.6366564, -0.241605];
    let (y, x) = (t / TC, d / 322.0);
    let thin = 100.0 * y.sqrt() / THIN.iter().enumerate().map(|(i, h)| h / y.powi(i as i32)).sum::<f64>();
    let thick: f64 = DENSE.iter().map(|&(i, j, h)| (1.0 / y - 1.0).powi(i) * h * (x - 1.0).powi(j)).sum();
    thin * (x * thick).exp() * 1e-6
}
const DENSE: [Term; 21] = [
        (0, 0, 0.520094), (1, 0, 0.0850895), (2, 0, -1.08374), (3, 0, -0.289555), (0, 1, 0.222531), (1, 1, 0.999115), (2, 1, 1.88797),
        (3, 1, 1.26613), (5, 1, 0.120573), (0, 2, -0.281378), (1, 2, -0.906851), (2, 2, -0.772479), (3, 2, -0.489837), (4, 2, -0.25704),
        (0, 3, 0.161913), (1, 3, 0.257399), (0, 4, -0.0325372), (3, 4, 0.0698452), (4, 5, 0.00872102), (3, 6, -0.00435673), (5, 6, -0.000593264),
    ];
/// IAPWS R1-76(2014), in N/m.
pub fn surface_tension(t: f64) -> f64 {
    let y = 1.0 - t / TC;
    0.2358 * y.powf(1.256) * (1.0 - 0.625 * y)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f64, b: f64, r: f64) {
        assert!((a / b - 1.0).abs() < r, "{a} and not {b}")
    }
    /// The tables of the release, each figure as it is printed there.
    #[test]
    fn tables_of_the_release() {
        // Tables 5, 15 and 42: T, p in MPa, v, h, u, s, cp, w
        for (t, p, v, h, u, s, cp, w) in [
            (300.0, 3.0, 0.100215168e-2, 0.115331273e3, 0.112324818e3, 0.392294792, 0.417301218e1, 0.150773921e4), (300.0, 80.0, 0.971180894e-3, 0.184142828e3, 0.106448356e3, 0.368563852, 0.401008987e1, 0.163469054e4),
            (500.0, 3.0, 0.120241800e-2, 0.975542239e3, 0.971934985e3, 0.258041912e1, 0.465580682e1, 0.124071337e4),
            (300.0, 0.0035, 39.4913866, 2549.91145, 2411.6916, 8.52238967, 1.91300162, 427.920172),
            (700.0, 0.0035, 92.3015898, 3335.68375, 3012.62819, 10.1749996, 2.08141274, 644.289068),
            (700.0, 30.0, 0.00542946619, 2631.49474, 2468.61076, 5.17540298, 10.3505092, 480.386523),
            (1500.0, 0.5, 1.3845509, 5219.76855, 4527.4931, 9.65408875, 2.61609445, 917.06869),
            (1500.0, 30.0, 0.0230761299, 5167.23514, 4474.95124, 7.72970133, 2.72724317, 928.548002),
            (2000.0, 30.0, 0.0311385219, 6571.22604, 5637.07038, 8.53640523, 2.88569882, 1067.36948),
        ] {
            let x = at(p * 1e6, t).unwrap();
            for (a, b) in [(x.v, v), (x.h / 1e3, h), ((x.h - p * 1e6 * x.v) / 1e3, u), (x.s / 1e3, s), (x.cp / 1e3, cp), (x.w, w)] { near(a, b, 6e-9) }
        }
        // Table 33: T, density, p in MPa, h, s, cp, w
        for (t, d, p, h, s, cp, w) in [(650.0, 500.0, 25.5837018, 1863.43019, 4.05427273, 13.8935717, 502.005554), (650.0, 200.0, 22.2930643, 2375.12401, 4.85438792, 44.6579342, 383.444594), (750.0, 500.0, 78.3095639, 2258.68845, 4.46971906, 6.34165359, 760.696041)] {
            let x = three(d, t);
            for (a, b) in [(x.p / 1e6, p), (x.h / 1e3, h), (x.s / 1e3, s), (x.cp / 1e3, cp), (x.w, w)] { near(a, b, 6e-9) }
            // And back: the density belongs to the pressure
            near(1.0 / at(x.p, t).unwrap().v, d, 1e-9);
        }
        for (t, p) in [(300.0, 0.353658941e-2), (500.0, 0.263889776e1), (600.0, 0.123443146e2)] { near(boils_under(t) / 1e6, p, 6e-9) }
        for (p, t) in [(0.1, 0.372755919e3), (1.0, 0.453035632e3), (10.0, 0.584149488e3)] { near(boils_at(p * 1e6), t, 6e-9) }
        near(edge(623.15) / 1e6, 0.165291643e2, 6e-9);
    }
    /// Tables 7, 9, 24 and 29 come from other equations of the release, which are allowed to differ by up to 25 mK.
    #[test]
    fn the_way_back() {
        for (p, h, t) in [(3.0, 500.0, 391.798509), (80.0, 500.0, 378.108626), (80.0, 1500.0, 611.041229), (0.001, 3000.0, 534.433241), (3.0, 3000.0, 575.373370), (3.0, 4000.0, 1010.77577), (5.0, 3500.0, 801.299102), (5.0, 4000.0, 1015.31583),
            (25.0, 3500.0, 875.279054), (40.0, 2700.0, 743.056411), (60.0, 2700.0, 791.137067), (60.0, 3200.0, 882.756860)] {
            let x = with(p * 1e6, |s| s.h, h * 1e3).unwrap();
            assert!((x.t - t).abs() < 0.025, "{} and not {t}", x.t);
            let y = hs(x.h, x.s).unwrap();
            assert!((y.t - x.t).abs() < 1e-6 && (y.p / x.p - 1.0).abs() < 1e-6, "{y:?} {x:?}");
        }
        for (p, s, t) in [(3.0, 0.5, 307.842258), (80.0, 0.5, 309.979785), (80.0, 3.0, 565.899909), (0.1, 7.5, 399.517097), (0.1, 8.0, 514.127081), (2.5, 8.0, 1039.84917), (8.0, 6.0, 600.484040), (8.0, 7.5, 1064.95556),
            (90.0, 6.0, 1038.01126), (20.0, 5.75, 697.992849), (80.0, 5.25, 854.011484), (80.0, 5.75, 949.017998)] {
            let x = with(p * 1e6, |s| s.s, s * 1e3).unwrap();
            assert!((x.t - t).abs() < 0.025, "{} and not {t}", x.t);
            let y = at_with(x.t, |s| s.s, x.s).unwrap();
            assert!((y.p / x.p - 1.0).abs() < 1e-6, "{y:?} {x:?}");
        }
    }
    #[test]
    fn both_sides_of_the_line_and_up_to_the_critical_point() {
        for t in [280.0, 373.15, 500.0, 623.0, 623.2, 630.0, 640.0, 645.0, 646.5, 647.0] {
            let p = boils_under(t);
            let [a, b] = pair(p);
            assert!(a.v < 1.0 / 322.0 && b.v > 1.0 / 322.0, "{t}: {} {}", a.v, b.v);
            // The same Gibbs energy on both sides, within what the release allows, and Clapeyron: dp/dT = (s'' - s')/(v'' - v')
            assert!(((a.h - t * a.s) - (b.h - t * b.s)).abs() < 200.0, "{t}");
            let slope = (boils_under(t + 0.01) - boils_under(t - 0.01)) / 0.02;
            near((b.s - a.s) / (b.v - a.v), slope, if t < 640.0 { 0.003 } else { 0.05 });
            near(at_with(t, |s| s.v, (a.v + b.v) / 2.0).unwrap().p, p, 1e-9);
        }
        assert_eq!(at(120e6, 300.0).unwrap_err(), Out::Range);
        assert_eq!(at(1e5, 270.0).unwrap_err(), Out::Range);
        assert_eq!(with(1e5, |s| s.h, 1e8).unwrap_err(), Out::Never);
    }
    /// IAPWS R12-08, table 4, and R1-76(2014), table 1.
    #[test]
    fn viscosity_and_surface() {
        for (t, d, m) in [(298.15, 998.0, 889.735100), (298.15, 1200.0, 1437.649467), (373.15, 1000.0, 307.883622), (433.15, 1.0, 14.538324), (433.15, 1000.0, 217.685358), (873.15, 1.0, 32.619287), (873.15, 100.0, 35.802262), (873.15, 600.0, 77.430195),
            (1173.15, 1.0, 44.217245), (1173.15, 100.0, 47.640433), (1173.15, 400.0, 64.154608)] { near(viscosity(d, t) * 1e6, m, 5e-8) }
        for (c, s) in [(0.01, 75.65), (20.0, 72.74), (100.0, 58.91), (200.0, 37.67)] { assert!((surface_tension(c + 273.15) * 1e3 - s).abs() < 0.0051) }
    }
}
