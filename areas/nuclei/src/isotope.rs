//! Isotopes: names, half-lives, decays, masses and binding energies, all from one table. The table is a pack, so nothing
//! here looks into it before an answer is worked out.
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::unit::{number, quantity};
use quod_area::{pack, say, Cx, No, Out, Pack, R};
use quod_expr::Expr;
use quod_num::Rat;

static TABLE: Pack = pack!("isotopes.txt");
/// The elements by their number: symbol and name.
const ELEMENTS: &str = "H hydrogen He helium Li lithium Be beryllium B boron C carbon N nitrogen O oxygen F fluorine Ne neon Na sodium Mg magnesium Al aluminium Si silicon P phosphorus S sulfur Cl chlorine Ar argon K potassium Ca calcium Sc scandium Ti titanium V vanadium Cr chromium Mn manganese Fe iron Co cobalt Ni nickel Cu copper Zn zinc Ga gallium Ge germanium As arsenic Se selenium Br bromine Kr krypton Rb rubidium Sr strontium Y yttrium Zr zirconium Nb niobium Mo molybdenum Tc technetium Ru ruthenium Rh rhodium Pd palladium Ag silver Cd cadmium In indium Sn tin Sb antimony Te tellurium I iodine Xe xenon Cs caesium Ba barium La lanthanum Ce cerium Pr praseodymium Nd neodymium Pm promethium Sm samarium Eu europium Gd gadolinium Tb terbium Dy dysprosium Ho holmium Er erbium Tm thulium Yb ytterbium Lu lutetium Hf hafnium Ta tantalum W tungsten Re rhenium Os osmium Ir iridium Pt platinum Au gold Hg mercury Tl thallium Pb lead Bi bismuth Po polonium At astatine Rn radon Fr francium Ra radium Ac actinium Th thorium Pa protactinium U uranium Np neptunium Pu plutonium Am americium Cm curium Bk berkelium Cf californium Es einsteinium Fm fermium Md mendelevium No nobelium Lr lawrencium Rf rutherfordium Db dubnium Sg seaborgium Bh bohrium Hs hassium Mt meitnerium Ds darmstadtium Rg roentgenium Cn copernicium Nh nihonium Fl flerovium Mc moscovium Lv livermorium Ts tennessine Og oganesson";
/// Of the unit in the table: how many of what.
const UNITS: &[(&str, &str, i32)] = &[
    ("ys", "s", -24), ("zs", "s", -21), ("as", "as", 0), ("fs", "fs", 0), ("ps", "ps", 0), ("ns", "ns", 0), ("us", "µs", 0), ("ms", "ms", 0), ("s", "s", 0), ("m", "min", 0), ("h", "h", 0), ("d", "d", 0), ("y", "yr", 0),
    ("ky", "yr", 3), ("My", "yr", 6), ("Gy", "yr", 9), ("Ty", "yr", 12), ("Py", "yr", 15), ("Ey", "yr", 18), ("Zy", "yr", 21), ("Yy", "yr", 24),
];
const LONG: [&str; 5] = ["Ty", "Py", "Ey", "Zy", "Yy"];

fn elements() -> impl Iterator<Item = (usize, &'static str, &'static str)> {
    let w: Vec<&str> = ELEMENTS.split(' ').collect();
    (0..w.len() / 2).map(move |k| (k + 1, w[2 * k], w[2 * k + 1]))
}
/// The number of an element by its symbol or its name; `any` takes a symbol in small letters.
pub fn element(t: &str) -> Option<usize> {
    let low = low(t);
    let low = match low.as_str() { "aluminum" => "aluminium", "sulphur" => "sulfur", "cesium" => "caesium", t => t };
    elements().find(|e| e.1.eq_ignore_ascii_case(low) || e.2 == low).map(|e| e.0)
}
fn symbol(z: usize) -> &'static str {
    elements().nth(z.wrapping_sub(1)).map_or("n", |e| e.1)
}
fn title(z: usize) -> &'static str {
    elements().nth(z.wrapping_sub(1)).map_or("neutron", |e| e.2)
}

// ---------- reading ----------

/// `carbon-14`, `C14`, `14C`, `uranium 238`, `Tc-99m`, `tritium`: the text `C-14`.
pub fn read(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = [" atoms", " atom", " nucleus", " nuclei", " isotope"].iter().find_map(|w| l.strip_suffix(w)).unwrap_or(&l);
    let l = l.strip_prefix("isotope ").unwrap_or(l);
    match l {
        "protium" => return Some(text("H-1")),
        "deuterium" | "heavy hydrogen" => return Some(text("H-2")),
        "tritium" => return Some(text("H-3")),
        "radiocarbon" | "radioactive carbon" => return Some(text("C-14")),
        _ => {}
    }
    let first = l.find(|c: char| c.is_ascii_digit())?;
    let end = l[first..].find(|c: char| !c.is_ascii_digit()).map_or(l.len(), |k| first + k);
    let (mut name, mut behind) = if first > 0 { (l[..first].trim_end_matches([' ', '-']), &l[end..]) } else { (l[end..].trim_start_matches([' ', '-']), "") };
    // 99mTc
    if first == 0 && element(name).is_none() {
        (name, behind) = (name.strip_prefix("m ").or(name.strip_prefix("m-")).or(name.strip_prefix('m'))?, "m");
    }
    let state = match behind.trim() { "" => "", "m" | "m1" => "m", "m2" => "m2", _ => return None };
    let (z, a) = (element(name)?, l[first..end].parse::<usize>().ok()?);
    if a < z || a > 300 { return None }
    Some(text(format!("{}-{a}{state}", symbol(z))))
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    elements().map(|e| e.2).chain(["aluminum", "sulphur", "cesium"]).for_each(f)
}
/// Without a word beside it: the F-16 is no fluorine and vitamin B12 no boron, so a symbol needs its hyphen and an hour of life.
pub fn read_alone(t: &str) -> Option<Expr> {
    let e = read(t)?;
    let named = t.trim().chars().take_while(|c| c.is_alphabetic()).count() > 3;
    (named || t.contains('-') && find(e.as_str()?)?.seconds().is_none_or(|s| s > 3600.0)).then(|| Expr::call("IsotopeData", vec![e]))
}
pub fn is_nuclide(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == "n" || read(t).is_some_and(|r| &r == e))
}
pub fn said(e: &Expr) -> String {
    let t = e.as_str().unwrap_or("");
    t.split_once('-').and_then(|(s, a)| Some(format!("{}-{a}", title(element(s)?)))).unwrap_or_else(|| "neutron".into())
}
pub fn read_element(t: &str) -> Option<Expr> {
    element(t).map(|z| text(symbol(z)))
}
pub fn is_element(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| elements().any(|x| x.1 == t))
}
pub fn said_element(e: &Expr) -> String {
    title(e.as_str().and_then(element).unwrap_or(0)).into()
}

