//! Sizes and how they compare: length, weight, age, how full.
use super::be::{what_of, year};
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, Dims};
use crate::world::*;
use quod_num::Rat;

impl Reader<'_> {
    /// The measure a number belongs to if it stands alone
    /// The ages of several people make a sum
    pub(super) fn ages(&mut self, w: &[usize], o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        // "Together they are 24": of years, though no thing was counted yet
        let q = match &o.amt { Amt::Num(x) => Q { v: Val::num(x.clone()), kind: Kind { noun: String::new(), marks: vec![] } }, _ => self.qty(&Np { noun: String::new(), ..o.clone() })? };
        if let Amt::Num(x) = &o.amt { self.w.heard.push(x.clone()) }
        let v = if q.v.dims.is_empty() { Val { dims: dim("year"), ..q.v } } else { q.v };
        if v.dims != dim("year") || w.len() < 2 { return no("what this says about them was not understood") }
        // Only of people whose ages were spoken of
        if !w.iter().any(|e| self.w.line(&Key::Attr { of: *e, what: "age".into() }).is_some()) || self.w.shift.is_some() { return no("what this says about them was not understood") }
        self.silent(pps, t)?;
        let mut all = vec![];
        for e in w { let i = self.attr(*e, "age")?; all.push(self.level(i, false)) }
        let s = self.sum(&all)?;
        self.w.note(format!("the ages of {} together: {}", self.calls(w), self.number(&v)));
        self.equal(&s, &v)
    }
    pub(super) fn measured(&self, e: usize, d: &Dims) -> Option<&'static str> {
        let one = |x: &str| *d == dim(x);
        if one("year") { Some("age") } else if one("len") { self.w.ents[e].person.then_some("height") } else if one("mass") { Some("weight") } else if one("temp") { Some("temp") } else { None }
    }
    pub fn attribute(&mut self, e: &[usize], what: &str, o: &Np, t: &mut When) -> R<()> {
        self.beside = Beside::Attr(what.into());
        // "24 crates and 3 bags. How much do they weigh together?": not one of each
        if e.len() > 1 && asks(o) && e.iter().any(|x| { let e = &self.w.ents[*x]; !e.person && e.name.is_empty() && self.count(&Kind { noun: e.noun.clone(), marks: e.marks.clone() }).is_some_and(|n| n.p.constant().or(self.known(&n)) != Some(int(1))) }) { return no("whether all of them or one of each is meant is open") }
        // "How tall is it after 5 years?"
        let grown = if let ([x], true, false) = (e, asks(o) && o.per == Per::No, self.w.rises.is_empty()) {
            let i = self.attr(*x, what)?;
            let time = t.dur.clone().or_else(|| self.w.shift.clone().filter(|_| what != "age"));
            match (self.w.rises.iter().position(|r| r.0 == i), time) {
                (None, _) => None,
                (Some(_), None) => return open("after how much time was not said"),
                (Some(k), Some(d)) => {
                    let (_, by, every, _) = self.w.rises[k].clone();
                    if t.gone || t.first || t.left || t.each || t.per.is_some() || d.dims != every.dims || self.w.lines[i].lv.len() != 1 || self.w.flows.len() > 0 { return no("how this changes with time was not understood") }
                    let (Some(d), Some(p)) = (d.p.constant(), every.p.constant()) else { return no("how this changes with time was not understood") };
                    if d < int(0) { return no("how this changes with time was not understood") }
                    self.w.rises[k].3 = true;
                    let up = by.times(&(&d / &p));
                    let v = self.plus(&self.level(i, true), &up, 1)?;
                    let x = self.unknown(&format!("the {what} then"), &v.dims);
                    self.assume(&x, &v, "It goes on evenly.")?;
                    self.w.shift = None;
                    t.dur = None;
                    Some(x)
                }
            }
        } else { None };
        if let Some(x) = grown {
            let unit = if let Amt::AskUnit(u) = &o.amt { if u.dims != x.dims { return no("the question asks for another measure") } Some(u.clone()) } else { None };
            self.w.note(format!("the question: the {} of {} after that time", word_for(what), self.calls(e)));
            self.ask(x, unit, Form::Number, "");
            return Ok(());
        }
        if !t.plain() || o.per != Per::No { return no("how this changes with time was not understood") }
        let d = self.dims_of(what)?;
        let shift = if what == "age" { self.w.shift.clone() } else if self.w.shift.is_some() { return no("another time was not understood here") } else { None };
        if e.is_empty() || e.len() > 1 && !t.joint { return no("whether that is each or all together is open") }
        let lines: Vec<usize> = e.iter().map(|x| self.attr(*x, what)).collect::<R<_>>()?;
        let mut v = vec![];
        for i in &lines { let x = if asks(o) && what != "age" { self.level_at(*i, t)? } else { self.level(*i, t.first) }; v.push(match &shift { Some(y) => self.plus(&x, y, 1)?, None => x }) }
        let s = self.sum(&v)?;
        let names = format!("{} of {}", word_for(what), self.calls(e));
        if asks(o) {
            let unit = if let Amt::AskUnit(u) = &o.amt { if u.dims != d { return no("the question asks for another measure") } Some(u.clone()) } else { None };
            // "How old was she?" without a time
            if what == "age" && shift.is_none() && self.c.tense == Tense::Past { return no("at which time is asked was not said") }
            self.w.note(format!("the question: the {names}{}{}", if t.first { " at first" } else { "" }, if shift.is_some() { " at that time" } else { "" }));
            self.ask(s, unit, if what == "age" { Form::Age } else { Form::Number }, "");
            return Ok(());
        }
        if what == "age" && shift.is_none() && self.c.tense != Tense::Now { return no("at which time was not said") }
        let q = self.qty(o)?;
        if q.v.dims != d { return no("this measures something else") }
        // "135 cm and 145 cm tall" are two people
        if let ([i], Some(x)) = (lines.as_slice(), q.v.p.constant()) { if shift.is_none() && self.w.lines[*i].told.last() == Some(&true) && self.w.lines[*i].past == (self.c.tense == Tense::Past) { let l = self.level(*i, false); if self.known(&l).is_some_and(|y| y != x) { return no("two numbers for the same thing were not understood") } } }
        self.w.last = Some((s.clone(), Kind::default(), what.into()));
        self.w.note(format!("the {names}{} is {}", if shift.is_some() { " at that time" } else { "" }, self.number(&q.v)));
        let past = self.c.tense == Tense::Past;
        if let [i] = lines.as_slice() {
            let l = &mut self.w.lines[*i];
            if what != "age" { if l.later > 0 || t.gone && !past || t.ahead { return no("when this was so was not understood") } l.stands = t.now || t.left }
            let n = l.lv.len() - 1;
            l.at.extend(t.tags.iter().map(|x| (n, x.clone())));
            if what != "age" && *l.told.last().unwrap() && l.past && !past { l.lv.push(q.v); l.told.push(true); l.at.retain(|x| x.0 < n || x.0 == n && !t.tags.contains(&x.1)); l.at.extend(t.tags.iter().map(|x| (n + 1, x.clone()))); l.changed = true; l.past = false; return Ok(()) }
            *l.told.last_mut().unwrap() = true;
            l.past = past;
        }
        self.equal(&s, &q.v)
    }
    pub fn sized(&mut self, a: &Adj, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let Some(s) = c.subj.clone() else { return no("who or what this is about was not said") };
        let sense = self.b.sense(&a.word, "adj").cloned();
        let of = sense.as_ref().and_then(|s| s.get("of").map(String::from));
        let less = sense.as_ref().is_some_and(|s| s.has("less"));
        if t.dur.is_some() && (self.w.rises.is_empty() || !matches!(a.by, Amt::Ask | Amt::AskUnit(_)) || a.deg != Deg::Plain) || !t.clock.is_empty() { return no("a time has no place here") }
        if let (true, true, Some("length"), Amt::Ask | Amt::AskUnit(_), Deg::Plain) = (s.other && s.det == "the", s.noun.is_empty() && s.amt == Amt::No && s.of.is_none(), of.as_deref(), &a.by, a.deg) {
            // "Lea cuts off 1.8 metres. How long is the rest?"
            let all = self.lengths();
            let [i] = all.as_slice() else { return no("the rest of what is open") };
            let l = &self.w.lines[*i];
            let Key::Attr { of: e, .. } = l.key else { return no("the rest of what is open") };
            if l.lv.len() < 2 || !t.plain() || c.not || self.w.shift.is_some() { return no("the rest of what is open") }
            self.silent(pps, t)?;
            return self.attribute(&[e], "length", &Np { amt: a.by.clone(), ..Np::default() }, t);
        }
        // "How long are the planks together", when each is 2 m long
        if t.joint && a.deg == Deg::Plain && matches!(a.by, Amt::Ask | Amt::AskUnit(_)) && s.amt == Amt::No && s.and.is_empty() && (s.many || s.pron == "they") && self.ents(&Np { rel: vec![], ..s.clone() }).is_ok_and(|e| e.len() == 1) { return no(format!("how {} all of them are together was not understood", a.word)) }
        if let ("late" | "early", Amt::Unit(x, u), Deg::Plain) = (a.word.as_str(), &a.by, a.deg) { if u.dims == dim("time") {
            // "should arrive at 14:12, but it is 35 minutes late"
            let [sp] = self.w.spans.as_slice() else { return no("what is late was not understood") };
            if c.wh != Wh::No || c.not || !t.plain() || !c.modal.is_empty() || !sp.plan || s.pron != "it" && s.noun != sp.noun || sp.start.is_some() == sp.end.is_some() { return no("what is late was not understood") }
            self.silent(pps, t)?;
            let d = self.told_var("how late it is", &Val::of(x * &u.size, dim("time")))?;
            let old = self.w.spans[0].start.clone().or(self.w.spans[0].end.clone()).unwrap();
            let v = self.plus(&Val { dims: dim("time"), p: old.p }, &d, if a.word == "late" { 1 } else { -1 })?;
            let v = Some(Val { dims: dim("clock"), p: v.p });
            self.w.note(format!("{} {} than it should be", self.number(&d), if a.word == "late" { "later" } else { "earlier" }));
            let s = &mut self.w.spans[0];
            if s.start.is_some() { s.start = v } else { s.end = v }
            s.plan = false;
            return Ok(());
        } }
        // "How long was it?", after "the concert lasted from 8 until 10"
        if s.pron == "it" && what_of(&of) == "length" && a.deg == Deg::Plain && matches!(a.by, Amt::Ask | Amt::AskUnit(_)) && self.w.spans.len() == 1 && self.w.lines.is_empty() {
            return self.lasts_verb(Some(s), Some(Np { amt: a.by.clone(), known: true, ..Np::default() }), pps, t);
        }
        // "How old was she in 2021?"
        if let (Some("age"), Some(i), Amt::Ask, Wh::Amount) = (of.as_deref(), pps.iter().position(|p| p.prep == "in" && year(&p.np).is_some()), &a.by, c.wh) {
            let y = year(&pps.remove(i).np).unwrap();
            let [e] = self.who(Some(&s))?[..] else { return no("whose age is asked was not understood") };
            self.silent(pps, t)?;
            let Some((_, b)) = self.w.born.iter().find(|b| b.0 == e).cloned() else { return open("when that was was not said") };
            if a.deg != Deg::Plain || !t.plain() || self.w.shift.is_some() || y < b { return no("which moment is asked was not understood") }
            self.w.heard.push(y.clone());
            let b = self.told_var("the year of birth", &Val::of(b, dim("year")))?;
            let v = self.plus(&Val::of(y, dim("year")), &b, -1)?;
            self.w.note(format!("the question: the age of {} in that year, once the birthday has been", self.call(e)));
            self.ask(v, None, Form::Age, "");
            return Ok(());
        }
        if a.word == "born" && a.deg == Deg::Plain && a.by == Amt::No && c.wh == Wh::No && !c.not { if let Some(i) = pps.iter().position(|p| p.prep == "in" && year(&p.np).is_some()) {
            let y = year(&pps.remove(i).np).unwrap();
            let [e] = self.who(Some(&s))?[..] else { return no("who was born was not understood") };
            if !self.w.ents[e].person || !t.plain() || self.w.shift.is_some() || self.w.born.iter().any(|b| b.0 == e) { return no("when that was was not understood") }
            self.silent(pps, t)?;
            self.w.heard.push(y.clone());
            self.w.note(format!("{} was born in {y}", self.call(e)));
            self.w.born.push((e, y));
            return Ok(());
        } }
        if a.word == "full" && a.deg == Deg::Plain && !number_in(&s) && !t.joint { return self.how_full(&s, a, pps, t) }
        if a.deg == Deg::Plain && a.by == Amt::No && a.times.is_none() {
            // Broken, free, red: a part of the set
            let opposite = sense.and_then(|s| s.get("not").map(String::from));
            // An empty seat is a free one
            let seat = self.b.flag(if s.noun.is_empty() { self.w.kind.as_ref().map_or("", |k| &k.noun) } else { &s.noun }, "sits one");
            let (word, opposite) = match (seat, a.word.as_str()) { (true, "empty" | "free") => ("free".to_string(), Some("taken".to_string())), (true, "full" | "taken" | "occupied") => ("taken".to_string(), Some("free".to_string())), _ => (a.word.clone(), opposite) };
            if t.joint || !(matches!(s.amt, Amt::Num(_) | Amt::Part(_) | Amt::Ask | Amt::AskPart(_)) || s.other) { return no(format!("what \"{}\" means here was not understood", a.word)) }
            self.silent(pps, t)?;
            return self.part(&s, word, c.not, opposite);
        }
        let Some(mut what) = of else { return no(format!("what \"{}\" means here was not understood", a.word)) };
        if what == "length" && c.verb != "be" { what = "duration".into() }
        if c.not || a.deg == Deg::Most { return no("what is said about the size was not understood") }
        // "In the sale it is 25% cheaper"
        if let (Amt::Part(r), "price", Deg::More, None, true) = (&a.by, what.as_str(), a.deg, &a.than, s.amt == Amt::No && !pps.iter().any(|p| p.prep == "than")) { return self.cheaper(Some(&s), &Np { amt: Amt::Part(r.clone()), known: true, ..Np::default() }, !less, pps, t) }
        if matches!(a.by, Amt::Part(_)) || s.pron == "it" && what == "distance" || s.pron == "there" { return no("how large that is was not understood") }
        if self.b.flag(&s.noun, "event") && what == "length" {
            let by = Np { amt: a.by.clone(), known: true, ..Np::default() };
            return if a.deg == Deg::Plain { self.lasts_verb(Some(s), Some(by), pps, t) } else { no("which lasts longer was not understood") };
        }
        let by = pps.iter().position(|p| p.prep == "by" && (asks(&p.np) || matches!(p.np.amt, Amt::AskUnit(_) | Amt::Unit(..))) && a.deg == Deg::More && a.by == Amt::No && a.times.is_none());
        let a = &match by { Some(i) => Adj { by: pps.remove(i).np.amt, ..a.clone() }, None => a.clone() };
        let other = a.than.as_deref().cloned().or_else(|| Self::take(pps, "than"));
        if t.now && self.w.shift.is_some() { return no("two times in one sentence were not understood") }
        if what == "price" { self.silent(pps, t)?; return self.price_compared(&s, a, other, less) }
        let e = self.who(Some(&s))?;
        self.silent(pps, t)?;
        if what == "length" && e.len() == 1 && self.w.ents[e[0]].person { what = "height".into() }
        self.beside = Beside::Attr(what.clone());
        let d = self.dims_of(&what)?;
        if let Amt::Unit(_, u) | Amt::AskUnit(u) = &a.by { if u.dims != d { return no("this measures something else") } }
        let ask = matches!(a.by, Amt::Ask | Amt::AskUnit(_)) || a.ask_times;
        if a.deg == Deg::Plain { return self.attribute(&e, &what, &Np { amt: a.by.clone(), known: true, ..Np::default() }, t) }
        let [x] = e.as_slice() else { return no("one is compared with one") };
        let i = self.attr(*x, &what)?;
        let mut mine = self.level(i, false);
        let mut theirs = self.other_size(other.as_ref(), &what, &d)?;
        if let Some(y) = self.w.shift.clone() {
            if what != "age" { return no("another time was not understood here") }
            mine = self.plus(&mine, &y, 1)?;
            if !other.as_ref().is_some_and(|o| o.now || o.back.is_some()) { theirs.0 = self.plus(&theirs.0, &y, 1)?; }
        } else if what == "age" && c.tense != Tense::Now { return no("at which time was not said") }
        let theirs = theirs.0.times(&theirs.1);
        let sign = if less { -1 } else { 1 };
        let name = format!("{} of {}", word_for(&what), self.call(*x));
        if ask {
            let v = if a.ask_times { self.ratio(&mine, &theirs)? } else { self.plus(&mine, &theirs, -1)?.times(&int(sign)) };
            let unit = if let Amt::AskUnit(u) = &a.by { Some(u.clone()) } else { None };
            self.w.note(format!("the question: the {name} compared with the other"));
            self.ask(v, unit, if what == "age" && !a.ask_times { Form::Age } else { Form::Number }, "");
            return Ok(());
        }
        let v = if a.deg == Deg::As { theirs.times(&a.times.clone().unwrap_or(int(1))) } else {
            let Amt::Unit(n, u) = &a.by else { return no("how much more was not said") };
            self.plus(&theirs, &Val::of(n * &u.size, d), sign)?
        };
        self.w.note(format!("the {name} is told by that of the other"));
        self.w.lines[i].told[0] = true;
        self.equal(&mine, &v)
    }
    /// "The bottle is half full", "the bucket is full": what is in it from what it holds
    fn how_full(&mut self, s: &Np, a: &Adj, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let share = match &a.by { Amt::No => int(1), Amt::Part(r) => r.clone(), _ => return no("how full it is was not understood") };
        if self.c.wh != Wh::No || self.c.not || share > int(1) { return no("how full it is was not understood") }
        self.silent(pps, t)?;
        let e = self.thing(s)?;
        let k = Kind { noun: self.w.ents[e].noun.clone(), marks: self.w.ents[e].marks.clone() };
        let known: Vec<Rate> = self.w.rates.iter().filter(|r| r.per.noun == k.noun).cloned().collect();
        let (of, cap) = match known.as_slice() {
            [r] => (r.of.clone(), r.val.clone()),
            [] => { let v = self.unknown(&format!("what the {} holds", show(&k, false)), &dim("vol")); let of = Kind::default(); self.w.rates.push(Rate { of: of.clone(), per: k, val: v.clone(), who: None, sold: false, room: false, cap: false }); (of, v) }
            _ => return no("full of what?"),
        };
        self.w.note(format!("what is in {} is {} of what it holds", self.call(e), if share.is_one() { "all".into() } else { share.to_string() }));
        let v = cap.times(&share);
        match self.stock(Some(e), &of, &v.dims)? {
            Some(i) => { let l = &mut self.w.lines[i]; l.lv.push(v); l.told.push(true); Ok(()) }
            None => { let i = self.start(Some(e), &of, &v.dims); let l = self.level(i, false); self.w.lines[i].told[0] = true; self.equal(&l, &v) }
        }
    }
    /// The size that "than twice her age" or "as Tom" speaks of, and how many times it is taken
    fn other_size(&mut self, n: Option<&Np>, what: &str, d: &Dims) -> R<(Val, Rat)> {
        if let Some(o) = n {
            if let (Amt::Part(r), Some(x)) = (&o.amt, &o.of) { let v = self.other_size(Some(x), what, d)?; return Ok((v.0, &v.1 * r)) }
            if self.b.fact(&o.noun, "attr").as_deref() == Some(what) {
                let Some(own) = o.own.clone().or(o.of.clone()) else { return no("whose is it?") };
                // "her age" can be her own: "her brother is 3 years younger than twice her age"
                let s = std::mem::take(&mut self.subject);
                let e = self.ent(&own)?;
                self.subject = s;
                if self.subject == [e] { return no("nobody is compared with himself") }
                let i = self.attr(e, what)?;
                return Ok((self.level(i, false), int(1)));
            }
        }
        Ok((self.parallel(n, &Kind::default(), d)?, int(1)))
    }
    pub(super) fn which(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        let sense = c.adj.as_ref().filter(|a| matches!(a.deg, Deg::More | Deg::Most) && a.by == Amt::No && a.than.is_none()).and_then(|a| self.b.sense(&a.word, "adj").cloned().map(|s| (a.deg, s)));
        let Some((deg, s)) = sense else { return no("which one is asked was not understood") };
        let Some(what) = s.get("of").map(String::from) else { return no("which one is asked was not understood") };
        if pps.iter().any(|p| p.prep != "of") || !t.plain() || !c.objs.is_empty() || self.w.shift.is_some() { return no("which one is asked was not understood") }
        let mut all = vec![];
        for (i, l) in self.w.lines.iter().enumerate() { match &l.key {
            Key::Attr { of, what: x } if *x == what => all.push((self.call(*of), self.level(i, false))),
            Key::Price { kind, .. } if what == "price" => all.push((format!("the {}", show(kind, false)), self.level(i, false))),
            _ => {}
        } }
        if all.len() < 2 { return open("there are not two to compare") }
        if deg == Deg::More && all.len() != 2 { return no("one of two is asked, and there are more") }
        self.w.note(format!("the question: which has the {} {}", if s.has("less") { "smallest" } else { "largest" }, word_for(&what)));
        self.ask(Val::num(int(0)), None, Form::Which(all, s.has("less")), "");
        Ok(())
    }
}
/// What a measure is called on the page
pub fn word_for(what: &str) -> &str {
    if what == "temp" { "temperature" } else { what }
}
