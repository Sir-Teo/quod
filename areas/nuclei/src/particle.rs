//! The particles of the standard model and what is made of them.
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::unit::{number, quantity};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

const TABLE: &str = include_str!("particles.txt");
#[derive(Clone, Copy)]
struct Particle {
    row: &'static str,
    anti: bool,
}
fn rows() -> impl Iterator<Item = &'static str> {
    TABLE.lines().filter(|l| !l.starts_with('#'))
}
impl Particle {
    fn field(&self, k: usize) -> &'static str {
        self.row.split('\t').nth(k).unwrap_or("")
    }
    fn name(&self) -> &'static str {
        self.field(if self.anti { 7 } else { 0 })
    }
    fn charge(&self) -> i64 {
        self.field(5).parse::<i64>().unwrap_or(0) * if self.anti { -1 } else { 1 }
    }
    fn measured(&self, k: usize) -> Option<(Rat, Rat)> {
        let e = number(self.field(k + 1))?;
        Some((number(self.field(k).trim_end_matches('.'))?, number(self.field(k + 2)).filter(|d| *d > e).unwrap_or(e)))
    }
    fn mass(&self) -> Option<Expr> {
        let (m, e) = self.measured(8)?;
        let (k, u) = if m.to_f64() >= 1.0 { (Rat::one(), "GeV") } else { (Rat::from(1000), "MeV") };
        Some(if e.is_zero() { quantity(Expr::rat(m), "eV") } else { around(&m * &k, &e * &k, u) })
    }
    /// From the width; nothing where none is measured, 0 for what does not decay.
    fn width(&self) -> Option<f64> {
        self.measured(11).map(|w| w.0.to_f64())
    }
}
/// Its own name, one of the others, or that of its antiparticle.
fn look(t: &str) -> Option<Particle> {
    let l = low(t);
    let l = l.strip_prefix("free ").unwrap_or(&l);
    let same = |n: &str, l: &str| !n.is_empty() && quod_area::fold(n) == l;
    let find = |l: &str| rows().find_map(|row| {
        let p = Particle { row, anti: false };
        if same(p.name(), l) || p.field(1).split(';').any(|n| same(n, l)) { return Some(p) }
        let q = Particle { row, anti: true };
        if !p.field(7).starts_with("itself") && (same(q.name(), l) || l.strip_prefix("anti").is_some_and(|r| same(p.name(), r.trim_start_matches(['-', ' '])))) { Some(q) } else { None }
    });
    find(l).or_else(|| find(l.strip_suffix('s')?)).or_else(|| find(match l { "neutrino" | "neutrinos" => "electron neutrino", "antineutrino" => "electron antineutrino", "pi minus" | "pi-" => "negative pion", "k-" | "k minus" => "negative kaon", "anti-electron" => "positron", _ => return None }))
}
pub fn read(t: &str) -> Option<Expr> {
    look(t).map(|p| text(p.name()))
}
pub fn is_particle(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| look(t).is_some_and(|p| p.name() == t))
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    rows().map(|row| Particle { row, anti: false }).for_each(|p| p.field(1).split(';').chain([p.name(), p.field(7), &format!("anti{}", p.name())]).for_each(&mut *f))
}
/// Without a word beside it: `top`, `strange` and `tau` mean other things, and the electron is known elsewhere.
pub fn read_alone(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = ["the ", "an ", "a "].iter().find_map(|w| l.strip_prefix(w)).unwrap_or(&l);
    let e = read_other(l)?;
    (l.len() > 3 && !["down", "charm", "strange", "bottom", "beauty", "truth", "higgs", "light"].contains(&l)).then(|| Expr::call("ParticleData", vec![e]))
}
/// Those whose mass is a constant of nature are answered from there.
pub fn read_other(t: &str) -> Option<Expr> {
    let e = read(t)?;
    if ["electron", "muon", "tau", "proton", "neutron"].contains(&e.as_str()?) || low(t) == "gold" { None } else { Some(e) }
}
fn get(cx: &mut Cx, e: &Expr) -> R<Particle> {
    match e.as_str().and_then(look) {
        Some(p) => { source(cx, "Particle Data Group: Review of Particle Physics 2026, masses and widths", format!("measured values of the {}", p.name()), "CC BY 4.0"); Ok(p) }
        None => cx.refuse(No::Input, "This particle is not in the table here. It has the quarks, the leptons, the bosons and the common baryons and mesons"),
    }
}
fn charge(k: i64) -> Expr {
    text(match k { 0 => "0".to_string(), _ if k % 3 == 0 => format!("{:+} e", k / 3), _ => format!("{:+}/3 e", k) })
}
/// `part` is 1 for the mean lifetime and ln 2 for the half-life. Hadrons live short enough to have a width instead of a time that somebody could stop.
fn life(p: &Particle, part: f64) -> Expr {
    match (p.width(), p.field(3)) {
        (Some(w), _) if w > 0.0 => time(part * HBAR / (w * 1e9 * EV), 4),
        (Some(_), _) => text("no decay has been seen"),
        (None, "quark") => text("never alone: quarks are always bound"),
        (None, _) => text("no decay has been seen; the kinds of neutrino turn into each other on their way"),
    }
}
fn spin(p: &Particle) -> Expr {
    let s: i64 = p.field(6).parse().unwrap_or(0);
    if s % 2 == 0 { Expr::from(s / 2) } else { Expr::frac(s, 2) }
}
fn quarks(p: &Particle) -> Option<String> {
    let q = p.field(4);
    if q.is_empty() { return None }
    let long = |c: char| match c { 'u' => "up", 'd' => "down", 's' => "strange", 'c' => "charm", 'b' => "bottom", _ => "?" };
    Some(if p.field(3) == "baryon" { q.chars().map(|c| format!("{}{}", if p.anti { "anti-" } else { "" }, long(c))).collect::<Vec<_>>().join(", ") } else if p.anti {
        // The antiparticle of u anti-d is d anti-u
        q.split_once(" anti-").map_or(q.into(), |(a, b)| format!("{b} anti-{a}"))
    } else { q.into() })
}
fn limits(cx: &mut Cx, p: &Particle) {
    match (p.field(3), p.name()) {
        ("quark", n) if !n.contains("top") => cx.note("Quarks are never found alone, so their mass depends on how it is defined: at 2 GeV for up, down and strange, and at their own mass for charm and bottom (MS-bar)"),
        ("lepton", n) if n.contains("neutrino") => cx.note("Neutrinos have a mass, but only limits for it are known, and limits are not numbers: it is below 1 eV"),
        _ => {}
    }
}
pub fn data(cx: &mut Cx, a: &[Expr]) -> R {
    let p = get(cx, &a[0])?;
    limits(cx, &p);
    let family = match p.field(3) { "baryon" => "baryon, made of three quarks", "meson" => "meson, made of a quark and an antiquark", "lepton" => "lepton, with no parts that anybody has seen", "quark" => "quark, with no parts that anybody has seen", _ if p.name() == "Higgs boson" => "boson; its field gives the others their mass", _ => "boson, it carries a force" };
    let mut v = vec![rule("family", text(family)), rule("symbol", text(if p.anti { format!("antiparticle of {}", p.field(2)) } else { p.field(2).into() }))];
    v.push(rule("mass", p.mass().unwrap_or_else(|| text("only limits are known"))));
    v.push(rule("charge", charge(p.charge())));
    v.push(rule("spin", spin(&p)));
    if let Some(q) = quarks(&p) { v.push(rule("quarks", text(q))) }
    v.push(rule("mean lifetime", life(&p, 1.0)));
    v.push(rule("antiparticle", text(if p.anti { p.field(0) } else { p.field(7) })));
    Ok(Out::Eval(list(v)))
}
pub fn mass(cx: &mut Cx, a: &[Expr]) -> R {
    let p = get(cx, &a[0])?;
    limits(cx, &p);
    match p.mass() {
        Some(m) => {
            let kg = p.measured(8).map_or(0.0, |m| m.0.to_f64()) * 1e9 * EV / C / C;
            cx.note(say!("As energy, by E = m c^2, as physicists give it{kg}", kg = if kg > 0.0 { format!(". In kilograms: {}", scientific(kg)) } else { String::new() }));
            done(m)
        }
        None => cx.refuse(No::Input, "Neutrinos have a mass, but only limits for it are known: it is below 1 eV"),
    }
}
/// Which quark was not said, so all six.
pub fn quark_masses(cx: &mut Cx, _: &[Expr]) -> R {
    let mut v = vec![];
    for name in ["up quark", "down quark", "strange quark", "charm quark", "bottom quark", "top quark"] { v.push(rule(name, get(cx, &text(name))?.mass().unwrap_or_else(|| text("not known")))); }
    cx.note("Except for the top quark nobody can weigh a quark alone. The masses depend on how they are defined, here as the Particle Data Group does it");
    done(list(v))
}
pub fn kilograms(cx: &mut Cx, a: &[Expr]) -> R {
    let p = get(cx, &a[0])?;
    match p.measured(8).map(|m| m.0.to_f64() * 1e9 * EV / C / C).filter(|m| *m > 0.0) {
        Some(m) => done(of(m, 4, "kg")),
        None => cx.refuse(No::Input, "This is no mass that anybody has measured: light and gluons have none, and for neutrinos only limits are known"),
    }
}
fn scientific(x: f64) -> String {
    let p = x.log10().floor();
    format!("{:.4} × 10^{p}", x / 10f64.powf(p))
}
pub fn lifetime(cx: &mut Cx, a: &[Expr]) -> R {
    let p = get(cx, &a[0])?;
    if p.width().is_some_and(|w| w > 0.0) { cx.note("The mean lifetime; the half-life is 0.693 of it. Worked out from the measured width") }
    done(life(&p, 1.0))
}
pub fn half(cx: &mut Cx, a: &[Expr]) -> R {
    let p = get(cx, &a[0])?;
    if p.width().is_some_and(|w| w > 0.0) { cx.note(say!("The half-life; particles are mostly given by their mean lifetime, which is longer: {t}. Worked out from the measured width", t = life(&p, 1.0))) }
    done(life(&p, std::f64::consts::LN_2))
}
pub fn electric(cx: &mut Cx, a: &[Expr]) -> R {
    let p = get(cx, &a[0])?;
    cx.note("In elementary charges e, 1.602176634 × 10^-19 C");
    done(charge(p.charge()))
}
pub fn turning(cx: &mut Cx, a: &[Expr]) -> R {
    let p = get(cx, &a[0])?;
    cx.note("In units of the reduced Planck constant");
    done(spin(&p))
}
pub fn made_of(cx: &mut Cx, a: &[Expr]) -> R {
    let p = get(cx, &a[0])?;
    done(text(quarks(&p).unwrap_or_else(|| "nothing smaller that anybody has seen".into())))
}
pub fn anti(cx: &mut Cx, a: &[Expr]) -> R {
    let p = get(cx, &a[0])?;
    cx.note("The same mass, the opposite charge. When the two meet they turn into other particles, often light");
    done(text(if p.anti { p.field(0) } else { p.field(7) }))
}
/// The usual square: three generations of quarks and leptons, and the bosons beside them.
pub fn standard_model(cx: &mut Cx, _: &[Expr]) -> R {
    source(cx, "Particle Data Group: Review of Particle Physics 2026, masses and widths", "the masses of the particles".into(), "CC BY 4.0");
    const BOX: [[&str; 5]; 4] = [["up quark", "charm quark", "top quark", "gluon", "Higgs boson"], ["down quark", "strange quark", "bottom quark", "photon", ""], ["electron", "muon", "tau", "Z boson", ""], ["electron neutrino", "muon neutrino", "tau neutrino", "W boson", ""]];
    let mut p = Picture::new([-0.05, 5.05], [-0.3, 4.05]);
    for (y, line) in BOX.iter().enumerate() {
        for (x, n) in line.iter().enumerate().filter(|n| !n.1.is_empty()) {
            let (Some(q), l, b) = (look(n), x as f64, 3.0 - y as f64) else { continue };
            let colour = match (x, y) { (4, _) => "tint3", (3, _) => "tint4", (_, 0 | 1) => "tint1", _ => "tint2" };
            let e = |k: f64, h: f64| [l + k, b + h];
            let m = q.mass().and_then(|m| { let v = m.args().first()?.clone(); let v = v.args_of("Around").map_or(v.clone(), |a| a[0].clone()); let v = v.as_rat()?.to_f64(); Some(if v == 0.0 { "0".into() } else { format!("{:.*} {}", (2 - v.log10().floor() as i64).max(0) as usize, v, unit_of(&m)) }) });
            p = p.area([e(0.04, 0.04), e(0.96, 0.04), e(0.96, 0.96), e(0.04, 0.96)], colour).mark(n, say!("{n}, charge {c}, mass {m}", n, c = charge(q.charge()), m = m.clone().unwrap_or_else(|| "not known".into())), None)
                .text(e(0.5, 0.55), q.field(2), "ink", 0).text(e(0.5, 0.3), n.trim_end_matches(" quark").trim_end_matches(" boson").replace(" neutrino", " ν"), "ink", 0).text(e(0.5, 0.1), m.unwrap_or_else(|| "< 1 eV".into()), "dim", 0);
        }
    }
    p = p.text([1.5, -0.2], "matter, in three generations", "dim", 0).text([3.5, -0.2], "forces", "dim", 0);
    done(p.option("title", text("The standard model")).say("The seventeen particles of the standard model: six quarks and six leptons in three generations, the gluon, the photon, the Z and W bosons, and the Higgs boson").done())
}