// ---------- the table ----------

#[derive(Clone, Copy)]
pub struct Nuclide {
    row: &'static str,
}
fn rows() -> impl Iterator<Item = Nuclide> {
    TABLE.text().lines().filter(|l| !l.starts_with('#')).map(|row| Nuclide { row })
}
pub fn find(name: &str) -> Option<Nuclide> {
    rows().find(|n| n.key() == name)
}
pub fn get(cx: &mut Cx, e: &Expr) -> R<Nuclide> {
    match e.as_str().and_then(find) {
        Some(n) => {
            credit(cx, &n.name());
            if n.key() == "Xe-124" { source(cx, "XENON Collaboration, Physical Review C 106 (2022) 024328", "the half-life of xenon-124".into(), "") }
            Ok(n)
        }
        None => cx.refuse(No::Input, say!("There is no {what} in the table here. It has the nuclei that were known in 2020, and excited ones that live a second or longer", what = said(e))),
    }
}
fn credit(cx: &mut Cx, what: &str) {
    source(cx, "F. G. Kondev, M. Wang, W. J. Huang, S. Naimi, G. Audi: The NUBASE2020 evaluation of nuclear physics properties, Chinese Physics C 45 (2021) 030001", format!("measured values of {what}"), "CC BY 3.0");
}
impl Nuclide {
    fn field(&self, k: usize) -> &'static str {
        self.row.split('\t').nth(k).unwrap_or("")
    }
    pub fn key(&self) -> &'static str {
        self.field(0)
    }
    pub fn z(&self) -> usize {
        self.key().split_once('-').and_then(|(s, _)| element(s)).unwrap_or(0)
    }
    pub fn a(&self) -> usize {
        self.key().split_once('-').and_then(|(_, a)| a.split('m').next()?.parse().ok()).unwrap_or(1)
    }
    /// The mass of one mole in grams; where nobody knows it, the number of nucleons is close enough.
    pub fn weight(&self) -> f64 {
        self.a() as f64 + self.excess().map_or(0.0, |e| e.0.to_f64() / 1000.0 / U_MEV)
    }
    fn excited(&self) -> bool {
        self.key().contains('m') && self.key().contains('-') && self.key().rsplit('-').next().is_some_and(|a| a.contains('m'))
    }
    fn name(&self) -> String {
        said(&text(self.key()))
    }
    /// Mass excess and error in keV, and whether they were only estimated.
    fn excess(&self) -> Option<(Rat, Rat, bool)> {
        let t = self.field(1);
        Some((number(t.trim_end_matches('#'))?, number(self.field(2).trim_end_matches('#'))?, t.ends_with('#')))
    }
    fn stable(&self) -> bool {
        self.field(3) == "stable"
    }
    /// The half-life in seconds if a number stands there and not a limit.
    pub fn seconds(&self) -> Option<f64> {
        let t = self.field(3).trim_end_matches('#');
        let (_, u, p) = UNITS.iter().find(|u| u.0 == self.field(4))?;
        Some(number(t)?.to_f64() * 10f64.powi(*p) * base(&quantity(Expr::from(1), u))?)
    }
    /// As text for a table: `5700 yr`, `stable`, `> 200 ns`.
    fn life(&self) -> String {
        let t = self.field(3).trim_end_matches('#');
        let limit = t.starts_with(['>', '<', '~']);
        let (sign, v) = if limit { t.split_at(1) } else { ("", t) };
        match (t, UNITS.iter().find(|u| u.0 == self.field(4)), number(v)) {
            ("stable", ..) => "stable".into(),
            ("unbound", ..) => "falls apart at once".into(),
            (_, Some((_, u, p)), Some(n)) => {
                let long = LONG.contains(&self.field(4)) || *p < 0;
                let n = if long { format!("{v} × 10^{p}") } else { (&n * &Rat::from(10).pow(*p as i64)).to_f64().to_string() };
                format!("{}{n} {u}", match sign { "" => "", "~" => "about ", s => if s == ">" { "> " } else { "< " } })
            }
            _ => "not known".into(),
        }
    }
    fn estimated(&self) -> bool {
        self.field(3).ends_with('#')
    }
    /// The half-life as a quantity with its error; nothing for limits and stable ones.
    fn half(&self) -> Option<Expr> {
        let t = self.field(3).trim_end_matches('#');
        let (_, u, p) = UNITS.iter().find(|u| u.0 == self.field(4))?;
        let ten = Rat::from(10).pow(*p as i64);
        let v = &number(t)? * &ten;
        Some(match number(self.field(5)) { Some(e) => around(v, &e * &ten, u), None => quantity(Expr::rat(v), u) })
    }
    /// The decays that were seen, the strongest first: mode and share in percent. `?` is a decay that only could be.
    fn decays(&self) -> Vec<(&'static str, Option<f64>)> {
        let mut v: Vec<(&str, Option<f64>)> = self.field(8).split(';').filter(|m| !m.is_empty() && !m.starts_with("IS=")).map(|m| {
            let k = m.find(['=', '~', '<', '>', ' ']).unwrap_or(m.len());
            let share = m[k..].trim_start_matches(['=', '~']).split(' ').next().and_then(number).map(|r| r.to_f64());
            (&m[..k], share.filter(|_| m[k..].starts_with(['=', '~'])))
        }).collect();
        // Behind a decay with one particle more, B-n, stands its part of all B-
        v.sort_by(|a, b| b.1.unwrap_or(-1.0).total_cmp(&a.1.unwrap_or(-1.0)));
        v
    }
    fn share(&self) -> Option<&'static str> {
        self.field(8).split(';').find_map(|m| m.strip_prefix("IS="))
    }
    /// What it turns into by a decay.
    fn daughter(&self, mode: &str) -> Option<String> {
        let (z, a) = (self.z() as i64, self.a() as i64);
        let (dz, da) = match mode {
            "B-" => (1, 0), "B+" | "EC" | "e+" | "EC+B+" => (-1, 0), "2B-" => (2, 0), "2B+" | "2EC" => (-2, 0), "A" => (-2, -4), "IT" => (0, 0), "p" => (-1, -1), "2p" => (-2, -2), "n" => (0, -1), "2n" => (0, -2),
            _ => return None,
        };
        let z = usize::try_from(z + dz).ok().filter(|z| *z <= 118)?;
        Some(if z == 0 { "n".into() } else { format!("{}-{}", symbol(z), a + da) })
    }
    /// What holds the nucleus together, in keV: the parts less the whole. Hydrogen atoms bring the electrons along.
    fn binding(&self) -> Option<f64> {
        let [n, h] = [find("n")?, find("H-1")?].map(|x| x.excess().map_or(0.0, |e| e.0.to_f64()));
        Some(self.z() as f64 * h + (self.a() - self.z()) as f64 * n - self.excess()?.0.to_f64())
    }
}
/// How a decay is called.
fn called(mode: &str) -> String {
    match mode {
        "B-" => "beta minus", "B+" => "beta plus or electron capture", "EC" => "electron capture", "e+" => "beta plus", "A" => "alpha", "IT" => "gamma or conversion electron", "SF" => "spontaneous fission", "2EC" => "capture of two electrons at once", "2B-" => "double beta",
        "2B+" => "double electron capture or beta plus", "p" => "proton", "n" => "neutron", "2n" => "two neutrons", "2p" => "two protons", "B-n" => "beta minus, then a neutron", "B-2n" => "beta minus, then two neutrons",
        "B-A" => "beta minus, then alpha", "B+p" => "beta plus, then a proton", "B+A" => "beta plus, then alpha",
        m => return format!("emission of {m}"),
    }.into()
}
fn portion(p: Option<f64>) -> String {
    p.map_or("seen, share not known".into(), |p| format!("{} %", digits(p, 5).as_rat().map_or(p.to_string(), |r| decimal(&r))))
}
fn decimal(r: &Rat) -> String {
    let x = r.to_f64();
    if x != 0.0 && x.abs() < 1e-4 { let p = x.abs().log10().floor(); format!("{} × 10^{p}", (x / 10f64.powf(p) * 100.0).round() / 100.0) } else { format!("{x}") }
}
/// Why there is no number for a half-life, as an answer of its own.
fn no_number(n: &Nuclide) -> Option<String> {
    let t = n.field(3);
    Some(match t {
        "stable" => "stable".into(),
        "unbound" => "it does not hold together: it falls apart at once".into(),
        "" => "not known".into(),
        _ if t.starts_with('>') => format!("longer than {}", n.life().trim_start_matches("> ")),
        _ if t.starts_with('<') => format!("shorter than {}", n.life().trim_start_matches("< ")),
        _ if t.starts_with('~') => n.life(),
        _ => return None,
    })
}
/// The half-life in seconds, or a sentence why it cannot be reckoned with.
pub fn need_life(cx: &mut Cx, n: &Nuclide) -> R<f64> {
    if n.stable() {
        return cx.refuse(No::Input, say!("{what} is stable: it does not decay", what = capital(&n.name())));
    }
    match n.seconds() {
        Some(s) => { cx.note(say!("The half-life of {what} is {t}", what = n.name(), t = n.half().unwrap_or_else(|| text(n.life())))); Ok(s) }
        None => cx.refuse(No::Input, say!("The half-life of {what} is known only roughly or as a limit: {t}", what = n.name(), t = n.life())),
    }
}
pub fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

