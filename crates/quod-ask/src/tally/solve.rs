//! From facts to the number that is asked for. Each way of working uses every number of the story once, or it has no answer.
use super::lex::*;
use super::parse::*;
use quod_num::Rat;

#[derive(Clone, Debug)]
pub struct Out {
    pub v: Rat,
    pub u: Units,
    pub title: String,
    /// What was said and what follows from it
    pub steps: Vec<(String, String)>,
    pub notes: Vec<String>,
    /// So many boxes are needed, or that many fit: a broken number means the next whole one above or below
    pub round: i32,
}
pub fn zero() -> Rat {
    Rat::zero()
}
fn int(n: i64) -> Rat {
    Rat::from(n)
}
/// Units that are counted: apples, but not metres or euros
pub fn thing(u: &Units) -> Option<&str> {
    let (n, k) = u.iter().next().filter(|_| u.len() == 1)?;
    (*k == 1 && !is(n, BASES)).then_some(n)
}
pub struct Show<'a>(pub &'a Story);
impl Show<'_> {
    /// The unit in which such an amount was typed
    fn unit(&self, u: &Units, ask: bool) -> Option<Unit> {
        // The side was told in cm, so the area is wanted in cm²
        if let Some((n, 2)) = u.iter().next().filter(|x| u.len() == 1 && *x.0 == "m") {
            let side = self.0.facts.iter().filter_map(|f| f.unit.as_ref()).find(|x| x.u == one(n));
            let other = self.0.facts.iter().filter_map(|f| f.unit.as_ref()).chain(self.0.ask.unit.iter()).any(|x| x.u == *u);
            if let Some(x) = side.filter(|_| !other) { return Some(Unit { u: u.clone(), size: &x.size * &x.size, name: if x.name.len() < 3 { format!("{}²", x.name) } else { format!("square {}", x.name) } }) }
        }
        let own = self.0.ask.unit.iter().filter(|_| ask);
        own.chain(self.0.facts.iter().filter_map(|f| f.unit.as_ref())).chain(self.0.facts.iter().filter_map(|f| f.per.as_ref())).chain(self.0.ask.unit.iter().filter(|x| x.u == one("l"))).find(|x| x.u == *u).cloned().or_else(|| {
            let (size, name) = if *u == one("m") { let typed = |c: char| self.0.facts.iter().any(|f| f.unit.as_ref().is_some_and(|u| u.name.starts_with(c))); if typed('k') { (int(1000), "km") } else if self.0.facts.iter().any(|f| f.unit.as_ref().is_some_and(|u| u.name == "mph")) { (Rat::frac(1609344, 1000), "miles") } else { (int(1), "m") } } else if *u == Units::from([("m".into(), 2)]) { (int(1), "m²") } else if *u == Units::from([("m".into(), 3)]) { (int(1), "m³") } else if *u == one("l") { (int(1), "litres") } else if *u == one("s") { if self.0.facts.iter().any(|f| f.unit.as_ref().is_some_and(|u| u.name.ends_with('h'))) { (int(3600), "hours") } else { (int(60), "minutes") } }
                else if *u == one("month") { (int(1), "months") } else if *u == one("kg") { (int(1), "kg") } else if *u == Units::from([("m".into(), 1), ("s".into(), -1)]) { let km = self.0.facts.iter().any(|f| f.unit.as_ref().is_some_and(|u| u.name.starts_with('k'))); if km { (Rat::frac(5, 18), "km/h") } else { (int(1), "m/s") } } else { return None };
            Some(Unit { u: u.clone(), size, name: name.into() })
        })
    }
    /// The number and its unit
    pub fn pair(&self, v: &Rat, u: &Units, ask: bool) -> (Rat, String) {
        if u.is_empty() { return (v.clone(), String::new()) }
        // From a hundred cents on it is the money they are cents of, whatever that is called
        if let Some(x) = self.unit(u, ask).filter(|x| !(u.get("$") == Some(&1) && u.len() == 1 && x.size < Rat::one() && v.abs() >= Rat::one() && self.0.facts.iter().any(|f| f.u.contains_key("$") && f.unit.as_ref().is_none_or(|x| x.size.is_one())))) {
            let v = v / &x.size;
            let name = if v.is_one() { match &*x.name { "hours" => "hour", "minutes" => "minute", "seconds" => "second", "days" => "day", "weeks" => "week", "months" => "month", "years" => "year", n => n }.to_string() } else { x.name.clone() };
            return (v, name);
        }
        match thing(u) { Some("$") | None => (v.clone(), String::new()), Some(n) => (v.clone(), if v.is_one() { n.into() } else { many(n) }) }
    }
    /// An amount times or divided by what a fact says, in the numbers that were typed: 30 × 15 cigarettes for 15 a day
    fn by(&self, v: &Rat, u: &Units, f: &Fact, over: bool) -> String {
        if let Some((b, w)) = &f.link {
            let (a, c) = if over { (self.text(&f.v, &f.u), self.text(b, w)) } else { (self.text(b, w), self.text(&f.v, &f.u)) };
            return if !over && b.is_one() && thing(w).is_some() { format!("{} × {c}", num(v)) } else { format!("{} / {a} × {c}", self.text(v, u)) };
        }
        let up: Units = f.u.iter().filter(|x| *x.1 > 0).map(|(a, b)| (a.clone(), *b)).collect();
        let down: Units = f.u.iter().filter(|x| *x.1 < 0).map(|(a, b)| (a.clone(), -*b)).collect();
        let size = f.per.as_ref().filter(|p| p.u == down).map(|p| p.size.clone()).or_else(|| self.unit(&down, false).map(|x| x.size)).unwrap_or(Rat::one());
        if over { format!("{} / {}", self.text(v, u), self.text(&(&f.v * &size), &up)) } else { format!("{} × {}", num(&(v / &size)), self.text(&(&f.v * &size), &up)) }
    }
    pub fn text(&self, v: &Rat, u: &Units) -> String {
        let (v, n) = self.pair(v, u, false);
        format!("{} {n}", num(&v)).trim_end().into()
    }
}
pub fn many(n: &str) -> String {
    match n { "person" => "people".into(), "man" => "men".into(), "woman" => "women".into(), "child" => "children".into(), "foot" => "feet".into(), "goose" => "geese".into(), "mouse" => "mice".into(), "tooth" => "teeth".into(), "loaf" => "loaves".into(), "knife" => "knives".into(), "shelf" => "shelves".into(), "leaf" => "leaves".into(), "sheep" | "fish" | "cattle" | "deer" => n.into(),
        _ if n.ends_with('y') && !n.ends_with(['a', 'e', 'o', 'u']) && !n[..n.len() - 1].ends_with(['a', 'e', 'o']) => format!("{}ies", &n[..n.len() - 1]), _ if n.ends_with(['s', 'x']) || n.ends_with("ch") || n.ends_with("sh") => format!("{n}es"), "potato" | "tomato" => format!("{n}es"), _ => format!("{n}s") }
}
pub fn num(v: &Rat) -> String {
    let r = crate::numbers::round_to(v, 4);
    if r == *v { crate::numbers::plain(v) } else { format!("{v}") }
}
/// a + b x
type Line = (Rat, Rat);

const RISE: &str = "vat tax tip rise rises rose risen increase increased increases raise raised raises surcharge service markup dearer more grows grew grow extra higher fee longer";
const CUT: &str = "off discount reduced reduce reduces reduction cheaper drop drops dropped fall falls fell fallen decrease decreased decreases less sale lower lowered rebate discounted fewer shorter knocked shrinks shrank";
const PEOPLE: &str = "person friend child man woman boy girl pupil student brother sister player kid colleague guest member kitten adult worker cousin sibling neighbour neighbor grandchild teammate employee family pirate dog cat team class group";
/// With these somebody has less money than before
const AWAY: &str = "be cost pay buy spend charge need want use order rent hire take go ride eat drink visit invest plan put";
/// Names that take in others
const KINDS: &str = "thing item piece animal fruit person vehicle ball marble toy drink coin vegetable flower tree bird pet passenger visitor guest pupil student child sweet card book ticket shape object car";

