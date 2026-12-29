//! Clauses and sentences: told, asked, and one after the other.
use super::parts::*;
use super::words::*;
use crate::words::{Form, Unit};
use quod_num::Rat;

/// "Ben had 20 before he lost 6", "before Ben lost 6, he had 20": first the one, then what "before" speaks of
fn order(v: &mut [Clause]) {
    if v.iter().any(|c| c.wh != Wh::No) { return }
    let n = v.len();
    if n < 2 { return }
    if v[n - 2].link == "before" && v[n - 1].link.is_empty() {
        // The name can stand in the part that is told second
        let name = |s: &Option<Np>| s.as_ref().is_some_and(|s| !s.name.is_empty());
        if name(&v[n - 2].subj) && v[n - 1].subj.as_ref().is_some_and(|s| has("he she it they", &s.pron)) { v[n - 1].subj = v[n - 2].subj.clone() }
        v.swap(n - 2, n - 1);
    } else if v[n - 1].link != "before" { return }
    v[n - 1].link.clear();
    v[n - 1].advs.push("then".into());
}
impl<'a> Grammar<'a> {
    /// Words before the subject: "Then", "On Monday,", "After 3 hours,"
    fn lead(&self, i: usize) -> Ways<Clause> {
        let mut r = vec![(Clause { at: (i, i), ..Clause::default() }, i)];
        let mut k = 0;
        while k < r.len() && k < 20 {
            let (c, j) = r[k].clone();
            k += 1;
            if c.pps.len() + c.advs.len() > 2 { continue }
            let skip = |e: usize| if self.w(e) == "," { e + 1 } else { e };
            // "Before, he had 20", but not "before he lost 6"
            for (a, e) in self.adv(j) { if a == "before" && self.w(e) != "," { continue } let mut d = c.clone(); d.advs.push(a); r.push((d, skip(e))) }
            for (p, e) in self.pp(j) { let mut d = c.clone(); d.pps.push(p); r.push((d, skip(e))) }
            // "To fix the path, we need"
            if k == 1 && self.w(j) == "to" { for (v, a) in self.main(j + 1, &[Form::Base], &Clause { at: (j, j), ..Clause::default() }) { for (v, e) in self.args(v, a, 4) { if (self.w(e) == "," || self.w(e) == "how") && !crate::clause::numbered(&v) && v.to.is_none() { let mut d = c.clone(); d.advs.push("to do something".into()); r.push((d, skip(e))) } } } }
        }
        r
    }
    fn subject(&self, i: usize) -> Ways<Np> {
        let mut r = self.np(i);
        r.extend(self.many(i));
        r
    }
    fn told(&self, i: usize) -> Ways<Clause> {
        let mut r = vec![];
        for (c, j) in self.lead(i) {
            // "On each bench sit 3 pigeons": first the place, then the verb
            if let ([p], [], false) = (c.pps.as_slice(), c.advs.as_slice(), self.aux(j)) { if has("in on at under by near", &p.prep) && p.np.amt == Amt::No && p.np.time.is_none() && !self.b.flag(&p.np.noun, "when") {
                for (x, e) in self.main(j, &[Form::Base, Form::Third, Form::Past], &c) {
                    if !self.b.frames_of(&x.senses, "place") || x.advs.len() > c.advs.len() { continue }
                    for (s, e) in self.subject(e) { if (matches!(s.amt, Amt::Num(_)) || !s.and.is_empty()) && s.pron.is_empty() && s.name.is_empty() && self.stop(e) { r.push((Clause { subj: Some(s), at: (i, e), ..x.clone() }, e)) } }
                }
            } }
            for (s, e) in self.subject(j) {
                if self.is(i, "me him us them") || s.amt == Amt::Ask || s.det == "which" { continue }
                let (mut s, mut c) = (s, c.clone());
                if s.noun.is_empty() && s.of.is_none() && s.pron.is_empty() && s.name.is_empty() && s.more == 0 && (matches!(s.amt, Amt::Part(_)) || matches!(&s.amt, Amt::Num(x) if x.is_int())) {
                    // The set stands in front: of it, or in the group that it makes
                    let set = c.pps.iter().position(|p| p.prep == "of" && matches!(p.np.amt, Amt::Num(_)) && !p.np.noun.is_empty() || p.prep == "in" && p.np.amt == Amt::No && p.np.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Num(_)) && !o.noun.is_empty()));
                    if let Some(k) = set { let p = c.pps.remove(k); s.of = Some(if p.prep == "of" { Box::new(p.np) } else { p.np.of.unwrap() }) }
                }
                for x in self.vp(e, Clause { subj: Some(s.clone()), ..c.clone() }) { r.push(x) }
                // "A recipe for 4 people needs"
                if self.w(e) == "for" && s.det == "a" && !s.noun.is_empty() { for (p, e) in self.pp(e) { if matches!(p.np.amt, Amt::Num(_)) && self.b.person(&p.np.noun) {
                    for x in self.vp(e, Clause { subj: Some(s.clone()), pps: vec![p], ..c.clone() }) { r.push(x) }
                } } }
            }
        }
        r
    }
    fn asked(&self, i: usize) -> Ways<Clause> {
        let mut r = vec![];
        for (c, j) in self.lead(i) {
            // The asked phrase, with a preposition or without
            let (prep, k) = if self.is(j, "by in after for at with to from on of") { (self.w(j).to_string(), j + 1) } else { (String::new(), j) };
            if self.is(k, "how what which who where") {
                for (q, e) in self.np(k) {
                    let ask = matches!(q.amt, Amt::Ask | Amt::AskUnit(_) | Amt::AskPart(_) | Amt::AskTimes) || q.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Ask)) || q.det == "which";
                    if !ask { continue }
                    let c = Clause { wh: if q.det == "which" { Wh::Which } else { Wh::Amount }, ..c.clone() };
                    if prep.is_empty() { r.extend(self.vp(e, Clause { subj: Some(q.clone()), ..c.clone() })) }
                    r.extend(self.turned(e, c.clone()).into_iter().map(|(mut d, e)| {
                        if !prep.is_empty() { d.pps.push(Pp { prep: prep.clone(), np: q.clone() }) } else if let Some(p) = d.pps.iter_mut().find(|p| p.np == Np::default()) { p.np = q.clone() } else { d.objs.insert(0, q.clone()) }
                        (d, e)
                    }));
                }
            }
            if self.w(k) == "how" && prep.is_empty() {
                for (a, e) in self.adj(k) { if matches!(a.by, Amt::Ask | Amt::AskUnit(_)) || a.ask_times { r.extend(self.turned(e, Clause { wh: Wh::Amount, adj: Some(a), ..c.clone() })) } }
            }
            if self.w(k) == "what" {
                let ask = Np { amt: Amt::Ask, known: true, ..Np::default() };
                r.extend(self.vp(k + 1, Clause { wh: Wh::Amount, subj: Some(ask.clone()), ..c.clone() }));
                if self.w(k + 1) == "time" { r.extend(self.turned(k + 2, Clause { wh: Wh::When, ..c.clone() })) }
                r.extend(self.turned(k + 1, Clause { wh: Wh::Amount, ..c.clone() }).into_iter().map(|(mut d, e)| { if prep.is_empty() { d.objs.insert(0, ask.clone()) } else { d.pps.push(Pp { prep: prep.clone(), np: ask.clone() }) } (d, e) }));
            }
            if self.w(k) == "when" { r.extend(self.turned(k + 1, Clause { wh: Wh::When, ..c.clone() })) }
            if self.is(k, "who which") && self.w(k + 1) == "of" {
                // "Which of the three is the shortest"
                for (n, e) in self.np(k + 2) { if ["them", "us"].contains(&n.pron.as_str()) || n.noun.is_empty() && n.det == "the" { r.extend(self.vp(e, Clause { wh: Wh::Which, subj: Some(Np { pron: "which".into(), known: true, ..Np::default() }), ..c.clone() })) } }
            }
            if self.is(k, "who which where") {
                r.extend(self.vp(k + 1, Clause { wh: Wh::Which, subj: Some(Np { pron: self.w(k).into(), known: true, ..Np::default() }), ..c.clone() }));
                if self.w(k) == "where" { r.extend(self.turned(k + 1, Clause { wh: Wh::Which, ..c.clone() })) }
            }
        }
        r
    }
    /// "does Tom have left": helper, subject, verb
    fn turned(&self, i: usize, c: Clause) -> Ways<Clause> {
        let mut r = vec![];
        if !self.aux(i) { return r }
        for (s, j) in self.subject(i + 1) {
            for (x, e) in self.rest(self.w(i), j, &Clause { subj: Some(s.clone()), ..c.clone() }) {
                // "wants to buy" behind a helper
                if ["want", "need"].contains(&x.verb.as_str()) && self.w(e) == "to" {
                    let m = Clause { modal: if x.verb == "need" { "must".into() } else { "want".into() }, verb: String::new(), senses: vec![], ..x.clone() };
                    for (y, e) in self.main(e + 1, &[Form::Base], &m) { r.extend(self.args(y, e, 0)) }
                    if self.w(e + 1) == "have" { r.extend(self.args(Clause { verb: "have".into(), ..m }, e + 2, 0)) }
                }
                if self.w(e) == "to" && x.verb == "have" {
                    let m = Clause { modal: "must".into(), verb: String::new(), senses: vec![], ..x.clone() };
                    for (y, e) in self.main(e + 1, &[Form::Base], &m) { r.extend(self.args(y, e, 0)) }
                }
                r.extend(self.args(x, e, 0));
            }
        }
        // "How many pages are there"
        let more: Ways<Clause> = r.iter().filter(|(_, e)| self.is(*e, "for in with from to at on")).map(|(c, e)| { let mut c = c.clone(); c.pps.push(Pp { prep: self.w(*e).into(), np: Np::default() }); (c, e + 1) }).collect();
        r.extend(more);
        r
    }
    /// "How long is each piece, in cm?": the unit of the answer stands at the end and belongs to no verb
    fn in_unit(&self) -> Option<(Vec<Unit>, usize)> {
        let n = self.t.len();
        let i = (n.saturating_sub(6)..n).rev().find(|i| self.w(*i) == "in")?;
        let u: Vec<Unit> = self.units(i + 1).into_iter().filter(|x| x.1 == n).map(|x| x.0).collect();
        let u = if i + 2 == n && self.is(i + 1, "percent %") { vec![Unit { name: "percent".into(), many: "percent".into(), dims: Default::default(), size: Rat::frac(1, 100) }] } else { u };
        if i < 3 || u.is_empty() { return None }
        Some((u, if self.w(i - 1) == "," { i - 1 } else { i }))
    }
    /// All readings of the whole sentence, each a row of clauses
    pub fn sentence(&self, asks: bool) -> Result<Vec<Vec<Clause>>, TooMany> {
        if let Some((u, cut)) = self.in_unit().filter(|_| asks) {
            let g = Grammar::new(&self.t[..cut]);
            let mut all = g.sentence(asks)?;
            self.far.set(self.far.get().max(g.far.get()));
            for c in all.iter_mut().flatten().filter(|c| c.wh != Wh::No) { c.unit = u.clone() }
            return Ok(all);
        }
        let mut done: Vec<Vec<Clause>> = vec![];
        let mut open: Vec<(Vec<Clause>, usize, String)> = vec![];
        for (c, e) in self.one(0, None) { open.push((vec![c], e, String::new())) }
        let mut k = 0;
        while let Some((v, i, _)) = open.pop() {
            k += 1;
            if k > 4000 || self.left.get() == 0 { return Err(TooMany) }
            if self.end(i) {
                if v.last().is_some_and(|c| c.link.is_empty()) && v.iter().any(|c| c.wh != Wh::No) == asks && !done.contains(&v) { done.push(v) }
                continue;
            }
            if v.len() > 7 { continue }
            // Up to two words between clauses
            let mut j = i;
            while self.w(j) == "," || self.w(j) == ";" || self.is(j, "and but so then or because while") && j < i + 3 { j += 1 }
            let cause = self.w(j.wrapping_sub(1)) == "because" && j > i;
            let then = (i..j).any(|k| self.w(k) == "then");
            let mut link = String::new();
            if self.is(j, "if when after before") { link = self.w(j).into() }
            if j == i && link.is_empty() && self.w(i.wrapping_sub(1)) != "," && !(v.last().is_some_and(|c| !c.link.is_empty()) && self.is(i, "he she they i we")) { continue }
            for (c, e) in self.one(j, v.iter().rev().find(|c| c.link.is_empty()).or(v.last())) {
                let mut v = v.clone();
                let mut c = Clause { cause, ..c };
                if then { c.advs.push("then".into()) }
                // A clause with "after" or "when" at the end comes before the one it belongs to
                if !link.is_empty() && (link != "before" || v.iter().chain([&c]).any(|c| c.wh != Wh::No)) && self.end(e) && v.last().is_some_and(|c| c.link.is_empty()) {
                    let n = v.len() - 1;
                    let mut c = c;
                    // "How many wheels do they have if every car has four": four wheels
                    if let Some(q) = v[n].objs.iter().chain(&v[n].subj).find(|o| matches!(o.amt, Amt::Ask)) { for o in &mut c.objs { if o.noun.is_empty() && o.pron.is_empty() && o.of.is_none() && matches!(o.amt, Amt::Num(_)) { o.noun = q.noun.clone(); o.marks = q.marks.clone(); o.known = q.known } } }
                    // "Ben had 20 after he lost 6": the name moves to the front
                    let name = |s: &Option<Np>| s.as_ref().is_some_and(|s| (!s.name.is_empty() || self.b.person(&s.noun) && !s.many && s.amt == Amt::No && s.det == "a" && s.post.is_empty() && s.rel.is_empty() && s.of.is_none()) && s.and.is_empty());
                    if link != "if" && name(&v[n].subj) && c.subj.as_ref().is_some_and(|s| has("he she", &s.pron)) {
                        let he = c.subj.replace(v[n].subj.clone().unwrap_or_default());
                        // "A farmer has 17 after he sold 4": there is one farmer
                        if v[n].subj.as_ref().is_some_and(|s| s.name.is_empty()) { v[n].subj = he }
                    }
                    v.insert(n, c)
                } else { v.push(c) }
                order(&mut v);
                // "After giving 7 to his sister, Omar has 16": it is Omar who gives
                if let [.., a, b] = v.as_mut_slice() { if has("after before", &a.link) && a.subj.is_none() && b.link.is_empty() && b.wh == Wh::No && b.subj.as_ref().is_some_and(|s| a.passive || !s.name.is_empty() || !s.pron.is_empty() && s.pron != "there") { a.subj = b.subj.clone() } }
                open.push((v, e, String::new()));
            }
        }
        if self.left.get() == 0 { return Err(TooMany) }
        Ok(done)
    }
    /// One clause that ends where a clause can end
    fn one(&self, i: usize, last: Option<&Clause>) -> Ways<Clause> {
        let mut r = self.any_one(i, last);
        // "17 sheep" are not seventeen who do something with sheep, and "27 pages on Tuesday" is not something that pages do
        r.retain(|(c, _)| {
            let split = |s: &Np| matches!(s.amt, Amt::Num(_)) && s.noun.is_empty() && s.of.is_none() && c.objs.first().is_some_and(|o| o.amt == Amt::No && o.det.is_empty() && o.pron.is_empty() && o.name.is_empty() && o.own.is_none() && o.at.0 == s.at.1);
            !c.subj.as_ref().is_some_and(split) && !(c.short && c.objs.is_empty() && c.adj.is_none() && last.is_some_and(|l| !l.objs.is_empty()))
        });
        r
    }
    fn any_one(&self, i: usize, last: Option<&Clause>) -> Ways<Clause> {
        let mut r = vec![];
        if self.is(i, "if when after before") {
            let link = self.w(i).to_string();
            let mut v = self.told(i + 1);
            if self.is(i, "after before") {
                // "After buying a book": the subject comes with the main clause
                let past = Clause { at: (i, i), tense: Tense::Past, ..Clause::default() };
                for (c, e) in self.main(i + 1, &[Form::Ing], &past) { v.extend(self.args(c, e, 0)) }
                // "after being marked down by 20%"
                if self.w(i + 1) == "being" { for (c, e) in self.main(i + 2, &[Form::Done], &Clause { passive: true, ..past }) { v.extend(self.args(c, e, 0)) } }
            }
            for (c, e) in v { if self.w(e) == "," || self.end(e) || self.is(e, "and how what when he she they i we") { r.push((Clause { link: link.clone(), ..c }, if self.w(e) == "," { e + 1 } else { e })) } }
        }
        if self.is(i, "how what which who where when by in after for at with to from on of") || !r.is_empty() || self.t[i..].iter().any(|t| has("how what which who where when", &t.w)) { r.extend(self.asked(i)) }
        r.extend(self.told(i));
        if let Some(l) = last {
            // The subject goes on: "and gave 3 to Ben"
            for (c, j) in self.lead(i) {
                if l.wh == Wh::No || l.subj.as_ref().is_some_and(|s| !matches!(s.amt, Amt::Ask)) { r.extend(self.vp(j, Clause { subj: l.subj.clone(), ..c.clone() })) }
                if l.wh != Wh::No { continue }
                // The verb goes on: "and 17 sheep", "and Ben 22"
                let same = Clause { subj: l.subj.clone(), verb: l.verb.clone(), senses: l.senses.clone(), tense: l.tense, modal: l.modal.clone(), passive: l.passive, perfect: l.perfect, short: true, ..c.clone() };
                // "the oak is 42 years old and the cherry tree is 7", "and in the kitchen 21": the same measure
                let alike = |mut x: Clause| {
                    let [o] = x.objs.as_slice() else { return x };
                    let (Amt::Num(n), true) = (&o.amt, o.noun.is_empty() && o.of.is_none() && o.more == 0) else { return x };
                    if let Some(a) = l.adj.as_ref().filter(|a| a.deg == Deg::Plain) { if let Amt::Unit(_, u) = &a.by { x.adj = Some(Adj { by: Amt::Unit(n.clone(), u.clone()), ..a.clone() }); x.objs = vec![]; return x } }
                    if let Some(Amt::Unit(_, u)) = l.objs.last().filter(|o| o.noun.is_empty()).map(|o| &o.amt) { let a = Amt::Unit(n.clone(), u.clone()); x.objs[0].amt = a }
                    x
                };
                if self.w(i - 1) == "," {
                    for (x, e) in self.args(Clause { same: true, ..same.clone() }, j, 0) { if let [o] = x.objs.as_slice() { if x.adj.is_none() && (o.more != 0 && o.than.is_some() || matches!(o.amt, Amt::Times(_))) { r.push((x, e)) } } }
                }
                // "On the shelf there are 9 cups and 6 plates": the plates are there too. "9 cups and 6 plates on a shelf": so are the cups
                let placed = |p: &Pp| has("in on at under inside", &p.prep) && p.np.amt == Amt::No && p.np.time.is_none() && !self.b.flag(&p.np.noun, "when");
                let there = l.subj.as_ref().is_some_and(|s| s.pron == "there") && l.verb == "be" && c.pps.is_empty() && c.advs.is_empty();
                let lead = l.pps.first().filter(|p| there && placed(p) && self.w(l.at.0) == p.prep);
                // "goes up by 20 percent and then down by 10": the other way
                let mut same = same.clone();
                if let Some(w) = same.advs.last().cloned().filter(|w| ["up", "down"].contains(&w.as_str()) && ["go up", "go down"].contains(&l.verb.as_str())) {
                    let verb = format!("go {w}");
                    same.senses = self.b.senses.iter().enumerate().filter(|(_, s)| s.class == "verb" && s.word == verb).map(|x| x.0).collect();
                    same.verb = verb;
                    same.advs.pop();
                }
                for (mut x, e) in self.args(same.clone(), j, 0) {
                    let own = x.pps.iter().any(placed) || x.objs.iter().any(|o| o.post.iter().any(placed));
                    if own && there && self.w(i - 1) == "and" && l.pps.is_empty() && l.objs.iter().all(|o| o.post.is_empty()) && !l.short { continue }
                    if let (Some(p), false) = (lead, own) { x.pps.insert(0, p.clone()) }
                    let x = alike(x);
                    // "by 20% and then by another 10%"
                    let by = |c: &Clause| c.advs.iter().all(|a| a == "then") && c.objs.is_empty() && c.adj.is_none() && c.pps.len() == 1 && c.pps[0].prep == "by" && matches!(c.pps[0].np.amt, Amt::Part(_) | Amt::Unit(..));
                    if x.objs.len() + usize::from(x.adj.is_some()) == 1 || by(&x) && by(l) { r.push((x, e)) } }
                for (s, e) in self.np(j) {
                    if l.subj.as_ref().is_some_and(|s| s.pron == "there") { continue }
                    if s.per != Per::No { continue }
                    // "Ann buys 3 mugs and a plate for 4 euros": the plate buys nothing
                    let person = |s: &Np| !s.name.is_empty() || !s.pron.is_empty() || self.b.person(&s.noun) || !s.and.is_empty();
                    if l.subj.as_ref().is_some_and(person) && !person(&s) && l.verb != "be" && l.verb != "have" { continue }
                    for (x, e) in self.args(Clause { subj: Some(s.clone()), ..same.clone() }, e, 0) {
                        let mut x = alike(x);
                        // "pipe B in 6 hours": it fills the same pool
                        if let ([], None, [o], [p]) = (x.objs.as_slice(), &x.adj, l.objs.as_slice(), x.pps.as_slice()) { if o.amt == Amt::No && !o.noun.is_empty() && o.of.is_none() && !o.many && l.pps.iter().any(|q| q.prep == p.prep) { x.objs = vec![o.clone()] } }
                        if x.objs.len() + usize::from(x.adj.is_some()) == 1 || !l.pps.is_empty() && x.pps.len() == 1 { r.push((x, e)) } }
                }
            }
        }
        r.retain(|(c, e)| self.stop(*e) || !c.link.is_empty() && self.is(*e, "he she they i we") || self.w(e.wrapping_sub(1)) == ",");
        let mut u: Ways<Clause> = vec![];
        for x in r { if !u.contains(&x) { u.push(x) } }
        u
    }
}
