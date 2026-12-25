//! Family relations as ways in a family tree: up to parents, down to children, and over to a husband or a wife.
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

/// One step. The second word tells what is known of the person: `f`, `m`, or nothing.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Up,
    Down,
    Beside,
    Married,
}
use Step::*;
/// A place in the tree seen from me: perhaps first to my husband or wife, `up` generations and `down` again, perhaps at the
/// end to the husband or wife of that person.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    first: bool,
    up: u32,
    down: u32,
    last: bool,
}
const WORDS: &[(&str, char, &[&[Step]])] = &[
    ("mother", 'f', &[&[Up]]), ("mom", 'f', &[&[Up]]), ("mum", 'f', &[&[Up]]), ("father", 'm', &[&[Up]]), ("dad", 'm', &[&[Up]]), ("parent", ' ', &[&[Up]]),
    ("son", 'm', &[&[Down]]), ("daughter", 'f', &[&[Down]]), ("child", ' ', &[&[Down]]), ("kid", ' ', &[&[Down]]),
    ("brother", 'm', &[&[Beside]]), ("sister", 'f', &[&[Beside]]), ("sibling", ' ', &[&[Beside]]),
    ("husband", 'm', &[&[Married]]), ("wife", 'f', &[&[Married]]), ("spouse", ' ', &[&[Married]]),
    ("grandmother", 'f', &[&[Up, Up]]), ("grandma", 'f', &[&[Up, Up]]), ("grandfather", 'm', &[&[Up, Up]]), ("grandpa", 'm', &[&[Up, Up]]), ("grandparent", ' ', &[&[Up, Up]]),
    ("grandson", 'm', &[&[Down, Down]]), ("granddaughter", 'f', &[&[Down, Down]]), ("grandchild", ' ', &[&[Down, Down]]),
    ("aunt", 'f', &[&[Up, Beside]]), ("auntie", 'f', &[&[Up, Beside]]), ("uncle", 'm', &[&[Up, Beside]]), ("nephew", 'm', &[&[Beside, Down]]), ("niece", 'f', &[&[Beside, Down]]),
    ("grandaunt", 'f', &[&[Up, Up, Beside]]), ("granduncle", 'm', &[&[Up, Up, Beside]]), ("grandnephew", 'm', &[&[Beside, Down, Down]]), ("grandniece", 'f', &[&[Beside, Down, Down]]),
    ("cousin", ' ', &[&[Up, Beside, Down]]), ("first cousin", ' ', &[&[Up, Beside, Down]]), ("second cousin", ' ', &[&[Up, Up, Beside, Down, Down]]), ("third cousin", ' ', &[&[Up, Up, Up, Beside, Down, Down, Down]]),
    ("mother-in-law", 'f', &[&[Married, Up]]), ("father-in-law", 'm', &[&[Married, Up]]), ("son-in-law", 'm', &[&[Down, Married]]), ("daughter-in-law", 'f', &[&[Down, Married]]),
    ("brother-in-law", 'm', &[&[Married, Beside], &[Beside, Married]]), ("sister-in-law", 'f', &[&[Married, Beside], &[Beside, Married]]),
];
/// A word with its `great-`s: the person's sex, and the ways that it can mean.
fn word(w: &str) -> Option<(char, Vec<Vec<Step>>)> {
    let mut core = w;
    let mut greats = 0;
    while let Some(r) = core.strip_prefix("great-").or_else(|| core.strip_prefix("great ")) {
        core = r;
        greats += 1;
    }
    let (_, sex, ways) = WORDS.iter().find(|x| x.0 == core)?;
    let mut ways: Vec<Vec<Step>> = ways.iter().map(|w| w.to_vec()).collect();
    // One generation more: at the top for those above, at the end for those below
    if greats > 0 {
        let stretch = match core { "grandmother" | "grandma" | "grandfather" | "grandpa" | "grandparent" | "aunt" | "uncle" | "grandaunt" | "granduncle" => Up, "grandson" | "granddaughter" | "grandchild" | "nephew" | "niece" | "grandnephew" | "grandniece" => Down, _ => return None };
        for w in &mut ways {
            for _ in 0..greats.min(30) {
                if stretch == Up { w.insert(0, Up) } else { w.push(Down) }
            }
        }
    }
    Some((*sex, ways))
}
/// `my mother's brother's son`, `the son of my mother's brother`: the words in order, beginning with mine.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace('’', "'").replace(" in law", "-in-law").replace("great grand", "great-grand").replace("great great", "great-great").replace("great aunt", "great-aunt").replace("great uncle", "great-uncle").replace("great nephew", "great-nephew").replace("great niece", "great-niece");
    // "5th great-grandparents" have five times "great"
    let t = match t.split_once(" great-").or_else(|| t.split_once(" great ")) {
        Some((n, r)) => {
            let (front, n) = n.rsplit_once(' ').map_or(("", n), |(f, n)| (f, n));
            match ["st", "nd", "rd", "th", "x"].iter().find_map(|s| n.strip_suffix(s)).and_then(|n| n.parse::<usize>().ok()) {
                Some(n @ 1..=30) => format!("{front} {}{r}", "great-".repeat(n)),
                _ => t,
            }
        }
        None => t,
    };
    let mut out = vec![];
    // The parts with "of" stand in the other order
    for p in t.split(" of ").collect::<Vec<_>>().into_iter().rev() {
        let mut left = p.trim();
        while let Some(r) = ["my ", "the ", "a ", "an ", "your "].iter().find_map(|w| left.strip_prefix(w)) {
            left = r.trim_start();
        }
        // "my parents' neighbour" and "my mother's ..."
        for w in left.replace("s' ", "'s ").split("'s ") {
            let w = w.trim();
            let one = if w == "children" { "child" } else if w == "wives" { "wife" } else if word(w).is_some() { w } else { w.strip_suffix('s')? };
            word(one)?;
            out.push(Expr::str(one));
        }
    }
    (!out.is_empty() && out.len() < 13).then(|| Expr::list(out))
}
pub fn is_way(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.len() < 13 && e.args().iter().all(|w| w.as_str().is_some_and(|w| word(w).is_some()))
}
pub fn said(e: &Expr) -> String {
    let w: Vec<&str> = e.args().iter().filter_map(Expr::as_str).collect();
    format!("my {}", w.join("'s "))
}
/// All places that one step can lead to.
fn go(p: Place, s: Step) -> Option<Vec<Place>> {
    let me = Place { first: false, up: 0, down: 0, last: false };
    let own = p.up == 0 && p.down == 0;
    Some(match s {
        // The parents of somebody who married in are no relation that has a name
        Up if p.last => return None,
        Up if p.down == 0 => vec![Place { up: p.up + 1, ..p }],
        // The parents of an uncle are my grandparents, both of them
        Up if p.down == 1 && p.up > 0 => vec![Place { down: 0, ..p }],
        Up if p.up == 0 && p.down == 1 => vec![Place { down: 0, ..p }, Place { first: !p.first, up: 0, down: 0, last: false }],
        Up => vec![Place { down: p.down - 1, ..p }, Place { down: p.down - 1, last: true, ..p }],
        // Children of a couple are taken for children of both
        Down if own => vec![Place { down: 1, ..me }],
        Down if p.down == 0 => vec![Place { up: p.up - 1, ..p }, Place { down: 1, ..p }],
        Down => vec![Place { down: p.down + 1, last: false, ..p }],
        Beside if p.last => return None,
        Beside if p.down == 0 => vec![Place { up: p.up + 1, down: 1, ..p }],
        Beside if p.up == 1 && p.down == 1 => vec![Place { up: 0, down: 0, ..p }, p],
        Beside => vec![p],
        Married if own => vec![Place { first: !p.first, ..p }],
        Married if p.down == 0 => vec![p],
        Married => vec![Place { last: !p.last, ..p }],
    })
}
fn places(e: &Expr) -> Option<(char, Vec<Place>)> {
    let mut at = vec![Place { first: false, up: 0, down: 0, last: false }];
    let mut sex = ' ';
    for w in e.args() {
        let (s, ways) = word(w.as_str()?)?;
        sex = s;
        let mut to = vec![];
        for p in &at {
            for way in &ways {
                let mut v = vec![*p];
                for s in way {
                    v = v.into_iter().filter_map(|p| go(p, *s)).flatten().collect();
                }
                // A brother-in-law is not somebody who would have been called by a nearer word
                v.into_iter().for_each(|p| if !to.contains(&p) { to.push(p) });
            }
        }
        at = to;
    }
    Some((sex, at))
}
fn by(sex: char, f: &str, m: &str, n: &str) -> String {
    match sex { 'f' => f, 'm' => m, _ => n }.into()
}
fn times(n: u32) -> String {
    match n { 1 => "once".into(), 2 => "twice".into(), 3 => "three times".into(), n => format!("{n} times") }
}
fn nth(n: u32) -> String {
    const N: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    N.get(n as usize - 1).map_or_else(|| format!("{n}th"), |w| w.to_string())
}
fn greats(n: u32) -> String {
    "great-".repeat(n as usize)
}
/// The usual word for somebody of the same blood.
fn blood(up: u32, down: u32, sex: char) -> String {
    match (up, down) {
        (0, 0) => "you yourself".into(),
        (1, 0) => by(sex, "mother", "father", "parent"),
        (u, 0) => greats(u - 2) + &by(sex, "grandmother", "grandfather", "grandparent"),
        (0, 1) => by(sex, "daughter", "son", "child"),
        (0, d) => greats(d - 2) + &by(sex, "granddaughter", "grandson", "grandchild"),
        (1, 1) => by(sex, "sister", "brother", "brother or sister"),
        (u, 1) => greats(u - 2) + &by(sex, "aunt", "uncle", "aunt or uncle"),
        (1, d) => greats(d - 2) + &by(sex, "niece", "nephew", "nephew or niece"),
        (u, d) => { let (n, r) = (u.min(d) - 1, u.abs_diff(d)); format!("{} cousin{}", nth(n), if r > 0 { format!(" {} removed", times(r)) } else { String::new() }) }
    }
}
fn called(p: Place, sex: char) -> Option<String> {
    let law = |f: &str, m: &str, n: &str| Some(by(sex, f, m, n));
    let plain = |t: String| Some(format!("{t} by marriage"));
    match (p.first, p.up, p.down, p.last) {
        (false, u, d, false) => Some(blood(u, d, sex)),
        (true, 0, 0, _) => law("wife", "husband", "husband or wife"),
        (true, 1, 0, false) => law("mother-in-law", "father-in-law", "parent-in-law"),
        (true, u, 0, false) => Some(format!("{} of your husband or wife", blood(u, 0, sex))),
        (true, 1, 1, _) | (false, 1, 1, true) => law("sister-in-law", "brother-in-law", "brother-in-law or sister-in-law"),
        (false, 0, 1, true) => law("daughter-in-law", "son-in-law", "son-in-law or daughter-in-law"),
        (false, 0, d, true) => Some(format!("{} of your {}", by(sex, "wife", "husband", "husband or wife"), blood(0, d, ' '))),
        (true, u, d, false) | (false, u, d, true) if u > 0 && d > 0 => plain(blood(u, d, sex)),
        _ => None,
    }
}
const NONE: &str = "There is no usual word for this relation. Take it in two parts, such as my wife's cousin";
pub fn relation(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5000)?;
    let Some((sex, at)) = places(&a[0]) else { return cx.refuse(No::Input, "Say it as in my mother's brother's son") };
    let mut names: Vec<String> = vec![];
    for p in &at {
        // My son's mother is not my husband, but whether she is I myself nobody can tell from here
        if let Some(n) = called(*p, sex) {
            if !names.contains(&n) {
                names.push(n);
            }
        }
    }
    if names.is_empty() {
        return cx.refuse(No::Undefined, NONE);
    }
    if names.len() > 3 {
        return cx.refuse(No::Undefined, say!("That can be several people: {names}", names = names.join(", ")));
    }
    if at.iter().any(|p| p.up > 2 && p.down == 1 && !p.last || p.up == 1 && p.down > 2) {
        cx.note("Many say grandaunt and grandnephew instead of great-aunt and great-nephew");
    }
    if names.len() > 1 {
        cx.note("The words fit more than one person, so all of them are named");
    }
    if at.iter().any(|p| p.last || p.first && p.down > 0 && p.up > 0) {
        cx.note("In everyday speech the words \"by marriage\" are often left out");
    }
    cx.note("Taken without half-brothers and half-sisters, stepparents and second marriages");
    Ok(Out::Done(Expr::str(names.join(", or "))))
}
/// What I am to that person: the same way backwards.
pub fn back(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5000)?;
    let Some((_, at)) = places(&a[0]) else { return cx.refuse(No::Input, "Say it as in my mother's brother's son") };
    let mut names: Vec<String> = vec![];
    for p in at {
        let n = match p {
            Place { first: true, up: 0, down: 0, .. } => Some("husband or wife".to_string()),
            Place { first: true, last: true, up: 1, down: 1 } => Some("brother-in-law or sister-in-law".into()),
            // Whoever is first on the one way is last on the other
            Place { first, up, down, last } => called(Place { first: last, up: down, down: up, last: first }, ' '),
        };
        names.extend(n.filter(|n| !names.contains(n)));
    }
    if names.is_empty() || names.len() > 3 {
        return cx.refuse(No::Undefined, NONE);
    }
    cx.note("Taken without half-brothers and half-sisters, stepparents and second marriages");
    Ok(Out::Done(Expr::str(names.join(", or "))))
}
/// How much of the changing part of the genes two people have from the same ancestors, on average.
pub fn genes(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5000)?;
    let one = places(&a[0]).filter(|p| p.1.len() == 1).map(|p| p.1[0]);
    let Some(p) = one else { return cx.refuse(No::Undefined, "These words fit more than one person. Name the relation with one word, such as uncle or second cousin") };
    if p.first || p.last {
        cx.note("Somebody who is related by marriage is as a rule not related by blood");
        return Ok(Out::Done(Expr::from(0)));
    }
    let n = if p.up > 0 && p.down > 0 { p.up + p.down - 1 } else { p.up + p.down };
    if n > 40 {
        return cx.refuse(No::Unsupported, "That is too far back for a number that means anything");
    }
    cx.note(if p.down == 0 && p.up == 1 || p.up == 0 && p.down < 2 { "A child has half of its genes from each parent" } else { "This is an average. Which genes are passed on is chance, so two real people can have more or less in common, and distant cousins often nothing at all" });
    Ok(Out::Done(Expr::frac(1, 1 << n)))
}
/// `great-grandparents`: how many there are.
pub fn ancestors(cx: &mut Cx, a: &[Expr]) -> R {
    match places(&a[0]).as_ref().map(|p| (p.0, &p.1[..])) {
        Some((sex, [Place { first: false, up: u @ 1.., down: 0, last: false }])) => {
            cx.note(if *u > 5 { "So many places the family tree has there. The further back, the more often the same person stands in several of them" } else { "Everybody has two parents, and each of them has two" });
            Ok(Out::Done(Expr::from(1i64 << (u - (sex != ' ') as u32))))
        }
        _ => cx.refuse(No::Input, "Only the number of parents, grandparents and so on is the same for everybody"),
    }
}
pub fn generation(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_i64().filter(|n| (1..=60).contains(n)) {
        Some(n) => { cx.note("So many places the family tree has there. The further back, the more often the same person stands in several of them"); Ok(Out::Done(Expr::from(1i64 << n))) }
        None => cx.refuse(No::Input, "The number of generations has to be from 1 to 60"),
    }
}

