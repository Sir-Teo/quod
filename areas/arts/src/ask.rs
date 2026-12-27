//! Questions about works by title, by maker, by year and by prize.
use crate::table::{all, cite, list, plain, rule, works, year, Sort, Work};
use quod_area::{say, Cx, No, Out, Say, R};
use quod_expr::Expr;

pub fn text(e: &Expr) -> &str {
    e.as_str().unwrap_or("")
}
/// Any words can be a title; whether there is such a work is only known when the table is there.
pub fn read_title(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['"', '“', '”', '?', '!']).trim();
    let low = quod_area::fold(t);
    let mut w = low.split(' ');
    // "size of a painting" names none, and "who composed the four seasons" is a question about another
    const NONE: [&str; 20] = ["a", "an", "the", "of", "in", "my", "your", "this", "that", "some", "any", "to", "is", "by", "for", "from", "with", "on", "at", "and"];
    const ASKS: [&str; 22] = ["directed", "wrote", "composed", "painted", "sang", "sings", "created", "made", "won", "many", "long", "old", "big", "large", "is", "are", "was", "were", "did", "does", "year", "recorded"];
    if low.split(' ').all(|w| NONE.contains(&w)) || low.ends_with(" a") || low.ends_with(" the") || low.ends_with(" of") || matches!(w.next(), Some("who" | "what" | "when" | "where" | "which" | "how")) && w.next().is_some_and(|w| ASKS.contains(&w)) { return None }
    (!t.is_empty() && t.len() <= 100 && t.split(' ').count() <= 14 && t.chars().any(char::is_alphanumeric)).then(|| Expr::str(t))
}
/// A title with the sort of the work in front of it, behind "the", or after it. The sort stays with the title, so that no song
/// is shown to somebody who asks for a film. "The best film" asks for an opinion.
pub fn read_sorted(t: &str) -> Option<Expr> {
    let low = quod_area::fold(t.trim().trim_matches(['"', '?', '!']).trim());
    let known = |w: &str| crate::table::SORTS.iter().any(|s| s.0 == w);
    let first = low.strip_prefix("the ").map(|r| r.strip_prefix("tv ").unwrap_or(r)).and_then(|r| r.split_once(' ')).filter(|x| known(x.0) && x.0 != "character");
    let last = low.rsplit_once(' ').filter(|x| known(x.1) && !matches!(x.1, "play" | "character" | "record" | "single" | "story"));
    let title = first.map(|x| x.1).or(last.map(|x| x.0))?;
    let title = title.strip_suffix(" tv").unwrap_or(title);
    let title = title.strip_suffix(" the").unwrap_or(title);
    const OPINION: [&str; 12] = ["best", "greatest", "worst", "favourite", "favorite", "most", "latest", "newest", "next", "last", "longest", "oldest"];
    if first.is_none() && title.split(' ').any(|w| OPINION.contains(&w)) { return None }
    read_title(title)?;
    read_title(t)
}
pub fn is_title(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.trim().is_empty()) || e.args_of("Entity").is_some_and(|a| a[0].as_str() == Some("Work"))
}
/// A title by itself where one work would be too few: several have it, or the year beside it says which. One word alone, such
/// as frozen, is left to the language.
pub fn read_shared(t: &str) -> Option<Expr> {
    let t = t.trim();
    (t.split(' ').count() > 1 && t.chars().filter(|c| c.is_alphabetic()).count() > 4 && crate::table::shared(t)).then(|| Expr::str(t))
}
pub fn is_shared(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_shared(t).is_some())
}
/// A name: letters, and words that begin with one.
pub fn read_name(t: &str) -> Option<Expr> {
    // "how many ways to arrange 0 books" is about nobody
    if t.starts_with("how ") || t.contains(" to ") { return None }
    let t = t.trim();
    // 1994 is a year
    (t.len() > 1 && t.len() <= 60 && !t.chars().all(|c| c.is_ascii_digit()) && t.split(' ').count() <= 6 && !t.contains(|c: char| !c.is_alphanumeric() && !" .'’-&/!".contains(c))).then(|| Expr::str(t))
}
/// The works for which people ask with nothing but "where is" and "how big is", so that a lake or a tower is not taken for one.
const FAMOUS: &[&str] = &["mona lisa", "la gioconda", "guernica", "starry night", "last supper", "girl with a pearl earring", "scream", "night watch", "birth of venus", "venus de milo", "kiss", "persistence of memory", "creation of adam", "las meninas", "american gothic", "great wave off kanagawa", "thinker", "discobolus", "winged victory of samothrace", "laocoon and his sons", "school of athens", "potato eaters", "milkmaid", "arnolfini portrait", "liberty leading the people", "raft of the medusa", "nighthawks", "salvator mundi", "lady with an ermine", "bust of nefertiti", "statue of david"];
pub fn read_famous(t: &str) -> Option<Expr> {
    let p = plain(t);
    FAMOUS.contains(&&*p).then(|| Expr::str(p.strip_prefix("statue of ").unwrap_or(t.trim())))
}
pub fn is_name(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.trim().is_empty())
}
/// What is wanted of the works of a title. One work gives its value; several of the same title are all named.
fn say_of(cx: &mut Cx, e: &Expr, fits: fn(&Work) -> bool, get: fn(&Work) -> String, what: &str) -> R {
    let v = works(cx, e)?;
    cite(cx);
    let fit: Vec<&Work> = v.iter().copied().filter(|w| fits(w)).collect();
    if fit.is_empty() { return cx.refuse(No::Undefined, say!("{title} is here as {names}, and nothing is known here about {what}", title = v[0].title(), names = named(&v), what)) }
    let known: Vec<(&Work, String)> = fit.iter().map(|w| (*w, get(w))).filter(|x| !x.1.is_empty()).collect();
    match &known[..] {
        [] => cx.refuse(No::Undefined, say!("{what} of {names} is not known here", what = capital(what), names = named(&fit))),
        [(w, t)] => { cx.note(Say::raw(w.name())); Ok(Out::Done(Expr::str(t))) }
        v => { cx.note("Several works have this title. The best known comes first"); Ok(Out::Done(list(v.iter().take(12).map(|(w, t)| rule(w.name(), Expr::str(t)))))) }
    }
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
fn named(v: &[&Work]) -> String {
    v.iter().take(3).map(|w| w.name()).collect::<Vec<_>>().join(" and ")
}
pub fn director(cx: &mut Cx, a: &[Expr]) -> R {
    say_of(cx, &a[0], |w| w.sort() == Sort::Film, |w| w.by.into(), "the director")
}
/// The author of a book; of a song or a film those who wrote it, and only if there is no book of this title.
pub fn author(cx: &mut Cx, a: &[Expr]) -> R {
    let v = works(cx, &a[0])?;
    if v.iter().any(|w| w.sort() == Sort::Book) { return say_of(cx, &a[0], |w| w.sort() == Sort::Book, |w| if w.by.is_empty() { "nobody knows, or it grew over a long time".into() } else { w.by.into() }, "the author") }
    say_of(cx, &a[0], |w| w.sort() != Sort::Art && w.sort() != Sort::Character, |w| match w.sort() { Sort::Music => w.by.into(), Sort::Series => String::new(), _ => w.wrote.into() }, "who wrote it")
}
pub fn artist(cx: &mut Cx, a: &[Expr]) -> R {
    say_of(cx, &a[0], |w| w.sort() == Sort::Art, |w| w.by.into(), "the artist")
}
pub fn composer(cx: &mut Cx, a: &[Expr]) -> R {
    let v = works(cx, &a[0])?;
    if v.iter().any(|w| w.sort() == Sort::Music) { return say_of(cx, &a[0], |w| w.sort() == Sort::Music, |w| w.by.into(), "the composer") }
    say_of(cx, &a[0], |w| matches!(w.sort(), Sort::Song | Sort::Film), |w| if w.sort() == Sort::Film { w.music.into() } else { w.wrote.into() }, "the composer")
}
pub fn singer(cx: &mut Cx, a: &[Expr]) -> R {
    let r = say_of(cx, &a[0], |w| w.sort() == Sort::Song, |w| w.by.into(), "who sings it")?;
    cx.note("The recording that Wikidata names. Others may have sung it before or after");
    Ok(r)
}
pub fn creator(cx: &mut Cx, a: &[Expr]) -> R {
    say_of(cx, &a[0], |w| matches!(w.sort(), Sort::Character | Sort::Series | Sort::Book), |w| w.by.into(), "the creator")
}
pub fn date(cx: &mut Cx, a: &[Expr]) -> R {
    let r = say_of(cx, &a[0], |w| w.sort() != Sort::Character, came_out, "the date")?;
    if works(cx, &a[0])?.iter().any(|w| w.sort() == Sort::Film) { cx.note("For a film this is its first showing anywhere, often at a festival. Cinemas may have had it weeks later, and each country on another day") }
    Ok(r)
}
fn came_out(w: &Work) -> String {
    if w.end.is_empty() || w.start.is_empty() { w.start.into() } else { format!("{} to {}", w.start, w.end) }
}

// ---------- a work and its maker together ----------

/// Everybody whom the table names as a maker: a film has a director and writers, a song a singer and writers.
fn makers(w: &Work) -> Vec<&'static str> {
    split(w.by).chain(split(w.wrote)).chain(split(w.music)).collect()
}
fn is_called(full: &str, want: &str) -> bool {
    let full = plain(full);
    full == want || full.strip_suffix(want).is_some_and(|x| x.ends_with(' '))
}
/// The work of this title by this maker, the best known first, and the whole name of the maker. If there is none, a sentence
/// names who made it.
fn work_by(cx: &mut Cx, title: &Expr, maker: &Expr) -> R<Result<(&'static Work, &'static str), String>> {
    let v: Vec<&'static Work> = works(cx, title)?.into_iter().filter(|w| w.sort() != Sort::Character).collect();
    cite(cx);
    let want = plain(text(maker));
    if let Some(x) = v.iter().find_map(|w| Some((*w, makers(w).into_iter().find(|n| is_called(n, &want))?))) { return Ok(Ok(x)) }
    let Some(w) = v.iter().find(|w| !makers(w).is_empty()) else { return cx.refuse(No::Undefined, "Who made this work is not known here") };
    Ok(Err(format!("{} is by {}", w.name(), if w.by.is_empty() { w.wrote } else { w.by })))
}
/// `{1818, 1, 1}` for a day, the first and the last year where only those are known.
fn moments(start: &str) -> Vec<Expr> {
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let day = |t: &str| -> Option<Expr> {
        let [d, m, y] = t.split(' ').collect::<Vec<_>>()[..] else { return None };
        Some(list([Expr::from(y.parse::<i64>().ok()?), Expr::from(MONTHS.iter().position(|x| *x == m)? as i64 + 1), Expr::from(d.parse::<i64>().ok()?)]))
    };
    if let Some(d) = day(start) { return vec![d] }
    if start.contains("BC") || start.contains("century") { return vec![] }
    let mut v: Vec<i64> = start.split(' ').flat_map(|w| match w.strip_suffix('s').and_then(|y| y.parse::<i64>().ok()) { Some(y) => vec![y, y + 9], None => w.parse().ok().into_iter().collect() }).filter(|y| *y > 99).collect();
    v.dedup();
    v.into_iter().map(|y| list([Expr::from(y)])).collect()
}
/// How old the maker was when a work came out. Who was born when is a matter of the table of people.
pub fn age_then(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, n) = match work_by(cx, &a[0], &a[1])? { Ok(x) => x, Err(s) => return cx.refuse(No::Input, Say::raw(s)) };
    let at = moments(w.start);
    let (Some(first), Some(last)) = (at.first(), at.last()) else { return cx.refuse(No::Undefined, say!("The year of {work} is not known well enough here", work = w.title())) };
    let mut age = |m: &Expr| cx.attempt(&Expr::call("AgeInYear", vec![Expr::call("Entity", vec![Expr::str("Person"), Expr::str(n)]), m.clone()]), 1_000_000);
    let (Ok(x), Ok(y)) = (age(first)?, age(last)?) else { return cx.refuse(No::Undefined, say!("{work} is from {date}, but when {maker} was born is not known here", work = w.title(), date = w.start, maker = n)) };
    cx.note(Say::raw(format!("{}: {}, {n}", w.title(), w.start)));
    if w.sort() != Sort::Art { cx.note("That is the day or the year in which it came out. It was made before, so the maker was somewhat younger then") }
    if x == y { return Ok(Out::Done(x)) }
    let end = |e: &Expr, k: usize| { let t = e.as_str().map_or_else(|| e.to_string(), String::from); let v: Vec<String> = t.split(" or ").map(String::from).collect(); v[k.min(v.len() - 1)].clone() };
    Ok(Out::Done(Expr::str(format!("{} to {}", end(&x, 0), end(&y, 1)))))
}
pub fn date_by(cx: &mut Cx, a: &[Expr]) -> R {
    match work_by(cx, &a[0], &a[1])? {
        Ok((w, n)) if !w.start.is_empty() => { cx.note(Say::raw(format!("{}, {n}", w.name()))); Ok(Out::Done(Expr::str(came_out(w)))) }
        Ok((w, _)) => cx.refuse(No::Undefined, say!("When {work} was made is not known here", work = w.title())),
        Err(s) => cx.refuse(No::Input, Say::raw(s)),
    }
}
/// Only somebody who has other works here is said not to have made this one: another name may be a pen name.
pub fn made_by(cx: &mut Cx, a: &[Expr]) -> R {
    let t = match work_by(cx, &a[0], &a[1])? {
        Ok((w, n)) if w.by.is_empty() || split(w.by).any(|x| x == n) => format!("yes: {} is by {}", w.name(), if w.by.is_empty() { w.wrote } else { w.by }),
        Ok((w, n)) => format!("{} is by {}; {n} had a part in it", w.name(), w.by),
        Err(s) => {
            let want = plain(text(&a[1]));
            let whole = works(cx, &a[0])?.iter().all(|w| matches!(w.sort(), Sort::Book | Sort::Art | Sort::Music));
            if whole && all().iter().any(|w| split(w.by).any(|n| is_called(n, &want))) { format!("no: {s}") } else { cx.note("Whether somebody else had a part in it, or used another name, is not known here"); s }
        }
    };
    Ok(Out::Done(Expr::str(t)))
}
pub fn which_first(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = vec![];
    for t in a { v.push(works(cx, t)?.into_iter().find(|w| w.sort() != Sort::Character && !w.start.is_empty())) }
    cite(cx);
    let [Some(p), Some(q)] = v[..] else { return cx.refuse(No::Undefined, "When one of them was made is not known here") };
    let (Some(x), Some(y)) = (year(p.start), year(q.start)) else { return cx.refuse(No::Undefined, "The year of one of them is not known well enough here") };
    cx.note(Say::raw(format!("{}: {}. {}: {}", p.title(), p.start, q.title(), q.start)));
    if x == y || !p.when().is_some_and(plain_year) || !q.when().is_some_and(plain_year) {
        if (x - y).abs() < 11 { return cx.refuse(No::Undefined, say!("Too close to tell from what is known here: {p}, {when}, and {q}, {then}", p = p.title(), when = p.start, q = q.title(), then = q.start)) }
        cx.note("At least one of the years is not known exactly");
    }
    let (first, second) = if x < y { (p, q) } else { (q, p) };
    Ok(Out::Done(list([rule("first", Expr::str(first.title())), rule("then", Expr::str(second.title())), rule("years between", Expr::from((x - y).abs()))])))
}
fn plain_year(t: &str) -> bool {
    t.bytes().all(|b| b.is_ascii_digit())
}
pub fn cast(cx: &mut Cx, a: &[Expr]) -> R {
    let r = say_of(cx, &a[0], |w| matches!(w.sort(), Sort::Film | Sort::Series), |w| w.cast.into(), "the cast")?;
    cx.note("Up to eight names, not the whole cast");
    Ok(r)
}
pub fn length(cx: &mut Cx, a: &[Expr]) -> R {
    say_of(cx, &a[0], |w| w.sort() == Sort::Film, |w| match w.long.strip_suffix(" min").and_then(|m| m.parse::<i64>().ok()) { Some(m) if m >= 60 => format!("{m} min, {} h {} min", m / 60, m % 60), _ => w.long.into() }, "the running time")
}
pub fn parts(cx: &mut Cx, a: &[Expr]) -> R {
    let r = say_of(cx, &a[0], |w| w.sort() == Sort::Series, |w| w.long.into(), "the number of episodes")?;
    cx.note("Only series that have ended, because the number of others grows");
    Ok(r)
}
pub fn size(cx: &mut Cx, a: &[Expr]) -> R {
    say_of(cx, &a[0], |w| w.sort() == Sort::Art, |w| w.size.into(), "the size")
}
pub fn place(cx: &mut Cx, a: &[Expr]) -> R {
    let r = say_of(cx, &a[0], |w| w.sort() == Sort::Art, |w| w.place.into(), "the place")?;
    cx.note("Works travel to exhibitions and are sold, so ask the museum before a visit");
    Ok(r)
}
pub fn oscars(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<_> = works(cx, &a[0])?.into_iter().filter(|w| w.sort() == Sort::Film).collect();
    cite(cx);
    let one = |w: &Work| w.oscars.parse::<i64>().ok();
    match &v[..] {
        [] => cx.refuse(No::Undefined, "No film of this title is here"),
        [w] => match one(w) { Some(n) => { cx.note(Say::raw(w.name())); Ok(Out::Done(Expr::from(n))) } None => cx.refuse(No::Undefined, say!("How many Oscars {film} won is not known here for certain", film = w.name())) },
        v => {
            let r: Vec<Expr> = v.iter().filter_map(|w| Some(rule(w.name(), Expr::from(one(w)?)))).collect();
            if r.is_empty() { return cx.refuse(No::Undefined, "How many Oscars they won is not known here for certain") }
            cx.note("Several films have this title. The best known comes first");
            Ok(Out::Done(list(r)))
        }
    }
}
pub fn origin(cx: &mut Cx, a: &[Expr]) -> R {
    let r = say_of(cx, &a[0], |w| w.sort() == Sort::Character, |w| w.origin.into(), "the works with this character")?;
    cx.note("Some of the works, not all");
    Ok(r)
}
/// Everything that the table has about the works of a title.
pub fn about(cx: &mut Cx, a: &[Expr]) -> R {
    let v = works(cx, &a[0])?;
    cite(cx);
    if v.len() == 1 { return Ok(Out::Done(list(facts(v[0])))) }
    cx.note("Several works have this title. The best known comes first");
    Ok(Out::Done(list(v.iter().take(12).map(|w| rule(w.name(), Expr::str(if w.by.is_empty() { "maker not known here" } else { w.by }))))))
}
fn facts(w: &Work) -> Vec<Expr> {
    let maker = match w.sort() { Sort::Film => "director", Sort::Book => "author", Sort::Song => "by", Sort::Music => "composer", Sort::Art => "artist", _ => "creator" };
    let out = match w.sort() { Sort::Film => "first shown", Sort::Series => "first episode", Sort::Art => "made", _ => "came out" };
    let writer = if w.sort() == Sort::Music { "words" } else { "written by" };
    [("title", w.title()), ("kind", w.kind), (maker, w.by), (out, w.start), ("last episode", w.end), ("length", w.long), ("with", w.cast), (writer, w.wrote), ("music", w.music), ("country", w.country), ("language", w.tongue), ("genre", w.genre), ("size", w.size), ("made of", w.of), ("where it is", w.place), ("appears in", w.origin), ("prizes", w.prizes), ("Oscars", w.oscars)]
        .into_iter().filter(|x| !x.1.is_empty()).map(|(n, t)| rule(n, Expr::str(t))).collect()
}

