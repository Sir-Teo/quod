//! A stock is told or asked for: which one it is, and which moment.
use crate::clause::*;
use crate::events::events;
use crate::grammar::*;
use crate::refer::*;
use crate::words::dim;
use crate::world::*;

impl Reader<'_> {
    /// A stock is told, or asked for
    pub fn tell(&mut self, who: &[usize], q: Q, t: &When, ask: bool) -> R<()> {
        let d = q.v.dims.clone();
        if ask && t.left {
            // What is left over from boxes and shares
            if let Some(i) = self.w.packs.iter().rposition(|p| self.covers(&q.kind, &p.of) && p.total.dims == d).filter(|i| { let p = &self.w.packs[*i]; !self.w.flows[p.flows..].iter().any(|f| f.slots.iter().any(|s| s.2 == p.into)) }) {
                let p = self.w.packs[i].clone();
                // Something was eaten or sold after that
                if self.w.flows[p.flows..].iter().any(|f| f.slots.iter().any(|s| self.covers(&q.kind, &s.2) || self.covers(&s.2, &q.kind))) { return no("what is left after that was not understood") }
                if let Some(e) = p.with.filter(|_| !who.is_empty()) {
                    if who != [e] { return no("whose are left was not understood") }
                    self.w.note(format!("the question: how many {} {} has as one of those who share", show(&q.kind, true), self.call(e)));
                    return self.equal(&q.v, &p.per);
                }
                self.w.packs[i].rest_asked = true;
                let r = self.w.packs[i].rest.clone();
                self.w.note(format!("the question: how many {} are left over", show(&q.kind, true)));
                return self.equal(&q.v, &r);
            }
        }
        if who.len() > 1 {
            // Several together
            let mut v = vec![];
            for w in who {
                let i = match self.stock(Some(*w), &q.kind, &d)? {
                    Some(i) => i,
                    None if ask => return open(format!("how many {} {} has was not said", show(&q.kind, true), self.call(*w))),
                    None => self.start(Some(*w), &q.kind, &d),
                };
                v.push(self.level(i, t.first))
            }
            let split = ask && who.iter().all(|w| self.stock(Some(*w), &q.kind, &d).is_ok_and(|i| i.is_some_and(|i| self.w.split.contains(&i))));
            if !t.joint && !split { return no("whether each has that or all together is open") }
            let s = self.sum(&v)?;
            if ask { let k = if q.kind.noun.is_empty() || q.kind.noun == "money" { "how much money".into() } else { format!("how many {}", show(&q.kind, true)) }; self.w.note(format!("the question: {k} {} have together", self.calls(who))) } else { self.w.note(format!("{}: {} together", self.calls(who), self.much(&q.v, &q.kind))) }
            if !ask { self.w.kind = Some(q.kind.clone()) }
            return self.equal(&s, &q.v);
        }
        let one = who.first().copied();
        // "How many cups are in the kitchen": the question is about the kitchen
        if let (true, true, Some(w)) = (ask, self.subject.is_empty(), one) { self.subject = vec![w] }
        let mut line = self.stock(one, &q.kind, &d)?;
        // "How many litres of the drink are there", after syrup and water were mixed
        if let (None, true, [a, b], true) = (line, ask && !t.left && !t.first, self.w.blend.clone().as_slice(), ["mix", "mixture", "drink", "juice", "paint", "liquid", "drinks", "squash", "cocktail", "solution", "dough", "punch"].contains(&q.kind.noun.as_str())) {
            if a.dims != d || self.w.ratio.iter().any(|r| r.0.noun == q.kind.noun) { return no("how much there is of the mixture was not understood") }
            let s = self.sum(&[a.clone(), b.clone()])?;
            self.w.note("the question: all that was mixed".into());
            return self.equal(&q.v, &s);
        }
        // "A ribbon is 2 m long. Zoe cuts off 45 cm. How many centimetres of ribbon are left?"
        if let (None, true, true) = (line, ask && t.left, d == dim("len")) {
            if let [i] = self.lengths().as_slice() {
                let Key::Attr { of, .. } = self.w.lines[*i].key else { return no("what is left of what?") };
                if self.w.lines[*i].fell && (q.kind.noun.is_empty() || self.w.ents[of].noun == q.kind.noun) && one.is_none() && t.dur.is_none() { let v = self.level(*i, false); self.w.note(format!("the question: {}", self.line_name(*i))); return self.equal(&q.v, &v) }
            }
        }
        // "8 guests sit at each table. How many tables are there?"
        if let (None, true, true, true) = (line, ask && !t.left && !t.first && t.plain(), d.is_empty(), self.w.packs.is_empty() && self.w.flows.is_empty() && !q.kind.noun.is_empty() && self.stocks(None, &q.kind, None).is_empty()) {
            let r: Vec<Rate> = self.w.rates.iter().filter(|r| r.per == q.kind && !r.of.noun.is_empty()).cloned().collect();
            if let [r] = r.as_slice() {
                let all = self.stocks(None, &r.of, Some(&r.val.dims));
                if let ([i], false) = (all.as_slice(), r.room) { if !matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].person || self.w.ents[*h].noun == r.per.noun) {
                    let v = self.boxes(&q.kind, None, false)?;
                    self.w.note(format!("the question: how many {} that makes", show(&q.kind, true)));
                    return self.equal(&q.v, &v);
                } }
            }
        }
        // Water in a tank of which only its size was told
        if let (None, true, Some(w), true) = (line, ask, one, self.b.flag(&q.kind.noun, "mass") && !d.is_empty()) { line = self.stocks(Some(&[w]), &Kind::default(), Some(&d)).into_iter().find(|i| matches!(&self.w.lines[*i].key, Key::Stock { kind, .. } if kind.noun.is_empty())) }
        // "They sit in groups of 4. How many groups are there?"
        if let (None, true, Some(p)) = (line, ask && !t.left && !t.first, self.w.packs.iter().find(|p| self.covers(&q.kind, &p.into) && d.is_empty() && !p.count_known).cloned()) {
            self.w.note(format!("the question: the number of {}", show(&q.kind, true)));
            return self.equal(&q.v, &p.count);
        }
        // "There were 32 eggs in the kitchen. Now there are only 19": the same eggs
        if line.is_none() && !ask && one.is_none() && (t.now || t.left || t.then || self.c.advs.iter().any(|a| a == "only")) {
            let all = self.stocks(None, &q.kind, Some(&d));
            if let [i] = all.as_slice() { if matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), kind } if *kind == q.kind && !self.w.ents[*h].person) { line = Some(*i) } }
        }
        if line.is_none() && ask {
            if let Some(v) = self.derived(one, &q.kind, &d)? { self.w.note(format!("the question: how many {} there are", show(&q.kind, true))); return self.equal(&q.v, &v) }
            // Nobody named: the stock that is there. A place named only in the question: the same
            let all = self.stocks(None, &q.kind, Some(&d));
            let named = one.is_some_and(|w| self.w.ents[w].person || self.w.ents[w].many);
            let place = one.map_or(String::new(), |w| self.w.ents[w].noun.clone());
            let placed = all.iter().any(|i| matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), .. } if !self.w.ents[*h].person) && !self.w.lines[*i].tags.contains(&place));
            if !named && !(one.is_some() && placed) {
                // Of a stock nobody told anything of, nothing can be said
                let told: Vec<usize> = all.iter().copied().filter(|i| self.w.lines[*i].told.contains(&true)).collect();
                let all = if t.left && !told.is_empty() { told } else { all };
                line = match all.as_slice() { [] => None, [i] => Some(*i), _ => {
                    // Red and blue ones on the same table are all counted; those of two owners can be meant one by one
                    let owner = |i: &usize| match &self.w.lines[*i].key { Key::Stock { who, .. } => *who, _ => None };
                    let k = if (t.left || t.first) && all.iter().any(|i| owner(i) != owner(&all[0])) && all.iter().any(|i| owner(i).is_none_or(|o| self.w.ents[o].person)) && !all.iter().all(|i| self.w.split.contains(i)) { self.pick(all.len() + 1) } else { 0 };
                    Some(if k > 0 { all[k - 1] } else { self.sum_all(&all, &q.kind)? })
                } };
            }
            if line.is_none() && one.is_none_or(|w| !self.w.ents[w].person) {
                // "Four ninths of them are pears. How many pears are there?"
                let v: Vec<Val> = self.w.parts.iter().filter(|p| p.what == show(&q.kind, false)).map(|p| p.val.clone()).collect();
                if let [v] = v.as_slice() { self.w.note(format!("the question: the part that is \"{}\"", show(&q.kind, false))); return self.equal(&q.v, v) }
                // "16 of the pupils are girls. How many boys are there?"
                if let Some(other) = self.b.fact(&q.kind.noun, "pair").filter(|_| q.kind.marks.is_empty()) {
                    let v: Vec<Part> = self.w.parts.iter().filter(|p| p.what == *other || p.what == many_of(&other)).cloned().collect();
                    if let ([p], 1) = (v.as_slice(), self.w.parts.len()) {
                        let x = self.plus(&p.all, &p.val, -1)?;
                        self.w.note(format!("the question: all {} but the {}", show(&p.set, true), many_of(&other)));
                        return self.assume(&q.v, &x, &format!("Whoever is no {other} here is a {}.", q.kind.noun));
                    }
                }
            }
            if line.is_none() { return open(format!("how many {} {} was not said", show(&q.kind, true), one.map_or("there are".into(), |w| format!("{} has", self.call(w))))) }
        }
        // Who breaks 4 of 9 pencils has 9, or 5 that can still be used; and an empty bottle is a bottle
        let spoilt = |f: &Flow| f.verb == "break" || f.verb == "drink" && f.slots.iter().any(|s| s.0 == "goods" && s.1.dims.is_empty() && ["bottle", "can", "glass", "cup", "carton"].contains(&s.2.noun.as_str()));
        if ask && !t.left && (!t.now && one.is_some_and(|w| self.w.ents[w].person) || self.w.flows.iter().any(|f| f.verb == "drink")) && self.w.flows.iter().any(|f| !f.habit && spoilt(f) && f.slots.iter().any(|s| s.0 == "goods" && (self.covers(&q.kind, &s.2) || self.covers(&s.2, &q.kind)))) { return open("whether the broken or empty ones are counted was not said") }
        // "24 apples on the tree. Papa eats 8 apples. How many are on the tree?": from where his came was not said
        let elsewhere = |f: &Flow| f.verb == "eat" && f.who.iter().any(|w| self.w.ents[*w].person);
        if ask && !t.left && !t.now && one.is_some_and(|w| ["tree", "bush"].contains(&self.w.ents[w].noun.as_str())) && self.w.flows.iter().any(|f| !f.habit && elsewhere(f) && f.slots.iter().any(|s| s.0 == "goods" && s.2 == q.kind)) { return open("whether what was eaten came from these was not said") }
        if let (true, Some(i), Some(w), false) = (ask, line, one, t.left || t.first) { if self.w.guests.contains(&i) && self.w.ents[w].person { return open("whether the others took from these was not said") } }
        let Some(i) = line else {
            let i = self.start(one, &q.kind, &d);
            self.w.lines[i].tags = t.tags.clone();
            self.w.lines[i].stands = t.now || t.left;
            self.w.lines[i].at = t.tags.iter().map(|x| (0, x.clone())).collect();
            self.w.lines[i].clock = self.w.clock;
            let v = self.level(i, false);
            self.w.lines[i].told[0] = true;
            self.w.last = Some((v.clone(), q.kind.clone(), String::new()));
            self.w.note(format!("{}: {}", self.line_name(i), self.number(&q.v)));
            self.w.kind = Some(q.kind.clone());
            return self.equal(&v, &q.v);
        };
        // "Twice as many hens as ducks. He has 48 birds": the birds are not the ducks alone
        if let (false, false, Key::Stock { kind, .. }) = (ask, self.w.lines[i].changed || self.w.lines[i].told.contains(&true), &self.w.lines[i].key) { if *kind != q.kind && kind.noun != q.kind.noun && self.w.lines.iter().enumerate().any(|(j, l)| j != i && matches!(&l.key, Key::Stock { who, .. } if *who == one)) { return no(format!("whether the {} are the only {} is open", show(kind, true), show(&q.kind, true))) } }
        if !ask { self.w.last = Some((q.v.clone(), q.kind.clone(), String::new())) }
        let past = self.c.tense == Tense::Past;
        let x = &self.w.lines[i];
        let last_told = *x.told.last().unwrap_or(&false);
        let (changed, before, moves) = (x.changed, x.past, x.lv.len());
        let name = self.line_name(i);
        if ask {
            if !t.first { self.savings(i)? }
            if t.left { self.earnings(i)? }
            // "He sells half of the animals. How many cows does he have?"
            if self.w.lines[i].blur && !t.first { return open(format!("how many {} were among them was not said", show(&q.kind, true))) }
            if t.first && self.w.lines[i].mixed { return open("whether that happened before or after the amount that was told is open") }
            if t.first && !self.w.origin.is_empty() { return open("how many there were before that was not said") }
            if t.first { let v = self.level(i, true); self.w.note(format!("the question: {name} at first")); return self.equal(&v, &q.v) }
            let going = t.dur.is_some();
            for (x, by, event) in self.w.doubts.clone() {
                let whole = self.c.objs.iter().chain(&self.c.subj).any(|n| n.marks.iter().any(|m| m == "whole" || m == "intact"));
                match event.as_str() {
                    "wield" if t.left => self.assume(&x, &by, "What was used is gone.")?,
                    "hatch" if t.left => self.assume(&x, &by, "An egg that has hatched is no egg any more.")?,
                    "drop" if t.left && self.b.is_a(&q.kind.noun, "breaks") => self.assume(&x, &by, "What was dropped is broken and does not count.")?,
                    "drop" if whole => self.assume(&x, &by, "What was dropped is broken.")?,
                    "douse" if self.c.verb == "burn" => self.assume(&x, &by, "What was blown out does not burn.")?,
                    _ => {}
                }
            }
            if t.left && !(changed && self.w.lines[i].fell) && !going { return no("nothing was taken away, so \"left\" has no meaning here") }
            if self.w.shift.is_some() { return no("which moment is asked was not understood") }
            let (later, sooner) = (self.w.lines[i].later, self.w.lines[i].sooner);
            if later > 0 || t.gone || t.ahead {
                if going { return no("which moment is asked was not understood") }
                let v = self.level_at(i, t)?;
                self.w.note(format!("the question: {name}{}", if t.gone { " then" } else if self.c.tense == Tense::Will || t.ahead { " after that" } else { " now" }));
                return self.equal(&q.v, &v);
            }
            if sooner > 0 && t.tags.iter().any(|x| self.b.flag(x, "when") || self.says(x, "when") || x.parse::<i64>().is_ok()) { return no("which moment is asked was not understood") }
            let when = self.moment(i, t)?;
            // "How many did he have?" can be before or after what happened
            let early = past && moves > 1 && !t.now && !t.left;
            let first = if let Some(f) = when { f } else { early } && if when.is_some() { true } else if !before || self.w.told_now { true } else { self.pick(2) == 1 };
            let mut v = self.level(i, first);
            if !first { v = self.habits(i, v, t)? }
            self.w.note(format!("the question: {name}{}", if first { " at first" } else if changed { " at the end" } else { "" }));
            return self.equal(&q.v, &v);
        }
        if t.dur.is_some() || self.w.shift.is_some() { return no("a time has no place here") }
        self.w.kind = Some(q.kind.clone());
        if self.w.lines[i].later > 0 { return no("whether this holds before or after what is to come is open") }
        // "Kim gives Tom 4 pens. She has 9 pens": before that or after it?
        let marked = t.first || t.then || t.now || t.left;
        if changed && !marked && !self.w.lines[i].told.contains(&true) && (self.w.lines[i].past == past) && self.pick(2) == 1 {
            let v = self.level(i, true);
            self.w.note(format!("{name} before that: {}", self.number(&q.v)));
            self.w.lines[i].told[0] = true;
            return self.equal(&v, &q.v);
        }
        // "Every child gets 3 balloons. There are 14 children": nobody came or went
        if t.first || !changed && moves == 1 && self.w.lines[i].told == [false] && !t.then && !t.now && !t.left || past && !before && !t.then && !t.now && !t.left && changed {
            let v = self.level(i, true);
            self.w.note(format!("{name} at first: {}", self.number(&q.v)));
            self.w.lines[i].told[0] = true;
            return self.equal(&v, &q.v);
        }
        self.w.told_now |= !past && before;
        self.w.lines[i].past = past;
        self.w.lines[i].stands = t.now || t.left;
        self.w.note(format!("{name} then: {}", self.number(&q.v)));
        if last_told && (before != past || t.now || t.then || t.left) {
            // Something happened in between that was not told
            let l = &mut self.w.lines[i];
            l.lv.push(q.v);
            l.told.push(true);
            return Ok(());
        }
        let v = self.level(i, false);
        *self.w.lines[i].told.last_mut().unwrap() = true;
        self.equal(&v, &q.v)
    }
    /// "on a table that is 2 metres long"
    pub(super) fn place_rel(&mut self, p: &Np) -> R<()> {
        if p.rel.is_empty() { return Ok(()) }
        let s = self.subject.clone();
        self.who(Some(p))?;
        self.subject = s;
        Ok(())
    }
    /// "at midday", "on Monday": is it the beginning (true) or the end that is asked?
    fn moment(&self, i: usize, t: &When) -> R<Option<bool>> {
        let l = &self.w.lines[i];
        let whens: Vec<&String> = t.tags.iter().filter(|x| self.b.flag(x, "when") || self.says(x, "when")).collect();
        let now: Option<i64> = t.tags.iter().find_map(|x| x.parse().ok());
        if whens.is_empty() && now.is_none() || l.lv.len() < 2 { return Ok(None) }
        if let Some(m) = now {
            let last = self.w.flows.iter().filter_map(|f| f.clock).max().or(l.clock);
            if l.clock == Some(m) { return Ok(Some(true)) }
            return if last.is_some_and(|x| x <= m) { Ok(Some(false)) } else { no("which moment is asked was not understood") };
        }
        self.heeded.set(true);
        let end = self.w.flows.last().is_some_and(|f| whens.iter().all(|x| f.tags.contains(x)));
        let start = whens.iter().all(|x| l.tags.contains(x));
        let late = whens.iter().all(|x| self.b.flag(x, "late") || self.says(x, "late"));
        match (start, end) { (true, false) => Ok(Some(true)), (false, true) => Ok(Some(false)), (false, false) if late => Ok(Some(false)), _ => no("which moment is asked was not understood") }
    }
    fn sum_all(&mut self, all: &[usize], k: &Kind) -> R<usize> {
        let v: Vec<Val> = all.iter().map(|i| self.level(*i, false)).collect();
        let s = self.sum(&v)?;
        if all.iter().any(|i| self.w.lines[*i].later > 0) { return no("which moment is asked was not understood") }
        self.w.note(format!("{} are all together the {}", all.iter().map(|i| self.line_name(*i)).collect::<Vec<_>>().join(" and "), show(k, true)));
        let changed = all.iter().any(|i| self.w.lines[*i].changed);
        let fell = all.iter().any(|i| self.w.lines[*i].fell);
        let mut l = Line { changed, fell, ..Line::new(Key::Stock { who: None, kind: k.clone() }, vec![s], true, self.w.past) };
        if changed {
            let v: Vec<Val> = all.iter().map(|i| self.level(*i, true)).collect();
            l.lv.insert(0, self.sum(&v)?);
            l.told.insert(0, false);
        }
        self.w.lines.push(l);
        Ok(self.w.lines.len() - 1)
    }
    /// "uses 4 kg each day": what is left after some days
    fn habits(&mut self, l: usize, v: Val, t: &When) -> R<Val> {
        let Some(d) = &t.dur else { return Ok(v) };
        let Key::Stock { kind, who } = self.w.lines[l].key.clone() else { return Ok(v) };
        let mut v = v;
        let mut n = 0;
        for f in self.w.flows.clone() {
            let (Some(e), true) = (events().get(&f.event), f.habit) else { continue };
            for s in f.slots.iter().filter(|s| s.0 == "goods" && self.covers(&kind, &s.2)) {
                for (w, g, up, _, _) in &e.stocks {
                    let his = who.is_none_or(|w| f.who.first() == Some(&w) || !self.w.ents[w].person);
                    if g != "goods" || w != "who" || !his { continue }
                    // "A pack has 20 tablets. I take 3 a day": out of the pack, and not into it
                    let from = *up && !f.who.is_empty() && who.is_none_or(|w| f.who != [w]);
                    if from && f.event != "take" { return open(format!("whether that is added to the {} was not said", show(&kind, true))) }
                    let d = self.stretch(&f.who, d)?;
                    v = self.plus(&v, &s.1.mul(&d), if *up && !from { 1 } else { -1 })?;
                    n += 1
                }
            }
        }
        if n == 0 { return no("what happened in that time was not said") }
        Ok(v)
    }
}
