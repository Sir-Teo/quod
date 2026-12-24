//! A text written in another way: reversed, in capitals, without accents, letter by letter.
use crate::count::{letter, str, text, vowel, whole, words};
use crate::signs::{plain, signs};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

pub fn reverse(cx: &mut Cx, a: &[Expr]) -> R {
    let v = signs(str(&a[0]));
    if words(str(&a[0])).len() > 1 {
        cx.note(say!("With the words in reverse order, and each word as it is: {w}", w = str(&a[0]).split_whitespace().rev().collect::<Vec<_>>().join(" ")));
    }
    text(v.into_iter().rev().collect::<String>())
}
pub fn words_reversed(_: &mut Cx, a: &[Expr]) -> R {
    text(str(&a[0]).split_whitespace().rev().collect::<Vec<_>>().join(" "))
}
pub fn upper(_: &mut Cx, a: &[Expr]) -> R {
    text(str(&a[0]).to_uppercase())
}
pub fn lower(_: &mut Cx, a: &[Expr]) -> R {
    text(str(&a[0]).to_lowercase())
}
/// Small words stay small inside of a title.
const LITTLE: &[&str] = &["a", "an", "the", "and", "but", "or", "nor", "for", "of", "in", "on", "at", "by", "to", "as", "up", "off", "per", "via", "vs", "yet", "so", "if"];
fn capital(w: &str) -> String {
    let k = w.find(char::is_alphanumeric).unwrap_or(0);
    let c = w[k..].chars().next().map_or(0, char::len_utf8);
    // McDonald and NASA keep their capitals
    let rest = &w[k + c..];
    format!("{}{}{rest}", &w[..k], w[k..k + c].to_uppercase())
}
pub fn title(cx: &mut Cx, a: &[Expr]) -> R {
    let t = str(&a[0]);
    let t = if t.chars().any(char::is_lowercase) { t.to_string() } else { t.to_lowercase() };
    let v: Vec<&str> = t.split(' ').collect();
    let mut start = true;
    let out: Vec<String> = v.iter().enumerate().map(|(k, w)| {
        let small = LITTLE.contains(&w.to_lowercase().as_str()) && !start && k + 1 < v.len();
        start = w.ends_with([':', '.', '!', '?']);
        if small { w.to_lowercase() } else { w.split('-').enumerate().map(|(k, p)| if k > 0 && LITTLE.contains(&p) { p.into() } else { capital(p) }).collect::<Vec<_>>().join("-") }
    }).collect();
    cx.note("Short words such as and, of and the stay small, except at the beginning and the end. Style guides differ about words such as with and from");
    text(out.join(" "))
}
/// Only letters and digits, without accents and in small letters.
fn core(t: &str) -> Vec<String> {
    signs(t).into_iter().filter(|s| s.contains(char::is_alphanumeric)).map(|s| plain(&s.to_lowercase()).0).collect()
}
pub fn palindrome(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().map_or_else(|| a[0].to_string(), str::to_string);
    let v = core(&t);
    if v.is_empty() {
        return cx.refuse(No::Input, "There are no letters or digits in this text");
    }
    let is = v.iter().eq(v.iter().rev());
    let exact: Vec<&str> = signs(&t);
    if is && !exact.iter().eq(exact.iter().rev()) {
        cx.note("Spaces, marks, accents and the size of letters are left out of the comparison, as usual. Character by character it is not the same backwards");
    }
    if !is {
        cx.note(say!("Backwards it is {b}", b = v.iter().rev().map(String::as_str).collect::<String>()));
    }
    Ok(Out::Done(Expr::sym(if is { "True" } else { "False" })))
}
pub fn anagram(cx: &mut Cx, a: &[Expr]) -> R {
    let of = |e: &Expr| { let mut v = core(str(e)); v.sort(); v };
    let (x, y) = (of(&a[0]), of(&a[1]));
    if x.is_empty() || y.is_empty() {
        return cx.refuse(No::Input, "Two words are needed");
    }
    if core(str(&a[0])) == core(str(&a[1])) {
        cx.note("They are the same word, which most people do not call an anagram");
    }
    let left = |x: &[String], y: &[String]| { let mut y = y.to_vec(); x.iter().filter(|s| y.iter().position(|t| t == *s).map(|k| y.remove(k)).is_none()).cloned().collect::<Vec<_>>().join(", ") };
    cx.spend((x.len() * y.len()) as u64)?;
    if x != y {
        let (p, q) = (left(&x, &y), left(&y, &x));
        if !p.is_empty() { cx.note(say!("Only in the first: {p}", p)) }
        if !q.is_empty() { cx.note(say!("Only in the second: {q}", q)) }
    }
    Ok(Out::Done(Expr::sym(if x == y { "True" } else { "False" })))
}
pub fn accents(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, stroke) = plain(str(&a[0]));
    if stroke {
        cx.note("Letters with a stroke, such as \u{f8}, \u{142} and \u{111}, are letters of their own; here they lose the stroke");
    }
    if t.contains(['\u{df}', '\u{e6}', '\u{153}', '\u{fe}', '\u{f0}', '\u{c6}', '\u{152}']) {
        cx.note("Letters such as \u{df}, \u{e6} and \u{fe} have no accent and stay");
    }
    if str(&a[0]).contains(['\u{e4}', '\u{f6}', '\u{fc}', '\u{c4}', '\u{d6}', '\u{dc}']) {
        cx.note("In German names \u{e4}, \u{f6} and \u{fc} are mostly written ae, oe and ue where the dots are missing");
    }
    text(t)
}
/// The n-th character, from the left or, below 0, from the right.
pub fn nth(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, n) = (signs(str(&a[0])), a[1].as_i64().unwrap_or(0));
    match usize::try_from(if n < 0 { v.len() as i64 + n } else { n - 1 }).ok().and_then(|k| v.get(k)) {
        Some(s) => text(*s),
        None => cx.refuse(No::Undefined, say!("There are only {n} characters", n = v.len() as i64)),
    }
}
fn some(cx: &Cx, a: &[Expr]) -> R<(Vec<String>, usize)> {
    let v: Vec<String> = signs(str(&a[0])).into_iter().map(String::from).collect();
    match a[1].as_i64().and_then(|n| usize::try_from(n).ok()) {
        Some(n) if n <= v.len() => Ok((v, n)),
        _ => cx.refuse(No::Undefined, say!("There are only {n} characters", n = v.len() as i64)),
    }
}
pub fn first(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, n) = some(cx, a)?;
    text(v[..n].concat())
}
pub fn last(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, n) = some(cx, a)?;
    text(v[v.len() - n..].concat())
}
pub fn sorted(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v: Vec<&str> = signs(str(&a[0])).into_iter().filter(|s| !s.trim().is_empty()).collect();
    v.sort_by_key(|s| (plain(&s.to_lowercase()).0, s.to_lowercase(), s.to_string()));
    let mut once: Vec<String> = v.iter().filter(|s| letter(s)).map(|s| s.to_lowercase()).collect();
    once.dedup();
    cx.note(say!("{n} different letters", n = once.len() as i64));
    text(v.concat())
}
/// Each letter once, small, in the order of the text.
fn once(t: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    signs(t).into_iter().filter(|s| letter(s)).map(str::to_lowercase).for_each(|s| if !v.contains(&s) { v.push(s) });
    v
}
pub fn different(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = once(str(&a[0]));
    if v.is_empty() {
        return cx.refuse(No::Input, "There are no letters in this text");
    }
    v.sort_by_key(|s| (plain(s).0, s.clone()));
    let low = str(&a[0]).to_lowercase();
    let single: Vec<&str> = v.iter().map(String::as_str).filter(|s| signs(&low).iter().filter(|t| *t == s).count() == 1).collect();
    cx.note(match single.len() {
        0 => "None of them occurs just once".into(),
        n if n == v.len() => "Each of them occurs just once".into(),
        _ => say!("Just once: {s}", s = single.join(", ")),
    });
    text(v.join(", "))
}
pub fn different_count(cx: &mut Cx, a: &[Expr]) -> R {
    let v = once(str(&a[0]));
    if !v.is_empty() { cx.note(say!("They are {v}. Capitals and small letters count as the same", v = v.join(", "))) }
    whole(v.len())
}
/// Each character only where it stands first.
pub fn no_repeats(cx: &mut Cx, a: &[Expr]) -> R {
    let mut seen: Vec<String> = vec![];
    let v: Vec<&str> = signs(str(&a[0])).into_iter().filter(|s| { let new = !letter(s) || !seen.contains(&s.to_lowercase()); if new { seen.push(s.to_lowercase()) } new }).collect();
    cx.note("The first of each letter stays");
    text(v.concat())
}
/// The first letters of the words. Small words count only where all words are small.
pub fn initials(cx: &mut Cx, a: &[Expr]) -> R {
    let v = words(str(&a[0]));
    if v.len() < 2 {
        return cx.refuse(No::Input, "Several words are needed");
    }
    let named = v.iter().filter(|w| w.starts_with(char::is_uppercase)).count() > 1;
    let head = |w: &&str| signs(w).first().map_or(String::new(), |s| s.to_uppercase());
    let short = v.iter().filter(|w| !(named && LITTLE.contains(*w))).map(head).collect::<String>();
    let all = v.iter().map(head).collect::<String>();
    if short != all { cx.note(say!("Small words such as and and of are left out, as is usual. With them it is {all}", all)) }
    text(short)
}
pub fn without_class(cx: &mut Cx, a: &[Expr]) -> R {
    let class = crate::read::class(str(&a[1])).and_then(|c| c.as_str().map(String::from)).unwrap_or_default();
    let of = |s: &str| {
        let c = s.chars().next().unwrap_or(' ');
        match class.as_str() { "spaces" => c.is_whitespace(), "vowels" => letter(s) && vowel(s), "consonants" => letter(s) && !vowel(s), "digits" => c.is_numeric(), "letters" => letter(s), _ => !c.is_alphanumeric() && !c.is_whitespace() }
    };
    let v = signs(str(&a[0]));
    let gone = v.iter().filter(|s| of(s)).count();
    if matches!(class.as_str(), "vowels" | "consonants") && v.iter().any(|s| matches!(*s, "y" | "Y")) { cx.note("The letter y is taken as a consonant") }
    cx.note(say!("{n} taken out", n = gone as i64));
    text(v.into_iter().filter(|s| !of(s)).collect::<String>())
}
/// One text put in the place of another, everywhere, and nothing for taking it out.
pub fn replace(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, old, new) = (str(&a[0]), str(&a[1]), a.get(2).map_or("", str));
    let n = t.matches(old).count();
    if old.is_empty() || n == 0 {
        let other = t.to_lowercase().contains(&old.to_lowercase());
        return cx.refuse(No::Undefined, if other { say!("{old} does not stand in this text, only with another size of letters", old) } else { say!("{old} does not stand in this text", old) });
    }
    cx.note(say!("Changed at {n} places", n = n as i64));
    if t.to_lowercase().matches(&old.to_lowercase()).count() > n { cx.note("Capitals and small letters are different here, and some with another size stay") }
    text(t.replace(old, new))
}
/// Where one text stands in another, whatever the size of the letters.
fn at(a: &[Expr]) -> Option<usize> {
    let (t, p) = (str(&a[0]).to_lowercase(), str(&a[1]).to_lowercase());
    let (t, p) = (signs(&t), signs(&p));
    t.windows(p.len().max(1)).position(|w| w == p)
}
pub fn contains(cx: &mut Cx, a: &[Expr]) -> R {
    let k = at(a);
    if let Some(k) = k {
        cx.note(say!("From character {n} on", n = k as i64 + 1));
        if !str(&a[0]).contains(str(&a[1])) { cx.note("Capitals and small letters count as the same") }
    }
    Ok(Out::Done(Expr::sym(if k.is_some() { "True" } else { "False" })))
}
/// "does milk contain lactose" is no question about letters. So this one never says no, and says what its yes means.
pub fn letters_inside(cx: &mut Cx, a: &[Expr]) -> R {
    if at(a).is_none() {
        return cx.refuse(No::Undefined, say!("The letters {p} do not stand in the word {t}. What a thing is made of is another question, which is not answered here", p = str(&a[1]).to_string(), t = str(&a[0]).to_string()));
    }
    cx.note("This is about the letters of the word, and not about what the thing is made of");
    contains(cx, a)
}
pub fn starts(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::sym(if at(a) == Some(0) { "True" } else { "False" })))
}
pub fn ends(_: &mut Cx, a: &[Expr]) -> R {
    let (t, p) = (str(&a[0]).to_lowercase(), str(&a[1]).to_lowercase());
    Ok(Out::Done(Expr::sym(if signs(&t).ends_with(&signs(&p)) { "True" } else { "False" })))
}
/// Lines that are not longer than `width`, broken at spaces. A longer word gets a line of its own.
pub fn wrap(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(width) = a[1].as_i64().filter(|w| (1..10_000).contains(w)) else { return cx.refuse(No::Input, "The width is a number of characters from 1 on") };
    let line = |l: &str| {
        let (mut out, mut at) = (String::new(), 0);
        for w in l.split_whitespace() {
            let n = signs(w).len();
            if at > 0 && at + 1 + n > width as usize {
                out.push('\n');
                at = 0;
            }
            if at > 0 { out.push(' ') }
            out += w;
            at += n + (at > 0) as usize;
        }
        out
    };
    text(str(&a[0]).split('\n').map(line).collect::<Vec<_>>().join("\n"))
}

