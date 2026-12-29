//! Things that come and go: "Tim has 45 marbles. He gives 12 to Lea and loses 5. How many does he have left?" Every clause has one
//! number and one verb that adds or takes away, and all of them count the same thing. A clause that says anything else is not
//! read, and then nothing is answered.
use crate::story::{digits, sentences, singular};
use crate::teller::Said;
use quod_num::Rat;

const START: &str = "has had have holds held contains contained are were is was carries made baked bought picked collected";
const GAIN: &str = "gets|got|get|receives|received|finds|found|buys|bought|buy|find|wins|won|win|collects|collected|picks|picked|adds|added|add|earns|earned|earn|get on|gets on|got on|come|came|come in|came in|arrive|arrived|join|joined|enter|entered|land|landed|hop on|climb in|is given|was given|are added|were added|saves|saved|makes|made|bakes|baked";
const LOSE: &str = "gives|gave|give|gives away|gave away|give away|loses|lost|lose|eats|ate|eat|sells|sold|sell|uses|used|use|spends|spent|spend|breaks|broke|break|throws away|threw away|donates|donated|leave|left|get off|gets off|got off|get out|got out|fly away|flew away|fall off|fell off|fall|fell|die|died|run away|ran away|swim away|swam away|go home|went home|are broken|were broken|broken|are eaten|were eaten|are sold|were sold|are lost|were lost|are gone|are rotten|were rotten|are taken|were taken|are used|were used|pops|popped|burst";
/// Any of these says more than one number that comes or goes
const TURNS: &str = "not no never each every per times than less fewer only except without twice all none both if when until about percent % how what which another's half or as to-each";
/// People who are counted as boys and girls, men and women, adults and children: who is not one is the other
const HALVES: [[&str; 2]; 3] = [["boy", "girl"], ["man", "woman"], ["adult", "child"]];
const PEOPLE: &str = "child kid student pupil person people passenger guest player member visitor teacher";
const COINS: &str = "euro dollar pound cent";

