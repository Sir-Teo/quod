//! Small things about words that need no table of thousands: the parts that words are made of, pig latin, pages and typing speed.
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Beginnings end in a hyphen and endings begin with one, as dictionaries write them.
const PARTS: &[(&str, &str, &str)] = &[
    ("a-|an-", "not, without", "atypical, anaemia"), ("anti-", "against", "antibiotic"), ("auto-", "self", "autobiography"), ("bi-", "two, twice", "bicycle"), ("bio-", "life", "biology"), ("cardio-", "heart", "cardiology"),
    ("chrono-", "time", "chronology"), ("co-", "together, with", "cooperate"), ("counter-", "against, opposite", "counteract"), ("de-", "away, down, undo", "defrost"), ("derm-|dermato-", "skin", "dermatology"), ("dis-", "not, apart", "disagree"),
    ("dys-", "bad, difficult", "dysfunction"), ("eu-", "good, well", "eulogy"), ("ex-", "out, former", "export, ex-president"), ("geo-", "earth", "geology"), ("haemo-|hemo-", "blood", "haemoglobin"), ("hetero-", "different", "heterogeneous"),
    ("homo-", "same", "homogeneous"), ("hydro-", "water", "hydroelectric"), ("hyper-", "over, too much", "hyperactive"), ("hypo-", "under, too little", "hypothermia"), ("inter-", "between", "international"), ("intra-", "within", "intravenous"),
    ("iso-", "equal", "isotherm"), ("macro-", "large", "macroeconomics"), ("mal-", "bad", "malfunction"), ("micro-", "small; a millionth in units", "microscope"), ("mis-", "wrongly", "misunderstand"), ("mono-", "one", "monologue"),
    ("multi-", "many", "multicoloured"), ("neo-", "new", "neoclassical"), ("neuro-", "nerve", "neurology"), ("non-", "not", "nonsense"), ("omni-", "all", "omnivore"), ("para-", "beside, beyond", "parallel"), ("peri-", "around", "perimeter"),
    ("phono-", "sound", "phonograph"), ("photo-", "light", "photograph"), ("poly-", "many", "polygon"), ("post-", "after", "postwar"), ("pre-", "before", "prehistoric"), ("pseudo-", "false", "pseudonym"), ("psycho-", "mind", "psychology"),
    ("re-", "again, back", "rebuild"), ("semi-", "half", "semicircle"), ("sub-", "under", "submarine"), ("super-", "above, more than", "supernatural"), ("syn-|sym-", "together", "synchronise, symphony"), ("tele-", "far", "telephone"),
    ("thermo-", "heat", "thermometer"), ("trans-", "across", "transport"), ("tri-", "three", "triangle"), ("un-", "not, undo", "unhappy, untie"), ("uni-", "one", "unicycle"),
    ("-able|-ible", "can be done", "readable"), ("-algia", "pain", "neuralgia"), ("-archy", "rule", "monarchy"), ("-cide", "killing", "insecticide"), ("-cracy", "rule, power", "democracy"), ("-ectomy", "cutting out", "appendectomy"),
    ("-emia|-aemia", "of the blood", "anaemia"), ("-ful", "full of", "careful"), ("-gram", "something written or drawn", "diagram"), ("-graphy", "writing, describing", "geography"), ("-ism", "a doctrine or a practice", "realism"), ("-itis", "inflammation", "tonsillitis"),
    ("-less", "without", "careless"), ("-logy|-ology", "study of", "biology"), ("-mania", "madness, great liking", "kleptomania"), ("-meter", "a device that measures", "thermometer"), ("-ness", "a state", "kindness"), ("-oma", "a tumour", "melanoma"),
    ("-osis", "a condition, often an illness", "neurosis"), ("-pathy", "feeling, illness", "sympathy, neuropathy"), ("-phile", "somebody who loves it", "bibliophile"), ("-phobia", "fear", "claustrophobia"), ("-scope", "a device to look with", "microscope"),
    ("-tomy", "cutting", "lobotomy"), ("-ward|-wards", "in the direction of", "homeward"),
];
fn part(t: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    PARTS.iter().find(|p| p.0.split('|').any(|x| x == t))
}
/// The hyphen says that a part is meant, and without one "auto" is a word.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace('\u{2010}', "-");
    ((t.starts_with('-') != t.ends_with('-')) && t.trim_matches('-').len() > 1 && t.trim_matches('-').bytes().all(|b| b.is_ascii_lowercase()) || t == "a-").then(|| Expr::str(t))
}
pub fn is_part(e: &Expr) -> bool {
    e.as_str().and_then(read).is_some()
}
pub fn meaning(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    cx.spend(100)?;
    let Some((_, m, like)) = part(t) else { return cx.refuse(No::Unsupported, say!("The list has {n} beginnings and endings of words, and {t} is not among them", n = PARTS.len(), t = t.to_string())) };
    cx.note(say!("As in {like}", like = *like));
    Ok(Out::Done(Expr::str(*m)))
}
/// "string" is "ingstray", and a word that begins with a vowel gets "way".
pub fn pig_latin(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("").to_lowercase();
    cx.spend(20 * t.len() as u64)?;
    let one = |w: &str| {
        let b = w.as_bytes();
        let vowel = |k: usize| b"aeiou".contains(&b[k]) && !(b[k] == b'u' && k > 0 && b[k - 1] == b'q') || b[k] == b'y' && k > 0;
        match (0..b.len()).find(|k| vowel(*k)) { Some(0) => format!("{w}way"), Some(k) => format!("{}{}ay", &w[k..], &w[..k]), None => format!("{w}ay") }
    };
    if !t.bytes().all(|b| b.is_ascii_lowercase() || b == b' ') { return cx.refuse(No::Input, "Pig latin is made here of words with the letters a to z") }
    if t.split(' ').any(|w| w.starts_with(['a', 'e', 'i', 'o', 'u'])) { cx.note("A word that begins with a vowel gets “way” here. Others add “ay” or “yay”") }
    Ok(Out::Done(Expr::str(t.split_whitespace().map(one).collect::<Vec<_>>().join(" "))))
}
fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(k), v])
}
pub fn pages(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| (1..=1_000_000_000).contains(n)) else { return cx.refuse(No::Input, "This needs a number of words, 1 or more") };
    cx.spend(1)?;
    cx.note("Counted with 500 words on a page with single spacing and 250 with double spacing, at 12 points. Letters, margins and headings change that much");
    let of = |k: i64| Expr::real((n as f64 / k as f64 * 10.0).round() / 10.0);
    Ok(Out::Done(Expr::list(vec![rule("pages with single spacing, about", of(500)), rule("pages with double spacing, about", of(250))])))
}
pub fn speed(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), Some(m)) = (a[0].as_rat(), a[1].as_rat()) else { return cx.refuse(No::Input, "This needs two numbers written out") };
    if n.is_neg() || m <= Rat::zero() { return cx.refuse(No::Input, "The time has to be longer than 0") }
    cx.spend(1)?;
    Ok(Out::Done(Expr::rat(&n * &m.recip())))
}
