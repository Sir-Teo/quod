//! Who stands in which slot of a verb, and which rule reads its event.
use super::*;
use crate::grammar::*;
use crate::lex::int;
use crate::refer::*;
use crate::words::{dim, Dims, Frame};
use crate::world::*;

/// What goes on for a time of every day
const DOES: [&str; 8] = ["work", "sleep", "read", "practise", "practice", "train", "study", "play"];
impl Reader<'_> {
    pub(super) fn verb(&mut self, f: &Frame, pps: &mut Vec<Pp>, t: &mut When) -> R<()> {
        let c = self.c;
        // A machine that stands still for an hour makes nothing in that hour
        if self.b.sense(&c.verb, "halt").is_some() && (t.dur.is_some() || c.objs.iter().chain(pps.iter().map(|p| &p.np)).any(number_in)) && self.w.flows.iter().any(|f| f.habit) { return no("how the time without work counts was not understood") }
        if let [o] = c.objs.as_slice() { if o.and.len() > 1 {
            let s = c.subj.clone();
            if !c.passive { let n = pps.len(); self.who(s.as_ref())?; if self.rows(o, pps, t)? { return Ok(()) } if pps.len() < n { self.subject.clear() } }
        } }
        // "a magazine for 2.40 euros and a drink for 1.25 euros": one after the other
        if let Some((i, o)) = c.objs.iter().enumerate().find(|(_, o)| o.and.len() > 1).filter(|_| (f.event == "go" || crate::events::events().contains_key(&f.event)) && !["share", "pack", "need", "pay", "cost", "part", "note", "hold", "cut"].contains(&f.event.as_str())) {
            let all = o.and.clone();
            let mut all = all;
            if f.event == "buy" || f.event == "sell" {
                // "3 mugs and a plate for 4 euros each": every mug and the plate; behind "2 plates" it can be meant for these alone
                let n = all.len() - 1;
                let price = |p: &Pp| matches!(&p.np.amt, Amt::Unit(_, u) if u.dims == dim("money")) && (p.prep == "for" || p.prep == "at");
                let i = all[n].post.iter().position(price);
                let one = i.map(|i| all[n].post.remove(i)).or_else(|| pps.iter().position(price).map(|i| pps.remove(i)));
                if let Some(mut p) = one {
                    let each = p.np.per == Per::Each || t.each;
                    let own = all[..n].iter().any(|x| x.post.iter().any(price));
                    if own { all[n].post.push(p) }
                    else if each {
                        if all[n].det != "a" && all[n].amt != Amt::Num(int(1)) { return no("whether this price is for each of them is open") }
                        t.each = false;
                        p.np.per = Per::Each;
                        for x in &mut all { x.post.push(p.clone()) }
                    } else { return no("whether this price is for all of them is open") }
                }
            }
            if c.wh != Wh::No || t.each || pps.iter().any(|p| number_in(&p.np)) { return no("whether that is for each of them is open") }
            let row = all.iter().all(|x| x.noun == all[0].noun && x.marks == all[0].marks);
            for (k, x) in all.into_iter().enumerate() {
                let mut objs = c.objs.clone();
                objs[i] = x;
                let one = Clause { objs, ..c.clone() };
                let mut p = pps.clone();
                let mut t2 = When { first: t.first, now: t.now, then: t.then, clock: if k == 0 { t.clock.clone() } else { vec![] }, tags: t.tags.iter().cloned().chain(row.then(|| "row".to_string())).collect(), dur: t.dur.clone(), per: t.per.clone(), ..When::default() };
                self.with(&one, |r| r.verb(f, &mut p, &mut t2))?;
            }
            pps.clear();
            return Ok(());
        }
        // "He does not eat 6 nuts"
        if c.not && f.event != "part" { return no("what \"not\" changes here was not understood") }
        // "3 are taken", "2 are broken" say how they are, and nothing happens
        if c.passive && c.tense == Tense::Now && !c.perfect && c.wh == Wh::No && f.event != "part" && c.advs.iter().all(|a| !self.says(a, "way")) && !pps.iter().any(|p| ["by", "from", "out"].contains(&p.prep.as_str())) && self.b.senses.iter().any(|s| s.class == "adj" && s.has("state") && self.b.verb(&s.word).iter().any(|(k, x)| *x == crate::words::Form::Done && c.senses.contains(k))) { return no(format!("\"{}\" says here how they are", c.verb)) }
        if c.advs.iter().any(|a| self.says(a, "back")) && ["pay", "tender", "spend", "buy", "sell"].contains(&f.event.as_str()) { return no("what \"back\" changes was not understood") }
        if t.yearly && f.event != "change" { return no("what happens every year was not understood") }
        // Who stands where; in the passive the subject is what the verb is done to
        let mut subj = c.subj.clone();
        let mut objs = c.objs.clone();
        if c.passive {
            if let Some(s) = subj.take() { if !(c.wh == Wh::Amount && objs.len() == 1 && f.slots.iter().any(|s| s.1.contains("iobj"))) && !objs.is_empty() { objs.push(s) } else { objs.insert(0, s) } }
            if let Some(i) = pps.iter().position(|p| p.prep == "by" && p.np.amt == Amt::No && p.np.det != "each") { subj = Some(pps.remove(i).np) }
        }
        // "The caretaker brought in 3 chairs": who did it changes nothing
        if ["bring in", "carry in"].contains(&c.verb.as_str()) && f.event == "arrive" && !c.passive && c.wh == Wh::No { let s = subj.take(); if s.as_ref().is_some_and(number_in) { return no("who brings this was not understood") } self.who(s.as_ref())?; self.subject.clear() }
        if f.event == "owe" { return self.owes(subj, objs, pps, t) }
        // "He pays back 18 dollars", when his debt was told
        if self.w.debt.is_some() && (c.verb == "pay" && c.advs.iter().any(|a| self.says(a, "back")) || c.verb == "pay back") { return self.repays(subj, objs, pps, t) }
        // "She was left with 8"
        if c.passive && c.verb == "leave" { if let (Some(o), true) = (Self::take(pps, "with"), objs.len() == 1) { t.now = true; return self.have(objs.pop(), vec![o], pps, t) } }
        // "The bus left the station with 32 passengers": so many are in it
        if let (true, Wh::No, true, Some(s), Some(i)) = (["leave", "start", "set off", "depart"].contains(&c.verb.as_str()) && !c.passive && !c.not && c.modal.is_empty(), c.wh, t.plain() && !t.left && !t.first && objs.iter().all(|o| !number_in(o) && !self.b.person(&o.noun)), &subj, pps.iter().position(|p| p.prep == "with" && matches!(p.np.amt, Amt::Num(_)) && !p.np.noun.is_empty())) { if self.b.is_a(&s.noun, "vehicle") && s.amt == Amt::No && s.pron.is_empty() {
            let g = pps.remove(i).np;
            if self.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].noun == s.noun)) { return no("whether these were there already is open") }
            return self.have(subj, vec![g], pps, t);
        } }
        // "Nils works from 9:30 to 16:45. How long does he work?"
        if DOES.contains(&c.verb.as_str()) && f.event != "last" && objs.is_empty() && (matches!(t.clock.as_slice(), [(p, ..), (q, ..)] if p == "from" && ["to", "until", "till"].contains(&q.as_str())) || c.wh != Wh::No && c.adj.as_ref().is_some_and(|a| a.word == "long" && a.deg == Deg::Plain) && self.w.spans.len() == 1 && self.w.spans[0].noun.is_empty() && self.w.flows.is_empty() && self.w.lines.is_empty()) { if c.wh != Wh::No && (!t.plain() || !t.tags.is_empty() || self.w.duty.is_some()) || t.per.is_some() || !c.modal.is_empty() { return no("how long this goes on was not understood") } return self.lasts_verb(subj, None, pps, t) }
        // "every 12 minutes" stands where an object stands
        objs.retain(|o| match (&o.amt, o.det.as_str()) { (Amt::Unit(x, u), "every") if u.dims == dim("time") => { self.w.heard.push(x.clone()); t.per = Some(x * &u.size); false } _ => true });
        if objs.len() == 2 && asks(&objs[0]) { objs.swap(0, 1) }
        // "3 shirts at 5 euros each": the price belongs to the event
        // "It took 3 eggs" is a need, "she took 3 eggs" is none
        if c.verb == "take" && f.event == "need" && subj.as_ref().is_some_and(|s| !s.name.is_empty() || !s.and.is_empty() || !s.pron.is_empty() && s.pron != "it" || self.b.person(&s.noun)) { return no("what is taken here was not understood") }
        // "5 km on each of 4 days": a number behind the amount that no slot takes
        if ["go", "do", "need", "last", "weigh", "cost"].contains(&f.event.as_str()) && objs.iter().any(|o| o.post.iter().any(|p| p.prep != "with" && number_in(&p.np))) { return no("what stands behind the amount was not understood") }
        // "How much change does she get"
        if objs.iter().any(|o| asks(o) && self.b.flag(&o.noun, "change")) && ["get", "receive", "get back"].contains(&c.verb.as_str()) { self.who(subj.as_ref())?; if objs.len() > 1 { return no("the change was not understood") } return self.change_asked(pps, t) }
        // "got 18 out of 20 words right"
        if let Some(o) = objs.last().filter(|o| !o.state.is_empty()) {
            let (mut o, what) = (o.clone(), o.state.clone());
            o.state = String::new();
            if !t.plain() || t.joint || c.not || !c.modal.is_empty() { return no("how many of them are so was not understood") }
            self.who(subj.as_ref())?;
            self.silent(pps, t)?;
            return self.part(&o, what, false, None);
        }
        // "It takes Robin 12 minutes to wash one window"
        if let (true, true, true, Some(i)) = (c.verb == "take" && f.event == "last", c.to.is_some(), subj.as_ref().is_some_and(|s| s.pron == "it"), if objs.len() == 1 { Some(0) } else { objs.iter().position(|o| !matches!(&o.amt, Amt::Unit(_, u) | Amt::AskUnit(u) if u.dims == dim("time")) && !(o.amt == Amt::Ask && o.noun == "time")) }) {
            let ask = c.adj.as_ref().is_some_and(|a| a.word == "long" && a.deg == Deg::Plain && a.by == Amt::Ask);
            let who = objs.remove(i);
            let g = match objs.pop() { Some(g) if !ask => Some(g), None if ask => Some(Np { amt: Amt::Ask, noun: "time".into(), known: true, ..Np::default() }), _ => None };
            if let (Some(g), true) = (g, objs.is_empty() && !matches!(&who.amt, Amt::Unit(..) | Amt::AskUnit(_))) { return self.time_needed(Some(who), g, pps, t) }
            return no("how long this takes was not understood");
        }
        let trades = f.event == "buy" || f.event == "sell";
        let coin = |n: &Np| matches!(&n.amt, Amt::Unit(_, u) | Amt::AskUnit(u) if u.dims == dim("money")) && n.noun.is_empty();
        let coin2 = |n: &Np| coin(n) || matches!(n.amt, Amt::Num(_)) && n.noun.is_empty() && n.of.is_none();
        // "How many hours does she sleep in 5 days?"
        if let (Wh::Amount, true, Some((w, long, every)), [o], Some(d)) = (c.wh, DOES.contains(&c.verb.as_str()), self.w.duty.clone(), objs.as_slice(), t.dur.clone()) { if let (Amt::AskUnit(u), 0, Per::No) = (&o.amt, o.more, &o.per) { if u.dims == dim("time") && o.noun.is_empty() && self.w.flows.is_empty() {
            if self.who(subj.as_ref())? != w || self.w.dutied != c.verb || c.not || !c.modal.is_empty() || t.per.is_some() || !t.clock.is_empty() || t.each || t.left || t.first || c.adj.is_some() { return no("how long this goes on in all was not understood") }
            let Some(x) = d.p.constant() else { return no("how long this goes on in all was not understood") };
            let times = &x / &every;
            // A week of work has five days or seven; of sleep it has seven
            if !times.is_int() || times >= int(7) && !self.w.daily && c.verb != "sleep" { return open("how many days this goes on was not said") }
            self.silent(pps, t)?;
            let (a, b) = (self.told_var("the time of one day", &Val::of(long, dim("time")))?, self.told_var("how many days", &Val::num(times))?);
            self.w.note(format!("the question: how long \"{}\" goes on in {}", c.verb, self.number(&d)));
            self.ask(a.mul(&b), Some(u.clone()), Form::Number, "");
            return Ok(());
        } } }
        // "He worked 32 hours"
        if t.dur.is_none() && c.wh == Wh::No && DOES.contains(&c.verb.as_str()) && !t.first && !t.left { if let [Np { amt: Amt::Unit(x, u), per, noun, more: 0, of: None, .. }] = objs.as_slice() { if u.dims == dim("time") && noun.is_empty() {
            let every = match (self.per_unit(per)?, t.per.clone()) { (Some((p, d)), None) if d == dim("time") => Some(p), (None, Some(p)) => Some(p), _ => None };
            if let Some(p) = every {
                let (long, x) = (x * &u.size, x.clone());
                let w = self.who(subj.as_ref())?;
                if c.not || !c.modal.is_empty() || t.joint || t.each || !t.clock.is_empty() || self.w.duty.is_some() || long >= p || w.len() != 1 { return no("how long somebody works was not understood") }
                self.silent(pps, t)?;
                self.w.heard.push(x);
                self.w.note(format!("{}: {} of \"{}\" in {}", self.calls(&w), self.number(&Val::of(long.clone(), dim("time"))), c.verb, crate::say::amount(&p, &dim("time"), None, "")));
                self.w.daily = c.advs.iter().any(|a| a.contains("every") || a.contains("each") || a == "daily");
                self.w.dutied = c.verb.clone();
                self.w.duty = Some((w, long, p));
                return Ok(());
            }
        } } }
        // "She reads for 2 hours every day": the time in which her work of a day goes on
        if let (Some(p), Some(d), true) = (t.per.clone(), t.dur.as_ref().and_then(|d| d.p.constant()), c.wh == Wh::No && objs.is_empty() && c.adj.is_none() && f.event != "last") {
            let w = self.who(subj.as_ref())?;
            if c.not || !c.modal.is_empty() || t.joint || t.each || !t.clock.is_empty() || self.w.duty.is_some() || d >= p || w.len() != 1 { return no("how long somebody does this was not understood") }
            self.silent(pps, t)?;
            self.w.note(format!("{}: {} in {}", self.calls(&w), self.number(&Val::of(d.clone(), dim("time"))), crate::say::amount(&p, &dim("time"), None, "")));
            self.w.daily = c.advs.iter().any(|a| a.contains("every") || a.contains("each") || a == "daily");
            self.w.dutied = c.verb.clone();
            self.w.duty = Some((w, d, p));
            return Ok(());
        }
        if t.dur.is_none() && t.per.is_none() && objs.len() == 1 && c.wh == Wh::No && ["work", "sleep", "rest"].contains(&c.verb.as_str()) && f.event != "last" { if let Some(i) = objs.iter().position(|o| matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("time")) && o.noun.is_empty() && o.of.is_none() && o.more == 0 && o.per == Per::No) {
            if let Amt::Unit(x, u) = objs.remove(i).amt { let v = Val::of(&x * &u.size, u.dims); self.w.heard.push(x); self.w.told.push(v.clone()); t.dur = Some(v) }
        } }
        if trades {
            for o in &mut objs {
                let (money, keep) = std::mem::take(&mut o.post).into_iter().partition(|p: &Pp| coin2(&p.np) && (p.prep == "for" || p.prep == "at"));
                o.post = keep;
                pps.extend(money);
            }
        }
        // "sells each bag for 2 euros": all bags, and the price is for one
        let mut every = false;
        if let (true, [o]) = (trades && c.wh == Wh::No, objs.as_mut_slice()) { if o.det == "each" && o.amt == Amt::No && !o.noun.is_empty() && o.of.is_none() { o.det = "the".into(); o.many = true; every = true } }
        let with = f.event == "share" && pps.iter().any(|p| p.prep == "with");
        let mut slots: Slots = vec![];
        let (mut oo, mut io) = (None, None);
        // "What will the flat cost us"
        if f.event == "cost" && objs.len() == 2 { if let Some(i) = objs.iter().position(|o| ["i", "me", "us", "him", "her", "them", "you"].contains(&o.pron.as_str())) { let o = objs.remove(i); self.who(Some(&o))?; } }
        if objs.len() == 2 { oo = objs.pop(); io = objs.pop() } else if objs.len() == 1 { oo = objs.pop() } else if !objs.is_empty() { return no("too many things for one verb") }
        for (name, from) in &f.slots {
            for x in from.split('/') {
                let got = match x {
                    "subj" => subj.take(),
                    "obj" => oo.take(),
                    "iobj" => io.take(),
                    p => {
                        let star = p.ends_with('*');
                        let i = pps.iter().position(|q| {
                            if q.prep != p.trim_end_matches('*') { return false }
                            if !trades || q.prep != "for" && q.prep != "at" { return true }
                            // A price for one is said with "each", "a kilo" or "at"; "for 8 euros" is the price of all
                            if !coin2(&q.np) { return name == "from" && q.np.amt == Amt::No }
                            star == (q.np.per != Per::No || t.each || every || q.prep == "at") && name != "from"
                        });
                        i.map(|i| pps.remove(i).np)
                    }
                };
                if let Some(n) = got { slots.push((name.trim_end_matches('!').into(), n)); break }
            }
        }
        // "started the year with 27 pupils"
        if oo.as_ref().is_some_and(|o| self.b.flag(&o.noun, "when") && o.amt == Amt::No && o.det != "a") {
            if oo.as_ref().is_some_and(|o| o.det == "each") { return no("how often this happens was not understood") }
            t.tags.push(oo.take().unwrap().noun) }
        if f.event == "part" { oo = None }
        // "How much profit does she make"
        if let Some((_, g)) = slots.iter().find(|s| s.0 == "goods" && asks(&s.1) && self.b.flag(&s.1.noun, "profit")) { let g = g.clone(); self.who(slots.iter().find(|s| s.0 == "who").map(|s| &s.1))?; return self.profit(&g, pps, t) }
        if subj.is_some() || oo.is_some() || io.is_some() { return no(format!("\"{}\" with these words was not understood", c.verb)) }
        for (name, _) in f.slots.iter().filter(|s| s.0.ends_with('!')) { if !slots.iter().any(|s| s.0 == name.trim_end_matches('!')) { return no(format!("\"{}\" with these words was not understood", c.verb)) } }
        let get = |s: &str| slots.iter().find(|x| x.0 == s).map(|x| x.1.clone());
        let said = |s: &str| f.slots.iter().find(|x| x.0 == s).map(|x| x.1.clone());
        if ["weigh", "hold", "need", "cost", "part", "place", "stay"].contains(&f.event.as_str()) && c.advs.iter().any(|a| self.says(a, "way")) { return no(format!("what \"{}\" changes was not understood", c.verb)) }
        // "How long does she need for 20 rows"
        if f.event == "need" && get("goods").is_none() && c.adj.as_ref().is_some_and(|a| a.word == "long" && a.deg == Deg::Plain && a.by == Amt::Ask) { return self.time_needed(get("who"), Np { amt: Amt::Ask, noun: "time".into(), known: true, ..Np::default() }, pps, t) }
        // "23 seats stay empty"
        if let (Some(a), "stay" | "remain", None, true) = (&c.adj, c.verb.as_str(), get("place"), get("goods").is_some() && a_state(self, c)) { let a = a.clone(); return self.sized(&a, pps, t) }
        if c.adj.is_some() && !["go", "last"].contains(&f.event.as_str()) { return no("how large that is was not understood here") }
        if c.to.is_some() && !["need", "last"].contains(&f.event.as_str()) { return no("what the part with \"to\" says was not understood") }
        if c.wh == Wh::When && !["start", "end"].contains(&f.event.as_str()) { return no("when this happens was not understood") }
        if c.wh == Wh::Which { return no("which one is asked was not understood") }
        // "works 6 hours every day": the day is nothing that is made
        if f.event == "do" && get("goods").is_some_and(|g| matches!(&g.amt, Amt::Unit(_, u) if u.dims == dim("time")) || self.b.flag(&g.noun, "when")) { return no("what is done here was not said") }
        if ["part", "note"].contains(&f.event.as_str()) && self.in_groups(get("who").as_ref(), pps, t)? { return Ok(()) }
        // What the word does to those that are there already is open
        if let (Wh::No, Some(g), false) = (c.wh, get("goods").filter(|g| matches!(g.amt, Amt::Num(_)) && (!g.noun.is_empty() || (g.more != 0 || ["collect", "find", "gather", "pick up"].contains(&c.verb.as_str())) && self.w.kind.is_some()) && g.of.is_none()), f.event == "pack") {
            let k = if g.noun.is_empty() { self.w.kind.clone().unwrap_or_default() } else { self.kind(&Np { amt: Amt::No, more: 0, ..g.clone() })? };
            let there: Vec<bool> = self.stocks(None, &k, None).into_iter().filter(|i| self.w.lines[*i].told.contains(&true)).map(|i| matches!(&self.w.lines[i].key, Key::Stock { who: Some(h), .. } if self.w.ents[*h].person)).collect();
            let from = |p: &Pp| (p.prep == "from" && !p.np.noun.is_empty() || ["under", "behind", "in"].contains(&p.prep.as_str()) && p.np.own.is_some()) && p.np.name.is_empty() && !self.b.person(&p.np.noun);
            let place = c.pps.iter().chain(c.objs.iter().flat_map(|o| &o.post)).any(from);
            let open = match c.verb.as_str() {
                "cook" | "fry" | "boil" | "roast" => !there.is_empty(),
                "count" => !there.is_empty() && g.more != 0,
                "plant" => there.contains(&true) && !["tree", "bush", "shrub"].contains(&k.noun.as_str()),
                "collect" | "find" | "gather" | "pick up" => there.contains(&true) && place,
                _ => false,
            };
            // Tom has 13 fish and "gives his 4 fish to Ann": then he had 4 and not 13
            if let (Some(_), Amt::Num(n), true) = (&g.own, &g.amt, g.more == 0 && !g.noun.is_empty()) {
                let mut all = self.stocks(None, &k, None).into_iter().filter(|i| self.w.lines[*i].told[0] && matches!(&self.w.lines[*i].key, Key::Stock { who: Some(h), kind } if self.w.ents[*h].person && *kind == k));
                if all.any(|i| self.known(self.w.lines[i].now()).is_some_and(|x| x != *n)) { return crate::refer::open(format!("whether these are all {} or only some was not said", show(&k, true))) }
            }
            if open { return no(format!("whether \"{}\" speaks of the {} that are counted already is open", c.verb, show(&k, true))) }
        }
        match f.event.as_str() {
            // What somebody keeps is there after all that was given away
            "have" => { t.left |= c.verb == "keep" && c.wh == Wh::No; let o = get("goods").into_iter().collect(); self.have(get("who"), o, pps, t) }
            // "The class started with 27 pupils", "he ended up with 12"
            "begin" | "finally" => { if t.first || t.left { return no("when that was is open") } if f.event == "begin" { t.first = true } else { t.now = true } let o = get("goods").into_iter().collect(); self.have(get("who"), o, pps, t) }
            "stay" | "place" if get("place").as_ref().is_some_and(|p| p.det == "each" || p.det == "every" || p.amt != Amt::No) || get("place").is_none() && pps.iter().any(|p| ["in", "on", "at", "under"].contains(&p.prep.as_str()) && (p.np.det == "each" || p.np.det == "every" || matches!(p.np.amt, Amt::Num(_)) && !p.np.noun.is_empty() && self.b.fact(&p.np.noun, "when").is_none() && !self.b.flag(&p.np.noun, "when"))) => {
                // "On each bench sit 3 pigeons"
                let Some(o) = get("goods") else { return no("what is there was not said") };
                // "Two thirds of the cows are grazing. How many are grazing?": not all that are there
                if asks(&o) && self.w.parts.iter().any(|p| p.what.split(' ').next().is_some_and(|w| w == c.verb || self.b.verb(w).iter().any(|v| self.b.senses[v.0].word == c.verb))) { return no("which part is asked was not understood") }
                if !matches!(o.amt, Amt::Num(_) | Amt::Ask | Amt::Unit(..) | Amt::AskUnit(_)) || !c.modal.is_empty() || c.not || f.event == "stay" { return no("how many are there was not said") }
                let p = match get("place") { Some(p) => p, None => { let i = pps.iter().position(|p| ["in", "on", "at", "under"].contains(&p.prep.as_str()) && (p.np.det == "each" || p.np.det == "every" || matches!(p.np.amt, Amt::Num(_)))).unwrap(); pps.remove(i).np } };
                if o.and.len() > 1 {
                    if !pps.is_empty() || !o.and.iter().all(|x| matches!(x.amt, Amt::Num(_)) && x.post.is_empty()) { return no("how many are there was not said") }
                    for x in &o.and { self.in_each(Some(x), &p, pps, t)? }
                    self.w.kind = None;
                    return Ok(());
                }
                self.in_each(Some(&o), &p, pps, t)
            }
            "stay" | "place" => {
                let Some(o) = get("goods") else { return no("what is there was not said") };
                if !matches!(o.amt, Amt::Num(_) | Amt::Ask | Amt::Some | Amt::Unit(..) | Amt::AskUnit(_)) || !c.modal.is_empty() { return no("how many are there was not said") }
                t.left |= f.event == "stay";
                self.exist(get("place"), o, pps, t)
            }
            "note" if c.advs.iter().any(|a| self.says(a, "way")) => no(format!("what \"{}\" changes was not understood", c.verb)),
            "note" => {
                // Nothing here changes what is there. An amount of money that somebody goes out with is what he has
                if let Some(i) = pps.iter().position(|p| p.prep == "with" && coin(&p.np)) { let m = pps.remove(i).np; t.clock.clear(); return self.have(get("who"), vec![m], pps, t) }
                // "5 children walk": those who walk may be some of those who were counted
                if let Some(w) = get("who").filter(|w| self.b.frames_of(&c.senses, "go") && matches!(&w.amt, Amt::Num(x) if !x.is_one())) { let k = Kind { noun: w.noun.clone(), marks: vec![] }; if !w.noun.is_empty() && !self.stocks(None, &k, None).is_empty() { return open(format!("whether these {} are some of those told before was not said", crate::refer::many_of(&w.noun))) } }
                if get("who").is_some_and(|w| w.pron != "it") { self.who(get("who").as_ref())?; }
                if c.wh != Wh::No || t.joint || c.not { return no("what this says was not understood") }
                self.silent(pps, t)?;
                if t.dur.is_some() && t.per.is_some() { return no("how long this goes on in all was not understood") }
                if let Some(d) = t.dur.clone() {
                    let v = self.told_var(&format!("the time of \"{}\"", c.verb), &d)?;
                    let f = Flow { event: "note".into(), verb: c.verb.clone(), who: self.subject.clone(), slots: vec![("time".into(), v, Kind::default())], tags: t.tags.iter().filter(|x| self.b.flag(x, "when") || self.says(x, "when")).cloned().collect(), habit: false, to: vec![], clock: None };
                    self.w.flows.push(f);
                }
                self.w.note(if t.dur.is_some() { "this goes on for that time".into() } else { "nothing changes".to_string() });
                self.silent(pps, t)
            }
            "room" => self.room(get("goods"), pps, t),
            "crowd" => {
                // "Two adults and four children go to the museum"
                let Some(g) = get("goods") else { return no("who goes was not said") };
                // "A family of two adults and three children"
                let set = g.of.clone().filter(|o| self.b.flag(&g.noun, "group") && o.and.len() > 1 && matches!(g.amt, Amt::No) && g.own.is_none());
                let all = match &set { Some(o) => o.and.clone(), None if g.and.is_empty() => vec![g.clone()], None => g.and.clone() };
                if all.iter().any(|n| !matches!(n.amt, Amt::Num(_)) || n.of.is_some() || n.noun.is_empty()) || c.wh != Wh::No || !t.plain() && t.clock.is_empty() || c.not { return no("who goes was not understood") }
                // Where somebody was before, those who come are more, and that is another event
                if !pps.iter().all(|p| ["to", "on", "by", "with", "at", "for"].contains(&p.prep.as_str())) || c.advs.iter().any(|a| !self.says(a, "when") && !self.says(a, "mid")) { return no("who goes was not understood") }
                for n in &all { let k = self.kind(n)?; if self.w.lines.iter().any(|l| matches!(&l.key, Key::Stock { kind, .. } if self.covers(kind, &k) || self.covers(&k, kind))) { return no("who goes was not understood") } }
                self.silent(pps, t)?;
                if set.is_some() || all.len() > 1 { let e = self.sort(&Kind { noun: if set.is_some() { g.noun.clone() } else { "person".into() }, marks: vec![] }); self.w.ents[e].many = true; self.w.ents[e].person = true; self.bind("they", e); self.subject = vec![e] }
                for n in &all { let q = self.qty(n)?; self.there(&q)?; self.extras(n, &q)?; let s = self.much(&q.v, &q.kind); self.w.note(format!("{s} are there")) }
                Ok(())
            }
            "mix" => self.mixed(get("who"), get("goods"), get("with"), pps, t),
            "stream" => self.stream(get("goods"), get("rate"), pps, t),
            "part" => self.part_verb(get("who"), pps, t),
            "cost" => {
                let (Some(s), Some(o)) = (get("what"), get("bill")) else { return no("what has this price was not said") };
                self.priced(Some(s), &o, pps, t)
            }
            "weigh" => {
                let Some(o) = get("amount") else { return no("the weight was not said") };
                // "weighs three times as much", "weighs 3 kg more"
                if let (true, Some(_)) = (matches!(o.amt, Amt::Times(_)) || o.more != 0 && (asks(&o) || matches!(o.amt, Amt::Unit(..))), &c.subj) {
                    if o.per != Per::No || o.of.is_some() { return no("how much it weighs was not understood") }
                    let a = Adj { word: "heavy".into(), deg: if o.more != 0 { Deg::More } else { Deg::As }, by: if o.more != 0 { o.amt.clone() } else { Amt::No }, times: if let Amt::Times(r) = &o.amt { Some(r * &int(1)) } else { None }, than: o.than.clone(), ..Adj::default() };
                    if o.more < 0 { return no("how much less it weighs was not understood") }
                    return self.sized(&a, pps, t);
                }
                // "Six bags weigh 150 kg. How much do 10 bags weigh?": all bags weigh the same
                if let Some((n, x)) = get("what").and_then(|n| if let Amt::Num(x) = n.amt.clone() { Some((n, x)) } else { None }).filter(|(n, _)| !n.noun.is_empty() && !self.b.person(&n.noun) && !t.each && n.more == 0) {
                    if !t.plain() || !(asks(&o) || matches!(o.amt, Amt::Unit(..)) && o.more == 0) || c.not { return no("how much they weigh was not understood") }
                    let k = self.kind(&Np { amt: Amt::No, ..n.clone() })?;
                    // A bag of rice tells nothing about bags of flour, nor a small box about big ones
                    let all: Vec<usize> = (0..self.w.ents.len()).filter(|i| self.w.ents[*i].noun == k.noun).collect();
                    let same: Vec<usize> = all.iter().copied().filter(|i| self.w.ents[*i].marks == k.marks).collect();
                    let same = if same.is_empty() { all.into_iter().filter(|i| k.marks.iter().all(|m| self.w.ents[*i].marks.contains(m))).collect() } else { same };
                    let e = match same.as_slice() { [] if asks(&o) => return open("what one of them weighs was not said"), [] => self.sort(&k), [e] => *e, _ => return no("which of them weigh so much is open") };
                    if self.maybe_other(&Kind { noun: self.w.ents[e].noun.clone(), marks: self.w.ents[e].marks.clone() }, &k) { return open("whether the others weigh as much was not said") }
                    self.w.heard.push(x.clone());
                    let i = self.attr(e, "weight")?;
                    let all = self.level(i, false).times(&x);
                    self.silent(pps, t)?;
                    if asks(&o) {
                        let u = if let Amt::AskUnit(u) = &o.amt { if u.dims != dim("mass") { return no("the question asks for another measure") } Some(u.clone()) } else { None };
                        self.w.note(format!("the question: the weight of {}", self.much(&Val::num(x), &k)));
                        self.ask(all, u, Form::Number, "");
                        self.w.eqs.last_mut().unwrap().from = From::Assumed(format!("One {} weighs as much as the other.", show(&k, false)));
                        return Ok(());
                    }
                    let q = self.qty(&Np { noun: String::new(), per: Per::No, ..o.clone() })?;
                    if q.v.dims != dim("mass") { return no("this measures something else") }
                    if o.per == Per::Each {
                        // "Four crates weigh 35 kg each"
                        self.w.note(format!("the weight of one {}: {}", show(&k, false), self.number(&q.v)));
                        self.there(&Q { v: Val::num(x), kind: k })?;
                        self.w.lines[i].told[0] = true;
                        let one = self.level(i, false);
                        return self.equal(&one, &q.v);
                    }
                    if o.per != Per::No { return no("how much they weigh was not understood") }
                    self.w.note(format!("the weight of {}", self.much(&Val::num(x), &k)));
                    self.w.lines[i].told[0] = true;
                    return self.assume(&all, &q.v, &format!("One {} weighs as much as the other.", show(&k, false)));
                }
                // "There are 24 crates. Each weighs 35 kg. How much do the crates weigh?": all of them
                if let Some(n) = get("what").filter(|n| asks(&o) && n.many && n.amt == Amt::No && !n.noun.is_empty() && !self.b.person(&n.noun) && n.and.is_empty() && !t.each && n.det != "each") {
                    let k = self.kind(&n)?;
                    let own: Vec<usize> = (0..self.w.ents.len()).filter(|i| self.w.ents[*i].noun == k.noun && self.w.lines.iter().any(|l| matches!(&l.key, Key::Attr { of, what } if of == i && what == "weight"))).collect();
                    let Some(x) = self.count(&k) else { return open(format!("how many {} there are was not said", show(&k, true))) };
                    let [e] = own.as_slice() else { return open("what one of them weighs was not said") };
                    if !t.plain() || t.left || t.first || c.not || self.w.ents[*e].marks != k.marks || !matches!(&o.amt, Amt::Ask | Amt::AskUnit(_)) || matches!(&o.amt, Amt::AskUnit(u) if u.dims != dim("mass")) { return no("how much they weigh was not understood") }
                    self.silent(pps, t)?;
                    let i = self.attr(*e, "weight")?;
                    let all = self.level(i, false).mul(&x);
                    self.w.note(format!("the question: the weight of all {}", show(&k, true)));
                    let all = { let y = self.unknown("the weight of all of them", &dim("mass")); self.assume(&y, &all, &format!("One {} weighs as much as the other.", show(&k, false)))?; y };
                    self.ask(all, if let Amt::AskUnit(u) = &o.amt { Some(u.clone()) } else { None }, Form::Number, "");
                    return Ok(());
                }
                // "Tilda weighs 40 kg with her rucksack": both together
                let mut s = get("what");
                let mut with = None;
                let load = |p: &Pp| (p.prep == "with" || p.prep == "in" && p.np.own.is_some()) && !p.np.noun.is_empty() && !number_in(&p.np) && !self.b.flag(&p.np.noun, "when");
                if let Some(i) = pps.iter().position(load) { with = Some(pps.remove(i).np) }
                if let Some(x) = &mut s { if let Some(i) = x.post.iter().position(load) { if with.is_some() { return no("what is weighed together was not understood") } with = Some(x.post.remove(i).np) } }
                if let Some(mut x) = with {
                    if !t.plain() || t.joint || t.left || t.first || c.not || o.per != Per::No || o.more != 0 { return no("what is weighed together was not understood") }
                    let post = std::mem::take(&mut x.post);
                    if post.iter().any(|p| number_in(&p.np)) { return no("what is weighed together was not understood") }
                    let e = self.who(s.as_ref())?;
                    let y = self.thing(&x)?;
                    if e.len() != 1 || e[0] == y { return no("what is weighed together was not understood") }
                    let (i, j) = (self.attr(e[0], "weight")?, self.attr(y, "weight")?);
                    let both = self.plus(&self.level(i, false), &self.level(j, false), 1)?;
                    self.w.named.retain(|n| n.1 != x.noun);
                    self.silent(pps, t)?;
                    self.beside = Beside::Attr("weight".into());
                    self.w.note(format!("{} and {} together", self.calls(&e), self.call(y)));
                    let q = self.qty(&Np { noun: if asks(&o) { String::new() } else { o.noun.clone() }, ..o.clone() })?;
                    if asks(&o) && !matches!(&o.amt, Amt::AskUnit(_)) { self.w.asks.pop(); self.ask(both, None, Form::Number, ""); return Ok(()) }
                    if q.v.dims != dim("mass") { return no("this measures something else") }
                    return self.equal(&both, &q.v);
                }
                let e = self.who(get("what").as_ref())?;
                self.silent(pps, t)?;
                let kind = match get("what") { Some(n) if n.det == "a" && self.b.flag(&n.noun, "mass") && !asks(&o) => Some(self.kind(&n)?), _ => None };
                self.attribute(&e, "weight", &o, t)?;
                if let (Some(k), [x]) = (kind, e.as_slice()) {
                    // "A cheese weighs 400 g": so much cheese is there
                    let l = self.attr(*x, "weight")?;
                    let v = self.level(l, false);
                    let i = self.start(None, &k, &v.dims);
                    self.w.lines[i].lv = vec![v];
                    self.w.lines[i].told = vec![true];
                    self.w.kind = Some(k);
                }
                Ok(())
            }
            "hold" if get("goods").is_some_and(|g| matches!(g.amt, Amt::Part(_)) && g.of.is_none()) => { let (Some(s), Some(g)) = (get("what"), get("goods")) else { return no("what holds what was not said") }; self.made_of(&s, &g, pps, t) }
            "hold" => self.hold(get("what"), get("goods"), pps, t),
            "fit" => {
                let (Some(g), Some(b)) = (get("goods"), get("what")) else { return no("what fits where was not said") };
                self.in_each(Some(&g), &Np { det: "each".into(), amt: Amt::No, ..b }, pps, t)
            }
            "need" => self.need(get("who"), get("goods"), pps, t),
            "pay" => self.pay(get("who"), get("bill"), get("goods"), pps, t),
            "tender" => self.tender(get("who"), get("hand"), pps, t),
            "change_back" => {
                self.who(get("who").as_ref())?;
                match get("amount") { Some(o) if asks(&o) => self.change_asked(pps, t), Some(o) if matches!(o.amt, Amt::Unit(..) | Amt::Num(_)) && c.wh == Wh::No => {
                    let q = self.cash(&o)?;
                    self.silent(pps, t)?;
                    let v: Vec<Val> = self.w.flows.iter().filter(|f| f.event == "tender").map(|f| f.slots[0].1.clone()).collect();
                    let [v] = v.as_slice() else { return no("with what was paid was not said") };
                    self.w.note(format!("the change: {}", self.number(&q.v)));
                    self.equal(&q.v, v)
                }
                    _ => no("what came back was not understood") }
            }
            "share" => { self.w.shared_with = with; self.share(get("who"), get("goods"), get("among"), pps, t) }
            "pack" => self.packed(get("who"), get("goods"), get("into"), pps, t),
            "fill" => self.fill(get("who"), get("boxes"), get("goods"), pps, t),
            "sold" => { self.who(get("who").as_ref())?; self.sold(get("goods"), get("packs"), pps, t) }
            "cut" => self.cut(get("who"), get("what"), get("into"), pps, t),
            "trim" => self.trim(get("who"), get("amount"), pps, t),
            "change" if get("who").is_some() => { self.who(get("who").as_ref())?; self.vary(get("what"), get("by"), get("to"), said("up").as_deref() == Some("1"), said("of"), pps, t) }
            "change" => self.vary(get("what"), get("by"), get("to"), said("up").as_deref() == Some("1"), said("of"), pps, t),
            "go" => self.go(get("who"), get("way"), pps, t),
            "do" if c.verb == "take" && c.wh == Wh::No && get("goods").is_some_and(|g| self.kind(&g).is_ok_and(|k| !self.stocks(None, &Kind { marks: vec![], ..k }, None).is_empty())) => no("what \"take\" does here was not understood"),
            "do" if self.idle(get("goods").as_ref(), pps, t) => { self.who(get("who").as_ref())?; self.silent(pps, t) }
            "do" => self.work(get("who"), get("goods"), pps, t),
            "start" | "end" => self.starts(f.event == "start", get("what"), pps, t),
            "last" => self.lasts_verb(get("what"), get("dur"), pps, t),
            // "makes 5 equal bunches": from what she has
            "make" if get("goods").is_some_and(|g| matches!(g.amt, Amt::Num(_)) && g.of.is_none() && g.marks.iter().any(|m| ["equal", "even", "equal-sized"].contains(&m.as_str())) && !self.w.kind.as_ref().is_none_or(|k| k.noun == g.noun)) && c.wh == Wh::No => {
                let mut g = get("goods").unwrap();
                g.marks.retain(|m| !["equal", "even", "equal-sized"].contains(&m.as_str()));
                t.even = true;
                self.packed(get("who"), Some(Np { pron: "them".into(), many: true, known: true, ..Np::default() }), Some(g), pps, t)
            }
            // "makes 7 bouquets of 12 roses": from the roses that are there
            "make" if c.wh == Wh::No && get("goods").is_some_and(|g| matches!(g.amt, Amt::Num(_)) && !g.noun.is_empty() && g.of.as_ref().is_some_and(|o| matches!(o.amt, Amt::Num(_)) && !o.noun.is_empty() && self.kind(o).is_ok_and(|k| !self.stocks(None, &k, Some(&Dims::new())).is_empty()))) => {
                let g = get("goods").unwrap();
                let o = Np { amt: Amt::No, det: "the".into(), many: true, ..(**g.of.as_ref().unwrap()).clone() };
                t.even = true;
                self.packed(get("who"), Some(o), Some(g), pps, t)
            }
            "save" | "earn" if c.verb == "save" && (!pps.is_empty() || get("goods").is_some_and(|g| !g.post.is_empty())) => no("what is saved here was not understood"),
            "make" | "gain" | "sell" | "buy" if self.idle(get("goods").as_ref(), pps, t) => { self.who(get("who").as_ref())?; self.silent(pps, t) }
            _ => self.happen(f, &slots, pps, t),
        }
    }
}
