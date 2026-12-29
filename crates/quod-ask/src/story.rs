//! Word problems: a few sentences that say how numbers hang together, and a last one that asks for one of them. "Tom has 3
//! times as many stickers as Mia. Together they have 48. How many does Mia have?"
//!
//! Every sentence becomes one equation between things with names, and the equations are solved together. The page shows which
//! sentence gave which equation. A sentence that says anything more than its equation is not read, and then there is no answer.
use crate::found::*;
use crate::numbers::rational;
use crate::page::*;
use crate::words::{fits, has_word};
use crate::Brain;
use quod_engine::arith::canon;
use quod_expr::Expr;
use quod_num::Rat;

/// Words that join or turn a sentence. None is a part of a name or of what is counted.
const NOT_A_NAME: &[&str] = &[
    "and", "or", "than", "as", "times", "not", "no", "without", "more", "less", "fewer", "of", "is", "are", "was", "has", "have", "if", "each", "every", "per", "together", "altogether", "total", "both", "they", "their", "them", "he", "she", "it", "who", "which",
    "that", "but", "then", "except", "only", "left", "extra", "after", "before", "ago", "gives", "gave", "another", "all", "at", "in", "to", "from", "for", "with", "by", "on", "least", "most", "about", "half", "percent", "%", "i", "you", "we",
];
const HAS: &str = "has|have|had|is|are|was|were|weighs|weigh|costs|cost|earns|earn|earned|got|gets|get|scored|scores|collected|owns|own|sold|sells|bought|read|will-have|will-be|would-be|has-got|have-got|makes|made|eats|ate|picked|caught|runs|ran|saved|spent|paid|measures";
/// What the comparing words measure. "Tom is 4 years older" and "Tom has 4 more" have to be asked with their own word.
const MORE: &str = "older|taller|longer|heavier|wider|higher|bigger|larger|greater|more|deeper";
const LESS: &str = "younger|shorter|lighter|narrower|lower|smaller|less|fewer|cheaper";
const TOGETHER: &str = "together|altogether|in-total|in-all|between-them|combined";
const LEGS: &[(&str, i64)] = &[
    ("chicken", 2), ("hen", 2), ("duck", 2), ("goose", 2), ("bird", 2), ("rooster", 2), ("ostrich", 2), ("turkey", 2), ("people", 2), ("cow", 4), ("pig", 4), ("sheep", 4), ("goat", 4), ("horse", 4), ("rabbit", 4), ("dog", 4), ("cat", 4), ("donkey", 4), ("spider", 8),
];

#[derive(Clone, Debug, PartialEq)]
enum Ask {
    /// One of the things, so many years from now
    One(usize, i64),
    All,
    Sum,
    Largest,
    Smallest,
    Middle,
    Area,
    Perimeter,
    Diagonal,
}
#[derive(Clone, Default)]
struct Story {
    names: Vec<String>,
    /// How often each of them was spoken of. One that stands alone hangs together with nothing.
    said: Vec<usize>,
    /// Two sides of an equation, how it is written with the names, and the sentence it came from
    rules: Vec<(Expr, Expr, String, String)>,
    /// The sum of all things that are spoken of anywhere, each so many years from now
    sums: Vec<(Rat, i64, String)>,
    /// What one of each costs, or how many legs it has: the sum of the counts and of these
    each: Vec<(usize, Rat)>,
    count: Option<(Rat, String)>,
    worth: Option<(Rat, String)>,
    unit: Option<String>,
    thing: Option<String>,
    /// The currency, which no sentence may change
    money: Option<&'static str>,
    asks: Vec<Ask>,
    /// They are counted, so they are whole numbers
    counted: bool,
    /// The two sides of a rectangle
    sides: bool,
    notes: Vec<String>,
    /// The years that a sentence speaks of
    years: i64,
    /// Whom the last comparison was about
    subject: usize,
}
fn sym(k: usize) -> Expr {
    Expr::sym(&format!("x{}", k + 1))
}
fn lit(r: &Rat) -> Expr {
    Expr::rat(r.clone())
}
fn shown(r: &Rat) -> String {
    if r.is_int() || crate::numbers::finite(r) { crate::numbers::plain(r) } else { r.to_string() }
}
/// Words for numbers as digits, and "twice" as "2 times".
pub fn digits(t: &str) -> String {
    const N: [&str; 19] = ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];
    let mut out: Vec<String> = vec![];
    for w in t.split_whitespace() {
        let core = w.trim_end_matches([',', '.', '?', '!']);
        let (low, tail) = (core.to_lowercase(), &w[core.len()..]);
        let new = match low.as_str() {
            "twice" | "double" => "2 times".into(),
            "thrice" | "triple" => "3 times".into(),
            "dozen" if out.last().is_some_and(|a| a.eq_ignore_ascii_case("a")) => { out.pop(); "12".into() }
            "score" if out.last().is_some_and(|a| a.eq_ignore_ascii_case("a")) && t.to_lowercase().contains(" score of ") => { out.pop(); "20".into() }
            _ => N.iter().position(|n| *n == low).map_or(core.to_string(), |k| (k + 2).to_string()),
        };
        out.push(new + tail);
    }
    let t = format!("{} ", out.join(" ").replace('\u{2019}', "'")).replace(" am ", " is ");
    let t = t.trim_end().to_string();
    ["half as ", "a third as ", "a quarter as ", "one third as "].iter().zip(["1/2", "1/3", "1/4", "1/3"]).fold(t, |t, (a, n)| t.replace(a, &format!("{n} times as ")))
}
fn currency(t: &str) -> Option<&'static str> {
    [("$", "dollar"), ("€", "euro"), ("£", "pound")].iter().find(|(s, w)| t.contains(s) || has_word(t, &[w, &format!("{w}s")])).map(|x| x.1)
}
/// "$12", "4 years", "36 cm": the number and what stands behind it.
fn amount(t: &str) -> Option<(Rat, Vec<&str>)> {
    let mut w = t.split(' ');
    let n = w.next()?;
    let (n, money) = n.strip_prefix(['$', '€', '£']).map_or((n, false), |n| (n, true));
    let cut = n.find(|c: char| c.is_alphabetic()).unwrap_or(n.len());
    let v = rational(n[..cut].trim_end_matches('.'))?;
    let mut rest: Vec<&str> = w.collect();
    if cut < n.len() { rest.insert(0, &n[cut..]) }
    (!money || rest.is_empty()).then_some((v, rest))
}
/// Is this what somebody counts: one or two words without a meaning for the sentence?
fn plain(w: &[&str]) -> bool {
    w.len() < 4 && w.iter().all(|w| w.chars().all(|c| c.is_alphabetic() || c == '-' || c == '\'') && !NOT_A_NAME.contains(&&*w.to_lowercase()))
}
pub fn singular(w: &str) -> &str {
    if w == "children" { return "child" }
    if w == "geese" { return "goose" }
    w.strip_suffix("ies").map(|_| w).unwrap_or(w.strip_suffix('s').filter(|r| r.len() > 2 && !r.ends_with('s')).unwrap_or(w))
}

