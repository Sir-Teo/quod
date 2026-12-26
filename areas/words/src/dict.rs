//! Meanings, synonyms, opposites, abbreviations, and what a misspelt word may have been.
use crate::data::{cite_dictionary, cite_list, dictionary, forms, list, said, Dictionary, Entry, Sense};
use crate::form::{bases, called};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

/// One word, or a few that belong together: ice cream, out of the blue, NASA.
pub fn read_word(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['"', '\u{201c}', '\u{201d}', '\'']).trim().replace('\u{2019}', "'");
    Some(Expr::str(t.split_whitespace().collect::<Vec<_>>().join(" "))).filter(is_word)
}
pub fn is_word(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.len() < 60 && t.starts_with(char::is_alphabetic) && t.split(' ').count() < 5 && t.chars().all(|c| c.is_alphabetic() || matches!(c, ' ' | '-' | '\'' | '.')) && t.trim_end_matches('.').split('.').all(|p| p.len() < 3 || !t.trim_end_matches('.').contains('.')))
}
pub fn is_most(e: &Expr) -> bool {
    e.is_sym("All") || e.as_i64().is_some_and(|n| n > 0)
}
/// Languages that people ask for a word in.
const TONGUES: &str = "spanish french german italian portuguese dutch swedish norwegian danish finnish polish czech russian ukrainian greek turkish arabic hebrew hindi chinese mandarin japanese korean latin irish welsh hawaiian swahili vietnamese thai";
pub fn read_tongue(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    TONGUES.split(' ').find(|x| *x == t).map(|x| Expr::str(x[..1].to_uppercase() + &x[1..]))
}
pub fn is_tongue(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_tongue(t).as_ref() == Some(e))
}
pub fn said_word(e: &Expr) -> String {
    e.as_str().unwrap_or("").into()
}
pub fn word<'a>(cx: &Cx, e: &'a Expr) -> R<&'a str> {
    match e.as_str().filter(|_| is_word(e)) { Some(w) => Ok(w), None => cx.refuse(No::Input, "This needs a word, such as \"happy\"") }
}
fn text(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
/// Words next to each other, with commas: the list itself stands inside of the layout.
pub fn row(v: &[&str]) -> Expr {
    Expr::call("Row", vec![Expr::list(v.iter().map(|w| text(*w)).collect()), text(", ")])
}
pub fn grid(v: Vec<Vec<String>>) -> Expr {
    Expr::call("Grid", vec![Expr::list(v.into_iter().map(|r| Expr::list(r.into_iter().map(Expr::str).collect())).collect())])
}
fn kind_name(k: char) -> &'static str {
    match k { 'n' => "noun", 'v' => "verb", 'a' => "adjective", _ => "adverb" }
}
/// The words that WordNet leaves out on purpose.
const SMALL: &str = "the of and or but if with to from for in on at by as that this these those he she it we they i you me him her us them his its our their your my who whom which what when where why how is am are was were be been do does did than then because although unless until while whether shall should would could might must may can will";

/// The word is in none of the tables.
pub fn refuse_unknown<T>(cx: &Cx, w: &str) -> R<T> {
    let near = near(cx, &w.to_lowercase(), 3)?;
    if near.is_empty() { return cx.refuse(No::Input, say!("\"{w}\" is not in the dictionary. That does not say that there is no such word: names, new words and slang are often missing", w = text(w))) }
    cx.refuse(No::Input, say!("\"{w}\" is not in the dictionary. Did you mean {n}?", w = text(w), n = text(near.iter().map(|e| e.word).collect::<Vec<_>>().join(" or "))))
}
/// The meanings of a word, or of the word it is a form of, with the word that was looked up.
fn look(cx: &mut Cx, w: &str) -> R<(&'static Dictionary, Vec<Sense>, String)> {
    cx.spend(5_000_000)?;
    let d = dictionary(cx)?;
    let v = d.senses(w);
    let low = w.to_lowercase();
    let from = if low.contains(' ') { vec![] } else { bases(cx, &low)? };
    if let Some(b) = from.first() {
        if v.is_empty() {
            let s = d.senses(&b.0);
            if !s.is_empty() {
                cx.note(say!("{w} is {b}", w = text(w), b = text(called(b))));
                return Ok((d, s, b.0.clone()));
            }
        } else {
            for b in from.iter().filter(|b| b.0 != low && !d.senses(&b.0).is_empty()).take(2) { cx.note(say!("{w} is also {b}", w = text(w), b = text(called(b)))) }
        }
    }
    if v.is_empty() {
        // "the opposite of to give", "a cat"
        if let Some(r) = ["to ", "a ", "an ", "the "].iter().find_map(|p| low.strip_prefix(p)) {
            let s = d.senses(r);
            if !s.is_empty() { return Ok((d, s, r.into())) }
        }
        if SMALL.split(' ').any(|x| x == low) { return cx.refuse(No::Unsupported, say!("The dictionary has nouns, verbs, adjectives and adverbs, and leaves out small words such as {w}", w = text(low))) }
        return refuse_unknown(cx, w);
    }
    Ok((d, v, w.into()))
}
/// What a person reads without asking for it: nothing that can offend.
fn clean(cx: &Cx, w: &str) -> R<bool> {
    let l = list(cx)?;
    Ok(!w.to_lowercase().split([' ', '-']).any(|p| l.find(p).is_some_and(|e| e.rude)))
}