// ---------- what a word means ----------
/// `second cousin once removed`, `great-aunt`
pub fn read_kin(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase().replace(" in law", "-in-law").replace("great ", "great-");
    let t = t.strip_prefix("a ").or(t.strip_prefix("an ")).unwrap_or(&t);
    let e = Expr::str(t);
    is_kin(&e).then_some(e)
}
pub fn is_kin(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| kin(t).is_some())
}
/// Generations up and down for a word; for somebody by marriage a sentence.
fn kin(t: &str) -> Option<Result<(u32, u32, char), &'static str>> {
    let cousin = |t: &str| {
        let (n, r) = match t.split_once(" cousin") { Some((n, r)) => (n, r.trim()), None if t.starts_with("cousin") => ("first", t[6..].trim()), None => return None };
        let n = (1..=10).find(|k| nth(*k) == n)?;
        let r = if r.is_empty() { 0 } else { (1..=9).find(|k| r == format!("{} removed", times(*k)) || r == format!("{k} times removed"))? };
        Some((n, r))
    };
    if let Some((n, r)) = cousin(t) {
        return Some(Ok((n + 1, n + 1 + r, ' ')));
    }
    match t {
        "mother-in-law" => Some(Err("the mother of your husband or wife")),
        "father-in-law" => Some(Err("the father of your husband or wife")),
        "sister-in-law" => Some(Err("the sister of your husband or wife, or the wife of your brother")),
        "brother-in-law" => Some(Err("the brother of your husband or wife, or the husband of your sister")),
        "son-in-law" => Some(Err("the husband of your daughter")),
        "daughter-in-law" => Some(Err("the wife of your son")),
        "half-sister" | "half sister" => Some(Err("a sister with whom you share one parent and not both")),
        "half-brother" | "half brother" => Some(Err("a brother with whom you share one parent and not both")),
        "stepsister" => Some(Err("the daughter of a stepparent. She has neither of your parents")),
        "stepbrother" => Some(Err("the son of a stepparent. He has neither of your parents")),
        "stepmother" => Some(Err("a wife of your father who is not your mother")),
        "stepfather" => Some(Err("a husband of your mother who is not your father")),
        _ => {
            let (sex, ways) = word(t)?;
            let [w] = &ways[..] else { return None };
            let mut p = vec![Place { first: false, up: 0, down: 0, last: false }];
            for s in w { p = go(p[0], *s)?; if p.len() > 1 { return None } }
            (!p[0].first && !p[0].last && p[0].up + p[0].down > 1).then_some(Ok((p[0].up, p[0].down, sex)))
        }
    }
}
pub fn meaning(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let s = match kin(t) {
        None => return cx.refuse(No::Input, "This word for a relative is not known here"),
        Some(Err(s)) => s.to_string(),
        Some(Ok((1, 1, sex))) => by(sex, "a daughter of your parents", "a son of your parents", "a child of your parents"),
        Some(Ok((u, 0, sex))) => format!("the {} of your {}", by(sex, "mother", "father", "mother or father"), blood(u - 1, 0, ' ')),
        Some(Ok((0, d, sex))) => format!("a {} of your {}", by(sex, "daughter", "son", "child"), blood(0, d - 1, ' ')),
        Some(Ok((u, 1, sex))) => format!("a {} of your {}", by(sex, "sister", "brother", "brother or sister"), blood(u - 1, 0, ' ')),
        Some(Ok((1, d, sex))) => format!("a {} of your {}", by(sex, "daughter", "son", "child"), blood(1, d - 1, ' ')),
        Some(Ok((u, d, _))) if u == d => {
            cx.note(say!("You both are {n} generations below them. How often \"removed\" stands behind it says how many generations apart two people are", n = u as i64));
            format!("a child of a {} of one of your parents. The nearest ancestors that you share are {}", if u == 2 { "brother or sister".into() } else { blood(u - 1, d - 1, ' ') }, plural(u))
        }
        Some(Ok((u, d, _))) => {
            let (n, r) = (u.min(d), u.abs_diff(d));
            cx.note(say!("\"Removed\" counts the generations between you, here {r}", r = r as i64));
            let full = blood(n, n, ' ');
            if r == 1 { format!("a child of your {full}, or a {full} of one of your parents") } else { format!("a {} of your {full}, or a {full} of one of your {}s", blood(0, r, ' '), blood(r, 0, ' ')) }
        }
    };
    Ok(Out::Done(Expr::str(s)))
}
fn plural(u: u32) -> String {
    blood(u, 0, ' ') + "s"
}
/// `first`, `2nd`, and `once`, `twice`, `3 times`
pub fn degree(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let digits = t.trim_end_matches(char::is_alphabetic);
    (1..=10).find(|k| nth(*k) == t || digits.len() < t.len() && digits.parse() == Ok(*k)).map(|k| Expr::from(k as i64))
}
pub fn removals(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    (1..=9).find(|k| times(*k) == t || format!("{k} times") == t).map(|k| Expr::from(k as i64))
}
pub fn is_degree(e: &Expr) -> bool {
    e.as_i64().is_some_and(|k| (1..=10).contains(&k))
}
pub fn is_times(e: &Expr) -> bool {
    e.as_i64().is_some_and(|k| (0..=9).contains(&k))
}
pub fn cousin(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, r) = (a[0].as_i64().unwrap_or(1) as u32, a[1].as_i64().unwrap_or(0) as u32);
    let t = if r == 0 { format!("{} cousin", nth(n)) } else { format!("{} cousin {} removed", nth(n), times(r)) };
    meaning(cx, &[Expr::str(t)])
}
pub fn said_degree(e: &Expr) -> String {
    nth(e.as_i64().unwrap_or(1) as u32)
}
pub fn said_times(e: &Expr) -> String {
    times(e.as_i64().unwrap_or(1) as u32)
}
