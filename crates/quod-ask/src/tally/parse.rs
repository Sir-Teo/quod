//! From words to facts: every number with what it counts or measures, what each of it goes with, the verb it stands with and
//! whom the sentence is about. A word that is on no list and stands where no name of a thing can stand ends the reading.
use std::{cell::RefCell, rc::Rc};
use super::lex::*;
use quod_num::Rat;

/// Words that hold a sentence together. No thing is called so.
const SMALL: &str = "the a an and but then so of in on at to for from with by per as than that this these those it its he she they we i you him her them us me my your his their our is are was were be been am do does did has have had will would can could must should may might there here when where while if how what which who whose
    all each every both some any more less fewer much many few just also already still left over remaining remainder rest now today again altogether together total up down out off away back into onto after before during within between among around through across about exactly apiece one another other others extra additional further too such
    only every everyone everybody everything something himself herself themselves myself itself itself's let's i'm it's that's he's she's they're we're get's whole long wide high tall deep thick thin heavy old big fast far expensive cheap equal equally same full empty later longer shorter taller older younger heavier lighter higher lower cheaper warmer colder cooler bigger smaller larger wider deeper faster
    because since therefore finally first original originally initially beginning start end daily weekly monthly hourly yearly once separately original currently normally usually regularly constantly evenly fairly average per-cent possible necessary done enough least most instead afterwards meanwhile suddenly another's though towards toward opposite apart ahead behind until till plus minus including included worth available altogether, combined overall lots ones none nothing maximum minimum please later's constant steady straight against along above below under next last second third slow late early remain remains";
/// They turn a sentence round, or say more than a sum can hold.
const TURNS: &str = "not no never nobody without except unless least most neither nor or either only-if instead maximum minimum average until till first second third last alternately average maybe perhaps probably doesn't don't didn't isn't aren't wasn't can't won't couldn't hasn't haven't unlike if whether than-expected nothing none odd even random randomly probability chance likely";
pub(super) const DETS: &str = "the a an this that these those its his her my your their our each every per another one both some any same whole of all other no";
pub(super) const PREPS: &str = "of in on at to for from with by per into onto through across around between among against along above below under behind towards after before during within as and called named";
pub(super) const ADJ: &str = "red blue green yellow white black brown pink orange purple golden silver small large big little new old young single different fresh whole equal identical normal good long short tall wide high deep thick thin heavy light empty full round square rectangular wooden metal plastic plain ripe rotten rare free cold hot warm open closed similar steady daily weekly monthly average other more extra additional further total final original only same main public local cheap expensive simple own online empty";
pub const GAIN: &str = "get buy receive find win add pick collect gain earn save join arrive come grow rise climb increase warm fill pour deposit put raise catch enter board inherit score return hatch swell stretch top swell";
pub(super) const LOSE: &str = "eat lose sell spend use drink break remove throw burn drop fall leave die cancel lend smoke donate shrink sink cool decrease reduce melt leak drain empty evaporate steal withdraw slide deduct consume give escape drip crack waste sack knock lower escape discard discount";
pub(super) const PLAIN: &str = "cost park charge pay weigh hold carry contain need require take last read write print make produce work drive walk run ride cycle swim travel go jog hike sail fly play watch visit serve cover deliver pack share split divide cut saw sit live stand want start begin end finish keep own see cook bake paint build tile wear type plan order rent hire borrow invest learn sleep wait stay reach meet turn move bring send count measure store load unload scan process download upload stop pump flow travel photograph knit sew pull push plant sow harvest milk hand set lie hang mix dilute stir combine know like love consist belong plough mow dig lay clean wash iron repair charge offer show open close launch lead give help teach train stack roll pedal overtake chase follow catch dissolve land calculate rain snow beat think sprout germinate vote attend pass fail answer multiply crawl creep subtract double halve";
/// What is sold or carried by the piece, so that "50 kg sacks" hold 50 kg each
const HOLDER: &str = "sack bag box piece board plank tile bottle glass can jar packet pack carton crate bar block parcel bucket jug cup barrel slab brick tin tube roll sheet strip portion serving step length slice";
const ODD: &[(&str, &str)] = &[("ate", "eat"), ("eaten", "eat"), ("lost", "lose"), ("sold", "sell"), ("spent", "spend"), ("drank", "drink"), ("drunk", "drink"), ("broke", "break"), ("broken", "break"), ("threw", "throw"), ("thrown", "throw"), ("burnt", "burn"), ("fell", "fall"), ("fallen", "fall"), ("died", "die"), ("dies", "die"), ("dying", "die"), ("lent", "lend"),
    ("shrank", "shrink"), ("sank", "sink"), ("stole", "steal"), ("stolen", "steal"), ("withdrew", "withdraw"), ("slid", "slide"), ("gave", "give"), ("given", "give"), ("got", "get"), ("gotten", "get"), ("bought", "buy"), ("found", "find"), ("won", "win"), ("came", "come"), ("grew", "grow"), ("grown", "grow"), ("rose", "rise"), ("risen", "rise"), ("caught", "catch"),
    ("paid", "pay"), ("held", "hold"), ("took", "take"), ("taken", "take"), ("wrote", "write"), ("written", "write"), ("made", "make"), ("drove", "drive"), ("driven", "drive"), ("ran", "run"), ("rode", "ride"), ("swam", "swim"), ("went", "go"), ("gone", "go"), ("goes", "go"), ("flew", "fly"), ("flown", "fly"), ("sawn", "saw"), ("sat", "sit"), ("stood", "stand"), ("began", "begin"), ("kept", "keep"),
    ("saw", "see"), ("seen", "see"), ("built", "build"), ("wore", "wear"), ("slept", "sleep"), ("met", "meet"), ("brought", "bring"), ("sent", "send"), ("knew", "know"), ("left", "leave"), ("dug", "dig"), ("laid", "lay"), ("lasts", "last"), ("lasted", "last"), ("lies", "lie"), ("lying", "lie"), ("led", "lead"), ("hung", "hang"), ("knitted", "knit")];