pub fn define(cx: &mut Cx, a: &[Expr]) -> R {
    let w = word(cx, &a[0])?;
    if let Some(m) = chat(w).filter(|_| dictionary(cx).is_ok_and(|d| d.senses(w).is_empty())) {
        cx.note("An abbreviation from messages and mails, out of a small list written for Quod by hand");
        return Ok(Out::Done(grid(vec![vec!["abbreviation".into(), m.into()]])));
    }
    let (d, v, _) = look(cx, w)?;
    cite_dictionary(cx);
    let most = a[1].as_i64().map_or(v.len(), |n| n.clamp(1, 1000) as usize);
    if v.len() > most { cx.note(say!("{n} more meanings are in the dictionary: WordDefinition[\"{w}\", All] shows them", n = Expr::from((v.len() - most) as i64), w = text(w))) }
    Ok(Out::Done(grid(v.iter().take(most).enumerate().map(|(k, s)| {
        let long: Vec<&str> = if w.len() > 1 && w.chars().all(char::is_uppercase) { d.members(*s).filter(|m| m.len() > w.len()).take(1).collect() } else { vec![] };
        let e = d.example(*s);
        let about = format!("{}{}{}", long.iter().map(|l| format!("{l}: ")).collect::<String>(), d.meaning(*s), if e.is_empty() { String::new() } else { format!(" \u{2014} \u{201c}{e}\u{201d}") });
        vec![format!("{}", k + 1), kind_name(d.kind(*s)).into(), about]
    }).collect())))
}
/// The words of a meaning and of those close to it, without the word itself; the common ones first in each of the two.
fn same(cx: &Cx, d: &Dictionary, s: Sense, w: &str) -> R<Vec<&'static str>> {
    let l = list(cx)?;
    let mut out: Vec<&'static str> = vec![];
    let near: Vec<&str> = d.alike(s).filter(|x| d.kind(*x) == 'a' && !d.rude(*x)).flat_map(|x| d.members(x)).collect();
    for mut part in [d.members(s).collect::<Vec<_>>(), near] {
        part.sort_by_key(|m| if m.contains(' ') { 6 } else { l.rank(m) });
        for m in part {
            if !m.eq_ignore_ascii_case(w) && !out.iter().any(|o| o.eq_ignore_ascii_case(m)) && clean(cx, m)? { out.push(m) }
        }
    }
    Ok(out)
}
pub fn synonyms(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, v, w) = look(cx, word(cx, &a[0])?)?;
    cite_dictionary(cx);
    let mut out: Vec<&str> = vec![];
    // Some of each meaning, the first meanings first
    let all: Vec<Vec<&'static str>> = v.iter().map(|s| same(cx, d, *s, &w)).collect::<R<_>>()?;
    for (k, m) in all.iter().enumerate() {
        for x in m.iter().take(if k == 0 { 14 } else { 5 }) { if !out.contains(x) && out.len() < 30 { out.push(x) } }
    }
    if out.is_empty() {
        let up: Vec<&str> = v.iter().flat_map(|s| d.above(*s)).flat_map(|s| d.members(s).take(1)).take(3).collect();
        if up.is_empty() { return cx.refuse(No::Undefined, say!("The dictionary has no other word that means the same as {w}", w = text(w))) }
        return cx.refuse(No::Undefined, say!("The dictionary has no other word that means the same as {w}. Wider words are {u}", w = text(w), u = text(up.join(", "))));
    }
    if all.iter().filter(|m| !m.is_empty()).count() > 1 { cx.note("They belong to different meanings, so not every one of them fits everywhere") }
    Ok(Out::Done(row(&out)))
}
pub fn by_meaning(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, v, w) = look(cx, word(cx, &a[0])?)?;
    cite_dictionary(cx);
    let mut rows = vec![];
    for s in &v {
        let m = same(cx, d, *s, &w)?;
        if !m.is_empty() && rows.len() < 12 { rows.push(vec![format!("{}, {}", kind_name(d.kind(*s)), d.meaning(*s)), m.iter().take(8).copied().collect::<Vec<_>>().join(", ")]) }
    }
    if rows.is_empty() { return cx.refuse(No::Undefined, say!("The dictionary has no other word that means the same as {w}", w = text(w))) }
    Ok(Out::Done(grid(rows)))
}
pub fn opposites(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, v, w) = look(cx, word(cx, &a[0])?)?;
    cite_dictionary(cx);
    let mut out: Vec<&str> = vec![];
    let mut add = |x: &'static str| if !out.contains(&x) { out.push(x) };
    for s in &v { d.opposites(*s).filter(|p| p.0.eq_ignore_ascii_case(&w)).for_each(|p| add(p.1)) }
    // Words close to the opposite: stingy, and with it mean and selfish
    let direct = !out.is_empty();
    let mut more: Vec<&str> = vec![];
    for s in &v {
        let of = |s: Sense| d.opposites(s).map(|p| p.1).collect::<Vec<_>>();
        let near: Vec<&str> = of(*s).into_iter().chain(if direct { vec![] } else { d.alike(*s).flat_map(of).collect() }).collect();
        for x in near {
            if !out.contains(&x) && !more.contains(&x) { more.push(x) }
            if d.kind(*s) != 'a' { continue }
            // The meaning whose opposite is this one
            for t in d.senses(x).into_iter().filter(|t| d.kind(*t) == 'a' && d.opposites(*t).any(|p| v.iter().any(|s| d.members(*s).any(|m| m == p.1)))) {
                for m in same(cx, d, t, x)?.into_iter().take(8) { if !out.contains(&m) && !more.contains(&m) && more.len() < 12 { more.push(m) } }
            }
        }
    }
    let mut kept = vec![];
    for x in out.into_iter().chain(more) { if clean(cx, x)? && !x.eq_ignore_ascii_case(&w) { kept.push(x) } }
    if kept.is_empty() { return cx.refuse(No::Undefined, say!("The dictionary has no opposite of {w}. Many words have none", w = text(w))) }
    if !direct { cx.note(say!("The dictionary has no opposite of {w} itself: these are opposites of words close to it", w = text(w))) }
    Ok(Out::Done(row(&kept)))
}
/// Kinds of a thing, or what it is a kind of.
pub fn narrower(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, v, w) = look(cx, word(cx, &a[0])?)?;
    cx.spend(20_000_000)?;
    cite_dictionary(cx);
    let l = list(cx)?;
    for s in v.iter().filter(|s| matches!(d.kind(**s), 'n' | 'v')).take(3) {
        let mut below = d.below(*s);
        // The first step often leads to classes: hunting dog, working dog
        if below.len() < 40 { let more: Vec<Sense> = below.iter().flat_map(|b| d.below(*b)).collect(); below.extend(more) }
        let mut names: Vec<&str> = vec![];
        for b in below.iter().filter(|b| !d.rude(**b)) {
            if let Some(m) = d.members(*b).min_by_key(|m| if m.contains(' ') { 9 } else { l.rank(m) }) { if !names.contains(&m) && clean(cx, m)? { names.push(m) } }
        }
        if names.is_empty() { continue }
        names.sort_by_key(|m| (m.contains(' '), m.split(' ').map(|p| l.rank(p)).max()));
        cx.note(say!("For the meaning: {m}", m = text(d.meaning(*s))));
        if names.len() > 40 { cx.note(say!("{n} are in the dictionary, and 40 of them are shown, the more common words first", n = Expr::from(names.len() as i64))) }
        names.truncate(40);
        return Ok(Out::Done(row(&names)));
    }
    cx.refuse(No::Undefined, say!("The dictionary has no kinds of {w}", w = text(w)))
}
pub fn broader(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, v, w) = look(cx, word(cx, &a[0])?)?;
    cite_dictionary(cx);
    let Some(first) = v.iter().find(|s| d.above(**s).next().is_some()) else { return cx.refuse(No::Undefined, say!("The dictionary has no wider word for {w}", w = text(w))) };
    let (mut names, mut s) = (vec![], *first);
    while let Some(u) = d.above(s).next().filter(|_| names.len() < 12) {
        names.extend(d.members(u).next());
        s = u;
    }
    cx.note(say!("For the meaning: {m}. Each word is wider than the one before it", m = text(d.meaning(*first))));
    Ok(Out::Done(row(&names)))
}
/// A dictionary that does not put one word under another has not said no: the tomato stands under the vegetables.
pub fn is_kind(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, v, w) = look(cx, word(cx, &a[0])?)?;
    let (_, wide, u) = look(cx, word(cx, &a[1])?)?;
    cite_dictionary(cx);
    let nouns = |v: Vec<Sense>| v.into_iter().filter(|s| d.kind(*s) == 'n' && !d.rude(*s)).collect::<Vec<_>>();
    // The first meanings are the usual ones. In a rare meaning of both words water is an element, as the ancients thought, and
    // in another a cow is a person
    let (v, wide) = (nouns(v), nouns(wide));
    for (n, s) in v.iter().enumerate() {
        let (mut all, mut k) = (vec![*s], 0);
        while k < all.len() && all.len() < 200 {
            // The dictionary files a seed under the fruits, and by that coffee and rice would be fruit
            let seed = d.members(all[k]).any(|m| m == "seed");
            for x in d.above(all[k]) { if !all.contains(&x) && !(seed && d.members(x).any(|m| m == "fruit")) { all.push(x) } }
            k += 1;
        }
        let someone = n > 0 && all.iter().any(|x| d.members(*x).any(|m| m == "person"));
        if !someone && all[1..].iter().any(|x| wide.iter().take(6_usize.saturating_sub(n)).any(|w| w == x)) { return Ok(Out::Done(text(format!("yes, in the meaning: {}", d.meaning(*s))))) }
    }
    let Some(s) = v.first() else { return cx.refuse(No::Undefined, say!("The dictionary has no thing called {w}", w = text(w))) };
    let above: Vec<&str> = std::iter::successors(d.above(*s).next(), |x| d.above(*x).next()).take(3).filter_map(|x| d.members(x).next()).collect();
    cx.refuse(No::Undefined, say!("The dictionary does not say that {w} is a kind of {u}. There it means: {m}. The next wider words are {b}", w = text(w), u = text(u), m = text(d.meaning(*s)), b = text(above.join(", "))))
}
pub fn is_known(cx: &mut Cx, a: &[Expr]) -> R {
    let w = word(cx, &a[0])?;
    let in_list = list(cx)?.find(&w.to_lowercase()).is_some();
    let in_book = !dictionary(cx)?.senses(w).is_empty();
    cite_list(cx);
    if in_book { cite_dictionary(cx) }
    if !in_list && !in_book { cx.note("It is in neither of the two lists that Quod has. A game or a large dictionary may still have it") }
    Ok(Out::Done(Expr::bool(in_list || in_book)))
}

