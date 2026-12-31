//! Prices and other amounts that rise or fall by a share: "30 percent cheaper", "from 50 to 70 euros", "after a discount of
//! 10 percent it costs 225", "what was the original price".
use crate::clause::*;
use crate::grammar::*;
use crate::lex::int;
use crate::order::Phase;
use crate::refer::*;
use crate::words::{dim, Dims};
use crate::world::*;
use quod_num::Rat;

/// Marks of a price that was there first, and of the one that is paid in the end
const FIRST: &[&str] = &["original", "old", "full", "regular", "normal", "usual", "first", "former", "previous", "initial"];
const LAST: &[&str] = &["final", "total", "new", "sale", "reduced", "discounted", "current"];

impl Reader<'_> {
    /// A share that is told with tax, tip or discount: "a 10 percent discount", "a discount of 10 percent"
    fn share_of_price(&self, n: &Np) -> Option<(Rat, bool)> {
        let up = self.b.flag(&n.noun, "extra");
        // "a price cut of 20 percent"
        let cut = self.b.flag(&n.noun, "cut") || n.marks.last().is_some_and(|m| self.b.flag(&format!("{m} {}", n.noun), "cut"));
        if !up && !cut || n.more != 0 || n.per != Per::No { return None }
        match (&n.amt, &n.of) {
            (Amt::Part(r), None) => Some((r.clone(), up)),
            (Amt::No, Some(o)) => match &o.amt { Amt::Part(r) if o.noun.is_empty() && o.of.is_none() => Some((r.clone(), up)), _ => None },
            _ => None,
        }
    }
    /// "my rent", "the monthly salary": an amount of money that has a name of its own
    fn named_price(&self, n: &Np) -> bool {
        self.b.flag(&n.noun, "price") && !["price", "cost"].contains(&n.noun.as_str())
    }
    /// The one price that can be meant, told already or not. A noun that is no price is the thing that has one
    fn price_line(&mut self, n: Option<&Np>, make: bool) -> R<Option<usize>> {
        let all = self.prices();
        let Some(n) = n else { return Ok(if let [i] = all[..] { Some(i) } else { None }) };
        let thing = match (&n.of, &n.own) { (Some(o), _) | (None, Some(o)) if self.b.flag(&n.noun, "price") && !self.named_price(n) => (**o).clone(), _ => n.clone() };
        let thing = self.a_pair(&thing).map_or(thing, |p| p);
        if !thing.pron.is_empty() || self.b.flag(&thing.noun, "price") && !self.named_price(&thing) { return Ok(if let [i] = all[..] { Some(i) } else { None }) }
        if !thing.name.is_empty() || thing.noun.is_empty() || self.b.person(&thing.noun) || self.b.fact(&thing.noun, "attr").is_some() || !matches!(thing.amt, Amt::No) { return Ok(None) }
        let k = self.kind(&Np { own: None, post: vec![], ..thing })?;
        let i = self.price(&k, &Dims::new(), false)?;
        if i.is_some() || !make { return Ok(i) }
        self.price(&k, &Dims::new(), true)
    }
    /// "The shoes", "shoes": what has one price is the pair
    fn a_pair(&self, s: &Np) -> Option<Np> {
        let pair = s.many && self.b.flag(&s.noun, "pairs") && s.amt == Amt::No && !["these", "those", "each", "both", "all"].contains(&s.det.as_str()) && s.of.is_none() && s.and.is_empty() && s.post.is_empty() && s.rel.is_empty();
        pair.then(|| Np { det: "a".into(), noun: "pair".into(), known: true, of: Some(Box::new(Np { det: String::new(), own: None, ..s.clone() })), ..Np::default() })
    }
    pub fn percent(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        if c.not || !matches!(c.modal.as_str(), "" | "will" | "must" | "would") { return Ok(false) }
        if c.wh == Wh::Amount { return self.price_asked(pps, t) }
        if c.wh != Wh::No || !c.modal.is_empty() { return Ok(false) }
        // "The shoes are now 30 percent cheaper": than they were
        if let (Some(a), Some(s), "be", true) = (&c.adj, &c.subj, c.verb.as_str(), pps.is_empty() && t.plain() && !t.joint && !t.each) {
            if a.deg == Deg::More && a.than.is_none() && self.b.fact(&a.word, "of").or(self.b.sense(&a.word, "adj").and_then(|x| x.get("of").map(String::from))).as_deref() == Some("price") && matches!(a.by, Amt::Part(_) | Amt::Unit(..)) {
                let told = self.price_line(Some(s), false)?.is_some_and(|i| self.w.lines[i].told[0]);
                if !told { return Ok(false) }
                let up = !self.b.sense(&a.word, "adj").is_some_and(|x| x.has("less"));
                let s = if self.prices().len() == 1 { Np { det: "the".into(), noun: "price".into(), known: true, ..Np::default() } } else { s.clone() };
                self.vary(Some(s), Some(Np { amt: a.by.clone(), known: true, ..Np::default() }), None, up, None, pps, t)?;
                return Ok(true);
            }
        }
        // "is on sale for 25 percent off"
        if let ("be", None, [], Some(i)) = (c.verb.as_str(), &c.adj, c.objs.as_slice(), pps.iter().position(|p| ["for", "at", "with"].contains(&p.prep.as_str()) && self.share_of_price(&p.np).is_some_and(|x| !x.1))) {
            if self.price_line(c.subj.as_ref(), false)?.is_none_or(|i| !self.w.lines[i].told[0]) { return Ok(false) }
            let r = self.share_of_price(&pps.remove(i).np).unwrap().0;
            self.cheaper(None, &Np { amt: Amt::Part(r), known: true, ..Np::default() }, false, pps, t)?;
            return Ok(true);
        }
        // "The shoes were 90 euros": the pair of them
        if let (Some(s), [o], "be" | "cost", true) = (&c.subj, c.objs.as_slice(), c.verb.as_str(), t.plain() && !t.each && !t.joint) {
            if self.a_pair(s).is_some() && matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("money")) && o.per == Per::No && o.more == 0 && self.prices().is_empty() && self.w.lines.is_empty() && pps.is_empty() {
                self.priced(self.a_pair(s), o, pps, t)?;
                return Ok(true);
            }
        }
        // "Our rent is 800 euros"
        if let (Some(s), [o], "be" | "cost", true) = (&c.subj, c.objs.as_slice(), c.verb.as_str(), t.plain() && !t.joint && !t.each) {
            let money = matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("money")) && o.per == Per::No && o.more == 0 && o.noun.is_empty() && o.of.is_none() && o.post.is_empty() && o.rel.is_empty();
            let own = s.own.as_ref().is_none_or(|o| !o.pron.is_empty() || !o.name.is_empty() || self.b.person(&o.noun));
            if money && self.named_price(s) && own && s.of.is_none() && s.amt == Amt::No && s.and.is_empty() && !s.many && !pps.iter().any(|p| number_in(&p.np)) && self.prices().is_empty() {
                if let Some(o) = &s.own { self.who(Some(o))?; }
                self.priced(Some(Np { own: None, det: "the".into(), ..s.clone() }), o, pps, t)?;
                return Ok(true);
            }
        }
        if let Some(done) = self.price_with(pps, t)? { return Ok(done) }
        self.risen(pps, t)
    }
    /// "After a 20 percent discount a bag costs 48 dollars", "including 19 percent tax", "costs 60 dollars before tax"
    fn price_with(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<Option<bool>> {
        let c = self.c;
        let cost = ["cost", "be"].contains(&c.verb.as_str()) && matches!(c.objs.last(), Some(o) if matches!(&o.amt, Amt::Unit(_, u) if u.dims == dim("money")) && o.per == Per::No && o.more == 0 && o.noun.is_empty());
        if !cost || !t.plain() || t.first || t.now || t.each { return Ok(None) }
        // "before tax", "without tax": and how much the tax is comes later
        if let Some(i) = pps.iter().position(|p| ["before", "without"].contains(&p.prep.as_str()) && self.b.flag(&p.np.noun, "extra") && !number_in(&p.np)) {
            if !self.w.extra.is_empty() || !self.prices().is_empty() { return Ok(None) }
            pps.remove(i);
            self.w.net = true;
            self.w.note("without what comes on top".into());
            let o = c.objs.last().cloned().unwrap_or_default();
            self.priced(c.subj.as_ref().and_then(|s| self.a_pair(s)).or(c.subj.clone()), &o, pps, t)?;
            return Ok(Some(true));
        }
        let Some((i, (r, up))) = pps.iter().enumerate().find_map(|(i, p)| if ["after", "including", "with"].contains(&p.prep.as_str()) { Some((i, self.share_of_price(&p.np)?)) } else { None }) else { return Ok(None) };
        if !self.w.extra.is_empty() || !self.prices().is_empty() || !self.w.flows.is_empty() { return no("whether this share is in the price already is open") }
        pps.remove(i);
        let share = &int(1) + &(&r * &int(if up { 1 } else { -1 }));
        if share.is_zero() || share.is_neg() { return no("what is left of the price was not understood") }
        let o = c.objs.last().cloned().unwrap_or_default();
        // "costs me 225 euros"
        for x in &c.objs[..c.objs.len() - 1] { if x.pron.is_empty() { return Ok(None) } self.who(Some(x))?; }
        self.priced(c.subj.as_ref().and_then(|s| self.a_pair(s)).or(c.subj.clone()), &o, pps, t)?;
        let [i] = self.prices()[..] else { return no("the price of what?") };
        self.w.heard.push(r.clone());
        self.w.note(format!("that is the price with {} percent {}", crate::say::number(&(&r * &int(100))), if up { "on top" } else { "taken off" }));
        self.step(i, Phase::Before, &[], |_, v, _| Ok(v.times(&share.recip())))?;
        Ok(Some(true))
    }
    /// "Rent went up from 750 to 810 euros", "a dress was reduced by 20 percent" before its price is told
    fn risen(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        // "I get a raise of 4 percent"
        if let ([o], "get" | "receive" | "have", true) = (c.objs.as_slice(), c.verb.as_str(), t.plain() && !c.passive && pps.is_empty()) {
            let by = match (&o.amt, &o.of) { (Amt::Part(_), None) => Some(o.amt.clone()), (Amt::No, Some(x)) if x.noun.is_empty() && x.of.is_none() && matches!(x.amt, Amt::Part(_) | Amt::Unit(..)) => Some(x.amt.clone()), _ => None };
            if let (true, Some(by)) = (["raise", "rise", "increase", "pay rise"].contains(&o.noun.as_str()), by) {
                let [i] = self.prices()[..] else { return Ok(false) };
                let Key::Price { kind, .. } = self.w.lines[i].key.clone() else { return Ok(false) };
                if !["salary", "wage", "pay", "pension", "pocket money", "allowance"].contains(&kind.noun.as_str()) { return Ok(false) }
                self.who(c.subj.as_ref())?;
                self.vary(Some(Np { det: "the".into(), noun: kind.noun, marks: vec![], known: true, ..Np::default() }), Some(Np { amt: by, known: true, ..Np::default() }), None, true, None, pps, t)?;
                return Ok(true);
            }
        }
        let k = c.senses.iter().find_map(|s| self.b.frames.get(s).filter(|f| f.event == "change"));
        let way = ["go", "go up", "go down"].contains(&c.verb.as_str());
        if k.is_none() && !way || !t.plain() || t.all || t.each { return Ok(false) }
        let what = if c.passive || c.objs.is_empty() { c.subj.clone() } else { return Ok(false) };
        let Some(s) = what else { return Ok(false) };
        let price = self.b.flag(&s.noun, "price");
        // "My salary of 3000 dollars is raised", "the price of a bike worth 120 euros goes up"
        let coin = |n: &Np| matches!(&n.amt, Amt::Unit(_, u) if u.dims == dim("money")) && n.noun.is_empty() && n.of.is_none() && n.per == Per::No && n.more == 0;
        let mut s = s;
        if let (true, Some(of), true) = (price && s.amt == Amt::No, s.of.clone(), self.w.lines.is_empty() && self.w.flows.is_empty()) {
            let worth = of.post.iter().position(|p| p.prep == "worth" && coin(&p.np)).filter(|_| of.post.len() == 1 && of.amt == Amt::No && of.rel.is_empty());
            let first = if coin(&of) && self.named_price(&s) { Some((Np { of: None, own: None, det: "the".into(), ..s.clone() }, (*of).clone())) } else { worth.map(|i| (Np { post: vec![], ..(*of).clone() }, of.post[i].np.clone())) };
            if let Some((thing, o)) = first {
                let mut plain = When::default();
                self.priced(Some(thing.clone()), &o, &mut vec![], &mut plain)?;
                s = if self.named_price(&s) { thing } else { Np { det: "the".into(), noun: "price".into(), known: true, ..Np::default() } };
                let up = match k { Some(f) => f.slots.iter().any(|x| x.0 == "up" && x.1 == "1"), None => return Ok(false) };
                let (by, to) = (Self::take(pps, "by"), Self::take(pps, "to"));
                self.vary(Some(s), by, to, up, None, pps, t)?;
                return Ok(true);
            }
        }
        // From where to where: both are told, and nothing before that
        let at = |p: &str| pps.iter().position(|x| x.prep == p);
        if let (true, Some(a), Some(b)) = (price, at("from"), at("to")) {
            let (a, b) = (pps[a].np.clone(), pps[b].np.clone());
            let plain = |n: &Np| n.noun.is_empty() && n.more == 0 && n.per == Per::No && n.of.is_none() && matches!(n.amt, Amt::Num(_) | Amt::Unit(..));
            if !plain(&a) || !plain(&b) || !self.prices().is_empty() || !self.w.lines.is_empty() || s.amt != Amt::No { return Ok(false) }
            pps.retain(|p| p.prep != "from" && p.prep != "to");
            let end = self.qty(&b)?.v;
            let first = match &a.amt { Amt::Num(x) => { self.w.heard.push(x.clone()); if let Amt::Unit(_, u) = &b.amt { Val::of(x * &u.size, u.dims.clone()) } else { return Ok(false) } } _ => self.qty(&a)?.v };
            if end.dims != dim("money") || first.dims != end.dims { return no("a price is an amount of money") }
            self.silent(pps, t)?;
            let thing = if self.named_price(&s) { Np { own: None, of: None, ..s.clone() } } else { match s.of.or(s.own) { Some(o) if o.pron.is_empty() && o.name.is_empty() => *o, _ => Np { det: "the".into(), noun: "price".into(), known: true, ..Np::default() } } };
            let k = self.kind(&Np { post: vec![], ..thing })?;
            let Some(i) = self.price(&k, &Dims::new(), true)? else { return Ok(false) };
            let l = self.level(i, false);
            self.equal(&l, &first)?;
            self.w.note(format!("{}: first {}, then {}", self.line_name(i), self.number(&first), self.number(&end)));
            let x = &mut self.w.lines[i];
            x.told[0] = true;
            x.changed = true;
            x.fell = first.p.constant() > end.p.constant();
            x.lv.push(end);
            x.told.push(true);
            return Ok(true);
        }
        // The price before that was not told and may be asked
        let Some(f) = k else { return Ok(false) };
        let up = f.slots.iter().any(|x| x.0 == "up" && x.1 == "1");
        let Some(j) = at("by") else { return Ok(false) };
        if !(price || ["reduce", "mark down", "discount"].contains(&c.verb.as_str())) || at("to").is_some() || at("from").is_some() || c.tense != Tense::Past && !c.perfect { return Ok(false) }
        let Amt::Part(r) = pps[j].np.amt.clone() else { return Ok(false) };
        if pps[j].np.of.is_some() || pps[j].np.more != 0 || s.many && s.det.is_empty() { return Ok(false) }
        // Whatever has a price told, and any length or weight, goes the usual way
        if !self.w.lines.is_empty() || !self.w.flows.is_empty() { return Ok(false) }
        let Some(i) = self.price_line(Some(&s), true)? else { return Ok(false) };
        pps.remove(j);
        self.silent(pps, t)?;
        self.w.heard.push(r.clone());
        let share = &int(1) + &(&r * &int(if up { 1 } else { -1 }));
        self.w.note(format!("the {} {} by {} percent of what it was", self.line_name(i), if up { "rises" } else { "falls" }, crate::say::number(&(&r * &int(100)))));
        self.step(i, Phase::After, &[], |_, v, _| Ok(v.times(&share)))?;
        self.w.lines[i].fell |= !up;
        self.w.lines[i].past = true;
        Ok(true)
    }
    /// The price before or after the change, and the change as a share
    fn price_asked(&mut self, pps: &mut Vec<Pp>, t: &mut When) -> R<bool> {
        let c = self.c;
        let all: Vec<&Np> = c.objs.iter().chain(&c.subj).chain(pps.iter().map(|p| &p.np)).collect();
        // "What percentage increase is that", "what was the increase in percent"
        if c.verb == "be" && t.plain() && !t.first && !t.now && c.adj.is_none() {
            let shift = |n: &&&Np| self.b.flag(&n.noun, "shift") && n.of.is_none() && n.own.is_none();
            let one = all.iter().find(|n| matches!(n.amt, Amt::AskPart(true)) && shift(n));
            let two = all.iter().find(|n| n.amt == Amt::No && shift(n)).filter(|_| self.c.unit.first().is_some_and(|u| u.name == "percent") || all.iter().any(|n| matches!(n.amt, Amt::AskPart(true))));
            if let (Some(n), true) = (one.or(two), pps.is_empty() && all.len() == 2) {
                let up = match n.noun.as_str() { "increase" | "rise" | "raise" => true, "decrease" | "drop" | "fall" | "reduction" | "discount" => false, _ => return Ok(false) };
                self.by_percent(None, up, pps, t)?;
                return Ok(true);
            }
        }
        let [i] = self.prices()[..] else { return Ok(false) };
        if self.w.lines.len() != 1 || !self.w.flows.is_empty() || !self.w.wants.is_empty() || self.w.bill.is_some() || !matches!(&self.w.lines[i].key, Key::Price { dims, .. } if dims.is_empty()) { return Ok(false) }
        if !["be", "cost"].contains(&c.verb.as_str()) || c.adj.is_some() || !t.plain() || t.each || t.joint { return Ok(false) }
        let (asked, named): (Vec<&Np>, Vec<&Np>) = c.objs.iter().chain(&c.subj).partition(|n| asks(n));
        let ([_], [s]) = (asked.as_slice(), named.as_slice()) else { return Ok(false) };
        if !asked[0].noun.is_empty() && !self.b.flag(&asked[0].noun, "money") || asked[0].more != 0 || asked[0].per != Per::No || number_in(s) || !s.and.is_empty() || !s.rel.is_empty() { return Ok(false) }
        let it = self.price_line(Some(s), false)? == Some(i);
        if !it { return Ok(false) }
        let marks: &[String] = if self.b.flag(&s.noun, "price") { &s.marks } else { &[] };
        let word = |all: &[&str]| marks.iter().any(|m| all.contains(&m.as_str()));
        if marks.len() > 1 || marks.len() == 1 && !word(FIRST) && !word(LAST) { return Ok(false) }
        let mut pps2 = pps.clone();
        pps2.extend(s.post.iter().cloned());
        let share = |p: &Pp, preps: &[&str]| preps.contains(&p.prep.as_str()) && (self.b.flag(&p.np.noun, "extra") || self.b.flag(&p.np.noun, "cut") || self.b.flag(&p.np.noun, "shift")) && !number_in(&p.np);
        let (bare, with) = (pps2.iter().any(|p| share(p, &["before", "without"])), pps2.iter().any(|p| share(p, &["after", "with", "including"])));
        let l = &self.w.lines[i];
        let first = t.first || word(FIRST) || bare;
        let last = t.now || word(LAST) || with;
        // "costs 80 euros with 25 percent tax": and how much does it cost?
        if !first && !last && l.sooner > 0 { return open("whether the price with or without that share is asked was not said") }
        if first && last || c.verb == "cost" && !first && !last && c.modal.is_empty() { return Ok(false) }
        let v = match (l.lv.len(), self.w.extra.as_slice()) {
            // The new price after one change or two; the first one
            (n, []) if n > 1 && l.changed => { if first && n != 2 && !t.first && !word(&["original", "first", "initial", "regular", "normal", "usual"]) { return no("which of the prices is asked is open") } if last && n > 2 && !t.now && !word(&["final", "current"]) { return no("which of the prices is asked is open") } if first { self.level(i, true) } else { self.level(i, false) } }
            (1, [(_, _, _)]) if last || first => { let v = self.level(i, false); if first && !word(&["full"]) { v } else if last { self.with_extra(v) } else { return no("which of the prices is asked is open") } }
            _ => return Ok(false),
        };
        pps.retain(|p| !share(p, &["before", "without", "after", "with", "including"]));
        self.silent(pps, t)?;
        if first { let later = self.level(i, false); for x in later.p.vars() { self.w.apart.push((x, vec![], String::new())) } }
        let u = self.asked_unit();
        self.w.note(format!("the question: the price {}", if first { "before that" } else { "after that" }));
        self.ask(v, u, Form::Number, "");
        Ok(true)
    }
}