// ---------- alphabets ----------
/// The letters that schools teach, in their order. Letters of two signs, as in Hungarian, are the reason why some languages are missing.
const ALPHABETS: &[(&str, &str)] = &[
    ("english", "abcdefghijklmnopqrstuvwxyz"),
    ("latin", "abcdefghijklmnopqrstuvwxyz"),
    ("french", "abcdefghijklmnopqrstuvwxyz"),
    ("portuguese", "abcdefghijklmnopqrstuvwxyz"),
    ("dutch", "abcdefghijklmnopqrstuvwxyz"),
    ("german", "abcdefghijklmnopqrstuvwxyz"),
    ("spanish", "abcdefghijklmn\u{f1}opqrstuvwxyz"),
    ("italian", "abcdefghilmnopqrstuvz"),
    ("swedish", "abcdefghijklmnopqrstuvwxyz\u{e5}\u{e4}\u{f6}"),
    ("finnish", "abcdefghijklmnopqrstuvwxyz\u{e5}\u{e4}\u{f6}"),
    ("danish", "abcdefghijklmnopqrstuvwxyz\u{e6}\u{f8}\u{e5}"),
    ("norwegian", "abcdefghijklmnopqrstuvwxyz\u{e6}\u{f8}\u{e5}"),
    ("polish", "a\u{105}bc\u{107}de\u{119}fghijkl\u{142}mn\u{144}o\u{f3}prs\u{15b}tuwyz\u{17a}\u{17c}"),
    ("turkish", "abc\u{e7}defg\u{11f}h\u{131}ijklmno\u{f6}prs\u{15f}tu\u{fc}vyz"),
    ("greek", "\u{3b1}\u{3b2}\u{3b3}\u{3b4}\u{3b5}\u{3b6}\u{3b7}\u{3b8}\u{3b9}\u{3ba}\u{3bb}\u{3bc}\u{3bd}\u{3be}\u{3bf}\u{3c0}\u{3c1}\u{3c3}\u{3c4}\u{3c5}\u{3c6}\u{3c7}\u{3c8}\u{3c9}"),
    ("russian", "абвгдеёжзийклмнопрстуфхцчшщъыьэюя"),
    ("ukrainian", "абвгґдеєжзиіїйклмнопрстуфхцчшщьюя"),
    ("hebrew", "אבגדהוזחטיכלמנסעפצקרשת"),
    ("arabic", "ابتثجحخدذرزسشصضطظعغفقكلمنهوي"),
];
pub fn language(t: &str) -> Option<Expr> {
    let low = t.trim().trim_matches('"').to_lowercase();
    ALPHABETS.iter().find(|a| a.0 == low).map(|a| Expr::str(a.0))
}
pub fn is_language(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| language(t).is_some())
}
/// How many letters the alphabet of this language has.
pub fn size(t: &str) -> Option<usize> {
    language(t).map(|l| alphabet(&l).len())
}
fn alphabet(e: &Expr) -> Vec<String> {
    let low = str(e).to_lowercase();
    ALPHABETS.iter().find(|a| a.0 == low).map_or(vec![], |a| a.1.chars().map(String::from).collect())
}
fn remark(cx: &mut Cx, e: &Expr) {
    match str(e).to_lowercase().as_str() {
        "latin" => cx.note("This is the Latin alphabet of today. The Romans of the classical time had 23 letters, without j, u and w"),
        "german" => cx.note("The letters \u{e4}, \u{f6}, \u{fc} and \u{df} are used as well and are not counted as places of the alphabet"),
        "french" | "portuguese" => cx.note("Letters with accents, and \u{e6} and \u{153} in French, are used as well and are not counted as places of the alphabet"),
        "italian" => cx.note("The letters j, k, w, x and y stand only in words from other languages"),
        "greek" => cx.note("At the end of a word sigma is written \u{3c2}"),
        "hebrew" => cx.note("Five letters have another form at the end of a word"),
        "arabic" => cx.note("The hamza is not counted here"),
        "dutch" => cx.note("The pair ij is sometimes counted as a letter of its own"),
        _ => {}
    }
}
pub fn alphabet_of(cx: &mut Cx, a: &[Expr]) -> R {
    remark(cx, &a[0]);
    text(alphabet(&a[0]).join(" "))
}
pub fn alphabet_size(cx: &mut Cx, a: &[Expr]) -> R {
    remark(cx, &a[0]);
    crate::count::whole(alphabet(&a[0]).len())
}
pub fn place(cx: &mut Cx, a: &[Expr]) -> R {
    let v = alphabet(&a[1]);
    match v.iter().position(|l| *l == str(&a[0]).to_lowercase()) {
        Some(k) => {
            cx.note(say!("Counted from the end it is {n}", n = (v.len() - k) as i64));
            crate::count::whole(k + 1)
        }
        None => cx.refuse(No::Undefined, "This letter has no place in this alphabet"),
    }
}
pub fn at_place(cx: &mut Cx, a: &[Expr]) -> R {
    let v = alphabet(&a[1]);
    match a[0].as_i64().and_then(|n| v.get(usize::try_from(n - 1).ok()?)) {
        Some(l) => text(l.clone()),
        None => cx.refuse(No::Undefined, say!("The alphabet has {n} letters", n = v.len() as i64)),
    }
}
fn neighbour(cx: &Cx, e: &Expr, by: i8) -> R {
    match (str(e).to_lowercase().as_bytes(), by) {
        (b"z", 1) => cx.refuse(No::Undefined, "z is the last letter of the alphabet"),
        (b"a", -1) => cx.refuse(No::Undefined, "a is the first letter of the alphabet"),
        ([b], _) if b.is_ascii_lowercase() => text((b.wrapping_add_signed(by) as char).to_string()),
        _ => cx.refuse(No::Input, "Only the letters a to z are meant here"),
    }
}
pub fn after(cx: &mut Cx, a: &[Expr]) -> R {
    neighbour(cx, &a[0], 1)
}
pub fn before(cx: &mut Cx, a: &[Expr]) -> R {
    neighbour(cx, &a[0], -1)
}
/// Alfa, Bravo, Charlie: as pilots and radio operators spell.
const RADIO: [&str; 26] = ["Alfa", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliett", "Kilo", "Lima", "Mike", "November", "Oscar", "Papa", "Quebec", "Romeo", "Sierra", "Tango", "Uniform", "Victor", "Whiskey", "X-ray", "Yankee", "Zulu"];
const DIGITS: [&str; 10] = ["Zero", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine"];
pub fn radio(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, _) = plain(&str(&a[0]).to_uppercase());
    let mut other = false;
    let v: Vec<&str> = t.chars().filter_map(|c| match c {
        'A'..='Z' => Some(RADIO[c as usize - 'A' as usize]),
        '0'..='9' => Some(DIGITS[c as usize - '0' as usize]),
        ' ' => Some("-"),
        _ => { other |= c.is_alphabetic(); None }
    }).collect();
    if v.is_empty() || other {
        return cx.refuse(No::Input, "This alphabet has words for the letters A to Z and the digits only");
    }
    text(v.join(" "))
}
