//! Phrases with a preposition, words of time and manner, sizes.
use super::parts::*;
use super::words::*;
use crate::lex::int;
use quod_num::Rat;

impl<'a> Grammar<'a> {
    pub fn pp(&self, i: usize) -> Ways<Pp> {
        let mut r = vec![];
        if self.is(i, PREPS) {
            let p = self.w(i).to_string();
            let j = if self.is(i + 1, "of") && p == "out" { i + 2 } else { i + 1 };
            for (n, e) in self.np(j) { if has("i he she we they", &n.pron) { continue } r.push((Pp { prep: p.clone(), np: n }, e)) }
            if p == "between" || p == "of" || p == "from" || p == "in" || p == "with" || p == "for" { for (n, e) in self.many(j) { r.push((Pp { prep: p.clone(), np: n }, e)) } }
            // "than in the afternoon", "than last week"
            if p == "than" {
                if self.is(i + 1, "in on at") { for (x, e) in self.pp(i + 1) { if x.np.amt == Amt::No && !x.np.noun.is_empty() { r.push((Pp { prep: p.clone(), np: Np { post: vec![x], known: true, ..Np::default() } }, e)) } } }
                else if self.is(i + 1, "last this") { for (x, e) in self.pp(i + 1) { r.push((Pp { prep: p.clone(), np: Np { post: vec![x], known: true, ..Np::default() } }, e)) } }
                else { for (a, e) in self.adv(i + 1) { if self.b.sense(&a, "adv").is_some_and(|s| s.has("when")) { r.push((Pp { prep: p.clone(), np: Np { state: a, known: true, ..Np::default() } }, e)) } } }
                // "than Anna did"
                for (n, e) in self.name(i + 1) { if self.is(e, "did does") { r.push((Pp { prep: p.clone(), np: n }, e + 1)) } }
            }
            // "since yesterday", "since last year"
            if p == "since" {
                if self.w(i + 1) == "yesterday" { r.push((Pp { prep: p.clone(), np: Np { noun: "yesterday".into(), known: true, ..Np::default() } }, i + 2)) }
                if self.is(i + 1, "last this") { for n in self.b.noun(self.w(i + 2)) { if !n.many && self.b.flag(&n.one, "when") { r.push((Pp { prep: p.clone(), np: Np { noun: n.one, marks: if self.w(i + 1) == "last" { vec!["last".into()] } else { vec![] }, known: true, ..Np::default() } }, i + 3)) } } }
            }
            if p == "in" || p == "into" { if self.w(i + 1) == "half" { r.push((Pp { prep: p, np: Np { amt: Amt::Num(int(2)), noun: "part".into(), known: true, ..Np::default() } }, i + 2)) } }
        }
        // "last winter", "that week", "this Monday"
        if self.is(i, "this that last next") {
            for n in self.b.noun(self.w(i + 1)) { if !n.many && self.b.flag(&n.one, "when") { r.push((Pp { prep: "on".into(), np: Np { det: "the".into(), noun: n.one, marks: if self.is(i, "this last next") { vec![self.w(i).into()] } else { vec![] }, known: true, ..Np::default() } }, i + 2)) } }
        }
        // "by bike", "in hospital": a place or a way, without an article
        if self.is(i, "in on at by from to with for of about") && !has(CLOSED, self.w(i + 1)) {
            for ((m, x), e) in self.nouns(i + 1) { if !x.many && x.one != "one" && !self.b.flag(&x.one, "mass") && !self.b.flag(&x.one, "bare") && (x.known || self.b.verb(self.w(e - 1)).is_empty()) { r.push((Pp { prep: self.w(i).into(), np: Np { marks: m, noun: x.one, known: x.known, ..Np::default() } }, e)) } }
        }
        for ((n, u), e) in self.measure(i) { if self.is(e, "ago later earlier before after") && u.dims.keys().all(|k| k == "time" || k == "year") && !u.dims.is_empty() {
            r.push((Pp { prep: if self.w(e) == "before" { "earlier".into() } else if self.w(e) == "after" { "later".into() } else { self.w(e).into() }, np: Np { amt: Amt::Unit(n, u), known: true, ..Np::default() } }, e + 1));
        } }
        r
    }
    pub(super) fn adv(&self, i: usize) -> Ways<String> {
        for n in (1..=5).rev() {
            if i + n > self.t.len() { continue }
            let s = self.t[i..i + n].iter().map(|t| t.w.as_str()).collect::<Vec<_>>().join(" ");
            // "since the morning" is a time, "since" alone says nothing
            if self.b.is(&s, "adv") && (s != "since" || self.stop(i + n)) { return vec![(s, i + n)] }
        }
        vec![]
    }
    /// long, 3 metres long, 4 years older than Ann, twice as heavy as
    pub(super) fn adj(&self, i: usize) -> Ways<Adj> {
        let mut r = vec![];
        let sized = |i: usize| -> Vec<(Adj, usize)> {
            let w = self.w(i);
            let mut v = vec![];
            if w == "the" && self.w(i + 1).ends_with("est") { let w = self.w(i + 1); for r in [&w[..w.len() - 3], &w[..w.len() - 2]] { if self.b.sense(r, "adj").is_some_and(|s| s.get("of").is_some()) { v.push((Adj { word: r.into(), deg: Deg::Most, ..Adj::default() }, i + 2)); break } } }
            if self.b.is(w, "adj") { v.push((Adj { word: w.into(), ..Adj::default() }, i + 1)) }
            for (deg, e) in [(Deg::More, "er"), (Deg::Most, "est")] {
                let Some(r) = w.strip_suffix(e) else { continue };
                let tries = [r.to_string(), format!("{r}e"), r[..r.len().saturating_sub(1)].to_string(), r.strip_suffix('i').map_or(String::new(), |x| format!("{x}y"))];
                if let Some(x) = tries.iter().find(|x| self.b.sense(x, "adj").is_some_and(|s| s.get("of").is_some())) { v.push((Adj { word: x.clone(), deg, ..Adj::default() }, i + 1)) }
            }
            for (deg, m) in [(Deg::More, "more"), (Deg::Most, "most")] { if w == m && self.b.sense(self.w(i + 1), "adj").is_some_and(|s| s.get("of").is_some()) { v.push((Adj { word: self.w(i + 1).into(), deg, ..Adj::default() }, i + 2)) } }
            for (x, w) in [("further", "far"), ("farther", "far"), ("better", "good"), ("furthest", "far"), ("less", "")] { if self.w(i) == x && !w.is_empty() { v.push((Adj { word: w.into(), deg: if x.ends_with("est") { Deg::Most } else { Deg::More }, ..Adj::default() }, i + 1)) } }
            v
        };
        let mut starts: Vec<(Amt, Option<Rat>, bool, usize)> = vec![(Amt::No, None, false, i)];
        for ((n, u), e) in self.measure(i) { starts.push((Amt::Unit(n, u), None, false, e)) }
        if self.w(i) == "how" { starts.push((Amt::Ask, None, false, i + 1)) }
        if self.is(i, "how what") && self.is(i + 1, "much") { starts.push((Amt::Ask, None, false, i + 2)) }
        if self.w(i) == "how" && self.w(i + 1) == "many" { for (u, e) in self.units(i + 2) { starts.push((Amt::AskUnit(u), None, false, e)) } if self.w(i + 2) == "times" { starts.push((Amt::No, None, true, i + 3)) } }
        if let Some((p, e)) = self.part(i) { starts.push((Amt::Part(p.clone()), Some(p), false, e)) }
        for (by, times, ask, j) in starts {
            let used = by != Amt::No;
            for (a, e) in sized(j) {
                if ask || used && a.deg == Deg::Most { continue }
                let a = Adj { by: by.clone(), ..a };
                r.push((a.clone(), e));
                if a.deg == Deg::More { for (x, e) in self.than(e) { r.push((Adj { than: x, ..a.clone() }, e)) } }
            }
            if self.w(j) == "as" {
                for (a, e) in sized(j + 1) {
                    if a.deg != Deg::Plain { continue }
                    let a = Adj { deg: Deg::As, times: times.clone(), ask_times: ask, by: Amt::No, ..a };
                    r.push((a.clone(), e));
                    for (x, e) in self.than(e) { r.push((Adj { than: x, ..a.clone() }, e)) }
                }
            }
        }
        r
    }
}