// ---------- by maker ----------

/// Sorts of works as people name them, and which kinds belong to each.
pub const SORTS: &[(&str, &[&str], fn(&Work) -> bool)] = &[
    ("films", &["films", "movies", "film", "movie", "motion pictures"], |w| w.sort() == Sort::Film),
    ("books", &["books", "book", "writings", "literary works"], |w| w.sort() == Sort::Book),
    ("works", &["works"], |w| w.sort() != Sort::Character),
    ("novels", &["novels", "novel"], |w| matches!(w.kind, "novel" | "novella" | "book series")),
    ("plays", &["plays", "play", "tragedies", "dramas"], |w| w.kind == "play"),
    ("poems", &["poems", "poetry"], |w| matches!(w.kind, "poem" | "epic")),
    ("songs", &["songs", "song", "hits", "singles"], |w| w.kind == "song"),
    ("albums", &["albums", "album", "records"], |w| w.kind.ends_with("album")),
    ("compositions", &["compositions", "pieces", "music", "classical works"], |w| w.sort() == Sort::Music),
    ("operas", &["operas", "opera"], |w| matches!(w.kind, "opera" | "operetta")),
    ("symphonies", &["symphonies"], |w| w.kind == "symphony"),
    ("paintings", &["paintings", "painting", "pictures", "artworks", "art"], |w| w.sort() == Sort::Art && w.kind != "sculpture"),
    ("sculptures", &["sculptures", "statues"], |w| w.kind == "sculpture"),
    ("television series", &["tv shows", "tv series", "shows", "series", "television series", "television shows"], |w| w.sort() == Sort::Series),
    ("characters", &["characters"], |w| w.sort() == Sort::Character),
];
pub fn read_sort(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    let t = ["famous ", "best known ", "most famous ", "all ", "the ", "some "].iter().fold(t.trim(), |t, w| t.strip_prefix(w).unwrap_or(t));
    SORTS.iter().find(|s| s.1.contains(&t) || s.0 == t).map(|s| Expr::str(s.0))
}
pub fn is_sort(e: &Expr) -> bool {
    SORTS.iter().any(|s| Some(s.0) == e.as_str())
}
/// Of everybody whose name is this or ends with it the one with the most works; others are named in a note.
fn who(cx: &mut Cx, name: &str, rows: &[(&'static Work, &'static str)], what: &str) -> R<String> {
    let want = plain(name);
    let full: Vec<&'static str> = rows.iter().map(|r| r.1).filter(|n| plain(n) == want).collect();
    if let Some(n) = full.first() { return Ok(n.to_string()) }
    let mut count: Vec<(&str, usize)> = vec![];
    for (_, n) in rows.iter().filter(|r| plain(r.1).strip_suffix(&want).is_some_and(|x| x.ends_with(' '))) {
        match count.iter_mut().find(|c| c.0 == *n) { Some(c) => c.1 += 1, None => count.push((n, 1)) }
    }
    count.sort_by_key(|c| std::cmp::Reverse(c.1));
    match &count[..] {
        [] => cx.refuse(No::Input, say!("No {what} by or with {name} among the best known works here", what, name)),
        [(n, _)] => Ok(n.to_string()),
        [(n, a), rest @ ..] if *a >= 3 * rest[0].1 => { cx.note(say!("Taken for {n}. Another with this name is {other}", n = *n, other = rest[0].0)); Ok(n.to_string()) }
        v => cx.refuse(No::Input, say!("Several people have this name: {names}. Say which one", names = v.iter().take(6).map(|c| c.0).collect::<Vec<_>>().join(", "))),
    }
}
fn split(t: &'static str) -> impl Iterator<Item = &'static str> {
    t.split(", ").filter(|x| !x.is_empty())
}
const PART: &str = "Those among the best known works here, the best known first. It is not everything";
fn years(v: Vec<&'static Work>) -> Expr {
    list(v.iter().take(40).map(|w| rule(w.title(), if w.start.is_empty() { Expr::str(w.kind) } else { w.when().and_then(|y| y.parse::<i64>().ok()).map_or(Expr::str(w.when().unwrap_or(w.start)), Expr::from) })))
}
fn of_maker(cx: &mut Cx, a: &[Expr]) -> R<Vec<&'static Work>> {
    let Some(s) = SORTS.iter().find(|s| Some(s.0) == a[0].as_str()) else { return cx.refuse(No::Input, "This needs a sort of works such as films or books") };
    // Composers of films stand elsewhere, and a song is asked for by its singer or by its writer
    let rows: Vec<(&'static Work, &'static str)> = all().iter().filter(|w| s.2(w)).flat_map(|w| split(w.by).chain(split(if w.kind == "song" { w.wrote } else { "" })).map(move |n| (w, n))).collect();
    let n = who(cx, text(&a[1]), &rows, s.0)?;
    cite(cx);
    let mut v: Vec<&'static Work> = vec![];
    rows.iter().filter(|r| r.1 == n).for_each(|r| if !v.iter().any(|w| w.key == r.0.key) { v.push(r.0) });
    cx.note(Say::raw(n));
    Ok(v)
}
pub fn by_maker(cx: &mut Cx, a: &[Expr]) -> R {
    let v = of_maker(cx, a)?;
    cx.note(PART);
    Ok(Out::Done(years(v)))
}
pub fn maker_in(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = of_maker(cx, a)?;
    v.retain(|w| year(w.start) == a[2].as_i64());
    if v.is_empty() { return cx.refuse(No::Undefined, say!("None of those that are here is from {year}, and not all are here", year = a[2].clone())) }
    cx.note(PART);
    Ok(Out::Done(years(v)))
}
/// Only the best known works are here, so a count is never more than "at least".
pub fn how_many(cx: &mut Cx, a: &[Expr]) -> R {
    let v = of_maker(cx, a)?;
    cx.note("Counted among the best known works here, which are not all, so the true number is at least this and often larger");
    Ok(Out::Done(Expr::str(format!("at least {}", v.len()))))
}
pub fn with_actor(cx: &mut Cx, a: &[Expr]) -> R {
    let rows: Vec<(&'static Work, &'static str)> = all().iter().filter(|w| matches!(w.sort(), Sort::Film | Sort::Series)).flat_map(|w| split(w.cast).map(move |n| (w, n))).collect();
    let n = who(cx, text(&a[0]), &rows, "films")?;
    cite(cx);
    let v = rows.iter().filter(|r| r.1 == n).map(|r| r.0).collect();
    cx.note(Say::raw(n));
    cx.note("Those among the best known films and series here, and of each only eight names are here. It is not everything");
    Ok(Out::Done(years(v)))
}
pub fn of_year(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(s) = SORTS.iter().find(|s| Some(s.0) == a[0].as_str()) else { return cx.refuse(No::Input, "This needs a sort of works such as films or books") };
    let y = a[1].as_i64().unwrap_or(0);
    let v: Vec<&'static Work> = all().iter().filter(|w| s.2(w) && w.when().and_then(|x| x.parse().ok()) == Some(y)).collect();
    cite(cx);
    if v.is_empty() { return cx.refuse(No::Undefined, say!("None of the {what} here came out in {year}", what = s.0, year = y)) }
    cx.note(PART);
    Ok(Out::Done(list(v.iter().take(20).map(|w| rule(w.title(), Expr::str(w.by))))))
}