/// Every number with its unit, and prices and speeds multiplied by what they go with, until only sums are left
#[derive(Clone, Debug)]
pub struct Item {
    pub v: Rat,
    pub u: Units,
    f: usize,
    /// The fact that says how much for each, where something was multiplied
    p: usize,
    /// The number of things that it was multiplied by, for "each"
    pub by: Option<(Rat, Units)>,
}
/// A length, an area or a volume of a rectangle or a box
fn shape(s: &[Rat], power: i32, walls: bool) -> Option<(Rat, String)> {
    let two = int(2);
    Some(match (s, power) {
        ([a, b], 1) => (&two * &(a + b), "2 × (length + width)".into()),
        ([a, b], 2) => (a * b, "length × width".into()),
        ([a, b, c], 2) if walls => (&(&two * &(a + b)) * c, "2 × (length + width) × height".into()),
        ([a, b, c], 3) => (&(a * b) * c, "length × width × height".into()),
        _ => return None,
    })
}
const ROUND: &str = "fence around edge border round frame fencing skirting perimeter ribbon hedge";
/// Shapes as the length, area or volume that the rest of the story speaks of
fn flat(s: &Story) -> Option<(Vec<Fact>, Vec<(String, String)>)> {
    let mut facts = s.facts.clone();
    let mut steps = vec![];
    if !facts.iter().any(|f| matches!(f.kind, Kind::Shape(_))) { return Some((facts, steps)) }
    let show = Show(s);
    let word = |l: &str| s.ask.has(l) || s.facts.iter().any(|f| f.has(l) || f.label.iter().any(|x| is(x, l)));
    let tiles = s.facts.iter().filter(|f| matches!(f.kind, Kind::Shape(_))).count() > 1;
    let needs = |p: i32| { let u = Units::from([("m".to_string(), p)]); s.ask.u.as_ref() == Some(&u) || s.facts.iter().any(|f| f.u.get("m") == Some(&-p) || f.link.as_ref().is_some_and(|l| l.1 == u)) };
    let area = tiles || needs(2) || word("area wallpaper carpet paint tile tiles");
    let litres = s.ask.u.as_ref() == Some(&one("l")) || s.facts.iter().any(|f| f.u.contains_key("l")) && !needs(2);
    let deep = needs(3) || word("volume") || litres && s.facts.iter().any(|f| matches!(&f.kind, Kind::Shape(v) if v.len() == 3));
    let power = if deep { 3 } else if area { 2 } else if word(ROUND) || needs(1) && word(ROUND) { 1 } else { return None };
    let n = facts.iter().filter(|f| matches!(f.kind, Kind::Shape(_))).count();
    if n > 2 { return None }
    for f in &mut facts {
        let Kind::Shape(v) = &f.kind else { continue };
        let (x, how) = shape(v, power, word("wall walls"))?;
        let u = Units::from([("m".to_string(), power)]);
        steps.push((f.said.clone(), format!("{how} = {}", show.text(&x, &u))));
        // Tiles of 25 cm by 25 cm: so much area for each
        (f.v, f.u) = (x, match &f.soft { Some(l) => join(&u, &one(l), -1), None => u });
        if deep && litres { f.v = &f.v * &int(1000); f.u = one("l"); steps.push((String::new(), show.text(&f.v, &f.u))) }
        f.soft = None;
        f.kind = Kind::Amount;
    }
    // A slab in a garden is no tile unless one of the two is for each
    (n == 1 || facts.iter().filter(|f| f.rate()).count() >= 1).then_some((facts, steps))
}
/// A product: one amount, and then rates one after the other until the unit is the one that is asked for
pub fn chain(s: &Story) -> Option<Out> {
    if super::common::whole_packs(s).is_some() || super::common::bought(s).is_some() { return None }
    let (facts, first) = flat(s)?;
    if facts.iter().any(|f| f.kind != Kind::Amount || f.rel != 0) || facts.len() > 7 { return None }
    if s.ask.has("total altogether together combined left remain remaining change still more") && facts.iter().filter(|f| f.is_amount() && f.link.is_none() && f.soft.is_none()).count() != 1 { return None }
    if absent(&facts, &s.ask) { return None }
    let show = Show(s);
    let wanted: Vec<Units> = s.ask.u.iter().chain(&s.ask.or).cloned().collect();
    if wanted.is_empty() { return None }
    // "How long is it after 30 minutes" asks for what is there, and not for the change
    if facts.iter().any(|f| f.sign != 0 && f.rate() && f.u.contains_key("s")) && ["is it", "are they", "is he", "is she", "is the"].iter().any(|t| s.ask.says(t)) && !facts.iter().any(|f| f.u.contains_key("$")) { return None }
    // Every fact as an amount or as a rate, or as either
    #[derive(Clone)]
    struct R { amount: Option<(Rat, Units)>, rate: Option<(Rat, Units)>, times: bool }
    let r: Vec<R> = facts.iter().map(|f| {
        let times = thing(&f.u).is_some_and(|n| is(n, "coat time lap layer") && !facts.iter().any(|g| g.u.get(n) == Some(&-1))) && f.link.is_none();
        let whole = (f.v.clone(), f.u.clone());
        if let Some((v, u)) = &f.link { return R { amount: None, rate: Some((&f.v / v, join(&f.u, u, -1))), times: false } }
        if let Some(n) = &f.soft { return R { rate: Some((f.v.clone(), join(&f.u, &one(n), -1))), amount: Some(whole), times: false } }
        if f.is_amount() { R { amount: Some(whole), rate: None, times } } else { R { amount: None, rate: Some(whole), times: false } }
    }).collect();
    struct Walk<'a> { r: &'a [R], wanted: &'a [Units], facts: &'a [Fact], show: Show<'a>, ends: Vec<Out>, larger: bool }
    impl Walk<'_> {
        fn go(&mut self, v: Rat, u: Units, used: u32, steps: &[(String, String)], round: i32) {
            if used.count_ones() as usize == self.r.len() {
                if self.wanted.contains(&u) { self.ends.push(Out { v, u, title: String::new(), steps: steps.to_vec(), notes: vec![], round }) }
                return;
            }
            let larger = self.larger;
            for (k, r) in self.r.iter().enumerate().filter(|(k, _)| used >> k & 1 == 0) {
                let timed = self.wanted.contains(&one("time"));
                let per = r.amount.as_ref().is_some_and(|(_, w)| (w.contains_key("s") || w.contains_key("month")) && self.wanted.contains(&join(&u, w, -1)));
                let show = Show(self.show.0);
                let start = show.text(&v, &u);
                let part = |x: &Rat, w: &Units| show.text(x, w);
                let fact = &self.facts[k];
                let how = |over: bool| if let (Some(n), None) = (&fact.soft, &fact.link) { if over { format!("{} / {}", start, show.text(&fact.v, &fact.u)) } else { format!("{} × {}", if u.contains_key(n) { num(&v) } else { start.clone() }, show.text(&fact.v, &fact.u)) } } else { show.by(&v, &u, fact, over) };
                let mut to = |x: Rat, w: Units, how: String, round: i32| {
                    let mut st = steps.to_vec();
                    st.push((self.facts[k].said.clone(), format!("{how} = {}", self.show.text(&x, &w))));
                    self.go(x, w, used | 1 << k, &st, round);
                };
                if r.times { let a = r.amount.as_ref().unwrap(); to(&v * &a.0, u.clone(), format!("{} × {}", start, num(&a.0)), round); continue }
                // So much for each person and day: the days after the people
                if let (None, Some((x, w))) = (&r.rate, &r.amount) { if per { to(&v / x, join(&u, w, -1), format!("{start} / {}", part(x, w)), round) } else if !w.is_empty() && w.iter().all(|(n, k)| u.get(n).is_some_and(|a| *a <= -*k)) { to(&v * x, join(&u, w, 1), format!("{start} × {}", part(x, w)), round) } continue }
                let Some((x, w)) = &r.rate else { continue };
                if w.contains_key("a day") {
                    // Hours a day turn weeks into hours of work, and hours of work into weeks
                    if u == one("s") { if larger { to(&v / x, u.clone(), format!("{start} / {} of a day", num(x)), round) } else { to(&v * x, u.clone(), format!("{start} × {} of a day", num(x)), round) } }
                    continue;
                }
                let fit = |a: Units| { let mut a = a; if !timed { a.remove("time"); } a };
                let (up, down): (Vec<_>, Vec<_>) = w.iter().partition(|x| *x.1 > 0);
                // A rate stands for what it is a rate of: 3 euros for each kilo turns kilos into euros
                // Nobody sells a part of a pack, a ticket or a pizza
                if !v.is_int() && round == 1 && thing(&u).is_some() { continue }
                if down.iter().any(|(n, k)| u.get(*n).is_some_and(|a| a >= &-**k)) || w.contains_key("time") && u.get("s") == Some(&1) { to(&v * x, fit(join(&u, w, 1)), how(false), 0); }
                else if up.iter().all(|(n, k)| u.get(*n).is_some_and(|a| a >= *k)) { let n = down.iter().any(|(n, _)| thing(&one(n)).is_some()); to(&v / x, fit(join(&u, w, -1)), how(true), n as i32); }
            }
        }
    }
    let size = |u: &Option<Unit>| u.as_ref().filter(|u| u.u == one("s")).map(|u| u.size.clone());
    let mut w = Walk { r: &r, wanted: &wanted, facts: &facts, show: Show(s), ends: vec![], larger: false };
    let whole = r.iter().any(|x| x.amount.is_some() && !x.times);
    for (k, x) in r.iter().enumerate() {
        // The speed of 18 km in 45 minutes is that itself
        if let (false, Some((v, u))) = (whole, &x.rate) { w.go(v.clone(), u.clone(), 1 << k, &[(facts[k].said.clone(), show.text(v, u))], 0) }
        let Some((v, u)) = x.amount.clone().filter(|_| !x.times) else { continue };
        w.larger = match size(&facts[k].unit) { None => true, Some(a) => size(&s.ask.unit).is_some_and(|b| b > a) };
        // Another amount is one too many, unless a rate hides in it
        let st = vec![(facts[k].said.clone(), show.text(&v, &u))];
        w.go(v, u, 1 << k, &st, 0);
    }
    let mut ends = w.ends;
    ends.retain(|e| e.steps.len() > 1 || !whole || !first.is_empty());
    let out = ends.pop()?;
    if ends.iter().any(|e| e.v != out.v || e.u != out.u) { return None }
    let steps = first.into_iter().chain(out.steps.clone()).collect();
    Some(Out { steps, ..out })
}
/// How long until it is there: from the start to the goal, so much with every hour, week or kilometre
pub fn goal(s: &Story) -> Option<Out> {
    let show = Show(s);
    let facts = &s.facts;
    let month = one("month");
    let d = [s.ask.u.as_ref()?, s.ask.or.as_ref().unwrap_or(s.ask.u.as_ref()?), &month].into_iter().take(if s.ask.u.as_ref() == Some(&one("s")) { 3 } else { 2 }).find(|d| d.len() == 1 && facts.iter().any(|f| f.u.get(d.keys().next().unwrap()) == Some(&-1) || f.soft.as_ref() == d.keys().next()))?.clone();
    let mut net = zero();
    let mut n: Option<Units> = None;
    let (mut amounts, mut steps, mut signs, mut full): (Vec<&Fact>, Vec<(String, String)>, Vec<i32>, Option<&Fact>) = (vec![], vec![], vec![], None);
    for f in facts {
        if f.kind == Kind::Share && f.has("full") && full.is_none() { full = Some(f); continue }
        if f.kind != Kind::Amount || f.rel != 0 || f.link.is_some() { return None }
        let u = f.soft.as_ref().map_or(f.u.clone(), |x| join(&f.u, &one(x), -1));
        let rest = join(&u, &d, 1);
        if u != f.u || !f.is_amount() {
            if rest.values().any(|k| *k < 0) || n.as_ref().is_some_and(|n| *n != rest) { return None }
            n = Some(rest);
            let sign = if f.has("out") && f.sign == 0 { -1 } else { f.sign };
            signs.push(sign);
            net = &net + &(&f.v * &int(if sign < 0 { -1 } else { 1 }));
        } else { amounts.push(f) }
    }
    let n = n?;
    if signs.len() > 2 || signs.len() == 2 && signs[0] == signs[1] || net.is_zero() || amounts.iter().any(|f| f.u != n && !(f.u.is_empty() && n == one("$"))) { return None }
    let aim = |f: &Fact| f.asks || f.has("until want wants need needs reach goal bill costs cost total holds hold capacity full invoice") && !f.has("charges plus already");
    let (start, end) = match amounts[..] {
        [a] if full.is_some() => (&a.v * &full?.v, a.v.clone()),
        [a] if net.is_neg() => (a.v.clone(), zero()),
        [a] => (zero(), a.v.clone()),
        [a, b] if a.out_of => (a.v.clone(), b.v.clone()),
        [a, b] if full.is_none() => match (aim(a), aim(b)) { (false, true) => (a.v.clone(), b.v.clone()), (true, false) => (b.v.clone(), a.v.clone()), _ => return None },
        _ => return None,
    };
    // More runs out than comes in, and it is never full
    if net.is_neg() && s.ask.has("full") || !net.is_neg() && s.ask.has("empty") { return None }
    let x = &(&end - &start) / &net;
    if x.is_neg() || x.is_zero() { return None }
    for f in facts { steps.push((f.said.clone(), show.text(&f.v, &f.u))) }
    steps.dedup_by(|a, b| a.0 == b.0);
    steps.iter_mut().for_each(|s| s.1.clear());
    steps.retain(|s| !s.0.is_empty());
    let way = if start.is_zero() { show.text(&end, &n) } else { format!("({} − {})", show.text(&end, &n), show.text(&start, &n)) };
    let by = facts.iter().find_map(|f| f.per.clone().filter(|p| p.u == d));
    let (net, name) = match &by { Some(p) => (&net * &p.size, format!(" for each {}", p.name.trim_end_matches('s'))), None => (net.clone(), String::new()) };
    let each = show.text(&net.abs(), &n);
    if signs.len() == 2 { steps.push(("Together".into(), format!("{each}{name}"))) }
    steps.push(("From the beginning to the end".into(), format!("{} / {}", if net.is_neg() && !end.is_zero() { format!("({} − {})", show.text(&start, &n), show.text(&end, &n)) } else if net.is_neg() { show.text(&start, &n) } else { way }, each)));
    Some(Out { v: x, round: thing(&d).is_some() as i32, u: d, title: String::new(), steps, notes: vec![] })
}
/// Prices times numbers, speeds times hours: what goes together is multiplied, and what stays is added up later
pub fn items(facts: &[Fact], show: &Show, steps: &mut Vec<(String, String)>) -> Option<Vec<Item>> {
    let mut used = vec![false; facts.len()];
    let mut made: Vec<Option<Item>> = facts.iter().enumerate().map(|(k, f)| Some(Item { v: f.v.clone(), u: f.u.clone(), f: k, p: k, by: None })).collect();
    let mut open: Vec<usize> = (0..facts.len()).filter(|k| facts[*k].rate() || facts[*k].speed() || facts[*k].soft.is_some() || facts[*k].link.is_some()).collect();
    if facts.iter().any(|f| f.u.contains_key("a day") ) { return None }
    let mut rounds = 0;
    while !open.is_empty() {
        rounds += 1;
        if rounds > 9 { return None }
        let mut left = vec![];
        for k in open.clone() {
            let f = &facts[k];
            let me = made[k].clone()?;
            let need: Units = match (&f.soft, &f.link) {
                (Some(n), _) => one(n),
                (_, Some((_, u))) => u.clone(),
                _ => me.u.iter().filter(|x| *x.1 < 0).map(|(n, k)| (n.clone(), -k)).collect(),
            };
            let n1 = need.keys().next()?.clone();
            let want = if need.len() == 1 { need.clone() } else { one(&n1) };
            // The number of things in the same part of the sentence, else the only one anywhere
            let near = |t: &dyn Fn(&Fact) -> bool| { let v: Vec<usize> = (0..facts.len()).filter(|j| *j != k && !facts[*j].rate() && facts[*j].kind == Kind::Amount && made[*j].as_ref().is_some_and(|m| m.u == want) && !open.contains(j) && t(&facts[*j])).collect(); v };
            // The price of one kilo of pears has nothing to do with the kilos of apples before it
            let mut found = if f.link.is_some() && f.u == one("$") && !facts.iter().any(|g| g.asks && g.is_amount()) { vec![] } else { near(&|g| g.part == f.part) };
            if f.link.is_some() && f.u == one("$") && found.is_empty() && !facts.iter().any(|g| g.asks && g.is_amount()) { made[k].as_mut()?.by = f.link.clone(); continue }
            if found.is_empty() { found = near(&|g| g.line == f.line) }
            if found.is_empty() { found = near(&|_| true) }
            match found[..] {
                [j] if !used[j] || want == one("s") || want == one("month") => {
                    let d = made[j].clone()?;
                    let v = match &f.link { Some((b, _)) => &(&me.v * &d.v) / b, None => &me.v * &d.v };
                    let after = if f.soft.is_some() || f.link.is_some() { me.u.clone() } else { join(&me.u, &want, 1) };
                    steps.push((if facts[j].said == f.said { f.said.clone() } else { format!("{}; {}", f.said, facts[j].said) }, format!("{} = {}", if me.v == f.v { show.by(&d.v, &want, f, false) } else { format!("{} × {}", num(&d.v), show.text(&me.v, &me.u.iter().filter(|x| *x.1 > 0).map(|(a, b)| (a.clone(), *b)).collect())) }, show.text(&v, &after))));
                    used[j] = true;
                    if after.values().any(|k| *k < 0) { left.push(k) }
                    made[k] = Some(Item { v, u: after, f: k.max(if facts[j].asks { k } else { j }), p: k, by: Some((d.v, want)) });
                }
                [] if f.soft.is_some() => {}
                [] if f.link.is_some() => made[k].as_mut()?.by = f.link.clone(),
                [] => left.push(k),
                _ => return None,
            }
        }
        if left.len() == open.len() {
            // 2400 a month stay an amount for each month, if nothing else is counted
            let [k] = left[..] else { return None };
            if facts.iter().enumerate().any(|(j, f)| j != k && f.kind != Kind::Share) { return None }
            made[k].as_mut()?.u.retain(|_, n| *n > 0);
            break;
        }
        open = left;
    }
    // Coats of paint and the like are no sum
    let mut v: Vec<Item> = made.into_iter().enumerate().filter(|(k, _)| !used[*k]).filter_map(|x| x.1).collect();
    if v.iter().any(|i| thing(&i.u).is_some_and(|n| is(n, "coat time lap layer"))) { return None }
    v.sort_by_key(|i| i.f);
    Some(v)
}
const HUMAN: &str = "person friend child man woman boy girl pupil student passenger visitor guest adult player member employee worker referee coach trainer teacher nurse driver";
/// One amount that changes from sentence to sentence, or several that are added up
pub fn ask_verbs(a: &super::parse::Ask) -> Vec<&'static str> { a.words.iter().filter_map(|w| super::parse::verb(w)).filter(|v| *v != "do").collect() }
/// Some are ill, and the others do what all of them would have done
fn absent(f: &[Fact], ask: &super::parse::Ask) -> bool { ask.has("others each everyone everybody") && f.iter().any(|f| f.verb == "be" && f.has("ill sick absent")) }
/// "What do 3 chairs at 50 euros each cost": each has its price, and nobody shares
fn apiece(ask: &super::parse::Ask) -> bool {
    let w: Vec<String> = ask.said.to_lowercase().split_whitespace().map(|w| w.trim_matches([',', '?', '.']).to_string()).collect();
    w.iter().enumerate().filter(|(_, x)| *x == "each").all(|(k, _)| k > 0 && (is(&w[k - 1], "euro euros dollar dollars pound pounds cent cents pence francs $ € £") || w[k - 1].ends_with(|c: char| c.is_ascii_digit())))
}
fn told_ratio(f: &[Fact]) -> bool { f.iter().any(|f| f.has("ratio")) }
pub fn state(s: &Story) -> Option<Out> {
    // What is needed and what is there of it are no sum, and what is paid is not what is saved
    if super::whom::towards(s) && !(s.ask.mentions("missing short lacking") && s.facts.len() == 3 && s.facts.iter().any(|f| f.rate() || f.soft.is_some())) || super::whom::about_change(s) { return None }
    let show = Show(s);
    let mut steps = vec![];
    let facts: Vec<Fact> = super::settle::settle(halves(&s.facts), &s.ask, &show, &mut steps)?;
    if super::settle::open(&facts) { return None }
    if facts.iter().any(|f| f.kind == Kind::Clock || matches!(f.kind, Kind::Shape(_))) || facts.iter().any(|f| f.has("average") || f.out_of) || s.ask.has("average mean") { return None }
    // "5 % more than we paid. What did we pay": the share is taken of what is asked for
    if facts.iter().any(|f| f.kind == Kind::Share && f.rel != 0 && f.has("than") && f.verb != "be" && ask_verbs(&s.ask).contains(&f.verb)) { return None }
    // Two packs at their prices are compared, and nobody buys both
    if facts.iter().filter_map(|f| f.link.as_ref()).any(|l| facts.iter().any(|f| f.asks && f.u == l.1) && facts.iter().filter(|f| f.link.as_ref().is_some_and(|m| m.1 == l.1)).count() > 1) { return None }
    // Two pens and three pencils for one price: how it is shared among them is not said. Nor is a deposit for the whole box one for each bottle
    if let Some(l) = facts.iter().find_map(|f| f.link.as_ref().filter(|l| f.u == one("$") && !l.0.is_one() && facts.iter().any(|g| g.asks && g.v.is_one() && g.u == l.1))) { if facts.iter().any(|g| !g.asks && g.link.is_none() && g.is_amount() && g.u == one("$") && !g.asks && g.soft.as_ref().is_none_or(|n| !l.1.contains_key(n))) { return None } }
    if facts.iter().filter_map(|f| f.link.as_ref().filter(|_| f.u == one("$")).map(|l| (f, l))).any(|(f, l)| facts.iter().any(|g| g.asks && g.u == l.1) && facts.iter().any(|g| !g.asks && g.line != f.line && g.link.is_none() && g.is_amount() && g.u == one("$") && g.verb == "cost" && !g.label.iter().any(|x| s.ask.label.contains(x)))) { return None }
    // Three of them, or the first two, are things and no money
    if facts.iter().any(|f| f.kind == Kind::Amount && (f.u.is_empty() || f.u == one("$") && f.unit.is_none()) && (f.near[1].first().is_some_and(|w| w == "of") && f.near[1].get(1).is_some_and(|w| w == "them") || f.near[0].first().is_some_and(|w| is(w, "first last"))) && s.ask.u.as_ref() == Some(&one("$"))) { return None }
    // "Half of her 12 cards": of those, and not of what somebody else has
    if facts.windows(2).any(|w| w[0].kind == Kind::Share && w[1].kind == Kind::Amount && w[0].part == w[1].part && w[0].near[1].len() < 4 && w[0].near[1].first().is_some_and(|x| x == "of") && w[1].near[0].iter().rev().eq(&w[0].near[1])) { return None }
    // "3 nights with breakfast", and a price for breakfast: once, or with each of the nights?
    let along = |l: &String| s.ask.words.windows(2).any(|w| w[0] == "with" && super::lex::singular(&w[1]) == *l);
    if facts.iter().any(|f| f.u == one("$") && !f.asks && f.link.is_none() && f.verb == "cost" && f.label.iter().any(along)) && facts.iter().any(|f| f.asks && f.is_amount() && !f.v.is_one()) { return None }
    // "This is 20 less than she needs": what she needs is told by it, and nothing is taken from the 30
    if facts.iter().any(|f| f.rel != 0 && f.mentions("this that which") && f.words.windows(3).any(|w| w[0] == "than" && is(&w[1], "he she they i we you") && verb(&w[2]).is_some())) { return None }
    // What a tenth of them look like does not matter, unless the question is about that
    if facts.iter().any(|f| f.kind == Kind::Share && f.verb == "be" && f.sign == 0 && f.rel == 0 && !f.label.is_empty() && f.label.iter().all(|l| is(l, "red blue green yellow white black brown pink orange purple") && !s.ask.label.contains(l)) && !s.ask.not && !s.ask.has("rest others other neither remaining") && !facts.iter().any(|f| f.has("rest others remainder"))) { return None }
    let colour = |w: &str| is(w, "red blue green yellow white black brown pink orange purple");
    if facts.len() > 2 && facts.iter().any(|f| f.verb == "be" && !f.asks && f.said.rsplit(' ').next().is_some_and(colour) && facts.iter().all(|g| g.line != f.line || g.said == f.said)) && !s.ask.words.iter().any(|w| colour(w)) && !s.ask.not && !s.ask.has("rest others other neither remaining") && !facts.iter().any(|f| f.has("rest others remainder")) { return None }
    // Who works in the shop, told in the middle of something else
    if facts.iter().skip(1).any(|f| f.verb == "be" && !f.asks && f.link.is_none() && f.kind == Kind::Amount && thing(&f.u).is_some_and(|n| is(n, "employee worker") && !s.ask.label.iter().any(|l| l == n) && facts.iter().all(|g| std::ptr::eq(g, f) || g.line != f.line && !g.u.contains_key(n) && !g.label.iter().any(|l| l == n)))) { return None }
    // "2 km more on every following day": the days are added up one by one, and not only the first two
    const DAYS: &str = "day week month year hour minute night morning evening lesson round lap turn time monday tuesday wednesday thursday friday saturday sunday";
    if facts.iter().any(|f| f.rel != 0 && !f.rate() && !f.speed() && f.words.iter().enumerate().any(|(k, w)| is(w, "each every per") && f.words[k + 1..].iter().take(3).any(|d| is(d, DAYS)))) || facts.iter().any(|f| f.rel != 0 && !f.rate() && !f.speed() && f.has("following next") && f.has("each every daily weekly monthly")) { return None }
    // 60 % of the seats are taken and four more people get on: they take seats, and make none free
    if s.ask.has("free empty") && facts.iter().any(|f| f.kind == Kind::Share) && facts.iter().any(|f| f.is_amount() && !f.asks && (f.sign > 0 || f.rel > 0)) { return None }
    // Above and below are places on a ladder and no sum of steps
    if ask_place(&s.ask) { return None }
    // How many more can come: what is there is no reason to add
    if s.ask.says("how many more can") { return None }
    // 160 of something are no euros
    if s.ask.u.as_ref() == Some(&one("$")) && facts.iter().any(|f| f.is_amount() && f.u.is_empty() && !f.asks && f.link.is_none() && facts.iter().any(|g| g.is_amount() && thing(&g.u).is_some() && g.line == f.line && g.verb == f.verb)) { return None }
    // What is saved is a difference, and no day is as good as another if one of them is named
    if s.ask.has("save saved saving") && s.ask.has("much") && !facts[1..].iter().all(|f| f.verb == "spend") && facts.iter().filter(|f| f.u == one("$") && f.verb != "save").count() > 1 { return None }
    if facts.iter().any(|f| f.rate() && f.u.contains_key("s")) && facts.iter().any(|f| f.kind == Kind::Times && f.label.iter().any(|l| is(l, "monday tuesday wednesday thursday friday saturday sunday weekend weekends"))) { return None }
    // What is saved is the discount and not the price
    if s.ask.has("save saved saving discount") && facts.iter().any(|f| f.kind == Kind::Share && f.rel < 0) || moves(&s.ask).is_some() && facts.iter().any(|f| f.kind == Kind::Share && !f.said.to_lowercase().contains(" of what ")) { return None }
    let goes = super::whom::directions(&facts, &s.ask)?;
    let mut items = items(&facts, &show, &mut steps)?;
    let ask = &s.ask;
    // "At each of 5 stops 4 people get on and 1 gets off": the one gets off at every stop too
    if items.iter().any(|i| i.by.as_ref().is_some_and(|b| facts[i.f].has("each every") || !facts.iter().any(|g| g.is_amount() && g.u == b.1 && g.line == facts[i.f].line)) && items.iter().any(|j| j.f != i.f && j.by.is_none() && facts[j.f].kind == Kind::Amount && facts[j.f].line == facts[i.f].line && facts[j.f].sign * facts[i.f].sign < 0)) { return None }
    // "Each of 4 players gets 7 cards": those are gone from the pack
    if ask.has("left remain remains remaining over") && facts.iter().any(|f| f.verb == "get" && f.sign > 0 && f.has("each every everyone everybody") && f.is_amount()) || ask.has("left remain remains remaining over") && items.iter().any(|i| i.by.as_ref().is_some_and(|b| thing(&b.1).is_some_and(|n| is(n, PEOPLE))) && facts[i.f].verb == "get" && facts[i.f].sign > 0) { return None }
    // "80 % full with 48 passengers": the 48 are the 80 %
    if facts.iter().any(|f| f.has("full") && f.kind == Kind::Share && facts.iter().any(|g| g.is_amount() && g.part == f.part)) { return None }
    if absent(&facts, ask) { return None }
    if ask.has("missing short") && facts.iter().any(|f| f.u.contains_key("$")) || told_ratio(&facts) { return None }
    if ask.has("old") && facts.iter().any(|f| f.kind == Kind::Share) { return None }
    if ask.u.is_none() && ask.noun.is_none() && !ask.has("many much left") || facts.iter().any(|f| f.kind == Kind::Share && (f.per.is_some() || f.has("every each daily yearly annually monthly"))) { return None }
    let asked = ask.noun.as_deref();
    // People among whom something is shared
    let each = ask.has("everyone everybody") || ask.has("each") && !apiece(ask) || ask.says("per person") || ask.says("per head") || ask.says("one person") || facts.iter().any(|f| f.has("share shares shared split splits divide divides divided cut sawn pours pour"));
    // "How heavy is a slice"
    let piece = items.iter().position(|i| facts[i.f].asks && i.v.is_one() && thing(&i.u).is_some() && facts.iter().any(|g| !g.asks && g.u == i.u && g.is_amount() && !g.v.is_one()));
    let each = each || piece.is_some();
    if let Some(k) = piece { items.remove(k); }
    let measured = |i: &Item| facts[i.f].kind == Kind::Amount;
    // A price with a discount of its own among other prices
    for k in 1..items.len() {
        let (a, b) = (items[k - 1].clone(), items[k].clone());
        let (f, g) = (&facts[a.f], &facts[b.f]);
        if g.kind != Kind::Share || f.kind != Kind::Amount || a.u != one("$") || f.part != g.part || facts.iter().all(|x| x.part == f.part) || g.rel >= 0 { continue }
        let x = &int(1) + &(&b.v * &int(g.rel as i64));
        let v = &a.v * &x;
        steps.push((g.said.clone(), format!("{} × {} = {}", num(&x), show.text(&a.v, &a.u), show.text(&v, &a.u))));
        items[k - 1].v = v;
        items.remove(k);
        break;
    }
    let first = items.iter().find(|i| measured(i) && !i.u.is_empty()).or_else(|| items.iter().find(|i| measured(i)))?;
    let mut u = first.u.clone();
    if let Some(w) = ask.u.as_ref().filter(|w| items.iter().any(|i| measured(i) && i.u == **w)) { u = w.clone() }
    let mut by: Option<(Rat, String)> = None;
    if each {
        let all: Vec<usize> = (0..items.len()).filter(|k| measured(&items[*k]) && thing(&items[*k].u).is_some() && (items[*k].u != u || items.iter().filter(|i| measured(i) && i.u == u).count() > 1 && is(thing(&items[*k].u).unwrap(), PEOPLE)) && facts[items[*k].f].rel == 0).collect();
        match all[..] {
            [k] => { let i = items.remove(k); if u == i.u { u = items.iter().find(|i| measured(i))?.u.clone() } by = Some((i.v.clone(), facts[i.f].said.clone())) }
            [] => {
                let d = items.iter().filter_map(|i| i.by.clone()).find(|b| thing(&b.1).is_some_and(|n| is(n, PEOPLE)) && ask.has("each everyone everybody person"));
                if let Some(d) = d { by = Some((d.0, String::new())) }
            }
            _ => return None,
        }
    }
    // 3 red, 5 green and twice as many yellow balls
    if u.is_empty() { if let Some(w) = ask.u.as_ref().filter(|w| thing(w).is_some_and(|n| facts.iter().any(|f| f.label.iter().any(|l| l == n)))) { u = w.clone() } }
    // Seats and those who sit on them
    let sits = |a: &Units| ask.has("free empty left") && thing(&u) == Some("seat") && thing(a).is_some_and(|n| is(n, "ticket person passenger visitor spectator guest student pupil"));
    let shares_with = facts.iter().any(|f| f.has("share shares shared split splits") && f.has("with")) || s.facts.is_empty();
    // Two more people are no toys
    let kinds = |a: &Units| thing(a).is_some_and(|n| !is(n, HUMAN) || asked.is_some_and(|q| is(q, HUMAN))) && asked.is_some_and(|n| is(n, KINDS)) && thing(&u).is_some() && (asked != thing(&u) || asked.is_some_and(|q| a.keys().all(|n| kind(n, q))));
    // Legs are no cows
    if let (Some(a), Some(b)) = (ask.u.as_ref().and_then(thing), thing(&u)) { if a != b && !is(a, KINDS) && !is(b, KINDS) && !is(b, PEOPLE) { return None } }
    if ask.u.as_ref().is_some_and(|w| *w != u && (thing(w).is_none() || thing(&u).is_none())) && ask.or.as_ref() != Some(&u) { return None }
    // Three times as old as somebody some day is an equation, and two who work at once need less time than one
    if facts.iter().any(|f| f.asks && f.kind == Kind::Times) || u == one("s") && ask.has("both together") { return None }
    if items.len() < 2 && by.is_none() && facts[items[0].f].sign != 0 && u != one("$") && ["is it", "are they", "is he", "is she", "is the"].iter().any(|t| ask.says(t)) { return None }
    // A number alone in the question counts something that the story did not say
    if facts.iter().any(|f| f.asks && f.u.is_empty() && f.kind == Kind::Amount) && !u.is_empty() { return None }
    // Three of them are things and no money, and a price that doubles is none of eggs
    if u == one("$") && facts.iter().any(|f| f.u.is_empty() && f.kind == Kind::Amount && f.has("them ones broken") && f.near[1].first().is_some_and(|w| is(w, "of ones were are"))) { return None }
    if u != one("$") && facts.iter().any(|f| f.has("price prices cost costs salary wage rent")) { return None }
    // A number alone is so many of the things, but no length and no time
    if thing(&u).is_none() && u != one("$") && !u.is_empty() && items.iter().any(|i| measured(i) && i.u.is_empty()) { return None }
    // What the question itself gives is not what it asks for
    if ask.u.as_ref() == Some(&u) && facts.iter().any(|f| !f.asks && f.is_amount()) && !ask.has("left remain remains remaining") && items.iter().any(|i| facts[i.f].asks && measured(i) && i.by.is_none() && i.u == u) { return None }
    if items.iter().any(|i| measured(i) && i.u != u && !i.u.is_empty() && !kinds(&i.u) && !sits(&i.u)) { return None }
    // ---------- the changes, one after the other ----------
    let total = ask.has("altogether total combined overall together") || ["in both", "on both"].iter().any(|t| ask.says(t)) || ask.says("in all");
    let change = asked == Some("change") || ask.has("change") || ask.says("get back");
    // Change is given on money that was handed over or was there. One price less another price is none
    const HANDED: &str = "note notes bill bills banknote banknotes coin coins pay pays paid paying hand hands handed handing give gives gave giving has had have having with";
    let hand = |f: &Fact| f.u == one("$") && f.is_amount() && !f.asks && f.said.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| is(w, HANDED));
    if change && u == one("$") && !facts.iter().any(hand) { return None }
    let left = ask.has("left keep remain remains remaining still missing free empty rest over now then finally") || change || ["does he have", "does she have", "do i have", "do we have", "do they have", "are there", "does it have"].iter().any(|t| ask.says(t)) && facts.iter().any(|f| f.kind == Kind::Share && f.sign < 0) || facts.iter().any(|f| f.asks && f.has("after")) || ask.has("fine intact usable good unbroken okay") && facts.iter().any(|f| f.sign < 0);
    let before = ask.has("before original originally initially beginning start without before net") || ask.says("at first") || ask.has("did were was") && (ask.has("have") || ask.says("were there") || ask.says("was there")) && facts.last().is_some_and(|f| f.has("left now") && f.verb == "be" && f.kind == Kind::Amount) || once(&facts, ask);
    let mut st: Option<Line> = None;
    let mut whole: Option<Line> = None;
    // What a share is a share of, if nobody says so: what was there before the first of them
    let mut there: Option<Line> = None;
    let mut parts: Vec<(Vec<String>, Line, i32, usize)> = vec![];
    let mut last: Option<Rat> = None;
    let mut filled = false;
    if before { st = Some((zero(), int(1))); whole = st.clone(); there = st.clone(); }
    // What was paid with, or what somebody has, stands at the beginning
    let pays = |i: &Item| { let f = &facts[i.f]; i.u == one("$") && measured(i) && (f.verb == "pay" && f.has("with") || f.asks && f.has("from of") || change && f.verb == "give" || f.verb == "be" && f.has("have has had") && !f.has("i've")) };
    if change || left && u == one("$") { if let Some(k) = items.iter().position(pays) { let i = items.remove(k); items.insert(0, i) } }
    let money = items.len() > 1 && (change || left) && u == one("$") && pays(&items[0]);
    // The share is off a price, or it is on top of one, and never off what is left of the money
    if money && items[1..].iter().any(measured) && items.iter().any(|i| facts[i.f].kind == Kind::Share && { let (up, down) = way(&facts[i.f]); up != down }) && !facts.iter().all(|f| f.part == facts[0].part || f.kind != Kind::Share) { return None }
    let line = |l: &Line| if l.1.is_zero() { show.text(&l.0, &u) } else if l.0.is_zero() { format!("{} × x", num(&l.1)) } else { format!("{} × x {} {}", num(&l.1), if l.0.is_neg() { "−" } else { "+" }, num(&l.0.abs())) };
    let plain = |v: &Rat| num(&show.pair(v, &u, false).0);
    let add = |a: &Line, b: &Rat| (&a.0 + b, a.1.clone());
    let mul = |a: &Line, b: &Rat| (&a.0 * b, &a.1 * b);
    let taken = |f: &Fact| if f.sign == 0 && left && !filled_(&facts) && is(f.verb, "take use need occupy") && facts[0].verb == "be" && !f.asks { -1 } else { f.sign };
    for i in &items {
        let f = &facts[i.f];
        let said = f.said.clone();
        match f.kind {
            Kind::Amount => {
                let had = f.verb == "be" || f.sign == 0 || st.is_none();
                if f.has("but") && f.has("all") {
                    // All but 9 die
                    st = Some((i.v.clone(), zero()));
                    there = st.clone();
                    steps.push((said, format!("{} are left", num(&i.v))));
                } else if parts.is_empty() && !f.than.is_empty() { return None
                } else if f.rel != 0 && (f.sign == 0 || !f.than.is_empty() || parts.last().is_some_and(|p| facts[p.3].verb == f.verb)) && !parts.is_empty() && !(f.has("it") && f.verb == "be") {
                    let back = turned(f, &parts, ask);
                    let (to, rel, whose) = match back { Some(p) => (p, -f.rel, f.than.clone()), None => (refers(f, &parts)?, f.rel, f.label.clone()) };
                    // "A book costs 5 more and a bag 10 more": than the pen, or than the book?
                    if u == one("$") && f.than.is_empty() && f.verb == "cost" && parts.last().is_some_and(|p| facts[p.3].rel != 0 && facts[p.3].line == f.line && facts[p.3].than.is_empty()) { return None }
                    let v = add(&to, &(&i.v * &int(rel as i64)));
                    steps.push((said, format!("{} {} {} = {}", line(&to), if rel > 0 { "+" } else { "−" }, plain(&i.v), line(&v))));
                    parts.push((whose, v, 0, i.f));
                } else if before && had && last.is_none() && (f.verb == "be" || matches!(f.verb, "cost" | "leave" | "have" | "pay" | "keep")) { last = Some(i.v.clone()); steps.push((said, format!("x is what is asked for, and in the end it is {}", show.text(&i.v, &u)))) }
                else if st.is_none() { st = Some((i.v.clone(), zero())); whole = st.clone(); there = st.clone(); parts.push((f.label.clone(), (i.v.clone(), zero()), f.sign, i.f)); if i.by.is_none() { steps.push((said, show.text(&i.v, &u))) } }
                else {
                    // The verb speaks of the things, and the money for them goes the other way: who buys 4 pays for them. For what is
                    // found, made or collected nobody says which way it goes
                    let verbs = [facts[i.p].verb, f.verb];
                    let priced = u == one("$") && i.by.is_some();
                    let any = |l: &str| verbs.iter().any(|v| is(v, l));
                    let comes = if !priced { None } else if change { Some(-1) } else if any("sell earn") { Some(1) } else if any("buy pay spend") { Some(-1) } else if is(verbs[0], "get receive") { Some(1) } else { None };
                    // Lawns that somebody mows are paid to him, and burgers that he eats are not
                    if priced && comes.is_none() && left && f.sign == 0 && !any("cost charge eat drink order need want take use rent ride visit be go drive travel send print stay") || priced && comes.is_none() && any("find make win collect") { return None }
                    let own = goes[i.p].or(goes[i.f]);
                    // Money goes away only by a verb that says so
                    if money && comes.is_none() && own.is_none() && f.sign == 0 && !is(f.verb, AWAY) { return None }
                    let sign = if let Some(s) = own.or(comes) { s } else if money && (f.sign <= 0 || !is(f.verb, GAIN)) { -1 } else if f.rel != 0 && f.sign == 0 { f.rel } else if f.rel != 0 && f.verb == "get" { f.rel } else { taken(f) };
                    // What is spent first and what is spent then are spent together
                    let gone = u == one("$") && !left && parts.first().is_some_and(|p| p.2 < 0 && facts[p.3].verb == f.verb);
                    parts.push((f.label.clone(), (i.v.clone(), zero()), sign, i.f));
                    let sign = if gone { 1 } else { sign };
                    if sign != 0 { let a = st.clone()?; let b = add(&a, &(&i.v * &int(sign as i64))); steps.push((said, format!("{} {} {} = {}", line(&a), if sign > 0 { "+" } else { "−" }, show.text(&i.v, &u), line(&b)))); st = Some(b); there = st.clone() }
                    else if i.by.is_none() { steps.push((said, show.text(&i.v, &u))) }
                }
            }
            Kind::Times => {
                if f.rel != 0 || parts.is_empty() || f.than.is_empty() && f.has("both together combined all everyone others") { return None }
                if let Some(p) = turned(f, &parts, ask) {
                    let v = (&p.0 / &i.v, &p.1 / &i.v);
                    steps.push((said, format!("{} / {} = {}", line(&p), num(&i.v), line(&v))));
                    parts.push((f.than.clone(), v, 0, i.f));
                    continue;
                }
                let to = refers(f, &parts)?;
                let v = mul(&to, &i.v);
                steps.push((said, format!("{} × {} = {}", num(&i.v), line(&to), line(&v))));
                // "Her sister takes twice as many" is taken as well
                let sign = if st.is_some() && parts.last().is_some_and(|p| p.2 != 0) { taken(f) } else { 0 };
                if sign != 0 { let (a, d) = (st.clone()?, mul(&v, &int(sign as i64))); let b = (&a.0 + &d.0, &a.1 + &d.1); steps.push((String::new(), format!("{} {} {} = {}", line(&a), if sign > 0 { "+" } else { "−" }, line(&v), line(&b)))); st = Some(b); there = st.clone() }
                parts.push((f.label.clone(), v, sign, i.f));
            }
            Kind::Share => {
                let a = st.clone()?;
                // "That is 25 % of what he needs": the whole is what he needs, and nothing is taken from the 60 that he has
                let told = f.near[0].first().is_some_and(|w| is(w, "is was are were only already just exactly about")) && f.near[0].iter().any(|w| is(w, "that this which it"));
                if told && f.said.to_lowercase().contains(" of what ") {
                    if items.len() != 2 || !a.1.is_zero() || f.rel != 0 || !(is(f.verb, "need want be have earn owe") || ask_verbs(ask).contains(&f.verb)) { return None }
                    let all = &a.0 / &i.v;
                    steps.push((said, format!("{} / {} = {}", show.text(&a.0, &u), num(&i.v), show.text(&all, &u))));
                    let more = ask.has("still left more missing remain remains remaining");
                    let same = ask_verbs(ask).contains(&f.verb) || f.has("have has had") && ask.has("have had");
                    if !more { return if same { Some(Out { v: all, u: u.clone(), title: "Altogether".into(), steps, notes: vec![], round: 0 }) } else { None } }
                    let v = &all - &a.0;
                    if v.is_neg() { return None }
                    steps.push((String::new(), format!("{} − {} = {}", show.text(&all, &u), show.text(&a.0, &u), show.text(&v, &u))));
                    return Some(Out { v, u: u.clone(), title: if is(f.verb, "need want") { "Still needed" } else { "Left" }.into(), steps, notes: vec![], round: 0 });
                }
                let (up, down) = way(f);
                // "It is reduced by 25 % and then by another 10 %": the same again, of what is there by then
                let same = !up && !down && f.near[0].iter().any(|w| w == "by");
                // "And then trimmed by 5 %": a verb that is not known here says neither
                if same && !f.near[0].iter().all(|w| is(w, "by and then also again later a another an further additional extra")) { return None }
                let (up, down) = if same { facts[..i.f].iter().rev().find(|g| g.kind == Kind::Share && g.line == f.line).map_or((false, false), way) } else { (up, down) };
                if same && !up && !down { return None }
                let other = f.rel != 0 && !f.has("it") && !parts.is_empty() && parts.last().is_some_and(|p| facts[p.3].verb == f.verb) && !f.label.is_empty() && !f.has("sale");
                if f.has("interest") || f.near[0].first().is_some_and(|w| w == "at") && !down && !up || up && down && f.rel == 0 { return None }
                if other {
                    let to = refers(f, &parts)?;
                    let k = &int(1) + &(&i.v * &int(f.rel as i64));
                    let v = mul(&to, &k);
                    steps.push((said, format!("{} × {} = {}", num(&k), line(&to), line(&v))));
                    parts.push((f.label.clone(), v, 0, i.f));
                } else if f.has("full") {
                    if filled || parts.len() > 1 { return None }
                    filled = true;
                    let v = mul(&a, &i.v);
                    steps.push((said, format!("{} × {} = {}", num(&i.v), line(&a), line(&v))));
                    st = Some(v);
                    there = st.clone();
                } else if !up && !down && items.len() == 2 && f.verb == "be" && f.has("that this which") && !f.than.is_empty() && (f.has("of") || f.has("much many")) && (f.than.iter().any(|t| ask.label.contains(t)) || is(&f.than[0], "income salary wage") && ask.words.iter().any(|w| verb(w) == Some("earn"))) {
                    // 780 euros, that is 30 % of what is asked for
                    let v = (&a.0 / &i.v, &a.1 / &i.v);
                    steps.push((said, format!("{} / {} = {}", line(&a), num(&i.v), line(&v))));
                    st = Some(v);
                } else if !up && !down && f.verb == "be" && f.rel == 0 && f.mentions("that this which") && f.said.contains(" as much as ") && f.near[0].iter().all(|w| is(w, "that this which is only already just exactly about")) {
                    // "Ann has 30. That is 60 % of what Ben has": Ben has more than she has
                    if items.len() != 2 || f.label.is_empty() || !f.label.iter().all(|l| ask.label.contains(l)) { return None }
                    let v = (&a.0 / &i.v, &a.1 / &i.v);
                    steps.push((said, format!("{} / {} = {}", line(&a), num(&i.v), line(&v))));
                    st = Some(v);
                } else if f.verb == "be" && !up && !down && f.near[1].first().is_some_and(|w| w == "of") && f.near[0].iter().any(|w| is(w, "that this which")) && f.near[0].iter().all(|w| is(w, "that this which is was are were only already just exactly about")) {
                    // "We drove 240 km. That is two thirds of the way": the share is told of what there is, and nothing is taken
                    return None;
                } else if up || down {
                    let k = &int(1) + &(&i.v * &int(if up { 1 } else { -1 }));
                    let v = mul(&a, &k);
                    steps.push((said, format!("{} × {} = {}", num(&k), line(&a), line(&v))));
                    st = Some(v);
                    there = st.clone();
                } else {
                    let rest = f.near.iter().flatten().any(|w| is(w, "rest remaining remainder left others"));
                    // All that is left when 3 are red and 5 are blue
                    if rest && i.v.is_one() && facts[i.f].near[1].is_empty() {
                        let own: Vec<&Line> = parts.iter().skip(1).filter(|p| p.2 == 0).map(|p| &p.1).collect();
                        let v = own.iter().fold(a.clone(), |x, p| (&x.0 - &p.0, &x.1 - &p.1));
                        if v.0.is_neg() || parts.is_empty() { return None }
                        steps.push((said, format!("{} = {}", std::iter::once(&a).chain(own).map(line).collect::<Vec<_>>().join(" − "), line(&v))));
                        st = Some((&a.0 - &v.0, &a.1 - &v.1));
                        parts.push((f.label.clone(), v, 2, i.f));
                        continue;
                    }
                    // "Then a third" can be a third of the rest or of everything
                    if !rest && f.has("then") && parts.len() > 1 { return None }
                    // 10 % on Monday and 10 % on Tuesday: of what is there on Tuesday, or of all that was there once?
                    if !rest && parts.iter().any(|p| facts[p.3].kind == Kind::Share) && f.has("monday tuesday wednesday thursday friday saturday sunday january february march april may june july august september october november december day week month year hour morning afternoon evening later again afterwards second next") { return None }
                    // A third of the women
                    let inner = parts.iter().filter(|p| p.2 == 2 && f.than.iter().any(|t| p.0.contains(t))).map(|p| p.1.clone()).next();
                    if let Some(to) = inner {
                        let v = mul(&to, &i.v);
                        steps.push((said, format!("{} × {} = {}", num(&i.v), line(&to), line(&v))));
                        parts.push((f.label.clone(), v, 3, i.f));
                        continue;
                    }
                    // "He earns 2000 and spends 40 % on rent and 25 % on food": both are shares of the 2000, which he got and did not lose
                    let of = if rest { a.clone() } else { there.clone()? };
                    let v = mul(&of, &i.v);
                    let b = (&a.0 - &v.0, &a.1 - &v.1);
                    steps.push((said, format!("{} × {} = {}, and {} stay", num(&i.v), line(&of), line(&v), line(&b))));
                    st = Some(b);
                    parts.push((f.label.clone(), v, 2, i.f));
                }
            }
            _ => return None,
        }
    }
    let a = st?;
    if a.1.is_zero() && a.0.is_neg() && u != one("deg") { return None }
    let given = |v: &Rat| facts.iter().any(|f| f.v == *v && f.is_amount()) && !steps.iter().any(|s: &(String, String)| s.1.contains(" = "));
    if items.len() < 2 && by.is_none() && !facts[0].has("but") && items[0].by.is_none() { return None }
    let done = |v: Rat, title: &str, steps: Vec<(String, String)>| Some(Out { v, u: u.clone(), title: title.into(), steps, notes: vec![], round: 0 });
    if before {
        // The way back from the end
        let end = last?;
        if a.1.is_zero() || parts.iter().any(|p| p.2 == 0) || (&end - &a.0).is_neg() || parts.iter().any(|p| facts[p.3].asks) { return None }
        let v = &(&end - &a.0) / &a.1;
        steps.push((String::new(), format!("{} = {}, and so x = {}", line(&a), show.text(&end, &u), show.text(&v, &u))));
        return done(v, "At first", steps);
    }
    if by.is_some() || shares_with {
        let (n, said) = by.clone().unwrap_or((int(2), String::new()));
        if by.is_none() && facts.iter().any(|f| f.has("friends brothers sisters children")) || n.is_zero() || !n.is_int() { return None }
        // "Two pens and a pencil cost 5, a pencil costs 1": the price of the one is in that of the other, and nobody shares them
        if parts.len() > 1 && u == one("$") && parts.iter().all(|p| facts[p.3].verb == "cost") && !facts.iter().any(|f| f.has("share shares shared split splits divide divided")) && !ask.has("each everyone everybody person share split") { return None }
        // More than one amount is added up before it is shared
        // 35 at first and 11 left: the difference is what was spent
        let spent = parts.len() == 2 && facts[parts[1].3].near[1].first().is_some_and(|w| w == "left") && !facts[parts[0].3].has("left");
        // What is paid now is part of the price, and the rest is shared
        let rest = facts.iter().any(|f| f.has("rest remainder remaining")) && parts.iter().all(|p| facts[p.3].kind == Kind::Amount);
        if !spent && !rest && parts.iter().any(|p| facts[p.3].verb == "pay") && parts.iter().any(|p| facts[p.3].verb != "pay") { return None }
        let sum = if rest && parts.len() > 1 { let v = parts[1..].iter().fold(parts[0].1.0.clone(), |x, p| &x - &p.1.0); if v.is_neg() { return None } steps.push((String::new(), format!("{} = {}", parts.iter().map(|p| plain(&p.1.0)).collect::<Vec<_>>().join(" − "), show.text(&v, &u)))); v } else if spent { let v = &parts[0].1.0 - &parts[1].1.0; if v.is_neg() { return None } steps.push((String::new(), format!("{} − {} = {}", plain(&parts[0].1.0), plain(&parts[1].1.0), show.text(&v, &u)))); v } else if parts.iter().all(|p| p.2 <= 0 && facts[p.3].kind == Kind::Amount) && parts.len() > 1 { parts.iter().fold(zero(), |x, p| &x + &p.1.0) } else { a.0.clone() };
        let v = &sum / &n;
        steps.push((said, format!("{} / {} = {}", show.text(&sum, &u), num(&n), show.text(&v, &u))));
        return done(v, "Each", steps);
    }
    let named = |p: &(Vec<String>, Line, i32, usize)| ask.label.iter().any(|l| p.0.contains(l) && asked != Some(l.as_str()) || p.0.contains(l) && thing(&u) != Some(l.as_str()) && parts.iter().filter(|q| q.0.contains(l) && !facts[q.3].asks).count() == 1);
    if asked == Some("share") || asked == Some("percent") {
        let w = whole?;
        if w.0.is_zero() || !left { return None }
        let v = &a.0 / &w.0;
        steps.push((String::new(), format!("{} / {} = {v}", num(&a.0), num(&w.0))));
        return Some(Out { v, u: if asked == Some("percent") { one("%") } else { Units::new() }, title: "Left".into(), steps, notes: vec![], round: 0 });
    }
    if ask.not && (total || filled) { return None }
    // "How many slices were eaten" asks for those, and not for what is there after it
    let verbs = ask_verbs(ask);
    let deed = |p: &(Vec<String>, Line, i32, usize)| p.2 != 0 && verbs.contains(&facts[p.3].verb);
    let deeds = u != one("$") && parts.iter().any(deed) && !parts.iter().all(deed);
    if total {
        // What came and what went is no sum
        let same = parts.iter().all(|p| p.2 != 2) && (parts.iter().all(|p| facts[p.3].sign >= 0) || parts.iter().all(|p| facts[p.3].verb == facts[parts[0].3].verb));
        if deeds || !same || parts.len() < 2 && items.len() < 2 || u == one("s") && ask.has("together") { return None }
        // "After 2 hours it is 24 cm long" says something new about the same thing
        if parts.iter().enumerate().any(|(k, p)| k > 0 && p.2 == 0 && facts[p.3].verb == "be" && facts[p.3].has("it")) { return None }
        // 6 euros off, or a voucher
        let off = |p: &(Vec<String>, Line, i32, usize)| p.2 < 0 && (facts[p.3].rel < 0 && facts[p.3].than.is_empty() || facts[p.3].verb == "deduct");
        if parts.first().is_some_and(off) { return None }
        let sum = if parts.len() > 1 { parts.iter().fold(zero(), |x, p| if off(p) { &x - &p.1.0 } else { &x + &p.1.0 }) } else { a.0.clone() };
        // A discount or a tip after the sum
        let after = if parts.len() > 1 && items.iter().any(|i| facts[i.f].kind == Kind::Share && !parts.iter().any(|p| p.3 == i.f)) { return None } else { sum };
        if parts.len() > 1 { steps.push((String::new(), format!("{} = {}", parts.iter().map(|p| if off(p) { format!("− {}", plain(&p.1.0)) } else { plain(&p.1.0) }).collect::<Vec<_>>().join(" + ").replace("+ −", "−"), show.text(&after, &u)))) }
        return done(after, "Altogether", steps);
    }
    // Who sits on the seats that are not empty
    if thing(&u) == Some("seat") && ask.u.as_ref().and_then(thing).is_some_and(|n| is(n, "person passenger visitor spectator guest student pupil")) {
        let [a, b] = &parts[..] else { return None };
        if !facts[b.3].has("empty free unoccupied") || !b.1.1.is_zero() { return None }
        let v = &a.1.0 - &b.1.0;
        steps.push((String::new(), format!("{} − {} = {}", num(&a.1.0), num(&b.1.0), num(&v))));
        return Some(Out { v, u: ask.u.clone()?, title: "Result".into(), steps, notes: vec![], round: 0 });
    }
    // 45 are needed and 36 are there
    if let ([a, b], true) = (&parts[..], ask.has("missing short lacking")) {
        if !is(facts[a.3].verb, "need want") || b.2 != 0 || !b.1.1.is_zero() { return None }
        let v = &a.1.0 - &b.1.0;
        if v.is_neg() { return None }
        steps.push((String::new(), format!("{} − {} = {}", plain(&a.1.0), plain(&b.1.0), show.text(&v, &u))));
        return done(v, "Missing", steps);
    }
    if left && !filled && !ask.not {
        if parts.len() > 1 && parts[1..].iter().any(|p| p.2 == 0) { return None }
        return done(a.0, if change { "Change" } else if u == one("$") && verbs.contains(&"cost") && !ask.mentions("left remain remains") { "Price" } else { "Left" }, steps);
    }
    if filled { let w = whole?; return if ask.has("missing empty free unoccupied") || ask.says("fill it") { let v = &w.0 - &a.0; steps.push((String::new(), format!("{} − {} = {}", num(&w.0), num(&a.0), show.text(&v, &u)))); done(v, "Missing", steps) } else { done(a.0, "Left", steps) } }
    // What was found is no answer to what somebody has then, nor a rise to how warm it is
    let did = |p: &(Vec<String>, Line, i32, usize)| p.2 != 1 && u != one("deg") || p.2 == 0 || ask.words.iter().any(|w| verb(w) == Some(facts[p.3].verb));
    let hit: Vec<_> = parts.iter().enumerate().filter(|(k, p)| did(p) && !(*k == 0 && parts.iter().any(|q| q.2.abs() == 1 && q.3 != p.3)) && (*k > 0 || p.2 == 0 && !parts.iter().any(|q| q.2 == 2)) && named(p)).map(|p| p.1).collect();
    // Of two that fit, the one that more words speak of
    let score = |p: &&(Vec<String>, Line, i32, usize)| ask.label.iter().filter(|l| p.0.contains(l)).count();
    let best = hit.iter().map(score).max().unwrap_or(0);
    let hit: Vec<_> = hit.into_iter().filter(|p| score(p) == best).collect();
    // Three blue ones and four more blue ones
    let all: Vec<_> = parts.iter().filter(|p| named(p)).collect();
    if let (true, hit) = (all.iter().any(|p| p.2 == 1), &all) { if hit.len() > 1 && !ask.not && hit[0].2 == 0 && hit[1..].iter().all(|p| p.2.abs() == 1) && hit.iter().all(|p| p.1.1.is_zero()) && parts.iter().all(|p| hit.iter().any(|h| h.3 == p.3) || p.2 == 0) {
        let v = hit.iter().fold(zero(), |x, p| &x + &(&p.1.0 * &int(if p.2 < 0 { -1 } else { 1 })));
        steps.clear();
        for p in hit { steps.push((facts[p.3].said.clone(), show.text(&p.1.0, &u))) }
        steps.push((String::new(), format!("{} = {}", hit.iter().map(|p| format!("{}{}", if p.2 < 0 { "− " } else { "" }, plain(&p.1.0))).collect::<Vec<_>>().join(" + ").replace("+ −", "−"), show.text(&v, &u))));
        return done(v, "Result", steps);
    } }
    if let ([p], false) = (&hit[..], ask.not) {
        if items.last().is_some_and(|i| i.f != p.3 && !parts.iter().any(|q| q.3 == i.f)) { return None }
        // The numbers behind the one that is asked for would be left over
        let at = parts.iter().position(|q| q.3 == p.3)?;
        if at + 1 < parts.len() && parts[at + 1..].iter().any(|q| q.2 < 2) { return None }
        if p.2 != 2 && facts[p.3].kind == Kind::Amount && facts[p.3].rel == 0 && given(&p.1.0) && !items.iter().any(|i| i.f == p.3 && i.by.is_some()) { return None }
        return done(p.1.0.clone(), &quod_title(&ask.label, &p.0), steps);
    }
    if s.ask.not {
        // Two fifths have a pet, and the others have none
        let [w, p] = &parts[..] else { return None };
        // 45 of them play, and the others do not; 15 are sharp, and the others are not
        let some = p.2 == 0 && facts[p.3].kind == Kind::Amount && facts[p.3].u.is_empty() && facts[p.3].rel == 0;
        if some && (ask.label.is_empty() || ask.label.iter().any(|l| p.0.contains(l)) || ask.words.iter().any(|x| verb(x) == Some(facts[p.3].verb) && facts[p.3].verb != "be")) {
            let v = &w.1.0 - &p.1.0;
            if v.is_neg() { return None }
            steps.push((String::new(), format!("{} − {} = {}", plain(&w.1.0), plain(&p.1.0), show.text(&v, &u))));
            return done(v, "The others", steps);
        }
        let same = p.2 == 2 && ask.label.iter().any(|l| p.0.contains(l)) || p.2 == 2 && ask.words.iter().any(|w| verb(w) == Some(facts[p.3].verb));
        return same.then(|| done(a.0.clone(), "The others", steps.clone())).flatten();
    }
    // Of the pupils 3/7 are boys: the others are girls
    let shares: Vec<_> = parts.iter().filter(|p| p.2 == 2).collect();
    if !shares.is_empty() && shares.len() + 1 == parts.len() && shares.len() == 1 {
        let l = &shares[0].0;
        let other = |a: &str, b: &str| l.iter().any(|x| is(x, a)) && ask.label.iter().any(|x| is(x, b));
        let turned = [("boy", "girl"), ("man", "woman"), ("adult", "child"), ("ill sick absent home away", "school present class there"), ("male", "female"), ("empty", "occupied"), ("red", "blue"), ("rotten broken bad", "good fine fresh"), ("local", "foreign"), ("used", "unused")].iter().any(|(a, b)| other(a, b) || other(b, a));
        let turned = turned || ask.has("rest others other otherwise neither healthy") || ask.words.iter().any(|w| is(w, "others neither"));
        return turned.then(|| done(a.0.clone(), "The others", steps.clone())).flatten();
    }
    if shares.len() > 1 && shares.iter().all(|p| !facts[p.3].has("rest")) { return ask.has("neither rest others left").then(|| done(a.0.clone(), "The rest", steps.clone())).flatten() }
    // One price or one amount that has changed is what is asked for
    let changed = parts.len() == 1 || parts[1..].iter().all(|p| p.2 == 1 || p.2 == -1);
    // "How much does Tom pay for 2 jackets", and nobody else was named
    let payer = |l: &String| u == one("$") && verbs.contains(&"pay") && facts.iter().filter(|f| !f.asks).all(|f| super::settle::names(f).is_empty()) && ask.said.split(' ').skip(1).any(|w| w.starts_with(char::is_uppercase) && w.to_lowercase() == **l);
    let about = ask.label.iter().all(|l| payer(l) || facts.iter().any(|f| f.label.contains(l) || f.u.contains_key(l)) || is(l, "final price new total temperature end money bill reading weight height year month")) || ask.u.as_ref() == Some(&one("deg"));
    // Several things that are bought are paid together
    if hit.len() > 1 && !(u == one("$") && items.iter().all(|i| i.by.is_some())) { return None }
    // Boxes with cans and single cans; one way after the other
    let apart = |k: usize| items.iter().any(|i| i.f == parts[k].3 && i.by.is_some()) || parts[k].0.iter().any(|l| !parts[0].0.contains(l));
    if parts.len() > 1 && hit.is_empty() && ask.u.as_ref() == Some(&u) && u != one("$") && !ask.has("more less fewer high deep thick tall wide heavy") && parts.iter().all(|p| p.2 <= 0 && facts[p.3].sign == facts[parts[0].3].sign && !facts[p.3].asks)
        && (thing(&u).is_some() || items.iter().all(|i| i.by.is_some()) || parts.iter().all(|p| facts[p.3].verb == facts[parts[0].3].verb && facts[p.3].verb != "be")) && (1..parts.len()).all(apart) {
        // "She read 20 pages and 30 pages. The book has 200": the book is not what she read
        let does = |p: &(Vec<String>, Line, i32, usize)| verbs.contains(&facts[p.3].verb);
        if !verbs.contains(&"be") && parts.iter().any(does) && !parts.iter().all(does) { return None }
        let sum = parts.iter().fold(zero(), |x, p| &x + &p.1.0);
        steps.push((String::new(), format!("{} = {}", parts.iter().map(|p| plain(&p.1.0)).collect::<Vec<_>>().join(" + "), show.text(&sum, &u))));
        return done(sum, "Altogether", steps);
    }
    // Who asks what was spent does not ask for what was there before it
    let went = parts.iter().any(|p| is(facts[p.3].verb, "spend pay buy"));
    if u == one("$") && !ask.mentions("can could may") && went && verbs.iter().any(|v| is(v, "spend pay")) && parts.iter().any(|p| facts[p.3].verb == "be" && facts[p.3].mentions("have has had") || facts[p.3].rel >= 0 && is(facts[p.3].verb, "sell earn get receive")) { return None }
    let bare = items.iter().all(|i| facts[i.f].kind == Kind::Amount && !(facts[i.f].verb == "save" && facts[i.f].sign < 0));
    if bare && parts.len() > 1 && parts.iter().all(|p| p.2 <= 0) && u == one("$") && ask.words.iter().any(|w| verb(w).is_some_and(|v| is(v, "cost pay spend charge"))) || bare && parts.len() > 1 && u == one("$") && items.iter().all(|i| i.by.is_some() || facts[i.f].sign == 0) && parts.iter().all(|p| p.2 <= 0) {
        if parts.iter().any(|p| p.2 < 0 && (facts[p.3].rel < 0 || facts[p.3].verb == "deduct")) { return done(a.0, "Altogether", steps) }
        let sum = parts.iter().fold(zero(), |x, p| &x + &p.1.0);
        steps.push((String::new(), format!("{} = {}", parts.iter().map(|p| num(&p.1.0)).collect::<Vec<_>>().join(" + "), show.text(&sum, &u))));
        return done(sum, "Altogether", steps);
    }
    let settled = facts.len() < s.facts.len() && items.iter().any(|i| i.by.is_some());
    (changed && about && !deeds && (items.len() > 1 || settled)).then(|| done(a.0, "Result", steps)).flatten()
}
/// "It is reduced by 30 % and now costs 84 euros. What did it cost": the price is told of today, and asked for of before
pub fn once(f: &[Fact], ask: &Ask) -> bool {
    let (shares, rest): (Vec<&Fact>, Vec<&Fact>) = f.iter().partition(|f| f.kind == Kind::Share);
    let ([a], false) = (&rest[..], shares.is_empty()) else { return false };
    let verbs = ask_verbs(ask);
    a.is_amount() && !a.asks && a.link.is_none() && a.rel == 0 && is(a.verb, "cost be weigh") && a.has("now costs is are weighs") && !ask.has("now today left") && ask.has("did was were") && verbs.iter().all(|v| is(v, "cost weigh"))
        && shares.iter().all(|b| { let (up, down) = way(b); up != down && (a.part > b.part || b.has("after")) })
}
/// Is a doll a toy? Of two names that stand in no list nobody says so: who loses pencils has all his cards
fn kind(n: &str, of: &str) -> bool {
    const OF: &[(&str, &str)] = &[("toy", "doll teddy puzzle robot ball car train kite block"), ("book", "novel comic textbook dictionary cookbook atlas"), ("animal", "cat dog cow horse pig sheep goat hen duck rabbit bird fish lion tiger monkey elephant"), ("bird", "duck hen crow gull parrot goose swan pigeon"), ("pet", "cat dog rabbit hamster bird fish"), ("fruit", "apple pear plum orange banana lemon peach cherry"), ("flower", "rose tulip daisy lily daffodil sunflower"), ("tree", "oak pine birch beech maple fir palm"), ("vehicle", "car bus van truck lorry bike motorbike taxi"), ("car", "taxi van limousine"), ("drink", "juice coffee tea lemonade cola milk"), ("vegetable", "carrot onion potato tomato pepper cabbage"), ("sweet", "candy toffee lollipop chocolate")];
    n == of || is(of, HUMAN) && is(n, HUMAN) || OF.iter().any(|(q, all)| *q == of && is(n, all))
}
/// "How many rungs are above me", "how many are behind her"
fn ask_place(a: &Ask) -> bool { a.has("above below behind ahead beneath") }
/// "How much was the reduction", "by how much did it rise": the question is about the change itself, and not about what there is
/// before or after it. Up is 1, down is -1, and 0 is either
pub fn moves(a: &Ask) -> Option<i32> {
    let named = |k: usize| k > 0 && is(&a.words[k - 1], "the price") && (0..k - 1).rev().take(2).any(|j| is(&a.words[j], "is was what's"));
    let by = a.says("by how");
    a.words.iter().enumerate().filter(|(k, w)| is(w, "save saved saving savings") || (named(*k) || by) && (is(w, RISE) || is(w, CUT) || is(w, "change difference"))).map(|(_, w)| if is(w, RISE) { 1 } else if is(w, "change difference") { 0 } else { -1 }).next()
}
/// Does this share make it more, or less?
pub fn way(f: &Fact) -> (bool, bool) {
    // "After an increase of 10 % it is reduced by 10 %": of two words in one sentence the one that is nearer to the share
    if f.rel == 0 && f.has(RISE) && f.has(CUT) {
        let near = f.near[1].iter().take(1).chain(&f.near[0]).find(|w| is(w, RISE) || is(w, CUT));
        return near.map_or((false, false), |w| (is(w, RISE), is(w, CUT)));
    }
    let up = f.rel > 0 || f.has(RISE) && f.rel == 0 || is("tip", &f.words.join(" "));
    (up, f.rel < 0 || !up && (f.has(CUT) || f.verb == "drop" || f.verb == "cut" && f.near[0].first().is_some_and(|w| w == "by")))
}
fn filled_(f: &[Fact]) -> bool {
    f.iter().any(|f| f.has("full"))
}
fn quod_title(ask: &[String], own: &[String]) -> String {
    ask.iter().find(|l| own.contains(l)).map_or("Result".into(), |l| crate::found::capital(l))
}
/// Whom "twice as many" speaks of: the one behind "as", or the one before
fn refers(f: &Fact, parts: &[(Vec<String>, Line, i32, usize)]) -> Option<Line> {
    if f.than.is_empty() { return parts.last().map(|p| p.1.clone()) }
    let v: Vec<_> = parts.iter().filter(|p| f.than.iter().any(|t| p.0.contains(t))).collect();
    // "Sam and Lily shared 35. Sam got 5 more than Lily": what both have is not Lily's
    match v[..] { [p] if !f.label.iter().any(|l| p.0.contains(l) && parts.len() == 1 && f.rel != 0) => Some(p.1.clone()), _ => None }
}
/// "Dad is 36. That is 4 times as old as his daughter. How old is she": from the one who is known back to the other
fn turned(f: &Fact, parts: &[(Vec<String>, Line, i32, usize)], ask: &Ask) -> Option<Line> {
    let known = |l: &String| parts.iter().any(|p| p.0.contains(l));
    if f.than.is_empty() || f.than.iter().any(known) || !f.than.iter().any(|t| ask.label.contains(t)) { return None }
    let v: Vec<_> = parts.iter().filter(|p| f.label.iter().any(|t| p.0.contains(t))).collect();
    match v[..] { [p] => Some(p.1.clone()), [] if parts.len() == 1 && (f.label.is_empty() || f.has("that this he she it they which")) => Some(parts[0].1.clone()), _ => None }
}
/// "Adults pay 15, kids pay half": half of the price before
fn halves(f: &[Fact]) -> Vec<Fact> {
    let mut out: Vec<Fact> = vec![];
    for x in f {
        let price = out.iter().rev().find(|p| p.soft.is_some() && p.u == one("$")).cloned();
        match (price, x.label.first()) {
            (Some(p), Some(l)) if x.kind == Kind::Share && p.part != x.part && p.soft.as_ref() != Some(l) && !x.has(CUT) && !x.has(RISE) && is(x.verb, "pay cost be") && x.has("pay pays cost costs for") && (!x.has("of") || x.has("that")) => out.push(Fact { v: &p.v * &x.v, u: p.u.clone(), unit: p.unit.clone(), kind: Kind::Amount, soft: Some(l.clone()), ..x.clone() }),
            _ => out.push(x.clone()),
        }
    }
    out
}