// ---------- abbreviations ----------

/// Out of messages, where no dictionary with a free licence has them.
const CHAT: &[(&str, &str)] = &[("lol", "laughing out loud"), ("brb", "be right back"), ("btw", "by the way"), ("imo", "in my opinion"), ("imho", "in my humble opinion"), ("fyi", "for your information"), ("omg", "oh my God"), ("afk", "away from keyboard"), ("tbh", "to be honest"), ("idk", "I don't know"), ("ikr", "I know, right?"), ("ttyl", "talk to you later"), ("rofl", "rolling on the floor laughing"), ("np", "no problem"), ("thx", "thanks"), ("diy", "do it yourself"), ("faq", "frequently asked questions"), ("tba", "to be announced"), ("tbd", "to be decided"), ("tbc", "to be confirmed, or to be continued"), ("aka", "also known as"), ("eta", "estimated time of arrival"), ("rsvp", "please answer (French: r\u{e9}pondez s'il vous pla\u{ee}t)"), ("tldr", "too long; didn't read"), ("dm", "direct message"), ("fomo", "fear of missing out"), ("yolo", "you only live once"), ("smh", "shaking my head"), ("nvm", "never mind"), ("irl", "in real life"), ("gg", "good game"), ("eod", "end of the day"), ("ooo", "out of office"), ("wfh", "working from home"), ("nsfw", "not safe for work"), ("etc", "and the rest (Latin: et cetera)"), ("eg", "for example (Latin: exempli gratia)"), ("ie", "that is (Latin: id est)"), ("ps", "written afterwards (Latin: post scriptum)"), ("vs", "against (Latin: versus)"), ("rip", "rest in peace"), ("byob", "bring your own bottle"), ("bff", "best friends forever"), ("jk", "just kidding"), ("goat", "greatest of all time")];
fn chat(w: &str) -> Option<&'static str> {
    let w = w.to_lowercase().replace('.', "");
    CHAT.iter().find(|c| c.0 == w).map(|c| c.1)
}
pub fn stands_for(cx: &mut Cx, a: &[Expr]) -> R {
    let w = word(cx, &a[0])?;
    let bare = w.replace('.', "");
    let d = dictionary(cx)?;
    let mut out: Vec<Vec<String>> = vec![];
    // NASA is a name of the same thing as National Aeronautics and Space Administration
    for s in [w, &bare].iter().flat_map(|w| d.senses(w)) {
        let short = d.members(s).any(|m| m.eq_ignore_ascii_case(w) || m.eq_ignore_ascii_case(&bare)) && d.members(s).any(|m| (m.eq_ignore_ascii_case(w) || m.eq_ignore_ascii_case(&bare)) && m.chars().filter(|c| c.is_uppercase()).count() > 1);
        let first = |m: &str| m.split([' ', '-']).filter_map(|p| p.chars().next()).any(|c| bare.chars().next().is_some_and(|b| b.eq_ignore_ascii_case(&c)));
        // The long form that holds the letters in their order
        let holds = |m: &str| { let mut c = m.chars(); m.len() > bare.len() + 2 && bare.chars().all(|b| c.any(|x| x.eq_ignore_ascii_case(&b))) };
        if let Some(m) = d.members(s).find(|m| short && first(m) && holds(m)) {
            let r = vec![m.to_string(), d.meaning(s).to_string()];
            if !out.contains(&r) { out.push(r) }
        }
    }
    if !out.is_empty() { cite_dictionary(cx) }
    if let Some(m) = chat(w) {
        cx.note("The one from messages and mails is out of a small list written for Quod by hand");
        out.insert(if w.chars().any(char::is_lowercase) { 0 } else { out.len() }, vec![m.into(), "in messages and mails".into()]);
    }
    if out.is_empty() { return cx.refuse(No::Unsupported, say!("Quod does not know what {w} stands for. It has the abbreviations of its dictionary and the most common ones from messages", w = text(w))) }
    if out.len() > 1 { cx.note("It has several meanings") }
    out.truncate(8);
    Ok(Out::Done(grid(out)))
}

