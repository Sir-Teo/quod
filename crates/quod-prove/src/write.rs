//! Makes the steps of a proof file. A [`Fact`] is a step and what it says; the ten rules of the format are the functions of
//! [`Writer`] that begin with `rule`. Whatever is written here is checked again by quod-proof, so a slip costs an answer and no more.
use crate::door::{asks, condition, Speaker};
use crate::term::*;
use quod_area::{pack, Pack};
use quod_num::Rat;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Debug)]
pub struct Fact {
    pub id: Arc<str>,
    pub says: Term,
}

/// The lemmas that every file may use: the text of a proof file, with a line `# lemma NAME: SENTENCE` above each
pub struct Book {
    lines: Vec<String>,
    /// The line that makes a step, a letter or a word
    made: HashMap<String, usize>,
    says: HashMap<String, Term>,
}
impl Book {
    pub fn read(text: &str) -> Book {
        let mut b = Book { lines: vec![], made: HashMap::new(), says: HashMap::new() };
        for line in text.lines().filter(|l| !l.is_empty() && *l != "quod proof 1" && *l != "end" && !l.starts_with("show ")) {
            b.add(line);
        }
        b
    }
    pub fn add(&mut self, line: &str) {
        if let Some(l) = line.strip_prefix("# lemma ") {
            let (n, s) = l.split_once(": ").expect("a sentence for the lemma");
            self.says.insert(n.into(), read(s));
        }
        if !line.starts_with('#') {
            let mut w = line.split(' ');
            let first = w.next().unwrap_or("");
            let n = if matches!(first, "letter" | "def") { w.next().unwrap_or("") } else { first };
            self.made.insert(n.into(), self.lines.len());
        }
        self.lines.push(line.into());
    }
    pub fn shared() -> &'static Book {
        static LEMMAS: Pack = pack!("lemmas.proof");
        static BOOK: OnceLock<Book> = OnceLock::new();
        BOOK.get_or_init(|| Book::read(LEMMAS.text()))
    }
    pub fn knows(&self, n: &str) -> bool { self.made.contains_key(n) }
    fn kind(&self, letter: &str) -> Option<String> {
        self.lines[*self.made.get(letter)?].strip_prefix(&format!("letter {letter}")).map(|k| if k.is_empty() { "num".into() } else { k.trim().into() })
    }
}
fn words(line: &str) -> impl Iterator<Item = &str> { line.split(['(', ')', ' ']).filter(|w| !w.is_empty()) }

pub struct Writer<'a> {
    book: &'a Book,
    lines: Vec<String>,
    /// What stands in a line already is not written twice
    done: HashMap<String, Fact>,
    letters: Vec<(Arc<str>, String)>,
    prefix: String,
    count: usize,
    /// More than this many steps are no proof that anybody would want
    pub most: usize,
    /// How much was calculated while looking for signs. Whoever asks does not wait for ever
    pub work: usize,
}
/// An example in which the suppositions of a result hold: values for letters, and for each supposition that is no unit the step that shows it
pub type Example = (Vec<Fact>, Vec<(Arc<str>, Term)>);

impl<'a> Writer<'a> {
    /// `letters`: those of the statement, with their kinds. None if one of them has a name that a lemma needs
    pub fn new(book: &'a Book, letters: Vec<(Arc<str>, String)>) -> Option<Writer<'a>> {
        if letters.iter().any(|l| book.knows(&l.0)) {
            return None;
        }
        let taken = |p: &str| letters.iter().any(|l| l.0.strip_prefix(p).is_some_and(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit())));
        let prefix = ["s", "t", "h", "q"].into_iter().find(|p| !taken(p))?;
        Some(Writer { book, lines: vec![], done: HashMap::new(), letters, prefix: prefix.into(), count: 0, most: 15_000, work: 0 })
    }
    /// More letters for the file. False if a lemma needs one of these names
    pub fn declare(&mut self, more: &[(Arc<str>, String)]) -> bool {
        more.iter().all(|l| if self.letters.iter().any(|o| o == l) { true } else { let free = !self.book.knows(&l.0) && !self.letters.iter().any(|o| o.0 == l.0); if free { self.letters.push(l.clone()); } free })
    }
    /// Does the step c need one of these lemmas?
    pub fn needs(&self, c: &Fact, lemmas: &[&str]) -> bool { self.used(&c.id).any(|l| l.split(' ').nth(2).is_some_and(|w| lemmas.contains(&w))) }
    pub fn count(&self) -> usize { self.count }
    pub fn stuck(&self) -> bool { self.count > self.most || self.work > 50_000_000 }
    fn step(&mut self, how: String, says: Term) -> Fact {
        if let Some(f) = self.done.get(&how) {
            return f.clone();
        }
        self.count += 1;
        let f = Fact { id: format!("{}{}", self.prefix, self.count).into(), says };
        self.lines.push(format!("{} {how}", f.id));
        self.done.insert(how, f.clone());
        f
    }
    /// A letter of the book
    pub fn letter(&self, n: &str) -> Term {
        debug_assert!(self.book.knows(n) || self.letters.iter().any(|l| *l.0 == *n), "{n}");
        name(n)
    }