// ---------- prizes ----------

/// Prizes for works: as they stand in the table, what people call them, and when they were given first.
pub const PRIZES: &[(&str, &[&str])] = &[
    ("Oscar for Best Picture", &["best picture", "best picture oscar", "oscar for best picture", "best picture academy award", "academy award for best picture", "oscar best picture", "best film oscar", "oscar for best film", "best movie oscar", "oscar for best movie"]),
    ("Palme d'Or", &["palme d'or", "palme dor", "golden palm", "cannes"]),
    ("Booker Prize", &["booker prize", "booker", "man booker prize"]),
    ("Pulitzer Prize for Fiction", &["pulitzer prize for fiction", "pulitzer prize fiction", "pulitzer for fiction", "pulitzer fiction"]),
    ("Grammy for Album of the Year", &["album of the year", "grammy album of the year", "album of the year grammy", "grammy for album of the year"]),
];
pub fn read_prize(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t).replace('’', "'");
    let t = t.trim().strip_prefix("the ").unwrap_or(t.trim());
    PRIZES.iter().find(|p| p.1.contains(&t) || p.0.eq_ignore_ascii_case(t)).map(|p| Expr::str(p.0))
}
pub fn is_prize(e: &Expr) -> bool {
    PRIZES.iter().any(|p| Some(p.0) == e.as_str())
}
/// The years in which a work got a prize.
fn won(w: &Work, prize: &str) -> Vec<i64> {
    w.prizes.split(", ").filter_map(|p| p.strip_prefix(prize)?.trim().parse().ok()).collect()
}
pub fn winner(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, y) = (text(&a[0]), a[1].as_i64().unwrap_or(0));
    let v: Vec<&'static Work> = all().iter().filter(|w| won(w, p).contains(&y)).collect();
    cite(cx);
    let oscar = p.starts_with("Oscar");
    if v.is_empty() { return cx.refuse(No::Undefined, say!("The winner of the {prize} in {year} is not known here", prize = p, year = y)) }
    if oscar { cx.note("By the year of the ceremony, early in the year after the film") }
    let next: Vec<&'static Work> = if oscar { all().iter().filter(|w| won(w, p).contains(&(y + 1))).collect() } else { vec![] };
    if let Some(n) = next.first() { cx.note(Say::raw(format!("For the films of {y}, at the ceremony of {}: {}", y + 1, n.title()))) }
    Ok(Out::Done(match &v[..] { [w] => Expr::str(if w.by.is_empty() { w.title().to_string() } else { format!("{}, {}", w.title(), w.by) }), v => list(v.iter().map(|w| Expr::str(format!("{}, {}", w.title(), w.by)))) }))
}
pub fn winners(cx: &mut Cx, a: &[Expr]) -> R {
    let p = text(&a[0]);
    let mut v: Vec<(i64, &'static Work)> = all().iter().flat_map(|w| won(w, p).into_iter().map(move |y| (y, w))).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    cite(cx);
    cx.note(if p.starts_with("Oscar") { "By the year of the ceremony. Years whose winner is not known here are left out" } else { "Years whose winner is not known here are left out" });
    Ok(Out::Done(list(v.iter().map(|(y, w)| rule(y.to_string(), Expr::str(w.title()))))))
}
