//! An argument in everyday words: "If it rains, the street is wet. The street is wet. Does it rain?" Each statement in it gets a
//! letter, and whether the last one follows from the others is a question of logic alone.
use crate::teller::Said;

/// A statement without the order of its words, so that "is the street wet" is "the street is wet", and whether it is denied
type Atom = (Vec<String>, bool);
fn stem(w: &str) -> &str {
    match w { "men" => "man", "women" => "woman", "people" => "person", "mice" => "mouse", "wet" => w, _ if w.len() > 3 && !w.ends_with("ss") && !w.ends_with("us") && !w.ends_with("is") => w.strip_suffix('s').unwrap_or(w), _ => w }
}
fn atom(t: &str) -> Option<Atom> {
    let mut deny = false;
    let mut v = vec![];
    for w in t.split([' ', ',']).filter(|w| !w.is_empty()) {
        match w {
            "not" | "isn't" | "doesn't" | "don't" | "aren't" | "cannot" | "can't" | "no" => { if deny { return None } deny = true; if w == "isn't" || w == "aren't" { v.push("is".into()) } }
            "does" | "do" | "did" | "the" | "a" | "an" | "then" | "also" | "always" => {}
            // What is only sometimes so, or so for some, is another kind of logic
            "some" | "most" | "few" | "might" | "may" | "sometimes" | "often" | "usually" | "probably" | "only" | "unless" | "or" | "and" | "if" | "can" | "could" => return None,
            "are" => v.push("is".into()),
            w => v.push(stem(w).to_string()),
        }
    }
    v.sort();
    (!v.is_empty() && v.len() < 8).then_some((v, deny))
}
/// "all men are mortal" for one of them: if it is a man, it is mortal
fn general(t: &str) -> Option<(String, String, bool)> {
    let (r, deny) = ["all ", "every ", "each "].iter().find_map(|p| t.strip_prefix(p)).map(|r| (r, false)).or_else(|| t.strip_prefix("no ").map(|r| (r, true)))?;
    let (a, b) = r.split_once(" are ").or_else(|| r.split_once(" is ")).map(|(a, b)| (a, b.to_string())).or_else(|| r.split_once(" can ").map(|(a, b)| (a, format!("able to {b}")))).or_else(|| r.split_once(" have ").or_else(|| r.split_once(" has ")).map(|(a, b)| (a, format!("having {b}"))))?;
    let b = b.as_str();
    let (a, b) = (atom(a)?, atom(b)?);
    (!a.1).then(|| (a.0.join(" "), b.0.join(" "), deny != b.1))
}
pub fn read(t: &str) -> Option<Said> {
    let low = t.trim().trim_end_matches(['?', '.', '!', ' ']).to_lowercase().replace('\u{2019}', "'");
    if low.len() > 300 || low.contains(|c: char| c.is_ascii_digit() || matches!(c, '=' | '(' | '[' | '>' | '<')) || !["if ", "all ", "every ", "no "].iter().any(|w| low.starts_with(w) || low.contains(&format!(". {w}"))) { return None }
    // Of two contraries one is the other denied: dry is not wet
    let has = |x: &str| low.split(|c: char| !c.is_alphabetic()).any(|w| w == x);
    let pair = [("wet", "dry"), ("open", "closed"), ("open", "shut"), ("on", "off"), ("alive", "dead"), ("true", "false"), ("awake", "asleep"), ("guilty", "innocent"), ("possible", "impossible"), ("even", "odd"), ("present", "absent"), ("full", "empty")].into_iter().find(|(a, b)| has(a) && has(b));
    let low = pair.filter(|_| !low.contains("wet and dry")).map_or(low.clone(), |(a, b)| low.split(' ').map(|w| if w.trim_end_matches(['.', ',', ';']) == b { format!("not {a}{}", &w[b.len()..]) } else { w.to_string() }).collect::<Vec<_>>().join(" "));
    let low = [", therefore ", ", hence ", ", so ", " therefore "].iter().fold(low, |t, w| t.replace(w, ". therefore "));
    let mut v: Vec<&str> = low.split(['.', '?', ';']).map(str::trim).filter(|s| !s.is_empty()).collect();
    // "if p then q; q; therefore p" has its letters already
    if low.split([' ', ';', ',']).any(|w| matches!(w, "p" | "q")) { return None }
    // "All a are b, all b are c, are all a c"
    if v.len() == 1 { v = low.split(", ").collect() }
    if !(3..6).contains(&v.len()) { return None }
    let last = v.pop()?;
    let goal = ["therefore ", "hence ", "so ", "then ", "does it follow that ", "does this mean that ", "does that mean ", "does this mean ", "can we conclude that ", "is it true that "].iter().find_map(|p| last.strip_prefix(p)).unwrap_or(last);
    let question = t.trim().ends_with('?') || goal != last || ["is ", "does ", "are ", "do ", "did ", "can "].iter().any(|p| last.starts_with(p));
    if !question { return None }
    let mut names: Vec<(String, String)> = vec![];
    let mut letter = |key: String, said: &str| -> Option<char> {
        let k = names.iter().position(|n| n.0 == key).unwrap_or_else(|| { names.push((key, said.into())); names.len() - 1 });
        ['p', 'q', 'r', 's'].get(k).copied()
    };
    let put = |c: char, deny: bool| if deny { format!("not {c}") } else { c.to_string() };
    let mut out = vec![];
    if v.iter().any(|s| general(s).is_some()) {
        // Everybody speaks of the same one: Socrates, or any of them
        let mut who: Option<String> = None;
        let mut about = |s: &str, asks: bool| -> Option<Vec<(String, bool)>> {
            let s = s.trim().to_string();
            if let Some((a, b, d)) = general(s.strip_prefix("are ").filter(|_| asks).map_or(s.clone(), |r| { let w: Vec<&str> = r.split(' ').collect(); format!("{} are {}", w[..w.len() - 1].join(" "), w[w.len() - 1]) }).as_str()) { return Some(vec![(a, false), (b, d)]) }
            // "is socrates mortal", "socrates is a man"
            // "is a snake a mammal": two words make the name then
            let bare = ["is", "can", "does"].iter().fold(s.clone(), |t, v| ["a", "an", "the"].iter().fold(t, |t, x| if let Some(r) = t.strip_prefix(&format!("{v} {x} ")) { format!("{v} a_{r}") } else { t }));
            let s = if let Some(r) = bare.strip_prefix("is ").filter(|_| asks) { let (n, r) = r.split_once(' ')?; format!("{} is {r}", n.trim_start_matches("a_")) } else { let s = bare.as_str(); ["a ", "an ", "the "].iter().find_map(|w| s.strip_prefix(w)).unwrap_or(s).to_string() };
            let s = if let Some(r) = s.strip_prefix("can a_").or(s.strip_prefix("can ")).filter(|_| asks) { let (n, r) = r.split_once(' ')?; format!("{n} is able to {r}") } else { s.replace(" can ", " is able to ") };
            let s = if let Some(r) = s.strip_prefix("does a_").or(s.strip_prefix("does ")).filter(|_| asks) { let (n, r) = r.split_once(" have ")?; format!("{n} is having {r}") } else { s.replace(" has ", " is having ") };
            let (n, r) = s.split_once(" is ")?;
            if n.contains(' ') || who.as_ref().is_some_and(|w| w != n) { return None }
            who = Some(n.into());
            let (key, deny) = atom(r)?;
            Some(vec![(key.join(" "), deny)])
        };
        for (k, s) in v.iter().copied().chain([goal]).enumerate() {
            let one = about(s, k == v.len())?.into_iter().map(|(a, d)| Some(put(letter(a.clone(), &format!("it is {a}"))?, d))).collect::<Option<Vec<_>>>()?;
            out.push(match &one[..] { [a] => a.clone(), [a, b] => format!("if {a} then {b}"), _ => return None });
        }
    } else {
        let known: Vec<Atom> = v.iter().chain([&goal]).filter(|s| !s.starts_with("if ")).filter_map(|s| atom(s)).collect();
        for s in v.iter().copied().chain([goal]) {
            let Some(r) = s.strip_prefix("if ") else {
                let (key, deny) = atom(s)?;
                out.push(put(letter(key.join(" "), s)?, deny));
                continue;
            };
            // Without "then" and comma the place between the two is where both are statements heard elsewhere
            let (a, b) = r.split_once(" then ").or_else(|| r.split_once(", ")).or_else(|| {
                let has = |x: &str| atom(x).is_some_and(|x| known.iter().any(|k| k.0 == x.0));
                let cuts: Vec<(&str, &str)> = r.match_indices(' ').map(|(k, _)| (&r[..k], &r[k + 1..])).collect();
                cuts.iter().find(|(a, b)| has(a) && has(b)).or_else(|| cuts.iter().find(|(a, b)| has(a) && b.contains(' ') || has(b) && a.contains(' '))).copied()
            })?;
            let (a, b) = (a.trim_end_matches(','), b);
            let ((x, d), (y, e)) = (atom(a)?, atom(b)?);
            out.push(format!("if {} then {}", put(letter(x.join(" "), a)?, d), put(letter(y.join(" "), b)?, e)));
        }
    }
    let goal = out.pop()?;
    // What is concluded has to have been spoken of
    let used = |c: char| out.iter().any(|s| s.split(' ').any(|w| w == c.to_string()));
    if !(2..5).contains(&names.len()) || !goal.split(' ').filter(|w| w.len() == 1).all(|w| used(w.chars().next().unwrap_or(' '))) { return None }
    // "School is open" beside "school is closed": a statement that nothing else speaks of was not understood
    let all: Vec<&str> = out.iter().map(String::as_str).chain([goal.as_str()]).collect();
    if (0..names.len()).any(|k| { let c = ["p", "q", "r", "s"][k]; all.iter().flat_map(|s| s.split(' ')).filter(|w| *w == c).count() < 2 }) { return None }
    // "Is a bat a bird?" may be answered by its contrary
    let holds = |s: &str, v: u32| -> bool {
        let one = |t: &str| { let (no, c) = t.strip_prefix("not ").map_or((false, t), |c| (true, c)); (v >> "pqrs".find(c).unwrap_or(0) & 1 == 1) != no };
        s.strip_prefix("if ").and_then(|r| r.split_once(" then ")).map_or_else(|| one(s), |(a, b)| !one(a) || one(b))
    };
    let follows = |g: &str| (0..1u32 << names.len()).all(|v| !out.iter().all(|s| holds(s, v)) || holds(g, v));
    let other = goal.strip_prefix("not ").map_or(format!("not {goal}"), str::to_string);
    let (goal, answer) = if goal.starts_with("if ") || follows(&goal) || !follows(&other) { (goal.clone(), "") } else { (other, "What was asked is not so, because the contrary follows. ") };
    let said = names.iter().zip("pqrs".chars()).map(|(n, c)| format!("{c} is \"{}\"", n.1.trim_start_matches("does ").replace("isn't", "is").replace("doesn't ", "").replace("does not ", "").replace(" not ", " "))).collect::<Vec<_>>().join(", ");
    Some((format!("{}; therefore {goal}", out.join("; ")), Some(format!("{answer}Here {said}{}. Only the form of the argument is looked at, and not whether what it says is true", pair.map(|(a, b)| format!(", and {b} is taken as not {a}")).unwrap_or_default()))))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arguments_in_everyday_words() {
        for (q, a) in [
            ("if it rains the street is wet. the street is wet. does it rain?", "if p then q; q; therefore p"), ("if it rains the street is wet. the street is dry. did it rain?", "if p then q; not q; therefore not p"), ("If it rains, the street is wet. It rains. Is the street wet?", "if p then q; p; therefore q"),
            ("If it rains then the street is wet. The street is not wet. Therefore it does not rain.", "if p then q; not q; therefore not p"), ("All men are mortal. Socrates is a man. Is Socrates mortal?", "if p then q; p; therefore q"),
            ("if it snows school is closed. school is open. did it snow?", "if p then not q; q; therefore not p"), ("No fish are mammals. Nemo is a fish. Therefore Nemo is not a mammal", "if p then not q; p; therefore not q"), ("No reptiles are mammals. A snake is a reptile. Is a snake a mammal?", "if p then not q; p; therefore not q"), ("no birds are mammals. a bat is a mammal. is a bat a bird?", "if p then not q; q; therefore not p"), ("all birds can fly. tweety is a bird. can tweety fly?", "if p then q; p; therefore q"),
            ("all cats have tails. felix is a cat. does felix have a tail?", "if p then q; p; therefore q"), ("no fish can fly. a trout is a fish. can a trout fly?", "if p then not q; p; therefore not q"),
            ("all cats are animals. all animals are mortal. therefore all cats are mortal", "if p then q; if q then r; therefore if p then r"),
        ] {
            assert_eq!(read(q).map(|x| x.0).as_deref(), Some(a), "{q}");
        }
        for q in ["if it rains the street is wet. does it snow?", "some cats are black. tom is a cat. is tom black?", "all men are mortal. socrates is a man. is plato mortal?", "if x > 3 then x > 2. x > 3. is x > 2?", "if i save money i am rich. i am rich", "if p then q; r; therefore p"] {
            assert_eq!(read(q), None, "{q}");
        }
    }
}