    // ---------- the ten rules ----------
    pub fn rule_as(&mut self, p: &Term) -> Fact { self.step(format!("as {p}"), p.clone()) }
    pub fn labelled(&mut self, p: &Term, label: &str) -> Fact {
        let f = self.step(format!("as {p}"), p.clone());
        let last = self.lines.last_mut().expect("the line of this step");
        if last.starts_with(&format!("{} ", f.id)) && !last.ends_with('"') { *last += &format!(" \"{label}\""); }
        f
    }
    pub fn rule_im(&mut self, p: &Term, h: &Fact) -> Fact { self.step(format!("im {p} {}", h.id), imp(p, &h.says)) }
    pub fn rule_mp(&mut self, h: &Fact, ks: &[&Fact]) -> Fact {
        let mut says = h.says.clone();
        for k in ks {
            let [p, q] = says.of("=>").unwrap_or_else(|| panic!("{says} is no `if`"));
            debug_assert!(p.same(&k.says), "wanted {p}\ngot    {}", k.says);
            says = q.clone();
        }
        if ks.is_empty() { return h.clone() }
        self.step(format!("mp {}{}", h.id, ks.iter().map(|k| format!(" {}", k.id)).collect::<String>()), says)
    }
    pub fn rule_ge(&mut self, x: &str, h: &Fact) -> Fact { self.step(format!("ge {x} {}", h.id), all(x, &h.says)) }
    pub fn rule_sp(&mut self, h: &Fact, ts: &[&Term]) -> Fact {
        if ts.is_empty() { return h.clone() }
        let says = ts.iter().fold(h.says.clone(), |s, t| {
            let [f] = s.of("all").unwrap_or_else(|| panic!("{s} is no `all`"));
            f.apply(t)
        });
        self.step(format!("sp {}{}", h.id, ts.iter().map(|t| format!(" {t}")).collect::<String>()), says)
    }
    pub fn rule_rf(&mut self, t: &Term) -> Fact { self.step(format!("rf {t}"), eq(t, t)) }
    /// From s = t and `inside` with s for the letter x comes `inside` with t
    pub fn rule_rw(&mut self, x: &str, inside: &Term, e: &Fact, h: &Fact) -> Fact {
        let [s, t] = e.says.of("=").unwrap_or_else(|| panic!("{} is no equation", e.says));
        debug_assert!(inside.put(x, s).same(&h.says), "wanted {}\ngot    {}", inside.put(x, s), h.says);
        self.step(format!("rw {} {} {}", written(x, inside), e.id, h.id), inside.put(x, t))
    }
    pub fn rule_ri(&mut self, s: &Term, t: &Term) -> Fact { self.step(format!("ri {s} {t}"), eq(s, t)) }
    pub fn rule_li(&mut self, q: &Rat) -> Fact { self.step(format!("li {q}"), call("Pos", &[&number(q.clone())])) }
    pub fn rule_ax(&mut self, n: &str, says: &str) -> Fact { self.step(format!("ax {n}"), read(says)) }
    pub fn rule_df(&mut self, word: &str, kind: &str, meaning: &str) -> Fact {
        let how = if kind.is_empty() { format!("df {word}") } else { format!("df {word} {kind}") };
        self.step(how, eq(&name(word), &read(meaning)))
    }

    // ---------- steps that belong together ----------
    /// A lemma of the book for these things, from these facts
    pub fn lemma(&mut self, n: &str, things: &[&Term], from: &[&Fact]) -> Fact {
        let says = self.book.says.get(n).unwrap_or_else(|| panic!("there is no lemma {n}")).clone();
        let f = self.rule_sp(&Fact { id: n.into(), says }, things);
        self.rule_mp(&f, from)
    }
    /// Supposes p, and takes the supposition away from what follows
    pub fn suppose<E>(&mut self, p: &Term, then: impl FnOnce(&mut Self, &Fact) -> Result<Fact, E>) -> Result<Fact, E> {
        let h = self.rule_as(p);
        let c = then(self, &h)?;
        Ok(self.rule_im(p, &c))
    }
    /// t = s from s = t
    pub fn turned(&mut self, e: &Fact) -> Fact {
        let [s, _] = e.says.of("=").expect("an equation");
        let (s, u) = (s.clone(), self.letter("ua"));
        let r = self.rule_rf(&s);
        self.rule_rw("ua", &eq(&u, &s), e, &r)
    }
    /// `h` with t in the place of s everywhere, from s = t
    pub fn replaced(&mut self, e: &Fact, h: &Fact) -> Fact {
        let [s, _] = e.says.of("=").expect("an equation");
        let u = self.letter("ua");
        let inside = h.says.swap(s, &u);
        if inside == h.says { return h.clone() }
        self.rule_rw("ua", &inside, e, h)
    }
    /// What follows from `Pos s` and other statements about one number, if t is s multiplied out: P(s) becomes P(t)
    pub fn recast(&mut self, word: &str, h: &Fact, t: &Term) -> Fact {
        let u = self.letter("ua");
        let shape = |x: &Term| if word == "0<=" { le(&number(0), x) } else { call(word, &[x]) };
        let s = h.says.split().1.last().map(|t| (*t).clone()).expect("a statement about a number");
        if s == *t { return h.clone() }
        let e = self.rule_ri(&s, t);
        self.rule_rw("ua", &shape(&u), &e, h)
    }

