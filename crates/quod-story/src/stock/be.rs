//! Being: "there are", "Tim is 9", "that is".
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, join, Dims};
use crate::world::*;
use quod_num::Rat;

/// "in 2021"
pub(super) fn year(n: &Np) -> Option<Rat> {
    match &n.amt { Amt::Num(x) if x.is_int() && *x >= int(1000) && *x < int(2200) && n.noun.is_empty() && n.of.is_none() && n.more == 0 && n.per == Per::No && n.det.is_empty() => Some(x.clone()), _ => None }
}
pub(super) fn what_of(o: &Option<String>) -> &str { o.as_deref().unwrap_or_default() }
impl Reader<'_> {
    pub fn be(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        if c.adj.as_ref().is_some_and(|a| self.b.sense(&a.word, "adj").is_some_and(|s| s.has("end")) && a.deg == Deg::Plain && a.by == Amt::No) {
            // "The cake has to be ready at 5 pm", "when is it done"
            if c.wh == Wh::When || c.wh == Wh::No && !t.clock.is_empty() && !c.not { return self.starts(false, None, pps, t) }
        }
        if let (Some(s), [o], Wh::No) = (&c.subj, c.objs.as_slice(), c.wh) { if let (Some((m, sure)), true) = (o.time, s.pron == "it" || s.noun == "time") {
            // "It is 8:15 am"
            if c.not || !t.plain() || !pps.is_empty() || !self.w.spans.is_empty() { return no("what this says about the time was not understood") }
            let v = self.told_var("the time now", &Val::of(int(m), dim("clock")))?;
            self.w.note(format!("now it is {}", crate::say::clock(m, true)));
            self.w.spans.push(Span { noun: "until".into(), start: Some(v), end: None, dur: None, sure, at: vec![int(m)], plan: false });
            return Ok(());
        } }
        // "How long is it until 4 pm"
        if let (Wh::Amount, [(p, m, sure)], Some(i)) = (c.wh, t.clock.as_slice(), self.w.spans.iter().position(|s| s.noun == "until")) {
            let how = c.adj.as_ref().filter(|a| a.word == "long" && a.deg == Deg::Plain).map(|a| a.by.clone()).or(c.objs.iter().chain(&c.subj).find(|o| matches!(&o.amt, Amt::AskUnit(u) if u.dims == dim("time")) && o.more == 0).map(|o| o.amt.clone()));
            let (Some(how), true) = (how, ["until", "till", "to"].contains(&p.as_str()) && c.subj.as_ref().is_some_and(|s| ["it", "there"].contains(&s.pron.as_str()) || asks(s))) else { return no("what is asked about the time was not understood") };
            let (m, sure) = (*m, *sure);
            t.clock.clear();
            self.silent(pps, t)?;
            let v = self.told_var("the end", &Val::of(int(m), dim("clock")))?;
            let s = &mut self.w.spans[i];
            if s.end.is_some() { return no("two times for the same moment") }
            s.end = Some(v);
            s.sure &= sure;
            s.at.push(int(m));
            self.join_span(i)?;
            let Some(d) = self.w.spans[i].dur.clone() else { return no("the times were not understood") };
            self.w.note("the question: the time in between".into());
            self.ask(d, if let Amt::AskUnit(u) = how { Some(u) } else { None }, Form::Number, "");
            return Ok(());
        }
        // "What was her profit?"
        if let (Wh::Amount, Some(o)) = (c.wh, c.objs.iter().chain(&c.subj).find(|o| !asks(o) && self.b.flag(&o.noun, "profit") && !number_in(o))) {
            if c.objs.len() + usize::from(c.subj.is_some()) != 2 || c.adj.is_some() { return no("which profit is asked was not understood") }
            let o = Np { amt: Amt::Ask, det: String::new(), own: None, ..o.clone() };
            return self.profit(&o, pps, t);
        }
        // "What is the area of the field?"
        if let (Wh::Amount, Some(o)) = (c.wh, c.objs.iter().chain(&c.subj).find(|o| !asks(o) && ["area", "perimeter"].contains(&o.noun.as_str()) && !number_in(o))) {
            if c.objs.len() + usize::from(c.subj.is_some()) != 2 || c.adj.is_some() || !pps.is_empty() || !t.plain() { return no("what is asked about the area was not understood") }
            let who = match (&o.of, &o.own) { (Some(x), None) => Some(self.thing(x)?), (None, Some(x)) if x.pron != "its" => Some(self.thing(x)?), _ => None };
            let find = |r: &Self, w: &str| -> Vec<(usize, Val)> { r.w.lines.iter().filter(|l| l.told[0] && l.lv.len() == 1).filter_map(|l| match &l.key { Key::Attr { of, what } if what == w && who.is_none_or(|x| x == *of) => Some((*of, l.now().clone())), _ => None }).collect() };
            let (long, wide) = (find(self, "length"), find(self, "width"));
            let ([(a, x)], [(b, y)]) = (long.as_slice(), wide.as_slice()) else { return open("how long and how wide it is was not said") } ;
            // Only of what is flat and has four right corners this is known
            let e = &self.w.ents[*a];
            let form = e.marks.iter().any(|m| m == "rectangular") || self.b.flag(&e.noun, "flat");
            let solid = self.w.lines.iter().any(|l| matches!(&l.key, Key::Attr { of, what } if of == a && ["height", "depth", "thickness"].contains(&what.as_str())));
            if !form || solid || e.marks.iter().any(|m| ["triangular", "round", "circular", "oval", "curved", "irregular"].contains(&m.as_str())) { return no(format!("what form {} has was not said", self.call(*a))) }
            if a != b || !["", "the"].contains(&o.det.as_str()) { return open("how long and how wide it is was not said") }
            let v = if o.noun == "area" { x.mul(y) } else { self.plus(x, y, 1)?.times(&int(2)) };
            let q = self.unknown(&format!("the {}", o.noun), &v.dims);
            self.w.note(format!("the question: the {} of {}", o.noun, self.call(*a)));
            self.assume(&q, &v, "It is a rectangle.")?;
            self.ask(q, None, Form::Number, "");
            return Ok(());
        }
        if c.wh == Wh::When || c.to.is_some() || t.per.is_some() { return no("what is asked about the time was not understood") }
        if c.wh == Wh::Which { return self.which(pps, t) }
        if let Some(a) = &c.adj { if !c.objs.is_empty() { return no("what this says was not understood") } return self.sized(a, pps, t) }
        let Some(mut s) = c.subj.clone() else { return no("who or what this is about was not said") };
        // "Only 9 were left": of what the talk is about
        if t.left && c.objs.is_empty() && matches!(s.amt, Amt::Num(_)) && s.noun.is_empty() && s.of.is_none() && s.more == 0 { if let Some(k) = &self.w.kind { s.noun = k.noun.clone(); s.marks = k.marks.clone() } }
        if s.pron == "there" {
            if c.objs.len() != 1 || c.not { return no("what is there was not understood") }
            let o = c.objs[0].clone();
            // "There is a discount of 25 percent"
            if let (true, Some(Amt::Part(r))) = (self.b.flag(&o.noun, "cut") && o.det == "a" && !asks(&o), o.of.as_ref().map(|x| x.amt.clone())) { return self.cheaper(None, &Np { amt: Amt::Part(r), known: true, ..Np::default() }, false, pps, t) }
            if matches!(o.amt, Amt::Part(_)) && self.b.flag(&o.noun, "cut") { return self.cheaper(None, &o, false, pps, t) }
            // "There are 14 cups in the kitchen and 6 cups in the hall": each in its own place
            let mut o = o;
            let place = |n: &Np| match n.post.as_slice() { [p] => ["in", "on", "at", "under", "inside"].contains(&p.prep.as_str()) && !number_in(&p.np) && !["each", "every"].contains(&p.np.det.as_str()), _ => false };
            let near = pps.iter().any(|p| ["in", "on", "at", "under", "inside"].contains(&p.prep.as_str()));
            if o.and.len() > 1 && o.and.iter().any(place) && !asks(&o) {
                let last = o.and.len() - 1;
                if near && o.and[..last].iter().any(place) { return no("which of them are where was not understood") }
                if o.and.iter().all(place) {
                    for mut n in std::mem::take(&mut o.and) { let p = n.post.remove(0).np; self.exist(Some(p), n, pps, t)? }
                    return Ok(());
                }
            }
            if !near && place(&o) && o.and.is_empty() && !asks(&o) { let p = o.post.remove(0); pps.push(p) }
            let Some(p) = Self::take(pps, "in on at under inside") else { return self.exist(None, o, pps, t) };
            if p.det == "each" || p.det == "every" || p.amt != Amt::No || p.det == "a" && asks(&o) { return self.in_each(Some(&o), &p, pps, t) }
            return self.exist(Some(p), o, pps, t);
        }
        if c.objs.is_empty() {
            if c.not { return no("what \"not\" changes here was not understood") }
            // "How many children are on the bus", "5 books are on the shelf"
            if matches!(s.amt, Amt::Num(_) | Amt::Ask | Amt::Some | Amt::Unit(..) | Amt::AskUnit(_)) {
                if c.modal == "must" { return no("what has to be was not understood") }
                if let (true, Some(d), Some(u)) = (asks(&s) && t.per.is_none() && s.more == 0, t.dur.clone(), self.b.unit(&s.noun).first().cloned()) { if u.dims == d.dims {
                    self.silent(pps, t)?;
                    self.w.note(format!("the question: how many {} make {}", many_of(&s.noun), self.number(&d)));
                    self.ask(d, Some(u), Form::Number, "");
                    return Ok(());
                } }
                if s.per != Per::No || t.dur.is_some() && !(t.left && asks(&s)) || !t.clock.is_empty() { return no("what this says was not understood") }
                let place = Self::take(pps, "in on at under inside");
                if let Some(w) = place.as_ref().filter(|_| t.joint && asks(&s) && s.more == 0).and_then(|p| self.all_named(p)) { let q = self.qty(&s)?; self.hear(place.as_ref().unwrap()); self.silent(pps, t)?; return self.tell(&w, q, t, true) }
                if let Some(p) = &place { if p.det == "each" || p.det == "every" || p.amt != Amt::No || p.det == "a" && asks(&s) { return self.in_each(Some(&s), p, pps, t) } }
                if place.is_none() && !t.left && !asks(&s) { return no("what this says about them was not understood") }
                return self.exist(place, s, pps, t);
            }
            // "Flat 23 is on the second floor"
            if c.wh == Wh::No && t.plain() && !t.joint && !number_in(&s) && !pps.is_empty() && c.modal.is_empty() { self.silent(pps, t)?; self.w.note("a place, and no number".into()); return Ok(()) }
            return self.timed(&s, pps, t);
        }
        if c.objs.len() > 1 { return no("too many things after \"is\"") }
        self.is_a(s, c.objs[0].clone(), pps, t)
    }
    pub fn exist(&mut self, place: Option<Np>, o: Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.beside = Beside::Stock;
        let ask = asks(&o);
        let mut o = o;
        if o.per != Per::No || t.dur.is_some() && !(ask && t.left) || !t.clock.is_empty() && !t.first { t.tags.extend(t.clock.drain(..).map(|c| c.1.to_string())); if o.per != Per::No || t.dur.is_some() { return no("what this says was not understood") } }
        if o.and.len() > 1 {
            // "4 dogs and 3 hens"
            if let Some(p) = &place { self.place_rel(p)? }
            let who = match &place { Some(p) => self.ents(p)?, None => vec![] };
            self.silent(pps, t)?;
            for x in &o.and {
                if !matches!(x.amt, Amt::Num(_)) && x.det != "a" { return no("how many of them there are was not said") }
                let q = self.qty(x)?;
                self.extras(x, &q)?;
                self.tell(&who, q, t, false)?
            }
            self.w.kind = None;
            return Ok(());
        }
        if self.b.flag(&o.noun, "event") && !ask && !(matches!(o.amt, Amt::Num(_)) && o.many && o.per == Per::No && o.of.is_none()) { return no("what comes in between was not understood") }
        let place = place.or_else(|| o.post.iter().position(|p| has("in on at under inside", &p.prep) && p.np.amt == Amt::No && p.np.det != "each" && !self.b.flag(&p.np.noun, "when")).map(|i| o.post.remove(i).np));
        if let Some(p) = &place { self.place_rel(p)? }
        let place = place.map(|p| Np { rel: vec![], ..p });
        let who = match &place { Some(p) => { let [e] = self.ents(p)?[..] else { return no("where this is was not understood") }; self.topic(e); vec![e] } None => vec![] };
        if ask && o.more != 0 {
            let Some(n) = Self::take(pps, "than").or(o.than.as_deref().cloned()) else {
                // "How many more houses are in our street": than in the other one that was told
                let k = self.kind(&o)?;
                let all = self.stocks(None, &k, Some(&Dims::new()));
                let (here, there): (Vec<usize>, Vec<usize>) = all.iter().partition(|i| matches!(&self.w.lines[**i].key, Key::Stock { who: Some(h), .. } if who.contains(h)));
                let ([x], [y], [_], Amt::Ask) = (here.as_slice(), there.as_slice(), who.as_slice(), &o.amt) else { return no("more than what?") };
                if !matches!(&self.w.lines[*y].key, Key::Stock { who: Some(_), .. }) { return no("more than what?") }
                self.silent(pps, t)?;
                let v = self.plus(&self.level(*x, false), &self.level(*y, false), -1)?.times(&int(o.more.into()));
                self.w.note(format!("the question: how many {} {} than {}", if o.more > 0 { "more" } else { "fewer" }, self.line_name(*x), self.line_name(*y)));
                self.ask(v, None, Form::Number, &k.noun);
                return Ok(());
            };
            self.silent(pps, t)?;
            let (ka, kb) = (self.kind(&o)?, self.kind(&n)?);
            let (x, y) = (self.stocks(None, &ka, Some(&Dims::new())), self.stocks(None, &kb, Some(&Dims::new())));
            let ([x], [y]) = (x.as_slice(), y.as_slice()) else { return open("one of the two amounts was not said") };
            if x == y { return no("the same thing is compared with itself") }
            let v = self.plus(&self.level(*x, false), &self.level(*y, false), -1)?.times(&int(o.more.into()));
            self.w.note(format!("the question: how many {} {} than {}", if o.more > 0 { "more" } else { "fewer" }, show(&ka, true), show(&kb, true)));
            self.ask(v, None, Form::Number, &ka.noun);
            return Ok(());
        }
        if let (false, true, Some(n)) = (ask, o.more != 0, o.than.take()) {
            // "6 more girls than boys"
            let (ka, kb) = (self.kind(&o)?, self.kind(&n)?);
            if ka == kb || n.noun.is_empty() { return no("the same thing is compared with itself") }
            let d = self.qty(&Np { more: 0, ..o.clone() })?.v;
            self.silent(pps, t)?;
            let mut v = vec![];
            for k in [&ka, &kb] {
                let all = self.stocks(None, k, Some(&d.dims));
                let i = match all.as_slice() { [] => self.start(who.first().copied(), k, &d.dims), [i] => *i, _ => return no("which of them are compared is open") };
                v.push(self.level(i, false))
            }
            // Every pupil is a girl or a boy
            if self.b.fact(&ka.noun, "pair").as_deref() == Some(kb.noun.as_str()) && ka.marks.is_empty() && kb.marks.is_empty() {
                let all: Vec<usize> = (0..self.w.lines.len()).filter(|i| matches!(&self.w.lines[*i].key, Key::Stock { kind, .. } if *kind != ka && *kind != kb && self.covers(kind, &ka) && self.covers(kind, &kb)) && self.w.lines[*i].lv.len() == 1).collect();
                match all.as_slice() { [] => {} [i] => { let (l, s) = (self.level(*i, false), self.plus(&v[0], &v[1], 1)?); self.assume(&l, &s, &format!("Whoever is no {} here is a {}.", ka.noun, kb.noun))? } _ => return no("which of them are compared is open") }
            }
            let s = self.plus(&v[1], &d, o.more.into())?;
            self.w.note(format!("{} {} {} than {}", self.number(&d), if o.more > 0 { "more" } else { "fewer" }, show(&ka, true), show(&kb, true)));
            return self.equal(&v[0], &s);
        }
        // "For every tulip there are three roses"
        if let Some(i) = pps.iter().position(|p| p.prep == "for" && p.np.det == "each") {
            let p = pps.remove(i).np;
            if ask || p.noun.is_empty() || number_in(&Np { det: String::new(), ..p.clone() }) || !matches!(o.amt, Amt::Num(_)) || o.more != 0 || !t.plain() { return no("how many there are for each was not understood") }
            let k = self.kind(&p)?;
            let q = self.qty(&o)?;
            self.silent(pps, t)?;
            return self.rate(q.kind, k, q.v);
        }
        let q = self.qty(&o)?;
        self.extras(&o, &q)?;
        self.silent(pps, t)?;
        self.tell(&who, q, t, ask)
    }
    /// "Tim is 9", "13 of the pupils are boys", "what is the price of a lamp"
    fn is_a(&mut self, s: Np, o: Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        // "The tax is 20 percent"
        if let (true, Amt::Part(_), Wh::No) = ((self.b.flag(&s.noun, "extra") || self.b.flag(&s.noun, "cut")) && s.amt == Amt::No && s.of.is_none() && s.own.is_none() && !c.not && t.plain(), &o.amt, c.wh) { if o.noun.is_empty() && o.of.is_none() && o.more == 0 {
            self.silent(pps, t)?;
            return self.on_top(&Np { amt: o.amt.clone(), post: vec![], ..s });
        } }
        // The asked side comes last
        let (s, o) = if (bare(&s) || matches!(s.amt, Amt::AskPart(_) | Amt::AskUnit(_))) && !bare(&o) && s.of.is_none() && o.amt == Amt::No && !o.many { (o, s) } else { (s, o) };
        // "The toys are half price"
        if let (Amt::Part(r), true) = (&o.amt, self.b.flag(&o.noun, "price")) {
            if s.nth.is_some() || s.amt != Amt::No || s.noun.is_empty() && s.pron.is_empty() || o.of.is_some() || o.more != 0 { return no("what has another price here was not understood") }
            return self.cheaper(Some(&s), &Np { amt: Amt::Part(&int(1) - r), known: true, ..Np::default() }, false, pps, t);
        }
        if matches!(o.amt, Amt::Part(_)) && o.of.is_none() && !o.noun.is_empty() { return if self.b.flag(&o.noun, "cut") { self.cheaper(Some(&s), &o, false, pps, t) } else { self.made_of(&s, &o, pps, t) } }
        if self.b.flag(&s.noun, "mean") || s.marks.iter().any(|m| m == "average") { return self.mean_noun(&s, &o, pps, t) }
        if !s.noun.is_empty() && s.amt == Amt::No && asks(&o) && self.w.extra.iter().any(|x| x.0 == s.noun) { let n = s.noun.clone(); return self.extra_asked(&n, &o, pps, t) }
        if o.and.len() > 1 && self.b.fact(&s.noun, "attr").is_some_and(|a| a == "temp" && o.noun.is_empty()) && self.rows(&o, pps, t)? { return Ok(()) }
        if o.and.len() > 1 && !o.noun.is_empty() && s.many && s.of.is_none() && s.own.is_none() {
            // "Two friends are 135 cm and 145 cm tall"
            if let Amt::Num(n) = &s.amt { if *n != int(o.and.len() as i64) { return no("how many they are does not fit") } }
            self.who(Some(&s))?;
            if self.rows(&o, pps, t)? { return Ok(()) }
        }
        if s.noun == "ratio" && !o.ratio.is_empty() {
            let Some(of) = &s.of else { return no("what this ratio is of was not understood") };
            self.silent(pps, t)?;
            return self.in_ratio(&if of.and.is_empty() { vec![(**of).clone()] } else { of.and.clone() }, &o.ratio);
        }
        let some = matches!(s.amt, Amt::Num(_) | Amt::Part(_)) || s.other || s.amt == Amt::Ask && (!bare(&s) || o.many) || matches!(s.amt, Amt::AskPart(_)) && o.many;
        if some && o.amt == Amt::No && !o.noun.is_empty() && o.time.is_none() && o.own.is_none() && o.of.is_none() {
            if !t.plain() || t.joint { return no("what this says about them was not understood") }
            self.silent(pps, t)?;
            let what = self.part_key(&o);
            // Of a set of children, those who are no boys are girls
            let pair = |n: &str| self.b.fact(n, "pair");
            let opposite = pair(&o.noun).filter(|_| self.marks(&o).is_empty());
            return self.part(&s, what, c.not, opposite);
        }
        if c.not { return no("what \"not\" changes here was not understood") }
        if o.time.is_some() || s.time.is_some() || self.b.flag(&s.noun, "when") { return no("what this says about the time was not understood") }
        if self.b.flag(&s.noun, "event") && matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("time")) { return self.lasts_verb(Some(s), Some(o), pps, t) }
        // The price, the length, the age of something
        let what = self.b.fact(&s.noun, "attr").or(self.b.flag(&s.noun, "price").then(|| "price".to_string()));
        if let Some(w) = what {
            let of = s.of.clone().or(s.own.clone());
            // "It is reduced by 25%. What is the sale price?"
            if let (true, true, [m], [i]) = (w == "price" && t.plain(), asks(&o) && o.more == 0 && of.is_none() && s.amt == Amt::No, s.marks.as_slice(), self.prices().as_slice()) {
                let (new, l) = (["new", "sale", "reduced", "final"].contains(&m.as_str()), &self.w.lines[*i]);
                if (new || ["old", "original", "first", "regular"].contains(&m.as_str())) && l.changed && self.w.extra.is_empty() && self.w.flows.is_empty() && (m == "final" || l.lv.len() == 2) && !(m == "sale" || m == "reduced") | l.fell {
                    self.silent(pps, t)?;
                    let v = self.level(*i, !new);
                    // What came after it has no part in the old price
                    if !new { let later = self.level(*i, false); for x in later.p.vars() { self.w.apart.push((x, vec![], String::new())) } }
                    self.w.note(format!("the question: the price {}", if new { "after that" } else { "before that" }));
                    let u = self.asked_unit();
                    self.ask(v, u, Form::Number, "");
                    return Ok(());
                }
            }
            if !s.marks.is_empty() || s.amt != Amt::No { return no(format!("which {} this is was not understood", s.noun)) }
            if w == "price" { return self.priced(of.map(|x| *x), &o, pps, t) }
            let e = match of {
                Some(x) => self.who(Some(&x))?,
                None => {
                    let all: Vec<usize> = self.w.lines.iter().filter_map(|l| match &l.key { Key::Attr { of, what } if *what == w => Some(*of), _ => None }).collect();
                    match all.as_slice() { [] => vec![self.sort(&Kind { noun: s.noun.clone(), marks: vec![] })], [e] => vec![*e], _ => return no("whose this is was not said") }
                }
            };
            self.silent(pps, t)?;
            return self.attribute(&e, &w, &o, t);
        }
        if let (true, false, Amt::Unit(_, u)) = (self.b.flag(&s.noun, "total"), asks(&o), &o.amt) { if u.dims == dim("money") {
            // "The bill is 80 euros plus 19% tax"
            if let Some(i) = pps.iter().position(|p| p.prep == "plus") { let p = pps.remove(i).np; self.on_top(&p)? }
            if self.w.bill.is_some() || !t.plain() { return no("two bills were not understood") }
            self.silent(pps, t)?;
            let q = self.qty(&o)?;
            let v = self.told_var("the bill", &q.v)?;
            self.w.note(format!("the bill is {}", self.number(&q.v)));
            self.w.bill = Some(v);
            return Ok(());
        } }
        if self.b.flag(&s.noun, "total") && s.of.is_none() { return self.total(&o, pps, t) }
        if self.b.flag(&s.noun, "change") && asks(&o) { return self.change_asked(pps, t) }
        for f in ["total", "change", "profit", "cut", "mean"] { if self.b.flag(&s.noun, f) { return no(format!("what the {} is was not understood", s.noun)) } }
        if let ("they" | "we", Amt::Num(_) | Amt::Unit(..), true) = (s.pron.as_str(), &o.amt, t.joint && t.plain() && o.more == 0 && o.of.is_none() && o.noun.is_empty()) {
            // "Together they are 24": their ages
            let w = self.who(Some(&s))?;
            return self.ages(&w, &o, pps, t);
        }
        if let (Amt::Num(x), Some(them), true) = (&s.amt, &s.of, t.joint && t.plain() && matches!(&o.amt, Amt::Num(_) | Amt::Unit(..)) && o.noun.is_empty() && o.more == 0) {
            // "The two of them are 69 altogether"
            if ["they", "them", "us", "we"].contains(&them.pron.as_str()) { let w = self.who(Some(them))?; if int(w.len() as i64) != *x { return no("who they are is open") } self.w.heard.push(x.clone()); return self.ages(&w, &o, pps, t) }
        }
        if bare(&o) && (s.pron == "it" || s.pron == "that") && (t.all || s.pron == "that") { return self.total(&o, pps, t) }
        if asks(&o) && !bare(&o) && s.pron == "that" { return self.that(&o, pps, t) }
        if ["that", "which", "this"].contains(&s.pron.as_str()) && !asks(&o) && !matches!(o.amt, Amt::AskPart(_)) {
            // "..., which is 6 kg more than the red one", "that is 30 percent of her book"
            let Some((v, kind, what)) = self.w.last.clone() else { return no("what this speaks of was not said") };
            if !t.plain() || t.joint { return no("what this says was not understood") }
            self.silent(pps, t)?;
            self.set_beside(&what);
            if self.w.kind.is_none() && !kind.noun.is_empty() { self.w.kind = Some(kind) }
            if !matches!(o.amt, Amt::Part(_) | Amt::Times(_)) && o.more == 0 { return no("what this says about the amount was not understood") }
            let q = self.qty(&o)?;
            self.w.note(format!("{} is that share, or that far from the other", self.number(&v)));
            return self.equal(&v, &q.v);
        }
        if let (true, Amt::AskPart(percent)) = (s.pron == "that", &o.amt) {
            // "What fraction is that?"
            let [p] = self.w.parts.as_slice() else { return no("which part is asked is open") };
            let p = p.clone();
            self.silent(pps, t)?;
            let v = self.ratio(&p.val, &p.all)?;
            self.w.note("the question: the part of the whole".into());
            self.ask(v, None, if *percent { Form::Percent } else { Form::Fraction }, "");
            return Ok(());
        }
        if s.pron == "it" { if let Amt::Unit(_, u) | Amt::AskUnit(u) = &o.amt {
            // "It is 18 degrees in the kitchen", "it is 850 m to the bakery"
            if u.dims == dim("temp") || u.dims == dim("len") {
                let far = u.dims == dim("len");
                if far && !pps.iter().any(|p| p.prep == "to") { return no("from where to where that is was not said") }
                let to = Self::take(pps, if far { "to" } else { "in on at inside outside" }).filter(|p| !self.b.flag(&p.noun, "when"));
                let e = match to { Some(p) => self.thing(&p)?, None => self.sort(&Kind { noun: "air".into(), marks: vec![] }) };
                pps.retain(|p| !(p.prep == "from" && !number_in(&p.np)));
                self.silent(pps, t)?;
                return self.attribute(&[e], if far { "distance" } else { "temp" }, &o, t);
            }
        } }
        if let (Amt::Num(_), "it", [_]) = (&o.amt, s.pron.as_str(), self.prices().as_slice()) { if o.noun.is_empty() && o.of.is_none() && o.more == 0 && !self.w.lines.iter().any(|l| matches!(l.key, Key::Attr { .. })) { return self.priced(Some(s), &o, pps, t) } }
        if let (Amt::Num(_), true) = (&o.amt, o.more == 0 && o.of.is_none() && (self.b.person(&o.noun) || o.noun.is_empty() && self.w.kind.as_ref().is_some_and(|k| self.b.person(&k.noun)))) {
            // "We are 12 people in the office"
            let e = self.who(Some(&s))?;
            if let [x] = e.as_slice() { if self.w.ents[*x].many {
                let q = self.qty(&o)?;
                self.silent(pps, t)?;
                return self.tell(&e, q, t, false);
            } }
        }
        let d = match &o.amt { Amt::Unit(_, u) | Amt::AskUnit(u) => Some(u.dims.clone()), _ => None };
        if bare(&o) || d == Some(dim("money")) || o.per != Per::No && d.is_some() {
            if bare(&o) && !s.and.is_empty() { return no("what is asked about them was not understood") }
            return self.priced(Some(s), &o, pps, t);
        }
        let e = self.who(Some(&s))?;
        self.silent(pps, t)?;
        if let (Amt::Num(n), [x]) = (&o.amt, e.as_slice()) {
            // 9 alone is an age
            if o.noun.is_empty() && o.more == 0 && !o.other && self.w.ents[*x].person && !self.w.ents[*x].many && o.of.is_none() && !["we", "you"].contains(&self.w.ents[*x].name.as_str()) {
                let year = self.b.unit("year")[0].clone();
                return self.attribute(&e, "age", &Np { amt: Amt::Unit(n.clone(), year), ..o.clone() }, t);
            }
        }
        if let (Some(d), [x]) = (d, e.as_slice()) { if let Some(w) = self.measured(*x, &d) { return self.attribute(&e, w, &o, t) } }
        no("what this says about them was not understood")
    }
    /// "How many eggs is that", "how many days was that"
    fn that(&mut self, o: &Np, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        self.silent(pps, t)?;
        if let (Some(d), None, 0, true) = (t.dur.clone(), &t.per, o.more, t.clock.is_empty()) {
            // "I counted 15 beats in 15 seconds. How many is that in a minute"
            let q = self.qty(o)?;
            let v: Vec<Val> = self.w.flows.iter().filter(|f| f.habit).flat_map(|f| f.slots.iter().filter(|s| self.covers(&q.kind, &s.2) && s.1.dims == join(&q.v.dims, &d.dims, -1)).map(|s| s.1.clone())).collect();
            let [r] = v.as_slice() else { return open("how much that is in a certain time was not said") };
            self.w.note(format!("the question: how much in {}", self.number(&d)));
            let r = r.mul(&d);
            return self.equal(&q.v, &r);
        }
        if !t.plain() || o.more != 0 { return no("what is asked here was not understood") }
        let q = self.qty(o)?;
        // "Pia ate 6, how many is that"
        let v = if o.noun.is_empty() && o.of.is_none() {
            let v: Vec<Val> = self.w.told.iter().filter(|v| v.dims == q.v.dims).cloned().collect();
            if v.is_empty() && !q.v.dims.is_empty() {
                // "The bridge is 1.2 km long. How many metres is that?"
                let l: Vec<Val> = self.w.lines.iter().filter(|l| matches!(l.key, Key::Attr { .. }) && l.lv.len() == 1 && l.lv[0].dims == q.v.dims).map(|l| l.lv[0].clone()).collect();
                if self.w.lines.len() > 1 { None } else { l.first().cloned() }
            } else { match v.as_slice() { [v] => Some(v.clone()), _ => None } }
        } else { self.made(&[], &q, "that")? };
        self.w.note("the question: how much that is".into());
        match v { Some(v) => self.equal(&q.v, &v), None => open("what this amount is was not said") }
    }
}