impl Story {
    /// The thing with this name: "his brother" and "the brother" are one, "adult tickets" and "adults" too.
    fn who(&mut self, t: &str) -> Option<usize> {
        let low = t.trim_end_matches([',', '.']).to_lowercase();
        let mut w: Vec<&str> = low.split(' ').filter(|w| !w.is_empty()).collect();
        while w.len() > 1 && matches!(w[0], "the" | "a" | "an" | "his" | "her" | "my" | "their" | "our" | "its") { w.remove(0); }
        while w.len() > 1 && matches!(w[w.len() - 1], "age" | "weight" | "height" | "price" | "ticket" | "tickets" | "number" | "now" | "today" | "pipe" | "tap") { w.pop(); }
        if matches!(w[..], ["i" | "me" | "myself"]) { w = vec!["you"] }
        let last = w.pop()?;
        w.push(singular(last.strip_suffix("'s").or(last.strip_suffix("s'")).unwrap_or(last)));
        if !plain(&w) && w != ["you"] || matches!(w[0], "one") && w.len() > 1 { return None }
        // Of two numbers one is the larger, and the other the smaller
        let name = match (w.join(" ").as_str(), self.pair()) {
            ("larger" | "bigger" | "greater" | "one" | "first", true) => "larger".to_string(),
            ("smaller" | "lesser" | "other" | "second", true) => "smaller".to_string(),
            (n, _) => n.to_string(),
        };
        let k = self.names.iter().position(|n| *n == name).unwrap_or_else(|| { self.names.push(name); self.said.push(0); self.names.len() - 1 });
        self.said[k] += 1;
        Some(k)
    }
    /// The two that are compared. "He" beside the name of one of two people is the other one, and "she ... him" are the two in the
    /// order of the sentence before.
    fn both(&mut self, a: &str, b: &str) -> Option<(usize, usize)> {
        let stands = |t: &str| matches!(&*t.to_lowercase(), "he" | "she" | "it" | "him" | "her");
        let (p, q) = (stands(a), stands(b));
        if !p && !q {
            let v = (self.who(a)?, self.who(b)?);
            self.subject = v.0;
            return Some(v);
        }
        let two = self.names.len();
        let v = match (p, q) {
            (true, true) => (self.subject, 1 - self.subject.min(1)),
            (true, _) => { let k = self.who(b)?; (1 - k.min(1), k) }
            _ => { let k = self.who(a)?; (k, 1 - k.min(1)) }
        };
        (two == 2 && self.names.len() == 2).then(|| {
            self.said[v.0] += 1;
            self.said[v.1] += 1;
            v
        })
    }
    /// The question with the name in place of "he" or "she", if the names leave no doubt
    fn stood(&self, q: &str) -> Option<String> {
        const MEN: &[&str] = &["son", "brother", "father", "dad", "uncle", "grandfather", "grandpa", "boy", "man", "husband", "nephew"];
        const WOMEN: &[&str] = &["daughter", "sister", "mother", "mom", "mum", "aunt", "grandmother", "grandma", "girl", "woman", "wife", "niece"];
        let (word, own, not) = if has_word(q, &["she"]) { ("she", WOMEN, MEN) } else if has_word(q, &["he"]) { ("he", MEN, WOMEN) } else { return None };
        let who: Vec<&String> = self.names.iter().filter(|n| own.contains(&&***n)).collect();
        let [one] = who[..] else { return None };
        self.names.iter().all(|n| n == one || n == "you" || not.contains(&&**n)).then(|| q.split(' ').map(|w| if w.eq_ignore_ascii_case(word) { one } else { w }).collect::<Vec<_>>().join(" "))
    }
    /// Two numbers that have no other names
    fn pair(&self) -> bool {
        self.names.first().is_some_and(|n| n == "larger")
    }
    fn number(&mut self, t: &str) -> Option<Rat> {
        let (v, w) = amount(t)?;
        if let Some(m) = currency(t) { if *self.money.get_or_insert(m) != m { return None } }
        let real = w.first().filter(|u| w.len() == 1 && quod_area::unit::unit(u).is_some());
        let years = matches!(w[..], ["years" | "year"] | ["years" | "year", "old"]);
        match real {
            _ if years => { self.unit.get_or_insert("years".into()); (self.unit.as_deref() == Some("years")).then_some(v) }
            // Metres and centimetres in one story would have to be brought together first
            Some(u) => { self.unit.get_or_insert(u.to_string()); (self.unit.as_deref() == Some(u)).then_some(v) }
            None => { let money = w.len() == 1 && matches!(w[0], "dollars" | "euros" | "pounds"); (money || self.counts(&w)).then_some(v) }
        }
    }
    /// Apples are not oranges: what is counted has to be the same everywhere.
    fn counts(&mut self, w: &[&str]) -> bool {
        let Some(last) = w.last() else { return true };
        let last = singular(last).to_lowercase();
        // "3 years younger" is no amount of its own
        !MORE.split('|').chain(LESS.split('|')).any(|m| m == last) && plain(w) && (matches!(&*last, "thing" | "item" | "ticket" | "animal" | "year" | "point") || *self.thing.get_or_insert(last.clone()) == last)
    }
    /// This thing in the years that the sentence speaks of, and how that is written
    fn at(&self, k: usize) -> (Expr, String) {
        let name = self.name(k);
        if self.years == 0 { return (sym(k), name) }
        let sign = if self.years < 0 { "−" } else { "+" };
        (Expr::call("Plus", vec![sym(k), Expr::from(self.years)]), format!("({name} {sign} {})", self.years.abs()))
    }
    fn name(&self, k: usize) -> String {
        if self.pair() { format!("the {} number", self.names[k]) } else { capital(&self.names[k]) }
    }
    fn rule(&mut self, a: (Expr, String), b: (Expr, String), from: &str) {
        self.rules.push((a.0, b.0, format!("{} = {}", a.1, b.1), from.into()));
    }
    /// One clause, by the first way of reading it that takes all of its words
    fn tell(&self, c: &str) -> Option<Story> {
        let c = c.trim().trim_end_matches([',', '.', ';']);
        let c = ["and ", "but ", "if ", "suppose ", "now "].iter().find_map(|w| c.strip_prefix(w)).unwrap_or(c);
        if c.is_empty() { return Some(self.clone()) }
        if let Some(s) = self.years_of(c).or_else(|| self.one(c)) { return Some(s) }
        // "Sarah is 4 years older than Ben and together they are 40"
        [", and ", ", but ", ", ", " and ", " but "].iter().flat_map(|j| c.match_indices(j).map(|(k, j)| (k, j.len()))).find_map(|(k, n)| self.tell(&c[..k])?.tell(&c[k + n..]))
    }
    /// "In 6 years their ages add up to 40", "5 years ago Tom was twice as old as Ann"
    fn years_of(&self, c: &str) -> Option<Story> {
        if self.years != 0 { return None }
        let of = |p: &str| fits(c, p).into_iter().find_map(|x| {
            let (n, rest) = if x[0].contains(|c: char| c.is_ascii_digit()) && x[0].split(' ').count() == 1 { (x[0], x[1]) } else { (x[1], x[0]) };
            Some((n.parse::<i64>().ok().filter(|n| *n < 200)?, rest.to_string()))
        });
        let (n, rest) = of("in # years|years' (time) *").or_else(|| of("* in # years|years' (time)")).or_else(|| of("after # years *")).or_else(|| of("# years ago (,) *").or_else(|| of("* # years ago")).map(|x| (-x.0, x.1)))?;
        let mut s = Story { years: n, ..self.clone() };
        s.unit.get_or_insert("years".into());
        let mut s = s.one(rest.trim_start_matches(", "))?;
        s.years = 0;
        Some(s)
    }
    fn one(&self, c: &str) -> Option<Story> {
        let mut found = None;
        let legs = |t: &str| { let t = t.to_lowercase(); let w = singular(&t).to_string(); LEGS.iter().find(|l| l.0 == w).map(|l| Rat::from(l.1)) };
        // The first way of filling a pattern that makes sense
        let mut all = |p: &str, f: &mut dyn FnMut(&mut Story, &[&str]) -> Option<()>| {
            if found.is_none() {
                found = fits(c, p).iter().find_map(|x| { let mut s = self.clone(); f(&mut s, x).map(|_| s) });
            }
        };
        // ---------- two numbers, and a rectangle ----------
        if self.names.is_empty() {
            for p in ["a|one number is # more|larger|greater|bigger than another|a-second|the-other|another-number|a-second-number|a-second-one", "a|one number is # less|smaller than another|a-second|the-other|another-number|a-second-number|a-second-one"] {
                all(p, &mut |s, x| { let n = rational(x[0])?; s.two(); s.apart(&n, c); Some(()) });
            }
            all("a|one number is # times another|a-second|the-other|another-number|a-second-number|a-second-one|as-large-as-another", &mut |s, x| { let n = rational(x[0]).filter(|n| *n > Rat::from(1))?; s.two(); s.times(0, n, 1, c) });
            all("(the) product of 2 consecutive (even|odd) (whole|natural|positive) numbers|integers is #", &mut |s, x| {
                let n = rational(x[0])?;
                let step = 1 + has_word(c, &["even", "odd"]) as i64;
                s.row(2, step, c);
                s.pairs("Times", " × ", &n, c);
                if step == 2 { s.notes.push(if has_word(c, &["odd"]) { "odd" } else { "even" }.into()) }
                Some(())
            });
            all("(a|the) rectangle|rectangular (*) is # times as long as (it) (is) wide", &mut |s, x| { let (w, n) = if let [w, n] = x[..] { (w, n) } else { ("", x[0]) }; s.field(w).then_some(())?; s.sides_by(rational(n)?, Rat::from(0), c); Some(()) });
            all("(the) length of a|the rectangle is # times its|the width", &mut |s, x| { s.field(""); s.sides_by(rational(x[0])?, Rat::from(0), c); Some(()) });
            all("(the) length of a|the rectangle is # longer|more|greater than its|the width", &mut |s, x| { s.field(""); let n = s.number(x[0])?; s.sides_by(Rat::from(1), n, c); Some(()) });
            all("(a|the) rectangle|rectangular (*) is # longer than (it) (is) wide", &mut |s, x| { let (w, n) = if let [w, n] = x[..] { (w, n) } else { ("", x[0]) }; s.field(w).then_some(())?; let n = s.number(n)?; s.sides_by(Rat::from(1), n, c); Some(()) });
            for p in ["(the) sum of 2 (whole|natural|positive) numbers|integers is #", "2 (whole|natural|positive) numbers|integers add-up-to|sum-to|total|have-a-sum-of|with-a-sum-of|with-sum #"] {
                all(p, &mut |s, x| { let n = rational(x[0])?; s.two(); s.pairs("Plus", " + ", &n, c); Some(()) });
            }
            for p in ["(the) product of 2 (whole|natural|positive) numbers|integers is #", "2 (whole|natural|positive) numbers|integers multiply-to|have-a-product-of|with-a-product-of|with-product #"] {
                all(p, &mut |s, x| { let n = rational(x[0])?; s.two(); s.pairs("Times", " × ", &n, c); Some(()) });
            }
            for p in ["(the) difference between|of 2 (whole|natural|positive) numbers|integers is #", "2 (whole|natural|positive) numbers|integers differ-by|have-a-difference-of|with-a-difference-of #"] {
                all(p, &mut |s, x| { let n = rational(x[0])?; s.two(); s.apart(&n, c); Some(()) });
            }
            for p in ["(there) (are|is) (a) # consecutive (even|odd) (whole|natural|positive) numbers|integers (that) add-up-to|sum-to|total|have-a-sum-of|with-a-sum-of|with-sum #", "(the) sum of # consecutive (even|odd) (whole|natural|positive) numbers|integers is #"] {
                all(p, &mut |s, x| {
                    let (n, sum) = (x[0].parse::<usize>().ok().filter(|n| (2..13).contains(n))?, rational(x[1])?);
                    let step = 1 + has_word(c, &["even", "odd"]) as i64;
                    s.row(n, step, c);
                    s.sums.push((sum, 0, c.into()));
                    if step == 2 { s.notes.push(if has_word(c, &["odd"]) { "odd" } else { "even" }.into()) }
                    Some(())
                });
            }
            for p in ["(the) perimeter|area of (a|the) (rectangle|rectangular) * is #", "(a|the) (rectangle|rectangular) * has (a|an) perimeter|area of #", "(a|the) (rectangle|rectangular) * with (a|an) perimeter|area of #"] {
                all(p, &mut |s, x| s.rectangle(x[0], x[1], c));
            }
            for p in ["(the) perimeter|area of (a|the) rectangle is #", "(a|the) rectangle has|with (a|an) perimeter|area of #"] {
                all(p, &mut |s, x| s.rectangle("rectangle", x[0], c));
            }
        }
        if self.pair() {
            all("(their|the) product (is) #", &mut |s, x| { let n = rational(x[0])?; s.pairs("Times", " × ", &n, c); Some(()) });
            all("(their|the) (sum) (is) #", &mut |s, x| { let n = rational(x[0]).filter(|_| has_word(c, &["sum"]))?; s.pairs("Plus", " + ", &n, c); Some(()) });
            all("(they) (have) (a) (their|the) difference|differ (is|of|by) #", &mut |s, x| { let n = rational(x[0])?; s.apart(&n, c); Some(()) });
            all("(they) (have) (a) product|multiply (of|to) #", &mut |s, x| { let n = rational(x[0])?; s.pairs("Times", " × ", &n, c); Some(()) });
            all("(they) (have) (a) add-up-to|sum-to|sum-of #", &mut |s, x| { let n = rational(x[0])?; s.pairs("Plus", " + ", &n, c); Some(()) });
        }
        if self.sides {
            all("(its|the) perimeter|area (is) #", &mut |s, x| s.rectangle("rectangle", x[0], &format!("{c} ")));
            all("(it|the-rectangle|its-length) is # times as long as (it) (is) wide", &mut |s, x| { let n = rational(x[0])?; s.sides_by(n, Rat::from(0), c); Some(()) });
            all("(it|the-rectangle) is # longer than (it) (is) wide", &mut |s, x| { let n = s.number(x[0])?; s.sides_by(Rat::from(1), n, c); Some(()) });
        }
        // ---------- tickets, coins, heads and legs ----------
        for p in ["(the) (entry|admission) (tickets|ticket) (price|prices) cost|costs|are|is # for|per (a|an|each) * and|, # for|per (a|an|each) *", "(the) * tickets|ticket cost|costs|are|is # for|per (a|an|each) * and|, # for|per (a|an|each) *"] {
            all(p, &mut |s, x| { let x = &x[x.len() - 4..]; let (a, b) = (s.number(x[0])?, s.number(x[2])?); s.kinds([(x[1], a), (x[3], b)]) });
        }
        all("(a|an|the) * (tickets|ticket) cost|costs|pay|pays # (each) (and|,) (a|an|the) * (tickets|ticket) cost|costs|pay|pays # (each)", &mut |s, x| { let (a, b) = (s.number(x[1])?, s.number(x[3])?); s.kinds([(x[0], a), (x[2], b)]) });
        all("(a|an|the) * tickets|ticket cost|costs # (each) and (a|an|the) * (tickets|ticket) #", &mut |s, x| { let (a, b) = (s.number(x[1])?, s.number(x[3])?); s.kinds([(x[0], a), (x[2], b)]) });
        for p in ["(a|the) farmer|farm|zoo|field|pen|yard|cage|he|she has|keeps|contains|holds (only) * and *", "(there) (are) (only) * and * in|on (a|the) farm|field|cage|yard|pen|zoo"] {
            all(p, &mut |s, x| {
                s.kinds([(x[0], legs(x[0])?), (x[1], legs(x[1])?)])
            });
        }
        all("(there) (are) # heads|animals and # legs|feet in|on|among (a|the) (cage|farm|field|yard|pen|zoo|barn) (of|with) * and *", &mut |s, x| {
            (s.count, s.worth) = (Some((rational(x[0])?, c.into())), Some((rational(x[1])?, c.into())));
            s.kinds([(x[2], legs(x[2])?), (x[3], legs(x[3])?)])
        });
        if !self.each.is_empty() {
            let animals = self.notes.is_empty() && self.names.iter().all(|n| LEGS.iter().any(|l| l.0 == n));
            if animals {
                all("(there) (are|have|were) (he|she|they) (counts|has|have) (in-total|altogether) # animals|heads (,) (and|with) (there) (are) (in-total|altogether) # legs|feet (in-total|altogether|in-all)", &mut |s, x| { (s.count, s.worth) = (Some((rational(x[0])?, c.into())), Some((rational(x[1])?, c.into()))); Some(()) });
                all("(there) (are|have) (he|she|they) (counts|has|have) (in-total|altogether|together) # legs|feet (in-total|altogether|in-all)", &mut |s, x| { s.worth = Some((rational(x[0])?, c.into())); Some(()) });
                all("(there) (are|have) (he|she|they) (counts|has|have) (in-total|altogether|together) # animals|heads (in-total|altogether|in-all)", &mut |s, x| { s.count = Some((rational(x[0])?, c.into())); Some(()) });
            } else {
                for p in ["# (tickets|people|visitors|guests|persons) (were) brought-in|made|cost|sold-for|came-to|paid|sold-for|for (a) (total) (of) (in-total|altogether) #", "# (tickets|people|visitors|guests|persons) were sold|bought|there (in-total|altogether) (and) (brought-in|made|for|they|paid|cost|came-to) (paid) (a) (total) (of) (in-total|altogether) #"] {
                    all(p, &mut |s, x| { (s.count, s.worth) = (Some((rational(x[0])?, c.into())), Some((amount(x[1]).filter(|a| a.1.len() < 2 && plain(&a.1))?.0, c.into()))); Some(()) });
                }
                all("(there) (in-total|altogether) (were|are|was) # (tickets|people|visitors|guests|persons) (were|came) (sold|bought|there|in) (in-total|altogether|in-all)", &mut |s, x| { s.count = Some((rational(x[0])?, c.into())); Some(()) });
                all("(the|they) (total) (takings|income|revenue|cost|bill|price) (was|were|is|came-to|paid) (in-total|altogether) # (in-total|altogether|in-all)", &mut |s, x| { s.worth = Some((amount(x[0]).filter(|a| a.1.len() < 2 && plain(&a.1))?.0, c.into())); Some(()) });
            }
        }
        // ---------- how much more, and how much together ----------
        all(&format!("* {HAS} # times as many|much|old|heavy|tall|long|big|large|expensive|wide|high|fast|far|deep (*) as *"), &mut |s, x| {
            let (n, stuff) = (rational(x[1])?, x[2].split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>());
            if !s.counts(&stuff) { return None }
            s.whole(c);
            let (a, b) = s.both(x[0], x[3])?;
            s.times(a, n, b, c)
        });
        all(&format!("* {HAS} # times (that|the-age|the-price|the-weight|the-length|the-width|the-height) (of) *"), &mut |s, x| { let n = rational(x[1])?; let (a, b) = s.both(x[0], x[2])?; s.times(a, n, b, c) });
        for (words, sign) in [(MORE, 1), (LESS, -1)] {
            all(&format!("* {HAS} # {words} (*) than *"), &mut |s, x| {
                let n = s.number(x[1])?;
                let stuff: Vec<&str> = x[2].split(' ').filter(|w| !w.is_empty()).collect();
                if !s.counts(&stuff) || s.sides && has_word(c, &["it"]) { return None }
                s.whole(c);
                let (a, b) = s.both(x[0], x[3])?;
                let (right, said) = s.at(b);
                let left = s.at(a);
                s.rule(left, (Expr::call("Plus", vec![right, lit(&(n.clone() * Rat::from(sign)))]), format!("{said} {} {}", if sign > 0 { "+" } else { "−" }, shown(&n))), c);
                (a != b).then_some(())
            });
        }
        // "Tom has 8 apples. Mia has 3 fewer": than the only other one, and "my friend has twice as many"
        if self.names.len() == 1 && !self.pair() {
            all("* has|have|had|is|are|was|were|weighs|costs|earns # times as many|much|old|heavy|tall|long|expensive (*)", &mut |s, x| {
                let n = rational(x[1])?;
                if !s.counts(&x[2].split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>()) { return None }
                s.whole(c);
                let k = s.who(x[0]).filter(|k| *k == 1)?;
                (s.subject, s.said[0]) = (k, s.said[0] + 1);
                s.times(k, n, 0, c)
            });
            for (words, sign) in [(MORE, 1), (LESS, -1)] {
                all(&format!("* has|have|had|is|are|was|were|weighs|costs|earns # {words} (*)"), &mut |s, x| {
                    let n = s.number(x[1])?;
                    if !s.counts(&x[2].split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>()) { return None }
                    s.whole(c);
                    let k = s.who(x[0]).filter(|k| *k == 1)?;
                    (s.subject, s.said[0]) = (k, s.said[0] + 1);
                    let (left, (right, said)) = (s.at(k), s.at(0));
                    s.rule(left, (Expr::call("Plus", vec![right, lit(&(n.clone() * Rat::from(sign)))]), format!("{said} {} {}", if sign > 0 { "+" } else { "−" }, shown(&n))), c);
                    Some(())
                });
            }
        }
        let joint = has_word(c, &["together", "altogether", "total", "in all", "between them", "sum", "add", "combined"]);
        if joint {
            for p in [
                format!("({TOGETHER}) (,) they|we (both|all) {HAS} (both) ({TOGETHER}) #"), format!("({TOGETHER}) (,) they|we (both|all) {HAS} (both) # (*) {TOGETHER}"),
                "(the) sum|total of (their|both|the) (2|3|both) (ages|numbers|weights|heights|prices|amounts) (now|today) (is|are|was|will-be) #".into(),
                "their (ages|numbers|weights|heights|prices|amounts) (now|today) (will) add-up-to|sum-to|total #".into(), format!("({TOGETHER}) (,) (it-is|that-is|there-are) # {TOGETHER}"),
            ] {
                all(&p, &mut |s, x| { let n = s.number(x[0]).filter(|_| x.get(1).is_none_or(|w| w.is_empty()))?; s.whole(c); s.sums.push((n, s.years, c.into())); Some(()) });
            }
            for p in [format!("* and * ({TOGETHER}) (both) {HAS} ({TOGETHER}) # (*) ({TOGETHER})"), "(the) sum|total of * and * is #".into(), "(the) (sum) (of) (the) ages|weights|heights|prices of * and * add-up-to|sum-to|total|is #".into()] {
                all(&p, &mut |s, x| {
                    let n = s.number(x[2]).filter(|_| x.get(3).is_none_or(|w| w.is_empty()))?;
                    s.whole(c);
                    let mut v: Vec<usize> = vec![];
                    for name in x[0].split(", ").chain([x[1]]) { v.push(s.who(name)?) }
                    let parts: Vec<(Expr, String)> = v.iter().map(|k| s.at(*k)).collect();
                    let left = (Expr::call("Plus", parts.iter().map(|p| p.0.clone()).collect()), parts.iter().map(|p| p.1.clone()).collect::<Vec<_>>().join(" + "));
                    s.rule(left, (lit(&n), shown(&n)), c);
                    Some(())
                });
            }
        }
        all(&format!("* {HAS} (only|exactly) # (now|today)"), &mut |s, x| {
            // "the width is 5 cm" and "Mia has 12 stickers"
            let n = s.number(x[1])?;
            let k = s.who(x[0])?;
            let left = s.at(k);
            s.rule(left, (lit(&n), shown(&n)), c);
            Some(())
        });
        found
    }
    /// A sentence with "has" counts something, and what is counted comes in whole numbers
    fn whole(&mut self, c: &str) {
        self.counted |= has_word(c, &["many", "fewer"]) || has_word(c, &["has", "have"]) && !has_word(c, &["dollars", "euros", "pounds"]) && !c.contains(['$', '€', '£', '.']) && self.unit.is_none() && self.thing.is_some();
    }
    fn times(&mut self, a: usize, n: Rat, b: usize, c: &str) -> Option<()> {
        let (right, said) = self.at(b);
        let left = self.at(a);
        self.rule(left, (Expr::call("Times", vec![lit(&n), right]), format!("{} × {said}", shown(&n))), c);
        (a != b).then_some(())
    }
    fn two(&mut self) {
        self.names = vec!["larger".into(), "smaller".into()];
        self.said = vec![2, 2];
    }
    fn pairs(&mut self, head: &str, sign: &str, n: &Rat, c: &str) {
        self.rule((Expr::call(head, vec![sym(0), sym(1)]), format!("{}{sign}{}", self.name(0), self.name(1))), (lit(n), shown(n)), c);
    }
    fn apart(&mut self, n: &Rat, c: &str) {
        self.rule((Expr::call("Subtract", vec![sym(0), sym(1)]), format!("{} − {}", self.name(0), self.name(1))), (lit(n), shown(n)), c);
    }
    fn row(&mut self, n: usize, step: i64, c: &str) {
        const NTH: [&str; 12] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];
        self.names = NTH[..n].iter().map(|n| format!("{n} number")).collect();
        self.said = vec![2; n];
        self.counted = true;
        for k in 1..n {
            self.rule((sym(k), self.name(k)), (Expr::call("Plus", vec![sym(k - 1), Expr::from(step)]), format!("{} + {step}", self.name(k - 1))), c);
        }
    }
    fn rectangle(&mut self, what: &str, size: &str, c: &str) -> Option<()> {
        // "a rectangular garden"
        if !plain(&what.split(' ').collect::<Vec<_>>()) || !self.sides && !has_word(c, &["rectangle", "rectangular"]) { return None }
        let area = has_word(c, &["area"]);
        let (n, u) = amount(size)?;
        let unit = u.join(" ");
        let side = if area { ["^2", "2", "²"].iter().find_map(|e| unit.strip_suffix(e)).or(unit.is_empty().then_some(""))? } else { &unit };
        if !side.is_empty() && quod_area::unit::unit(side).is_none() { return None }
        // Centimetres in one sentence and metres in the other would have to be brought together
        if self.unit.as_deref().is_some_and(|u| u != side) { return None }
        if !side.is_empty() { self.unit = Some(side.into()) }
        self.field("");
        let left = if area { (Expr::call("Times", vec![sym(0), sym(1)]), "Length × Width".into()) } else { (Expr::call("Times", vec![Expr::from(2), Expr::call("Plus", vec![sym(0), sym(1)])]), "2 × (Length + Width)".into()) };
        self.rule(left, (lit(&n), shown(&n)), c);
        Some(())
    }
    fn field(&mut self, what: &str) -> bool {
        (self.names, self.said, self.sides) = (vec!["length".into(), "width".into()], vec![2, 2], true);
        what.is_empty() || plain(&what.split(' ').collect::<Vec<_>>())
    }
    fn sides_by(&mut self, n: Rat, more: Rat, c: &str) {
        let said = if more == Rat::from(0) { format!("{} × Width", shown(&n)) } else { format!("Width + {}", shown(&more)) };
        self.rule((sym(0), "Length".into()), (Expr::call("Plus", vec![Expr::call("Times", vec![lit(&n), sym(1)]), lit(&more)]), said), c);
    }
    fn kinds(&mut self, v: [(&str, Rat); 2]) -> Option<()> {
        for (n, each) in v {
            let k = self.who(n)?;
            self.said[k] += 1;
            self.each.push((k, each));
        }
        self.counted = true;
        (self.each[0].0 != self.each[1].0).then_some(())
    }
    /// The question, and nothing if any word of it is not known
    fn asked(&mut self, q: &str) -> Option<()> {
        let q = q.trim().trim_end_matches(['?', '.', ' ']);
        for p in ["how many|much|old (*) has|have|is|does|did each (one) (of) (them) (have|has|get|got)", "how long|large|big are (the|its|both) (2) sides", "what|which (are) (they|these) (the) (2|both|3|4|5) (numbers) (are) (they|these)", "find|calculate (the) (2|both|3|4|5) them|numbers|both", "what are the|these|both|its (2|3|4|5) (numbers|sides|dimensions|measurements)", "how old|heavy|tall|much|many (is|are|does|do) (they|each|both) (of) (them) (each) (now|have|weigh|cost|today|get)", "what is|are the|its|their dimensions|ages (of) (the) (rectangle) (now)", "how many (of) each (kind|sort|animal|type) (are) (there) (does|did) (he|she|they) (have|sell) (were) (sold)", "how many (animals) of each (kind|sort|animal|type) (are) (there) (does|did) (he|she|they) (have)"] {
            if !fits(q, p).is_empty() && has_word(q, &["they", "numbers", "them", "each", "both", "sides", "dimensions", "ages", "measurements", "these"]) { self.asks.push(Ask::All); return Some(()) }
        }
        for (words, ask) in [("largest|biggest|greatest|highest|larger|bigger|greater|last", Ask::Largest), ("smallest|least|lowest|smaller|lesser|first", Ask::Smallest), ("middle", Ask::Middle)] {
            let two = self.pair() || self.names.len() > 2 && self.names[0] == "first number";
            if two && !fits(q, &format!("what|which|find|calculate (is) (the) {words} (number|one|integer) (of) (them) (the) (2|3|4|5) (numbers)")).is_empty() { self.asks.push(ask); return Some(()) }
        }
        if self.sides {
            for (w, ask) in [("area", Ask::Area), ("perimeter", Ask::Perimeter), ("diagonal", Ask::Diagonal), ("length", Ask::One(0, 0)), ("width", Ask::One(1, 0))] {
                if !fits(q, &format!("what|find|calculate (is) (its|the) {w} (of) (the|this) (rectangle|field|garden|room)")).is_empty() { self.asks.push(ask); return Some(()) }
            }
            for (p, k) in [("how long is it|the-rectangle", 0), ("how wide is it|the-rectangle", 1)] {
                if !fits(q, p).is_empty() { self.asks.push(Ask::One(k, 0)); return Some(()) }
            }
        }
        if !fits(q, &format!("how many|much|old (*) do|are they|we (have) {TOGETHER}")).is_empty() {
            // Everybody is spoken of once more
            self.said.iter_mut().for_each(|n| *n += 1);
            self.asks.push(Ask::Sum);
            return Some(());
        }
        // "How old is she", where only one of them is a woman
        let q = &match self.stood(q) { Some(x) => x, None => q.to_string() };
        // What was counted is asked for, or the measure that the sentences speak of
        let one = fits(q, "how old|heavy|tall|long|high|wide|expensive|fast|far|deep (*) is|are|does|will|was * (be|weigh|cost|now|today) (now|today) (*)").into_iter().chain(fits(q, "how many|much (*) does|do|did|has|have|is|are|was|were|will|would * (have|has|got|own|weigh|cost|earn|get|collect|make|read|score|sell|pick|catch|eat|save|spend|pay|sold|there|in-it) (now|today|have) (*)"));
        let one = one.chain(fits(q, "what (*) does|do|will * cost|weigh|earn|pay (now|today) (*)"));
        for x in one {
            let mut s = self.clone();
            let stuff: Vec<&str> = x[0].split(' ').filter(|w| !w.is_empty()).collect();
            let later = match x[2] { "" => 0, t => match fits(t, "in # years|years' (time)").first().and_then(|y| y[0].parse().ok()) { Some(n) => n, None => continue } };
            let tickets = !s.each.is_empty();
            // "how many adults were there" names the kind itself
            let k = if tickets && !stuff.is_empty() && matches!(x[1], "there" | "sold" | "he" | "she" | "they" | "were" | "the farmer") { s.who(x[0]) } else if s.counts(&stuff) { s.who(x[1]) } else { None };
            if let Some(k) = k.filter(|k| *k < self.names.len()) {
                *self = s;
                self.asks.push(Ask::One(k, later));
                return Some(());
            }
        }
        for x in fits(q, "how many * (tickets|ticket) (were|are|was|did|does|do|has|have) (there|sold|bought|came|he|she|they|the-farmer) (sold|buy|have|there|in-the-field|in-it|sell)").into_iter().chain(fits(q, "what|find|calculate (is|are|was) * (now|today)")) {
            let mut s = self.clone();
            if let Some(k) = s.who(x[0]).filter(|k| *k < self.names.len()) {
                *self = s;
                self.asks.push(Ask::One(k, 0));
                return Some(());
            }
        }
        None
    }
    /// What follows from all of them together
    fn settle(mut self, brain: &mut dyn Brain) -> Result<Found, String> {
        let n = self.names.len();
        let all: Vec<usize> = (0..n).collect();
        for (sum, years, c) in std::mem::take(&mut self.sums) {
            self.years = years;
            let v: Vec<(Expr, String)> = all.iter().map(|k| self.at(*k)).collect();
            self.rule((Expr::call("Plus", v.iter().map(|x| x.0.clone()).collect()), v.into_iter().map(|x| x.1).collect::<Vec<_>>().join(" + ")), (lit(&sum), shown(&sum)), &c);
        }
        if let Some((m, c)) = self.count.take() {
            self.rule((Expr::call("Plus", all.iter().map(|k| sym(*k)).collect()), all.iter().map(|k| self.name(*k)).collect::<Vec<_>>().join(" + ")), (lit(&m), shown(&m)), &c);
        }
        if let Some((m, c)) = self.worth.take() {
            let v: Vec<(Expr, String)> = self.each.iter().map(|(k, p)| (Expr::call("Times", vec![lit(p), sym(*k)]), format!("{} × {}", shown(p), self.name(*k)))).collect();
            self.rule((Expr::call("Plus", v.iter().map(|x| x.0.clone()).collect()), v.into_iter().map(|x| x.1).collect::<Vec<_>>().join(" + ")), (lit(&m), shown(&m)), &c);
        }
        let system = Expr::call("Solve", vec![Expr::list(self.rules.iter().map(|r| equals(&r.0, &r.1)).collect()), Expr::list(all.iter().map(|k| sym(*k)).collect())]);
        let open = || "These sentences do not settle it: one more of them would have to say something about the numbers.".to_string();
        let v = brain.run(&system).map_err(|_| open())?;
        let rows = v.args_of("List").ok_or_else(open)?;
        // Each solution, put into every sentence again
        let holds = |x: &[Expr]| self.rules.iter().all(|r| {
            let put = |e: &Expr| e.rebuild_with(&|t| all.iter().find(|k| *t == sym(**k)).map(|k| x[*k].clone()), &mut |t| t);
            canon(&quod_engine::simplify::simplify(&canon(&Expr::call("Subtract", vec![put(&r.0), put(&r.1)])))) == Expr::from(0)
        });
        let mut found: Vec<Vec<Expr>> = vec![];
        for r in rows {
            let x: Option<Vec<Expr>> = all.iter().map(|k| r.args_of("List")?.iter().find_map(|e| e.args_of("Rule").filter(|a| a[0] == sym(*k)).map(|a| a[1].clone()))).collect();
            let x = x.filter(|x| x.iter().all(|e| e.variables().is_empty())).ok_or_else(open)?;
            if holds(&x) { found.push(x) }
        }
        if rows.is_empty() || found.is_empty() { return Err("No numbers fit all of these sentences at once. One of them must be another.".into()) }
        // Two numbers without names are the same two in either order
        if self.pair() {
            found.retain(|x| !is_negative(&canon(&Expr::call("Subtract", vec![x[0].clone(), x[1].clone()]))));
            // "one is 3 less than the other" calls the first one smaller
            if found.is_empty() { return Err("The one that is called larger here would be the smaller one. Say which of them is meant.".into()) }
        }
        // Euros and kilograms have no sum
        if self.money.is_some() && self.unit.is_some() { return Err("The sentences speak of money and of another unit as well, and the two have no sum.".into()) }
        let ages = self.unit.is_some() || self.sides || self.money.is_some() || self.counted || !self.each.is_empty();
        let row = self.names.first().is_some_and(|n| n == "first number");
        if ages && !row { found.retain(|x| !x.iter().any(is_negative)) }
        if found.is_empty() { return Err("The only numbers that fit these sentences are below zero, and so nothing real can be meant.".into()) }
        let kind = self.notes.first().cloned();
        if self.counted && !found.iter().any(|x| x.iter().all(|e| e.as_int().is_some())) {
            return Err(format!("No whole numbers fit all of these sentences: {} would be {}. Look at the numbers again.", self.name(0), Piece::from(&found[0][0]).text));
        }
        if self.counted { found.retain(|x| x.iter().all(|e| e.as_int().is_some())) }
        if let Some(k) = kind.as_ref().filter(|_| row) {
            let odd = found[0][0].to_string().ends_with(['1', '3', '5', '7', '9']);
            if odd != (k == "odd") { return Err(format!("No {k} numbers in a row fit: it would be {} and so on.", found[0][0])) }
        }
        let read = format!("{}, from: {}", self.what(), self.rules.iter().map(|r| r.2.clone()).collect::<Vec<_>>().join("; "));
        let unit = |ask: &Ask| match (ask, &self.unit) { (Ask::Area, Some(u)) => format!("{u}²"), (_, Some(u)) => u.clone(), _ => String::new() };
        let mut lines: Vec<(String, Expr, String)> = vec![];
        for x in &found {
            let get = |ask: &Ask| -> Vec<(String, Expr)> {
                let call = |h: &str, a: Vec<Expr>| canon(&Expr::call(h, a));
                match ask {
                    Ask::One(k, y) => vec![(if *y == 0 { self.name(*k) } else { format!("{} in {y} years", self.name(*k)) }, call("Plus", vec![x[*k].clone(), Expr::from(*y)]))],
                    Ask::All => (0..n).map(|k| (self.name(k), x[k].clone())).collect(),
                    Ask::Sum => vec![("Together".into(), call("Plus", x.clone()))],
                    Ask::Largest => vec![(if self.pair() { self.name(0) } else { "The largest".into() }, x[if self.pair() { 0 } else { n - 1 }].clone())],
                    Ask::Smallest => vec![(if self.pair() { self.name(1) } else { "The smallest".into() }, x[if self.pair() { 1 } else { 0 }].clone())],
                    Ask::Middle => vec![("The one in the middle".into(), x[n / 2].clone())],
                    Ask::Area => vec![("Area".into(), call("Times", x.clone()))],
                    Ask::Perimeter => vec![("Perimeter".into(), call("Times", vec![Expr::from(2), Expr::call("Plus", x.clone())]))],
                    Ask::Diagonal => vec![("Diagonal".into(), neat(&Expr::call("Sqrt", vec![Expr::call("Plus", x.iter().map(|e| Expr::call("Power", vec![e.clone(), Expr::from(2)])).collect())])))],
                }
            };
            for a in &self.asks { for (l, v) in get(a) { if !lines.iter().any(|x| x.0 == l && x.1 == v) { lines.push((l, v, unit(a))) } } }
        }
        let (steps, mut rows) = (self.rules.iter().map(|r| Step::new(format!("“{}”", r.3.trim()), r.2.clone())).collect(), vec![]);
        if let [x] = &found[..] {
            rows = (0..n).filter(|k| !lines.iter().any(|l| l.0 == self.name(*k))).map(|k| Row::new(self.name(k), &x[k], Grade::EXACT)).collect();
        }
        let why = "Each sentence became an equation, and the numbers fit all of them";
        let f = Found::new("Word problems", read);
        let f = match &lines[..] {
            [(l, v, u)] => f.answer(&capital(l), vec![Piece::from(v)], Grade::EXACT, why).value(v).unit(u),
            v => {
                let two = v.iter().skip(1).any(|x| x.0 == v[0].0);
                let f = f.answer(if two { "What fits" } else { "Result" }, v.iter().map(|(l, v, u)| format!("{}: {} {u}", capital(l), said(v)).trim_end().to_string().into()).collect(), Grade::EXACT, why);
                if two { f.note("More than one solution fits these sentences.") } else { f }
            }
        };
        let f = if lines.iter().any(|l| l.1.contains(&Expr::sym("I"))) { f.note("No real numbers fit these sentences. The ones shown are complex") } else { f };
        let f = match self.money.filter(|_| self.each.is_empty() && self.unit.is_none()) { Some(m) => f.note(format!("In {m}s")), None => f };
        Ok(f.steps(steps).rows("properties", "The others", rows))
    }
    fn what(&self) -> String {
        let one = |a: &Ask| match a { Ask::One(k, _) => self.name(*k), Ask::All => "all of them".into(), Ask::Sum => "the sum".into(), Ask::Largest => "the largest".into(), Ask::Smallest => "the smallest".into(), Ask::Middle => "the middle one".into(), Ask::Area => "the area".into(), Ask::Perimeter => "the perimeter".into(), Ask::Diagonal => "the diagonal".into() };
        self.asks.iter().map(one).collect::<Vec<_>>().join(" and ")
    }
}
fn said(v: &Expr) -> String {
    match v.as_rat() { Some(r) => shown(&r), None => format!("{} ≈ {}", Piece::from(v).text, short(v, 6)) }
}
/// The sentences, the last of which asks. A point inside a number ends none.
pub fn sentences(t: &str) -> Option<(Vec<String>, Vec<String>)> {
    let mut v: Vec<String> = vec![String::new()];
    let c: Vec<char> = t.trim().chars().collect();
    for (k, x) in c.iter().enumerate() {
        v.last_mut()?.push(*x);
        if matches!(x, '.' | '?' | '!' | ';' | '\n') && c.get(k + 1).is_none_or(|n| n.is_whitespace()) { v.push(String::new()) }
    }
    let asks = |t: &str| t.split_whitespace().next().is_some_and(|w| matches!(&*w.to_lowercase(), "how" | "what" | "whats" | "what's" | "which" | "find" | "calculate" | "determine"));
    let (mut told, mut asked) = (vec![], vec![]);
    for s in v.iter().map(|s| s.trim().trim_end_matches(['.', '?', '!', ';', ' '])).filter(|s| !s.is_empty()) {
        if asks(s) {
            // "How old is Tom if he is ...": the facts stand behind the question
            match s.split_once(" if ") { Some((q, f)) => { asked.push(q.into()); told.push(f.into()) } None => asked.push(s.into()) }
            continue;
        }
        let w: Vec<(usize, &str)> = s.match_indices(' ').map(|(k, _)| (k + 1, &s[k + 1..])).collect();
        match w.iter().find(|(_, r)| asks(r)) {
            Some((k, r)) => { told.push(s[..*k].trim_end_matches([' ', ',']).trim_end_matches(" and").into()); asked.push(r.to_string()) }
            None => told.push(s.into()),
        }
    }
    (!asked.is_empty() && !told.is_empty() && asked.len() < 4).then_some((told, asked))
}
/// The story with its questions, or the sentence that was not understood
fn whole(t: &str) -> Option<Result<Story, String>> {
    if t.len() > 600 || t.contains(['[', '{', '=']) || !digits(t).contains(|c: char| c.is_ascii_digit()) { return None }
    let (told, asked) = sentences(&digits(t))?;
    let mut s = Story::default();
    let mut odd = None;
    for c in &told {
        match s.tell(c) { Some(n) => s = n, None => _ = odd.get_or_insert(c.clone()) }
    }
    if s.rules.len() + s.sums.len() + s.count.iter().len() + s.worth.iter().len() == 0 || s.names.len() < 2 { return None }
    if let Some(c) = odd {
        return Some(Err(format!("This was read as a word problem, but not its sentence “{c}”. Say it in other words, with a name in place of “he”, “she” or “it”, and name the same things in every sentence.")));
    }
    let names = s.names.len();
    for q in &asked {
        if s.asked(q).is_none() { return Some(Err(format!("The sentences were read as {}, but not the question “{q}”.", s.rules.iter().map(|r| r.2.clone()).collect::<Vec<_>>().join("; ")))) }
    }
    (s.names.len() == names && (!s.sums.is_empty() || !s.said.contains(&1))).then_some(Ok(s))
}
/// What to say of a word problem that nobody understood
pub fn unread(t: &str) -> Option<String> {
    whole(t)?.err()
}
pub fn read(t: &str, brain: &mut dyn Brain) -> Reply {
    Some(whole(t)?.ok()?.settle(brain))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn told(t: &str) -> Vec<String> {
        let mut k = quod_bridge::session();
        match read(t, &mut k) {
            Some(Ok(f)) => f.answer.map_or(vec![], |a| a.lines.iter().map(|l| format!("{}{}", if a.lines.len() > 1 { String::new() } else { format!("{}: ", a.title) }, l.text)).collect()),
            Some(Err(m)) => vec![m],
            None => vec![],
        }
    }
    #[test]
    fn sentences_that_hang_together() {
        for (q, a) in [
            ("Tom has 3 times as many stickers as Mia. Together they have 48. How many does Mia have?", "Mia: 12"),
            ("Sarah is 4 years older than Ben. In 6 years their ages add up to 40. How old is Ben now?", "Ben: 12"),
            ("A bat and a ball cost $1.10 together. The bat costs $1 more than the ball. How much does the ball cost?", "Ball: 1/20"),
            ("Tickets cost 8 for adults and 5 for children. 120 tickets brought in 780. How many adults were there?", "Adult: 60"),
            ("A farmer has chickens and cows. There are 30 animals and 84 legs. How many cows are there?", "Cow: 12"),
            ("The perimeter of a rectangle is 36 cm and it is twice as long as it is wide. What is its area?", "Area: 72"),
            ("Three consecutive even numbers add up to 78. What is the largest?", "The largest: 28"),
            ("A father is 30 years older than his son. In 5 years he will be 3 times as old as his son. How old is the son?", "Son: 10"), ("Lisa is 3 times as old as her brother. In 10 years she will be twice as old as him. How old is Lisa?", "Lisa: 30"),
            ("my brother is 4 years older than me. together we are 40. how old am i", "You: 18"), ("There are 35 heads and 94 legs in a cage of chickens and rabbits. How many rabbits?", "Rabbit: 12"), ("the ages of Ann and Bob add up to 50. Ann is 8 years younger than Bob. How old is Ann?", "Ann: 21"),
            ("A rectangle is 5 cm longer than it is wide. Its perimeter is 50 cm. What is its area?", "Area: 150"),
            ("the length of a rectangle is 3 times its width and the perimeter is 64 cm find the area", "Area: 192"), ("A rectangle has an area of 48 cm^2 and is 3 times as long as it is wide. How long is it?", "Length: 12"),
            ("A rectangle is 3 times as long as wide. Its area is 75 m2. what is the perimeter", "Perimeter: 40"),
            ("my son is 8 and my daughter is 3 years younger, how old is she", "Daughter: 5"), ("Tom has 8 apples. Mia has 3 fewer. How many does Mia have?", "Mia: 5"),
            ("I have 12 pencils. My friend has twice as many. How many do we have together?", "Together: 36"), ("Lea has 8 cards. Tom has 3 more cards than Lea. How many cards do they have together?", "Together: 19"), ("a book costs 12 and a pen is 9 cheaper. what does the pen cost", "Pen: 3"),
            ("Anna is 30. Five years ago Anna was 5 times as old as her son. How old is her son?", "Son: 10"),
        ] {
            assert_eq!(told(q), [a], "{q}");
        }
        assert_eq!(told("The sum of two numbers is 25 and their product is 144. What are they?"), ["The larger number: 16", "The smaller number: 9"]);
        assert_eq!(told("A number is 5 more than another. Their sum is 31. What are the numbers?"), ["The larger number: 18", "The smaller number: 13"]);
        assert_eq!(told("The product of two consecutive numbers is 156. What are they?").len(), 4);
    }
    /// What nobody can answer, and words that turn the meaning
    #[test]
    fn not_these() {
        assert!(told("Three consecutive even numbers add up to 77. What are they?")[0].starts_with("No whole numbers"));
        assert!(told("Tom has 3 times as many stickers as Mia. Together they have 47. How many does Mia have?")[0].starts_with("No whole numbers"));
        for q in ["Tom has 3 apples. Mia has 5 pears. How many does Tom have?", "Tom does not have 3 more than Mia. Together they have 9. How many has Mia?", "Tom has 12 stickers. How many does Ann have?", "Tom is 4 years older than Ben. He is 12. How old is Ben?", "How many days are 3 weeks?", "A pen costs 2 euros more than a pencil. Together they cost 5 dollars. How much is the pen?",
            "Tom has 3 times as many stickers as Mia. Together they have 48 stamps. How many stickers does Mia have?", "Tom has 3 times as many stickers as Mia and Leo together. Together they have 48. How many does Mia have?"] {
            assert!(told(q).is_empty(), "{q}: {:?}", told(q));
        }
    }
}