pub fn holds(n: &str) -> bool { is_in(n, HOLDER) }
/// The plain form of a verb that is known
pub fn verb(w: &str) -> Option<&'static str> {
    let find = |x: &str| [GAIN, LOSE, PLAIN].iter().find_map(|l| l.split_whitespace().find(|v| *v == x));
    if let Some(x) = ODD.iter().find(|x| x.0 == w) { return Some(x.1) }
    if let Some(v) = find(w) { return Some(v) }
    for end in ["s", "es", "ed", "d", "ing"].iter() {
        let Some(r) = w.strip_suffix(end).filter(|r| r.len() > 1) else { continue };
        let twice = r.len() > 3 && r.as_bytes()[r.len() - 1] == r.as_bytes()[r.len() - 2];
        let v = find(r).or_else(|| find(&format!("{r}e")).filter(|_| *end == "ing")).or_else(|| r.strip_suffix('i').and_then(|r| find(&format!("{r}y")))).or_else(|| find(&r[..r.len() - 1]).filter(|_| twice));
        if v.is_some() { return v }
    }
    None
}
pub(super) const CREW: &str = "person worker painter man woman gardener builder machine pump tractor friend helper student bricklayer digger robot";
pub(super) const BE: &str = "is are was were be been has have had am it's that's he's she's i'm";
pub const COST: &str = "cost charge pay spend sell buy earn";

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Amount,
    /// So much of what is there
    Share,
    /// So many times as much
    Times,
    Clock,
    /// The sides of a rectangle or a box
    Shape(Vec<Rat>),
}
#[derive(Clone, Debug)]
pub struct Fact {
    pub kind: Kind,
    pub v: Rat,
    pub u: Units,
    pub unit: Option<Unit>,
    /// The hour in "an hour"
    pub per: Option<Unit>,
    /// It is for one of these, unless only one is spoken of: "a box holds 12 eggs"
    pub soft: Option<String>,
    /// It goes with so much of another thing: "3 euros for 2 kg", and what that is called
    pub link: Option<(Rat, Units)>,
    pub of: Vec<String>,
    pub verb: &'static str,
    /// It is added, taken away, or neither
    pub sign: i32,
    /// Five times a week for what is done on weekdays
    pub often: i64,
    /// The first one in "45 of 180"
    pub out_of: bool,
    /// From one number to another
    pub gap: bool,
    /// More or less than something else
    pub rel: i32,
    pub than: Vec<String>,
    /// All words of its part of the sentence, and those that name things
    pub words: Vec<String>,
    pub label: Vec<String>,
    /// The words right before and behind the number
    pub near: [Vec<String>; 2],
    pub part: usize,
    pub line: usize,
    pub asks: bool,
    pub said: String,
    pub(super) ear: Option<Ear>,
}
impl Fact {
    pub fn has(&self, list: &str) -> bool { looked(&self.words, list, Some(self.line), &self.ear) }
    /// The same, for a rule that only steps back at the word: it has not heard it, and the word still needs its place
    pub fn mentions(&self, list: &str) -> bool { self.words.iter().any(|w| is(w, list)) }
    pub fn rate(&self) -> bool {
        self.u.contains_key("a day") || self.u.values().any(|k| *k < 0) && self.u.values().any(|k| *k > 0) && !self.speed()
    }
    pub fn speed(&self) -> bool {
        self.u.len() == 2 && self.u.get("m") == Some(&1) && self.u.get("s") == Some(&-1) && !is(self.verb, "grow burn climb rise fall sink slide melt shrink drop dig knit")
    }
    pub fn is_amount(&self) -> bool {
        self.kind == Kind::Amount && !self.u.values().any(|k| *k < 0) && !self.u.contains_key("a day")
    }
}
#[derive(Clone, Debug, Default)]
pub struct Ask {
    pub words: Vec<String>,
    pub label: Vec<String>,
    /// What is asked for, if its unit is said or follows from the verb
    pub u: Option<Units>,
    /// Two things that "how long" can mean
    pub or: Option<Units>,
    pub unit: Option<Unit>,
    pub noun: Option<String>,
    /// "How many have no pet"
    pub not: bool,
    pub said: String,
    /// How many words, numbers and commas it has
    pub len: usize,
    pub(super) ear: Option<Ear>,
}
impl Ask {
    pub fn has(&self, list: &str) -> bool { looked(&self.words, list, None, &self.ear) }
    /// As for a fact
    pub fn mentions(&self, list: &str) -> bool { self.words.iter().any(|w| is(w, list)) }
    pub fn says(&self, t: &str) -> bool {
        format!(" {} ", self.words.join(" ")).contains(&format!(" {t} ")) && t.split(' ').all(|w| looked(&self.words, w, None, &self.ear))
    }
}
/// Words with the sentence they stand in, and none for the question
pub(super) type Seen = Vec<(Option<usize>, String)>;
/// Where the facts and the question of one story write down which of their words were asked about
pub(super) type Ear = Rc<RefCell<Seen>>;
/// Is one of these words there? Whoever asks has heard it, and that is written down for [`super::account`]
fn looked(words: &[String], list: &str, line: Option<usize>, ear: &Option<Ear>) -> bool {
    let mut some = false;
    for w in words.iter().filter(|w| list.split(' ').any(|x| x == *w)) {
        some = true;
        if let Some(e) = ear { e.borrow_mut().push((line, w.clone())) }
    }
    some
}
/// The words of the story that a way of working asks about
pub(super) fn seen(s: &Story, f: impl FnOnce(&Story)) -> Seen {
    let ear = Ear::default();
    let mut s = s.clone();
    s.ask.ear = Some(ear.clone());
    for x in &mut s.facts { x.ear = Some(ear.clone()) }
    f(&s);
    ear.take()
}
#[derive(Clone, Debug)]
enum C {
    Q(Box<Fact>),
    /// A word, whether it is the name of a thing, and whether it was written with a capital
    W(String, bool),
    Comma,
}
pub fn small(w: &str) -> bool {
    is_in(w, SMALL)
}
fn is_in(w: &str, list: &str) -> bool {
    list.split_whitespace().any(|x| x == w)
}
/// The name of a thing that begins here: its words and how many. After a number other than one it ends with the first plural.
fn noun(t: &[Token], many: bool) -> Option<(Vec<String>, usize)> {
    let mut v: Vec<String> = vec![];
    for x in t {
        let Tok::Word(w) = &x.t else { break };
        let first = v.iter().all(|x| is_in(x, ADJ));
        if is_in(w, "goes does costs weighs") || small(w) && !is_in(w, ADJ) || is_in(w, TURNS) || !first && (verb(w).is_some() || is_in(w, BE)) || first && verb(w).is_some() && !(plural(w) == many || is_in(w, "drink work ride paint plant tile charge milk stock")) { break }
        v.push(w.clone());
        if !is_in(w, ADJ) && many && plural(w) || v.len() == 4 { break }
    }
    while v.last().is_some_and(|w| is_in(w, ADJ) && !is_in(w, "orange light round square metal")) { v.pop(); }
    let n = v.len();
    (n > 0).then_some((v, n))
}
fn bare() -> Fact {
    Fact { kind: Kind::Amount, v: Rat::one(), u: Units::new(), unit: None, per: None, soft: None, link: None, of: vec![], verb: "", sign: 0, often: 1, out_of: false, gap: false, rel: 0, than: vec![], words: vec![], label: vec![], near: [vec![], vec![]], part: 0, line: 0, asks: false, said: String::new(), ear: None }
}
fn text(t: &[Token]) -> String {
    t.iter().fold(String::new(), |s, x| if s.is_empty() || matches!(x.t, Tok::Comma | Tok::Stop) { s + &x.raw } else { s + " " + &x.raw })
}
fn a_of(time: &Units) -> Units { join(&one("$"), time, -1) }
/// Numbers with the things they count and with what each of them is for
fn chunks(t: &[Token]) -> Option<Vec<(C, usize, usize)>> {
    let mut v: Vec<(C, usize, usize)> = vec![];
    let word = |k: usize| match t.get(k).map(|t| &t.t) { Some(Tok::Word(w)) => w.as_str(), _ => "" };
    let mut k = 0;
    while k < t.len() {
        let from = k;
        k += 1;
        let c = match &t[from].t {
            Tok::Stop => continue,
            Tok::Comma => C::Comma,
            Tok::Word(w) => C::W(w.clone(), t[from].raw.starts_with(char::is_uppercase)),
            Tok::Clock(m) => C::Q(Box::new(Fact { kind: Kind::Clock, v: m.clone(), ..bare() })),
            Tok::Share(r) | Tok::Times(r) => {
                let times = matches!(t[from].t, Tok::Times(_));
                let mut f = Fact { kind: if times { Kind::Times } else { Kind::Share }, v: r.clone(), ..bare() };
                // 25 % more, three times as many boys
                if is_in(word(k), "more extra") { f.rel = 1; k += 1 } else if is_in(word(k), "less fewer") { f.rel = -1; k += 1 }
                if let Some((n, m)) = noun(&t[k..], true).filter(|_| f.rel != 0) { f.label = n.iter().map(|w| singular(w)).collect(); k += m }
                C::Q(Box::new(f))
            }
            Tok::Num(r, u) => {
                let mut f = Fact { v: r.clone(), u: u.as_ref().map_or(Units::new(), |u| u.u.clone()), unit: u.clone(), ..bare() };
                if is_in(word(k), "more extra additional further") && word(k + 1) != "than" || word(k) == "more" { f.rel = 1; k += 1 } else if is_in(word(k), "less fewer") { f.rel = -1; k += 1 } else if word(k) == "other" { k += 1 }
                let of = word(k) == "of" && u.is_some();
                if u.is_none() {
                    if let Some((n, m)) = noun(&t[k..], !r.is_one()) {
                        let head = singular(n.last()?);
                        f.u = one(&head);
                        f.label = n.iter().map(|w| singular(w)).collect();
                        k += m;
                        // 2 loaves of bread, 5 bags of 3 kg
                        if word(k) == "of" { if let Some((n, m)) = noun(&t[k + 1..], false) { f.label.extend(n.iter().map(|w| singular(w))); k += m + 1 } }
                    } else if let (true, Some(Tok::Num(x, None))) = (word(k) == "of", t.get(k + 1 + is_in(word(k + 1), "the his her my their our") as usize).map(|x| &x.t)) {
                        // 45 of 180 people
                        let j = k + 1 + is_in(word(k + 1), "the his her my their our") as usize;
                        if let Some((n, _)) = noun(&t[(j + 1).min(t.len())..], true).filter(|_| r < x) { f.u = one(&singular(n.last()?)); f.out_of = true }
                    }
                } else if of {
                    let j = k + 1 + is_in(word(k + 1), "the this that his her my their") as usize;
                    if let Some((n, m)) = noun(&t[j..], false) { f.label = n.iter().map(|w| singular(w)).collect(); k = j + m }
                } else if is_in(word(k), "note notes bill banknote coin voucher coupon bills") { if is_in(word(k), "voucher coupon") { f.label = vec!["voucher".into()] } k += 1
                } else if let Some((n, m)) = noun(&t[k..], true).filter(|(n, _)| is_in(&singular(&n[n.len() - 1]), HOLDER) && plural(&n[n.len() - 1])) {
                    // Sacks of 50 kg
                    f.label = n.iter().map(|w| singular(w)).collect();
                    f.u = join(&f.u, &one(f.label.last()?), -1);
                    k += m;
                }
                C::Q(Box::new(f))
            }
        };
        // "a" and "an" before a unit after a number: 14 euros an hour, 3 euros per person per day, 6.5 litres per 100 km
        let mut c = c;
        if let C::Q(f) = &mut c {
            while f.kind == Kind::Amount {
                let per = if is_in(word(k), "a an per each every") || word(k) == "and" && f.u.values().any(|k| *k < 0) && is_in(word(k + 1), "day hour week month year") { 1 } else if word(k) == "for" && is_in(word(k + 1), "a an each every one") { 2 } else if word(k) == "in" && is_in(word(k + 1), "each every one a an") { 2 } else { break };
                // Five friends each pay 7.40
                if per == 1 && word(k) == "each" && verb(word(k + 1)).is_some_and(|v| is_in(v, "pay get buy eat drink give take need bring have spend earn win find collect")) { break }
                let w: Vec<&str> = t[(k + per).min(t.len())..].iter().map_while(|x| if let Tok::Word(_) = x.t { Some(x.raw.as_str()) } else { None }).take(3).collect();
                if let Some((u, n)) = measure(&w, false).filter(|(u, _)| f.u != u.u || u.u == one("s")) {
                    if u.u == f.u && f.unit.as_ref().is_none_or(|x| x.size >= u.size) { break }
                    // Hours a day are the part of the day that counts
                    f.u = if u.u == f.u { Units::from([("a day".into(), 1)]) } else { join(&f.u, &u.u, -1) };
                    if f.u.contains_key("a day") { f.label.push(format!("{} {}", f.unit.as_ref()?.size, u.size)) }
                    f.v = &f.v / &u.size;
                    f.per = Some(u);
                    k += per + n;
                } else if let Some(Tok::Num(r, u)) = t.get(k + per).map(|x| &x.t).filter(|_| is_in(word(k + per - 1), "per every each")) {
                    let (n, m) = match u { Some(u) => (u.u.clone(), 0), None => { let (n, m) = noun(&t[k + per + 1..], true)?; (one(&singular(n.last()?)), m) } };
                    f.u = join(&f.u, &n, -1);
                    f.v = &f.v / r;
                    f.per = u.clone();
                    k += per + 1 + m;
                } else if let Some((n, m)) = noun(&t[(k + per).min(t.len())..], false).filter(|(n, _)| !(per == 2 && is_in(&n[0], "total"))) {
                    let head = singular(n.last()?);
                    // In 15 minutes a snail crawls 90 cm
                    let does = k > 1 && t[..from].last().is_some_and(|x| x.t == Tok::Word("in".into())) && (f.u == one("s") || f.u == one("month")) && verb(word(k + per + m)).is_some();
                    if f.u.contains_key(&head) || does { break }
                    if per == 2 && is_in(word(k + 1), "a an") { f.soft = Some(head) } else { f.u = join(&f.u, &one(&head), -1) }
                    k += per + m;
                } else { break }
            }
        }
        v.push((c, from, k));
    }
    Some(v)
}
/// 5 m by 4 m; 20 m long and 15 m wide; 25 m long, 10 m wide and 2 m deep
fn shapes(v: Vec<(C, usize, usize)>) -> Vec<(C, usize, usize)> {
    const WAY: &str = "long wide high deep tall broad in length width height depth";
    let mut out: Vec<(C, usize, usize)> = vec![];
    let length = |c: &C| if let C::Q(f) = c { (f.kind == Kind::Amount && f.u == one("m") && f.rel == 0).then(|| f.v.clone()) } else { None };
    let w = |v: &[(C, usize, usize)], k: usize| match v.get(k) { Some((C::W(w, _), ..)) => w.clone(), Some((C::Comma, ..)) => ",".into(), _ => String::new() };
    let mut k = 0;
    while k < v.len() {
        let mut sides: Vec<Rat> = length(&v[k].0).into_iter().collect();
        let (mut end, mut j, mut from) = (k + 1, k + 1, k + 1);
        while !sides.is_empty() && sides.len() < 3 {
            while is_in(&w(&v, j), WAY) { j += 1 }
            let named = j > from;
            let by = is_in(&w(&v, j), "by x ×");
            // "5 m by 4 m and 2.5 m high"
            if !by && !((named || sides.len() == 2) && is_in(&w(&v, j), ", and")) { break }
            j += 1;
            while !by && is_in(&w(&v, j), ", and it is") { j += 1 }
            let Some(x) = v.get(j).and_then(|c| length(&c.0)) else { break };
            let mut e = j + 1;
            while is_in(&w(&v, e), WAY) { e += 1 }
            if !by && e == j + 1 { break }
            sides.push(x);
            (end, j, from) = (e, j + 1, j + 1);
        }
        if sides.len() > 1 {
            let C::Q(f) = &v[k].0 else { unreachable!() };
            let f = Fact { kind: Kind::Shape(sides), u: Units::new(), ..(**f).clone() };
            out.push((C::Q(Box::new(f)), v[k].1, v[end - 1].2));
            k = end;
        } else {
            out.push(v[k].clone());
            k += 1;
        }
    }
    out
}
#[derive(Clone)]
pub struct Story {
    /// What was taken for granted
    pub notes: Vec<String>,
    pub facts: Vec<Fact>,
    pub ask: Ask,
}
/// The words of a question that ask
const WHAT: &str = "how what when which whats what's find calculate determine";
pub fn story(t: &[Token]) -> Option<Story> {
    // "If I read 30 pages a day" gives the number all the same
    let t = if matches!(&t.first()?.t, Tok::Word(w) if is_in(w, "if suppose assume say when so")) { &t[1..] } else { t };
    // "If all are open" says that they work together
    let mut open = false;
    let t: Vec<Token> = t.iter().enumerate().filter_map(|(k, x)| {
        let is = |k: usize, l: &str| matches!(t.get(k).map(|t| &t.t), Some(Tok::Word(w)) if is_in(w, l));
        if k > 0 && is(k, "if when") && is(k + 1, "all both they") { open = true }
        (!(is(k, "if") && open)).then(|| x.clone())
    }).collect();
    let mut lines: Vec<&[Token]> = t.split(|x| x.t == Tok::Stop).filter(|l| !l.is_empty()).collect();
    let word = |x: &Token| if let Tok::Word(w) = &x.t { w.clone() } else { String::new() };
    let asks = |l: &[Token]| is_in(&word(&l[0]), WHAT) || l.len() > 2 && is_in(&word(&l[0]), "after for in at by to with on so and then") && l[1..4.min(l.len())].iter().any(|x| is_in(&word(x), "how what which"));
    let q = lines.iter().rposition(|l| asks(l)).filter(|k| *k + 1 == lines.len()).or_else(|| {
        // The question stands behind a comma: "12 cows and 30 chickens, how many legs"
        let l: &[Token] = lines.last().copied()?;
        let k = (1..l.len()).find(|k| is_in(&word(&l[*k]), WHAT) && (l[k - 1].t == Tok::Comma || word(&l[k - 1]) != "that"))?;
        let cut = if l[k - 1].t == Tok::Comma || is_in(&word(&l[k - 1]), "and so") { k - 1 } else { k };
        lines.pop();
        if cut > 0 { lines.push(&l[..cut]) }
        lines.push(&l[k..]);
        Some(lines.len() - 1)
    })?;
    if lines[..q].iter().any(|l| asks(l)) { return None }
    let mut facts: Vec<Fact> = vec![];
    let mut ask = Ask::default();
    let mut part = 0;
    for (line, l) in lines.iter().enumerate() {
        let c = links(shapes(chunks(l)?));
        // A new part begins behind a comma or "and" if there is a number on both sides
        let number = |c: &[(C, usize, usize)]| c.iter().any(|c| matches!(c.0, C::Q(_)));
        let mut cuts = vec![0];
        for k in 1..c.len() {
            let joint = match &c[k].0 { C::Comma => true, C::W(w, _) => is_in(w, "and but then while plus") && !matches!(c.get(k + 1), Some((C::W(w, _), ..)) if w == "back"), _ => false };
            // "And the rest are blue" has none, and says as much
            let rest = c[k..].iter().skip_while(|x| matches!(&x.0, C::Comma) || matches!(&x.0, C::W(w, _) if is_in(w, "and but then while the all"))).take(4).any(|x| matches!(&x.0, C::W(w, _) if is_in(w, "rest others remainder")));
            if joint && number(&c[*cuts.last()?..k]) && (rest || number(&c[k..])) { cuts.push(k) }
        }
        cuts.push(c.len());
        // "Every second one is free", "his brother has the same": it changes the sum and has no number to be counted with
        if line != q && !number(&c) && c.iter().any(|x| matches!(&x.0, C::W(w, _) if is_in(w, "same free every double twice half less fewer more again too only second other"))) { return None }
        let mut before: Option<Fact> = None;
        let mut waiting: Vec<usize> = vec![];
        for w in cuts.windows(2) {
            let piece = &c[w[0]..w[1]];
            if !piece.iter().any(|c| !matches!(&c.0, C::Comma) && !matches!(&c.0, C::W(w, _) if is_in(w, "and but then"))) { continue }
            let said = text(&l[piece[0].1..piece[piece.len() - 1].2]);
            let said = said.trim_start_matches(", ").trim_start_matches("and ").trim_start_matches("but ").to_string();
            let new = clause(piece, &facts, before.as_ref(), line == q)?;
            for mut f in new {
                (f.part, f.line, f.asks, f.said) = (part, line, line == q, said.clone());
                // "2 adults and 3 children pay": the verb comes later
                if f.verb.is_empty() { waiting.push(facts.len()) } else {
                    for k in waiting.drain(..) { let g: &mut Fact = &mut facts[k]; if g.sign == 0 && g.words.iter().all(|w| !is_in(w, BE)) { (g.verb, g.sign) = (f.verb, f.sign) } }
                }
                before = Some(f.clone());
                facts.push(f);
            }
            part += 1;
        }
        if line == q {
            ask = asked(l, text(l))?;
            ask.len = l.len();
            // "What does a kilo cost", "in a week": one of them
            for k in 1..l.len() {
                let first = is_in(&word(&l[k - 1]), "first") && k > 1 && is_in(&word(&l[k - 2]), "the");
                if !first && !is_in(&word(&l[k - 1]), "a an per each every one") || matches!(l[k].t, Tok::Num(..)) { continue }
                let raw: Vec<&str> = l[k..].iter().map_while(|t| if let Tok::Word(_) = t.t { Some(t.raw.as_str()) } else { None }).take(3).collect();
                let (u, unit) = match measure(&raw, false) {
                    Some((x, _)) => (x.u.clone(), Some(x)),
                    None => match noun(&l[k..], false).map(|n| one(&singular(&n.0[n.0.len() - 1]))).filter(|u| facts.iter().any(|f| f.u.keys().any(|n| u.contains_key(n)) || f.soft.as_ref().is_some_and(|n| u.contains_key(n)) || f.link.as_ref().is_some_and(|l| l.1 == *u))) { Some(u) => (u, None), None => continue },
                };
                if ask.unit.as_ref().is_some_and(|x| x.name.contains(" per ")) { continue }
                if ask.u.as_ref() == Some(&u) && !facts.iter().any(|f| f.u.contains_key("a day")) { continue }
                // "How much does each person pay" shares among those who were counted
                if is_in(&word(&l[k - 1]), "each every per") && (unit.is_none() || word(&l[k - 1]) == "per") && facts.iter().any(|f| f.u == u && f.is_amount() && f.link.is_none()) { continue }
                let v = unit.as_ref().map_or(Rat::one(), |u| u.size.clone());
                facts.push(Fact { v, u, unit, part, line, asks: true, said: ask.said.clone(), words: ask.words.clone(), ..bare() });
            }
        }
    }
    // "A spider and 3 dogs": the spider has legs as well
    if ask.noun.as_deref().is_some_and(|n| is_in(n, "leg foot wheel tyre tire")) {
        for (line, l) in lines[..q].iter().enumerate() {
            for k in 1..l.len() {
                let n = singular(&word(&l[k]));
                if is_in(&word(&l[k - 1]), "a an one") && super::special::limbs(&n) && !is_in(&n, "table chair person man woman child farmer") { facts.push(Fact { u: one(&n), label: vec![n], line, said: text(l), ..bare() }) }
            }
        }
    }
    // What five are after "two pizzas cost 17 euros"
    let paired: Vec<Units> = facts.iter().filter_map(|f| f.link.clone().map(|l| {
        // "3 eggs make 12 pancakes, how many eggs for 40": 40 are pancakes, and so are those of "how much for 40" with flour
        let measure = l.1.keys().all(|n| is_in(n, BASES)) && thing_of(&f.u).is_some();
        if ask.noun.as_ref().is_some_and(|n| l.1.contains_key(n)) || measure && !ask.noun.as_ref().is_some_and(|n| f.u.contains_key(n)) { f.u.clone() } else { l.1 }
    })).collect();
    let told: Vec<String> = facts.iter().filter(|f| f.link.is_some()).map(|f| f.said.clone()).collect();
    if let [u] = &paired[..] { for f in facts.iter_mut().filter(|f| f.asks && f.u.is_empty() && f.kind == Kind::Amount && f.link.is_none()) {
        f.u = u.clone();
        // 340 beside "6 litres for 100 km" are kilometres and no metres
        if u.keys().all(|n| is_in(n, BASES)) { f.unit = told.iter().find_map(|s| s.split(' ').filter_map(|w| measure(&[w], false)).map(|x| x.0).find(|x| x.u == *u)); if let Some(x) = &f.unit { f.v = &f.v * &x.size } }
    } }
    // "3 eggs make 12 muffins" in two halves of one sentence
    if let ([a, b], Some(u), true) = (&facts.iter().filter(|f| f.is_amount() && f.line == 0 && f.link.is_none()).cloned().collect::<Vec<_>>()[..], &ask.u, facts.iter().all(|f| f.is_amount())) {
        if *u == a.u && a.u != b.u && is_in(b.verb, "make serve produce yield") && a.rel == 0 && facts.iter().any(|f| f.line > 0 && f.u == b.u) {
            let n = facts.iter().position(|f| f.line == 0 && f.u == a.u)?;
            facts[n].link = Some((b.v.clone(), b.u.clone()));
            let (line, u) = (b.line, b.u.clone());
            facts.retain(|f| !(f.line == line && f.u == u));
        }
    }
    // "Dad is 36" is in years if somebody's age is asked for
    if ask.has("old") && ask.u == Some(one("month")) {
        for f in facts.iter_mut().filter(|f| f.kind == Kind::Amount && f.u.is_empty() && f.link.is_none() && is_in(f.verb, "be turn")) { (f.v, f.u, f.unit) = (&f.v * &Rat::from(12), one("month"), ask.unit.clone()) }
    }
    // "The recipe is for 8 people. We are 3"
    for f in facts.iter_mut().filter(|f| f.u.is_empty() && f.kind == Kind::Amount && f.link.is_none() && f.verb == "be" && (f.words.len() < 4 || f.has("class group team family party")) && f.words.first().is_some_and(|w| is_in(w, "we they")) && !ask.has("old")) { f.u = one("person") }
    // What a recipe takes, it takes for so many people
    if let Some(k) = facts.iter().position(|f| f.is_amount() && !f.asks && f.link.is_none() && f.has("recipe dish cake soup meal") && f.has("for") && f.verb == "be" && thing_of(&f.u).is_some_and(|n| is_in(n, "person guest"))) {
        let (v, u, line) = (facts[k].v.clone(), facts[k].u.clone(), facts[k].line);
        if facts.iter().any(|f| f.u == u && f.line != line) {
            let mut any = false;
            for f in facts.iter_mut().filter(|f| f.line == line && f.is_amount() && f.link.is_none() && f.u != u) { (f.link, f.soft, any) = (Some((v.clone(), u.clone())), None, true) }
            if any { facts.remove(k); }
        }
    }
    // "Every month 15 leave and 22 join": both are so many members a month
    if let Some(n) = facts.first().filter(|f| f.is_amount() && f.link.is_none()).and_then(|f| thing_of(&f.u).cloned()) {
        let time = |x: &str| match x { "month" => Some(Unit { u: one("month"), size: Rat::one(), name: "month".into() }), "year" => Some(Unit { u: one("month"), size: Rat::from(12), name: "year".into() }), _ => measure(&[x], false).map(|x| x.0).filter(|u| u.u == one("s")) };
        for line in 1..=facts.last().map_or(0, |f| f.line) {
            let every = facts.iter().find(|f| f.line == line && !f.asks && f.words.first().is_some_and(|w| is_in(w, "every each"))).and_then(|f| f.words.get(1)).and_then(|w| time(w));
            if let Some(t) = every { for f in facts.iter_mut().filter(|f| f.line == line && f.is_amount() && f.u.is_empty() && f.sign != 0 && f.link.is_none()) { (f.v, f.u, f.per) = (&f.v / &t.size, join(&one(&n), &t.u, -1), Some(t.clone())) } }
        }
    }
    // "9.99 a month plus 5 cents per minute", and no other month is spoken of: it is for one
    let coin = one("$");
    if ask.u.as_ref() == Some(&coin) && !ask.has("month months year week day") && facts.iter().filter(|f| f.u.contains_key("month") || f.link.as_ref().is_some_and(|l| l.1.contains_key("month"))).count() == 1 && facts.iter().any(|f| f.u.get("$") == Some(&1) && f.u.len() == 2 && !f.u.contains_key("month")) {
        for f in facts.iter_mut().filter(|f| f.u == join(&coin, &one("month"), -1)) { (f.u, f.per) = (coin.clone(), None) }
    }
    // "We drove 432 km and used 30 litres. How many litres is that per 100 km?"
    if let [a, b, c] = &facts[..] {
        let plain = |f: &Fact| f.is_amount() && f.link.is_none() && f.soft.is_none() && f.rel == 0 && !f.u.is_empty();
        if plain(a) && plain(b) && plain(c) && c.asks && !a.asks && !b.asks && a.u != b.u && ask.u.is_some() && a.line == b.line && a.part != b.part {
            let (x, y) = if c.u == a.u && ask.u.as_ref() == Some(&b.u) { (1, 0) } else if c.u == b.u && ask.u.as_ref() == Some(&a.u) { (0, 1) } else { (3, 3) };
            if x < 3 && facts[x].sign <= 0 && facts[y].sign <= 0 && !(facts[0].verb == "be" && facts[1].verb == "be") { facts[x].link = Some((facts[y].v.clone(), facts[y].u.clone())); facts.remove(y); }
        }
    }
    // Tickets are 6 euros in advance and 8 at the door; 120 were sold in advance and 45 at the door
    let coin = one("$");
    let bare_ones: Vec<usize> = (0..facts.len()).filter(|k| { let f = &facts[*k]; f.kind == Kind::Amount && f.link.is_none() && !f.asks && (f.u.is_empty() || thing_of(&f.u).is_some() && f.is_amount()) }).collect();
    let prices: Vec<usize> = (0..facts.len()).filter(|k| { let f = &facts[*k]; f.is_amount() && f.u == coin && f.link.is_none() && !f.asks && f.verb == "cost" }).collect();
    if facts.len() == 4 && bare_ones.len() == 2 && prices.len() == 2 && facts[prices[0]].line == facts[prices[1]].line && facts[bare_ones[0]].line == facts[bare_ones[1]].line {
        let own = |a: usize, b: usize| -> Vec<String> { facts[a].label.iter().filter(|l| !facts[b].label.contains(l)).cloned().collect() };
        let (p, q) = (own(prices[0], prices[1]), own(prices[1], prices[0]));
        let hit = |k: usize, l: &[String]| facts[k].label.iter().any(|x| l.contains(x));
        let (a, b) = (bare_ones[0], bare_ones[1]);
        let pair = if hit(a, &p) && hit(b, &q) && !hit(a, &q) && !hit(b, &p) { Some((a, b)) } else if hit(a, &q) && hit(b, &p) && !hit(a, &p) && !hit(b, &q) { Some((b, a)) } else { None };
        if let Some((a, b)) = pair {
            for (price, n, name) in [(prices[0], a, "one kind"), (prices[1], b, "other kind")] { facts[price].u = join(&coin, &one(name), -1); facts[price].soft = None; facts[n].u = one(name); facts[n].sign = 0; facts[n].verb = "be"; }
        }
    }
    // "After 2 hours he has done 36 km. How far does he still have to go": the hours do not matter
    if let ([a, b, c], true) = (&facts[..], ask.has("still left") && ask.u.as_ref().is_some_and(|u| u.contains_key("m")) || ask.has("still left") && ask.has("many")) {
        let k = [a, b, c].iter().position(|f| f.u == one("s") && f.is_amount() && !f.asks && f.near[0].first().is_some_and(|w| w == "after"));
        if let Some(k) = k { let rest: Vec<&Fact> = facts.iter().enumerate().filter(|x| x.0 != k).map(|x| x.1).collect(); if rest.iter().all(|f| f.is_amount() && f.link.is_none() && f.u == rest[0].u) { facts.remove(k); if facts[1].verb.is_empty() || facts[1].verb == "be" { facts[1].sign = -1 } } }
    }
    // 15 km to work and 15 km back
    if let Some(k) = (1..facts.len()).find(|k| { let (a, b) = (&facts[k - 1], &facts[*k]); a.line == b.line && a.u == one("m") && b.u == a.u && a.v == b.v && a.is_amount() && b.is_amount() && a.link.is_none() && b.link.is_none() && b.has("back") }).filter(|_| facts.iter().any(|f| f.u.contains_key("a day"))) {
        let b = facts.remove(k);
        let a = &mut facts[k - 1];
        (a.v, a.said) = (&a.v + &b.v, format!("{} and {}", a.said, b.said));
        let day = Rat::from(86400);
        (a.v, a.u, a.per) = (&a.v / &day, join(&a.u, &one("s"), -1), Some(Unit { u: one("s"), size: day, name: "days".into() }));
    }
    // A bill of 73.50
    for f in facts.iter_mut().filter(|f| f.kind == Kind::Amount && f.u.is_empty() && f.near[0].first().is_some_and(|w| w == "of") && f.has("bill price cost fee fare rent salary wage")) { f.u = one("$") }
    // 2400 a month, and what is spent of it: one month of each
    if facts.len() > 2 && facts[0].u == join(&one("$"), &one("month"), -1) && is_in(facts[0].verb, "earn get") && facts[1..].iter().all(|f| f.is_amount() && f.u == one("$") && f.link.is_none() && f.rel == 0 && !f.asks && f.verb == "spend") && !ask.has("year week day") { facts[0].u = one("$"); facts[0].per = None }
    // 220 tickets at 14 euros and 80 at 9
    for k in 3..facts.len() {
        let [n, p, m, q] = &facts[k - 3..=k] else { break };
        if n.line == q.line && n.verb == q.verb && n.is_amount() && thing_of(&n.u).is_some() && p.u == join(&one("$"), &n.u, -1) && m.is_amount() && m.u.is_empty() && q.u == one("$") && q.link.is_none() && q.near[0].first().is_some_and(|w| w == "at") && [n, p, m, q].iter().all(|f| f.rel == 0 && !f.asks) {
            let (u, r, s, t, l) = (n.u.clone(), p.u.clone(), n.sign, p.sign, n.label.clone());
            (facts[k - 1].u, facts[k - 1].sign, facts[k - 1].label) = (u, s, l);
            (facts[k].u, facts[k].sign) = (r, t);
        }
    }
    // A voucher that somebody has is as good as money that is given back
    if ask.has("pay cost") { for f in facts.iter_mut().filter(|f| f.verb == "be" && f.u == one("$") && !f.asks && f.has("voucher coupon")) { (f.verb, f.sign) = ("deduct", -1) } }
    // It loses a fifth of its value in the first year, and is asked for after one
    if ask.has("worth value") && facts.len() == 3 && facts[2].asks && facts[2].unit.as_ref().is_some_and(|u| u.size == facts[2].v) && facts[0].u == one("$") && facts[1].kind == Kind::Share && facts[1].has("first") && facts[1].per.is_none() && facts[1].label.iter().any(|l| facts[2].said.contains(l.as_str())) { facts.pop(); }
    // A dog eats 350 g a day, a cat 80 g: a day too
    for k in 1..facts.len() {
        let (a, b) = (&facts[k - 1], &facts[k]);
        if let Some(p) = a.per.clone().filter(|p| p.u == one("s") || p.u == one("month")) {
            let same = a.line == b.line && a.verb == b.verb && is_in(a.verb, "eat drink use need take earn save produce make give") && b.kind == Kind::Amount && b.per.is_none() && b.link.is_none() && b.rel == 0 && !b.asks && join(&b.u, &p.u, -1) == a.u && !b.has("plus once first one another extra bonus");
            if same { let f = &mut facts[k]; (f.v, f.u, f.per) = (&f.v / &p.size, join(&f.u, &p.u, -1), Some(p)) }
        }
        // 12 euros a month come in, and 7.50 go out
        let (a, b) = (&facts[k - 1], &facts[k]);
        if let Some(p) = a.per.clone().filter(|p| p.u == one("s") || p.u == one("month")) {
            if a.line == b.line && is_in(a.verb, "get earn") && b.verb == "spend" && b.is_amount() && b.per.is_none() && b.link.is_none() && b.rel == 0 && (b.u.is_empty() && a.u.contains_key("$") || join(&b.u, &p.u, -1) == a.u) && !b.has("once first") && ask.has("year week month save") { let f = &mut facts[k]; (f.v, f.u, f.per) = (&f.v / &p.size, a_of(&p.u), Some(p)) }
        }
    }
    // Two trucks carry 7.5 and 12 tonnes: the two are those that are listed
    if ask.has("together altogether total") && facts.len() > 1 && facts.iter().all(|f| f.is_amount() && f.line == facts[0].line && f.u == facts[0].u && !f.asks) && facts[0].link.as_ref().is_some_and(|l| l.0 == Rat::from(facts.len() as i64)) && facts[1..].iter().all(|f| f.link.is_none()) { facts[0].link = None; if ask.u.is_none() { ask.u = Some(facts[0].u.clone()) } }
    // A printer costs 89 euros and a cartridge 24
    for k in 1..facts.len() {
        let (a, b) = (&facts[k - 1], &facts[k]);
        if a.soft.is_some() && a.verb == "cost" && b.verb == "cost" && a.line == b.line && a.u == one("$") && b.u == a.u && b.soft.is_none() && b.link.is_none() && b.rel == 0 && !b.asks && b.label.len() == 1 && ["a ", "an ", "one "].iter().any(|x| b.said.starts_with(x)) { let n = b.label[0].clone(); facts[k].soft = Some(n) }
    }
    // "A bottle costs 0.90 plus 0.25 deposit": both are for one bottle. What is brought to the house is paid once
    for k in (1..facts.len()).rev() {
        let (a, b) = (&facts[k - 1], &facts[k]);
        let coin = one("$");
        if a.soft.is_some() && a.verb == "cost" && a.is_amount() && a.u == coin && a.rel == 0 && b.is_amount() && b.u == coin && b.line == a.line && b.link.is_none() && b.soft.is_none() && b.rel == 0 && !b.asks && b.said.starts_with("plus ") && b.near[1].first().is_some_and(|w| is_in(w, "deposit fee tax surcharge")) {
            let b = facts.remove(k);
            let a = &mut facts[k - 1];
            (a.v, a.said) = (&a.v + &b.v, format!("{} {}", a.said, b.said));
            a.words.extend(b.words);
        }
    }
    // Snow that falls makes the snow deeper
    if facts.first().is_some_and(|f| f.verb == "snow" && f.u == one("m")) { for f in facts.iter_mut().filter(|f| f.verb == "fall") { f.sign = 1 } }
    // What is read is not left to be read
    if ask.has("left remain remains still") && facts.len() > 2 && facts[0].is_amount() && facts[0].verb == "be" {
        let u = facts[0].u.clone();
        for f in facts[1..].iter_mut().filter(|f| !f.asks && f.sign == 0 && f.rel == 0 && f.link.is_none() && is_in(f.verb, "read finish solve paint walk ride cycle hike swim") && (f.kind == Kind::Share || f.kind == Kind::Amount && f.u == u)) { f.sign = -1 }
    }
    // A pack of 20 costs 8 euros: 20 of what the story counts
    let counts: Vec<String> = facts.iter().filter_map(|f| f.u.iter().find(|(n, k)| **k > 0 && !is_in(n, BASES)).map(|x| x.0.clone())).fold(vec![], |mut v, n| { if !v.contains(&n) { v.push(n) } v });
    if let [n] = &counts[..] { for f in facts.iter_mut().filter(|f| f.has("pack box bag packet carton")) { if let Some(l) = f.link.as_mut().filter(|l| l.1.is_empty()) { l.1 = one(n) } } }
    // Two hoses: one so and the other so. Their number says nothing more
    if let Some(k) = (0..facts.len()).find(|k| { let f = &facts[*k]; f.is_amount() && !f.asks && f.v.is_int() && thing_of(&f.u).is_some() && f.link.is_none() && Rat::from(facts[k + 1..].iter().filter(|g| !g.asks).count() as i64) == f.v && facts[k + 1..].iter().any(|g| { let t = g.said.to_lowercase(); t.starts_with("the other") || t.starts_with("the second") }) && !facts.iter().any(|g| g.u != f.u && g.u.keys().any(|n| f.u.contains_key(n))) }) { facts.remove(k); }
    // "5 red, 7 blue and 8 green pencils": all of them are pencils
    for k in (1..facts.len()).rev() {
        let (a, b) = (&facts[k - 1], &facts[k]);
        if a.line == b.line && a.u.is_empty() && a.kind == Kind::Amount && a.link.is_none() && b.is_amount() && b.link.is_none() && thing_of(&b.u).is_some() && a.near[1].first().is_some_and(|w| is_in(w, ADJ)) && a.near[1].get(1).is_none_or(|w| w == "and") && (b.near[1].first().is_some_and(|w| is_in(w, ADJ)) || b.label.first().is_some_and(|w| is_in(w, ADJ))) { facts[k - 1].u = facts[k].u.clone() }
    }
    // 250 ml at a time: so much is in each of the glasses that are asked for
    if let Some(n) = ask.noun.clone().filter(|n| is_in(n, HOLDER) && !facts.iter().any(|f| f.u.contains_key(n))) {
        for f in facts.iter_mut().filter(|f| f.is_amount() && f.link.is_none() && !f.asks && ["at a time", "each time", "every time"].iter().any(|t| f.said.to_lowercase().ends_with(t))) { (f.u, f.sign) = (join(&f.u, &one(&n), -1), 0) }
    }
    if facts.iter().any(|f| f.has("ratio")) { for f in &mut facts { f.link = None } }
    // A night in a hotel is as good as a day
    if facts.iter().any(|f| f.u.contains_key("night") && f.u.contains_key("$")) && facts.iter().any(|f| !f.asks && f.u.contains_key("s")) {
        for f in facts.iter_mut().filter(|f| f.u.contains_key("night")) { let n = f.u.remove("night")?; f.v = &f.v * &(if n > 0 { Rat::from(86400) } else { &Rat::one() / &Rat::from(86400) }); f.u = join(&f.u, &one("s"), n) }
    }
    // Two sisters have 3.20 and 4.60: one amount for each of them
    for k in 0..facts.len() {
        let n = facts[k..].iter().take_while(|f| f.line == facts[k].line && f.is_amount() && (f.u == facts[k].u || f.u.is_empty()) && f.verb == "be").count();
        if n > 1 && facts[k].link.as_ref().is_some_and(|l| l.0 == Rat::from(n as i64) && thing_of(&l.1).is_some_and(|x| is_in(x, "sister brother friend child boy girl person"))) { 
            let v = facts[k..k + n].iter().fold(Rat::zero(), |x, f| &x + &f.v);
            let said = facts[k..k + n].iter().map(|f| f.said.clone()).collect::<Vec<_>>().join(" and ");
            let u = facts[k + n - 1].u.clone();
            if !u.is_empty() && u != one("month") { facts.drain(k + 1..k + n); let f = &mut facts[k]; (f.v, f.u, f.link, f.per, f.said) = (v, u, None, None, said); break }
        }
    }
    // She shares with her 3 friends, and then they are four
    let mut notes = vec![];
    if !ask.has("friend friends") { for f in facts.iter_mut().filter(|f| !f.asks && f.is_amount() && f.link.is_none() && is_in(f.verb, "share split divide") && f.near[0].iter().any(|w| w == "with") && thing_of(&f.u).is_some_and(|n| is_in(n, "friend sister brother person cousin child neighbour colleague classmate"))) {
        f.v = &f.v + &Rat::one();
        notes.push(format!("Whoever shares gets a part as well, and so it is shared among {}.", super::solve::num(&f.v)));
    } }
    // "35 km to work 5 days a week": on each of these days
    if facts.iter().any(|f| f.u.contains_key("a day")) {
        let day = Rat::from(86400);
        if let [k] = (0..facts.len()).filter(|k| facts[*k].u == one("m") && !facts[*k].asks).collect::<Vec<_>>()[..] { if facts[k].link.is_none() && facts.iter().all(|f| f.asks || f.u.contains_key("a day") || f.u == one("m")) && is_in(facts[k].verb, "drive walk run ride cycle go travel swim jog") { let f = &mut facts[k]; (f.v, f.u, f.per) = (&f.v / &day, join(&f.u, &one("s"), -1), Some(Unit { u: one("s"), size: day, name: "days".into() })) } }
    }
    // Whoever sits down takes a seat, and a car that is parked a space
    if let Some(n) = ask.noun.clone().filter(|n| is_in(n, "seat space place spot") && ask.has("free empty left available")) {
        let place = one(&n);
        for f in facts.iter_mut().filter(|f| !f.asks && f.kind == Kind::Amount && f.link.is_none() && f.soft.is_none() && (f.u.is_empty() || thing_of(&f.u).is_some_and(|n| is_in(n, "person car passenger guest visitor child spectator student pupil")))) {
            (f.sign, f.u) = (if f.has("off out leave leaves left") { 1 } else { -1 }, place.clone());
        }
    }
    // "He gives a third of them to Mia and 6 to Leo. How many does he keep?"
    if ask.u.is_none() && ask.noun.is_none() && ask.has("many") && (ask.has("keep left") || ask.has("now")) {
        let kinds: Vec<Units> = facts.iter().filter(|f| !f.u.is_empty()).map(|f| f.u.clone()).fold(vec![], |mut v, u| { if !v.contains(&u) { v.push(u) } v });
        if let ([u], true) = (&kinds[..], facts.iter().all(|f| f.link.is_none() && f.soft.is_none())) {
            if thing_of(u).is_some() { for f in facts.iter_mut().filter(|f| f.kind == Kind::Amount && f.u.is_empty() && f.sign != 0) { f.u = u.clone() } ask.u = Some(u.clone()) }
        }
    }
    // Passengers are people
    let roles: Vec<String> = facts.iter().flat_map(|f| f.u.keys().chain(&f.soft).chain(f.link.iter().flat_map(|l| l.1.keys()))).chain(ask.u.iter().flat_map(|u| u.keys())).filter(|n| is_in(n, "passenger guest student pupil visitor spectator child")).cloned().collect();
    if let Some(role) = roles.first().filter(|r| roles.iter().all(|x| x == *r) && !facts.iter().any(|f| f.u.keys().chain(&f.soft).any(|n| is_in(n, "adult man woman boy girl")))) {
        let same = |u: &mut Units| if let Some(k) = u.remove("person") { u.insert(role.clone(), k); };
        for f in &mut facts { same(&mut f.u); if let Some(l) = &mut f.link { same(&mut l.1) } }
        if let Some(u) = &mut ask.u { same(u) }
    }
    if ask.has("each every") { if let Some(k) = facts.iter().position(|f| f.asks && f.v.is_one() && f.unit.is_none() && facts.iter().any(|g| !g.asks && g.is_amount() && g.u == f.u) && facts.iter().any(|g| f.u.keys().any(|n| g.u.get(n) == Some(&-1)))) { facts.remove(k); } }
    // A bar, a cake or a day of which the parts are known: all of it is one
    if facts.len() > 1 && facts.iter().all(|f| f.kind == Kind::Share && !f.asks && f.rel == 0 && f.per.is_none()) && ask.has("left remains remain rest") && ask.u.is_none() {
        let mut all = Fact { said: "All of it is 1".into(), verb: "be", ..bare() };
        all.part = usize::MAX;
        facts.insert(0, all);
        ask.noun = Some("part".into());
    }
    // Cubic metres and litres in one story
    if facts.iter().any(|f| f.u.contains_key("l")) || ask.u.as_ref() == Some(&one("l")) {
        let cube = Units::from([("m".into(), 3)]);
        for f in facts.iter_mut().filter(|f| f.u == cube) { (f.v, f.u, f.unit) = (&f.v * &Rat::from(1000), one("l"), None) }
    }
    // 150 ml five times a day: so much every time
    if let Some(line) = facts.iter().find(|f| f.u.get("time") == Some(&1) && f.u.len() == 2).map(|f| f.line) {
        if let Some(f) = facts.iter_mut().find(|f| f.line == line && f.is_amount() && f.link.is_none() && !f.u.is_empty()) { f.u = join(&f.u, &one("time"), -1); f.soft = None }
    }
    wish(&mut ask, &facts);
    // Weeks and days in a year
    if let Some(per) = facts.iter().filter(|f| f.u.get("s") == Some(&-1)).find_map(|f| f.per.clone()) {
        let half = Rat::from(6);
        for f in facts.iter_mut().filter(|f| f.u == one("month") && f.kind == Kind::Amount && f.link.is_none() && (&f.v / &half).is_int()) {
            let (days, how) = if per.name.starts_with("week") { (364, "52 weeks") } else { (365, "365 days") };
            f.v = &f.v * &Rat::from(days * 7200);
            f.u = one("s");
            f.unit = None;
            notes.push(format!("A year was counted as {how}."));
        }
    }
    // It rose from 35 to 62: by so much
    if let Some(k) = (1..facts.len()).find(|k| { let (a, b) = (&facts[k - 1], &facts[*k]); a.part == b.part && a.u == b.u && !a.u.is_empty() && a.is_amount() && b.is_amount() && a.link.is_none() && a.near[0].first().is_some_and(|w| w == "from") && b.near[0].first().is_some_and(|w| w == "to") && ask.noun.as_deref() != Some("percent") && ask.words.iter().any(|w| verb(w) == Some(b.verb)) }) {
        let a = facts.remove(k - 1);
        let b = &mut facts[k - 1];
        b.v = (&b.v - &a.v).abs();
        b.gap = true;
        if ask.u.is_none() { ask.u = Some(b.u.clone()) }
    }
    // Trips are needed for what a truck carries at once
    if let (Some(n), [a, b]) = (ask.u.as_ref().and_then(|u| thing_of(u)).cloned(), &facts[..]) {
        if !a.asks && b.asks && a.u == b.u && a.is_amount() && b.is_amount() && a.soft.as_ref().is_none_or(|s| !facts.iter().any(|f| f.u.contains_key(s))) && a.link.is_none() && b.link.is_none() && is_in(a.verb, "carry hold take transport load") && ask.has("needed need necessary must") { facts[0].soft = Some(n) }
    }
    // So much in the morning and so much in the evening is so much every day
    let times: Vec<usize> = (0..facts.len()).filter(|k| facts[*k].has("morning evening noon afternoon lunch breakfast dinner midday") && !facts[*k].asks).collect();
    if times.len() > 1 && times.iter().all(|k| facts[*k].u == facts[times[0]].u && facts[*k].is_amount() && facts[*k].link.is_none() && facts[*k].line == 0) && (ask.u == Some(one("s")) || facts.iter().any(|f| f.asks && f.u == one("s"))) && !ask.has("morning evening") {
        let sum = times.iter().fold(Rat::zero(), |x, k| &x + &facts[*k].v);
        let said = times.iter().map(|k| facts[*k].said.clone()).collect::<Vec<_>>().join(" and ");
        let day = Rat::from(86400);
        let f = Fact { v: &sum / &day, u: join(&facts[times[0]].u, &one("s"), -1), per: Some(Unit { u: one("s"), size: day, name: "days".into() }), said, ..facts[times[0]].clone() };
        let mut k = 0;
        facts.retain(|_| { k += 1; !times[1..].contains(&(k - 1)) });
        facts[times[0]] = f;
        notes.push("Both together were taken as what is needed every day.".into());
    }
    // "1 kg of pears for 2.80" in a story about money
    let coin = one("$");
    if ask.u.as_ref() == Some(&coin) {
        for f in facts.iter_mut().filter(|f| !f.asks && f.verb == "buy" && f.u != coin) {
            if let Some((v, u)) = f.link.clone().filter(|l| l.1 == coin) { f.link = Some((f.v.clone(), f.u.clone())); (f.v, f.u, f.unit) = (v, u, None); f.sign = -1; }
        }
    }
    // "A box holds 12 eggs" is a number for each box only where boxes are spoken of again
    let counted: Vec<Units> = facts.iter().filter(|f| f.kind == Kind::Amount).map(|f| f.u.clone()).chain(facts.iter().filter_map(|f| f.link.clone()).map(|l| l.1)).chain(ask.u.clone()).collect();
    for f in &mut facts { if f.soft.as_ref().is_some_and(|n| !counted.contains(&one(n)) && !counted.iter().any(|u| u.get(n) == Some(&-1))) { f.soft = None } }
    // A hen lays 5 eggs a week, and there are 12 hens
    for f in facts.iter_mut().filter(|f| f.soft.is_some() && f.rate()) { let n = f.soft.take()?; f.u = join(&f.u, &one(&n), -1) }
    // Bags of 8: 8 of what was spoken of
    if let Some(n) = facts.iter().find(|f| f.is_amount() && thing_of(&f.u).is_some()).and_then(|f| thing_of(&f.u).cloned()) {
        for f in facts.iter_mut().filter(|f| !f.u.is_empty() && f.u.keys().all(|m| f.u[m] < 0 && !is_in(m, BASES) && *m != n)) { f.u = join(&f.u, &one(&n), 1) }
    }
    // What there is comes first, whatever the story begins with: "An alloy contains 60 % copper. How much is in 450 g"
    // "The rent goes up by 4 %. It was 850": what was comes first
    if facts.len() > 1 && facts[0].kind == Kind::Share && facts[0].rel != 0 && facts[1].is_amount() && facts[1].line > 0 && facts[1].has("was were before cost") && !facts[1].has("now") { facts.swap(0, 1) }
    if let Some(k) = facts.iter().position(|f| f.is_amount()).filter(|k| *k > 0 && !facts[0].has("number") && !(ask.has("have") && ask.has("did")) && facts.iter().filter(|f| f.kind == Kind::Share).count() < 3 && (facts[..*k].iter().all(|f| f.kind == Kind::Share && f.rel == 0) || *k == 1 && facts[0].kind == Kind::Times && !facts[0].than.is_empty())) {
        let f = facts.remove(k);
        facts.insert(0, f);
    }
    // "Half of my 28 stickers": first the stickers
    for k in 1..facts.len() { if facts.iter().filter(|f| f.kind == Kind::Share).count() < 3 && facts[k - 1].kind == Kind::Share && facts[k].is_amount() && facts[k].part == facts[k - 1].part && facts[k].said.contains(" of ") && k == 1 { facts.swap(0, 1) } }
    Some(Story { notes, facts, ask })
}
/// The unit of what is asked for, where only the thing is named: "how much flour" after "300 g of flour"
fn wish(a: &mut Ask, facts: &[Fact]) {
    if a.u.is_some() { return }
    // A clock that loses minutes every day
    if facts.iter().any(|f| f.u.contains_key("a day") && is_in(f.verb, "lose gain")) && a.has("much many slow fast late") { a.u = Some(one("s")); return }
    let Some(n) = &a.noun else {
        let told: Vec<&Fact> = facts.iter().filter(|f| !f.asks).collect();
        // Two things go together, one of them is given, and so the other is asked for
        if let Some((l, f)) = told.iter().find_map(|f| f.link.clone().map(|l| (l.1, f.u.clone()))) {
            if facts.iter().any(|x| x.asks && x.u == l) { a.u = Some(f); return }
            if facts.iter().any(|x| x.asks && x.u == f) { a.u = Some(l); return }
        }
        if a.has("many") {
            // "How many does it make": what the story counts, if that is one kind of thing
            let mut v: Vec<&String> = told.iter().flat_map(|f| f.u.iter()).filter(|(n, k)| **k > 0 && !is_in(n, BASES)).map(|x| x.0).collect();
            v.sort();
            v.dedup();
            if let ([n], true) = (&v[..], told.iter().any(|f| f.rate())) { a.u = Some(one(n)); return }
            let mut v: Vec<&String> = told.iter().filter_map(|f| f.soft.as_ref()).collect();
            v.dedup();
            if let ([n], true) = (&v[..], a.has("buy get afford fit need") && facts.iter().any(|f| f.u == one("$"))) { a.u = Some(one(n)) }
            return;
        }
        // "How much do four people use": what the story has a rate of
        let rates: Vec<&&Fact> = told.iter().filter(|f| f.rate()).collect();
        if let (true, [r], true) = (a.has("much"), &rates[..], told.iter().all(|f| f.rate())) {
            if let Some((n, _)) = r.u.iter().find(|x| *x.1 > 0) { a.u = Some(one(n)); return }
        }
        if a.has("much") && !a.has("many more") {
            // "How much does it eat": what is eaten has one measure
            let mut v: Vec<&str> = told.iter().flat_map(|f| f.u.iter()).filter(|(n, k)| **k > 0 && is_in(n, "kg l")).map(|x| x.0.as_str()).collect();
            v.dedup();
            if let ([n], true, false) = (&v[..], told.iter().any(|f| f.rate()), facts.iter().any(|f| f.u.contains_key("$"))) { a.u = Some(one(n)); return }
        }
        // "What is it now": the only thing that has a measure
        if !a.has("many much") && a.has("now then today") {
            let mut u: Vec<Units> = told.iter().filter(|f| f.is_amount()).map(|f| f.u.clone()).collect();
            u.dedup();
            if let [u] = &u[..] { a.u = Some(u.clone()); return }
        }
        if a.has("worth") && facts.iter().any(|f| f.u == one("$")) { a.u = Some(one("$")) }
        if (a.has("much") || a.has("total bill sum") && !a.has("many long far")) && facts.iter().any(|f| f.u.contains_key("$") || f.link.as_ref().is_some_and(|l| l.1.contains_key("$"))) { a.u = Some(one("$")) }
        return;
    };
    if let Some(f) = facts.iter().find(|f| !f.asks && f.of.contains(n)) { a.u = f.link.clone().map(|l| l.1); return }
    if let Some(f) = facts.iter().find(|f| !f.asks && f.label.contains(n) && f.is_amount() && !f.u.is_empty()) { a.u = Some(f.u.clone()); return }
    if facts.iter().any(|f| !f.asks && f.kind == Kind::Share && f.label.contains(n)) && !facts.iter().any(|f| !f.asks && f.is_amount()) { a.u = facts.iter().find(|f| f.asks && f.is_amount()).map(|f| f.u.clone()); return }
    // 340 km at 6.5 litres for each 100 km
    for r in facts.iter().filter(|f| f.rate() && !f.u.contains_key("$") && !f.u.contains_key("a day")) {
        for x in facts.iter().filter(|x| x.asks && x.is_amount() && !x.u.is_empty()) {
            let u = join(&r.u, &x.u, 1);
            if u.len() < r.u.len() && u.values().all(|k| *k > 0) { a.u = Some(u); return }
        }
    }
    if is_in(n, "paint water milk juice petrol gas gasoline fuel diesel oil lemonade varnish") && facts.iter().any(|f| f.u.contains_key("l")) { a.u = Some(one("l")); return }
    let power = if is_in(n, "fence fencing border ribbon wire string skirting tape rope hedge") { 1 } else if is_in(n, "wallpaper carpet lawn turf area space fabric") { 2 } else { return };
    a.u = Some(Units::from([("m".into(), power)]));
}
/// "3.20 for 2 kg", "18 km in 45 minutes", "5 apples cost 2 euros": so much of one goes with so much of the other
fn links(v: Vec<(C, usize, usize)>) -> Vec<(C, usize, usize)> {
    let mut out: Vec<(C, usize, usize)> = vec![];
    let mut k = 0;
    while k < v.len() {
        let mut c = v[k].clone();
        // 6 and 3 hours
        if let (C::Q(f), Some((C::W(w, _), ..)), Some((C::Q(g), ..))) = (&mut c.0, v.get(k + 1), v.get(k + 2)) {
            if let Some(u) = g.unit.as_ref().filter(|_| w == "and" && f.is_amount() && f.u.is_empty() && g.is_amount()) { (f.v, f.u, f.unit) = (&f.v * &u.size, g.u.clone(), g.unit.clone()) }
        }
        if let (C::Q(f), Some((C::W(w, _), ..)), Some((C::Q(g), _, end))) = (&mut c.0, v.get(k + 1), v.get(k + 2)) {
            let last = matches!(v.get(k + 3), Some((C::W(w, _), ..)) if is_in(w, "each apiece"));
            let time = g.u == one("s") || g.u == one("month");
            let cost = k > 0 && matches!(&v[k - 1].0, C::W(w, _) if verb(w) == Some("cost"));
            let good = f.is_amount() && g.is_amount() && (f.u != g.u || cost && f.u.is_empty()) && f.soft.is_none() && g.soft.is_none() && g.rel == 0 && f.rel == 0 && !last;
            // "I pay with a 10 euro note for 3 snacks": the note is no price
            let note = f.u == one("$") && k > 1 && matches!((&v[k - 1].0, &v[k - 2].0), (C::W(a, _), C::W(b, _)) if is_in(a, "a an") && b == "with");
            let to = !note && match &**w { "for" => !(time && f.u == one("$")), "in" => time && f.u != one("month") && f.u != one("s"), "with" | "on" => f.u == one("m") && g.u == one("l"), _ => false };
            if good && to && (cost || !f.u.is_empty() || !g.u.is_empty()) {
                f.link = Some((g.v.clone(), g.u.clone()));
                f.per = g.unit.clone();
                f.of = g.label.clone();
                c.2 = *end;
                k += 2;
            }
        }
        out.push(c);
        k += 1;
    }
    out
}
fn clause(c: &[(C, usize, usize)], told: &[Fact], before: Option<&Fact>, asks: bool) -> Option<Vec<Fact>> {
    let w = |k: usize| match c.get(k) { Some((C::W(w, _), ..)) => w.as_str(), _ => "" };
    let mut words: Vec<String> = vec![];
    let mut label: Vec<String> = vec![];
    let (mut found, mut at): (Option<&'static str>, usize) = (None, c.len());
    let mut names: Vec<(usize, String, String)> = vec![];
    let mut k = 0;
    while k < c.len() {
        let C::W(x, cap) = &c[k].0 else { k += 1; continue };
        let prev = if k > 0 { w(k - 1) } else { "" };
        // 26 pupils on average: they are counted like any others
        if !asks && x == "average" && prev == "on" { k += 1; continue }
        words.push(x.clone());
        // The 3 m board
        let sized = k > 0 && is_in(x, HOLDER) && matches!(&c[k - 1].0, C::Q(g) if g.unit.is_some() && g.u != one("$"));
        // A 25 % increase
        let sized = sized || k > 0 && is_in(x, "increase decrease discount drop rise raise fall cut") && matches!(&c[k - 1].0, C::Q(g) if g.kind == Kind::Share);
        // A 5 km run
        let sized = sized || k > 0 && is_in(x, "run walk ride trip race hike swim journey flight route drive") && !is_in(w(k + 1), "in at") && matches!(&c[k - 1].0, C::Q(g) if g.u == one("m") && g.is_amount());
        let thing = sized || is_in(prev, DETS) && !(is_in(prev, "a an one") && verb(x).is_some() && x.ends_with('s')) || is_in(prev, "with of for from among between") && plural(x) || is_in(prev, ADJ) && !is_in(prev, "more") && !(prev == "orange" && x.ends_with('s') && verb(x).is_some());
        // Five friends each pay 7.40
        let thing = thing && !(prev == "each" && k > 1 && !small(w(k - 2)) && verb(x).is_some()) || k == 0 && x == "paint" && w(1) == "for";
        let be = is_in(x, BE);
        // The first, the second, the other
        let next = w(k + 1);
        if is_in(x, "first second third fourth other") && prev == "the" && (next.is_empty() || is_in(next, BE) || verb(next).is_some() && !plural(next)) || x == "one" && is_in(next, BE) {
            names.push((k, prev.to_string(), x.clone()));
            label.push(x.clone());
            k += 1;
            continue;
        }
        if x == "left" && (k + 1 == c.len() || is_in(prev, BE) || asks || is_in(w(k + 1), "over in on at for of and")) || small(x) && x != "left" && !be && !(x == "till" && thing) {
            // It says nothing about the numbers
        } else if asks && is_in(x, "not no neither") {
            // What is not is asked for
        } else if be || verb(x).is_some() && !(thing && prev != "that" && prev != "all") && !(names.last().is_some_and(|n| n.0 + 1 == k) && !x.ends_with('s') && (verb(w(k + 1)).is_some() || is_in(w(k + 1), BE))) {
            let v = if be { "be" } else { verb(x)? };
            if found.is_none() || found == Some("be") { (found, at) = (Some(v), k) }
        } else if is_in(x, TURNS) && !(asks && x == "average") && !(x == "till" && thing) && !(asks && is_in(x, "no not until till without neither first")) || x.ends_with("n't") && !asks { return None
        } else {
            // A name stands behind an article, a preposition or another name, at the beginning, or has a capital
            let next = w(k + 1);
            let chained = names.last().is_some_and(|n| n.0 + 1 == k);
            let there = thing || *cap || asks && is_in(prev, "first more") || asks && x == "missing" && prev == "still" || k == 0 || is_in(prev, PREPS) || is_in(prev, "than as next last first second third") || prev.is_empty() || chained || is_in(prev, "how many much what which") || is_in(next, BE) || verb(next).is_some() || is_in(prev, BE) || is_in(x, ADJ) || is_in(x, FREE) || k > 0 && verb(prev).is_some();
            if !there { return None }
            let s = singular(x.strip_suffix("'s").unwrap_or(x));
            names.push((k, prev.to_string(), s.clone()));
            label.push(s);
        }
        k += 1;
    }
    if asks { words.retain(|w| !is_in(w, "average no not until till without neither first")) }
    let has = |l: &str| words.iter().any(|w| is_in(w, l));
    if has("not no never without except unless either neither nor or if least most average until") { return None }
    // How round things are measured is known to others
    if has("circle circular radius diameter circumference sphere spherical cylinder cylindrical cone cube cubic triangle triangular hexagonal") { return None }
    let verb = found.unwrap_or("");
    let money = one("$");
    // The thing that the sentence is about, before its verb
    let subject = names.iter().rev().find(|n| n.0 < at && !is_in(&n.1, "of in on at to for from with by into"));
    let subject = subject.map(|(k, det, n)| (names.iter().rev().find(|m| m.0 >= *k && m.0 < at && m.0 - k < 3 && !is_in(&m.1, "of in on at to for from with by into")).map_or(n.clone(), |m| m.2.clone()), det.clone(), *k));
    let subject = subject.map(|(n, det, k)| { let j = names.iter().filter(|m| m.0 < k && m.0 + 1 == k).map(|m| m.1.clone()).next(); (n, j.unwrap_or(det), k) });
    let mut out: Vec<Fact> = vec![];
    for (k, x) in c.iter().enumerate() {
        let C::Q(f) = &x.0 else { continue };
        let mut f = (**f).clone();
        let prev = if k > 0 { w(k - 1) } else { "" };
        let next = w(k + 1);
        // In 1970 is a year, and no amount of anything
        if prev == "in" && f.u.is_empty() && f.kind == Kind::Amount && f.v >= Rat::from(1500) && f.v < Rat::from(2200) { return None }
        // A number alone behind "costs" or "for" is an amount of money, and behind "for" after an amount of money so many of the things
        // A pack of 20 holds 20
        if f.kind == Kind::Amount && f.u.keys().all(|n| f.u[n] < 0) && !(prev == "of" && k > 1 && is_in(&singular(w(k - 2)), HOLDER)) {
            let coins = is_in(verb, COST) && (k > at || prev == "for" || prev == "at") || is_in(prev, "at for") && (next == "each" || out.last().is_some_and(|p| p.is_amount()) || names.iter().any(|n| n.0 + 1 == k)) || has("price fee entry admission costs worth salary wage rent income budget") || told.iter().chain(&out).any(|p| p.u.contains_key("$") && p.unit.is_none() && p.verb == verb) || is_in(prev, "plus") && told.iter().any(|p| p.u.contains_key("$"));
            let wage = f.u.len() == 1 && (f.u.contains_key("s") || f.u.contains_key("month")) && is_in(verb, "get receive make");
            // He has 60 cows and sells 20: cows, for nobody spoke of money
            // He has 8 kites and sells 3 for 6 euros: the money is named behind it
            let coins = coins && !(is_in(verb, "sell buy") && k == at + 1 && f.u.is_empty() && f.link.is_none() && is_in(next, "for at") && matches!(c.get(k + 2), Some((C::Q(g), ..)) if g.u.contains_key("$")));
            let coins = coins && !(is_in(verb, "sell buy") && k == at + 1 && f.u.is_empty() && f.link.is_none() && next.is_empty() && !asks && told.iter().any(|p| p.is_amount() && thing_of(&p.u).is_some()) && !told.iter().any(|p| p.u.contains_key("$") || p.link.as_ref().is_some_and(|l| l.1.contains_key("$"))));
            // "A sweater costs 35 euros. I buy 2": two sweaters, and not two euros
            if coins && !asks && is_in(verb, "buy sell") && k == at + 1 && f.u.is_empty() && f.link.is_none() && next.is_empty() { return None }
            // 15 new ones are none, and "a jacket costs 39.90 and a cap 14.50" says it once for both
            let coins = coins && next != "ones" && !next_is(c, k, "ones") && !next_is(c, k + 1, "ones") || found.is_none() && prev == "of" && next.is_empty() && k > 1 && matches!(&c[k - 2].0, C::W(w, _) if is_in(w, "bill price cost fee fare rent salary")) || found.is_none() && is_in(&next, "on for") && prev != "on" && before.is_some_and(|b| b.verb == "spend" && b.u == money && b.near[1].first().is_some_and(|w| is_in(w, "on for"))) || found.is_none() && prev == "for" && next.is_empty() && before.is_some_and(|b| is_in(b.verb, COST) && b.u.contains_key("$")) || found.is_none() && next.is_empty() && before.is_some_and(|b| is_in(b.verb, "cost") && b.u == money && b.link.is_none());
            if coins || wage { f.u = join(&f.u, &money, 1) }
        }
        if let (Some((v, u)), true) = (&f.link, f.u.is_empty() || f.link.as_ref().is_some_and(|l| l.1.is_empty())) {
            let (v, mut u) = (v.clone(), u.clone());
            if f.u.is_empty() && (is_in(verb, "cost") || verb == "be") { f.u = money.clone() }
            if u.is_empty() { u = if f.u == money { one(&subject.as_ref()?.0) } else { money.clone() } }
            f.link = Some((v, u));
        }
        f.verb = if verb.is_empty() { before.map_or("", |b| b.verb) } else { verb };
        f.words = words.clone();
        let mut own = f.label.clone();
        own.extend(label.iter().cloned());
        f.label = own;
        // There and back is twice as far, or it is not
        if f.u.get("m") == Some(&1) && !f.speed() && (0..c.len()).any(|j| w(j) == "and" && w(j + 1) == "back") { if next == "to" && f.is_amount() { f.v = &f.v * &Rat::from(2) } else { return None } }
        // On weekdays means five times a week
        for (l, n) in [("weekday weekdays", 5), ("weekend weekends", 2), ("friday", 5)] {
            if !has(l) || n == 5 && l == "friday" && !words.join(" ").contains("monday to friday") { continue }
            if f.kind != Kind::Amount || f.rate() || f.link.is_some() { return None }
            f.v = &f.v * &Rat::from(n);
            f.often = n;
        }
        // Every day so much
        let time = |j: usize| (is_in(w(j), "every each") || j > k && is_in(w(j), "a an") && !is_in(w(j - 1), "in after for within of once twice half")) && is_in(w(j + 1), "day week month year hour minute");
        if let Some(j) = (0..c.len()).find(|j| time(*j)).filter(|_| f.is_amount() && f.link.is_none() && f.soft.is_none() && !f.u.is_empty() && f.u != one("s") && f.u != one("month") && !asks) {
            let u = measure(&[w(j + 1)], false)?.0;
            f.u = join(&f.u, &u.u, -1);
            f.v = &f.v / &u.size;
            f.per = Some(u);
        }
        // 3 glasses of 0.3 litres every day: so many glasses a day, and so much in each
        if prev == "of" && f.per.as_ref().is_some_and(|p| p.u == one("s") && f.u.get("s") == Some(&-1) && f.u.len() == 2) && f.link.is_none() {
            if let (Some(g), Some((C::Q(q), ..))) = (out.last_mut().filter(|g| g.is_amount() && g.link.is_none() && thing_of(&g.u).is_some()), k.checked_sub(2).and_then(|j| c.get(j))) {
                if q.v == g.v { let per = f.per.take()?; f.v = &f.v * &per.size; f.u = join(&join(&f.u, &one("s"), 1), &g.u, -1); g.v = &g.v / &per.size; g.u = join(&g.u, &one("s"), -1); g.per = Some(per); g.soft = None }
            }
        }
        // 6 euros a week, and 3.50 of it are spent
        if f.is_amount() && next == "of" && is_in(w(k + 2), "it that them") { if let Some(p) = told.iter().chain(&out).last().filter(|p| p.per.is_some() && p.u.contains_key("$") && (f.u.is_empty() || f.u == money)) { f.v = &f.v / &p.per.as_ref()?.size; f.u = p.u.clone(); f.per = p.per.clone(); } }
        // The side of a square is both sides of a rectangle
        if words.iter().any(|w| w == "square") && f.u == one("m") {
            if !f.is_amount() || f.link.is_some() || f.rel != 0 || c.iter().filter(|x| matches!(&x.0, C::Q(g) if g.u == one("m"))).count() > 1 { return None }
            // Around it are four of them
            if has("perimeter around fence") { f.v = &f.v / &Rat::from(4) }
            (f.kind, f.u) = (Kind::Shape(vec![f.v.clone(), f.v.clone()]), Units::new());
        }
        // Pieces of 75 cm
        let of = names.iter().find(|n| n.0 + 2 == k && prev == "of" && plural(w(k - 2)) && f.is_amount() && thing_of(&f.u).is_none()).map(|n| n.2.clone());
        // "Pens are sold in packs of 4": so many pens for each pack. To pack is a verb as well, but not behind "in"
        let of = of.or_else(|| (k > 2 && prev == "of" && f.u.is_empty() && f.is_amount() && is_in(w(k - 3), "in by") && plural(w(k - 2))).then(|| singular(w(k - 2))).filter(|n| is_in(n, HOLDER)));
        if let (Some(n), true, Some((what, ..))) = (&of, f.u.is_empty() && is_in(verb, "be sell come buy"), subject.as_ref().filter(|s| plural(&raw_at(c, s.2)) && s.2 < k)) { if is_in(n, HOLDER) && what != n { f.u = one(what) } }
        if let Some(n) = &of { f.u = join(&f.u, &one(n), -1) }
        // Each step is 70 cm; a box holds 12 eggs; 6 euros for children
        let free = f.is_amount() && f.link.is_none() && f.soft.is_none();
        let every = k > 0 && (0..k).rev().find(|j| matches!(c[*j].0, C::Q(_))).is_some_and(|j| { let j = if j > 0 && w(j - 1) == "the" { j - 1 } else { j }; j > 1 && w(j - 1) == "of" && is_in(w(j - 2), "each one") });
        let pairs = !every && !c[..at.min(c.len())].iter().any(|c| matches!(&c.0, C::W(w, _) if w == "each")) && !is_in(next, "each apiece") && out.last().is_some_and(|p| free && p.is_amount() && p.link.is_none() && p.u != f.u && p.rel == 0 && f.rel == 0 && at < k && c[..at].iter().any(|c| matches!(c.0, C::Q(_))));
        if free && !pairs || f.rate() && matches!(&subject, Some((_, d, _)) if is_in(d, "each every a an")) {
            let counted = |p: &&Fact| p.is_amount() && p.link.is_none() && p.u.len() == 1 && thing_of(&p.u).is_some() && p.u != f.u;
            let last = || out.iter().rev().find(counted).or_else(|| told.iter().rev().find(counted)).and_then(|p| p.u.keys().next().cloned()).or_else(|| out.iter().chain(told).rev().find_map(|p| p.link.as_ref().and_then(|l| thing_of(&l.1).or(thing_of(&p.u)).cloned())));
            let every = every || prev == "for" && k > 1 && w(k - 2) == "each" || prev == "each" && k < 3 && found.is_none();
            if every || next == "each" && self::verb(w(k + 2)).is_none() && !is_in(w(k + 2), BE) || next == "apiece" || w(k + 2) == "each" && is_in(next, "for in") {
                f.u = join(&f.u, &one(&last().or_else(|| subject.as_ref().map(|s| s.0.clone())).or_else(|| names.iter().find(|n| n.0 < k && is_in(&n.2, HOLDER)).map(|n| n.2.clone()))?), -1);
            } else if let Some((n, det, j)) = subject.as_ref().filter(|_| !(k > 1 && is_in(prev, "at with of containing") && matches!(&c[k - 2].0, C::Q(g) if thing_of(&g.u).is_some()))).filter(|s| s.2 < k && at < k) {
                let own = f.u.contains_key(n);
                if is_in(det, "each every one") && !own { f.u = join(&f.u, &one(n), -1) }
                else if is_in(det, "a an") && !own { f.soft = Some(n.clone()) }
                else if free && f.u == money && (det.is_empty() || is_in(det, "and")) && plural(&raw_at(c, *j)) { f.soft = Some(n.clone()) }
            } else if k > 1 && (prev == "at" && f.u == money && matches!(&c[k - 2].0, C::Q(g) if thing_of(&g.u).is_some()) || is_in(prev, "of with containing") && next != "in" && !f.u.keys().any(|n| is_in(n, "leg foot wheel head"))) && matches!(&c[k - 2].0, C::Q(g) if !g.v.is_one() && g.is_amount() && g.link.is_none() && thing_of(&g.u).is_some() && g.u != f.u) {
                // 4 bottles at 1.25; 18 rows with 22 seats
                if let C::Q(g) = &c[k - 2].0 { f.u = join(&f.u, &g.u, -1) }
            } else if k > 1 && prev == "at" && f.u == money && matches!(&c[k - 2].0, C::Q(g) if g.is_amount() && g.link.is_none() && (g.u == one("l") || g.u == one("kg") || g.u == one("m"))) {
                // 45 litres at 1.68
                if let C::Q(g) = &c[k - 2].0 { let x = g.unit.clone()?; f.u = join(&f.u, &g.u, -1); f.v = &f.v / &x.size; f.per = Some(x) }
            } else if at < k && c[..at].iter().any(|c| matches!(&c.0, C::W(w, _) if w == "each")) { f.u = join(&f.u, &one(&last()?), -1) }
            if let Some(n) = names.iter().find(|n| n.0 == k + 2 && next == "for" && f.u == money && plural(w(k + 2))) { f.soft = Some(n.2.clone()) }
        }
        // 5 apples cost 2 euros; 500 sheets are 5 cm thick
        if matches!(f.kind, Kind::Shape(_)) {
            // Tiles of 25 cm by 25 cm; one tile is 30 cm by 30 cm
            if let Some(n) = names.iter().find(|n| n.0 + 2 == k && prev == "of" && plural(w(k - 2))) { f.soft = Some(n.2.clone()) }
            else if out.last().is_some_and(|p| p.v.is_one() && thing_of(&p.u).is_some() && p.link.is_none()) { f.soft = out.pop().and_then(|p| thing_of(&p.u).cloned()) }
            else if let Some((n, ..)) = subject.as_ref().filter(|s| is_in(&s.1, "a an each every one")) { f.soft = Some(n.clone()) }
        }
        if let Some(p) = out.last().filter(|_| pairs) {
            let time = |f: &Fact| f.u == one("s") || f.u == one("month");
            // "How many parts do 6 machines make in 4 hours": both are given, and neither is for the other
            if asks && time(&f) && thing_of(&p.u).is_some() { out.push(f); continue }
            // Twice as many workers need half as long
            // Eight people need 2 hours to clean the hall
            if time(&f) && prev == "in" && is_in(verb, "build paint clean dig harvest mow plant repair load unload pick") && thing_of(&p.u).is_some_and(|n| is_in(n, CREW)) && !asks && p.near[1].len() > 1 { out.push(f); continue }
            if time(&f) && is_in(verb, "need take") && thing_of(&p.u).is_some_and(|n| is_in(n, CREW)) && has("clean build paint dig harvest mow job work wall hall field repair unload load pick plant tidy weed") { out.push(f); continue }
            if time(p) && !time(&f) && p.near[0].first().is_some_and(|w| w == "after") { out.push(f); continue }
            if time(&f) && !(p.u == one("m") && is_in(verb, "need take")) && !is_in(verb, "read print last") || verb == "be" && (thing_of(&p.u).is_none() || k > 0 && time(p)) { return None }
            f.link = Some((p.v.clone(), p.u.clone()));
            f.per = p.unit.clone();
            f.of = p.label.clone();
            out.pop();
        }
        // A litre of paint covers 8 square metres
        if free && f.link.is_none() && k > 0 && is_in(verb, "cover last reach weigh contain") && is_in(w(0), "a an one") { if let Some((u, _)) = measure(&[w(1)], false).filter(|u| u.0.u != f.u) { f.link = Some((u.size.clone(), u.u.clone())); f.soft = None } }
        let down = has("off out away down") && is_in(verb, "get take fly go move walk run slide burn fall cut climb come drive");
        f.sign = if has("back") && is_in(verb, "come fly bring give go put") { 1 } else if down { -1 } else if is_in(verb, GAIN) { 1 } else if is_in(verb, LOSE) { -1 } else if found.is_none() { before.map_or(0, |b| b.sign) } else { 0 };
        // A present for the one of whom the story tells
        if verb == "give" && names.iter().any(|n| n.0 < at) && has("him her me them us") && c[at..].iter().take(2).any(|c| matches!(&c.0, C::W(w, _) if is_in(w, "him her me them us"))) && told.first().is_some_and(|t| !names.iter().filter(|n| n.0 < at).any(|n| t.label.contains(&n.2))) { f.sign = 1 }
        // Things that are bought come in, and the money for them goes out
        if f.u.get("$") == Some(&1) && is_in(f.verb, "buy sell pay") { f.sign = if f.verb == "sell" { 1 } else if prev == "from" { 0 } else { -1 } }
        // After buying a game he has 46.50 left
        if f.is_amount() && next == "left" && has("has have had is are") && f.verb != "be" { (f.verb, f.sign) = ("be", 0) }
        // Of 1200 votes he got 54 %: that is no gain
        if f.kind == Kind::Share && f.rel == 0 && is_in(f.verb, "get win receive") && out.last().is_some_and(|p| p.is_amount() && p.near[0].first().is_some_and(|w| is_in(w, "from of"))) { (f.verb, f.sign) = ("be", 0); if let Some(p) = out.last_mut() { (p.verb, p.sign) = ("be", 0) } }
        // The bill comes to 57.60
        if f.u == money && verb == "come" && prev == "to" { (f.verb, f.sign) = ("cost", 0) }
        // With a 20 euro voucher
        if f.u == money && f.label.iter().any(|l| l == "voucher") && c[..k].iter().any(|c| matches!(&c.0, C::W(w, _) if w == "with")) { (f.verb, f.sign, f.rel) = ("deduct", -1, 0) }
        // Somebody went home
        if f.verb == "go" && f.sign == 0 && has("home away") { f.sign = -1 }
        // The rent goes up by 4 %
        if f.kind == Kind::Share && f.rel == 0 && is_in(f.verb, "go come put") && has("up down") { f.rel = if has("up") { 1 } else { -1 } }
        // From -3 to 8 degrees
        if f.u.is_empty() && prev == "from" && next == "to" { if let Some((C::Q(g), ..)) = c.get(k + 2) { if let Some(u) = &g.unit { (f.v, f.u, f.unit) = (&f.v * &u.size, g.u.clone(), g.unit.clone()) } } }
        if f.u == money && verb == "save" && told.iter().any(|t| is_in(t.verb, "cost") || t.has("price")) { f.sign = -1 }
        let word = |l: &str| next_is(c, k, l) || is_in(prev, l);
        if f.rel == 0 && word("warmer higher taller older longer heavier deeper wider thicker bigger larger hotter") { f.rel = 1 }
        if f.rel == 0 && (word("colder cooler lower shorter younger lighter cheaper thinner smaller narrower shallower") || word("off") && (f.kind == Kind::Share || f.u == money)) { f.rel = -1 }
        // "I go up 6 rungs, down 2": the second one has no verb of its own, and it is no step up
        if (f.sign == 0 || found.is_none()) && word("up down") && is_in(verb, "go move come climb walk step run") { f.sign = if word("up") { 1 } else { -1 } }
        if f.kind == Kind::Share {
            // A third of the women; 2 % every year
            if next == "of" { f.than = names.iter().filter(|n| n.0 > k && n.0 < k + 4).map(|n| n.2.clone()).take(1).collect() }
            f.per = (k + 1..c.len().saturating_sub(1)).find(|j| is_in(w(*j), "a an per each every")).and_then(|j| measure(&[w(j + 1)], false)).map(|x| x.0).filter(|u| u.u == one("s") || u.u == one("month"));
        }
        f.near = [(0..k).rev().map(|k| w(k).to_string()).take_while(|w| !w.is_empty()).take(4).collect(), (k + 1..c.len()).map(|k| w(k).to_string()).take_while(|w| !w.is_empty()).take(4).collect()];
        if let Some(j) = (0..c.len()).rev().find(|j| *j > k && (w(*j) == "than" || w(*j) == "as" && (k + 1..*j).any(|i| w(i) == "as")) && (f.rel != 0 || f.kind == Kind::Times)) {
            // "Than girls in a school": the school is none of the two
            let end = (j + 2..c.len()).find(|i| f.kind != Kind::Times && is_in(w(*i), "in on at of")).unwrap_or(c.len());
            f.than = names.iter().filter(|n| n.0 > j && n.0 < end).map(|n| n.2.clone()).collect();
            if f.than.is_empty() && is_in(w(j + 1), "me i") { f.than = vec!["me".into()] }
            f.label.retain(|l| !f.than.contains(l));
        }
        // Twice the first, three times the other
        if f.kind == Kind::Times && f.than.is_empty() && next == "the" {
            f.than = names.iter().filter(|n| n.0 == k + 2).map(|n| n.2.clone()).collect();
            f.label.retain(|l| !f.than.contains(l));
        }
        // Between four, and a class of 24: people
        if f.u.is_empty() && f.kind == Kind::Amount && f.link.is_none() && f.rel == 0 && (is_in(prev, "between among") || prev == "of" && k > 1 && is_in(w(k - 2), "class group team family party")) { f.u = one("person") }
        // 3 blue ones
        if f.u.is_empty() && f.kind == Kind::Amount && next == "ones" || f.u.is_empty() && f.kind == Kind::Amount && next_is(c, k + 1, "ones") { if let Some(t) = out.iter().chain(told.iter().rev()).find_map(|p: &Fact| thing_of(&p.u).cloned()) { f.u = one(&t) } }
        out.push(f);
    }
    // "The rest were invalid": all that is left
    if out.is_empty() && !asks && has("rest remainder others") && !told.is_empty() && !is_in(verb, "share split divide") {
        let near = [vec!["rest".to_string()], vec![]];
        out.push(Fact { kind: Kind::Share, verb, words: words.clone(), label: label.clone(), near, sign: if is_in(verb, LOSE) { -1 } else { 0 }, ..bare() });
        return Some(out);
    }
    // Nothing is counted, and yet something is said: "All but 9 die" has a number, "He buys a pen" has none
    if out.is_empty() && !asks && !(found.is_none() || matches!(verb, "be" | "want" | "buy" | "go" | "drive" | "start" | "meet" | "share" | "bake" | "cook" | "make" | "need" | "visit" | "like" | "work" | "plan" | "have")) { return None }
    Some(out)
}
/// Adverbs and the like, which stand anywhere
pub(super) const FREE: &str = "midnight afterwards online downhill uphill part time everyday abroad monday tuesday wednesday thursday friday saturday sunday weekdays weekends morning afternoon evening night noon simple interest home back tip vat tax discount sale right wrong correct correctly";
fn raw_at(c: &[(C, usize, usize)], k: usize) -> String {
    (k..c.len()).map_while(|k| if let C::W(w, _) = &c[k].0 { (!small(w) && verb(w).is_none()).then(|| w.clone()) } else { None }).last().unwrap_or_default()
}
fn thing_of(u: &Units) -> Option<&String> {
    u.keys().find(|n| !is_in(n, BASES))
}
fn next_is(c: &[(C, usize, usize)], k: usize, list: &str) -> bool {
    matches!(c.get(k + 1), Some((C::W(w, _), ..)) if is_in(w, list))
}
/// What the question wants to know
fn asked(l: &[Token], said: String) -> Option<Ask> {
    let words: Vec<String> = l.iter().filter_map(|t| if let Tok::Word(w) = &t.t { Some(w.clone()) } else { None }).collect();
    if words.iter().any(|w| w == "which") && !["which number", "which are", "which time"].iter().any(|t| words.join(" ").contains(t)) { return None }
    let not = words.iter().any(|w| is_in(w, "not no cannot can't don't doesn't didn't aren't isn't without"));
    if words.iter().any(|w| is_in(w, "uphill downhill never except unless least most or probability chance why who better best worst cheaper dearest next")) { return None }
    if words.join(" ").contains("worth it") { return None }
    // "4 nights with breakfast": the breakfast comes on top, and is not all that is asked for
    let with = words.iter().position(|w| w == "with").filter(|k| *k > 1 && !words[..*k].iter().any(|w| w == "deal")).unwrap_or(words.len());
    let label = words.iter().enumerate().filter(|(k, w)| *k < with && (!small(w) || *k > 0 && words[k - 1] == "the" && is_in(w, "first second third fourth other"))).map(|x| x.1).filter(|w| verb(w).is_none() && *w != "not" && !is_in(w, WHAT)).map(|w| singular(w)).collect();
    let mut a = Ask { words, label, said, not, ..Ask::default() };
    let k = l.iter().position(|t| matches!(&t.t, Tok::Word(w) if is_in(w, WHAT)))?;
    let word = |k: usize| match l.get(k).map(|t| &t.t) { Some(Tok::Word(w)) => w.as_str(), _ => "" };
    let raw = |k: usize| l[k.min(l.len())..].iter().map_while(|t| if let Tok::Word(_) = t.t { Some(t.raw.as_str()) } else { None }).take(3).collect::<Vec<_>>();
    let len = || Some(one("m"));
    // "in km/h", "in litres"
    if let Some(j) = (k + 1..l.len()).find(|j| word(*j) == "in") { if let Some((u, _)) = measure(&raw(j + 1), false).map(|(u, n)| match measure(&raw(j + 2 + n), false).filter(|_| is_in(word(j + 1 + n), "per a an each")) {
            // In metres per minute
            Some((d, _)) => (Unit { u: join(&u.u, &d.u, -1), size: &u.size / &d.size, name: format!("{} per {}", u.name, d.name.trim_end_matches('s')) }, n),
            None => (u, n),
        }).filter(|_| !is_in(word(j + 1), "a an one minute hour day week month year")) { a.u = Some(u.u.clone()); a.unit = Some(u); } }
    match (word(k), word(k + 1)) {
        ("how", "many" | "much") => {
            if let Some((u, _)) = measure(&raw(k + 2 + (word(k + 2) == "more") as usize), false) { a.u = Some(u.u.clone()); a.unit = Some(u); }
            else if word(k + 2) == "percent" { a.noun = Some("percent".into()) }
            else if let Some((n, m)) = noun(&l[(k + 2 + matches!(l.get(k + 2).map(|t| &t.t), Some(Tok::Num(..))) as usize).min(l.len())..], true) {
                let mut h = singular(n.last()?);
                // "how many slices of pizza" and "how many of them"
                if word(k + 2 + m) == "of" && is_in(&h, "piece part") { h = singular(n.last()?) }
                if word(k + 1) == "many" { a.u = Some(one(&h)) } else if h == "money" || h == "change" { a.u = Some(one("$")) }
                a.noun = Some(h);
            }
        }
        ("how", "long") => { if a.u.is_none() { a.u = Some(one("s")); a.or = len() } }
        ("how", "far" | "high" | "tall" | "deep" | "thick" | "wide") => a.u = a.u.or(len()),
        ("how", "heavy") => a.u = Some(one("kg")),
        ("how", "fast") => a.u = Some(Units::from([("m".into(), 1), ("s".into(), -1)])),
        ("how", "warm" | "cold" | "hot") => a.u = Some(one("deg")),
        ("how", "old") => { a.u = Some(one("month")); a.unit = Some(Unit { u: one("month"), size: Rat::from(12), name: "years".into() }) }
        ("how", "often") => a.u = Some(one("time")),
        ("how", "big" | "large") if !a.has("much many") => a.u = Some(Units::from([("m".into(), 2)])),
        ("how", _) => return None,
        ("when", _) => { a.u = Some(one("s")); a.or = Some(one("month")) }
        _ => {}
    }
    if a.u.is_none() && (a.says("get back") || a.says("gets back")) { a.u = Some(one("$")) }
    if a.u.is_none() && a.says("the time of") { a.u = Some(one("s")) }
    if a.u.is_none() && a.has("weigh") { a.u = Some(one("kg")) }
    if a.u.is_none() { for (n, k) in [("perimeter", 1), ("area", 2), ("volume", 3)] { if a.has(n) { a.u = Some(Units::from([("m".into(), k)])) } } }
    if a.has("temperature") { a.u = Some(one("deg")) }
    if a.u.is_none() && a.has("profit loss") && !a.has("percent percentage") { a.u = Some(one("$")) }
    if a.has("speed") && a.words.first().is_none_or(|w| w != "how") { a.u = Some(Units::from([("m".into(), 1), ("s".into(), -1)])) }
    if a.u.is_none() && a.noun.is_none() && !a.has("many") && a.words.iter().any(|w| verb(w).is_some_and(|v| is_in(v, COST)) || is_in(w, "price bill change wage salary")) || a.has("much") && a.noun.is_none() && a.u.is_none() && a.words.iter().any(|w| verb(w).is_some_and(|v| is_in(v, COST))) { a.u = Some(one("$")) }
    if a.has("percentage percent %") { a.noun = Some("percent".into()) } else if a.has("fraction") || a.says("what part") || a.says("what share") { a.noun = Some("share".into()) }
    a.words.iter().any(|w| is_in(w, "how what when which whats what's find calculate determine")).then_some(a)
}