// ---------- answers ----------

pub fn half_life(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    if n.stable() {
        cx.note("Nobody has seen it decay");
        if !n.field(5).is_empty() { cx.note(say!("If it does, its half-life is longer than {t} years", t = n.field(5).trim_start_matches('>').replace("Ty", " × 10^12").replace("Py", " × 10^15").replace("Ey", " × 10^18").replace("Zy", " × 10^21").replace("Yy", " × 10^24"))) }
    } else {
        if n.estimated() { cx.note("It was not measured but estimated from neighbouring nuclei") }
        if n.excited() { cx.note("This is an excited state that lasts") }
        if let Some(s) = n.seconds() { if s / YEAR >= 1e5 { cx.note(say!("That is {n} years", n = spoken(s / YEAR))) } }
        if !n.excited() { if let Some(m) = find(&format!("{}m", n.key())) { cx.note(say!("Its excited state {name} has a half-life of its own: {t}", name = m.name(), t = m.life())) } }
        cx.note("After one half-life half of the atoms are left, after two a quarter, after ten about a thousandth");
    }
    done(no_number(&n).map(text).or_else(|| n.half()).unwrap_or_else(|| text("not known")))
}
fn spoken(y: f64) -> String {
    let (d, w) = if y >= 1e15 { return format!("{:.3} × 10^{}", y / 10f64.powf(y.log10().floor()), y.log10().floor()) } else if y >= 1e9 { (1e9, "billion") } else if y >= 1e6 { (1e6, "million") } else { (1e3, "thousand") };
    format!("{} {w}", (y / d * 1000.0).round() / 1000.0)
}
fn decay_text(n: &Nuclide) -> Vec<Expr> {
    n.decays().into_iter().filter(|d| d.1.is_some_and(|p| p > 0.0)).take(6).map(|(m, p)| {
        let to = n.daughter(m).map_or(String::new(), |d| format!(" to {}", said(&text(d))));
        rule(&(called(m) + &to), text(portion(p)))
    }).collect()
}
pub fn data(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    let (z, m) = (n.z(), n.a());
    let mut v = vec![rule("half-life", no_number(&n).map(text).or_else(|| n.half()).unwrap_or_else(|| text("not known"))), rule("protons", Expr::from(z as i64)), rule("neutrons", Expr::from((m - z) as i64))];
    if let Some(e) = n.excess() {
        if e.2 { cx.note("The mass was not measured but estimated from neighbouring nuclei") }
        v.push(rule("mass of the atom", mass_of(&n)?));
        if m > 1 { v.push(rule("binding energy per nucleon", of(n.binding().unwrap_or(0.0) / 1000.0 / m as f64, 4, "MeV"))) }
    }
    let d = decay_text(&n);
    if !d.is_empty() { v.push(rule("decays", list(d))) }
    if let Some(s) = n.share() { v.push(rule("share in nature", text(share_text(s)))) }
    if !n.field(6).is_empty() { v.push(rule("spin and parity", text(n.field(6)))) }
    if !n.field(7).is_empty() { v.push(rule("found in", text(n.field(7)))) }
    if n.estimated() { cx.note("The half-life was not measured but estimated from neighbouring nuclei") }
    Ok(Out::Eval(list(v)))
}
fn mass_of(n: &Nuclide) -> R<Expr> {
    let (e, d, _) = n.excess().unwrap_or((Rat::zero(), Rat::zero(), false));
    let u = number("931494.10372").unwrap_or_else(Rat::one);
    let to = |r: Rat, up: bool| { let t = Rat::from(10).pow(9); let x = &(&r / &u) * &t; Rat::from((x.to_f64() + if up { 0.499 } else { 0.0 }).round() as i64) / t };
    Ok(around(&Rat::from(n.a() as i64) + &to(e, false), to(d, true), "u"))
}
/// `99.2742 10`: the figure and its error in the last places.
fn share_text(s: &str) -> String {
    let mut w = s.split(' ');
    match (w.next(), w.next()) { (Some(v), Some(e)) => format!("{v}({e}) %"), (Some(v), None) => format!("{v} %"), _ => String::new() }
}
pub fn share(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    match n.share().and_then(|s| number(s.split(' ').next()?)) {
        Some(v) => { cx.note(say!("Of all {el} atoms on Earth, counted by number: {s}", el = title(n.z()), s = share_text(n.share().unwrap_or("")))); done(quantity(Expr::rat(v), "%")) }
        None => cx.refuse(No::Input, say!("It is no part of {el} as it is found on Earth, or only a trace that is given no share", el = title(n.z()))),
    }
}
fn family(cx: &mut Cx, e: &Expr) -> R<Vec<Nuclide>> {
    let s = e.as_str().unwrap_or("").to_string();
    credit(cx, &format!("the isotopes of {}", said_element(e)));
    Ok(rows().filter(|n| n.key().split_once('-').is_some_and(|k| k.0 == s) && !n.excited()).collect())
}
pub fn isotopes(cx: &mut Cx, a: &[Expr]) -> R {
    let v = family(cx, &a[0])?;
    let stable = v.iter().filter(|n| n.stable()).count();
    cx.note(say!("{n} isotopes are known, {s} of them stable. Excited states are left out", n = v.len(), s = stable));
    let col = |name: &str, f: &dyn Fn(&Nuclide) -> Expr| rule(name, list(v.iter().map(f).collect()));
    done(Expr::call("Tabular", vec![list(vec![
        col("isotope", &|n| text(n.name())), col("half-life", &|n| text(n.life())), col("share in nature", &|n| text(n.share().map_or(String::new(), share_text))),
        col("main decay", &|n| text(n.decays().first().map_or(String::new(), |d| called(d.0)))),
    ])]))
}
pub fn stable(cx: &mut Cx, a: &[Expr]) -> R {
    let v = family(cx, &a[0])?;
    let s: Vec<Expr> = v.iter().filter(|n| n.stable()).map(|n| text(n.name())).collect();
    if s.is_empty() { cx.note(say!("{el} has no stable isotope", el = capital(&said_element(&a[0])))) }
    cx.note("Stable means that no decay has been seen");
    done(list(s))
}
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let v = family(cx, &a[0])?;
    let s = v.iter().filter(|n| n.stable()).count();
    // Natural tantalum has a little of an excited state, 180m, that has never been seen to decay
    let of = |n: &Nuclide| n.share().is_some() && n.z() == v.first().map_or(0, |n| n.z());
    let natural = rows().filter(of).count();
    cx.note("Known in 2020, without excited states. Stable means that no decay has been seen");
    if let Some(m) = rows().find(|n| of(n) && n.excited()) { cx.note(say!("One of those in nature is an excited state, {name}", name = m.name())) }
    done(list(vec![rule("known", Expr::from(v.len() as i64)), rule("stable", Expr::from(s as i64)), rule("in nature, more than traces", Expr::from(natural as i64))]))
}
pub fn longest(cx: &mut Cx, a: &[Expr]) -> R {
    let v = family(cx, &a[0])?;
    if v.iter().any(|n| n.stable()) { cx.note(say!("{el} has stable isotopes as well; this is the longest-lived of the others", el = capital(&said_element(&a[0])))) }
    if v.iter().any(|n| n.field(3).starts_with('>')) { cx.note("Those for which only a limit is known do not count here") }
    match v.iter().filter_map(|n| Some((n.seconds()?, n))).max_by(|x, y| x.0.total_cmp(&y.0)) {
        Some((_, n)) => done(list(vec![rule(&n.name(), n.half().unwrap_or_else(|| text(n.life())))])),
        None => cx.refuse(No::Input, "No half-life of an isotope of this element is known"),
    }
}
pub fn commonest(cx: &mut Cx, a: &[Expr]) -> R {
    let v = family(cx, &a[0])?;
    let parts = v.iter().filter_map(|n| Some((number(n.share()?.split(' ').next()?)?, n))).max_by(|x, y| x.0.cmp(&y.0));
    match parts {
        Some((p, n)) => done(list(vec![rule(&n.name(), quantity(Expr::rat(p), "%"))])),
        None => cx.refuse(No::Input, say!("{el} is not found on Earth in more than traces, so no isotope is the most common", el = capital(&said_element(&a[0])))),
    }
}
pub fn decay(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    if n.stable() {
        cx.note("Nobody has seen it decay");
        return done(text("stable"));
    }
    let d = decay_text(&n);
    if n.decays().iter().any(|d| d.0.starts_with("B-") && d.0 != "B-" || d.0.starts_with("B+") && d.0 != "B+") { cx.note("Where more follows a beta decay, its share is part of the share of the beta decay") }
    if n.decays().first().is_some_and(|d| d.0 == "B-") { cx.note("In beta minus decay a neutron becomes a proton; an electron and an antineutrino fly away") }
    if n.decays().first().is_some_and(|d| d.0 == "A") { cx.note("In alpha decay a helium-4 nucleus flies away: two protons and two neutrons") }
    done(if d.is_empty() { text("how it decays has not been measured") } else { list(d) })
}
/// The way down by the strongest decay each time, until something stable or unknown comes, or a nucleus that mostly splits.
fn way(n: Nuclide) -> Vec<(Nuclide, Option<(&'static str, Option<f64>)>)> {
    let mut v: Vec<(Nuclide, Option<(&'static str, Option<f64>)>)> = vec![];
    let mut now = n;
    while v.len() < 40 {
        let next = if now.stable() { None } else { now.decays().into_iter().find(|d| d.1.is_some()) };
        let to = next.and_then(|d| find(&now.daughter(d.0)?));
        v.push((now, next));
        match to { Some(t) => now = t, None => break }
    }
    v
}
pub fn chain(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    let v = way(n);
    cx.note(if v.len() == 1 { say!("There is no step to show") } else if v.len() == 2 { say!("One step, by the strongest decay; weaker branches are left out") } else { say!("{n} steps by the strongest decay each time; weaker branches are left out", n = v.len() - 1) });
    if v.last().and_then(|l| l.1).is_some_and(|d| d.0 == "SF") { cx.note("The last one mostly splits into two parts of many kinds, so the chain ends there") }
    let halts: Vec<String> = v[1..].iter().filter_map(|x| find(&format!("{}m", x.0.key()))).map(|m| format!("{} ({})", m.name(), m.life())).collect();
    if !halts.is_empty() { cx.note(say!("Some decays lead first to an excited state, which is left out here. These nuclei have one that lasts a while: {all}", all = halts.join(", "))) }
    if v.last().is_some_and(|l| l.0.half().is_some()) && v.last().is_some_and(|l| l.0.seconds().is_some_and(|s| s > 1e17)) { cx.note("The last one is not quite stable, but lives longer than the universe is old") }
    let col = |name: &str, f: &dyn Fn(&(Nuclide, Option<(&'static str, Option<f64>)>)) -> String| rule(name, list(v.iter().map(|x| text(f(x))).collect()));
    done(Expr::call("Tabular", vec![list(vec![col("isotope", &|x| x.0.name()), col("half-life", &|x| x.0.life()), col("decay", &|x| x.1.map_or(String::new(), |d| called(d.0))), col("share", &|x| x.1.map_or(String::new(), |d| portion(d.1)))])]))
}
/// Neutrons to the right, protons upwards: alpha goes down two and left two, beta minus up one and left one.
pub fn chain_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    let v = way(n);
    let at: Vec<[f64; 2]> = v.iter().map(|x| [(x.0.a() - x.0.z()) as f64, x.0.z() as f64]).collect();
    let end = |k: usize, up: bool| at.iter().map(|p| p[k]).fold(if up { f64::MIN } else { f64::MAX }, |x, y| if up { x.max(y) } else { x.min(y) });
    let mut p = Picture::new([end(0, false) - 2.0, end(0, true) + 3.0], [end(1, false) - 1.5, end(1, true) + 1.5]).option("axes", Expr::sym("True"));
    for w in at.windows(2) {
        let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
        let r = d[0].hypot(d[1]).max(1e-9);
        let (u, tip) = ([d[0] / r, d[1] / r], [w[1][0] - 0.22 * d[0] / r, w[1][1] - 0.22 * d[1] / r]);
        let colour = if d[1] < 0.0 { "series1" } else { "series2" };
        p = p.line([w[0], tip], colour, 1.5).line([[tip[0] - 0.25 * u[0] - 0.12 * u[1], tip[1] - 0.25 * u[1] + 0.12 * u[0]], tip, [tip[0] - 0.25 * u[0] + 0.12 * u[1], tip[1] - 0.25 * u[1] - 0.12 * u[0]]], colour, 1.5);
    }
    for (x, q) in v.iter().zip(&at) {
        p = p.disc(*q, 0.18, if x.0.stable() { "good" } else { "ink" }).mark(x.0.key(), say!("{n}: {t}", n = x.0.name(), t = x.0.life()), None).text([q[0] + 0.3, q[1] - 0.6], x.0.key(), "ink", 1);
    }
    done(p.option("title", text("neutrons to the right, protons upwards")).say(say!("The decay of {a} step by step down to {b}, {n} in all. Every alpha decay goes two protons down, every beta minus decay one up", a = v[0].0.name(), n = v.len() - 1, b = v[v.len() - 1].0.name())).done())
}
pub fn mass(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    let Some((_, _, guessed)) = n.excess() else { return cx.refuse(No::Input, "Its mass is not known") };
    if guessed { cx.note("It was not measured but estimated from neighbouring nuclei") }
    cx.note("The mass of one neutral atom with its electrons. u is a twelfth of a carbon-12 atom, 1.66054 × 10^-27 kg");
    done(mass_of(&n)?)
}
pub fn binding(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    let Some(b) = n.binding().filter(|_| n.a() > 1) else { return cx.refuse(No::Input, "A single particle has no binding energy") };
    if n.excess().is_some_and(|e| e.2) { cx.note("The mass was not measured but estimated from neighbouring nuclei") }
    cx.note("The parts, as hydrogen atoms and neutrons, weigh more than the whole atom; the difference is the binding energy by E = m c^2");
    let e = b / 1000.0;
    done(list(vec![rule("binding energy", of(e, 6, "MeV")), rule("per nucleon", of(e / n.a() as f64, 4, "MeV")), rule("missing mass", of(e / U_MEV, 5, "u"))]))
}
/// What a nucleus becomes by alpha or by beta decay, as an equation, whether or not it does so mostly.
fn turned(cx: &mut Cx, a: &[Expr], modes: &[&str], how: &str) -> R {
    let n = get(cx, &a[0])?;
    let name = n.name();
    let Some((mode, share)) = n.decays().into_iter().find(|d| modes.contains(&d.0) && d.1.is_some_and(|p| p > 0.0)) else {
        return cx.refuse(No::Input, if n.stable() { say!("{n} is stable: it does not decay", n = capital(&name)) } else { say!("No {how} decay of {n} has been measured. Ask what {n} decays into", how = how.to_string(), n = name) });
    };
    cx.note(say!("Of all decays of {n} this is {p}", n = name, p = portion(share)));
    let out = match mode { "A" => "He-4", "B-" => "e- + antineutrino", _ => "e+ + neutrino" };
    if modes.len() > 1 { cx.note(if mode == "B-" { "A neutron becomes a proton: the mass number stays and the atomic number grows by 1" } else { "A proton becomes a neutron: the mass number stays and the atomic number falls by 1. Instead of sending out a positron the nucleus can catch an electron" }) } else { cx.note("A helium-4 nucleus flies away: the mass number falls by 4 and the atomic number by 2") }
    done(text(format!("{} -> {} + {out}", n.key(), n.daughter(mode).unwrap_or_default())))
}
pub fn alpha(cx: &mut Cx, a: &[Expr]) -> R {
    turned(cx, a, &["A"], "alpha")
}
pub fn beta(cx: &mut Cx, a: &[Expr]) -> R {
    turned(cx, a, &["B-", "B+", "EC", "e+", "EC+B+"], "beta")
}
/// Only alpha decay changes the mass number, by 4; every beta minus decay gives back one proton.
pub fn count_decays(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, m) = (get(cx, &a[0])?, get(cx, &a[1])?);
    let fall = n.a() as i64 - m.a() as i64;
    let alphas = fall / 4;
    let betas = 2 * alphas - (n.z() as i64 - m.z() as i64);
    if fall < 0 || fall % 4 != 0 { return cx.refuse(No::Input, "Alpha decay lowers the mass number by 4 and beta decay leaves it, so the mass numbers have to differ by 0, 4, 8 and so on") }
    cx.note("The mass number falls by 4 with every alpha decay and stays with a beta decay. The atomic number falls by 2 with an alpha decay and grows by 1 with a beta minus decay");
    done(list(vec![rule("alpha decays", Expr::from(alphas)), rule(if betas < 0 { "beta plus decays or electron captures" } else { "beta minus decays" }, Expr::from(betas.abs()))]))
}
pub fn tightest(cx: &mut Cx, _: &[Expr]) -> R {
    credit(cx, "the masses of the nuclei");
    cx.spend(50_000)?;
    let mut v: Vec<(f64, Nuclide)> = rows().filter(|n| !n.excited() && n.a() > 1 && n.excess().is_some_and(|e| !e.2)).map(|n| (n.binding().unwrap_or(0.0) / 1000.0 / n.a() as f64, n)).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    cx.note("Per nucleon. Many books name iron-56, which has the least mass per nucleon, because it has more protons, and those are lighter than neutrons");
    done(list(v[..3].iter().map(|(b, n)| rule(&n.name(), of(*b, 5, "MeV"))).collect()))
}
pub fn most_stable(cx: &mut Cx, _: &[Expr]) -> R {
    credit(cx, "the half-lives of the isotopes");
    cx.spend(50_000)?;
    let mut n = [0i64; 130];
    for i in rows().filter(|i| i.stable() && !i.excited()) { if let Some(k) = n.get_mut(i.z() as usize) { *k += 1 } }
    let mut v: Vec<(i64, usize)> = n.iter().enumerate().map(|(z, k)| (*k, z)).filter(|x| x.0 > 0).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    cx.note("Stable means that no decay has been seen");
    // The first and all that share the second place
    let second = v[1].0;
    done(list(v.iter().take_while(|x| x.0 >= second).map(|(k, z)| rule(title(*z as _), Expr::from(*k))).collect()))
}
/// The most tightly bound nucleus for every number of nucleons.
pub fn binding_plot(cx: &mut Cx, _: &[Expr]) -> R {
    credit(cx, "the masses of the nuclei");
    cx.spend(50_000)?;
    let mut best = vec![0f64; 260];
    for n in rows().filter(|n| !n.excited() && n.a() > 1 && n.a() < 260 && n.excess().is_some_and(|e| !e.2)) {
        let b = n.binding().unwrap_or(0.0) / 1000.0 / n.a() as f64;
        best[n.a()] = best[n.a()].max(b);
    }
    let points = best.iter().enumerate().filter(|b| *b.1 > 0.0).map(|(a, b)| list(vec![Expr::from(a as i64), Expr::real((b * 1000.0).round() / 1000.0)])).collect();
    cx.note("For every number of nucleons the most tightly bound nucleus. The top is at nickel-62, close to iron: lighter ones give energy when they fuse, heavier ones when they split");
    done(Expr::call("ListLinePlot", vec![list(points), Expr::call("Rule", vec![Expr::sym("AxesLabel"), list(vec![text("nucleons"), text("MeV per nucleon")])])]))
}
pub fn decay_energy(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    let mode = n.decays().first().map(|d| d.0).filter(|_| !n.stable());
    let Some((mode, d)) = mode.and_then(|m| Some((m, find(&n.daughter(m)?)?))) else { return cx.refuse(No::Unsupported, "This is worked out for alpha, beta and gamma decay, and this nucleus does none of these in a way that was measured") };
    let light = match mode { "A" => "He-4", "p" => "H-1", "n" => "n", _ => "" };
    let x = |n: &Nuclide| n.excess().map(|e| e.0.to_f64());
    let (Some(q), false) = (x(&n).zip(x(&d)).map(|(p, d)| p - d - find(light).and_then(|l| x(&l)).unwrap_or(0.0)), n.excess().is_some_and(|e| e.2) || d.excess().is_some_and(|e| e.2) || mode.starts_with('2') && mode != "2B-") else {
        return cx.refuse(No::Input, "The masses that this needs were not measured");
    };
    cx.note(say!("From the masses of {a} and {b}, by {how}", a = n.name(), b = d.name(), how = called(mode)));
    if mode.starts_with('B') { cx.note("The electron and the neutrino share it, so the electron has anything up to this") }
    if mode == "B+" { cx.note("Of this 1.022 MeV go into making a positron, if one flies away") }
    done(of(q / 1000.0, 5, "MeV"))
}

// ---------- reactions ----------

/// One side: `U-235 + n`, `3 n`, `d + t`, `alpha`: how many of what.
fn side(t: &str) -> Option<Vec<(i64, String)>> {
    t.split(" + ").flat_map(|p| p.split(" and ")).map(|p| {
        let p = p.trim();
        let (k, name) = match p.split_once(' ') { Some((k, r)) if k.parse::<i64>().is_ok_and(|k| k > 0 && k < 100) && r.trim() != "h" => (k.parse().ok()?, r.trim()), _ => (1, p) };
        let l = low(name);
        let key = match l.as_str() {
            "n" | "neutron" | "neutrons" | "n-1" => "n".into(), "p" | "proton" | "protons" => "H-1".into(), "d" | "deuteron" => "H-2".into(), "t" | "triton" => "H-3".into(),
            "alpha" | "α" | "alpha particle" | "alphas" => "He-4".into(), "gamma" | "γ" | "energy" => "gamma".into(),
            _ => match name.strip_suffix('n').and_then(|k| k.parse::<i64>().ok()) { Some(k) => return Some((k, "n".into())), None => read(name)?.as_str()?.to_string() },
        };
        Some((k, key))
    }).collect()
}
/// `H-2 + H-3 -> He-4 + n`, kept as a text in one form.
pub fn read_reaction(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches('?').trim().replace("\u{2192}", "->").replace("=>", "->").replace("-->", "->");
    let (l, r) = t.split_once("->")?;
    let spaced = |s: &str| s.replace('+', " + ").split_whitespace().collect::<Vec<_>>().join(" ");
    let write = |v: Vec<(i64, String)>| v.iter().map(|(k, n)| if *k == 1 { n.clone() } else { format!("{k} {n}") }).collect::<Vec<_>>().join(" + ");
    Some(text(format!("{} -> {}", write(side(&spaced(l))?), write(side(&spaced(r))?))))
}
pub fn is_reaction(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_reaction(t).is_some_and(|r| r == *e))
}
/// The same with one unknown: `Ra-226 -> Rn-222 + ?`
pub fn read_open(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches('.').replace(" x ", " ? ").replace("__", "?").replace("\u{2192}", "->").replace("=>", "->").replace("-->", "->");
    // The reader of questions takes a question mark at the end away
    let t = if t.ends_with('+') || t.ends_with("->") { format!("{t} ?") } else { t };
    let t = t.strip_suffix(" x").map_or(t.clone(), |r| format!("{r} ?"));
    let (l, r) = t.split_once("->")?;
    let rest = |s: &str| -> Option<String> {
        let v: Vec<&str> = s.split('+').map(str::trim).filter(|p| *p != "?").collect();
        if v.is_empty() { return Some(String::new()) }
        side(&v.join(" + ")).map(|v| v.iter().map(|(k, n)| if *k == 1 { n.clone() } else { format!("{k} {n}") }).collect::<Vec<_>>().join(" + "))
    };
    let whole = |s: String, open: bool| match (s.is_empty(), open) { (true, true) => Some("?".to_string()), (true, false) => None, (_, true) => Some(s + " + ?"), _ => Some(s) };
    let (x, y) = (l.contains('?'), r.contains('?'));
    if x == y || t.matches('?').count() != 1 { return None }
    Some(text(format!("{} -> {}", whole(rest(l)?, x)?, whole(rest(r)?, y)?)))
}
pub fn is_open(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_open(t).is_some_and(|r| r == *e))
}
/// Nucleons and charges are the same on both sides, and so the gap tells what is missing.
pub fn complete(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let Some((l, r)) = t.split_once(" -> ") else { return cx.refuse(No::Input, "Write it as Ra-226 -> Rn-222 + ?") };
    let sum = |cx: &mut Cx, s: &str| -> R<(i64, i64)> {
        let mut n = (0, 0);
        for (k, name) in side(&s.replace(" + ?", "")).unwrap_or_default().iter().filter(|x| x.1 != "gamma") { let x = get(cx, &text(name.as_str()))?; n = (n.0 + k * x.a() as i64, n.1 + k * x.z() as i64); }
        Ok(n)
    };
    let (x, y) = (sum(cx, l)?, sum(cx, r)?);
    let (m, z) = if r.contains('?') { (x.0 - y.0, x.1 - y.1) } else { (y.0 - x.0, y.1 - x.1) };
    cx.note(say!("The mass numbers and the charges add up to the same on both sides. What is missing has the mass number {m} and the charge {z}", m, z));
    done(text(match (m, z) {
        (0, 0) => "gamma, or nothing: both sides are the same already".into(),
        (0, -1) => "an electron, with an antineutrino: beta minus decay".into(),
        (0, 1) => "a positron, with a neutrino: beta plus decay".into(),
        (1, 0) => "a neutron".into(),
        (m, 0) if m > 0 => format!("{m} neutrons"),
        _ => {
            let key = format!("{}-{m}", usize::try_from(z).ok().filter(|z| (1..=118).contains(z)).map_or("?", symbol));
            let Some(n) = find(&key) else { return cx.refuse(No::Input, say!("There is no nucleus with the mass number {m} and the charge {z}, so something in this reaction is wrong", m, z)) };
            if key == "He-4" { "an alpha particle, He-4".into() } else if key == "H-1" { "a proton, H-1".into() } else { format!("{}, {key}", n.name()) }
        }
    }))
}
pub fn reaction(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let Some((l, r)) = t.split_once(" -> ").and_then(|(l, r)| Some((side(l)?, side(r)?))) else { return cx.refuse(No::Input, "Write it as H-2 + H-3 -> He-4 + n") };
    let sum = |cx: &mut Cx, v: &[(i64, String)]| -> R<(i64, i64, f64)> {
        let mut s = (0, 0, 0.0);
        for (k, n) in v.iter().filter(|x| x.1 != "gamma") {
            let n = get(cx, &text(n.as_str()))?;
            let Some((e, _, false)) = n.excess() else { return cx.refuse(No::Input, say!("The mass of {n} was not measured", n = n.name())) };
            s = (s.0 + k * n.a() as i64, s.1 + k * n.z() as i64, s.2 + *k as f64 * e.to_f64());
        }
        Ok(s)
    };
    let (x, y) = (sum(cx, &l)?, sum(cx, &r)?);
    if x.0 != y.0 {
        return cx.refuse(No::Input, say!("This does not add up: {a} nucleons on the left and {b} on the right", a = x.0, b = y.0));
    }
    if x.1 != y.1 {
        return cx.refuse(No::Input, say!("This does not add up: {a} protons on the left and {b} on the right. Decays with electrons are asked as decay energy of an isotope", a = x.1, b = y.1));
    }
    let q = (x.2 - y.2) / 1000.0;
    cx.note(if q > 0.0 { "The masses on the left are larger; the difference comes out as energy" } else { "The masses on the right are larger, so at least this much energy has to be put in" });
    let mut v = vec![rule(if q > 0.0 { "energy set free" } else { "energy needed" }, of(q.abs(), 5, "MeV"))];
    if q > 0.0 && x.0 > 0 {
        v.push(rule("per kilogram of what goes in", near(q * 1e6 * EV * AVOGADRO * 1000.0 / (x.0 as f64 + x.2 / 1000.0 / U_MEV), 3, &[("TJ", 1e12), ("GJ", 1e9), ("MJ", 1e6), ("J", 1.0)])));
    }
    done(list(v))
}
/// What is left over five half-lives, in the unit of the half-life.
pub fn left_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let n = get(cx, &a[0])?;
    need_life(cx, &n)?;
    let Some((v, u)) = n.half().and_then(|h| { let [v, u] = h.args_of("Quantity")? else { return None }; Some((v.args_of("Around").map_or(v.clone(), |a| a[0].clone()).as_rat()?, u.as_str()?.to_string())) }) else { return cx.refuse(No::Input, "Its half-life is not known as a number") };
    let points = (0..=50).map(|k| list(vec![Expr::rat(&v * &Rat::frac(k, 10)), if k % 10 == 0 { Expr::frac(100, 1 << (k / 10)) } else { digits(100.0 * 0.5f64.powf(k as f64 / 10.0), 4) }])).collect();
    done(Expr::call("ListLinePlot", vec![list(points), Expr::call("Rule", vec![Expr::sym("AxesLabel"), list(vec![text(u), text("% left")])])]))
}