    // ---------- the file ----------
    /// The steps that the result needs. What was tried in vain does not come into the file
    fn used(&self, more: &str) -> impl Iterator<Item = &str> {
        let mut want: BTreeSet<&str> = words(more).collect();
        let mut keep = vec![];
        for l in self.lines.iter().rev() {
            if want.contains(l.split(' ').next().unwrap_or("")) {
                want.extend(words(l));
                keep.push(l.as_str());
            }
        }
        keep.into_iter().rev()
    }
    /// Which of these suppositions the step c rests on
    pub fn rests_on(&self, c: &Fact, given: &[Fact]) -> Vec<bool> {
        let more = c.id.to_string();
        let used: BTreeSet<&str> = self.used(&more).filter_map(|l| l.split(' ').next()).collect();
        given.iter().map(|g| used.contains(&*g.id)).collect()
    }
    fn needed(&self, more: &str) -> Vec<usize> {
        let mut open: Vec<&str> = self.used(more).chain([more]).flat_map(words).collect();
        let (mut lines, mut seen) = (BTreeSet::new(), BTreeSet::new());
        while let Some(w) = open.pop() {
            if !seen.insert(w) { continue }
            if let Some(k) = self.book.made.get(w).filter(|k| lines.insert(**k)) { open.extend(words(&self.book.lines[*k])); }
        }
        // Its sentence goes with a lemma
        let remarks: Vec<usize> = lines.iter().filter_map(|k| {
            let n = self.book.lines[*k].split(' ').next()?;
            self.book.lines[..*k].iter().rposition(|l| l.strip_prefix("# lemma ").is_some_and(|l| l.split(':').next() == Some(n)))
        }).collect();
        lines.extend(remarks);
        lines.into_iter().collect()
    }
    /// All letters of the finished file, in their order
    fn all_letters(&self, lines: &[usize]) -> Vec<(Arc<str>, String)> {
        let book = lines.iter().filter_map(|k| words(&self.book.lines[*k]).nth(1).filter(|_| self.book.lines[*k].starts_with("letter ")));
        self.letters.iter().cloned().chain(book.map(|n| (n.into(), self.book.kind(n).unwrap_or_default()))).collect()
    }
    /// The whole text. `c`: the result, `means` and `can` as in section 8 of the format
    pub fn file(&self, about: &str, c: &Fact, means: Option<&Fact>, can: Option<&Fact>, example: Option<&Example>) -> String {
        let mut show = format!("show {}", c.id);
        for (w, f) in [("means", means), ("can", can)] { if let Some(f) = f { show += &format!(" {w} {}", f.id); } }
        if let Some((holds, values)) = example {
            show += " holds";
            holds.iter().for_each(|f| show += &format!(" {}", f.id));
            show += " where";
            values.iter().for_each(|(x, v)| show += &format!(" {x} {v}"));
        }
        let mut t = String::from("quod proof 1\n");
        about.lines().for_each(|l| t += &format!("# {l}\n"));
        for (x, k) in &self.letters { t += &if k == "num" { format!("letter {x}\n") } else { format!("letter {x} {k}\n") }; }
        // Definitions of words and lemmas from the book, then the proof itself
        for k in self.needed(&show) { t += &format!("{}\n", self.book.lines[k]); }
        t += "\n# the proof\n";
        self.used(&show).for_each(|l| t += &format!("{l}\n"));
        t + &show + "\nend\n"
    }
    /// How the checker has to say a statement back, if `free` are the letters that are not bound in it
    pub fn expected(&self, e: &Term, free: &[Arc<str>], more: &str) -> String {
        let lines = self.needed(more);
        let words = lines.iter().filter_map(|k| self.book.lines[*k].strip_prefix("def ").and_then(|l| l.split(' ').next()));
        let taken = free.iter().cloned().chain(words.map(Arc::from)).collect();
        Speaker { letters: &self.all_letters(&lines), taken }.say(e)
    }
    pub fn into_lines(self) -> Vec<String> { self.lines }
}
/// `inside` as a function of x. The format shortens (fun x (A x)) by itself, so it may stand there as it is
fn written(x: &str, inside: &Term) -> String {
    match fun(x, inside).node() {
        Node::Fun(..) => fun(x, inside).to_string(),
        _ => format!("(fun {x} {inside})"),
    }
}
/// What the checker asks of this statement, as one statement, and the condition of which it wants to hear that it can hold
pub fn questions(e: &Term) -> (Option<Term>, Option<Term>) { (join(asks(e)), condition(e)) }
