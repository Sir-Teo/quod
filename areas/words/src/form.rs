//! Forms of words: plurals, past tenses, comparisons, spellings of two countries.
use crate::data::{cite_list, dictionary, forms, forms_of, list, List};
use crate::dict::{refuse_unknown, word};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

/// The regular forms, as `rules` in tools/build.py: a table line stands only where they are wrong.
pub fn regular(w: &str, kind: char) -> Vec<String> {
    let end = |s: &[&str]| s.iter().any(|e| w.ends_with(e));
    let cut = &w[..w.len() - w.chars().last().map_or(0, char::len_utf8)];
    let y = w.ends_with('y') && cut.ends_with(|c: char| !"aeiou".contains(c));
    let s = if y { format!("{cut}ies") } else if end(&["s", "x", "z", "ch", "sh"]) { format!("{w}es") } else { format!("{w}s") };
    let ed = if end(&["e"]) { format!("{w}d") } else if y { format!("{cut}ied") } else { format!("{w}ed") };
    match kind {
        'n' => vec![s],
        'v' => vec![ed.clone(), ed, if end(&["e"]) && w.len() > 2 && !cut.ends_with(['e', 'o', 'y']) { format!("{cut}ing") } else { format!("{w}ing") }, s],
        _ => vec![format!("{}r", &ed[..ed.len() - 1]), format!("{}st", &ed[..ed.len() - 1])],
    }
}
/// `mice/mouses*`, `traveled^A/travelled^B` as words, the usual ones first, with what is special about each.
fn choices(slot: &str) -> Vec<(String, &'static str)> {
    let mut v: Vec<_> = slot.split('/').filter(|x| !x.is_empty()).map(|x| match x.as_bytes().last() {
        Some(b'*') => (x.trim_end_matches('*').to_string(), "rare"),
        _ => match x.split_once('^') { Some((x, "A")) => (x.into(), "American"), Some((x, _)) => (x.into(), "British"), None => (x.into(), "") },
    }).collect();
    v.sort_by_key(|x| x.1 == "rare");
    v
}
/// The meaning that people have in mind when they name no other: the cost of a thing, and not the costing of a plan.
const USUAL: &[(&str, char, &str)] = &[
    ("atlas", 'n', "book"), ("ban", 'n', "prohibition"), ("bid", 'v', "offer"), ("colon", 'n', "punctuation"), ("coma", 'n', "medicine"), ("cost", 'v', "require payment"), ("genius", 'n', "brilliance"), ("kin", 'n', "family"), ("lepton", 'n', "physics"),
    ("mare", 'n', "horse"), ("pi", 'n', "Greek"), ("quid", 'n', "money"), ("rand", 'n', "money"), ("relay", 'v', "pass along"), ("spit", 'v', "saliva"), ("staff", 'n', "people"), ("tuba", 'n', "modern"), ("yen", 'n', "money"),
];
/// Where the list has the usual form among the rare ones.
const OWN: &[[&str; 4]] = &[["fun", "a", "more fun/funner*,most fun/funnest*", ""], ["person", "n", "people/persons", ""]];
pub struct Form {
    /// The choices of each slot.
    pub slots: Vec<Vec<(String, &'static str)>>,
    /// For which meaning, if there are several.
    pub about: &'static str,
    /// Not in the table: made by the rule.
    pub rule: bool,
}
/// The forms of a word as a noun (n), a verb (v) or an adjective (a); what does not follow the rule comes first.
pub fn of(cx: &Cx, w: &str, kind: char) -> R<Vec<Form>> {
    let rule = regular(w, kind);
    // The one verb that the list does not spell out
    if (w, kind) == ("be", 'v') { return Ok(vec![Form { slots: ["was/were", "been", "being", "is"].map(choices).into(), about: "", rule: false }]) }
    let lines = forms_of(cx, w)?;
    let own = OWN.iter().find(|l| l[0] == w && l[1].starts_with(kind)).map_or(lines, std::slice::from_ref);
    // Some meanings are only numbered in the list, which says nothing to a reader
    let mut v: Vec<Form> = own.iter().filter(|l| l[1].starts_with(kind)).map(|l| Form { slots: l[2].split(',').map(choices).collect(), about: if l[3].starts_with(':') { "" } else { l[3] }, rule: false }).collect();
    // Geese before gooses, and boxes before box, the shrubs
    v.sort_by_key(|f| (!USUAL.iter().any(|u| (u.0, u.1, u.2) == (w, kind, f.about)), f.slots.iter().any(|s| !s.is_empty() && s.iter().all(|c| c.1 == "rare")), !f.about.is_empty(), f.slots[0].first().is_some_and(|c| c.0 == w), f.slots[0].first().is_some_and(|c| c.0 == rule[0])));
    if v.is_empty() { v.push(Form { slots: rule.into_iter().map(|x| vec![(x, "")]).collect(), about: "", rule: true }) }
    Ok(v)
}
/// Words whose form this is: mice of mouse, went of go.
pub fn bases(cx: &Cx, w: &str) -> R<Vec<(String, char, usize)>> {
    let mut v: Vec<(String, char, usize)> = vec![];
    cx.spend(1_000_000)?;
    for l in forms(cx)?.iter().filter(|l| l[2].contains(w) && l[1] != "=") {
        for (k, s) in l[2].split(',').enumerate() {
            if choices(s).iter().any(|c| c.0 == w) && !v.iter().any(|x| x.0 == l[0] && x.1 == l[1].chars().next().unwrap_or('n')) { v.push((l[0].into(), l[1].chars().next().unwrap_or('n'), k)) }
        }
    }
    let words = list(cx)?;
    for (end, put) in [("ies", "y"), ("es", ""), ("s", ""), ("ied", "y"), ("ed", ""), ("d", ""), ("ing", ""), ("ing", "e"), ("ier", "y"), ("er", ""), ("r", ""), ("iest", "y"), ("est", ""), ("st", "")] {
        let Some(b) = w.strip_suffix(end).filter(|b| b.len() > 1).map(|b| format!("{b}{put}")) else { continue };
        if words.find(&b).is_none() { continue }
        let kinds = if end.ends_with('s') { "nv" } else if end.contains('r') || end.ends_with("st") { "a" } else { "v" };
        for k in kinds.chars() {
            if let Some(slot) = regular(&b, k).iter().position(|x| x == w).filter(|_| !v.iter().any(|x| x.0 == b && x.1 == k)) {
                if forms_of(cx, &b)?.iter().all(|l| !l[1].starts_with(k)) { v.push((b.clone(), k, slot)) }
            }
        }
    }
    Ok(v)
}
/// What a form is called: `the past tense of go`.
pub fn called(b: &(String, char, usize)) -> String {
    let name = match (b.1, b.2) { ('n', _) => "the plural", ('v', 0) => "the past tense", ('v', 1) => "the past participle", ('v', 2) => "the -ing form", ('v', _) => "the form for he, she and it", (_, 0) => "the comparative", _ => "the superlative" };
    format!("{name} of {}", b.0)
}
fn known(cx: &Cx, w: &str) -> R<&'static List> {
    let l = list(cx)?;
    if l.find(w).is_none() && forms_of(cx, w)?.is_empty() { return refuse_unknown(cx, w) }
    Ok(l)
}
/// `mice`, or `traveled, in British English travelled`: with notes for the rest.
fn pick(cx: &mut Cx, v: &[Form], slot: usize) -> Option<String> {
    let first = v.first()?.slots.get(slot)?;
    let lead = first.first()?.0.clone();
    for (k, f) in v.iter().enumerate() {
        for (j, (w, how)) in f.slots.get(slot).into_iter().flatten().enumerate() {
            let about = Expr::str(if f.about.is_empty() { String::new() } else { format!(" (meaning: {})", f.about) });
            let w = Expr::str(w.as_str());
            match *how {
                "rare" => cx.note(say!("Some also write {w}{about}", w, about)),
                "American" => cx.note(say!("{w} is the American form", w)),
                "British" => cx.note(say!("{w} is the British form", w)),
                _ if (k, j) == (0, 0) && f.about.is_empty() || j == 0 && v.iter().all(|f| f.slots[slot].first().is_none_or(|c| c.0 == lead)) || k > 0 && j == 0 && f.slots[slot][0].0 == lead => {}
                _ if j == 0 && f.about.is_empty() => cx.note(say!("Or {w}", w)),
                _ if j == 0 => cx.note(say!("{w} is the form for the meaning: {m}", w, m = Expr::str(f.about))),
                _ => cx.note(say!("{w} is right as well", w)),
            }
        }
    }
    Some(lead)
}
/// The last word carries the ending: ice creams, though not mothers-in-law, which the table has.
fn last_word(w: &str) -> (&str, &str) {
    w.rfind([' ', '-']).map_or(("", w), |k| w.split_at(k + 1))
}
/// mothers-in-law, passers-by, sisters in law: here the first word carries it.
fn first_word(w: &str) -> Option<(&str, &str)> {
    let k = w.find([' ', '-'])?;
    let rest = &w[k + 1..];
    // The army's generals are the other way round: major generals
    let law = rest == "general" && ["attorney", "solicitor", "surgeon", "secretary", "governor", "consul", "director", "inspector", "auditor", "postmaster"].contains(&&w[..k]);
    (law || matches!(w, "notary public" | "court martial" | "court-martial" | "poet laureate" | "heir apparent") || ["in-law", "in law", "by", "up", "on"].contains(&rest) || rest.starts_with("of ") || rest.starts_with("of-")).then(|| w.split_at(k))
}
pub fn plural(cx: &mut Cx, a: &[Expr]) -> R {
    let whole = word(cx, &a[0])?.to_lowercase();
    let (front, w, end) = match first_word(&whole) {
        Some((w, end)) => ("", w, end),
        None if forms_of(cx, &whole)?.is_empty() => { let (f, w) = last_word(&whole); (f, w, "") }
        None => ("", &whole[..], ""),
    };
    let l = known(cx, w)?;
    let v = of(cx, w, 'n')?;
    cite_list(cx);
    if v.iter().all(|f| f.slots[0].is_empty()) {
        // "Children" is no word to put into the plural
        if let Some(b) = bases(cx, w)?.into_iter().find(|b| b.1 == 'n') { return cx.refuse(No::Input, say!("{w} is the plural of {b} already", w = Expr::str(w), b = Expr::str(b.0))) }
        return cx.refuse(No::Undefined, say!("The word list has no plural for {w}: it is mostly said of something that is not counted", w = Expr::str(w)));
    }
    if v[0].rule {
        if let Some(b) = bases(cx, w)?.into_iter().find(|b| b.1 == 'n') { return cx.refuse(No::Input, say!("{w} is the plural of {b} already", w = Expr::str(w), b = Expr::str(b.0))) }
        // "The plural of of"
        if l.find(&v[0].slots[0][0].0).is_none() && !dictionary(cx)?.senses(w).iter().any(|s| dictionary(cx).is_ok_and(|d| d.kind(*s) == 'n')) { return cx.refuse(No::Undefined, say!("The dictionary does not have {w} as a noun, and only nouns have a plural", w = Expr::str(w))) }
        if l.find(&v[0].slots[0][0].0).is_none() { cx.note("By the rule for regular words: the list has no plural for this word") }
    }
    // Informations and knowledges are in the list, among its rarest words
    let (common, rare) = (l.rank(w), l.rank(&v[0].slots[0][0].0));
    if v[0].rule && common < 5 && rare > 6 && rare < 9 {
        return cx.refuse(No::Undefined, say!("{w} is hardly ever put in the plural: it is mostly said of something that is not counted. The word list has {p}, among its rarest words", w = Expr::str(w), p = Expr::str(v[0].slots[0][0].0.as_str())));
    }
    let v = pick(cx, &v, 0).unwrap_or_default();
    Ok(Out::Done(Expr::str(format!("{front}{v}{end}"))))
}
pub fn singular(cx: &mut Cx, a: &[Expr]) -> R {
    let w = word(cx, &a[0])?.to_lowercase();
    let v: Vec<_> = bases(cx, &w)?.into_iter().filter(|b| b.1 == 'n').collect();
    cite_list(cx);
    match v.split_first() {
        Some((b, more)) => {
            more.iter().filter(|m| m.0 != b.0).for_each(|m| cx.note(say!("It is also the plural of {m}", m = Expr::str(m.0.as_str()))));
            Ok(Out::Done(Expr::str(b.0.as_str())))
        }
        None if list(cx)?.find(&w).is_some() => cx.refuse(No::Input, say!("{w} is not the plural of a word in the list", w = Expr::str(w))),
        None => refuse_unknown(cx, &w),
    }
}
fn verb(cx: &mut Cx, e: &Expr) -> R<(String, Vec<Form>)> {
    let w = word(cx, e)?.to_lowercase();
    let w = w.strip_prefix("to ").unwrap_or(&w).to_string();
    let l = known(cx, &w)?;
    let v = of(cx, &w, 'v')?;
    if v[0].rule {
        // went, or a word that is no verb
        if let Some(b) = bases(cx, &w)?.into_iter().find(|b| b.1 == 'v') { return cx.refuse(No::Input, say!("{w} is {b}. Ask about {v}", w = Expr::str(w), b = Expr::str(called(&b)), v = Expr::str(b.0.as_str()))) }
        if l.find(&v[0].slots[2][0].0).is_none() { return cx.refuse(No::Undefined, say!("The word list does not have {w} as a verb", w = Expr::str(w))) }
    }
    cite_list(cx);
    Ok((w, v))
}
pub fn past(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, v) = verb(cx, &a[0])?;
    Ok(Out::Done(Expr::str(pick(cx, &v, 0).unwrap_or_default())))
}
pub fn verbs(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, v) = verb(cx, &a[0])?;
    let mut out = vec![rule("base form", &w)];
    for (k, name) in [(3, "he, she, it"), (0, "past tense"), (1, "past participle"), (2, "-ing form")] {
        if let Some(x) = pick(cx, &v, k) { out.push(rule(name, &x)) }
    }
    Ok(Out::Done(Expr::list(out)))
}
fn rule(name: &str, v: &str) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), Expr::str(v)])
}
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let w = word(cx, &a[0])?.to_lowercase();
    let l = known(cx, &w)?;
    let v = of(cx, &w, 'a')?;
    cite_list(cx);
    // The list has beautifuler as well, among its rarest words
    if v[0].rule && l.rank(&v[0].slots[0][0].0) > 6 {
        if let Some(b) = bases(cx, &w)?.into_iter().find(|b| b.1 == 'a') { return cx.refuse(No::Input, say!("{w} is {b} already", w = Expr::str(w), b = Expr::str(called(&b)))) }
        if !dictionary(cx)?.senses(&w).iter().any(|s| dictionary(cx).is_ok_and(|d| "ar".contains(d.kind(*s)))) { return cx.refuse(No::Undefined, say!("The dictionary has {w} neither as an adjective nor as an adverb", w = Expr::str(w))) }
        return Ok(Out::Done(Expr::list(vec![rule("comparative", &format!("more {w}")), rule("superlative", &format!("most {w}"))])));
    }
    let (Some(x), Some(y)) = (pick(cx, &v, 0), pick(cx, &v, 1)) else { return cx.refuse(No::Undefined, say!("The word list has no comparison for {w}", w = Expr::str(w))) };
    Ok(Out::Done(Expr::list(vec![rule("comparative", &x), rule("superlative", &y)])))
}
/// American and British spelling, whichever of the two was given.
pub fn spellings(cx: &mut Cx, a: &[Expr]) -> R {
    let w = word(cx, &a[0])?.to_lowercase();
    let all: Vec<_> = forms(cx)?.iter().filter(|l| l[1] == "=" && (l[0] == w || l[2].split('/').any(|x| x == w))).collect();
    cite_list(cx);
    if all.is_empty() {
        known(cx, &w)?;
        return cx.refuse(No::Undefined, say!("The word list has one spelling of {w} for America and Britain", w = Expr::str(w)));
    }
    let mut us: Vec<&str> = vec![];
    let mut uk: Vec<&str> = vec![];
    for l in &all {
        if !us.contains(&l[0]) { us.push(l[0]) }
        match l[3] { "n" => cx.note("This holds for the noun"), "v" => cx.note("This holds for the verb"), _ => {} }
        for x in l[2].split('/') { if !uk.contains(&x) { uk.push(x) } }
    }
    Ok(Out::Done(Expr::list(vec![rule("American", &us.join(" or ")), rule("British", &uk.join(" or "))])))
}