// ---------- spelling ----------

/// How many letters have to be changed, added, left out or swapped, up to 3. A vowel for another counts less.
fn apart(a: &[u8], b: &[u8]) -> u32 {
    if a.len().abs_diff(b.len()) > 2 || a.len() > 40 || b.len() > 40 { return 99 }
    let vowel = |c: u8| b"aeiouy".contains(&c);
    let mut m = [[0u32; 42]; 3];
    for (j, x) in m[0].iter_mut().enumerate() { *x = 10 * j as u32 }
    for i in 1..=a.len() {
        let (now, last, older) = (i % 3, (i + 2) % 3, (i + 1) % 3);
        m[now][0] = 10 * i as u32;
        let mut least = m[now][0];
        for j in 1..=b.len() {
            let (x, y) = (a[i - 1], b[j - 1]);
            let change = if x == y { 0 } else if vowel(x) && vowel(y) { 7 } else { 10 };
            // A doubled letter, and one that should be: definately, accomodate
            let gap = |s: &[u8], k: usize| if k > 1 && s[k - 1] == s[k - 2] { 5 } else { 10 };
            let mut v = (m[last][j - 1] + change).min(m[last][j] + gap(a, i)).min(m[now][j - 1] + gap(b, j));
            if i > 1 && j > 1 && x == b[j - 2] && a[i - 2] == y && x != y { v = v.min(m[older][j - 2] + 7) }
            m[now][j] = v;
            least = least.min(v);
        }
        if least > 30 { return 99 }
    }
    m[a.len() % 3][b.len()]
}
/// Words of the list that are spelled almost like this one, the likeliest first.
fn near(cx: &Cx, w: &str, most: usize) -> R<Vec<Entry>> {
    if !w.is_ascii() || w.len() < 3 || w.len() > 40 || w.contains(' ') { return Ok(vec![]) }
    let l = list(cx)?;
    cx.spend(15_000_000)?;
    let far = if w.len() < 5 { 10 } else { 22 };
    let mut v: Vec<(u32, Entry)> = l.iter().filter(|e| !e.rude && e.rank < 7).filter_map(|e| {
        let d = apart(w.as_bytes(), e.word.as_bytes());
        (d <= far).then(|| (d * 2 + e.rank as u32 * 2 + if e.word.as_bytes()[0] == w.as_bytes()[0] { 0 } else { 8 }, e))
    }).collect();
    v.sort_by_key(|x| (x.0, x.1.word));
    let best = v.first().map_or(0, |x| x.0);
    v.retain(|x| x.0 <= best + 12);
    v.truncate(most);
    Ok(v.into_iter().map(|x| x.1).collect())
}
pub fn spelling(cx: &mut Cx, a: &[Expr]) -> R {
    let w = word(cx, &a[0])?;
    let low = w.to_lowercase();
    cite_list(cx);
    let right = list(cx)?.find(&low).is_some() || !dictionary(cx)?.senses(w).is_empty();
    if right {
        cx.note(say!("{w} is spelled right", w = text(w)));
        let same = sound_twins(cx, &low)?;
        if !same.is_empty() { cx.note(say!("Another word sounds the same: {o}", o = text(same.join(", ")))) }
        return Ok(Out::Done(row(&[w])));
    }
    let v = near(cx, &low, 5)?;
    if v.is_empty() { return refuse_unknown(cx, w) }
    cx.note(say!("\"{w}\" is not in the list. These are spelled most like it, the likeliest first", w = text(w)));
    Ok(Out::Done(row(&v.iter().map(|e| e.word).collect::<Vec<_>>())))
}
/// "Affect or effect", "center or centre": what is different between two words that are easily mixed up.
pub fn choose(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (word(cx, &a[0])?, word(cx, &a[1])?);
    if x.eq_ignore_ascii_case(y) { return cx.refuse(No::Input, "These are the same word twice") }
    let mut rows = vec![];
    let mut missing = vec![];
    let pair = forms(cx)?.iter().find(|l| l[1] == "=" && [(x, y), (y, x)].iter().any(|(a, b)| l[0].eq_ignore_ascii_case(a) && l[2].split('/').any(|w| w.eq_ignore_ascii_case(b))));
    for w in [x, y] {
        let low = w.to_lowercase();
        let d = dictionary(cx)?;
        let senses = d.senses(w);
        if senses.is_empty() && list(cx)?.find(&low).is_none() { missing.push(w); continue }
        let about = match senses.first() {
            Some(s) => format!("{}: {}", kind_name(d.kind(*s)), d.meaning(*s)),
            None => match bases(cx, &low)?.first() { Some(b) => called(b), None if SMALL.split(' ').any(|s| s == low) => "a small word, which the dictionary leaves out".into(), None => "in the word list, without a meaning in the dictionary".into() },
        };
        rows.push(vec![w.to_string(), about]);
    }
    cite_dictionary(cx);
    cite_list(cx);
    match (&missing[..], pair) {
        ([_, _], _) => return cx.refuse(No::Input, "Neither of the two is in the dictionary or in the word list"),
        ([m], _) => cx.note(say!("\"{m}\" is not in the list, so it is probably misspelled", m = text(*m))),
        (_, Some(l)) => cx.note(say!("Both are right: {a} is the American spelling, and {b} the British one", a = text(l[0]), b = text(if l[0].eq_ignore_ascii_case(x) { y } else { x }))),
        _ => cx.note("Both are words, each with a meaning of its own. Only the first meaning of each is shown"),
    }
    Ok(Out::Done(grid(rows)))
}
/// Words that sound the same and are common enough to be mixed up.
fn sound_twins(cx: &Cx, w: &str) -> R<Vec<&'static str>> {
    let Some(s) = said(cx, w)?.first().copied() else { return Ok(vec![]) };
    let l = list(cx)?;
    Ok(crate::data::sounds(cx)?.iter().filter(|x| x.0 != w && x.1.split(' ').next() == Some(s) && l.find(x.0).is_some_and(|e| e.rank < 4 && !e.rude)).map(|x| x.0).collect())
}
