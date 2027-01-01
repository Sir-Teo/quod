//! How much is left, how old something is, how active it is.
use crate::isotope::{self, need_life};
use crate::tool::*;
use quod_area::unit::{number, quantity, typed};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const LN2: f64 = std::f64::consts::LN_2;
/// Of carbon-14, in years: measured (NUBASE2020), and the older figure that ages are counted with by agreement.
const CARBON: f64 = 5700.0;
const LIBBY: f64 = 5568.0;

/// What there is at the beginning: `100 g`, `5 MBq`, `1000 atoms`, `800`.
pub fn read_amount(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = ["sample of ", "piece of "].iter().find_map(|w| l.strip_prefix(w)).unwrap_or(&l);
    let l = [" counts per minute", " counts per second", " counts a minute", " cpm"].iter().find_map(|w| l.strip_suffix(w)).unwrap_or(l);
    let bare = [" atoms", " nuclei", " atom", " counts", " sample", " %", "%", " percent"].iter().find_map(|w| Some((l.strip_suffix(w)?, w.contains(['%', 'r']) && !w.contains('t'))));
    let e = match bare { Some((n, _)) if l.ends_with(['%', 't']) => quantity(typed(n.trim())?, "%"), Some((n, _)) => typed(&n.replace(',', ""))?, None => typed(l).or_else(|| quod_area::unit::read(t.trim()))? };
    Some(e).filter(is_amount)
}
pub fn is_amount(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r.to_f64() > 0.0) || ["kg", "Bq", "mol", "%"].iter().any(|u| is(e, u))
}
/// `iodine-131 is 8 days`: a half-life that the question itself gives. It counts, and not the measured one.
pub fn read_told(t: &str) -> Option<Expr> {
    let (who, life) = t.split_once(" is ")?;
    isotope::read(who)?;
    quod_area::unit::read(life.trim().trim_start_matches("about ").trim_start_matches("approximately ")).filter(is_told)
}
pub fn is_told(e: &Expr) -> bool {
    is(e, "s") && base(e).is_some_and(|t| t > 0.0)
}
fn part(cx: &mut Cx, seconds: f64, half: f64) -> f64 {
    let n = seconds / half;
    cx.note(say!("That is {n} half-lives", n = digits(n, 4)));
    0.5f64.powf(n)
}
fn scaled(e: &Expr, by: f64) -> Expr {
    let v = |x: &Expr| digits(quod_area::draw::num(x).unwrap_or(0.0) * by, 4);
    match e.args_of("Quantity") { Some([x, u]) => quantity(v(x), u.as_str().unwrap_or("")), _ => v(e) }
}
pub fn remaining(cx: &mut Cx, a: &[Expr]) -> R {
    let n = isotope::get(cx, &a[1])?;
    let half = need_life(cx, &n)?;
    let t = si(cx, &a[2])?;
    let p = part(cx, t, half);
    if a[0].args_of("Quantity").is_none() { cx.note("Which atom decays when is chance; for few atoms this is only the average") }
    done(scaled(&a[0], p))
}
pub fn remaining_share(cx: &mut Cx, a: &[Expr]) -> R {
    let n = isotope::get(cx, &a[0])?;
    let half = need_life(cx, &n)?;
    let t = si(cx, &a[1])?;
    let p = part(cx, t, half);
    done(percent(p))
}
fn share(cx: &Cx, e: &Expr) -> R<f64> {
    let p = plain(cx, e)?;
    if p <= 0.0 { return cx.refuse(No::Input, "By the law of decay a part is always left, so nothing left says only that it was long ago, more than some ten half-lives") }
    if p > 1.0 { return cx.refuse(No::Input, "More than 100 % cannot be left of what was there. Carbon-14 above 100 % means that something grew after the bomb tests of the 1950s") }
    Ok(p)
}
pub fn until(cx: &mut Cx, a: &[Expr]) -> R {
    let n = isotope::get(cx, &a[0])?;
    let (half, p) = (need_life(cx, &n)?, share(cx, &a[1])?);
    let k = (1.0 / p).log2();
    cx.note(say!("That is {n} half-lives", n = digits(k, 4)));
    done(time(half * k, 4))
}
/// From one amount down to another: 80 g to 10 g.
pub fn until_amount(cx: &mut Cx, a: &[Expr]) -> R {
    let n = isotope::get(cx, &a[1])?;
    let (half, k) = (need_life(cx, &n)?, halvings(cx, &a[0], &a[2])?);
    done(time(half * k, 4))
}
/// How many half-lives lie between two amounts.
fn halvings(cx: &mut Cx, start: &Expr, left: &Expr) -> R<f64> {
    let of = |e: &Expr| base(e).or_else(|| Some(e.as_rat()?.to_f64()));
    let (Some(x), Some(y)) = (of(start), of(left).filter(|_| ["kg", "Bq", "mol", "%"].iter().all(|u| is(start, u) == is(left, u)))) else { return cx.refuse(No::Input, "Both amounts have to be of the same kind: two masses, two activities or two numbers") };
    if y >= x || y <= 0.0 { return cx.refuse(No::Input, "There has to be less at the end than at the beginning, and more than nothing") }
    let k = (x / y).log2();
    cx.note(say!("That is {n} half-lives", n = digits(k, 4)));
    Ok(k)
}
/// The same with a half-life that is given: exact for a half, a quarter, an eighth.
pub fn until_with(cx: &mut Cx, a: &[Expr]) -> R {
    above(cx, &a[0])?;
    let k = (1.0 / share(cx, &a[1])?).log2();
    let Some([v, u]) = a[0].args_of("Quantity") else { return cx.refuse(No::Input, "This needs a half-life with a unit") };
    let k = if (k - k.round()).abs() < 1e-13 { Expr::from(k.round() as i64) } else { digits(k, 15) };
    cx.note(say!("That is {n} half-lives", n = digits(quod_area::draw::num(&k).unwrap_or(0.0), 4)));
    match (v.as_rat(), k.as_rat()) {
        (Some(v), Some(n)) => { let all = &v * &n; done(quantity(if k.as_i64().is_some() { Expr::rat(all) } else { digits(all.to_f64(), 6) }, u.as_str().unwrap_or(""))) }
        _ => cx.refuse(No::Input, "This needs a half-life written out as a number"),
    }
}
/// From how much there was before and after a time.
pub fn half_from(cx: &mut Cx, a: &[Expr]) -> R {
    above(cx, &a[2])?;
    let k = halvings(cx, &a[0], &a[1])?;
    match a[2].args_of("Quantity") { Some([v, u]) => done(quantity(digits(quod_area::draw::num(v).unwrap_or(0.0) / k, 5), u.as_str().unwrap_or(""))), _ => cx.refuse(No::Input, "This needs a time with a unit") }
}
pub fn mean_life(cx: &mut Cx, a: &[Expr]) -> R {
    let n = isotope::get(cx, &a[0])?;
    cx.note("The mean lifetime is the half-life divided by the natural logarithm of 2; after it 36.8 % are left");
    let t = need_life(cx, &n)? / LN2;
    done(time(t, 4))
}
pub fn constant(cx: &mut Cx, a: &[Expr]) -> R {
    let n = isotope::get(cx, &a[0])?;
    cx.note("The natural logarithm of 2 divided by the half-life: the part that decays per second, as long as it is small");
    let t = need_life(cx, &n)?;
    done(of(LN2 / t, 4, "1/s"))
}
/// The share of carbon-14 that is left: 25 %, 0.25, a quarter.
pub fn read_left(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = [" of the original amount", " of the original", " of what it had", " of its original amount", " left", " of a living thing", " of modern"].iter().find_map(|w| l.strip_suffix(w)).unwrap_or(&l);
    let word = match l { "half" => Some((1, 2)), "quarter" | "one quarter" | "one fourth" => Some((1, 4)), "third" | "one third" => Some((1, 3)), "eighth" | "one eighth" | "an eighth" => Some((1, 8)), "tenth" | "one tenth" => Some((1, 10)), _ => None };
    if let Some((n, d)) = word { return Some(Expr::frac(n, d)) }
    let of = ["%", " percent", " per cent"].iter().find_map(|p| l.strip_suffix(p));
    let v = match of { Some(n) => &number(n.trim())? * &quod_num::Rat::frac(1, 100), None => typed(l)?.as_rat().filter(|v| v.to_f64() <= 1.0)? };
    Some(Expr::rat(v)).filter(is_left)
}
/// Also 0 and 120 %, which people do ask about and which the answer refuses with its reason.
pub fn is_left(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| (0.0..=100.0).contains(&r.to_f64()))
}
pub fn said_left(e: &Expr) -> String {
    e.as_rat().map_or(String::new(), |r| format!("{} %", Expr::rat(&r * &quod_num::Rat::from(100))))
}
pub fn carbon_age(cx: &mut Cx, a: &[Expr]) -> R {
    let k = (1.0 / share(cx, &a[0])?).log2();
    // The half-life that the question gives counts, and is 5700 years where it gives none
    above(cx, &a[1])?;
    let told = si(cx, &a[1])? / YEAR;
    let own = (told - CARBON).abs() < 1e-6 * CARBON;
    if !own && !(5000.0..6500.0).contains(&told) { return cx.refuse(No::Input, "This is not the half-life of carbon-14, which is about 5700 years. For another isotope ask after which time a part of it is left") }
    let age = told * k;
    if age > 50_000.0 {
        return cx.refuse(No::Input, "So little carbon-14 is left that it cannot be told from the traces that come in later. Radiocarbon dating reaches back about 50,000 years");
    }
    if own {
        source(cx, "F. G. Kondev, M. Wang, W. J. Huang, S. Naimi, G. Audi: The NUBASE2020 evaluation of nuclear physics properties, Chinese Physics C 45 (2021) 030001", "the half-life of carbon-14, 5700 ± 30 years".into(), "CC BY 3.0");
        cx.note("The measured half-life of carbon-14, 5700 ± 30 years; with the 5730 years of many school books it is half a percent more");
    } else {
        cx.note(say!("Worked out with the half-life that was told, {t} years. Measured are 5700 ± 30 years", t = digits(told, 5)));
    }
    cx.note("Laboratories give radiocarbon years, counted with 5568 years by agreement, and turn them into calendar years with the rings of old trees, because there was not always as much carbon-14 in the air. A real date can differ by several hundred years");
    done(list(vec![rule("age", of(age, 4, "yr")), rule("radiocarbon years", of(LIBBY * k, 4, "yr"))]))
}
/// What one gram or so gives off: atoms times decay constant.
pub fn activity(cx: &mut Cx, a: &[Expr]) -> R {
    let n = isotope::get(cx, &a[1])?;
    let (kg, half) = (above(cx, &a[0])?, need_life(cx, &n)?);
    let q = kg * 1000.0 / n.weight() * AVOGADRO * LN2 / half;
    cx.note("Decays per second of this isotope alone. What it turns into is often radioactive as well, and that is not counted. How dangerous a source is does not follow from this number");
    let bq = near(q, 3, &[("TBq", 1e12), ("GBq", 1e9), ("MBq", 1e6), ("kBq", 1e3), ("Bq", 1.0)]);
    done(list(vec![rule("activity", bq), rule("in curies", near(q / 3.7e10, 3, &[("Ci", 1.0), ("mCi", 1e-3), ("µCi", 1e-6), ("nCi", 1e-9), ("pCi", 1e-12)]))]))
}
/// Lead-206 for each uranium-238 atom that is still there.
pub fn uranium_age(cx: &mut Cx, a: &[Expr]) -> R {
    let n = isotope::get(cx, &text("U-238"))?;
    let (r, half) = (plain(cx, &a[0])?, need_life(cx, &n)?);
    if !(r > 0.0 && r < 1.1) {
        return cx.refuse(No::Input, "The ratio of lead-206 to uranium-238 atoms has to be more than 0, and in rocks of this Earth it is at most 1");
    }
    cx.note("If no lead was there at the beginning and nothing went in or out since. Laboratories check that with a second clock, uranium-235 and lead-207");
    done(time(half * (1.0 + r).log2(), 4))
}
/// Argon-40 for each potassium-40 atom that is still there. Only about a tenth of the decays gives argon.
pub fn potassium_age(cx: &mut Cx, a: &[Expr]) -> R {
    let n = isotope::get(cx, &text("K-40"))?;
    let (r, half) = (plain(cx, &a[0])?, need_life(cx, &n)?);
    if !(r > 0.0 && r < 2.0) {
        return cx.refuse(No::Input, "The ratio of argon-40 to potassium-40 atoms has to be more than 0, and in rocks of this Earth it is well below 2");
    }
    cx.note("10.72 % of the decays of potassium-40 give argon-40, the others calcium-40. This holds if the melt had lost all its argon and the rock has kept it since");
    done(time(half * (1.0 + r / 0.1072).log2(), 4))
}