fn is(list: &str, w: &str) -> bool {
    list.split(' ').any(|x| x == w)
}
fn plain(w: &[&str]) -> bool {
    w.iter().all(|x| x.chars().all(|c| c.is_alphabetic() || c == '-' || c == '\'') && !is(TURNS, x))
}
fn one(w: &str) -> &str {
    match w { "men" => "man", "women" => "woman", "mice" => "mouse", "fish" => "fish", w => singular(w) }
}
fn number(w: &str) -> Option<Rat> {
    let w = w.trim_start_matches(['$', '€', '£']);
    w.starts_with(|c: char| c.is_ascii_digit()).then(|| match w.split_once('/') { Some((a, b)) => Rat::parse(b).filter(|b| *b != Rat::from(0)).and_then(|b| Some(Rat::parse(a)? / b)), None => Rat::parse(w) })?
}
/// The verb at the beginning of these words, whether it takes away, and what follows
fn verb<'a, 'b>(w: &'b [&'a str]) -> Option<(bool, &'b [&'a str])> {
    [(GAIN, false), (LOSE, true)].iter().flat_map(|(l, t)| l.split('|').map(move |v| (v, *t))).filter(|(v, _)| { let n = v.split(' ').count(); w.len() >= n && w[..n].join(" ") == *v }).max_by_key(|(v, _)| v.len()).map(|(v, t)| (t, &w[v.split(' ').count()..]))
}
struct Pile {
    whose: Vec<String>,
    thing: String,
    now: Rat,
    /// How it is written: 45 - 12 - 5
    sum: String,
    /// The way the last verb went
    way: Option<bool>,
    /// "He" or "she", once it was said
    stands: Option<String>,
    /// A part with a name of its own: 8 boys
    part: Option<(String, Rat)>,
    /// What this part does: "have" a pet
    does: Option<String>,
    moved: bool,
}
impl Pile {
    fn begin(c: &[&str]) -> Option<Pile> {
        let c = if matches!(c.first(), Some(&"if" | &"suppose")) { &c[1..] } else { c };
        let k = c.iter().position(|w| number(w).is_some())?;
        let (before, after) = (&c[..k], &c[k + 1..]);
        let (last, whose) = before.split_last()?;
        if !is(START, last) || whose.is_empty() || whose.len() > if matches!(whose[0], "in" | "on" | "at") { 6 } else { 4 } || !plain(whose) { return None }
        let (n, first) = (number(c[k])?, after.first().copied());
        let coin = [('$', "dollar"), ('€', "euro"), ('£', "pound")].iter().find(|x| c[k].starts_with(x.0)).map(|x| x.1);
        if n <= Rat::from(0) { return None }
        // "3 boxes with 12 eggs each"
        if let Some(j) = after.iter().position(|w| number(w).is_some()) {
            let [_, "with" | "of" | "with-each", m, thing, tail @ ..] = after else { return None };
            if j != 2 || !plain(&after[..1]) || !plain(&[thing]) || !matches!(tail, ["each"] | ["in", "each"] | []) { return None }
            let m = number(m)?;
            return Some(Pile { whose: whose.iter().map(|x| x.to_string()).collect(), thing: one(thing).into(), now: n * m, sum: format!("{}*{}", c[k], after[2]), way: None, stands: None, part: None, does: None, moved: true });
        }
        let (thing, place) = match coin { Some(m) => (m, after), None => (first?, &after[1..]) };
        // "24 kids in a class", but not "24 red marbles", because marbles of another colour may follow
        if !plain(&[thing]) || !place.is_empty() && !matches!(place[0], "in" | "on" | "at" | "for" | "from" | "with") || place.len() > 4 || !plain(place) || place.contains(&"with") { return None }
        let whose = whose.iter().chain(place).filter(|w| !matches!(**w, "there" | "with" | "in" | "on" | "at" | "for" | "from")).map(|x| x.to_string()).collect();
        Some(Pile { whose, thing: one(thing).into(), now: n, sum: c[k].trim_start_matches(['$', '€', '£']).into(), way: None, stands: None, part: None, does: None, moved: false })
    }
    fn own(&mut self, w: &[&str]) -> bool {
        // "On the next stop", "then", "in the evening he"
        let w = match w { ["then" | "later" | "now" | "afterwards", r @ ..] => r, w => w };
        let mut w = w.to_vec();
        if matches!(w.first(), Some(&"at" | &"on" | &"in" | &"after")) {
            if let Some(k) = w.iter().position(|x| matches!(*x, "he" | "she" | "it" | "they" | "i" | "we")) {
                if k > 4 || !plain(&w[..k]) { return false }
                w.drain(..k);
            } else if w.len() < 5 && plain(&w) { return true }
        }
        match w[..] {
            [] => true,
            [p @ ("he" | "she" | "it" | "they" | "i" | "we")] => *self.stands.get_or_insert(p.into()) == *p,
            _ => w.iter().all(|x| matches!(*x, "the" | "a" | "an" | "my") || self.whose.iter().any(|o| o == x)) && w.iter().any(|x| self.whose.iter().any(|o| o == x && !matches!(&**o, "the" | "a" | "an" | "my"))),
        }
    }
    /// What stands behind the number up to the verb or the tail: "of them", "more", "marbles"
    fn same<'a, 'b>(&self, mut w: &'b [&'a str]) -> &'b [&'a str] {
        loop {
            w = match w {
                ["more" | "other" | "whole", r @ ..] => r,
                ["of", "them" | "it" | "these" | "those", r @ ..] => r,
                ["of", "the" | "his" | "her" | "their" | "my" | "its", x, r @ ..] if self.is_thing(x) => r,
                [x, r @ ..] if self.is_thing(x) => r,
                _ => return w,
            }
        }
    }
    fn is_thing(&self, w: &str) -> bool {
        one(w) == self.thing || is(COINS, &self.thing) && w == "money" || is(PEOPLE, &self.thing) && is(PEOPLE, one(w))
    }
    fn tail(w: &[&str]) -> bool {
        w.is_empty() || w.len() < 6 && plain(w) && matches!(w[0], "to" | "from" | "for" | "at" | "on" | "in" | "during" | "away" | "off" | "back" | "today" | "yesterday")
    }
    fn hear(&mut self, c: &[&str]) -> Option<()> {
        let at: Vec<usize> = (0..c.len()).filter(|k| number(c[*k]).is_some()).collect();
        let [k] = at[..] else { return None };
        let (before, after, n) = (&c[..k], &c[k + 1..], number(c[k])?);
        let share = c[k].contains('/');
        // A third of them is a part of what is there now, and "1/2" alone would be half a thing
        if share && !matches!(after, ["of", ..]) && !after.first().is_some_and(|w| matches!(*w, "are" | "is")) { return None }
        let coin = [('$', "dollar"), ('€', "euro"), ('£', "pound")].iter().find(|x| c[k].starts_with(x.0));
        if coin.is_some_and(|x| x.1 != self.thing) { return None }
        // "He bought a book for 8 euros" takes the money, not the book
        if let (true, Some(j)) = (is(COINS, &self.thing) && self.part.is_none(), before.iter().position(|w| matches!(*w, "buys" | "bought" | "buy" | "pays" | "paid"))) {
            let (whose, what) = (before[..j].to_vec(), &before[j + 1..]);
            let said = what.is_empty() || what.len() < 5 && plain(&what[..what.len() - 1]) && what.last() == Some(&"for");
            if !said || !self.own(&whose) || !Self::tail(self.same(after)) || share { return None }
            self.now = self.now.clone() - n;
            if self.now < Rat::from(0) { return None }
            self.sum = format!("{} - {}", self.sum, c[k].trim_start_matches(['$', '€', '£']));
            (self.way, self.moved) = (Some(true), true);
            return Some(());
        }
        let rest = self.same(after);
        let loses = if let Some((j, takes, r)) = (0..before.len()).find_map(|j| verb(&before[j..]).map(|(t, r)| (j, t, r))) {
            let mut whose = before[..j].to_vec();
            if whose.last() == Some(&"and") { whose.pop(); }
            let given = matches!(before.get(j), Some(&"gives" | &"gave" | &"give"));
            let to = match r { [] => false, ["him" | "her" | "me" | "us" | "them"] if given => true, _ => return None };
            let mine = self.own(&whose);
            // "Tom gives her 5": she has the pile, and he who gives her more then is Tom
            if let (true, false, [p @ ("him" | "her" | "me" | "us" | "them")]) = (given, mine, r) {
                let p = match *p { "him" => "he", "her" => "she", "me" => "i", "us" => "we", _ => "they" };
                if self.stands.get_or_insert(p.into()) != p { return None }
            }
            // "Lea gives him 5" adds, "he gives her 5" takes away
            let takes = if mine { takes } else if to && plain(&whose) && whose.len() < 4 { false } else { return None };
            Self::tail(rest).then_some(takes)?
        } else if let Some((takes, _)) = verb(rest).filter(|(_, r)| Self::tail(r)) {
            if !before.is_empty() && !self.own(before) { return None }
            takes
        } else if let (true, ["are" | "is", kind]) = (before.is_empty(), rest) {
            // "One third are boys"
            if self.part.is_some() || self.moved || !plain(&[kind]) { return None }
            let m = if share { self.now.clone() * n } else { n };
            if m > self.now { return None }
            self.part = Some((one(kind).into(), m));
            return Some(());
        } else if let (true, [v @ ("have" | "like" | "play" | "wear" | "own" | "speak" | "take" | "learn" | "drink" | "eat"), what @ ..]) = (before.is_empty(), rest) {
            // "40/100 of them have a pet"
            let what: Vec<&str> = what.iter().copied().filter(|w| !matches!(*w, "a" | "an" | "the")).collect();
            if self.part.is_some() || self.moved || what.is_empty() || what.len() > 2 || !plain(&what) { return None }
            let m = if share { self.now.clone() * n } else { n };
            if m > self.now { return None }
            (self.part, self.does) = (Some((what.iter().map(|w| one(w)).collect::<Vec<_>>().join(" "), m)), Some(v.to_string()));
            return Some(());
        } else if before.is_empty() && Self::tail(rest) {
            // "It sold 20 in the morning and 15 in the afternoon"
            self.way?
        } else { return None };
        if self.part.is_some() { return None }
        // "8 get off and half of them get back on": half of those who went, and not of those who stayed
        if share && !loses && self.way == Some(true) { return None }
        let (m, said) = if share { (self.now.clone() * n, format!("({})*({})", c[k], self.sum)) } else { (n, c[k].trim_start_matches(['$', '€', '£']).to_string()) };
        self.now = if loses { self.now.clone() - m } else { self.now.clone() + m };
        if self.now < Rat::from(0) || !self.now.is_int() && !is(COINS, &self.thing) { return None }
        self.sum = format!("{} {} {said}", self.sum, if loses { "-" } else { "+" });
        (self.way, self.moved) = (Some(loses), true);
        Some(())
    }
    fn asked(&self, q: &[&str]) -> Option<String> {
        let ["how", "many" | "much", w @ ..] = q else { return None };
        let own = |x: &str| matches!(x, "are" | "is" | "there" | "does" | "do" | "has" | "have" | "he" | "she" | "it" | "they" | "i" | "we" | "left" | "now" | "remain" | "remains" | "still" | "on" | "in" | "the" | "at" | "end" | "over" | "altogether" | "total" | "of" | "them" | "money" | "a" | "my" | "his" | "her" | "will" | "be") || self.is_thing(x) || self.whose.iter().any(|o| o == x);
        if self.stands.as_ref().is_some_and(|p| w.iter().any(|x| matches!(*x, "he" | "she") && x != p)) { return None }
        if let Some((kind, m)) = &self.part {
            let other = HALVES.iter().find(|h| h.contains(&&**kind)).filter(|_| is(PEOPLE, &self.thing)).map(|h| if h[0] == kind { h[1] } else { h[0] });
            let of = |x: &str| if one(x) == kind { Some(m.to_string()) } else { (Some(one(x)) == other).then(|| format!("{} - {m}", self.sum)) };
            // "How many have no pet", "how many do not play football"
            if let Some(v) = &self.does {
                let not = w.iter().any(|x| matches!(*x, "no" | "not" | "don't"));
                let (what, rest): (Vec<&str>, Vec<&str>) = w.iter().copied().partition(|x| kind.split(' ').any(|k| k == one(x)));
                let fine = what.len() == kind.split(' ').count() && rest.iter().all(|x| x == v || matches!(*x, "no" | "not" | "don't") || own(x));
                return fine.then(|| if not { format!("{} - {m}", self.sum) } else { m.to_string() });
            }
            if w.contains(&"not") { return None }
            let v: Vec<String> = w.iter().filter_map(|x| of(x)).collect();
            return match &v[..] { [x] if w.iter().all(|y| own(y) || of(y).is_some()) => Some(x.clone()), _ => None };
        }
        // Without a change there is nothing to work out
        let good = |x: &str| matches!(x, "good" | "free" | "empty" | "whole") && self.way == Some(true);
        (self.moved && w.iter().all(|x| own(x) || good(x))).then(|| self.sum.clone())
    }
}
pub fn read(t: &str) -> Option<Said> {
    if t.len() > 500 || t.contains(['=', '[', '{']) { return None }
    let t = digits(&t.to_lowercase().replace(':', " "));
    let t = ["of them", "of the", "are", "is", "have", "like", "play", "wear", "own", "speak", "take", "learn", "drink", "eat"].iter().fold(t.replace(" percent", "%"), |t, v| t.replace(&format!("% {v}"), &format!("/100 {v}")));
    let t = [("one third", "1/3"), ("a third", "1/3"), ("one half", "1/2"), ("half", "1/2"), ("one quarter", "1/4"), ("a quarter", "1/4"), ("one fifth", "1/5"), ("a fifth", "1/5"), ("2 thirds", "2/3"), ("3 quarters", "3/4")].iter().fold(t, |t, (a, b)| t.replace(a, b));
    // "Of 80 passengers 3/5 are women"
    let t = match ["in a group of ", "in a class of ", "in a team of ", "of "].iter().find_map(|h| t.strip_prefix(h)).and_then(|r| { let mut w = r.splitn(3, ' '); Some((w.next()?, w.next()?.trim_end_matches(','), w.next()?)) }) {
        Some((n, what, r)) if n.bytes().all(|b| b.is_ascii_digit()) && r.starts_with(|c: char| c.is_ascii_digit()) => format!("there are {n} {what}. {}", r.replacen(" are", " of them are", 1).replacen(" have ", " of them have ", 1).replacen(" wear ", " of them wear ", 1).replacen(" play ", " of them play ", 1)),
        _ => t,
    };
    let (told, asked) = sentences(&t)?;
    let [q] = &asked[..] else { return None };
    let mut pile: Option<Pile> = None;
    for s in &told {
        for c in s.replace(", and ", ", ").replace(" and then ", ", ").replace(" and ", ", ").replace(" but ", ", ").replace(" then ", ", ").split(", ").map(str::trim).filter(|c| !c.is_empty()) {
            let w: Vec<&str> = c.split_whitespace().map(|w| w.trim_matches(',')).filter(|w| !w.is_empty()).collect();
            match &mut pile { None => pile = Some(Pile::begin(&w)?), Some(p) => p.hear(&w)? }
        }
    }
    let q: Vec<&str> = q.split_whitespace().map(|w| w.trim_matches([',', '?', '.'])).collect();
    let pile = pile?;
    let note = if pile.part.is_some() { "One part of the whole, and the rest" } else if pile.way.is_some() { "What comes is added, and what goes is taken away" } else { "The same number in each" };
    Some((pile.asked(&q)?, Some(note.into())))
}
/// What to say of a story that nobody understood, with the words of it that no reader knows if there are any
pub fn unread(t: &str) -> Option<String> {
    let (told, asked) = sentences(t)?;
    let low = digits(&t.to_lowercase());
    let numbers = low.split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).count();
    let words = told.iter().chain(&asked).map(|s| s.split(' ').count()).sum::<usize>();
    let many = |s: &String| { let s = s.to_lowercase(); ["how many ", "how much ", "how long ", "how far ", "how old "].iter().any(|h| s.starts_with(h)) };
    // One number may be all that the digits show: "They bury half"
    let odd = crate::tally::strange(t);
    // With its unknown verb even a short story is one: "Pirates bury 60 coins. How many are left?"
    let short = !odd.is_empty() && numbers == 1 && words > 6 && told[0].split(' ').count() > 2 && asked.iter().any(many);
    if !short && !(numbers > 1 || numbers == 1 && told.len() > 1 && asked.iter().any(many)) || !short && words < 10 || told[0].split(' ').count() < 3 || t.contains(['[', '{', '=', '\n']) { return None }
    let odd = match &odd[..] {
        [] => String::new(),
        v => format!(": {} {} not understood", v.iter().take(3).map(|w| format!("“{w}”")).collect::<Vec<_>>().join(", "), if v.len() == 1 { "was" } else { "were" }),
    };
    Some(format!("This story was not understood as a whole{odd}{} What helps are short sentences that each say one thing, and one question at the end, as in \"Tim has 45 marbles. He gives 12 to Lea. How many does he have left?\". The calculation itself can be asked too: \"45 - 12\".", if odd.is_empty() { ", and nothing was worked out from a part of it." } else { ". Nothing was worked out from the rest." }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_comes_and_goes() {
        for (q, a) in [
            ("A bus has 32 passengers. 8 get off and 5 get on. How many are on the bus now?", "32 - 8 + 5"),
            ("Tim has 45 marbles. He gives 12 to Lea and loses 5. How many marbles does he have left?", "45 - 12 - 5"),
            ("i have 3 boxes with 12 eggs each and 5 are broken how many good eggs", "3*12 - 5"),
            ("There are 24 kids in a class. One third are boys. How many girls are there?", "24 - 8"),
            ("There are 24 kids in a class. 10 are boys. How many boys are there?", "10"),
            ("A shop had 50 apples. It sold 20 in the morning and 15 in the afternoon. How many are left?", "50 - 20 - 15"),
            ("Mia has 20 euros. She spends 6.50 and gets 4. How much money does she have now?", "20 - 6.50 + 4"),
            ("There are 12 birds on a tree. Half of them fly away. How many birds are left on the tree?", "12 - (1/2)*(12)"),
            ("Tom had 20 euros and bought a book for 8 euros. How much does he have left?", "20 - 8"), ("A cinema has 15 rows of 20 seats. 187 seats are taken. How many are free?", "15*20 - 187"), ("In a parking lot there are 45 cars. 12 leave and 7 arrive. How many cars are there now?", "45 - 12 + 7"), ("Ann had 10 sweets. Ben gave her 4. How many sweets does she have now?", "10 + 4"),
        ] {
            assert_eq!(read(q).map(|x| x.0).as_deref(), Some(a), "{q}");
        }
    }
    /// Another thing, another person, a word that turns the meaning, or a question about something else
    #[test]
    fn not_these() {
        for q in [
            "Tim has 45 marbles. He gives 12 to Lea. How many does Lea have?", "Tim has 45 marbles. He loses 5 pencils. How many marbles does he have left?", "Tim has 45 marbles. He gives 2 to each friend. How many does he have left?", "Tim has 45 marbles. He does not lose 5. How many does he have left?",
            "Tim has 5 red marbles and 3 blue marbles. He loses 2. How many are left?", "Tim has 45 marbles. Lea has 5. How many does Tim have?", "Tim has 45 marbles. How many does he have?", "Tim has 5 marbles. He loses 9. How many are left?", "Tim has 45 marbles. She loses 5. How many does he have left?",
            "Tim has 45 marbles. He gives away 12. How many did he give away?", "Tim has 45 marbles after he lost 5. How many did he have before?", "Tom had 20 euros and bought 2 books for 8 euros. How much does he have left?", "There are 24 kids in a class. 1/3 are ill. How many girls are there?", "Tim has 45 marbles. He loses 5 more than Lea. How many are left?", "Tom has 8 apples. Mia gives Lea 3. How many does Tom have?",
        ] {
            assert_eq!(read(q), None, "{q}");
        }
        assert!(unread("A dog runs 3 rounds of 40 m. It rests for 5 minutes. How tired is it?").is_some());
        assert!(unread("what is 5 + 5").is_none());
    }
    #[test]
    fn a_refusal_names_the_verb() {
        for (q, w) in [("Pirates have 60 coins. They bury half. How many are left?", "“bury”"), ("Pirates bury 60 coins. How many are left?", "“bury”"), ("A pirate has 90 doubloons and gambles 20 away. How many are left?", "“gambles”")] {
            assert!(unread(q).is_some_and(|m| m.contains("story") && m.contains(w)), "{q}: {:?}", unread(q));
        }
        assert_eq!(unread("The capital of France has 2 million people. What is it called?"), None);
    }
}
